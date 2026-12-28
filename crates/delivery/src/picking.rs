//! Pick lists (ADR 0144): the picks of several planned delivery notes, walked once through the
//! warehouse and confirmed by scanning.
//!
//! * A pick list does not decide what is delivered: it takes the lines the delivery notes already
//!   have (proposed from the reservations, ADR 0035), and confirming a pick updates those lines.
//!   Shipping stays with the delivery note.
//! * A list is for one warehouse, and for one zone when it was made for one. Lines are in walking
//!   order: the pick sequence of the location, then its code.
//! * A line of a delivery note is on one list at a time, and is picked once.
//! * Less than asked is a short pick with a reason. The rest is looked for at other places
//!   (`reallocate`) or left for a later delivery of the order (`back_order`).

use std::collections::BTreeMap;

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::Json;
use chrono::{DateTime, Datelike, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgConnection};
use tradocraft_core::{
    audit, new_id, numbering, AppError, AppResult, AppState, CurrentUser, Permission,
};
use tradocraft_inventory::lots::lot_problem;
use tradocraft_inventory::reservations::{
    held_by, line_reservation, reallocate, serial_location, Found, MissingAt, ReserveTarget,
    SALES_ORDER_LINE,
};
use utoipa::{IntoParams, ToSchema};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use uuid::Uuid;

use crate::notes::{booked, check_deliverable, lock_note, planned_at, NoteRow, DELIVERABLE};

type ErrorBody = tradocraft_core::error::ErrorBody;

/// The most delivery notes in one wave.
const MAX_NOTES: usize = 200;

/// Why less was picked than asked.
const SHORT_REASONS: [&str; 4] = ["not_found", "too_few", "damaged", "other"];

/// The status of a pick for the reader: a line still open on a delivery note that will not go
/// out any more (it, or its order, was cancelled) reads as cancelled.
const LINE_STATUS: &str =
    "CASE WHEN l.status = 'open' AND (n.status <> 'planned' OR o.status = 'cancelled')
                 THEN 'cancelled' ELSE l.status END";

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct PickCandidate {
    pub delivery_note_id: Uuid,
    pub delivery_note_number: String,
    pub order_number: String,
    pub customer_name: String,
    pub planned_date: Option<NaiveDate>,
    pub carrier: String,
    /// Lines (within the filter) that still have to be put on a pick list.
    pub line_count: i64,
    /// The zones those lines are in; an empty string for locations without a zone.
    pub zones: Vec<String>,
    /// The codes of the warehouses those lines are in.
    pub warehouses: Vec<String>,
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct CandidateParams {
    pub warehouse_id: Option<Uuid>,
    /// Only lines in this zone.
    pub zone: Option<String>,
    /// Part of the name of the carrier.
    pub carrier: Option<String>,
    /// Planned on or after this day.
    #[serde(default, deserialize_with = "tradocraft_core::serde_util::opt_date")]
    pub planned_from: Option<NaiveDate>,
    /// Planned on or before this day.
    #[serde(default, deserialize_with = "tradocraft_core::serde_util::opt_date")]
    pub planned_to: Option<NaiveDate>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreatePickListsInput {
    /// The planned delivery notes to pick together (at most 200).
    pub delivery_note_ids: Vec<Uuid>,
    /// Only what is in this warehouse. Without it there is one list per warehouse.
    pub warehouse_id: Option<Uuid>,
    /// Only what is in this zone.
    pub zone: Option<String>,
    /// One list per zone, so that several people can pick the wave at the same time.
    #[serde(default)]
    pub split_by_zone: bool,
    /// Who picks; anybody when omitted.
    pub assigned_to: Option<Uuid>,
    #[serde(default)]
    pub notes: String,
}

#[derive(Debug, Clone, Serialize, FromRow, ToSchema)]
pub struct PickListSummary {
    pub id: Uuid,
    pub number: String,
    /// Shared by the lists that were made together.
    pub wave_number: Option<String>,
    /// open | completed | cancelled
    pub status: String,
    pub warehouse_id: Uuid,
    pub warehouse_code: String,
    /// The zone the list is for; empty: the whole warehouse.
    pub zone: String,
    pub assigned_to: Option<Uuid>,
    pub assigned_to_name: Option<String>,
    pub notes: String,
    pub note_count: i64,
    pub line_count: i64,
    /// Lines still to pick.
    pub open_count: i64,
    pub created_at: DateTime<Utc>,
    pub closed_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PickListPage {
    pub items: Vec<PickListSummary>,
    pub total: i64,
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct PickListParams {
    /// open | completed | cancelled
    pub status: Option<String>,
    pub warehouse_id: Option<Uuid>,
    /// Only the lists assigned to the user.
    pub mine: Option<bool>,
    /// Searches the number, the wave number and the numbers of the delivery notes.
    pub q: Option<String>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

#[derive(Debug, Clone, Serialize, FromRow, ToSchema)]
pub struct PickListLine {
    pub id: Uuid,
    pub delivery_note_id: Uuid,
    pub delivery_note_number: String,
    pub customer_name: String,
    pub product_id: Uuid,
    pub product_code: String,
    pub product_name: String,
    /// none | serial | lot
    pub tracking: String,
    pub unit: String,
    /// What has to be picked, in the stock unit.
    #[schema(value_type = String, example = "2")]
    pub quantity: Decimal,
    pub location_id: Uuid,
    pub location: String,
    pub zone: String,
    pub lot_id: Option<Uuid>,
    pub lot_number: Option<String>,
    pub serial_unit_id: Option<Uuid>,
    pub serial_number: Option<String>,
    /// open | picked | short | released (the list was closed first) | cancelled (the delivery
    /// note or its order was cancelled)
    pub status: String,
    #[schema(value_type = Option<String>, example = "2")]
    pub picked_quantity: Option<Decimal>,
    /// not_found | too_few | damaged | other
    pub short_reason: Option<String>,
    pub short_note: String,
    /// The part of the shortage that was found elsewhere and added to the list.
    #[schema(value_type = String, example = "0")]
    pub reallocated_quantity: Decimal,
    pub picked_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PickList {
    #[serde(flatten)]
    pub summary: PickListSummary,
    /// In walking order.
    pub lines: Vec<PickListLine>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct AssignPickListInput {
    /// Who picks the list; null when nobody in particular does.
    pub user_id: Option<Uuid>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ConfirmPickInput {
    /// What was taken, in the stock unit; 0 when nothing was there.
    #[schema(value_type = String, example = "2")]
    pub quantity: Decimal,
    /// The scanned location; refused when it is not the location of the line.
    pub location_id: Option<Uuid>,
    /// The scanned lot. Needed for a lot-tracked product when something was picked and the line has
    /// no lot yet; must be the lot of the line when it has one.
    pub lot_id: Option<Uuid>,
    /// The scanned serial unit. Needed for a serial-tracked product when something was picked,
    /// unless the line has one.
    pub serial_unit_id: Option<Uuid>,
    /// Needed when less was picked: not_found | too_few | damaged | other
    pub short_reason: Option<String>,
    #[serde(default)]
    pub short_note: String,
    /// What to do with the rest of a short pick: `back_order` (default; it stays open on the
    /// order for a next delivery) or `reallocate` (look for it at other places in the warehouse
    /// and add those picks to the list; what is not found is left for a next delivery).
    pub short_action: Option<String>,
}

fn select_summary() -> String {
    format!(
        "SELECT p.id, p.number, p.wave_number, p.status, p.warehouse_id, w.code AS warehouse_code, p.zone,
            p.assigned_to, u.display_name AS assigned_to_name, p.notes,
            c.note_count, c.line_count, c.open_count, p.created_at, p.closed_at
         FROM delivery.pick_lists p
         JOIN inventory.warehouses w ON w.id = p.warehouse_id
         LEFT JOIN core.users u ON u.id = p.assigned_to
         CROSS JOIN LATERAL (
             SELECT count(DISTINCT l.delivery_note_id) AS note_count, count(*) AS line_count,
                    count(*) FILTER (WHERE {LINE_STATUS} = 'open') AS open_count
             FROM delivery.pick_list_lines l
             JOIN delivery.delivery_notes n ON n.id = l.delivery_note_id
             JOIN sales.orders o ON o.id = n.order_id
             WHERE l.pick_list_id = p.id AND l.company_id = p.company_id
         ) c
         WHERE p.company_id = $1"
    )
}

async fn load_list(conn: &mut PgConnection, company_id: Uuid, id: Uuid) -> AppResult<PickList> {
    let summary: PickListSummary = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{} AND p.id = $2",
        select_summary()
    )))
    .bind(company_id)
    .bind(id)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or(AppError::NotFound("pick list"))?;
    let lines = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT l.id, l.delivery_note_id, n.number AS delivery_note_number, c.name AS customer_name,
                l.product_id, pr.code AS product_code, pr.name AS product_name, pr.tracking, pr.unit,
                l.quantity, l.location_id, w.code || '/' || loc.code AS location, loc.zone,
                l.lot_id, lot.lot_number, l.serial_unit_id, su.serial_number,
                {LINE_STATUS} AS status, l.picked_quantity, l.short_reason, l.short_note,
                l.reallocated_quantity, l.picked_at
         FROM delivery.pick_list_lines l
         JOIN delivery.delivery_notes n ON n.id = l.delivery_note_id
         JOIN sales.orders o ON o.id = n.order_id
         JOIN crm.customers c ON c.id = n.customer_id
         JOIN products.products pr ON pr.id = l.product_id
         JOIN inventory.locations loc ON loc.id = l.location_id
         JOIN inventory.warehouses w ON w.id = loc.warehouse_id
         LEFT JOIN inventory.lots lot ON lot.id = l.lot_id
         LEFT JOIN engineering.serial_units su ON su.id = l.serial_unit_id
         WHERE l.company_id = $1 AND l.pick_list_id = $2
         ORDER BY NULLIF(loc.pick_sequence, 0) NULLS LAST, loc.code, pr.code, lot.lot_number, n.number, l.id"
    )))
    .bind(company_id)
    .bind(id)
    .fetch_all(conn)
    .await?;
    Ok(PickList { summary, lines })
}

/// The number and status of a pick list, locked until the transaction ends.
struct Locked {
    id: Uuid,
    number: String,
    status: String,
    warehouse_id: Uuid,
}

async fn lock_list(conn: &mut PgConnection, company_id: Uuid, id: Uuid) -> AppResult<Locked> {
    let row: Option<(String, String, Uuid)> = sqlx::query_as(
        "SELECT number, status, warehouse_id FROM delivery.pick_lists
         WHERE id = $1 AND company_id = $2 FOR UPDATE",
    )
    .bind(id)
    .bind(company_id)
    .fetch_optional(conn)
    .await?;
    let (number, status, warehouse_id) = row.ok_or(AppError::NotFound("pick list"))?;
    Ok(Locked {
        id,
        number,
        status,
        warehouse_id,
    })
}

impl Locked {
    fn require_open(&self) -> AppResult<()> {
        if self.status == "open" {
            Ok(())
        } else {
            Err(AppError::Conflict(format!(
                "pick list {} is {} and can no longer be changed",
                self.number, self.status
            )))
        }
    }
}

/// Who a list is assigned to has to work in the company.
async fn check_assignee(
    conn: &mut PgConnection,
    company_id: Uuid,
    user_id: Option<Uuid>,
) -> AppResult<()> {
    let Some(user_id) = user_id else {
        return Ok(());
    };
    let ok: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM core.user_companies WHERE user_id = $1 AND company_id = $2)",
    )
    .bind(user_id)
    .bind(company_id)
    .fetch_one(conn)
    .await?;
    if ok {
        Ok(())
    } else {
        Err(AppError::Validation(
            "the user has no access to this company".into(),
        ))
    }
}

/// A line of a delivery note (`l`, at location `loc`) that can go on a pick list: not on one or
/// picked already, and not packed.
const PICKABLE: &str = "NOT EXISTS (SELECT 1 FROM delivery.pick_list_lines x
                     WHERE x.delivery_note_line_id = l.id AND x.status <> 'released')
         AND NOT EXISTS (SELECT 1 FROM delivery.package_lines y WHERE y.delivery_note_line_id = l.id)";

/// The planned delivery notes with lines that still have to be put on a pick list, the earliest
/// planned date first (at most 200): what a wave is chosen from.
#[utoipa::path(get, path = "/pick-lists/candidates", tag = "delivery", params(CandidateParams),
    responses((status = 200, body = Vec<PickCandidate>)))]
async fn candidates(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(p): Query<CandidateParams>,
) -> AppResult<Json<Vec<PickCandidate>>> {
    user.require(Permission::DeliveryRead)?;
    let carrier = tradocraft_core::search::matches("n.carrier", "$5");
    Ok(Json(
        sqlx::query_as(sqlx::AssertSqlSafe(format!(
            "SELECT n.id AS delivery_note_id, n.number AS delivery_note_number, o.number AS order_number,
                    c.name AS customer_name, n.planned_date, n.carrier, count(*) AS line_count,
                    array_agg(DISTINCT loc.zone) AS zones, array_agg(DISTINCT w.code) AS warehouses
             FROM delivery.delivery_notes n
             JOIN sales.orders o ON o.id = n.order_id
             JOIN crm.customers c ON c.id = n.customer_id
             JOIN delivery.delivery_note_lines l ON l.delivery_note_id = n.id
             JOIN inventory.locations loc ON loc.id = l.location_id
             JOIN inventory.warehouses w ON w.id = loc.warehouse_id
             WHERE n.company_id = $1 AND n.status = 'planned' AND o.status = ANY($2)
               AND ($3::uuid IS NULL OR loc.warehouse_id = $3)
               AND ($4::text IS NULL OR loc.zone = $4)
               AND ($5::text IS NULL OR {carrier})
               AND ($6::date IS NULL OR n.planned_date >= $6)
               AND ($7::date IS NULL OR n.planned_date <= $7)
               AND {PICKABLE}
             GROUP BY n.id, o.number, c.name
             ORDER BY n.planned_date NULLS LAST, n.number
             LIMIT {MAX_NOTES}"
        )))
        .bind(user.company_id)
        .bind(&DELIVERABLE[..])
        .bind(p.warehouse_id)
        .bind(p.zone.as_deref().map(str::trim))
        .bind(tradocraft_core::search::pattern(p.carrier.as_deref()))
        .bind(p.planned_from)
        .bind(p.planned_to)
        .fetch_all(&state.db)
        .await?,
    ))
}

/// A line of a delivery note to put on a list.
#[derive(FromRow)]
struct Pickable {
    id: Uuid,
    delivery_note_id: Uuid,
    product_id: Uuid,
    quantity: Decimal,
    location_id: Uuid,
    lot_id: Option<Uuid>,
    serial_unit_id: Option<Uuid>,
    warehouse_id: Uuid,
    zone: String,
}

async fn insert_line(
    conn: &mut PgConnection,
    company_id: Uuid,
    list_id: Uuid,
    l: &Pickable,
) -> AppResult<()> {
    sqlx::query(
        "INSERT INTO delivery.pick_list_lines (id, company_id, pick_list_id, delivery_note_id,
             delivery_note_line_id, product_id, location_id, lot_id, serial_unit_id, quantity)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)",
    )
    .bind(new_id())
    .bind(company_id)
    .bind(list_id)
    .bind(l.delivery_note_id)
    .bind(l.id)
    .bind(l.product_id)
    .bind(l.location_id)
    .bind(l.lot_id)
    .bind(l.serial_unit_id)
    .bind(l.quantity)
    .execute(conn)
    .await?;
    Ok(())
}

/// Makes the pick lists of a wave: one per warehouse, or per warehouse and zone, with the lines
/// of the chosen delivery notes that are not on a list yet.
#[utoipa::path(post, path = "/pick-lists", tag = "delivery", request_body = CreatePickListsInput,
    responses((status = 201, body = Vec<PickListSummary>), (status = 404, body = ErrorBody), (status = 409, body = ErrorBody), (status = 422, body = ErrorBody)))]
async fn create_lists(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(input): Json<CreatePickListsInput>,
) -> AppResult<(StatusCode, Json<Vec<PickListSummary>>)> {
    user.require(Permission::DeliveryWrite)?;
    // Locked in a fixed order, so two waves with the same notes cannot deadlock.
    let mut ids = input.delivery_note_ids.clone();
    ids.sort();
    ids.dedup();
    if ids.is_empty() || ids.len() > MAX_NOTES {
        return Err(AppError::Validation(format!(
            "choose 1 to {MAX_NOTES} delivery notes"
        )));
    }
    let mut tx = state.db.begin().await?;
    check_assignee(&mut tx, user.company_id, input.assigned_to).await?;
    for id in &ids {
        let note = lock_note(&mut tx, user.company_id, *id).await?;
        if note.status != "planned" {
            return Err(AppError::Conflict(format!(
                "delivery note {} is {}; only a planned note can be picked",
                note.number, note.status
            )));
        }
        let head = tradocraft_sales::orders::delivery_head(&mut tx, user.company_id, note.order_id)
            .await?;
        check_deliverable(&head.number, &head.status)?;
    }
    let lines: Vec<Pickable> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT l.id, l.delivery_note_id, l.product_id, l.quantity, l.location_id, l.lot_id, l.serial_unit_id,
                loc.warehouse_id, loc.zone
         FROM delivery.delivery_note_lines l
         JOIN inventory.locations loc ON loc.id = l.location_id
         WHERE loc.company_id = $1 AND loc.warehouse_id IS NOT NULL AND l.delivery_note_id = ANY($2)
           AND ($3::uuid IS NULL OR loc.warehouse_id = $3)
           AND ($4::text IS NULL OR loc.zone = $4)
           AND {PICKABLE}"
    )))
    .bind(user.company_id)
    .bind(&ids)
    .bind(input.warehouse_id)
    .bind(input.zone.as_deref().map(str::trim))
    .fetch_all(&mut *tx)
    .await?;
    let mut groups: BTreeMap<(Uuid, String), Vec<Pickable>> = BTreeMap::new();
    for l in lines {
        let zone = if input.split_by_zone || input.zone.is_some() {
            l.zone.clone()
        } else {
            String::new()
        };
        groups.entry((l.warehouse_id, zone)).or_default().push(l);
    }
    if groups.is_empty() {
        return Err(AppError::ConflictCode(
            "nothing_to_pick",
            "nothing is left to pick on these delivery notes: their lines are already on a pick list or packed"
                .into(),
        ));
    }
    let year = Utc::now().year();
    let wave = if groups.len() > 1 {
        let seq = numbering::next_number(&mut tx, user.company_id, "WV", year).await?;
        Some(format!("WV{year}-{seq:05}"))
    } else {
        None
    };
    let mut made = Vec::new();
    for ((warehouse_id, zone), lines) in groups {
        let id = new_id();
        let seq = numbering::next_number(&mut tx, user.company_id, "PL", year).await?;
        let number = format!("PL{year}-{seq:05}");
        sqlx::query(
            "INSERT INTO delivery.pick_lists
                 (id, company_id, number, wave_number, warehouse_id, zone, assigned_to, notes, created_by)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
        )
        .bind(id)
        .bind(user.company_id)
        .bind(&number)
        .bind(&wave)
        .bind(warehouse_id)
        .bind(&zone)
        .bind(input.assigned_to)
        .bind(input.notes.trim())
        .bind(user.user_id)
        .execute(&mut *tx)
        .await?;
        for l in &lines {
            insert_line(&mut tx, user.company_id, id, l).await?;
        }
        audit::record(
            &mut tx,
            &user,
            "pick_list",
            id,
            "created",
            serde_json::json!({ "number": number, "wave": wave, "zone": zone, "lines": lines.len() }),
        )
        .await?;
        made.push(load_list(&mut tx, user.company_id, id).await?.summary);
    }
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(made)))
}

/// Pick lists, newest first.
#[utoipa::path(get, path = "/pick-lists", tag = "delivery", params(PickListParams),
    responses((status = 200, body = PickListPage), (status = 422, body = ErrorBody)))]
async fn list_lists(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(p): Query<PickListParams>,
) -> AppResult<Json<PickListPage>> {
    user.require(Permission::DeliveryRead)?;
    if let Some(s) = &p.status
        && !matches!(s.as_str(), "open" | "completed" | "cancelled")
    {
        return Err(AppError::Validation(
            "status must be open, completed or cancelled".into(),
        ));
    }
    let filter = format!(
        "($2::text IS NULL OR p.status = $2)
         AND ($3::uuid IS NULL OR p.warehouse_id = $3)
         AND ($4::uuid IS NULL OR p.assigned_to = $4)
         AND ($5::text IS NULL OR {number} OR {wave}
              OR EXISTS (SELECT 1 FROM delivery.pick_list_lines l
                         JOIN delivery.delivery_notes n ON n.id = l.delivery_note_id
                         WHERE l.pick_list_id = p.id AND l.company_id = p.company_id AND {note}))",
        number = tradocraft_core::search::matches("p.number", "$5"),
        wave = tradocraft_core::search::matches("coalesce(p.wave_number, '')", "$5"),
        note = tradocraft_core::search::matches("n.number", "$5"),
    );
    let q = tradocraft_core::search::pattern(p.q.as_deref());
    let mine = p.mine.unwrap_or(false).then_some(user.user_id);
    let items = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{} AND {filter} ORDER BY p.created_at DESC, p.number DESC LIMIT $6 OFFSET $7",
        select_summary()
    )))
    .bind(user.company_id)
    .bind(&p.status)
    .bind(p.warehouse_id)
    .bind(mine)
    .bind(&q)
    .bind(p.limit.unwrap_or(50).clamp(1, 200))
    .bind(p.offset.unwrap_or(0).max(0))
    .fetch_all(&state.db)
    .await?;
    let total = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "SELECT count(*) FROM delivery.pick_lists p WHERE p.company_id = $1 AND {filter}"
    )))
    .bind(user.company_id)
    .bind(&p.status)
    .bind(p.warehouse_id)
    .bind(mine)
    .bind(&q)
    .fetch_one(&state.db)
    .await?;
    Ok(Json(PickListPage { items, total }))
}

/// One pick list with its lines in walking order.
#[utoipa::path(get, path = "/pick-lists/{id}", tag = "delivery", params(("id" = Uuid, Path)),
    responses((status = 200, body = PickList), (status = 404, body = ErrorBody)))]
async fn get_list(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<PickList>> {
    user.require(Permission::DeliveryRead)?;
    let mut conn = state.db.acquire().await?;
    Ok(Json(load_list(&mut conn, user.company_id, id).await?))
}

/// Says who picks an open list. It is a message to colleagues: anybody who may pick still can.
#[utoipa::path(put, path = "/pick-lists/{id}/assignee", tag = "delivery", params(("id" = Uuid, Path)),
    request_body = AssignPickListInput,
    responses((status = 200, body = PickList), (status = 404, body = ErrorBody), (status = 409, body = ErrorBody), (status = 422, body = ErrorBody)))]
async fn assign_list(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<AssignPickListInput>,
) -> AppResult<Json<PickList>> {
    user.require_any(&[Permission::DeliveryWrite, Permission::DeliveryShip])?;
    let mut tx = state.db.begin().await?;
    let list = lock_list(&mut tx, user.company_id, id).await?;
    list.require_open()?;
    check_assignee(&mut tx, user.company_id, input.user_id).await?;
    sqlx::query(
        "UPDATE delivery.pick_lists SET assigned_to = $3 WHERE id = $1 AND company_id = $2",
    )
    .bind(id)
    .bind(user.company_id)
    .bind(input.user_id)
    .execute(&mut *tx)
    .await?;
    audit::record(
        &mut tx,
        &user,
        "pick_list",
        id,
        "assigned",
        serde_json::json!({ "number": list.number, "assigned_to": input.user_id }),
    )
    .await?;
    let out = load_list(&mut tx, user.company_id, id).await?;
    tx.commit().await?;
    Ok(Json(out))
}

/// Closes an open list before everything is picked. What was picked stays picked; the lines still
/// open are released, so that they can go on another list. Closing a closed list does nothing.
#[utoipa::path(post, path = "/pick-lists/{id}/close", tag = "delivery", params(("id" = Uuid, Path)),
    responses((status = 200, body = PickList), (status = 404, body = ErrorBody)))]
async fn close_list(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<PickList>> {
    user.require_any(&[Permission::DeliveryWrite, Permission::DeliveryShip])?;
    let mut tx = state.db.begin().await?;
    let list = lock_list(&mut tx, user.company_id, id).await?;
    if list.status == "open" {
        let released = sqlx::query(
            "UPDATE delivery.pick_list_lines SET status = 'released'
             WHERE company_id = $1 AND pick_list_id = $2 AND status = 'open'",
        )
        .bind(user.company_id)
        .bind(id)
        .execute(&mut *tx)
        .await?
        .rows_affected();
        finish(&mut tx, user.company_id, &list).await?;
        audit::record(
            &mut tx,
            &user,
            "pick_list",
            id,
            "closed",
            serde_json::json!({ "number": list.number, "released_lines": released }),
        )
        .await?;
    }
    let out = load_list(&mut tx, user.company_id, id).await?;
    tx.commit().await?;
    Ok(Json(out))
}

/// Ends a list: completed when something was picked (or found short), cancelled otherwise.
async fn finish(conn: &mut PgConnection, company_id: Uuid, list: &Locked) -> AppResult<()> {
    sqlx::query(
        "UPDATE delivery.pick_lists p SET closed_at = now(), status = CASE WHEN EXISTS (
                 SELECT 1 FROM delivery.pick_list_lines l
                 WHERE l.company_id = $1 AND l.pick_list_id = p.id AND l.status IN ('picked', 'short'))
             THEN 'completed' ELSE 'cancelled' END
         WHERE p.id = $2 AND p.company_id = $1",
    )
    .bind(company_id)
    .bind(list.id)
    .execute(conn)
    .await?;
    Ok(())
}

/// A line of a pick list as it is stored.
#[derive(FromRow)]
struct LineRow {
    id: Uuid,
    delivery_note_id: Uuid,
    delivery_note_line_id: Option<Uuid>,
    product_id: Uuid,
    location_id: Uuid,
    lot_id: Option<Uuid>,
    serial_unit_id: Option<Uuid>,
    quantity: Decimal,
    status: String,
    picked_quantity: Option<Decimal>,
    short_reason: Option<String>,
    short_note: String,
    short_action: Option<String>,
}

/// The lot that was picked: the scanned one, which must be the lot of the line when it has one.
async fn picked_lot(
    conn: &mut PgConnection,
    company_id: Uuid,
    product: &tradocraft_products::Product,
    line: &LineRow,
    scanned: Option<Uuid>,
) -> AppResult<Option<Uuid>> {
    if let (Some(want), Some(got)) = (line.lot_id, scanned)
        && want != got
    {
        return Err(AppError::Validation(format!(
            "this is another lot of {} than the one to pick",
            product.code
        )));
    }
    let Some(lot) = line.lot_id.or(scanned) else {
        if product.tracking == "lot" {
            return Err(AppError::Validation(format!(
                "scan the lot of {}",
                product.code
            )));
        }
        return Ok(None);
    };
    let ok: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM inventory.lots WHERE id = $1 AND product_id = $2 AND company_id = $3)",
    )
    .bind(lot)
    .bind(product.id)
    .bind(company_id)
    .fetch_one(&mut *conn)
    .await?;
    if !ok {
        return Err(AppError::Validation(format!(
            "the lot is not a lot of {}",
            product.code
        )));
    }
    if let Some(problem) = lot_problem(conn, company_id, lot).await? {
        return Err(AppError::Validation(format!(
            "the lot of {} {problem} and cannot be shipped",
            product.code
        )));
    }
    Ok(Some(lot))
}

/// The serial unit that was picked: in stock at the location of the line, and not on another
/// planned delivery note.
async fn picked_serial(
    conn: &mut PgConnection,
    company_id: Uuid,
    product: &tradocraft_products::Product,
    line: &LineRow,
    scanned: Option<Uuid>,
) -> AppResult<Option<Uuid>> {
    if product.tracking != "serial" {
        if scanned.is_some() {
            return Err(AppError::Validation(format!(
                "{} has no serial numbers",
                product.code
            )));
        }
        return Ok(None);
    }
    if let (Some(want), Some(got)) = (line.serial_unit_id, scanned)
        && want != got
    {
        return Err(AppError::Validation(format!(
            "another serial number of {} was chosen for this delivery",
            product.code
        )));
    }
    let unit = line.serial_unit_id.or(scanned).ok_or_else(|| {
        AppError::Validation(format!("scan the serial number of {}", product.code))
    })?;
    // Locked until the pick is saved: the same unit cannot be picked for two notes at once.
    let known: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM engineering.serial_units
         WHERE id = $1 AND product_id = $2 AND company_id = $3 FOR UPDATE",
    )
    .bind(unit)
    .bind(product.id)
    .bind(company_id)
    .fetch_optional(&mut *conn)
    .await?;
    if known.is_none() {
        return Err(AppError::Validation(format!(
            "the serial number is not a unit of {}",
            product.code
        )));
    }
    if serial_location(conn, company_id, unit).await? != Some(line.location_id) {
        return Err(AppError::Conflict(format!(
            "this unit of {} is not in stock at the location of the pick",
            product.code
        )));
    }
    let other: Option<String> = sqlx::query_scalar(
        "SELECT n.number FROM delivery.delivery_note_lines l
         JOIN delivery.delivery_notes n ON n.id = l.delivery_note_id
         JOIN sales.orders o ON o.id = n.order_id
         WHERE n.company_id = $1 AND l.serial_unit_id = $2 AND l.id IS DISTINCT FROM $3
           AND n.status = 'planned' AND o.status <> 'cancelled' LIMIT 1",
    )
    .bind(company_id)
    .bind(unit)
    .bind(line.delivery_note_line_id)
    .fetch_optional(&mut *conn)
    .await?;
    if let Some(number) = other {
        return Err(AppError::Conflict(format!(
            "this unit of {} is already on delivery note {number}",
            product.code
        )));
    }
    Ok(Some(unit))
}

/// Looks for what a short pick missed at other places of the warehouse. Stock already reserved
/// for the order line comes first, then free stock, which is then reserved in place of the
/// reservation at the place that came up short. The order never holds more than it still needs.
async fn find_elsewhere(
    conn: &mut PgConnection,
    user: &CurrentUser,
    list: &Locked,
    line: &LineRow,
    order_line_id: Uuid,
    missing_quantity: Decimal,
) -> AppResult<Vec<Found>> {
    let company_id = user.company_id;
    let missing = MissingAt {
        location_id: line.location_id,
        lot_id: line.lot_id,
    };
    let mut rest = missing_quantity;
    let mut found = Vec::new();
    let lr = line_reservation(conn, company_id, order_line_id, false).await?;
    for a in &lr.allocations {
        if rest <= Decimal::ZERO {
            break;
        }
        if missing.covers(a.location_id, a.lot_id) {
            continue;
        }
        let here: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM inventory.locations
                            WHERE id = $1 AND company_id = $2 AND warehouse_id = $3)",
        )
        .bind(a.location_id)
        .bind(company_id)
        .bind(list.warehouse_id)
        .fetch_one(&mut *conn)
        .await?;
        if !here {
            continue;
        }
        if let Some(lot) = a.lot_id
            && lot_problem(conn, company_id, lot).await?.is_some()
        {
            continue;
        }
        let free = a.quantity - planned_at(conn, order_line_id, a.location_id, a.lot_id).await?;
        let quantity = free.min(rest);
        if quantity > Decimal::ZERO {
            found.push(Found {
                location_id: a.location_id,
                lot_id: a.lot_id,
                quantity,
            });
            rest -= quantity;
        }
    }
    if rest <= Decimal::ZERO {
        return Ok(found);
    }
    // What the reservation at the empty place holds beyond the other plans can move with the
    // goods; on top of that the order may reserve what it has not reserved yet.
    let reserved_here: Decimal = lr
        .allocations
        .iter()
        .filter(|a| a.location_id == line.location_id && a.lot_id == line.lot_id)
        .map(|a| a.quantity)
        .sum();
    let planned_here = planned_at(conn, order_line_id, line.location_id, line.lot_id).await?;
    let releasable = (reserved_here - planned_here).max(Decimal::ZERO);
    let target = ReserveTarget {
        reference_type: SALES_ORDER_LINE,
        reference_id: order_line_id,
        product_id: line.product_id,
    };
    let held = held_by(conn, company_id, &target).await?;
    let (shipped, _) = booked(conn, company_id, order_line_id, None).await?;
    let unreserved = (lr.ordered - shipped - held).max(Decimal::ZERO);
    let want = rest.min(releasable + unreserved);
    if want > Decimal::ZERO {
        found.extend(
            reallocate(
                conn,
                user,
                &target,
                list.warehouse_id,
                missing,
                want,
                releasable,
            )
            .await?,
        );
    }
    Ok(found)
}

/// Adds what was found elsewhere to the delivery note and to the list, one line per unit for a
/// serial-tracked product.
async fn add_found(
    conn: &mut PgConnection,
    company_id: Uuid,
    list: &Locked,
    note: &NoteRow,
    order_line_id: Uuid,
    product: &tradocraft_products::Product,
    found: &[Found],
) -> AppResult<()> {
    for f in found {
        let mut rest = f.quantity;
        while rest > Decimal::ZERO {
            let quantity = if product.tracking == "serial" {
                Decimal::ONE
            } else {
                rest
            };
            rest -= quantity;
            let id = new_id();
            sqlx::query(
                "INSERT INTO delivery.delivery_note_lines
                     (id, delivery_note_id, position, order_line_id, product_id, quantity, location_id, lot_id)
                 SELECT $1, $2, COALESCE(max(position), 0) + 1, $3, $4, $5, $6, $7
                 FROM delivery.delivery_note_lines WHERE delivery_note_id = $2",
            )
            .bind(id)
            .bind(note.id)
            .bind(order_line_id)
            .bind(product.id)
            .bind(quantity)
            .bind(f.location_id)
            .bind(f.lot_id)
            .execute(&mut *conn)
            .await?;
            insert_line(
                conn,
                company_id,
                list.id,
                &Pickable {
                    id,
                    delivery_note_id: note.id,
                    product_id: product.id,
                    quantity,
                    location_id: f.location_id,
                    lot_id: f.lot_id,
                    serial_unit_id: None,
                    warehouse_id: list.warehouse_id,
                    zone: String::new(),
                },
            )
            .await?;
        }
    }
    Ok(())
}

/// Confirms a pick. The line of the delivery note takes over what was picked: the lot or serial
/// number that was scanned and, after a short pick, the smaller quantity (a line of which nothing
/// was picked is removed). The last pick completes the list. Sending the same confirmation twice
/// is harmless.
#[utoipa::path(post, path = "/pick-lists/{id}/lines/{line_id}/confirm", tag = "delivery",
    params(("id" = Uuid, Path), ("line_id" = Uuid, Path)), request_body = ConfirmPickInput,
    responses((status = 200, body = PickList), (status = 404, body = ErrorBody), (status = 409, body = ErrorBody), (status = 422, body = ErrorBody)))]
async fn confirm_pick(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, line_id)): Path<(Uuid, Uuid)>,
    Json(input): Json<ConfirmPickInput>,
) -> AppResult<Json<PickList>> {
    user.require(Permission::DeliveryShip)?;
    let mut tx = state.db.begin().await?;
    let list = lock_list(&mut tx, user.company_id, id).await?;
    let line: LineRow = sqlx::query_as(
        "SELECT id, delivery_note_id, delivery_note_line_id, product_id, location_id, lot_id, serial_unit_id,
                quantity, status, picked_quantity, short_reason, short_note, short_action
         FROM delivery.pick_list_lines WHERE id = $1 AND pick_list_id = $2 AND company_id = $3",
    )
    .bind(line_id)
    .bind(id)
    .bind(user.company_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or(AppError::NotFound("pick list line"))?;
    // The answer to an earlier confirmation got lost: the same one again changes nothing.
    let same_short = line.short_reason.is_none()
        || line.short_reason == input.short_reason
            && line.short_note == input.short_note.trim()
            && line.short_action.as_deref()
                == Some(input.short_action.as_deref().unwrap_or("back_order"));
    if line.picked_quantity == Some(input.quantity)
        && same_short
        && (input.quantity.is_zero()
            || (input.lot_id.is_none() || input.lot_id == line.lot_id)
                && (input.serial_unit_id.is_none() || input.serial_unit_id == line.serial_unit_id))
    {
        return Ok(Json(load_list(&mut tx, user.company_id, id).await?));
    }
    if line.picked_quantity.is_some() {
        return Err(AppError::ConflictCode(
            "pick_already_confirmed",
            "this pick was already confirmed in another way; reload the list".into(),
        ));
    }
    list.require_open()?;
    let note = lock_note(&mut tx, user.company_id, line.delivery_note_id).await?;
    let note_line_id = match line.delivery_note_line_id {
        Some(l) if note.status == "planned" && line.status == "open" => l,
        _ => {
            return Err(AppError::Conflict(format!(
                "delivery note {} is {}; leave its goods where they are",
                note.number, note.status
            )))
        }
    };
    let head = tradocraft_sales::orders::lock_for_delivery(&mut tx, user.company_id, note.order_id)
        .await?;
    check_deliverable(&head.number, &head.status)?;
    let product = tradocraft_products::get_product(&mut *tx, line.product_id).await?;
    if input.location_id.is_some_and(|l| l != line.location_id) {
        return Err(AppError::Validation(format!(
            "this is not the location to pick {} from",
            product.code
        )));
    }
    let q = input.quantity;
    if q < Decimal::ZERO || q.round_dp(4) != q || q > line.quantity {
        return Err(AppError::Validation(format!(
            "quantity must be 0 to {}, with at most 4 decimals",
            line.quantity.normalize()
        )));
    }
    if product.tracking == "serial" && !q.is_zero() && q != Decimal::ONE {
        return Err(AppError::Validation(format!(
            "{} is picked one unit at a time",
            product.code
        )));
    }
    let short = line.quantity - q;
    let reason = if short > Decimal::ZERO {
        let reason = input.short_reason.as_deref().unwrap_or_default();
        if !SHORT_REASONS.contains(&reason) {
            return Err(AppError::Validation(format!(
                "less was picked than asked: short_reason must be one of {}",
                SHORT_REASONS.join(", ")
            )));
        }
        Some(reason)
    } else {
        None
    };
    if input.short_note.chars().count() > 500 {
        return Err(AppError::Validation(
            "short_note can be at most 500 characters".into(),
        ));
    }
    let look_elsewhere = match input.short_action.as_deref() {
        None | Some("back_order") => false,
        Some("reallocate") => true,
        Some(_) => {
            return Err(AppError::Validation(
                "short_action must be back_order or reallocate".into(),
            ))
        }
    };
    let order_line_id: Uuid = sqlx::query_scalar(
        "SELECT order_line_id FROM delivery.delivery_note_lines WHERE id = $1 AND delivery_note_id = $2",
    )
    .bind(note_line_id)
    .bind(note.id)
    .fetch_one(&mut *tx)
    .await?;
    let (lot, serial) = if q > Decimal::ZERO {
        (
            picked_lot(&mut tx, user.company_id, &product, &line, input.lot_id).await?,
            picked_serial(
                &mut tx,
                user.company_id,
                &product,
                &line,
                input.serial_unit_id,
            )
            .await?,
        )
    } else {
        (line.lot_id, line.serial_unit_id)
    };
    if q > Decimal::ZERO {
        sqlx::query(
            "UPDATE delivery.delivery_note_lines SET quantity = $2, lot_id = $3, serial_unit_id = $4
             WHERE id = $1",
        )
        .bind(note_line_id)
        .bind(q)
        .bind(lot)
        .bind(serial)
        .execute(&mut *tx)
        .await?;
    } else {
        sqlx::query("DELETE FROM delivery.delivery_note_lines WHERE id = $1")
            .bind(note_line_id)
            .execute(&mut *tx)
            .await?;
    }
    let mut elsewhere = Decimal::ZERO;
    if short > Decimal::ZERO && look_elsewhere {
        let found = find_elsewhere(&mut tx, &user, &list, &line, order_line_id, short).await?;
        elsewhere = found.iter().map(|f| f.quantity).sum();
        add_found(
            &mut tx,
            user.company_id,
            &list,
            &note,
            order_line_id,
            &product,
            &found,
        )
        .await?;
    }
    sqlx::query(
        "UPDATE delivery.pick_list_lines
         SET status = $3, picked_quantity = $4, lot_id = $5, serial_unit_id = $6, short_reason = $7,
             short_note = $8, reallocated_quantity = $9, picked_by = $10, picked_at = now(),
             short_action = $11
         WHERE id = $1 AND company_id = $2",
    )
    .bind(line.id)
    .bind(user.company_id)
    .bind(if reason.is_some() { "short" } else { "picked" })
    .bind(q)
    .bind(lot)
    .bind(serial)
    .bind(reason)
    .bind(if reason.is_some() {
        input.short_note.trim()
    } else {
        ""
    })
    .bind(elsewhere)
    .bind(user.user_id)
    .bind(reason.map(|_| {
        if look_elsewhere {
            "reallocate"
        } else {
            "back_order"
        }
    }))
    .execute(&mut *tx)
    .await?;
    // An editor that still shows the note as it was may not overwrite the picks.
    sqlx::query(
        "UPDATE delivery.delivery_notes SET updated_at = now() WHERE id = $1 AND company_id = $2",
    )
    .bind(note.id)
    .bind(user.company_id)
    .execute(&mut *tx)
    .await?;
    if reason.is_some() {
        // A shortage means the books are wrong or goods are lost: kept in the audit trail.
        audit::record(
            &mut tx,
            &user,
            "pick_list",
            id,
            "short_pick",
            serde_json::json!({
                "number": list.number, "delivery_note": note.number, "product": product.code,
                "location_id": line.location_id, "asked": line.quantity, "picked": q, "reason": reason,
                "note": input.short_note.trim(), "found_elsewhere": elsewhere,
            }),
        )
        .await?;
    }
    let mut out = load_list(&mut tx, user.company_id, id).await?;
    if out.summary.open_count == 0 {
        finish(&mut tx, user.company_id, &list).await?;
        audit::record(
            &mut tx,
            &user,
            "pick_list",
            id,
            "completed",
            serde_json::json!({ "number": list.number, "lines": out.lines.len() }),
        )
        .await?;
        out = load_list(&mut tx, user.company_id, id).await?;
    }
    tx.commit().await?;
    Ok(Json(out))
}

/// The pick list routes.
pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(candidates))
        .routes(routes!(list_lists, create_lists))
        .routes(routes!(get_list))
        .routes(routes!(assign_list))
        .routes(routes!(close_list))
        .routes(routes!(confirm_pick))
}
