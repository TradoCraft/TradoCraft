//! The chart of accounts (ADR 0123). An account's code is unique per company. Once an account has
//! posted lines its code and kind are fixed; it can still be renamed and deactivated, which stops
//! new postings to it.

use std::collections::BTreeMap;

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::Json;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgConnection};
use tradocraft_core::{audit, new_id, AppError, AppResult, AppState, CurrentUser, Permission};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

type ErrorBody = tradocraft_core::error::ErrorBody;

pub const KINDS: [&str; 5] = ["asset", "liability", "equity", "income", "expense"];

#[derive(Debug, Clone, Serialize, FromRow, ToSchema)]
pub struct Account {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    /// The name in other languages, by language code.
    #[schema(value_type = Object)]
    pub name_translations: serde_json::Value,
    /// asset | liability | equity | income | expense
    pub kind: String,
    /// receivable, payable, bank, cash, stock, vat, fixed_asset, ... or empty.
    pub subkind: String,
    /// Its lines are matched with each other (receivables, payables, bank).
    pub reconcilable: bool,
    pub active: bool,
    pub parent_id: Option<Uuid>,
    /// True when posted lines use the account: its code and kind can no longer change.
    pub used: bool,
    pub version: i64,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct AccountInput {
    pub code: String,
    pub name: String,
    #[serde(default)]
    pub name_translations: BTreeMap<String, String>,
    pub kind: String,
    #[serde(default)]
    pub subkind: String,
    #[serde(default)]
    pub reconcilable: bool,
    #[serde(default = "yes")]
    pub active: bool,
    pub parent_id: Option<Uuid>,
    /// The version that was read, for `PUT`.
    pub version: Option<i64>,
}

fn yes() -> bool {
    true
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct AccountParams {
    /// Code or name contains this.
    pub q: Option<String>,
    pub kind: Option<String>,
    /// Only active (true) or inactive (false) accounts.
    pub active: Option<bool>,
}

const SELECT_ACCOUNT: &str = "SELECT a.id, a.code, a.name, a.name_translations, a.kind, a.subkind,
        a.reconcilable, a.active, a.parent_id,
        EXISTS (SELECT 1 FROM accounting.journal_lines l
                  JOIN accounting.journal_entries e ON e.company_id = l.company_id AND e.id = l.entry_id
                 WHERE l.company_id = a.company_id AND l.account_id = a.id AND e.status = 'posted') AS used,
        a.version, a.updated_at
   FROM accounting.accounts a";

pub(crate) async fn load(
    conn: &mut PgConnection,
    company_id: Uuid,
    id: Uuid,
) -> AppResult<Account> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{SELECT_ACCOUNT} WHERE a.company_id = $1 AND a.id = $2"
    )))
    .bind(company_id)
    .bind(id)
    .fetch_optional(conn)
    .await?
    .ok_or(AppError::NotFound("account"))
}

fn check_input(i: &AccountInput) -> AppResult<()> {
    let v = |m: &str| Err(AppError::Validation(m.into()));
    let code = i.code.trim();
    if code.is_empty() || code.chars().count() > 32 {
        return v("the code has 1 to 32 characters");
    }
    if i.name.trim().is_empty() || i.name.chars().count() > 200 {
        return v("the name has 1 to 200 characters");
    }
    if !KINDS.contains(&i.kind.as_str()) {
        return v("the kind is asset, liability, equity, income or expense");
    }
    if !i
        .subkind
        .chars()
        .all(|c| c.is_ascii_lowercase() || c == '_')
        || i.subkind.len() > 32
    {
        return v("the subkind is lower-case letters and underscores, such as fixed_asset");
    }
    if i.name_translations.len() > 20
        || i.name_translations
            .iter()
            .any(|(k, v)| k.len() > 10 || v.chars().count() > 200)
    {
        return v("at most 20 translations of at most 200 characters");
    }
    Ok(())
}

/// Serialises changes of a company's account tree until the transaction ends. Taken before any
/// account row lock: a move checks its new parent's row through the foreign key, so taking it
/// after a row lock could deadlock with a concurrent move of that parent.
async fn lock_tree(conn: &mut PgConnection, company_id: Uuid) -> AppResult<()> {
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1, 0))")
        .bind(format!("accounting.accounts:{company_id}"))
        .execute(conn)
        .await?;
    Ok(())
}

/// Refuses a parent that is unknown or would make a loop. Changes of the tree of a company are
/// serialised first, so two concurrent moves cannot each pass the check and form a loop together.
async fn check_parent(
    conn: &mut PgConnection,
    company_id: Uuid,
    id: Uuid,
    parent: Option<Uuid>,
) -> AppResult<()> {
    let Some(parent) = parent else {
        return Ok(());
    };
    lock_tree(&mut *conn, company_id).await?;
    // UNION drops rows already seen, so the walk ends at the root or at a loop of any length.
    let looped: Option<bool> = sqlx::query_scalar(
        "WITH RECURSIVE up(id) AS (
             SELECT parent_id FROM accounting.accounts WHERE company_id = $1 AND id = $2
             UNION
             SELECT a.parent_id FROM accounting.accounts a
               JOIN up ON a.company_id = $1 AND a.id = up.id)
         SELECT EXISTS (SELECT 1 FROM up WHERE id = $3)
          WHERE EXISTS (SELECT 1 FROM accounting.accounts WHERE company_id = $1 AND id = $2)",
    )
    .bind(company_id)
    .bind(parent)
    .bind(id)
    .fetch_optional(conn)
    .await?;
    match looped {
        None => Err(AppError::Validation("unknown parent account".into())),
        Some(true) => Err(AppError::Validation(
            "an account cannot be grouped under itself".into(),
        )),
        Some(false) if parent == id => Err(AppError::Validation(
            "an account cannot be grouped under itself".into(),
        )),
        Some(false) => Ok(()),
    }
}

/// Writes a new account; used by the route and by the setup.
pub(crate) async fn insert(
    conn: &mut PgConnection,
    company_id: Uuid,
    i: &AccountInput,
) -> AppResult<Uuid> {
    check_input(i)?;
    let id = new_id();
    check_parent(&mut *conn, company_id, id, i.parent_id).await?;
    sqlx::query(
        "INSERT INTO accounting.accounts
            (id, company_id, code, name, name_translations, kind, subkind, reconcilable, active, parent_id)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)",
    )
    .bind(id)
    .bind(company_id)
    .bind(i.code.trim())
    .bind(i.name.trim())
    .bind(serde_json::to_value(&i.name_translations).unwrap_or_default())
    .bind(&i.kind)
    .bind(&i.subkind)
    .bind(i.reconcilable)
    .bind(i.active)
    .bind(i.parent_id)
    .execute(conn)
    .await
    .map_err(|e| match AppError::from(e) {
        AppError::Conflict(_) => {
            AppError::Conflict(format!("an account with code {} already exists", i.code.trim()))
        }
        other => other,
    })?;
    Ok(id)
}

/// The chart of accounts, by code.
#[utoipa::path(get, path = "/accounting/accounts", tag = "accounting", params(AccountParams),
    responses((status = 200, body = Vec<Account>), (status = 403, body = ErrorBody)))]
pub(crate) async fn list_accounts(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(p): Query<AccountParams>,
) -> AppResult<Json<Vec<Account>>> {
    user.require(Permission::AccountingRead)?;
    let q =
        p.q.as_deref()
            .map(str::trim)
            .filter(|q| !q.is_empty())
            .map(|q| {
                format!(
                    "%{}%",
                    q.replace('\\', "\\\\")
                        .replace('%', "\\%")
                        .replace('_', "\\_")
                )
            });
    let items = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{SELECT_ACCOUNT} WHERE a.company_id = $1
            AND ($2::text IS NULL OR a.code ILIKE $2 OR a.name ILIKE $2)
            AND ($3::text IS NULL OR a.kind = $3)
            AND ($4::bool IS NULL OR a.active = $4)
          ORDER BY a.code LIMIT 5000"
    )))
    .bind(user.company_id)
    .bind(q)
    .bind(p.kind)
    .bind(p.active)
    .fetch_all(&state.db)
    .await?;
    Ok(Json(items))
}

#[utoipa::path(get, path = "/accounting/accounts/{id}", tag = "accounting", params(("id" = Uuid, Path)),
    responses((status = 200, body = Account), (status = 403, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub(crate) async fn get_account(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<Account>> {
    user.require(Permission::AccountingRead)?;
    let mut conn = state.db.acquire().await?;
    Ok(Json(load(&mut conn, user.company_id, id).await?))
}

/// Adds an account to the chart (audited).
#[utoipa::path(post, path = "/accounting/accounts", tag = "accounting", request_body = AccountInput,
    responses((status = 201, body = Account), (status = 403, body = ErrorBody),
              (status = 409, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub(crate) async fn create_account(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(input): Json<AccountInput>,
) -> AppResult<(StatusCode, Json<Account>)> {
    user.require(Permission::AccountingAdmin)?;
    let mut tx = state.db.begin().await?;
    let id = insert(&mut tx, user.company_id, &input).await?;
    let account = load(&mut tx, user.company_id, id).await?;
    audit::record(
        &mut tx,
        &user,
        "account",
        id,
        "created",
        serde_json::to_value(&account).unwrap_or_default(),
    )
    .await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(account)))
}

/// Changes an account (audited). The code and kind of an account with posted lines are fixed.
#[utoipa::path(put, path = "/accounting/accounts/{id}", tag = "accounting", params(("id" = Uuid, Path)),
    request_body = AccountInput,
    responses((status = 200, body = Account), (status = 403, body = ErrorBody), (status = 404, body = ErrorBody),
              (status = 409, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub(crate) async fn update_account(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<AccountInput>,
) -> AppResult<Json<Account>> {
    user.require(Permission::AccountingAdmin)?;
    check_input(&input)?;
    let mut tx = state.db.begin().await?;
    if input.parent_id.is_some() {
        lock_tree(&mut tx, user.company_id).await?;
    }
    sqlx::query("SELECT 1 FROM accounting.accounts WHERE company_id = $1 AND id = $2 FOR UPDATE")
        .bind(user.company_id)
        .bind(id)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or(AppError::NotFound("account"))?;
    let old = load(&mut tx, user.company_id, id).await?;
    tradocraft_core::concurrency::check_version(input.version, old.version, "the account")?;
    if old.used && (old.code != input.code.trim() || old.kind != input.kind) {
        return Err(AppError::Conflict(
            "the account has posted lines: its code and kind cannot change".into(),
        ));
    }
    if old.kind != input.kind {
        let planned: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM accounting.budget_lines WHERE company_id = $1 AND account_id = $2)",
        )
        .bind(user.company_id)
        .bind(id)
        .fetch_one(&mut *tx)
        .await?;
        if planned {
            return Err(AppError::Conflict(
                "the account is in a budget: its kind cannot change".into(),
            ));
        }
    }
    check_parent(&mut tx, user.company_id, id, input.parent_id).await?;
    sqlx::query(
        "UPDATE accounting.accounts
            SET code = $3, name = $4, name_translations = $5, kind = $6, subkind = $7,
                reconcilable = $8, active = $9, parent_id = $10, updated_at = now()
          WHERE company_id = $1 AND id = $2",
    )
    .bind(user.company_id)
    .bind(id)
    .bind(input.code.trim())
    .bind(input.name.trim())
    .bind(serde_json::to_value(&input.name_translations).unwrap_or_default())
    .bind(&input.kind)
    .bind(&input.subkind)
    .bind(input.reconcilable)
    .bind(input.active)
    .bind(input.parent_id)
    .execute(&mut *tx)
    .await
    .map_err(|e| match AppError::from(e) {
        AppError::Conflict(_) => AppError::Conflict(format!(
            "an account with code {} already exists",
            input.code.trim()
        )),
        other => other,
    })?;
    let account = load(&mut tx, user.company_id, id).await?;
    audit::record(
        &mut tx,
        &user,
        "account",
        id,
        "updated",
        serde_json::json!({ "old": old, "new": account }),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(account))
}
