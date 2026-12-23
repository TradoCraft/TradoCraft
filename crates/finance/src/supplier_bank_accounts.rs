//! The bank accounts suppliers are paid on (ADR 0135, decision 14). A supplier has one. A new
//! account, or a change of its IBAN, BIC or holder, waits for a second person's confirmation
//! before a payment run can pay it, because a false "our account has changed" mail is the usual
//! fraud. A company with one user can switch the second person off (finance settings, audited).

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::Json;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgConnection};
use tradocraft_core::{audit, AppError, AppResult, AppState, CurrentUser, Permission};
use utoipa::{IntoParams, ToSchema};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use uuid::Uuid;

use tradocraft_einvoice::compact;

type ErrorBody = tradocraft_core::error::ErrorBody;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(list_supplier_bank_accounts))
        .routes(routes!(
            get_supplier_bank_account,
            set_supplier_bank_account,
            delete_supplier_bank_account
        ))
        .routes(routes!(confirm_supplier_bank_account))
}

#[derive(Debug, Clone, Serialize, FromRow, ToSchema)]
pub struct SupplierBankAccount {
    pub id: Uuid,
    pub supplier_id: Uuid,
    pub supplier_name: String,
    /// Without spaces, upper case.
    pub iban: String,
    pub bic: String,
    /// The holder as the bank knows the account; the supplier's name when empty.
    pub holder: String,
    pub changed_by: Uuid,
    pub changed_at: DateTime<Utc>,
    /// Who confirmed the account as it is now; none while it waits for confirmation and cannot
    /// be paid.
    pub confirmed_by: Option<Uuid>,
    pub confirmed_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct SupplierBankAccountInput {
    pub iban: String,
    #[serde(default)]
    pub bic: String,
    #[serde(default)]
    pub holder: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ConfirmBankAccountInput {
    /// The account as the confirming person saw it, so a change made meanwhile is not confirmed
    /// unseen.
    pub iban: String,
    #[serde(default)]
    pub bic: String,
    #[serde(default)]
    pub holder: String,
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct SupplierBankAccountParams {
    /// Only the accounts that wait for confirmation.
    pub unconfirmed: Option<bool>,
}

const SELECT: &str = "SELECT b.id, b.supplier_id, s.name AS supplier_name, b.iban, b.bic, b.holder,
        b.changed_by, b.changed_at, b.confirmed_by, b.confirmed_at
   FROM finance.supplier_bank_accounts b
   JOIN purchasing.suppliers s ON s.company_id = b.company_id AND s.id = b.supplier_id";

pub(crate) async fn of_supplier(
    conn: &mut PgConnection,
    company_id: Uuid,
    supplier_id: Uuid,
) -> AppResult<Option<SupplierBankAccount>> {
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{SELECT} WHERE b.company_id = $1 AND b.supplier_id = $2"
    )))
    .bind(company_id)
    .bind(supplier_id)
    .fetch_optional(conn)
    .await?)
}

/// Whether one person may prepare and approve payments alone (finance settings).
pub(crate) async fn one_person(conn: &mut PgConnection, company_id: Uuid) -> AppResult<bool> {
    Ok(
        sqlx::query_scalar(
            "SELECT payments_one_person FROM finance.settings WHERE company_id = $1",
        )
        .bind(company_id)
        .fetch_optional(conn)
        .await?
        .unwrap_or(false),
    )
}

async fn supplier_exists(conn: &mut PgConnection, company_id: Uuid, id: Uuid) -> AppResult<()> {
    let found: Option<i32> = sqlx::query_scalar(
        "SELECT 1 FROM purchasing.suppliers WHERE company_id = $1 AND id = $2 FOR SHARE",
    )
    .bind(company_id)
    .bind(id)
    .fetch_optional(conn)
    .await?;
    found.map(|_| ()).ok_or(AppError::NotFound("supplier"))
}

/// Sets a supplier's bank account. A change of IBAN, BIC or holder waits for confirmation again;
/// saving the same account keeps its confirmation.
pub async fn set(
    conn: &mut PgConnection,
    user: &CurrentUser,
    supplier_id: Uuid,
    input: SupplierBankAccountInput,
) -> AppResult<SupplierBankAccount> {
    supplier_exists(&mut *conn, user.company_id, supplier_id).await?;
    let iban = compact(&input.iban);
    if !tradocraft_einvoice::is_iban(&iban) {
        return Err(AppError::Validation(format!(
            "{} is not a valid IBAN",
            input.iban.trim()
        )));
    }
    if !tradocraft_bankfiles::pain::in_sepa(&iban) {
        return Err(AppError::Validation(format!(
            "{iban} is not in the euro payment area (SEPA): payment runs cannot pay it"
        )));
    }
    let bic = compact(&input.bic);
    if !(bic.is_empty() || tradocraft_bankfiles::pain::valid_bic(&bic)) {
        return Err(AppError::Validation(
            "a BIC has 8 or 11 letters and digits: a bank code, a country, a place and maybe a branch"
                .into(),
        ));
    }
    let holder = input.holder.trim().to_string();
    if holder.chars().count() > 70 {
        return Err(AppError::Validation(
            "the account holder has at most 70 characters".into(),
        ));
    }
    let before: Option<(String, String, String)> = sqlx::query_as(
        "SELECT iban, bic, holder FROM finance.supplier_bank_accounts
          WHERE company_id = $1 AND supplier_id = $2 FOR UPDATE",
    )
    .bind(user.company_id)
    .bind(supplier_id)
    .fetch_optional(&mut *conn)
    .await?;
    let unchanged = before.as_ref() == Some(&(iban.clone(), bic.clone(), holder.clone()));
    if !unchanged {
        sqlx::query(
            "INSERT INTO finance.supplier_bank_accounts
                (id, company_id, supplier_id, iban, bic, holder, changed_by)
             VALUES ($1, $2, $3, $4, $5, $6, $7)
             ON CONFLICT (company_id, supplier_id) DO UPDATE
             SET iban = EXCLUDED.iban, bic = EXCLUDED.bic, holder = EXCLUDED.holder,
                 changed_by = EXCLUDED.changed_by, changed_at = now(),
                 confirmed_by = NULL, confirmed_at = NULL",
        )
        .bind(Uuid::now_v7())
        .bind(user.company_id)
        .bind(supplier_id)
        .bind(&iban)
        .bind(&bic)
        .bind(&holder)
        .bind(user.user_id)
        .execute(&mut *conn)
        .await?;
        audit::record(
            &mut *conn,
            user,
            "supplier",
            supplier_id,
            "bank_account_changed",
            serde_json::json!({
                "before": before.as_ref().map(|(i, b, h)| serde_json::json!(
                    { "iban": i, "bic": b, "holder": h })),
                "iban": iban, "bic": bic, "holder": holder,
            }),
        )
        .await?;
    }
    of_supplier(&mut *conn, user.company_id, supplier_id)
        .await?
        .ok_or(AppError::NotFound("bank account"))
}

/// Confirms a supplier's bank account as a second person.
pub async fn confirm(
    conn: &mut PgConnection,
    user: &CurrentUser,
    supplier_id: Uuid,
    input: ConfirmBankAccountInput,
) -> AppResult<SupplierBankAccount> {
    let row: Option<(String, String, String, Uuid, Option<Uuid>)> = sqlx::query_as(
        "SELECT iban, bic, holder, changed_by, confirmed_by FROM finance.supplier_bank_accounts
          WHERE company_id = $1 AND supplier_id = $2 FOR UPDATE",
    )
    .bind(user.company_id)
    .bind(supplier_id)
    .fetch_optional(&mut *conn)
    .await?;
    let Some((iban, bic, holder, changed_by, confirmed_by)) = row else {
        return Err(AppError::NotFound("bank account"));
    };
    if compact(&input.iban) != iban || compact(&input.bic) != bic || input.holder.trim() != holder {
        return Err(AppError::Conflict(format!(
            "the account changed meanwhile: it is now {iban}, look at it again"
        )));
    }
    if confirmed_by.is_none() {
        if changed_by == user.user_id && !one_person(&mut *conn, user.company_id).await? {
            return Err(AppError::Forbidden(
                "another person confirms the bank account you entered".into(),
            ));
        }
        sqlx::query(
            "UPDATE finance.supplier_bank_accounts
                SET confirmed_by = $3, confirmed_at = now()
              WHERE company_id = $1 AND supplier_id = $2",
        )
        .bind(user.company_id)
        .bind(supplier_id)
        .bind(user.user_id)
        .execute(&mut *conn)
        .await?;
        audit::record(
            &mut *conn,
            user,
            "supplier",
            supplier_id,
            "bank_account_confirmed",
            serde_json::json!({ "iban": iban }),
        )
        .await?;
    }
    of_supplier(&mut *conn, user.company_id, supplier_id)
        .await?
        .ok_or(AppError::NotFound("bank account"))
}

/// The suppliers' bank accounts, by supplier name.
#[utoipa::path(get, path = "/finance/supplier-bank-accounts", tag = "finance",
    params(SupplierBankAccountParams),
    responses((status = 200, body = Vec<SupplierBankAccount>), (status = 403, body = ErrorBody)))]
async fn list_supplier_bank_accounts(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(params): Query<SupplierBankAccountParams>,
) -> AppResult<Json<Vec<SupplierBankAccount>>> {
    user.require(Permission::FinanceRead)?;
    let mut conn = state.db.acquire().await?;
    let unconfirmed = params.unconfirmed.unwrap_or(false);
    let rows = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{SELECT} WHERE b.company_id = $1 AND (NOT $2 OR b.confirmed_by IS NULL)
          ORDER BY s.name, b.id"
    )))
    .bind(user.company_id)
    .bind(unconfirmed)
    .fetch_all(&mut *conn)
    .await?;
    Ok(Json(rows))
}

/// A supplier's bank account.
#[utoipa::path(get, path = "/finance/suppliers/{id}/bank-account", tag = "finance",
    params(("id" = Uuid, Path, description = "Supplier id")),
    responses((status = 200, body = SupplierBankAccount), (status = 403, body = ErrorBody),
              (status = 404, body = ErrorBody)))]
async fn get_supplier_bank_account(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<SupplierBankAccount>> {
    user.require(Permission::FinanceRead)?;
    let mut conn = state.db.acquire().await?;
    of_supplier(&mut conn, user.company_id, id)
        .await?
        .map(Json)
        .ok_or(AppError::NotFound("bank account"))
}

/// Sets a supplier's bank account (audited).
///
/// A changed account waits for a second person's confirmation before it can be paid.
#[utoipa::path(put, path = "/finance/suppliers/{id}/bank-account", tag = "finance",
    params(("id" = Uuid, Path, description = "Supplier id")),
    request_body = SupplierBankAccountInput,
    responses((status = 200, body = SupplierBankAccount), (status = 403, body = ErrorBody),
              (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
async fn set_supplier_bank_account(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<SupplierBankAccountInput>,
) -> AppResult<Json<SupplierBankAccount>> {
    user.require(Permission::PaymentsWrite)?;
    let mut tx = state.db.begin().await?;
    let account = set(&mut tx, &user, id, input).await?;
    tx.commit().await?;
    Ok(Json(account))
}

/// Removes a supplier's bank account (audited).
///
/// Transfers already prepared keep the account they were prepared with, but cannot be approved
/// without a confirmed account.
#[utoipa::path(delete, path = "/finance/suppliers/{id}/bank-account", tag = "finance",
    params(("id" = Uuid, Path, description = "Supplier id")),
    responses((status = 204), (status = 403, body = ErrorBody), (status = 404, body = ErrorBody)))]
async fn delete_supplier_bank_account(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> AppResult<StatusCode> {
    user.require(Permission::PaymentsWrite)?;
    let mut tx = state.db.begin().await?;
    let iban: Option<String> = sqlx::query_scalar(
        "DELETE FROM finance.supplier_bank_accounts
          WHERE company_id = $1 AND supplier_id = $2 RETURNING iban",
    )
    .bind(user.company_id)
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?;
    let iban = iban.ok_or(AppError::NotFound("bank account"))?;
    audit::record(
        &mut tx,
        &user,
        "supplier",
        id,
        "bank_account_removed",
        serde_json::json!({ "iban": iban }),
    )
    .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Confirms a supplier's bank account as a second person (audited).
///
/// The one who entered it cannot, unless the company lets one person pay alone.
#[utoipa::path(post, path = "/finance/suppliers/{id}/bank-account/confirm", tag = "finance",
    params(("id" = Uuid, Path, description = "Supplier id")),
    request_body = ConfirmBankAccountInput,
    responses((status = 200, body = SupplierBankAccount), (status = 403, body = ErrorBody),
              (status = 404, body = ErrorBody),
              (status = 409, body = ErrorBody, description = "The account changed meanwhile")))]
async fn confirm_supplier_bank_account(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<ConfirmBankAccountInput>,
) -> AppResult<Json<SupplierBankAccount>> {
    user.require(Permission::PaymentsApprove)?;
    let mut tx = state.db.begin().await?;
    let account = confirm(&mut tx, &user, id, input).await?;
    tx.commit().await?;
    Ok(Json(account))
}
