//! Machine sign-in (ADR 0113): service accounts and their API tokens. A service account is a
//! user of one company that no person signs in as; an external tool sends one of its tokens as
//! `Authorization: Bearer tcs_...` and then acts with the roles of the account. Everything here
//! needs `users.admin`, which a service account never has, whatever its roles.

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use chrono::{DateTime, Utc};
use rand::Rng;
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgConnection};
use utoipa::ToSchema;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use uuid::Uuid;

use crate::admin::{check_name, check_roles};
use crate::auth::{hash_api_token, Permission, API_TOKEN_PREFIX};
use crate::{audit, new_id, AppError, AppResult, AppState, CurrentUser};

type ErrorBody = crate::error::ErrorBody;

/// Longest life of a token, in days.
pub const MAX_TOKEN_DAYS: u32 = 366;
/// Most tokens of one account that are valid at the same time.
pub const MAX_VALID_TOKENS: i64 = 5;
const MAX_LABEL: usize = 100;

/// A token of a service account, without the token itself.
#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct ApiTokenInfo {
    pub id: Uuid,
    pub label: String,
    /// The last characters of the token.
    pub hint: String,
    pub created_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    /// Set when the token was revoked; it no longer signs in.
    pub revoked_at: Option<DateTime<Utc>>,
    /// When the token last signed in (to the minute); null if never.
    pub last_used_at: Option<DateTime<Utc>>,
}

/// A service account of the active company.
#[derive(Debug, Serialize, ToSchema)]
pub struct ServiceAccount {
    pub id: Uuid,
    pub name: String,
    pub roles: Vec<String>,
    /// A deactivated account keeps its tokens, but none of them signs in.
    pub active: bool,
    pub created_at: DateTime<Utc>,
    /// Newest first, revoked and expired ones included.
    pub tokens: Vec<ApiTokenInfo>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ServiceAccountInput {
    pub name: String,
    /// Roles as for a person. Whatever they are, the account cannot administer users or sign-in.
    pub roles: Vec<String>,
    #[serde(default = "default_true")]
    pub active: bool,
}

fn default_true() -> bool {
    true
}

fn default_days() -> u32 {
    90
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ApiTokenInput {
    /// What the token is for, e.g. the name of the tool or the machine.
    #[serde(default)]
    pub label: String,
    /// 1 to 366; 90 when absent.
    #[serde(default = "default_days")]
    pub expires_in_days: u32,
}

/// A new token. `token` is shown this once and cannot be read again.
#[derive(Debug, Serialize, ToSchema)]
pub struct ApiTokenCreated {
    pub token: String,
    pub info: ApiTokenInfo,
}

#[derive(FromRow)]
struct AccountRow {
    id: Uuid,
    name: String,
    roles: Vec<String>,
    active: bool,
    created_at: DateTime<Utc>,
}

const ACCOUNT_SELECT: &str = "SELECT u.id, u.display_name AS name, uc.roles,
        (u.active AND uc.active) AS active, u.created_at
    FROM core.user_companies uc JOIN core.users u ON u.id = uc.user_id
    WHERE uc.company_id = $1 AND u.is_service";

const TOKEN_SELECT: &str = "SELECT id, label, hint, created_at, expires_at, revoked_at,
        last_used_at FROM core.api_tokens";

async fn tokens_of(
    conn: &mut PgConnection,
    company_id: Uuid,
    user_id: Uuid,
) -> AppResult<Vec<ApiTokenInfo>> {
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{TOKEN_SELECT} WHERE company_id = $1 AND user_id = $2 ORDER BY created_at DESC, id DESC"
    )))
    .bind(company_id)
    .bind(user_id)
    .fetch_all(conn)
    .await?)
}

async fn load(
    conn: &mut PgConnection,
    company_id: Uuid,
    id: Uuid,
    lock: bool,
) -> AppResult<ServiceAccount> {
    let row: AccountRow = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{ACCOUNT_SELECT} AND u.id = $2{}",
        if lock { " FOR UPDATE OF uc" } else { "" }
    )))
    .bind(company_id)
    .bind(id)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or(AppError::NotFound("service account"))?;
    let tokens = tokens_of(conn, company_id, id).await?;
    Ok(ServiceAccount {
        id: row.id,
        name: row.name,
        roles: row.roles,
        active: row.active,
        created_at: row.created_at,
        tokens,
    })
}

/// A new random token, what is stored of it and its hint.
fn new_token() -> (String, Vec<u8>, String) {
    let mut bytes = [0u8; 32];
    rand::rng().fill_bytes(&mut bytes);
    let secret: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
    let hint = format!("…{}", &secret[secret.len() - 4..]);
    let token = format!("{API_TOKEN_PREFIX}{secret}");
    let hash = hash_api_token(&token);
    (token, hash, hint)
}

/// The service accounts of the active company with their tokens.
#[utoipa::path(get, path = "/admin/service-accounts", tag = "core",
    responses((status = 200, body = Vec<ServiceAccount>), (status = 403, body = ErrorBody)))]
async fn list_service_accounts(
    State(state): State<AppState>,
    user: CurrentUser,
) -> AppResult<Json<Vec<ServiceAccount>>> {
    user.require(Permission::UsersAdmin)?;
    let mut conn = state.db.acquire().await?;
    let rows: Vec<AccountRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{ACCOUNT_SELECT} ORDER BY lower(u.display_name), u.id"
    )))
    .bind(user.company_id)
    .fetch_all(&mut *conn)
    .await?;
    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        let tokens = tokens_of(&mut conn, user.company_id, row.id).await?;
        out.push(ServiceAccount {
            id: row.id,
            name: row.name,
            roles: row.roles,
            active: row.active,
            created_at: row.created_at,
            tokens,
        });
    }
    Ok(Json(out))
}

/// Creates a service account: an identity for an external tool, with roles in this company and
/// no way to sign in until it gets a token.
#[utoipa::path(post, path = "/admin/service-accounts", tag = "core",
    request_body = ServiceAccountInput,
    responses((status = 201, body = ServiceAccount), (status = 403, body = ErrorBody),
              (status = 422, body = ErrorBody)))]
async fn create_service_account(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(input): Json<ServiceAccountInput>,
) -> AppResult<(StatusCode, Json<ServiceAccount>)> {
    user.require(Permission::UsersAdmin)?;
    let name = check_name(&input.name)?;
    let roles = check_roles(&input.roles)?;
    let id = new_id();
    let mut tx = state.db.begin().await?;
    // Users need a unique address; this one cannot receive mail and no person can claim it.
    sqlx::query(
        "INSERT INTO core.users (id, email, display_name, is_service) VALUES ($1, $2, $3, true)",
    )
    .bind(id)
    .bind(format!("service-{}@service.invalid", id.simple()))
    .bind(&name)
    .execute(&mut *tx)
    .await?;
    sqlx::query(
        "INSERT INTO core.user_companies (user_id, company_id, roles, is_default, active)
         VALUES ($1, $2, $3, true, $4)",
    )
    .bind(id)
    .bind(user.company_id)
    .bind(&roles)
    .bind(input.active)
    .execute(&mut *tx)
    .await?;
    audit::record(
        &mut tx,
        &user,
        "service_account",
        id,
        "created",
        serde_json::json!({ "name": name, "roles": roles }),
    )
    .await?;
    let account = load(&mut tx, user.company_id, id, false).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(account)))
}

/// Changes the name, roles and state of a service account. New roles count from the next
/// request of its tokens; a deactivated account no longer signs in.
#[utoipa::path(put, path = "/admin/service-accounts/{id}", tag = "core",
    params(("id" = Uuid, Path)), request_body = ServiceAccountInput,
    responses((status = 200, body = ServiceAccount), (status = 403, body = ErrorBody),
              (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
async fn update_service_account(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<ServiceAccountInput>,
) -> AppResult<Json<ServiceAccount>> {
    user.require(Permission::UsersAdmin)?;
    let name = check_name(&input.name)?;
    let roles = check_roles(&input.roles)?;
    let mut tx = state.db.begin().await?;
    let before = load(&mut tx, user.company_id, id, true).await?;
    sqlx::query("UPDATE core.users SET display_name = $2 WHERE id = $1 AND is_service")
        .bind(id)
        .bind(&name)
        .execute(&mut *tx)
        .await?;
    sqlx::query(
        "UPDATE core.user_companies SET roles = $3, active = $4
         WHERE user_id = $1 AND company_id = $2",
    )
    .bind(id)
    .bind(user.company_id)
    .bind(&roles)
    .bind(input.active)
    .execute(&mut *tx)
    .await?;
    audit::record(
        &mut tx,
        &user,
        "service_account",
        id,
        "updated",
        serde_json::json!({
            "name": name,
            "roles": { "before": before.roles, "after": roles },
            "active": { "before": before.active, "after": input.active },
        }),
    )
    .await?;
    let account = load(&mut tx, user.company_id, id, false).await?;
    tx.commit().await?;
    Ok(Json(account))
}

/// Creates a token for a service account. The answer is the only time the token is shown; store
/// it in the secret store of the tool. An account can have several valid tokens, so a token is
/// replaced by creating the next one, switching the tool over and revoking the old one.
#[utoipa::path(post, path = "/admin/service-accounts/{id}/tokens", tag = "core",
    params(("id" = Uuid, Path)), request_body = ApiTokenInput,
    responses((status = 201, body = ApiTokenCreated), (status = 403, body = ErrorBody),
              (status = 404, body = ErrorBody), (status = 409, body = ErrorBody),
              (status = 422, body = ErrorBody)))]
async fn create_api_token(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<ApiTokenInput>,
) -> AppResult<(StatusCode, Json<ApiTokenCreated>)> {
    user.require(Permission::UsersAdmin)?;
    let label = input.label.trim();
    if label.chars().count() > MAX_LABEL {
        return Err(AppError::Validation(format!(
            "label is at most {MAX_LABEL} characters"
        )));
    }
    if input.expires_in_days == 0 || input.expires_in_days > MAX_TOKEN_DAYS {
        return Err(AppError::Validation(format!(
            "expires_in_days must be 1 to {MAX_TOKEN_DAYS}"
        )));
    }
    let mut tx = state.db.begin().await?;
    load(&mut tx, user.company_id, id, true).await?;
    let valid: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM core.api_tokens
         WHERE company_id = $1 AND user_id = $2 AND revoked_at IS NULL AND expires_at > now()",
    )
    .bind(user.company_id)
    .bind(id)
    .fetch_one(&mut *tx)
    .await?;
    if valid >= MAX_VALID_TOKENS {
        return Err(AppError::Conflict(format!(
            "this account already has {MAX_VALID_TOKENS} valid tokens; revoke one first"
        )));
    }
    let (token, hash, hint) = new_token();
    let token_id = new_id();
    let info: ApiTokenInfo = sqlx::query_as(
        "INSERT INTO core.api_tokens
            (id, company_id, user_id, label, token_hash, hint, expires_at, created_by)
         VALUES ($1, $2, $3, $4, $5, $6, now() + make_interval(days => $7), $8)
         RETURNING id, label, hint, created_at, expires_at, revoked_at, last_used_at",
    )
    .bind(token_id)
    .bind(user.company_id)
    .bind(id)
    .bind(label)
    .bind(hash)
    .bind(&hint)
    .bind(input.expires_in_days as i32)
    .bind(user.user_id)
    .fetch_one(&mut *tx)
    .await?;
    audit::record(
        &mut tx,
        &user,
        "service_account",
        id,
        "token_created",
        serde_json::json!({ "token_id": token_id, "label": label, "expires_at": info.expires_at }),
    )
    .await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(ApiTokenCreated { token, info })))
}

/// Revokes a token: it stops signing in at once. Revoking twice is not an error.
#[utoipa::path(delete, path = "/admin/service-accounts/{id}/tokens/{token_id}", tag = "core",
    params(("id" = Uuid, Path), ("token_id" = Uuid, Path)),
    responses((status = 204), (status = 403, body = ErrorBody), (status = 404, body = ErrorBody)))]
async fn revoke_api_token(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, token_id)): Path<(Uuid, Uuid)>,
) -> AppResult<StatusCode> {
    user.require(Permission::UsersAdmin)?;
    let mut tx = state.db.begin().await?;
    let found: Option<bool> = sqlx::query_scalar(
        "SELECT revoked_at IS NULL FROM core.api_tokens
         WHERE id = $1 AND user_id = $2 AND company_id = $3 FOR UPDATE",
    )
    .bind(token_id)
    .bind(id)
    .bind(user.company_id)
    .fetch_optional(&mut *tx)
    .await?;
    let valid = found.ok_or(AppError::NotFound("token"))?;
    if valid {
        sqlx::query(
            "UPDATE core.api_tokens SET revoked_at = now() WHERE id = $1 AND company_id = $2",
        )
        .bind(token_id)
        .bind(user.company_id)
        .execute(&mut *tx)
        .await?;
        audit::record(
            &mut tx,
            &user,
            "service_account",
            id,
            "token_revoked",
            serde_json::json!({ "token_id": token_id }),
        )
        .await?;
    }
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(list_service_accounts, create_service_account))
        .routes(routes!(update_service_account))
        .routes(routes!(create_api_token))
        .routes(routes!(revoke_api_token))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokens_are_long_random_and_stored_as_a_hash() {
        let (a, hash, hint) = new_token();
        let (b, ..) = new_token();
        assert!(a.starts_with(API_TOKEN_PREFIX));
        assert_eq!(a.len(), API_TOKEN_PREFIX.len() + 64);
        assert_ne!(a, b);
        assert_eq!(hash, hash_api_token(&a));
        assert_eq!(hash.len(), 32);
        assert!(a.ends_with(hint.trim_start_matches('…')));
    }
}
