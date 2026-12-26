//! Analytic dimensions (ADR 0123): cost centre, project and division to start with, plus those a
//! company adds. Each dimension has analytic accounts (its values); a journal line has at most
//! one per dimension. A dimension can be required on one account or on every account of a kind.

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::Json;
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgConnection};
use tradocraft_core::{audit, new_id, AppError, AppResult, AppState, CurrentUser, Permission};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::accounts::KINDS;

type ErrorBody = tradocraft_core::error::ErrorBody;

/// The dimensions every company starts with.
/// Who may see the values to choose from: also those who put them on purchase orders and invoices.
const CHOOSE: &[Permission] = &[
    Permission::AccountingRead,
    Permission::PurchasingRead,
    Permission::FinanceRead,
];

pub const STANDARD_DIMENSIONS: [(&str, &str); 3] = [
    ("cost_centre", "Cost centre"),
    ("project", "Project"),
    ("division", "Division"),
];

#[derive(Debug, Clone, Serialize, FromRow, ToSchema)]
pub struct AnalyticDimension {
    pub id: Uuid,
    /// Lower-case letters, digits and _, starting with a letter.
    pub code: String,
    pub name: String,
    pub active: bool,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct AnalyticDimensionInput {
    /// Ignored by `PUT`: the code is fixed.
    pub code: String,
    pub name: String,
    #[serde(default = "yes")]
    pub active: bool,
}

#[derive(Debug, Clone, Serialize, FromRow, ToSchema)]
pub struct AnalyticAccount {
    pub id: Uuid,
    pub dimension_id: Uuid,
    pub dimension_code: String,
    pub code: String,
    pub name: String,
    pub active: bool,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct AnalyticAccountInput {
    /// Ignored by `PUT`: an analytic account stays in its dimension.
    pub dimension_id: Uuid,
    pub code: String,
    pub name: String,
    #[serde(default = "yes")]
    pub active: bool,
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct AnalyticAccountParams {
    pub dimension_id: Option<Uuid>,
    pub active: Option<bool>,
}

#[derive(Debug, Clone, Serialize, FromRow, ToSchema)]
pub struct AnalyticRequirement {
    pub id: Uuid,
    pub dimension_id: Uuid,
    pub dimension_code: String,
    /// Every account of this kind needs the dimension...
    pub account_kind: Option<String>,
    /// ...or only this account.
    pub account_id: Option<Uuid>,
    pub account_code: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct AnalyticRequirementInput {
    pub dimension_id: Uuid,
    /// Give the kind or the account, not both.
    pub account_kind: Option<String>,
    pub account_id: Option<Uuid>,
}

fn yes() -> bool {
    true
}

fn check_name(name: &str) -> AppResult<()> {
    if name.trim().is_empty() || name.chars().count() > 200 {
        return Err(AppError::Validation(
            "the name has 1 to 200 characters".into(),
        ));
    }
    Ok(())
}

fn conflict(what: &str, code: &str) -> impl FnOnce(sqlx::Error) -> AppError + use<> {
    let message = format!("{what} {code} already exists");
    move |e| match AppError::from(e) {
        AppError::Conflict(_) => AppError::Conflict(message),
        other => other,
    }
}

pub(crate) async fn insert_dimension(
    conn: &mut PgConnection,
    company_id: Uuid,
    code: &str,
    name: &str,
) -> AppResult<Uuid> {
    let valid = code.len() <= 32
        && code.chars().next().is_some_and(|c| c.is_ascii_lowercase())
        && code
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
    if !valid {
        return Err(AppError::Validation(
            "the code is lower-case letters, digits and _, starting with a letter".into(),
        ));
    }
    check_name(name)?;
    let id = new_id();
    sqlx::query(
        "INSERT INTO accounting.analytic_dimensions (id, company_id, code, name) VALUES ($1, $2, $3, $4)",
    )
    .bind(id)
    .bind(company_id)
    .bind(code)
    .bind(name.trim())
    .execute(conn)
    .await
    .map_err(conflict("the dimension", code))?;
    Ok(id)
}

#[utoipa::path(get, path = "/accounting/analytic-dimensions", tag = "accounting",
    responses((status = 200, body = Vec<AnalyticDimension>), (status = 403, body = ErrorBody)))]
pub(crate) async fn list_dimensions(
    State(state): State<AppState>,
    user: CurrentUser,
) -> AppResult<Json<Vec<AnalyticDimension>>> {
    user.require_any(CHOOSE)?;
    Ok(Json(
        sqlx::query_as(
            "SELECT id, code, name, active FROM accounting.analytic_dimensions
              WHERE company_id = $1 ORDER BY code",
        )
        .bind(user.company_id)
        .fetch_all(&state.db)
        .await?,
    ))
}

async fn load_dimension(
    conn: &mut PgConnection,
    company_id: Uuid,
    id: Uuid,
) -> AppResult<AnalyticDimension> {
    sqlx::query_as(
        "SELECT id, code, name, active FROM accounting.analytic_dimensions WHERE company_id = $1 AND id = $2",
    )
    .bind(company_id)
    .bind(id)
    .fetch_optional(conn)
    .await?
    .ok_or(AppError::NotFound("analytic dimension"))
}

/// Adds a dimension (audited).
#[utoipa::path(post, path = "/accounting/analytic-dimensions", tag = "accounting",
    request_body = AnalyticDimensionInput,
    responses((status = 201, body = AnalyticDimension), (status = 403, body = ErrorBody),
              (status = 409, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub(crate) async fn create_dimension(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(input): Json<AnalyticDimensionInput>,
) -> AppResult<(StatusCode, Json<AnalyticDimension>)> {
    user.require(Permission::AccountingAdmin)?;
    let mut tx = state.db.begin().await?;
    let id = insert_dimension(&mut tx, user.company_id, input.code.trim(), &input.name).await?;
    if !input.active {
        sqlx::query("UPDATE accounting.analytic_dimensions SET active = false WHERE company_id = $1 AND id = $2")
            .bind(user.company_id)
            .bind(id)
            .execute(&mut *tx)
            .await?;
    }
    let dimension = load_dimension(&mut tx, user.company_id, id).await?;
    audit::record(
        &mut tx,
        &user,
        "analytic_dimension",
        id,
        "created",
        serde_json::to_value(&dimension).unwrap_or_default(),
    )
    .await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(dimension)))
}

/// Renames or (de)activates a dimension (audited). An inactive dimension is no longer required.
#[utoipa::path(put, path = "/accounting/analytic-dimensions/{id}", tag = "accounting", params(("id" = Uuid, Path)),
    request_body = AnalyticDimensionInput,
    responses((status = 200, body = AnalyticDimension), (status = 403, body = ErrorBody),
              (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub(crate) async fn update_dimension(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<AnalyticDimensionInput>,
) -> AppResult<Json<AnalyticDimension>> {
    user.require(Permission::AccountingAdmin)?;
    check_name(&input.name)?;
    let mut tx = state.db.begin().await?;
    let old = load_dimension(&mut tx, user.company_id, id).await?;
    sqlx::query(
        "UPDATE accounting.analytic_dimensions SET name = $3, active = $4 WHERE company_id = $1 AND id = $2",
    )
    .bind(user.company_id)
    .bind(id)
    .bind(input.name.trim())
    .bind(input.active)
    .execute(&mut *tx)
    .await?;
    let dimension = load_dimension(&mut tx, user.company_id, id).await?;
    audit::record(
        &mut tx,
        &user,
        "analytic_dimension",
        id,
        "updated",
        serde_json::json!({ "old": old, "new": dimension }),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(dimension))
}

const SELECT_ANALYTIC: &str = "SELECT aa.id, aa.dimension_id, d.code AS dimension_code, aa.code, aa.name, aa.active
   FROM accounting.analytic_accounts aa
   JOIN accounting.analytic_dimensions d ON d.company_id = aa.company_id AND d.id = aa.dimension_id";

async fn load_analytic(
    conn: &mut PgConnection,
    company_id: Uuid,
    id: Uuid,
) -> AppResult<AnalyticAccount> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{SELECT_ANALYTIC} WHERE aa.company_id = $1 AND aa.id = $2"
    )))
    .bind(company_id)
    .bind(id)
    .fetch_optional(conn)
    .await?
    .ok_or(AppError::NotFound("analytic account"))
}

fn check_code(code: &str) -> AppResult<()> {
    if code.trim().is_empty() || code.chars().count() > 32 {
        return Err(AppError::Validation(
            "the code has 1 to 32 characters".into(),
        ));
    }
    Ok(())
}

#[utoipa::path(get, path = "/accounting/analytic-accounts", tag = "accounting", params(AnalyticAccountParams),
    responses((status = 200, body = Vec<AnalyticAccount>), (status = 403, body = ErrorBody)))]
pub(crate) async fn list_analytic_accounts(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(p): Query<AnalyticAccountParams>,
) -> AppResult<Json<Vec<AnalyticAccount>>> {
    user.require_any(CHOOSE)?;
    Ok(Json(
        sqlx::query_as(sqlx::AssertSqlSafe(format!(
            "{SELECT_ANALYTIC} WHERE aa.company_id = $1
                AND ($2::uuid IS NULL OR aa.dimension_id = $2)
                AND ($3::bool IS NULL OR aa.active = $3)
              ORDER BY d.code, aa.code LIMIT 5000"
        )))
        .bind(user.company_id)
        .bind(p.dimension_id)
        .bind(p.active)
        .fetch_all(&state.db)
        .await?,
    ))
}

/// Adds a value to a dimension (audited).
#[utoipa::path(post, path = "/accounting/analytic-accounts", tag = "accounting",
    request_body = AnalyticAccountInput,
    responses((status = 201, body = AnalyticAccount), (status = 403, body = ErrorBody),
              (status = 409, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub(crate) async fn create_analytic_account(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(input): Json<AnalyticAccountInput>,
) -> AppResult<(StatusCode, Json<AnalyticAccount>)> {
    user.require(Permission::AccountingAdmin)?;
    check_code(&input.code)?;
    check_name(&input.name)?;
    let mut tx = state.db.begin().await?;
    load_dimension(&mut tx, user.company_id, input.dimension_id).await?;
    let id = new_id();
    let code = input.code.trim();
    sqlx::query(
        "INSERT INTO accounting.analytic_accounts (id, company_id, dimension_id, code, name, active)
         VALUES ($1, $2, $3, $4, $5, $6)",
    )
    .bind(id)
    .bind(user.company_id)
    .bind(input.dimension_id)
    .bind(code)
    .bind(input.name.trim())
    .bind(input.active)
    .execute(&mut *tx)
    .await
    .map_err(conflict("the analytic account", code))?;
    let account = load_analytic(&mut tx, user.company_id, id).await?;
    audit::record(
        &mut tx,
        &user,
        "analytic_account",
        id,
        "created",
        serde_json::to_value(&account).unwrap_or_default(),
    )
    .await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(account)))
}

/// Changes an analytic account's code, name or active flag (audited).
#[utoipa::path(put, path = "/accounting/analytic-accounts/{id}", tag = "accounting", params(("id" = Uuid, Path)),
    request_body = AnalyticAccountInput,
    responses((status = 200, body = AnalyticAccount), (status = 403, body = ErrorBody),
              (status = 404, body = ErrorBody), (status = 409, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub(crate) async fn update_analytic_account(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<AnalyticAccountInput>,
) -> AppResult<Json<AnalyticAccount>> {
    user.require(Permission::AccountingAdmin)?;
    check_code(&input.code)?;
    check_name(&input.name)?;
    let mut tx = state.db.begin().await?;
    let old = load_analytic(&mut tx, user.company_id, id).await?;
    let code = input.code.trim();
    sqlx::query(
        "UPDATE accounting.analytic_accounts SET code = $3, name = $4, active = $5
          WHERE company_id = $1 AND id = $2",
    )
    .bind(user.company_id)
    .bind(id)
    .bind(code)
    .bind(input.name.trim())
    .bind(input.active)
    .execute(&mut *tx)
    .await
    .map_err(conflict("the analytic account", code))?;
    let account = load_analytic(&mut tx, user.company_id, id).await?;
    audit::record(
        &mut tx,
        &user,
        "analytic_account",
        id,
        "updated",
        serde_json::json!({ "old": old, "new": account }),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(account))
}

const SELECT_REQUIREMENT: &str =
    "SELECT r.id, r.dimension_id, d.code AS dimension_code, r.account_kind,
        r.account_id, a.code AS account_code
   FROM accounting.analytic_requirements r
   JOIN accounting.analytic_dimensions d ON d.company_id = r.company_id AND d.id = r.dimension_id
   LEFT JOIN accounting.accounts a ON a.company_id = r.company_id AND a.id = r.account_id";

#[utoipa::path(get, path = "/accounting/analytic-requirements", tag = "accounting",
    responses((status = 200, body = Vec<AnalyticRequirement>), (status = 403, body = ErrorBody)))]
pub(crate) async fn list_requirements(
    State(state): State<AppState>,
    user: CurrentUser,
) -> AppResult<Json<Vec<AnalyticRequirement>>> {
    user.require(Permission::AccountingRead)?;
    Ok(Json(
        sqlx::query_as(sqlx::AssertSqlSafe(format!(
            "{SELECT_REQUIREMENT} WHERE r.company_id = $1 ORDER BY d.code, r.account_kind, a.code"
        )))
        .bind(user.company_id)
        .fetch_all(&state.db)
        .await?,
    ))
}

/// Requires a dimension on an account, or on every account of a kind (audited). Entries posted
/// before keep what they had.
#[utoipa::path(post, path = "/accounting/analytic-requirements", tag = "accounting",
    request_body = AnalyticRequirementInput,
    responses((status = 201, body = AnalyticRequirement), (status = 403, body = ErrorBody),
              (status = 409, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub(crate) async fn create_requirement(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(input): Json<AnalyticRequirementInput>,
) -> AppResult<(StatusCode, Json<AnalyticRequirement>)> {
    user.require(Permission::AccountingAdmin)?;
    let kind = input
        .account_kind
        .as_deref()
        .map(str::trim)
        .filter(|k| !k.is_empty());
    match (kind, input.account_id) {
        (Some(k), None) if KINDS.contains(&k) => {}
        (Some(_), None) => {
            return Err(AppError::Validation(
                "the kind is asset, liability, equity, income or expense".into(),
            ))
        }
        (None, Some(_)) => {}
        _ => {
            return Err(AppError::Validation(
                "give an account kind or an account".into(),
            ))
        }
    }
    let mut tx = state.db.begin().await?;
    load_dimension(&mut tx, user.company_id, input.dimension_id).await?;
    if let Some(account) = input.account_id {
        crate::accounts::load(&mut tx, user.company_id, account).await?;
    }
    let id = new_id();
    sqlx::query(
        "INSERT INTO accounting.analytic_requirements (id, company_id, dimension_id, account_kind, account_id)
         VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(id)
    .bind(user.company_id)
    .bind(input.dimension_id)
    .bind(kind)
    .bind(input.account_id)
    .execute(&mut *tx)
    .await
    .map_err(|e| match AppError::from(e) {
        AppError::Conflict(_) => AppError::Conflict("the dimension is already required there".into()),
        other => other,
    })?;
    let saved: AnalyticRequirement = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{SELECT_REQUIREMENT} WHERE r.company_id = $1 AND r.id = $2"
    )))
    .bind(user.company_id)
    .bind(id)
    .fetch_one(&mut *tx)
    .await?;
    audit::record(
        &mut tx,
        &user,
        "analytic_requirement",
        id,
        "created",
        serde_json::to_value(&saved).unwrap_or_default(),
    )
    .await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(saved)))
}

/// Drops a requirement (audited).
#[utoipa::path(delete, path = "/accounting/analytic-requirements/{id}", tag = "accounting", params(("id" = Uuid, Path)),
    responses((status = 204), (status = 403, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub(crate) async fn delete_requirement(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> AppResult<StatusCode> {
    user.require(Permission::AccountingAdmin)?;
    let mut tx = state.db.begin().await?;
    let gone: Option<Uuid> = sqlx::query_scalar(
        "DELETE FROM accounting.analytic_requirements WHERE company_id = $1 AND id = $2 RETURNING dimension_id",
    )
    .bind(user.company_id)
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?;
    let Some(dimension) = gone else {
        return Err(AppError::NotFound("analytic requirement"));
    };
    audit::record(
        &mut tx,
        &user,
        "analytic_requirement",
        id,
        "deleted",
        serde_json::json!({ "dimension_id": dimension }),
    )
    .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}
