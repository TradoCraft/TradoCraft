//! Meetings in the organizer's Microsoft 365 calendar (ADR 0128).
//!
//! A company connects its Entra application (tenant, client id, and the name of the worker
//! variable that holds the secret, like a helpdesk mailbox). A person then switches on the sync in
//! their calendar settings. Meetings they organize from then on are marked `synced_to =
//! 'microsoft'` when they are made, and the worker writes them to the person's Exchange Online
//! calendar ([`sync`]). Exchange sends the invitations and collects the answers, which the worker
//! reads back, so TradoCraft sends no iCalendar mail for those meetings (`invites`).
//!
//! The sync goes one way: a meeting changed in Outlook is not read back; the next change in
//! TradoCraft writes over it (one deleted in Outlook is made again).
//!
//! A meeting Exchange may have sent invitations for (`submitted_at` set) stays Exchange's: its
//! attendees know it under Exchange's UID and organizer, so iCalendar mail could not update or
//! cancel it. While the connection is off its changes wait, and the tenant cannot be changed nor
//! the connection removed while such meetings are still to come. A meeting that never reached
//! Exchange goes back to iCalendar mail when the connection is switched off (`release`).

mod graph;
mod mapping;
mod sync;

use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgConnection};
use tradocraft_core::audit;
use tradocraft_core::{AppError, AppResult, AppState, CurrentUser, Permission};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::model::{exceptions_of, EventRow, ExceptionRow, EVENT_SELECT};
use crate::recur;

pub use graph::CalendarClient;
pub use sync::{sync_microsoft, SyncReport};

type ErrorBody = tradocraft_core::error::ErrorBody;

/// The value of `calendar.events.synced_to` for Microsoft 365.
const MICROSOFT: &str = "microsoft";

/// The company's Entra application for the calendar sync.
#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct MicrosoftConnection {
    /// Directory (tenant) id or its primary domain.
    pub tenant_id: String,
    /// Application (client) id.
    pub client_id: String,
    /// The worker reads the client secret from `MAILBOX_SECRET_<secret_ref>`, allowed for this
    /// company by `MAILBOX_BIND_<secret_ref>`, as for a helpdesk mailbox.
    pub secret_ref: String,
    /// Off: nothing is written to Microsoft 365, and meetings get iCalendar mail again.
    pub active: bool,
    /// The last pass of the worker that wrote without an error.
    pub last_ok_at: Option<DateTime<Utc>>,
    /// What went wrong in the last pass, if anything.
    pub last_error: Option<String>,
    pub updated_at: DateTime<Utc>,
}

/// The connection, absent when the company has none.
#[derive(Debug, Serialize, ToSchema)]
pub struct MicrosoftConnectionView {
    pub connection: Option<MicrosoftConnection>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct MicrosoftConnectionInput {
    pub tenant_id: String,
    pub client_id: String,
    pub secret_ref: String,
    pub active: bool,
}

async fn load(conn: &mut PgConnection, company_id: Uuid) -> AppResult<MicrosoftConnectionView> {
    let connection = sqlx::query_as(
        "SELECT tenant_id, client_id, secret_ref, active, last_ok_at, last_error, updated_at
         FROM calendar.microsoft_connections WHERE company_id = $1",
    )
    .bind(company_id)
    .fetch_optional(&mut *conn)
    .await?;
    Ok(MicrosoftConnectionView { connection })
}

fn clean(input: &MicrosoftConnectionInput) -> AppResult<(String, String, String)> {
    let tenant = input.tenant_id.trim().to_string();
    let tenant_ok = (1..=100).contains(&tenant.len())
        && tenant.starts_with(|c: char| c.is_ascii_alphanumeric())
        && tenant
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-');
    if !tenant_ok {
        return Err(AppError::Validation(
            "the tenant is its directory id or its domain (letters, digits, '.' and '-')".into(),
        ));
    }
    let client = input.client_id.trim().to_ascii_lowercase();
    if Uuid::parse_str(&client).is_err() || client.len() != 36 {
        return Err(AppError::Validation(
            "the application id is a GUID like 11111111-2222-3333-4444-555555555555".into(),
        ));
    }
    let secret_ref = input.secret_ref.trim().to_string();
    let ref_ok = (1..=40).contains(&secret_ref.len())
        && secret_ref.starts_with(|c: char| c.is_ascii_uppercase())
        && secret_ref
            .chars()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_');
    if !ref_ok {
        return Err(AppError::Validation(
            "the secret name is up to 40 capitals, digits and '_', starting with a capital".into(),
        ));
    }
    Ok((tenant, client, secret_ref))
}

#[utoipa::path(get, path = "/calendar/microsoft-connection", tag = "calendar",
    operation_id = "calendar_microsoft_connection_get",
    responses((status = 200, body = MicrosoftConnectionView), (status = 403, body = ErrorBody)))]
pub(crate) async fn get_connection(
    State(state): State<AppState>,
    user: CurrentUser,
) -> AppResult<Json<MicrosoftConnectionView>> {
    user.require(Permission::UsersAdmin)?;
    let mut conn = state.db.acquire().await?;
    Ok(Json(load(&mut conn, user.company_id).await?))
}

#[utoipa::path(put, path = "/calendar/microsoft-connection", tag = "calendar",
    operation_id = "calendar_microsoft_connection_put",
    request_body = MicrosoftConnectionInput,
    responses((status = 200, body = MicrosoftConnectionView), (status = 403, body = ErrorBody),
              (status = 422, body = ErrorBody)))]
pub(crate) async fn put_connection(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(input): Json<MicrosoftConnectionInput>,
) -> AppResult<Json<MicrosoftConnectionView>> {
    user.require(Permission::UsersAdmin)?;
    let (tenant, client, secret_ref) = clean(&input)?;
    let mut tx = state.db.begin().await?;
    // Waits for a worker that is writing a meeting with the connection as it is (it holds the row
    // FOR SHARE); the worker's next meeting then sees the new generation and stops.
    let before: Option<String> = sqlx::query_scalar(
        "SELECT tenant_id FROM calendar.microsoft_connections WHERE company_id = $1 FOR UPDATE",
    )
    .bind(user.company_id)
    .fetch_optional(&mut *tx)
    .await?;
    // The meetings in Exchange are reached through their tenant: another one cannot change or
    // cancel them. Another application or secret of the same tenant can.
    if let Some(old) = &before
        && !old.eq_ignore_ascii_case(&tenant)
    {
        // Retired first: that locks the meetings that are over, so none comes back to life
        // between the count and the change. The count then sees every edit saved before.
        retire(&mut tx, user.company_id).await?;
        let n = held(&mut tx, user.company_id, Some(&tenant)).await?;
        if n > 0 {
            return Err(AppError::Validation(format!(
                "{n} meeting(s) still to come are in Microsoft 365 calendars of tenant {old}; the tenant can change once they are over or cancelled"
            )));
        }
    }
    // Another application, or switched on again: the status of the old one says nothing.
    sqlx::query(
        "INSERT INTO calendar.microsoft_connections (company_id, tenant_id, client_id, secret_ref, active)
         VALUES ($1, $2, $3, $4, $5)
         ON CONFLICT (company_id) DO UPDATE SET
            tenant_id = $2, client_id = $3, secret_ref = $4, active = $5, updated_at = now(),
            generation = CASE WHEN calendar.microsoft_connections.tenant_id = $2
                                   AND calendar.microsoft_connections.client_id = $3
                                   AND calendar.microsoft_connections.secret_ref = $4
                                   AND calendar.microsoft_connections.active = $5
                              THEN calendar.microsoft_connections.generation
                              ELSE gen_random_uuid() END,
            last_ok_at = CASE WHEN calendar.microsoft_connections.tenant_id = $2
                                   AND calendar.microsoft_connections.client_id = $3
                                   AND calendar.microsoft_connections.secret_ref = $4
                              THEN calendar.microsoft_connections.last_ok_at END,
            last_error = CASE WHEN calendar.microsoft_connections.tenant_id = $2
                                   AND calendar.microsoft_connections.client_id = $3
                                   AND calendar.microsoft_connections.secret_ref = $4
                              THEN calendar.microsoft_connections.last_error END
         WHERE calendar.microsoft_connections.company_id = $1",
    )
    .bind(user.company_id)
    .bind(&tenant)
    .bind(&client)
    .bind(&secret_ref)
    .bind(input.active)
    .execute(&mut *tx)
    .await?;
    if !input.active {
        release(&mut tx, &user).await?;
    }
    audit::record(
        &mut tx,
        &user,
        "calendar_microsoft_connection",
        user.company_id,
        "updated",
        serde_json::json!({
            "tenant_id": tenant, "client_id": client, "secret_ref": secret_ref,
            "active": input.active,
        }),
    )
    .await?;
    let out = load(&mut tx, user.company_id).await?;
    tx.commit().await?;
    Ok(Json(out))
}

#[utoipa::path(delete, path = "/calendar/microsoft-connection", tag = "calendar",
    operation_id = "calendar_microsoft_connection_delete",
    responses((status = 204), (status = 403, body = ErrorBody)))]
pub(crate) async fn delete_connection(
    State(state): State<AppState>,
    user: CurrentUser,
) -> AppResult<StatusCode> {
    user.require(Permission::UsersAdmin)?;
    let mut tx = state.db.begin().await?;
    // As for a change: waits for a worker writing with it.
    sqlx::query("SELECT 1 FROM calendar.microsoft_connections WHERE company_id = $1 FOR UPDATE")
        .bind(user.company_id)
        .execute(&mut *tx)
        .await?;
    // Retired first, as for a change of tenant; a refusal undoes it.
    retire(&mut tx, user.company_id).await?;
    let n = held(&mut tx, user.company_id, None).await?;
    if n > 0 {
        return Err(AppError::Validation(format!(
            "{n} meeting(s) still to come are in Microsoft 365 calendars: switch the connection off instead, so their changes wait for it"
        )));
    }
    release(&mut tx, &user).await?;
    let gone = sqlx::query("DELETE FROM calendar.microsoft_connections WHERE company_id = $1")
        .bind(user.company_id)
        .execute(&mut *tx)
        .await?
        .rows_affected();
    if gone > 0 {
        audit::record(
            &mut tx,
            &user,
            "calendar_microsoft_connection",
            user.company_id,
            "deleted",
            serde_json::json!({}),
        )
        .await?;
    }
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Meetings Exchange may have sent invitations for that are still to come (or still to be
/// cancelled there): they need the tenant they were handed to. With `reached`, those of that
/// tenant are not counted, since a connection to it still reaches them.
async fn held(conn: &mut PgConnection, company_id: Uuid, reached: Option<&str>) -> AppResult<i64> {
    Ok(sqlx::query_scalar(
        "SELECT count(*) FROM calendar.microsoft_events m
         JOIN calendar.events e ON e.id = m.event_id AND e.company_id = m.company_id
         WHERE m.company_id = $1 AND m.submitted_at IS NOT NULL AND NOT m.cancelled
           AND (e.status <> 'confirmed' OR e.rrule IS NOT NULL OR e.ends_at > now())
           AND ($2::text IS NULL OR lower(m.tenant_id) IS DISTINCT FROM lower($2))",
    )
    .bind(company_id)
    .bind(reached)
    .fetch_one(&mut *conn)
    .await?)
}

/// The tenant is changed or the connection removed: the meetings handed to it that are over (or
/// cancelled there) leave the sync, so that a later change goes out as iCalendar mail instead of
/// being written through another tenant. One that came back to life since `held` was counted
/// stays, and the worker refuses it while its tenant is not the connection's.
async fn retire(conn: &mut PgConnection, company_id: Uuid) -> AppResult<()> {
    // The meetings are locked first, and checked again once a change being saved to one of them
    // is in: a meeting moved into the future meanwhile stays (its change saw it synced and sent no
    // mail), and one changed after this waits and then finds it out of the sync.
    let over: Vec<Uuid> = sqlx::query_scalar(
        "SELECT e.id FROM calendar.events e
         JOIN calendar.microsoft_events m ON m.event_id = e.id AND m.company_id = e.company_id
         WHERE e.company_id = $1 AND m.submitted_at IS NOT NULL
           AND (m.cancelled OR (e.status = 'confirmed' AND e.rrule IS NULL AND e.ends_at <= now()))
         ORDER BY e.id
         FOR UPDATE OF e",
    )
    .bind(company_id)
    .fetch_all(&mut *conn)
    .await?;
    let gone: Vec<Uuid> = sqlx::query_scalar(
        "DELETE FROM calendar.microsoft_events m
         USING calendar.events e
         WHERE m.company_id = $1 AND m.event_id = ANY($2)
           AND e.id = m.event_id AND e.company_id = m.company_id
           AND m.submitted_at IS NOT NULL
           AND (m.cancelled OR (e.status = 'confirmed' AND e.rrule IS NULL AND e.ends_at <= now()))
         RETURNING m.event_id",
    )
    .bind(company_id)
    .bind(&over)
    .fetch_all(&mut *conn)
    .await?;
    sqlx::query(
        "UPDATE calendar.events SET synced_to = NULL
         WHERE company_id = $1 AND id = ANY($2) AND synced_to = 'microsoft'",
    )
    .bind(company_id)
    .bind(&gone)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

/// Gives a meeting that never reached Exchange back to iCalendar mail. Returns whether it did.
async fn release_one(conn: &mut PgConnection, company_id: Uuid, event_id: Uuid) -> AppResult<bool> {
    let released = sqlx::query(
        "UPDATE calendar.events SET synced_to = NULL
         WHERE id = $1 AND company_id = $2 AND synced_to = 'microsoft'
           AND NOT EXISTS (SELECT 1 FROM calendar.microsoft_events m
                           WHERE m.event_id = $1 AND m.company_id = $2
                             AND m.submitted_at IS NOT NULL)",
    )
    .bind(event_id)
    .bind(company_id)
    .execute(&mut *conn)
    .await?
    .rows_affected()
        > 0;
    if released {
        sqlx::query(
            "DELETE FROM calendar.microsoft_events WHERE event_id = $1 AND company_id = $2",
        )
        .bind(event_id)
        .bind(company_id)
        .execute(&mut *conn)
        .await?;
    }
    Ok(released)
}

/// The connection is switched off or removed: meetings that never reached Exchange go back to
/// iCalendar mail, and those still to come are sent now, as the invitation nobody got yet.
async fn release(conn: &mut PgConnection, user: &CurrentUser) -> AppResult<()> {
    let waiting: Vec<(Uuid, bool)> = sqlx::query_as(
        "SELECT e.id, e.status = 'confirmed' AND (e.rrule IS NOT NULL OR e.ends_at > now())
         FROM calendar.events e
         WHERE e.company_id = $1 AND e.synced_to = 'microsoft'
           AND NOT EXISTS (SELECT 1 FROM calendar.microsoft_events m
                           WHERE m.event_id = e.id AND m.company_id = e.company_id
                             AND m.submitted_at IS NOT NULL)
         ORDER BY e.starts_at, e.id
         FOR UPDATE OF e",
    )
    .bind(user.company_id)
    .fetch_all(&mut *conn)
    .await?;
    for (id, to_come) in waiting {
        if release_one(conn, user.company_id, id).await? && to_come {
            crate::invites::send(
                conn,
                user,
                id,
                crate::invites::Send::Request { new: true },
                None,
            )
            .await?;
        }
    }
    Ok(())
}

/// Whether the company's connection is in force.
pub(crate) async fn available(conn: &mut PgConnection, company_id: Uuid) -> AppResult<bool> {
    Ok(sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM calendar.microsoft_connections
                        WHERE company_id = $1 AND active)",
    )
    .bind(company_id)
    .fetch_one(&mut *conn)
    .await?)
}

#[derive(FromRow)]
struct Shape {
    synced_to: Option<String>,
    organizer_id: Uuid,
    rrule: Option<String>,
    starts_at: DateTime<Utc>,
    all_day: bool,
    time_zone: String,
}

async fn shape(conn: &mut PgConnection, company_id: Uuid, event_id: Uuid) -> AppResult<Shape> {
    sqlx::query_as(
        "SELECT synced_to, organizer_id, rrule, starts_at, all_day, time_zone
         FROM calendar.events WHERE id = $1 AND company_id = $2",
    )
    .bind(event_id)
    .bind(company_id)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or(AppError::NotFound("meeting"))
}

impl Shape {
    /// Why Microsoft 365 cannot hold the repetition, if it cannot.
    fn refusal(&self) -> Option<String> {
        let rule = self.rrule.as_deref()?;
        let tz = self
            .time_zone
            .parse()
            .unwrap_or(chrono_tz::Europe::Brussels);
        mapping::recurrence(rule, self.starts_at, self.all_day, tz).err()
    }
}

/// Whether the connection is in force, for a meeting being made: the connection is held (FOR
/// SHARE) until the meeting is saved, so switching it off or removing it waits, and then finds
/// the meeting and gives it back to iCalendar mail if it was never handed over.
async fn in_force(conn: &mut PgConnection, company_id: Uuid) -> AppResult<bool> {
    Ok(sqlx::query_scalar(
        "SELECT active FROM calendar.microsoft_connections WHERE company_id = $1 FOR SHARE",
    )
    .bind(company_id)
    .fetch_optional(&mut *conn)
    .await?
    .unwrap_or(false))
}

/// For a meeting just made: written to the organizer's Microsoft 365 calendar when the company's
/// connection is in force, the organizer switched the sync on, and Exchange can repeat it the
/// same way. Decided once, for the meeting's life.
pub(crate) async fn claim(
    conn: &mut PgConnection,
    company_id: Uuid,
    event_id: Uuid,
) -> AppResult<()> {
    let s = shape(conn, company_id, event_id).await?;
    if s.synced_to.is_some() || !in_force(conn, company_id).await? {
        return Ok(());
    }
    let wants: bool = sqlx::query_scalar(
        "SELECT coalesce((SELECT microsoft_sync FROM calendar.user_settings
                          WHERE user_id = $1 AND company_id = $2), false)",
    )
    .bind(s.organizer_id)
    .bind(company_id)
    .fetch_one(&mut *conn)
    .await?;
    if !wants {
        return Ok(());
    }
    if let Some(why) = s.refusal() {
        tracing::info!(event = %event_id, %why, "meeting not synced to Microsoft 365");
        return Ok(());
    }
    sqlx::query("UPDATE calendar.events SET synced_to = $3 WHERE id = $1 AND company_id = $2")
        .bind(event_id)
        .bind(company_id)
        .bind(MICROSOFT)
        .execute(&mut *conn)
        .await?;
    Ok(())
}

/// A change of a synced meeting must leave a repetition Exchange can hold.
pub(crate) async fn check_change(
    conn: &mut PgConnection,
    company_id: Uuid,
    event_id: Uuid,
) -> AppResult<()> {
    let s = shape(conn, company_id, event_id).await?;
    if s.synced_to.as_deref() != Some(MICROSOFT) {
        return Ok(());
    }
    match s.refusal() {
        Some(why) => Err(AppError::Validation(format!(
            "this meeting is in the organizer's Microsoft 365 calendar, which cannot repeat it this way: {why}"
        ))),
        None => Ok(()),
    }
}

/// Whether Microsoft 365 sends the invitations of the meeting (the hook of ADR 0126): it is
/// synced, and Exchange may have invited for it already or the connection is in force. A synced
/// meeting that never reached Exchange while the connection is off goes back to iCalendar mail.
pub(crate) async fn sends_invitations(
    conn: &mut PgConnection,
    company_id: Uuid,
    event_id: Uuid,
) -> AppResult<bool> {
    let (synced, submitted, active): (bool, bool, bool) = sqlx::query_as(
        "SELECT e.synced_to IS NOT DISTINCT FROM $3,
                EXISTS (SELECT 1 FROM calendar.microsoft_events m
                        WHERE m.event_id = e.id AND m.company_id = e.company_id
                          AND m.submitted_at IS NOT NULL),
                EXISTS (SELECT 1 FROM calendar.microsoft_connections c
                        WHERE c.company_id = e.company_id AND c.active)
         FROM calendar.events e WHERE e.id = $1 AND e.company_id = $2",
    )
    .bind(event_id)
    .bind(company_id)
    .bind(MICROSOFT)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or(AppError::NotFound("meeting"))?;
    if !synced {
        return Ok(false);
    }
    if submitted || active {
        return Ok(true);
    }
    release_one(conn, company_id, event_id).await?;
    Ok(false)
}

/// Exchange does not move an occurrence onto or past the day of the occurrence before or after
/// it (`ErrorOccurrenceCrossingBoundary`): such a move of a synced meeting is refused here,
/// rather than accepted and then never written.
pub(crate) async fn check_move(
    conn: &mut PgConnection,
    company_id: Uuid,
    event_id: Uuid,
    occurrence: DateTime<Utc>,
    new_start: DateTime<Utc>,
) -> AppResult<()> {
    let s = shape(conn, company_id, event_id).await?;
    if s.synced_to.as_deref() != Some(MICROSOFT) || s.rrule.is_none() {
        return Ok(());
    }
    let row: EventRow = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{EVENT_SELECT} WHERE e.id = $1 AND e.company_id = $2"
    )))
    .bind(event_id)
    .bind(company_id)
    .fetch_one(&mut *conn)
    .await?;
    let tz = row.tz();
    let timing = row.timing();
    let excs: Vec<recur::Exception> = exceptions_of(conn, &[event_id])
        .await?
        .iter()
        .map(ExceptionRow::as_exception)
        .collect();
    // The neighbours in the series, where they are now (moved or not); cancelled ones are gone
    // from Exchange too. Looked for around the meeting itself, in a wider window until both are
    // found; a window with more meetings than one expansion holds says nothing about them.
    let mut before: Option<(DateTime<Utc>, DateTime<Utc>)> = None;
    let mut after: Option<(DateTime<Utc>, DateTime<Utc>)> = None;
    for days in [8, 40, 400, 1500] {
        let Ok(found) = recur::expand(
            &timing,
            &excs,
            occurrence - Duration::days(days),
            occurrence + Duration::days(days),
        ) else {
            return Ok(());
        };
        if found.truncated {
            break;
        }
        for o in found.occurrences {
            let Some(r) = o.recurrence_id else { continue };
            if r < occurrence && before.is_none_or(|(b, _)| r > b) {
                before = Some((r, o.starts_at));
            }
            if r > occurrence && after.is_none_or(|(a, _)| r < a) {
                after = Some((r, o.starts_at));
            }
        }
        if before.is_some() && after.is_some() {
            break;
        }
    }
    // A neighbour moved on its own can be far from its place in the series, outside every window
    // above: the moved ones count by their place, wherever they are now.
    for x in &excs {
        let (r, Some((s, _))) = (x.recurrence_id, x.moved) else {
            continue;
        };
        if x.cancelled {
            continue;
        }
        if r < occurrence && before.is_none_or(|(b, _)| r > b) {
            before = Some((r, s));
        }
        if r > occurrence && after.is_none_or(|(a, _)| r < a) {
            after = Some((r, s));
        }
    }
    let day = |t: DateTime<Utc>| crate::tz::to_local(tz, t).date();
    let to = day(new_start);
    let refuse = |which: &str, d: chrono::NaiveDate| {
        Err(AppError::Validation(format!(
            "this meeting is in the organizer's Microsoft 365 calendar, which cannot move an occurrence onto or past the day of the {which} one ({d})"
        )))
    };
    if let Some((_, s)) = before
        && to <= day(s)
    {
        return refuse("previous", day(s));
    }
    if let Some((_, s)) = after
        && to >= day(s)
    {
        return refuse("next", day(s));
    }
    Ok(())
}
