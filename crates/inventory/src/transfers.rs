//! Transfers between warehouses in two steps (ADR 0155). A transfer is prepared as a draft; sending
//! it moves its goods to the virtual location `transit`, where they stay until they are received in
//! the other warehouse, returned to the one they came from, or written off as lost.
//!
//! Goods in transit are still the company's: they keep their value in the stock and the average
//! cost, but nobody can sell or use them until they arrive.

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

use crate::ledger::{post_move, virtual_location, NewMove};

type ErrorBody = tradocraft_core::error::ErrorBody;

/// Reference type of the stock moves of a transfer.
pub const WAREHOUSE_TRANSFER: &str = "warehouse_transfer";

const MAX_LINES: usize = 500;

#[derive(Debug, Clone, Serialize, FromRow, ToSchema)]
pub struct WarehouseTransfer {
    pub id: Uuid,
    pub number: String,
    pub from_warehouse_id: Uuid,
    pub from_warehouse_code: String,
    pub from_warehouse_name: String,
    pub to_warehouse_id: Uuid,
    pub to_warehouse_code: String,
    pub to_warehouse_name: String,
    /// draft | in_transit | done | cancelled
    pub status: String,
    /// When the goods should arrive.
    pub expected_on: Option<NaiveDate>,
    pub note: String,
    pub created_by_name: String,
    pub created_at: DateTime<Utc>,
    pub sent_by_name: Option<String>,
    pub sent_at: Option<DateTime<Utc>>,
    pub closed_at: Option<DateTime<Utc>>,
    pub line_count: i64,
    /// Lines of which something is still on its way.
    pub open_line_count: i64,
    /// Goes up with every change; sent along when a draft is changed or sent.
    pub version: i64,
}

#[derive(Debug, Clone, Serialize, FromRow, ToSchema)]
pub struct WarehouseTransferLine {
    pub id: Uuid,
    pub product_id: Uuid,
    pub product_code: String,
    pub product_name: String,
    pub unit: String,
    /// none | lot | serial
    pub tracking: String,
    pub from_location_id: Uuid,
    pub from_location: String,
    pub lot_id: Option<Uuid>,
    pub lot_number: Option<String>,
    pub expiry_date: Option<NaiveDate>,
    pub serial_unit_id: Option<Uuid>,
    pub serial_number: Option<String>,
    /// In the stock unit; once the transfer is sent, what was sent.
    #[schema(value_type = String)]
    pub quantity: Decimal,
    #[schema(value_type = String)]
    pub received_quantity: Decimal,
    /// Went back to the warehouse it came from.
    #[schema(value_type = String)]
    pub returned_quantity: Decimal,
    /// Written off: it never arrived.
    #[schema(value_type = String)]
    pub lost_quantity: Decimal,
    /// Still on its way; 0 for a draft.
    #[schema(value_type = String)]
    pub open_quantity: Decimal,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct WarehouseTransferDetail {
    pub transfer: WarehouseTransfer,
    pub lines: Vec<WarehouseTransferLine>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct WarehouseTransferPage {
    pub items: Vec<WarehouseTransfer>,
    pub total: i64,
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct WarehouseTransferParams {
    /// draft | in_transit | done | cancelled
    pub status: Option<String>,
    /// From or to this warehouse.
    pub warehouse_id: Option<Uuid>,
    /// Part of the number or of the note.
    pub q: Option<String>,
    /// Page size (default 50, at most 200).
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Deserialize, ToSchema)]
pub struct WarehouseTransferLineInput {
    pub product_id: Uuid,
    /// Where the goods are taken, in the warehouse they leave.
    pub from_location_id: Uuid,
    pub lot_id: Option<Uuid>,
    pub serial_unit_id: Option<Uuid>,
    /// In the stock unit of the product.
    #[schema(value_type = String, example = "2")]
    pub quantity: Decimal,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct WarehouseTransferInput {
    pub from_warehouse_id: Uuid,
    pub to_warehouse_id: Uuid,
    #[serde(default, deserialize_with = "tradocraft_core::serde_util::opt_date")]
    pub expected_on: Option<NaiveDate>,
    #[serde(default)]
    pub note: String,
    pub lines: Vec<WarehouseTransferLineInput>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct NewWarehouseTransfer {
    /// Chosen by the client; a retry with the same id makes no second transfer.
    pub id: Uuid,
    #[serde(flatten)]
    pub transfer: WarehouseTransferInput,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct WarehouseTransferChange {
    /// The version the change was made on. When the draft has another one by now, it is refused.
    pub version: i64,
    #[serde(flatten)]
    pub transfer: WarehouseTransferInput,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct WarehouseTransferSend {
    /// The version that is sent. When the draft has another one by now, it is refused.
    pub version: i64,
}

/// Goods of one line that arrive or go back.
#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct TransferArrival {
    /// Chosen by the client for the stock move; a retry with the same id books nothing twice.
    pub id: Uuid,
    pub line_id: Uuid,
    #[schema(value_type = String, example = "2")]
    pub quantity: Decimal,
    /// Where the goods are put: in the warehouse they go to, or for a return in the one they left.
    pub location_id: Uuid,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct TransferArrivals {
    pub entries: Vec<TransferArrival>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct TransferLoss {
    /// Chosen by the client for the stock move.
    pub id: Uuid,
    pub line_id: Uuid,
    #[schema(value_type = String, example = "1")]
    pub quantity: Decimal,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct TransferLosses {
    pub entries: Vec<TransferLoss>,
    /// What happened; required.
    pub note: String,
}

const SELECT_TRANSFER: &str = "SELECT t.id, t.number, t.from_warehouse_id, fw.code AS from_warehouse_code,
        fw.name AS from_warehouse_name, t.to_warehouse_id, tw.code AS to_warehouse_code,
        tw.name AS to_warehouse_name, t.status, t.expected_on, t.note, u.display_name AS created_by_name,
        t.created_at, s.display_name AS sent_by_name, t.sent_at, t.closed_at, t.version,
        (SELECT count(*) FROM inventory.transfer_lines l WHERE l.transfer_id = t.id) AS line_count,
        (SELECT count(*) FROM inventory.transfer_lines l WHERE l.transfer_id = t.id AND t.status = 'in_transit'
            AND l.received_quantity + l.returned_quantity + l.lost_quantity < l.quantity) AS open_line_count
     FROM inventory.transfers t
     JOIN inventory.warehouses fw ON fw.id = t.from_warehouse_id
     JOIN inventory.warehouses tw ON tw.id = t.to_warehouse_id
     JOIN core.users u ON u.id = t.created_by
     LEFT JOIN core.users s ON s.id = t.sent_by";

async fn detail(
    conn: &mut PgConnection,
    company_id: Uuid,
    id: Uuid,
) -> AppResult<WarehouseTransferDetail> {
    let transfer = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{SELECT_TRANSFER} WHERE t.company_id = $1 AND t.id = $2"
    )))
    .bind(company_id)
    .bind(id)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or(AppError::NotFound("transfer"))?;
    let lines = sqlx::query_as(
        "SELECT l.id, l.product_id, p.code AS product_code, p.name AS product_name, p.unit, p.tracking,
                l.from_location_id, w.code || '/' || loc.code AS from_location, l.lot_id, lot.lot_number,
                lot.expiry_date, l.serial_unit_id, su.serial_number, l.quantity, l.received_quantity,
                l.returned_quantity, l.lost_quantity,
                CASE WHEN t.status = 'in_transit'
                     THEN l.quantity - l.received_quantity - l.returned_quantity - l.lost_quantity
                     ELSE 0 END AS open_quantity
           FROM inventory.transfer_lines l
           JOIN inventory.transfers t ON t.id = l.transfer_id
           JOIN products.products p ON p.id = l.product_id
           JOIN inventory.locations loc ON loc.id = l.from_location_id
           JOIN inventory.warehouses w ON w.id = loc.warehouse_id
           LEFT JOIN inventory.lots lot ON lot.id = l.lot_id
           LEFT JOIN engineering.serial_units su ON su.id = l.serial_unit_id
          WHERE l.company_id = $1 AND l.transfer_id = $2
          ORDER BY l.position",
    )
    .bind(company_id)
    .bind(id)
    .fetch_all(conn)
    .await?;
    Ok(WarehouseTransferDetail { transfer, lines })
}

/// A transfer locked for a change.
#[derive(FromRow)]
struct Locked {
    number: String,
    version: i64,
    status: String,
    from_warehouse_id: Uuid,
    to_warehouse_id: Uuid,
}

async fn lock_transfer(conn: &mut PgConnection, company_id: Uuid, id: Uuid) -> AppResult<Locked> {
    sqlx::query_as(
        "SELECT number, version, status, from_warehouse_id, to_warehouse_id FROM inventory.transfers
          WHERE company_id = $1 AND id = $2 FOR UPDATE",
    )
    .bind(company_id)
    .bind(id)
    .fetch_optional(conn)
    .await?
    .ok_or(AppError::NotFound("transfer"))
}

/// The transfers, newest first: with `status=in_transit` what is on its way.
#[utoipa::path(get, path = "/inventory/warehouse-transfers", tag = "inventory", params(WarehouseTransferParams),
    responses((status = 200, body = WarehouseTransferPage)))]
async fn list_warehouse_transfers(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(p): Query<WarehouseTransferParams>,
) -> AppResult<Json<WarehouseTransferPage>> {
    user.require(Permission::InventoryRead)?;
    let filter = "WHERE t.company_id = $1 AND ($2::text IS NULL OR t.status = $2)
             AND ($3::uuid IS NULL OR t.from_warehouse_id = $3 OR t.to_warehouse_id = $3)
             AND ($4::text IS NULL OR strpos(lower(t.number), lower($4)) > 0
                  OR strpos(lower(t.note), lower($4)) > 0)";
    let needle = p.q.as_deref().map(str::trim).filter(|q| !q.is_empty());
    let items = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{SELECT_TRANSFER} {filter} ORDER BY t.created_at DESC, t.id DESC LIMIT $5 OFFSET $6"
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
        "SELECT count(*) FROM inventory.transfers t {filter}"
    )))
    .bind(user.company_id)
    .bind(&p.status)
    .bind(p.warehouse_id)
    .bind(needle)
    .fetch_one(&state.db)
    .await?;
    Ok(Json(WarehouseTransferPage { items, total }))
}

#[utoipa::path(get, path = "/inventory/warehouse-transfers/{id}", tag = "inventory", params(("id" = Uuid, Path)),
    responses((status = 200, body = WarehouseTransferDetail), (status = 404, body = ErrorBody)))]
async fn get_warehouse_transfer(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<WarehouseTransferDetail>> {
    user.require(Permission::InventoryRead)?;
    let mut conn = state.db.acquire().await?;
    Ok(Json(detail(&mut conn, user.company_id, id).await?))
}

/// Both warehouses, held until the transfer is saved or sent: deactivating one waits, and then
/// sees what is on its way.
async fn check_warehouses(
    conn: &mut PgConnection,
    company_id: Uuid,
    from: Uuid,
    to: Uuid,
) -> AppResult<()> {
    if from == to {
        return Err(AppError::Validation(
            "a transfer goes to another warehouse; move stock inside a warehouse directly".into(),
        ));
    }
    let found: Vec<(String, bool)> = sqlx::query_as(
        "SELECT code, active FROM inventory.warehouses WHERE company_id = $1 AND id = ANY($2)
          ORDER BY id FOR SHARE",
    )
    .bind(company_id)
    .bind(vec![from, to])
    .fetch_all(conn)
    .await?;
    if found.len() != 2 {
        return Err(AppError::NotFound("warehouse"));
    }
    if let Some((code, _)) = found.iter().find(|w| !w.1) {
        return Err(AppError::Validation(format!(
            "warehouse {code} is inactive"
        )));
    }
    Ok(())
}

fn check_quantity(quantity: Decimal) -> AppResult<()> {
    if quantity <= Decimal::ZERO {
        return Err(AppError::Validation(
            "quantity must be greater than 0".into(),
        ));
    }
    if quantity.round_dp(4) != quantity {
        return Err(AppError::Validation(
            "quantity has at most 4 decimals".into(),
        ));
    }
    if quantity >= Decimal::from(100_000_000_000_000_i64) {
        return Err(AppError::Validation(
            "quantity is too large: at most 14 integer digits".into(),
        ));
    }
    Ok(())
}

/// Checks a transfer as it is prepared. Whether the stock is there is only known when it is sent.
async fn check_input(
    conn: &mut PgConnection,
    company_id: Uuid,
    input: &WarehouseTransferInput,
) -> AppResult<()> {
    check_warehouses(
        &mut *conn,
        company_id,
        input.from_warehouse_id,
        input.to_warehouse_id,
    )
    .await?;
    if input.lines.len() > MAX_LINES {
        return Err(AppError::Validation(format!(
            "a transfer has at most {MAX_LINES} lines"
        )));
    }
    let mut units = std::collections::HashSet::new();
    for l in &input.lines {
        check_quantity(l.quantity)?;
        let product = get_product(&mut *conn, l.product_id).await?;
        if product.product_type == "service" {
            return Err(AppError::Validation(format!(
                "{} is a service and is not stocked",
                product.code
            )));
        }
        let here: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM inventory.locations
                             WHERE id = $1 AND company_id = $2 AND warehouse_id = $3)",
        )
        .bind(l.from_location_id)
        .bind(company_id)
        .bind(input.from_warehouse_id)
        .fetch_one(&mut *conn)
        .await?;
        if !here {
            return Err(AppError::NotFound("location"));
        }
        match (product.tracking.as_str(), l.lot_id, l.serial_unit_id) {
            ("lot", Some(lot), None) => {
                let known: bool = sqlx::query_scalar(
                    "SELECT EXISTS (SELECT 1 FROM inventory.lots
                                     WHERE id = $1 AND company_id = $2 AND product_id = $3)",
                )
                .bind(lot)
                .bind(company_id)
                .bind(l.product_id)
                .fetch_one(&mut *conn)
                .await?;
                if !known {
                    return Err(AppError::NotFound("lot"));
                }
            }
            ("serial", None, Some(unit)) => {
                if l.quantity != Decimal::ONE {
                    return Err(AppError::Validation(
                        "a serial unit is moved one at a time, without a lot".into(),
                    ));
                }
                if !units.insert(unit) {
                    return Err(AppError::Validation(format!(
                        "a serial unit of {} is on the transfer twice",
                        product.code
                    )));
                }
                let known: bool = sqlx::query_scalar(
                    "SELECT EXISTS (SELECT 1 FROM engineering.serial_units
                                     WHERE id = $1 AND company_id = $2 AND product_id = $3)",
                )
                .bind(unit)
                .bind(company_id)
                .bind(l.product_id)
                .fetch_one(&mut *conn)
                .await?;
                if !known {
                    return Err(AppError::NotFound("serial unit"));
                }
            }
            ("lot", None, _) => {
                return Err(AppError::Validation(format!(
                    "{} needs a lot",
                    product.code
                )))
            }
            ("serial", _, None) => {
                return Err(AppError::Validation(format!(
                    "{} needs a serial unit",
                    product.code
                )))
            }
            (_, None, None) => {}
            _ => {
                return Err(AppError::Validation(format!(
                    "the lot or serial unit does not go with the tracking of {}",
                    product.code
                )))
            }
        }
    }
    Ok(())
}

async fn store_lines(
    conn: &mut PgConnection,
    company_id: Uuid,
    transfer_id: Uuid,
    lines: &[WarehouseTransferLineInput],
) -> AppResult<()> {
    for (position, l) in lines.iter().enumerate() {
        sqlx::query(
            "INSERT INTO inventory.transfer_lines (id, company_id, transfer_id, position, product_id,
                 from_location_id, lot_id, serial_unit_id, quantity)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
        )
        .bind(new_id())
        .bind(company_id)
        .bind(transfer_id)
        .bind(position as i32)
        .bind(l.product_id)
        .bind(l.from_location_id)
        .bind(l.lot_id)
        .bind(l.serial_unit_id)
        .bind(l.quantity)
        .execute(&mut *conn)
        .await?;
    }
    Ok(())
}

/// Whether a transfer is what `input` asks for (a retry whose first answer was lost).
fn same_content(d: &WarehouseTransferDetail, input: &WarehouseTransferInput) -> bool {
    d.transfer.from_warehouse_id == input.from_warehouse_id
        && d.transfer.to_warehouse_id == input.to_warehouse_id
        && d.transfer.expected_on == input.expected_on
        && d.transfer.note == input.note.trim()
        && d.lines.len() == input.lines.len()
        && d.lines.iter().zip(&input.lines).all(|(a, b)| {
            a.product_id == b.product_id
                && a.from_location_id == b.from_location_id
                && a.lot_id == b.lot_id
                && a.serial_unit_id == b.serial_unit_id
                && a.quantity == b.quantity
        })
}

/// Prepares a transfer to another warehouse. Nothing moves until it is sent.
#[utoipa::path(post, path = "/inventory/warehouse-transfers", tag = "inventory", request_body = NewWarehouseTransfer,
    responses((status = 201, body = WarehouseTransferDetail),
              (status = 200, body = WarehouseTransferDetail, description = "Retry of a transfer that was already made"),
              (status = 404, body = ErrorBody), (status = 409, body = ErrorBody), (status = 422, body = ErrorBody)))]
async fn create_warehouse_transfer(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(body): Json<NewWarehouseTransfer>,
) -> AppResult<(StatusCode, Json<WarehouseTransferDetail>)> {
    user.require(Permission::InventoryWrite)?;
    let input = &body.transfer;
    let mut tx = state.db.begin().await?;
    // Two requests with the same id take turns.
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1, 0))")
        .bind(format!("{WAREHOUSE_TRANSFER}:{}", body.id))
        .execute(&mut *tx)
        .await?;
    let owner: Option<Uuid> =
        sqlx::query_scalar("SELECT company_id FROM inventory.transfers WHERE id = $1")
            .bind(body.id)
            .fetch_optional(&mut *tx)
            .await?;
    if let Some(owner) = owner {
        if owner == user.company_id {
            let d = detail(&mut tx, user.company_id, body.id).await?;
            if same_content(&d, input) {
                return Ok((StatusCode::OK, Json(d)));
            }
        }
        return Err(AppError::Conflict(
            "this id was already used for a different transfer; choose a new id".into(),
        ));
    }
    check_input(&mut tx, user.company_id, input).await?;
    let year = tradocraft_core::today().year();
    let n = next_number(&mut tx, user.company_id, "TR", year).await?;
    let number = format!("TR-{year}-{n:05}");
    sqlx::query(
        "INSERT INTO inventory.transfers (id, company_id, number, from_warehouse_id, to_warehouse_id,
             expected_on, note, created_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
    )
    .bind(body.id)
    .bind(user.company_id)
    .bind(&number)
    .bind(input.from_warehouse_id)
    .bind(input.to_warehouse_id)
    .bind(input.expected_on)
    .bind(input.note.trim())
    .bind(user.user_id)
    .execute(&mut *tx)
    .await?;
    store_lines(&mut tx, user.company_id, body.id, &input.lines).await?;
    audit::record(
        &mut tx,
        &user,
        WAREHOUSE_TRANSFER,
        body.id,
        "created",
        serde_json::json!({ "number": number, "lines": input.lines.len() }),
    )
    .await?;
    let d = detail(&mut tx, user.company_id, body.id).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(d)))
}

/// Changes a draft: the lines given replace the ones it had.
#[utoipa::path(put, path = "/inventory/warehouse-transfers/{id}", tag = "inventory", params(("id" = Uuid, Path)),
    request_body = WarehouseTransferChange,
    responses((status = 200, body = WarehouseTransferDetail), (status = 404, body = ErrorBody),
              (status = 409, body = ErrorBody), (status = 422, body = ErrorBody)))]
async fn update_warehouse_transfer(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(body): Json<WarehouseTransferChange>,
) -> AppResult<Json<WarehouseTransferDetail>> {
    user.require(Permission::InventoryWrite)?;
    let mut tx = state.db.begin().await?;
    let t = lock_transfer(&mut tx, user.company_id, id).await?;
    require_draft(&t)?;
    let input = body.transfer;
    if t.version != body.version {
        // A retry whose first answer was lost has nothing left to do.
        let d = detail(&mut tx, user.company_id, id).await?;
        if same_content(&d, &input) {
            return Ok(Json(d));
        }
        return Err(changed_meanwhile(&t));
    }
    check_input(&mut tx, user.company_id, &input).await?;
    sqlx::query(
        "UPDATE inventory.transfers SET from_warehouse_id = $3, to_warehouse_id = $4, expected_on = $5, note = $6,
                version = version + 1
          WHERE company_id = $1 AND id = $2",
    )
    .bind(user.company_id)
    .bind(id)
    .bind(input.from_warehouse_id)
    .bind(input.to_warehouse_id)
    .bind(input.expected_on)
    .bind(input.note.trim())
    .execute(&mut *tx)
    .await?;
    sqlx::query("DELETE FROM inventory.transfer_lines WHERE company_id = $1 AND transfer_id = $2")
        .bind(user.company_id)
        .bind(id)
        .execute(&mut *tx)
        .await?;
    store_lines(&mut tx, user.company_id, id, &input.lines).await?;
    audit::record(
        &mut tx,
        &user,
        WAREHOUSE_TRANSFER,
        id,
        "updated",
        serde_json::json!({ "lines": input.lines.len() }),
    )
    .await?;
    let d = detail(&mut tx, user.company_id, id).await?;
    tx.commit().await?;
    Ok(Json(d))
}

fn changed_meanwhile(t: &Locked) -> AppError {
    AppError::Conflict(format!(
        "{} was changed in the meantime; look at it again first",
        t.number
    ))
}

fn require_draft(t: &Locked) -> AppResult<()> {
    match t.status.as_str() {
        "draft" => Ok(()),
        "cancelled" => Err(AppError::Conflict(format!("{} was cancelled", t.number))),
        _ => Err(AppError::Conflict(format!("{} was already sent", t.number))),
    }
}

/// Cancels a draft. Goods that were sent come back with a return.
#[utoipa::path(post, path = "/inventory/warehouse-transfers/{id}/cancel", tag = "inventory", params(("id" = Uuid, Path)),
    responses((status = 200, body = WarehouseTransferDetail), (status = 404, body = ErrorBody), (status = 409, body = ErrorBody)))]
async fn cancel_warehouse_transfer(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<WarehouseTransferDetail>> {
    user.require(Permission::InventoryWrite)?;
    let mut tx = state.db.begin().await?;
    let t = lock_transfer(&mut tx, user.company_id, id).await?;
    if t.status != "cancelled" {
        require_draft(&t)?;
        sqlx::query(
            "UPDATE inventory.transfers SET status = 'cancelled', version = version + 1, closed_at = now(), closed_by = $3
              WHERE company_id = $1 AND id = $2",
        )
        .bind(user.company_id)
        .bind(id)
        .bind(user.user_id)
        .execute(&mut *tx)
        .await?;
        audit::record(
            &mut tx,
            &user,
            WAREHOUSE_TRANSFER,
            id,
            "cancelled",
            serde_json::json!({}),
        )
        .await?;
    }
    let d = detail(&mut tx, user.company_id, id).await?;
    tx.commit().await?;
    Ok(Json(d))
}

#[derive(FromRow)]
struct Line {
    id: Uuid,
    product_id: Uuid,
    from_location_id: Uuid,
    lot_id: Option<Uuid>,
    serial_unit_id: Option<Uuid>,
    quantity: Decimal,
}

/// The lines in the order their moves are booked: by product, as every document that moves several
/// products does best (see `ledger::lock_balances`).
async fn lines_by_product(
    conn: &mut PgConnection,
    company_id: Uuid,
    id: Uuid,
) -> AppResult<Vec<Line>> {
    Ok(sqlx::query_as(
        "SELECT id, product_id, from_location_id, lot_id, serial_unit_id, quantity
           FROM inventory.transfer_lines WHERE company_id = $1 AND transfer_id = $2
          ORDER BY product_id, position",
    )
    .bind(company_id)
    .bind(id)
    .fetch_all(conn)
    .await?)
}

async fn record_move(
    conn: &mut PgConnection,
    company_id: Uuid,
    move_id: Uuid,
    line_id: Uuid,
    step: &str,
) -> AppResult<()> {
    sqlx::query(
        "INSERT INTO inventory.transfer_moves (move_id, company_id, transfer_line_id, step)
         VALUES ($1, $2, $3, $4)",
    )
    .bind(move_id)
    .bind(company_id)
    .bind(line_id)
    .bind(step)
    .execute(conn)
    .await?;
    Ok(())
}

/// Sends a draft: all its goods leave their locations, or none do. Sending again what was sent
/// changes nothing.
#[utoipa::path(post, path = "/inventory/warehouse-transfers/{id}/send", tag = "inventory", params(("id" = Uuid, Path)),
    request_body = WarehouseTransferSend,
    responses((status = 200, body = WarehouseTransferDetail), (status = 404, body = ErrorBody),
              (status = 409, body = ErrorBody), (status = 422, body = ErrorBody)))]
async fn send_warehouse_transfer(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(body): Json<WarehouseTransferSend>,
) -> AppResult<Json<WarehouseTransferDetail>> {
    user.require(Permission::InventoryWrite)?;
    let mut tx = state.db.begin().await?;
    let t = lock_transfer(&mut tx, user.company_id, id).await?;
    if !matches!(t.status.as_str(), "in_transit" | "done") {
        require_draft(&t)?;
        if t.version != body.version {
            return Err(changed_meanwhile(&t));
        }
        check_warehouses(
            &mut tx,
            user.company_id,
            t.from_warehouse_id,
            t.to_warehouse_id,
        )
        .await?;
        let lines = lines_by_product(&mut tx, user.company_id, id).await?;
        if lines.is_empty() {
            return Err(AppError::Validation("the transfer has no lines".into()));
        }
        let transit = virtual_location(&mut tx, user.company_id, "transit").await?;
        for l in &lines {
            let mut m = NewMove::new(
                new_id(),
                &user,
                l.product_id,
                l.quantity,
                l.from_location_id,
                transit,
                "transfer",
                "transfer_sent",
            );
            m.lot_id = l.lot_id;
            m.serial_unit_id = l.serial_unit_id;
            m.reference = Some((WAREHOUSE_TRANSFER.into(), id));
            m.note = t.number.clone();
            m.respect_reservations = true;
            let posted = post_move(&mut tx, &m).await?.into_move();
            record_move(&mut tx, user.company_id, posted.id, l.id, "sent").await?;
        }
        sqlx::query(
            "UPDATE inventory.transfers SET status = 'in_transit', sent_at = now(), sent_by = $3,
                    version = version + 1
              WHERE company_id = $1 AND id = $2",
        )
        .bind(user.company_id)
        .bind(id)
        .bind(user.user_id)
        .execute(&mut *tx)
        .await?;
        audit::record(
            &mut tx,
            &user,
            WAREHOUSE_TRANSFER,
            id,
            "sent",
            serde_json::json!({ "lines": lines.len() }),
        )
        .await?;
    }
    let d = detail(&mut tx, user.company_id, id).await?;
    tx.commit().await?;
    Ok(Json(d))
}

/// What happens to goods in transit.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Step {
    Receive,
    Return,
    WriteOff,
}

impl Step {
    /// As kept in `transfer_moves`.
    fn name(self) -> &'static str {
        match self {
            Step::Receive => "received",
            Step::Return => "returned",
            Step::WriteOff => "lost",
        }
    }

    fn reason(self) -> &'static str {
        match self {
            Step::Receive => "transfer_received",
            Step::Return => "transfer_returned",
            Step::WriteOff => "transit_loss",
        }
    }

    /// Adds `$4` to the quantity of the step when that much is still on its way.
    fn tally(self) -> &'static str {
        match self {
            Step::Receive => {
                "UPDATE inventory.transfer_lines SET received_quantity = received_quantity + $4
                  WHERE company_id = $1 AND transfer_id = $2 AND id = $3
                    AND received_quantity + returned_quantity + lost_quantity + $4 <= quantity"
            }
            Step::Return => {
                "UPDATE inventory.transfer_lines SET returned_quantity = returned_quantity + $4
                  WHERE company_id = $1 AND transfer_id = $2 AND id = $3
                    AND received_quantity + returned_quantity + lost_quantity + $4 <= quantity"
            }
            Step::WriteOff => {
                "UPDATE inventory.transfer_lines SET lost_quantity = lost_quantity + $4
                  WHERE company_id = $1 AND transfer_id = $2 AND id = $3
                    AND received_quantity + returned_quantity + lost_quantity + $4 <= quantity"
            }
        }
    }
}

/// Takes goods out of transit: every entry, or none. An entry that was booked before (a retry) is
/// left alone, also when the transfer is done by now.
async fn settle(
    state: &AppState,
    user: &CurrentUser,
    id: Uuid,
    step: Step,
    entries: Vec<TransferArrival>,
    note: &str,
) -> AppResult<WarehouseTransferDetail> {
    let company = user.company_id;
    if entries.is_empty() {
        return Err(AppError::Validation("there is nothing to book".into()));
    }
    if entries.len() > MAX_LINES {
        return Err(AppError::Validation(format!(
            "at most {MAX_LINES} entries at a time"
        )));
    }
    for e in &entries {
        check_quantity(e.quantity)?;
    }
    let mut tx = state.db.begin().await?;
    let t = lock_transfer(&mut tx, company, id).await?;
    let lines = lines_by_product(&mut tx, company, id).await?;
    let transit = virtual_location(&mut tx, company, "transit").await?;
    // In the order of the lines, so that the products are locked in one order.
    let mut booked = Vec::new();
    for e in entries {
        let line = lines
            .iter()
            .position(|l| l.id == e.line_id)
            .ok_or(AppError::NotFound("transfer line"))?;
        booked.push((line, e));
    }
    booked.sort_by_key(|(line, _)| *line);
    let move_note = if note.is_empty() {
        t.number.clone()
    } else {
        format!("{}: {note}", t.number)
    };
    let mut count = 0;
    let mut losses = Vec::new();
    for (line, e) in &booked {
        let l = &lines[*line];
        let earlier: Option<(Uuid, String, Decimal, Uuid, String)> = sqlx::query_as(
            "SELECT tm.transfer_line_id, tm.step, m.quantity, m.to_location_id, m.note
               FROM inventory.transfer_moves tm
               JOIN inventory.stock_moves m ON m.id = tm.move_id
              WHERE tm.company_id = $1 AND tm.move_id = $2",
        )
        .bind(company)
        .bind(e.id)
        .fetch_optional(&mut *tx)
        .await?;
        if let Some((line_id, kind, quantity, location, noted)) = earlier {
            if line_id == l.id
                && kind == step.name()
                && quantity == e.quantity
                && location == e.location_id
                && noted == move_note
            {
                continue;
            }
            return Err(AppError::Conflict(format!(
                "the move id {} was already used for a different move; choose a new id for a new move",
                e.id
            )));
        }
        match t.status.as_str() {
            "in_transit" => {}
            "done" => {
                return Err(AppError::Conflict(format!(
                    "nothing of {} is on its way any more",
                    t.number
                )))
            }
            _ => return Err(AppError::Conflict(format!("{} was not sent", t.number))),
        }
        let tallied = sqlx::query(step.tally())
            .bind(company)
            .bind(id)
            .bind(l.id)
            .bind(e.quantity)
            .execute(&mut *tx)
            .await?;
        if tallied.rows_affected() == 0 {
            let (code, open): (String, Decimal) = sqlx::query_as(
                "SELECT p.code, l.quantity - l.received_quantity - l.returned_quantity - l.lost_quantity
                   FROM inventory.transfer_lines l JOIN products.products p ON p.id = l.product_id
                  WHERE l.company_id = $1 AND l.id = $2",
            )
            .bind(company)
            .bind(l.id)
            .fetch_one(&mut *tx)
            .await?;
            return Err(AppError::Conflict(format!(
                "only {} of {code} is still on its way",
                open.normalize()
            )));
        }
        let warehouse = match step {
            Step::Receive => Some(t.to_warehouse_id),
            Step::Return => Some(t.from_warehouse_id),
            Step::WriteOff => None,
        };
        if let Some(warehouse) = warehouse {
            let there: bool = sqlx::query_scalar(
                "SELECT EXISTS (SELECT 1 FROM inventory.locations
                                 WHERE id = $1 AND company_id = $2 AND warehouse_id = $3)",
            )
            .bind(e.location_id)
            .bind(company)
            .bind(warehouse)
            .fetch_one(&mut *tx)
            .await?;
            if !there {
                return Err(AppError::Validation(
                    if step == Step::Receive {
                        "the goods are received in a location of the warehouse they were sent to"
                    } else {
                        "the goods go back to a location of the warehouse they came from"
                    }
                    .into(),
                ));
            }
        }
        let mut m = NewMove::new(
            e.id,
            user,
            l.product_id,
            e.quantity,
            transit,
            e.location_id,
            if step == Step::WriteOff {
                "adjustment"
            } else {
                "transfer"
            },
            step.reason(),
        );
        m.lot_id = l.lot_id;
        m.serial_unit_id = l.serial_unit_id;
        m.reference = Some((WAREHOUSE_TRANSFER.into(), id));
        m.note = move_note.clone();
        let posted = post_move(&mut tx, &m).await?.into_move();
        record_move(&mut tx, company, posted.id, l.id, step.name()).await?;
        if step == Step::WriteOff {
            losses.push(posted.id);
        }
        count += 1;
    }
    // Posting takes the number of the journal, which others wait for: after all products are locked.
    for m in losses {
        crate::posting::post_stock_move(&mut tx, user, m, tradocraft_core::today()).await?;
    }
    if count > 0 {
        sqlx::query(
            "UPDATE inventory.transfers SET version = version + 1 WHERE company_id = $1 AND id = $2",
        )
        .bind(company)
        .bind(id)
        .execute(&mut *tx)
        .await?;
        let done = sqlx::query(
            "UPDATE inventory.transfers t SET status = 'done', closed_at = now(), closed_by = $3
              WHERE t.company_id = $1 AND t.id = $2
                AND NOT EXISTS (SELECT 1 FROM inventory.transfer_lines l
                                 WHERE l.company_id = t.company_id AND l.transfer_id = t.id
                                   AND l.received_quantity + l.returned_quantity + l.lost_quantity < l.quantity)",
        )
        .bind(company)
        .bind(id)
        .bind(user.user_id)
        .execute(&mut *tx)
        .await?;
        audit::record(
            &mut tx,
            user,
            WAREHOUSE_TRANSFER,
            id,
            step.name(),
            serde_json::json!({ "entries": count, "done": done.rows_affected() > 0, "note": note }),
        )
        .await?;
    }
    let d = detail(&mut tx, company, id).await?;
    tx.commit().await?;
    Ok(d)
}

/// Receives goods that were on their way, all or a part; the rest stays in transit.
#[utoipa::path(post, path = "/inventory/warehouse-transfers/{id}/receive", tag = "inventory", params(("id" = Uuid, Path)),
    request_body = TransferArrivals,
    responses((status = 200, body = WarehouseTransferDetail), (status = 404, body = ErrorBody),
              (status = 409, body = ErrorBody), (status = 422, body = ErrorBody)))]
async fn receive_warehouse_transfer(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<TransferArrivals>,
) -> AppResult<Json<WarehouseTransferDetail>> {
    user.require(Permission::InventoryWrite)?;
    Ok(Json(
        settle(&state, &user, id, Step::Receive, input.entries, "").await?,
    ))
}

/// Puts goods that were on their way back in the warehouse they came from.
#[utoipa::path(post, path = "/inventory/warehouse-transfers/{id}/return", tag = "inventory", params(("id" = Uuid, Path)),
    request_body = TransferArrivals,
    responses((status = 200, body = WarehouseTransferDetail), (status = 404, body = ErrorBody),
              (status = 409, body = ErrorBody), (status = 422, body = ErrorBody)))]
async fn return_warehouse_transfer(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<TransferArrivals>,
) -> AppResult<Json<WarehouseTransferDetail>> {
    user.require(Permission::InventoryWrite)?;
    Ok(Json(
        settle(&state, &user, id, Step::Return, input.entries, "").await?,
    ))
}

/// Writes off goods that never arrived, as a stock correction with its cost.
#[utoipa::path(post, path = "/inventory/warehouse-transfers/{id}/write-off", tag = "inventory", params(("id" = Uuid, Path)),
    request_body = TransferLosses,
    responses((status = 200, body = WarehouseTransferDetail), (status = 404, body = ErrorBody),
              (status = 409, body = ErrorBody), (status = 422, body = ErrorBody)))]
async fn write_off_warehouse_transfer(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<TransferLosses>,
) -> AppResult<Json<WarehouseTransferDetail>> {
    user.require(Permission::InventoryAdmin)?;
    let note = input.note.trim();
    if note.is_empty() {
        return Err(AppError::Validation("a reason (note) is required".into()));
    }
    let adjustment = {
        let mut conn = state.db.acquire().await?;
        virtual_location(&mut conn, user.company_id, "adjustment").await?
    };
    let entries = input
        .entries
        .into_iter()
        .map(|e| TransferArrival {
            id: e.id,
            line_id: e.line_id,
            quantity: e.quantity,
            location_id: adjustment,
        })
        .collect();
    Ok(Json(
        settle(&state, &user, id, Step::WriteOff, entries, note).await?,
    ))
}

/// Whether goods are on their way to or from a warehouse.
pub(crate) async fn in_transit_for(
    conn: &mut PgConnection,
    company_id: Uuid,
    warehouse_id: Uuid,
) -> AppResult<bool> {
    Ok(sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM inventory.transfers
                         WHERE company_id = $1 AND status = 'in_transit'
                           AND (from_warehouse_id = $2 OR to_warehouse_id = $2))",
    )
    .bind(company_id)
    .bind(warehouse_id)
    .fetch_one(conn)
    .await?)
}

/// Whether goods that were taken from a location are on their way: they can still come back to it.
pub(crate) async fn in_transit_from(
    conn: &mut PgConnection,
    company_id: Uuid,
    location_id: Uuid,
) -> AppResult<bool> {
    Ok(sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM inventory.transfer_lines l
                          JOIN inventory.transfers t ON t.id = l.transfer_id
                         WHERE l.company_id = $1 AND t.status = 'in_transit' AND l.from_location_id = $2
                           AND l.received_quantity + l.returned_quantity + l.lost_quantity < l.quantity)",
    )
    .bind(company_id)
    .bind(location_id)
    .fetch_one(conn)
    .await?)
}

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(list_warehouse_transfers, create_warehouse_transfer))
        .routes(routes!(get_warehouse_transfer, update_warehouse_transfer))
        .routes(routes!(send_warehouse_transfer))
        .routes(routes!(cancel_warehouse_transfer))
        .routes(routes!(receive_warehouse_transfer))
        .routes(routes!(return_warehouse_transfer))
        .routes(routes!(write_off_warehouse_transfer))
}
