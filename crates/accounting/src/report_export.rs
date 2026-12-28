//! The financial reports as files (ADR 0141). Every report becomes one table of typed cells,
//! which is written as CSV or Excel, or printed with the template `financial_report.typ`, so the
//! formats cannot tell different numbers.

use axum::extract::{Path, Query, State};
use axum::http::header;
use axum::response::{IntoResponse, Response};
use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgConnection};
use tradocraft_core::csv_io::protect_formula;
use tradocraft_core::import::{self, CellValue, Format};
use tradocraft_core::translations::{document_labels, Catalogue};
use tradocraft_core::{
    exchange_rates, today, AppError, AppResult, AppState, CurrentUser, DocumentConfig, Permission,
};
use tradocraft_documents::{format_amount, format_date};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::asset_table;
use crate::balances::{period_range, trial_balance_lines};
use crate::budget_report::{self, BudgetAmounts, BudgetReportParams, BudgetReportTotals};
use crate::statements::{self, report_language, snapshot, StatementAccount, StatementParams};
use crate::vat_report;

type ErrorBody = tradocraft_core::error::ErrorBody;

/// Rows of a printed report; a longer one belongs in a spreadsheet.
pub const MAX_PDF_ROWS: i64 = 5_000;
/// Rows of a CSV or Excel file.
const MAX_FILE_ROWS: i64 = 200_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum FinancialReportFormat {
    Pdf,
    Csv,
    Xlsx,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum FinancialReportName {
    TrialBalance,
    ProfitLoss,
    BalanceSheet,
    CashFlow,
    Vat,
    /// The figures of the periodic VAT return of a Belgian company.
    BelgianVatReturn,
    /// Every account with its lines and running balance.
    GeneralLedger,
    /// Every entry per journal.
    Journals,
    /// What each fixed asset cost and what was depreciated, at the start, in the periods and at
    /// the end.
    FixedAssets,
    /// Budget against actual.
    Budget,
}

impl FinancialReportName {
    pub fn code(self) -> &'static str {
        match self {
            Self::TrialBalance => "trial_balance",
            Self::ProfitLoss => "profit_loss",
            Self::BalanceSheet => "balance_sheet",
            Self::CashFlow => "cash_flow",
            Self::Vat => "vat",
            Self::BelgianVatReturn => "belgian_vat_return",
            Self::GeneralLedger => "general_ledger",
            Self::Journals => "journals",
            Self::FixedAssets => "fixed_assets",
            Self::Budget => "budget",
        }
    }
}

#[derive(Debug, Clone, Deserialize, IntoParams)]
pub struct ReportExportParams {
    pub format: FinancialReportFormat,
    /// Default: the fiscal year that holds today.
    pub fiscal_year_id: Option<Uuid>,
    pub from_period: Option<i32>,
    pub to_period: Option<i32>,
    /// The language of the headings; default: that of the company.
    pub language: Option<String>,
    /// Profit and loss, balance sheet, cash flow: as for the report on the screen.
    pub layout_id: Option<Uuid>,
    pub compare: Option<String>,
    pub dimension_id: Option<Uuid>,
    pub analytic_account_id: Option<Uuid>,
    /// Profit and loss, balance sheet, cash flow: leave out the accounts under the lines.
    #[serde(default)]
    pub lines_only: bool,
    /// General ledger: the first account code.
    pub from_account: Option<String>,
    /// General ledger: the last account code, with everything that starts with it.
    pub to_account: Option<String>,
    /// Journals: only this one.
    pub journal_id: Option<Uuid>,
    /// Budget: this one; default: the one of the year that was approved last.
    pub budget_id: Option<Uuid>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
enum Style {
    Plain,
    Heading,
    Line,
    Total,
}

#[derive(Debug, Clone, PartialEq)]
struct Row {
    style: Style,
    level: i32,
    cells: Vec<CellValue>,
}

impl Row {
    fn new(style: Style, level: i32, cells: Vec<CellValue>) -> Row {
        Row {
            style,
            level,
            cells,
        }
    }
}

/// A report as a table. Columns are (heading, is an amount).
#[derive(Debug)]
struct Table {
    title: String,
    /// What it is about: the periods, the layout, a filter.
    subtitle: Vec<String>,
    columns: Vec<(String, bool)>,
    /// The column that is indented by the level of a row.
    indent: usize,
    rows: Vec<Row>,
    notes: Vec<String>,
    /// The analytic value all amounts are of. A CSV or Excel file has no subtitle, so there it is
    /// part of the headings of the amounts.
    scope: Option<String>,
}

/// The headings of a CSV or Excel file.
fn file_header(t: &Table, format: Format) -> Vec<String> {
    let heading = |(label, amount): &(String, bool)| {
        let heading = match &t.scope {
            Some(scope) if *amount => format!("{label} ({scope})"),
            _ => label.clone(),
        };
        // An analytic value can have any code, also one that starts like a formula.
        if format == Format::Csv {
            protect_formula(&heading)
        } else {
            heading
        }
    };
    t.columns.iter().map(heading).collect()
}

fn text(s: &str) -> CellValue {
    CellValue::text(s)
}

fn number(d: Decimal) -> CellValue {
    CellValue::Number(d)
}

fn numbers(amounts: &[Decimal]) -> impl Iterator<Item = CellValue> + '_ {
    amounts.iter().copied().map(number)
}

fn range(from: NaiveDate, to: NaiveDate) -> String {
    format!("{} - {}", format_date(from), format_date(to))
}

/// The headings `financial_report.*` of a language.
struct Labels(Catalogue);

impl Labels {
    fn get(&self, key: &str) -> String {
        self.0.get(&format!("financial_report.{key}")).to_string()
    }

    fn columns(&self, columns: &[(&str, bool)]) -> Vec<(String, bool)> {
        columns.iter().map(|(k, n)| (self.get(k), *n)).collect()
    }
}

fn too_long(limit: i64) -> AppError {
    AppError::Validation(format!(
        "the report has more than {limit} rows: choose fewer periods or accounts{}",
        if limit == MAX_PDF_ROWS {
            ", or a spreadsheet"
        } else {
            ""
        }
    ))
}

async fn trial_balance(
    conn: &mut PgConnection,
    company_id: Uuid,
    p: &ReportExportParams,
    l: &Labels,
) -> AppResult<Table> {
    let (_, from, to) = period_range(
        &mut *conn,
        company_id,
        p.fiscal_year_id,
        p.from_period,
        p.to_period,
    )
    .await?;
    let lines = trial_balance_lines(&mut *conn, company_id, from, to).await?;
    let mut sums = [Decimal::ZERO; 4];
    let mut rows = Vec::new();
    for a in &lines {
        let amounts = [a.opening, a.debit, a.credit, a.closing];
        for (sum, amount) in sums.iter_mut().zip(amounts) {
            *sum += amount;
        }
        let mut cells = vec![text(&a.code), text(&a.name)];
        cells.extend(numbers(&amounts));
        rows.push(Row::new(Style::Plain, 0, cells));
    }
    let mut cells = vec![CellValue::Empty, text(&l.get("total"))];
    cells.extend(numbers(&sums));
    rows.push(Row::new(Style::Total, 0, cells));
    Ok(Table {
        title: l.get("titles.trial_balance"),
        subtitle: vec![range(from, to)],
        columns: l.columns(&[
            ("account", false),
            ("name", false),
            ("opening", true),
            ("debit", true),
            ("credit", true),
            ("closing", true),
        ]),
        indent: 1,
        rows,
        notes: vec![],
        scope: None,
    })
}

async fn statement(
    conn: &mut PgConnection,
    company_id: Uuid,
    kind: &str,
    p: &ReportExportParams,
    l: &Labels,
) -> AppResult<Table> {
    let s = statements::make(
        &mut *conn,
        company_id,
        &StatementParams {
            kind: kind.into(),
            layout_id: p.layout_id,
            fiscal_year_id: p.fiscal_year_id,
            from_period: p.from_period,
            to_period: p.to_period,
            compare: p.compare.clone(),
            dimension_id: p.dimension_id,
            analytic_account_id: p.analytic_account_id,
            language: Some(l.0.language().to_string()),
        },
    )
    .await?;
    let sheet = kind == "balance_sheet";
    let mut columns = l.columns(&[("account", false), ("name", false)]);
    for c in &s.columns {
        columns.push((
            match (c.column_type.as_str(), &c.analytic_name) {
                ("total", _) => l.get("total"),
                ("without_analytic", _) => l.get("without_analytic"),
                (_, Some(name)) => name.clone(),
                _ if sheet => format_date(c.to_date),
                _ => range(c.from_date, c.to_date),
            },
            true,
        ));
    }
    let account_row = |a: &StatementAccount, level: i32| {
        let mut cells = vec![text(&a.code), text(&a.name)];
        cells.extend(numbers(&a.amounts));
        Row::new(Style::Plain, level, cells)
    };
    let mut rows = Vec::new();
    for line in &s.lines {
        let style = match line.line_type.as_str() {
            "heading" => Style::Heading,
            "total" | "cash_closing" => Style::Total,
            _ => Style::Line,
        };
        let mut cells = vec![CellValue::Empty, text(&line.label)];
        if line.amounts.is_empty() {
            cells.resize(columns.len(), CellValue::Empty);
        } else {
            cells.extend(numbers(&line.amounts));
        }
        rows.push(Row::new(style, line.level, cells));
        if !p.lines_only {
            rows.extend(line.accounts.iter().map(|a| account_row(a, line.level + 1)));
        }
    }
    let mut notes = Vec::new();
    if !s.unassigned.is_empty() {
        notes.push(l.get("unassigned_note"));
        let mut cells = vec![CellValue::Empty, text(&l.get("unassigned"))];
        cells.resize(columns.len(), CellValue::Empty);
        rows.push(Row::new(Style::Heading, 0, cells));
        rows.extend(s.unassigned.iter().map(|a| account_row(a, 1)));
    }
    // What the ledger says, whatever the layout adds up. A cash flow statement starts with it.
    if kind != "cash_flow" {
        let mut cells = vec![CellValue::Empty, text(&l.get("ledger_result"))];
        cells.extend(numbers(&s.result));
        rows.push(Row::new(Style::Line, 0, cells));
    }
    let mut subtitle = Vec::new();
    if let Some(main) = s.columns.first() {
        subtitle.push(if sheet {
            format_date(main.to_date)
        } else {
            range(main.from_date, s.columns.last().unwrap_or(main).to_date)
        });
        // With a comparison the last column is an earlier one.
        if p.compare
            .as_deref()
            .is_some_and(|c| c.starts_with("previous"))
            && !sheet
        {
            subtitle[0] = range(main.from_date, main.to_date);
        }
        if sheet && p.compare.as_deref() == Some("periods") {
            subtitle[0] = range(main.from_date, s.columns.last().unwrap_or(main).to_date);
        }
    }
    let mut scope = None;
    if let Some(id) = p.analytic_account_id {
        scope = sqlx::query_scalar::<_, String>(
            "SELECT code || ' ' || name FROM accounting.analytic_accounts
              WHERE company_id = $1 AND id = $2",
        )
        .bind(company_id)
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
        subtitle.extend(scope.clone());
    }
    if s.layout_id.is_some() {
        subtitle.push(s.layout_name.clone());
    }
    Ok(Table {
        title: l.get(&format!("titles.{kind}")),
        subtitle,
        columns,
        indent: 1,
        rows,
        notes,
        scope,
    })
}

async fn vat(
    conn: &mut PgConnection,
    company_id: Uuid,
    p: &ReportExportParams,
    l: &Labels,
) -> AppResult<Table> {
    let r = vat_report::make(
        &mut *conn,
        company_id,
        p.fiscal_year_id,
        p.from_period,
        p.to_period,
    )
    .await?;
    let mut rows: Vec<Row> = r
        .grids
        .iter()
        .map(|g| {
            let mut cells = vec![text(&g.tag), CellValue::Empty];
            cells.extend(numbers(&[g.debit, g.credit, g.balance]));
            Row::new(Style::Plain, 0, cells)
        })
        .collect();
    let mut notes = Vec::new();
    if !r.untagged.is_empty() {
        notes.push(l.get("without_grid_note"));
        let mut cells = vec![CellValue::Empty, text(&l.get("without_grid"))];
        cells.resize(5, CellValue::Empty);
        rows.push(Row::new(Style::Heading, 0, cells));
        for a in &r.untagged {
            let mut cells = vec![CellValue::Empty, text(&format!("{} {}", a.code, a.name))];
            cells.extend(numbers(&[a.debit, a.credit, a.balance]));
            rows.push(Row::new(Style::Plain, 1, cells));
        }
    }
    Ok(Table {
        title: l.get("titles.vat"),
        subtitle: vec![range(r.from_date, r.to_date)],
        columns: l.columns(&[
            ("grid", false),
            ("name", false),
            ("debit", true),
            ("credit", true),
            ("balance", true),
        ]),
        indent: 1,
        rows,
        notes,
        scope: None,
    })
}

async fn belgian_vat_return(
    conn: &mut PgConnection,
    company_id: Uuid,
    p: &ReportExportParams,
    l: &Labels,
    language: &str,
) -> AppResult<Table> {
    let r = crate::belgian_vat::make(
        &mut *conn,
        company_id,
        p.fiscal_year_id,
        p.from_period,
        p.to_period,
        Some(language),
    )
    .await?;
    let rows = r.grids.iter().map(|g| {
        let style = if matches!(g.grid.as_str(), "71" | "72") {
            Style::Total
        } else {
            Style::Plain
        };
        Row::new(
            style,
            0,
            vec![text(&g.grid), text(&g.name), number(g.amount)],
        )
    });
    Ok(Table {
        title: l.get("titles.belgian_vat_return"),
        subtitle: vec![range(r.from_date, r.to_date)],
        rows: rows.collect(),
        columns: l.columns(&[("grid", false), ("name", false), ("amount", true)]),
        indent: 1,
        notes: r.problems.into_iter().map(|p| p.message).collect(),
        scope: None,
    })
}

#[derive(Debug, FromRow)]
struct LedgerLine {
    account_id: Uuid,
    account_code: String,
    account_name: String,
    journal_id: Uuid,
    journal_code: String,
    journal_name: String,
    entry_id: Uuid,
    number: String,
    entry_date: NaiveDate,
    reference: String,
    label: String,
    debit: Decimal,
    credit: Decimal,
}

const LEDGER_LINES: &str =
    "SELECT a.id AS account_id, a.code AS account_code, a.name AS account_name,
        j.id AS journal_id, j.code AS journal_code, j.name AS journal_name,
        e.id AS entry_id, e.number, e.entry_date, e.reference,
        COALESCE(NULLIF(l.label, ''), e.memo) AS label, l.debit, l.credit
   FROM accounting.journal_lines l
   JOIN accounting.journal_entries e ON e.company_id = l.company_id AND e.id = l.entry_id
   JOIN accounting.accounts a ON a.company_id = l.company_id AND a.id = l.account_id
   JOIN accounting.journals j ON j.company_id = e.company_id AND j.id = e.journal_id
  WHERE l.company_id = $1 AND e.status = 'posted' AND e.entry_date BETWEEN $2 AND $3";

async fn general_ledger(
    conn: &mut PgConnection,
    company_id: Uuid,
    p: &ReportExportParams,
    l: &Labels,
    limit: i64,
) -> AppResult<Table> {
    let (_, from, to) = period_range(
        &mut *conn,
        company_id,
        p.fiscal_year_id,
        p.from_period,
        p.to_period,
    )
    .await?;
    let first = p.from_account.as_deref().map(str::trim).unwrap_or_default();
    let last = p.to_account.as_deref().map(str::trim).unwrap_or_default();
    let in_range =
        |code: &str| code >= first && (last.is_empty() || code <= last || code.starts_with(last));
    let lines: Vec<LedgerLine> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{LEDGER_LINES}
            AND a.code COLLATE \"C\" >= $4 AND ($5 = '' OR a.code COLLATE \"C\" <= $5 OR starts_with(a.code, $5))
          ORDER BY a.code, e.entry_date, e.number, l.line_no LIMIT $6"
    )))
    .bind(company_id)
    .bind(from)
    .bind(to)
    .bind(first)
    .bind(last)
    .bind(limit + 1)
    .fetch_all(&mut *conn)
    .await?;
    if lines.len() as i64 > limit {
        return Err(too_long(limit));
    }
    let mut rows = Vec::new();
    let mut lines = lines.into_iter().peekable();
    // An account with only an opening balance belongs in the ledger too.
    for a in trial_balance_lines(&mut *conn, company_id, from, to).await? {
        if !in_range(&a.code) {
            continue;
        }
        let row = |style, name: &str, debit, credit, balance| {
            let mut cells = vec![
                text(&a.code),
                CellValue::Empty,
                CellValue::Empty,
                CellValue::Empty,
            ];
            cells.push(CellValue::Empty);
            cells.push(text(name));
            cells.extend([debit, credit, number(balance)]);
            Row::new(style, 0, cells)
        };
        rows.push(row(
            Style::Line,
            &format!("{} · {}", a.name, l.get("opening")),
            CellValue::Empty,
            CellValue::Empty,
            a.opening,
        ));
        let mut balance = a.opening;
        while let Some(x) = lines.next_if(|x| x.account_id == a.account_id) {
            balance += x.debit - x.credit;
            rows.push(Row::new(
                Style::Plain,
                0,
                vec![
                    text(&a.code),
                    CellValue::Date(x.entry_date),
                    text(&x.number),
                    text(&x.journal_code),
                    text(&x.reference),
                    text(&x.label),
                    amount_or_empty(x.debit),
                    amount_or_empty(x.credit),
                    number(balance),
                ],
            ));
        }
        rows.push(row(
            Style::Total,
            &l.get("closing"),
            number(a.debit),
            number(a.credit),
            a.closing,
        ));
    }
    Ok(Table {
        title: l.get("titles.general_ledger"),
        subtitle: vec![range(from, to)],
        columns: l.columns(&[
            ("account", false),
            ("date", false),
            ("number", false),
            ("journal", false),
            ("reference", false),
            ("description", false),
            ("debit", true),
            ("credit", true),
            ("balance", true),
        ]),
        indent: 5,
        rows,
        notes: vec![],
        scope: None,
    })
}

fn amount_or_empty(d: Decimal) -> CellValue {
    if d.is_zero() {
        CellValue::Empty
    } else {
        number(d)
    }
}

async fn journals(
    conn: &mut PgConnection,
    company_id: Uuid,
    p: &ReportExportParams,
    l: &Labels,
    limit: i64,
) -> AppResult<Table> {
    let (_, from, to) = period_range(
        &mut *conn,
        company_id,
        p.fiscal_year_id,
        p.from_period,
        p.to_period,
    )
    .await?;
    let lines: Vec<LedgerLine> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{LEDGER_LINES} AND ($4::uuid IS NULL OR j.id = $4)
          ORDER BY j.code, e.entry_date, e.number, l.line_no LIMIT $5"
    )))
    .bind(company_id)
    .bind(from)
    .bind(to)
    .bind(p.journal_id)
    .bind(limit + 1)
    .fetch_all(&mut *conn)
    .await?;
    if lines.len() as i64 > limit {
        return Err(too_long(limit));
    }
    let mut rows: Vec<Row> = Vec::new();
    for of_journal in lines.chunk_by(|a, b| a.journal_id == b.journal_id) {
        let (code, name) = (&of_journal[0].journal_code, &of_journal[0].journal_name);
        let with = |label: &str, debit, credit| {
            let mut cells = vec![text(code)];
            cells.resize(6, CellValue::Empty);
            cells.extend([text(label), debit, credit]);
            cells
        };
        rows.push(Row::new(
            Style::Line,
            0,
            with(name, CellValue::Empty, CellValue::Empty),
        ));
        let mut previous = None;
        for x in of_journal {
            // The lines after the first of an entry are indented.
            let starts = previous.replace(x.entry_id) != Some(x.entry_id);
            rows.push(Row::new(
                Style::Plain,
                i32::from(!starts),
                vec![
                    text(code),
                    CellValue::Date(x.entry_date),
                    text(&x.number),
                    text(&x.reference),
                    text(&x.account_code),
                    text(&x.account_name),
                    text(&x.label),
                    amount_or_empty(x.debit),
                    amount_or_empty(x.credit),
                ],
            ));
        }
        rows.push(Row::new(
            Style::Total,
            0,
            with(
                &format!("{} {code}", l.get("total")),
                number(of_journal.iter().map(|x| x.debit).sum()),
                number(of_journal.iter().map(|x| x.credit).sum()),
            ),
        ));
    }
    Ok(Table {
        title: l.get("titles.journals"),
        subtitle: vec![range(from, to)],
        columns: l.columns(&[
            ("journal", false),
            ("date", false),
            ("number", false),
            ("reference", false),
            ("account", false),
            ("name", false),
            ("description", false),
            ("debit", true),
            ("credit", true),
        ]),
        indent: 6,
        rows,
        notes: vec![],
        scope: None,
    })
}

async fn fixed_assets(
    conn: &mut PgConnection,
    company_id: Uuid,
    p: &ReportExportParams,
    l: &Labels,
    limit: i64,
) -> AppResult<Table> {
    let (_, from, to) = period_range(
        &mut *conn,
        company_id,
        p.fiscal_year_id,
        p.from_period,
        p.to_period,
    )
    .await?;
    let assets = asset_table::load(&mut *conn, company_id, from, to, limit + 1).await?;
    if assets.len() as i64 > limit {
        return Err(too_long(limit));
    }
    let total = |label: String, of: &[asset_table::AssetYear]| {
        let mut sums = [Decimal::ZERO; 9];
        for a in of {
            for (sum, amount) in sums.iter_mut().zip(a.amounts()) {
                *sum += amount;
            }
        }
        let mut cells = vec![CellValue::Empty, text(&label)];
        cells.extend(numbers(&sums));
        Row::new(Style::Total, 0, cells)
    };
    let mut rows = Vec::new();
    for of_category in assets.chunk_by(|a, b| a.category_id == b.category_id) {
        let category = &of_category[0].category;
        let mut cells = vec![CellValue::Empty, text(category)];
        cells.resize(11, CellValue::Empty);
        rows.push(Row::new(Style::Line, 0, cells));
        for a in of_category {
            let mut cells = vec![text(&a.number), text(&a.name)];
            cells.extend(numbers(&a.amounts()));
            rows.push(Row::new(Style::Plain, 1, cells));
        }
        rows.push(total(format!("{} {category}", l.get("total")), of_category));
    }
    if !assets.is_empty() {
        rows.push(total(l.get("total"), &assets));
    }
    let notes = asset_table::differences(&mut *conn, company_id, &assets, to)
        .await?
        .into_iter()
        .map(|(account, register, ledger)| {
            format!(
                "{account}: {} {}, {} {}",
                l.get("in_register"),
                format_amount(register),
                l.get("in_ledger"),
                format_amount(ledger)
            )
        })
        .collect();
    Ok(Table {
        title: l.get("titles.fixed_assets"),
        subtitle: vec![range(from, to)],
        columns: l.columns(&[
            ("number", false),
            ("name", false),
            ("cost_opening", true),
            ("cost_added", true),
            ("cost_gone", true),
            ("cost_closing", true),
            ("depreciated_opening", true),
            ("depreciation", true),
            ("depreciated_gone", true),
            ("depreciated_closing", true),
            ("book_value", true),
        ]),
        indent: 1,
        rows,
        notes,
        scope: None,
    })
}

async fn budget(
    conn: &mut PgConnection,
    company_id: Uuid,
    p: &ReportExportParams,
    l: &Labels,
) -> AppResult<Table> {
    let r = budget_report::make(
        &mut *conn,
        company_id,
        &BudgetReportParams {
            budget_id: p.budget_id,
            fiscal_year_id: p.fiscal_year_id,
            from_period: p.from_period,
            to_period: p.to_period,
            dimension_id: p.dimension_id,
            analytic_account_id: p.analytic_account_id,
            language: Some(l.0.language().to_string()),
        },
    )
    .await?;
    // With a dimension its value is in a column of its own, so that a spreadsheet can filter on it.
    let per_value = r.dimension_name.is_some();
    let row = |style, level, value: &str, code: &str, name: &str, a: &BudgetAmounts| {
        let mut cells = Vec::new();
        if per_value {
            cells.push(text(value));
        }
        cells.extend([text(code), text(name)]);
        cells.extend(numbers(&[a.budget, a.actual, a.difference]));
        cells.push(a.percentage.map_or(CellValue::Empty, number));
        Row::new(style, level, cells)
    };
    let totals = |value: &str, t: &BudgetReportTotals| {
        [
            ("budget_income", &t.income),
            ("budget_expense", &t.expense),
            ("budget_result", &t.result),
        ]
        .map(|(key, amounts)| row(Style::Total, 0, value, "", &l.get(key), amounts))
    };
    let mut rows = Vec::new();
    for g in &r.groups {
        let value = match &g.analytic_name {
            Some(name) => name.clone(),
            None => l.get("without_analytic"),
        };
        rows.extend(
            g.lines
                .iter()
                .map(|x| row(Style::Plain, 1, &value, &x.code, &x.name, &x.amounts)),
        );
        if per_value {
            rows.extend(totals(&value, &g.totals));
        }
    }
    rows.extend(totals(&l.get("total"), &r.totals));
    let mut columns = Vec::new();
    columns.extend(r.dimension_name.clone().map(|name| (name, false)));
    columns.extend(l.columns(&[
        ("account", false),
        ("name", false),
        ("budget", true),
        ("actual", true),
        ("difference", true),
        ("percentage", true),
    ]));
    let scope = r.groups.first().and_then(|g| g.analytic_name.clone());
    let scope = scope.filter(|_| p.analytic_account_id.is_some());
    let mut subtitle = vec![range(r.from_date, r.to_date), r.budget_name.clone()];
    if r.budget_status == "draft" {
        subtitle.push(l.get("budget_draft"));
    }
    subtitle.extend(scope.clone());
    Ok(Table {
        title: l.get("titles.budget"),
        subtitle,
        columns,
        indent: if per_value { 2 } else { 1 },
        rows,
        notes: vec![],
        scope,
    })
}

fn print(cell: &CellValue) -> String {
    match cell {
        CellValue::Number(d) => format_amount(*d),
        CellValue::Date(d) => format_date(*d),
        other => other.render().unwrap_or_default(),
    }
}

/// What the template prints: every cell is text already.
fn pdf_data(t: &Table, company: &str, currency: &str, language: &str) -> serde_json::Value {
    let columns: Vec<_> = t
        .columns
        .iter()
        .map(|(label, amount)| {
            serde_json::json!({ "label": label, "align": if *amount { "right" } else { "left" } })
        })
        .collect();
    let rows: Vec<_> = t
        .rows
        .iter()
        .map(|r| {
            serde_json::json!({ "style": r.style, "level": r.level,
                                "cells": r.cells.iter().map(print).collect::<Vec<_>>() })
        })
        .collect();
    serde_json::json!({
        "language": language, "title": t.title, "subtitle": t.subtitle, "company": company,
        "currency": currency, "generated": format_date(today()), "indent": t.indent,
        "columns": columns, "rows": rows, "notes": t.notes,
    })
}

/// A report that is ready to be written to a file; for a PDF, only the printing is left.
pub struct ReportFile {
    /// The name without what comes after the point: `profit-loss`.
    pub stem: String,
    pub extension: &'static str,
    pub content_type: &'static str,
    content: Content,
}

enum Content {
    Ready(Vec<u8>),
    Pdf {
        templates: Box<tradocraft_documents::Templates>,
        data: serde_json::Value,
        labels: Catalogue,
    },
}

impl ReportFile {
    /// The file as a download. Needs no database either.
    pub async fn response(self) -> AppResult<Response> {
        let headers = [
            (header::CONTENT_TYPE, self.content_type.to_string()),
            (
                header::CONTENT_DISPOSITION,
                format!("attachment; filename=\"{}.{}\"", self.stem, self.extension),
            ),
            (header::CACHE_CONTROL, "private, no-store".to_string()),
        ];
        Ok((headers, self.bytes().await?).into_response())
    }

    /// Prints a PDF. Needs no database, so a transaction can end before it.
    pub async fn bytes(self) -> anyhow::Result<Vec<u8>> {
        match self.content {
            Content::Ready(bytes) => Ok(bytes),
            Content::Pdf {
                templates,
                data,
                labels,
            } => {
                tradocraft_documents::render_pdf(&templates, "financial_report", &data, &labels)
                    .await
            }
        }
    }
}

/// Makes a report. The caller checks the permission and gives a transaction with one snapshot.
pub async fn make_file(
    conn: &mut PgConnection,
    documents: &DocumentConfig,
    company_id: Uuid,
    report: FinancialReportName,
    p: &ReportExportParams,
) -> AppResult<ReportFile> {
    let pdf = p.format == FinancialReportFormat::Pdf;
    let limit = if pdf { MAX_PDF_ROWS } else { MAX_FILE_ROWS };
    let language = report_language(&mut *conn, company_id, p.language.as_deref()).await?;
    let labels = document_labels(&mut *conn, company_id, &language).await?;
    let l = Labels(labels.clone());
    use FinancialReportName as R;
    let mut table = match report {
        R::TrialBalance => trial_balance(&mut *conn, company_id, p, &l).await?,
        R::ProfitLoss | R::BalanceSheet | R::CashFlow => {
            statement(&mut *conn, company_id, report.code(), p, &l).await?
        }
        R::Vat => vat(&mut *conn, company_id, p, &l).await?,
        R::BelgianVatReturn => belgian_vat_return(&mut *conn, company_id, p, &l, &language).await?,
        R::GeneralLedger => general_ledger(&mut *conn, company_id, p, &l, limit).await?,
        R::Journals => journals(&mut *conn, company_id, p, &l, limit).await?,
        R::FixedAssets => fixed_assets(&mut *conn, company_id, p, &l, limit).await?,
        R::Budget => budget(&mut *conn, company_id, p, &l).await?,
    };
    if !pdf && matches!(report, R::FixedAssets | R::BelgianVatReturn) {
        notes_as_rows(&mut table);
    }
    write_table(
        conn,
        documents,
        company_id,
        report.code(),
        p.format,
        &language,
        labels,
        table,
    )
    .await
}

/// A file has no notes under the table. Most repeat what the rows show; the others become rows.
fn notes_as_rows(table: &mut Table) {
    for note in &table.notes {
        let cells = vec![CellValue::Empty, text(note)];
        table.rows.push(Row::new(Style::Plain, 0, cells));
    }
}

/// A plain list with a total, for a report of another module.
pub struct ListReport {
    /// Names the file: `belgian_client_listing`.
    pub code: &'static str,
    pub title: String,
    pub subtitle: String,
    /// Headings, and whether the column is an amount.
    pub columns: Vec<(String, bool)>,
    pub rows: Vec<Vec<CellValue>>,
    pub total: Vec<CellValue>,
    pub notes: Vec<String>,
}

/// Writes a list as PDF, CSV or Excel, as the financial reports are.
pub async fn list_file(
    conn: &mut PgConnection,
    documents: &DocumentConfig,
    company_id: Uuid,
    format: FinancialReportFormat,
    language: &str,
    list: ListReport,
) -> AppResult<ReportFile> {
    let labels = document_labels(&mut *conn, company_id, language).await?;
    let mut rows: Vec<Row> = list
        .rows
        .into_iter()
        .map(|cells| Row::new(Style::Plain, 0, cells))
        .collect();
    rows.push(Row::new(Style::Total, 0, list.total));
    let mut table = Table {
        title: list.title,
        subtitle: vec![list.subtitle],
        columns: list.columns,
        indent: 1,
        rows,
        notes: list.notes,
        scope: None,
    };
    if format != FinancialReportFormat::Pdf {
        notes_as_rows(&mut table);
    }
    write_table(
        conn, documents, company_id, list.code, format, language, labels, table,
    )
    .await
}

#[allow(clippy::too_many_arguments)]
async fn write_table(
    conn: &mut PgConnection,
    documents: &DocumentConfig,
    company_id: Uuid,
    code: &str,
    format: FinancialReportFormat,
    language: &str,
    labels: Catalogue,
    table: Table,
) -> AppResult<ReportFile> {
    let file_format = match format {
        FinancialReportFormat::Pdf => None,
        FinancialReportFormat::Csv => Some(Format::Csv),
        FinancialReportFormat::Xlsx => Some(Format::Xlsx),
    };
    let limit = if file_format.is_none() {
        MAX_PDF_ROWS
    } else {
        MAX_FILE_ROWS
    };
    // The rows of openings, totals and headings count too.
    if table.rows.len() as i64 > limit {
        return Err(too_long(limit));
    }
    let stem = code.replace('_', "-");
    if let Some(format) = file_format {
        let header = file_header(&table, format);
        let header: Vec<&str> = header.iter().map(String::as_str).collect();
        let bytes = import::write(
            format,
            code,
            &header,
            table.rows.into_iter().map(|r| r.cells),
        )?;
        return Ok(ReportFile {
            stem,
            extension: format.extension(),
            content_type: format.content_type(),
            content: Content::Ready(bytes),
        });
    }
    let company: String = sqlx::query_scalar("SELECT name FROM core.companies WHERE id = $1")
        .bind(company_id)
        .fetch_one(&mut *conn)
        .await?;
    let currency = exchange_rates::company_currency(&mut *conn, company_id).await?;
    let templates =
        tradocraft_documents::Templates::for_company(&mut *conn, documents, company_id).await?;
    Ok(ReportFile {
        stem,
        extension: "pdf",
        content_type: "application/pdf",
        content: Content::Pdf {
            templates: Box::new(templates),
            data: pdf_data(&table, &company, &currency, language),
            labels,
        },
    })
}

/// A financial report as PDF, CSV or Excel file.
#[utoipa::path(get, path = "/accounting/reports/{report}/export", tag = "accounting",
    params(("report" = FinancialReportName, Path), ReportExportParams),
    responses((status = 200, content_type = "application/octet-stream", body = inline(tradocraft_core::import::BinaryFile)),
              (status = 403, body = ErrorBody), (status = 404, body = ErrorBody),
              (status = 422, body = ErrorBody, description = "A wrong choice, or too many rows for the format")))]
pub(crate) async fn export_financial_report(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(report): Path<FinancialReportName>,
    Query(p): Query<ReportExportParams>,
) -> AppResult<Response> {
    user.require(Permission::AccountingRead)?;
    let mut tx = snapshot(&state.db).await?;
    let file = make_file(&mut tx, &state.documents, user.company_id, report, &p).await?;
    drop(tx);
    file.response().await
}
