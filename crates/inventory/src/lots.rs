//! Lots and their quality (ADR 0160): a lot that is in quarantine or blocked stays on hand, but
//! is not reserved, shipped or used. Rules put new lots of a product or a supplier in quarantine.

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::Json;
use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgConnection};
use tradocraft_core::{audit, new_id, AppError, AppResult, AppState, CurrentUser, Permission};
use tradocraft_products::get_product;
use utoipa::{IntoParams, ToSchema};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use uuid::Uuid;

use crate::costing::lock_product_cost;
use crate::ledger::get_or_create_lot;

type ErrorBody = tradocraft_core::error::ErrorBody;

/// SQL: whether the stock of the (left joined) lot `lot` can be promised and used. Stock without a
/// lot can.
pub(crate) const USABLE: &str = "(lot.id IS NULL OR (lot.status = 'available'
            AND (lot.expiry_date IS NULL OR lot.expiry_date >= current_date)))";

/// SQL: whether the (left joined) lot `lot` is in quarantine or blocked.
pub(crate) const RESTRICTED: &str = "COALESCE(lot.status, 'available') <> 'available'";

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct Lot {
    pub id: Uuid,
    pub product_id: Uuid,
    pub product_code: String,
    pub product_name: String,
    pub unit: String,
    pub lot_number: String,
    pub expiry_date: Option<NaiveDate>,
    pub notes: String,
    #[schema(value_type = String)]
    pub on_hand: Decimal,
    /// Reserved for orders and production. In a lot that is not available these reservations
    /// cover nothing: reserve again to take other stock.
    #[schema(value_type = String)]
    pub reserved: Decimal,
    /// available | quarantine (being checked) | blocked (rejected). Only stock of an available lot
    /// can be reserved, shipped or used.
    pub status: String,
    /// Why it has this status.
    pub status_reason: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct LotPage {
    pub items: Vec<Lot>,
    pub total: i64,
}

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct LotStatusChange {
    pub id: Uuid,
    /// Empty when the lot arrived in quarantine.
    pub from_status: Option<String>,
    pub to_status: String,
    pub reason: String,
    pub changed_by_name: String,
    pub changed_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct LotDetail {
    pub lot: Lot,
    /// Newest first.
    pub history: Vec<LotStatusChange>,
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct LotParams {
    pub product_id: Option<Uuid>,
    /// Only lots with stock.
    pub in_stock: Option<bool>,
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct LotPageParams {
    pub product_id: Option<Uuid>,
    /// Only lots with stock.
    pub in_stock: Option<bool>,
    /// available | quarantine | blocked
    pub status: Option<String>,
    /// Part of the lot number, or of the product code or name.
    pub q: Option<String>,
    /// Page size (default 50, at most 200).
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct LotInput {
    #[serde(default, deserialize_with = "tradocraft_core::serde_util::opt_date")]
    pub expiry_date: Option<NaiveDate>,
    #[serde(default)]
    pub notes: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum LotStatus {
    // From free to restricted: see `set_lot_status`.
    Available,
    Quarantine,
    Blocked,
}

impl LotStatus {
    fn as_str(self) -> &'static str {
        match self {
            Self::Available => "available",
            Self::Quarantine => "quarantine",
            Self::Blocked => "blocked",
        }
    }
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct LotStatusInput {
    /// The status that was shown. When the lot has another one by now, nothing changes (409).
    pub from: LotStatus,
    pub to: LotStatus,
    /// Needed for quarantine and blocked.
    #[serde(default)]
    pub reason: String,
}

const SELECT_LOT: &str =
    "SELECT l.id, l.product_id, p.code AS product_code, p.name AS product_name, p.unit, l.lot_number, l.expiry_date,
        l.notes, l.status,
        COALESCE((SELECT sum(b.quantity) FROM inventory.stock_balances b
                  JOIN inventory.locations loc ON loc.id = b.location_id AND loc.kind = 'internal'
                  WHERE b.company_id = l.company_id AND b.lot_id = l.id), 0) AS on_hand,
        COALESCE((SELECT sum(r.quantity) FROM inventory.reservations r
                  WHERE r.company_id = l.company_id AND r.lot_id = l.id AND r.status = 'active'), 0) AS reserved,
        COALESCE((SELECT c.reason FROM inventory.lot_status_changes c
                  WHERE c.company_id = l.company_id AND c.lot_id = l.id
                  ORDER BY c.changed_at DESC, c.id DESC LIMIT 1), '') AS status_reason
     FROM inventory.lots l JOIN products.products p ON p.id = l.product_id";

/// Lots of company `$1`, of product `$2`, with stock when `$3`.
const LOT_FILTER: &str = "WHERE l.company_id = $1 AND ($2::uuid IS NULL OR l.product_id = $2)
           AND (NOT $3 OR COALESCE((SELECT sum(b.quantity) FROM inventory.stock_balances b
                                    JOIN inventory.locations loc ON loc.id = b.location_id AND loc.kind = 'internal'
                                    WHERE b.company_id = l.company_id AND b.lot_id = l.id), 0) > 0)";

/// At most 500 lots, what expires first on top.
#[utoipa::path(get, path = "/inventory/lots", tag = "inventory", params(LotParams),
    responses((status = 200, body = Vec<Lot>)))]
async fn list_lots(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(p): Query<LotParams>,
) -> AppResult<Json<Vec<Lot>>> {
    user.require(Permission::InventoryRead)?;
    // `in_stock` is applied before the limit, so later lots with stock are not cut off by
    // earlier ones without.
    let lots: Vec<Lot> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{SELECT_LOT} {LOT_FILTER}
         ORDER BY l.expiry_date NULLS LAST, l.lot_number LIMIT 500"
    )))
    .bind(user.company_id)
    .bind(p.product_id)
    .bind(p.in_stock.unwrap_or(false))
    .fetch_all(&state.db)
    .await?;
    Ok(Json(lots))
}

/// Lots page by page, the newest first.
#[utoipa::path(get, path = "/inventory/lots/page", tag = "inventory", params(LotPageParams),
    responses((status = 200, body = LotPage)))]
async fn page_lots(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(p): Query<LotPageParams>,
) -> AppResult<Json<LotPage>> {
    user.require(Permission::InventoryRead)?;
    let filter = format!(
        "{LOT_FILTER} AND ($4::text IS NULL OR l.status = $4)
           AND ($5::text IS NULL OR {} OR {} OR {})",
        tradocraft_core::search::matches("l.lot_number", "$5"),
        tradocraft_core::search::matches("p.code", "$5"),
        tradocraft_core::search::matches("p.name", "$5"),
    );
    let pattern = tradocraft_core::search::pattern(p.q.as_deref());
    let items = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{SELECT_LOT} {filter} ORDER BY l.created_at DESC, l.id DESC LIMIT $6 OFFSET $7"
    )))
    .bind(user.company_id)
    .bind(p.product_id)
    .bind(p.in_stock.unwrap_or(false))
    .bind(&p.status)
    .bind(&pattern)
    .bind(p.limit.unwrap_or(50).clamp(1, 200))
    .bind(p.offset.unwrap_or(0).max(0))
    .fetch_all(&state.db)
    .await?;
    let total = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "SELECT count(*) FROM inventory.lots l
         JOIN products.products p ON p.id = l.product_id AND l.company_id = $1 {filter}"
    )))
    .bind(user.company_id)
    .bind(p.product_id)
    .bind(p.in_stock.unwrap_or(false))
    .bind(&p.status)
    .bind(&pattern)
    .fetch_one(&state.db)
    .await?;
    Ok(Json(LotPage { items, total }))
}

async fn load_lot(conn: &mut PgConnection, company_id: Uuid, id: Uuid) -> AppResult<Lot> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{SELECT_LOT} WHERE l.id = $1 AND l.company_id = $2"
    )))
    .bind(id)
    .bind(company_id)
    .fetch_optional(conn)
    .await?
    .ok_or(AppError::NotFound("lot"))
}

async fn detail(conn: &mut PgConnection, company_id: Uuid, id: Uuid) -> AppResult<LotDetail> {
    let lot = load_lot(&mut *conn, company_id, id).await?;
    let history = sqlx::query_as(
        "SELECT c.id, c.from_status, c.to_status, c.reason, u.display_name AS changed_by_name, c.changed_at
         FROM inventory.lot_status_changes c JOIN core.users u ON u.id = c.changed_by
         WHERE c.company_id = $1 AND c.lot_id = $2 ORDER BY c.changed_at DESC, c.id DESC",
    )
    .bind(company_id)
    .bind(id)
    .fetch_all(conn)
    .await?;
    Ok(LotDetail { lot, history })
}

/// A lot, and what was decided about it.
#[utoipa::path(get, path = "/inventory/lots/{id}", tag = "inventory", params(("id" = Uuid, Path)),
    responses((status = 200, body = LotDetail), (status = 404, body = ErrorBody)))]
async fn get_lot(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<LotDetail>> {
    user.require(Permission::InventoryRead)?;
    let mut conn = state.db.acquire().await?;
    Ok(Json(detail(&mut conn, user.company_id, id).await?))
}

#[utoipa::path(put, path = "/inventory/lots/{id}", tag = "inventory", params(("id" = Uuid, Path)),
    request_body = LotInput, responses((status = 200, body = Lot), (status = 404, body = ErrorBody)))]
async fn update_lot(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<LotInput>,
) -> AppResult<Json<Lot>> {
    user.require(Permission::InventoryWrite)?;
    let mut tx = state.db.begin().await?;
    let n = sqlx::query(
        "UPDATE inventory.lots SET expiry_date = $3, notes = $4 WHERE id = $1 AND company_id = $2",
    )
    .bind(id)
    .bind(user.company_id)
    .bind(input.expiry_date)
    .bind(&input.notes)
    .execute(&mut *tx)
    .await?;
    if n.rows_affected() == 0 {
        return Err(AppError::NotFound("lot"));
    }
    audit::record(
        &mut tx,
        &user,
        "lot",
        id,
        "updated",
        serde_json::json!({ "expiry_date": input.expiry_date }),
    )
    .await?;
    let lot = load_lot(&mut tx, user.company_id, id).await?;
    tx.commit().await?;
    Ok(Json(lot))
}

async fn record_change(
    conn: &mut PgConnection,
    user: &CurrentUser,
    lot_id: Uuid,
    from: Option<&str>,
    to: &str,
    reason: &str,
) -> AppResult<()> {
    sqlx::query(
        "INSERT INTO inventory.lot_status_changes (id, company_id, lot_id, from_status, to_status, reason, changed_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7)",
    )
    .bind(new_id())
    .bind(user.company_id)
    .bind(lot_id)
    .bind(from)
    .bind(to)
    .bind(reason)
    .bind(user.user_id)
    .execute(conn)
    .await?;
    Ok(())
}

/// Puts a lot in quarantine, blocks it or releases it. Whoever handles stock can stop a lot;
/// making it freer (blocked to quarantine, or available) takes `inventory.admin`.
#[utoipa::path(put, path = "/inventory/lots/{id}/status", tag = "inventory", params(("id" = Uuid, Path)),
    request_body = LotStatusInput,
    responses((status = 200, body = LotDetail), (status = 403, body = ErrorBody), (status = 404, body = ErrorBody),
              (status = 409, body = ErrorBody), (status = 422, body = ErrorBody)))]
async fn set_lot_status(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<LotStatusInput>,
) -> AppResult<Json<LotDetail>> {
    user.require(if input.to < input.from {
        Permission::InventoryAdmin
    } else {
        Permission::InventoryWrite
    })?;
    let reason = input.reason.trim();
    if input.to != LotStatus::Available && reason.is_empty() {
        return Err(AppError::Validation("give a reason".into()));
    }
    let mut tx = state.db.begin().await?;
    let product: Uuid = sqlx::query_scalar(
        "SELECT product_id FROM inventory.lots WHERE id = $1 AND company_id = $2",
    )
    .bind(id)
    .bind(user.company_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or(AppError::NotFound("lot"))?;
    // Every move of the product waits for its cost row: a shipment either went before this, or
    // sees the new status.
    lock_product_cost(&mut tx, user.company_id, product).await?;
    let changed = sqlx::query(
        "UPDATE inventory.lots SET status = $4 WHERE id = $1 AND company_id = $2 AND status = $3",
    )
    .bind(id)
    .bind(user.company_id)
    .bind(input.from.as_str())
    .bind(input.to.as_str())
    .execute(&mut *tx)
    .await?;
    if changed.rows_affected() == 0 {
        return Err(AppError::Conflict(
            "the status of the lot changed meanwhile: look at it again".into(),
        ));
    }
    record_change(
        &mut tx,
        &user,
        id,
        Some(input.from.as_str()),
        input.to.as_str(),
        reason,
    )
    .await?;
    audit::record(
        &mut tx,
        &user,
        "lot",
        id,
        "status_changed",
        serde_json::json!({ "from": input.from.as_str(), "to": input.to.as_str(), "reason": reason }),
    )
    .await?;
    let d = detail(&mut tx, user.company_id, id).await?;
    tx.commit().await?;
    Ok(Json(d))
}

/// Why the stock of a lot cannot be promised, shipped or used, to follow "the lot of X";
/// `None` when it can.
pub async fn lot_problem(
    conn: &mut PgConnection,
    company_id: Uuid,
    lot_id: Uuid,
) -> AppResult<Option<&'static str>> {
    let lot: Option<(String, bool)> = sqlx::query_as(
        "SELECT status, COALESCE(expiry_date < current_date, false) FROM inventory.lots
         WHERE id = $1 AND company_id = $2",
    )
    .bind(lot_id)
    .bind(company_id)
    .fetch_optional(conn)
    .await?;
    Ok(lot.and_then(|(status, expired)| match status.as_str() {
        "quarantine" => Some("is in quarantine"),
        "blocked" => Some("is blocked"),
        _ if expired => Some("is past its expiry date"),
        _ => None,
    }))
}

/// The lot that goods arrive in, as [`get_or_create_lot`]. A new one starts in quarantine when a
/// rule says so for its product or supplier; one that exists keeps the status it has.
pub async fn receive_lot(
    conn: &mut PgConnection,
    user: &CurrentUser,
    product_id: Uuid,
    lot_number: &str,
    expiry: Option<NaiveDate>,
    supplier_id: Option<Uuid>,
) -> AppResult<Uuid> {
    let (lot, new) =
        get_or_create_lot(&mut *conn, user.company_id, product_id, lot_number, expiry).await?;
    if !new {
        return Ok(lot);
    }
    let check: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM inventory.quarantine_rules
         WHERE company_id = $1 AND (product_id = $2 OR supplier_id = $3))",
    )
    .bind(user.company_id)
    .bind(product_id)
    .bind(supplier_id)
    .fetch_one(&mut *conn)
    .await?;
    if check {
        sqlx::query(
            "UPDATE inventory.lots SET status = 'quarantine' WHERE id = $1 AND company_id = $2",
        )
        .bind(lot)
        .bind(user.company_id)
        .execute(&mut *conn)
        .await?;
        record_change(conn, user, lot, None, "quarantine", "").await?;
    }
    Ok(lot)
}

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct QuarantineRule {
    pub id: Uuid,
    pub product_id: Option<Uuid>,
    pub product_code: Option<String>,
    pub product_name: Option<String>,
    pub supplier_id: Option<Uuid>,
    pub supplier_name: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct QuarantineRuleInput {
    /// A product with lots; give either this or a supplier.
    pub product_id: Option<Uuid>,
    pub supplier_id: Option<Uuid>,
}

const SELECT_RULE: &str =
    "SELECT q.id, q.product_id, p.code AS product_code, p.name AS product_name,
            q.supplier_id, s.name AS supplier_name
     FROM inventory.quarantine_rules q
     LEFT JOIN products.products p ON p.id = q.product_id
     LEFT JOIN purchasing.suppliers s ON s.id = q.supplier_id AND s.company_id = q.company_id";

/// Which new lots start in quarantine: of these products, or from these suppliers.
#[utoipa::path(get, path = "/inventory/quarantine-rules", tag = "inventory",
    responses((status = 200, body = Vec<QuarantineRule>)))]
async fn list_quarantine_rules(
    State(state): State<AppState>,
    user: CurrentUser,
) -> AppResult<Json<Vec<QuarantineRule>>> {
    user.require(Permission::InventoryRead)?;
    Ok(Json(
        sqlx::query_as(sqlx::AssertSqlSafe(format!(
            "{SELECT_RULE} WHERE q.company_id = $1 ORDER BY p.code NULLS LAST, s.name"
        )))
        .bind(user.company_id)
        .fetch_all(&state.db)
        .await?,
    ))
}

/// Adds a rule for a product or a supplier. Lots that are there already stay as they are.
#[utoipa::path(post, path = "/inventory/quarantine-rules", tag = "inventory", request_body = QuarantineRuleInput,
    responses((status = 201, body = QuarantineRule), (status = 404, body = ErrorBody),
              (status = 409, body = ErrorBody), (status = 422, body = ErrorBody)))]
async fn create_quarantine_rule(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(input): Json<QuarantineRuleInput>,
) -> AppResult<(StatusCode, Json<QuarantineRule>)> {
    user.require(Permission::InventoryAdmin)?;
    let mut tx = state.db.begin().await?;
    match (input.product_id, input.supplier_id) {
        (Some(product), None) => {
            if get_product(&mut *tx, product).await?.tracking != "lot" {
                return Err(AppError::Validation(
                    "only products with lots start in quarantine".into(),
                ));
            }
        }
        (None, Some(supplier)) => {
            let known: bool = sqlx::query_scalar(
                "SELECT EXISTS (SELECT 1 FROM purchasing.suppliers WHERE id = $1 AND company_id = $2)",
            )
            .bind(supplier)
            .bind(user.company_id)
            .fetch_one(&mut *tx)
            .await?;
            if !known {
                return Err(AppError::NotFound("supplier"));
            }
        }
        _ => {
            return Err(AppError::Validation(
                "give either a product or a supplier".into(),
            ))
        }
    }
    let id = new_id();
    let made = sqlx::query(
        "INSERT INTO inventory.quarantine_rules (id, company_id, product_id, supplier_id, created_by)
         VALUES ($1, $2, $3, $4, $5) ON CONFLICT DO NOTHING",
    )
    .bind(id)
    .bind(user.company_id)
    .bind(input.product_id)
    .bind(input.supplier_id)
    .bind(user.user_id)
    .execute(&mut *tx)
    .await?;
    if made.rows_affected() == 0 {
        return Err(AppError::Conflict("there is such a rule already".into()));
    }
    audit::record(
        &mut tx,
        &user,
        "quarantine_rule",
        id,
        "created",
        serde_json::json!({ "product_id": input.product_id, "supplier_id": input.supplier_id }),
    )
    .await?;
    let rule = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{SELECT_RULE} WHERE q.id = $1 AND q.company_id = $2"
    )))
    .bind(id)
    .bind(user.company_id)
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(rule)))
}

#[utoipa::path(delete, path = "/inventory/quarantine-rules/{id}", tag = "inventory", params(("id" = Uuid, Path)),
    responses((status = 204), (status = 404, body = ErrorBody)))]
async fn delete_quarantine_rule(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> AppResult<StatusCode> {
    user.require(Permission::InventoryAdmin)?;
    let mut tx = state.db.begin().await?;
    let gone =
        sqlx::query("DELETE FROM inventory.quarantine_rules WHERE id = $1 AND company_id = $2")
            .bind(id)
            .bind(user.company_id)
            .execute(&mut *tx)
            .await?;
    if gone.rows_affected() == 0 {
        return Err(AppError::NotFound("quarantine rule"));
    }
    audit::record(
        &mut tx,
        &user,
        "quarantine_rule",
        id,
        "deleted",
        serde_json::json!({}),
    )
    .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(list_lots))
        .routes(routes!(page_lots))
        .routes(routes!(get_lot, update_lot))
        .routes(routes!(set_lot_status))
        .routes(routes!(list_quarantine_rules, create_quarantine_rule))
        .routes(routes!(delete_quarantine_rule))
}
