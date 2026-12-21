//! Journals (ADR 0123): each groups entries of one kind and numbers its posted entries per year
//! without gaps. The code is fixed once the journal exists, because posted numbers carry it.

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgConnection};
use tradocraft_core::{audit, new_id, AppError, AppResult, AppState, CurrentUser, Permission};
use utoipa::ToSchema;
use uuid::Uuid;

type ErrorBody = tradocraft_core::error::ErrorBody;

pub const KINDS: [&str; 8] = [
    "sales", "purchase", "bank", "cash", "stock", "general", "opening", "closing",
];

#[derive(Debug, Clone, Serialize, FromRow, ToSchema)]
pub struct Journal {
    pub id: Uuid,
    /// Upper-case letters, digits, - and _; at most 10. Fixed once created.
    pub code: String,
    pub name: String,
    /// sales | purchase | bank | cash | stock | general | opening | closing
    pub kind: String,
    /// The account a bank or cash journal books against.
    pub default_account_id: Option<Uuid>,
    pub active: bool,
    pub version: i64,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct JournalInput {
    /// Ignored by `PUT`: the code is fixed.
    pub code: String,
    pub name: String,
    pub kind: String,
    pub default_account_id: Option<Uuid>,
    #[serde(default = "yes")]
    pub active: bool,
    /// The version that was read, for `PUT`.
    pub version: Option<i64>,
}

fn yes() -> bool {
    true
}

const SELECT_JOURNAL: &str =
    "SELECT id, code, name, kind, default_account_id, active, version FROM accounting.journals";

async fn load(conn: &mut PgConnection, company_id: Uuid, id: Uuid) -> AppResult<Journal> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{SELECT_JOURNAL} WHERE company_id = $1 AND id = $2"
    )))
    .bind(company_id)
    .bind(id)
    .fetch_optional(conn)
    .await?
    .ok_or(AppError::NotFound("journal"))
}

fn check_input(i: &JournalInput) -> AppResult<()> {
    let code = i.code.trim();
    if code.is_empty()
        || code.len() > 10
        || !code
            .chars()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '-' || c == '_')
    {
        return Err(AppError::Validation(
            "the code is 1 to 10 upper-case letters, digits, - or _".into(),
        ));
    }
    if i.name.trim().is_empty() || i.name.chars().count() > 200 {
        return Err(AppError::Validation(
            "the name has 1 to 200 characters".into(),
        ));
    }
    if !KINDS.contains(&i.kind.as_str()) {
        return Err(AppError::Validation(format!(
            "the kind is one of {}",
            KINDS.join(", ")
        )));
    }
    Ok(())
}

pub(crate) async fn insert(
    conn: &mut PgConnection,
    company_id: Uuid,
    i: &JournalInput,
) -> AppResult<Uuid> {
    check_input(i)?;
    let id = new_id();
    sqlx::query(
        "INSERT INTO accounting.journals (id, company_id, code, name, kind, default_account_id, active)
         VALUES ($1, $2, $3, $4, $5, $6, $7)",
    )
    .bind(id)
    .bind(company_id)
    .bind(i.code.trim())
    .bind(i.name.trim())
    .bind(&i.kind)
    .bind(i.default_account_id)
    .bind(i.active)
    .execute(conn)
    .await
    .map_err(|e| match AppError::from(e) {
        AppError::Conflict(_) => {
            AppError::Conflict(format!("a journal with code {} already exists", i.code.trim()))
        }
        AppError::Validation(_) => AppError::Validation("unknown default account".into()),
        other => other,
    })?;
    Ok(id)
}

#[utoipa::path(get, path = "/accounting/journals", tag = "accounting",
    responses((status = 200, body = Vec<Journal>), (status = 403, body = ErrorBody)))]
pub(crate) async fn list_journals(
    State(state): State<AppState>,
    user: CurrentUser,
) -> AppResult<Json<Vec<Journal>>> {
    user.require(Permission::AccountingRead)?;
    let items = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{SELECT_JOURNAL} WHERE company_id = $1 ORDER BY code"
    )))
    .bind(user.company_id)
    .fetch_all(&state.db)
    .await?;
    Ok(Json(items))
}

/// Adds a journal (audited).
#[utoipa::path(post, path = "/accounting/journals", tag = "accounting", request_body = JournalInput,
    responses((status = 201, body = Journal), (status = 403, body = ErrorBody),
              (status = 409, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub(crate) async fn create_journal(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(input): Json<JournalInput>,
) -> AppResult<(StatusCode, Json<Journal>)> {
    user.require(Permission::AccountingAdmin)?;
    let mut tx = state.db.begin().await?;
    let id = insert(&mut tx, user.company_id, &input).await?;
    let journal = load(&mut tx, user.company_id, id).await?;
    audit::record(
        &mut tx,
        &user,
        "journal",
        id,
        "created",
        serde_json::to_value(&journal).unwrap_or_default(),
    )
    .await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(journal)))
}

/// Changes a journal's name, kind, default account or active flag (audited). The kind of a
/// journal with entries is fixed.
#[utoipa::path(put, path = "/accounting/journals/{id}", tag = "accounting", params(("id" = Uuid, Path)),
    request_body = JournalInput,
    responses((status = 200, body = Journal), (status = 403, body = ErrorBody), (status = 404, body = ErrorBody),
              (status = 409, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub(crate) async fn update_journal(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(mut input): Json<JournalInput>,
) -> AppResult<Json<Journal>> {
    user.require(Permission::AccountingAdmin)?;
    let mut tx = state.db.begin().await?;
    sqlx::query("SELECT 1 FROM accounting.journals WHERE company_id = $1 AND id = $2 FOR UPDATE")
        .bind(user.company_id)
        .bind(id)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or(AppError::NotFound("journal"))?;
    let old = load(&mut tx, user.company_id, id).await?;
    tradocraft_core::concurrency::check_version(input.version, old.version, "the journal")?;
    input.code = old.code.clone();
    check_input(&input)?;
    if old.kind != input.kind {
        let used: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM accounting.journal_entries WHERE company_id = $1 AND journal_id = $2)",
        )
        .bind(user.company_id)
        .bind(id)
        .fetch_one(&mut *tx)
        .await?;
        if used {
            return Err(AppError::Conflict(
                "the journal has entries: its kind cannot change".into(),
            ));
        }
    }
    sqlx::query(
        "UPDATE accounting.journals SET name = $3, kind = $4, default_account_id = $5, active = $6
          WHERE company_id = $1 AND id = $2",
    )
    .bind(user.company_id)
    .bind(id)
    .bind(input.name.trim())
    .bind(&input.kind)
    .bind(input.default_account_id)
    .bind(input.active)
    .execute(&mut *tx)
    .await
    .map_err(|e| match AppError::from(e) {
        AppError::Validation(_) => AppError::Validation("unknown default account".into()),
        other => other,
    })?;
    let journal = load(&mut tx, user.company_id, id).await?;
    audit::record(
        &mut tx,
        &user,
        "journal",
        id,
        "updated",
        serde_json::json!({ "old": old, "new": journal }),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(journal))
}
