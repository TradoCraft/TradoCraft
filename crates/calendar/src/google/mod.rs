//! Meetings in the organizer's Google calendar (ADR 0130).
//!
//! A company connects its service account (its address, and the name of the worker variable that
//! holds its key, like a helpdesk mailbox); a Workspace administrator grants it domain-wide
//! delegation for calendar events. A person then switches on the sync in their calendar settings.
//! Meetings they organize from then on are marked `synced_to = 'google'` when they are made, and
//! the worker writes them to the person's Google calendar ([`sync`]), acting as that person.
//! Google sends the invitations and collects the answers, which the worker reads back, so
//! TradoCraft sends no iCalendar mail for those meetings (`invites`).
//!
//! As for Microsoft 365 (ADR 0128): the sync goes one way; a meeting handed to Google stays
//! Google's, so while the connection is off its changes wait, and the connection cannot be removed
//! while such meetings are still to come; a meeting that never reached Google goes back to
//! iCalendar mail when the connection is switched off (`release`).

mod api;
mod mapping;
mod sync;

use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgConnection};
use tradocraft_core::audit;
use tradocraft_core::{AppError, AppResult, AppState, CurrentUser, Permission};
use utoipa::ToSchema;
use uuid::Uuid;

pub use api::GoogleClient;
pub use sync::{sync_google, SyncReport};

type ErrorBody = tradocraft_core::error::ErrorBody;

/// The value of `calendar.events.synced_to` for Google.
pub(crate) const GOOGLE: &str = "google";

/// The company's service account for the calendar sync.
#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct GoogleConnection {
    /// The service account's address (`...@....iam.gserviceaccount.com`).
    pub client_email: String,
    /// The worker reads the account's key (the JSON key file, or its PEM private key) from
    /// `MAILBOX_SECRET_<secret_ref>`, allowed for this company by `MAILBOX_BIND_<secret_ref>`.
    pub secret_ref: String,
    /// Off: nothing is written to Google; changes of meetings Google invited for wait.
    pub active: bool,
    /// The last pass of the worker that wrote without an error.
    pub last_ok_at: Option<DateTime<Utc>>,
    /// What went wrong in the last pass, if anything.
    pub last_error: Option<String>,
    pub updated_at: DateTime<Utc>,
}

/// The connection, absent when the company has none.
#[derive(Debug, Serialize, ToSchema)]
pub struct GoogleConnectionView {
    pub connection: Option<GoogleConnection>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct GoogleConnectionInput {
    pub client_email: String,
    pub secret_ref: String,
    pub active: bool,
}

async fn load(conn: &mut PgConnection, company_id: Uuid) -> AppResult<GoogleConnectionView> {
    let connection = sqlx::query_as(
        "SELECT client_email, secret_ref, active, last_ok_at, last_error, updated_at
         FROM calendar.google_connections WHERE company_id = $1",
    )
    .bind(company_id)
    .fetch_optional(&mut *conn)
    .await?;
    Ok(GoogleConnectionView { connection })
}

fn clean(input: &GoogleConnectionInput) -> AppResult<(String, String)> {
    let email = input.client_email.trim().to_ascii_lowercase();
    let email_ok = email.split_once('@').is_some_and(|(local, domain)| {
        (1..=100).contains(&local.len())
            && (1..=150).contains(&domain.len())
            && local.starts_with(|c: char| c.is_ascii_alphanumeric())
            && local
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-')
            && domain.contains('.')
            && domain
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-')
    });
    if !email_ok {
        return Err(AppError::Validation(
            "the service account is its address, like sync@project.iam.gserviceaccount.com".into(),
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
    Ok((email, secret_ref))
}

#[utoipa::path(get, path = "/calendar/google-connection", tag = "calendar",
    operation_id = "calendar_google_connection_get",
    responses((status = 200, body = GoogleConnectionView), (status = 403, body = ErrorBody)))]
pub(crate) async fn get_connection(
    State(state): State<AppState>,
    user: CurrentUser,
) -> AppResult<Json<GoogleConnectionView>> {
    user.require(Permission::UsersAdmin)?;
    let mut conn = state.db.acquire().await?;
    Ok(Json(load(&mut conn, user.company_id).await?))
}

#[utoipa::path(put, path = "/calendar/google-connection", tag = "calendar",
    operation_id = "calendar_google_connection_put",
    request_body = GoogleConnectionInput,
    responses((status = 200, body = GoogleConnectionView), (status = 403, body = ErrorBody),
              (status = 422, body = ErrorBody)))]
pub(crate) async fn put_connection(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(input): Json<GoogleConnectionInput>,
) -> AppResult<Json<GoogleConnectionView>> {
    user.require(Permission::UsersAdmin)?;
    let (email, secret_ref) = clean(&input)?;
    let mut tx = state.db.begin().await?;
    // Waits for a worker that is writing a meeting with the connection as it is (it holds the row
    // FOR SHARE); the worker's next meeting then sees the new generation and stops.
    sqlx::query("SELECT 1 FROM calendar.google_connections WHERE company_id = $1 FOR UPDATE")
        .bind(user.company_id)
        .execute(&mut *tx)
        .await?;
    // Another account or switched on again: the status of the old one says nothing.
    sqlx::query(
        "INSERT INTO calendar.google_connections (company_id, client_email, secret_ref, active)
         VALUES ($1, $2, $3, $4)
         ON CONFLICT (company_id) DO UPDATE SET
            client_email = $2, secret_ref = $3, active = $4, updated_at = now(),
            generation = CASE WHEN calendar.google_connections.client_email = $2
                                   AND calendar.google_connections.secret_ref = $3
                                   AND calendar.google_connections.active = $4
                              THEN calendar.google_connections.generation
                              ELSE gen_random_uuid() END,
            last_ok_at = CASE WHEN calendar.google_connections.client_email = $2
                                   AND calendar.google_connections.secret_ref = $3
                              THEN calendar.google_connections.last_ok_at END,
            last_error = CASE WHEN calendar.google_connections.client_email = $2
                                   AND calendar.google_connections.secret_ref = $3
                              THEN calendar.google_connections.last_error END
         WHERE calendar.google_connections.company_id = $1",
    )
    .bind(user.company_id)
    .bind(&email)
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
        "calendar_google_connection",
        user.company_id,
        "updated",
        serde_json::json!({
            "client_email": email, "secret_ref": secret_ref, "active": input.active,
        }),
    )
    .await?;
    let out = load(&mut tx, user.company_id).await?;
    tx.commit().await?;
    Ok(Json(out))
}

#[utoipa::path(delete, path = "/calendar/google-connection", tag = "calendar",
    operation_id = "calendar_google_connection_delete",
    responses((status = 204), (status = 403, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub(crate) async fn delete_connection(
    State(state): State<AppState>,
    user: CurrentUser,
) -> AppResult<StatusCode> {
    user.require(Permission::UsersAdmin)?;
    let mut tx = state.db.begin().await?;
    // As for a change: waits for a worker writing with it.
    sqlx::query("SELECT 1 FROM calendar.google_connections WHERE company_id = $1 FOR UPDATE")
        .bind(user.company_id)
        .execute(&mut *tx)
        .await?;
    // Retired first: that locks the meetings that are over, so none comes back to life between
    // the count and the removal; a refusal undoes it.
    retire(&mut tx, user.company_id).await?;
    let n = held(&mut tx, user.company_id).await?;
    if n > 0 {
        return Err(AppError::Validation(format!(
            "{n} meeting(s) still to come are in Google calendars: switch the connection off instead, so their changes wait for it"
        )));
    }
    release(&mut tx, &user).await?;
    let gone = sqlx::query("DELETE FROM calendar.google_connections WHERE company_id = $1")
        .bind(user.company_id)
        .execute(&mut *tx)
        .await?
        .rows_affected();
    if gone > 0 {
        audit::record(
            &mut tx,
            &user,
            "calendar_google_connection",
            user.company_id,
            "deleted",
            serde_json::json!({}),
        )
        .await?;
    }
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Meetings Google may have sent invitations for that are still to come (or still to be
/// cancelled there).
async fn held(conn: &mut PgConnection, company_id: Uuid) -> AppResult<i64> {
    Ok(sqlx::query_scalar(
        "SELECT count(*) FROM calendar.google_events g
         JOIN calendar.events e ON e.id = g.event_id AND e.company_id = g.company_id
         WHERE g.company_id = $1 AND g.submitted_at IS NOT NULL AND NOT g.cancelled
           AND (e.status <> 'confirmed' OR e.rrule IS NOT NULL OR e.ends_at > now())",
    )
    .bind(company_id)
    .fetch_one(&mut *conn)
    .await?)
}

/// The connection is removed: the meetings handed to Google that are over (or cancelled there)
/// leave the sync, so a later change of one goes out as iCalendar mail.
async fn retire(conn: &mut PgConnection, company_id: Uuid) -> AppResult<()> {
    // Locked first and checked again once a change being saved is in, as for Microsoft 365: a
    // meeting moved into the future meanwhile stays in the sync.
    let over: Vec<Uuid> = sqlx::query_scalar(
        "SELECT e.id FROM calendar.events e
         JOIN calendar.google_events g ON g.event_id = e.id AND g.company_id = e.company_id
         WHERE e.company_id = $1 AND g.submitted_at IS NOT NULL
           AND (g.cancelled OR (e.status = 'confirmed' AND e.rrule IS NULL AND e.ends_at <= now()))
         ORDER BY e.id
         FOR UPDATE OF e",
    )
    .bind(company_id)
    .fetch_all(&mut *conn)
    .await?;
    let gone: Vec<Uuid> = sqlx::query_scalar(
        "DELETE FROM calendar.google_events g
         USING calendar.events e
         WHERE g.company_id = $1 AND g.event_id = ANY($2)
           AND e.id = g.event_id AND e.company_id = g.company_id
           AND g.submitted_at IS NOT NULL
           AND (g.cancelled OR (e.status = 'confirmed' AND e.rrule IS NULL AND e.ends_at <= now()))
         RETURNING g.event_id",
    )
    .bind(company_id)
    .bind(&over)
    .fetch_all(&mut *conn)
    .await?;
    sqlx::query(
        "UPDATE calendar.events SET synced_to = NULL
         WHERE company_id = $1 AND id = ANY($2) AND synced_to = $3",
    )
    .bind(company_id)
    .bind(&gone)
    .bind(GOOGLE)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

/// Gives a meeting that never reached Google back to iCalendar mail. Returns whether it did.
async fn release_one(conn: &mut PgConnection, company_id: Uuid, event_id: Uuid) -> AppResult<bool> {
    let released = sqlx::query(
        "UPDATE calendar.events SET synced_to = NULL
         WHERE id = $1 AND company_id = $2 AND synced_to = $3
           AND NOT EXISTS (SELECT 1 FROM calendar.google_events g
                           WHERE g.event_id = $1 AND g.company_id = $2
                             AND g.submitted_at IS NOT NULL)",
    )
    .bind(event_id)
    .bind(company_id)
    .bind(GOOGLE)
    .execute(&mut *conn)
    .await?
    .rows_affected()
        > 0;
    if released {
        sqlx::query("DELETE FROM calendar.google_events WHERE event_id = $1 AND company_id = $2")
            .bind(event_id)
            .bind(company_id)
            .execute(&mut *conn)
            .await?;
    }
    Ok(released)
}

/// The connection is switched off or removed: meetings that never reached Google go back to
/// iCalendar mail, and those still to come are sent now, as the invitation nobody got yet.
async fn release(conn: &mut PgConnection, user: &CurrentUser) -> AppResult<()> {
    let waiting: Vec<(Uuid, bool)> = sqlx::query_as(
        "SELECT e.id, e.status = 'confirmed' AND (e.rrule IS NOT NULL OR e.ends_at > now())
         FROM calendar.events e
         WHERE e.company_id = $1 AND e.synced_to = $2
           AND NOT EXISTS (SELECT 1 FROM calendar.google_events g
                           WHERE g.event_id = e.id AND g.company_id = e.company_id
                             AND g.submitted_at IS NOT NULL)
         ORDER BY e.starts_at, e.id
         FOR UPDATE OF e",
    )
    .bind(user.company_id)
    .bind(GOOGLE)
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
        "SELECT EXISTS (SELECT 1 FROM calendar.google_connections
                        WHERE company_id = $1 AND active)",
    )
    .bind(company_id)
    .fetch_one(&mut *conn)
    .await?)
}

/// Whether the connection is in force, for a meeting being made: the connection is held (FOR
/// SHARE) until the meeting is saved, so switching it off or removing it waits, and then finds
/// the meeting and gives it back to iCalendar mail if it was never handed over.
async fn in_force(conn: &mut PgConnection, company_id: Uuid) -> AppResult<bool> {
    Ok(sqlx::query_scalar(
        "SELECT active FROM calendar.google_connections WHERE company_id = $1 FOR SHARE",
    )
    .bind(company_id)
    .fetch_optional(&mut *conn)
    .await?
    .unwrap_or(false))
}

/// For a meeting just made: written to the organizer's Google calendar when the company's
/// connection is in force and the organizer switched the sync on. Decided once, for the
/// meeting's life. Google repeats every rule the calendar takes, so no meeting is turned away.
pub(crate) async fn claim(
    conn: &mut PgConnection,
    company_id: Uuid,
    event_id: Uuid,
) -> AppResult<()> {
    let (synced, organizer): (Option<String>, Uuid) = sqlx::query_as(
        "SELECT synced_to, organizer_id FROM calendar.events WHERE id = $1 AND company_id = $2",
    )
    .bind(event_id)
    .bind(company_id)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or(AppError::NotFound("meeting"))?;
    if synced.is_some() || !in_force(conn, company_id).await? {
        return Ok(());
    }
    let wants: bool = sqlx::query_scalar(
        "SELECT coalesce((SELECT google_sync FROM calendar.user_settings
                          WHERE user_id = $1 AND company_id = $2), false)",
    )
    .bind(organizer)
    .bind(company_id)
    .fetch_one(&mut *conn)
    .await?;
    if wants {
        sqlx::query("UPDATE calendar.events SET synced_to = $3 WHERE id = $1 AND company_id = $2")
            .bind(event_id)
            .bind(company_id)
            .bind(GOOGLE)
            .execute(&mut *conn)
            .await?;
    }
    Ok(())
}

/// Whether Google sends the invitations of the meeting (the hook of ADR 0126): it is synced to
/// Google, and Google may have invited for it already or the connection is in force. A synced
/// meeting that never reached Google while the connection is off goes back to iCalendar mail.
pub(crate) async fn sends_invitations(
    conn: &mut PgConnection,
    company_id: Uuid,
    event_id: Uuid,
) -> AppResult<bool> {
    let (synced, submitted, active): (bool, bool, bool) = sqlx::query_as(
        "SELECT e.synced_to IS NOT DISTINCT FROM $3,
                EXISTS (SELECT 1 FROM calendar.google_events g
                        WHERE g.event_id = e.id AND g.company_id = e.company_id
                          AND g.submitted_at IS NOT NULL),
                EXISTS (SELECT 1 FROM calendar.google_connections c
                        WHERE c.company_id = e.company_id AND c.active)
         FROM calendar.events e WHERE e.id = $1 AND e.company_id = $2",
    )
    .bind(event_id)
    .bind(company_id)
    .bind(GOOGLE)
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
