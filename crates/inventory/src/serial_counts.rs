//! Counting units with a serial number at one location: scan what is there; what is missing is
//! scrapped or moved, and what was found is put there (ADR 0159).

use std::collections::BTreeSet;

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::Json;
use chrono::{DateTime, Datelike, Utc};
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

use crate::costing::lock_product_cost;
use crate::ledger::{post_move, reverse_move, virtual_location, NewMove, SerialEffect};

type ErrorBody = tradocraft_core::error::ErrorBody;

/// The `reference_type` of the moves of a serial count.
pub const SERIAL_COUNT: &str = "serial_count";

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct SerialCount {
    pub id: Uuid,
    pub number: String,
    pub location_id: Uuid,
    /// Warehouse and location code.
    pub location: String,
    /// Only the units of this product.
    pub product_id: Option<Uuid>,
    pub product_code: Option<String>,
    /// counting | posted | cancelled
    pub status: String,
    pub note: String,
    pub created_by_name: String,
    pub created_at: DateTime<Utc>,
    pub closed_at: Option<DateTime<Utc>>,
    /// Units that were scanned.
    pub found_count: i64,
    /// Units the system had at the location when the count started. Left out while the count is
    /// open, unless the reader has `inventory.admin`.
    pub expected_count: Option<i64>,
}

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct SerialCountUnit {
    pub serial_unit_id: Uuid,
    pub serial_number: String,
    pub product_id: Uuid,
    pub product_code: String,
    pub product_name: String,
    /// When it was scanned; empty for a unit that was not.
    pub found_at: Option<DateTime<Utc>>,
    pub found_by_name: Option<String>,
    /// Not scanned: `missing`, or `left` when it left the location during the count. Scanned:
    /// `here` (as it should be), `elsewhere` (the system has it at `location`), `unlocated` (in
    /// stock without a location), `scrapped` (written off before), `unavailable` (delivered, built
    /// in or on its way: nothing is posted) or `moved` (it moved after it was scanned).
    pub result: String,
    /// The status of the unit now: in_stock | built_in | delivered | installed | scrapped
    pub unit_status: String,
    /// Where the system has the unit, or had it when the count was closed.
    pub location: Option<String>,
    /// What was decided about a missing unit: scrap | move | keep
    pub action: Option<String>,
    /// Where the count moved the unit.
    pub moved_to: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct SerialCountDetail {
    pub count: SerialCount,
    /// Units that were not scanned are left out while the count is open, unless the reader has
    /// `inventory.admin`.
    pub units: Vec<SerialCountUnit>,
    /// What is expected is left out of this answer.
    pub blind: bool,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct SerialCountPage {
    pub items: Vec<SerialCount>,
    pub total: i64,
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct SerialCountParams {
    /// counting | posted | cancelled
    pub status: Option<String>,
    /// Part of the count number, or of the warehouse or location code.
    pub q: Option<String>,
    /// Page size (default 50, at most 200).
    pub limit: Option<i64>,
    /// Rows to skip, newest first.
    pub offset: Option<i64>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct SerialCountInput {
    pub location_id: Uuid,
    /// Only the units of this product.
    pub product_id: Option<Uuid>,
    #[serde(default)]
    pub note: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct SerialScan {
    pub serial_unit_id: Uuid,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum MissingAction {
    /// Write it off.
    Scrap,
    /// It is at another location.
    Move,
    /// Leave the stock as it is.
    Keep,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct MissingUnit {
    pub serial_unit_id: Uuid,
    pub action: MissingAction,
    /// Where the unit is, for `move`.
    pub location_id: Option<Uuid>,
}

/// What is approved. It has to name every unit that is missing or has to be put at the location,
/// so that nothing is posted that the approver did not see.
#[derive(Debug, Deserialize, ToSchema)]
pub struct SerialCountPosting {
    /// Every unit with the result `missing`.
    pub missing: Vec<MissingUnit>,
    /// Every unit with the result `elsewhere`, `unlocated` or `scrapped`: they are put at the
    /// location of the count.
    pub found: Vec<Uuid>,
}

const SELECT_COUNT: &str =
    "SELECT c.id, c.number, c.location_id, w.code || '/' || l.code AS location, c.product_id,
        p.code AS product_code, c.status, c.note, u.display_name AS created_by_name, c.created_at, c.closed_at,
        (SELECT count(*) FROM inventory.serial_count_units x WHERE x.count_id = c.id AND x.found_at IS NOT NULL) AS found_count,
        (SELECT count(*) FROM inventory.serial_count_units x WHERE x.count_id = c.id AND x.expected) AS expected_count
     FROM inventory.serial_counts c
     JOIN inventory.locations l ON l.id = c.location_id
     JOIN inventory.warehouses w ON w.id = l.warehouse_id
     LEFT JOIN products.products p ON p.id = c.product_id
     JOIN core.users u ON u.id = c.created_by";

/// The scrap move of a unit that can still be undone: the last thing that happened to it.
const SCRAP_MOVE: &str = "(SELECT CASE WHEN m.reason = 'scrap' AND m.reversed_of IS NULL
                     AND (m.reference_type IS NULL OR m.reference_type = 'serial_count') THEN m.id END
        FROM inventory.stock_moves m WHERE m.company_id = x.company_id AND m.serial_unit_id = x.serial_unit_id
        ORDER BY m.seq DESC LIMIT 1)";

/// The last move of a unit in the ledger. Two equal ones mean that it did not move in between, also
/// when the balances were rebuilt or the unit has no place.
fn last_move(company: &str, unit: &str) -> String {
    format!(
        "(SELECT max(lm.seq) FROM inventory.stock_moves lm
          WHERE lm.company_id = {company} AND lm.serial_unit_id = {unit})"
    )
}

/// The units of a count with their result: kept when it was closed, else as the stock is now.
fn select_units() -> String {
    let last_move = last_move("x.company_id", "x.serial_unit_id");
    format!(
        "SELECT x.serial_unit_id, s.serial_number, s.product_id, p.code AS product_code, p.name AS product_name,
                x.found_at, fu.display_name AS found_by_name, s.status AS unit_status, x.action,
                COALESCE(sw.code || '/' || sl.code, sl.kind) AS location,
                mw.code || '/' || ml.code AS moved_to,
                COALESCE(x.result, CASE
                    WHEN x.found_at IS NULL AND ss.location_id = c.location_id AND {last_move} = x.start_seq
                        THEN 'missing'
                    WHEN x.found_at IS NULL THEN 'left'
                    WHEN ss.location_id = c.location_id THEN 'here'
                    WHEN {last_move} IS DISTINCT FROM x.seen_seq OR s.status <> x.seen_status THEN 'moved'
                    WHEN sl.kind = 'internal' THEN 'elsewhere'
                    WHEN ss.location_id IS NULL AND s.status = 'in_stock' THEN 'unlocated'
                    WHEN ss.location_id IS NULL AND s.status = 'scrapped' AND {SCRAP_MOVE} IS NOT NULL
                        THEN 'scrapped'
                    ELSE 'unavailable' END) AS result
         FROM inventory.serial_count_units x
         JOIN inventory.serial_counts c ON c.id = x.count_id
         JOIN engineering.serial_units s ON s.id = x.serial_unit_id
         JOIN products.products p ON p.id = s.product_id
         LEFT JOIN inventory.serial_stock ss ON ss.serial_unit_id = x.serial_unit_id
         LEFT JOIN inventory.locations sl
             ON sl.id = CASE WHEN x.result IS NULL THEN ss.location_id ELSE x.system_location_id END
         LEFT JOIN inventory.warehouses sw ON sw.id = sl.warehouse_id
         LEFT JOIN inventory.stock_moves m ON m.id = x.move_id
         LEFT JOIN inventory.locations ml ON ml.id = m.to_location_id AND ml.kind = 'internal'
         LEFT JOIN inventory.warehouses mw ON mw.id = ml.warehouse_id
         LEFT JOIN core.users fu ON fu.id = x.found_by
         WHERE x.count_id = $1 AND x.company_id = $2 AND ($3::uuid IS NULL OR x.serial_unit_id = $3)
         ORDER BY p.code, s.product_id, s.serial_number"
    )
}

async fn load_units(
    conn: &mut PgConnection,
    company_id: Uuid,
    count_id: Uuid,
    unit: Option<Uuid>,
) -> AppResult<Vec<SerialCountUnit>> {
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(select_units()))
        .bind(count_id)
        .bind(company_id)
        .bind(unit)
        .fetch_all(conn)
        .await?)
}

/// Who may post the count sees what is expected while it is open; others count blind.
fn is_blind(count: &SerialCount, user: &CurrentUser) -> bool {
    count.status == "counting" && !user.can(Permission::InventoryAdmin)
}

async fn detail(
    conn: &mut PgConnection,
    user: &CurrentUser,
    id: Uuid,
) -> AppResult<SerialCountDetail> {
    let mut count: SerialCount = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{SELECT_COUNT} WHERE c.id = $1 AND c.company_id = $2"
    )))
    .bind(id)
    .bind(user.company_id)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or(AppError::NotFound("serial count"))?;
    let mut units = load_units(conn, user.company_id, id, None).await?;
    let blind = is_blind(&count, user);
    if blind {
        count.expected_count = None;
        units.retain(|u| u.found_at.is_some());
    }
    Ok(SerialCountDetail {
        count,
        units,
        blind,
    })
}

#[utoipa::path(get, path = "/inventory/serial-counts", tag = "inventory", params(SerialCountParams),
    responses((status = 200, body = SerialCountPage)))]
async fn list_serial_counts(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(p): Query<SerialCountParams>,
) -> AppResult<Json<SerialCountPage>> {
    user.require(Permission::InventoryRead)?;
    let filter = "WHERE c.company_id = $1 AND ($2::text IS NULL OR c.status = $2)
             AND ($3::text IS NULL OR strpos(lower(c.number), lower($3)) > 0
                  OR strpos(lower(w.code || '/' || l.code), lower($3)) > 0)";
    let needle = p.q.as_deref().map(str::trim).filter(|q| !q.is_empty());
    let mut items: Vec<SerialCount> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{SELECT_COUNT} {filter} ORDER BY c.created_at DESC, c.id DESC LIMIT $4 OFFSET $5"
    )))
    .bind(user.company_id)
    .bind(&p.status)
    .bind(needle)
    .bind(p.limit.unwrap_or(50).clamp(1, 200))
    .bind(p.offset.unwrap_or(0).max(0))
    .fetch_all(&state.db)
    .await?;
    for c in &mut items {
        if is_blind(c, &user) {
            c.expected_count = None;
        }
    }
    let total = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "SELECT count(*) FROM inventory.serial_counts c JOIN inventory.locations l ON l.id = c.location_id
         JOIN inventory.warehouses w ON w.id = l.warehouse_id {filter}"
    )))
    .bind(user.company_id)
    .bind(&p.status)
    .bind(needle)
    .fetch_one(&state.db)
    .await?;
    Ok(Json(SerialCountPage { items, total }))
}

#[utoipa::path(get, path = "/inventory/serial-counts/{id}", tag = "inventory", params(("id" = Uuid, Path)),
    responses((status = 200, body = SerialCountDetail), (status = 404, body = ErrorBody)))]
async fn get_serial_count(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<SerialCountDetail>> {
    user.require(Permission::InventoryRead)?;
    let mut conn = state.db.acquire().await?;
    Ok(Json(detail(&mut conn, &user, id).await?))
}

/// Starts a count of the units at a location, and keeps which ones the system has there.
#[utoipa::path(post, path = "/inventory/serial-counts", tag = "inventory", request_body = SerialCountInput,
    responses((status = 201, body = SerialCountDetail), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
async fn create_serial_count(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(input): Json<SerialCountInput>,
) -> AppResult<(StatusCode, Json<SerialCountDetail>)> {
    user.require(Permission::InventoryWrite)?;
    let mut tx = state.db.begin().await?;
    let place: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM inventory.locations l JOIN inventory.warehouses w ON w.id = l.warehouse_id
         WHERE l.id = $1 AND l.company_id = $2 AND l.kind = 'internal' AND l.active AND w.active)",
    )
    .bind(input.location_id)
    .bind(user.company_id)
    .fetch_one(&mut *tx)
    .await?;
    if !place {
        return Err(AppError::NotFound("location"));
    }
    if let Some(product) = input.product_id
        && get_product(&mut *tx, product).await?.tracking != "serial"
    {
        return Err(AppError::Validation(
            "only products with serial numbers are counted here".into(),
        ));
    }
    let id = new_id();
    let year = tradocraft_core::today().year();
    let n = next_number(&mut tx, user.company_id, "SNC", year).await?;
    let number = format!("SNC-{year}-{n:05}");
    sqlx::query(
        "INSERT INTO inventory.serial_counts (id, company_id, number, location_id, product_id, note, created_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7)",
    )
    .bind(id)
    .bind(user.company_id)
    .bind(&number)
    .bind(input.location_id)
    .bind(input.product_id)
    .bind(input.note.trim())
    .bind(user.user_id)
    .execute(&mut *tx)
    .await?;
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "INSERT INTO inventory.serial_count_units (count_id, serial_unit_id, company_id, expected, start_seq)
         SELECT $1, ss.serial_unit_id, ss.company_id, true, {} FROM inventory.serial_stock ss
         WHERE ss.company_id = $2 AND ss.location_id = $3 AND ($4::uuid IS NULL OR ss.product_id = $4)",
        last_move("ss.company_id", "ss.serial_unit_id")
    )))
    .bind(id)
    .bind(user.company_id)
    .bind(input.location_id)
    .bind(input.product_id)
    .execute(&mut *tx)
    .await?;
    audit::record(
        &mut tx,
        &user,
        SERIAL_COUNT,
        id,
        "created",
        serde_json::json!({ "number": number }),
    )
    .await?;
    let d = detail(&mut tx, &user, id).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(d)))
}

/// An open count, locked: shared to scan (several people at once), alone to close it.
struct Open {
    number: String,
    location_id: Uuid,
    product_id: Option<Uuid>,
}

async fn lock_open(
    conn: &mut PgConnection,
    company_id: Uuid,
    id: Uuid,
    close: bool,
) -> AppResult<Open> {
    let lock = if close { "UPDATE" } else { "SHARE" };
    let row: Option<(String, Uuid, Option<Uuid>, String)> =
        sqlx::query_as(sqlx::AssertSqlSafe(format!(
            "SELECT number, location_id, product_id, status FROM inventory.serial_counts
             WHERE id = $1 AND company_id = $2 FOR {lock}"
        )))
        .bind(id)
        .bind(company_id)
        .fetch_optional(conn)
        .await?;
    let (number, location_id, product_id, status) =
        row.ok_or(AppError::NotFound("serial count"))?;
    if status != "counting" {
        return Err(AppError::Conflict(format!("count {number} is {status}")));
    }
    Ok(Open {
        number,
        location_id,
        product_id,
    })
}

/// Records that a unit was scanned at the location. Scanning it again is harmless, and says that
/// it is there now.
#[utoipa::path(post, path = "/inventory/serial-counts/{id}/units", tag = "inventory", params(("id" = Uuid, Path)),
    request_body = SerialScan,
    responses((status = 200, body = SerialCountUnit), (status = 404, body = ErrorBody),
              (status = 409, body = ErrorBody), (status = 422, body = ErrorBody)))]
async fn scan_serial_unit(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<SerialScan>,
) -> AppResult<Json<SerialCountUnit>> {
    user.require(Permission::InventoryWrite)?;
    let mut tx = state.db.begin().await?;
    let count = lock_open(&mut tx, user.company_id, id, false).await?;
    let product: Uuid = sqlx::query_scalar(
        "SELECT product_id FROM engineering.serial_units WHERE id = $1 AND company_id = $2",
    )
    .bind(input.serial_unit_id)
    .bind(user.company_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or(AppError::NotFound("serial unit"))?;
    if count.product_id.is_some_and(|p| p != product) {
        return Err(AppError::Validation(
            "this count is for the units of another product".into(),
        ));
    }
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "INSERT INTO inventory.serial_count_units
             (count_id, serial_unit_id, company_id, expected, found_at, found_by, seen_seq, seen_status)
         SELECT $1, s.id, s.company_id, false, now(), $4, {}, s.status
         FROM engineering.serial_units s
         WHERE s.id = $2 AND s.company_id = $3
         ON CONFLICT (count_id, serial_unit_id) DO UPDATE
         SET found_at = EXCLUDED.found_at, found_by = EXCLUDED.found_by,
             seen_seq = EXCLUDED.seen_seq, seen_status = EXCLUDED.seen_status",
        last_move("s.company_id", "s.id")
    )))
    .bind(id)
    .bind(input.serial_unit_id)
    .bind(user.company_id)
    .bind(user.user_id)
    .execute(&mut *tx)
    .await?;
    let unit = load_units(&mut tx, user.company_id, id, Some(input.serial_unit_id))
        .await?
        .pop()
        .ok_or(AppError::NotFound("serial unit"))?;
    tx.commit().await?;
    Ok(Json(unit))
}

/// Takes back a scan that was a mistake.
#[utoipa::path(delete, path = "/inventory/serial-counts/{id}/units/{unit_id}", tag = "inventory",
    params(("id" = Uuid, Path), ("unit_id" = Uuid, Path)),
    responses((status = 200, body = SerialCountDetail), (status = 404, body = ErrorBody), (status = 409, body = ErrorBody)))]
async fn unscan_serial_unit(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, unit_id)): Path<(Uuid, Uuid)>,
) -> AppResult<Json<SerialCountDetail>> {
    user.require(Permission::InventoryWrite)?;
    let mut tx = state.db.begin().await?;
    lock_open(&mut tx, user.company_id, id, false).await?;
    let extra = sqlx::query(
        "DELETE FROM inventory.serial_count_units
         WHERE count_id = $1 AND serial_unit_id = $2 AND company_id = $3 AND NOT expected",
    )
    .bind(id)
    .bind(unit_id)
    .bind(user.company_id)
    .execute(&mut *tx)
    .await?;
    if extra.rows_affected() == 0 {
        sqlx::query(
            "UPDATE inventory.serial_count_units
             SET found_at = NULL, found_by = NULL, seen_seq = NULL, seen_status = NULL
             WHERE count_id = $1 AND serial_unit_id = $2 AND company_id = $3 AND expected",
        )
        .bind(id)
        .bind(unit_id)
        .bind(user.company_id)
        .execute(&mut *tx)
        .await?;
    }
    let d = detail(&mut tx, &user, id).await?;
    tx.commit().await?;
    Ok(Json(d))
}

/// Keeps the results as they are now and closes the count.
async fn close(
    conn: &mut PgConnection,
    user: &CurrentUser,
    id: Uuid,
    units: &[SerialCountUnit],
    status: &str,
) -> AppResult<()> {
    let ids: Vec<Uuid> = units.iter().map(|u| u.serial_unit_id).collect();
    let results: Vec<&str> = units.iter().map(|u| u.result.as_str()).collect();
    sqlx::query(
        "UPDATE inventory.serial_count_units x SET result = r.result,
                system_location_id = (SELECT location_id FROM inventory.serial_stock ss
                                      WHERE ss.serial_unit_id = x.serial_unit_id)
         FROM unnest($3::uuid[], $4::text[]) AS r(unit_id, result)
         WHERE x.count_id = $1 AND x.company_id = $2 AND x.serial_unit_id = r.unit_id",
    )
    .bind(id)
    .bind(user.company_id)
    .bind(ids)
    .bind(results)
    .execute(&mut *conn)
    .await?;
    sqlx::query(
        "UPDATE inventory.serial_counts SET status = $3, closed_by = $4, closed_at = now()
         WHERE id = $1 AND company_id = $2",
    )
    .bind(id)
    .bind(user.company_id)
    .bind(status)
    .bind(user.user_id)
    .execute(conn)
    .await?;
    Ok(())
}

/// Posts the moves of a count, one unit at a time.
struct Poster<'a> {
    user: &'a CurrentUser,
    count_id: Uuid,
    count: Open,
}

impl Poster<'_> {
    async fn post(
        &self,
        conn: &mut PgConnection,
        u: &SerialCountUnit,
        from: Uuid,
        to: Uuid,
        kind: &'static str,
        effect: SerialEffect,
    ) -> AppResult<Uuid> {
        let reason = if kind == "issue" { "scrap" } else { "count" };
        let mut m = NewMove::new(
            new_id(),
            self.user,
            u.product_id,
            Decimal::ONE,
            from,
            to,
            kind,
            reason,
        );
        m.serial_unit_id = Some(u.serial_unit_id);
        m.reference = Some((SERIAL_COUNT.into(), self.count_id));
        m.note = self.count.number.clone();
        m.serial_effect = effect;
        let id = post_move(&mut *conn, &m).await?.into_move().id;
        if kind != "transfer" {
            crate::posting::post_stock_move(conn, self.user, id, tradocraft_core::today()).await?;
        }
        Ok(id)
    }

    /// Where the system has the unit.
    async fn at(&self, conn: &mut PgConnection, unit: Uuid) -> AppResult<Option<Uuid>> {
        Ok(sqlx::query_scalar(
            "SELECT location_id FROM inventory.serial_stock WHERE serial_unit_id = $1 AND company_id = $2",
        )
        .bind(unit)
        .bind(self.user.company_id)
        .fetch_optional(conn)
        .await?)
    }

    /// Books a found unit at the location of the count.
    async fn put_here(&self, conn: &mut PgConnection, u: &SerialCountUnit) -> AppResult<Uuid> {
        let here = self.count.location_id;
        let mut last = None;
        if u.result == "scrapped" {
            let scrap: Uuid = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
                "SELECT {SCRAP_MOVE} FROM inventory.serial_count_units x
                 WHERE x.count_id = $1 AND x.serial_unit_id = $2 AND x.company_id = $3"
            )))
            .bind(self.count_id)
            .bind(u.serial_unit_id)
            .bind(self.user.company_id)
            .fetch_one(&mut *conn)
            .await?;
            let undo = new_id();
            reverse_move(
                &mut *conn,
                self.user,
                scrap,
                undo,
                &self.count.number,
                false,
            )
            .await?;
            crate::posting::post_reversal(
                &mut *conn,
                self.user,
                undo,
                scrap,
                tradocraft_core::today(),
            )
            .await?;
            last = Some(undo);
        }
        match self.at(&mut *conn, u.serial_unit_id).await? {
            Some(at) if at == here => {}
            Some(at) => {
                last = Some(
                    self.post(conn, u, at, here, "transfer", SerialEffect::None)
                        .await?,
                );
            }
            None => {
                let adjustment =
                    virtual_location(&mut *conn, self.user.company_id, "adjustment").await?;
                last = Some(
                    self.post(conn, u, adjustment, here, "adjustment", SerialEffect::None)
                        .await?,
                );
            }
        }
        last.ok_or_else(|| AppError::Conflict(format!("{} is there already", u.serial_number)))
    }
}

/// Posts the count: missing units are written off, moved to where they are, or left; units that
/// were found are booked at the location. The request names every one of them; when that is not
/// what the count shows now, it is refused.
#[utoipa::path(post, path = "/inventory/serial-counts/{id}/post", tag = "inventory", params(("id" = Uuid, Path)),
    request_body = SerialCountPosting,
    responses((status = 200, body = SerialCountDetail), (status = 404, body = ErrorBody),
              (status = 409, body = ErrorBody), (status = 422, body = ErrorBody)))]
async fn post_serial_count(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<SerialCountPosting>,
) -> AppResult<Json<SerialCountDetail>> {
    user.require(Permission::InventoryAdmin)?;
    let mut tx = state.db.begin().await?;
    let count = lock_open(&mut tx, user.company_id, id, true).await?;
    // Every move of a product waits for its cost row. With all of them held, in one order, the
    // results below stay true until the count is posted.
    let products: Vec<Uuid> = sqlx::query_scalar(
        "SELECT DISTINCT s.product_id FROM inventory.serial_count_units x
         JOIN engineering.serial_units s ON s.id = x.serial_unit_id
         WHERE x.count_id = $1 AND x.company_id = $2 ORDER BY s.product_id",
    )
    .bind(id)
    .bind(user.company_id)
    .fetch_all(&mut *tx)
    .await?;
    for product in products {
        lock_product_cost(&mut tx, user.company_id, product).await?;
    }
    let mut units = load_units(&mut tx, user.company_id, id, None).await?;
    let to_put =
        |u: &SerialCountUnit| matches!(u.result.as_str(), "elsewhere" | "unlocated" | "scrapped");
    let ids = |keep: &dyn Fn(&SerialCountUnit) -> bool| -> BTreeSet<Uuid> {
        units
            .iter()
            .filter(|u| keep(u))
            .map(|u| u.serial_unit_id)
            .collect()
    };
    let same = |now: BTreeSet<Uuid>, named: Vec<Uuid>| {
        named.len() == now.len() && named.into_iter().collect::<BTreeSet<_>>() == now
    };
    let missing = input.missing.iter().map(|m| m.serial_unit_id).collect();
    if !same(ids(&|u| u.result == "missing"), missing) || !same(ids(&to_put), input.found) {
        return Err(AppError::Conflict(
            "the count changed meanwhile: look at it again before you post it".into(),
        ));
    }
    let poster = Poster {
        user: &user,
        count_id: id,
        count,
    };
    // Kept before anything moves.
    close(&mut tx, &user, id, &units, "posted").await?;
    // In the order of the locks.
    units.sort_by_key(|u| (u.product_id, u.serial_unit_id));
    let (mut scrapped, mut moved, mut found) = (0, 0, 0);
    for u in &units {
        let decision = input
            .missing
            .iter()
            .find(|m| m.serial_unit_id == u.serial_unit_id);
        let here = poster.count.location_id;
        let (action, move_id) = match decision.map(|m| (m.action, m.location_id)) {
            None if to_put(u) => {
                found += 1;
                (None, Some(poster.put_here(&mut tx, u).await?))
            }
            None => continue,
            Some((MissingAction::Keep, _)) => (Some("keep"), None),
            Some((MissingAction::Scrap, _)) => {
                let scrap = virtual_location(&mut tx, user.company_id, "scrap").await?;
                scrapped += 1;
                let m = poster
                    .post(&mut tx, u, here, scrap, "issue", SerialEffect::Scrap)
                    .await?;
                (Some("scrap"), Some(m))
            }
            Some((MissingAction::Move, to)) => {
                let to = to.filter(|to| *to != here).ok_or_else(|| {
                    AppError::Validation(format!("choose another location for {}", u.serial_number))
                })?;
                moved += 1;
                let m = poster
                    .post(&mut tx, u, here, to, "transfer", SerialEffect::None)
                    .await?;
                (Some("move"), Some(m))
            }
        };
        sqlx::query(
            "UPDATE inventory.serial_count_units SET action = $4, move_id = $5
             WHERE count_id = $1 AND serial_unit_id = $2 AND company_id = $3",
        )
        .bind(id)
        .bind(u.serial_unit_id)
        .bind(user.company_id)
        .bind(action)
        .bind(move_id)
        .execute(&mut *tx)
        .await?;
    }
    audit::record(
        &mut tx,
        &user,
        SERIAL_COUNT,
        id,
        "posted",
        serde_json::json!({ "scrapped": scrapped, "moved": moved, "found": found }),
    )
    .await?;
    let d = detail(&mut tx, &user, id).await?;
    tx.commit().await?;
    Ok(Json(d))
}

/// Closes the count without changing any stock.
#[utoipa::path(post, path = "/inventory/serial-counts/{id}/cancel", tag = "inventory", params(("id" = Uuid, Path)),
    responses((status = 200, body = SerialCountDetail), (status = 404, body = ErrorBody), (status = 409, body = ErrorBody)))]
async fn cancel_serial_count(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<SerialCountDetail>> {
    user.require(Permission::InventoryWrite)?;
    let mut tx = state.db.begin().await?;
    lock_open(&mut tx, user.company_id, id, true).await?;
    let units = load_units(&mut tx, user.company_id, id, None).await?;
    close(&mut tx, &user, id, &units, "cancelled").await?;
    audit::record(
        &mut tx,
        &user,
        SERIAL_COUNT,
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
        .routes(routes!(list_serial_counts, create_serial_count))
        .routes(routes!(get_serial_count))
        .routes(routes!(scan_serial_unit))
        .routes(routes!(unscan_serial_unit))
        .routes(routes!(post_serial_count))
        .routes(routes!(cancel_serial_count))
}
