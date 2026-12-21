//! Calendar preferences of the caller, the company's time zone, and the directory the attendee
//! picker reads.

use axum::extract::State;
use axum::Json;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use tradocraft_core::audit;
use tradocraft_core::{time_zone, AppError, AppResult, AppState, CurrentUser, Permission};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::people::DEFAULT_REMINDER_MINUTES;
use crate::tz;

type ErrorBody = tradocraft_core::error::ErrorBody;

/// A week, in minutes: the longest reminder lead time.
pub const MAX_REMINDER_MINUTES: i32 = 10_080;

#[derive(Debug, Serialize, ToSchema)]
pub struct CalendarSettings {
    /// The caller's own zone; absent when they follow the company's.
    pub time_zone: Option<String>,
    /// The zone in force for the caller.
    pub effective_time_zone: String,
    pub company_time_zone: String,
    /// Minutes before a meeting that a reminder mail is sent; absent when switched off.
    /// 15 until the caller saves their settings.
    pub reminder_minutes: Option<i32>,
    /// Mail when a meeting one is invited to is created, moved or cancelled.
    pub email_notifications: bool,
    /// One mail when an activity assigned to the caller is due or overdue.
    pub activity_reminders: bool,
    /// Invitations and changes come as a real invitation with an iCalendar file (which a
    /// calendar program adds and answers) instead of the plain notice. Off until switched on.
    pub invite_mails: bool,
    /// Meetings the caller organizes go to their Microsoft 365 calendar (that of their e-mail
    /// address in TradoCraft), and Exchange sends the invitations (ADR 0128). Off until switched on.
    pub microsoft_sync: bool,
    /// Whether the company has connected Microsoft 365, so that the sync can be switched on.
    pub microsoft_available: bool,
    /// Meetings the caller organizes go to their Google calendar (that of their e-mail address in TradoCraft),
    /// and Google sends the invitations (ADR 0130). Off until switched on; not with Microsoft 365.
    pub google_sync: bool,
    /// Whether the company has connected Google, so that the sync can be switched on.
    pub google_available: bool,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CalendarSettingsInput {
    /// IANA zone; absent: follow the company's.
    pub time_zone: Option<String>,
    /// 0 to 10080 minutes; absent: no reminder mail.
    pub reminder_minutes: Option<i32>,
    pub email_notifications: bool,
    pub activity_reminders: bool,
    /// Absent: keep the current choice (off for someone who never chose).
    pub invite_mails: Option<bool>,
    /// Absent: keep the current choice. Can only be switched on while the company's Microsoft
    /// 365 connection is in force.
    pub microsoft_sync: Option<bool>,
    /// Absent: keep the current choice. Can only be switched on while the company's Google
    /// connection is in force, and not together with Microsoft 365.
    #[serde(default)]
    pub google_sync: Option<bool>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CompanyTimeZoneInput {
    pub time_zone: String,
}

#[derive(FromRow)]
struct SettingsRow {
    reminder_minutes: Option<i32>,
    email_notifications: bool,
    activity_reminders: bool,
    invite_mails: bool,
    microsoft_sync: bool,
    google_sync: bool,
}

async fn load(conn: &mut sqlx::PgConnection, user: &CurrentUser) -> AppResult<CalendarSettings> {
    let own = time_zone::user_zone(conn, user.user_id).await?;
    let company = time_zone::company_zone(conn, user.company_id).await?;
    let row: Option<SettingsRow> = sqlx::query_as(
        "SELECT reminder_minutes, email_notifications, activity_reminders, invite_mails,
                microsoft_sync, google_sync
         FROM calendar.user_settings WHERE user_id = $1 AND company_id = $2",
    )
    .bind(user.user_id)
    .bind(user.company_id)
    .fetch_optional(&mut *conn)
    .await?;
    Ok(CalendarSettings {
        effective_time_zone: tz::effective(own.as_deref(), &company).name().to_string(),
        time_zone: own,
        company_time_zone: company,
        reminder_minutes: match &row {
            Some(r) => r.reminder_minutes,
            None => Some(DEFAULT_REMINDER_MINUTES),
        },
        email_notifications: row.as_ref().is_none_or(|r| r.email_notifications),
        activity_reminders: row.as_ref().is_none_or(|r| r.activity_reminders),
        invite_mails: row.as_ref().is_some_and(|r| r.invite_mails),
        microsoft_sync: row.as_ref().is_some_and(|r| r.microsoft_sync),
        microsoft_available: crate::microsoft::available(conn, user.company_id).await?,
        google_sync: row.as_ref().is_some_and(|r| r.google_sync),
        google_available: crate::google::available(conn, user.company_id).await?,
    })
}

#[utoipa::path(get, path = "/calendar/settings", tag = "calendar", operation_id = "calendar_settings_get",
    responses((status = 200, body = CalendarSettings), (status = 403, body = ErrorBody)))]
pub(crate) async fn get_settings(
    State(state): State<AppState>,
    user: CurrentUser,
) -> AppResult<Json<CalendarSettings>> {
    user.require(Permission::CalendarRead)?;
    let mut conn = state.db.acquire().await?;
    Ok(Json(load(&mut conn, &user).await?))
}

#[utoipa::path(put, path = "/calendar/settings", tag = "calendar", operation_id = "calendar_settings_put",
    request_body = CalendarSettingsInput,
    responses((status = 200, body = CalendarSettings), (status = 403, body = ErrorBody),
              (status = 422, body = ErrorBody)))]
pub(crate) async fn put_settings(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(input): Json<CalendarSettingsInput>,
) -> AppResult<Json<CalendarSettings>> {
    user.require(Permission::CalendarRead)?;
    if let Some(m) = input.reminder_minutes
        && !(0..=MAX_REMINDER_MINUTES).contains(&m)
    {
        return Err(AppError::Validation(format!(
            "the reminder is 0 to {MAX_REMINDER_MINUTES} minutes before"
        )));
    }
    let zone = match input
        .time_zone
        .as_deref()
        .map(str::trim)
        .filter(|z| !z.is_empty())
    {
        Some(z) => Some(tz::parse(z)?.name().to_string()),
        None => None,
    };
    let mut tx = state.db.begin().await?;
    // The meeting mails read the settings under a shared lock of the person's row (see
    // `people::load_for_mail`): wait for one being written, and hold off the next.
    sqlx::query("SELECT 1 FROM core.users WHERE id = $1 FOR NO KEY UPDATE")
        .bind(user.user_id)
        .execute(&mut *tx)
        .await?;
    if input.microsoft_sync == Some(true)
        && !crate::microsoft::available(&mut tx, user.company_id).await?
    {
        return Err(AppError::Validation(
            "the company has not connected Microsoft 365 for the calendar".into(),
        ));
    }
    if input.google_sync == Some(true)
        && !crate::google::available(&mut tx, user.company_id).await?
    {
        return Err(AppError::Validation(
            "the company has not connected Google for the calendar".into(),
        ));
    }
    // One provider per person: a meeting goes to one calendar. The database holds to it as well
    // (`user_settings_one_calendar_check`); this says why.
    let (ms_now, google_now): (bool, bool) = sqlx::query_as(
        "SELECT coalesce(bool_or(microsoft_sync), false), coalesce(bool_or(google_sync), false)
         FROM calendar.user_settings WHERE user_id = $1 AND company_id = $2",
    )
    .bind(user.user_id)
    .bind(user.company_id)
    .fetch_one(&mut *tx)
    .await?;
    if input.microsoft_sync.unwrap_or(ms_now) && input.google_sync.unwrap_or(google_now) {
        return Err(AppError::Validation(
            "meetings go to one calendar: switch Microsoft 365 off to use Google, or the other way round".into(),
        ));
    }
    time_zone::set_user_zone(&mut tx, user.user_id, zone.as_deref()).await?;
    sqlx::query(
        "INSERT INTO calendar.user_settings
            (user_id, company_id, reminder_minutes, email_notifications, activity_reminders,
             invite_mails, microsoft_sync, google_sync)
         VALUES ($1, $2, $3, $4, $5, coalesce($6, false), coalesce($7, false), coalesce($8, false))
         ON CONFLICT (user_id, company_id) DO UPDATE SET
            reminder_minutes = excluded.reminder_minutes,
            email_notifications = excluded.email_notifications,
            activity_reminders = excluded.activity_reminders,
            invite_mails = coalesce($6, calendar.user_settings.invite_mails),
            microsoft_sync = coalesce($7, calendar.user_settings.microsoft_sync),
            google_sync = coalesce($8, calendar.user_settings.google_sync), updated_at = now()",
    )
    .bind(user.user_id)
    .bind(user.company_id)
    .bind(input.reminder_minutes)
    .bind(input.email_notifications)
    .bind(input.activity_reminders)
    .bind(input.invite_mails)
    .bind(input.microsoft_sync)
    .bind(input.google_sync)
    .execute(&mut *tx)
    .await?;
    audit::record(
        &mut tx,
        &user,
        "calendar_settings",
        user.user_id,
        "updated",
        serde_json::json!({
            "time_zone": zone, "reminder_minutes": input.reminder_minutes,
            "email_notifications": input.email_notifications,
            "activity_reminders": input.activity_reminders,
            "invite_mails": input.invite_mails,
            "microsoft_sync": input.microsoft_sync,
            "google_sync": input.google_sync,
        }),
    )
    .await?;
    let out = load(&mut tx, &user).await?;
    tx.commit().await?;
    Ok(Json(out))
}

#[utoipa::path(put, path = "/calendar/company-time-zone", tag = "calendar", operation_id = "calendar_company_time_zone_put",
    request_body = CompanyTimeZoneInput,
    responses((status = 200, body = CalendarSettings), (status = 403, body = ErrorBody),
              (status = 422, body = ErrorBody)))]
pub(crate) async fn put_company_zone(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(input): Json<CompanyTimeZoneInput>,
) -> AppResult<Json<CalendarSettings>> {
    user.require(Permission::UsersAdmin)?;
    let zone = tz::parse(&input.time_zone)?;
    let mut tx = state.db.begin().await?;
    time_zone::set_company_zone(&mut tx, user.company_id, zone.name()).await?;
    audit::record(
        &mut tx,
        &user,
        "company_time_zone",
        user.company_id,
        "updated",
        serde_json::json!({ "time_zone": zone.name() }),
    )
    .await?;
    let out = load(&mut tx, &user).await?;
    tx.commit().await?;
    Ok(Json(out))
}

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct DirectoryUser {
    pub id: Uuid,
    pub display_name: String,
    /// The zone the person works in.
    pub time_zone: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct DirectoryTeam {
    pub id: Uuid,
    pub name: String,
    pub member_ids: Vec<Uuid>,
}

/// Whom a meeting can invite inside the company.
#[derive(Debug, Serialize, ToSchema)]
pub struct CalendarDirectory {
    pub users: Vec<DirectoryUser>,
    pub teams: Vec<DirectoryTeam>,
}

#[utoipa::path(get, path = "/calendar/directory", tag = "calendar", operation_id = "calendar_directory",
    responses((status = 200, body = CalendarDirectory), (status = 403, body = ErrorBody)))]
pub(crate) async fn directory(
    State(state): State<AppState>,
    user: CurrentUser,
) -> AppResult<Json<CalendarDirectory>> {
    user.require(Permission::CalendarRead)?;
    let mut conn = state.db.acquire().await?;
    let company = time_zone::company_zone(&mut conn, user.company_id).await?;
    let rows: Vec<(Uuid, String, Option<String>)> = sqlx::query_as(
        "SELECT u.id, u.display_name, u.time_zone FROM core.users u
         JOIN core.user_companies uc ON uc.user_id = u.id
         WHERE uc.company_id = $1 AND u.active AND uc.active AND NOT u.is_service
         ORDER BY u.display_name, u.id",
    )
    .bind(user.company_id)
    .fetch_all(&mut *conn)
    .await?;
    let teams = tradocraft_helpdesk::teams::teams_with_members(&mut conn, user.company_id).await?;
    Ok(Json(CalendarDirectory {
        users: rows
            .into_iter()
            .map(|(id, display_name, own)| DirectoryUser {
                id,
                display_name,
                time_zone: tz::effective(own.as_deref(), &company).name().to_string(),
            })
            .collect(),
        teams: teams
            .into_iter()
            .map(|(id, name, member_ids)| DirectoryTeam {
                id,
                name,
                member_ids,
            })
            .collect(),
    }))
}
