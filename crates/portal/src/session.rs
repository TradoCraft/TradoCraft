//! Portal tokens and the extractor that turns `Authorization: Bearer <session token>` into the
//! logged-in contact.
//!
//! Login links and session tokens are 256 random bits. Only their SHA-256 hash is stored, so a
//! database leak does not give access. Both are prefixed so that leaked ones are recognisable.

use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use rand::Rng;
use sha2::{Digest, Sha256};
use tradocraft_core::{AppError, AppState};
use tradocraft_helpdesk::portal::Viewer;
use uuid::Uuid;

pub const LINK_PREFIX: &str = "tcl_";
pub const SESSION_PREFIX: &str = "tcs_";

/// A session not used for this many minutes ends, however long it had left (a portal left open
/// on a shared or lost device).
pub const IDLE_MINUTES: i32 = 60;
/// How stale the last-seen time may get before a request moves it on: most requests then only
/// read the session row.
const SEEN_RESOLUTION_SECONDS: i32 = 60;

/// A new random token and its hash.
pub fn new_token(prefix: &str) -> (String, Vec<u8>) {
    let mut bytes = [0u8; 32];
    rand::rng().fill_bytes(&mut bytes);
    let token = format!(
        "{prefix}{}",
        bytes.iter().map(|b| format!("{b:02x}")).collect::<String>()
    );
    let hash = hash_token(&token);
    (token, hash)
}

pub fn hash_token(token: &str) -> Vec<u8> {
    Sha256::digest(token.trim().as_bytes()).to_vec()
}

/// The contact behind a valid portal session.
#[derive(Debug, Clone)]
pub struct PortalUser {
    pub session_id: Uuid,
    pub contact_id: Uuid,
    pub customer_id: Uuid,
    pub company_id: Uuid,
    pub scope: String,
}

impl PortalUser {
    pub fn viewer(&self) -> Viewer {
        Viewer {
            company_id: self.company_id,
            contact_id: self.contact_id,
            customer_id: self.customer_id,
            scope: self.scope.clone(),
        }
    }
}

impl FromRequestParts<AppState> for PortalUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let token = parts
            .headers
            .get("authorization")
            .and_then(|v| v.to_str().ok())
            .and_then(|h| h.strip_prefix("Bearer "))
            .map(str::trim)
            .filter(|t| t.starts_with(SESSION_PREFIX))
            .ok_or(AppError::Unauthorized)?;
        // The contact must still be allowed in: switching off portal access, deactivating the
        // person or the customer ends the session immediately.
        // An idle session ends too.
        let row: Option<(Uuid, Uuid, Uuid, Uuid, String, bool)> = sqlx::query_as(
            "SELECT s.id, s.contact_id, c.customer_id, s.company_id, c.portal_scope,
                    s.last_seen_at < now() - make_interval(secs => $3)
             FROM portal.sessions s
             JOIN crm.contacts c ON c.id = s.contact_id
             JOIN crm.customers cu ON cu.id = c.customer_id
             WHERE s.token_hash = $1 AND s.revoked_at IS NULL AND s.expires_at > now()
               AND s.last_seen_at > now() - make_interval(mins => $2)
               AND c.active AND c.portal_access AND cu.active",
        )
        .bind(hash_token(token))
        .bind(IDLE_MINUTES)
        .bind(SEEN_RESOLUTION_SECONDS)
        .fetch_optional(&state.db)
        .await?;
        let (session_id, contact_id, customer_id, company_id, scope, stale) =
            row.ok_or(AppError::Unauthorized)?;
        if stale {
            sqlx::query(
                "UPDATE portal.sessions SET last_seen_at = now()
                 WHERE id = $1 AND company_id = $2 AND last_seen_at < now()",
            )
            .bind(session_id)
            .bind(company_id)
            .execute(&state.db)
            .await?;
        }
        Ok(PortalUser {
            session_id,
            contact_id,
            customer_id,
            company_id,
            scope,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokens_are_unique_prefixed_and_hash_stably() {
        let (a, ha) = new_token(SESSION_PREFIX);
        let (b, _) = new_token(SESSION_PREFIX);
        assert_ne!(a, b);
        assert!(a.starts_with(SESSION_PREFIX));
        assert_eq!(a.len(), SESSION_PREFIX.len() + 64);
        assert_eq!(hash_token(&a), ha);
        assert_eq!(hash_token(&format!(" {a}\n")), ha);
    }
}
