//! Rooms and resources (ADR 0137): things a meeting books with it, such as a meeting room, a car
//! or a projector. Everybody with `calendar.read` sees the list; administrators add and change
//! resources. A resource is booked by at most one meeting at a time: a meeting that would overlap
//! another booking of one of its resources is refused (409 `resource_booked`). Bookings count as
//! busy in the free/busy answer and in suggested free times.

use std::collections::HashMap;

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::Json;
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgConnection};
use tradocraft_core::audit;
use tradocraft_core::{new_id, AppError, AppResult, AppState, CurrentUser, Permission};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::model::{event_columns, exceptions_of, EventRow, ExceptionRow};
use crate::recur::{self, Exception};
use crate::tz;

type ErrorBody = tradocraft_core::error::ErrorBody;

pub const MAX_NAME: usize = 100;
pub const MAX_DESCRIPTION: usize = 1000;
/// Resources one meeting books at most.
pub const MAX_PER_MEETING: usize = 20;
/// How far ahead the occurrences of a repeating meeting are checked against other bookings.
const CHECK_DAYS: i64 = 366;
/// Bookings one answer expands at most.
const MAX_BOOKINGS: usize = 5000;
/// The most expansions the check of one series may need (windows split in two each time).
const MAX_CHECK_WINDOWS: usize = 256;

type Block = (DateTime<Utc>, DateTime<Utc>);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ResourceKind {
    Room,
    Vehicle,
    Equipment,
}

impl ResourceKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Room => "room",
            Self::Vehicle => "vehicle",
            Self::Equipment => "equipment",
        }
    }

    fn parse(s: &str) -> Self {
        match s {
            "vehicle" => Self::Vehicle,
            "equipment" => Self::Equipment,
            _ => Self::Room,
        }
    }
}

/// A room or another thing that can be booked with a meeting.
#[derive(Debug, Serialize, ToSchema)]
pub struct CalendarResource {
    pub id: Uuid,
    pub name: String,
    pub kind: ResourceKind,
    /// How many people a room seats.
    pub capacity: Option<i32>,
    pub description: String,
    /// An inactive resource keeps its bookings but cannot be booked again.
    pub active: bool,
}

/// A resource a meeting books.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct EventResource {
    pub id: Uuid,
    pub name: String,
    pub kind: ResourceKind,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ResourceInput {
    pub name: String,
    /// Defaults to room.
    pub kind: Option<ResourceKind>,
    pub capacity: Option<i32>,
    #[serde(default)]
    pub description: String,
}

/// What to change. Absent fields stay as they are.
#[derive(Debug, Default, Deserialize, ToSchema)]
pub struct ResourcePatch {
    pub name: Option<String>,
    pub kind: Option<ResourceKind>,
    pub capacity: Option<i32>,
    /// Removes the capacity.
    #[serde(default)]
    pub clear_capacity: bool,
    pub description: Option<String>,
    pub active: Option<bool>,
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct ResourceListQuery {
    /// Also the inactive ones.
    #[serde(default)]
    pub include_inactive: bool,
}

#[derive(FromRow)]
struct ResourceRow {
    id: Uuid,
    name: String,
    kind: String,
    capacity: Option<i32>,
    description: String,
    active: bool,
}

impl From<ResourceRow> for CalendarResource {
    fn from(r: ResourceRow) -> Self {
        CalendarResource {
            id: r.id,
            name: r.name,
            kind: ResourceKind::parse(&r.kind),
            capacity: r.capacity,
            description: r.description,
            active: r.active,
        }
    }
}

fn clean_name(n: &str) -> AppResult<String> {
    let n = n.trim();
    if n.is_empty() {
        return Err(AppError::Validation("the name is required".into()));
    }
    if n.chars().count() > MAX_NAME {
        return Err(AppError::Validation(format!(
            "the name is at most {MAX_NAME} characters"
        )));
    }
    Ok(n.to_string())
}

fn clean_description(d: &str) -> AppResult<String> {
    let d = d.trim();
    if d.chars().count() > MAX_DESCRIPTION {
        return Err(AppError::Validation(format!(
            "the description is at most {MAX_DESCRIPTION} characters"
        )));
    }
    Ok(d.to_string())
}

fn check_capacity(c: Option<i32>) -> AppResult<()> {
    if c.is_some_and(|c| !(1..=10_000).contains(&c)) {
        return Err(AppError::Validation(
            "the capacity is 1 to 10000 people".into(),
        ));
    }
    Ok(())
}

/// The name is taken by another active resource: a clear 409 instead of the index's error.
fn name_taken(e: sqlx::Error) -> AppError {
    match e {
        sqlx::Error::Database(d) if d.is_unique_violation() => AppError::ConflictCode(
            "resource_name_taken",
            "another resource already has this name".into(),
        ),
        e => e.into(),
    }
}

async fn load(conn: &mut PgConnection, company_id: Uuid, id: Uuid) -> AppResult<CalendarResource> {
    let row: Option<ResourceRow> = sqlx::query_as(
        "SELECT id, name, kind, capacity, description, active
         FROM calendar.resources WHERE company_id = $1 AND id = $2",
    )
    .bind(company_id)
    .bind(id)
    .fetch_optional(&mut *conn)
    .await?;
    row.map(Into::into).ok_or(AppError::NotFound("resource"))
}

#[utoipa::path(get, path = "/calendar/resources", tag = "calendar", operation_id = "calendar_resources_list",
    params(ResourceListQuery),
    responses((status = 200, body = Vec<CalendarResource>), (status = 403, body = ErrorBody)))]
pub(crate) async fn list_resources(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(q): Query<ResourceListQuery>,
) -> AppResult<Json<Vec<CalendarResource>>> {
    user.require(Permission::CalendarRead)?;
    let rows: Vec<ResourceRow> = sqlx::query_as(
        "SELECT id, name, kind, capacity, description, active
         FROM calendar.resources WHERE company_id = $1 AND (active OR $2)
         ORDER BY NOT active, lower(name), id",
    )
    .bind(user.company_id)
    .bind(q.include_inactive)
    .fetch_all(&state.db)
    .await?;
    Ok(Json(rows.into_iter().map(Into::into).collect()))
}

#[utoipa::path(post, path = "/calendar/resources", tag = "calendar", operation_id = "calendar_resource_create",
    request_body = ResourceInput,
    responses((status = 201, body = CalendarResource), (status = 403, body = ErrorBody),
              (status = 409, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub(crate) async fn create_resource(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(input): Json<ResourceInput>,
) -> AppResult<(StatusCode, Json<CalendarResource>)> {
    user.require(Permission::UsersAdmin)?;
    let name = clean_name(&input.name)?;
    let description = clean_description(&input.description)?;
    check_capacity(input.capacity)?;
    let kind = input.kind.unwrap_or(ResourceKind::Room);
    let mut tx = state.db.begin().await?;
    let id = new_id();
    sqlx::query(
        "INSERT INTO calendar.resources (id, company_id, name, kind, capacity, description)
         VALUES ($1, $2, $3, $4, $5, $6)",
    )
    .bind(id)
    .bind(user.company_id)
    .bind(&name)
    .bind(kind.as_str())
    .bind(input.capacity)
    .bind(&description)
    .execute(&mut *tx)
    .await
    .map_err(name_taken)?;
    audit::record(
        &mut tx,
        &user,
        "calendar_resource",
        id,
        "created",
        serde_json::json!({ "name": name, "kind": kind.as_str() }),
    )
    .await?;
    let out = load(&mut tx, user.company_id, id).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(out)))
}

#[utoipa::path(patch, path = "/calendar/resources/{id}", tag = "calendar", operation_id = "calendar_resource_patch",
    params(("id" = Uuid, Path)), request_body = ResourcePatch,
    responses((status = 200, body = CalendarResource), (status = 403, body = ErrorBody),
              (status = 404, body = ErrorBody), (status = 409, body = ErrorBody),
              (status = 422, body = ErrorBody)))]
pub(crate) async fn patch_resource(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(p): Json<ResourcePatch>,
) -> AppResult<Json<CalendarResource>> {
    user.require(Permission::UsersAdmin)?;
    let name = p.name.as_deref().map(clean_name).transpose()?;
    let description = p
        .description
        .as_deref()
        .map(clean_description)
        .transpose()?;
    check_capacity(p.capacity)?;
    if p.clear_capacity && p.capacity.is_some() {
        return Err(AppError::Validation(
            "give a capacity or clear it, not both".into(),
        ));
    }
    let mut tx = state.db.begin().await?;
    let updated = sqlx::query(
        "UPDATE calendar.resources SET
            name = coalesce($3, name),
            kind = coalesce($4, kind),
            capacity = CASE WHEN $5 THEN NULL ELSE coalesce($6, capacity) END,
            description = coalesce($7, description),
            active = coalesce($8, active),
            updated_at = now()
         WHERE company_id = $1 AND id = $2",
    )
    .bind(user.company_id)
    .bind(id)
    .bind(&name)
    .bind(p.kind.map(ResourceKind::as_str))
    .bind(p.clear_capacity)
    .bind(p.capacity)
    .bind(&description)
    .bind(p.active)
    .execute(&mut *tx)
    .await
    .map_err(name_taken)?;
    if updated.rows_affected() == 0 {
        return Err(AppError::NotFound("resource"));
    }
    audit::record(
        &mut tx,
        &user,
        "calendar_resource",
        id,
        "updated",
        serde_json::json!({ "name": name, "active": p.active }),
    )
    .await?;
    let out = load(&mut tx, user.company_id, id).await?;
    tx.commit().await?;
    Ok(Json(out))
}

// ---------------------------------------------------------------------------------------------
// Bookings
// ---------------------------------------------------------------------------------------------

/// The resources asked for a meeting, checked: no more than [`MAX_PER_MEETING`], each one of the
/// company and active, except those the meeting books already (an inactive resource stays
/// booked by the meetings that had it). Locks them (in id order, as [`check_free`] does), so
/// that a resource switched off meanwhile is not booked anew: the switch waits for this
/// booking, or the booking sees the resource switched off.
pub(crate) async fn clean_ids(
    conn: &mut PgConnection,
    company_id: Uuid,
    ids: &[Uuid],
    booked: &[Uuid],
) -> AppResult<Vec<Uuid>> {
    let mut ids = ids.to_vec();
    ids.sort();
    ids.dedup();
    if ids.len() > MAX_PER_MEETING {
        return Err(AppError::Validation(format!(
            "a meeting books at most {MAX_PER_MEETING} resources"
        )));
    }
    let usable: Vec<Uuid> = sqlx::query_scalar(
        "SELECT id FROM calendar.resources
         WHERE company_id = $1 AND id = ANY($2) AND (active OR id = ANY($3))
         ORDER BY id FOR NO KEY UPDATE",
    )
    .bind(company_id)
    .bind(&ids)
    .bind(booked)
    .fetch_all(&mut *conn)
    .await?;
    if ids.iter().any(|i| !usable.contains(i)) {
        return Err(AppError::Validation(
            "a resource does not exist or can no longer be booked".into(),
        ));
    }
    Ok(ids)
}

/// The resources a meeting books, by id.
pub(crate) async fn ids_of(
    conn: &mut PgConnection,
    company_id: Uuid,
    event_id: Uuid,
) -> AppResult<Vec<Uuid>> {
    Ok(sqlx::query_scalar(
        "SELECT resource_id FROM calendar.event_resources
         WHERE company_id = $1 AND event_id = $2 ORDER BY resource_id",
    )
    .bind(company_id)
    .bind(event_id)
    .fetch_all(&mut *conn)
    .await?)
}

/// Makes the meeting book exactly `ids`.
pub(crate) async fn set(
    conn: &mut PgConnection,
    company_id: Uuid,
    event_id: Uuid,
    ids: &[Uuid],
) -> AppResult<()> {
    sqlx::query(
        "DELETE FROM calendar.event_resources
         WHERE company_id = $1 AND event_id = $2 AND NOT (resource_id = ANY($3))",
    )
    .bind(company_id)
    .bind(event_id)
    .bind(ids)
    .execute(&mut *conn)
    .await?;
    sqlx::query(
        "INSERT INTO calendar.event_resources (event_id, resource_id, company_id)
         SELECT $2, r, $1 FROM unnest($3::uuid[]) AS r
         ON CONFLICT DO NOTHING",
    )
    .bind(company_id)
    .bind(event_id)
    .bind(ids)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

/// The resources of each of the meetings, by name.
pub(crate) async fn of_events(
    conn: &mut PgConnection,
    company_id: Uuid,
    event_ids: &[Uuid],
) -> AppResult<Vec<(Uuid, EventResource)>> {
    let rows: Vec<(Uuid, Uuid, String, String)> = sqlx::query_as(
        "SELECT b.event_id, r.id, r.name, r.kind
         FROM calendar.event_resources b
         JOIN calendar.resources r ON r.id = b.resource_id AND r.company_id = b.company_id
         WHERE b.company_id = $1 AND b.event_id = ANY($2)
         ORDER BY lower(r.name), r.id",
    )
    .bind(company_id)
    .bind(event_ids)
    .fetch_all(&mut *conn)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(e, id, name, kind)| {
            (
                e,
                EventResource {
                    id,
                    name,
                    kind: ResourceKind::parse(&kind),
                },
            )
        })
        .collect())
}

#[derive(FromRow)]
struct BookingRow {
    #[sqlx(flatten)]
    event: EventRow,
    resource_id: Uuid,
}

/// One occurrence of a meeting that books a resource.
pub(crate) struct Booking {
    pub resource_id: Uuid,
    pub starts_at: DateTime<Utc>,
    pub ends_at: DateTime<Utc>,
}

/// The bookings of the resources that overlap the window: occurrences of confirmed meetings,
/// expanded, with `exclude_event` left out. The flag tells that not everything was read.
pub(crate) async fn bookings(
    conn: &mut PgConnection,
    company_id: Uuid,
    resource_ids: &[Uuid],
    from: DateTime<Utc>,
    to: DateTime<Utc>,
    exclude_event: Option<Uuid>,
) -> AppResult<(Vec<Booking>, bool)> {
    if resource_ids.is_empty() {
        return Ok((Vec::new(), false));
    }
    let rows: Vec<BookingRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT {}, b.resource_id
         FROM calendar.events e
         JOIN core.users o ON o.id = e.organizer_id
         JOIN calendar.event_resources b ON b.event_id = e.id AND b.company_id = e.company_id
         WHERE e.company_id = $1 AND b.resource_id = ANY($2) AND e.status = 'confirmed'
           AND (e.starts_at < $4
                OR (e.rrule IS NOT NULL AND EXISTS (
                    SELECT 1 FROM calendar.exceptions x
                    WHERE x.event_id = e.id AND NOT x.cancelled AND x.starts_at < $4)))
           AND (e.ends_at > $3 OR e.rrule IS NOT NULL)
           AND ($5::uuid IS NULL OR e.id <> $5)
         ORDER BY e.starts_at, e.id",
        event_columns!()
    )))
    .bind(company_id)
    .bind(resource_ids)
    .bind(from)
    .bind(to)
    .bind(exclude_event)
    .fetch_all(&mut *conn)
    .await?;
    let recurring: Vec<Uuid> = rows
        .iter()
        .filter(|r| r.event.rrule.is_some())
        .map(|r| r.event.id)
        .collect();
    let excs = exceptions_of(conn, &recurring).await?;
    let mut expanded: HashMap<Uuid, Vec<Block>> = HashMap::new();
    let mut truncated = false;
    let mut out = Vec::new();
    for r in rows {
        let id = r.event.id;
        if let std::collections::hash_map::Entry::Vacant(v) = expanded.entry(id) {
            let (occs, cut) = occurrences(&r.event, &excs, from, to);
            truncated |= cut;
            v.insert(occs);
        }
        for &(s, e) in &expanded[&id] {
            out.push(Booking {
                resource_id: r.resource_id,
                starts_at: s,
                ends_at: e,
            });
        }
        if out.len() > MAX_BOOKINGS {
            truncated = true;
            break;
        }
    }
    Ok((out, truncated))
}

/// The occurrences of a meeting in the window, and whether the expansion stopped early.
fn occurrences(
    event: &EventRow,
    excs: &[ExceptionRow],
    from: DateTime<Utc>,
    to: DateTime<Utc>,
) -> (Vec<Block>, bool) {
    let own: Vec<Exception> = excs
        .iter()
        .filter(|x| x.event_id == event.id)
        .map(ExceptionRow::as_exception)
        .collect();
    let x = recur::expand(&event.timing(), &own, from, to).unwrap_or_default();
    (
        x.occurrences
            .iter()
            .map(|o| (o.starts_at, o.ends_at))
            .collect(),
        x.truncated,
    )
}

/// The busy blocks of each resource in the window, not merged. An error rather than an
/// incomplete answer, in which a gap would read as free time.
pub(crate) async fn busy(
    conn: &mut PgConnection,
    company_id: Uuid,
    resource_ids: &[Uuid],
    from: DateTime<Utc>,
    to: DateTime<Utc>,
    exclude_event: Option<Uuid>,
) -> AppResult<HashMap<Uuid, Vec<Block>>> {
    let (list, cut) = bookings(conn, company_id, resource_ids, from, to, exclude_event).await?;
    if cut {
        return Err(AppError::Validation(
            "too much is booked in this window to answer completely: ask for fewer resources or a shorter period".into(),
        ));
    }
    let mut out: HashMap<Uuid, Vec<Block>> = HashMap::new();
    for b in list {
        out.entry(b.resource_id)
            .or_default()
            .push((b.starts_at, b.ends_at));
    }
    Ok(out)
}

/// The resources asked for free/busy or suggestions: comma-separated ids of the company's
/// resources (inactive ones too, whose bookings still stand), with their names.
pub(crate) async fn resolve(
    conn: &mut PgConnection,
    company_id: Uuid,
    ids: &[Uuid],
) -> AppResult<Vec<EventResource>> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    if ids.len() > MAX_PER_MEETING {
        return Err(AppError::Validation(format!(
            "at most {MAX_PER_MEETING} resources at a time"
        )));
    }
    let rows: Vec<(Uuid, String, String)> = sqlx::query_as(
        "SELECT id, name, kind FROM calendar.resources
         WHERE company_id = $1 AND id = ANY($2) ORDER BY lower(name), id",
    )
    .bind(company_id)
    .bind(ids)
    .fetch_all(&mut *conn)
    .await?;
    if ids.iter().any(|i| !rows.iter().any(|(id, _, _)| id == i)) {
        return Err(AppError::NotFound("resource"));
    }
    Ok(rows
        .into_iter()
        .map(|(id, name, kind)| EventResource {
            id,
            name,
            kind: ResourceKind::parse(&kind),
        })
        .collect())
}

/// Refuses a meeting whose occurrences overlap another booking of one of its resources: the
/// one-off meeting itself, or the occurrences of a series from its start (or yesterday, for a
/// series that started earlier) up to a year ahead, window by window: a window whose expansion
/// was cut short is split in two, so that a frequent series is checked over the whole year. Locks the resources first, so that
/// two meetings booking the same resource at once are checked one after the other. The lock
/// is `FOR NO KEY UPDATE`: the booking rows already written hold a key-share lock on their
/// resource, which `FOR UPDATE` would wait on, so that two such meetings would deadlock.
pub(crate) async fn check_free(
    conn: &mut PgConnection,
    company_id: Uuid,
    event_id: Uuid,
) -> AppResult<()> {
    let ids = ids_of(conn, company_id, event_id).await?;
    if ids.is_empty() {
        return Ok(());
    }
    let names: Vec<(Uuid, String)> = sqlx::query_as(
        "SELECT id, name FROM calendar.resources
         WHERE company_id = $1 AND id = ANY($2) ORDER BY id FOR NO KEY UPDATE",
    )
    .bind(company_id)
    .bind(&ids)
    .fetch_all(&mut *conn)
    .await?;
    let event: Option<EventRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT {} FROM calendar.events e JOIN core.users o ON o.id = e.organizer_id
         WHERE e.company_id = $1 AND e.id = $2 AND e.status = 'confirmed'",
        event_columns!()
    )))
    .bind(company_id)
    .bind(event_id)
    .fetch_optional(&mut *conn)
    .await?;
    let Some(event) = event else {
        return Ok(());
    };
    let (from, to) = match event.rrule {
        None => (event.starts_at, event.ends_at.max(event.starts_at)),
        Some(_) => {
            let from = event.starts_at.max(Utc::now() - Duration::days(1));
            (from, from + Duration::days(CHECK_DAYS))
        }
    };
    let excs = exceptions_of(conn, &[event_id]).await?;
    let zone = event.tz();
    let unchecked = || {
        AppError::Validation(
            "this series repeats too often to check its resources: book them on a less frequent series".into(),
        )
    };
    // The span is checked window by window. An expansion that was not cut short holds every
    // occurrence that overlaps its window (moved ones included), so the check of that window is
    // complete; a window whose expansion was cut short is split in two. A series that is still
    // cut short over an hour, or needs too many windows, is refused rather than let through.
    let mut windows = vec![(from, to)];
    let mut expansions = 0usize;
    while let Some((w_from, w_to)) = windows.pop() {
        expansions += 1;
        if expansions > MAX_CHECK_WINDOWS {
            return Err(unchecked());
        }
        let (own, cut) = occurrences(&event, &excs, w_from, w_to);
        if cut {
            if w_to - w_from <= Duration::hours(1) {
                return Err(unchecked());
            }
            let mid = w_from + (w_to - w_from) / 2;
            // Later half first on the stack, so the earlier half is checked first.
            windows.push((mid, w_to));
            windows.push((w_from, mid));
            continue;
        }
        let Some(first) = own.iter().map(|(s, _)| *s).min() else {
            continue;
        };
        let last = own.iter().map(|(_, e)| *e).max().unwrap_or(w_to);
        let (others, incomplete) =
            bookings(conn, company_id, &ids, first, last, Some(event_id)).await?;
        if incomplete {
            return Err(AppError::Validation(
                "too much is booked on these resources to check this meeting completely: book fewer resources or a shorter series".into(),
            ));
        }
        for (s, e) in &own {
            if let Some(b) = others.iter().find(|b| b.starts_at < *e && *s < b.ends_at) {
                let name = names
                    .iter()
                    .find(|(id, _)| *id == b.resource_id)
                    .map(|(_, n)| n.as_str())
                    .unwrap_or("A resource");
                let when = tz::to_local(zone, b.starts_at.max(*s)).format("%Y-%m-%d %H:%M");
                return Err(AppError::ConflictCode(
                    "resource_booked",
                    format!("{name} is already booked by another meeting on {when}"),
                ));
            }
        }
    }
    Ok(())
}
