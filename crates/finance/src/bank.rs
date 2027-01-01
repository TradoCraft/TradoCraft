//! Bank accounts and statements (ADR 0139, phase L3d). A CODA or CAMT.053 file is imported as it
//! is; its movements stay open until a person confirms what they are. A movement becomes an entry
//! in the bank journal, matched with the open items it pays, or is linked to a payment that was
//! registered before. Undoing it reverses the entry and opens the items again.

use std::collections::{HashMap, HashSet};

use axum::body::Bytes;
use axum::extract::{DefaultBodyLimit, Path, Query, State};
use axum::http::StatusCode;
use axum::Json;
use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::{Decimal, RoundingStrategy};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use sqlx::{FromRow, PgConnection};
use tradocraft_accounting as accounting;
use tradocraft_accounting::{LineInput, NewEntry, Source};
use tradocraft_bankfiles as bankfiles;
use tradocraft_bankfiles::reference;
use tradocraft_core::{
    audit, concurrency, exchange_rates, new_id, AppError, AppResult, AppState, CurrentUser,
    Permission,
};
use tradocraft_einvoice::{compact, is_iban};
use utoipa::{IntoParams, ToSchema};
use utoipa_axum::router::{OpenApiRouter, UtoipaMethodRouterExt};
use utoipa_axum::routes;
use uuid::Uuid;

use crate::bank_duplicates::{pairs, Other, Own};
use crate::bank_match::{Currency, Item, Matcher, Movement, Partner, Registered, Text, MAX_PARTS};
use crate::payment_runs;
use crate::payments::{check_partner_type, partner_name, selected_open};

type ErrorBody = tradocraft_core::error::ErrorBody;

/// The source kind of an entry made for a bank movement.
const BANK_SOURCE: &str = "bank_statement_line";

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(list_bank_accounts, create_bank_account))
        .routes(routes!(update_bank_account))
        .routes(routes!(list_bank_statements))
        .routes(routes!(import_bank_statements).layer(DefaultBodyLimit::max(bankfiles::MAX_BYTES)))
        .routes(routes!(get_bank_statement, delete_bank_statement))
        .routes(routes!(confirm_bank_statement))
        .routes(routes!(book_bank_line))
        .routes(routes!(link_bank_line))
        .routes(routes!(mark_bank_line_duplicate))
        .routes(routes!(undo_bank_line))
}

// ---------------------------------------------------------------------------------------------
// Bank accounts

#[derive(Debug, Clone, Serialize, FromRow, ToSchema)]
pub struct BankAccount {
    pub id: Uuid,
    pub iban: String,
    pub currency: String,
    pub name: String,
    pub journal_id: Uuid,
    pub journal_code: String,
    pub active: bool,
    pub version: i64,
    /// The date of the last statement and its closing balance.
    #[schema(value_type = Option<String>, format = Date)]
    pub last_statement_date: Option<NaiveDate>,
    #[schema(value_type = Option<String>)]
    pub last_balance: Option<Decimal>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct BankAccountInput {
    /// Fixed once the account has statements.
    pub iban: String,
    /// The company currency when left out. Fixed once the account has statements.
    pub currency: Option<String>,
    #[serde(default)]
    pub name: String,
    /// A bank journal with a default account; one per bank account.
    pub journal_id: Uuid,
    #[serde(default = "yes")]
    pub active: bool,
    /// The version that was read, for `PUT`.
    pub version: Option<i64>,
}

fn yes() -> bool {
    true
}

const SELECT_ACCOUNT: &str =
    "SELECT b.id, b.iban, b.currency::text AS currency, b.name, b.journal_id,
        j.code AS journal_code, b.active, b.version,
        s.statement_date AS last_statement_date, s.closing_balance AS last_balance
   FROM finance.bank_accounts b
   JOIN accounting.journals j ON j.company_id = b.company_id AND j.id = b.journal_id
   LEFT JOIN LATERAL (SELECT statement_date, closing_balance FROM finance.bank_statements
                       WHERE company_id = b.company_id AND bank_account_id = b.id
                       ORDER BY statement_date DESC, imported_at DESC, id DESC LIMIT 1) s ON true";

async fn load_account(
    conn: &mut PgConnection,
    company_id: Uuid,
    id: Uuid,
) -> AppResult<BankAccount> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{SELECT_ACCOUNT} WHERE b.company_id = $1 AND b.id = $2"
    )))
    .bind(company_id)
    .bind(id)
    .fetch_optional(conn)
    .await?
    .ok_or(AppError::NotFound("bank account"))
}

/// The IBAN and currency to store, after the checks of the input.
async fn check_account(
    conn: &mut PgConnection,
    user: &CurrentUser,
    input: &BankAccountInput,
    old: Option<&BankAccount>,
) -> AppResult<(String, String)> {
    let iban = compact(&input.iban);
    if !is_iban(&iban) {
        return Err(AppError::Validation(format!("{iban:?} is not an IBAN")));
    }
    if input.name.chars().count() > 200 {
        return Err(AppError::Validation(
            "the name has at most 200 characters".into(),
        ));
    }
    let currency = match input.currency.as_deref().map(str::trim) {
        None | Some("") => exchange_rates::company_currency(&mut *conn, user.company_id).await?,
        Some(c) => c.to_uppercase(),
    };
    if currency.len() != 3 || !currency.bytes().all(|b| b.is_ascii_uppercase()) {
        return Err(AppError::Validation(format!(
            "{currency:?} is not a currency"
        )));
    }
    // An account can be switched off after its journal was.
    if input.active || old.is_none_or(|o| o.journal_id != input.journal_id) {
        bank_ledger_account(&mut *conn, user.company_id, input.journal_id).await?;
    }
    Ok((iban, currency))
}

/// The default account of an active bank journal.
async fn bank_ledger_account(
    conn: &mut PgConnection,
    company_id: Uuid,
    journal_id: Uuid,
) -> AppResult<Uuid> {
    let journal: Option<(String, Option<Uuid>, bool)> = sqlx::query_as(
        "SELECT kind, default_account_id, active FROM accounting.journals
          WHERE company_id = $1 AND id = $2",
    )
    .bind(company_id)
    .bind(journal_id)
    .fetch_optional(conn)
    .await?;
    let (kind, account, active) = journal.ok_or(AppError::NotFound("journal"))?;
    if kind != "bank" || !active {
        return Err(AppError::Validation(
            "a bank account needs an active journal of the kind bank".into(),
        ));
    }
    account.ok_or_else(|| {
        AppError::Validation("the journal has no default account: add one to the journal".into())
    })
}

fn account_conflict(e: sqlx::Error) -> AppError {
    match AppError::from(e) {
        AppError::Conflict(_) => AppError::Conflict(
            "this account exists already, or its journal is used by another account".into(),
        ),
        other => other,
    }
}

/// The bank accounts of the company with their last balance.
#[utoipa::path(get, path = "/accounting/bank-accounts", tag = "accounting",
    responses((status = 200, body = Vec<BankAccount>), (status = 403, body = ErrorBody)))]
async fn list_bank_accounts(
    State(state): State<AppState>,
    user: CurrentUser,
) -> AppResult<Json<Vec<BankAccount>>> {
    user.require(Permission::AccountingRead)?;
    let accounts = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{SELECT_ACCOUNT} WHERE b.company_id = $1 ORDER BY b.active DESC, b.iban, b.currency"
    )))
    .bind(user.company_id)
    .fetch_all(&state.db)
    .await?;
    Ok(Json(accounts))
}

/// Adds a bank account (audited).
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
    let (iban, currency) = check_account(&mut tx, &user, &input, None).await?;
    let id = new_id();
    sqlx::query(
        "INSERT INTO finance.bank_accounts (id, company_id, iban, currency, name, journal_id, active)
         VALUES ($1, $2, $3, $4, $5, $6, $7)",
    )
    .bind(id)
    .bind(user.company_id)
    .bind(iban)
    .bind(currency)
    .bind(input.name.trim())
    .bind(input.journal_id)
    .bind(input.active)
    .execute(&mut *tx)
    .await
    .map_err(account_conflict)?;
    let account = load_account(&mut tx, user.company_id, id).await?;
    audit::record(
        &mut tx,
        &user,
        "bank_account",
        id,
        "created",
        serde_json::to_value(&account).unwrap_or_default(),
    )
    .await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(account)))
}

/// Changes a bank account (audited).
#[utoipa::path(put, path = "/accounting/bank-accounts/{id}", tag = "accounting",
    params(("id" = Uuid, Path)), request_body = BankAccountInput,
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
    sqlx::query("SELECT 1 FROM finance.bank_accounts WHERE company_id = $1 AND id = $2 FOR UPDATE")
        .bind(user.company_id)
        .bind(id)
        .execute(&mut *tx)
        .await?;
    let old = load_account(&mut tx, user.company_id, id).await?;
    concurrency::check_version(input.version, old.version, "the bank account")?;
    let (iban, currency) = check_account(&mut tx, &user, &input, Some(&old)).await?;
    if old.last_statement_date.is_some() && (&iban, &currency) != (&old.iban, &old.currency) {
        return Err(AppError::Conflict(
            "the account has statements: its IBAN and currency cannot change".into(),
        ));
    }
    let identity = (&iban, &currency, input.journal_id, input.active);
    if identity != (&old.iban, &old.currency, old.journal_id, old.active) {
        payment_runs::refuse_if_account_in_run(&mut tx, user.company_id, id).await?;
    }
    sqlx::query(
        "UPDATE finance.bank_accounts
            SET iban = $3, currency = $4, name = $5, journal_id = $6, active = $7
          WHERE company_id = $1 AND id = $2",
    )
    .bind(user.company_id)
    .bind(id)
    .bind(iban)
    .bind(currency)
    .bind(input.name.trim())
    .bind(input.journal_id)
    .bind(input.active)
    .execute(&mut *tx)
    .await
    .map_err(account_conflict)?;
    let account = load_account(&mut tx, user.company_id, id).await?;
    audit::record(
        &mut tx,
        &user,
        "bank_account",
        id,
        "updated",
        serde_json::json!({ "old": old, "new": account }),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(account))
}

// ---------------------------------------------------------------------------------------------
// Statements

#[derive(Debug, Clone, Serialize, FromRow, ToSchema)]
pub struct BankStatement {
    pub id: Uuid,
    pub bank_account_id: Uuid,
    pub iban: String,
    pub currency: String,
    pub account_name: String,
    /// coda | camt053
    pub format: String,
    /// The bank's own number.
    pub number: String,
    #[schema(value_type = String, format = Date)]
    pub statement_date: NaiveDate,
    #[schema(value_type = String)]
    pub opening_balance: Decimal,
    #[schema(value_type = String)]
    pub closing_balance: Decimal,
    pub file_name: String,
    pub imported_at: DateTime<Utc>,
    pub lines: i64,
    /// The movements nobody said yet what they are.
    pub open_lines: i64,
    /// The movements that are on a statement imported before too.
    pub duplicate_lines: i64,
    /// The opening balance is not the closing balance of the statement before it: one is missing.
    pub gap: bool,
}

/// `$1` is the company. A movement of nothing needs no entry, and one whose entry was reversed is
/// open again.
const SELECT_STATEMENT: &str =
    "SELECT s.id, s.bank_account_id, b.iban, b.currency::text AS currency,
        b.name AS account_name, s.format, s.number, s.statement_date, s.opening_balance,
        s.closing_balance, s.file_name, s.imported_at,
        (SELECT count(*) FROM finance.bank_statement_lines l
          WHERE l.company_id = s.company_id AND l.statement_id = s.id) AS lines,
        (SELECT count(*) FROM finance.bank_statement_lines l
          WHERE l.company_id = s.company_id AND l.statement_id = s.id AND l.amount <> 0
            AND l.duplicate_of IS NULL
            AND NOT EXISTS (SELECT 1 FROM accounting.journal_lines g
                             WHERE g.company_id = l.company_id AND g.id = l.ledger_line_id
                               AND NOT accounting.is_reversed(g.company_id, g.entry_id))) AS open_lines,
        (SELECT count(*) FROM finance.bank_statement_lines l
          WHERE l.company_id = s.company_id AND l.statement_id = s.id
            AND l.duplicate_of IS NOT NULL) AS duplicate_lines,
        -- A statement that repeats another does not follow it.
        NOT EXISTS (SELECT 1 FROM finance.bank_statement_lines l
                     WHERE l.company_id = s.company_id AND l.statement_id = s.id
                       AND (l.duplicate_of IS NOT NULL OR l.maybe_duplicate_of IS NOT NULL))
        AND COALESCE((SELECT bool_and(p.closing_balance <> s.opening_balance)
                    FROM finance.bank_statements p
                   WHERE p.company_id = s.company_id AND p.bank_account_id = s.bank_account_id
                     AND p.id <> s.id AND p.statement_date <= s.statement_date
                     AND CASE WHEN d.before IS NOT NULL THEN p.statement_date >= d.before
                              -- Of the statements of the first day one is the first: the one
                              -- imported first, or one that another goes on from.
                              ELSE (p.imported_at, p.id) < (s.imported_at, s.id)
                                   AND NOT EXISTS (SELECT 1 FROM finance.bank_statements n
                                                    WHERE n.company_id = s.company_id
                                                      AND n.bank_account_id = s.bank_account_id
                                                      AND n.id <> s.id
                                                      AND n.statement_date = s.statement_date
                                                      AND n.opening_balance = s.closing_balance)
                         END), false) AS gap
   FROM finance.bank_statements s
   JOIN finance.bank_accounts b ON b.company_id = s.company_id AND b.id = s.bank_account_id
   CROSS JOIN LATERAL (SELECT max(q.statement_date) AS before FROM finance.bank_statements q
                        WHERE q.company_id = s.company_id AND q.bank_account_id = s.bank_account_id
                          AND q.statement_date < s.statement_date) d
  WHERE s.company_id = $1";

#[derive(Debug, Deserialize, IntoParams)]
pub struct BankStatementParams {
    pub bank_account_id: Option<Uuid>,
}

/// The last 500 statements, the newest first.
#[utoipa::path(get, path = "/accounting/bank-statements", tag = "accounting",
    params(BankStatementParams),
    responses((status = 200, body = Vec<BankStatement>), (status = 403, body = ErrorBody)))]
async fn list_bank_statements(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(params): Query<BankStatementParams>,
) -> AppResult<Json<Vec<BankStatement>>> {
    user.require(Permission::AccountingRead)?;
    let statements = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{SELECT_STATEMENT} AND ($2::uuid IS NULL OR s.bank_account_id = $2)
          ORDER BY s.statement_date DESC, s.imported_at DESC, s.id DESC LIMIT 500"
    )))
    .bind(user.company_id)
    .bind(params.bank_account_id)
    .fetch_all(&state.db)
    .await?;
    Ok(Json(statements))
}

async fn load_statement(
    conn: &mut PgConnection,
    company_id: Uuid,
    id: Uuid,
) -> AppResult<BankStatement> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{SELECT_STATEMENT} AND s.id = $2"
    )))
    .bind(company_id)
    .bind(id)
    .fetch_optional(conn)
    .await?
    .ok_or(AppError::NotFound("bank statement"))
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct ImportParams {
    pub filename: Option<String>,
}

/// A movement of a batch.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct BankLineDetail {
    #[schema(value_type = String)]
    pub amount: Decimal,
    pub name: String,
    pub account: String,
    pub reference: String,
    pub communication: String,
}

fn cents(value: Decimal) -> Decimal {
    let mut value = value;
    value.rescale(2);
    value
}

/// Which statement it is: its number, date and balances, and the day, amount and bank reference of
/// its movements, in any order.
fn fingerprint(s: &bankfiles::Statement) -> String {
    let mut lines: Vec<String> = s
        .lines
        .iter()
        .map(|l| {
            format!(
                "{}|{}|{:?}",
                l.booking_date,
                cents(l.amount),
                l.bank_reference
            )
        })
        .collect();
    lines.sort();
    let text = format!(
        "{:?}|{}|{}|{}|{}",
        s.number,
        s.closing.date,
        cents(s.opening.amount),
        cents(s.closing.amount),
        lines.join("|")
    );
    Sha256::digest(text.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// Imports a file with one or more statements, all or none. The request body is the file itself: CODA
/// (version 2) or CAMT.053, at most 10 MB. A damaged file, a statement that does not add up, an
/// unknown account and a statement that was imported before are refused. Movements that are on
/// another statement of the account too are kept as duplicates, with nothing left to do; where it is
/// not sure, a person says so.
#[utoipa::path(post, path = "/accounting/bank-statements", tag = "accounting", params(ImportParams),
    request_body(content = inline(tradocraft_core::import::BinaryFile),
        content_type = "application/octet-stream"),
    responses((status = 201, body = Vec<BankStatement>), (status = 403, body = ErrorBody),
              (status = 409, body = ErrorBody, description = "Imported before"),
              (status = 422, body = ErrorBody)))]
async fn import_bank_statements(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(params): Query<ImportParams>,
    body: Bytes,
) -> AppResult<(StatusCode, Json<Vec<BankStatement>>)> {
    user.require(Permission::AccountingPost)?;
    let statements = bankfiles::read(&body).map_err(|e| AppError::Validation(e.to_string()))?;
    let file_name: String = params
        .filename
        .unwrap_or_default()
        .chars()
        .filter(|c| !c.is_control())
        .take(255)
        .collect();
    let mut tx = state.db.begin().await?;
    let mut ids = Vec::with_capacity(statements.len());
    for s in &statements {
        ids.push(import_statement(&mut tx, &user, s, &file_name).await?);
    }
    let mut out = Vec::with_capacity(ids.len());
    for id in ids {
        out.push(load_statement(&mut tx, user.company_id, id).await?);
    }
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(out)))
}

async fn import_statement(
    conn: &mut PgConnection,
    user: &CurrentUser,
    s: &bankfiles::Statement,
    file_name: &str,
) -> AppResult<Uuid> {
    // Locked: two overlapping statements at once would not see each other.
    let account: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM finance.bank_accounts
          WHERE company_id = $1 AND iban = $2 AND currency = $3 AND active FOR UPDATE",
    )
    .bind(user.company_id)
    .bind(&s.account)
    .bind(&s.currency)
    .fetch_optional(&mut *conn)
    .await?;
    let account = account.ok_or_else(|| {
        AppError::Validation(format!(
            "{} in {} is not an active bank account of the company: add it first",
            s.account, s.currency
        ))
    })?;
    let id = new_id();
    let inserted = sqlx::query(
        "INSERT INTO finance.bank_statements
                (id, company_id, bank_account_id, format, number, opening_date, opening_balance,
                 statement_date, closing_balance, file_name, fingerprint, imported_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)
         ON CONFLICT (company_id, bank_account_id, fingerprint) DO NOTHING",
    )
    .bind(id)
    .bind(user.company_id)
    .bind(account)
    .bind(s.format.as_str())
    .bind(&s.number)
    .bind(s.opening.date)
    .bind(s.opening.amount)
    .bind(s.closing.date)
    .bind(s.closing.amount)
    .bind(file_name)
    .bind(fingerprint(s))
    .bind(user.user_id)
    .execute(&mut *conn)
    .await?;
    if inserted.rows_affected() == 0 {
        return Err(AppError::Conflict(format!(
            "the statement of {} on {} was imported before",
            s.account, s.closing.date
        )));
    }
    for (i, l) in s.lines.iter().enumerate() {
        let details: Vec<BankLineDetail> = l
            .details
            .iter()
            .map(|d| BankLineDetail {
                amount: d.amount,
                name: d.info.name.clone(),
                account: d.info.account.clone(),
                reference: d.info.reference.clone(),
                communication: d.info.communication.clone(),
            })
            .collect();
        sqlx::query(
            "INSERT INTO finance.bank_statement_lines
                    (id, company_id, statement_id, position, booking_date, value_date, amount,
                     bank_reference, counterparty_name, counterparty_account, reference,
                     communication, details, batch_reference)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14)",
        )
        .bind(new_id())
        .bind(user.company_id)
        .bind(id)
        .bind(i32::try_from(i + 1).unwrap_or(i32::MAX))
        .bind(l.booking_date)
        .bind(l.value_date)
        .bind(l.amount)
        .bind(&l.bank_reference)
        .bind(&l.info.name)
        .bind(&l.info.account)
        .bind(&l.info.reference)
        .bind(&l.info.communication)
        .bind(sqlx::types::Json(details))
        .bind(&l.batch)
        .execute(&mut *conn)
        .await?;
    }
    let duplicates = mark_duplicates(&mut *conn, user.company_id, id).await?;
    audit::record(
        &mut *conn,
        user,
        "bank_statement",
        id,
        "imported",
        serde_json::json!({
            "account": s.account,
            "date": s.closing.date,
            "number": s.number,
            "lines": s.lines.len(),
            "duplicates": duplicates,
            "file_name": file_name,
        }),
    )
    .await?;
    Ok(id)
}

/// Marks the movements of a statement that are on one of its account imported before; returns how
/// many. Those that may be, of which nobody can say it, are marked for a person.
/// The caller holds the lock of the account.
async fn mark_duplicates(
    conn: &mut PgConnection,
    company_id: Uuid,
    statement_id: Uuid,
) -> AppResult<usize> {
    let own: Vec<Own> = sqlx::query_as(
        "SELECT id, booking_date, amount, bank_reference, counterparty_account AS account,
                concat_ws('|', NULLIF(counterparty_account, ''), NULLIF(reference, ''),
                          NULLIF(communication, '')) AS text
           FROM finance.bank_statement_lines
          WHERE company_id = $1 AND statement_id = $2 AND amount <> 0
            AND duplicate_of IS NULL AND ledger_line_id IS NULL
          ORDER BY position",
    )
    .bind(company_id)
    .bind(statement_id)
    .fetch_all(&mut *conn)
    .await?;
    let others: Vec<Other> = sqlx::query_as(
        "SELECT x.id, x.booking_date, x.amount, x.bank_reference,
                x.counterparty_account AS account,
                concat_ws('|', NULLIF(x.counterparty_account, ''), NULLIF(x.reference, ''),
                          NULLIF(x.communication, '')) AS text,
                p.opening_date < s.statement_date AND s.opening_date < p.statement_date AS overlap,
                p.format <> s.format AS other_format,
                (p.statement_date = s.opening_date AND p.closing_balance = s.opening_balance)
                OR (s.statement_date = p.opening_date AND s.closing_balance = p.opening_balance)
                    AS consecutive,
                (p.opening_date, p.opening_balance, p.statement_date, p.closing_balance)
                = (s.opening_date, s.opening_balance, s.statement_date, s.closing_balance) AS twin
           FROM finance.bank_statements s
           JOIN finance.bank_statements p
                  ON p.company_id = s.company_id AND p.bank_account_id = s.bank_account_id
                 AND (p.imported_at, p.id) < (s.imported_at, s.id)
           JOIN finance.bank_statement_lines x
                  ON x.company_id = p.company_id AND x.statement_id = p.id
          WHERE s.company_id = $1 AND s.id = $2 AND x.duplicate_of IS NULL
            AND x.booking_date BETWEEN $3 AND $4
            AND NOT EXISTS (SELECT 1 FROM finance.bank_statement_lines l
                             WHERE l.company_id = x.company_id AND l.duplicate_of = x.id
                               AND l.statement_id = s.id)
          ORDER BY p.imported_at, p.id, x.position",
    )
    .bind(company_id)
    .bind(statement_id)
    .bind(own.iter().map(|l| l.booking_date).min())
    .bind(own.iter().map(|l| l.booking_date).max())
    .fetch_all(&mut *conn)
    .await?;
    let found = pairs(&own, &others);
    let (lines, twins): (Vec<Uuid>, Vec<Uuid>) = found.maybe.into_iter().unzip();
    sqlx::query(
        "UPDATE finance.bank_statement_lines l
            SET maybe_duplicate_of = (SELECT d.twin FROM unnest($3::uuid[], $4::uuid[]) AS d (line, twin)
                                       WHERE d.line = l.id)
          WHERE l.company_id = $1 AND l.statement_id = $2
            AND (l.maybe_duplicate_of IS NOT NULL OR l.id = ANY($3))",
    )
    .bind(company_id)
    .bind(statement_id)
    .bind(&lines)
    .bind(&twins)
    .execute(&mut *conn)
    .await?;
    let (lines, twins): (Vec<Uuid>, Vec<Uuid>) = found.same.into_iter().unzip();
    sqlx::query(
        "UPDATE finance.bank_statement_lines l SET duplicate_of = d.twin
           FROM unnest($2::uuid[], $3::uuid[]) AS d (line, twin)
          WHERE l.company_id = $1 AND l.id = d.line
            AND l.duplicate_of IS NULL AND l.ledger_line_id IS NULL",
    )
    .bind(company_id)
    .bind(&lines)
    .bind(&twins)
    .execute(conn)
    .await?;
    Ok(lines.len())
}

/// Deletes a statement none of whose movements is booked or linked (audited), to import it again.
#[utoipa::path(delete, path = "/accounting/bank-statements/{id}", tag = "accounting",
    params(("id" = Uuid, Path)),
    responses((status = 204), (status = 403, body = ErrorBody), (status = 404, body = ErrorBody),
              (status = 409, body = ErrorBody, description = "It has movements that are booked")))]
async fn delete_bank_statement(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> AppResult<StatusCode> {
    user.require(Permission::AccountingPost)?;
    let mut tx = state.db.begin().await?;
    // The account before the movements, as an import does.
    sqlx::query(
        "SELECT 1 FROM finance.bank_accounts WHERE company_id = $1 AND id =
                (SELECT bank_account_id FROM finance.bank_statements
                  WHERE company_id = $1 AND id = $2) FOR UPDATE",
    )
    .bind(user.company_id)
    .bind(id)
    .execute(&mut *tx)
    .await?;
    lock_lines(&mut tx, user.company_id, id).await?;
    let statement = load_statement(&mut tx, user.company_id, id).await?;
    let lines = load_lines(&mut tx, user.company_id, id).await?;
    if lines.iter().any(LineRow::resolved) {
        return Err(AppError::Conflict(
            "the statement has movements that are booked: undo them first".into(),
        ));
    }
    let repeated: Vec<Uuid> = sqlx::query_scalar(
        "SELECT s.id FROM finance.bank_statements s
          WHERE s.company_id = $1
            AND EXISTS (SELECT 1 FROM finance.bank_statement_lines l
                          JOIN finance.bank_statement_lines x
                            ON x.company_id = l.company_id
                           AND x.id IN (l.duplicate_of, l.maybe_duplicate_of)
                         WHERE l.company_id = s.company_id AND l.statement_id = s.id
                           AND x.statement_id = $2)
          ORDER BY s.imported_at, s.id",
    )
    .bind(user.company_id)
    .bind(id)
    .fetch_all(&mut *tx)
    .await?;
    sqlx::query("DELETE FROM finance.bank_statements WHERE company_id = $1 AND id = $2")
        .bind(user.company_id)
        .bind(id)
        .execute(&mut *tx)
        .await?;
    // What repeated it is open now, once.
    for other in repeated {
        mark_duplicates(&mut tx, user.company_id, other).await?;
    }
    audit::record(
        &mut tx,
        &user,
        "bank_statement",
        id,
        "deleted",
        serde_json::to_value(&statement).unwrap_or_default(),
    )
    .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

// ---------------------------------------------------------------------------------------------
// Movements and what they probably are

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct BankLineProposal {
    /// certain | likely
    pub confidence: &'static str,
    /// reference | batch | registered | invoice_number | known_account | payment_run
    pub reason: &'static str,
    /// What to book; empty for a payment that was registered before.
    pub parts: Vec<ProposedPart>,
    /// The line to link, for a payment that was registered before.
    pub ledger_line_id: Option<Uuid>,
    pub entry_number: Option<String>,
    /// The payment run the movement executes: the bank paid its file as one amount. Book it with
    /// `payment_run_id`; the run books its transfers.
    pub payment_run: Option<ProposedRun>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct ProposedRun {
    pub id: Uuid,
    pub number: String,
    #[schema(value_type = String, format = Date)]
    pub execution_date: NaiveDate,
    pub payment_count: i64,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct ProposedPart {
    /// customer | supplier
    pub partner_type: String,
    pub partner_id: Uuid,
    pub partner_name: String,
    /// In the currency of the account, signed as the movement.
    #[schema(value_type = String)]
    pub amount: Decimal,
    /// What it settles of items in another currency.
    pub currency: Option<String>,
    #[schema(value_type = Option<String>)]
    pub amount_currency: Option<Decimal>,
    pub line_ids: Vec<Uuid>,
    /// The documents those lines are of.
    pub documents: Vec<String>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct BankLine {
    pub id: Uuid,
    pub position: i32,
    #[schema(value_type = String, format = Date)]
    pub booking_date: NaiveDate,
    #[schema(value_type = Option<String>, format = Date)]
    pub value_date: Option<NaiveDate>,
    /// Positive for money received.
    #[schema(value_type = String)]
    pub amount: Decimal,
    pub bank_reference: String,
    pub counterparty_name: String,
    pub counterparty_account: String,
    pub reference: String,
    pub communication: String,
    pub details: Vec<BankLineDetail>,
    /// open | booked | linked | duplicate (it is on another statement too) | none (a movement of
    /// nothing)
    pub status: String,
    /// The date of that other statement.
    #[schema(value_type = Option<String>, format = Date)]
    pub duplicate_date: Option<NaiveDate>,
    /// For an open movement: it may be on the statement of this date too, but there are more
    /// payments of this day and amount than there. Book it, or say that it is the same.
    #[schema(value_type = Option<String>, format = Date)]
    pub possible_duplicate_date: Option<NaiveDate>,
    /// The movement it may be, to send when it is the same.
    pub possible_duplicate_of: Option<Uuid>,
    pub entry_id: Option<Uuid>,
    pub entry_number: Option<String>,
    pub proposal: Option<BankLineProposal>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct BankStatementDetail {
    pub statement: BankStatement,
    pub lines: Vec<BankLine>,
}

#[derive(FromRow)]
struct LineRow {
    id: Uuid,
    position: i32,
    booking_date: NaiveDate,
    value_date: Option<NaiveDate>,
    amount: Decimal,
    bank_reference: String,
    counterparty_name: String,
    counterparty_account: String,
    reference: String,
    communication: String,
    batch_reference: String,
    details: sqlx::types::Json<Vec<BankLineDetail>>,
    resolution: Option<String>,
    entry_id: Option<Uuid>,
    entry_number: Option<String>,
    duplicate_date: Option<NaiveDate>,
    possible_duplicate_date: Option<NaiveDate>,
    possible_duplicate_of: Option<Uuid>,
}

impl LineRow {
    fn resolved(&self) -> bool {
        self.entry_id.is_some()
    }

    fn open(&self) -> bool {
        !self.resolved() && !self.amount.is_zero() && self.duplicate_date.is_none()
    }

    fn movement(&self) -> Movement {
        Movement {
            date: self.booking_date,
            amount: self.amount,
            text: Text {
                account: self.counterparty_account.clone(),
                reference: self.reference.clone(),
                communication: self.communication.clone(),
            },
            details: self
                .details
                .iter()
                .map(|d| {
                    (
                        d.amount,
                        Text {
                            account: d.account.clone(),
                            reference: d.reference.clone(),
                            communication: d.communication.clone(),
                        },
                    )
                })
                .collect(),
        }
    }

    fn into_line(self, proposal: Option<BankLineProposal>) -> BankLine {
        let status = match (&self.entry_id, self.resolution) {
            (Some(_), Some(resolution)) => resolution,
            _ if self.amount.is_zero() => "none".into(),
            _ if self.duplicate_date.is_some() => "duplicate".into(),
            _ => "open".into(),
        };
        BankLine {
            id: self.id,
            position: self.position,
            booking_date: self.booking_date,
            value_date: self.value_date,
            amount: self.amount,
            bank_reference: self.bank_reference,
            counterparty_name: self.counterparty_name,
            counterparty_account: self.counterparty_account,
            reference: self.reference,
            communication: self.communication,
            details: self.details.0,
            status,
            duplicate_date: self.duplicate_date,
            possible_duplicate_date: self.possible_duplicate_date,
            possible_duplicate_of: self.possible_duplicate_of,
            entry_id: self.entry_id,
            entry_number: self.entry_number,
            proposal,
        }
    }
}

/// The movements of a statement; the entry is empty when it was reversed.
async fn load_lines(
    conn: &mut PgConnection,
    company_id: Uuid,
    statement_id: Uuid,
) -> AppResult<Vec<LineRow>> {
    Ok(sqlx::query_as(
        "SELECT l.id, l.position, l.booking_date, l.value_date, l.amount, l.bank_reference,
                l.counterparty_name, l.counterparty_account, l.reference, l.communication,
                l.batch_reference, l.details, l.resolution, e.id AS entry_id, e.number AS entry_number,
                CASE WHEN l.duplicate_of IS NOT NULL THEN o.statement_date END AS duplicate_date,
                CASE WHEN l.maybe_duplicate_of IS NOT NULL THEN o.statement_date END
                    AS possible_duplicate_date,
                l.maybe_duplicate_of AS possible_duplicate_of
           FROM finance.bank_statement_lines l
           LEFT JOIN finance.bank_statement_lines x ON x.company_id = l.company_id
                 AND x.id = COALESCE(l.duplicate_of, l.maybe_duplicate_of)
           LEFT JOIN finance.bank_statements o ON o.company_id = x.company_id AND o.id = x.statement_id
           LEFT JOIN accounting.journal_lines g ON g.company_id = l.company_id AND g.id = l.ledger_line_id
           LEFT JOIN accounting.journal_entries e
                  ON e.company_id = g.company_id AND e.id = g.entry_id
                 AND NOT accounting.is_reversed(e.company_id, e.id)
          WHERE l.company_id = $1 AND l.statement_id = $2
          ORDER BY l.position",
    )
    .bind(company_id)
    .bind(statement_id)
    .fetch_all(conn)
    .await?)
}

async fn lock_lines(
    conn: &mut PgConnection,
    company_id: Uuid,
    statement_id: Uuid,
) -> AppResult<()> {
    sqlx::query(
        "SELECT 1 FROM finance.bank_statement_lines
          WHERE company_id = $1 AND statement_id = $2 ORDER BY id FOR UPDATE",
    )
    .bind(company_id)
    .bind(statement_id)
    .execute(conn)
    .await?;
    Ok(())
}

#[derive(FromRow)]
struct ItemRow {
    line_id: Uuid,
    account_id: Uuid,
    partner_type: String,
    partner_id: Uuid,
    partner_name: Option<String>,
    residual: Decimal,
    currency: Option<String>,
    residual_currency: Option<Decimal>,
    payment_reference: Option<String>,
    reference: String,
    entry_number: Option<String>,
    invoice_number: Option<String>,
}

#[derive(FromRow)]
struct RegisteredRow {
    ledger_line_id: Uuid,
    entry_id: Uuid,
    entry_number: Option<String>,
    entry_date: NaiveDate,
    amount: Decimal,
}

/// Proposals for the open movements among `lines`, by movement id.
async fn proposals(
    conn: &mut PgConnection,
    company_id: Uuid,
    statement: &BankStatement,
    lines: &[LineRow],
) -> AppResult<HashMap<Uuid, BankLineProposal>> {
    let open: Vec<&LineRow> = lines.iter().filter(|l| l.open()).collect();
    if open.is_empty() {
        return Ok(HashMap::new());
    }
    let company_currency = exchange_rates::company_currency(&mut *conn, company_id).await?;
    let currency = if statement.currency == company_currency {
        Currency::Company
    } else {
        Currency::Foreign(statement.currency.clone())
    };
    let rows: Vec<ItemRow> = sqlx::query_as(
        "SELECT l.id AS line_id, l.account_id, l.partner_type, l.partner_id,
                CASE l.partner_type
                  WHEN 'customer' THEN (SELECT c.name FROM crm.customers c WHERE c.id = l.partner_id)
                  WHEN 'supplier' THEN (SELECT s.name FROM purchasing.suppliers s
                                         WHERE s.company_id = l.company_id AND s.id = l.partner_id)
                END AS partner_name,
                r.residual, l.currency::text AS currency, r.residual_currency,
                d.payment_reference, e.reference, e.number AS entry_number, i.invoice_number
           FROM accounting.line_residuals r
           JOIN accounting.journal_lines l ON l.company_id = r.company_id AND l.id = r.line_id
           JOIN accounting.journal_entries e ON e.company_id = l.company_id AND e.id = l.entry_id
           LEFT JOIN finance.customer_documents d
                  ON d.company_id = e.company_id AND d.id = e.source_id
                 AND e.source_type IN ('customer_invoice', 'customer_credit_note')
           LEFT JOIN finance.supplier_invoices i
                  ON i.company_id = e.company_id AND i.id = e.source_id
                 AND e.source_type = 'supplier_invoice'
          WHERE r.company_id = $1 AND e.status = 'posted'
            AND l.partner_type IS NOT NULL AND l.partner_id IS NOT NULL
            AND (r.residual <> 0 OR COALESCE(r.residual_currency, 0) <> 0)
          ORDER BY COALESCE(l.due_date, e.entry_date), e.entry_date, e.number, l.line_no",
    )
    .bind(company_id)
    .fetch_all(&mut *conn)
    .await?;
    let items: Vec<Item> = rows
        .iter()
        .map(|r| Item {
            line_id: r.line_id,
            account_id: r.account_id,
            partner: (r.partner_type.clone(), r.partner_id),
            residual: r.residual,
            foreign: r.currency.clone().zip(r.residual_currency),
            reference: r.payment_reference.as_deref().map(reference::normalize),
            numbers: [Some(r.reference.clone()), r.invoice_number.clone()]
                .into_iter()
                .flatten()
                .collect(),
        })
        .collect();
    let mut days: Vec<NaiveDate> = open.iter().map(|l| l.booking_date).collect();
    days.sort();
    days.dedup();
    let rates: Vec<(String, NaiveDate, Decimal)> = sqlx::query_as(
        "SELECT DISTINCT ON (r.currency, d.day) r.currency::text, d.day, r.rate
           FROM unnest($2::date[]) AS d (day)
           JOIN core.exchange_rates r ON r.company_id = $1 AND r.rate_date <= d.day
          ORDER BY r.currency, d.day, r.rate_date DESC",
    )
    .bind(company_id)
    .bind(&days)
    .fetch_all(&mut *conn)
    .await?;
    let rates: HashMap<(String, NaiveDate), Decimal> = rates
        .into_iter()
        .map(|(currency, day, rate)| ((currency, day), rate))
        .collect();
    let registered = registered(&mut *conn, company_id, statement, &open).await?;
    let mut partners: HashMap<Uuid, Vec<Partner>> = HashMap::new();
    let entries: Vec<Uuid> = registered.iter().map(|r| r.entry_id).collect();
    let found: Vec<(Uuid, String, Uuid)> = sqlx::query_as(
        "SELECT DISTINCT entry_id, partner_type, partner_id FROM accounting.journal_lines
          WHERE company_id = $1 AND entry_id = ANY($2)
            AND partner_type IS NOT NULL AND partner_id IS NOT NULL",
    )
    .bind(company_id)
    .bind(&entries)
    .fetch_all(&mut *conn)
    .await?;
    for (entry, kind, id) in found {
        partners.entry(entry).or_default().push((kind, id));
    }
    let known: Vec<Registered> = registered
        .iter()
        .map(|r| Registered {
            ledger_line_id: r.ledger_line_id,
            date: r.entry_date,
            amount: r.amount,
            partners: partners.get(&r.entry_id).cloned().unwrap_or_default(),
        })
        .collect();
    let accounts = known_accounts(&mut *conn, company_id, &open).await?;
    let movements: Vec<Movement> = open.iter().map(|l| l.movement()).collect();
    let found = Matcher {
        currency,
        items: &items,
        registered: &known,
        accounts: &accounts,
        rates: &rates,
    }
    .propose(&movements);

    let by_line: HashMap<Uuid, &ItemRow> = rows.iter().map(|r| (r.line_id, r)).collect();
    let mut out = HashMap::new();
    for (line, proposal) in open.iter().zip(found) {
        let Some(p) = proposal else { continue };
        let parts = p
            .parts
            .into_iter()
            .map(|part| {
                let items = part.line_ids.iter().filter_map(|id| by_line.get(id));
                let documents = items
                    .clone()
                    .map(|i| {
                        [
                            i.invoice_number.as_deref(),
                            Some(&i.reference),
                            i.entry_number.as_deref(),
                        ]
                        .into_iter()
                        .flatten()
                        .find(|t| !t.is_empty())
                        .unwrap_or("")
                        .to_owned()
                    })
                    .collect();
                let partner_name = items
                    .clone()
                    .find_map(|i| i.partner_name.clone())
                    .unwrap_or_default();
                let (currency, amount_currency) = part.foreign.unzip();
                ProposedPart {
                    partner_type: part.partner.0,
                    partner_id: part.partner.1,
                    partner_name,
                    amount: part.amount,
                    currency,
                    amount_currency,
                    line_ids: part.line_ids,
                    documents,
                }
            })
            .collect();
        out.insert(
            line.id,
            BankLineProposal {
                // What may be a repetition is for a person to look at.
                confidence: if p.certain && line.possible_duplicate_date.is_none() {
                    "certain"
                } else {
                    "likely"
                },
                reason: p.reason.as_str(),
                parts,
                ledger_line_id: p.ledger_line_id,
                entry_number: registered
                    .iter()
                    .find(|r| Some(r.ledger_line_id) == p.ledger_line_id)
                    .and_then(|r| r.entry_number.clone()),
                payment_run: None,
            },
        );
    }
    runs(&mut *conn, company_id, statement, &open, &mut out).await?;
    Ok(out)
}

/// Proposes the payment run a payment executes: an exported run of this account with the amount of
/// the movement. It is certain when the bank gives the run's number back as the batch, and likely
/// when it is the only run of that amount. It goes before what the items propose, as a batch pays
/// many of them at once.
async fn runs(
    conn: &mut PgConnection,
    company_id: Uuid,
    statement: &BankStatement,
    open: &[&LineRow],
    out: &mut HashMap<Uuid, BankLineProposal>,
) -> AppResult<()> {
    for line in open.iter().filter(|l| l.amount < Decimal::ZERO) {
        let found = payment_runs::for_statement_line(
            &mut *conn,
            company_id,
            statement.bank_account_id,
            line.amount,
        )
        .await?;
        let named = |number: &str| {
            line.batch_reference == number
                || [&line.reference, &line.communication].iter().any(|t| {
                    t.split(|c: char| c.is_whitespace() || c == '/')
                        .any(|w| w == number)
                })
        };
        let chosen = match found.iter().find(|r| named(&r.number)) {
            Some(run) => Some((run, true)),
            None => match &found[..] {
                [run] => Some((run, false)),
                _ => None,
            },
        };
        let Some((run, certain)) = chosen else {
            continue;
        };
        out.insert(
            line.id,
            BankLineProposal {
                confidence: if certain && line.possible_duplicate_date.is_none() {
                    "certain"
                } else {
                    "likely"
                },
                reason: "payment_run",
                parts: Vec::new(),
                ledger_line_id: None,
                entry_number: None,
                payment_run: Some(ProposedRun {
                    id: run.id,
                    number: run.number.clone(),
                    execution_date: run.execution_date,
                    payment_count: run.payment_count,
                }),
            },
        );
    }
    Ok(())
}

/// Books a payment with the payment run it executes: the run's entry, dated as the movement,
/// credits the bank with the total and settles the invoices of each transfer.
async fn book_run(
    conn: &mut PgConnection,
    user: &CurrentUser,
    id: Uuid,
    run_id: Uuid,
) -> AppResult<()> {
    let company_id = user.company_id;
    let t = target(&mut *conn, company_id, id).await?;
    t.require_open()?;
    let account: Uuid = sqlx::query_scalar(
        "SELECT s.bank_account_id FROM finance.bank_statement_lines l
           JOIN finance.bank_statements s ON s.company_id = l.company_id AND s.id = l.statement_id
          WHERE l.company_id = $1 AND l.id = $2",
    )
    .bind(company_id)
    .bind(id)
    .fetch_one(&mut *conn)
    .await?;
    // A transfer taken out meanwhile would change the total: the run stays as it is until booked.
    let held = match payment_runs::hold(&mut *conn, company_id, run_id).await {
        Ok(()) => true,
        Err(AppError::NotFound(_)) => false,
        Err(e) => return Err(e),
    };
    let fits = held
        && payment_runs::for_statement_line(&mut *conn, company_id, account, t.amount)
            .await?
            .iter()
            .any(|r| r.id == run_id);
    if !fits {
        return Err(AppError::Conflict(
            "the payment run is not an exported run of this account with the amount of the \
             movement: look at it again"
                .into(),
        ));
    }
    let entry = payment_runs::execute(&mut *conn, user, run_id, t.booking_date).await?;
    // The bank line is the first of the run's entry.
    let bank_line: Uuid = sqlx::query_scalar(
        "SELECT id FROM accounting.journal_lines
          WHERE company_id = $1 AND entry_id = $2 ORDER BY line_no LIMIT 1",
    )
    .bind(company_id)
    .bind(entry)
    .fetch_one(&mut *conn)
    .await?;
    resolve(&mut *conn, user, id, "booked", bank_line).await?;
    audit::record(
        &mut *conn,
        user,
        "bank_statement_line",
        id,
        "booked",
        serde_json::json!({ "entry_id": entry, "payment_run_id": run_id,
                            "amount": t.amount.to_string() }),
    )
    .await?;
    Ok(())
}

/// The lines on the ledger account of the bank with the amount of one of the movements that are on
/// no statement: payments and entries somebody made by hand.
async fn registered(
    conn: &mut PgConnection,
    company_id: Uuid,
    statement: &BankStatement,
    lines: &[&LineRow],
) -> AppResult<Vec<RegisteredRow>> {
    let amounts: Vec<Decimal> = lines.iter().map(|l| l.amount).collect();
    let dates = || lines.iter().map(|l| l.booking_date);
    Ok(sqlx::query_as(
        "SELECT l.id AS ledger_line_id, e.id AS entry_id, e.number AS entry_number, e.entry_date,
                COALESCE(CASE WHEN l.currency = b.currency THEN l.amount_currency END,
                         l.debit - l.credit) AS amount
           FROM finance.bank_accounts b
           JOIN accounting.journals j ON j.company_id = b.company_id AND j.id = b.journal_id
           JOIN accounting.journal_lines l
                  ON l.company_id = b.company_id AND l.account_id = j.default_account_id
           JOIN accounting.journal_entries e ON e.company_id = l.company_id AND e.id = l.entry_id
          WHERE b.company_id = $1 AND b.id = $2 AND e.status = 'posted'
            AND e.entry_date BETWEEN $4::date - 31 AND $5::date + 31
            AND e.reversed_of IS NULL
            AND NOT accounting.is_reversed(e.company_id, e.id)
            AND NOT EXISTS (SELECT 1 FROM finance.bank_statement_lines x
                             WHERE x.company_id = l.company_id AND x.ledger_line_id = l.id)
            -- In the currency of the account: a line in dollars says nothing on one in euros.
            AND (l.currency = b.currency
                 OR (l.currency IS NULL AND b.currency = (SELECT currency FROM core.companies
                                                           WHERE id = b.company_id)))
            AND COALESCE(l.amount_currency, l.debit - l.credit) = ANY($3)
          ORDER BY e.entry_date, e.number, l.line_no",
    )
    .bind(company_id)
    .bind(statement.bank_account_id)
    .bind(&amounts)
    .bind(dates().min())
    .bind(dates().max())
    .fetch_all(conn)
    .await?)
}

/// The partners in the entries of earlier movements from the same accounts.
async fn known_accounts(
    conn: &mut PgConnection,
    company_id: Uuid,
    lines: &[&LineRow],
) -> AppResult<HashMap<String, Vec<Partner>>> {
    let accounts: Vec<&str> = lines
        .iter()
        .map(|l| l.counterparty_account.as_str())
        .filter(|a| !a.is_empty())
        .collect();
    let rows: Vec<(String, String, Uuid)> = sqlx::query_as(
        "SELECT DISTINCT x.counterparty_account, p.partner_type, p.partner_id
           FROM finance.bank_statement_lines x
           JOIN accounting.journal_lines g ON g.company_id = x.company_id AND g.id = x.ledger_line_id
           JOIN accounting.journal_lines p ON p.company_id = g.company_id AND p.entry_id = g.entry_id
          WHERE x.company_id = $1 AND x.counterparty_account = ANY($2)
            AND p.partner_type IS NOT NULL AND p.partner_id IS NOT NULL
            AND NOT accounting.is_reversed(g.company_id, g.entry_id)",
    )
    .bind(company_id)
    .bind(&accounts)
    .fetch_all(conn)
    .await?;
    let mut out: HashMap<String, Vec<Partner>> = HashMap::new();
    for (account, kind, id) in rows {
        out.entry(account).or_default().push((kind, id));
    }
    Ok(out)
}

async fn detail(
    conn: &mut PgConnection,
    company_id: Uuid,
    id: Uuid,
) -> AppResult<BankStatementDetail> {
    let statement = load_statement(&mut *conn, company_id, id).await?;
    let rows = load_lines(&mut *conn, company_id, id).await?;
    let mut proposals = proposals(&mut *conn, company_id, &statement, &rows).await?;
    let lines = rows
        .into_iter()
        .map(|r| {
            let proposal = proposals.remove(&r.id);
            r.into_line(proposal)
        })
        .collect();
    Ok(BankStatementDetail { statement, lines })
}

/// A statement with its movements and, for the open ones, what they probably are.
#[utoipa::path(get, path = "/accounting/bank-statements/{id}", tag = "accounting",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = BankStatementDetail), (status = 403, body = ErrorBody),
              (status = 404, body = ErrorBody)))]
async fn get_bank_statement(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<BankStatementDetail>> {
    user.require(Permission::AccountingRead)?;
    let mut conn = state.db.acquire().await?;
    Ok(Json(detail(&mut conn, user.company_id, id).await?))
}

// ---------------------------------------------------------------------------------------------
// Booking

/// A part of a movement: what a partner paid or was paid, or an amount on another account such
/// as bank costs.
#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct BankLinePart {
    /// In the currency of the account, positive for money received. The parts add up to the
    /// movement; a difference is a part of its own, of either sign.
    #[schema(value_type = String, example = "121.00")]
    pub amount: Decimal,
    /// The account of a part without a partner.
    pub account_id: Option<Uuid>,
    /// Analytic accounts of that account, at most one per dimension.
    #[serde(default)]
    pub analytics: Vec<Uuid>,
    #[serde(default)]
    pub label: String,
    /// customer | supplier
    pub partner_type: Option<String>,
    pub partner_id: Option<Uuid>,
    /// The open items the part settles; none leaves it open on the account of the partner.
    #[serde(default)]
    pub line_ids: Vec<Uuid>,
    /// An early-payment discount that settles the rest of those items, as a positive amount.
    #[serde(default)]
    #[schema(value_type = Option<String>, example = "2.42")]
    pub discount: Option<Decimal>,
    /// The currency of the items, when it is not that of an account in the company currency,
    /// and what the part settles in it, signed as `amount`. The rate the bank used follows.
    pub currency: Option<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>, example = "130.00")]
    pub amount_currency: Option<Decimal>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct BookBankLine {
    /// Empty with `payment_run_id`.
    #[serde(default)]
    pub parts: Vec<BankLinePart>,
    /// The payment run the payment executes, instead of parts: the run books its transfers.
    pub payment_run_id: Option<Uuid>,
}

/// A movement to book, with its account.
#[derive(FromRow)]
struct Target {
    statement_id: Uuid,
    journal_id: Uuid,
    currency: String,
    booking_date: NaiveDate,
    amount: Decimal,
    bank_reference: String,
    counterparty_name: String,
    reference: String,
    communication: String,
    resolution: Option<String>,
    entry_id: Option<Uuid>,
    reversed: bool,
}

/// Locks a movement and reads it.
async fn target(conn: &mut PgConnection, company_id: Uuid, id: Uuid) -> AppResult<Target> {
    sqlx::query(
        "SELECT 1 FROM finance.bank_statement_lines WHERE company_id = $1 AND id = $2 FOR UPDATE",
    )
    .bind(company_id)
    .bind(id)
    .execute(&mut *conn)
    .await?;
    sqlx::query_as(
        "SELECT l.statement_id, b.journal_id, b.currency::text AS currency, l.booking_date,
                l.amount, l.bank_reference, l.counterparty_name, l.reference, l.communication,
                l.resolution, g.entry_id,
                COALESCE(accounting.is_reversed(g.company_id, g.entry_id), false) AS reversed
           FROM finance.bank_statement_lines l
           JOIN finance.bank_statements s ON s.company_id = l.company_id AND s.id = l.statement_id
           JOIN finance.bank_accounts b ON b.company_id = s.company_id AND b.id = s.bank_account_id
           LEFT JOIN accounting.journal_lines g ON g.company_id = l.company_id AND g.id = l.ledger_line_id
          WHERE l.company_id = $1 AND l.id = $2",
    )
    .bind(company_id)
    .bind(id)
    .fetch_optional(conn)
    .await?
    .ok_or(AppError::NotFound("bank movement"))
}

impl Target {
    fn require_open(&self) -> AppResult<()> {
        if self.entry_id.is_some() && !self.reversed {
            return Err(AppError::Conflict(
                "the movement is booked already: undo that first".into(),
            ));
        }
        if self.amount.is_zero() {
            return Err(AppError::Validation(
                "a movement of nothing needs no entry".into(),
            ));
        }
        Ok(())
    }

    /// What the lines of the entry say.
    fn label(&self) -> String {
        let text = if self.communication.is_empty() {
            &self.reference
        } else {
            &self.communication
        };
        [self.counterparty_name.as_str(), text]
            .into_iter()
            .filter(|t| !t.is_empty())
            .collect::<Vec<_>>()
            .join(" · ")
            .chars()
            .take(200)
            .collect()
    }
}

fn money(value: Decimal) -> Decimal {
    value.round_dp_with_strategy(2, RoundingStrategy::MidpointAwayFromZero)
}

fn invalid(message: &str) -> AppError {
    AppError::Validation(message.into())
}

/// The account of the open items of a part, which must all be of its partner and on one account;
/// without items the account payments of the partner go to.
async fn partner_account(
    conn: &mut PgConnection,
    company_id: Uuid,
    partner: (&str, Uuid),
    line_ids: &[Uuid],
) -> AppResult<Uuid> {
    if line_ids.is_empty() {
        let role = if partner.0 == "customer" {
            "receivable"
        } else {
            "payable"
        };
        return accounting::account_for(conn, company_id, role, None).await;
    }
    let rows: Vec<(Uuid, Option<String>, Option<Uuid>)> = sqlx::query_as(
        "SELECT account_id, partner_type, partner_id FROM accounting.journal_lines
          WHERE company_id = $1 AND id = ANY($2)",
    )
    .bind(company_id)
    .bind(line_ids)
    .fetch_all(conn)
    .await?;
    let first = rows.first().ok_or(AppError::NotFound("open item"))?.0;
    let theirs = |r: &(Uuid, Option<String>, Option<Uuid>)| {
        r.1.as_deref() == Some(partner.0) && r.2 == Some(partner.1)
    };
    if !rows.iter().all(theirs) {
        return Err(invalid("the open items of a part are of its partner"));
    }
    if rows.iter().any(|r| r.0 != first) {
        return Err(invalid("the open items of a part are on one account"));
    }
    Ok(first)
}

/// The amounts of a part, checked.
fn check_part(part: &BankLinePart, same_currency: bool) -> AppResult<Decimal> {
    if part.amount.is_zero() || part.amount.normalize().scale() > 2 {
        return Err(invalid(
            "the amount of a part is not zero and has at most two decimals",
        ));
    }
    let discount = part.discount.unwrap_or_default();
    if discount < Decimal::ZERO || discount.normalize().scale() > 2 {
        return Err(invalid(
            "the discount is a positive amount with at most two decimals",
        ));
    }
    if part.partner_id.is_some() == part.account_id.is_some()
        || part.partner_id.is_some() != part.partner_type.is_some()
    {
        return Err(invalid("a part has either a partner or an account"));
    }
    if part.partner_id.is_none() && !(part.line_ids.is_empty() && discount.is_zero()) {
        return Err(invalid("only a part of a partner settles open items"));
    }
    if part.account_id.is_none() && !part.analytics.is_empty() {
        return Err(invalid("only a part on an account has analytic accounts"));
    }
    if !discount.is_zero() && part.line_ids.is_empty() {
        return Err(invalid(
            "a discount settles open items: choose the items the payment settles",
        ));
    }
    match (&part.currency, part.amount_currency) {
        (None, None) => {}
        (Some(_), Some(value)) => {
            if !same_currency || part.partner_id.is_none() || !discount.is_zero() {
                return Err(invalid(
                    "another currency is for open items paid on an account in the company currency, \
                     without a discount",
                ));
            }
            if value.is_zero()
                || value.normalize().scale() > 2
                || (value > Decimal::ZERO) != (part.amount > Decimal::ZERO)
            {
                return Err(invalid(
                    "the amount in the other currency has the sign of the amount and at most two \
                     decimals",
                ));
            }
        }
        _ => {
            return Err(invalid(
                "another currency needs the amount in it, and the other way round",
            ))
        }
    }
    Ok(discount)
}

/// One line of the entry: a debit when `amount` (in the currency of the bank account) is positive.
fn entry_line(
    account_id: Uuid,
    label: &str,
    amount: Decimal,
    rate: Decimal,
    currency: Option<&str>,
) -> LineInput {
    let company = money(amount * rate);
    LineInput {
        account_id,
        label: label.to_owned(),
        debit: company.max(Decimal::ZERO),
        credit: (-company).max(Decimal::ZERO),
        currency: currency.map(str::to_owned),
        amount_currency: currency.map(|_| amount),
        rate: currency.map(|_| rate),
        ..LineInput::default()
    }
}

/// Books a movement in the journal of its bank account and matches its parts with the open items
/// they settle, in the caller's transaction.
async fn book(
    conn: &mut PgConnection,
    user: &CurrentUser,
    id: Uuid,
    parts: &[BankLinePart],
) -> AppResult<()> {
    let company_id = user.company_id;
    let t = target(&mut *conn, company_id, id).await?;
    t.require_open()?;
    if parts.is_empty() || parts.len() > MAX_PARTS {
        return Err(AppError::Validation(format!(
            "a movement has 1 to {MAX_PARTS} parts"
        )));
    }
    let total: Decimal = parts.iter().map(|p| p.amount).sum();
    if total != t.amount {
        return Err(AppError::Validation(format!(
            "the parts add up to {total} and the movement is {}",
            t.amount
        )));
    }
    let bank_account = bank_ledger_account(&mut *conn, company_id, t.journal_id).await?;
    let company_currency = exchange_rates::company_currency(&mut *conn, company_id).await?;
    let foreign = t.currency != company_currency;
    let rate = exchange_rates::rate_on(&mut *conn, company_id, &t.currency, t.booking_date).await?;
    let currency = foreign.then_some(t.currency.as_str());
    let label = t.label();

    // Money received debits the bank and credits the rest.
    let mut lines = vec![entry_line(bank_account, &label, t.amount, rate, currency)];
    // Per part with items: the place of its line in the entry.
    let mut settles: Vec<(usize, &[Uuid])> = Vec::new();
    for part in parts {
        let discount = check_part(part, !foreign)?;
        let text = match part.label.trim() {
            "" => label.as_str(),
            own => own,
        };
        let (Some(partner_type), Some(partner_id)) = (&part.partner_type, part.partner_id) else {
            let account = part
                .account_id
                .ok_or_else(|| invalid("a part has no account"))?;
            lines.push(LineInput {
                analytics: part.analytics.clone(),
                ..entry_line(account, text, -part.amount, rate, currency)
            });
            continue;
        };
        check_partner_type(partner_type)?;
        partner_name(&mut *conn, user, partner_type, partner_id).await?;
        let sign = if part.amount > Decimal::ZERO {
            Decimal::ONE
        } else {
            -Decimal::ONE
        };
        if !discount.is_zero() {
            let open = selected_open(
                &mut *conn,
                user,
                &part.line_ids,
                &t.currency,
                &company_currency,
            )
            .await?;
            let most = sign * (open - part.amount);
            if discount > most {
                return Err(AppError::Validation(format!(
                    "the discount is more than the items leave open after the payment: at most {}",
                    most.max(Decimal::ZERO)
                )));
            }
            let role = if partner_type == "customer" {
                "discount_granted"
            } else {
                "discount_received"
            };
            let account = accounting::account_for(&mut *conn, company_id, role, None).await?;
            let amount = sign * discount;
            lines.push(entry_line(
                account,
                "Early-payment discount",
                amount,
                rate,
                currency,
            ));
        }
        let account = partner_account(
            &mut *conn,
            company_id,
            (partner_type, partner_id),
            &part.line_ids,
        )
        .await?;
        let mut line = entry_line(
            account,
            text,
            -(part.amount + sign * discount),
            rate,
            currency,
        );
        if let (Some(c), Some(value)) = (&part.currency, part.amount_currency) {
            let c = c.trim().to_uppercase();
            if c == company_currency {
                return Err(invalid("the other currency is that of the company"));
            }
            line.currency = Some(c);
            line.amount_currency = Some(-value);
            line.rate = Some((part.amount / value).round_dp(8));
        }
        line.partner_type = Some(partner_type.clone());
        line.partner_id = Some(partner_id);
        if !part.line_ids.is_empty() {
            settles.push((lines.len(), &part.line_ids));
        }
        lines.push(line);
    }
    balance(&mut lines)?;

    // An entry that was reversed keeps its source, so the next one has a purpose of its own.
    let earlier: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM accounting.journal_entries
          WHERE company_id = $1 AND source_type = $2 AND source_id = $3",
    )
    .bind(company_id)
    .bind(BANK_SOURCE)
    .bind(id)
    .fetch_one(&mut *conn)
    .await?;
    let entry = accounting::post_entry(
        &mut *conn,
        user,
        NewEntry {
            journal_id: t.journal_id,
            entry_date: t.booking_date,
            reference: t.bank_reference.clone(),
            memo: label.clone(),
            source: Some(Source {
                kind: BANK_SOURCE.into(),
                id,
                purpose: match earlier {
                    0 => String::new(),
                    n => format!("booking {}", n + 1),
                },
            }),
            lines,
        },
    )
    .await?;
    let mut own: Vec<(i32, Uuid)> = entry.lines.iter().map(|l| (l.line_no, l.id)).collect();
    own.sort();
    let line_at = |place: usize| {
        own.get(place)
            .map(|(_, id)| *id)
            .ok_or(AppError::NotFound("entry line"))
    };
    for (place, items) in settles {
        let mut ids = items.to_vec();
        ids.push(line_at(place)?);
        accounting::reconcile(&mut *conn, user, &ids).await?;
    }
    resolve(&mut *conn, user, id, "booked", line_at(0)?).await?;
    audit::record(
        &mut *conn,
        user,
        "bank_statement_line",
        id,
        "booked",
        serde_json::json!({ "entry_id": entry.id, "number": entry.number, "amount": t.amount.to_string() }),
    )
    .await?;
    Ok(())
}

/// Puts what the rate left of a cent on the last line, so the entry balances.
fn balance(lines: &mut [LineInput]) -> AppResult<()> {
    let rest: Decimal = lines.iter().map(|l| l.debit - l.credit).sum();
    if let Some(last) = lines.last_mut() {
        let amount = last.debit - last.credit - rest;
        last.debit = amount.max(Decimal::ZERO);
        last.credit = (-amount).max(Decimal::ZERO);
    }
    if lines.iter().any(|l| l.debit == l.credit) {
        return Err(invalid(
            "a part is worth nothing in the company currency: add it to another part",
        ));
    }
    Ok(())
}

async fn resolve(
    conn: &mut PgConnection,
    user: &CurrentUser,
    id: Uuid,
    resolution: &str,
    ledger_line_id: Uuid,
) -> AppResult<()> {
    sqlx::query(
        "UPDATE finance.bank_statement_lines
            SET resolution = $3, ledger_line_id = $4, resolved_by = $5, resolved_at = now(),
                duplicate_of = NULL, maybe_duplicate_of = NULL
          WHERE company_id = $1 AND id = $2",
    )
    .bind(user.company_id)
    .bind(id)
    .bind(resolution)
    .bind(ledger_line_id)
    .bind(user.user_id)
    .execute(conn)
    .await
    .map_err(|e| match AppError::from(e) {
        AppError::Conflict(_) => {
            AppError::Conflict("that payment is linked to another movement".into())
        }
        other => other,
    })?;
    Ok(())
}

/// Books a movement and matches it with the open items it settles.
#[utoipa::path(post, path = "/accounting/bank-lines/{id}/book", tag = "accounting",
    params(("id" = Uuid, Path)), request_body = BookBankLine,
    responses((status = 200, body = BankStatementDetail), (status = 403, body = ErrorBody),
              (status = 404, body = ErrorBody),
              (status = 409, body = ErrorBody, description = "Booked already, or a closed period"),
              (status = 422, body = ErrorBody)))]
async fn book_bank_line(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<BookBankLine>,
) -> AppResult<Json<BankStatementDetail>> {
    user.require(Permission::AccountingPost)?;
    let mut tx = state.db.begin().await?;
    let doubt = doubtful(&mut tx, user.company_id, id).await?;
    match input.payment_run_id {
        Some(run) if input.parts.is_empty() => book_run(&mut tx, &user, id, run).await?,
        Some(_) => return Err(invalid("a payment run is booked without parts")),
        None => book(&mut tx, &user, id, &input.parts).await?,
    }
    if let Some(statement) = doubt {
        mark_duplicates(&mut tx, user.company_id, statement).await?;
    }
    let out = detail_of_line(&mut tx, user.company_id, id).await?;
    tx.commit().await?;
    Ok(Json(out))
}

async fn detail_of_line(
    conn: &mut PgConnection,
    company_id: Uuid,
    id: Uuid,
) -> AppResult<BankStatementDetail> {
    let statement = target(&mut *conn, company_id, id).await?.statement_id;
    detail(conn, company_id, statement).await
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct LinkBankLine {
    /// A line with the same amount on the ledger account of the bank.
    pub ledger_line_id: Uuid,
}

/// A line of the ledger: its account, amount, currency, amount in that currency, and whether its
/// entry is a draft, a reversal or reversed.
type LedgerLine = (Uuid, Decimal, Option<String>, Option<Decimal>, bool);

/// Links a movement to a payment that is in the ledger already; nothing is booked.
#[utoipa::path(post, path = "/accounting/bank-lines/{id}/link", tag = "accounting",
    params(("id" = Uuid, Path)), request_body = LinkBankLine,
    responses((status = 200, body = BankStatementDetail), (status = 403, body = ErrorBody),
              (status = 404, body = ErrorBody), (status = 409, body = ErrorBody),
              (status = 422, body = ErrorBody)))]
async fn link_bank_line(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<LinkBankLine>,
) -> AppResult<Json<BankStatementDetail>> {
    user.require(Permission::AccountingPost)?;
    let mut tx = state.db.begin().await?;
    let doubt = doubtful(&mut tx, user.company_id, id).await?;
    let t = target(&mut tx, user.company_id, id).await?;
    t.require_open()?;
    let account = bank_ledger_account(&mut tx, user.company_id, t.journal_id).await?;
    let foreign = t.currency != exchange_rates::company_currency(&mut tx, user.company_id).await?;
    // The entry is locked, so it is not reversed at the same time.
    let line: Option<LedgerLine> = sqlx::query_as(
        "SELECT l.account_id, l.debit - l.credit, l.currency::text, l.amount_currency,
                e.status <> 'posted' OR e.reversed_of IS NOT NULL
                OR accounting.is_reversed(e.company_id, e.id)
           FROM accounting.journal_lines l
           JOIN accounting.journal_entries e ON e.company_id = l.company_id AND e.id = l.entry_id
          WHERE l.company_id = $1 AND l.id = $2 FOR UPDATE OF e",
    )
    .bind(user.company_id)
    .bind(input.ledger_line_id)
    .fetch_optional(&mut *tx)
    .await?;
    let (line_account, amount, currency, amount_currency, unusable) =
        line.ok_or(AppError::NotFound("journal line"))?;
    let same = if foreign {
        currency.as_deref() == Some(t.currency.as_str()) && amount_currency == Some(t.amount)
    } else {
        currency.is_none() && amount == t.amount
    };
    if unusable || line_account != account || !same {
        return Err(invalid(
            "a movement is linked to a posted line of the same amount on the account of the bank",
        ));
    }
    resolve(&mut tx, &user, id, "linked", input.ledger_line_id).await?;
    audit::record(
        &mut tx,
        &user,
        "bank_statement_line",
        id,
        "linked",
        serde_json::json!({ "ledger_line_id": input.ledger_line_id }),
    )
    .await?;
    if let Some(statement) = doubt {
        mark_duplicates(&mut tx, user.company_id, statement).await?;
    }
    let out = detail(&mut tx, user.company_id, t.statement_id).await?;
    tx.commit().await?;
    Ok(Json(out))
}

/// The statement of a movement that may be on another one too. What a person says of it tells
/// something of the others, so the account is locked, before the movement, as an import does.
async fn doubtful(
    conn: &mut PgConnection,
    company_id: Uuid,
    line_id: Uuid,
) -> AppResult<Option<Uuid>> {
    let statement: Option<Uuid> = sqlx::query_scalar(
        "SELECT s.id FROM finance.bank_statement_lines l
           JOIN finance.bank_statements s ON s.company_id = l.company_id AND s.id = l.statement_id
           JOIN finance.bank_accounts b ON b.company_id = s.company_id AND b.id = s.bank_account_id
          WHERE l.company_id = $1 AND l.id = $2 AND l.maybe_duplicate_of IS NOT NULL
            FOR UPDATE OF b",
    )
    .bind(company_id)
    .bind(line_id)
    .fetch_optional(conn)
    .await?;
    Ok(statement)
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct SameBankLine {
    /// `possible_duplicate_of` as it was looked at.
    pub duplicate_of: Uuid,
}

/// Says that a movement that may be on another statement too is the same one (audited). Nothing is
/// left to do for it.
#[utoipa::path(post, path = "/accounting/bank-lines/{id}/duplicate", tag = "accounting",
    params(("id" = Uuid, Path)), request_body = SameBankLine,
    responses((status = 200, body = BankStatementDetail), (status = 403, body = ErrorBody),
              (status = 404, body = ErrorBody),
              (status = 409, body = ErrorBody, description = "It is on no other statement, or booked")))]
async fn mark_bank_line_duplicate(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<SameBankLine>,
) -> AppResult<Json<BankStatementDetail>> {
    user.require(Permission::AccountingPost)?;
    let mut tx = state.db.begin().await?;
    doubtful(&mut tx, user.company_id, id).await?;
    let t = target(&mut tx, user.company_id, id).await?;
    t.require_open()?;
    let twin: Option<Uuid> = sqlx::query_scalar(
        "UPDATE finance.bank_statement_lines
            SET duplicate_of = maybe_duplicate_of, maybe_duplicate_of = NULL,
                resolution = NULL, ledger_line_id = NULL, resolved_by = NULL, resolved_at = NULL
          WHERE company_id = $1 AND id = $2 AND maybe_duplicate_of = $3
          RETURNING duplicate_of",
    )
    .bind(user.company_id)
    .bind(id)
    .bind(input.duplicate_of)
    .fetch_optional(&mut *tx)
    .await?;
    let twin = twin.ok_or_else(|| {
        AppError::Conflict(
            "the movement is not in doubt with that one any more: look at it again".into(),
        )
    })?;
    mark_duplicates(&mut tx, user.company_id, t.statement_id).await?;
    audit::record(
        &mut tx,
        &user,
        "bank_statement_line",
        id,
        "marked_duplicate",
        serde_json::json!({ "duplicate_of": twin }),
    )
    .await?;
    let out = detail(&mut tx, user.company_id, t.statement_id).await?;
    tx.commit().await?;
    Ok(Json(out))
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct UndoBankLine {
    /// The entry the movement is booked or linked to, as it was looked at.
    pub entry_id: Uuid,
}

/// Opens a movement again: its entry is reversed after its matches are undone, and a linked payment
/// is only let go.
#[utoipa::path(post, path = "/accounting/bank-lines/{id}/undo", tag = "accounting",
    params(("id" = Uuid, Path)), request_body = UndoBankLine,
    responses((status = 200, body = BankStatementDetail), (status = 403, body = ErrorBody),
              (status = 404, body = ErrorBody),
              (status = 409, body = ErrorBody, description = "Not booked, or a closed period")))]
async fn undo_bank_line(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<UndoBankLine>,
) -> AppResult<Json<BankStatementDetail>> {
    user.require(Permission::AccountingPost)?;
    let mut tx = state.db.begin().await?;
    let t = target(&mut tx, user.company_id, id).await?;
    let Some(entry_id) = t.entry_id else {
        return Err(AppError::Conflict("the movement is not booked".into()));
    };
    if entry_id != input.entry_id {
        return Err(AppError::Conflict(
            "somebody booked or linked the movement anew: look at it again".into(),
        ));
    }
    if t.resolution.as_deref() == Some("booked") {
        if !t.reversed {
            reverse_booking(&mut tx, &user, entry_id).await?;
        }
        // A payment run that the movement executed is in payment again, also when its entry was
        // reversed in the ledger meanwhile.
        payment_runs::unexecute(&mut tx, &user, entry_id).await?;
    }
    sqlx::query(
        "UPDATE finance.bank_statement_lines
            SET resolution = NULL, ledger_line_id = NULL, resolved_by = NULL, resolved_at = NULL
          WHERE company_id = $1 AND id = $2",
    )
    .bind(user.company_id)
    .bind(id)
    .execute(&mut *tx)
    .await?;
    audit::record(
        &mut tx,
        &user,
        "bank_statement_line",
        id,
        "undone",
        serde_json::json!({ "entry_id": entry_id, "resolution": t.resolution }),
    )
    .await?;
    let out = detail(&mut tx, user.company_id, t.statement_id).await?;
    tx.commit().await?;
    Ok(Json(out))
}

/// Reverses the entry of a movement after its matches are undone. When its reversal was reversed in
/// the ledger, the last entry of that chain is the one in force.
pub(crate) async fn reverse_booking(
    conn: &mut PgConnection,
    user: &CurrentUser,
    entry: Uuid,
) -> AppResult<()> {
    let chain: Vec<Uuid> = sqlx::query_scalar(
        "WITH RECURSIVE chain (id, n) AS (
             SELECT $2::uuid, 0
             UNION ALL
             SELECT v.id, c.n + 1 FROM chain c
               JOIN accounting.journal_entries v ON v.company_id = $1 AND v.reversed_of = c.id)
         SELECT id FROM chain ORDER BY n",
    )
    .bind(user.company_id)
    .bind(entry)
    .fetch_all(&mut *conn)
    .await?;
    let matches: Vec<Uuid> = sqlx::query_scalar(
        "SELECT DISTINCT r.reconciliation_id FROM accounting.reconciliation_lines r
           JOIN accounting.journal_lines l ON l.company_id = r.company_id AND l.id = r.line_id
          WHERE r.company_id = $1 AND l.entry_id = ANY($2) ORDER BY 1",
    )
    .bind(user.company_id)
    .bind(&chain)
    .fetch_all(&mut *conn)
    .await?;
    for r in matches {
        accounting::reconcile::unreconcile(&mut *conn, user, r).await?;
    }
    // Every entry but the last goes with its reversal.
    for [entry, reversal] in chain.as_chunks::<2>().0 {
        accounting::reconcile::reconcile_reversal(&mut *conn, user, *entry, *reversal).await?;
    }
    if let Some(last) = chain.last() {
        accounting::posting::reverse_entry(&mut *conn, user, *last, None, None).await?;
    }
    Ok(())
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct ConfirmBankStatement {
    /// The certain movements that were looked at.
    pub lines: Vec<ConfirmedLine>,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct ConfirmedLine {
    pub id: Uuid,
    /// The open items of its proposal, of every part.
    pub line_ids: Vec<Uuid>,
    /// The payment run of its proposal, when it proposes one.
    #[serde(default)]
    pub payment_run_id: Option<Uuid>,
}

/// Books the certain proposals that a person looked at, all or none; other movements stay as they
/// are. When one of them is not certain any more, or for other items, nothing is booked.
#[utoipa::path(post, path = "/accounting/bank-statements/{id}/confirm", tag = "accounting",
    params(("id" = Uuid, Path)), request_body = ConfirmBankStatement,
    responses((status = 200, body = BankStatementDetail), (status = 403, body = ErrorBody),
              (status = 404, body = ErrorBody),
              (status = 409, body = ErrorBody, description = "A closed period, or a proposal that changed"),
              (status = 422, body = ErrorBody)))]
async fn confirm_bank_statement(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<ConfirmBankStatement>,
) -> AppResult<Json<BankStatementDetail>> {
    user.require(Permission::AccountingPost)?;
    let mut tx = state.db.begin().await?;
    lock_lines(&mut tx, user.company_id, id).await?;
    let mut items: Vec<Uuid> = input
        .lines
        .iter()
        .flat_map(|l| l.line_ids.clone())
        .collect();
    items.sort();
    // Somebody may be matching the same items: wait, and look at what is still open.
    sqlx::query(
        "SELECT 1 FROM accounting.journal_lines
          WHERE company_id = $1 AND id = ANY($2) ORDER BY id FOR UPDATE",
    )
    .bind(user.company_id)
    .bind(&items)
    .execute(&mut *tx)
    .await?;
    let now = detail(&mut tx, user.company_id, id).await?;
    let mut seen = HashSet::new();
    for line in &input.lines {
        let wanted: HashSet<Uuid> = line.line_ids.iter().copied().collect();
        let proposal = certain(&now)
            .find(|(id, p)| {
                let items = p.parts.iter().flat_map(|p| p.line_ids.iter().copied());
                *id == line.id
                    && items.collect::<HashSet<_>>() == wanted
                    && p.payment_run.as_ref().map(|r| r.id) == line.payment_run_id
            })
            .filter(|_| seen.insert(line.id))
            .map(|(_, p)| p)
            .ok_or_else(|| {
                AppError::Conflict(
                    "a movement changed since you looked at it: nothing is booked, look again"
                        .into(),
                )
            })?;
        if let Some(run) = &proposal.payment_run {
            book_run(&mut tx, &user, line.id, run.id).await?;
            continue;
        }
        let parts: Vec<BankLinePart> = proposal
            .parts
            .iter()
            .map(|p| BankLinePart {
                amount: p.amount,
                account_id: None,
                analytics: Vec::new(),
                label: String::new(),
                partner_type: Some(p.partner_type.clone()),
                partner_id: Some(p.partner_id),
                line_ids: p.line_ids.clone(),
                discount: None,
                currency: p.currency.clone(),
                amount_currency: p.amount_currency,
            })
            .collect();
        book(&mut tx, &user, line.id, &parts).await?;
    }
    let out = detail(&mut tx, user.company_id, id).await?;
    tx.commit().await?;
    Ok(Json(out))
}

fn certain(d: &BankStatementDetail) -> impl Iterator<Item = (Uuid, &BankLineProposal)> {
    d.lines
        .iter()
        .filter_map(|l| Some((l.id, l.proposal.as_ref()?)))
        .filter(|(_, p)| p.confidence == "certain")
}
