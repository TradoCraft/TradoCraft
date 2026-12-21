//! The calendar feed of a person (ADR 0126): a secret link that a calendar program (Outlook,
//! Google Calendar, Apple Calendar, Thunderbird) subscribes to, and that lists the person's own
//! meetings from 30 days back to a year ahead as an iCalendar file.
//!
//! The link carries a random token (`tcf_` and 64 hex digits); only its SHA-256 is stored, as for
//! unsubscribe links. A person has at most one link in force: making a new one revokes the old.
//! Reading the feed needs no login (calendar programs cannot sign in), so the token is the only
//! key; the API rate-limits the path per client address. The rights of the person are checked
//! again on every read: someone who left, lost the calendar or the module gets 404, as does an
//! unknown or revoked token.

use axum::extract::{Path, State};
use axum::http::header::{CACHE_CONTROL, CONTENT_DISPOSITION, CONTENT_TYPE};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use chrono::{DateTime, Duration, Utc};
use rand::Rng;
use serde::Serialize;
use sha2::{Digest, Sha256};
use sqlx::FromRow;
use tradocraft_core::audit;
use tradocraft_core::{new_id, AppError, AppResult, AppState, CurrentUser, Permission};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::ical;
use crate::invites::ics_event;
use crate::model::*;
use crate::people;
use crate::recur;

type ErrorBody = tradocraft_core::error::ErrorBody;

pub const TOKEN_PREFIX: &str = "tcf_";
/// How far back and ahead the feed reaches.
const DAYS_BACK: i64 = 30;
const DAYS_AHEAD: i64 = 365;
/// The most meetings one feed lists.
const MAX_EVENTS: i64 = 2000;
/// At most this many pages of [`MAX_EVENTS`] meetings are read for one feed.
const MAX_PAGES: usize = 5;

/// A new random token and its hash.
fn new_token() -> (String, Vec<u8>) {
    let mut bytes = [0u8; 32];
    rand::rng().fill_bytes(&mut bytes);
    let token = format!(
        "{TOKEN_PREFIX}{}",
        bytes.iter().map(|b| format!("{b:02x}")).collect::<String>()
    );
    let hash = hash_token(&token);
    (token, hash)
}

pub fn hash_token(token: &str) -> Vec<u8> {
    Sha256::digest(token.trim().as_bytes()).to_vec()
}

/// The path of the feed of `token` under the API's base address.
pub fn feed_path(token: &str) -> String {
    format!("/api/v1/calendar/feed/{token}.ics")
}

/// The caller's feed link: whether one is in force. The link itself is shown only once.
#[derive(Debug, Serialize, ToSchema)]
pub struct FeedTokenStatus {
    pub active: bool,
    pub created_at: Option<DateTime<Utc>>,
    /// When a calendar program last read the feed (to the minute).
    pub used_at: Option<DateTime<Utc>>,
}

/// A new feed link. Store it now: it cannot be shown again.
#[derive(Debug, Serialize, ToSchema)]
pub struct FeedTokenCreated {
    pub token: String,
    /// `/api/v1/calendar/feed/{token}.ics`: put the API's address in front of it.
    pub path: String,
    pub created_at: DateTime<Utc>,
}

#[derive(FromRow)]
struct TokenRow {
    created_at: DateTime<Utc>,
    used_at: Option<DateTime<Utc>>,
}

#[utoipa::path(get, path = "/calendar/feed-token", tag = "calendar", operation_id = "calendar_feed_token_get",
    responses((status = 200, body = FeedTokenStatus), (status = 403, body = ErrorBody)))]
pub(crate) async fn get_token(
    State(state): State<AppState>,
    user: CurrentUser,
) -> AppResult<Json<FeedTokenStatus>> {
    user.require(Permission::CalendarRead)?;
    let row: Option<TokenRow> = sqlx::query_as(
        "SELECT created_at, used_at FROM calendar.feed_tokens
         WHERE user_id = $1 AND company_id = $2 AND revoked_at IS NULL",
    )
    .bind(user.user_id)
    .bind(user.company_id)
    .fetch_optional(&state.db)
    .await?;
    Ok(Json(FeedTokenStatus {
        active: row.is_some(),
        created_at: row.as_ref().map(|r| r.created_at),
        used_at: row.and_then(|r| r.used_at),
    }))
}

#[utoipa::path(post, path = "/calendar/feed-token", tag = "calendar", operation_id = "calendar_feed_token_create",
    responses((status = 201, body = FeedTokenCreated, description = "A new link; the one in force before, if any, no longer works"),
              (status = 403, body = ErrorBody)))]
pub(crate) async fn create_token(
    State(state): State<AppState>,
    user: CurrentUser,
) -> AppResult<(StatusCode, Json<FeedTokenCreated>)> {
    user.require(Permission::CalendarRead)?;
    let mut tx = state.db.begin().await?;
    let revoked = sqlx::query(
        "UPDATE calendar.feed_tokens SET revoked_at = now()
         WHERE user_id = $1 AND company_id = $2 AND revoked_at IS NULL",
    )
    .bind(user.user_id)
    .bind(user.company_id)
    .execute(&mut *tx)
    .await?
    .rows_affected();
    let (token, hash) = new_token();
    let id = new_id();
    let created_at: DateTime<Utc> = sqlx::query_scalar(
        "INSERT INTO calendar.feed_tokens (id, user_id, company_id, token_hash)
         VALUES ($1, $2, $3, $4) RETURNING created_at",
    )
    .bind(id)
    .bind(user.user_id)
    .bind(user.company_id)
    .bind(&hash)
    .fetch_one(&mut *tx)
    .await?;
    audit::record(
        &mut tx,
        &user,
        "calendar_feed_token",
        id,
        if revoked > 0 { "rotated" } else { "created" },
        serde_json::json!({}),
    )
    .await?;
    tx.commit().await?;
    Ok((
        StatusCode::CREATED,
        Json(FeedTokenCreated {
            path: feed_path(&token),
            token,
            created_at,
        }),
    ))
}

#[utoipa::path(delete, path = "/calendar/feed-token", tag = "calendar", operation_id = "calendar_feed_token_revoke",
    responses((status = 204, description = "The link no longer works (also when there was none)"),
              (status = 403, body = ErrorBody)))]
pub(crate) async fn revoke_token(
    State(state): State<AppState>,
    user: CurrentUser,
) -> AppResult<StatusCode> {
    user.require(Permission::CalendarRead)?;
    let mut tx = state.db.begin().await?;
    let ids: Vec<Uuid> = sqlx::query_scalar(
        "UPDATE calendar.feed_tokens SET revoked_at = now()
         WHERE user_id = $1 AND company_id = $2 AND revoked_at IS NULL RETURNING id",
    )
    .bind(user.user_id)
    .bind(user.company_id)
    .fetch_all(&mut *tx)
    .await?;
    for id in ids {
        audit::record(
            &mut tx,
            &user,
            "calendar_feed_token",
            id,
            "revoked",
            serde_json::json!({}),
        )
        .await?;
    }
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(FromRow)]
struct Holder {
    user_id: Uuid,
    company_id: Uuid,
}

/// The calendar file of the feed `token` (the path segment may end in `.ics`).
#[utoipa::path(get, path = "/calendar/feed/{token}", tag = "calendar", operation_id = "calendar_feed",
    params(("token" = String, Path, description = "The feed token followed by `.ics`")),
    responses((status = 200, content_type = "text/calendar", body = String,
               description = "The person's meetings from 30 days ago to a year ahead"),
              (status = 404, body = ErrorBody), (status = 429, body = ErrorBody)))]
pub(crate) async fn feed(
    State(state): State<AppState>,
    Path(token): Path<String>,
) -> AppResult<Response> {
    let token = token.strip_suffix(".ics").unwrap_or(&token);
    if !token.starts_with(TOKEN_PREFIX) || token.len() != TOKEN_PREFIX.len() + 64 {
        return Err(AppError::NotFound("calendar feed"));
    }
    let mut conn = state.db.acquire().await?;
    let holder: Option<Holder> = sqlx::query_as(
        "SELECT user_id, company_id FROM calendar.feed_tokens
         WHERE token_hash = $1 AND revoked_at IS NULL",
    )
    .bind(hash_token(token))
    .fetch_optional(&mut *conn)
    .await?;
    let Some(holder) = holder else {
        return Err(AppError::NotFound("calendar feed"));
    };
    // The person as they are now: still a member, still allowed to read the calendar.
    let person = people::load(&mut conn, holder.company_id, &[holder.user_id])
        .await?
        .into_iter()
        .next()
        .filter(|p| p.as_user().can(Permission::CalendarRead))
        .ok_or(AppError::NotFound("calendar feed"))?;
    sqlx::query(
        "UPDATE calendar.feed_tokens SET used_at = date_trunc('minute', now())
         WHERE token_hash = $1 AND company_id = $2
           AND (used_at IS NULL OR used_at < date_trunc('minute', now()))",
    )
    .bind(hash_token(token))
    .bind(holder.company_id)
    .execute(&mut *conn)
    .await?;
    let now = Utc::now();
    let text = feed_text(&mut conn, &person, now).await?;
    Ok((
        [
            (CONTENT_TYPE, "text/calendar; charset=utf-8"),
            (CONTENT_DISPOSITION, "inline; filename=\"calendar.ics\""),
            (CACHE_CONTROL, "private, max-age=300"),
        ],
        text,
    )
        .into_response())
}

/// The calendar file of `person`'s own meetings (organized, or invited and not declined) around
/// `now`.
async fn feed_text(
    conn: &mut sqlx::PgConnection,
    person: &people::Person,
    now: DateTime<Utc>,
) -> AppResult<String> {
    let (from, to) = (
        now - Duration::days(DAYS_BACK),
        now + Duration::days(DAYS_AHEAD),
    );
    // Read in pages and keep what has an occurrence in the window, so that many old series
    // cannot push current meetings out of the limit.
    let mut events = Vec::new();
    let mut after: Option<(DateTime<Utc>, Uuid)> = None;
    'pages: for _ in 0..MAX_PAGES {
        let rows: Vec<EventRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
            "{EVENT_SELECT}
             WHERE e.company_id = $1 AND e.status = 'confirmed'
               AND (e.organizer_id = $2 OR EXISTS (
                    SELECT 1 FROM calendar.attendees a
                    WHERE a.event_id = e.id AND a.user_id = $2 AND a.response <> 'declined'))
               AND (e.ends_at >= $3 OR e.rrule IS NOT NULL)
               AND (e.starts_at < $4
                    OR (e.rrule IS NOT NULL AND EXISTS (
                        SELECT 1 FROM calendar.exceptions x
                        WHERE x.event_id = e.id AND NOT x.cancelled AND x.starts_at < $4)))
               AND ($5::timestamptz IS NULL OR (e.starts_at, e.id) > ($5, $6))
             ORDER BY e.starts_at, e.id
             LIMIT {MAX_EVENTS}"
        )))
        .bind(person.company_id)
        .bind(person.user_id)
        .bind(from)
        .bind(to)
        .bind(after.map(|a| a.0))
        .bind(after.map(|a| a.1))
        .fetch_all(&mut *conn)
        .await?;
        let full = rows.len() as i64 >= MAX_EVENTS;
        after = rows.last().map(|r| (r.starts_at, r.id));
        let ids: Vec<Uuid> = rows.iter().map(|r| r.id).collect();
        let excs = exceptions_of(conn, &ids).await?;
        for r in &rows {
            let own: Vec<ExceptionRow> = excs
                .iter()
                .filter(|x| x.event_id == r.id)
                .cloned()
                .collect();
            if r.rrule.is_some() {
                let as_exc: Vec<recur::Exception> =
                    own.iter().map(ExceptionRow::as_exception).collect();
                let found = recur::expand(&r.timing(), &as_exc, from, to)
                    .map(|x| !x.occurrences.is_empty())
                    .unwrap_or(false);
                if !found {
                    continue;
                }
            }
            events.push(ics_event(r, &own, None, Vec::new()));
            if events.len() as i64 >= MAX_EVENTS {
                break 'pages;
            }
        }
        if !full {
            break;
        }
    }
    Ok(ical::calendar(
        None,
        Some(&person.display_name),
        &events,
        now,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokens_are_long_random_and_hashed() {
        let (a, ha) = new_token();
        let (b, hb) = new_token();
        assert!(a.starts_with("tcf_"));
        assert_eq!(a.len(), 4 + 64);
        assert_ne!(a, b);
        assert_ne!(ha, hb);
        assert_eq!(ha, hash_token(&a));
        assert_eq!(ha.len(), 32);
        assert_eq!(feed_path(&a), format!("/api/v1/calendar/feed/{a}.ics"));
    }
}
