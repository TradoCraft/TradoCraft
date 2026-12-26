//! Journal entries: drafts, posting and reversal (ADR 0123). This is also the public API that
//! the modules with documents call to post them ([`post_entry`]), in their own transaction.
//!
//! An entry is a draft until it is posted. Posting checks that it balances, that its accounts and
//! journal are active, that every required analytic dimension has a value, and that its date
//! falls in an open period after the lock date. It then gives the entry its number (gapless per
//! journal and year) and adds its lines to the balance projections. A posted entry never
//! changes: a correction is a reversal entry.

use chrono::{DateTime, Datelike, NaiveDate, Utc};
use rust_decimal::{Decimal, RoundingStrategy};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgConnection};
use tradocraft_core::{audit, exchange_rates, new_id, numbering, AppError, AppResult, CurrentUser};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::balances;

/// Largest amount `numeric(18,2)` holds.
fn max_amount() -> Decimal {
    Decimal::new(999_999_999_999_999_999, 2)
}

/// Largest rate `numeric(18,8)` holds.
fn max_rate() -> Decimal {
    Decimal::new(999_999_999_999_999_999, 8)
}

pub const PERIOD_CLOSED: &str = "period_closed";
pub const BEFORE_LOCK_DATE: &str = "before_lock_date";
pub const ALREADY_REVERSED: &str = "already_reversed";

/// One line of an entry to write: a debit or a credit in the company currency.
#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
pub struct LineInput {
    pub account_id: Uuid,
    #[serde(default)]
    pub label: String,
    /// In the company currency. A line has a debit or a credit, never both.
    #[serde(default)]
    #[schema(value_type = String, example = "100.00")]
    pub debit: Decimal,
    #[serde(default)]
    #[schema(value_type = String, example = "0")]
    pub credit: Decimal,
    /// The document currency, when it is not the company currency.
    pub currency: Option<String>,
    /// The amount in `currency`, positive for a debit and negative for a credit. With no debit
    /// and no credit, the company amount is this amount at `rate`.
    #[schema(value_type = Option<String>, example = "108.70")]
    pub amount_currency: Option<Decimal>,
    /// Units of the company currency per unit of `currency`. Without it, the exchange rate of the
    /// entry date is used.
    #[schema(value_type = Option<String>, example = "0.92")]
    pub rate: Option<Decimal>,
    /// customer | supplier
    pub partner_type: Option<String>,
    pub partner_id: Option<Uuid>,
    pub tax_code: Option<String>,
    #[serde(default)]
    pub tax_tags: Vec<String>,
    #[serde(default, deserialize_with = "tradocraft_core::serde_util::opt_date")]
    pub due_date: Option<NaiveDate>,
    /// Analytic accounts of the line, at most one per dimension.
    #[serde(default)]
    pub analytics: Vec<Uuid>,
}

/// The document an entry was generated from. Posting the same source twice returns the entry
/// that is already there.
#[derive(Debug, Clone)]
pub struct Source {
    /// The kind of document, such as `customer_invoice`.
    pub kind: String,
    pub id: Uuid,
    /// What the entry is for, when a document has several (empty for the main entry).
    pub purpose: String,
}

/// An entry for another module to post through [`post_entry`].
#[derive(Debug, Clone)]
pub struct NewEntry {
    pub journal_id: Uuid,
    pub entry_date: NaiveDate,
    pub reference: String,
    pub memo: String,
    pub source: Option<Source>,
    pub lines: Vec<LineInput>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct LineAnalytic {
    pub dimension_id: Uuid,
    pub dimension_code: String,
    pub analytic_account_id: Uuid,
    pub analytic_code: String,
    pub analytic_name: String,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct JournalLine {
    pub id: Uuid,
    pub line_no: i32,
    pub account_id: Uuid,
    pub account_code: String,
    pub account_name: String,
    pub label: String,
    #[schema(value_type = String)]
    pub debit: Decimal,
    #[schema(value_type = String)]
    pub credit: Decimal,
    #[schema(value_type = Option<String>)]
    pub amount_currency: Option<Decimal>,
    pub currency: Option<String>,
    #[schema(value_type = Option<String>)]
    pub rate: Option<Decimal>,
    pub partner_type: Option<String>,
    pub partner_id: Option<Uuid>,
    pub tax_code: Option<String>,
    pub tax_tags: Vec<String>,
    pub due_date: Option<NaiveDate>,
    pub analytics: Vec<LineAnalytic>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct JournalEntry {
    pub id: Uuid,
    pub journal_id: Uuid,
    pub journal_code: String,
    /// Given when the entry is posted: JOURNAL/YEAR/NNNNN.
    pub number: Option<String>,
    pub entry_date: NaiveDate,
    pub period_id: Option<Uuid>,
    /// draft | posted
    pub status: String,
    pub reference: String,
    pub memo: String,
    pub source_type: Option<String>,
    pub source_id: Option<Uuid>,
    pub purpose: String,
    /// The entry this one reverses.
    pub reversed_of: Option<Uuid>,
    /// The entry that reverses this one.
    pub reversed_by: Option<Uuid>,
    pub created_by: Uuid,
    pub posted_by: Option<Uuid>,
    pub posted_at: Option<DateTime<Utc>>,
    pub version: i64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    #[schema(value_type = String)]
    pub total_debit: Decimal,
    #[schema(value_type = String)]
    pub total_credit: Decimal,
    pub lines: Vec<JournalLine>,
}

#[derive(FromRow)]
struct EntryRow {
    id: Uuid,
    journal_id: Uuid,
    journal_code: String,
    number: Option<String>,
    entry_date: NaiveDate,
    period_id: Option<Uuid>,
    status: String,
    reference: String,
    memo: String,
    source_type: Option<String>,
    source_id: Option<Uuid>,
    purpose: String,
    reversed_of: Option<Uuid>,
    reversed_by: Option<Uuid>,
    created_by: Uuid,
    posted_by: Option<Uuid>,
    posted_at: Option<DateTime<Utc>>,
    version: i64,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

#[derive(FromRow)]
struct LineRow {
    id: Uuid,
    line_no: i32,
    account_id: Uuid,
    account_code: String,
    account_name: String,
    label: String,
    debit: Decimal,
    credit: Decimal,
    amount_currency: Option<Decimal>,
    currency: Option<String>,
    rate: Option<Decimal>,
    partner_type: Option<String>,
    partner_id: Option<Uuid>,
    tax_code: Option<String>,
    tax_tags: Vec<String>,
    due_date: Option<NaiveDate>,
}

#[derive(FromRow)]
struct AnalyticRow {
    line_id: Uuid,
    dimension_id: Uuid,
    dimension_code: String,
    analytic_account_id: Uuid,
    analytic_code: String,
    analytic_name: String,
}

/// Reads an entry with its lines and their analytics.
pub async fn load_entry(
    conn: &mut PgConnection,
    company_id: Uuid,
    id: Uuid,
) -> AppResult<JournalEntry> {
    let row: EntryRow = sqlx::query_as(
        "SELECT e.id, e.journal_id, j.code AS journal_code, e.number, e.entry_date, e.period_id,
                e.status, e.reference, e.memo, e.source_type, e.source_id, e.purpose, e.reversed_of,
                (SELECT r.id FROM accounting.journal_entries r
                  WHERE r.company_id = e.company_id AND r.reversed_of = e.id) AS reversed_by,
                e.created_by, e.posted_by, e.posted_at, e.version, e.created_at, e.updated_at
           FROM accounting.journal_entries e
           JOIN accounting.journals j ON j.company_id = e.company_id AND j.id = e.journal_id
          WHERE e.company_id = $1 AND e.id = $2",
    )
    .bind(company_id)
    .bind(id)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or(AppError::NotFound("journal entry"))?;
    let lines: Vec<LineRow> = sqlx::query_as(
        "SELECT l.id, l.line_no, l.account_id, a.code AS account_code, a.name AS account_name,
                l.label, l.debit, l.credit, l.amount_currency, l.currency::text AS currency, l.rate,
                l.partner_type, l.partner_id, l.tax_code, l.tax_tags, l.due_date
           FROM accounting.journal_lines l
           JOIN accounting.accounts a ON a.company_id = l.company_id AND a.id = l.account_id
          WHERE l.company_id = $1 AND l.entry_id = $2
          ORDER BY l.line_no",
    )
    .bind(company_id)
    .bind(id)
    .fetch_all(&mut *conn)
    .await?;
    let analytics: Vec<AnalyticRow> = sqlx::query_as(
        "SELECT x.line_id, x.dimension_id, d.code AS dimension_code, x.analytic_account_id,
                aa.code AS analytic_code, aa.name AS analytic_name
           FROM accounting.journal_line_analytics x
           JOIN accounting.journal_lines l ON l.company_id = x.company_id AND l.id = x.line_id
           JOIN accounting.analytic_dimensions d ON d.company_id = x.company_id AND d.id = x.dimension_id
           JOIN accounting.analytic_accounts aa ON aa.company_id = x.company_id AND aa.id = x.analytic_account_id
          WHERE x.company_id = $1 AND l.entry_id = $2
          ORDER BY d.code",
    )
    .bind(company_id)
    .bind(id)
    .fetch_all(&mut *conn)
    .await?;
    let total_debit = lines.iter().map(|l| l.debit).sum();
    let total_credit = lines.iter().map(|l| l.credit).sum();
    let lines = lines
        .into_iter()
        .map(|l| JournalLine {
            analytics: analytics
                .iter()
                .filter(|a| a.line_id == l.id)
                .map(|a| LineAnalytic {
                    dimension_id: a.dimension_id,
                    dimension_code: a.dimension_code.clone(),
                    analytic_account_id: a.analytic_account_id,
                    analytic_code: a.analytic_code.clone(),
                    analytic_name: a.analytic_name.clone(),
                })
                .collect(),
            id: l.id,
            line_no: l.line_no,
            account_id: l.account_id,
            account_code: l.account_code,
            account_name: l.account_name,
            label: l.label,
            debit: l.debit,
            credit: l.credit,
            amount_currency: l.amount_currency,
            currency: l.currency,
            rate: l.rate,
            partner_type: l.partner_type,
            partner_id: l.partner_id,
            tax_code: l.tax_code,
            tax_tags: l.tax_tags,
            due_date: l.due_date,
        })
        .collect();
    Ok(JournalEntry {
        id: row.id,
        journal_id: row.journal_id,
        journal_code: row.journal_code,
        number: row.number,
        entry_date: row.entry_date,
        period_id: row.period_id,
        status: row.status,
        reference: row.reference,
        memo: row.memo,
        source_type: row.source_type,
        source_id: row.source_id,
        purpose: row.purpose,
        reversed_of: row.reversed_of,
        reversed_by: row.reversed_by,
        created_by: row.created_by,
        posted_by: row.posted_by,
        posted_at: row.posted_at,
        version: row.version,
        created_at: row.created_at,
        updated_at: row.updated_at,
        total_debit,
        total_credit,
        lines,
    })
}

/// A line checked and converted to the company currency, ready to write.
#[derive(Debug, Clone)]
struct PreparedLine {
    account_id: Uuid,
    label: String,
    debit: Decimal,
    credit: Decimal,
    currency: Option<String>,
    amount_currency: Option<Decimal>,
    rate: Option<Decimal>,
    partner_type: Option<String>,
    partner_id: Option<Uuid>,
    tax_code: Option<String>,
    tax_tags: Vec<String>,
    due_date: Option<NaiveDate>,
    /// (dimension, analytic account)
    analytics: Vec<(Uuid, Uuid)>,
}

fn check_amount(what: &str, n: usize, v: Decimal) -> AppResult<()> {
    if v.normalize().scale() > 2 {
        return Err(AppError::Validation(format!(
            "line {n}: the {what} has at most 2 decimals"
        )));
    }
    if v.abs() > max_amount() {
        return Err(AppError::Validation(format!(
            "line {n}: the {what} is too large"
        )));
    }
    Ok(())
}

/// The pure part of the line checks: amounts, sides, currency fields and partner. `rate` is the
/// rate to use when the line has a currency but gives none.
fn check_line(
    n: usize,
    l: &LineInput,
    company_currency: &str,
    default_rate: Option<Decimal>,
) -> AppResult<PreparedLine> {
    let v = |m: String| AppError::Validation(format!("line {n}: {m}"));
    if l.debit < Decimal::ZERO || l.credit < Decimal::ZERO {
        return Err(v("debit and credit cannot be negative".into()));
    }
    check_amount("debit", n, l.debit)?;
    check_amount("credit", n, l.credit)?;
    if l.debit > Decimal::ZERO && l.credit > Decimal::ZERO {
        return Err(v("a line has a debit or a credit, not both".into()));
    }
    let currency = match l.currency.as_deref().map(str::trim) {
        None | Some("") => None,
        Some(c) => {
            let c = c.to_uppercase();
            if c.len() != 3 || !c.chars().all(|ch| ch.is_ascii_uppercase()) {
                return Err(v("currency must be a three-letter code such as USD".into()));
            }
            (c != company_currency).then_some(c)
        }
    };
    let (mut debit, mut credit) = (l.debit, l.credit);
    let (amount_currency, rate) = match &currency {
        None => {
            if l.rate.is_some() {
                return Err(v("a rate needs a currency".into()));
            }
            (None, None)
        }
        Some(c) => {
            let amount = l
                .amount_currency
                .ok_or_else(|| v(format!("give the amount in {c}")))?;
            check_amount("amount in currency", n, amount)?;
            let rate = match l.rate {
                Some(r) => {
                    if r <= Decimal::ZERO || r > max_rate() || r.normalize().scale() > 8 {
                        return Err(v(
                            "the rate must be more than 0, with at most 8 decimals".into()
                        ));
                    }
                    r
                }
                None => default_rate.ok_or_else(|| v(format!("no rate for {c}")))?,
            };
            if debit.is_zero() && credit.is_zero() {
                let converted = (amount * rate)
                    .round_dp_with_strategy(2, RoundingStrategy::MidpointAwayFromZero);
                if converted.abs() > max_amount() {
                    return Err(v("the converted amount is too large".into()));
                }
                if converted > Decimal::ZERO {
                    debit = converted;
                } else {
                    credit = -converted;
                }
            } else if (debit > Decimal::ZERO && amount < Decimal::ZERO)
                || (credit > Decimal::ZERO && amount > Decimal::ZERO)
            {
                return Err(v(
                    "the amount in currency is positive for a debit and negative for a credit"
                        .into(),
                ));
            }
            (Some(amount), Some(rate))
        }
    };
    if debit.is_zero() && credit.is_zero() {
        return Err(v("a line needs a debit or a credit".into()));
    }
    let partner_type = l
        .partner_type
        .as_deref()
        .map(str::trim)
        .filter(|t| !t.is_empty());
    match (partner_type, l.partner_id) {
        (None, None) => {}
        (Some("customer" | "supplier"), Some(_)) => {}
        (Some(t), Some(_)) if t != "customer" && t != "supplier" => {
            return Err(v("the partner type is customer or supplier".into()))
        }
        _ => return Err(v("give both the partner type and the partner".into())),
    }
    let tax_tags: Vec<String> = l
        .tax_tags
        .iter()
        .map(|t| t.trim().to_string())
        .filter(|t| !t.is_empty())
        .collect();
    if tax_tags.len() > 20 {
        return Err(v("at most 20 tax tags".into()));
    }
    if l.label.chars().count() > 500 {
        return Err(v("the label has at most 500 characters".into()));
    }
    Ok(PreparedLine {
        account_id: l.account_id,
        label: l.label.trim().to_string(),
        debit,
        credit,
        currency,
        amount_currency,
        rate,
        partner_type: partner_type.map(str::to_string),
        partner_id: l.partner_id,
        tax_code: l
            .tax_code
            .as_deref()
            .map(str::trim)
            .filter(|t| !t.is_empty())
            .map(str::to_string),
        tax_tags,
        due_date: l.due_date,
        analytics: Vec::new(),
    })
}

fn check_line_count(lines: &[LineInput]) -> AppResult<()> {
    if lines.len() > 1000 {
        return Err(AppError::Validation(
            "an entry has at most 1000 lines".into(),
        ));
    }
    Ok(())
}

/// Checks the lines against the company's accounts, analytic accounts and rates.
async fn prepare_lines(
    conn: &mut PgConnection,
    company_id: Uuid,
    entry_date: NaiveDate,
    lines: &[LineInput],
) -> AppResult<Vec<PreparedLine>> {
    let company_currency = exchange_rates::company_currency(&mut *conn, company_id).await?;
    let mut out = Vec::with_capacity(lines.len());
    for (i, l) in lines.iter().enumerate() {
        let n = i + 1;
        let needs_rate = l
            .currency
            .as_deref()
            .map(|c| c.trim().to_uppercase())
            .filter(|c| !c.is_empty() && *c != company_currency && l.rate.is_none());
        let default_rate = match needs_rate {
            Some(c) if c.len() == 3 => {
                Some(exchange_rates::rate_on(&mut *conn, company_id, &c, entry_date).await?)
            }
            _ => None,
        };
        let mut p = check_line(n, l, &company_currency, default_rate)?;
        let known: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM accounting.accounts WHERE company_id = $1 AND id = $2)",
        )
        .bind(company_id)
        .bind(l.account_id)
        .fetch_one(&mut *conn)
        .await?;
        if !known {
            return Err(AppError::Validation(format!("line {n}: unknown account")));
        }
        if !l.analytics.is_empty() {
            let found: Vec<(Uuid, Uuid)> = sqlx::query_as(
                "SELECT id, dimension_id FROM accounting.analytic_accounts
                  WHERE company_id = $1 AND id = ANY($2)",
            )
            .bind(company_id)
            .bind(&l.analytics)
            .fetch_all(&mut *conn)
            .await?;
            for a in &l.analytics {
                let Some((_, dim)) = found.iter().find(|f| f.0 == *a) else {
                    return Err(AppError::Validation(format!(
                        "line {n}: unknown analytic account"
                    )));
                };
                if p.analytics.iter().any(|(d, _)| d == dim) {
                    return Err(AppError::Validation(format!(
                        "line {n}: at most one analytic account per dimension"
                    )));
                }
                p.analytics.push((*dim, *a));
            }
        }
        out.push(p);
    }
    Ok(out)
}

async fn write_lines(
    conn: &mut PgConnection,
    company_id: Uuid,
    entry_id: Uuid,
    lines: &[PreparedLine],
) -> AppResult<()> {
    for (i, l) in lines.iter().enumerate() {
        let line_id = new_id();
        sqlx::query(
            "INSERT INTO accounting.journal_lines
                (id, company_id, entry_id, line_no, account_id, label, debit, credit,
                 amount_currency, currency, rate, partner_type, partner_id, tax_code, tax_tags, due_date)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16)",
        )
        .bind(line_id)
        .bind(company_id)
        .bind(entry_id)
        .bind(i as i32 + 1)
        .bind(l.account_id)
        .bind(&l.label)
        .bind(l.debit)
        .bind(l.credit)
        .bind(l.amount_currency)
        .bind(&l.currency)
        .bind(l.rate)
        .bind(&l.partner_type)
        .bind(l.partner_id)
        .bind(&l.tax_code)
        .bind(&l.tax_tags)
        .bind(l.due_date)
        .execute(&mut *conn)
        .await?;
        for (dimension, account) in &l.analytics {
            sqlx::query(
                "INSERT INTO accounting.journal_line_analytics
                    (line_id, company_id, dimension_id, analytic_account_id)
                 VALUES ($1, $2, $3, $4)",
            )
            .bind(line_id)
            .bind(company_id)
            .bind(dimension)
            .bind(account)
            .execute(&mut *conn)
            .await?;
        }
    }
    Ok(())
}

/// The journal, if it belongs to the company and is active.
async fn active_journal(conn: &mut PgConnection, company_id: Uuid, id: Uuid) -> AppResult<()> {
    let active: Option<bool> = sqlx::query_scalar(
        "SELECT active FROM accounting.journals WHERE company_id = $1 AND id = $2",
    )
    .bind(company_id)
    .bind(id)
    .fetch_optional(conn)
    .await?;
    match active {
        None => Err(AppError::Validation("unknown journal".into())),
        Some(false) => Err(AppError::Validation("the journal is not active".into())),
        Some(true) => Ok(()),
    }
}

fn check_text(what: &str, v: &str, max: usize) -> AppResult<()> {
    if v.chars().count() > max {
        return Err(AppError::Validation(format!(
            "the {what} has at most {max} characters"
        )));
    }
    Ok(())
}

/// The header of a draft.
pub struct DraftHeader<'a> {
    pub journal_id: Uuid,
    pub entry_date: NaiveDate,
    pub reference: &'a str,
    pub memo: &'a str,
}

/// Writes a new draft entry; returns its id.
pub async fn create_draft(
    conn: &mut PgConnection,
    user: &CurrentUser,
    header: DraftHeader<'_>,
    lines: &[LineInput],
) -> AppResult<Uuid> {
    insert_entry(conn, user, header, None, None, lines).await
}

async fn insert_entry(
    conn: &mut PgConnection,
    user: &CurrentUser,
    header: DraftHeader<'_>,
    source: Option<&Source>,
    reversed_of: Option<Uuid>,
    lines: &[LineInput],
) -> AppResult<Uuid> {
    check_text("reference", header.reference, 200)?;
    check_text("memo", header.memo, 2000)?;
    // A reversal goes into the journal of the entry it corrects, even if that is no longer
    // active: the posting check exempts it the same way.
    if reversed_of.is_none() {
        active_journal(&mut *conn, user.company_id, header.journal_id).await?;
    }
    // A closing entry has a line per income and expense account, however many there are, and a
    // reversal as many as its entry.
    let closing = source.is_some_and(|s| s.kind == crate::year_end::YEAR_SOURCE);
    if !closing && reversed_of.is_none() {
        check_line_count(lines)?;
    }
    let prepared = prepare_lines(&mut *conn, user.company_id, header.entry_date, lines).await?;
    let id = new_id();
    sqlx::query(
        "INSERT INTO accounting.journal_entries
            (id, company_id, journal_id, entry_date, reference, memo, source_type, source_id,
             purpose, reversed_of, created_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)",
    )
    .bind(id)
    .bind(user.company_id)
    .bind(header.journal_id)
    .bind(header.entry_date)
    .bind(header.reference.trim())
    .bind(header.memo.trim())
    .bind(source.map(|s| s.kind.as_str()))
    .bind(source.map(|s| s.id))
    .bind(source.map(|s| s.purpose.as_str()).unwrap_or(""))
    .bind(reversed_of)
    .bind(user.user_id)
    .execute(&mut *conn)
    .await?;
    write_lines(&mut *conn, user.company_id, id, &prepared).await?;
    Ok(id)
}

/// Replaces the header and lines of a draft (optimistic concurrency on `version`).
pub async fn update_draft(
    conn: &mut PgConnection,
    user: &CurrentUser,
    id: Uuid,
    version: Option<i64>,
    header: DraftHeader<'_>,
    lines: &[LineInput],
) -> AppResult<()> {
    let (status, current) = lock_entry(&mut *conn, user.company_id, id).await?;
    if status != "draft" {
        return Err(AppError::Conflict(
            "a posted entry cannot be changed: reverse it instead".into(),
        ));
    }
    tradocraft_core::concurrency::check_version(version, current, "the entry")?;
    check_text("reference", header.reference, 200)?;
    check_text("memo", header.memo, 2000)?;
    active_journal(&mut *conn, user.company_id, header.journal_id).await?;
    check_line_count(lines)?;
    let prepared = prepare_lines(&mut *conn, user.company_id, header.entry_date, lines).await?;
    sqlx::query(
        "UPDATE accounting.journal_entries
            SET journal_id = $3, entry_date = $4, reference = $5, memo = $6, updated_at = now()
          WHERE company_id = $1 AND id = $2",
    )
    .bind(user.company_id)
    .bind(id)
    .bind(header.journal_id)
    .bind(header.entry_date)
    .bind(header.reference.trim())
    .bind(header.memo.trim())
    .execute(&mut *conn)
    .await?;
    sqlx::query("DELETE FROM accounting.journal_lines WHERE company_id = $1 AND entry_id = $2")
        .bind(user.company_id)
        .bind(id)
        .execute(&mut *conn)
        .await?;
    write_lines(&mut *conn, user.company_id, id, &prepared).await?;
    Ok(())
}

/// Deletes a draft.
pub async fn delete_draft(
    conn: &mut PgConnection,
    user: &CurrentUser,
    id: Uuid,
    version: Option<i64>,
) -> AppResult<()> {
    let (status, current) = lock_entry(&mut *conn, user.company_id, id).await?;
    if status != "draft" {
        return Err(AppError::Conflict(
            "a posted entry cannot be deleted: reverse it instead".into(),
        ));
    }
    tradocraft_core::concurrency::check_version(version, current, "the entry")?;
    sqlx::query("DELETE FROM accounting.journal_entries WHERE company_id = $1 AND id = $2")
        .bind(user.company_id)
        .bind(id)
        .execute(&mut *conn)
        .await?;
    Ok(())
}

/// Locks an entry; returns its status and version.
async fn lock_entry(
    conn: &mut PgConnection,
    company_id: Uuid,
    id: Uuid,
) -> AppResult<(String, i64)> {
    sqlx::query_as(
        "SELECT status, version FROM accounting.journal_entries
          WHERE company_id = $1 AND id = $2 FOR UPDATE",
    )
    .bind(company_id)
    .bind(id)
    .fetch_optional(conn)
    .await?
    .ok_or(AppError::NotFound("journal entry"))
}

/// The open period that holds `date`, locked against closing until the transaction ends. Refuses
/// a date in a closed or locked period, on or before the lock date, or in no period at all.
pub async fn open_period(
    conn: &mut PgConnection,
    company_id: Uuid,
    date: NaiveDate,
) -> AppResult<Uuid> {
    let lock_date: Option<NaiveDate> = sqlx::query_scalar(
        "SELECT lock_date FROM accounting.settings WHERE company_id = $1 FOR SHARE",
    )
    .bind(company_id)
    .fetch_optional(&mut *conn)
    .await?
    .flatten();
    if let Some(lock) = lock_date.filter(|l| date <= *l) {
        return Err(AppError::ConflictCode(
            BEFORE_LOCK_DATE,
            format!("{date} is on or before the lock date {lock}: nothing can be posted there"),
        ));
    }
    let period: Option<(Uuid, String)> = sqlx::query_as(
        "SELECT id, status FROM accounting.fiscal_periods
          WHERE company_id = $1 AND $2 BETWEEN start_date AND end_date FOR SHARE",
    )
    .bind(company_id)
    .bind(date)
    .fetch_optional(&mut *conn)
    .await?;
    match period {
        None => Err(AppError::Validation(format!(
            "no fiscal period holds {date}: create the fiscal year first"
        ))),
        Some((_, status)) if status != "open" => Err(AppError::ConflictCode(
            PERIOD_CLOSED,
            format!("the period that holds {date} is {status}: nothing can be posted there"),
        )),
        Some((id, _)) => Ok(id),
    }
}

/// The period that holds `date`, whatever its status.
async fn period_of(conn: &mut PgConnection, company_id: Uuid, date: NaiveDate) -> AppResult<Uuid> {
    sqlx::query_scalar(
        "SELECT id FROM accounting.fiscal_periods
          WHERE company_id = $1 AND $2 BETWEEN start_date AND end_date FOR SHARE",
    )
    .bind(company_id)
    .bind(date)
    .fetch_optional(conn)
    .await?
    .ok_or(AppError::NotFound("fiscal period"))
}

/// How strictly a draft is checked before it is posted.
#[derive(Clone, Copy, PartialEq)]
enum Checks {
    /// Every rule: active accounts and analytic accounts, required dimensions.
    Full,
    /// As `Full`, but the analytic accounts may have been switched off since they were chosen.
    Document,
    /// A reversal copies a posted entry: it may use accounts deactivated since, and needs no
    /// dimension that was made required since.
    Reversal,
    /// As `Reversal`, for the entry that closes a fiscal year or takes that back: it also goes
    /// into a period that is no longer open, and before the lock date.
    Closing,
}

impl Checks {
    /// Whether what the entry uses may have been switched off since.
    fn lenient(self) -> bool {
        matches!(self, Checks::Reversal | Checks::Closing)
    }
}

/// Posts a draft: checks it, numbers it and adds it to the balances. Returns its number.
pub async fn post_draft(
    conn: &mut PgConnection,
    user: &CurrentUser,
    id: Uuid,
) -> AppResult<String> {
    post_checked(conn, user, id, None, Checks::Full).await
}

async fn post_checked(
    conn: &mut PgConnection,
    user: &CurrentUser,
    id: Uuid,
    version: Option<i64>,
    checks: Checks,
) -> AppResult<String> {
    let company_id = user.company_id;
    let (status, current) = lock_entry(&mut *conn, company_id, id).await?;
    if status != "draft" {
        return Err(AppError::Conflict("the entry is already posted".into()));
    }
    tradocraft_core::concurrency::check_version(version, current, "the entry")?;
    let (journal_id, journal_code, journal_active, entry_date): (Uuid, String, bool, NaiveDate) =
        sqlx::query_as(
            "SELECT j.id, j.code, j.active, e.entry_date
               FROM accounting.journal_entries e
               JOIN accounting.journals j ON j.company_id = e.company_id AND j.id = e.journal_id
              WHERE e.company_id = $1 AND e.id = $2",
        )
        .bind(company_id)
        .bind(id)
        .fetch_one(&mut *conn)
        .await?;
    if !journal_active && !checks.lenient() {
        return Err(AppError::Validation(format!(
            "the journal {journal_code} is not active"
        )));
    }
    let (debit, credit, count): (Decimal, Decimal, i64) = sqlx::query_as(
        "SELECT COALESCE(sum(debit), 0), COALESCE(sum(credit), 0), count(*)
           FROM accounting.journal_lines WHERE company_id = $1 AND entry_id = $2",
    )
    .bind(company_id)
    .bind(id)
    .fetch_one(&mut *conn)
    .await?;
    if count < 2 {
        return Err(AppError::Validation(
            "an entry needs at least two lines".into(),
        ));
    }
    if debit != credit {
        return Err(AppError::Validation(format!(
            "the entry does not balance: debit {debit}, credit {credit}"
        )));
    }
    if !checks.lenient() {
        // Hold the accounts and analytic accounts used until the posting commits, so an edit of
        // their kind or state cannot slip in between these checks and the post.
        sqlx::query(
            "SELECT 1 FROM accounting.accounts
              WHERE company_id = $1
                AND id IN (SELECT account_id FROM accounting.journal_lines
                            WHERE company_id = $1 AND entry_id = $2)
              ORDER BY id FOR SHARE",
        )
        .bind(company_id)
        .bind(id)
        .execute(&mut *conn)
        .await?;
        sqlx::query(
            "SELECT 1 FROM accounting.analytic_accounts
              WHERE company_id = $1
                AND id IN (SELECT x.analytic_account_id FROM accounting.journal_line_analytics x
                             JOIN accounting.journal_lines l
                               ON l.company_id = x.company_id AND l.id = x.line_id
                            WHERE x.company_id = $1 AND l.entry_id = $2)
              ORDER BY id FOR SHARE",
        )
        .bind(company_id)
        .bind(id)
        .execute(&mut *conn)
        .await?;
        let inactive: Option<(i32, String)> = sqlx::query_as(
            "SELECT l.line_no, a.code FROM accounting.journal_lines l
               JOIN accounting.accounts a ON a.company_id = l.company_id AND a.id = l.account_id
              WHERE l.company_id = $1 AND l.entry_id = $2 AND NOT a.active
              ORDER BY l.line_no LIMIT 1",
        )
        .bind(company_id)
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
        if let Some((n, code)) = inactive {
            return Err(AppError::Validation(format!(
                "line {n}: the account {code} is not active"
            )));
        }
        let inactive: Option<(i32, String)> = sqlx::query_as(
            "SELECT l.line_no, aa.code FROM accounting.journal_lines l
               JOIN accounting.journal_line_analytics x ON x.company_id = l.company_id AND x.line_id = l.id
               JOIN accounting.analytic_accounts aa ON aa.company_id = x.company_id AND aa.id = x.analytic_account_id
              WHERE l.company_id = $1 AND l.entry_id = $2 AND NOT aa.active
              ORDER BY l.line_no LIMIT 1",
        )
        .bind(company_id)
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
        if let Some((n, code)) = inactive.filter(|_| checks == Checks::Full) {
            return Err(AppError::Validation(format!(
                "line {n}: the analytic account {code} is not active"
            )));
        }
        let missing: Option<(i32, String, String)> = sqlx::query_as(
            "SELECT l.line_no, a.code, d.code FROM accounting.journal_lines l
               JOIN accounting.accounts a ON a.company_id = l.company_id AND a.id = l.account_id
               JOIN accounting.analytic_requirements r
                 ON r.company_id = l.company_id AND (r.account_id = a.id OR r.account_kind = a.kind)
               JOIN accounting.analytic_dimensions d
                 ON d.company_id = r.company_id AND d.id = r.dimension_id AND d.active
              WHERE l.company_id = $1 AND l.entry_id = $2
                AND NOT EXISTS (SELECT 1 FROM accounting.journal_line_analytics x
                                 WHERE x.company_id = l.company_id AND x.line_id = l.id
                                   AND x.dimension_id = r.dimension_id)
              ORDER BY l.line_no, d.code LIMIT 1",
        )
        .bind(company_id)
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
        if let Some((n, account, dimension)) = missing {
            return Err(AppError::Validation(format!(
                "line {n}: the account {account} needs a value for the dimension {dimension}"
            )));
        }
    }
    let period_id = match checks {
        Checks::Closing => period_of(&mut *conn, company_id, entry_date).await?,
        _ => open_period(&mut *conn, company_id, entry_date).await?,
    };
    let year = entry_date.year();
    let seq = numbering::next_number(
        &mut *conn,
        company_id,
        &format!("journal:{journal_id}"),
        year,
    )
    .await?;
    let number = format!("{journal_code}/{year}/{seq:05}");
    sqlx::query(
        "UPDATE accounting.journal_entries
            SET status = 'posted', number = $3, period_id = $4, posted_by = $5, posted_at = now(),
                updated_at = now()
          WHERE company_id = $1 AND id = $2",
    )
    .bind(company_id)
    .bind(id)
    .bind(&number)
    .bind(period_id)
    .bind(user.user_id)
    .execute(&mut *conn)
    .await?;
    balances::add_entry(&mut *conn, company_id, id, period_id).await?;
    audit::record(
        &mut *conn,
        user,
        "journal_entry",
        id,
        "posted",
        serde_json::json!({ "number": number, "entry_date": entry_date, "debit": debit.to_string() }),
    )
    .await?;
    Ok(number)
}

/// Posts a draft the user edited (with its version).
pub async fn post_draft_version(
    conn: &mut PgConnection,
    user: &CurrentUser,
    id: Uuid,
    version: Option<i64>,
) -> AppResult<String> {
    post_checked(conn, user, id, version, Checks::Full).await
}

/// Reverses a posted entry with a new posted entry that swaps every debit and credit, dated
/// `date` (default: the date of the original). Returns the reversal's id.
/// Records that `reversed_by` took back part of entry `entry_id` (the reversal of one stock move
/// of a shipment, say), so the entry can no longer be reversed by hand. The caller holds the lock
/// of `entry_id` (see [`lock_posted_entry`]).
pub async fn record_partial_reversal(
    conn: &mut PgConnection,
    company_id: Uuid,
    entry_id: Uuid,
    reversed_by: Uuid,
) -> AppResult<()> {
    sqlx::query(
        "INSERT INTO accounting.partial_reversals (entry_id, reversed_by, company_id)
         VALUES ($1, $2, $3) ON CONFLICT DO NOTHING",
    )
    .bind(entry_id)
    .bind(reversed_by)
    .bind(company_id)
    .execute(conn)
    .await?;
    Ok(())
}

/// Locks a posted entry for the rest of the transaction, as a reversal by hand does, and tells
/// whether it still stands: not reversed. Read after the lock, so a reversal that committed while
/// waiting counts.
pub async fn lock_posted_entry(
    conn: &mut PgConnection,
    company_id: Uuid,
    entry_id: Uuid,
) -> AppResult<bool> {
    lock_entry(&mut *conn, company_id, entry_id).await?;
    Ok(sqlx::query_scalar(
        "SELECT e.status = 'posted'
                AND NOT EXISTS (SELECT 1 FROM accounting.journal_entries r
                                 WHERE r.company_id = e.company_id AND r.reversed_of = e.id)
           FROM accounting.journal_entries e WHERE e.company_id = $1 AND e.id = $2",
    )
    .bind(company_id)
    .bind(entry_id)
    .fetch_one(conn)
    .await?)
}

pub async fn reverse_entry(
    conn: &mut PgConnection,
    user: &CurrentUser,
    id: Uuid,
    date: Option<NaiveDate>,
    memo: Option<&str>,
) -> AppResult<Uuid> {
    reverse(conn, user, id, date, memo, Checks::Reversal).await
}

/// [`reverse_entry`] for the closing entry of a fiscal year, on its own day.
pub(crate) async fn reverse_closing_entry(
    conn: &mut PgConnection,
    user: &CurrentUser,
    id: Uuid,
) -> AppResult<Uuid> {
    reverse(conn, user, id, None, None, Checks::Closing).await
}

async fn reverse(
    conn: &mut PgConnection,
    user: &CurrentUser,
    id: Uuid,
    date: Option<NaiveDate>,
    memo: Option<&str>,
    checks: Checks,
) -> AppResult<Uuid> {
    let (status, _) = lock_entry(&mut *conn, user.company_id, id).await?;
    if status != "posted" {
        return Err(AppError::Conflict(
            "only a posted entry can be reversed; delete the draft instead".into(),
        ));
    }
    let original = load_entry(&mut *conn, user.company_id, id).await?;
    if original.reversed_by.is_some() {
        return Err(AppError::ConflictCode(
            ALREADY_REVERSED,
            format!(
                "{} is already reversed",
                original.number.as_deref().unwrap_or_default()
            ),
        ));
    }
    let partly: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM accounting.partial_reversals
                         WHERE company_id = $1 AND entry_id = $2)",
    )
    .bind(user.company_id)
    .bind(id)
    .fetch_one(&mut *conn)
    .await?;
    if partly {
        return Err(AppError::ConflictCode(
            ALREADY_REVERSED,
            format!(
                "{} was already reversed in part by a later document (the reversal of a stock \
                 move); post a correcting entry instead",
                original.number.as_deref().unwrap_or_default()
            ),
        ));
    }
    if crate::reconcile::entry_is_reconciled(&mut *conn, user.company_id, id).await? {
        return Err(AppError::Conflict(format!(
            "{} is reconciled: undo its reconciliations first",
            original.number.as_deref().unwrap_or_default()
        )));
    }
    let number = original.number.clone().unwrap_or_default();
    let lines: Vec<LineInput> = original
        .lines
        .iter()
        .map(|l| LineInput {
            account_id: l.account_id,
            label: l.label.clone(),
            debit: l.credit,
            credit: l.debit,
            currency: l.currency.clone(),
            amount_currency: l.amount_currency.map(|a| -a),
            rate: l.rate,
            partner_type: l.partner_type.clone(),
            partner_id: l.partner_id,
            tax_code: l.tax_code.clone(),
            tax_tags: l.tax_tags.clone(),
            due_date: l.due_date,
            analytics: l.analytics.iter().map(|a| a.analytic_account_id).collect(),
        })
        .collect();
    let default_memo = format!("Reversal of {number}");
    let source = Source {
        kind: "journal_entry".into(),
        id,
        purpose: "reversal".into(),
    };
    let reversal = insert_entry(
        &mut *conn,
        user,
        DraftHeader {
            journal_id: original.journal_id,
            entry_date: date.unwrap_or(original.entry_date),
            reference: &number,
            memo: memo
                .filter(|m| !m.trim().is_empty())
                .unwrap_or(&default_memo),
        },
        Some(&source),
        Some(id),
        &lines,
    )
    .await?;
    post_checked(&mut *conn, user, reversal, None, checks).await?;
    crate::vat_details::take_vat_back(&mut *conn, user.company_id, reversal, id).await?;
    crate::reconcile::reconcile_reversal(&mut *conn, user, id, reversal).await?;
    audit::record(
        &mut *conn,
        user,
        "journal_entry",
        id,
        "reversed",
        serde_json::json!({ "number": number, "reversal": reversal }),
    )
    .await?;
    Ok(reversal)
}

/// Writes and posts an entry generated from a document, in the caller's transaction. If the
/// source already has an entry for this purpose, that entry is returned and nothing is written.
pub async fn post_entry(
    conn: &mut PgConnection,
    user: &CurrentUser,
    entry: NewEntry,
) -> AppResult<JournalEntry> {
    post_new(conn, user, entry, Checks::Full).await
}

/// [`post_entry`] for a document that carries analytic accounts itself: they were active when they
/// were chosen, and a project that was closed since does not keep its invoice from being approved,
/// credited or taken back.
pub async fn post_document_entry(
    conn: &mut PgConnection,
    user: &CurrentUser,
    entry: NewEntry,
) -> AppResult<JournalEntry> {
    post_new(conn, user, entry, Checks::Document).await
}

/// [`post_entry`] for the entry that closes a fiscal year.
pub(crate) async fn post_closing_entry(
    conn: &mut PgConnection,
    user: &CurrentUser,
    entry: NewEntry,
) -> AppResult<JournalEntry> {
    post_new(conn, user, entry, Checks::Closing).await
}

async fn post_new(
    conn: &mut PgConnection,
    user: &CurrentUser,
    entry: NewEntry,
    checks: Checks,
) -> AppResult<JournalEntry> {
    if let Some(s) = &entry.source {
        if s.kind.trim().is_empty() {
            return Err(AppError::Validation("the source needs a kind".into()));
        }
        // Serialise posts for the same source, so a concurrent one waits and then finds the
        // entry this one wrote instead of failing on the unique index.
        sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1, 0))")
            .bind(format!(
                "accounting.source:{}:{}:{}:{}",
                user.company_id, s.kind, s.id, s.purpose
            ))
            .execute(&mut *conn)
            .await?;
        let existing: Option<Uuid> = sqlx::query_scalar(
            "SELECT id FROM accounting.journal_entries
              WHERE company_id = $1 AND source_type = $2 AND source_id = $3 AND purpose = $4",
        )
        .bind(user.company_id)
        .bind(&s.kind)
        .bind(s.id)
        .bind(&s.purpose)
        .fetch_optional(&mut *conn)
        .await?;
        if let Some(id) = existing {
            return load_entry(conn, user.company_id, id).await;
        }
    }
    let id = insert_entry(
        &mut *conn,
        user,
        DraftHeader {
            journal_id: entry.journal_id,
            entry_date: entry.entry_date,
            reference: &entry.reference,
            memo: &entry.memo,
        },
        entry.source.as_ref(),
        None,
        &entry.lines,
    )
    .await?;
    post_checked(&mut *conn, user, id, None, checks).await?;
    load_entry(conn, user.company_id, id).await
}

/// The first active journal of a kind (sales, purchase, bank, cash, stock, general, opening,
/// closing), by code. A 422 names the kind when the company has none.
pub async fn journal_of_kind(
    conn: &mut PgConnection,
    company_id: Uuid,
    kind: &str,
) -> AppResult<Uuid> {
    sqlx::query_scalar(
        "SELECT id FROM accounting.journals
          WHERE company_id = $1 AND kind = $2 AND active ORDER BY code LIMIT 1",
    )
    .bind(company_id)
    .bind(kind)
    .fetch_optional(conn)
    .await?
    .ok_or_else(|| {
        AppError::Validation(format!(
            "the company has no active {kind} journal: add one to the accounting settings"
        ))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    fn line(debit: Decimal, credit: Decimal) -> LineInput {
        LineInput {
            account_id: Uuid::nil(),
            debit,
            credit,
            ..Default::default()
        }
    }

    #[test]
    fn a_line_has_one_side() {
        assert!(check_line(1, &line(dec!(10), dec!(0)), "EUR", None).is_ok());
        assert!(check_line(1, &line(dec!(0), dec!(10)), "EUR", None).is_ok());
        assert!(check_line(1, &line(dec!(10), dec!(10)), "EUR", None).is_err());
        assert!(check_line(1, &line(dec!(0), dec!(0)), "EUR", None).is_err());
        assert!(check_line(1, &line(dec!(-1), dec!(0)), "EUR", None).is_err());
        assert!(check_line(1, &line(dec!(1.005), dec!(0)), "EUR", None).is_err());
        assert!(check_line(1, &line(dec!(1.50), dec!(0)), "EUR", None).is_ok());
    }

    #[test]
    fn a_foreign_amount_is_converted_at_the_rate() {
        let mut l = line(dec!(0), dec!(0));
        l.currency = Some("usd".into());
        l.amount_currency = Some(dec!(-100));
        let p = check_line(1, &l, "EUR", Some(dec!(0.92345))).unwrap();
        assert_eq!(p.currency.as_deref(), Some("USD"));
        assert_eq!((p.debit, p.credit), (dec!(0), dec!(92.35)));
        assert_eq!(p.rate, Some(dec!(0.92345)));
        // An explicit rate wins.
        l.rate = Some(dec!(1));
        let p = check_line(1, &l, "EUR", Some(dec!(0.5))).unwrap();
        assert_eq!(p.credit, dec!(100));
        // The sign follows the side.
        let mut l = line(dec!(10), dec!(0));
        l.currency = Some("USD".into());
        l.amount_currency = Some(dec!(-11));
        assert!(check_line(1, &l, "EUR", Some(dec!(0.9))).is_err());
        // The company currency needs no rate and is not stored.
        let mut l = line(dec!(10), dec!(0));
        l.currency = Some("EUR".into());
        l.amount_currency = Some(dec!(10));
        let p = check_line(1, &l, "EUR", None).unwrap();
        assert!(p.currency.is_none() && p.amount_currency.is_none());
        // A foreign line needs its amount.
        let mut l = line(dec!(10), dec!(0));
        l.currency = Some("USD".into());
        assert!(check_line(1, &l, "EUR", Some(dec!(1))).is_err());
    }

    #[test]
    fn a_partner_needs_type_and_id() {
        let mut l = line(dec!(1), dec!(0));
        l.partner_id = Some(Uuid::nil());
        assert!(check_line(1, &l, "EUR", None).is_err());
        l.partner_type = Some("customer".into());
        assert!(check_line(1, &l, "EUR", None).is_ok());
        l.partner_type = Some("employee".into());
        assert!(check_line(1, &l, "EUR", None).is_err());
    }
}
