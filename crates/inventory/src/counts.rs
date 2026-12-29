//! Stock counts: a snapshot of what is expected, counted quantities, and posting the differences
//! as adjustment moves. Who counts does not see what is expected, and a difference that is too
//! large is counted a second time (ADR 0158).

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::Json;
use chrono::{DateTime, Datelike, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgConnection};
use tradocraft_core::numbering::next_number;
use tradocraft_core::{audit, new_id, AppError, AppResult, AppState, CurrentUser, Permission};
use tradocraft_products::get_product;
use utoipa::{IntoParams, ToSchema};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use uuid::Uuid;

use crate::ledger::{
    get_or_create_lot, lock_balance, lock_balances, post_move, virtual_location, BalanceKey,
    NewMove,
};

type ErrorBody = tradocraft_core::error::ErrorBody;

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct Count {
    pub id: Uuid,
    pub number: String,
    pub warehouse_id: Uuid,
    pub warehouse_code: String,
    pub location_id: Option<Uuid>,
    pub location_code: Option<String>,
    pub product_id: Option<Uuid>,
    /// counting | posted | cancelled
    pub status: String,
    pub note: String,
    /// Made by the count plan of the warehouse.
    pub planned: bool,
    pub created_by_name: String,
    pub created_at: DateTime<Utc>,
    pub closed_at: Option<DateTime<Utc>>,
    pub line_count: i64,
    /// Lines with a counted quantity.
    pub counted_count: i64,
    /// Lines that still have to be counted a second time.
    pub recount_count: i64,
}

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct CountLine {
    pub id: Uuid,
    pub product_id: Uuid,
    pub product_code: String,
    pub product_name: String,
    pub unit: String,
    pub location_id: Uuid,
    pub location: String,
    pub lot_id: Option<Uuid>,
    pub lot_number: Option<String>,
    /// What the system expected when the count was created. Left out while the count is open,
    /// except for who has `inventory.admin`; so are the differences and the first quantity.
    #[schema(value_type = Option<String>)]
    pub expected_quantity: Option<Decimal>,
    #[schema(value_type = Option<String>)]
    pub counted_quantity: Option<Decimal>,
    /// The adjustment posted for this line.
    pub adjustment_move_id: Option<Uuid>,
    /// The difference was too large, so this line is counted a second time.
    pub recount: bool,
    /// 1 for the first count of the line; goes up each time it has to be counted again.
    pub round: i32,
    /// What was found the first time.
    #[schema(value_type = Option<String>)]
    pub first_quantity: Option<Decimal>,
    /// Counted minus the stock when the quantity was entered, without what was corrected since:
    /// what posting corrects.
    #[schema(value_type = Option<String>)]
    pub difference: Option<Decimal>,
    /// The stock at the moment the count was posted, before the correction.
    #[schema(value_type = Option<String>)]
    pub quantity_at_post: Option<Decimal>,
    /// Counted minus expected: what the count found against what the system expected when it
    /// started. Differs from `difference` when stock moved before the line was counted.
    #[schema(value_type = Option<String>)]
    pub difference_to_expected: Option<Decimal>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CountDetail {
    pub count: Count,
    pub lines: Vec<CountLine>,
    /// Posted lines where the stock at posting differed from what was expected when the count
    /// started: movements made during the count.
    pub moved_during_count: i64,
    /// What is expected is left out, because the count is open and the reader may not see it.
    pub blind: bool,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CountInput {
    pub warehouse_id: Uuid,
    /// Count only this location.
    pub location_id: Option<Uuid>,
    /// Count only this product.
    pub product_id: Option<Uuid>,
    #[serde(default)]
    pub note: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CountEntry {
    /// An existing line...
    pub line_id: Option<Uuid>,
    /// ...or stock that was not expected: product, location and lot.
    pub product_id: Option<Uuid>,
    pub location_id: Option<Uuid>,
    pub lot_id: Option<Uuid>,
    pub lot_number: Option<String>,
    #[serde(default, deserialize_with = "tradocraft_core::serde_util::opt_date")]
    pub expiry_date: Option<NaiveDate>,
    /// The counted quantity; null clears it (the line is left alone when posting).
    #[schema(value_type = Option<String>, example = "12")]
    pub counted_quantity: Option<Decimal>,
    /// The `round` of the line as it was shown (1 when left out). Must match the line, so that a
    /// screen from before a check does not send the quantity of the round before.
    #[serde(default = "first_round")]
    #[schema(default = 1)]
    pub round: i32,
}

fn first_round() -> i32 {
    1
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CountEntries {
    pub entries: Vec<CountEntry>,
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct CountParams {
    /// counting | posted | cancelled
    pub status: Option<String>,
    pub warehouse_id: Option<Uuid>,
    /// Part of the count number or of the warehouse code.
    pub q: Option<String>,
    /// Page size (default 50, at most 200).
    pub limit: Option<i64>,
    /// Rows to skip, newest first.
    pub offset: Option<i64>,
}

const SELECT_COUNT: &str = "SELECT c.id, c.number, c.warehouse_id, w.code AS warehouse_code, c.location_id,
        l.code AS location_code, c.product_id, c.status, c.note, c.planned, u.display_name AS created_by_name, c.created_at,
        c.closed_at,
        (SELECT count(*) FROM inventory.count_lines x WHERE x.count_id = c.id) AS line_count,
        (SELECT count(*) FROM inventory.count_lines x WHERE x.count_id = c.id AND x.counted_quantity IS NOT NULL) AS counted_count,
        (SELECT count(*) FROM inventory.count_lines x WHERE x.count_id = c.id AND x.round > 1 AND x.counted_quantity IS NULL) AS recount_count
     FROM inventory.counts c
     JOIN inventory.warehouses w ON w.id = c.warehouse_id
     LEFT JOIN inventory.locations l ON l.id = c.location_id
     JOIN core.users u ON u.id = c.created_by";

async fn load_count(conn: &mut PgConnection, company_id: Uuid, id: Uuid) -> AppResult<Count> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{SELECT_COUNT} WHERE c.id = $1 AND c.company_id = $2"
    )))
    .bind(id)
    .bind(company_id)
    .fetch_optional(conn)
    .await?
    .ok_or(AppError::NotFound("count"))
}

pub(crate) async fn detail(
    conn: &mut PgConnection,
    user: &CurrentUser,
    id: Uuid,
) -> AppResult<CountDetail> {
    let count = load_count(conn, user.company_id, id).await?;
    let mut lines: Vec<CountLine> = sqlx::query_as(
        sqlx::AssertSqlSafe(format!("SELECT cl.id, cl.product_id, p.code AS product_code, p.name AS product_name, p.unit, cl.location_id,
                w.code || '/' || l.code AS location, cl.lot_id, lot.lot_number, cl.expected_quantity,
                cl.counted_quantity, cl.adjustment_move_id, cl.quantity_at_post,
                CASE WHEN cl.counted_quantity IS NULL THEN NULL ELSE cl.counted_quantity - cl.expected_quantity END
                    AS difference_to_expected,
                cl.round > 1 AS recount, cl.round, cl.first_quantity,
                cl.counted_quantity - COALESCE(
                    CASE WHEN cl.quantity_at_post IS NULL THEN {LINE_BASE} ELSE cl.stock_at_count END,
                    cl.quantity_at_post, cl.expected_quantity) AS difference
         FROM inventory.count_lines cl
         JOIN products.products p ON p.id = cl.product_id
         JOIN inventory.locations l ON l.id = cl.location_id
         JOIN inventory.warehouses w ON w.id = l.warehouse_id
         LEFT JOIN inventory.lots lot ON lot.id = cl.lot_id
         WHERE cl.count_id = $1 AND cl.company_id = $2
         ORDER BY w.code, l.code, p.code, lot.lot_number NULLS FIRST")),
    )
    .bind(id)
    .bind(user.company_id)
    .fetch_all(conn)
    .await?;
    let moved_during_count = lines
        .iter()
        .filter(|l| {
            l.quantity_at_post
                .is_some_and(|q| Some(q) != l.expected_quantity)
        })
        .count() as i64;
    let blind = count.status == "counting" && !user.can(Permission::InventoryAdmin);
    if blind {
        for l in &mut lines {
            l.expected_quantity = None;
            l.difference_to_expected = None;
            l.difference = None;
            l.first_quantity = None;
        }
    }
    Ok(CountDetail {
        count,
        lines,
        moved_during_count,
        blind,
    })
}

/// A page of counts, newest first, with the number of counts that match.
#[derive(Debug, Serialize, ToSchema)]
pub struct CountPage {
    pub items: Vec<Count>,
    pub total: i64,
}

#[utoipa::path(get, path = "/inventory/counts", tag = "inventory", params(CountParams),
    responses((status = 200, body = CountPage)))]
async fn list_counts(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(p): Query<CountParams>,
) -> AppResult<Json<CountPage>> {
    user.require(Permission::InventoryRead)?;
    let filter = "WHERE c.company_id = $1 AND ($2::text IS NULL OR c.status = $2)
             AND ($3::uuid IS NULL OR c.warehouse_id = $3)
             AND ($4::text IS NULL OR strpos(lower(c.number), lower($4)) > 0
                  OR strpos(lower(w.code), lower($4)) > 0)";
    let needle = p.q.as_deref().map(str::trim).filter(|q| !q.is_empty());
    let items = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{SELECT_COUNT} {filter} ORDER BY c.created_at DESC, c.id DESC LIMIT $5 OFFSET $6"
    )))
    .bind(user.company_id)
    .bind(&p.status)
    .bind(p.warehouse_id)
    .bind(needle)
    .bind(p.limit.unwrap_or(50).clamp(1, 200))
    .bind(p.offset.unwrap_or(0).max(0))
    .fetch_all(&state.db)
    .await?;
    let total = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "SELECT count(*) FROM inventory.counts c JOIN inventory.warehouses w ON w.id = c.warehouse_id {filter}"
    )))
    .bind(user.company_id)
    .bind(&p.status)
    .bind(p.warehouse_id)
    .bind(needle)
    .fetch_one(&state.db)
    .await?;
    Ok(Json(CountPage { items, total }))
}

#[utoipa::path(get, path = "/inventory/counts/{id}", tag = "inventory", params(("id" = Uuid, Path)),
    responses((status = 200, body = CountDetail), (status = 404, body = ErrorBody)))]
async fn get_count(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<CountDetail>> {
    user.require(Permission::InventoryRead)?;
    let mut conn = state.db.acquire().await?;
    Ok(Json(detail(&mut conn, &user, id).await?))
}

/// A count to make, by a person or by the plan of a warehouse (ADR 0157).
pub(crate) struct NewCount<'a> {
    pub company_id: Uuid,
    pub created_by: Uuid,
    pub warehouse_id: Uuid,
    pub location_id: Option<Uuid>,
    pub product_id: Option<Uuid>,
    pub note: &'a str,
    /// A planned count: only these products at these locations.
    pub places: Option<&'a [(Uuid, Uuid)]>,
}

/// Makes a count with a snapshot of what the system expects. Returns its id and number, and how many
/// lines it has.
pub(crate) async fn insert_count(
    conn: &mut PgConnection,
    c: &NewCount<'_>,
) -> AppResult<(Uuid, String, u64)> {
    let id = new_id();
    let year = tradocraft_core::today().year();
    let n = next_number(&mut *conn, c.company_id, "CNT", year).await?;
    let number = format!("CNT-{year}-{n:05}");
    sqlx::query(
        "INSERT INTO inventory.counts (id, company_id, number, warehouse_id, location_id, product_id, note, planned, created_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
    )
    .bind(id)
    .bind(c.company_id)
    .bind(&number)
    .bind(c.warehouse_id)
    .bind(c.location_id)
    .bind(c.product_id)
    .bind(c.note)
    .bind(c.places.is_some())
    .bind(c.created_by)
    .execute(&mut *conn)
    .await?;
    let places: Option<(Vec<Uuid>, Vec<Uuid>)> = c.places.map(|p| p.iter().copied().unzip());
    let (products, locations) = places.unzip();
    let lines = sqlx::query(
        "INSERT INTO inventory.count_lines (id, company_id, count_id, product_id, location_id, lot_id, expected_quantity)
         SELECT gen_random_uuid(), $1, $2, b.product_id, b.location_id, b.lot_id, b.quantity
         FROM inventory.stock_balances b
         JOIN inventory.locations l ON l.id = b.location_id AND l.kind = 'internal'
         JOIN products.products p ON p.id = b.product_id AND p.tracking <> 'serial'
         WHERE b.company_id = $1 AND l.warehouse_id = $3 AND ($4::uuid IS NULL OR l.id = $4)
           AND ($5::uuid IS NULL OR b.product_id = $5) AND b.quantity > 0
           AND ($6::uuid[] IS NULL
                OR (b.product_id, b.location_id) IN (SELECT * FROM unnest($6::uuid[], $7::uuid[])))",
    )
    .bind(c.company_id)
    .bind(id)
    .bind(c.warehouse_id)
    .bind(c.location_id)
    .bind(c.product_id)
    .bind(products)
    .bind(locations)
    .execute(&mut *conn)
    .await?
    .rows_affected();
    Ok((id, number, lines))
}

/// Starts a count of a warehouse (or a location, or a product in it) and snapshots what the system
/// expects. Units with a serial number are counted by scanning them (`/inventory/serial-counts`).
#[utoipa::path(post, path = "/inventory/counts", tag = "inventory", request_body = CountInput,
    responses((status = 201, body = CountDetail), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
async fn create_count(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(input): Json<CountInput>,
) -> AppResult<(StatusCode, Json<CountDetail>)> {
    user.require(Permission::InventoryWrite)?;
    let mut tx = state.db.begin().await?;
    let wh_ok: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM inventory.warehouses WHERE id = $1 AND company_id = $2 AND active)",
    )
    .bind(input.warehouse_id)
    .bind(user.company_id)
    .fetch_one(&mut *tx)
    .await?;
    if !wh_ok {
        return Err(AppError::NotFound("warehouse"));
    }
    if let Some(loc) = input.location_id {
        let ok: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM inventory.locations WHERE id = $1 AND company_id = $2 AND warehouse_id = $3)",
        )
        .bind(loc)
        .bind(user.company_id)
        .bind(input.warehouse_id)
        .fetch_one(&mut *tx)
        .await?;
        if !ok {
            return Err(AppError::Validation(
                "the location is not in this warehouse".into(),
            ));
        }
    }
    if let Some(pid) = input.product_id {
        let p = get_product(&mut *tx, pid).await?;
        if p.tracking == "serial" {
            return Err(AppError::Validation(
                "units with a serial number are counted by scanning them (serial counts)".into(),
            ));
        }
    }
    let (id, number, _) = insert_count(
        &mut tx,
        &NewCount {
            company_id: user.company_id,
            created_by: user.user_id,
            warehouse_id: input.warehouse_id,
            location_id: input.location_id,
            product_id: input.product_id,
            note: input.note.trim(),
            places: None,
        },
    )
    .await?;
    audit::record(
        &mut tx,
        &user,
        "stock_count",
        id,
        "created",
        serde_json::json!({ "number": number }),
    )
    .await?;
    let d = detail(&mut tx, &user, id).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(d)))
}

/// Id, product, location, lot and counted quantity.
type CountedLine = (Uuid, Uuid, Uuid, Option<Uuid>, Decimal);

async fn lock_open(conn: &mut PgConnection, company_id: Uuid, id: Uuid) -> AppResult<Count> {
    sqlx::query("SELECT id FROM inventory.counts WHERE id = $1 AND company_id = $2 FOR UPDATE")
        .bind(id)
        .bind(company_id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or(AppError::NotFound("count"))?;
    let c = load_count(conn, company_id, id).await?;
    if c.status != "counting" {
        return Err(AppError::Conflict(format!(
            "count {} is {}",
            c.number, c.status
        )));
    }
    Ok(c)
}

/// The stock of a count line at this moment.
const LINE_STOCK: &str = "COALESCE((SELECT b.quantity FROM inventory.stock_balances b
        WHERE b.company_id = cl.company_id AND b.product_id = cl.product_id
          AND b.location_id = cl.location_id AND b.lot_id IS NOT DISTINCT FROM cl.lot_id), 0)";

/// The stock a counted line is compared with: the stock when it was counted, plus the corrections
/// since. Another count or an adjustment of the place is about the same difference, and undoing an
/// older move says that it never happened; what really moved is left out. Moves of a product wait
/// for each other, so `seq` is their order.
const LINE_BASE: &str = "(cl.stock_at_count + COALESCE((
        SELECT sum(CASE WHEN m.to_location_id = cl.location_id THEN m.quantity ELSE -m.quantity END)
        FROM inventory.stock_moves m LEFT JOIN inventory.stock_moves o ON o.id = m.reversed_of
        WHERE m.company_id = cl.company_id AND m.product_id = cl.product_id AND m.seq > cl.counted_seq
          AND cl.location_id IN (m.from_location_id, m.to_location_id)
          AND m.lot_id IS NOT DISTINCT FROM cl.lot_id
          AND (m.kind = 'adjustment' OR o.seq <= cl.counted_seq)), 0))";

/// Refuses an entry for another round of counting than the line is in.
fn same_round(line_round: i32, entry: &CountEntry) -> AppResult<()> {
    if line_round != entry.round {
        return Err(AppError::Conflict(
            "the count was checked meanwhile and some lines have to be counted again: open the count again"
                .into(),
        ));
    }
    Ok(())
}

/// Sets the counted quantity of a line. The stock of that moment is kept with it; sending the
/// same quantity again (saving the screen a second time) keeps the moment of the first time.
async fn set_counted(
    conn: &mut PgConnection,
    company_id: Uuid,
    line_id: Uuid,
    counted: Option<Decimal>,
) -> AppResult<()> {
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "UPDATE inventory.count_lines cl SET counted_quantity = $3,
                stock_at_count = CASE WHEN $3::numeric IS NOT NULL THEN {LINE_STOCK} END,
                counted_seq = CASE WHEN $3::numeric IS NOT NULL THEN COALESCE((
                    SELECT max(m.seq) FROM inventory.stock_moves m
                    WHERE m.company_id = cl.company_id AND m.product_id = cl.product_id), 0) END
         WHERE cl.id = $1 AND cl.company_id = $2 AND cl.counted_quantity IS DISTINCT FROM $3::numeric"
    )))
    .bind(line_id)
    .bind(company_id)
    .bind(counted)
    .execute(conn)
    .await?;
    Ok(())
}

/// Enters counted quantities, and adds lines for stock that was not expected.
#[utoipa::path(put, path = "/inventory/counts/{id}/lines", tag = "inventory", params(("id" = Uuid, Path)),
    request_body = CountEntries,
    responses((status = 200, body = CountDetail), (status = 409, body = ErrorBody), (status = 422, body = ErrorBody)))]
async fn enter_counts(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<CountEntries>,
) -> AppResult<Json<CountDetail>> {
    user.require(Permission::InventoryWrite)?;
    let mut tx = state.db.begin().await?;
    let count = lock_open(&mut tx, user.company_id, id).await?;
    for e in &input.entries {
        if let Some(q) = e.counted_quantity
            && (q < Decimal::ZERO || q.round_dp(4) != q)
        {
            return Err(AppError::Validation(
                "counted_quantity must be 0 or more, with at most 4 decimals".into(),
            ));
        }
        if let Some(line_id) = e.line_id {
            let round: i32 = sqlx::query_scalar(
                "SELECT round FROM inventory.count_lines WHERE id = $1 AND count_id = $2 AND company_id = $3",
            )
            .bind(line_id)
            .bind(id)
            .bind(user.company_id)
            .fetch_optional(&mut *tx)
            .await?
            .ok_or(AppError::NotFound("count line"))?;
            same_round(round, e)?;
            set_counted(&mut tx, user.company_id, line_id, e.counted_quantity).await?;
            continue;
        }
        let (product_id, location_id) = match (e.product_id, e.location_id) {
            (Some(p), Some(l)) => (p, l),
            _ => {
                return Err(AppError::Validation(
                    "give line_id, or product_id and location_id".into(),
                ))
            }
        };
        let product = get_product(&mut *tx, product_id).await?;
        if product.tracking == "serial" || product.product_type == "service" {
            return Err(AppError::Validation(format!(
                "{} cannot be counted",
                product.code
            )));
        }
        if count.product_id.is_some_and(|p| p != product_id) {
            return Err(AppError::Validation(
                "this count is for one product only".into(),
            ));
        }
        let in_scope: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM inventory.locations WHERE id = $1 AND company_id = $2 AND kind = 'internal'
                            AND warehouse_id = $3 AND ($4::uuid IS NULL OR id = $4))",
        )
        .bind(location_id)
        .bind(user.company_id)
        .bind(count.warehouse_id)
        .bind(count.location_id)
        .fetch_one(&mut *tx)
        .await?;
        if !in_scope {
            return Err(AppError::Validation(
                "the location is not part of this count".into(),
            ));
        }
        let lot_id = match (product.tracking.as_str(), e.lot_id, e.lot_number.as_deref()) {
            ("lot", Some(l), _) => {
                // A lot id from the request must be a lot of this product in this company, for
                // zero counts as well: otherwise its number would be exposed in the count.
                let ok: bool = sqlx::query_scalar(
                    "SELECT EXISTS (SELECT 1 FROM inventory.lots
                                    WHERE id = $1 AND company_id = $2 AND product_id = $3)",
                )
                .bind(l)
                .bind(user.company_id)
                .bind(product_id)
                .fetch_one(&mut *tx)
                .await?;
                if !ok {
                    return Err(AppError::NotFound("lot"));
                }
                Some(l)
            }
            ("lot", None, Some(n)) => Some(
                get_or_create_lot(&mut tx, user.company_id, product_id, n, e.expiry_date)
                    .await?
                    .0,
            ),
            ("lot", None, None) => {
                return Err(AppError::Validation(format!(
                    "{} needs a lot",
                    product.code
                )))
            }
            _ => None,
        };
        let expected: Decimal = sqlx::query_scalar(
            "SELECT quantity FROM inventory.stock_balances
             WHERE company_id = $1 AND product_id = $2 AND location_id = $3 AND lot_id IS NOT DISTINCT FROM $4",
        )
        .bind(user.company_id)
        .bind(product_id)
        .bind(location_id)
        .bind(lot_id)
        .fetch_optional(&mut *tx)
        .await?
        .unwrap_or(Decimal::ZERO);
        // The line may be there already; updating it to itself returns it.
        let (line_id, round): (Uuid, i32) = sqlx::query_as(
            "INSERT INTO inventory.count_lines (id, company_id, count_id, product_id, location_id, lot_id, expected_quantity)
             VALUES ($1, $2, $3, $4, $5, $6, $7)
             ON CONFLICT (count_id, product_id, location_id, (COALESCE(lot_id, '00000000-0000-0000-0000-000000000000'::uuid)))
             DO UPDATE SET expected_quantity = inventory.count_lines.expected_quantity
             RETURNING id, round",
        )
        .bind(new_id())
        .bind(user.company_id)
        .bind(id)
        .bind(product_id)
        .bind(location_id)
        .bind(lot_id)
        .bind(expected)
        .fetch_one(&mut *tx)
        .await?;
        same_round(round, e)?;
        set_counted(&mut tx, user.company_id, line_id, e.counted_quantity).await?;
    }
    let d = detail(&mut tx, &user, id).await?;
    tx.commit().await?;
    Ok(Json(d))
}

/// The counted lines that have to be counted (again) before the count can be posted: outside the
/// tolerance of the warehouse and counted only once, or more left the place since it was counted
/// than was found there.
async fn to_recount(conn: &mut PgConnection, company_id: Uuid, id: Uuid) -> AppResult<Vec<Uuid>> {
    Ok(sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "SELECT x.id FROM (
             SELECT cl.id, cl.round, now.stock AS now, base.stock, cl.counted_quantity - base.stock AS diff,
                    pl.tolerance_percent, pl.tolerance_value, pc.average_cost
             FROM inventory.count_lines cl
             JOIN inventory.counts c ON c.id = cl.count_id
             CROSS JOIN LATERAL (SELECT {LINE_STOCK} AS stock) now
             CROSS JOIN LATERAL (SELECT {LINE_BASE} AS stock) base
             LEFT JOIN inventory.count_plans pl ON pl.warehouse_id = c.warehouse_id
             LEFT JOIN inventory.product_costs pc ON pc.company_id = cl.company_id AND pc.product_id = cl.product_id
             WHERE cl.count_id = $1 AND cl.company_id = $2 AND cl.counted_quantity IS NOT NULL) x
         WHERE x.now + x.diff < 0
            OR (x.round = 1 AND (abs(x.diff) * 100 > x.tolerance_percent * x.stock
                                   OR abs(x.diff) * x.average_cost > x.tolerance_value))"
    )))
    .bind(id)
    .bind(company_id)
    .fetch_all(conn)
    .await?)
}

/// Checks what was counted so far. Lines with a difference above the tolerance of the warehouse
/// (`tolerance_percent` or `tolerance_value` of its count plan) lose their quantity and are
/// counted a second time; that second quantity stands.
#[utoipa::path(post, path = "/inventory/counts/{id}/check", tag = "inventory", params(("id" = Uuid, Path)),
    responses((status = 200, body = CountDetail), (status = 404, body = ErrorBody), (status = 409, body = ErrorBody)))]
async fn check_count(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<CountDetail>> {
    user.require(Permission::InventoryWrite)?;
    let mut tx = state.db.begin().await?;
    lock_open(&mut tx, user.company_id, id).await?;
    let again = to_recount(&mut tx, user.company_id, id).await?;
    if !again.is_empty() {
        sqlx::query(
            "UPDATE inventory.count_lines
             SET round = round + 1, first_quantity = COALESCE(first_quantity, counted_quantity),
                 counted_quantity = NULL, stock_at_count = NULL, counted_seq = NULL
             WHERE company_id = $1 AND id = ANY($2)",
        )
        .bind(user.company_id)
        .bind(&again)
        .execute(&mut *tx)
        .await?;
        audit::record(
            &mut tx,
            &user,
            "stock_count",
            id,
            "recount_asked",
            serde_json::json!({ "lines": again.len() }),
        )
        .await?;
    }
    let d = detail(&mut tx, &user, id).await?;
    tx.commit().await?;
    Ok(Json(d))
}

/// Posts the count: one adjustment move for every counted line that differs from the stock when
/// it was counted. Lines without a counted quantity are left alone. Refused while lines have to be
/// counted a second time.
#[utoipa::path(post, path = "/inventory/counts/{id}/post", tag = "inventory", params(("id" = Uuid, Path)),
    responses((status = 200, body = CountDetail), (status = 409, body = ErrorBody)))]
async fn post_count(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<CountDetail>> {
    user.require(Permission::InventoryAdmin)?;
    let mut tx = state.db.begin().await?;
    let count = lock_open(&mut tx, user.company_id, id).await?;
    let lines: Vec<CountedLine> = sqlx::query_as(
        "SELECT id, product_id, location_id, lot_id, counted_quantity FROM inventory.count_lines
         WHERE company_id = $2 AND count_id = $1 AND counted_quantity IS NOT NULL ORDER BY id",
    )
    .bind(id)
    .bind(user.company_id)
    .fetch_all(&mut *tx)
    .await?;
    let adj = virtual_location(&mut tx, user.company_id, "adjustment").await?;
    // Lock every place and its adjustment balance up front, in the order moves take them, before
    // reading any: locking line by line and then the shared adjustment balance in `post_move`
    // could deadlock with a move or another count holding them the other way round.
    let keys = lines
        .iter()
        .flat_map(|&(_, product_id, location_id, lot_id, _)| {
            [(location_id, true), (adj, false)].map(|(location_id, internal)| BalanceKey {
                product_id,
                location_id,
                lot_id,
                internal,
            })
        })
        .collect();
    lock_balances(&mut tx, user.company_id, keys).await?;
    let again = to_recount(&mut tx, user.company_id, id).await?.len() as i64 + count.recount_count;
    if again > 0 {
        return Err(AppError::Conflict(format!(
            "{again} line(s) of count {} have to be counted again before it can be posted",
            count.number
        )));
    }
    let mut posted = 0;
    for (line_id, product_id, location_id, lot_id, counted) in lines {
        // Already locked above; this reads the quantity.
        let have = lock_balance(&mut tx, user.company_id, product_id, location_id, lot_id).await?;
        // With the place locked no correction can come in between.
        let compared: Decimal = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
            "UPDATE inventory.count_lines cl SET quantity_at_post = $2, stock_at_count = {LINE_BASE}
             WHERE cl.id = $1 AND cl.company_id = $3 RETURNING cl.stock_at_count"
        )))
        .bind(line_id)
        .bind(have)
        .bind(user.company_id)
        .fetch_one(&mut *tx)
        .await?;
        let delta = counted - compared;
        if delta.is_zero() {
            continue;
        }
        let (from, to) = if delta > Decimal::ZERO {
            (adj, location_id)
        } else {
            (location_id, adj)
        };
        let mut m = NewMove::new(
            new_id(),
            &user,
            product_id,
            delta.abs(),
            from,
            to,
            "adjustment",
            "count",
        );
        m.lot_id = lot_id;
        m.reference = Some(("stock_count".into(), id));
        m.note = count.number.clone();
        let mv = post_move(&mut tx, &m).await?.into_move();
        sqlx::query("UPDATE inventory.count_lines SET adjustment_move_id = $2 WHERE id = $1")
            .bind(line_id)
            .bind(mv.id)
            .execute(&mut *tx)
            .await?;
        posted += 1;
    }
    crate::posting::post_stock_count(&mut tx, &user, id, tradocraft_core::today()).await?;
    sqlx::query("UPDATE inventory.counts SET status = 'posted', closed_by = $2, closed_at = now() WHERE id = $1")
        .bind(id)
        .bind(user.user_id)
        .execute(&mut *tx)
        .await?;
    audit::record(
        &mut tx,
        &user,
        "stock_count",
        id,
        "posted",
        serde_json::json!({ "adjustments": posted }),
    )
    .await?;
    let d = detail(&mut tx, &user, id).await?;
    tx.commit().await?;
    Ok(Json(d))
}

#[utoipa::path(post, path = "/inventory/counts/{id}/cancel", tag = "inventory", params(("id" = Uuid, Path)),
    responses((status = 200, body = CountDetail), (status = 409, body = ErrorBody)))]
async fn cancel_count(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<CountDetail>> {
    user.require(Permission::InventoryWrite)?;
    let mut tx = state.db.begin().await?;
    lock_open(&mut tx, user.company_id, id).await?;
    sqlx::query("UPDATE inventory.counts SET status = 'cancelled', closed_by = $2, closed_at = now() WHERE id = $1")
        .bind(id)
        .bind(user.user_id)
        .execute(&mut *tx)
        .await?;
    audit::record(
        &mut tx,
        &user,
        "stock_count",
        id,
        "cancelled",
        serde_json::json!({}),
    )
    .await?;
    let d = detail(&mut tx, &user, id).await?;
    tx.commit().await?;
    Ok(Json(d))
}

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(list_counts, create_count))
        .routes(routes!(get_count))
        .routes(routes!(enter_counts))
        .routes(routes!(check_count))
        .routes(routes!(post_count))
        .routes(routes!(cancel_count))
}
