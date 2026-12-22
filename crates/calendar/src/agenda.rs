//! The agenda: one merged, read-only feed of what is on the calendars of some colleagues in a
//! window, and free/busy.
//!
//! Sources: meetings (always), and, when the caller may read the source module and it is enabled
//! for them, field jobs, open activities (as all-day items on their due date) and absences.
//! Private meetings the caller is not part of appear only as "busy" blocks.

use std::collections::HashMap;

use axum::extract::{Query, State};
use axum::Json;
use chrono::{DateTime, Datelike, Duration, NaiveDate, NaiveTime, Offset, TimeZone, Utc};
use chrono_tz::Tz;
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgConnection};
use tradocraft_chatter::RecordKind;
use tradocraft_core::{AppError, AppResult, AppState, CurrentUser, Permission};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::link::MeetingRecordKind;
use crate::model::{
    event_columns, exceptions_of, AttendeeResponse, EventRow, ExceptionRow, MeetingVisibility,
};
use crate::people::{self, Person};
use crate::recur::{self, Exception, Occurrence};
use crate::resources;
use crate::tz;

type ErrorBody = tradocraft_core::error::ErrorBody;

/// The longest window the agenda and free/busy answer for (a month view with its edges fits).
pub const MAX_WINDOW_DAYS: i64 = 100;
const MAX_USERS: usize = 50;
const MAX_ITEMS: usize = 5000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum AgendaKind {
    /// A meeting the person is invited to.
    Meeting,
    /// A private meeting seen from outside: only that the person is busy.
    Busy,
    FieldJob,
    /// An open activity on a record, on its due date.
    Activity,
    Absence,
}

/// One entry of the agenda. Everything but meetings is read-only and links to its source.
#[derive(Debug, Serialize, ToSchema)]
pub struct AgendaItem {
    /// Unique within the answer: the same meeting on the agendas of two people has two keys.
    pub key: String,
    pub kind: AgendaKind,
    /// Whose agenda the item is on.
    pub user_id: Uuid,
    /// Fixed `Busy` for a private meeting seen from outside.
    pub title: String,
    pub starts_at: DateTime<Utc>,
    /// Exclusive.
    pub ends_at: DateTime<Utc>,
    pub all_day: bool,
    /// First and last (inclusive) day of an all-day item.
    pub start_date: Option<NaiveDate>,
    pub end_date: Option<NaiveDate>,
    pub location: Option<String>,
    /// Meeting: the event. Absent for the other kinds.
    pub event_id: Option<Uuid>,
    /// Meeting of a series: the original start of this occurrence (for `?occurrence=`).
    pub recurrence_id: Option<DateTime<Utc>>,
    /// The person's answer to the meeting.
    pub response: Option<AttendeeResponse>,
    /// Meeting: the caller may change it (they organize it and may write meetings), so the
    /// screens let them move it.
    #[serde(default)]
    pub can_edit: bool,
    /// Further detail by kind: job status, activity kind (`todo`, `call`, `email`, `meeting`),
    /// absence kind (`vacation`, `sick`, `training`, `other`).
    pub sub_kind: Option<String>,
    /// The record the item belongs to: a meeting's linked record, a job (`field_job`), an
    /// activity's record. Absent when the caller may not read it.
    pub link_kind: Option<String>,
    pub link_id: Option<Uuid>,
    /// Where the app shows it, e.g. `/jobs/<id>`.
    pub link_location: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct AgendaUser {
    pub user_id: Uuid,
    pub display_name: String,
    /// The zone the person works in.
    pub time_zone: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct Agenda {
    pub from: DateTime<Utc>,
    pub to: DateTime<Utc>,
    pub users: Vec<AgendaUser>,
    /// Ordered by start.
    pub items: Vec<AgendaItem>,
    /// More items exist than were returned: narrow the window or the people.
    pub truncated: bool,
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct AgendaQuery {
    /// Start of the window.
    pub from: DateTime<Utc>,
    /// End of the window (exclusive); at most 100 days after `from`.
    pub to: DateTime<Utc>,
    /// Comma-separated user ids. With `teams`, the union. Default: the caller.
    pub users: Option<String>,
    /// Comma-separated team ids: all their members.
    pub teams: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct BusyBlock {
    pub starts_at: DateTime<Utc>,
    pub ends_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct FreeBusyUser {
    pub user_id: Uuid,
    pub display_name: String,
    /// Merged: blocks that touch or overlap are one.
    pub busy: Vec<BusyBlock>,
    /// The times of the window outside the person's working hours (the working hours of the
    /// planning: their own, else the company's). Empty when no working hours are set.
    /// Not required, so that a client also reads the answer of a server from before working
    /// hours, which leaves it out.
    #[schema(required = false)]
    pub outside_hours: Vec<BusyBlock>,
}

/// When a room or another resource is booked (ADR 0137).
#[derive(Debug, Serialize, ToSchema)]
pub struct FreeBusyResource {
    pub resource_id: Uuid,
    pub name: String,
    /// Merged: blocks that touch or overlap are one.
    pub busy: Vec<BusyBlock>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct FreeBusy {
    pub from: DateTime<Utc>,
    pub to: DateTime<Utc>,
    pub users: Vec<FreeBusyUser>,
    /// The resources asked for, in the order of their names. Not required, so that a client
    /// also reads the answer of a server from before resources, which leaves it out.
    #[schema(required = false)]
    pub resources: Vec<FreeBusyResource>,
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct FreeBusyQuery {
    pub from: DateTime<Utc>,
    pub to: DateTime<Utc>,
    /// Comma-separated user ids. Default: the caller.
    pub users: Option<String>,
    pub teams: Option<String>,
    /// Comma-separated ids of rooms and other resources (ADR 0137).
    pub resources: Option<String>,
    /// Leave this meeting out, when its own times are being edited.
    pub exclude_event: Option<Uuid>,
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct SuggestionQuery {
    /// Start of the search: no time before it (nor before now) is suggested.
    pub from: DateTime<Utc>,
    /// End of the search: a suggested meeting ends by then. At most 100 days after `from`.
    pub to: DateTime<Utc>,
    /// Length of the meeting, 5 to 1440 minutes.
    #[param(minimum = 5, maximum = 1440)]
    pub duration_minutes: i64,
    /// Comma-separated user ids. Default: the caller.
    pub users: Option<String>,
    pub teams: Option<String>,
    /// Comma-separated ids of rooms and other resources that must be free too (ADR 0137).
    pub resources: Option<String>,
    /// Leave this meeting out, when its own times are being looked for.
    pub exclude_event: Option<Uuid>,
    /// How many times to suggest, 1 to 20; 5 by default.
    #[param(minimum = 1, maximum = 20)]
    pub limit: Option<usize>,
    /// Also outside working hours. Without this, the planning's working hours count (own, else
    /// the company's, else Monday to Friday 08:00-17:00 in the planning's zone).
    #[serde(default)]
    pub any_time: bool,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct Suggestions {
    /// Times when everybody and every resource asked for is free (and, unless `any_time`,
    /// within the people's working hours), earliest first, starting on a quarter of an hour.
    pub slots: Vec<BusyBlock>,
}

fn parse_ids(what: &str, s: Option<&str>) -> AppResult<Vec<Uuid>> {
    let Some(s) = s.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(Vec::new());
    };
    let ids: Result<Vec<Uuid>, _> = s.split(',').map(|p| p.trim().parse()).collect();
    let ids =
        ids.map_err(|_| AppError::Validation(format!("{what} is a comma-separated list of ids")))?;
    if ids.len() > 200 {
        return Err(AppError::Validation(format!("too many {what}")));
    }
    Ok(ids)
}

fn check_window(from: DateTime<Utc>, to: DateTime<Utc>) -> AppResult<()> {
    if to <= from {
        return Err(AppError::Validation("to must be after from".into()));
    }
    if to - from > Duration::days(MAX_WINDOW_DAYS) {
        return Err(AppError::Validation(format!(
            "the window is at most {MAX_WINDOW_DAYS} days"
        )));
    }
    Ok(())
}

/// The colleagues an agenda is asked for: the named users and the members of the named teams,
/// else the caller. Every named user must be an active colleague.
async fn resolve_people(
    conn: &mut PgConnection,
    user: &CurrentUser,
    users: Option<&str>,
    teams: Option<&str>,
) -> AppResult<Vec<Person>> {
    let mut ids = parse_ids("users", users)?;
    let named = ids.clone();
    let team_ids = parse_ids("teams", teams)?;
    if !team_ids.is_empty() {
        ids.extend(
            tradocraft_helpdesk::teams::team_member_ids(conn, user.company_id, &team_ids).await?,
        );
    }
    if ids.is_empty() {
        ids.push(user.user_id);
    }
    ids.sort();
    ids.dedup();
    if ids.len() > MAX_USERS {
        return Err(AppError::Validation(format!(
            "at most {MAX_USERS} people at a time"
        )));
    }
    let found = people::load(conn, user.company_id, &ids).await?;
    // Every colleague named is there; a team's inactive members are left out.
    if named
        .iter()
        .any(|id| !found.iter().any(|p| p.user_id == *id))
    {
        return Err(AppError::Validation(
            "a user is not an active colleague".into(),
        ));
    }
    Ok(found)
}

/// One occurrence of a meeting on one person's agenda.
pub(crate) struct MeetingOcc {
    pub row: EventRow,
    pub user_id: Uuid,
    pub response: AttendeeResponse,
    /// The viewer organizes or attends the meeting.
    pub involved: bool,
    pub occ: Occurrence,
    pub exc: Option<ExceptionRow>,
}

#[derive(FromRow)]
struct MeetingRow {
    #[sqlx(flatten)]
    event: EventRow,
    agenda_user: Uuid,
    my_response: String,
    involved: bool,
}

/// The confirmed meetings of `user_ids` with an occurrence in the window, expanded. Meetings the
/// person declined are left out. `viewer` decides `involved`.
pub(crate) async fn meeting_occurrences(
    conn: &mut PgConnection,
    company_id: Uuid,
    viewer: Uuid,
    user_ids: &[Uuid],
    from: DateTime<Utc>,
    to: DateTime<Utc>,
    exclude_event: Option<Uuid>,
) -> AppResult<(Vec<MeetingOcc>, bool)> {
    let rows: Vec<MeetingRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT {}, a.user_id AS agenda_user, a.response AS my_response,
                (e.organizer_id = $2 OR EXISTS (SELECT 1 FROM calendar.attendees v
                                                WHERE v.event_id = e.id AND v.user_id = $2)) AS involved
         FROM calendar.events e
         JOIN core.users o ON o.id = e.organizer_id
         JOIN calendar.attendees a ON a.event_id = e.id AND a.user_id = ANY($3)
         WHERE e.company_id = $1 AND e.status = 'confirmed' AND a.response <> 'declined'
           AND (e.starts_at < $5
                OR (e.rrule IS NOT NULL AND EXISTS (
                    SELECT 1 FROM calendar.exceptions x
                    WHERE x.event_id = e.id AND NOT x.cancelled AND x.starts_at < $5)))
           AND (e.ends_at >= $4 OR e.rrule IS NOT NULL)
           AND ($6::uuid IS NULL OR e.id <> $6)
         ORDER BY e.starts_at, e.id",
        event_columns!()
    )))
    .bind(company_id)
    .bind(viewer)
    .bind(user_ids)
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
    let mut expanded: HashMap<Uuid, (Vec<Occurrence>, Vec<ExceptionRow>)> = HashMap::new();
    let mut truncated = false;
    let mut out = Vec::new();
    for r in rows {
        let id = r.event.id;
        if let std::collections::hash_map::Entry::Vacant(e) = expanded.entry(id) {
            let own: Vec<ExceptionRow> =
                excs.iter().filter(|x| x.event_id == id).cloned().collect();
            let plain: Vec<Exception> = own.iter().map(ExceptionRow::as_exception).collect();
            let x = recur::expand(&r.event.timing(), &plain, from, to).unwrap_or_default();
            truncated |= x.truncated;
            e.insert((x.occurrences, own));
        }
        let (occs, own) = &expanded[&id];
        for o in occs {
            out.push(MeetingOcc {
                row: r.event.clone(),
                user_id: r.agenda_user,
                response: AttendeeResponse::parse(&r.my_response)
                    .unwrap_or(AttendeeResponse::NeedsAction),
                involved: r.involved,
                occ: o.clone(),
                exc: o.exception.and_then(|i| own.get(i)).cloned(),
            });
        }
        if out.len() > MAX_ITEMS {
            truncated = true;
            break;
        }
    }
    Ok((out, truncated))
}

/// Gives a private meeting's busy block a key made of what the block shows (whose agenda, when),
/// not of the meeting: the same meeting must not be recognisable across colleagues' agendas.
fn hide_busy_keys(items: &mut [AgendaItem]) {
    let mut seen: HashMap<String, usize> = HashMap::new();
    for item in items.iter_mut().filter(|i| i.kind == AgendaKind::Busy) {
        let base = format!(
            "busy:{}:{}:{}",
            item.user_id,
            item.starts_at.timestamp(),
            item.ends_at.timestamp()
        );
        let n = seen.entry(base.clone()).or_default();
        item.key = format!("{base}:{n}");
        *n += 1;
    }
}

fn day_bounds(tz: Tz, from: DateTime<Utc>, to: DateTime<Utc>) -> (NaiveDate, NaiveDate) {
    (
        tz::to_local(tz, from).date(),
        // `to` is exclusive; the last day is the one of the instant just before it.
        tz::to_local(tz, to - Duration::nanoseconds(1)).date(),
    )
}

fn dated_item(
    tz: Tz,
    key: String,
    kind: AgendaKind,
    user_id: Uuid,
    title: String,
    first: NaiveDate,
    last: NaiveDate,
) -> AgendaItem {
    AgendaItem {
        key,
        kind,
        user_id,
        title,
        starts_at: tz::local_midnight(tz, first),
        ends_at: tz::local_midnight(tz, last + Duration::days(1)),
        all_day: true,
        start_date: Some(first),
        end_date: Some(last),
        location: None,
        event_id: None,
        recurrence_id: None,
        response: None,
        can_edit: false,
        sub_kind: None,
        link_kind: None,
        link_id: None,
        link_location: None,
    }
}

fn meeting_item(user: &CurrentUser, m: &MeetingOcc) -> AgendaItem {
    let row = &m.row;
    let tz = row.tz();
    let key = format!(
        "meeting:{}:{}:{}",
        row.id,
        m.occ.recurrence_id.map(|r| r.timestamp()).unwrap_or(0),
        m.user_id
    );
    let (start_date, end_date) = if row.all_day {
        let first = tz::to_local(tz, m.occ.starts_at).date();
        let last = (tz::to_local(tz, m.occ.ends_at) - Duration::seconds(1))
            .date()
            .max(first);
        (Some(first), Some(last))
    } else {
        (None, None)
    };
    let hidden = !m.involved && row.visibility == MeetingVisibility::Private.as_str();
    let exc = m.exc.as_ref();
    let link = row.link().filter(|(k, _)| user.can(k.read_permission()));
    AgendaItem {
        key,
        kind: if hidden {
            AgendaKind::Busy
        } else {
            AgendaKind::Meeting
        },
        user_id: m.user_id,
        title: if hidden {
            "Busy".into()
        } else {
            exc.and_then(|x| x.title.clone())
                .unwrap_or_else(|| row.title.clone())
        },
        starts_at: m.occ.starts_at,
        ends_at: m.occ.ends_at,
        all_day: row.all_day,
        start_date,
        end_date,
        location: if hidden {
            None
        } else {
            let l = exc
                .and_then(|x| x.location.clone())
                .unwrap_or_else(|| row.location.clone());
            Some(l).filter(|l| !l.is_empty())
        },
        event_id: if hidden { None } else { Some(row.id) },
        recurrence_id: if hidden { None } else { m.occ.recurrence_id },
        response: if hidden { None } else { Some(m.response) },
        can_edit: !hidden
            && row.organizer_id == user.user_id
            && user.can(tradocraft_core::Permission::CalendarWrite),
        sub_kind: None,
        link_kind: if hidden {
            None
        } else {
            link.map(|(k, _)| k.as_str().to_string())
        },
        link_id: if hidden { None } else { link.map(|(_, i)| i) },
        link_location: if hidden {
            None
        } else {
            link.map(|(k, i)| k.location(i))
        },
    }
}

#[utoipa::path(get, path = "/calendar/agenda", tag = "calendar", operation_id = "calendar_agenda",
    params(AgendaQuery),
    responses((status = 200, body = Agenda), (status = 403, body = ErrorBody),
              (status = 422, body = ErrorBody)))]
pub(crate) async fn agenda(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(q): Query<AgendaQuery>,
) -> AppResult<Json<Agenda>> {
    user.require(Permission::CalendarRead)?;
    check_window(q.from, q.to)?;
    let mut conn = state.db.acquire().await?;
    let who = resolve_people(&mut conn, &user, q.users.as_deref(), q.teams.as_deref()).await?;
    let ids: Vec<Uuid> = who.iter().map(|p| p.user_id).collect();
    let viewer_tz = crate::events::caller_zone(&mut conn, &user).await?;
    let (first_day, last_day) = day_bounds(viewer_tz, q.from, q.to);

    let (meetings, mut truncated) = meeting_occurrences(
        &mut conn,
        user.company_id,
        user.user_id,
        &ids,
        q.from,
        q.to,
        None,
    )
    .await?;
    let mut items: Vec<AgendaItem> = meetings.iter().map(|m| meeting_item(&user, m)).collect();

    if user.can(Permission::FieldRead) {
        let jobs = tradocraft_fieldservice::agenda_jobs(
            &mut conn,
            user.company_id,
            Some(&user),
            &ids,
            q.from,
            q.to,
        )
        .await?;
        truncated |= jobs.len() >= tradocraft_fieldservice::AGENDA_JOBS_LIMIT;
        for j in jobs {
            items.push(AgendaItem {
                key: format!("field_job:{}:{}", j.id, j.technician_id),
                kind: AgendaKind::FieldJob,
                user_id: j.technician_id,
                title: format!("{} {}", j.number, j.title),
                starts_at: j.scheduled_start,
                ends_at: j.scheduled_end.max(j.scheduled_start),
                all_day: false,
                start_date: None,
                end_date: None,
                location: Some(j.city).filter(|c| !c.is_empty()),
                event_id: None,
                recurrence_id: None,
                response: None,
                can_edit: false,
                sub_kind: Some(j.status),
                link_kind: Some("field_job".into()),
                link_id: Some(j.id),
                link_location: Some(format!("/jobs/{}", j.id)),
            });
        }
    }
    let activities = tradocraft_chatter::open_activities(
        &mut conn,
        user.company_id,
        &ids,
        Some(first_day),
        last_day,
    )
    .await?;
    truncated |= activities.len() >= tradocraft_chatter::OPEN_ACTIVITIES_LIMIT;
    for a in activities {
        let Some(kind) =
            RecordKind::parse(&a.record_kind).filter(|k| user.can(k.read_permission()))
        else {
            continue;
        };
        let link = MeetingRecordKind::parse(kind.as_str());
        let mut item = dated_item(
            viewer_tz,
            format!("activity:{}", a.id),
            AgendaKind::Activity,
            a.assignee_id,
            a.summary,
            a.due_date,
            a.due_date,
        );
        item.sub_kind = Some(a.kind);
        item.link_kind = Some(kind.as_str().to_string());
        item.link_id = Some(a.record_id);
        item.link_location = link.map(|l| l.location(a.record_id));
        items.push(item);
    }
    if user.can(Permission::PlanningRead) {
        // An absence covers the colleague's own days, in their zone, as free/busy reads it.
        let (first, last) = absence_days(q.from, q.to);
        let absences =
            tradocraft_planning::agenda_absences(&mut conn, user.company_id, &ids, first, last)
                .await?;
        truncated |= absences.len() >= tradocraft_planning::AGENDA_ABSENCES_LIMIT;
        for a in absences {
            let zone = who
                .iter()
                .find(|p| p.user_id == a.user_id)
                .map_or(viewer_tz, Person::tz);
            let mut item = dated_item(
                zone,
                format!("absence:{}", a.id),
                AgendaKind::Absence,
                a.user_id,
                "Absence".into(),
                a.from_date,
                a.to_date,
            );
            if item.starts_at >= q.to || item.ends_at <= q.from {
                continue;
            }
            item.sub_kind = Some(a.kind);
            items.push(item);
        }
    }
    hide_busy_keys(&mut items);
    items.sort_by(|a, b| (a.starts_at, &a.key).cmp(&(b.starts_at, &b.key)));
    if items.len() > MAX_ITEMS {
        items.truncate(MAX_ITEMS);
        truncated = true;
    }
    Ok(Json(Agenda {
        from: q.from,
        to: q.to,
        users: who
            .iter()
            .map(|p| AgendaUser {
                user_id: p.user_id,
                display_name: p.display_name.clone(),
                time_zone: p.tz().name().to_string(),
            })
            .collect(),
        items,
        truncated,
    }))
}

type Block = (DateTime<Utc>, DateTime<Utc>);

/// Sorts blocks and joins the ones that overlap or touch.
pub(crate) fn merge_blocks(mut blocks: Vec<Block>) -> Vec<Block> {
    blocks.retain(|(s, e)| e > s);
    blocks.sort();
    let mut out: Vec<Block> = Vec::new();
    for (s, e) in blocks {
        match out.last_mut() {
            Some(last) if s <= last.1 => last.1 = last.1.max(e),
            _ => out.push((s, e)),
        }
    }
    out
}

#[utoipa::path(get, path = "/calendar/free-busy", tag = "calendar", operation_id = "calendar_free_busy",
    params(FreeBusyQuery),
    responses((status = 200, body = FreeBusy), (status = 403, body = ErrorBody),
              (status = 422, body = ErrorBody)))]
pub(crate) async fn free_busy(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(q): Query<FreeBusyQuery>,
) -> AppResult<Json<FreeBusy>> {
    user.require(Permission::CalendarRead)?;
    check_window(q.from, q.to)?;
    let mut conn = state.db.acquire().await?;
    let who = resolve_people(&mut conn, &user, q.users.as_deref(), q.teams.as_deref()).await?;
    let mut blocks = busy_of(&mut conn, &user, &who, q.from, q.to, q.exclude_event).await?;
    let mut outside = outside_hours(&mut conn, user.company_id, &who, q.from, q.to, false).await?;
    let asked = resources::resolve(
        &mut conn,
        user.company_id,
        &parse_ids("resources", q.resources.as_deref())?,
    )
    .await?;
    let ids: Vec<Uuid> = asked.iter().map(|r| r.id).collect();
    let mut booked = resources::busy(
        &mut conn,
        user.company_id,
        &ids,
        q.from,
        q.to,
        q.exclude_event,
    )
    .await?;
    let shown = |b: Vec<Block>| {
        b.into_iter()
            .filter(|(s, e)| *s < q.to && *e > q.from)
            .map(|(s, e)| BusyBlock {
                starts_at: s,
                ends_at: e,
            })
            .collect()
    };
    let users = who
        .iter()
        .map(|p| FreeBusyUser {
            user_id: p.user_id,
            display_name: p.display_name.clone(),
            busy: shown(merge_blocks(blocks.remove(&p.user_id).unwrap_or_default())),
            outside_hours: shown(outside.remove(&p.user_id).unwrap_or_default()),
        })
        .collect();
    let resources = asked
        .into_iter()
        .map(|r| FreeBusyResource {
            busy: shown(merge_blocks(booked.remove(&r.id).unwrap_or_default())),
            resource_id: r.id,
            name: r.name,
        })
        .collect();
    Ok(Json(FreeBusy {
        from: q.from,
        to: q.to,
        users,
        resources,
    }))
}

/// Times when all the people are free for a meeting of the given length.
#[utoipa::path(get, path = "/calendar/suggestions", tag = "calendar", operation_id = "calendar_suggestions",
    params(SuggestionQuery),
    responses((status = 200, body = Suggestions), (status = 403, body = ErrorBody),
              (status = 422, body = ErrorBody)))]
pub(crate) async fn suggestions(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(q): Query<SuggestionQuery>,
) -> AppResult<Json<Suggestions>> {
    user.require(Permission::CalendarRead)?;
    check_window(q.from, q.to)?;
    if !(5..=1440).contains(&q.duration_minutes) {
        return Err(AppError::Validation(
            "the length is 5 to 1440 minutes".into(),
        ));
    }
    let limit = q.limit.unwrap_or(5);
    if !(1..=20).contains(&limit) {
        return Err(AppError::Validation("suggest 1 to 20 times".into()));
    }
    let mut conn = state.db.acquire().await?;
    let who = resolve_people(&mut conn, &user, q.users.as_deref(), q.teams.as_deref()).await?;
    let mut all: Vec<Block> = busy_of(&mut conn, &user, &who, q.from, q.to, q.exclude_event)
        .await?
        .into_values()
        .flatten()
        .collect();
    let asked = parse_ids("resources", q.resources.as_deref())?;
    resources::resolve(&mut conn, user.company_id, &asked).await?;
    all.extend(
        resources::busy(
            &mut conn,
            user.company_id,
            &asked,
            q.from,
            q.to,
            q.exclude_event,
        )
        .await?
        .into_values()
        .flatten(),
    );
    if !q.any_time {
        all.extend(
            outside_hours(&mut conn, user.company_id, &who, q.from, q.to, true)
                .await?
                .into_values()
                .flatten(),
        );
    }
    let from = q.from.max(Utc::now());
    let slots = free_slots(
        &merge_blocks(all),
        from,
        q.to,
        Duration::minutes(q.duration_minutes),
        limit,
    )
    .into_iter()
    .map(|(s, e)| BusyBlock {
        starts_at: s,
        ends_at: e,
    })
    .collect();
    Ok(Json(Suggestions { slots }))
}

/// The blocks of each person in which they are busy: meetings, field jobs and absences, not
/// merged. An error rather than an incomplete answer, in which a gap would read as free time.
async fn busy_of(
    conn: &mut PgConnection,
    user: &CurrentUser,
    who: &[Person],
    from: DateTime<Utc>,
    to: DateTime<Utc>,
    exclude_event: Option<Uuid>,
) -> AppResult<HashMap<Uuid, Vec<Block>>> {
    let ids: Vec<Uuid> = who.iter().map(|p| p.user_id).collect();
    let (meetings, cut) = meeting_occurrences(
        &mut *conn,
        user.company_id,
        user.user_id,
        &ids,
        from,
        to,
        exclude_event,
    )
    .await?;
    // Only that someone is busy is told, never why: field jobs and absences count for everybody.
    let jobs =
        tradocraft_fieldservice::agenda_jobs(&mut *conn, user.company_id, None, &ids, from, to)
            .await?;
    if cut || jobs.len() >= tradocraft_fieldservice::AGENDA_JOBS_LIMIT {
        return Err(AppError::Validation(
            "too much is planned in this window to answer completely: ask for fewer people or a shorter period".into(),
        ));
    }
    let mut blocks: HashMap<Uuid, Vec<Block>> = HashMap::new();
    for m in &meetings {
        blocks
            .entry(m.user_id)
            .or_default()
            .push((m.occ.starts_at, m.occ.ends_at));
    }
    for j in jobs {
        blocks
            .entry(j.technician_id)
            .or_default()
            .push((j.scheduled_start, j.scheduled_end));
    }
    let (first, last) = absence_days(from, to);
    let absences =
        tradocraft_planning::agenda_absences(&mut *conn, user.company_id, &ids, first, last)
            .await?;
    if absences.len() >= tradocraft_planning::AGENDA_ABSENCES_LIMIT {
        return Err(AppError::Validation(
            "too much is planned in this window to answer completely: ask for fewer people or a shorter period".into(),
        ));
    }
    for a in absences {
        if let Some(p) = who.iter().find(|p| p.user_id == a.user_id) {
            let z = p.tz();
            blocks.entry(a.user_id).or_default().push((
                tz::local_midnight(z, a.from_date),
                tz::local_midnight(z, a.to_date + Duration::days(1)),
            ));
        }
    }
    Ok(blocks)
}

/// A block of working hours on a weekday (1 = Monday), in wall-clock time.
type HoursSlot = (u32, NaiveTime, NaiveTime);

/// Monday to Friday 08:00-17:00: what the planning assumes when it suggests a time for someone
/// without working hours.
fn assumed_hours() -> Vec<HoursSlot> {
    let (start, end) = (
        NaiveTime::from_hms_opt(8, 0, 0).unwrap_or_default(),
        NaiveTime::from_hms_opt(17, 0, 0).unwrap_or_default(),
    );
    (1..=5).map(|w| (w, start, end)).collect()
}

/// The times of `from..to` outside each person's working hours: those of the planning, their
/// own or else the company's, in the planning's zone. Without any, nobody is outside them, or,
/// with `assume`, the [`assumed_hours`] apply (as when the planning suggests a time).
async fn outside_hours(
    conn: &mut PgConnection,
    company_id: Uuid,
    who: &[Person],
    from: DateTime<Utc>,
    to: DateTime<Utc>,
    assume: bool,
) -> AppResult<HashMap<Uuid, Vec<Block>>> {
    let ids: Vec<Uuid> = who.iter().map(|p| p.user_id).collect();
    let rows: Vec<(Option<Uuid>, i16, NaiveTime, NaiveTime)> = sqlx::query_as(
        "SELECT user_id, weekday, start_time, end_time FROM planning.working_hours
         WHERE company_id = $1 AND (user_id = ANY($2) OR user_id IS NULL)",
    )
    .bind(company_id)
    .bind(&ids)
    .fetch_all(&mut *conn)
    .await?;
    if rows.is_empty() && !assume {
        return Ok(HashMap::new());
    }
    let zone = tradocraft_planning::calendar::load_settings(&mut *conn, company_id)
        .await?
        .timezone;
    let zone = tz::parse(&zone).unwrap_or(chrono_tz::Europe::Brussels);
    let of = |u: Option<Uuid>| -> Vec<HoursSlot> {
        rows.iter()
            .filter(|r| r.0 == u)
            .map(|r| (u32::try_from(r.1).unwrap_or(0), r.2, r.3))
            .collect()
    };
    let mut defaults = of(None);
    if defaults.is_empty() && assume {
        defaults = assumed_hours();
    }
    let mut out = HashMap::new();
    for id in ids {
        let own = of(Some(id));
        let slots = if own.is_empty() { &defaults } else { &own };
        if slots.is_empty() {
            continue;
        }
        let working = working_blocks(zone, slots, from, to);
        out.insert(id, outside(&working, from, to));
    }
    Ok(out)
}

/// The offset from UTC of `zone` at `t`, in seconds.
fn offset_at(zone: Tz, t: DateTime<Utc>) -> i32 {
    zone.offset_from_utc_datetime(&t.naive_utc())
        .fix()
        .local_minus_utc()
}

/// `from..to` cut where the zone changes its offset: `(start, end, offset in seconds)`.
fn offset_spans(zone: Tz, from: DateTime<Utc>, to: DateTime<Utc>) -> Vec<(Block, i32)> {
    let mut spans = Vec::new();
    let (mut start, mut off) = (from, offset_at(zone, from));
    let mut at = from;
    while at < to {
        // No zone changes its offset twice within an hour. Changes fall on whole seconds, so
        // the search runs over whole seconds and ends on the exact instant of the change: the
        // first second with the new offset.
        let next = (at + Duration::hours(1)).min(to);
        if offset_at(zone, next) != off {
            let second = |s: i64| DateTime::from_timestamp(s, 0).unwrap_or(next);
            let (mut lo, mut hi) = (at.timestamp(), next.timestamp());
            if second(hi) < next {
                hi += 1;
            }
            while hi - lo > 1 {
                let mid = lo + (hi - lo) / 2;
                if offset_at(zone, second(mid)) == off {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            let change = second(hi).clamp(at, next);
            spans.push(((start, change), off));
            (start, off) = (change, offset_at(zone, change));
        }
        at = next;
    }
    spans.push(((start, to), off));
    spans
}

/// The working hours within `from..to`, merged, as instants. Each block lies within one stretch
/// of constant offset, so every instant in it reads as a working-hours clock time: when the
/// clocks go back, the repeated hour counts only where its clock time is within the hours, and
/// when they go forward the skipped clock times count for nothing.
fn working_blocks(
    zone: Tz,
    slots: &[HoursSlot],
    from: DateTime<Utc>,
    to: DateTime<Utc>,
) -> Vec<Block> {
    let mut blocks = Vec::new();
    for ((a, b), off) in offset_spans(zone, from, to) {
        let off = Duration::seconds(i64::from(off));
        let (first, last) = ((a + off).date_naive(), (b + off).date_naive());
        for day in first.iter_days().take_while(|d| *d <= last) {
            let weekday = day.weekday().number_from_monday();
            for (_, s, e) in slots.iter().filter(|(w, _, _)| *w == weekday) {
                let start = (day.and_time(*s) - off).and_utc().max(a);
                let end = (day.and_time(*e) - off).and_utc().min(b);
                if start < end {
                    blocks.push((start, end));
                }
            }
        }
    }
    merge_blocks(blocks)
}

/// What of `from..to` the merged blocks `inside` leave free.
fn outside(inside: &[Block], from: DateTime<Utc>, to: DateTime<Utc>) -> Vec<Block> {
    let mut out = Vec::new();
    let mut at = from;
    for (s, e) in inside {
        if *s > at {
            out.push((at, (*s).min(to)));
        }
        at = at.max(*e);
        if at >= to {
            break;
        }
    }
    if at < to {
        out.push((at, to));
    }
    out.retain(|(s, e)| e > s);
    out
}

/// The first instant at or after `t` on a quarter of an hour (which is one in every zone).
fn quarter_up(t: DateTime<Utc>) -> DateTime<Utc> {
    let q = 15 * 60;
    let secs = t.timestamp();
    let up = secs.div_euclid(q) * q
        + if secs.rem_euclid(q) == 0 && t.timestamp_subsec_nanos() == 0 {
            0
        } else {
            q
        };
    DateTime::from_timestamp(up, 0).unwrap_or(t)
}

/// Up to `limit` times of `length` within `from..to` that touch none of the merged `busy`
/// blocks, earliest first, each starting on a quarter of an hour, one after the other.
fn free_slots(
    busy: &[Block],
    from: DateTime<Utc>,
    to: DateTime<Utc>,
    length: Duration,
    limit: usize,
) -> Vec<Block> {
    let mut out = Vec::new();
    let mut at = quarter_up(from);
    while out.len() < limit && at + length <= to {
        let end = at + length;
        match busy.iter().find(|(s, e)| *s < end && *e > at) {
            Some((_, e)) => at = quarter_up(*e),
            None => {
                out.push((at, end));
                at = quarter_up(end);
            }
        }
    }
    out
}

/// The dates to read absences on for the window `from`..`to`: every date some zone is on during
/// it. Zones lie at most 14 hours from UTC, so the UTC dates a day wider hold them all; the
/// absences found are then placed in their person's zone and filtered to the window.
fn absence_days(from: DateTime<Utc>, to: DateTime<Utc>) -> (NaiveDate, NaiveDate) {
    day_bounds(
        chrono_tz::UTC,
        from - Duration::days(1),
        to + Duration::days(1),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t(s: &str) -> DateTime<Utc> {
        DateTime::parse_from_rfc3339(s).unwrap().with_timezone(&Utc)
    }

    #[test]
    fn working_hours_leave_the_rest_of_the_window_outside() {
        let nine = NaiveTime::from_hms_opt(9, 0, 0).unwrap();
        let five = NaiveTime::from_hms_opt(17, 0, 0).unwrap();
        // Monday to Friday, 09:00-17:00 in Brussels; Friday 26 March to Monday 29 March 2027,
        // over the night the clocks go forward.
        let slots: Vec<HoursSlot> = (1..=5).map(|d| (d, nine, five)).collect();
        let (from, to) = (t("2027-03-26T00:00:00Z"), t("2027-03-30T00:00:00Z"));
        let working = working_blocks(chrono_tz::Europe::Brussels, &slots, from, to);
        assert_eq!(
            outside(&working, from, to),
            [
                (t("2027-03-26T00:00:00Z"), t("2027-03-26T08:00:00Z")),
                (t("2027-03-26T16:00:00Z"), t("2027-03-29T07:00:00Z")),
                (t("2027-03-29T15:00:00Z"), t("2027-03-30T00:00:00Z")),
            ]
        );
        assert_eq!(outside(&[], from, to), [(from, to)]);
    }

    #[test]
    fn a_repeated_hour_counts_only_where_its_clock_time_is_within_the_hours() {
        // Sunday 31 October 2027, Brussels: at 01:00 UTC the clocks go back from 03:00 to 02:00.
        // Hours 02:30-03:30 are 00:30-01:00 UTC (summer time) and 01:30-02:30 UTC (winter
        // time); 01:00-01:30 UTC reads 02:00-02:30, before the hours.
        let slots: Vec<HoursSlot> = vec![(
            7,
            NaiveTime::from_hms_opt(2, 30, 0).unwrap(),
            NaiveTime::from_hms_opt(3, 30, 0).unwrap(),
        )];
        let (from, to) = (t("2027-10-30T22:00:00Z"), t("2027-10-31T23:00:00Z"));
        assert_eq!(
            working_blocks(chrono_tz::Europe::Brussels, &slots, from, to),
            [
                (t("2027-10-31T00:30:00Z"), t("2027-10-31T01:00:00Z")),
                (t("2027-10-31T01:30:00Z"), t("2027-10-31T02:30:00Z")),
            ]
        );
        // A window that starts off a whole second still finds the change at exactly 01:00 UTC.
        let from = t("2027-10-31T00:05:00.123456789Z");
        let working = working_blocks(chrono_tz::Europe::Brussels, &slots, from, to);
        assert_eq!(
            working[0],
            (t("2027-10-31T00:30:00Z"), t("2027-10-31T01:00:00Z"))
        );
        let spans = offset_spans(chrono_tz::Europe::Brussels, from, to);
        assert_eq!(spans.len(), 2);
        assert_eq!(spans[0].0 .1, t("2027-10-31T01:00:00Z"));
        // On the night the clocks go forward (28 March 2027, 02:00 becomes 03:00), the skipped
        // half hour is not worked: only 03:00-03:30 summer time, 01:00-01:30 UTC.
        let (from, to) = (t("2027-03-27T22:00:00Z"), t("2027-03-28T22:00:00Z"));
        assert_eq!(
            working_blocks(chrono_tz::Europe::Brussels, &slots, from, to),
            [(t("2027-03-28T01:00:00Z"), t("2027-03-28T01:30:00Z"))]
        );
    }

    #[test]
    fn free_times_start_on_a_quarter_and_skip_what_is_busy() {
        assert_eq!(
            quarter_up(t("2027-04-06T08:00:00Z")),
            t("2027-04-06T08:00:00Z")
        );
        assert_eq!(
            quarter_up(t("2027-04-06T08:00:01Z")),
            t("2027-04-06T08:15:00Z")
        );
        let busy = [
            (t("2027-04-06T09:10:00Z"), t("2027-04-06T10:00:00Z")),
            (t("2027-04-06T10:40:00Z"), t("2027-04-06T11:00:00Z")),
        ];
        let found = free_slots(
            &busy,
            t("2027-04-06T08:05:00Z"),
            t("2027-04-06T12:00:00Z"),
            Duration::minutes(30),
            4,
        );
        assert_eq!(
            found,
            [
                (t("2027-04-06T08:15:00Z"), t("2027-04-06T08:45:00Z")),
                (t("2027-04-06T10:00:00Z"), t("2027-04-06T10:30:00Z")),
                (t("2027-04-06T11:00:00Z"), t("2027-04-06T11:30:00Z")),
                (t("2027-04-06T11:30:00Z"), t("2027-04-06T12:00:00Z")),
            ]
        );
    }

    #[test]
    fn overlapping_and_touching_blocks_become_one() {
        let merged = merge_blocks(vec![
            (t("2027-04-06T10:00:00Z"), t("2027-04-06T11:00:00Z")),
            (t("2027-04-06T08:00:00Z"), t("2027-04-06T09:00:00Z")),
            (t("2027-04-06T09:00:00Z"), t("2027-04-06T10:30:00Z")),
            (t("2027-04-06T13:00:00Z"), t("2027-04-06T13:00:00Z")),
            (t("2027-04-06T14:00:00Z"), t("2027-04-06T15:00:00Z")),
        ]);
        assert_eq!(
            merged,
            vec![
                (t("2027-04-06T08:00:00Z"), t("2027-04-06T11:00:00Z")),
                (t("2027-04-06T14:00:00Z"), t("2027-04-06T15:00:00Z")),
            ]
        );
    }

    #[test]
    fn id_lists_are_parsed_and_bad_ones_refused() {
        let a = Uuid::from_u128(1);
        let b = Uuid::from_u128(2);
        assert_eq!(
            parse_ids("users", Some(&format!("{a}, {b}"))).unwrap(),
            vec![a, b]
        );
        assert!(parse_ids("users", Some("")).unwrap().is_empty());
        assert!(parse_ids("users", Some("x,y")).is_err());
    }

    #[test]
    fn the_window_is_ordered_and_bounded() {
        assert!(check_window(t("2027-04-06T00:00:00Z"), t("2027-04-06T00:00:00Z")).is_err());
        assert!(check_window(t("2027-04-06T00:00:00Z"), t("2027-12-06T00:00:00Z")).is_err());
        assert!(check_window(t("2027-04-06T00:00:00Z"), t("2027-05-17T00:00:00Z")).is_ok());
    }
}
