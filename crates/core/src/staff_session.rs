//! Signing a staff token out before it expires (ADR 0111).
//!
//! Staff tokens come from the identity provider and are checked by signature, so the API cannot
//! make one stop working by itself. Signing out records a SHA-256 hash of the token until the
//! token expires, and [`crate::auth::CurrentUser`] refuses a token whose hash is recorded.

use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use chrono::{DateTime, Utc};
use sha2::{Digest, Sha256};
use sqlx::PgExecutor;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::auth::AuthConfig;
use crate::{audit, AppResult, AppState, CurrentUser};

/// The hash a revoked token is kept under.
pub fn token_hash(token: &str) -> Vec<u8> {
    Sha256::digest(token.as_bytes()).to_vec()
}

/// Whether this token was signed out.
pub async fn is_revoked(db: impl PgExecutor<'_>, token: &str) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM core.revoked_tokens WHERE token_hash = $1)")
        .bind(token_hash(token))
        .fetch_one(db)
        .await
}

/// Signs out: this bearer token stops working at once, also where a copy of it is still kept.
/// Other tokens of the same person, on other devices, are not affected.
/// With development sign-in there is no token, so there is nothing to revoke.
#[utoipa::path(delete, path = "/me/session", tag = "core",
    responses((status = 204), (status = 401, body = crate::error::ErrorBody)))]
async fn sign_out(
    State(state): State<AppState>,
    user: CurrentUser,
    headers: HeaderMap,
) -> AppResult<StatusCode> {
    if !matches!(state.auth.as_ref(), AuthConfig::Oidc(_)) {
        return Ok(StatusCode::NO_CONTENT);
    }
    let token = headers
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .and_then(|h| h.trim().strip_prefix("Bearer "))
        .map(str::trim)
        .ok_or(crate::AppError::Unauthorized)?;
    // The extractor verified the token, `exp` included, so the claim is there.
    let expires_at = crate::identity::peek_claim(token, "exp")
        .and_then(|v| v.as_i64())
        .and_then(|s| DateTime::<Utc>::from_timestamp(s, 0))
        .ok_or(crate::AppError::Unauthorized)?;
    let mut tx = state.db.begin().await?;
    // Old entries are dropped here: a token past its expiry is refused anyway.
    sqlx::query("DELETE FROM core.revoked_tokens WHERE expires_at < now() - interval '1 day'")
        .execute(&mut *tx)
        .await?;
    let added = sqlx::query(
        "INSERT INTO core.revoked_tokens (token_hash, user_id, expires_at) VALUES ($1, $2, $3)
         ON CONFLICT (token_hash) DO NOTHING",
    )
    .bind(token_hash(token))
    .bind(user.user_id)
    .bind(expires_at)
    .execute(&mut *tx)
    .await?
    .rows_affected();
    if added > 0 {
        audit::record(
            &mut tx,
            &user,
            "user",
            user.user_id,
            "sign_out",
            serde_json::json!({ "token_expires_at": expires_at }),
        )
        .await?;
    }
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new().routes(routes!(sign_out))
}
