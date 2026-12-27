//! The periodic VAT return of a Belgian company (ADR 0151): the grids of the form, from the VAT
//! figures of invoices and credit notes and from entries made by hand with a grid as tag.

use axum::extract::{Query, State};
use axum::Json;
use chrono::{Datelike, Months, NaiveDate};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgConnection};
use std::collections::BTreeMap;
use tradocraft_core::{exchange_rates, AppError, AppResult, AppState, CurrentUser, Permission};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::balances::period_range;
use crate::statements::{report_language, snapshot};

type ErrorBody = tradocraft_core::error::ErrorBody;

/// Every grid that is filled in, and whether a debit makes it larger. 71 and 72 are the result.
const GRIDS: [(&str, bool); 27] = [
    ("00", false),
    ("01", false),
    ("02", false),
    ("03", false),
    ("44", false),
    ("45", false),
    ("46", false),
    ("47", false),
    ("48", true),
    ("49", true),
    ("81", true),
    ("82", true),
    ("83", true),
    ("84", false),
    ("85", false),
    ("86", true),
    ("87", true),
    ("88", true),
    ("54", false),
    ("55", false),
    ("56", false),
    ("57", false),
    ("61", false),
    ("63", false),
    ("59", true),
    ("62", true),
    ("64", true),
];
/// Their total is the VAT owed to the State (XX), and that of the others the VAT to deduct (YY).
const DUE: [&str; 6] = ["54", "55", "56", "57", "61", "63"];
const DEDUCTIBLE: [&str; 3] = ["59", "62", "64"];
const MAX_LINES: usize = 5000;

/// Entries of documents, which have VAT figures of their own.
const DOCUMENTS: [&str; 4] = [
    "customer_invoice",
    "customer_credit_note",
    "supplier_invoice",
    "supplier_credit_note",
];

#[derive(Debug, Deserialize, IntoParams)]
pub struct BelgianVatParams {
    /// Default: the fiscal year that holds today.
    pub fiscal_year_id: Option<Uuid>,
    /// First period number (default 1).
    pub from_period: Option<i32>,
    /// Last period number (default: the last of the year).
    pub to_period: Option<i32>,
    /// The language of the names; default: that of the company.
    pub language: Option<String>,
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct BelgianVatLinesParams {
    pub fiscal_year_id: Option<Uuid>,
    pub from_period: Option<i32>,
    pub to_period: Option<i32>,
    /// The grid, such as 03.
    pub grid: String,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct BelgianVatGrid {
    pub grid: String,
    pub name: String,
    #[schema(value_type = String)]
    pub amount: Decimal,
}

/// Something to look at before the return is filed.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct BelgianVatProblem {
    /// period | vat_number | drafts | unknown_rate | without_figures | negative
    pub code: String,
    pub message: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct BelgianVatReturn {
    pub fiscal_year_id: Uuid,
    #[schema(value_type = String, format = Date)]
    pub from_date: NaiveDate,
    #[schema(value_type = String, format = Date)]
    pub to_date: NaiveDate,
    pub currency: String,
    /// The grids that are not zero, in the order of the form.
    pub grids: Vec<BelgianVatGrid>,
    /// The VAT owed: 54 + 55 + 56 + 57 + 61 + 63.
    #[schema(value_type = String)]
    pub due: Decimal,
    /// The VAT to deduct: 59 + 62 + 64.
    #[schema(value_type = String)]
    pub deductible: Decimal,
    /// 71 when positive (to pay), 72 when negative (to get back).
    #[schema(value_type = String)]
    pub balance: Decimal,
    pub problems: Vec<BelgianVatProblem>,
}

/// An entry behind a grid, with its share.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct BelgianVatLine {
    pub entry_id: Uuid,
    pub number: String,
    #[schema(value_type = String, format = Date)]
    pub entry_date: NaiveDate,
    pub reference: String,
    pub memo: String,
    #[schema(value_type = String)]
    pub amount: Decimal,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct BelgianVatLines {
    /// True when there were more entries than the 5000 returned.
    pub truncated: bool,
    pub lines: Vec<BelgianVatLine>,
}

#[derive(Debug, FromRow)]
struct Figure {
    entry_id: Uuid,
    direction: String,
    credit_note: bool,
    vat_regime: String,
    vat_rate: Decimal,
    nature: String,
    base: Decimal,
    vat: Decimal,
}

/// The grids of one figure, with what it adds. None for a sale at a rate that Belgium does not have.
fn grids_of(f: &Figure) -> Option<Vec<(&'static str, Decimal)>> {
    let regime = f.vat_regime.as_str();
    let (base, vat) = (f.base, f.vat);
    let services = f.nature == "services";
    if f.direction == "sales" {
        if f.credit_note {
            let grid = if regime == "intra_eu" { "48" } else { "49" };
            return Some(vec![(grid, base), ("64", vat)]);
        }
        let grid = match regime {
            "domestic" => {
                let rate = f.vat_rate.normalize().to_string();
                match rate.as_str() {
                    "0" => "00",
                    "6" => "01",
                    "12" => "02",
                    "21" => "03",
                    _ => return None,
                }
            }
            "domestic_reverse_charge" => "45",
            "intra_eu" if services => "44",
            "intra_eu" => "46",
            _ => "47",
        };
        return Some(vec![(grid, base), ("54", vat)]);
    }
    let kind = match f.nature.as_str() {
        "goods" => "81",
        "investment" => "83",
        _ => "82",
    };
    if f.credit_note {
        // 81 to 83 are net of credit notes; 86 to 88 are not.
        let grid = if regime == "intra_eu" { "84" } else { "85" };
        let mut out = vec![(kind, -base), (grid, base)];
        if regime == "domestic" {
            out.push(("63", vat));
        } else {
            // There is no VAT on the credit note, so not 63: what was deducted goes back to the
            // State, and what was owed comes back.
            out.extend([("61", vat), ("62", vat)]);
        }
        return Some(out);
    }
    let mut out = vec![(kind, base), ("59", vat)];
    match regime {
        "domestic" => {}
        "intra_eu" => out.extend([(if services { "88" } else { "86" }, base), ("55", vat)]),
        // Customs charged the VAT of these goods; its document is booked by hand.
        "outside_eu" if !services && f.vat_rate.is_zero() => {}
        "outside_eu" if !services => out.extend([("87", base), ("57", vat)]),
        _ => out.extend([("87", base), ("56", vat)]),
    }
    Some(out)
}

/// A return is for one calendar month or quarter.
pub fn is_month_or_quarter(from: NaiveDate, to: NaiveDate) -> bool {
    let ends = |months: u32| {
        from.checked_add_months(Months::new(months))
            .and_then(|d| d.pred_opt())
            == Some(to)
    };
    from.day() == 1 && (ends(1) || (ends(3) && from.month0() % 3 == 0))
}

/// What one entry has in the grids: from its figures, or from the tags of an entry made by hand.
struct Found {
    /// (entry, grid) to amount
    amounts: BTreeMap<(Uuid, &'static str), Decimal>,
    /// Sales at a rate that has no grid.
    unknown: Vec<Decimal>,
}

/// Entries made by hand with tags: (entry, tag, debit less credit). Documents and what reverses them
/// are not in it: they count by their figures alone.
async fn tagged(
    conn: &mut PgConnection,
    company_id: Uuid,
    from: NaiveDate,
    to: NaiveDate,
) -> AppResult<Vec<(Uuid, String, Decimal)>> {
    Ok(sqlx::query_as(
        "WITH RECURSIVE tagged AS (
             SELECT DISTINCT e.id, e.source_type, e.reversed_of
               FROM accounting.journal_entries e
               JOIN accounting.journal_lines l ON l.company_id = e.company_id AND l.entry_id = e.id
              WHERE e.company_id = $1 AND l.tax_tags <> '{}' AND e.status = 'posted'
                AND e.entry_date BETWEEN $2 AND $3
         ), origins AS (
             SELECT * FROM tagged
             UNION ALL
             SELECT c.id, o.source_type, o.reversed_of
               FROM origins c
               JOIN accounting.journal_entries o ON o.company_id = $1 AND o.id = c.reversed_of
         )
         SELECT l.entry_id, t.tag, sum(l.debit - l.credit)
           FROM accounting.journal_lines l
          CROSS JOIN LATERAL (SELECT DISTINCT unnest(l.tax_tags) AS tag) t
          WHERE l.company_id = $1 AND l.entry_id IN (SELECT id FROM tagged)
            AND l.entry_id NOT IN (SELECT id FROM origins WHERE source_type = ANY($4))
          GROUP BY l.entry_id, t.tag",
    )
    .bind(company_id)
    .bind(from)
    .bind(to)
    .bind(DOCUMENTS)
    .fetch_all(&mut *conn)
    .await?)
}

/// The numbers of the entries made by hand that count in one of the grids, by date.
pub async fn made_by_hand(
    conn: &mut PgConnection,
    company_id: Uuid,
    from: NaiveDate,
    to: NaiveDate,
    grids: &[&str],
) -> AppResult<Vec<String>> {
    let ids: Vec<Uuid> = tagged(&mut *conn, company_id, from, to)
        .await?
        .into_iter()
        .filter(|(_, tag, amount)| grids.contains(&tag.as_str()) && !amount.is_zero())
        .map(|(entry, _, _)| entry)
        .collect();
    Ok(sqlx::query_scalar(
        "SELECT number FROM accounting.journal_entries
          WHERE company_id = $1 AND id = ANY($2) ORDER BY entry_date, number",
    )
    .bind(company_id)
    .bind(&ids)
    .fetch_all(conn)
    .await?)
}

async fn find(
    conn: &mut PgConnection,
    company_id: Uuid,
    from: NaiveDate,
    to: NaiveDate,
) -> AppResult<Found> {
    let figures: Vec<Figure> = sqlx::query_as(
        "SELECT v.entry_id, v.direction, v.credit_note, v.vat_regime, v.vat_rate, v.nature,
                v.base, v.vat
           FROM accounting.vat_details v
           JOIN accounting.journal_entries e ON e.company_id = v.company_id AND e.id = v.entry_id
          WHERE v.company_id = $1 AND e.status = 'posted' AND e.entry_date BETWEEN $2 AND $3",
    )
    .bind(company_id)
    .bind(from)
    .bind(to)
    .fetch_all(&mut *conn)
    .await?;
    let mut amounts: BTreeMap<(Uuid, &'static str), Decimal> = BTreeMap::new();
    let mut unknown = Vec::new();
    for f in figures
        .iter()
        .filter(|f| !f.base.is_zero() || !f.vat.is_zero())
    {
        match grids_of(f) {
            Some(grids) => {
                for (grid, amount) in grids {
                    *amounts.entry((f.entry_id, grid)).or_default() += amount;
                }
            }
            None => unknown.push(f.vat_rate.normalize()),
        }
    }
    unknown.sort();
    unknown.dedup();
    for (entry, tag, balance) in tagged(&mut *conn, company_id, from, to).await? {
        if let Some((grid, debit)) = GRIDS.iter().find(|(g, _)| *g == tag) {
            let amount = if *debit { balance } else { -balance };
            *amounts.entry((entry, grid)).or_default() += amount;
        }
    }
    amounts.retain(|_, a| !a.is_zero());
    Ok(Found { amounts, unknown })
}

/// Refuses a company that is not in Belgium; else its VAT number.
pub async fn require_belgian(
    conn: &mut PgConnection,
    company_id: Uuid,
) -> AppResult<Option<String>> {
    let (country, vat_number): (String, Option<String>) =
        sqlx::query_as("SELECT country_code::text, vat_number FROM core.companies WHERE id = $1")
            .bind(company_id)
            .fetch_one(conn)
            .await?;
    if country != "BE" {
        return Err(AppError::Validation(
            "this report is for companies in Belgium".into(),
        ));
    }
    Ok(vat_number)
}

pub(crate) async fn make(
    conn: &mut PgConnection,
    company_id: Uuid,
    fiscal_year_id: Option<Uuid>,
    from_period: Option<i32>,
    to_period: Option<i32>,
    language: Option<&str>,
) -> AppResult<BelgianVatReturn> {
    let vat_number = require_belgian(&mut *conn, company_id).await?;
    let (year, from, to) = period_range(
        &mut *conn,
        company_id,
        fiscal_year_id,
        from_period,
        to_period,
    )
    .await?;
    let language = report_language(&mut *conn, company_id, language).await?;
    let labels =
        tradocraft_core::translations::document_labels(&mut *conn, company_id, &language).await?;
    let get = |key: String| labels.get(&format!("belgian_vat.{key}")).to_string();
    let found = find(&mut *conn, company_id, from, to).await?;
    let mut totals: BTreeMap<&str, Decimal> = BTreeMap::new();
    for ((_, grid), amount) in &found.amounts {
        *totals.entry(grid).or_default() += *amount;
    }
    let sum = |grids: &[&str]| -> Decimal { grids.iter().filter_map(|g| totals.get(g)).sum() };
    let (due, deductible) = (sum(&DUE), sum(&DEDUCTIBLE));

    let mut problems = Vec::new();
    let mut problem = |code: &str, detail: &str| {
        problems.push(BelgianVatProblem {
            code: code.into(),
            message: get(format!("problem.{code}")).replace("{}", detail),
        });
    };
    if !is_month_or_quarter(from, to) {
        problem("period", "");
    }
    if vat_number.is_none_or(|n| n.trim().is_empty()) {
        problem("vat_number", "");
    }
    let drafts: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM accounting.journal_entries
          WHERE company_id = $1 AND status = 'draft' AND entry_date BETWEEN $2 AND $3",
    )
    .bind(company_id)
    .bind(from)
    .bind(to)
    .fetch_one(&mut *conn)
    .await?;
    if drafts > 0 {
        problem("drafts", &drafts.to_string());
    }
    if !found.unknown.is_empty() {
        let rates: Vec<String> = found.unknown.iter().map(|r| format!("{r}%")).collect();
        problem("unknown_rate", &rates.join(", "));
    }
    // Approvals of before the figures were kept that were taken back since, and what reverses them.
    let without: Vec<String> = sqlx::query_scalar(
        "WITH RECURSIVE origins AS (
             SELECT e.id, e.source_type, e.reversed_of
               FROM accounting.journal_entries e
              WHERE e.company_id = $1 AND e.status = 'posted' AND e.entry_date BETWEEN $2 AND $3
                AND (e.source_type = ANY($4) OR e.reversed_of IS NOT NULL)
                AND NOT EXISTS (SELECT 1 FROM accounting.vat_details v
                                 WHERE v.company_id = e.company_id AND v.entry_id = e.id)
             UNION ALL
             SELECT c.id, o.source_type, o.reversed_of
               FROM origins c
               JOIN accounting.journal_entries o ON o.company_id = $1 AND o.id = c.reversed_of
         )
         SELECT e.number FROM accounting.journal_entries e
          WHERE e.company_id = $1
            AND e.id IN (SELECT id FROM origins WHERE source_type = ANY($4))
          ORDER BY e.entry_date, e.number LIMIT 20",
    )
    .bind(company_id)
    .bind(from)
    .bind(to)
    .bind(DOCUMENTS)
    .fetch_all(&mut *conn)
    .await?;
    if !without.is_empty() {
        problem("without_figures", &without.join(", "));
    }
    let negative: Vec<&str> = GRIDS
        .iter()
        .map(|(g, _)| *g)
        .filter(|g| totals.get(g).is_some_and(|a| *a < Decimal::ZERO))
        .collect();
    if !negative.is_empty() {
        problem("negative", &negative.join(", "));
    }

    let mut grids: Vec<BelgianVatGrid> = GRIDS
        .iter()
        .filter_map(|(g, _)| totals.get(g).map(|a| (*g, *a)))
        .filter(|(_, a)| !a.is_zero())
        .map(|(grid, amount)| BelgianVatGrid {
            grid: grid.into(),
            name: get(format!("grid.{grid}")),
            amount,
        })
        .collect();
    let balance = due - deductible;
    if !balance.is_zero() {
        let grid = if balance > Decimal::ZERO { "71" } else { "72" };
        grids.push(BelgianVatGrid {
            grid: grid.into(),
            name: get(format!("grid.{grid}")),
            amount: balance.abs(),
        });
    }
    Ok(BelgianVatReturn {
        fiscal_year_id: year,
        from_date: from,
        to_date: to,
        currency: exchange_rates::company_currency(&mut *conn, company_id).await?,
        grids,
        due,
        deductible,
        balance,
        problems,
    })
}

/// The figures of the Belgian VAT return over fiscal periods.
#[utoipa::path(get, path = "/accounting/reports/belgian-vat-return", tag = "accounting", params(BelgianVatParams),
    responses((status = 200, body = BelgianVatReturn), (status = 403, body = ErrorBody),
              (status = 404, body = ErrorBody),
              (status = 422, body = ErrorBody, description = "The company is not in Belgium, or a wrong choice of periods")))]
pub(crate) async fn belgian_vat_return(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(p): Query<BelgianVatParams>,
) -> AppResult<Json<BelgianVatReturn>> {
    user.require(Permission::AccountingRead)?;
    let mut tx = snapshot(&state.db).await?;
    Ok(Json(
        make(
            &mut tx,
            user.company_id,
            p.fiscal_year_id,
            p.from_period,
            p.to_period,
            p.language.as_deref(),
        )
        .await?,
    ))
}

#[derive(FromRow)]
struct EntryRow {
    id: Uuid,
    number: String,
    entry_date: NaiveDate,
    reference: String,
    memo: String,
}

/// The entries behind one grid of the Belgian VAT return, by date.
#[utoipa::path(get, path = "/accounting/reports/belgian-vat-return/lines", tag = "accounting", params(BelgianVatLinesParams),
    responses((status = 200, body = BelgianVatLines), (status = 403, body = ErrorBody),
              (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub(crate) async fn belgian_vat_return_lines(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(p): Query<BelgianVatLinesParams>,
) -> AppResult<Json<BelgianVatLines>> {
    user.require(Permission::AccountingRead)?;
    if !GRIDS.iter().any(|(g, _)| *g == p.grid) {
        return Err(AppError::Validation("no such grid".into()));
    }
    let mut tx = snapshot(&state.db).await?;
    require_belgian(&mut tx, user.company_id).await?;
    let (_, from, to) = period_range(
        &mut tx,
        user.company_id,
        p.fiscal_year_id,
        p.from_period,
        p.to_period,
    )
    .await?;
    let found = find(&mut tx, user.company_id, from, to).await?;
    let amounts: BTreeMap<Uuid, Decimal> = found
        .amounts
        .into_iter()
        .filter(|((_, grid), _)| *grid == p.grid)
        .map(|((entry, _), amount)| (entry, amount))
        .collect();
    let ids: Vec<Uuid> = amounts.keys().copied().collect();
    let entries: Vec<EntryRow> = sqlx::query_as(
        "SELECT id, number, entry_date, reference, memo FROM accounting.journal_entries
          WHERE company_id = $1 AND id = ANY($2) ORDER BY entry_date, number LIMIT $3",
    )
    .bind(user.company_id)
    .bind(&ids)
    .bind(MAX_LINES as i64)
    .fetch_all(&mut *tx)
    .await?;
    Ok(Json(BelgianVatLines {
        truncated: ids.len() > MAX_LINES,
        lines: entries
            .into_iter()
            .map(|e| BelgianVatLine {
                amount: amounts[&e.id],
                entry_id: e.id,
                number: e.number,
                entry_date: e.entry_date,
                reference: e.reference,
                memo: e.memo,
            })
            .collect(),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    fn grids(
        direction: &str,
        credit_note: bool,
        regime: &str,
        rate: Decimal,
        nature: &str,
    ) -> Option<String> {
        let f = Figure {
            entry_id: Uuid::nil(),
            direction: direction.into(),
            credit_note,
            vat_regime: regime.into(),
            vat_rate: rate,
            nature: nature.into(),
            base: dec!(100),
            vat: rate,
        };
        let mut out: Vec<String> = grids_of(&f)?
            .into_iter()
            .filter(|(_, a)| !a.is_zero())
            .map(|(g, a)| format!("{g}:{}", a.normalize()))
            .collect();
        out.sort();
        Some(out.join(" "))
    }

    #[test]
    fn sales_go_to_their_grids() {
        let sale = |r: &str, rate, n: &str| grids("sales", false, r, rate, n).unwrap();
        assert_eq!(sale("domestic", dec!(21.00), "goods"), "03:100 54:21");
        assert_eq!(sale("domestic", dec!(12), "goods"), "02:100 54:12");
        assert_eq!(sale("domestic", dec!(6), "services"), "01:100 54:6");
        assert_eq!(sale("domestic", dec!(0), "goods"), "00:100");
        assert_eq!(
            sale("domestic_reverse_charge", dec!(0), "services"),
            "45:100"
        );
        assert_eq!(sale("intra_eu", dec!(0), "goods"), "46:100");
        assert_eq!(sale("intra_eu", dec!(0), "services"), "44:100");
        assert_eq!(sale("outside_eu", dec!(0), "goods"), "47:100");
        assert_eq!(grids("sales", false, "domestic", dec!(19), "goods"), None);
        let credit = |r: &str, rate| grids("sales", true, r, rate, "goods").unwrap();
        assert_eq!(credit("domestic", dec!(21)), "49:100 64:21");
        assert_eq!(credit("intra_eu", dec!(0)), "48:100");
        assert_eq!(credit("outside_eu", dec!(0)), "49:100");
    }

    #[test]
    fn purchases_go_to_their_grids() {
        let buy = |r: &str, rate, n: &str| grids("purchase", false, r, rate, n).unwrap();
        assert_eq!(buy("domestic", dec!(21), "goods"), "59:21 81:100");
        assert_eq!(buy("domestic", dec!(0), "investment"), "83:100");
        assert_eq!(
            buy("domestic_reverse_charge", dec!(21), "services"),
            "56:21 59:21 82:100 87:100"
        );
        assert_eq!(
            buy("intra_eu", dec!(21), "other_goods"),
            "55:21 59:21 82:100 86:100"
        );
        assert_eq!(
            buy("intra_eu", dec!(21), "services"),
            "55:21 59:21 82:100 88:100"
        );
        assert_eq!(
            buy("outside_eu", dec!(21), "services"),
            "56:21 59:21 82:100 87:100"
        );
        assert_eq!(
            buy("outside_eu", dec!(21), "goods"),
            "57:21 59:21 81:100 87:100"
        );
        assert_eq!(buy("outside_eu", dec!(0), "goods"), "81:100");
        let credit = |r: &str, n: &str| grids("purchase", true, r, dec!(21), n).unwrap();
        assert_eq!(credit("domestic", "goods"), "63:21 81:-100 85:100");
        assert_eq!(credit("intra_eu", "services"), "61:21 62:21 82:-100 84:100");
        assert_eq!(
            credit("domestic_reverse_charge", "investment"),
            "61:21 62:21 83:-100 85:100"
        );
    }

    #[test]
    fn a_return_is_for_a_month_or_a_quarter() {
        let d = |m, day| NaiveDate::from_ymd_opt(2027, m, day).unwrap();
        assert!(is_month_or_quarter(d(2, 1), d(2, 28)));
        assert!(is_month_or_quarter(d(4, 1), d(6, 30)));
        assert!(!is_month_or_quarter(d(2, 1), d(4, 30)));
        assert!(!is_month_or_quarter(d(1, 1), d(12, 31)));
        assert!(!is_month_or_quarter(d(1, 15), d(2, 14)));
    }
}
