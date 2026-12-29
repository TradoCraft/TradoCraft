//! Reading stock: balances per location and lot, totals per product, and the integrity check.

use axum::extract::{Path, Query, State};
use axum::Json;
use rust_decimal::{Decimal, RoundingStrategy};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use tradocraft_core::{audit, new_id, AppError, AppResult, AppState, CurrentUser, Permission};
use utoipa::{IntoParams, ToSchema};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use uuid::Uuid;

use crate::costing::{
    check_costs, company_currency, cost_changes, rebuild_costs, valuation_at, CostChange,
    CostDifference, ValuationLine,
};
use crate::ledger::{check_balances, rebuild_balances, BalanceDifference};
use crate::lots::RESTRICTED;

/// Stock of one product at one location and lot.
#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct StockRow {
    pub product_id: Uuid,
    pub product_code: String,
    pub product_name: String,
    pub unit: String,
    pub tracking: String,
    pub warehouse_id: Uuid,
    pub warehouse_kind: String,
    pub location_id: Uuid,
    /// `WAREHOUSE/LOCATION`
    pub location: String,
    pub lot_id: Option<Uuid>,
    pub lot_number: Option<String>,
    pub expiry_date: Option<chrono::NaiveDate>,
    /// available | quarantine | blocked; empty without a lot.
    pub lot_status: Option<String>,
    #[schema(value_type = String)]
    pub on_hand: Decimal,
    #[schema(value_type = String)]
    pub reserved: Decimal,
    /// On hand minus reserved, 0 in quarantine and in a blocked lot; negative when stock was adjusted away from
    /// reservations.
    #[schema(value_type = String)]
    pub available: Decimal,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct StockRowPage {
    pub items: Vec<StockRow>,
    pub total: i64,
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct StockParams {
    pub product_id: Option<Uuid>,
    pub warehouse_id: Option<Uuid>,
    pub location_id: Option<Uuid>,
    pub lot_id: Option<Uuid>,
    /// Searches product code, name, barcode and lot number.
    pub q: Option<String>,
    /// Include rows with zero stock (default false).
    pub include_zero: Option<bool>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

/// A product has a barcode that matches the search pattern in `param`.
fn barcode_match(param: &str) -> String {
    format!(
        "EXISTS (SELECT 1 FROM inventory.product_barcodes pb WHERE pb.product_id = p.id AND {})",
        tradocraft_core::search::matches("pb.code", param)
    )
}

fn stock_rows() -> String {
    format!(
        "SELECT * FROM (
    SELECT b.product_id, p.code AS product_code, p.name AS product_name, p.unit, p.tracking,
           w.id AS warehouse_id, w.kind AS warehouse_kind, b.location_id, w.code || '/' || l.code AS location,
           l.purpose, b.lot_id, lot.lot_number, lot.expiry_date, lot.status AS lot_status, b.quantity AS on_hand,
           COALESCE((SELECT sum(r.quantity) FROM inventory.reservations r
                     WHERE r.company_id = b.company_id AND r.product_id = b.product_id
                       AND r.location_id = b.location_id AND r.lot_id IS NOT DISTINCT FROM b.lot_id
                       AND r.status = 'active'), 0) AS reserved
    FROM inventory.stock_balances b
    JOIN inventory.locations l ON l.id = b.location_id AND l.kind = 'internal'
    JOIN inventory.warehouses w ON w.id = l.warehouse_id
    JOIN products.products p ON p.id = b.product_id
    LEFT JOIN inventory.lots lot ON lot.id = b.lot_id
    WHERE b.company_id = $1
      AND ($2::uuid IS NULL OR b.product_id = $2)
      AND ($3::uuid IS NULL OR w.id = $3)
      AND ($4::uuid IS NULL OR l.id = $4)
      AND ($5::uuid IS NULL OR b.lot_id = $5)
      AND ($6::text IS NULL OR {m_code} OR {m_name} OR {m_bar} OR {m_lot})
      AND ($7 OR b.quantity <> 0)
) s",
        m_code = tradocraft_core::search::matches("p.code", "$6"),
        m_name = tradocraft_core::search::matches("p.name", "$6"),
        m_bar = barcode_match("$6"),
        m_lot = tradocraft_core::search::matches("COALESCE(lot.lot_number, '')", "$6"),
    )
}

#[utoipa::path(get, path = "/inventory/stock", tag = "inventory", params(StockParams),
    responses((status = 200, body = StockRowPage)))]
async fn list_stock(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(p): Query<StockParams>,
) -> AppResult<Json<StockRowPage>> {
    user.require(Permission::InventoryRead)?;
    let stock_rows = stock_rows();
    let pattern = tradocraft_core::search::pattern(p.q.as_deref());
    let items = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT *, CASE WHEN purpose = 'quarantine' OR lot_status <> 'available' THEN 0 ELSE on_hand - reserved END AS available
         FROM ({stock_rows}) x
         ORDER BY product_code, location, lot_number NULLS FIRST LIMIT $8 OFFSET $9"
    )))
    .bind(user.company_id)
    .bind(p.product_id)
    .bind(p.warehouse_id)
    .bind(p.location_id)
    .bind(p.lot_id)
    .bind(&pattern)
    .bind(p.include_zero.unwrap_or(false))
    .bind(p.limit.unwrap_or(100).clamp(1, 1000))
    .bind(p.offset.unwrap_or(0).max(0))
    .fetch_all(&state.db)
    .await?;
    let total = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "SELECT count(*) FROM ({stock_rows}) x"
    )))
    .bind(user.company_id)
    .bind(p.product_id)
    .bind(p.warehouse_id)
    .bind(p.location_id)
    .bind(p.lot_id)
    .bind(&pattern)
    .bind(p.include_zero.unwrap_or(false))
    .fetch_one(&state.db)
    .await?;
    Ok(Json(StockRowPage { items, total }))
}

/// Stock of one product over all locations.
#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct ProductStock {
    pub product_id: Uuid,
    pub code: String,
    pub name: String,
    pub unit: String,
    pub tracking: String,
    /// The barcodes of the product, the main one first.
    pub barcodes: Vec<String>,
    #[schema(value_type = Option<String>)]
    pub reorder_min: Option<Decimal>,
    #[schema(value_type = Option<String>)]
    pub reorder_max: Option<Decimal>,
    pub lead_time_days: Option<i32>,
    /// In the warehouses (or in the chosen warehouse).
    #[schema(value_type = String)]
    pub on_hand: Decimal,
    /// In service vans; not part of the other numbers unless a van is chosen.
    #[schema(value_type = String)]
    pub in_vans: Decimal,
    /// On its way between warehouses (or to the chosen warehouse); not part of the other numbers.
    #[schema(value_type = String)]
    pub in_transit: Decimal,
    #[schema(value_type = String)]
    pub reserved: Decimal,
    /// On hand minus reserved and minus what is in quarantine or in blocked lots.
    #[schema(value_type = String)]
    pub available: Decimal,
    /// Available and what is on its way to a warehouse are together below the reorder minimum.
    pub below_reorder: bool,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ProductStockPage {
    pub items: Vec<ProductStock>,
    pub total: i64,
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct ProductStockParams {
    pub product_id: Option<Uuid>,
    /// Count only this warehouse (a van too).
    pub warehouse_id: Option<Uuid>,
    /// Searches code, name and barcode.
    pub q: Option<String>,
    /// Only products that have stock.
    pub in_stock: Option<bool>,
    /// Only products below their reorder minimum.
    pub below_reorder: Option<bool>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

fn product_stock() -> String {
    format!(
        "SELECT * FROM (
    SELECT p.id AS product_id, p.code, p.name, p.unit, p.tracking,
           ARRAY(SELECT pb.code FROM inventory.product_barcodes pb WHERE pb.product_id = p.id
                 ORDER BY pb.position, pb.code) AS barcodes, p.reorder_min, p.reorder_max,
           p.lead_time_days,
           COALESCE(s.on_hand, 0) AS on_hand, COALESCE(s.in_vans, 0) AS in_vans,
           COALESCE(tr.in_transit, 0) AS in_transit, COALESCE(r.reserved, 0) AS reserved,
           COALESCE(s.on_hand - s.quarantined, 0) - COALESCE(r.reserved_good, 0) AS available,
           (p.reorder_min IS NOT NULL AND COALESCE(s.on_hand - s.quarantined, 0) - COALESCE(r.reserved_good, 0) + COALESCE(tr.arriving, 0) < p.reorder_min) AS below_reorder
    FROM products.products p
    LEFT JOIN (
        SELECT b.product_id,
               sum(b.quantity) FILTER (WHERE ($3::uuid IS NULL AND w.kind = 'warehouse') OR w.id = $3) AS on_hand,
               COALESCE(sum(b.quantity) FILTER (WHERE (l.purpose = 'quarantine' OR {RESTRICTED})
                   AND (($3::uuid IS NULL AND w.kind = 'warehouse') OR w.id = $3)), 0) AS quarantined,
               sum(b.quantity) FILTER (WHERE $3::uuid IS NULL AND w.kind = 'van') AS in_vans
        FROM inventory.stock_balances b
        JOIN inventory.locations l ON l.id = b.location_id AND l.kind = 'internal'
        JOIN inventory.warehouses w ON w.id = l.warehouse_id
        LEFT JOIN inventory.lots lot ON lot.id = b.lot_id
        WHERE b.company_id = $1 GROUP BY b.product_id
    ) s ON s.product_id = p.id
    LEFT JOIN (
        SELECT rv.product_id, sum(rv.quantity) AS reserved,
               sum(rv.quantity) FILTER (WHERE NOT {RESTRICTED}) AS reserved_good
        FROM inventory.reservations rv
        JOIN inventory.locations l ON l.id = rv.location_id
        JOIN inventory.warehouses w ON w.id = l.warehouse_id
        LEFT JOIN inventory.lots lot ON lot.id = rv.lot_id
        WHERE rv.company_id = $1 AND rv.status = 'active'
          AND (($3::uuid IS NULL AND w.kind = 'warehouse') OR w.id = $3)
        GROUP BY rv.product_id
    ) r ON r.product_id = p.id
    LEFT JOIN (
        SELECT tl.product_id, sum(tl.quantity - tl.received_quantity - tl.returned_quantity - tl.lost_quantity) AS in_transit,
               sum(tl.quantity - tl.received_quantity - tl.returned_quantity - tl.lost_quantity)
                   FILTER (WHERE $3::uuid IS NOT NULL OR w.kind = 'warehouse') AS arriving
        FROM inventory.transfer_lines tl
        JOIN inventory.transfers t ON t.id = tl.transfer_id AND t.status = 'in_transit'
        JOIN inventory.warehouses w ON w.id = t.to_warehouse_id
        WHERE tl.company_id = $1 AND ($3::uuid IS NULL OR w.id = $3)
        GROUP BY tl.product_id
    ) tr ON tr.product_id = p.id
    WHERE p.product_type <> 'service' AND p.active
      AND ($2::uuid IS NULL OR p.id = $2)
      AND ($4::text IS NULL OR {m_code} OR {m_name} OR {m_bar})
) t
WHERE ($5::boolean IS NOT TRUE OR on_hand <> 0 OR in_vans <> 0 OR in_transit <> 0) AND ($6::boolean IS NOT TRUE OR below_reorder)",
        m_code = tradocraft_core::search::matches("p.code", "$4"),
        m_name = tradocraft_core::search::matches("p.name", "$4"),
        m_bar = barcode_match("$4"),
    )
}

#[utoipa::path(get, path = "/inventory/stock/products", tag = "inventory", params(ProductStockParams),
    responses((status = 200, body = ProductStockPage)))]
async fn list_product_stock(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(p): Query<ProductStockParams>,
) -> AppResult<Json<ProductStockPage>> {
    user.require(Permission::InventoryRead)?;
    let product_stock = product_stock();
    let pattern = tradocraft_core::search::pattern(p.q.as_deref());
    let items = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{product_stock} ORDER BY code LIMIT $7 OFFSET $8"
    )))
    .bind(user.company_id)
    .bind(p.product_id)
    .bind(p.warehouse_id)
    .bind(&pattern)
    .bind(p.in_stock)
    .bind(p.below_reorder)
    .bind(p.limit.unwrap_or(50).clamp(1, 500))
    .bind(p.offset.unwrap_or(0).max(0))
    .fetch_all(&state.db)
    .await?;
    let total = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "SELECT count(*) FROM ({product_stock}) c"
    )))
    .bind(user.company_id)
    .bind(p.product_id)
    .bind(p.warehouse_id)
    .bind(&pattern)
    .bind(p.in_stock)
    .bind(p.below_reorder)
    .fetch_one(&state.db)
    .await?;
    Ok(Json(ProductStockPage { items, total }))
}

#[derive(Debug, Serialize, ToSchema)]
pub struct Integrity {
    /// The balance table equals the sum of the ledger, and so does the cost projection.
    pub ok: bool,
    pub differences: Vec<BalanceDifference>,
    /// Products whose quantity or value in the cost projection differs from the moves and cost
    /// adjustments.
    pub cost_differences: Vec<CostDifference>,
}

/// Compares the balances and the cost projection with the ledger.
#[utoipa::path(get, path = "/inventory/integrity", tag = "inventory", responses((status = 200, body = Integrity)))]
async fn integrity(State(state): State<AppState>, user: CurrentUser) -> AppResult<Json<Integrity>> {
    user.require(Permission::InventoryAdmin)?;
    let mut conn = state.db.acquire().await?;
    let differences = check_balances(&mut conn, user.company_id).await?;
    let cost_differences = check_costs(&mut conn, user.company_id).await?;
    Ok(Json(Integrity {
        ok: differences.is_empty() && cost_differences.is_empty(),
        differences,
        cost_differences,
    }))
}

#[derive(Debug, Serialize, ToSchema)]
pub struct Rebuilt {
    pub balance_rows: i64,
    pub cost_rows: i64,
}

/// Recomputes balances, serial locations and the cost projection from the ledger.
#[utoipa::path(post, path = "/inventory/balances/rebuild", tag = "inventory", responses((status = 200, body = Rebuilt)))]
async fn rebuild(State(state): State<AppState>, user: CurrentUser) -> AppResult<Json<Rebuilt>> {
    user.require(Permission::InventoryAdmin)?;
    let mut tx = state.db.begin().await?;
    // Costs first: a move locks its cost row before its balances, so must this.
    let cost_rows = rebuild_costs(&mut tx, user.company_id).await?;
    let rows = rebuild_balances(&mut tx, user.company_id).await?;
    audit::record(
        &mut tx,
        &user,
        "inventory",
        new_id(),
        "balances_rebuilt",
        serde_json::json!({ "rows": rows, "cost_rows": cost_rows }),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(Rebuilt {
        balance_rows: rows as i64,
        cost_rows: cost_rows as i64,
    }))
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct ValuationParams {
    /// The value at the end of this day (UTC); default: now.
    #[serde(default, deserialize_with = "tradocraft_core::serde_util::opt_date")]
    pub date: Option<chrono::NaiveDate>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct StockValuation {
    /// The day the value is at the end of; empty for now.
    pub date: Option<chrono::NaiveDate>,
    /// The company currency.
    pub currency: String,
    #[schema(value_type = String)]
    pub total_value: Decimal,
    pub lines: Vec<ValuationLine>,
}

/// The last moment of a day (UTC).
pub(crate) fn end_of_day(day: chrono::NaiveDate) -> chrono::DateTime<chrono::Utc> {
    (day + chrono::Duration::days(1))
        .and_hms_opt(0, 0, 0)
        .expect("midnight exists")
        .and_utc()
        - chrono::Duration::microseconds(1)
}

/// The value of the stock at internal locations from the ledger: per product the quantity, the
/// value (moves and cost adjustments) and the average cost, at a date or now.
#[utoipa::path(get, path = "/inventory/valuation", tag = "inventory", params(ValuationParams),
    responses((status = 200, body = StockValuation), (status = 403, body = tradocraft_core::error::ErrorBody)))]
async fn valuation(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(p): Query<ValuationParams>,
) -> AppResult<Json<StockValuation>> {
    user.require(Permission::InventoryRead)?;
    user.require(Permission::InventoryCost)?;
    let mut conn = state.db.acquire().await?;
    let lines = valuation_at(&mut conn, user.company_id, p.date.map(end_of_day)).await?;
    Ok(Json(StockValuation {
        date: p.date,
        currency: company_currency(&mut conn, user.company_id).await?,
        total_value: lines.iter().map(|l| l.value).sum(),
        lines,
    }))
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct CostChangeParams {
    /// Default 50, at most 200.
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

/// What a product is worth in the stock now, and what made it so.
#[derive(Debug, Serialize, ToSchema)]
pub struct ProductCost {
    /// The company currency.
    pub currency: String,
    /// What is in stock, goods on their way between warehouses included.
    #[schema(value_type = String)]
    pub quantity: Decimal,
    #[schema(value_type = String)]
    pub value: Decimal,
    /// value / quantity; empty without stock.
    #[schema(value_type = Option<String>)]
    pub average_cost: Option<Decimal>,
    /// Newest first.
    pub items: Vec<CostChange>,
    pub total: i64,
}

/// The average cost and stock value of a product now, with what changed them: goods that came in,
/// reversals, invoice prices and landed costs.
#[utoipa::path(get, path = "/inventory/products/{id}/cost", tag = "inventory",
    params(("id" = Uuid, Path), CostChangeParams),
    responses((status = 200, body = ProductCost), (status = 403, body = tradocraft_core::error::ErrorBody),
              (status = 404, body = tradocraft_core::error::ErrorBody)))]
async fn product_cost(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Query(p): Query<CostChangeParams>,
) -> AppResult<Json<ProductCost>> {
    user.require(Permission::InventoryRead)?;
    user.require(Permission::InventoryCost)?;
    // The value, the changes and their number are of the same moment.
    let mut tx = state.db.begin().await?;
    sqlx::query("SET TRANSACTION ISOLATION LEVEL REPEATABLE READ, READ ONLY")
        .execute(&mut *tx)
        .await?;
    let known: bool =
        sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM products.products WHERE id = $1)")
            .bind(id)
            .fetch_one(&mut *tx)
            .await?;
    if !known {
        return Err(AppError::NotFound("product"));
    }
    let (quantity, value): (Decimal, Decimal) = sqlx::query_as(
        "SELECT quantity, value FROM inventory.product_costs WHERE company_id = $1 AND product_id = $2",
    )
    .bind(user.company_id)
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?
    .unwrap_or_default();
    let (mut items, total) = cost_changes(
        &mut tx,
        user.company_id,
        id,
        p.limit.unwrap_or(50).clamp(1, 200),
        p.offset.unwrap_or(0).max(0),
    )
    .await?;
    for i in &mut items {
        let may_see = match i.document_type.as_deref() {
            Some("purchase_order") => user.can(Permission::PurchasingRead),
            _ => user.can(Permission::FinanceRead),
        };
        if !may_see {
            i.document_type = None;
            i.document_id = None;
            i.document_number = None;
        }
    }
    // As the database rounds the averages of the changes.
    let round = |v: Decimal| v.round_dp_with_strategy(4, RoundingStrategy::MidpointAwayFromZero);
    Ok(Json(ProductCost {
        currency: company_currency(&mut tx, user.company_id).await?,
        quantity,
        value: round(value),
        average_cost: (quantity > Decimal::ZERO).then(|| round(value / quantity)),
        items,
        total,
    }))
}

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(list_stock))
        .routes(routes!(list_product_stock))
        .routes(routes!(integrity))
        .routes(routes!(rebuild))
        .routes(routes!(valuation))
        .routes(routes!(product_cost))
}
