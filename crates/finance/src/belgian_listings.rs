//! The two listings of a Belgian company next to its VAT return (ADR 0152): the yearly one of
//! customers with a Belgian VAT number, and the intra-EU one of a month or quarter. Both add up the
//! VAT figures that posting keeps per entry (ADR 0151).

use std::collections::BTreeMap;

use axum::extract::{Query, State};
use axum::response::Response;
use axum::Json;
use chrono::{Datelike, Months, NaiveDate};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgConnection};
use tradocraft_accounting::balances::period_range;
use tradocraft_accounting::belgian_vat::{is_month_or_quarter, made_by_hand, require_belgian};
use tradocraft_accounting::intervat::{self, money, FilingPeriod, Texts, Xml};
use tradocraft_accounting::report_export::{list_file, FinancialReportFormat, ListReport};
use tradocraft_accounting::statements::{report_language, snapshot};
use tradocraft_core::import::CellValue;
use tradocraft_core::translations::{document_labels, Catalogue};
use tradocraft_core::vat::{self, Parsed, VatNumber, Verdict};
use tradocraft_core::{
    exchange_rates, today, AppError, AppResult, AppState, CurrentUser, Permission,
};
use tradocraft_documents::format_date;
use utoipa::{IntoParams, ToSchema};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use uuid::Uuid;

type ErrorBody = tradocraft_core::error::ErrorBody;

/// A customer is listed when its turnover of the year is above this, in euro.
const THRESHOLD: Decimal = Decimal::from_parts(250, 0, 0, false, 0);
/// Names or numbers in one message.
const MAX_NAMED: usize = 20;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(belgian_client_listing))
        .routes(routes!(belgian_client_listing_file))
        .routes(routes!(belgian_client_listing_intervat))
        .routes(routes!(belgian_intra_eu_listing))
        .routes(routes!(belgian_intra_eu_listing_file))
        .routes(routes!(belgian_intra_eu_listing_intervat))
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct ClientListingParams {
    /// The calendar year; default: the last one that is over.
    pub year: Option<i32>,
    /// The language of the messages; default: that of the company.
    pub language: Option<String>,
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct ClientListingFileParams {
    pub format: FinancialReportFormat,
    pub year: Option<i32>,
    pub language: Option<String>,
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct IntraEuListingParams {
    /// Default: the fiscal year that holds today.
    pub fiscal_year_id: Option<Uuid>,
    /// First period number (default 1).
    pub from_period: Option<i32>,
    /// Last period number (default: the last of the year).
    pub to_period: Option<i32>,
    /// The language of the messages; default: that of the company.
    pub language: Option<String>,
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct IntraEuListingFileParams {
    pub format: FinancialReportFormat,
    pub fiscal_year_id: Option<Uuid>,
    pub from_period: Option<i32>,
    pub to_period: Option<i32>,
    pub language: Option<String>,
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct ClientListingIntervatParams {
    /// The calendar year; default: the last one that is over.
    pub year: Option<i32>,
    /// The reference Intervat gave the listing that this one replaces.
    pub replaces: Option<String>,
    /// The language of what is wrong; default: that of the company.
    pub language: Option<String>,
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct IntraEuListingIntervatParams {
    pub fiscal_year_id: Option<Uuid>,
    pub from_period: Option<i32>,
    pub to_period: Option<i32>,
    /// The reference Intervat gave the listing that this one replaces.
    pub replaces: Option<String>,
    /// The language of what is wrong; default: that of the company.
    pub language: Option<String>,
}

/// Something to look at before a listing is filed.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct ListingProblem {
    /// period | unfinished | vat_number | not_booked | by_hand | no_number | invalid_number |
    /// not_counted | no_eu_number
    pub code: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct ClientListingLine {
    /// The customer, or the first of those with this VAT number.
    pub customer_id: Uuid,
    pub name: String,
    pub vat_number: String,
    #[schema(value_type = String)]
    pub turnover: Decimal,
    #[schema(value_type = String)]
    pub vat: Decimal,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ClientListing {
    pub year: i32,
    pub currency: String,
    /// By VAT number.
    pub lines: Vec<ClientListingLine>,
    #[schema(value_type = String)]
    pub turnover: Decimal,
    #[schema(value_type = String)]
    pub vat: Decimal,
    pub problems: Vec<ListingProblem>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct IntraEuListingLine {
    /// The customer, or the first of those with this VAT number.
    pub customer_id: Uuid,
    pub name: String,
    /// With the two letters of the country.
    pub vat_number: String,
    /// L (goods) | S (services)
    pub code: String,
    /// The earlier period this corrects, such as 2027-03 or 2027-Q1.
    pub corrects: Option<String>,
    #[schema(value_type = String)]
    pub amount: Decimal,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct IntraEuListing {
    #[schema(value_type = String, format = Date)]
    pub from_date: NaiveDate,
    #[schema(value_type = String, format = Date)]
    pub to_date: NaiveDate,
    pub currency: String,
    /// By VAT number and code.
    pub lines: Vec<IntraEuListingLine>,
    /// Grids 44 and 46 less 48 of the VAT return of the same periods, as far as customers are known.
    #[schema(value_type = String)]
    pub total: Decimal,
    pub problems: Vec<ListingProblem>,
}

/// Sales to a customer, with credit notes and what was taken back as negative amounts.
#[derive(Debug, FromRow)]
struct Sale {
    customer_id: Uuid,
    name: String,
    vat_number: Option<String>,
    country_code: String,
    vat_regime: String,
    nature: String,
    /// The day of what this goes back to: through reversals to the document, and from a credit
    /// note to its invoice. So a credit note and its reversal are about the same period.
    original_date: Option<NaiveDate>,
    base: Decimal,
    vat: Decimal,
}

async fn sales(
    conn: &mut PgConnection,
    company_id: Uuid,
    from: NaiveDate,
    to: NaiveDate,
) -> AppResult<Vec<Sale>> {
    Ok(sqlx::query_as(
        "WITH RECURSIVE origins AS (
             SELECT e.id, e.id AS origin, e.reversed_of
               FROM accounting.journal_entries e
              WHERE e.company_id = $1 AND e.status = 'posted' AND e.entry_date BETWEEN $2 AND $3
                AND EXISTS (SELECT 1 FROM accounting.vat_details v
                             WHERE v.company_id = e.company_id AND v.entry_id = e.id
                               AND v.direction = 'sales')
             UNION ALL
             SELECT x.id, o.id, o.reversed_of
               FROM origins x
               JOIN accounting.journal_entries o ON o.company_id = $1 AND o.id = x.reversed_of
         )
         SELECT c.id AS customer_id, c.name, c.vat_number, c.country_code::text AS country_code,
                v.vat_regime, v.nature, COALESCE(i.document_date, o.entry_date) AS original_date,
                sum(CASE WHEN v.credit_note THEN -v.base ELSE v.base END) AS base,
                sum(CASE WHEN v.credit_note THEN -v.vat ELSE v.vat END) AS vat
           FROM origins x
           JOIN accounting.vat_details v ON v.company_id = $1 AND v.entry_id = x.id
           JOIN accounting.journal_entries o ON o.company_id = $1 AND o.id = x.origin
           JOIN crm.customers c ON c.id = v.partner_id
           LEFT JOIN finance.customer_documents d
             ON d.company_id = o.company_id AND d.id = o.source_id AND o.source_type = 'customer_credit_note'
           LEFT JOIN finance.customer_documents i ON i.company_id = d.company_id AND i.id = d.source_invoice_id
          WHERE x.reversed_of IS NULL AND v.direction = 'sales'
          GROUP BY c.id, c.name, c.vat_number, c.country_code, v.vat_regime, v.nature,
                   COALESCE(i.document_date, o.entry_date)
          ORDER BY c.name, c.id",
    )
    .bind(company_id)
    .bind(from)
    .bind(to)
    .fetch_all(conn)
    .await?)
}

/// The VAT number of a customer, in one spelling: Belgian numbers have ten digits, Greek ones nine.
fn eu_number(raw: Option<&str>, country: &str) -> Option<VatNumber> {
    let Parsed::Eu(mut v) = vat::parse(raw?, Some(country)) else {
        return None;
    };
    if let Some(longer) = v
        .equivalent_numbers()
        .into_iter()
        .find(|n| n.len() > v.number.len())
    {
        v.number = longer;
    }
    Some(v)
}

fn is_wrong(v: &VatNumber) -> bool {
    matches!(vat::validate(v), Verdict::BadFormat | Verdict::BadChecksum)
}

/// Collects the messages, in the language of the reader.
struct Problems {
    labels: Catalogue,
    found: Vec<ListingProblem>,
}

impl Problems {
    fn add(&mut self, code: &str, detail: &str) {
        let key = format!("belgian_listing.problem.{code}");
        self.found.push(ListingProblem {
            code: code.into(),
            message: self.labels.get(&key).replace("{}", detail),
        });
    }

    /// A message that names some things, when there are any.
    fn name(&mut self, code: &str, mut names: Vec<String>) {
        names.dedup();
        if names.is_empty() {
            return;
        }
        let more = names.len() > MAX_NAMED;
        names.truncate(MAX_NAMED);
        let mut detail = names.join(", ");
        if more {
            detail.push_str(", …");
        }
        self.add(code, &detail);
    }
}

/// What both listings check: the own VAT number, documents that never reached the ledger and
/// entries made by hand in the grids of the listing.
async fn start(
    conn: &mut PgConnection,
    company_id: Uuid,
    from: NaiveDate,
    to: NaiveDate,
    labels: Catalogue,
    regimes: &[&str],
    grids: &[&str],
) -> AppResult<Problems> {
    let mut problems = Problems {
        labels,
        found: Vec::new(),
    };
    let own = require_belgian(&mut *conn, company_id).await?;
    // The threshold and the amounts to file are in euro.
    if exchange_rates::company_currency(&mut *conn, company_id).await? != "EUR" {
        return Err(AppError::Validation(
            "this listing is for companies that keep their books in euro".into(),
        ));
    }
    if own.is_none_or(|n| n.trim().is_empty()) {
        problems.add("vat_number", "");
    }
    let regimes: Vec<String> = regimes.iter().map(|r| r.to_string()).collect();
    let not_booked: Vec<String> = sqlx::query_scalar(
        "SELECT d.number FROM finance.customer_documents d
          WHERE d.company_id = $1 AND d.status = 'posted' AND d.document_date BETWEEN $2 AND $3
            AND d.net_total <> 0 AND d.vat_regime = ANY($4)
            AND NOT EXISTS (SELECT 1 FROM accounting.journal_entries e
                             WHERE e.company_id = d.company_id AND e.source_id = d.id
                               AND e.source_type IN ('customer_invoice', 'customer_credit_note')
                               AND e.status = 'posted')
          ORDER BY d.document_date, d.number LIMIT 21",
    )
    .bind(company_id)
    .bind(from)
    .bind(to)
    .bind(&regimes)
    .fetch_all(&mut *conn)
    .await?;
    problems.name("not_booked", not_booked);
    let by_hand = made_by_hand(&mut *conn, company_id, from, to, grids).await?;
    problems.name("by_hand", by_hand);
    Ok(problems)
}

async fn client_listing(
    conn: &mut PgConnection,
    company_id: Uuid,
    year: Option<i32>,
    labels: Catalogue,
) -> AppResult<ClientListing> {
    let today = today();
    let year = year.unwrap_or(today.year() - 1);
    let days = (2000..=9999)
        .contains(&year)
        .then(|| NaiveDate::from_ymd_opt(year, 1, 1).zip(NaiveDate::from_ymd_opt(year, 12, 31)))
        .flatten();
    let Some((from, to)) = days else {
        return Err(AppError::Validation("no such year".into()));
    };
    let mut problems = start(
        &mut *conn,
        company_id,
        from,
        to,
        labels,
        &["domestic", "domestic_reverse_charge"],
        &["00", "01", "02", "03", "45", "49"],
    )
    .await?;
    if today <= to {
        problems.add("unfinished", "");
    }

    let mut lines: BTreeMap<String, ClientListingLine> = BTreeMap::new();
    // Customers in Belgium without a number: (name, turnover).
    let mut without: BTreeMap<Uuid, (String, Decimal)> = BTreeMap::new();
    let mut wrong: BTreeMap<String, String> = BTreeMap::new();
    let mut elsewhere: BTreeMap<String, Decimal> = BTreeMap::new();
    for s in sales(&mut *conn, company_id, from, to).await? {
        let number = eu_number(s.vat_number.as_deref(), &s.country_code);
        let domestic = s.vat_regime.starts_with("domestic");
        let Some(number) = number else {
            if domestic && s.country_code == "BE" {
                without
                    .entry(s.customer_id)
                    .or_insert((s.name, Decimal::ZERO))
                    .1 += s.base;
            }
            continue;
        };
        if number.prefix != "BE" {
            continue;
        }
        let full = number.full();
        if !domestic {
            *elsewhere.entry(full).or_default() += s.base;
            continue;
        }
        if is_wrong(&number) {
            wrong.insert(full.clone(), format!("{} ({full})", s.name));
        }
        let line = lines
            .entry(full.clone())
            .or_insert_with(|| ClientListingLine {
                customer_id: s.customer_id,
                name: s.name,
                vat_number: full,
                turnover: Decimal::ZERO,
                vat: Decimal::ZERO,
            });
        line.turnover += s.base;
        line.vat += s.vat;
    }
    lines.retain(|_, l| l.turnover.abs() > THRESHOLD);
    let listed = |full: &String| lines.contains_key(full);
    let wrong: Vec<String> = wrong
        .into_iter()
        .filter(|(full, _)| listed(full))
        .map(|(_, name)| name)
        .collect();
    let without: Vec<String> = without
        .into_values()
        .filter(|(_, turnover)| turnover.abs() > THRESHOLD)
        .map(|(name, _)| name)
        .collect();
    let elsewhere: Vec<String> = elsewhere
        .into_iter()
        .filter(|(_, amount)| !amount.is_zero())
        .map(|(full, _)| full)
        .collect();
    problems.name("invalid_number", wrong);
    problems.name("no_number", without);
    problems.name("not_counted", elsewhere);
    let lines: Vec<ClientListingLine> = lines.into_values().collect();
    Ok(ClientListing {
        year,
        currency: exchange_rates::company_currency(&mut *conn, company_id).await?,
        turnover: lines.iter().map(|l| l.turnover).sum(),
        vat: lines.iter().map(|l| l.vat).sum(),
        lines,
        problems: problems.found,
    })
}

/// The month or quarter of a day, as the listing itself is of a month or a quarter.
fn period_of(day: NaiveDate, quarterly: bool) -> String {
    let period = if quarterly {
        FilingPeriod::Quarter(day.year(), day.month0() / 3 + 1)
    } else {
        FilingPeriod::Month(day.year(), day.month())
    };
    period.code()
}

/// The other way round.
fn parse_period(code: &str) -> Option<FilingPeriod> {
    let (year, rest) = code.split_once('-')?;
    let year = year.parse().ok()?;
    Some(match rest.strip_prefix('Q') {
        Some(quarter) => FilingPeriod::Quarter(year, quarter.parse().ok()?),
        None => FilingPeriod::Month(year, rest.parse().ok()?),
    })
}

fn client_listing_xml(
    declarant: &intervat::Declarant,
    replaces: Option<&str>,
    r: &ClientListing,
    numbers: &[String],
) -> anyhow::Result<Vec<u8>> {
    let listing = [
        ("SequenceNumber", "1".to_string()),
        ("ClientsNbr", r.lines.len().to_string()),
        ("TurnOverSum", money(r.turnover)),
        ("VATAmountSum", money(r.vat)),
    ];
    Xml::file(
        "ns2:ClientListingConsignment",
        "http://www.minfin.fgov.be/ClientListingConsignment",
        &[("ClientListingsNbr", "1".into())],
        |x| {
            x.group_with("ns2:ClientListing", &listing, |x| {
                x.text("ns2:ReplacedClientListing", replaces.unwrap_or_default())?;
                x.declarant(declarant)?;
                x.text("ns2:Period", &r.year.to_string())?;
                for (i, (line, number)) in r.lines.iter().zip(numbers).enumerate() {
                    let sequence = [("SequenceNumber", (i + 1).to_string())];
                    x.group_with("ns2:Client", &sequence, |x| {
                        let by = [("issuedBy", "BE".to_string())];
                        x.text_with("ns2:CompanyVATNumber", &by, number)?;
                        x.text("ns2:TurnOver", &money(line.turnover))?;
                        x.text("ns2:VATAmount", &money(line.vat))
                    })?;
                }
                Ok(())
            })
        },
    )
}

fn intra_eu_listing_xml(
    declarant: &intervat::Declarant,
    replaces: Option<&str>,
    period: FilingPeriod,
    r: &IntraEuListing,
) -> anyhow::Result<Vec<u8>> {
    let listing = [
        ("SequenceNumber", "1".to_string()),
        ("ClientsNbr", r.lines.len().to_string()),
        ("AmountSum", money(r.total)),
    ];
    Xml::file(
        "ns2:IntraConsignment",
        "http://www.minfin.fgov.be/IntraConsignment",
        &[("IntraListingsNbr", "1".into())],
        |x| {
            x.group_with("ns2:IntraListing", &listing, |x| {
                x.text("ns2:ReplacedIntraListing", replaces.unwrap_or_default())?;
                x.declarant(declarant)?;
                x.period("ns2:Period", period)?;
                for (i, line) in r.lines.iter().enumerate() {
                    let sequence = [("SequenceNumber", (i + 1).to_string())];
                    x.group_with("ns2:IntraClient", &sequence, |x| {
                        let (country, number) = line.vat_number.split_at(2);
                        let by = [("issuedBy", country.to_string())];
                        x.text_with("ns2:CompanyVATNumber", &by, number)?;
                        x.text("ns2:Code", &line.code)?;
                        x.text("ns2:Amount", &money(line.amount))?;
                        match line.corrects.as_deref().and_then(parse_period) {
                            Some(p) => x.period("ns2:CorrectingPeriod", p),
                            None => Ok(()),
                        }
                    })?;
                }
                Ok(())
            })
        },
    )
}

async fn intra_eu_listing(
    conn: &mut PgConnection,
    company_id: Uuid,
    fiscal_year_id: Option<Uuid>,
    from_period: Option<i32>,
    to_period: Option<i32>,
    labels: Catalogue,
) -> AppResult<IntraEuListing> {
    let (_, from, to) = period_range(
        &mut *conn,
        company_id,
        fiscal_year_id,
        from_period,
        to_period,
    )
    .await?;
    let mut problems = start(
        &mut *conn,
        company_id,
        from,
        to,
        labels,
        &["intra_eu"],
        &["44", "46", "48"],
    )
    .await?;
    if !is_month_or_quarter(from, to) {
        problems.add("period", "");
    }
    let quarterly = from
        .checked_add_months(Months::new(3))
        .and_then(|d| d.pred_opt())
        == Some(to);

    let mut lines: BTreeMap<(String, &str, Option<String>), IntraEuListingLine> = BTreeMap::new();
    // Per line it would have had: amounts of two lines do not cancel out.
    let mut without: BTreeMap<(Uuid, bool, Option<String>), (String, Decimal)> = BTreeMap::new();
    let mut wrong: BTreeMap<String, String> = BTreeMap::new();
    for s in sales(&mut *conn, company_id, from, to).await? {
        if s.vat_regime != "intra_eu" {
            continue;
        }
        let number =
            eu_number(s.vat_number.as_deref(), &s.country_code).filter(|n| n.prefix != "BE");
        let Some(number) = number else {
            let corrects = s.original_date.filter(|d| *d < from);
            let group = (
                s.customer_id,
                s.nature == "services",
                corrects.map(|d| period_of(d, quarterly)),
            );
            without.entry(group).or_insert((s.name, Decimal::ZERO)).1 += s.base;
            continue;
        };
        let full = number.full();
        if is_wrong(&number) {
            wrong.insert(full.clone(), format!("{} ({full})", s.name));
        }
        let code = if s.nature == "services" { "S" } else { "L" };
        let corrects = s
            .original_date
            .filter(|d| *d < from)
            .map(|d| period_of(d, quarterly));
        lines
            .entry((full.clone(), code, corrects.clone()))
            .or_insert_with(|| IntraEuListingLine {
                customer_id: s.customer_id,
                name: s.name,
                vat_number: full,
                code: code.into(),
                corrects,
                amount: Decimal::ZERO,
            })
            .amount += s.base;
    }
    lines.retain(|_, l| !l.amount.is_zero());
    let listed: Vec<&String> = lines.keys().map(|(full, _, _)| full).collect();
    let wrong: Vec<String> = wrong
        .into_iter()
        .filter(|(full, _)| listed.contains(&full))
        .map(|(_, name)| name)
        .collect();
    let without: Vec<String> = without
        .into_values()
        .filter(|(_, amount)| !amount.is_zero())
        .map(|(name, amount)| format!("{name} ({amount})"))
        .collect();
    problems.name("invalid_number", wrong);
    problems.name("no_eu_number", without);
    let lines: Vec<IntraEuListingLine> = lines.into_values().collect();
    Ok(IntraEuListing {
        from_date: from,
        to_date: to,
        currency: exchange_rates::company_currency(&mut *conn, company_id).await?,
        total: lines.iter().map(|l| l.amount).sum(),
        lines,
        problems: problems.found,
    })
}

/// The language of a listing and its texts.
async fn texts(
    conn: &mut PgConnection,
    company_id: Uuid,
    language: Option<&str>,
) -> AppResult<(String, Catalogue)> {
    let language = report_language(&mut *conn, company_id, language).await?;
    let labels = document_labels(&mut *conn, company_id, &language).await?;
    Ok((language, labels))
}

fn columns(labels: &Catalogue, columns: &[(&str, bool)]) -> Vec<(String, bool)> {
    let heading = |key: &str| labels.get(&format!("belgian_listing.{key}")).to_string();
    columns.iter().map(|(k, n)| (heading(k), *n)).collect()
}

/// The customers with a Belgian VAT number and more than 250 euro of turnover in a calendar year.
#[utoipa::path(get, path = "/accounting/belgian-client-listing", tag = "accounting", params(ClientListingParams),
    responses((status = 200, body = ClientListing), (status = 403, body = ErrorBody),
              (status = 422, body = ErrorBody, description = "The company is not in Belgium, or no such year")))]
async fn belgian_client_listing(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(p): Query<ClientListingParams>,
) -> AppResult<Json<ClientListing>> {
    user.require(Permission::AccountingRead)?;
    let mut tx = snapshot(&state.db).await?;
    let (_, labels) = texts(&mut tx, user.company_id, p.language.as_deref()).await?;
    Ok(Json(
        client_listing(&mut tx, user.company_id, p.year, labels).await?,
    ))
}

/// The Belgian client listing as PDF, CSV or Excel file.
#[utoipa::path(get, path = "/accounting/belgian-client-listing/file", tag = "accounting", params(ClientListingFileParams),
    responses((status = 200, content_type = "application/octet-stream", body = inline(tradocraft_core::import::BinaryFile)),
              (status = 403, body = ErrorBody), (status = 422, body = ErrorBody)))]
async fn belgian_client_listing_file(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(p): Query<ClientListingFileParams>,
) -> AppResult<Response> {
    user.require(Permission::AccountingRead)?;
    let mut tx = snapshot(&state.db).await?;
    let (language, labels) = texts(&mut tx, user.company_id, p.language.as_deref()).await?;
    let r = client_listing(&mut tx, user.company_id, p.year, labels.clone()).await?;
    let list = ListReport {
        code: "belgian_client_listing",
        title: labels
            .get("belgian_listing.titles.client_listing")
            .to_string(),
        subtitle: r.year.to_string(),
        columns: columns(
            &labels,
            &[
                ("vat_number", false),
                ("customer", false),
                ("turnover", true),
                ("vat", true),
            ],
        ),
        rows: r
            .lines
            .iter()
            .map(|l| {
                vec![
                    CellValue::text(&l.vat_number),
                    CellValue::text(&l.name),
                    CellValue::Number(l.turnover),
                    CellValue::Number(l.vat),
                ]
            })
            .collect(),
        total: vec![
            CellValue::Empty,
            CellValue::text(labels.get("belgian_listing.total")),
            CellValue::Number(r.turnover),
            CellValue::Number(r.vat),
        ],
        notes: r.problems.into_iter().map(|p| p.message).collect(),
    };
    let file = list_file(
        &mut tx,
        &state.documents,
        user.company_id,
        p.format,
        &language,
        list,
    )
    .await?;
    drop(tx);
    file.response().await
}

/// The Belgian client listing as the XML file that Intervat takes.
#[utoipa::path(get, path = "/accounting/belgian-client-listing/intervat", tag = "accounting", params(ClientListingIntervatParams),
    responses((status = 200, content_type = "application/xml", body = inline(tradocraft_core::import::BinaryFile)),
              (status = 403, body = ErrorBody),
              (status = 422, body = ErrorBody, description = "Something the file cannot hold, such as a wrong VAT number")))]
async fn belgian_client_listing_intervat(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(p): Query<ClientListingIntervatParams>,
) -> AppResult<Response> {
    user.require(Permission::AccountingRead)?;
    let mut tx = snapshot(&state.db).await?;
    let texts = Texts::load(&mut tx, user.company_id, p.language.as_deref()).await?;
    let declarant = intervat::declarant(&mut tx, user.company_id, &texts).await?;
    let replaces = intervat::reference(p.replaces.as_deref(), &texts)?;
    let r = client_listing(&mut tx, user.company_id, p.year, texts.0.clone()).await?;
    if r.year >= today().year() {
        return Err(texts.refuse("belgian_listing.problem.unfinished", ""));
    }
    let numbers: Vec<Option<String>> = r
        .lines
        .iter()
        .map(|l| intervat::belgian_digits(&l.vat_number))
        .collect();
    let wrong: Vec<String> = r
        .lines
        .iter()
        .zip(&numbers)
        .filter(|(_, number)| number.is_none())
        .map(|(l, _)| format!("{} ({})", l.name, l.vat_number))
        .take(MAX_NAMED)
        .collect();
    if !wrong.is_empty() {
        return Err(texts.refuse("belgian_listing.problem.invalid_number", &wrong.join(", ")));
    }
    let numbers: Vec<String> = numbers.into_iter().flatten().collect();
    let bytes = client_listing_xml(&declarant, replaces, &r, &numbers)?;
    let name = format!("client-listing-{}-{}", declarant.vat_number, r.year);
    Ok(intervat::response(&name, bytes))
}

/// Goods and services to customers with a VAT number of another EU country, over fiscal periods.
#[utoipa::path(get, path = "/accounting/belgian-intra-eu-listing", tag = "accounting", params(IntraEuListingParams),
    responses((status = 200, body = IntraEuListing), (status = 403, body = ErrorBody),
              (status = 404, body = ErrorBody),
              (status = 422, body = ErrorBody, description = "The company is not in Belgium, or a wrong choice of periods")))]
async fn belgian_intra_eu_listing(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(p): Query<IntraEuListingParams>,
) -> AppResult<Json<IntraEuListing>> {
    user.require(Permission::AccountingRead)?;
    let mut tx = snapshot(&state.db).await?;
    let (_, labels) = texts(&mut tx, user.company_id, p.language.as_deref()).await?;
    let listing = intra_eu_listing(
        &mut tx,
        user.company_id,
        p.fiscal_year_id,
        p.from_period,
        p.to_period,
        labels,
    )
    .await?;
    Ok(Json(listing))
}

/// The Belgian intra-EU listing as PDF, CSV or Excel file.
#[utoipa::path(get, path = "/accounting/belgian-intra-eu-listing/file", tag = "accounting", params(IntraEuListingFileParams),
    responses((status = 200, content_type = "application/octet-stream", body = inline(tradocraft_core::import::BinaryFile)),
              (status = 403, body = ErrorBody), (status = 404, body = ErrorBody),
              (status = 422, body = ErrorBody)))]
async fn belgian_intra_eu_listing_file(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(p): Query<IntraEuListingFileParams>,
) -> AppResult<Response> {
    user.require(Permission::AccountingRead)?;
    let mut tx = snapshot(&state.db).await?;
    let (language, labels) = texts(&mut tx, user.company_id, p.language.as_deref()).await?;
    let r = intra_eu_listing(
        &mut tx,
        user.company_id,
        p.fiscal_year_id,
        p.from_period,
        p.to_period,
        labels.clone(),
    )
    .await?;
    let list = ListReport {
        code: "belgian_intra_eu_listing",
        title: labels
            .get("belgian_listing.titles.intra_eu_listing")
            .to_string(),
        subtitle: format!("{} - {}", format_date(r.from_date), format_date(r.to_date)),
        columns: columns(
            &labels,
            &[
                ("vat_number", false),
                ("customer", false),
                ("code", false),
                ("corrects", false),
                ("amount", true),
            ],
        ),
        rows: r
            .lines
            .iter()
            .map(|l| {
                vec![
                    CellValue::text(&l.vat_number),
                    CellValue::text(&l.name),
                    CellValue::text(&l.code),
                    CellValue::text(l.corrects.as_deref().unwrap_or_default()),
                    CellValue::Number(l.amount),
                ]
            })
            .collect(),
        total: vec![
            CellValue::Empty,
            CellValue::text(labels.get("belgian_listing.total")),
            CellValue::Empty,
            CellValue::Empty,
            CellValue::Number(r.total),
        ],
        notes: r.problems.into_iter().map(|p| p.message).collect(),
    };
    let file = list_file(
        &mut tx,
        &state.documents,
        user.company_id,
        p.format,
        &language,
        list,
    )
    .await?;
    drop(tx);
    file.response().await
}

/// The Belgian intra-EU listing as the XML file that Intervat takes.
#[utoipa::path(get, path = "/accounting/belgian-intra-eu-listing/intervat", tag = "accounting", params(IntraEuListingIntervatParams),
    responses((status = 200, content_type = "application/xml", body = inline(tradocraft_core::import::BinaryFile)),
              (status = 403, body = ErrorBody), (status = 404, body = ErrorBody),
              (status = 422, body = ErrorBody, description = "Nothing to list, or something the file cannot hold")))]
async fn belgian_intra_eu_listing_intervat(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(p): Query<IntraEuListingIntervatParams>,
) -> AppResult<Response> {
    user.require(Permission::AccountingRead)?;
    let mut tx = snapshot(&state.db).await?;
    let texts = Texts::load(&mut tx, user.company_id, p.language.as_deref()).await?;
    let declarant = intervat::declarant(&mut tx, user.company_id, &texts).await?;
    let replaces = intervat::reference(p.replaces.as_deref(), &texts)?;
    let r = intra_eu_listing(
        &mut tx,
        user.company_id,
        p.fiscal_year_id,
        p.from_period,
        p.to_period,
        texts.0.clone(),
    )
    .await?;
    let Some(period) = FilingPeriod::of(r.from_date, r.to_date) else {
        return Err(texts.refuse("belgian_listing.problem.period", ""));
    };
    if r.lines.is_empty() {
        return Err(texts.refuse("intervat.empty", ""));
    }
    // A number of another country is refused only when it has not the shape of one: the check
    // digits of some countries have exceptions that are not known here.
    let wrong: Vec<String> = r
        .lines
        .iter()
        .filter(|l| {
            eu_number(Some(&l.vat_number), "")
                .is_none_or(|n| vat::validate(&n) == Verdict::BadFormat)
        })
        .map(|l| format!("{} ({})", l.name, l.vat_number))
        .take(MAX_NAMED)
        .collect();
    if !wrong.is_empty() {
        return Err(texts.refuse("belgian_listing.problem.invalid_number", &wrong.join(", ")));
    }
    let bytes = intra_eu_listing_xml(&declarant, replaces, period, &r)?;
    let name = format!(
        "intra-eu-listing-{}-{}",
        declarant.vat_number,
        period.code()
    );
    Ok(intervat::response(&name, bytes))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_client_listing_has_its_parts_in_the_order_of_the_schema() {
        use rust_decimal_macros::dec;
        let declarant = intervat::Declarant::named("0403170701", "Tester");
        let r = ClientListing {
            year: 2026,
            currency: "EUR".into(),
            lines: vec![ClientListingLine {
                customer_id: Uuid::nil(),
                name: "One".into(),
                vat_number: "BE0428759497".into(),
                turnover: dec!(-300),
                vat: dec!(-63.5),
            }],
            turnover: dec!(-300),
            vat: dec!(-63.5),
            problems: Vec::new(),
        };
        let file = client_listing_xml(&declarant, None, &r, &["0428759497".into()]).unwrap();
        assert_eq!(
            String::from_utf8(file).unwrap(),
            r#"<?xml version="1.0" encoding="UTF-8"?>
<ns2:ClientListingConsignment xmlns="http://www.minfin.fgov.be/InputCommon" xmlns:ns2="http://www.minfin.fgov.be/ClientListingConsignment" ClientListingsNbr="1">
  <ns2:ClientListing SequenceNumber="1" ClientsNbr="1" TurnOverSum="-300.00" VATAmountSum="-63.50">
    <ns2:Declarant>
      <VATNumber>0403170701</VATNumber>
      <Name>Tester</Name>
      <CountryCode>BE</CountryCode>
    </ns2:Declarant>
    <ns2:Period>2026</ns2:Period>
    <ns2:Client SequenceNumber="1">
      <ns2:CompanyVATNumber issuedBy="BE">0428759497</ns2:CompanyVATNumber>
      <ns2:TurnOver>-300.00</ns2:TurnOver>
      <ns2:VATAmount>-63.50</ns2:VATAmount>
    </ns2:Client>
  </ns2:ClientListing>
</ns2:ClientListingConsignment>"#
        );
    }

    #[test]
    fn a_vat_number_has_one_spelling() {
        let full = |raw: &str, country: &str| eu_number(Some(raw), country).map(|v| v.full());
        assert_eq!(full("BE 428.759.497", "BE").unwrap(), "BE0428759497");
        assert_eq!(full("0428.759.497", "BE").unwrap(), "BE0428759497");
        assert_eq!(full("GR 12345678", "GR").unwrap(), "EL012345678");
        assert_eq!(full("CHE-123.456.788", "CH"), None);
        assert_eq!(full(" ", "BE"), None);
        assert_eq!(eu_number(None, "BE"), None);
    }

    #[test]
    fn a_correction_names_its_month_or_quarter() {
        let day = NaiveDate::from_ymd_opt(2027, 5, 9).unwrap();
        assert_eq!(period_of(day, false), "2027-05");
        assert_eq!(period_of(day, true), "2027-Q2");
        for quarterly in [false, true] {
            let code = period_of(day, quarterly);
            assert_eq!(parse_period(&code).unwrap().code(), code);
        }
    }
}
