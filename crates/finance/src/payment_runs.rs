//! Payment runs (ADR 0135, decision 14): approved supplier invoices paid from one of the
//! company's bank accounts with a SEPA credit transfer file.
//!
//! A run goes `draft -> approved -> exported -> executed`, or is `cancelled`. Preparing it
//! proposes the approved invoices in euros that are due by a date, less the open credit notes of
//! the same suppliers: one transfer per supplier, to its confirmed bank account. An invoice is in
//! one live run at a time and cannot be disputed meanwhile. A second person approves the run
//! (unless the company lets one person pay alone). Exporting makes the file once: a second
//! download gives the same bytes and message id, so the bank can recognise a double upload.
//! Outside a live environment no file is made unless `ALLOW_PAYMENT_FILES_IN_NON_LIVE` is set,
//! since a copy of live data would otherwise yield a file the bank accepts. The bank statement
//! line of the batch executes the run and books it; without statements a person enters the
//! date. A transfer the bank rejected is taken out first, and its invoices are open again.

use std::collections::{BTreeMap, HashMap};

use axum::body::Body;
use axum::extract::{Path, Query, State};
use axum::http::{header, StatusCode};
use axum::response::Response;
use axum::{Extension, Json};
use chrono::{DateTime, Datelike, Duration, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgConnection};
use tradocraft_accounting as accounting;
use tradocraft_accounting::{LineInput, NewEntry, Source};
use tradocraft_core::environment::{EnvKind, EnvironmentConfig};
use tradocraft_core::{
    audit, exchange_rates, numbering, today, AppError, AppResult, AppState, CurrentUser, Permission,
};
use utoipa::{IntoParams, ToSchema};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use uuid::Uuid;

use crate::supplier_bank_accounts;
use tradocraft_bankfiles::pain;

type ErrorBody = tradocraft_core::error::ErrorBody;

/// The source kind of the entry that books an executed run.
pub(crate) const RUN_SOURCE: &str = "payment_run";
/// Lets an environment that is not live make payment files (`1` or `true`).
pub const ALLOW_FILES_VAR: &str = "ALLOW_PAYMENT_FILES_IN_NON_LIVE";

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(list_payment_runs, create_payment_run))
        .routes(routes!(list_run_bank_accounts))
        .routes(routes!(get_payment_run))
        .routes(routes!(remove_run_payment))
        .routes(routes!(approve_payment_run))
        .routes(routes!(export_payment_run))
        .routes(routes!(payment_run_file))
        .routes(routes!(cancel_payment_run))
        .routes(routes!(execute_payment_run))
        .routes(routes!(undo_payment_run_execution))
}

#[derive(Debug, Clone, Serialize, FromRow, ToSchema)]
pub struct PaymentRunSummary {
    pub id: Uuid,
    /// Also the message id of its file, which the bank statement gives back.
    pub number: String,
    pub bank_account_id: Uuid,
    pub bank_iban: String,
    pub journal_id: Uuid,
    pub journal_code: String,
    #[schema(value_type = String, format = Date)]
    pub due_by: NaiveDate,
    #[schema(value_type = String, format = Date)]
    pub execution_date: NaiveDate,
    /// draft | approved | exported | executed | cancelled
    pub status: String,
    /// What the transfers still in the run add up to, in euros.
    #[schema(value_type = String)]
    pub total: Decimal,
    pub payment_count: i64,
    pub created_by: Uuid,
    pub created_at: DateTime<Utc>,
    pub approved_by: Option<Uuid>,
    pub approved_at: Option<DateTime<Utc>>,
    pub exported_at: Option<DateTime<Utc>>,
    #[schema(value_type = Option<String>, format = Date)]
    pub executed_at: Option<NaiveDate>,
    /// The entry that booked the payments.
    pub entry_id: Option<Uuid>,
    pub entry_number: Option<String>,
}

#[derive(Debug, Clone, Serialize, FromRow, ToSchema)]
pub struct RunItem {
    #[serde(skip)]
    pub payment_id: Uuid,
    /// The payable line in the ledger.
    pub line_id: Uuid,
    pub invoice_id: Uuid,
    pub invoice_number: String,
    pub supplier_invoice_number: String,
    /// invoice | credit_note
    pub kind: String,
    #[schema(value_type = String, format = Date)]
    pub due_date: NaiveDate,
    /// Paid for an invoice; negative for a credit note it deducts.
    #[schema(value_type = String)]
    pub amount: Decimal,
}

#[derive(Debug, Clone, Serialize, FromRow, ToSchema)]
pub struct RunPayment {
    pub id: Uuid,
    pub seq: i32,
    /// What the bank gives back for the transfer: the run's number and the sequence.
    #[sqlx(default)]
    pub end_to_end_id: String,
    pub supplier_id: Uuid,
    pub supplier_name: String,
    #[schema(value_type = String)]
    pub amount: Decimal,
    /// The account and reference as they were when the run was prepared.
    pub iban: String,
    pub bic: String,
    pub holder: String,
    pub remittance: String,
    /// BBA (Belgian structured communication) | ISO (ISO 11649) | empty for free text
    pub structured: String,
    /// Taken out of the run: while it was prepared, or because the bank rejected it.
    pub removed: bool,
    /// Taken out after the file was made: the file is not given out any more.
    pub rejected: bool,
    #[sqlx(skip)]
    pub items: Vec<RunItem>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct PaymentRun {
    #[serde(flatten)]
    pub summary: PaymentRunSummary,
    pub payments: Vec<RunPayment>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PaymentRunCreated {
    pub run: PaymentRun,
    /// Suppliers with invoices due that the run does not pay, and why.
    pub skipped: Vec<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct NewPaymentRun {
    /// One of the company's bank accounts, in euros.
    pub bank_account_id: Uuid,
    /// Pays the approved invoices due by this date.
    #[serde(deserialize_with = "tradocraft_core::serde_util::date")]
    #[schema(value_type = String, format = Date)]
    pub due_by: NaiveDate,
    /// When the bank is to pay: today or later, at most a year ahead.
    #[serde(deserialize_with = "tradocraft_core::serde_util::date")]
    #[schema(value_type = String, format = Date)]
    pub execution_date: NaiveDate,
}

#[derive(Debug, Default, Deserialize, ToSchema)]
pub struct CancelPaymentRunInput {
    /// Required once the file was made: the file was not uploaded to the bank.
    #[serde(default)]
    pub not_uploaded: bool,
}

#[derive(Debug, Default, Deserialize, ToSchema)]
pub struct RemoveRunPaymentInput {
    /// Required once the file was made: the bank rejected the transfer.
    #[serde(default)]
    pub bank_rejected: bool,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ExecutePaymentRunInput {
    /// The day the bank booked the payments.
    #[serde(deserialize_with = "tradocraft_core::serde_util::date")]
    #[schema(value_type = String, format = Date)]
    pub date: NaiveDate,
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct PaymentRunParams {
    pub status: Option<String>,
}

const STATUSES: [&str; 5] = ["draft", "approved", "exported", "executed", "cancelled"];

const SUMMARY: &str = "SELECT r.id, r.number, r.bank_account_id, b.iban AS bank_iban, b.journal_id,
        j.code AS journal_code, r.due_by, r.execution_date, r.status,
        COALESCE((SELECT sum(p.amount) FROM finance.payment_run_payments p
                   WHERE p.company_id = r.company_id AND p.run_id = r.id AND NOT p.removed), 0)
            AS total,
        (SELECT count(*) FROM finance.payment_run_payments p
          WHERE p.company_id = r.company_id AND p.run_id = r.id AND NOT p.removed) AS payment_count,
        r.created_by, r.created_at, r.approved_by, r.approved_at, r.exported_at, r.executed_at,
        r.entry_id, e.number AS entry_number
   FROM finance.payment_runs r
   JOIN finance.bank_accounts b ON b.company_id = r.company_id AND b.id = r.bank_account_id
   JOIN accounting.journals j ON j.company_id = b.company_id AND j.id = b.journal_id
   LEFT JOIN accounting.journal_entries e ON e.company_id = r.company_id AND e.id = r.entry_id";

pub(crate) async fn load(
    conn: &mut PgConnection,
    company_id: Uuid,
    id: Uuid,
) -> AppResult<PaymentRun> {
    let summary: PaymentRunSummary = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{SUMMARY} WHERE r.company_id = $1 AND r.id = $2"
    )))
    .bind(company_id)
    .bind(id)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or(AppError::NotFound("payment run"))?;
    let mut payments: Vec<RunPayment> = sqlx::query_as(
        "SELECT p.id, p.seq, p.supplier_id, s.name AS supplier_name, p.amount, p.iban, p.bic,
                p.holder, p.remittance, p.structured, p.removed, p.rejected
           FROM finance.payment_run_payments p
           JOIN purchasing.suppliers s ON s.company_id = p.company_id AND s.id = p.supplier_id
          WHERE p.company_id = $1 AND p.run_id = $2
          ORDER BY p.seq",
    )
    .bind(company_id)
    .bind(id)
    .fetch_all(&mut *conn)
    .await?;
    let items: Vec<RunItem> = sqlx::query_as(
        "SELECT i.payment_id, i.line_id, i.invoice_id, v.number AS invoice_number,
                v.invoice_number AS supplier_invoice_number, v.kind, v.due_date, i.amount
           FROM finance.payment_run_items i
           JOIN finance.payment_run_payments p ON p.company_id = i.company_id AND p.id = i.payment_id
           JOIN finance.supplier_invoices v ON v.company_id = i.company_id AND v.id = i.invoice_id
          WHERE i.company_id = $1 AND p.run_id = $2
          ORDER BY v.due_date, v.number",
    )
    .bind(company_id)
    .bind(id)
    .fetch_all(&mut *conn)
    .await?;
    let mut by_payment: HashMap<Uuid, Vec<RunItem>> = HashMap::new();
    for i in items {
        by_payment.entry(i.payment_id).or_default().push(i);
    }
    for p in &mut payments {
        p.end_to_end_id = format!("{}-{}", summary.number, p.seq);
        p.items = by_payment.remove(&p.id).unwrap_or_default();
    }
    Ok(PaymentRun { summary, payments })
}

struct Locked {
    number: String,
    status: String,
    created_by: Uuid,
    bank_account_id: Uuid,
    execution_date: NaiveDate,
}

async fn lock(conn: &mut PgConnection, company_id: Uuid, id: Uuid) -> AppResult<Locked> {
    let row: Option<(String, String, Uuid, Uuid, NaiveDate)> = sqlx::query_as(
        "SELECT number, status, created_by, bank_account_id, execution_date
           FROM finance.payment_runs WHERE company_id = $1 AND id = $2 FOR UPDATE",
    )
    .bind(company_id)
    .bind(id)
    .fetch_optional(conn)
    .await?;
    let (number, status, created_by, bank_account_id, execution_date) =
        row.ok_or(AppError::NotFound("payment run"))?;
    Ok(Locked {
        number,
        status,
        created_by,
        bank_account_id,
        execution_date,
    })
}

/// Locks a run until the caller commits, so that its transfers stay as they are.
pub(crate) async fn hold(conn: &mut PgConnection, company_id: Uuid, id: Uuid) -> AppResult<()> {
    lock(conn, company_id, id).await.map(|_| ())
}

fn wrong_status(run: &Locked, action: &str) -> AppError {
    AppError::Conflict(format!(
        "payment run {} is {} and cannot be {action}",
        run.number, run.status
    ))
}

/// The bank account's IBAN, BIC, journal and its default (bank) account, checked for euros.
async fn bank_account(
    conn: &mut PgConnection,
    company_id: Uuid,
    id: Uuid,
) -> AppResult<(String, String, Uuid, Uuid)> {
    let row: Option<(String, String, String, Uuid, bool, Option<Uuid>)> = sqlx::query_as(
        "SELECT b.iban, ''::text AS bic, b.currency::text, b.journal_id, j.active AND b.active,
                j.default_account_id
           FROM finance.bank_accounts b
           JOIN accounting.journals j ON j.company_id = b.company_id AND j.id = b.journal_id
          WHERE b.company_id = $1 AND b.id = $2
            FOR SHARE OF b",
    )
    .bind(company_id)
    .bind(id)
    .fetch_optional(conn)
    .await?;
    let (iban, bic, currency, journal, active, account) =
        row.ok_or(AppError::NotFound("bank account"))?;
    if currency != "EUR" {
        return Err(AppError::Validation(format!(
            "payment files are in euros and {iban} is in {currency}"
        )));
    }
    let account = account.filter(|_| active).ok_or_else(|| {
        AppError::Validation(format!(
            "bank account {iban} or its journal is not active, or the journal has no default account"
        ))
    })?;
    Ok((iban, bic, journal, account))
}

#[derive(Debug, FromRow)]
struct Candidate {
    line_id: Uuid,
    supplier_id: Uuid,
    invoice_id: Uuid,
    kind: String,
    supplier_invoice_number: String,
    remittance_reference: String,
    /// Positive what an invoice leaves to pay; negative what a credit note deducts.
    amount: Decimal,
}

/// Prepares a run: the approved invoices in euros due by `due_by` that no other live run pays,
/// less the open credit notes of their suppliers, one transfer per supplier with a confirmed
/// bank account.
pub async fn create(
    conn: &mut PgConnection,
    user: &CurrentUser,
    input: NewPaymentRun,
) -> AppResult<PaymentRunCreated> {
    let company_currency = exchange_rates::company_currency(&mut *conn, user.company_id).await?;
    if company_currency != "EUR" {
        return Err(AppError::Validation(format!(
            "payment runs pay in euros and the company keeps its books in {company_currency}"
        )));
    }
    bank_account(&mut *conn, user.company_id, input.bank_account_id).await?;
    let today = today();
    if input.execution_date < today || input.execution_date > today + Duration::days(365) {
        return Err(AppError::Validation(
            "the execution date is between today and a year from now".into(),
        ));
    }
    // The open payable lines of approved supplier documents in euros, locked in id order so a
    // second run prepared at the same time waits and then finds them taken.
    let candidates: Vec<Candidate> = sqlx::query_as(
        "SELECT l.id AS line_id, l.partner_id AS supplier_id, v.id AS invoice_id, v.kind,
                v.invoice_number AS supplier_invoice_number, v.remittance_reference,
                -r.residual AS amount
           FROM accounting.journal_entries e
           JOIN accounting.journal_lines l
             ON l.company_id = e.company_id AND l.entry_id = e.id
            AND l.partner_type = 'supplier' AND l.currency IS NULL
           JOIN accounting.line_residuals r
             ON r.company_id = l.company_id AND r.line_id = l.id AND r.residual <> 0
           JOIN finance.supplier_invoices v
             ON v.company_id = e.company_id AND v.id = e.source_id
            AND v.supplier_id = l.partner_id
          WHERE e.company_id = $1 AND e.status = 'posted'
            AND e.source_type IN ('supplier_invoice', 'supplier_credit_note')
            AND v.status = 'approved' AND v.currency = 'EUR'
            AND ((v.kind = 'invoice' AND r.residual < 0 AND v.due_date <= $2)
                 OR (v.kind = 'credit_note' AND r.residual > 0))
            AND NOT EXISTS (SELECT 1 FROM finance.payment_run_items i
                             WHERE i.company_id = l.company_id AND i.line_id = l.id AND i.live)
          ORDER BY l.id
          FOR UPDATE OF l",
    )
    .bind(user.company_id)
    .bind(input.due_by)
    .fetch_all(&mut *conn)
    .await?;
    let mut by_supplier: BTreeMap<Uuid, Vec<Candidate>> = BTreeMap::new();
    for c in candidates {
        by_supplier.entry(c.supplier_id).or_default().push(c);
    }
    let names: HashMap<Uuid, String> = sqlx::query_as::<_, (Uuid, String)>(
        "SELECT id, name FROM purchasing.suppliers WHERE company_id = $1 AND id = ANY($2)",
    )
    .bind(user.company_id)
    .bind(by_supplier.keys().copied().collect::<Vec<_>>())
    .fetch_all(&mut *conn)
    .await?
    .into_iter()
    .collect();
    let mut order: Vec<(String, Uuid)> = by_supplier
        .keys()
        .map(|id| (names.get(id).cloned().unwrap_or_default(), *id))
        .collect();
    order.sort();
    struct Planned {
        supplier_id: Uuid,
        amount: Decimal,
        iban: String,
        bic: String,
        holder: String,
        remittance: String,
        structured: &'static str,
        items: Vec<Candidate>,
    }
    // An approved credit note whose approval is not in the ledger (automatic posting was off) would
    // be left out of what is paid: its supplier waits until it is posted. An earlier approval that
    // was withdrawn or reversed does not count.
    let unposted: HashMap<Uuid, String> = sqlx::query_as::<_, (Uuid, String)>(
        "SELECT DISTINCT ON (v.supplier_id) v.supplier_id, v.invoice_number
           FROM finance.supplier_invoices v
          WHERE v.company_id = $1 AND v.supplier_id = ANY($2) AND v.kind = 'credit_note'
            AND v.status = 'approved'
            AND NOT EXISTS (
                SELECT 1 FROM accounting.journal_entries e
                 WHERE e.company_id = v.company_id AND e.source_type = 'supplier_credit_note'
                   AND e.source_id = v.id AND e.purpose LIKE 'approval %'
                   AND e.status = 'posted'
                   AND NOT EXISTS (
                       SELECT 1 FROM accounting.journal_entries w
                        WHERE w.company_id = e.company_id AND w.source_type = e.source_type
                          AND w.source_id = e.source_id
                          AND w.purpose = 'withdrawal ' || substr(e.purpose, 10))
                   AND NOT EXISTS (
                       SELECT 1 FROM accounting.journal_entries r
                        WHERE r.company_id = e.company_id AND r.reversed_of = e.id))
          ORDER BY v.supplier_id, v.invoice_number",
    )
    .bind(user.company_id)
    .bind(by_supplier.keys().copied().collect::<Vec<_>>())
    .fetch_all(&mut *conn)
    .await?
    .into_iter()
    .collect();
    let suppliers: Vec<Uuid> = by_supplier.keys().copied().collect();
    let unmatched = unmatched(&mut *conn, user.company_id, &suppliers).await?;
    let mut planned = Vec::new();
    let mut skipped = Vec::new();
    for (name, supplier_id) in order {
        let items = by_supplier.remove(&supplier_id).unwrap_or_default();
        if !items.iter().any(|i| i.kind == "invoice") {
            continue;
        }
        if let Some(number) = unposted.get(&supplier_id) {
            skipped.push(format!(
                "{name}: credit note {number} is not in the ledger yet: post it first"
            ));
            continue;
        }
        if let Some(paid) = unmatched.get(&supplier_id) {
            skipped.push(not_matched(&name, *paid));
            continue;
        }
        let amount: Decimal = items.iter().map(|i| i.amount).sum();
        if amount <= Decimal::ZERO {
            skipped.push(format!(
                "{name}: the open credit notes are as much as the invoices due or more"
            ));
            continue;
        }
        let account =
            supplier_bank_accounts::of_supplier(&mut *conn, user.company_id, supplier_id).await?;
        let Some(account) = account else {
            skipped.push(format!("{name}: no bank account"));
            continue;
        };
        if account.confirmed_by.is_none() {
            skipped.push(format!(
                "{name}: the bank account {} waits for confirmation",
                account.iban
            ));
            continue;
        }
        let invoices: Vec<&Candidate> = items.iter().filter(|i| i.kind == "invoice").collect();
        let credits: Vec<&Candidate> = items.iter().filter(|i| i.kind != "invoice").collect();
        let (remittance, structured) = match (invoices.as_slice(), credits.is_empty()) {
            ([one], true) if !one.remittance_reference.is_empty() => {
                match crate::payment_reference::remittance(&one.remittance_reference) {
                    Ok(r) => (r.reference, r.scheme),
                    Err(_) => (one.remittance_reference.clone(), ""),
                }
            }
            ([one], true) => (one.supplier_invoice_number.clone(), ""),
            _ => {
                let list = |v: &[&Candidate]| {
                    v.iter()
                        .map(|c| c.supplier_invoice_number.as_str())
                        .collect::<Vec<_>>()
                        .join(", ")
                };
                let mut text = format!("Invoices {}", list(&invoices));
                if !credits.is_empty() {
                    text.push_str(&format!(" less credit notes {}", list(&credits)));
                }
                (text, "")
            }
        };
        let holder = if account.holder.is_empty() {
            name.clone()
        } else {
            account.holder.clone()
        };
        planned.push(Planned {
            supplier_id,
            amount,
            iban: account.iban,
            bic: account.bic,
            holder,
            remittance,
            structured,
            items,
        });
    }
    if planned.is_empty() {
        let why = if skipped.is_empty() {
            "no approved invoice in euros is due by then".to_string()
        } else {
            skipped.join("; ")
        };
        return Err(AppError::Validation(format!("nothing to pay: {why}")));
    }
    let id = Uuid::now_v7();
    let year = today.year();
    let seq = numbering::next_number(&mut *conn, user.company_id, "PAY", year).await?;
    let number = format!("PAY{year}-{seq:05}");
    sqlx::query(
        "INSERT INTO finance.payment_runs
            (id, company_id, number, bank_account_id, due_by, execution_date, created_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7)",
    )
    .bind(id)
    .bind(user.company_id)
    .bind(&number)
    .bind(input.bank_account_id)
    .bind(input.due_by)
    .bind(input.execution_date)
    .bind(user.user_id)
    .execute(&mut *conn)
    .await?;
    for (n, p) in planned.iter().enumerate() {
        let payment_id = Uuid::now_v7();
        sqlx::query(
            "INSERT INTO finance.payment_run_payments
                (id, company_id, run_id, seq, supplier_id, amount, iban, bic, holder, remittance,
                 structured)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)",
        )
        .bind(payment_id)
        .bind(user.company_id)
        .bind(id)
        .bind(n as i32 + 1)
        .bind(p.supplier_id)
        .bind(p.amount)
        .bind(&p.iban)
        .bind(&p.bic)
        .bind(&p.holder)
        .bind(&p.remittance)
        .bind(p.structured)
        .execute(&mut *conn)
        .await?;
        for i in &p.items {
            sqlx::query(
                "INSERT INTO finance.payment_run_items
                    (company_id, payment_id, line_id, invoice_id, amount)
                 VALUES ($1, $2, $3, $4, $5)",
            )
            .bind(user.company_id)
            .bind(payment_id)
            .bind(i.line_id)
            .bind(i.invoice_id)
            .bind(i.amount)
            .execute(&mut *conn)
            .await?;
        }
    }
    let total: Decimal = planned.iter().map(|p| p.amount).sum();
    audit::record(
        &mut *conn,
        user,
        "payment_run",
        id,
        "created",
        serde_json::json!({
            "number": number,
            "bank_account_id": input.bank_account_id,
            "due_by": input.due_by,
            "execution_date": input.execution_date,
            "payments": planned.len(),
            "total": total.to_string(),
        }),
    )
    .await?;
    Ok(PaymentRunCreated {
        run: load(&mut *conn, user.company_id, id).await?,
        skipped,
    })
}

/// Takes a transfer out of a run: while it is a draft, or once exported because the bank
/// rejected it. Its invoices are open for another run again.
pub async fn remove_payment(
    conn: &mut PgConnection,
    user: &CurrentUser,
    id: Uuid,
    payment_id: Uuid,
    input: RemoveRunPaymentInput,
) -> AppResult<PaymentRun> {
    let run = lock(&mut *conn, user.company_id, id).await?;
    if !matches!(run.status.as_str(), "draft" | "exported") {
        return Err(AppError::Conflict(format!(
            "payment run {} is {}: a transfer is taken out of a draft, or of an exported run \
             when the bank rejected it",
            run.number, run.status
        )));
    }
    let exported = run.status == "exported";
    if exported && !input.bank_rejected {
        return Err(AppError::Conflict(format!(
            "the file of payment run {} was made: confirm that the bank rejected the transfer, or \
             cancel the run when the file was not uploaded",
            run.number
        )));
    }
    let removed: Option<(bool, Uuid)> = sqlx::query_as(
        "SELECT removed, supplier_id FROM finance.payment_run_payments
          WHERE company_id = $1 AND run_id = $2 AND id = $3 FOR UPDATE",
    )
    .bind(user.company_id)
    .bind(id)
    .bind(payment_id)
    .fetch_optional(&mut *conn)
    .await?;
    let (removed, supplier_id) = removed.ok_or(AppError::NotFound("transfer"))?;
    if !removed {
        sqlx::query(
            "UPDATE finance.payment_run_payments SET removed = true, rejected = $3
              WHERE company_id = $1 AND id = $2",
        )
        .bind(user.company_id)
        .bind(payment_id)
        .bind(exported)
        .execute(&mut *conn)
        .await?;
        sqlx::query(
            "UPDATE finance.payment_run_items SET live = false
              WHERE company_id = $1 AND payment_id = $2",
        )
        .bind(user.company_id)
        .bind(payment_id)
        .execute(&mut *conn)
        .await?;
        audit::record(
            &mut *conn,
            user,
            "payment_run",
            id,
            if exported {
                "payment_rejected"
            } else {
                "payment_removed"
            },
            serde_json::json!({ "payment_id": payment_id, "supplier_id": supplier_id }),
        )
        .await?;
    }
    load(&mut *conn, user.company_id, id).await
}

/// Approves a draft run as a second person: every transfer still goes to the supplier's
/// confirmed account as it was prepared, and its invoices are still open.
pub async fn approve(
    conn: &mut PgConnection,
    user: &CurrentUser,
    id: Uuid,
) -> AppResult<PaymentRun> {
    let run = lock(&mut *conn, user.company_id, id).await?;
    if run.status != "draft" {
        return Err(wrong_status(&run, "approved"));
    }
    if run.created_by == user.user_id
        && !supplier_bank_accounts::one_person(&mut *conn, user.company_id).await?
    {
        return Err(AppError::Forbidden(
            "another person approves the payment run you prepared".into(),
        ));
    }
    let detail = load(&mut *conn, user.company_id, id).await?;
    let live: Vec<&RunPayment> = detail.payments.iter().filter(|p| !p.removed).collect();
    if live.is_empty() {
        return Err(AppError::Conflict(format!(
            "payment run {} has no transfers left: cancel it",
            run.number
        )));
    }
    same_accounts(&mut *conn, user.company_id, &detail).await?;
    still_open(&mut *conn, user.company_id, id).await?;
    sqlx::query(
        "UPDATE finance.payment_runs SET status = 'approved', approved_by = $3, approved_at = now()
          WHERE company_id = $1 AND id = $2",
    )
    .bind(user.company_id)
    .bind(id)
    .bind(user.user_id)
    .execute(&mut *conn)
    .await?;
    audit::record(
        &mut *conn,
        user,
        "payment_run",
        id,
        "approved",
        serde_json::json!({ "number": run.number, "total": detail.summary.total.to_string() }),
    )
    .await?;
    load(&mut *conn, user.company_id, id).await
}

/// Refuses when a transfer of the run no longer goes to the supplier's confirmed account: a changed
/// or withdrawn account may be a fraud that somebody found.
async fn same_accounts(
    conn: &mut PgConnection,
    company_id: Uuid,
    run: &PaymentRun,
) -> AppResult<()> {
    for p in run.payments.iter().filter(|p| !p.removed) {
        // A change of the account waits until the caller commits; without an account to lock there
        // is nothing to pay.
        let locked: Option<i32> = sqlx::query_scalar(
            "SELECT 1 FROM finance.supplier_bank_accounts
              WHERE company_id = $1 AND supplier_id = $2 FOR SHARE",
        )
        .bind(company_id)
        .bind(p.supplier_id)
        .fetch_optional(&mut *conn)
        .await?;
        let account = match locked {
            Some(_) => {
                supplier_bank_accounts::of_supplier(&mut *conn, company_id, p.supplier_id).await?
            }
            None => None,
        };
        let same = account.as_ref().is_some_and(|a| {
            let holder = if a.holder.is_empty() {
                &a.supplier_name
            } else {
                &a.holder
            };
            a.confirmed_by.is_some() && a.iban == p.iban && a.bic == p.bic && *holder == p.holder
        });
        if !same {
            return Err(AppError::Conflict(format!(
                "the bank account of {} changed since the run was prepared or is not confirmed: \
                 take the transfer out of a draft, or cancel the run and prepare a new one",
                p.supplier_name
            )));
        }
    }
    Ok(())
}

/// What is paid to each of the suppliers, or stands in the company's favour otherwise, without
/// being matched with an invoice: an invoice that looks open may be paid already. Credit notes do
/// not count, because a run deducts them; nor do other accounts than those of what is owed to
/// suppliers, such as goods received not invoiced.
async fn unmatched(
    conn: &mut PgConnection,
    company_id: Uuid,
    suppliers: &[Uuid],
) -> AppResult<HashMap<Uuid, Decimal>> {
    Ok(sqlx::query_as::<_, (Uuid, Decimal)>(
        "SELECT l.partner_id, sum(r.residual)
           FROM accounting.journal_lines l
           JOIN accounting.journal_entries e ON e.company_id = l.company_id AND e.id = l.entry_id
           JOIN accounting.partner_accounts($1, 'payable') a ON a.account_id = l.account_id
           JOIN accounting.line_residuals r ON r.company_id = l.company_id AND r.line_id = l.id
          WHERE l.company_id = $1 AND l.partner_type = 'supplier' AND l.partner_id = ANY($2)
            AND e.status = 'posted' AND e.source_type IS DISTINCT FROM 'supplier_credit_note'
            AND r.residual > 0
          GROUP BY l.partner_id",
    )
    .bind(company_id)
    .bind(suppliers)
    .fetch_all(conn)
    .await?
    .into_iter()
    .collect())
}

fn not_matched(name: &str, amount: Decimal) -> String {
    format!(
        "{name}: a payment of {amount} EUR is not matched with an invoice yet: match it on the open items first"
    )
}

/// Refuses when an item of the run's transfers was paid or matched elsewhere since, or a supplier
/// was paid without saying which invoice. Locks the items,
/// so that they stay as they are until the caller commits.
async fn still_open(conn: &mut PgConnection, company_id: Uuid, id: Uuid) -> AppResult<()> {
    sqlx::query(
        "SELECT 1 FROM accounting.journal_lines
          WHERE company_id = $1 AND id IN (
                SELECT i.line_id FROM finance.payment_run_items i
                  JOIN finance.payment_run_payments p
                    ON p.company_id = i.company_id AND p.id = i.payment_id
                 WHERE i.company_id = $1 AND p.run_id = $2 AND i.live)
          ORDER BY id FOR UPDATE",
    )
    .bind(company_id)
    .bind(id)
    .execute(&mut *conn)
    .await?;
    let changed: Option<String> = sqlx::query_scalar(
        "SELECT v.number
           FROM finance.payment_run_items i
           JOIN finance.payment_run_payments p ON p.company_id = i.company_id AND p.id = i.payment_id
           JOIN finance.supplier_invoices v ON v.company_id = i.company_id AND v.id = i.invoice_id
           LEFT JOIN accounting.line_residuals r
                  ON r.company_id = i.company_id AND r.line_id = i.line_id
          WHERE i.company_id = $1 AND p.run_id = $2 AND i.live
            AND COALESCE(-r.residual, 0) <> i.amount
          ORDER BY v.number LIMIT 1",
    )
    .bind(company_id)
    .bind(id)
    .fetch_optional(&mut *conn)
    .await?;
    if let Some(number) = changed {
        return Err(AppError::Conflict(format!(
            "{number} was paid or matched since the run was prepared: take its transfer out or \
             prepare a new run"
        )));
    }
    let suppliers: HashMap<Uuid, String> = sqlx::query_as::<_, (Uuid, String)>(
        "SELECT p.supplier_id, s.name
           FROM finance.payment_run_payments p
           JOIN purchasing.suppliers s ON s.company_id = p.company_id AND s.id = p.supplier_id
          WHERE p.company_id = $1 AND p.run_id = $2 AND NOT p.removed",
    )
    .bind(company_id)
    .bind(id)
    .fetch_all(&mut *conn)
    .await?
    .into_iter()
    .collect();
    let ids: Vec<Uuid> = suppliers.keys().copied().collect();
    match unmatched(conn, company_id, &ids).await?.iter().next() {
        Some((supplier, paid)) => Err(AppError::Conflict(not_matched(&suppliers[supplier], *paid))),
        None => Ok(()),
    }
}

/// Whether this environment may make payment files.
fn files_allowed(environment: &EnvironmentConfig) -> bool {
    environment.kind == EnvKind::Live
        || std::env::var(ALLOW_FILES_VAR)
            .map(|v| matches!(v.trim(), "1" | "true"))
            .unwrap_or(false)
}

fn not_live() -> AppError {
    AppError::Forbidden(format!(
        "payment files are made and given out only in a live environment (or with \
         {ALLOW_FILES_VAR}=1), so that a copy of live data cannot yield a file the bank accepts"
    ))
}

/// Makes the file of an approved run, once. Exporting again changes nothing.
pub async fn export(
    conn: &mut PgConnection,
    user: &CurrentUser,
    id: Uuid,
    environment: &EnvironmentConfig,
) -> AppResult<PaymentRun> {
    let run = lock(&mut *conn, user.company_id, id).await?;
    if matches!(run.status.as_str(), "exported" | "executed") {
        return load(&mut *conn, user.company_id, id).await;
    }
    if run.status != "approved" {
        return Err(wrong_status(&run, "exported"));
    }
    if !files_allowed(environment) {
        return Err(not_live());
    }
    if run.execution_date < today() {
        return Err(AppError::Conflict(format!(
            "the execution date of payment run {} has passed: cancel it and prepare a new one",
            run.number
        )));
    }
    // An invoice may have been paid by hand since the approval.
    still_open(&mut *conn, user.company_id, id).await?;
    let (iban, bic, _, _) = bank_account(&mut *conn, user.company_id, run.bank_account_id).await?;
    let (name, legal_name): (String, String) =
        sqlx::query_as("SELECT name, legal_name FROM core.companies WHERE id = $1")
            .bind(user.company_id)
            .fetch_one(&mut *conn)
            .await?;
    let detail = load(&mut *conn, user.company_id, id).await?;
    same_accounts(&mut *conn, user.company_id, &detail).await?;
    let debtor = if legal_name.trim().is_empty() {
        name
    } else {
        legal_name
    };
    let order = pain::Order {
        message_id: run.number.clone(),
        created: Utc::now().naive_utc(),
        execution_date: run.execution_date,
        debtor: pain::Party {
            name: debtor,
            iban,
            bic,
        },
        category: Some("SUPP".into()),
        payments: detail
            .payments
            .iter()
            .filter(|p| !p.removed)
            .map(|p| pain::Payment {
                end_to_end_id: p.end_to_end_id.clone(),
                amount: p.amount,
                creditor: pain::Party {
                    name: p.holder.clone(),
                    iban: p.iban.clone(),
                    bic: p.bic.clone(),
                },
                reference: p.remittance.clone(),
                structured: !p.structured.is_empty(),
            })
            .collect(),
    };
    let total: Decimal = order.payments.iter().map(|p| p.amount).sum();
    let xml =
        pain::write(&order, pain::Version::V03).map_err(|e| AppError::Validation(e.to_string()))?;
    sqlx::query(
        "UPDATE finance.payment_runs
            SET status = 'exported', file = $3, exported_by = $4, exported_at = now()
          WHERE company_id = $1 AND id = $2",
    )
    .bind(user.company_id)
    .bind(id)
    .bind(xml.as_bytes())
    .bind(user.user_id)
    .execute(&mut *conn)
    .await?;
    audit::record(
        &mut *conn,
        user,
        "payment_run",
        id,
        "exported",
        serde_json::json!({ "number": run.number, "total": total.to_string() }),
    )
    .await?;
    load(&mut *conn, user.company_id, id).await
}

/// Cancels a run that was not executed. Once its file was made, only with the confirmation that
/// it was not uploaded to the bank.
pub async fn cancel(
    conn: &mut PgConnection,
    user: &CurrentUser,
    id: Uuid,
    input: CancelPaymentRunInput,
) -> AppResult<PaymentRun> {
    let run = lock(&mut *conn, user.company_id, id).await?;
    match run.status.as_str() {
        "draft" | "approved" => {}
        "exported" if input.not_uploaded => {}
        "exported" => {
            return Err(AppError::Conflict(format!(
                "the file of payment run {} was made: confirm that it was not uploaded to the bank",
                run.number
            )));
        }
        _ => return Err(wrong_status(&run, "cancelled")),
    }
    sqlx::query(
        "UPDATE finance.payment_runs
            SET status = 'cancelled', cancelled_by = $3, cancelled_at = now()
          WHERE company_id = $1 AND id = $2",
    )
    .bind(user.company_id)
    .bind(id)
    .bind(user.user_id)
    .execute(&mut *conn)
    .await?;
    set_live(&mut *conn, user.company_id, id, false).await?;
    audit::record(
        &mut *conn,
        user,
        "payment_run",
        id,
        "cancelled",
        serde_json::json!({ "number": run.number, "was": run.status,
                            "not_uploaded": input.not_uploaded }),
    )
    .await?;
    load(&mut *conn, user.company_id, id).await
}

/// Marks the items of the transfers still in a run live or not.
async fn set_live(
    conn: &mut PgConnection,
    company_id: Uuid,
    id: Uuid,
    live: bool,
) -> AppResult<()> {
    sqlx::query(
        "UPDATE finance.payment_run_items i SET live = $3
           FROM finance.payment_run_payments p
          WHERE i.company_id = $1 AND p.company_id = i.company_id AND p.id = i.payment_id
            AND p.run_id = $2 AND NOT p.removed",
    )
    .bind(company_id)
    .bind(id)
    .bind(live)
    .execute(conn)
    .await
    .map_err(|e| match e {
        sqlx::Error::Database(d) if d.is_unique_violation() => {
            AppError::Conflict("an invoice of the run is in another payment run now".into())
        }
        e => e.into(),
    })?;
    Ok(())
}

/// Books an exported run on `date`: the bank account is credited with the total, and each
/// transfer settles its suppliers' invoices less their credit notes. Returns the entry.
pub(crate) async fn execute(
    conn: &mut PgConnection,
    user: &CurrentUser,
    id: Uuid,
    date: NaiveDate,
) -> AppResult<Uuid> {
    let run = lock(&mut *conn, user.company_id, id).await?;
    if run.status != "exported" {
        return Err(wrong_status(&run, "executed"));
    }
    let (_, _, journal_id, bank_account) =
        bank_account(&mut *conn, user.company_id, run.bank_account_id).await?;
    let detail = load(&mut *conn, user.company_id, id).await?;
    let live: Vec<&RunPayment> = detail.payments.iter().filter(|p| !p.removed).collect();
    if live.is_empty() {
        return Err(AppError::Conflict(format!(
            "payment run {} has no transfers left: cancel it",
            run.number
        )));
    }
    let line_ids: Vec<Uuid> = live
        .iter()
        .flat_map(|p| p.items.iter().map(|i| i.line_id))
        .collect();
    let accounts: HashMap<Uuid, Uuid> = sqlx::query_as::<_, (Uuid, Uuid)>(
        "SELECT id, account_id FROM accounting.journal_lines
          WHERE company_id = $1 AND id = ANY($2)",
    )
    .bind(user.company_id)
    .bind(&line_ids)
    .fetch_all(&mut *conn)
    .await?
    .into_iter()
    .collect();
    let total: Decimal = live.iter().map(|p| p.amount).sum();
    let line =
        |account_id: Uuid, label: String, amount: Decimal, supplier: Option<Uuid>| LineInput {
            account_id,
            label,
            debit: amount.max(Decimal::ZERO),
            credit: (-amount).max(Decimal::ZERO),
            currency: None,
            amount_currency: None,
            rate: None,
            partner_type: supplier.map(|_| "supplier".to_string()),
            partner_id: supplier,
            tax_code: None,
            tax_tags: vec![],
            due_date: None,
            analytics: vec![],
        };
    let mut lines = vec![line(bank_account, run.number.clone(), -total, None)];
    // One line per supplier and payable account: what the transfer settles there.
    let mut legs: BTreeMap<(Uuid, Uuid), Decimal> = BTreeMap::new();
    for p in &live {
        for i in &p.items {
            let account = accounts
                .get(&i.line_id)
                .copied()
                .ok_or(AppError::NotFound("journal line"))?;
            *legs.entry((p.supplier_id, account)).or_default() += i.amount;
        }
    }
    let open: Vec<Uuid> = sqlx::query_scalar(
        "SELECT line_id FROM accounting.line_residuals
          WHERE company_id = $1 AND line_id = ANY($2) AND residual <> 0",
    )
    .bind(user.company_id)
    .bind(&line_ids)
    .fetch_all(&mut *conn)
    .await?;
    for (&(supplier, account), &amount) in &legs {
        if !amount.is_zero() {
            lines.push(line(account, run.number.clone(), amount, Some(supplier)));
            continue;
        }
        // Invoices and credit notes that cancel out on an account move no money, but they are
        // settled all the same: two opposite lines carry them, so that undoing the entry opens
        // them again with the rest.
        let (paid, deducted) = live
            .iter()
            .filter(|p| p.supplier_id == supplier)
            .flat_map(|p| p.items.iter())
            .filter(|i| open.contains(&i.line_id) && accounts.get(&i.line_id) == Some(&account))
            .fold((Decimal::ZERO, Decimal::ZERO), |(paid, deducted), i| {
                if i.amount > Decimal::ZERO {
                    (paid + i.amount, deducted)
                } else {
                    (paid, deducted + i.amount)
                }
            });
        if !paid.is_zero() && paid + deducted == Decimal::ZERO {
            lines.push(line(account, run.number.clone(), paid, Some(supplier)));
            lines.push(line(account, run.number.clone(), deducted, Some(supplier)));
        }
    }
    // An execution undone leaves its entry and the reversal: the next one is a new entry.
    let executions: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM accounting.journal_entries
          WHERE company_id = $1 AND source_type = $2 AND source_id = $3",
    )
    .bind(user.company_id)
    .bind(RUN_SOURCE)
    .bind(id)
    .fetch_one(&mut *conn)
    .await?;
    let entry = accounting::post_entry(
        &mut *conn,
        user,
        NewEntry {
            journal_id,
            entry_date: date,
            reference: run.number.clone(),
            memo: format!("Payment run {}", run.number),
            source: Some(Source {
                kind: RUN_SOURCE.into(),
                id,
                purpose: format!("execution {}", executions + 1),
            }),
            lines,
        },
    )
    .await?;
    // Match each supplier's new lines on an account with the items they settle that are open.
    let mut new_lines: BTreeMap<(Uuid, Uuid), Vec<Uuid>> = BTreeMap::new();
    for l in &entry.lines {
        if let Some(supplier) = l.partner_id {
            new_lines
                .entry((supplier, l.account_id))
                .or_default()
                .push(l.id);
        }
    }
    for ((supplier, account), mut ids) in new_lines {
        for p in live.iter().filter(|p| p.supplier_id == supplier) {
            ids.extend(p.items.iter().map(|i| i.line_id).filter(|line_id| {
                open.contains(line_id) && accounts.get(line_id) == Some(&account)
            }));
        }
        if ids.len() > 1 {
            accounting::reconcile(&mut *conn, user, &ids).await?;
        }
    }
    sqlx::query(
        "UPDATE finance.payment_runs SET status = 'executed', entry_id = $3, executed_at = $4
          WHERE company_id = $1 AND id = $2",
    )
    .bind(user.company_id)
    .bind(id)
    .bind(entry.id)
    .bind(date)
    .execute(&mut *conn)
    .await?;
    set_live(&mut *conn, user.company_id, id, false).await?;
    audit::record(
        &mut *conn,
        user,
        "payment_run",
        id,
        "executed",
        serde_json::json!({ "number": run.number, "date": date, "entry_id": entry.id,
                            "total": total.to_string() }),
    )
    .await?;
    Ok(entry.id)
}

/// Takes a run back to exported when the entry that executed it is undone (its statement line
/// was unbooked): its invoices are in the run again.
pub(crate) async fn unexecute(
    conn: &mut PgConnection,
    user: &CurrentUser,
    entry_id: Uuid,
) -> AppResult<()> {
    let run: Option<(Uuid, String)> = sqlx::query_as(
        "SELECT id, number FROM finance.payment_runs
          WHERE company_id = $1 AND entry_id = $2 FOR UPDATE",
    )
    .bind(user.company_id)
    .bind(entry_id)
    .fetch_optional(&mut *conn)
    .await?;
    let Some((id, number)) = run else {
        return Ok(());
    };
    sqlx::query(
        "UPDATE finance.payment_runs SET status = 'exported', entry_id = NULL, executed_at = NULL
          WHERE company_id = $1 AND id = $2",
    )
    .bind(user.company_id)
    .bind(id)
    .execute(&mut *conn)
    .await?;
    set_live(&mut *conn, user.company_id, id, true).await?;
    audit::record(
        &mut *conn,
        user,
        "payment_run",
        id,
        "execution_undone",
        serde_json::json!({ "number": number, "entry_id": entry_id }),
    )
    .await?;
    Ok(())
}

/// Undoes the execution of a run that was booked by hand: its entry is reversed after its matches
/// are undone, and the run is exported again. A run on a bank statement is undone there.
async fn undo_execution(
    conn: &mut PgConnection,
    user: &CurrentUser,
    id: Uuid,
) -> AppResult<PaymentRun> {
    let entry = load(&mut *conn, user.company_id, id)
        .await?
        .summary
        .entry_id;
    // The entry before the run, in the order the undo of a movement locks them.
    if let Some(e) = entry {
        accounting::posting::lock_posted_entry(&mut *conn, user.company_id, e).await?;
    }
    let run = lock(&mut *conn, user.company_id, id).await?;
    let now = load(&mut *conn, user.company_id, id)
        .await?
        .summary
        .entry_id;
    let Some(entry) = entry.filter(|_| now == entry) else {
        return Err(wrong_status(&run, "taken back to exported"));
    };
    let on_statement: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM finance.bank_statement_lines b
                          JOIN accounting.journal_lines l
                            ON l.company_id = b.company_id AND l.id = b.ledger_line_id
                         WHERE b.company_id = $1 AND l.entry_id = $2)",
    )
    .bind(user.company_id)
    .bind(entry)
    .fetch_one(&mut *conn)
    .await?;
    if on_statement {
        return Err(AppError::Conflict(format!(
            "payment run {} is on a bank statement: undo its movement there first",
            run.number
        )));
    }
    // Its reversal can be reversed as well: the payment is booked again then.
    let reversed: bool = sqlx::query_scalar("SELECT accounting.is_reversed($1, $2)")
        .bind(user.company_id)
        .bind(entry)
        .fetch_one(&mut *conn)
        .await?;
    if !reversed {
        crate::bank::reverse_booking(&mut *conn, user, entry).await?;
    }
    unexecute(&mut *conn, user, entry).await?;
    load(&mut *conn, user.company_id, id).await
}

/// The exported runs of a bank account that a statement line of `amount` (negative: money out)
/// can execute: those with that total.
pub(crate) async fn for_statement_line(
    conn: &mut PgConnection,
    company_id: Uuid,
    bank_account_id: Uuid,
    amount: Decimal,
) -> AppResult<Vec<PaymentRunSummary>> {
    if amount >= Decimal::ZERO {
        return Ok(vec![]);
    }
    let runs = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT * FROM ({SUMMARY} WHERE r.company_id = $1 AND r.bank_account_id = $2
                                    AND r.status = 'exported') x
          WHERE x.total = $3 ORDER BY x.execution_date, x.number"
    )))
    .bind(company_id)
    .bind(bank_account_id)
    .bind(-amount)
    .fetch_all(conn)
    .await?;
    Ok(runs)
}

/// Refuses to change the IBAN, currency, journal or state of a bank account that a run that is not
/// executed or cancelled pays from: its file names the account, and its execution books on it.
pub(crate) async fn refuse_if_account_in_run(
    conn: &mut PgConnection,
    company_id: Uuid,
    bank_account_id: Uuid,
) -> AppResult<()> {
    let run: Option<String> = sqlx::query_scalar(
        "SELECT number FROM finance.payment_runs
          WHERE company_id = $1 AND bank_account_id = $2
            AND status IN ('draft', 'approved', 'exported')
          ORDER BY number LIMIT 1",
    )
    .bind(company_id)
    .bind(bank_account_id)
    .fetch_optional(conn)
    .await?;
    match run {
        Some(number) => Err(AppError::Conflict(format!(
            "payment run {number} pays from this account: execute or cancel it before the \
             account changes"
        ))),
        None => Ok(()),
    }
}

/// Whether supplier invoices are in a live run, by id: their payment state is `in_payment`.
pub(crate) async fn in_payment(
    conn: &mut PgConnection,
    company_id: Uuid,
    ids: &[Uuid],
) -> AppResult<Vec<Uuid>> {
    Ok(sqlx::query_scalar(
        "SELECT DISTINCT invoice_id FROM finance.payment_run_items
          WHERE company_id = $1 AND invoice_id = ANY($2) AND live",
    )
    .bind(company_id)
    .bind(ids)
    .fetch_all(conn)
    .await?)
}

/// The payment run an invoice is in, refusing a change while it is.
pub(crate) async fn refuse_if_in_run(
    conn: &mut PgConnection,
    company_id: Uuid,
    invoice_id: Uuid,
    action: &str,
) -> AppResult<()> {
    let run: Option<String> = sqlx::query_scalar(
        "SELECT r.number FROM finance.payment_run_items i
           JOIN finance.payment_run_payments p ON p.company_id = i.company_id AND p.id = i.payment_id
           JOIN finance.payment_runs r ON r.company_id = p.company_id AND r.id = p.run_id
          WHERE i.company_id = $1 AND i.invoice_id = $2 AND i.live
          LIMIT 1",
    )
    .bind(company_id)
    .bind(invoice_id)
    .fetch_optional(conn)
    .await?;
    match run {
        Some(number) => Err(AppError::Conflict(format!(
            "the invoice is in payment run {number} and cannot be {action}: take its transfer \
             out of the run first"
        ))),
        None => Ok(()),
    }
}

// ---------------------------------------------------------------------------------------------
// Routes
// ---------------------------------------------------------------------------------------------

/// A bank account a run can pay from.
#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct RunBankAccount {
    pub id: Uuid,
    pub iban: String,
    pub journal_code: String,
    pub journal_name: String,
}

/// The bank accounts a payment run can pay from: in euros, with an active journal.
#[utoipa::path(get, path = "/finance/payment-runs/bank-accounts", tag = "finance",
    responses((status = 200, body = Vec<RunBankAccount>), (status = 403, body = ErrorBody)))]
async fn list_run_bank_accounts(
    State(state): State<AppState>,
    user: CurrentUser,
) -> AppResult<Json<Vec<RunBankAccount>>> {
    user.require(Permission::PaymentsWrite)?;
    let mut conn = state.db.acquire().await?;
    let accounts = sqlx::query_as(
        "SELECT b.id, b.iban, j.code AS journal_code, j.name AS journal_name
           FROM finance.bank_accounts b
           JOIN accounting.journals j ON j.company_id = b.company_id AND j.id = b.journal_id
          WHERE b.company_id = $1 AND b.currency = 'EUR' AND b.active AND j.active
            AND j.default_account_id IS NOT NULL
          ORDER BY j.code, b.iban",
    )
    .bind(user.company_id)
    .fetch_all(&mut *conn)
    .await?;
    Ok(Json(accounts))
}

/// The payment runs, newest first.
#[utoipa::path(get, path = "/finance/payment-runs", tag = "finance",
    params(PaymentRunParams),
    responses((status = 200, body = Vec<PaymentRunSummary>), (status = 403, body = ErrorBody),
              (status = 422, body = ErrorBody)))]
async fn list_payment_runs(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(params): Query<PaymentRunParams>,
) -> AppResult<Json<Vec<PaymentRunSummary>>> {
    user.require(Permission::FinanceRead)?;
    if let Some(s) = &params.status
        && !STATUSES.contains(&s.as_str())
    {
        return Err(AppError::Validation(format!(
            "status must be one of {}",
            STATUSES.join(", ")
        )));
    }
    let mut conn = state.db.acquire().await?;
    let runs = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{SUMMARY} WHERE r.company_id = $1 AND ($2::text IS NULL OR r.status = $2)
          ORDER BY r.created_at DESC, r.number DESC LIMIT 200"
    )))
    .bind(user.company_id)
    .bind(params.status)
    .fetch_all(&mut *conn)
    .await?;
    Ok(Json(runs))
}

/// Prepares a payment run from the approved invoices due by a date (audited).
#[utoipa::path(post, path = "/finance/payment-runs", tag = "finance",
    request_body = NewPaymentRun,
    responses((status = 201, body = PaymentRunCreated), (status = 403, body = ErrorBody),
              (status = 404, body = ErrorBody),
              (status = 422, body = ErrorBody, description = "Nothing to pay, or a bad date or account")))]
async fn create_payment_run(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(input): Json<NewPaymentRun>,
) -> AppResult<(StatusCode, Json<PaymentRunCreated>)> {
    user.require(Permission::PaymentsWrite)?;
    let mut tx = state.db.begin().await?;
    let created = create(&mut tx, &user, input).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(created)))
}

/// A payment run with its transfers and the invoices they pay.
#[utoipa::path(get, path = "/finance/payment-runs/{id}", tag = "finance",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = PaymentRun), (status = 403, body = ErrorBody),
              (status = 404, body = ErrorBody)))]
async fn get_payment_run(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<PaymentRun>> {
    user.require(Permission::FinanceRead)?;
    let mut conn = state.db.acquire().await?;
    Ok(Json(load(&mut conn, user.company_id, id).await?))
}

/// Takes a transfer out of a run (audited).
///
/// Allowed in a draft run, or in an exported run when the bank rejected the transfer; the run's
/// file is not given out after that. Its invoices are open again.
#[utoipa::path(post, path = "/finance/payment-runs/{id}/payments/{payment_id}/remove",
    tag = "finance",
    params(("id" = Uuid, Path), ("payment_id" = Uuid, Path)),
    request_body = RemoveRunPaymentInput,
    responses((status = 200, body = PaymentRun), (status = 403, body = ErrorBody),
              (status = 404, body = ErrorBody), (status = 409, body = ErrorBody)))]
async fn remove_run_payment(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, payment_id)): Path<(Uuid, Uuid)>,
    Json(input): Json<RemoveRunPaymentInput>,
) -> AppResult<Json<PaymentRun>> {
    user.require(Permission::PaymentsWrite)?;
    let mut tx = state.db.begin().await?;
    let run = remove_payment(&mut tx, &user, id, payment_id, input).await?;
    tx.commit().await?;
    Ok(Json(run))
}

/// Approves a draft run as a second person (audited).
#[utoipa::path(post, path = "/finance/payment-runs/{id}/approve", tag = "finance",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = PaymentRun), (status = 403, body = ErrorBody),
              (status = 404, body = ErrorBody),
              (status = 409, body = ErrorBody, description = "Not a draft, or an account or invoice changed")))]
async fn approve_payment_run(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<PaymentRun>> {
    user.require(Permission::PaymentsApprove)?;
    let mut tx = state.db.begin().await?;
    let run = approve(&mut tx, &user, id).await?;
    tx.commit().await?;
    Ok(Json(run))
}

/// Makes the credit transfer file of an approved run (audited).
///
/// The SEPA file is made once: exporting again changes nothing.
#[utoipa::path(post, path = "/finance/payment-runs/{id}/export", tag = "finance",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = PaymentRun),
              (status = 403, body = ErrorBody, description = "Not a live environment"),
              (status = 404, body = ErrorBody), (status = 409, body = ErrorBody),
              (status = 422, body = ErrorBody)))]
async fn export_payment_run(
    State(state): State<AppState>,
    user: CurrentUser,
    Extension(environment): Extension<EnvironmentConfig>,
    Path(id): Path<Uuid>,
) -> AppResult<Json<PaymentRun>> {
    user.require(Permission::PaymentsWrite)?;
    let mut tx = state.db.begin().await?;
    let run = export(&mut tx, &user, id, &environment).await?;
    tx.commit().await?;
    Ok(Json(run))
}

/// The run's file (`pain.001.001.03`), the same bytes at every download.
///
/// Refused once it could pay something twice or to the wrong account: the run is cancelled, a
/// transfer was taken out after the file was made, or, before the run was executed, an invoice was
/// paid otherwise or a supplier's account changed.
///
/// Like making it, only in a live environment, or with `ALLOW_PAYMENT_FILES_IN_NON_LIVE` set: a
/// copy of live data keeps the files it copied.
#[utoipa::path(get, path = "/finance/payment-runs/{id}/file", tag = "finance",
    params(("id" = Uuid, Path)),
    responses((status = 200, content_type = "application/xml", body = String),
              (status = 403, body = ErrorBody), (status = 404, body = ErrorBody),
              (status = 409, body = ErrorBody, description = "The file may not be uploaded any more")))]
async fn payment_run_file(
    State(state): State<AppState>,
    user: CurrentUser,
    Extension(environment): Extension<EnvironmentConfig>,
    Path(id): Path<Uuid>,
) -> AppResult<Response> {
    user.require(Permission::PaymentsWrite)?;
    if !files_allowed(&environment) {
        return Err(not_live());
    }
    let mut conn = state.db.acquire().await?;
    let row: Option<(String, Option<Vec<u8>>)> = sqlx::query_as(
        "SELECT number, file FROM finance.payment_runs WHERE company_id = $1 AND id = $2",
    )
    .bind(user.company_id)
    .bind(id)
    .fetch_optional(&mut *conn)
    .await?;
    let (number, file) = row.ok_or(AppError::NotFound("payment run"))?;
    let file = file.ok_or(AppError::NotFound("payment file"))?;
    let run = load(&mut conn, user.company_id, id).await?;
    if run.summary.status == "cancelled" || run.payments.iter().any(|p| p.rejected) {
        return Err(AppError::Conflict(format!(
            "the file of payment run {number} still pays invoices that are open again: do not \
             upload it, prepare a new run"
        )));
    }
    if run.summary.status == "exported" {
        same_accounts(&mut conn, user.company_id, &run).await?;
        still_open(&mut conn, user.company_id, id).await?;
    }
    Response::builder()
        .header(header::CONTENT_TYPE, "application/xml")
        .header(
            header::CONTENT_DISPOSITION,
            format!("attachment; filename=\"{number}.xml\""),
        )
        .body(Body::from(file))
        .map_err(|e| AppError::Internal(e.into()))
}

/// Cancels a run that was not executed (audited); its invoices are open again.
#[utoipa::path(post, path = "/finance/payment-runs/{id}/cancel", tag = "finance",
    params(("id" = Uuid, Path)),
    request_body = CancelPaymentRunInput,
    responses((status = 200, body = PaymentRun), (status = 403, body = ErrorBody),
              (status = 404, body = ErrorBody),
              (status = 409, body = ErrorBody, description = "Executed, or exported without the confirmation")))]
async fn cancel_payment_run(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<CancelPaymentRunInput>,
) -> AppResult<Json<PaymentRun>> {
    user.require(Permission::PaymentsWrite)?;
    let mut tx = state.db.begin().await?;
    let run = cancel(&mut tx, &user, id, input).await?;
    tx.commit().await?;
    Ok(Json(run))
}

/// Books an exported run on the day the bank paid it (audited).
///
/// For a company that imports no statements; with statements, booking the statement line of the
/// batch does this.
#[utoipa::path(post, path = "/finance/payment-runs/{id}/execute", tag = "finance",
    params(("id" = Uuid, Path)),
    request_body = ExecutePaymentRunInput,
    responses((status = 200, body = PaymentRun), (status = 403, body = ErrorBody),
              (status = 404, body = ErrorBody),
              (status = 409, body = ErrorBody, description = "Not exported, or a closed period"),
              (status = 422, body = ErrorBody)))]
async fn execute_payment_run(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<ExecutePaymentRunInput>,
) -> AppResult<Json<PaymentRun>> {
    user.require(Permission::PaymentsWrite)?;
    let mut tx = state.db.begin().await?;
    execute(&mut tx, &user, id, input.date).await?;
    let run = load(&mut tx, user.company_id, id).await?;
    tx.commit().await?;
    Ok(Json(run))
}

/// Undoes the execution of a run that was booked by hand, for example on a wrong day (audited).
///
/// Its entry is reversed and its invoices are in payment again. A run on a bank statement is undone
/// there.
#[utoipa::path(post, path = "/finance/payment-runs/{id}/undo-execution", tag = "finance",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = PaymentRun), (status = 403, body = ErrorBody),
              (status = 404, body = ErrorBody),
              (status = 409, body = ErrorBody, description = "Not executed, on a bank statement, or a closed period")))]
async fn undo_payment_run_execution(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<PaymentRun>> {
    user.require(Permission::PaymentsWrite)?;
    let mut tx = state.db.begin().await?;
    let run = undo_execution(&mut tx, &user, id).await?;
    tx.commit().await?;
    Ok(Json(run))
}
