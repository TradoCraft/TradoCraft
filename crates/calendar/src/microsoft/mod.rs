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
//! TradoCraft writes over it.

mod graph;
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
    // Another application, or switched on again: the status of the old one says nothing.
    sqlx::query(
        "INSERT INTO calendar.microsoft_connections (company_id, tenant_id, client_id, secret_ref, active)
         VALUES ($1, $2, $3, $4, $5)
         ON CONFLICT (company_id) DO UPDATE SET
            tenant_id = $2, client_id = $3, secret_ref = $4, active = $5, updated_at = now(),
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

/// For a meeting just made: written to the organizer's Microsoft 365 calendar when the company's
/// connection is in force, the organizer switched the sync on, and Exchange can repeat it the
/// same way. Decided once, for the meeting's life.
pub(crate) async fn claim(
    conn: &mut PgConnection,
    company_id: Uuid,
    event_id: Uuid,
) -> AppResult<()> {
    let s = shape(conn, company_id, event_id).await?;
    if s.synced_to.is_some() || !available(conn, company_id).await? {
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
    if s.synced_to.is_none() {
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
/// synced and the connection is in force. When the connection is switched off or removed, the
/// meeting's later changes go out as iCalendar mail again.
pub(crate) async fn sends_invitations(
    conn: &mut PgConnection,
    company_id: Uuid,
    event_id: Uuid,
) -> AppResult<bool> {
    let s = shape(conn, company_id, event_id).await?;
    Ok(s.synced_to.as_deref() == Some(MICROSOFT) && available(conn, company_id).await?)
}
