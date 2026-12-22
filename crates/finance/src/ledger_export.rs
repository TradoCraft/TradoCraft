//! Export of posted journal entries to an external accounting package (ADR 0129, phase L2).
//!
//! An export takes the posted entries not exported yet, optionally only those of some journals
//! or dated in a range, and writes them as CSV (one row per line) or as a generic accounting XML.
//! The file is kept with the export, so it can be downloaded again, and each entry is exported
//! once: the next export takes only what was posted since. Partners are written with their code,
//! name and VAT number, which is why the export lives here and not in the accounting crate.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use axum::extract::{Path, Query, State};
use axum::http::header;
use axum::response::{IntoResponse, Response};
use axum::Json;
use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgConnection};
use tradocraft_core::{
    audit, csv_io, exchange_rates, AppError, AppResult, AppState, CurrentUser, Permission,
};
use utoipa::{IntoParams, ToSchema};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use uuid::Uuid;

type ErrorBody = tradocraft_core::error::ErrorBody;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(list_exports, create_export))
        .routes(routes!(pending))
        .routes(routes!(export_file))
}

/// Which entries to export.
#[derive(Debug, Default, Deserialize, ToSchema)]
pub struct ExportFilter {
    /// Only entries dated on or after this day.
    #[serde(default, deserialize_with = "tradocraft_core::serde_util::opt_date")]
    pub from: Option<NaiveDate>,
    /// Only entries dated on or before this day.
    #[serde(default, deserialize_with = "tradocraft_core::serde_util::opt_date")]
    pub to: Option<NaiveDate>,
    /// Only entries of these journals (none: every journal).
    #[serde(default)]
    pub journal_ids: Vec<Uuid>,
}

/// The filters of a pending export, in the query.
#[derive(Debug, Default, Deserialize, IntoParams)]
pub struct PendingParams {
    #[serde(default, deserialize_with = "tradocraft_core::serde_util::opt_date")]
    pub from: Option<NaiveDate>,
    #[serde(default, deserialize_with = "tradocraft_core::serde_util::opt_date")]
    pub to: Option<NaiveDate>,
    /// One or more journal ids, comma separated (none: every journal).
    pub journal_id: Option<String>,
}

/// A new export.
#[derive(Debug, Deserialize, ToSchema)]
pub struct ExportInput {
    /// csv | xml
    pub format: String,
    #[serde(flatten)]
    pub filter: ExportFilter,
}

/// What an export with these filters would take.
#[derive(Debug, Serialize, ToSchema)]
pub struct PendingExport {
    pub entries: i64,
    pub lines: i64,
    /// The sum of the debits, in the company currency.
    pub total: Decimal,
    #[schema(value_type = Option<String>, format = Date)]
    pub first_date: Option<NaiveDate>,
    #[schema(value_type = Option<String>, format = Date)]
    pub last_date: Option<NaiveDate>,
}

/// An export that was made.
#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct LedgerExport {
    pub id: Uuid,
    pub number: i32,
    pub format: String,
    #[schema(value_type = Option<String>, format = Date)]
    pub date_from: Option<NaiveDate>,
    #[schema(value_type = Option<String>, format = Date)]
    pub date_to: Option<NaiveDate>,
    pub journal_ids: Vec<Uuid>,
    pub entries: i32,
    pub lines: i32,
    pub total: Decimal,
    pub created_by_name: String,
    pub created_at: DateTime<Utc>,
    /// The name the file is downloaded under.
    pub filename: String,
}

const EXPORT_COLUMNS: &str = "x.id, x.number, x.format, x.date_from, x.date_to, x.journal_ids,
     x.entries, x.lines, x.total, u.display_name AS created_by_name, x.created_at,
     'ledger-export-' || x.number || '.' || x.format AS filename";

/// The exports made, newest first.
#[utoipa::path(get, path = "/accounting/exports", tag = "accounting",
    responses((status = 200, body = Vec<LedgerExport>), (status = 403, body = ErrorBody)))]
async fn list_exports(
    State(state): State<AppState>,
    user: CurrentUser,
) -> AppResult<Json<Vec<LedgerExport>>> {
    user.require(Permission::AccountingRead)?;
    let rows = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT {EXPORT_COLUMNS}
           FROM accounting.exports x JOIN core.users u ON u.id = x.created_by
          WHERE x.company_id = $1
          ORDER BY x.number DESC"
    )))
    .bind(user.company_id)
    .fetch_all(&state.db)
    .await?;
    Ok(Json(rows))
}

/// What an export with these filters would take: the posted entries not exported yet.
#[utoipa::path(get, path = "/accounting/exports/pending", tag = "accounting",
    params(PendingParams),
    responses((status = 200, body = PendingExport), (status = 403, body = ErrorBody),
        (status = 422, body = ErrorBody)))]
async fn pending(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(p): Query<PendingParams>,
) -> AppResult<Json<PendingExport>> {
    user.require(Permission::AccountingRead)?;
    let journal_ids = p
        .journal_id
        .as_deref()
        .unwrap_or_default()
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|id| {
            id.parse::<Uuid>()
                .map_err(|_| AppError::Validation(format!("invalid journal id {id:?}")))
        })
        .collect::<AppResult<Vec<_>>>()?;
    let filter = ExportFilter {
        from: p.from,
        to: p.to,
        journal_ids,
    };
    check_filter(&filter)?;
    let mut conn = state.db.acquire().await?;
    Ok(Json(summary(&mut conn, user.company_id, &filter).await?))
}

/// Exports the posted entries not exported yet, as CSV or XML (ADR 0129).
///
/// Needs `accounting.post`. Refused with 422 when no entry is left to export.
#[utoipa::path(post, path = "/accounting/exports", tag = "accounting", request_body = ExportInput,
    responses((status = 201, body = LedgerExport), (status = 403, body = ErrorBody),
        (status = 422, body = ErrorBody)))]
async fn create_export(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(input): Json<ExportInput>,
) -> AppResult<(axum::http::StatusCode, Json<LedgerExport>)> {
    user.require(Permission::AccountingPost)?;
    if !matches!(input.format.as_str(), "csv" | "xml") {
        return Err(AppError::Validation("format: choose csv or xml".into()));
    }
    check_filter(&input.filter)?;
    let company_id = user.company_id;
    let mut tx = state.db.begin().await?;
    // One export at a time per company, so no entry goes into two of them.
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1, 0))")
        .bind(format!("accounting.export:{company_id}"))
        .execute(&mut *tx)
        .await?;
    let lines = load_lines(&mut tx, company_id, &input.filter).await?;
    if lines.is_empty() {
        return Err(AppError::Validation(
            "there are no posted entries left to export with these filters".into(),
        ));
    }
    let number: i32 = sqlx::query_scalar(
        "SELECT COALESCE(max(number), 0) + 1 FROM accounting.exports WHERE company_id = $1",
    )
    .bind(company_id)
    .fetch_one(&mut *tx)
    .await?;
    let header = Header {
        company: sqlx::query_scalar("SELECT name FROM core.companies WHERE id = $1")
            .bind(company_id)
            .fetch_one(&mut *tx)
            .await?,
        currency: exchange_rates::company_currency(&mut tx, company_id).await?,
        number,
        from: input.filter.from,
        to: input.filter.to,
        created_at: Utc::now(),
    };
    let content = match input.format.as_str() {
        "csv" => to_csv(&lines),
        _ => to_xml(&header, &lines),
    };
    let entry_ids: Vec<Uuid> = {
        let mut ids: Vec<Uuid> = lines.iter().map(|l| l.entry_id).collect();
        ids.dedup();
        ids
    };
    let total: Decimal = lines.iter().map(|l| l.debit).sum();
    let id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO accounting.exports
                (id, company_id, number, format, date_from, date_to, journal_ids, entries, lines,
                 total, content, created_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)",
    )
    .bind(id)
    .bind(company_id)
    .bind(number)
    .bind(&input.format)
    .bind(input.filter.from)
    .bind(input.filter.to)
    .bind(&input.filter.journal_ids)
    .bind(entry_ids.len() as i32)
    .bind(lines.len() as i32)
    .bind(total)
    .bind(&content)
    .bind(user.user_id)
    .execute(&mut *tx)
    .await?;
    sqlx::query(
        "INSERT INTO accounting.exported_entries (entry_id, company_id, export_id)
         SELECT unnest($1::uuid[]), $2, $3",
    )
    .bind(&entry_ids)
    .bind(company_id)
    .bind(id)
    .execute(&mut *tx)
    .await?;
    audit::record(
        &mut tx,
        &user,
        "accounting_export",
        id,
        "created",
        serde_json::json!({ "number": number, "format": input.format,
                            "entries": entry_ids.len(), "total": total }),
    )
    .await?;
    let export = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT {EXPORT_COLUMNS}
           FROM accounting.exports x JOIN core.users u ON u.id = x.created_by
          WHERE x.company_id = $1 AND x.id = $2"
    )))
    .bind(company_id)
    .bind(id)
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok((axum::http::StatusCode::CREATED, Json(export)))
}

/// The file of an export, as it was made.
#[utoipa::path(get, path = "/accounting/exports/{id}/file", tag = "accounting",
    params(("id" = Uuid, Path)),
    responses((status = 200, content_type = "application/octet-stream",
        description = "The exported file (CSV or XML)"),
        (status = 403, body = ErrorBody), (status = 404, body = ErrorBody)))]
async fn export_file(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> AppResult<Response> {
    user.require(Permission::AccountingRead)?;
    let (number, format, content): (i32, String, String) = sqlx::query_as(
        "SELECT number, format, content FROM accounting.exports WHERE company_id = $1 AND id = $2",
    )
    .bind(user.company_id)
    .bind(id)
    .fetch_optional(&state.db)
    .await?
    .ok_or(AppError::NotFound("export"))?;
    let content_type = match format.as_str() {
        "csv" => "text/csv; charset=utf-8",
        _ => "application/xml; charset=utf-8",
    };
    Ok((
        [
            (header::CONTENT_TYPE, content_type.to_string()),
            (
                header::CONTENT_DISPOSITION,
                format!("attachment; filename=\"ledger-export-{number}.{format}\""),
            ),
        ],
        content,
    )
        .into_response())
}

fn check_filter(filter: &ExportFilter) -> AppResult<()> {
    if let (Some(from), Some(to)) = (filter.from, filter.to)
        && from > to
    {
        return Err(AppError::Validation(
            "from: the first day comes after the last".into(),
        ));
    }
    Ok(())
}

/// The posted entries not exported yet that match the filter.
const SELECTED: &str = "e.company_id = $1 AND e.status = 'posted'
    AND ($2::date IS NULL OR e.entry_date >= $2)
    AND ($3::date IS NULL OR e.entry_date <= $3)
    AND (cardinality($4::uuid[]) = 0 OR e.journal_id = ANY($4))
    AND NOT EXISTS (SELECT 1 FROM accounting.exported_entries x
                     WHERE x.company_id = e.company_id AND x.entry_id = e.id)";

async fn summary(
    conn: &mut PgConnection,
    company_id: Uuid,
    filter: &ExportFilter,
) -> AppResult<PendingExport> {
    let (entries, lines, total, first_date, last_date): (
        i64,
        i64,
        Decimal,
        Option<NaiveDate>,
        Option<NaiveDate>,
    ) = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT count(DISTINCT e.id), count(l.id), COALESCE(sum(l.debit), 0),
                min(e.entry_date), max(e.entry_date)
           FROM accounting.journal_entries e
           JOIN accounting.journal_lines l ON l.company_id = e.company_id AND l.entry_id = e.id
          WHERE {SELECTED}"
    )))
    .bind(company_id)
    .bind(filter.from)
    .bind(filter.to)
    .bind(&filter.journal_ids)
    .fetch_one(conn)
    .await?;
    Ok(PendingExport {
        entries,
        lines,
        total,
        first_date,
        last_date,
    })
}

/// One exported line with its entry, account, journal and partner.
#[derive(Debug, Clone, FromRow)]
struct ExportLine {
    entry_id: Uuid,
    entry_number: String,
    entry_date: NaiveDate,
    journal_code: String,
    journal_name: String,
    journal_kind: String,
    reference: String,
    memo: String,
    source_type: Option<String>,
    source_id: Option<Uuid>,
    reverses: Option<String>,
    line_no: i32,
    account_code: String,
    account_name: String,
    account_kind: String,
    label: String,
    debit: Decimal,
    credit: Decimal,
    currency: Option<String>,
    amount_currency: Option<Decimal>,
    rate: Option<Decimal>,
    partner_type: Option<String>,
    partner_code: Option<String>,
    partner_name: Option<String>,
    partner_vat: Option<String>,
    tax_code: Option<String>,
    tax_tags: Vec<String>,
    due_date: Option<NaiveDate>,
    /// dimension code and analytic account code, in dimension order.
    analytics: Vec<String>,
}

async fn load_lines(
    conn: &mut PgConnection,
    company_id: Uuid,
    filter: &ExportFilter,
) -> AppResult<Vec<ExportLine>> {
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT e.id AS entry_id, e.number AS entry_number, e.entry_date,
                j.code AS journal_code, j.name AS journal_name, j.kind AS journal_kind,
                e.reference, e.memo, e.source_type, e.source_id,
                (SELECT r.number FROM accounting.journal_entries r
                  WHERE r.company_id = e.company_id AND r.id = e.reversed_of) AS reverses,
                l.line_no, a.code AS account_code, a.name AS account_name, a.kind AS account_kind,
                l.label, l.debit, l.credit, l.currency::text AS currency, l.amount_currency, l.rate,
                l.partner_type,
                CASE l.partner_type
                  WHEN 'customer' THEN (SELECT c.code FROM crm.customers c WHERE c.id = l.partner_id)
                  WHEN 'supplier' THEN (SELECT NULLIF(s.code, '') FROM purchasing.suppliers s
                                         WHERE s.company_id = e.company_id AND s.id = l.partner_id)
                END AS partner_code,
                CASE l.partner_type
                  WHEN 'customer' THEN (SELECT c.name FROM crm.customers c WHERE c.id = l.partner_id)
                  WHEN 'supplier' THEN (SELECT s.name FROM purchasing.suppliers s
                                         WHERE s.company_id = e.company_id AND s.id = l.partner_id)
                END AS partner_name,
                CASE l.partner_type
                  WHEN 'customer' THEN (SELECT c.vat_number FROM crm.customers c
                                         WHERE c.id = l.partner_id)
                  WHEN 'supplier' THEN (SELECT s.tax_id FROM purchasing.suppliers s
                                         WHERE s.company_id = e.company_id AND s.id = l.partner_id)
                END AS partner_vat,
                l.tax_code, l.tax_tags, l.due_date,
                ARRAY(SELECT d.code || '=' || aa.code
                        FROM accounting.journal_line_analytics la
                        JOIN accounting.analytic_dimensions d ON d.id = la.dimension_id
                        JOIN accounting.analytic_accounts aa ON aa.id = la.analytic_account_id
                       WHERE la.company_id = e.company_id AND la.line_id = l.id
                       ORDER BY d.code) AS analytics
           FROM accounting.journal_entries e
           JOIN accounting.journals j ON j.company_id = e.company_id AND j.id = e.journal_id
           JOIN accounting.journal_lines l ON l.company_id = e.company_id AND l.entry_id = e.id
           JOIN accounting.accounts a ON a.company_id = e.company_id AND a.id = l.account_id
          WHERE {SELECTED}
          ORDER BY e.entry_date, e.number, l.line_no"
    )))
    .bind(company_id)
    .bind(filter.from)
    .bind(filter.to)
    .bind(&filter.journal_ids)
    .fetch_all(conn)
    .await?)
}

fn amount(d: Decimal) -> String {
    format!("{:.2}", d.round_dp(2))
}

fn opt<T: ToString>(v: &Option<T>) -> String {
    v.as_ref().map(ToString::to_string).unwrap_or_default()
}

const CSV_HEADER: [&str; 29] = [
    "entry_number",
    "entry_date",
    "journal_code",
    "journal_name",
    "reference",
    "memo",
    "source_type",
    "source_id",
    "reverses",
    "line_no",
    "account_code",
    "account_name",
    "account_kind",
    "label",
    "debit",
    "credit",
    "currency",
    "amount_currency",
    "rate",
    "partner_type",
    "partner_code",
    "partner_name",
    "partner_vat",
    "tax_code",
    "tax_tags",
    "due_date",
    "analytics",
    "journal_kind",
    "entry_id",
];

/// One row per line. Text is quoted against formulas; amounts are plain numbers with a point.
fn to_csv(lines: &[ExportLine]) -> String {
    let mut out = CSV_HEADER
        .iter()
        .map(|h| csv_io::quote_cell(h))
        .collect::<Vec<_>>()
        .join(",");
    out.push_str("\r\n");
    for l in lines {
        let text = |s: &str| csv_io::quote_cell(s);
        let row = [
            text(&l.entry_number),
            l.entry_date.to_string(),
            text(&l.journal_code),
            text(&l.journal_name),
            text(&l.reference),
            text(&l.memo),
            text(&opt(&l.source_type)),
            opt(&l.source_id),
            text(&opt(&l.reverses)),
            l.line_no.to_string(),
            text(&l.account_code),
            text(&l.account_name),
            l.account_kind.clone(),
            text(&l.label),
            amount(l.debit),
            amount(l.credit),
            opt(&l.currency),
            l.amount_currency.map(amount).unwrap_or_default(),
            l.rate
                .map(|r| r.normalize().to_string())
                .unwrap_or_default(),
            opt(&l.partner_type),
            text(&opt(&l.partner_code)),
            text(&opt(&l.partner_name)),
            text(&opt(&l.partner_vat)),
            text(&opt(&l.tax_code)),
            text(&l.tax_tags.join("|")),
            opt(&l.due_date),
            text(&l.analytics.join("|")),
            l.journal_kind.clone(),
            l.entry_id.to_string(),
        ];
        out.push_str(&row.join(","));
        out.push_str("\r\n");
    }
    out
}

struct Header {
    company: String,
    currency: String,
    number: i32,
    from: Option<NaiveDate>,
    to: Option<NaiveDate>,
    created_at: DateTime<Utc>,
}

/// XML text with the five special characters escaped, and the control characters XML 1.0 does
/// not allow left out.
fn xml(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            '\t' | '\n' | '\r' => out.push(c),
            c if (c as u32) < 0x20 => {}
            c => out.push(c),
        }
    }
    out
}

/// The generic accounting XML: the accounts and journals used, then the entries with their lines.
fn to_xml(h: &Header, lines: &[ExportLine]) -> String {
    let mut out = String::new();
    let _ = writeln!(out, r#"<?xml version="1.0" encoding="UTF-8"?>"#);
    let _ = write!(
        out,
        r#"<LedgerExport xmlns="urn:tradocraft:ledger-export:1" number="{}" company="{}" currency="{}" created="{}""#,
        h.number,
        xml(&h.company),
        xml(&h.currency),
        h.created_at
            .to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
    );
    if let Some(from) = h.from {
        let _ = write!(out, r#" from="{from}""#);
    }
    if let Some(to) = h.to {
        let _ = write!(out, r#" to="{to}""#);
    }
    out.push_str(">\n");

    let accounts: BTreeMap<&str, (&str, &str)> = lines
        .iter()
        .map(|l| {
            (
                l.account_code.as_str(),
                (l.account_name.as_str(), l.account_kind.as_str()),
            )
        })
        .collect();
    out.push_str("  <Accounts>\n");
    for (code, (name, kind)) in &accounts {
        let _ = writeln!(
            out,
            r#"    <Account code="{}" kind="{}">{}</Account>"#,
            xml(code),
            kind,
            xml(name)
        );
    }
    out.push_str("  </Accounts>\n");
    let journals: BTreeMap<&str, (&str, &str)> = lines
        .iter()
        .map(|l| {
            (
                l.journal_code.as_str(),
                (l.journal_name.as_str(), l.journal_kind.as_str()),
            )
        })
        .collect();
    out.push_str("  <Journals>\n");
    for (code, (name, kind)) in &journals {
        let _ = writeln!(
            out,
            r#"    <Journal code="{}" kind="{}">{}</Journal>"#,
            xml(code),
            kind,
            xml(name)
        );
    }
    out.push_str("  </Journals>\n");

    out.push_str("  <Entries>\n");
    let mut i = 0;
    while i < lines.len() {
        let e = &lines[i];
        let _ = write!(
            out,
            r#"    <Entry id="{}" number="{}" date="{}" journal="{}""#,
            e.entry_id,
            xml(&e.entry_number),
            e.entry_date,
            xml(&e.journal_code)
        );
        if let Some(r) = &e.reverses {
            let _ = write!(out, r#" reverses="{}""#, xml(r));
        }
        out.push_str(">\n");
        if !e.reference.is_empty() {
            let _ = writeln!(out, "      <Reference>{}</Reference>", xml(&e.reference));
        }
        if !e.memo.is_empty() {
            let _ = writeln!(out, "      <Memo>{}</Memo>", xml(&e.memo));
        }
        if let (Some(t), Some(id)) = (&e.source_type, e.source_id) {
            let _ = writeln!(out, r#"      <Source type="{}" id="{id}"/>"#, xml(t));
        }
        while i < lines.len() && lines[i].entry_id == e.entry_id {
            let l = &lines[i];
            let _ = write!(
                out,
                r#"      <Line no="{}" account="{}" debit="{}" credit="{}""#,
                l.line_no,
                xml(&l.account_code),
                amount(l.debit),
                amount(l.credit)
            );
            if let (Some(c), Some(a)) = (&l.currency, l.amount_currency) {
                let _ = write!(
                    out,
                    r#" currency="{}" amount_currency="{}""#,
                    xml(c),
                    amount(a)
                );
                if let Some(r) = l.rate {
                    let _ = write!(out, r#" rate="{}""#, r.normalize());
                }
            }
            if let Some(t) = &l.tax_code {
                let _ = write!(out, r#" tax_code="{}""#, xml(t));
            }
            if let Some(d) = l.due_date {
                let _ = write!(out, r#" due_date="{d}""#);
            }
            out.push_str(">\n");
            if !l.label.is_empty() {
                let _ = writeln!(out, "        <Label>{}</Label>", xml(&l.label));
            }
            if let Some(t) = &l.partner_type {
                let _ = write!(out, r#"        <Partner type="{}""#, xml(t));
                if let Some(c) = &l.partner_code {
                    let _ = write!(out, r#" code="{}""#, xml(c));
                }
                if let Some(v) = &l.partner_vat {
                    let _ = write!(out, r#" vat="{}""#, xml(v));
                }
                let _ = writeln!(out, ">{}</Partner>", xml(&opt(&l.partner_name)));
            }
            for tag in &l.tax_tags {
                let _ = writeln!(out, "        <TaxTag>{}</TaxTag>", xml(tag));
            }
            for a in &l.analytics {
                if let Some((dimension, account)) = a.split_once('=') {
                    let _ = writeln!(
                        out,
                        r#"        <Analytic dimension="{}">{}</Analytic>"#,
                        xml(dimension),
                        xml(account)
                    );
                }
            }
            out.push_str("      </Line>\n");
            i += 1;
        }
        out.push_str("    </Entry>\n");
    }
    out.push_str("  </Entries>\n");
    out.push_str("</LedgerExport>\n");
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    fn line(entry: u128, no: i32, debit: Decimal, credit: Decimal) -> ExportLine {
        ExportLine {
            entry_id: Uuid::from_u128(entry),
            entry_number: format!("SAL/2027/0000{entry}"),
            entry_date: NaiveDate::from_ymd_opt(2027, 1, 5).unwrap(),
            journal_code: "SAL".into(),
            journal_name: "Sales & services".into(),
            journal_kind: "sales".into(),
            reference: "INV-1".into(),
            memo: String::new(),
            source_type: Some("customer_invoice".into()),
            source_id: Some(Uuid::from_u128(99)),
            reverses: None,
            line_no: no,
            account_code: if no == 1 {
                "4000".into()
            } else {
                "7000".into()
            },
            account_name: "Customers".into(),
            account_kind: "asset".into(),
            label: "=SUM(A1)".into(),
            debit,
            credit,
            currency: Some("USD".into()),
            amount_currency: Some(-dec!(12.5)),
            rate: Some(dec!(0.92000000)),
            partner_type: Some("customer".into()),
            partner_code: Some("C1".into()),
            partner_name: Some("Smith, \"Jones\" <and> sons".into()),
            partner_vat: None,
            tax_code: None,
            tax_tags: vec!["01".into(), "54".into()],
            due_date: None,
            analytics: vec!["project=P1".into()],
        }
    }

    #[test]
    fn the_csv_has_a_row_per_line_and_plain_amounts() {
        let csv = to_csv(&[
            line(1, 1, dec!(12.10), Decimal::ZERO),
            line(1, 2, Decimal::ZERO, dec!(12.1)),
        ]);
        let rows: Vec<&str> = csv.split("\r\n").collect();
        assert_eq!(rows.len(), 4, "{csv}");
        assert!(rows[0].starts_with("entry_number,entry_date,"));
        assert!(
            rows[1].contains(",12.10,0.00,USD,-12.50,0.92,"),
            "{}",
            rows[1]
        );
        // A label that looks like a formula is quoted; the partner name is escaped.
        assert!(rows[1].contains(",'=SUM(A1),"), "{}", rows[1]);
        assert!(
            rows[1].contains(r#","Smith, ""Jones"" <and> sons","#),
            "{}",
            rows[1]
        );
        assert!(rows[2].contains(",0.00,12.10,"), "{}", rows[2]);
        assert!(rows[1].contains(",01|54,"), "{}", rows[1]);
    }

    #[test]
    fn the_xml_groups_lines_by_entry_and_escapes_text() {
        let header = Header {
            company: "A & B".into(),
            currency: "EUR".into(),
            number: 3,
            from: None,
            to: NaiveDate::from_ymd_opt(2027, 1, 31),
            created_at: DateTime::from_timestamp(0, 0).unwrap(),
        };
        let xml = to_xml(
            &header,
            &[
                line(1, 1, dec!(10), Decimal::ZERO),
                line(1, 2, Decimal::ZERO, dec!(10)),
                line(2, 1, dec!(5), Decimal::ZERO),
            ],
        );
        assert!(xml.contains(r#"company="A &amp; B""#), "{xml}");
        assert!(xml.contains(r#" to="2027-01-31">"#), "{xml}");
        assert_eq!(xml.matches("<Entry ").count(), 2, "{xml}");
        assert_eq!(xml.matches("<Line ").count(), 3, "{xml}");
        assert_eq!(xml.matches("<Account ").count(), 2, "{xml}");
        assert!(xml.contains("Sales &amp; services"), "{xml}");
        assert!(
            xml.contains(r#"<Partner type="customer" code="C1">Smith, &quot;Jones&quot; &lt;and&gt; sons</Partner>"#),
            "{xml}"
        );
        assert!(xml.contains(r#"<Analytic dimension="project">P1</Analytic>"#));
        assert!(
            xml.contains(r#"amount_currency="-12.50" rate="0.92""#),
            "{xml}"
        );
    }

    #[test]
    fn control_characters_are_left_out_of_xml() {
        assert_eq!(xml("a\u{1}b\tc"), "a".to_string() + "b\tc");
    }
}
