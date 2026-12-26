//! The VAT report by tax grid (ADR 0141): what was booked with each grid tag over fiscal periods,
//! to check or fill in a return. The tags come from the VAT mappings; what is on a VAT account
//! without a tag is listed apart, so that nothing stays unseen.

use axum::extract::{Query, State};
use axum::Json;
use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgConnection};
use tradocraft_core::{exchange_rates, AppError, AppResult, AppState, CurrentUser, Permission};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::balances::period_range;
use crate::statements::snapshot;

type ErrorBody = tradocraft_core::error::ErrorBody;

const MAX_LINES: usize = 5000;

#[derive(Debug, Deserialize, IntoParams)]
pub struct VatReportParams {
    /// Default: the fiscal year that holds today.
    pub fiscal_year_id: Option<Uuid>,
    /// First period number (default 1).
    pub from_period: Option<i32>,
    /// Last period number (default: the last of the year).
    pub to_period: Option<i32>,
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct VatLinesParams {
    pub fiscal_year_id: Option<Uuid>,
    pub from_period: Option<i32>,
    pub to_period: Option<i32>,
    /// The lines with this grid tag.
    pub tag: Option<String>,
    /// Or: the lines on this account without a tag.
    pub account_id: Option<Uuid>,
}

/// What was booked with one grid tag.
#[derive(Debug, Clone, Serialize, FromRow, ToSchema)]
pub struct VatGrid {
    pub tag: String,
    #[schema(value_type = String)]
    pub debit: Decimal,
    #[schema(value_type = String)]
    pub credit: Decimal,
    /// debit - credit
    #[schema(value_type = String)]
    pub balance: Decimal,
    pub line_count: i64,
}

/// What is on a VAT account without a grid tag.
#[derive(Debug, Clone, Serialize, FromRow, ToSchema)]
pub struct VatUntagged {
    pub account_id: Uuid,
    pub code: String,
    pub name: String,
    #[schema(value_type = String)]
    pub debit: Decimal,
    #[schema(value_type = String)]
    pub credit: Decimal,
    /// debit - credit
    #[schema(value_type = String)]
    pub balance: Decimal,
    pub line_count: i64,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct VatReport {
    pub fiscal_year_id: Uuid,
    #[schema(value_type = String, format = Date)]
    pub from_date: NaiveDate,
    #[schema(value_type = String, format = Date)]
    pub to_date: NaiveDate,
    pub currency: String,
    /// By tag. A line with several tags counts in each.
    pub grids: Vec<VatGrid>,
    /// Lines on VAT accounts that are in no grid: a VAT mapping without tags, or an entry made by
    /// hand, such as the payment of the VAT.
    pub untagged: Vec<VatUntagged>,
}

#[derive(Debug, Clone, Serialize, FromRow, ToSchema)]
pub struct VatReportLine {
    pub line_id: Uuid,
    pub entry_id: Uuid,
    pub number: String,
    #[schema(value_type = String, format = Date)]
    pub entry_date: NaiveDate,
    pub reference: String,
    pub label: String,
    pub account_code: String,
    pub account_name: String,
    pub tax_code: Option<String>,
    #[schema(value_type = String)]
    pub debit: Decimal,
    #[schema(value_type = String)]
    pub credit: Decimal,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct VatReportLines {
    /// True when there were more lines than the 5000 returned.
    pub truncated: bool,
    pub lines: Vec<VatReportLine>,
}

pub(crate) async fn make(
    conn: &mut PgConnection,
    company_id: Uuid,
    fiscal_year_id: Option<Uuid>,
    from_period: Option<i32>,
    to_period: Option<i32>,
) -> AppResult<VatReport> {
    let (year, from, to) = period_range(
        &mut *conn,
        company_id,
        fiscal_year_id,
        from_period,
        to_period,
    )
    .await?;
    let grids = sqlx::query_as(
        "SELECT t.tag, sum(l.debit) AS debit, sum(l.credit) AS credit,
                sum(l.debit - l.credit) AS balance, count(*) AS line_count
           FROM accounting.journal_lines l
           JOIN accounting.journal_entries e ON e.company_id = l.company_id AND e.id = l.entry_id
          CROSS JOIN LATERAL (SELECT DISTINCT unnest(l.tax_tags) AS tag) t
          WHERE l.company_id = $1 AND l.tax_tags <> '{}' AND e.status = 'posted'
            AND e.entry_date BETWEEN $2 AND $3
          GROUP BY t.tag ORDER BY t.tag",
    )
    .bind(company_id)
    .bind(from)
    .bind(to)
    .fetch_all(&mut *conn)
    .await?;
    let untagged = sqlx::query_as(
        "SELECT a.id AS account_id, a.code, a.name, sum(l.debit) AS debit, sum(l.credit) AS credit,
                sum(l.debit - l.credit) AS balance, count(*) AS line_count
           FROM accounting.journal_lines l
           JOIN accounting.journal_entries e ON e.company_id = l.company_id AND e.id = l.entry_id
           JOIN accounting.accounts a ON a.company_id = l.company_id AND a.id = l.account_id
          WHERE l.company_id = $1 AND l.tax_tags = '{}' AND e.status = 'posted'
            AND e.entry_date BETWEEN $2 AND $3
            AND (a.subkind = 'vat' OR EXISTS (SELECT 1 FROM accounting.tax_mappings m
                                               WHERE m.company_id = a.company_id
                                                 AND a.id IN (m.account_id, m.due_account_id)))
          GROUP BY a.id, a.code, a.name ORDER BY a.code",
    )
    .bind(company_id)
    .bind(from)
    .bind(to)
    .fetch_all(&mut *conn)
    .await?;
    Ok(VatReport {
        fiscal_year_id: year,
        from_date: from,
        to_date: to,
        currency: exchange_rates::company_currency(&mut *conn, company_id).await?,
        grids,
        untagged,
    })
}

/// What was booked per VAT grid over fiscal periods.
#[utoipa::path(get, path = "/accounting/reports/vat", tag = "accounting", params(VatReportParams),
    responses((status = 200, body = VatReport), (status = 403, body = ErrorBody),
              (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub(crate) async fn vat_report(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(p): Query<VatReportParams>,
) -> AppResult<Json<VatReport>> {
    user.require(Permission::AccountingRead)?;
    let mut tx = snapshot(&state.db).await?;
    Ok(Json(
        make(
            &mut tx,
            user.company_id,
            p.fiscal_year_id,
            p.from_period,
            p.to_period,
        )
        .await?,
    ))
}

/// The lines behind one grid, or those of one account without a grid, by date.
#[utoipa::path(get, path = "/accounting/reports/vat/lines", tag = "accounting", params(VatLinesParams),
    responses((status = 200, body = VatReportLines), (status = 403, body = ErrorBody),
              (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub(crate) async fn vat_report_lines(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(p): Query<VatLinesParams>,
) -> AppResult<Json<VatReportLines>> {
    user.require(Permission::AccountingRead)?;
    if p.tag.is_some() == p.account_id.is_some() {
        return Err(AppError::Validation(
            "give either a grid tag or an account".into(),
        ));
    }
    let mut tx = snapshot(&state.db).await?;
    let (_, from, to) = period_range(
        &mut tx,
        user.company_id,
        p.fiscal_year_id,
        p.from_period,
        p.to_period,
    )
    .await?;
    let mut lines: Vec<VatReportLine> = sqlx::query_as(
        "SELECT l.id AS line_id, e.id AS entry_id, e.number, e.entry_date, e.reference, l.label,
                a.code AS account_code, a.name AS account_name, l.tax_code, l.debit, l.credit
           FROM accounting.journal_lines l
           JOIN accounting.journal_entries e ON e.company_id = l.company_id AND e.id = l.entry_id
           JOIN accounting.accounts a ON a.company_id = l.company_id AND a.id = l.account_id
          WHERE l.company_id = $1 AND e.status = 'posted' AND e.entry_date BETWEEN $2 AND $3
            AND CASE WHEN $4::text IS NOT NULL THEN l.tax_tags @> ARRAY[$4::text]
                     ELSE l.account_id = $5 AND l.tax_tags = '{}' END
          ORDER BY e.entry_date, e.number, l.line_no
          LIMIT $6",
    )
    .bind(user.company_id)
    .bind(from)
    .bind(to)
    .bind(&p.tag)
    .bind(p.account_id)
    .bind(MAX_LINES as i64 + 1)
    .fetch_all(&mut *tx)
    .await?;
    let truncated = lines.len() > MAX_LINES;
    lines.truncate(MAX_LINES);
    Ok(Json(VatReportLines { truncated, lines }))
}
