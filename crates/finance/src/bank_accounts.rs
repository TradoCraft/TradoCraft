//! The company's bank accounts (ADR 0135, decision 13): an IBAN, its BIC and currency, each with
//! the bank journal that books it. A bank statement is imported into the journal of the account
//! its IBAN names; an IBAN the company has not recorded is refused.

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgConnection};
use tradocraft_core::{audit, AppError, AppResult, AppState, CurrentUser, Permission};
use utoipa::ToSchema;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use uuid::Uuid;

use crate::payment_reference::mod97;

type ErrorBody = tradocraft_core::error::ErrorBody;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(list_bank_accounts, create_bank_account))
        .routes(routes!(update_bank_account, delete_bank_account))
}

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct BankAccount {
    pub id: Uuid,
    pub journal_id: Uuid,
    pub journal_code: String,
    pub journal_name: String,
    /// Without spaces, upper case.
    pub iban: String,
    pub bic: String,
    pub currency: String,
    /// Statements imported for the account; while there are any, its IBAN, currency and journal
    /// do not change and it is not deleted.
    pub statement_count: i64,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct BankAccountInput {
    /// A bank journal with a default account, which no other bank account has.
    pub journal_id: Uuid,
    pub iban: String,
    #[serde(default)]
    pub bic: String,
    /// The account's currency; the company's when left out.
    pub currency: Option<String>,
}

const SELECT: &str = "SELECT b.id, b.journal_id, j.code AS journal_code, j.name AS journal_name,
        b.iban, b.bic, b.currency::text AS currency,
        (SELECT count(*) FROM accounting.bank_statements s
          WHERE s.company_id = b.company_id AND s.bank_account_id = b.id) AS statement_count
   FROM accounting.bank_accounts b
   JOIN accounting.journals j ON j.company_id = b.company_id AND j.id = b.journal_id";

/// Upper case, without spaces or other separators.
pub(crate) fn compact(account: &str) -> String {
    account
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|c| c.to_ascii_uppercase())
        .collect()
}

/// The IBAN of an account as a statement gives it: an IBAN, or the twelve digits of a Belgian
/// account number (older CODA files), which become the Belgian IBAN.
pub(crate) fn iban_of(account: &str) -> String {
    let account = compact(account);
    if account.len() == 12 && account.bytes().all(|b| b.is_ascii_digit()) {
        let check = 98 - mod97(&format!("{account}BE00"));
        return format!("BE{check:02}{account}");
    }
    account
}

async fn load(conn: &mut PgConnection, company_id: Uuid, id: Uuid) -> AppResult<BankAccount> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{SELECT} WHERE b.company_id = $1 AND b.id = $2"
    )))
    .bind(company_id)
    .bind(id)
    .fetch_optional(conn)
    .await?
    .ok_or(AppError::NotFound("bank account"))
}

/// The bank account and journal that take a statement of `account` in `currency`.
pub(crate) async fn for_statement(
    conn: &mut PgConnection,
    company_id: Uuid,
    account: &str,
    currency: &str,
) -> AppResult<(Uuid, Uuid, String)> {
    let iban = iban_of(account);
    let found: Option<(Uuid, Uuid, String)> = sqlx::query_as(
        "SELECT id, journal_id, currency::text FROM accounting.bank_accounts
          WHERE company_id = $1 AND iban = $2",
    )
    .bind(company_id)
    .bind(&iban)
    .fetch_optional(&mut *conn)
    .await?;
    let Some((id, journal_id, own)) = found else {
        return Err(AppError::Validation(format!(
            "no bank account has IBAN {iban}: add it under Accounting > Bank statements"
        )));
    };
    if own != currency {
        return Err(AppError::Validation(format!(
            "the statement of {iban} is in {currency}, but the bank account is in {own}"
        )));
    }
    let journal: (String, Option<Uuid>, bool) = sqlx::query_as(
        "SELECT kind, default_account_id, active FROM accounting.journals
          WHERE company_id = $1 AND id = $2 FOR SHARE",
    )
    .bind(company_id)
    .bind(journal_id)
    .fetch_one(&mut *conn)
    .await?;
    if journal.0 != "bank" || !journal.2 || journal.1.is_none() {
        return Err(AppError::Validation(format!(
            "the journal of {iban} is not an active bank journal with a default account"
        )));
    }
    Ok((id, journal_id, iban))
}

/// Checks an input and returns its IBAN, BIC and currency as stored.
async fn checked(
    conn: &mut PgConnection,
    company_id: Uuid,
    input: &BankAccountInput,
    id: Option<Uuid>,
) -> AppResult<(String, String, String)> {
    let iban = compact(&input.iban);
    if !tradocraft_einvoice::is_iban(&iban) {
        return Err(AppError::Validation(format!(
            "{} is not a valid IBAN",
            input.iban.trim()
        )));
    }
    let bic = compact(&input.bic);
    if !(bic.is_empty() || bic.len() == 8 || bic.len() == 11) {
        return Err(AppError::Validation("a BIC has 8 or 11 characters".into()));
    }
    let currency = match input.currency.as_deref().map(str::trim) {
        Some(c) if !c.is_empty() => c.to_ascii_uppercase(),
        _ => tradocraft_core::exchange_rates::company_currency(&mut *conn, company_id).await?,
    };
    if currency.len() != 3 || !currency.bytes().all(|b| b.is_ascii_uppercase()) {
        return Err(AppError::Validation(
            "a currency is a three-letter code".into(),
        ));
    }
    let journal: Option<(String, Option<Uuid>)> = sqlx::query_as(
        "SELECT kind, default_account_id FROM accounting.journals WHERE company_id = $1 AND id = $2",
    )
    .bind(company_id)
    .bind(input.journal_id)
    .fetch_optional(&mut *conn)
    .await?;
    match journal {
        None => return Err(AppError::NotFound("journal")),
        Some((kind, account)) if kind != "bank" || account.is_none() => {
            return Err(AppError::Validation(
                "a bank account goes with a bank journal that has a default account".into(),
            ))
        }
        Some(_) => {}
    }
    let taken: Option<String> = sqlx::query_scalar(
        "SELECT CASE WHEN iban = $3 THEN 'iban' ELSE 'journal' END FROM accounting.bank_accounts
          WHERE company_id = $1 AND (iban = $3 OR journal_id = $4)
            AND ($2::uuid IS NULL OR id <> $2) LIMIT 1",
    )
    .bind(company_id)
    .bind(id)
    .bind(&iban)
    .bind(input.journal_id)
    .fetch_optional(&mut *conn)
    .await?;
    match taken.as_deref() {
        Some("iban") => Err(AppError::Conflict(format!("{iban} is already recorded"))),
        Some(_) => Err(AppError::Conflict(
            "the journal already has a bank account".into(),
        )),
        None => Ok((iban, bic, currency)),
    }
}

/// The company's bank accounts.
#[utoipa::path(get, path = "/accounting/bank-accounts", tag = "accounting",
    responses((status = 200, body = Vec<BankAccount>), (status = 403, body = ErrorBody)))]
async fn list_bank_accounts(
    State(state): State<AppState>,
    user: CurrentUser,
) -> AppResult<Json<Vec<BankAccount>>> {
    user.require(Permission::AccountingRead)?;
    let mut conn = state.db.acquire().await?;
    Ok(Json(
        sqlx::query_as(sqlx::AssertSqlSafe(format!(
            "{SELECT} WHERE b.company_id = $1 ORDER BY j.code, b.iban"
        )))
        .bind(user.company_id)
        .fetch_all(&mut *conn)
        .await?,
    ))
}

/// Records a bank account of the company with its bank journal.
#[utoipa::path(post, path = "/accounting/bank-accounts", tag = "accounting",
    request_body = BankAccountInput,
    responses((status = 201, body = BankAccount), (status = 403, body = ErrorBody),
              (status = 404, body = ErrorBody), (status = 409, body = ErrorBody),
              (status = 422, body = ErrorBody)))]
async fn create_bank_account(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(input): Json<BankAccountInput>,
) -> AppResult<(StatusCode, Json<BankAccount>)> {
    user.require(Permission::AccountingAdmin)?;
    let mut tx = state.db.begin().await?;
    let (iban, bic, currency) = checked(&mut tx, user.company_id, &input, None).await?;
    let id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO accounting.bank_accounts (id, company_id, journal_id, iban, bic, currency)
         VALUES ($1, $2, $3, $4, $5, $6)",
    )
    .bind(id)
    .bind(user.company_id)
    .bind(input.journal_id)
    .bind(&iban)
    .bind(&bic)
    .bind(&currency)
    .execute(&mut *tx)
    .await?;
    audit::record(
        &mut tx,
        &user,
        "bank_account",
        id,
        "created",
        serde_json::json!({ "journal_id": input.journal_id, "iban": iban, "bic": bic,
                            "currency": currency }),
    )
    .await?;
    let made = load(&mut tx, user.company_id, id).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(made)))
}

/// Changes a bank account. Once it has statements, only its BIC changes.
#[utoipa::path(put, path = "/accounting/bank-accounts/{id}", tag = "accounting",
    params(("id" = Uuid, Path, description = "Bank account ID")),
    request_body = BankAccountInput,
    responses((status = 200, body = BankAccount), (status = 403, body = ErrorBody),
              (status = 404, body = ErrorBody), (status = 409, body = ErrorBody),
              (status = 422, body = ErrorBody)))]
async fn update_bank_account(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<BankAccountInput>,
) -> AppResult<Json<BankAccount>> {
    user.require(Permission::AccountingAdmin)?;
    let mut tx = state.db.begin().await?;
    sqlx::query(
        "SELECT 1 FROM accounting.bank_accounts WHERE company_id = $1 AND id = $2 FOR UPDATE",
    )
    .bind(user.company_id)
    .bind(id)
    .execute(&mut *tx)
    .await?;
    let before = load(&mut tx, user.company_id, id).await?;
    let (iban, bic, currency) = checked(&mut tx, user.company_id, &input, Some(id)).await?;
    if before.statement_count > 0
        && (iban != before.iban
            || currency != before.currency
            || input.journal_id != before.journal_id)
    {
        return Err(AppError::Conflict(
            "the account has statements: only its BIC can change".into(),
        ));
    }
    sqlx::query(
        "UPDATE accounting.bank_accounts SET journal_id = $3, iban = $4, bic = $5, currency = $6
          WHERE company_id = $1 AND id = $2",
    )
    .bind(user.company_id)
    .bind(id)
    .bind(input.journal_id)
    .bind(&iban)
    .bind(&bic)
    .bind(&currency)
    .execute(&mut *tx)
    .await?;
    audit::record(
        &mut tx,
        &user,
        "bank_account",
        id,
        "updated",
        serde_json::json!({
            "before": { "journal_id": before.journal_id, "iban": before.iban, "bic": before.bic,
                        "currency": before.currency },
            "after": { "journal_id": input.journal_id, "iban": iban, "bic": bic,
                       "currency": currency },
        }),
    )
    .await?;
    let after = load(&mut tx, user.company_id, id).await?;
    tx.commit().await?;
    Ok(Json(after))
}

/// Deletes a bank account that has no statements.
#[utoipa::path(delete, path = "/accounting/bank-accounts/{id}", tag = "accounting",
    params(("id" = Uuid, Path, description = "Bank account ID")),
    responses((status = 204), (status = 403, body = ErrorBody), (status = 404, body = ErrorBody),
              (status = 409, body = ErrorBody)))]
async fn delete_bank_account(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> AppResult<StatusCode> {
    user.require(Permission::AccountingAdmin)?;
    let mut tx = state.db.begin().await?;
    sqlx::query(
        "SELECT 1 FROM accounting.bank_accounts WHERE company_id = $1 AND id = $2 FOR UPDATE",
    )
    .bind(user.company_id)
    .bind(id)
    .execute(&mut *tx)
    .await?;
    let account = load(&mut tx, user.company_id, id).await?;
    if account.statement_count > 0 {
        return Err(AppError::Conflict(format!(
            "{} has {} statements: delete them first",
            account.iban, account.statement_count
        )));
    }
    sqlx::query("DELETE FROM accounting.bank_accounts WHERE company_id = $1 AND id = $2")
        .bind(user.company_id)
        .bind(id)
        .execute(&mut *tx)
        .await?;
    audit::record(
        &mut tx,
        &user,
        "bank_account",
        id,
        "deleted",
        serde_json::json!({ "iban": account.iban, "journal_id": account.journal_id }),
    )
    .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_belgian_account_number_becomes_its_iban() {
        assert_eq!(iban_of("539-0075470-34"), "BE68539007547034");
        assert_eq!(iban_of("be68 5390 0754 7034"), "BE68539007547034");
        assert!(tradocraft_einvoice::is_iban(&iban_of("539007547034")));
    }
}
