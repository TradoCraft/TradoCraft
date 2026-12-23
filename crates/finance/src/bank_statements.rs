//! Bank statements (ADR 0135, phase L3): CAMT.053 and CODA files imported into a bank journal,
//! one row per movement. A movement is booked by an entry in the journal against the bank
//! account: against a partner's receivable or payable, reconciled with the open items it settles,
//! or against another account (bank fees, interest); or linked to a payment registered by hand,
//! booking nothing. Nothing is booked on import: a movement whose amount and reference single out
//! one open item has a certain proposal, and confirming the statement books those. Undoing a
//! booking reverses its entry.

use std::collections::HashMap;

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::Json;
use base64::Engine as _;
use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::{Acquire, FromRow, PgConnection};
use tradocraft_accounting as accounting;
use tradocraft_accounting::{NewEntry, Source};
use tradocraft_core::{
    audit, exchange_rates, AppError, AppResult, AppState, CurrentUser, Permission,
};
use utoipa::{IntoParams, ToSchema};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use uuid::Uuid;

use crate::ledger::{to_lines, Leg};
use crate::payment_runs::{self, PaymentRunSummary};
use crate::payments::{check_partner_type, list_open_items, partner_name, OpenItem};
use crate::{bank, bank_accounts};

type ErrorBody = tradocraft_core::error::ErrorBody;

/// The source kind of the entry that books a movement.
const SOURCE: &str = "bank_statement_line";

/// The largest file read (CAMT.053 files of a busy account run to a few megabytes).
const MAX_FILE: usize = 20 * 1024 * 1024;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(list_statements, import_statements))
        .routes(routes!(get_statement, delete_statement))
        .routes(routes!(line_suggestions))
        .routes(routes!(confirm_statement))
        .routes(routes!(reconcile_line))
        .routes(routes!(undo_line))
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ImportInput {
    #[serde(default)]
    pub file_name: String,
    /// The file, base64-encoded: a CAMT.053 XML file or a CODA file.
    pub content_base64: String,
}

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct StatementSummary {
    pub id: Uuid,
    pub journal_id: Uuid,
    pub journal_code: String,
    /// camt053 | coda
    pub format: String,
    pub reference: String,
    pub account: String,
    pub currency: String,
    #[schema(value_type = String, format = Date)]
    pub statement_date: NaiveDate,
    #[schema(value_type = String)]
    pub opening_balance: Decimal,
    #[schema(value_type = String)]
    pub closing_balance: Decimal,
    pub file_name: String,
    pub imported_at: DateTime<Utc>,
    pub line_count: i64,
    /// Movements not booked yet.
    pub open_count: i64,
}

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct StatementLine {
    pub id: Uuid,
    pub statement_id: Uuid,
    pub seq: i32,
    #[schema(value_type = String, format = Date)]
    pub booking_date: NaiveDate,
    #[schema(value_type = Option<String>, format = Date)]
    pub value_date: Option<NaiveDate>,
    /// Positive is money in.
    #[schema(value_type = String)]
    pub amount: Decimal,
    pub counterparty_name: String,
    pub counterparty_account: String,
    pub structured_reference: String,
    pub communication: String,
    pub bank_reference: String,
    /// The payment information id of a batch booked as one amount, such as a payment run.
    pub batch_reference: String,
    /// The entry that books the movement; none while it is open.
    pub entry_id: Option<Uuid>,
    pub entry_number: Option<String>,
    /// The entry is a payment registered by hand that the movement was linked to.
    pub linked: bool,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct StatementDetail {
    #[serde(flatten)]
    pub summary: StatementSummary,
    pub lines: Vec<StatementLine>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ImportResult {
    /// The statements imported.
    pub statements: Vec<StatementSummary>,
    /// References of statements the journal already had, left out.
    pub skipped: Vec<String>,
    /// What deserves a look: a gap between statements.
    pub warnings: Vec<String>,
    /// Movements with a certain proposal, booked when the statement's proposals are confirmed.
    pub certain: i64,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ConfirmResult {
    /// Movements booked.
    pub booked: i64,
    /// Movements whose booking failed (a closed period, for one).
    pub warnings: Vec<String>,
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct StatementParams {
    pub journal_id: Option<Uuid>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct StatementPage {
    pub items: Vec<StatementSummary>,
    pub total: i64,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct BookLineInput {
    /// customer | supplier: books the movement against the partner's receivable or payable.
    pub partner_type: Option<String>,
    pub partner_id: Option<Uuid>,
    /// Open items of the partner that the movement settles, in full or in part.
    #[serde(default)]
    pub line_ids: Vec<Uuid>,
    /// Instead of a partner: the account that takes the movement (bank fees, interest).
    pub account_id: Option<Uuid>,
    /// The label of the entry lines; the movement's communication when left out.
    pub label: Option<String>,
    /// Instead of booking: a payment registered by hand in the statement's journal that is this
    /// movement. It is linked, and nothing is booked.
    pub entry_id: Option<Uuid>,
    /// Instead of booking against items: an exported payment run of the statement's bank account
    /// whose total the movement paid. The run is executed on the movement's booking date.
    pub payment_run_id: Option<Uuid>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct LineSuggestion {
    #[serde(flatten)]
    pub item: OpenItem,
    /// What points at the item: reference, amount, name.
    pub reasons: Vec<String>,
    /// The only item that both the reference and the amount point at: confirming the statement's
    /// proposals books the movement against it.
    pub certain: bool,
}

/// A payment registered by hand in the statement's journal, of the movement's amount, that no
/// movement is linked to yet.
#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct RegisteredPayment {
    pub entry_id: Uuid,
    pub entry_number: Option<String>,
    #[schema(value_type = String, format = Date)]
    pub entry_date: NaiveDate,
    pub reference: String,
    pub memo: String,
}

/// A payment run a movement may have paid.
#[derive(Debug, Serialize, ToSchema)]
pub struct RunSuggestion {
    #[serde(flatten)]
    pub run: PaymentRunSummary,
    /// The movement names the run as its batch: confirming the statement's proposals executes it.
    pub certain: bool,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct LineSuggestions {
    /// Open items, best first.
    pub items: Vec<LineSuggestion>,
    /// Payments registered by hand that may be this movement, nearest date first.
    pub payments: Vec<RegisteredPayment>,
    /// Exported payment runs of the account with the movement's total.
    pub runs: Vec<RunSuggestion>,
}

/// The statements of a journal (or all), newest first.
#[utoipa::path(get, path = "/accounting/bank-statements", tag = "accounting",
    params(StatementParams),
    responses((status = 200, body = StatementPage), (status = 403, body = ErrorBody)))]
async fn list_statements(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(p): Query<StatementParams>,
) -> AppResult<Json<StatementPage>> {
    user.require(Permission::AccountingRead)?;
    let mut conn = state.db.acquire().await?;
    let total: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM accounting.bank_statements
          WHERE company_id = $1 AND ($2::uuid IS NULL OR journal_id = $2)",
    )
    .bind(user.company_id)
    .bind(p.journal_id)
    .fetch_one(&mut *conn)
    .await?;
    let items = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{SUMMARY} WHERE s.company_id = $1 AND ($2::uuid IS NULL OR s.journal_id = $2)
          ORDER BY s.statement_date DESC, s.imported_at DESC, s.id DESC LIMIT $3 OFFSET $4"
    )))
    .bind(user.company_id)
    .bind(p.journal_id)
    .bind(p.limit.unwrap_or(50).clamp(1, 200))
    .bind(p.offset.unwrap_or(0).max(0))
    .fetch_all(&mut *conn)
    .await?;
    Ok(Json(StatementPage { items, total }))
}

const SUMMARY: &str = "SELECT s.id, s.journal_id, j.code AS journal_code, s.format, s.reference,
        s.account, s.currency::text AS currency, s.statement_date, s.opening_balance,
        s.closing_balance, s.file_name, s.imported_at,
        (SELECT count(*) FROM accounting.bank_statement_lines l
          WHERE l.company_id = s.company_id AND l.statement_id = s.id) AS line_count,
        (SELECT count(*) FROM accounting.bank_statement_lines l
          WHERE l.company_id = s.company_id AND l.statement_id = s.id
            AND l.entry_id IS NULL) AS open_count
   FROM accounting.bank_statements s
   JOIN accounting.journals j ON j.company_id = s.company_id AND j.id = s.journal_id";

async fn load_summary(
    conn: &mut PgConnection,
    company_id: Uuid,
    id: Uuid,
) -> AppResult<StatementSummary> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{SUMMARY} WHERE s.company_id = $1 AND s.id = $2"
    )))
    .bind(company_id)
    .bind(id)
    .fetch_optional(conn)
    .await?
    .ok_or(AppError::NotFound("bank statement"))
}

const LINE: &str = "SELECT l.id, l.statement_id, l.seq, l.booking_date, l.value_date, l.amount,
        l.counterparty_name, l.counterparty_account, l.structured_reference, l.communication,
        l.bank_reference, l.batch_reference, l.entry_id, e.number AS entry_number, l.linked
   FROM accounting.bank_statement_lines l
   LEFT JOIN accounting.journal_entries e ON e.company_id = l.company_id AND e.id = l.entry_id";

async fn load(conn: &mut PgConnection, company_id: Uuid, id: Uuid) -> AppResult<StatementDetail> {
    let summary = load_summary(&mut *conn, company_id, id).await?;
    let lines = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{LINE} WHERE l.company_id = $1 AND l.statement_id = $2 ORDER BY l.seq"
    )))
    .bind(company_id)
    .bind(id)
    .fetch_all(&mut *conn)
    .await?;
    Ok(StatementDetail { summary, lines })
}

async fn load_line(
    conn: &mut PgConnection,
    company_id: Uuid,
    id: Uuid,
) -> AppResult<StatementLine> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{LINE} WHERE l.company_id = $1 AND l.id = $2"
    )))
    .bind(company_id)
    .bind(id)
    .fetch_optional(conn)
    .await?
    .ok_or(AppError::NotFound("bank statement line"))
}

/// A statement with its movements.
#[utoipa::path(get, path = "/accounting/bank-statements/{id}", tag = "accounting",
    params(("id" = Uuid, Path, description = "Bank statement ID")),
    responses((status = 200, body = StatementDetail), (status = 403, body = ErrorBody),
              (status = 404, body = ErrorBody)))]
async fn get_statement(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<StatementDetail>> {
    user.require(Permission::AccountingRead)?;
    let mut conn = state.db.acquire().await?;
    Ok(Json(load(&mut conn, user.company_id, id).await?))
}

/// The file as text: UTF-8, or Latin-1 (older CODA files).
fn decode(content_base64: &str) -> AppResult<String> {
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(content_base64.trim())
        .map_err(|_| AppError::Validation("the file is not valid base64".into()))?;
    if bytes.len() > MAX_FILE {
        return Err(AppError::Validation("the file is larger than 20 MB".into()));
    }
    Ok(match String::from_utf8(bytes) {
        Ok(s) => s,
        Err(e) => e.into_bytes().into_iter().map(char::from).collect(),
    })
}

/// Imports the statements of a CAMT.053 or CODA file. Statements the journal already has are
/// left out. Nothing is booked: the result counts the movements with a certain proposal.
pub async fn import(
    conn: &mut PgConnection,
    user: &CurrentUser,
    input: ImportInput,
) -> AppResult<ImportResult> {
    let content = decode(&input.content_base64)?;
    let statements = bank::read(&content).map_err(AppError::Validation)?;
    let mut result = ImportResult {
        statements: vec![],
        skipped: vec![],
        warnings: vec![],
        certain: 0,
    };
    let file_name = input.file_name.trim().chars().take(255).collect::<String>();
    let mut imported = Vec::new();
    for s in statements {
        let (bank_account_id, journal_id, iban) =
            bank_accounts::for_statement(&mut *conn, user.company_id, &s.account, &s.currency)
                .await?;
        // Under the journal's lock, so two imports of one file do not both take a statement.
        sqlx::query(
            "SELECT 1 FROM accounting.journals WHERE company_id = $1 AND id = $2 FOR UPDATE",
        )
        .bind(user.company_id)
        .bind(journal_id)
        .execute(&mut *conn)
        .await?;
        let exists: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM accounting.bank_statements
                             WHERE company_id = $1 AND journal_id = $2 AND reference = $3)",
        )
        .bind(user.company_id)
        .bind(journal_id)
        .bind(&s.reference)
        .fetch_one(&mut *conn)
        .await?;
        if exists {
            result.skipped.push(s.reference.clone());
            continue;
        }
        let previous: Option<(String, Decimal)> = sqlx::query_as(
            "SELECT reference, closing_balance FROM accounting.bank_statements
              WHERE company_id = $1 AND journal_id = $2
              ORDER BY statement_date DESC, imported_at DESC LIMIT 1",
        )
        .bind(user.company_id)
        .bind(journal_id)
        .fetch_optional(&mut *conn)
        .await?;
        if let Some((reference, closing)) = previous
            && closing != s.opening_balance
        {
            result.warnings.push(format!(
                "statement {} opens at {} but statement {reference} closed at {closing}: a statement may be missing",
                s.reference, s.opening_balance
            ));
        }
        let id = Uuid::now_v7();
        sqlx::query(
            "INSERT INTO accounting.bank_statements
                (id, company_id, journal_id, bank_account_id, format, reference, account, currency,
                 statement_date, opening_balance, closing_balance, file_name, imported_by)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13)",
        )
        .bind(id)
        .bind(user.company_id)
        .bind(journal_id)
        .bind(bank_account_id)
        .bind(s.format)
        .bind(&s.reference)
        .bind(&iban)
        .bind(&s.currency)
        .bind(s.date)
        .bind(s.opening_balance)
        .bind(s.closing_balance)
        .bind(&file_name)
        .bind(user.user_id)
        .execute(&mut *conn)
        .await?;
        for (i, l) in s.lines.iter().enumerate() {
            sqlx::query(
                "INSERT INTO accounting.bank_statement_lines
                    (id, company_id, statement_id, seq, booking_date, value_date, amount,
                     counterparty_name, counterparty_account, structured_reference, communication,
                     bank_reference, batch_reference)
                 VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13)",
            )
            .bind(Uuid::now_v7())
            .bind(user.company_id)
            .bind(id)
            .bind(i as i32 + 1)
            .bind(l.booking_date.unwrap_or(s.date))
            .bind(l.value_date)
            .bind(l.amount)
            .bind(&l.counterparty_name)
            .bind(&l.counterparty_account)
            .bind(&l.structured_reference)
            .bind(&l.communication)
            .bind(&l.bank_reference)
            .bind(&l.batch_reference)
            .execute(&mut *conn)
            .await?;
        }
        audit::record(
            &mut *conn,
            user,
            "bank_statement",
            id,
            "imported",
            serde_json::json!({
                "journal_id": journal_id,
                "format": s.format,
                "reference": s.reference,
                "account": iban,
                "lines": s.lines.len(),
                "closing_balance": s.closing_balance.to_string(),
            }),
        )
        .await?;
        imported.push(id);
    }
    for &id in &imported {
        let pool = Pool::load(&mut *conn, user.company_id, id).await?;
        for line in open_lines(&mut *conn, user.company_id, id).await? {
            let run = runs_of(&mut *conn, user.company_id, &line).await?;
            if run.iter().any(|r| r.certain) || pool.certain(&line).is_some() {
                result.certain += 1;
            }
        }
    }
    for id in imported {
        result
            .statements
            .push(load_summary(&mut *conn, user.company_id, id).await?);
    }
    Ok(result)
}

/// Imports the statements of a CAMT.053 or CODA file, each into the bank journal of the bank
/// account its IBAN names.
#[utoipa::path(post, path = "/accounting/bank-statements", tag = "accounting",
    request_body = ImportInput,
    responses((status = 201, body = ImportResult), (status = 403, body = ErrorBody),
              (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
async fn import_statements(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(input): Json<ImportInput>,
) -> AppResult<(StatusCode, Json<ImportResult>)> {
    user.require(Permission::AccountingPost)?;
    let mut tx = state.db.begin().await?;
    let result = import(&mut tx, &user, input).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(result)))
}

/// Deletes a statement none of whose movements is booked.
#[utoipa::path(delete, path = "/accounting/bank-statements/{id}", tag = "accounting",
    params(("id" = Uuid, Path, description = "Bank statement ID")),
    responses((status = 204), (status = 403, body = ErrorBody), (status = 404, body = ErrorBody),
              (status = 409, body = ErrorBody)))]
async fn delete_statement(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> AppResult<StatusCode> {
    user.require(Permission::AccountingPost)?;
    let mut tx = state.db.begin().await?;
    let s = load_summary(&mut tx, user.company_id, id).await?;
    let booked: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM accounting.bank_statement_lines
          WHERE company_id = $1 AND statement_id = $2 AND entry_id IS NOT NULL",
    )
    .bind(user.company_id)
    .bind(id)
    .fetch_one(&mut *tx)
    .await?;
    if booked > 0 {
        return Err(AppError::Conflict(format!(
            "statement {} has {booked} booked movements: undo them first",
            s.reference
        )));
    }
    sqlx::query("DELETE FROM accounting.bank_statements WHERE company_id = $1 AND id = $2")
        .bind(user.company_id)
        .bind(id)
        .execute(&mut *tx)
        .await?;
    audit::record(
        &mut tx,
        &user,
        "bank_statement",
        id,
        "deleted",
        serde_json::json!({ "reference": s.reference, "journal_id": s.journal_id }),
    )
    .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Upper-case letters and digits only.
fn normalized(s: &str) -> String {
    s.chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|c| c.to_ascii_uppercase())
        .collect()
}

/// The currency of a line's statement.
async fn statement_currency(
    conn: &mut PgConnection,
    company_id: Uuid,
    statement_id: Uuid,
) -> AppResult<String> {
    Ok(sqlx::query_scalar(
        "SELECT currency::text FROM accounting.bank_statements WHERE company_id = $1 AND id = $2",
    )
    .bind(company_id)
    .bind(statement_id)
    .fetch_one(conn)
    .await?)
}

/// The open movements of a statement.
async fn open_lines(
    conn: &mut PgConnection,
    company_id: Uuid,
    statement_id: Uuid,
) -> AppResult<Vec<StatementLine>> {
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{LINE} WHERE l.company_id = $1 AND l.statement_id = $2 AND l.entry_id IS NULL
          ORDER BY l.seq"
    )))
    .bind(company_id)
    .bind(statement_id)
    .fetch_all(conn)
    .await?)
}

/// What the movements of a statement are matched with: the partners' open items, and the
/// payment reference of the customer invoices among them.
struct Pool {
    currency: String,
    company_currency: String,
    items: Vec<OpenItem>,
    /// Normalized payment references by open item line.
    references: HashMap<Uuid, String>,
}

impl Pool {
    async fn load(
        conn: &mut PgConnection,
        company_id: Uuid,
        statement_id: Uuid,
    ) -> AppResult<Self> {
        let currency = statement_currency(&mut *conn, company_id, statement_id).await?;
        let company_currency = exchange_rates::company_currency(&mut *conn, company_id).await?;
        let items: Vec<OpenItem> = list_open_items(&mut *conn, company_id, None, None, None)
            .await?
            .into_iter()
            .filter(|i| i.partner_id.is_some())
            .collect();
        let documents: Vec<Uuid> = items
            .iter()
            .filter(|i| i.source_type.as_deref() == Some("customer_invoice"))
            .filter_map(|i| i.source_id)
            .collect();
        let found: Vec<(Uuid, String)> = sqlx::query_as(
            "SELECT id, payment_reference FROM finance.customer_documents
              WHERE company_id = $1 AND id = ANY($2) AND payment_reference IS NOT NULL",
        )
        .bind(company_id)
        .bind(&documents)
        .fetch_all(&mut *conn)
        .await?;
        let by_document: HashMap<Uuid, String> = found
            .into_iter()
            .map(|(id, r)| (id, normalized(&r)))
            .collect();
        let references = items
            .iter()
            .filter_map(|i| Some((i.line_id, by_document.get(&i.source_id?)?.clone())))
            .collect();
        Ok(Pool {
            currency,
            company_currency,
            items,
            references,
        })
    }

    /// What an item leaves open in the statement's currency, signed as the movement that
    /// settles it would be: a receivable (a debit) is settled by money in.
    fn open_in(&self, item: &OpenItem) -> Option<Decimal> {
        if self.currency == self.company_currency {
            Some(item.residual)
        } else if item.currency.as_deref() == Some(self.currency.as_str()) {
            item.residual_currency
        } else {
            None
        }
    }

    /// Whether the movement's communication or structured reference names the item: the
    /// payment reference of its invoice, its entry's reference (the document number) or its
    /// label (the supplier's invoice number).
    fn names(&self, line: &StatementLine, item: &OpenItem) -> bool {
        let text = format!(
            "{} {}",
            normalized(&line.communication),
            normalized(&line.structured_reference)
        );
        [&item.reference, &item.label]
            .into_iter()
            .map(|k| normalized(k))
            .chain(self.references.get(&item.line_id).cloned())
            .any(|k| k.len() >= 4 && text.contains(&k))
    }

    /// Open items that a movement may settle, with what points at each, best first. The only
    /// one that both the reference and the amount point at is certain.
    fn candidates(&self, line: &StatementLine) -> Vec<LineSuggestion> {
        let name = normalized(&line.counterparty_name);
        let mut out: Vec<LineSuggestion> = self
            .items
            .iter()
            .filter_map(|item| {
                let open = self.open_in(item)?;
                // Money in settles what is owed to the company, money out what it owes.
                if open.is_zero() || open.is_sign_positive() != line.amount.is_sign_positive() {
                    return None;
                }
                let mut reasons = vec![];
                if self.names(line, item) {
                    reasons.push("reference".to_string());
                }
                if open == line.amount {
                    reasons.push("amount".to_string());
                }
                let partner = normalized(item.partner_name.as_deref().unwrap_or_default());
                if partner.len() >= 3
                    && name.len() >= 3
                    && (name.contains(&partner) || partner.contains(&name))
                {
                    reasons.push("name".to_string());
                }
                (!reasons.is_empty()).then(|| LineSuggestion {
                    item: item.clone(),
                    reasons,
                    certain: false,
                })
            })
            .collect();
        let weight = |s: &LineSuggestion| {
            s.reasons
                .iter()
                .map(|r| match r.as_str() {
                    "reference" => 4,
                    "amount" => 2,
                    _ => 1,
                })
                .sum::<i32>()
        };
        out.sort_by_key(|s| std::cmp::Reverse(weight(s)));
        let sure =
            |s: &LineSuggestion| s.reasons.len() >= 2 && s.reasons[..2] == ["reference", "amount"];
        if out.iter().filter(|s| sure(s)).count() == 1 {
            out[0].certain = true;
        }
        out.truncate(20);
        out
    }

    /// The certain proposal for a movement, if it has one.
    fn certain(&self, line: &StatementLine) -> Option<LineSuggestion> {
        if line.amount.is_zero() {
            return None;
        }
        self.candidates(line).into_iter().find(|s| s.certain)
    }
}

/// Payments registered by hand in the statement's journal that may be this movement: posted,
/// of its amount on the journal's account, within 15 days, not reversed and not linked yet.
async fn registered_payments(
    conn: &mut PgConnection,
    company_id: Uuid,
    line: &StatementLine,
) -> AppResult<Vec<RegisteredPayment>> {
    Ok(sqlx::query_as(
        "SELECT e.id AS entry_id, e.number AS entry_number, e.entry_date, e.reference, e.memo
           FROM accounting.bank_statements s
           JOIN accounting.journals j ON j.company_id = s.company_id AND j.id = s.journal_id
           JOIN accounting.journal_entries e
             ON e.company_id = s.company_id AND e.journal_id = s.journal_id
          WHERE s.company_id = $1 AND s.id = $2 AND e.status = 'posted'
            AND e.source_type IS DISTINCT FROM $3
            AND e.reversed_of IS NULL
            AND e.entry_date BETWEEN $4 - 15 AND $4 + 15
            AND NOT EXISTS (SELECT 1 FROM accounting.journal_entries r
                             WHERE r.company_id = e.company_id AND r.reversed_of = e.id)
            AND NOT EXISTS (SELECT 1 FROM accounting.bank_statement_lines b
                             WHERE b.company_id = e.company_id AND b.entry_id = e.id)
            AND (SELECT sum(CASE WHEN jl.currency = s.currency THEN
                                     CASE WHEN jl.debit > 0 THEN jl.amount_currency
                                          ELSE -jl.amount_currency END
                                 ELSE jl.debit - jl.credit END)
                   FROM accounting.journal_lines jl
                  WHERE jl.company_id = e.company_id AND jl.entry_id = e.id
                    AND jl.account_id = j.default_account_id) = $5
          ORDER BY abs(e.entry_date - $4), e.entry_date, e.id
          LIMIT 10",
    )
    .bind(company_id)
    .bind(line.statement_id)
    .bind(SOURCE)
    .bind(line.booking_date)
    .bind(line.amount)
    .fetch_all(conn)
    .await?)
}

/// Open items that a movement may settle (those its reference names, its amount equals or its
/// counterparty's name recalls, best first), and payments registered by hand it may be.
#[utoipa::path(get, path = "/accounting/bank-statement-lines/{id}/suggestions", tag = "accounting",
    params(("id" = Uuid, Path, description = "Bank statement line ID")),
    responses((status = 200, body = LineSuggestions), (status = 403, body = ErrorBody),
              (status = 404, body = ErrorBody)))]
async fn line_suggestions(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<LineSuggestions>> {
    user.require(Permission::AccountingRead)?;
    let mut conn = state.db.acquire().await?;
    let line = load_line(&mut conn, user.company_id, id).await?;
    if line.entry_id.is_some() {
        return Ok(Json(LineSuggestions {
            items: vec![],
            payments: vec![],
            runs: vec![],
        }));
    }
    let pool = Pool::load(&mut conn, user.company_id, line.statement_id).await?;
    Ok(Json(LineSuggestions {
        items: pool.candidates(&line),
        payments: registered_payments(&mut conn, user.company_id, &line).await?,
        runs: runs_of(&mut conn, user.company_id, &line).await?,
    }))
}

/// Books every open movement of a statement against its certain proposal, each in a savepoint
/// so that one that cannot be booked (a closed period) stays open and is reported.
pub async fn confirm(
    conn: &mut PgConnection,
    user: &CurrentUser,
    statement_id: Uuid,
) -> AppResult<ConfirmResult> {
    let found: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM accounting.bank_statements WHERE company_id = $1 AND id = $2 FOR UPDATE",
    )
    .bind(user.company_id)
    .bind(statement_id)
    .fetch_optional(&mut *conn)
    .await?;
    if found.is_none() {
        return Err(AppError::NotFound("bank statement"));
    }
    let mut pool = Pool::load(&mut *conn, user.company_id, statement_id).await?;
    let mut result = ConfirmResult {
        booked: 0,
        warnings: vec![],
    };
    for line in open_lines(&mut *conn, user.company_id, statement_id).await? {
        // A batch that names an exported run of its total executes the run.
        let run = runs_of(&mut *conn, user.company_id, &line)
            .await?
            .into_iter()
            .find(|r| r.certain);
        if let Some(run) = run {
            let input = BookLineInput {
                partner_type: None,
                partner_id: None,
                line_ids: vec![],
                account_id: None,
                label: None,
                entry_id: None,
                payment_run_id: Some(run.run.id),
            };
            let mut savepoint = conn.begin().await?;
            match book(&mut savepoint, user, line.id, input).await {
                Ok(_) => {
                    savepoint.commit().await?;
                    result.booked += 1;
                }
                Err(e) => {
                    savepoint.rollback().await?;
                    result
                        .warnings
                        .push(format!("movement {} of {}: {e}", line.seq, line.amount));
                }
            }
            continue;
        }
        let Some(best) = pool.certain(&line) else {
            continue;
        };
        let input = BookLineInput {
            partner_type: best.item.partner_type.clone(),
            partner_id: best.item.partner_id,
            line_ids: vec![best.item.line_id],
            account_id: None,
            label: None,
            entry_id: None,
            payment_run_id: None,
        };
        let mut savepoint = conn.begin().await?;
        match book(&mut savepoint, user, line.id, input).await {
            Ok(_) => {
                savepoint.commit().await?;
                result.booked += 1;
                // Settled in full: no later movement takes it.
                pool.items.retain(|i| i.line_id != best.item.line_id);
            }
            Err(e) => {
                savepoint.rollback().await?;
                result
                    .warnings
                    .push(format!("movement {} of {}: {e}", line.seq, line.amount));
            }
        }
    }
    Ok(result)
}

/// Books every open movement of a statement against its certain proposal: the only open item
/// that both its reference and its amount point at.
#[utoipa::path(post, path = "/accounting/bank-statements/{id}/confirm", tag = "accounting",
    params(("id" = Uuid, Path, description = "Bank statement ID")),
    responses((status = 200, body = ConfirmResult), (status = 403, body = ErrorBody),
              (status = 404, body = ErrorBody)))]
async fn confirm_statement(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<ConfirmResult>> {
    user.require(Permission::AccountingPost)?;
    let mut tx = state.db.begin().await?;
    let result = confirm(&mut tx, &user, id).await?;
    tx.commit().await?;
    Ok(Json(result))
}

/// Books an open movement: an entry in the statement's journal on its booking date, the bank
/// account against the partner's receivable or payable (reconciled with the open items given)
/// or against another account.
pub async fn book(
    conn: &mut PgConnection,
    user: &CurrentUser,
    id: Uuid,
    input: BookLineInput,
) -> AppResult<StatementLine> {
    let locked: Option<(Uuid, Option<Uuid>, Uuid)> = sqlx::query_as(
        "SELECT l.statement_id, l.entry_id, s.journal_id
           FROM accounting.bank_statement_lines l
           JOIN accounting.bank_statements s ON s.company_id = l.company_id AND s.id = l.statement_id
          WHERE l.company_id = $1 AND l.id = $2 FOR UPDATE OF l",
    )
    .bind(user.company_id)
    .bind(id)
    .fetch_optional(&mut *conn)
    .await?;
    let Some((statement_id, entry_id, journal_id)) = locked else {
        return Err(AppError::NotFound("bank statement line"));
    };
    if entry_id.is_some() {
        return Err(AppError::Conflict(
            "the movement is already booked: undo it first".into(),
        ));
    }
    let line = load_line(&mut *conn, user.company_id, id).await?;
    if line.amount.is_zero() {
        return Err(AppError::Validation(
            "a movement of nothing is not booked".into(),
        ));
    }
    if let Some(entry_id) = input.entry_id {
        return link(&mut *conn, user, &line, entry_id, &input).await;
    }
    if let Some(run_id) = input.payment_run_id {
        return execute_run(&mut *conn, user, &line, run_id, &input).await;
    }
    let bank_account: Option<Uuid> = sqlx::query_scalar(
        "SELECT default_account_id FROM accounting.journals WHERE company_id = $1 AND id = $2",
    )
    .bind(user.company_id)
    .bind(journal_id)
    .fetch_one(&mut *conn)
    .await?;
    let bank_account = bank_account.ok_or_else(|| {
        AppError::Validation("the journal has no default account: add one to the journal".into())
    })?;
    let currency = statement_currency(&mut *conn, user.company_id, statement_id).await?;
    let company_currency = exchange_rates::company_currency(&mut *conn, user.company_id).await?;
    let rate =
        exchange_rates::rate_on(&mut *conn, user.company_id, &currency, line.booking_date).await?;
    let label = input
        .label
        .as_deref()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| {
            let text = if line.communication.is_empty() {
                &line.structured_reference
            } else {
                &line.communication
            };
            text.chars().take(200).collect()
        });

    // The partner: given, or that of the open items.
    let item_partners: Vec<(Option<String>, Option<Uuid>, Uuid)> = sqlx::query_as(
        "SELECT DISTINCT partner_type, partner_id, account_id FROM accounting.journal_lines
          WHERE company_id = $1 AND id = ANY($2)",
    )
    .bind(user.company_id)
    .bind(&input.line_ids)
    .fetch_all(&mut *conn)
    .await?;
    let (counter_account, partner) = match (input.account_id, &input.partner_type) {
        (Some(_), Some(_)) => {
            return Err(AppError::Validation(
                "book the movement against a partner or an account, not both".into(),
            ))
        }
        (Some(account), None) => {
            if !input.line_ids.is_empty() {
                return Err(AppError::Validation(
                    "open items are settled against their partner, not an account".into(),
                ));
            }
            (account, None)
        }
        (None, partner_type) => {
            let (kind, partner_id) = match (partner_type, input.partner_id) {
                (Some(t), Some(p)) => (t.clone(), p),
                _ => match item_partners.as_slice() {
                    [(Some(t), Some(p), _)] => (t.clone(), *p),
                    _ => return Err(AppError::Validation(
                        "choose the partner, or the account, that the movement is booked against"
                            .into(),
                    )),
                },
            };
            check_partner_type(&kind)?;
            if item_partners
                .iter()
                .any(|(t, p, _)| t.as_deref() != Some(kind.as_str()) || *p != Some(partner_id))
            {
                return Err(AppError::Validation(
                    "the open items are not all the partner's".into(),
                ));
            }
            let accounts: Vec<Uuid> = item_partners.iter().map(|(_, _, a)| *a).collect();
            let account = match accounts.as_slice() {
                [a] => *a,
                _ => {
                    let role = if kind == "customer" {
                        "receivable"
                    } else {
                        "payable"
                    };
                    accounting::account_for(&mut *conn, user.company_id, role, None).await?
                }
            };
            (account, Some((kind, partner_id)))
        }
    };
    let memo = match &partner {
        Some((kind, partner_id)) => partner_name(&mut *conn, user, kind, *partner_id).await?,
        None => line.counterparty_name.clone(),
    };
    let legs = vec![
        Leg {
            account_id: bank_account,
            label: label.clone(),
            amount: line.amount,
            tax_code: None,
            tax_tags: vec![],
            partner: false,
        },
        Leg {
            account_id: counter_account,
            label: label.clone(),
            amount: -line.amount,
            tax_code: None,
            tax_tags: vec![],
            partner: partner.is_some(),
        },
    ];
    let (kind, partner_id) = partner
        .clone()
        .unwrap_or_else(|| (String::new(), Uuid::nil()));
    let foreign = currency != company_currency;
    let lines = to_lines(
        legs,
        rate,
        foreign.then_some(currency.as_str()),
        (kind.as_str(), partner_id),
        None,
    );
    let bookings: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM accounting.journal_entries
          WHERE company_id = $1 AND source_type = $2 AND source_id = $3",
    )
    .bind(user.company_id)
    .bind(SOURCE)
    .bind(id)
    .fetch_one(&mut *conn)
    .await?;
    let reference = if line.bank_reference.is_empty() {
        format!("Statement line {}", line.seq)
    } else {
        line.bank_reference.clone()
    };
    let entry = accounting::post_entry(
        &mut *conn,
        user,
        NewEntry {
            journal_id,
            entry_date: line.booking_date,
            reference,
            memo,
            source: Some(Source {
                kind: SOURCE.into(),
                id,
                purpose: format!("booking {}", bookings + 1),
            }),
            lines,
        },
    )
    .await?;
    if !input.line_ids.is_empty() {
        let own = entry
            .lines
            .iter()
            .find(|l| l.account_id == counter_account && l.partner_id.is_some())
            .map(|l| l.id)
            .ok_or(AppError::NotFound("payment line"))?;
        let mut ids = input.line_ids.clone();
        ids.push(own);
        accounting::reconcile(&mut *conn, user, &ids).await?;
    }
    sqlx::query(
        "UPDATE accounting.bank_statement_lines SET entry_id = $3 WHERE company_id = $1 AND id = $2",
    )
    .bind(user.company_id)
    .bind(id)
    .bind(entry.id)
    .execute(&mut *conn)
    .await?;
    audit::record(
        &mut *conn,
        user,
        "bank_statement_line",
        id,
        "booked",
        serde_json::json!({
            "entry_id": entry.id,
            "amount": line.amount.to_string(),
            "partner": partner.as_ref().map(|(k, p)| serde_json::json!({ "type": k, "id": p })),
            "account_id": input.account_id,
            "lines": input.line_ids,
        }),
    )
    .await?;
    load_line(&mut *conn, user.company_id, id).await
}

/// Links a movement to the payment registered by hand that it is; nothing is booked.
/// The bank account a statement line's statement belongs to.
async fn statement_bank_account(
    conn: &mut PgConnection,
    company_id: Uuid,
    statement_id: Uuid,
) -> AppResult<Uuid> {
    Ok(sqlx::query_scalar(
        "SELECT bank_account_id FROM accounting.bank_statements WHERE company_id = $1 AND id = $2",
    )
    .bind(company_id)
    .bind(statement_id)
    .fetch_one(conn)
    .await?)
}

/// The exported payment runs a movement may have paid.
async fn runs_of(
    conn: &mut PgConnection,
    company_id: Uuid,
    line: &StatementLine,
) -> AppResult<Vec<RunSuggestion>> {
    let account = statement_bank_account(&mut *conn, company_id, line.statement_id).await?;
    Ok(payment_runs::for_statement_line(
        conn,
        company_id,
        account,
        line.amount,
        &line.batch_reference,
    )
    .await?
    .into_iter()
    .map(|(run, certain)| RunSuggestion { run, certain })
    .collect())
}

/// Executes the payment run a movement paid, and books the movement with the run's entry.
async fn execute_run(
    conn: &mut PgConnection,
    user: &CurrentUser,
    line: &StatementLine,
    run_id: Uuid,
    input: &BookLineInput,
) -> AppResult<StatementLine> {
    if input.partner_type.is_some() || input.account_id.is_some() || !input.line_ids.is_empty() {
        return Err(AppError::Validation(
            "a movement that executes a payment run is not booked against anything else".into(),
        ));
    }
    let runs = runs_of(&mut *conn, user.company_id, line).await?;
    if !runs.iter().any(|r| r.run.id == run_id) {
        return Err(AppError::Validation(
            "the payment run is not an exported run of the statement's bank account with the \
             movement's total"
                .into(),
        ));
    }
    let entry_id = payment_runs::execute(&mut *conn, user, run_id, line.booking_date).await?;
    sqlx::query(
        "UPDATE accounting.bank_statement_lines SET entry_id = $3 WHERE company_id = $1 AND id = $2",
    )
    .bind(user.company_id)
    .bind(line.id)
    .bind(entry_id)
    .execute(&mut *conn)
    .await?;
    audit::record(
        &mut *conn,
        user,
        "bank_statement_line",
        line.id,
        "booked",
        serde_json::json!({ "entry_id": entry_id, "payment_run_id": run_id }),
    )
    .await?;
    load_line(&mut *conn, user.company_id, line.id).await
}

async fn link(
    conn: &mut PgConnection,
    user: &CurrentUser,
    line: &StatementLine,
    entry_id: Uuid,
    input: &BookLineInput,
) -> AppResult<StatementLine> {
    if input.partner_type.is_some() || input.account_id.is_some() || !input.line_ids.is_empty() {
        return Err(AppError::Validation(
            "a movement linked to a payment is not booked against anything else".into(),
        ));
    }
    let payments = registered_payments(&mut *conn, user.company_id, line).await?;
    if !payments.iter().any(|p| p.entry_id == entry_id) {
        return Err(AppError::Validation(
            "the entry is not a payment of this movement's amount in the statement's journal, \
             within 15 days, that no movement is linked to"
                .into(),
        ));
    }
    sqlx::query(
        "UPDATE accounting.bank_statement_lines SET entry_id = $3, linked = true
          WHERE company_id = $1 AND id = $2",
    )
    .bind(user.company_id)
    .bind(line.id)
    .bind(entry_id)
    .execute(&mut *conn)
    .await?;
    audit::record(
        &mut *conn,
        user,
        "bank_statement_line",
        line.id,
        "linked",
        serde_json::json!({ "entry_id": entry_id }),
    )
    .await?;
    load_line(&mut *conn, user.company_id, line.id).await
}

/// Books a movement against a partner's open items or another account.
#[utoipa::path(post, path = "/accounting/bank-statement-lines/{id}/reconcile", tag = "accounting",
    params(("id" = Uuid, Path, description = "Bank statement line ID")),
    request_body = BookLineInput,
    responses((status = 200, body = StatementLine), (status = 403, body = ErrorBody),
              (status = 404, body = ErrorBody),
              (status = 409, body = ErrorBody, description = "Already booked, or a closed period"),
              (status = 422, body = ErrorBody)))]
async fn reconcile_line(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<BookLineInput>,
) -> AppResult<Json<StatementLine>> {
    user.require(Permission::AccountingPost)?;
    let mut tx = state.db.begin().await?;
    let line = book(&mut tx, &user, id, input).await?;
    tx.commit().await?;
    Ok(Json(line))
}

/// Undoes the booking of a movement: its matching with open items is undone and its entry
/// reversed, and the movement is open again.
pub async fn undo(
    conn: &mut PgConnection,
    user: &CurrentUser,
    id: Uuid,
) -> AppResult<StatementLine> {
    let found: Option<(Option<Uuid>, bool)> = sqlx::query_as(
        "SELECT entry_id, linked FROM accounting.bank_statement_lines
          WHERE company_id = $1 AND id = $2 FOR UPDATE",
    )
    .bind(user.company_id)
    .bind(id)
    .fetch_optional(&mut *conn)
    .await?;
    let Some((entry_id, linked)) = found else {
        return Err(AppError::NotFound("bank statement line"));
    };
    let Some(entry_id) = entry_id else {
        return Err(AppError::Conflict("the movement is not booked".into()));
    };
    // A payment registered by hand stays: only the link goes.
    if linked {
        sqlx::query(
            "UPDATE accounting.bank_statement_lines SET entry_id = NULL, linked = false
              WHERE company_id = $1 AND id = $2",
        )
        .bind(user.company_id)
        .bind(id)
        .execute(&mut *conn)
        .await?;
        audit::record(
            &mut *conn,
            user,
            "bank_statement_line",
            id,
            "unlinked",
            serde_json::json!({ "entry_id": entry_id }),
        )
        .await?;
        return load_line(&mut *conn, user.company_id, id).await;
    }
    let reconciliations: Vec<Uuid> = sqlx::query_scalar(
        "SELECT DISTINCT r.reconciliation_id FROM accounting.reconciliation_lines r
           JOIN accounting.journal_lines l ON l.company_id = r.company_id AND l.id = r.line_id
          WHERE r.company_id = $1 AND l.entry_id = $2",
    )
    .bind(user.company_id)
    .bind(entry_id)
    .fetch_all(&mut *conn)
    .await?;
    for r in reconciliations {
        accounting::reconcile::unreconcile(&mut *conn, user, r).await?;
    }
    accounting::posting::reverse_entry(&mut *conn, user, entry_id, None, None).await?;
    // A payment run the movement executed is exported again: its invoices are in it again.
    payment_runs::unexecute(&mut *conn, user, entry_id).await?;
    sqlx::query(
        "UPDATE accounting.bank_statement_lines SET entry_id = NULL WHERE company_id = $1 AND id = $2",
    )
    .bind(user.company_id)
    .bind(id)
    .execute(&mut *conn)
    .await?;
    audit::record(
        &mut *conn,
        user,
        "bank_statement_line",
        id,
        "unbooked",
        serde_json::json!({ "entry_id": entry_id }),
    )
    .await?;
    load_line(&mut *conn, user.company_id, id).await
}

/// Undoes the booking of a movement.
#[utoipa::path(post, path = "/accounting/bank-statement-lines/{id}/undo", tag = "accounting",
    params(("id" = Uuid, Path, description = "Bank statement line ID")),
    responses((status = 200, body = StatementLine), (status = 403, body = ErrorBody),
              (status = 404, body = ErrorBody),
              (status = 409, body = ErrorBody, description = "Not booked, or a closed period")))]
async fn undo_line(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<StatementLine>> {
    user.require(Permission::AccountingPost)?;
    let mut tx = state.db.begin().await?;
    let line = undo(&mut tx, &user, id).await?;
    tx.commit().await?;
    Ok(Json(line))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(line: u128, reference: &str, residual: &str) -> OpenItem {
        OpenItem {
            line_id: Uuid::from_u128(line),
            entry_id: Uuid::from_u128(100 + line),
            entry_number: None,
            entry_date: NaiveDate::from_ymd_opt(2027, 4, 1).unwrap(),
            journal_code: "SAL".into(),
            reference: reference.into(),
            label: String::new(),
            source_type: Some("customer_invoice".into()),
            source_id: Some(Uuid::from_u128(200 + line)),
            account_id: Uuid::nil(),
            account_code: "1100".into(),
            partner_type: Some("customer".into()),
            partner_id: Some(Uuid::from_u128(300)),
            partner_name: Some("Alpha".into()),
            due_date: None,
            amount: residual.parse().unwrap(),
            residual: residual.parse().unwrap(),
            currency: None,
            amount_currency: None,
            residual_currency: None,
        }
    }

    fn movement(amount: &str, structured: &str, communication: &str) -> StatementLine {
        StatementLine {
            id: Uuid::nil(),
            statement_id: Uuid::nil(),
            seq: 1,
            booking_date: NaiveDate::from_ymd_opt(2027, 4, 2).unwrap(),
            value_date: None,
            amount: amount.parse().unwrap(),
            counterparty_name: String::new(),
            counterparty_account: String::new(),
            structured_reference: structured.into(),
            communication: communication.into(),
            bank_reference: String::new(),
            batch_reference: String::new(),
            entry_id: None,
            entry_number: None,
            linked: false,
        }
    }

    fn pool(items: Vec<OpenItem>) -> Pool {
        Pool {
            currency: "EUR".into(),
            company_currency: "EUR".into(),
            references: HashMap::from([(Uuid::from_u128(1), normalized("+++090/9337/55493+++"))]),
            items,
        }
    }

    #[test]
    fn the_payment_reference_of_an_invoice_makes_a_certain_proposal() {
        let p = pool(vec![
            item(1, "INV-0001", "121.00"),
            item(2, "INV-0002", "121.00"),
        ]);
        let found = p.candidates(&movement("121.00", "090933755493", ""));
        assert_eq!(found[0].item.line_id, Uuid::from_u128(1));
        assert!(found[0].certain);
        assert_eq!(found[1].reasons, ["amount"]);
        assert!(!found[1].certain);
        // Money out does not settle a receivable.
        assert!(p
            .candidates(&movement("-121.00", "090933755493", ""))
            .is_empty());
    }

    #[test]
    fn two_items_named_with_their_amount_are_not_certain() {
        let p = pool(vec![
            item(1, "INV-0001", "50.00"),
            item(2, "INV-0002", "50.00"),
        ]);
        let found = p.candidates(&movement("50.00", "", "INV-0001 INV-0002"));
        assert_eq!(found.len(), 2);
        assert!(found.iter().all(|s| !s.certain));
        assert!(p
            .certain(&movement("50.00", "", "INV-0001 INV-0002"))
            .is_none());
        // A reference shorter than four characters names nothing.
        let short = pool(vec![item(3, "A1", "50.00")]);
        assert_eq!(
            short.candidates(&movement("50.00", "", "A1"))[0].reasons,
            ["amount"]
        );
    }
}
