//! What helps a planner fill a work centre (ADR 0163): the earliest free slot for an operation, on
//! its own work centre and on the ones like it, and the order of the work within a day.

use std::collections::{HashMap, HashSet};

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::Json;
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use tradocraft_core::{audit, AppError, AppResult, AppState, CurrentUser, Permission};
use utoipa::{IntoParams, ToSchema};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use uuid::Uuid;

use crate::board::{neighbours, ProductionMoveConflict};
use crate::capacity::{bookings_except, earliest_start, spread_bookings, OpLoad};
use crate::finite::{detect, earliest_slot, MoveCandidate};
use crate::operations::{day_after, subassemblies_end};
use crate::work_centres::load_calendars;

type ErrorBody = tradocraft_core::error::ErrorBody;

#[derive(Debug, Deserialize, IntoParams)]
pub struct SlotParams {
    /// Not before this day; today when it is left out or in the past.
    #[serde(default, deserialize_with = "tradocraft_core::serde_util::opt_date")]
    #[param(value_type = Option<String>, format = Date)]
    pub from: Option<NaiveDate>,
}

/// The first free days for an operation on one work centre.
#[derive(Debug, Serialize, ToSchema)]
pub struct ProductionSlot {
    pub work_centre_id: Uuid,
    pub work_centre_code: String,
    pub work_centre_name: String,
    pub planned_start: NaiveDate,
    pub planned_end: NaiveDate,
    /// What a move to these days would warn about. Never an error: such days are not proposed.
    pub conflicts: Vec<ProductionMoveConflict>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ProductionOperationSlots {
    /// The day the search started on: not before today, the previous operation of the order and
    /// the subassemblies it waits for.
    pub from: NaiveDate,
    /// The one that is done first comes first. A work centre with nothing free in the next two
    /// years is left out.
    pub slots: Vec<ProductionSlot>,
}

#[derive(FromRow)]
struct Wanted {
    name: String,
    position: i32,
    status: String,
    planned_minutes: i32,
    work_centre_id: Uuid,
    order_number: String,
    order_status: String,
}

#[derive(FromRow)]
struct Candidate {
    id: Uuid,
    code: String,
    name: String,
}

/// The earliest free slot for an operation that has not started: on its own work centre and on
/// the other active work centres of the same division, around the work that is planned there.
/// Nothing is changed; the planner moves the operation to the slot that suits.
#[utoipa::path(get, path = "/production-orders/{id}/operations/{operation_id}/slots", tag = "production",
    params(("id" = Uuid, Path), ("operation_id" = Uuid, Path), SlotParams),
    responses((status = 200, body = ProductionOperationSlots), (status = 404, body = ErrorBody),
        (status = 409, body = ErrorBody)))]
async fn production_operation_slots(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, operation_id)): Path<(Uuid, Uuid)>,
    Query(p): Query<SlotParams>,
) -> AppResult<Json<ProductionOperationSlots>> {
    user.require(Permission::ProductionRead)?;
    // One snapshot: the operation, the calendars and the other work belong together.
    let mut tx = state.db.begin().await?;
    sqlx::query("SET TRANSACTION ISOLATION LEVEL REPEATABLE READ READ ONLY")
        .execute(&mut *tx)
        .await?;
    let op: Wanted = sqlx::query_as(
        "SELECT o.name, o.position, o.status, o.planned_minutes, o.work_centre_id,
                po.number AS order_number, po.status AS order_status
         FROM production.order_operations o
         JOIN production.production_orders po ON po.id = o.production_order_id
         WHERE o.id = $1 AND o.production_order_id = $2 AND o.company_id = $3",
    )
    .bind(operation_id)
    .bind(id)
    .bind(user.company_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or(AppError::NotFound("operation"))?;
    if !matches!(op.order_status.as_str(), "released" | "in_progress") || op.status != "pending" {
        return Err(AppError::Conflict(format!(
            "operation \"{}\" of production order {} is no longer to be planned",
            op.name, op.order_number
        )));
    }
    let around = neighbours(&mut tx, user.company_id, id, op.position).await?;
    let children_end = subassemblies_end(&mut tx, user.company_id, id).await?;
    let today = tradocraft_core::today();
    let from = [p.from, around.predecessor_end, children_end.map(day_after)]
        .into_iter()
        .flatten()
        .fold(today, NaiveDate::max);
    let centres: Vec<Candidate> = sqlx::query_as(
        "SELECT w.id, w.code, w.name FROM production.work_centres w
         JOIN production.work_centres own ON own.id = $2 AND own.company_id = $1
         WHERE w.company_id = $1 AND w.active
           AND w.division_id IS NOT DISTINCT FROM own.division_id
         ORDER BY w.sort_order, w.code",
    )
    .bind(user.company_id)
    .bind(op.work_centre_id)
    .fetch_all(&mut *tx)
    .await?;
    let ids: Vec<Uuid> = centres.iter().map(|c| c.id).collect();
    let bookings = bookings_except(&mut tx, user.company_id, &ids, operation_id).await?;
    let (late, planned): (Vec<OpLoad>, Vec<OpLoad>) =
        bookings.into_iter().partition(|b| b.planned_end < today);
    let calendars = load_calendars(
        &mut tx,
        user.company_id,
        &ids,
        earliest_start(&planned, today),
    )
    .await?;
    tx.commit().await?;

    let mut late_minutes: HashMap<Uuid, i64> = HashMap::new();
    for b in &late {
        *late_minutes.entry(b.work_centre_id).or_default() += i64::from(b.planned_minutes);
    }
    let mut planned_on: HashMap<Uuid, Vec<OpLoad>> = HashMap::new();
    for b in planned {
        planned_on.entry(b.work_centre_id).or_default().push(b);
    }
    let minutes = i64::from(op.planned_minutes);
    let mut slots = Vec::new();
    for c in centres {
        let Some(cal) = calendars.get(&c.id) else {
            continue;
        };
        let booked = spread_bookings(planned_on.get(&c.id).map_or(&[][..], Vec::as_slice), cal);
        let late = late_minutes.get(&c.id).copied().unwrap_or(0);
        let Some(at) = earliest_slot(minutes, cal, booked.clone(), late, today, from) else {
            continue;
        };
        let found = detect(
            &MoveCandidate {
                minutes,
                start: at.start,
                end: at.end,
                work_centre_active: true,
                operation_open: true,
                predecessor_end: around.predecessor_end,
                successor_start: around.successor_start,
                ready_date: around.ready_date,
            },
            cal,
            &booked,
        );
        slots.push(ProductionSlot {
            work_centre_id: c.id,
            work_centre_code: c.code,
            work_centre_name: c.name,
            planned_start: at.start,
            planned_end: at.end,
            conflicts: found.iter().map(Into::into).collect(),
        });
    }
    // Done first, first; at a tie the work centre it is on already.
    slots.sort_by_key(|s| {
        (
            s.planned_end,
            s.planned_start,
            s.work_centre_id != op.work_centre_id,
        )
    });
    Ok(Json(ProductionOperationSlots { from, slots }))
}

/// The order of the work of one day.
#[derive(Debug, Deserialize, ToSchema)]
pub struct ProductionQueueInput {
    /// The day the operations start on.
    #[serde(deserialize_with = "tradocraft_core::serde_util::date")]
    pub date: NaiveDate,
    /// Every operation that starts on the work centre that day and has not been started, in the
    /// order in which they are to be done.
    pub operation_ids: Vec<Uuid>,
}

#[derive(FromRow)]
struct Queued {
    id: Uuid,
    production_order_id: Uuid,
    order_number: String,
    position: i32,
    name: String,
    day_rank: Option<i32>,
}

/// Puts the operations that start on a day of a work centre in order. The dates and the load do
/// not change. The list must name exactly the operations that are waiting there: when somebody
/// moved or started one in the meantime the answer is 409 and nothing changes. Operations of one
/// production order stay in the order of its routing.
#[utoipa::path(put, path = "/production/work-centres/{id}/queue", tag = "production",
    params(("id" = Uuid, Path)), request_body = ProductionQueueInput,
    responses((status = 204), (status = 404, body = ErrorBody), (status = 409, body = ErrorBody),
        (status = 422, body = ErrorBody)))]
async fn set_work_centre_queue(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<ProductionQueueInput>,
) -> AppResult<StatusCode> {
    user.require(Permission::ProductionWrite)?;
    let wanted: HashSet<Uuid> = input.operation_ids.iter().copied().collect();
    if wanted.len() != input.operation_ids.len() {
        return Err(AppError::Validation("an operation is named twice".into()));
    }
    let mut tx = state.db.begin().await?;
    let code: String = sqlx::query_scalar(
        "SELECT code FROM production.work_centres WHERE id = $1 AND company_id = $2",
    )
    .bind(id)
    .bind(user.company_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or(AppError::NotFound("work centre"))?;
    // The orders first, as everything that plans or moves an operation does: whoever is busy with
    // one of them finishes before the day is read, and whoever comes later finds the places given
    // here. An order that is not in the list and has work on the day makes the list out of date.
    sqlx::query(
        "SELECT id FROM production.production_orders
         WHERE company_id = $1 AND id IN (
             SELECT production_order_id FROM production.order_operations
             WHERE id = ANY($2) AND company_id = $1)
         ORDER BY id FOR UPDATE",
    )
    .bind(user.company_id)
    .bind(&input.operation_ids)
    .execute(&mut *tx)
    .await?;
    // One that was moved away meanwhile is no longer in the answer.
    let waiting: Vec<Queued> = sqlx::query_as(
        "SELECT o.id, o.production_order_id, po.number AS order_number, o.position, o.name, o.day_rank
         FROM production.order_operations o
         JOIN production.production_orders po ON po.id = o.production_order_id
         WHERE o.company_id = $1 AND o.work_centre_id = $2 AND o.planned_start = $3
           AND o.status = 'pending' AND po.status IN ('released', 'in_progress')
         ORDER BY o.id FOR UPDATE OF o",
    )
    .bind(user.company_id)
    .bind(id)
    .bind(input.date)
    .fetch_all(&mut *tx)
    .await?;
    let by_id: HashMap<Uuid, &Queued> = waiting.iter().map(|q| (q.id, q)).collect();
    if by_id.len() != wanted.len() || !wanted.iter().all(|w| by_id.contains_key(w)) {
        return Err(AppError::Conflict(format!(
            "the operations of work centre {code} on {} have changed; reload and put them in order again",
            input.date
        )));
    }
    let queue: Vec<&Queued> = input.operation_ids.iter().map(|w| by_id[w]).collect();
    let mut reached: HashMap<Uuid, &Queued> = HashMap::new();
    for q in &queue {
        if let Some(before) = reached.insert(q.production_order_id, q)
            && before.position > q.position
        {
            return Err(AppError::Validation(format!(
                "production order {}: \"{}\" comes before \"{}\"",
                q.order_number, q.name, before.name
            )));
        }
    }
    let ranks: Vec<i32> = (1..).take(queue.len()).collect();
    if queue
        .iter()
        .zip(&ranks)
        .all(|(q, r)| q.day_rank == Some(*r))
    {
        return Ok(StatusCode::NO_CONTENT);
    }
    sqlx::query(
        "UPDATE production.order_operations o SET day_rank = n.day_rank
         FROM unnest($2::uuid[], $3::integer[]) AS n (id, day_rank)
         WHERE o.id = n.id AND o.company_id = $1",
    )
    .bind(user.company_id)
    .bind(&input.operation_ids)
    .bind(&ranks)
    .execute(&mut *tx)
    .await?;
    audit::record(
        &mut tx,
        &user,
        "production_work_centre",
        id,
        "queue_ordered",
        serde_json::json!({
            "code": code, "date": input.date,
            "operations": queue.iter()
                .map(|q| format!("{} · {}", q.order_number, q.name)).collect::<Vec<_>>(),
        }),
    )
    .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

/// The slot and queue routes.
pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(production_operation_slots))
        .routes(routes!(set_work_centre_queue))
}
