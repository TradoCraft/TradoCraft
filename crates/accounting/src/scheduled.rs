//! The financial reports as `crates/reports` mails them on a schedule (ADR 0142): which report over
//! which periods, counted from the day it is sent.

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use sqlx::{PgConnection, PgPool};
use tradocraft_core::{AppError, AppResult, DocumentConfig};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::budget_report;
use crate::layouts::{self, LAYOUT_KINDS};
use crate::report_export::{
    make_file, FinancialReportFormat, FinancialReportName, ReportExportParams, ReportFile,
};
use crate::statements::{check_choices, snapshot, StatementParams};

/// The periods of a scheduled report, counted from the day it is sent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum FinancialReportPeriod {
    /// The last fiscal period that has ended.
    LastPeriod,
    /// Its fiscal year, from the first period up to and including it.
    YearToDate,
    /// The last whole fiscal year that has ended.
    LastYear,
}

/// Which financial report to mail, and for which periods.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct FinancialReportSpec {
    pub report: FinancialReportName,
    pub period: FinancialReportPeriod,
    /// As for `GET /accounting/reports/{report}/export`.
    pub layout_id: Option<Uuid>,
    /// previous_year | previous_period | periods
    pub compare: Option<String>,
    pub dimension_id: Option<Uuid>,
    pub analytic_account_id: Option<Uuid>,
    #[serde(default)]
    pub lines_only: bool,
}

/// Checks the choices when a schedule is saved. Whether there are fiscal periods to report on is
/// only known when it is sent.
pub async fn check(
    conn: &mut PgConnection,
    company_id: Uuid,
    spec: &FinancialReportSpec,
) -> AppResult<()> {
    let kind = spec.report.code();
    if spec.report == FinancialReportName::Budget {
        if spec.layout_id.is_some() || spec.compare.is_some() {
            return Err(AppError::Validation(
                "this report has no layout or comparison".into(),
            ));
        }
        budget_report::check_choices(spec.dimension_id, spec.analytic_account_id)?;
        return check_analytics(conn, company_id, spec).await;
    }
    if !LAYOUT_KINDS.contains(&kind) {
        if spec.layout_id.is_some()
            || spec.compare.is_some()
            || spec.dimension_id.is_some()
            || spec.analytic_account_id.is_some()
        {
            return Err(AppError::Validation(
                "this report has no layout, comparison or analytic value".into(),
            ));
        }
        return Ok(());
    }
    check_choices(&StatementParams {
        kind: kind.into(),
        compare: spec.compare.clone(),
        dimension_id: spec.dimension_id,
        analytic_account_id: spec.analytic_account_id,
        ..StatementParams::default()
    })?;
    layouts::choose(&mut *conn, company_id, kind, spec.layout_id).await?;
    check_analytics(conn, company_id, spec).await
}

/// Refuses a dimension or an analytic account the company does not have.
async fn check_analytics(
    conn: &mut PgConnection,
    company_id: Uuid,
    spec: &FinancialReportSpec,
) -> AppResult<()> {
    let known: bool = sqlx::query_scalar(
        "SELECT ($2::uuid IS NULL OR EXISTS (
                    SELECT 1 FROM accounting.analytic_dimensions WHERE company_id = $1 AND id = $2))
            AND ($3::uuid IS NULL OR EXISTS (
                    SELECT 1 FROM accounting.analytic_accounts WHERE company_id = $1 AND id = $3))",
    )
    .bind(company_id)
    .bind(spec.dimension_id)
    .bind(spec.analytic_account_id)
    .fetch_one(conn)
    .await?;
    if known {
        Ok(())
    } else {
        Err(AppError::NotFound("analytic value"))
    }
}

/// The fiscal year and the period numbers that a relative period is on `today`, and their days.
async fn resolve(
    conn: &mut PgConnection,
    company_id: Uuid,
    period: FinancialReportPeriod,
    today: NaiveDate,
) -> AppResult<(Uuid, i32, i32, NaiveDate, NaiveDate)> {
    // The last period that has ended; for a whole year, the last one of the last ended year.
    let row: Option<(Uuid, i32, i32, NaiveDate, NaiveDate)> = sqlx::query_as(
        "SELECT p.fiscal_year_id, f.number, p.number, f.start_date, p.end_date
           FROM accounting.fiscal_periods p
           JOIN accounting.fiscal_years y ON y.company_id = p.company_id AND y.id = p.fiscal_year_id
           JOIN LATERAL (
                SELECT x.number, x.start_date FROM accounting.fiscal_periods x
                 WHERE x.company_id = p.company_id AND x.fiscal_year_id = p.fiscal_year_id
                   AND ($3 <> 'last_period' OR x.id = p.id)
                 ORDER BY x.number LIMIT 1) f ON true
          WHERE p.company_id = $1 AND p.end_date < $2 AND ($3 <> 'last_year' OR y.end_date < $2)
          ORDER BY p.end_date DESC LIMIT 1",
    )
    .bind(company_id)
    .bind(today)
    .bind(match period {
        FinancialReportPeriod::LastPeriod => "last_period",
        FinancialReportPeriod::YearToDate => "year_to_date",
        FinancialReportPeriod::LastYear => "last_year",
    })
    .fetch_optional(conn)
    .await?;
    row.ok_or_else(|| AppError::Validation("no fiscal period has ended yet to report on".into()))
}

/// Makes the report as of `today`, in a snapshot of its own so that its numbers belong together,
/// in the language of the company. The name of the file has the days it is about.
pub async fn file(
    db: &PgPool,
    documents: &DocumentConfig,
    company_id: Uuid,
    spec: &FinancialReportSpec,
    format: FinancialReportFormat,
    today: NaiveDate,
) -> AppResult<ReportFile> {
    let mut tx = snapshot(db).await?;
    let (year, first, last, from, to) = resolve(&mut tx, company_id, spec.period, today).await?;
    let params = ReportExportParams {
        format,
        fiscal_year_id: Some(year),
        from_period: Some(first),
        to_period: Some(last),
        language: None,
        layout_id: spec.layout_id,
        compare: spec.compare.clone(),
        dimension_id: spec.dimension_id,
        analytic_account_id: spec.analytic_account_id,
        lines_only: spec.lines_only,
        from_account: None,
        to_account: None,
        journal_id: None,
        budget_id: None,
    };
    let mut file = make_file(&mut tx, documents, company_id, spec.report, &params).await?;
    file.stem = if spec.report == FinancialReportName::BalanceSheet {
        format!("{}-{to}", file.stem)
    } else {
        format!("{}-{from}-{to}", file.stem)
    };
    Ok(file)
}
