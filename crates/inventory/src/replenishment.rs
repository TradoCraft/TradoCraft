//! Filling picking locations from storage (ADR 0156): how much of a product a picking location
//! should hold, what is below that now, where the goods come from, and the move that brings them.
//!
//! Like put-away, the work to do is not kept: the list follows from the stock at that moment.

use std::collections::HashMap;

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::Json;
use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgConnection};
use tradocraft_core::{audit, new_id, AppError, AppResult, AppState, CurrentUser, Permission};
use tradocraft_products::get_product;
use utoipa::{IntoParams, ToSchema};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use uuid::Uuid;

use crate::ledger::{post_move, NewMove, StockMove};
use crate::put_away::{check_room, lock_target, places, require_warehouse, Content, Place, Size};

type ErrorBody = tradocraft_core::error::ErrorBody;

/// The reason of a move that fills a picking location.
pub const REPLENISHMENT: &str = "replenishment";

// ---------------------------------------------------------------------------------------------
// The list
// ---------------------------------------------------------------------------------------------

#[derive(Debug, Deserialize, IntoParams)]
pub struct ReplenishmentParams {
    pub warehouse_id: Uuid,
}

#[derive(Debug, Clone, Serialize, FromRow, ToSchema)]
pub struct ReplenishmentUnit {
    pub id: Uuid,
    pub serial_number: String,
}

/// Goods to take from one storage location.
#[derive(Debug, Serialize, ToSchema)]
pub struct ReplenishmentProposal {
    pub location_id: Uuid,
    /// `WAREHOUSE/LOCATION`
    pub location: String,
    pub lot_id: Option<Uuid>,
    pub lot_number: Option<String>,
    pub expiry_date: Option<NaiveDate>,
    #[schema(value_type = String)]
    pub quantity: Decimal,
    /// The units that stand there, of a product with serial numbers; any of them will do.
    pub serial_units: Vec<ReplenishmentUnit>,
}

/// A picking location that holds less of a product than its minimum.
#[derive(Debug, Serialize, ToSchema)]
pub struct ReplenishmentLine {
    pub level_id: Uuid,
    pub product_id: Uuid,
    pub product_code: String,
    pub product_name: String,
    pub unit: String,
    /// none | serial | lot
    pub tracking: String,
    /// The picking location to fill.
    pub location_id: Uuid,
    /// `WAREHOUSE/LOCATION`
    pub location: String,
    #[schema(value_type = String)]
    pub on_hand: Decimal,
    #[schema(value_type = String)]
    pub min_quantity: Decimal,
    #[schema(value_type = String)]
    pub max_quantity: Decimal,
    /// What brings it to the maximum.
    #[schema(value_type = String)]
    pub quantity: Decimal,
    /// Where that comes from. Less than `quantity`, or nothing, when storage does not have it or
    /// it does not fit.
    pub proposals: Vec<ReplenishmentProposal>,
    /// There is more in storage, but it does not fit in the location.
    pub no_room: bool,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ReplenishmentList {
    pub warehouse_id: Uuid,
    /// Whether any location of the warehouse has levels.
    pub has_levels: bool,
    pub lines: Vec<ReplenishmentLine>,
}

/// Free stock of a product in storage.
#[derive(Debug, Clone, FromRow)]
struct Source {
    product_id: Uuid,
    location_id: Uuid,
    location: String,
    lot_id: Option<Uuid>,
    lot_number: Option<String>,
    expiry_date: Option<NaiveDate>,
    free: Decimal,
}

/// Takes `wanted` of a product from the sources, in their order, as far as it fits in the place:
/// `(index of the source, quantity)`, and whether goods stay behind because they do not fit. What
/// is taken is gone for the next location.
fn fill(
    place: &mut Place,
    sources: &mut [Source],
    product_id: Uuid,
    size: Size,
    wanted: Decimal,
) -> (Vec<(usize, Decimal)>, bool) {
    // Whole pieces stay whole; what is wanted or lies there in parts can be divided.
    let whole = wanted.fract().is_zero()
        && sources
            .iter()
            .all(|s| s.product_id != product_id || s.free.fract().is_zero());
    let mut left = wanted;
    let mut no_room = false;
    let mut out = Vec::new();
    for (i, s) in sources.iter_mut().enumerate() {
        if left <= Decimal::ZERO {
            break;
        }
        if s.product_id != product_id || s.free <= Decimal::ZERO {
            continue;
        }
        let ask = left.min(s.free);
        let mut take = match place.room(product_id, s.lot_id, size) {
            Ok(room) => room.map_or(ask, |r| r.min(ask)),
            Err(_) => Decimal::ZERO,
        };
        if take < ask {
            no_room = true;
            if whole {
                take = take.trunc();
            }
        }
        if take <= Decimal::ZERO {
            continue;
        }
        s.free -= take;
        left -= take;
        place.contents.push(Content {
            product_id,
            lot_id: s.lot_id,
            quantity: take,
            size,
        });
        out.push((i, take));
    }
    (out, no_room && left > Decimal::ZERO)
}

/// The picking locations of a warehouse that are below their minimum, and what fills them.
#[utoipa::path(get, path = "/inventory/replenishment", tag = "inventory", params(ReplenishmentParams),
    responses((status = 200, body = ReplenishmentList), (status = 404, body = ErrorBody)))]
async fn replenishment_list(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(p): Query<ReplenishmentParams>,
) -> AppResult<Json<ReplenishmentList>> {
    user.require(Permission::InventoryRead)?;
    #[derive(FromRow)]
    struct Row {
        level_id: Uuid,
        product_id: Uuid,
        product_code: String,
        product_name: String,
        unit: String,
        tracking: String,
        weight_g: Option<i32>,
        length_mm: Option<i32>,
        width_mm: Option<i32>,
        height_mm: Option<i32>,
        location_id: Uuid,
        location: String,
        on_hand: Decimal,
        min_quantity: Decimal,
        max_quantity: Decimal,
    }
    // One moment for everything that is read.
    let mut tx = state.db.begin().await?;
    sqlx::query("SET TRANSACTION ISOLATION LEVEL REPEATABLE READ, READ ONLY")
        .execute(&mut *tx)
        .await?;
    require_warehouse(&mut tx, user.company_id, p.warehouse_id).await?;
    let has_levels: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM inventory.replenishment_levels v
                          JOIN inventory.locations l ON l.id = v.location_id
                         WHERE v.company_id = $1 AND l.warehouse_id = $2)",
    )
    .bind(user.company_id)
    .bind(p.warehouse_id)
    .fetch_one(&mut *tx)
    .await?;
    // Where the product has run out first, then in walking order.
    let rows: Vec<Row> = sqlx::query_as(
        "SELECT v.id AS level_id, v.product_id, p.code AS product_code, p.name AS product_name, p.unit,
                p.tracking, p.weight_g, p.length_mm, p.width_mm, p.height_mm, l.id AS location_id,
                w.code || '/' || l.code AS location, stock.on_hand, v.min_quantity, v.max_quantity
           FROM inventory.replenishment_levels v
           JOIN inventory.locations l ON l.id = v.location_id AND l.active AND l.purpose = 'picking'
           JOIN inventory.warehouses w ON w.id = l.warehouse_id AND w.active
           JOIN products.products p ON p.id = v.product_id
           CROSS JOIN LATERAL (
                SELECT COALESCE(sum(b.quantity), 0) AS on_hand FROM inventory.stock_balances b
                 WHERE b.company_id = v.company_id AND b.location_id = v.location_id
                   AND b.product_id = v.product_id) stock
          WHERE v.company_id = $1 AND l.warehouse_id = $2 AND stock.on_hand < v.min_quantity
          ORDER BY stock.on_hand > 0, NULLIF(l.pick_sequence, 0) NULLS LAST, l.code, p.code",
    )
    .bind(user.company_id)
    .bind(p.warehouse_id)
    .fetch_all(&mut *tx)
    .await?;
    let products: Vec<Uuid> = rows.iter().map(|r| r.product_id).collect();
    // As orders take stock: what expires first goes first, and lots that cannot be used stay where they are.
    let mut sources: Vec<Source> = sqlx::query_as(
        "SELECT b.product_id, b.location_id, w.code || '/' || l.code AS location, b.lot_id, lot.lot_number,
                lot.expiry_date, b.quantity - COALESCE((
                    SELECT sum(r.quantity) FROM inventory.reservations r
                     WHERE r.company_id = b.company_id AND r.product_id = b.product_id
                       AND r.location_id = b.location_id AND r.lot_id IS NOT DISTINCT FROM b.lot_id
                       AND r.status = 'active'), 0) AS free
           FROM inventory.stock_balances b
           JOIN inventory.locations l ON l.id = b.location_id AND l.active AND l.purpose = 'storage'
           JOIN inventory.warehouses w ON w.id = l.warehouse_id
           LEFT JOIN inventory.lots lot ON lot.id = b.lot_id
          WHERE b.company_id = $1 AND l.warehouse_id = $2 AND b.product_id = ANY($3) AND b.quantity > 0
            AND lot.status IS DISTINCT FROM 'quarantine' AND lot.status IS DISTINCT FROM 'blocked'
            AND (lot.expiry_date IS NULL OR lot.expiry_date >= current_date)
          ORDER BY lot.expiry_date NULLS LAST, NULLIF(l.pick_sequence, 0) NULLS LAST, l.code, lot.lot_number, b.lot_id",
    )
    .bind(user.company_id)
    .bind(p.warehouse_id)
    .bind(&products)
    .fetch_all(&mut *tx)
    .await?;
    let serial: Vec<(Uuid, Uuid, Uuid, String)> = sqlx::query_as(
        "SELECT s.location_id, u.product_id, u.id, u.serial_number
           FROM inventory.serial_stock s
           JOIN inventory.locations l ON l.id = s.location_id AND l.purpose = 'storage'
           JOIN engineering.serial_units u ON u.id = s.serial_unit_id
          WHERE s.company_id = $1 AND l.warehouse_id = $2 AND u.product_id = ANY($3)
          ORDER BY u.serial_number",
    )
    .bind(user.company_id)
    .bind(p.warehouse_id)
    .bind(&products)
    .fetch_all(&mut *tx)
    .await?;
    let mut units: HashMap<(Uuid, Uuid), Vec<ReplenishmentUnit>> = HashMap::new();
    for (location, product, id, serial_number) in serial {
        units
            .entry((location, product))
            .or_default()
            .push(ReplenishmentUnit { id, serial_number });
    }
    let mut to_fill: HashMap<Uuid, Place> =
        places(&mut tx, user.company_id, p.warehouse_id, None, &["picking"])
            .await?
            .into_iter()
            .map(|p| (p.id, p))
            .collect();
    tx.commit().await?;

    let mut lines = Vec::new();
    for r in rows {
        let Some(place) = to_fill.get_mut(&r.location_id) else {
            continue;
        };
        let quantity = r.max_quantity - r.on_hand;
        let size = Size::new(r.weight_g, r.length_mm, r.width_mm, r.height_mm);
        let (taken, no_room) = fill(place, &mut sources, r.product_id, size, quantity);
        let proposals = taken
            .into_iter()
            .map(|(i, quantity)| {
                let s = &sources[i];
                ReplenishmentProposal {
                    location_id: s.location_id,
                    location: s.location.clone(),
                    lot_id: s.lot_id,
                    lot_number: s.lot_number.clone(),
                    expiry_date: s.expiry_date,
                    quantity,
                    serial_units: units
                        .get(&(s.location_id, r.product_id))
                        .cloned()
                        .unwrap_or_default(),
                }
            })
            .collect();
        lines.push(ReplenishmentLine {
            level_id: r.level_id,
            product_id: r.product_id,
            product_code: r.product_code,
            product_name: r.product_name,
            unit: r.unit,
            tracking: r.tracking,
            location_id: r.location_id,
            location: r.location,
            on_hand: r.on_hand,
            min_quantity: r.min_quantity,
            max_quantity: r.max_quantity,
            quantity,
            proposals,
            no_room,
        });
    }
    Ok(Json(ReplenishmentList {
        warehouse_id: p.warehouse_id,
        has_levels,
        lines,
    }))
}

// ---------------------------------------------------------------------------------------------
// The move
// ---------------------------------------------------------------------------------------------

#[derive(Debug, Deserialize, ToSchema)]
pub struct ReplenishmentInput {
    /// Chosen by the client; a retry with the same id changes nothing.
    pub id: Uuid,
    pub product_id: Uuid,
    /// A storage location.
    pub from_location_id: Uuid,
    /// A picking location of the same warehouse.
    pub to_location_id: Uuid,
    /// In the stock unit of the product. It may bring the location over the maximum of its level (a
    /// box is not opened), but not over what fits in it.
    #[schema(value_type = String, example = "10")]
    pub quantity: Decimal,
    pub lot_id: Option<Uuid>,
    pub serial_unit_id: Option<Uuid>,
}

/// Brings goods from storage to a picking location.
#[utoipa::path(post, path = "/inventory/replenishment", tag = "inventory", request_body = ReplenishmentInput,
    responses((status = 201, body = StockMove), (status = 200, body = StockMove, description = "Retry of a move that was already posted"),
              (status = 404, body = ErrorBody), (status = 409, body = ErrorBody, description = "Not enough stock, or it does not fit in the location"),
              (status = 422, body = ErrorBody)))]
async fn replenish(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(input): Json<ReplenishmentInput>,
) -> AppResult<(StatusCode, Json<StockMove>)> {
    user.require(Permission::InventoryWrite)?;
    let mut tx = state.db.begin().await?;
    lock_target(&mut tx, input.to_location_id).await?;
    let known: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM inventory.stock_moves WHERE id = $1 AND company_id = $2)",
    )
    .bind(input.id)
    .bind(user.company_id)
    .fetch_one(&mut *tx)
    .await?;
    // A retry gets the move that was posted, however the locations are now.
    if !known {
        check_replenishment(&mut tx, user.company_id, &input).await?;
    }
    let mut m = NewMove::new(
        input.id,
        &user,
        input.product_id,
        input.quantity,
        input.from_location_id,
        input.to_location_id,
        "transfer",
        REPLENISHMENT,
    );
    m.lot_id = input.lot_id;
    m.serial_unit_id = input.serial_unit_id;
    m.respect_reservations = true;
    let (status, posted) = match post_move(&mut tx, &m).await? {
        crate::Posted::Created(m) => (StatusCode::CREATED, m),
        crate::Posted::Replayed(m) => (StatusCode::OK, m),
    };
    tx.commit().await?;
    Ok((status, Json(posted.for_user(&user))))
}

async fn check_replenishment(
    conn: &mut PgConnection,
    company_id: Uuid,
    input: &ReplenishmentInput,
) -> AppResult<()> {
    // Held until the move is posted, so that neither gets another purpose meanwhile.
    sqlx::query(
        "SELECT id FROM inventory.locations
          WHERE company_id = $1 AND id = ANY($2) ORDER BY id FOR SHARE",
    )
    .bind(company_id)
    .bind([input.from_location_id, input.to_location_id])
    .fetch_all(&mut *conn)
    .await?;
    let from: Option<(Uuid, String, String)> = sqlx::query_as(
        "SELECT l.warehouse_id, l.purpose, w.code || '/' || l.code
           FROM inventory.locations l JOIN inventory.warehouses w ON w.id = l.warehouse_id
          WHERE l.id = $1 AND l.company_id = $2",
    )
    .bind(input.from_location_id)
    .bind(company_id)
    .fetch_optional(&mut *conn)
    .await?;
    let (warehouse_id, purpose, label) = from.ok_or(AppError::NotFound("location"))?;
    if purpose != "storage" {
        return Err(AppError::Validation(format!(
            "{label} is not a storage location"
        )));
    }
    let place = places(
        &mut *conn,
        company_id,
        warehouse_id,
        Some(input.to_location_id),
        &["picking"],
    )
    .await?
    .pop()
    .ok_or_else(|| {
        AppError::Validation("goods go to an active picking location of the same warehouse".into())
    })?;
    check_room(conn, &place, input.product_id, input.lot_id, input.quantity).await
}

// ---------------------------------------------------------------------------------------------
// Levels
// ---------------------------------------------------------------------------------------------

/// How much of a product a picking location should hold.
#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct ReplenishmentLevel {
    pub id: Uuid,
    pub warehouse_id: Uuid,
    pub location_id: Uuid,
    /// `WAREHOUSE/LOCATION`
    pub location: String,
    pub product_id: Uuid,
    pub product_code: String,
    pub product_name: String,
    pub unit: String,
    #[schema(value_type = String)]
    pub min_quantity: Decimal,
    #[schema(value_type = String)]
    pub max_quantity: Decimal,
}

/// One per product and location.
#[derive(Debug, Deserialize, ToSchema)]
pub struct ReplenishmentLevelInput {
    /// A picking location.
    pub location_id: Uuid,
    pub product_id: Uuid,
    /// Below this the location is filled, in the stock unit of the product.
    #[schema(value_type = String, example = "10")]
    pub min_quantity: Decimal,
    /// Up to this; at least the minimum.
    #[schema(value_type = String, example = "40")]
    pub max_quantity: Decimal,
}

const SELECT_LEVEL: &str =
    "SELECT v.id, l.warehouse_id, v.location_id, w.code || '/' || l.code AS location, v.product_id,
            p.code AS product_code, p.name AS product_name, p.unit, v.min_quantity, v.max_quantity
       FROM inventory.replenishment_levels v
       JOIN inventory.locations l ON l.id = v.location_id
       JOIN inventory.warehouses w ON w.id = l.warehouse_id
       JOIN products.products p ON p.id = v.product_id
      WHERE v.company_id = $1";

async fn load_level(
    conn: &mut PgConnection,
    company_id: Uuid,
    id: Uuid,
) -> AppResult<ReplenishmentLevel> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!("{SELECT_LEVEL} AND v.id = $2")))
        .bind(company_id)
        .bind(id)
        .fetch_optional(conn)
        .await?
        .ok_or(AppError::NotFound("replenishment level"))
}

/// The levels of the picking locations of a warehouse, in walking order.
#[utoipa::path(get, path = "/inventory/replenishment/levels", tag = "inventory", params(ReplenishmentParams),
    responses((status = 200, body = Vec<ReplenishmentLevel>), (status = 404, body = ErrorBody)))]
async fn list_replenishment_levels(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(p): Query<ReplenishmentParams>,
) -> AppResult<Json<Vec<ReplenishmentLevel>>> {
    user.require(Permission::InventoryRead)?;
    let mut conn = state.db.acquire().await?;
    require_warehouse(&mut conn, user.company_id, p.warehouse_id).await?;
    let levels = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{SELECT_LEVEL} AND l.warehouse_id = $2
         ORDER BY NULLIF(l.pick_sequence, 0) NULLS LAST, l.code, p.code"
    )))
    .bind(user.company_id)
    .bind(p.warehouse_id)
    .fetch_all(&mut *conn)
    .await?;
    Ok(Json(levels))
}

/// Checks a level; `id` is the one that is changed.
async fn check_level(
    conn: &mut PgConnection,
    company_id: Uuid,
    id: Option<Uuid>,
    input: &ReplenishmentLevelInput,
) -> AppResult<()> {
    let invalid = |m: &str| Err(AppError::Validation(m.into()));
    if input.min_quantity <= Decimal::ZERO {
        return invalid("the minimum must be greater than 0");
    }
    if input.max_quantity < input.min_quantity {
        return invalid("the maximum must be at least the minimum");
    }
    if [input.min_quantity, input.max_quantity]
        .iter()
        .any(|q| q.round_dp(4) != *q)
    {
        return invalid("quantity has at most 4 decimals");
    }
    if input.max_quantity >= Decimal::from(100_000_000_000_000_i64) {
        return invalid("quantity is too large: at most 14 integer digits");
    }
    let product = get_product(&mut *conn, input.product_id).await?;
    if product.product_type == "service" {
        return invalid("a service is not stocked");
    }
    if product.tracking == "serial"
        && !(input.min_quantity.fract().is_zero() && input.max_quantity.fract().is_zero())
    {
        return invalid("a product with serial numbers is counted in whole units");
    }
    // Locked, so that the location cannot get another purpose meanwhile.
    let purpose: Option<String> = sqlx::query_scalar(
        "SELECT purpose FROM inventory.locations
          WHERE id = $1 AND company_id = $2 AND warehouse_id IS NOT NULL FOR SHARE",
    )
    .bind(input.location_id)
    .bind(company_id)
    .fetch_optional(&mut *conn)
    .await?;
    match purpose.as_deref() {
        None => return Err(AppError::NotFound("location")),
        Some("picking") => {}
        Some(_) => return invalid("only a picking location is filled from storage"),
    }
    let taken: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM inventory.replenishment_levels
          WHERE company_id = $1 AND location_id = $2 AND product_id = $3 AND id IS DISTINCT FROM $4)",
    )
    .bind(company_id)
    .bind(input.location_id)
    .bind(input.product_id)
    .bind(id)
    .fetch_one(&mut *conn)
    .await?;
    if taken {
        return Err(AppError::Conflict(format!(
            "{} already has levels at this location",
            product.code
        )));
    }
    Ok(())
}

#[utoipa::path(post, path = "/inventory/replenishment/levels", tag = "inventory", request_body = ReplenishmentLevelInput,
    responses((status = 201, body = ReplenishmentLevel), (status = 404, body = ErrorBody),
              (status = 409, body = ErrorBody), (status = 422, body = ErrorBody)))]
async fn create_replenishment_level(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(input): Json<ReplenishmentLevelInput>,
) -> AppResult<(StatusCode, Json<ReplenishmentLevel>)> {
    user.require(Permission::InventoryAdmin)?;
    let mut tx = state.db.begin().await?;
    check_level(&mut tx, user.company_id, None, &input).await?;
    let id = new_id();
    sqlx::query(
        "INSERT INTO inventory.replenishment_levels (id, company_id, location_id, product_id, min_quantity, max_quantity)
         VALUES ($1, $2, $3, $4, $5, $6)",
    )
    .bind(id)
    .bind(user.company_id)
    .bind(input.location_id)
    .bind(input.product_id)
    .bind(input.min_quantity)
    .bind(input.max_quantity)
    .execute(&mut *tx)
    .await?;
    let level = load_level(&mut tx, user.company_id, id).await?;
    audit::record(
        &mut tx,
        &user,
        "replenishment_level",
        id,
        "created",
        serde_json::json!(level),
    )
    .await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(level)))
}

#[utoipa::path(put, path = "/inventory/replenishment/levels/{id}", tag = "inventory", params(("id" = Uuid, Path)),
    request_body = ReplenishmentLevelInput,
    responses((status = 200, body = ReplenishmentLevel), (status = 404, body = ErrorBody),
              (status = 409, body = ErrorBody), (status = 422, body = ErrorBody)))]
async fn update_replenishment_level(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<ReplenishmentLevelInput>,
) -> AppResult<Json<ReplenishmentLevel>> {
    user.require(Permission::InventoryAdmin)?;
    let mut tx = state.db.begin().await?;
    let before = load_level(&mut tx, user.company_id, id).await?;
    check_level(&mut tx, user.company_id, Some(id), &input).await?;
    sqlx::query(
        "UPDATE inventory.replenishment_levels
            SET location_id = $3, product_id = $4, min_quantity = $5, max_quantity = $6
          WHERE id = $1 AND company_id = $2",
    )
    .bind(id)
    .bind(user.company_id)
    .bind(input.location_id)
    .bind(input.product_id)
    .bind(input.min_quantity)
    .bind(input.max_quantity)
    .execute(&mut *tx)
    .await?;
    let level = load_level(&mut tx, user.company_id, id).await?;
    audit::record(
        &mut tx,
        &user,
        "replenishment_level",
        id,
        "updated",
        serde_json::json!({ "before": before, "after": level }),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(level))
}

#[utoipa::path(delete, path = "/inventory/replenishment/levels/{id}", tag = "inventory", params(("id" = Uuid, Path)),
    responses((status = 204), (status = 404, body = ErrorBody)))]
async fn delete_replenishment_level(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> AppResult<StatusCode> {
    user.require(Permission::InventoryAdmin)?;
    let mut tx = state.db.begin().await?;
    let level = load_level(&mut tx, user.company_id, id).await?;
    sqlx::query("DELETE FROM inventory.replenishment_levels WHERE id = $1 AND company_id = $2")
        .bind(id)
        .bind(user.company_id)
        .execute(&mut *tx)
        .await?;
    audit::record(
        &mut tx,
        &user,
        "replenishment_level",
        id,
        "deleted",
        serde_json::json!(level),
    )
    .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(replenishment_list, replenish))
        .routes(routes!(
            list_replenishment_levels,
            create_replenishment_level
        ))
        .routes(routes!(
            update_replenishment_level,
            delete_replenishment_level
        ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    const BOLT: Uuid = Uuid::from_u128(1);
    const LOT_A: Uuid = Uuid::from_u128(2);
    const LOT_B: Uuid = Uuid::from_u128(3);

    fn place() -> Place {
        Place {
            id: Uuid::from_u128(100),
            label: "WH/P".into(),
            zone: String::new(),
            pick_sequence: 0,
            max_quantity: None,
            max_weight_kg: None,
            max_volume_m3: None,
            mixed_products: true,
            mixed_lots: true,
            contents: Vec::new(),
        }
    }

    fn source(product_id: Uuid, lot_id: Option<Uuid>, free: Decimal) -> Source {
        Source {
            product_id,
            location_id: Uuid::from_u128(200),
            location: "WH/S".into(),
            lot_id,
            lot_number: None,
            expiry_date: None,
            free,
        }
    }

    #[test]
    fn sources_are_emptied_in_order_and_are_gone_for_the_next_location() {
        let other = Uuid::from_u128(9);
        let mut sources = [
            source(other, None, dec!(50)),
            source(BOLT, None, dec!(4)),
            source(BOLT, None, dec!(10)),
        ];
        let size = Size::default();
        let out = fill(&mut place(), &mut sources, BOLT, size, dec!(9));
        assert_eq!(out, (vec![(1, dec!(4)), (2, dec!(5))], false));
        let out = fill(&mut place(), &mut sources, BOLT, size, dec!(9));
        assert_eq!(out, (vec![(2, dec!(5))], false));
        let out = fill(&mut place(), &mut sources, BOLT, size, dec!(9));
        assert_eq!(out, (vec![], false));
    }

    #[test]
    fn what_does_not_fit_stays_in_storage() {
        let mut p = place();
        p.max_weight_kg = Some(dec!(10));
        let size = Size::new(Some(1500), None, None, None);
        let mut sources = [source(BOLT, None, dec!(20))];
        let out = fill(&mut p, &mut sources, BOLT, size, dec!(9));
        assert_eq!(out, (vec![(0, dec!(6))], true));
        assert_eq!(sources[0].free, dec!(14));

        // What can be divided fills the room there is, also when a part happens to be whole.
        let mut p = place();
        p.max_quantity = Some(dec!(1.25));
        let mut sources = [source(BOLT, None, dec!(0.5)), source(BOLT, None, dec!(10))];
        let out = fill(&mut p, &mut sources, BOLT, Size::default(), dec!(1.5));
        assert_eq!(out, (vec![(0, dec!(0.5)), (1, dec!(0.75))], true));

        // One lot at a time: the second lot does not go with the first.
        let mut p = place();
        p.mixed_lots = false;
        let mut sources = [
            source(BOLT, Some(LOT_A), dec!(3)),
            source(BOLT, Some(LOT_B), dec!(20)),
            source(BOLT, Some(LOT_A), dec!(2)),
        ];
        let out = fill(&mut p, &mut sources, BOLT, Size::default(), dec!(9));
        assert_eq!(out, (vec![(0, dec!(3)), (2, dec!(2))], true));
    }
}
