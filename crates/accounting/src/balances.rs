//! The balance projections (ADR 0123): `account_balances` per account, period and partner, and
//! `analytic_balances` per account, period and analytic account. Both are written in the posting
//! transaction and can be checked against, and rebuilt from, the posted lines. The trial balance
//! and the analytic report read them; the account ledger reads the lines.

use axum::extract::{Path, Query, State};
use axum::Json;
use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgConnection};
use tradocraft_core::{
    audit, exchange_rates, AppError, AppResult, AppState, CurrentUser, Permission,
};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

type ErrorBody = tradocraft_core::error::ErrorBody;

/// Adds the lines of a posted entry to the projections. Rows are written in key order, so two
/// postings that touch the same rows wait for each other instead of deadlocking.
pub(crate) async fn add_entry(
    conn: &mut PgConnection,
    company_id: Uuid,
    entry_id: Uuid,
    period_id: Uuid,
) -> AppResult<()> {
    sqlx::query(
        "INSERT INTO accounting.account_balances (company_id, account_id, period_id, partner_id, debit, credit)
         SELECT company_id, account_id, $3, COALESCE(partner_id, '00000000-0000-0000-0000-000000000000'),
                sum(debit), sum(credit)
           FROM accounting.journal_lines
          WHERE company_id = $1 AND entry_id = $2
          GROUP BY company_id, account_id, COALESCE(partner_id, '00000000-0000-0000-0000-000000000000')
          ORDER BY account_id, 4
         ON CONFLICT (company_id, account_id, period_id, partner_id) DO UPDATE
            SET debit = accounting.account_balances.debit + EXCLUDED.debit,
                credit = accounting.account_balances.credit + EXCLUDED.credit",
    )
    .bind(company_id)
    .bind(entry_id)
    .bind(period_id)
    .execute(&mut *conn)
    .await?;
    sqlx::query(
        "INSERT INTO accounting.analytic_balances (company_id, account_id, period_id, analytic_account_id, debit, credit)
         SELECT l.company_id, l.account_id, $3, x.analytic_account_id, sum(l.debit), sum(l.credit)
           FROM accounting.journal_lines l
           JOIN accounting.journal_line_analytics x ON x.company_id = l.company_id AND x.line_id = l.id
          WHERE l.company_id = $1 AND l.entry_id = $2
          GROUP BY l.company_id, l.account_id, x.analytic_account_id
          ORDER BY l.account_id, x.analytic_account_id
         ON CONFLICT (company_id, account_id, period_id, analytic_account_id) DO UPDATE
            SET debit = accounting.analytic_balances.debit + EXCLUDED.debit,
                credit = accounting.analytic_balances.credit + EXCLUDED.credit",
    )
    .bind(company_id)
    .bind(entry_id)
    .bind(period_id)
    .execute(conn)
    .await?;
    Ok(())
}

/// What the account projection should hold, from the posted lines.
const ACCOUNT_SUMS: &str = "SELECT l.account_id, e.period_id,
        COALESCE(l.partner_id, '00000000-0000-0000-0000-000000000000') AS partner_id,
        sum(l.debit) AS debit, sum(l.credit) AS credit
   FROM accounting.journal_lines l
   JOIN accounting.journal_entries e ON e.company_id = l.company_id AND e.id = l.entry_id
  WHERE l.company_id = $1 AND e.status = 'posted'
  GROUP BY l.account_id, e.period_id, 3";

/// What the analytic projection should hold, from the posted lines.
const ANALYTIC_SUMS: &str = "SELECT l.account_id, e.period_id, x.analytic_account_id,
        sum(l.debit) AS debit, sum(l.credit) AS credit
   FROM accounting.journal_lines l
   JOIN accounting.journal_entries e ON e.company_id = l.company_id AND e.id = l.entry_id
   JOIN accounting.journal_line_analytics x ON x.company_id = l.company_id AND x.line_id = l.id
  WHERE l.company_id = $1 AND e.status = 'posted'
  GROUP BY l.account_id, e.period_id, x.analytic_account_id";

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct LedgerBalanceDifference {
    pub account_id: Uuid,
    pub period_id: Uuid,
    /// The partner (account balances) or the analytic account (analytic balances); the nil uuid
    /// for no partner.
    pub key_id: Uuid,
    #[schema(value_type = String)]
    pub expected_debit: Decimal,
    #[schema(value_type = String)]
    pub expected_credit: Decimal,
    #[schema(value_type = String)]
    pub actual_debit: Decimal,
    #[schema(value_type = String)]
    pub actual_credit: Decimal,
}

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct UnbalancedEntry {
    pub id: Uuid,
    pub number: Option<String>,
    #[schema(value_type = String)]
    pub debit: Decimal,
    #[schema(value_type = String)]
    pub credit: Decimal,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct LedgerIntegrity {
    /// True when the projections match the lines and every posted entry balances.
    pub ok: bool,
    pub account_differences: Vec<LedgerBalanceDifference>,
    pub analytic_differences: Vec<LedgerBalanceDifference>,
    pub unbalanced_entries: Vec<UnbalancedEntry>,
}

pub async fn check(conn: &mut PgConnection, company_id: Uuid) -> AppResult<LedgerIntegrity> {
    let account_differences: Vec<LedgerBalanceDifference> =
        sqlx::query_as(sqlx::AssertSqlSafe(format!(
            "WITH want AS ({ACCOUNT_SUMS}),
              have AS (SELECT account_id, period_id, partner_id, debit, credit
                         FROM accounting.account_balances WHERE company_id = $1)
         SELECT COALESCE(w.account_id, h.account_id) AS account_id,
                COALESCE(w.period_id, h.period_id) AS period_id,
                COALESCE(w.partner_id, h.partner_id) AS key_id,
                COALESCE(w.debit, 0) AS expected_debit, COALESCE(w.credit, 0) AS expected_credit,
                COALESCE(h.debit, 0) AS actual_debit, COALESCE(h.credit, 0) AS actual_credit
           FROM want w
           FULL JOIN have h ON h.account_id = w.account_id AND h.period_id = w.period_id
                           AND h.partner_id = w.partner_id
          WHERE COALESCE(w.debit, 0) <> COALESCE(h.debit, 0)
             OR COALESCE(w.credit, 0) <> COALESCE(h.credit, 0)
          LIMIT 1000"
        )))
        .bind(company_id)
        .fetch_all(&mut *conn)
        .await?;
    let analytic_differences: Vec<LedgerBalanceDifference> =
        sqlx::query_as(sqlx::AssertSqlSafe(format!(
            "WITH want AS ({ANALYTIC_SUMS}),
              have AS (SELECT account_id, period_id, analytic_account_id, debit, credit
                         FROM accounting.analytic_balances WHERE company_id = $1)
         SELECT COALESCE(w.account_id, h.account_id) AS account_id,
                COALESCE(w.period_id, h.period_id) AS period_id,
                COALESCE(w.analytic_account_id, h.analytic_account_id) AS key_id,
                COALESCE(w.debit, 0) AS expected_debit, COALESCE(w.credit, 0) AS expected_credit,
                COALESCE(h.debit, 0) AS actual_debit, COALESCE(h.credit, 0) AS actual_credit
           FROM want w
           FULL JOIN have h ON h.account_id = w.account_id AND h.period_id = w.period_id
                           AND h.analytic_account_id = w.analytic_account_id
          WHERE COALESCE(w.debit, 0) <> COALESCE(h.debit, 0)
             OR COALESCE(w.credit, 0) <> COALESCE(h.credit, 0)
          LIMIT 1000"
        )))
        .bind(company_id)
        .fetch_all(&mut *conn)
        .await?;
    let unbalanced_entries: Vec<UnbalancedEntry> = sqlx::query_as(
        "SELECT e.id, e.number, COALESCE(sum(l.debit), 0) AS debit, COALESCE(sum(l.credit), 0) AS credit
           FROM accounting.journal_entries e
           LEFT JOIN accounting.journal_lines l ON l.company_id = e.company_id AND l.entry_id = e.id
          WHERE e.company_id = $1 AND e.status = 'posted'
          GROUP BY e.id, e.number
         HAVING COALESCE(sum(l.debit), 0) <> COALESCE(sum(l.credit), 0) OR count(l.id) < 2
          LIMIT 1000",
    )
    .bind(company_id)
    .fetch_all(&mut *conn)
    .await?;
    Ok(LedgerIntegrity {
        ok: account_differences.is_empty()
            && analytic_differences.is_empty()
            && unbalanced_entries.is_empty(),
        account_differences,
        analytic_differences,
        unbalanced_entries,
    })
}

#[derive(Debug, Serialize, ToSchema)]
pub struct LedgerRebuilt {
    pub account_rows: u64,
    pub analytic_rows: u64,
}

/// Rebuilds both projections of the company from the posted lines. Postings wait meanwhile.
pub async fn rebuild(conn: &mut PgConnection, company_id: Uuid) -> AppResult<LedgerRebuilt> {
    sqlx::query(
        "LOCK TABLE accounting.account_balances, accounting.analytic_balances IN SHARE ROW EXCLUSIVE MODE",
    )
    .execute(&mut *conn)
    .await?;
    sqlx::query("DELETE FROM accounting.account_balances WHERE company_id = $1")
        .bind(company_id)
        .execute(&mut *conn)
        .await?;
    sqlx::query("DELETE FROM accounting.analytic_balances WHERE company_id = $1")
        .bind(company_id)
        .execute(&mut *conn)
        .await?;
    let account_rows = sqlx::query(sqlx::AssertSqlSafe(format!(
        "INSERT INTO accounting.account_balances (company_id, account_id, period_id, partner_id, debit, credit)
         SELECT $1, s.account_id, s.period_id, s.partner_id, s.debit, s.credit FROM ({ACCOUNT_SUMS}) s"
    )))
    .bind(company_id)
    .execute(&mut *conn)
    .await?
    .rows_affected();
    let analytic_rows = sqlx::query(sqlx::AssertSqlSafe(format!(
        "INSERT INTO accounting.analytic_balances (company_id, account_id, period_id, analytic_account_id, debit, credit)
         SELECT $1, s.account_id, s.period_id, s.analytic_account_id, s.debit, s.credit FROM ({ANALYTIC_SUMS}) s"
    )))
    .bind(company_id)
    .execute(&mut *conn)
    .await?
    .rows_affected();
    Ok(LedgerRebuilt {
        account_rows,
        analytic_rows,
    })
}

/// Compares the balance projections with the posted lines, and lists posted entries that do not
/// balance (there should never be any).
#[utoipa::path(get, path = "/accounting/integrity", tag = "accounting",
    responses((status = 200, body = LedgerIntegrity), (status = 403, body = ErrorBody)))]
pub(crate) async fn integrity(
    State(state): State<AppState>,
    user: CurrentUser,
) -> AppResult<Json<LedgerIntegrity>> {
    user.require(Permission::AccountingRead)?;
    let mut conn = state.db.acquire().await?;
    Ok(Json(check(&mut conn, user.company_id).await?))
}

/// Rebuilds the balance projections from the posted lines (audited).
#[utoipa::path(post, path = "/accounting/rebuild", tag = "accounting",
    responses((status = 200, body = LedgerRebuilt), (status = 403, body = ErrorBody)))]
pub(crate) async fn rebuild_route(
    State(state): State<AppState>,
    user: CurrentUser,
) -> AppResult<Json<LedgerRebuilt>> {
    user.require(Permission::AccountingAdmin)?;
    let mut tx = state.db.begin().await?;
    let done = rebuild(&mut tx, user.company_id).await?;
    audit::record(
        &mut tx,
        &user,
        "accounting_ledger",
        user.company_id,
        "rebuilt",
        serde_json::json!({ "account_rows": done.account_rows, "analytic_rows": done.analytic_rows }),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(done))
}

/// The date range of the periods `from`..`to` of a fiscal year (default: all of them), or of
/// the year that holds today when no year is given.
pub(crate) async fn period_range(
    conn: &mut PgConnection,
    company_id: Uuid,
    fiscal_year_id: Option<Uuid>,
    from_period: Option<i32>,
    to_period: Option<i32>,
) -> AppResult<(Uuid, NaiveDate, NaiveDate)> {
    let year: Uuid = match fiscal_year_id {
        Some(id) => id,
        None => sqlx::query_scalar(
            "SELECT id FROM accounting.fiscal_years
              WHERE company_id = $1 AND CURRENT_DATE BETWEEN start_date AND end_date",
        )
        .bind(company_id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or_else(|| {
            AppError::Validation("no fiscal year holds today: choose a fiscal year".into())
        })?,
    };
    let range: Option<(Option<NaiveDate>, Option<NaiveDate>)> = sqlx::query_as(
        "SELECT min(start_date), max(end_date) FROM accounting.fiscal_periods
          WHERE company_id = $1 AND fiscal_year_id = $2
            AND number >= COALESCE($3, 1) AND number <= COALESCE($4, 2147483647)
         HAVING count(*) > 0",
    )
    .bind(company_id)
    .bind(year)
    .bind(from_period)
    .bind(to_period)
    .fetch_optional(&mut *conn)
    .await?;
    match range {
        Some((Some(from), Some(to))) => Ok((year, from, to)),
        _ => Err(AppError::NotFound("fiscal period")),
    }
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct TrialBalanceParams {
    /// Default: the fiscal year that holds today.
    pub fiscal_year_id: Option<Uuid>,
    /// First period number (default 1).
    pub from_period: Option<i32>,
    /// Last period number (default: the last of the year).
    pub to_period: Option<i32>,
}

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct TrialBalanceLine {
    pub account_id: Uuid,
    pub code: String,
    pub name: String,
    pub kind: String,
    /// Debit minus credit before the first period.
    #[schema(value_type = String)]
    pub opening: Decimal,
    #[schema(value_type = String)]
    pub debit: Decimal,
    #[schema(value_type = String)]
    pub credit: Decimal,
    /// opening + debit - credit
    #[schema(value_type = String)]
    pub closing: Decimal,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct TrialBalance {
    pub fiscal_year_id: Uuid,
    pub from_date: NaiveDate,
    pub to_date: NaiveDate,
    pub currency: String,
    #[schema(value_type = String)]
    pub total_debit: Decimal,
    #[schema(value_type = String)]
    pub total_credit: Decimal,
    pub lines: Vec<TrialBalanceLine>,
}

/// The trial balance from the first day of a period to the last day of one, by account code.
pub(crate) async fn trial_balance_lines(
    conn: &mut PgConnection,
    company_id: Uuid,
    from: NaiveDate,
    to: NaiveDate,
) -> AppResult<Vec<TrialBalanceLine>> {
    Ok(sqlx::query_as(
        "SELECT a.id AS account_id, a.code, a.name, a.kind, s.opening, s.debit, s.credit,
                s.opening + s.debit - s.credit AS closing
           FROM (SELECT b.account_id,
                        COALESCE(sum(b.debit - b.credit) FILTER (WHERE p.end_date < $2), 0) AS opening,
                        COALESCE(sum(b.debit) FILTER (WHERE p.start_date >= $2), 0) AS debit,
                        COALESCE(sum(b.credit) FILTER (WHERE p.start_date >= $2), 0) AS credit
                   FROM accounting.account_balances b
                   JOIN accounting.fiscal_periods p ON p.company_id = b.company_id AND p.id = b.period_id
                  WHERE b.company_id = $1 AND p.end_date <= $3
                  GROUP BY b.account_id) s
           JOIN accounting.accounts a ON a.company_id = $1 AND a.id = s.account_id
          WHERE s.opening <> 0 OR s.debit <> 0 OR s.credit <> 0
          ORDER BY a.code",
    )
    .bind(company_id)
    .bind(from)
    .bind(to)
    .fetch_all(conn)
    .await?)
}

/// Per account: the balance before the periods, the debits and credits in them, and the
/// balance after. Read from the account balance projection.
#[utoipa::path(get, path = "/accounting/trial-balance", tag = "accounting", params(TrialBalanceParams),
    responses((status = 200, body = TrialBalance), (status = 403, body = ErrorBody),
              (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub(crate) async fn trial_balance(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(p): Query<TrialBalanceParams>,
) -> AppResult<Json<TrialBalance>> {
    user.require(Permission::AccountingRead)?;
    let mut conn = state.db.acquire().await?;
    let (year, from, to) = period_range(
        &mut conn,
        user.company_id,
        p.fiscal_year_id,
        p.from_period,
        p.to_period,
    )
    .await?;
    let lines = trial_balance_lines(&mut conn, user.company_id, from, to).await?;
    Ok(Json(TrialBalance {
        fiscal_year_id: year,
        from_date: from,
        to_date: to,
        currency: exchange_rates::company_currency(&mut conn, user.company_id).await?,
        total_debit: lines.iter().map(|l| l.debit).sum(),
        total_credit: lines.iter().map(|l| l.credit).sum(),
        lines,
    }))
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct AnalyticBalanceParams {
    /// The dimension to report on.
    pub dimension_id: Uuid,
    /// Default: the fiscal year that holds today.
    pub fiscal_year_id: Option<Uuid>,
    pub from_period: Option<i32>,
    pub to_period: Option<i32>,
}

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct AnalyticBalanceLine {
    pub analytic_account_id: Uuid,
    pub analytic_code: String,
    pub analytic_name: String,
    pub account_id: Uuid,
    pub account_code: String,
    pub account_name: String,
    #[schema(value_type = String)]
    pub debit: Decimal,
    #[schema(value_type = String)]
    pub credit: Decimal,
    /// debit - credit
    #[schema(value_type = String)]
    pub balance: Decimal,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct AnalyticBalance {
    pub fiscal_year_id: Uuid,
    pub dimension_id: Uuid,
    pub from_date: NaiveDate,
    pub to_date: NaiveDate,
    pub lines: Vec<AnalyticBalanceLine>,
}

/// Debits and credits per value of one analytic dimension and account, over the periods.
#[utoipa::path(get, path = "/accounting/analytic-balances", tag = "accounting", params(AnalyticBalanceParams),
    responses((status = 200, body = AnalyticBalance), (status = 403, body = ErrorBody),
              (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub(crate) async fn analytic_balance(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(p): Query<AnalyticBalanceParams>,
) -> AppResult<Json<AnalyticBalance>> {
    user.require(Permission::AccountingRead)?;
    let mut conn = state.db.acquire().await?;
    let (year, from, to) = period_range(
        &mut conn,
        user.company_id,
        p.fiscal_year_id,
        p.from_period,
        p.to_period,
    )
    .await?;
    let lines = sqlx::query_as(
        "SELECT aa.id AS analytic_account_id, aa.code AS analytic_code, aa.name AS analytic_name,
                a.id AS account_id, a.code AS account_code, a.name AS account_name,
                sum(b.debit) AS debit, sum(b.credit) AS credit, sum(b.debit - b.credit) AS balance
           FROM accounting.analytic_balances b
           JOIN accounting.fiscal_periods p ON p.company_id = b.company_id AND p.id = b.period_id
           JOIN accounting.analytic_accounts aa ON aa.company_id = b.company_id AND aa.id = b.analytic_account_id
           JOIN accounting.accounts a ON a.company_id = b.company_id AND a.id = b.account_id
          WHERE b.company_id = $1 AND aa.dimension_id = $2 AND p.start_date >= $3 AND p.end_date <= $4
          GROUP BY aa.id, aa.code, aa.name, a.id, a.code, a.name
          ORDER BY aa.code, a.code",
    )
    .bind(user.company_id)
    .bind(p.dimension_id)
    .bind(from)
    .bind(to)
    .fetch_all(&mut *conn)
    .await?;
    Ok(Json(AnalyticBalance {
        fiscal_year_id: year,
        dimension_id: p.dimension_id,
        from_date: from,
        to_date: to,
        lines,
    }))
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct AccountLedgerParams {
    #[serde(default, deserialize_with = "tradocraft_core::serde_util::opt_date")]
    pub from: Option<NaiveDate>,
    #[serde(default, deserialize_with = "tradocraft_core::serde_util::opt_date")]
    pub to: Option<NaiveDate>,
    /// Only the lines of this partner.
    pub partner_id: Option<Uuid>,
    /// Only the lines on this analytic account.
    pub analytic_account_id: Option<Uuid>,
    /// Only the lines without a value of this dimension.
    pub without_dimension_id: Option<Uuid>,
    /// Leaves out the entries of closing journals, as the budget report does.
    #[serde(default)]
    pub without_closing: bool,
}

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct AccountLedgerLine {
    pub entry_id: Uuid,
    pub number: String,
    pub entry_date: NaiveDate,
    pub journal_code: String,
    pub line_id: Uuid,
    pub label: String,
    pub reference: String,
    pub partner_type: Option<String>,
    pub partner_id: Option<Uuid>,
    #[schema(value_type = String)]
    pub debit: Decimal,
    #[schema(value_type = String)]
    pub credit: Decimal,
    /// The running balance (debit - credit) after this line.
    #[schema(value_type = String)]
    pub balance: Decimal,
    #[schema(value_type = Option<String>)]
    pub amount_currency: Option<Decimal>,
    pub currency: Option<String>,
    /// The document behind the entry, for the drill-down.
    pub source_type: Option<String>,
    pub source_id: Option<Uuid>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct AccountLedger {
    pub account_id: Uuid,
    pub code: String,
    pub name: String,
    #[schema(value_type = String)]
    pub opening: Decimal,
    #[schema(value_type = String)]
    pub closing: Decimal,
    /// True when there were more lines than the 5000 returned; `closing` still counts them all.
    pub truncated: bool,
    pub lines: Vec<AccountLedgerLine>,
}

/// The lines of an account that a ledger shows, by its partner ($5), analytic account ($6) and the
/// dimension without a value ($7), and without closing entries ($8).
const LEDGER_FILTER: &str = "l.company_id = $1 AND l.account_id = $2 AND e.status = 'posted'
            AND ($4::date IS NULL OR e.entry_date <= $4)
            AND ($5::uuid IS NULL OR l.partner_id = $5)
            AND ($6::uuid IS NULL OR EXISTS (
                 SELECT 1 FROM accounting.journal_line_analytics x
                  WHERE x.company_id = l.company_id AND x.line_id = l.id AND x.analytic_account_id = $6))
            AND ($7::uuid IS NULL OR NOT EXISTS (
                 SELECT 1 FROM accounting.journal_line_analytics x
                  WHERE x.company_id = l.company_id AND x.line_id = l.id AND x.dimension_id = $7))
            AND (NOT $8 OR NOT EXISTS (
                 SELECT 1 FROM accounting.journals c
                  WHERE c.company_id = e.company_id AND c.id = e.journal_id AND c.kind = 'closing'))";

/// The posted lines of an account in date order, with the running balance.
#[utoipa::path(get, path = "/accounting/accounts/{id}/ledger", tag = "accounting",
    params(("id" = Uuid, Path), AccountLedgerParams),
    responses((status = 200, body = AccountLedger), (status = 403, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub(crate) async fn account_ledger(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Query(p): Query<AccountLedgerParams>,
) -> AppResult<Json<AccountLedger>> {
    user.require(Permission::AccountingRead)?;
    // The account, the totals and the lines are read in one snapshot, so an entry posted
    // meanwhile cannot show in the lines but not in the opening and closing balance.
    let mut conn = state.db.begin().await?;
    sqlx::query("SET TRANSACTION ISOLATION LEVEL REPEATABLE READ, READ ONLY")
        .execute(&mut *conn)
        .await?;
    let (code, name): (String, String) = sqlx::query_as(
        "SELECT code, name FROM accounting.accounts WHERE company_id = $1 AND id = $2",
    )
    .bind(user.company_id)
    .bind(id)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or(AppError::NotFound("account"))?;
    let (opening, closing): (Decimal, Decimal) = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT COALESCE(sum(l.debit - l.credit) FILTER (WHERE $3::date IS NOT NULL AND e.entry_date < $3), 0),
                COALESCE(sum(l.debit - l.credit), 0)
           FROM accounting.journal_lines l
           JOIN accounting.journal_entries e ON e.company_id = l.company_id AND e.id = l.entry_id
          WHERE {LEDGER_FILTER}"
    )))
    .bind(user.company_id)
    .bind(id)
    .bind(p.from)
    .bind(p.to)
    .bind(p.partner_id)
    .bind(p.analytic_account_id)
    .bind(p.without_dimension_id)
    .bind(p.without_closing)
    .fetch_one(&mut *conn)
    .await?;
    let mut lines: Vec<AccountLedgerLine> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT e.id AS entry_id, e.number, e.entry_date, j.code AS journal_code, l.id AS line_id,
                l.label, e.reference, l.partner_type, l.partner_id, l.debit, l.credit,
                $9 + sum(l.debit - l.credit) OVER (ORDER BY e.entry_date, e.number, l.line_no) AS balance,
                l.amount_currency, l.currency::text AS currency, e.source_type, e.source_id
           FROM accounting.journal_lines l
           JOIN accounting.journal_entries e ON e.company_id = l.company_id AND e.id = l.entry_id
           JOIN accounting.journals j ON j.company_id = e.company_id AND j.id = e.journal_id
          WHERE {LEDGER_FILTER} AND ($3::date IS NULL OR e.entry_date >= $3)
          ORDER BY e.entry_date, e.number, l.line_no
          LIMIT 5001"
    )))
    .bind(user.company_id)
    .bind(id)
    .bind(p.from)
    .bind(p.to)
    .bind(p.partner_id)
    .bind(p.analytic_account_id)
    .bind(p.without_dimension_id)
    .bind(p.without_closing)
    .bind(opening)
    .fetch_all(&mut *conn)
    .await?;
    let truncated = lines.len() > 5000;
    lines.truncate(5000);
    conn.commit().await?;
    Ok(Json(AccountLedger {
        account_id: id,
        code,
        name,
        opening,
        closing,
        truncated,
        lines,
    }))
}
