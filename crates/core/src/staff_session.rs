//! Signing a staff token out before it expires (ADR 0111).
//!
//! Staff tokens come from the identity provider and are checked by signature, so the API cannot
//! make one stop working by itself. Signing out records a SHA-256 hash of the token until the
//! token expires, and [`crate::auth::CurrentUser`] refuses a token whose hash is recorded.

use axum::extract::State;
use axum::http::request::Parts;
use axum::http::StatusCode;
use chrono::{DateTime, Utc};
use sha2::{Digest, Sha256};
use sqlx::PgExecutor;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::{AppError, AppResult, AppState};

/// The hash a revoked token is kept under: of its signed part (header and payload), not of the
/// signature. One token can carry more than one valid signature encoding (an ECDSA signature and
/// its mirror, or base64 with other trailing bits); all of them are the same token.
pub fn token_hash(token: &str) -> Vec<u8> {
    let signed = token.rsplit_once('.').map_or(token, |(signed, _)| signed);
    Sha256::digest(signed.as_bytes()).to_vec()
}

/// Whether this token was signed out.
pub async fn is_revoked(db: impl PgExecutor<'_>, token: &str) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM core.revoked_tokens WHERE token_hash = $1)")
        .bind(token_hash(token))
        .fetch_one(db)
        .await
}

/// The latest expiry an entry is kept under: 9999-12-31T23:59:59Z, which the database can store.
const LATEST_EXPIRY: i64 = 253_402_300_799;

/// When the token expires, read as the verifier reads `exp`: a NumericDate may have a fraction.
/// Rounded up, so the entry never ends before the token does. The verifier takes any `exp` in
/// the future, however far, so one past [`LATEST_EXPIRY`] is kept until then.
fn expiry(token: &str) -> Option<DateTime<Utc>> {
    let exp = crate::identity::peek_claim(token, "exp")?.as_f64()?;
    if !exp.is_finite() {
        return None;
    }
    let secs = if exp >= LATEST_EXPIRY as f64 {
        LATEST_EXPIRY
    } else {
        exp.ceil() as i64
    };
    DateTime::<Utc>::from_timestamp(secs, 0)
}

/// Signs out: this bearer token stops working at once, also where a copy of it is still kept.
/// Other tokens of the same person, on other devices, are not affected.
/// It works whatever the company memberships and roles: signing out needs only a valid token.
/// With development sign-in there is no token, so there is nothing to revoke.
#[utoipa::path(delete, path = "/me/session", tag = "core",
    responses((status = 204), (status = 401, body = crate::error::ErrorBody)))]
async fn sign_out(State(state): State<AppState>, parts: Parts) -> AppResult<StatusCode> {
    let Some(token) = crate::auth::bearer_token(&parts) else {
        return match state.auth.as_ref() {
            crate::auth::AuthConfig::Oidc(_) => Err(AppError::Unauthorized),
            _ => Ok(StatusCode::NO_CONTENT),
        };
    };
    let Some(user_id) = crate::auth::token_user_id(&state, token).await? else {
        return Ok(StatusCode::NO_CONTENT);
    };
    // The verifier checked `exp`, so a token without a readable one does not get here.
    let expires_at = expiry(token).ok_or(AppError::Unauthorized)?;
    let mut tx = state.db.begin().await?;
    // Old entries are dropped here: a token past its expiry is refused anyway. One kept until
    // the cap stands for a later expiry, so it is never dropped.
    sqlx::query(
        "DELETE FROM core.revoked_tokens
          WHERE expires_at < now() - interval '1 day' AND expires_at < $1",
    )
    .bind(DateTime::<Utc>::from_timestamp(LATEST_EXPIRY, 0))
    .execute(&mut *tx)
    .await?;
    let added = sqlx::query(
        "INSERT INTO core.revoked_tokens (token_hash, user_id, expires_at) VALUES ($1, $2, $3)
         ON CONFLICT (token_hash) DO NOTHING",
    )
    .bind(token_hash(token))
    .bind(user_id)
    .bind(expires_at)
    .execute(&mut *tx)
    .await?
    .rows_affected();
    if added > 0 {
        // Under the person's default company: signing out is not tied to one.
        sqlx::query(
            "INSERT INTO audit.events (company_id, user_id, entity, entity_id, action, data)
             VALUES ((SELECT company_id FROM core.user_companies
                       WHERE user_id = $1 AND active ORDER BY is_default DESC, company_id LIMIT 1),
                     $1, 'user', $1, 'sign_out', $2)",
        )
        .bind(user_id)
        .bind(serde_json::json!({ "token_expires_at": expires_at }))
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new().routes(routes!(sign_out))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_signature_encoding_of_a_token_has_one_hash() {
        assert_eq!(token_hash("h.p.sig"), token_hash("h.p.other-sig"));
        assert_ne!(token_hash("h.p.sig"), token_hash("h.q.sig"));
        assert_ne!(token_hash("h.p.sig"), token_hash("g.p.sig"));
    }

    fn with_exp(exp: &str) -> String {
        use base64::Engine;
        let payload =
            base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(format!(r#"{{"exp":{exp}}}"#));
        format!("h.{payload}.sig")
    }

    #[test]
    fn every_expiry_the_verifier_takes_can_be_kept() {
        let at = |exp: &str| expiry(&with_exp(exp)).map(|t| t.timestamp());
        assert_eq!(at("2000000000"), Some(2_000_000_000));
        assert_eq!(at("2000000000.25"), Some(2_000_000_001));
        assert_eq!(at("1e15"), Some(LATEST_EXPIRY));
        assert_eq!(at("1e300"), Some(LATEST_EXPIRY));
        assert_eq!(at("253402300799.5"), Some(LATEST_EXPIRY));
        assert_eq!(at("\"soon\""), None);
    }
}
