//! The profit and loss account, the balance sheet (ADR 0141) and the cash flow statement by the
//! indirect method (ADR 0142): the balances of whole fiscal periods, added up by a layout, side by
//! side for other periods or per value of an analytic dimension.

use std::collections::{BTreeMap, HashMap};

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
use crate::disposals;
use crate::layouts::{self, localized, LayoutLine, ReportLayout, KINDS_ERROR, LAYOUT_KINDS};

type ErrorBody = tradocraft_core::error::ErrorBody;

/// Columns of one report; more do not fit a screen or a page.
const MAX_COLUMNS: usize = 60;

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
pub struct StatementParams {
    /// profit_loss | balance_sheet | cash_flow
    pub kind: String,
    /// Default: the company's default layout, else the generic one.
    pub layout_id: Option<Uuid>,
    /// Default: the fiscal year that holds today.
    pub fiscal_year_id: Option<Uuid>,
    /// First period number (default 1). A balance sheet is of the end of the last period.
    pub from_period: Option<i32>,
    /// Last period number (default: the last of the year).
    pub to_period: Option<i32>,
    /// Columns next to it: previous_year (the same periods), previous_period (as many periods
    /// just before) or periods (one column per period).
    pub compare: Option<String>,
    /// Profit and loss: one column per value of this dimension.
    pub dimension_id: Option<Uuid>,
    /// Profit and loss: only what is booked on this analytic account.
    pub analytic_account_id: Option<Uuid>,
    /// The language of the labels and account names; default: that of the company.
    pub language: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct StatementColumn {
    /// The first day; a balance sheet counts everything up to `to_date`.
    #[schema(value_type = String, format = Date)]
    pub from_date: NaiveDate,
    #[schema(value_type = String, format = Date)]
    pub to_date: NaiveDate,
    /// period | total (of the columns before it) | analytic | without_analytic
    pub column_type: String,
    /// The analytic account of the column.
    pub analytic_account_id: Option<Uuid>,
    pub analytic_name: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct StatementAccount {
    pub account_id: Uuid,
    pub code: String,
    pub name: String,
    /// One per column, on the side of its line.
    #[schema(value_type = Vec<String>)]
    pub amounts: Vec<Decimal>,
}

#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct FinancialStatementLine {
    pub code: String,
    pub label: String,
    /// heading | accounts | total | result_year | result_earlier | cash_opening | cash_closing | disposal_result | disposal_proceeds
    pub line_type: String,
    pub level: i32,
    /// One per column; none for a heading.
    #[schema(value_type = Vec<String>)]
    pub amounts: Vec<Decimal>,
    /// The accounts of the line that have an amount.
    pub accounts: Vec<StatementAccount>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct FinancialStatement {
    pub kind: String,
    pub layout_id: Option<Uuid>,
    pub layout_name: String,
    pub fiscal_year_id: Uuid,
    pub currency: String,
    pub language: String,
    pub columns: Vec<StatementColumn>,
    pub lines: Vec<FinancialStatementLine>,
    /// Accounts with an amount that no line of the layout takes: the totals miss them. The
    /// amounts are debit minus credit.
    pub unassigned: Vec<StatementAccount>,
    /// The profit (or loss, negative) per column as the ledger has it, whatever the layout: of
    /// the periods for a profit and loss account or a cash flow statement, of the fiscal year so
    /// far for a balance sheet.
    #[schema(value_type = Vec<String>)]
    pub result: Vec<Decimal>,
}

#[derive(Debug, Clone, FromRow)]
struct Account {
    id: Uuid,
    code: String,
    name: String,
    #[sqlx(json)]
    name_translations: BTreeMap<String, String>,
    kind: String,
    subkind: String,
}

impl Account {
    fn is_result(&self) -> bool {
        self.kind == "income" || self.kind == "expense"
    }
}

#[derive(Debug, Clone, PartialEq, FromRow)]
struct Period {
    fiscal_year_id: Uuid,
    number: i32,
    start_date: NaiveDate,
    end_date: NaiveDate,
    year_start: NaiveDate,
}

/// Debit minus credit per account.
pub(crate) type Sums = HashMap<Uuid, Decimal>;

/// The columns of a comparison, as ranges of periods. `main` are the periods asked, all of
/// one year; `all` are those of the company in order.
fn compared(all: &[Period], main: &[Period], compare: &str) -> AppResult<Vec<Vec<Period>>> {
    let bad = |m: &str| Err(AppError::Validation(m.into()));
    let first = &main[0];
    let start = all.iter().position(|p| p == first).unwrap_or_default();
    Ok(match compare {
        "" => vec![main.to_vec()],
        "periods" => main.iter().map(|p| vec![p.clone()]).collect(),
        "previous_period" => {
            let Some(from) = start.checked_sub(main.len()) else {
                return bad("there are not enough periods before these to compare with");
            };
            vec![main.to_vec(), all[from..start].to_vec()]
        }
        "previous_year" => {
            let year = all
                .iter()
                .rev()
                .find(|p| p.end_date < first.year_start)
                .map(|p| p.fiscal_year_id);
            let before: Vec<Period> = all
                .iter()
                .filter(|p| {
                    Some(p.fiscal_year_id) == year && main.iter().any(|m| m.number == p.number)
                })
                .cloned()
                .collect();
            if before.len() != main.len() {
                return bad("the fiscal year before this one does not have all these periods");
            }
            vec![main.to_vec(), before]
        }
        _ => return bad("compare is previous_year, previous_period or periods"),
    })
}

/// What was booked per account from `from` (or ever) to `to`, both the edges of periods.
/// `without` leaves out the entries of journals of these kinds: those of a closing journal only move
/// the result to equity, those of an opening journal bring in what was there before.
pub(crate) async fn movements(
    conn: &mut PgConnection,
    company_id: Uuid,
    from: Option<NaiveDate>,
    to: NaiveDate,
    analytic: Option<Uuid>,
    without: &[&str],
) -> AppResult<Sums> {
    let rows: Vec<(Uuid, Decimal)> = sqlx::query_as(
        "SELECT s.account_id, sum(s.amount) FROM (
             SELECT b.account_id, b.debit - b.credit AS amount
               FROM accounting.account_balances b
               JOIN accounting.fiscal_periods p ON p.company_id = b.company_id AND p.id = b.period_id
              WHERE b.company_id = $1 AND $4::uuid IS NULL
                AND ($2::date IS NULL OR p.start_date >= $2) AND p.end_date <= $3
             UNION ALL
             SELECT b.account_id, b.debit - b.credit
               FROM accounting.analytic_balances b
               JOIN accounting.fiscal_periods p ON p.company_id = b.company_id AND p.id = b.period_id
              WHERE b.company_id = $1 AND b.analytic_account_id = $4
                AND ($2::date IS NULL OR p.start_date >= $2) AND p.end_date <= $3
             UNION ALL
             SELECT l.account_id, l.credit - l.debit
               FROM accounting.journal_lines l
               JOIN accounting.journal_entries e ON e.company_id = l.company_id AND e.id = l.entry_id
               JOIN accounting.journals j ON j.company_id = e.company_id AND j.id = e.journal_id
              WHERE cardinality($5::text[]) > 0 AND l.company_id = $1 AND j.kind = ANY($5) AND e.status = 'posted'
                AND ($2::date IS NULL OR e.entry_date >= $2) AND e.entry_date <= $3
                AND ($4::uuid IS NULL OR EXISTS (
                     SELECT 1 FROM accounting.journal_line_analytics x
                      WHERE x.company_id = l.company_id AND x.line_id = l.id AND x.analytic_account_id = $4))
         ) s GROUP BY s.account_id",
    )
    .bind(company_id)
    .bind(from)
    .bind(to)
    .bind(analytic)
    .bind(without)
    .fetch_all(conn)
    .await?;
    Ok(rows.into_iter().collect())
}

/// What a column shows on the computed lines of its layout.
#[derive(Debug, Default)]
struct Computed {
    /// The profit of the year (balance sheet) or of the periods (cash flow statement).
    result: Decimal,
    /// The profit of earlier years.
    earlier: Decimal,
    /// The balances at the end of the periods, for the cash accounts.
    closing: Sums,
    /// Sold and disposed assets, for a cash flow statement.
    disposals: disposals::Totals,
}

/// The line of a layout that takes an account: the one with the cash accounts first, then the
/// first that names it, then the first that takes the rest.
fn line_of(layout: &[LayoutLine], a: &Account) -> Option<usize> {
    let takes = |l: &LayoutLine, rest: bool| {
        l.accounts
            .iter()
            .any(|s| s.rest == rest && s.matches(&a.code, &a.kind, &a.subkind))
    };
    let first = |of: &dyn Fn(&LayoutLine) -> bool| layout.iter().position(of);
    first(&|l| l.line_type == "cash_opening" && takes(l, false))
        .or_else(|| first(&|l| takes(l, false)))
        .or_else(|| first(&|l| takes(l, true)))
}

/// Adds the balances up by the layout. `sums` and `computed` have one item per column.
fn build(
    layout: &[LayoutLine],
    accounts: &[Account],
    sums: &[Sums],
    computed: &[Computed],
    language: &str,
) -> (Vec<FinancialStatementLine>, Vec<StatementAccount>) {
    // Per line of the layout, its accounts; each account goes to the first that matches.
    let mut taken: Vec<Vec<StatementAccount>> = vec![vec![]; layout.len()];
    let mut unassigned = Vec::new();
    let without_disposals = layout.iter().any(|l| l.line_type == "disposal_proceeds");
    let cash_closing = layout.iter().position(|l| l.line_type == "cash_closing");
    for a in accounts {
        let of = |s: &Sums| s.get(&a.id).copied().unwrap_or_default();
        let row = |amounts: Vec<Decimal>| {
            (!amounts.iter().all(Decimal::is_zero)).then(|| StatementAccount {
                account_id: a.id,
                code: a.code.clone(),
                name: localized(&a.name, &a.name_translations, language).to_string(),
                amounts,
            })
        };
        let changes: Vec<Decimal> = sums.iter().map(of).collect();
        match line_of(layout, a) {
            Some(i) if layout[i].line_type == "cash_opening" => {
                let closing: Vec<Decimal> = computed.iter().map(|c| of(&c.closing)).collect();
                let opening = closing.iter().zip(&changes).map(|(c, m)| c - m).collect();
                taken[i].extend(row(opening));
                if let Some(i) = cash_closing {
                    taken[i].extend(row(closing));
                }
            }
            line => {
                let mut changes = changes;
                if without_disposals {
                    for (change, c) in changes.iter_mut().zip(computed) {
                        *change -= of(&c.disposals.accounts);
                    }
                }
                match line {
                    Some(i) => taken[i].extend(row(changes)),
                    None => unassigned.extend(row(changes)),
                }
            }
        }
    }
    let mut lines: Vec<FinancialStatementLine> = Vec::new();
    for (l, mut accounts) in layout.iter().zip(taken) {
        let credit = l.sign == "credit";
        if credit {
            for a in &mut accounts {
                for v in &mut a.amounts {
                    *v = -*v;
                }
            }
        }
        // The results are profits: a credit.
        let side = |profit: Decimal| if credit { profit } else { -profit };
        let amounts: Vec<Decimal> = match l.line_type.as_str() {
            "heading" => vec![],
            "result_year" => computed.iter().map(|c| side(c.result)).collect(),
            "result_earlier" => computed.iter().map(|c| side(c.earlier)).collect(),
            "disposal_result" => computed.iter().map(|c| side(-c.disposals.result)).collect(),
            "disposal_proceeds" => computed
                .iter()
                .map(|c| side(c.disposals.proceeds))
                .collect(),
            "total" => {
                let of = |codes: &[String], column: usize| -> Decimal {
                    lines
                        .iter()
                        .filter(|x| codes.contains(&x.code))
                        .map(|x| x.amounts[column])
                        .sum()
                };
                (0..sums.len())
                    .map(|c| of(&l.add, c) - of(&l.subtract, c))
                    .collect()
            }
            _ => (0..sums.len())
                .map(|c| accounts.iter().map(|a| a.amounts[c]).sum())
                .collect(),
        };
        lines.push(FinancialStatementLine {
            code: l.code.clone(),
            label: localized(&l.label, &l.label_translations, language).to_string(),
            line_type: l.line_type.clone(),
            level: l.level,
            amounts,
            accounts,
        });
    }
    (lines, unassigned)
}

/// The profit in the sums of a column.
fn profit(accounts: &[Account], sums: &Sums) -> Decimal {
    -accounts
        .iter()
        .filter(|a| a.is_result())
        .filter_map(|a| sums.get(&a.id))
        .sum::<Decimal>()
}

/// The language asked, or that of the company.
/// The language asked for, or that of the company.
pub async fn report_language(
    conn: &mut PgConnection,
    company_id: Uuid,
    asked: Option<&str>,
) -> AppResult<String> {
    if let Some(l) = asked.filter(|l| tradocraft_core::is_language(l)) {
        return Ok(l.to_string());
    }
    Ok(
        sqlx::query_scalar("SELECT default_language::text FROM core.companies WHERE id = $1")
            .bind(company_id)
            .fetch_one(conn)
            .await?,
    )
}

/// Refuses choices that do not go together.
pub(crate) fn check_choices(p: &StatementParams) -> AppResult<()> {
    let bad = |m: &str| Err(AppError::Validation(m.into()));
    if !LAYOUT_KINDS.contains(&p.kind.as_str()) {
        return bad(KINDS_ERROR);
    }
    let compare = p.compare.as_deref().unwrap_or_default();
    if !["", "previous_year", "previous_period", "periods"].contains(&compare) {
        return bad("compare is previous_year, previous_period or periods");
    }
    if p.kind != "profit_loss" && (p.dimension_id.is_some() || p.analytic_account_id.is_some()) {
        return bad(
            "only a profit and loss account goes by analytic value: the other reports are of the whole \
             company, because analytic values are not on all their accounts",
        );
    }
    if p.dimension_id.is_some() && (p.analytic_account_id.is_some() || !compare.is_empty()) {
        return bad(
            "choose either a column per value of a dimension, or a comparison or one value",
        );
    }
    Ok(())
}

/// Makes the statement, in the caller's transaction (one snapshot).
pub(crate) async fn make(
    conn: &mut PgConnection,
    company_id: Uuid,
    p: &StatementParams,
) -> AppResult<FinancialStatement> {
    let bad = |m: &str| Err(AppError::Validation(m.into()));
    let sheet = p.kind == "balance_sheet";
    let cash_flow = p.kind == "cash_flow";
    let compare = p.compare.as_deref().unwrap_or_default();
    check_choices(p)?;
    let layout: ReportLayout =
        layouts::choose(&mut *conn, company_id, &p.kind, p.layout_id).await?;
    let language = report_language(&mut *conn, company_id, p.language.as_deref()).await?;
    let (year, from, to) = period_range(
        &mut *conn,
        company_id,
        p.fiscal_year_id,
        p.from_period,
        p.to_period,
    )
    .await?;
    let periods: Vec<Period> = sqlx::query_as(
        "SELECT p.fiscal_year_id, p.number, p.start_date, p.end_date, y.start_date AS year_start
           FROM accounting.fiscal_periods p
           JOIN accounting.fiscal_years y ON y.company_id = p.company_id AND y.id = p.fiscal_year_id
          WHERE p.company_id = $1 ORDER BY p.start_date",
    )
    .bind(company_id)
    .fetch_all(&mut *conn)
    .await?;
    let main: Vec<Period> = periods
        .iter()
        .filter(|x| x.fiscal_year_id == year && x.start_date >= from && x.end_date <= to)
        .cloned()
        .collect();
    let accounts: Vec<Account> = sqlx::query_as(
        "SELECT id, code, name, name_translations, kind, subkind FROM accounting.accounts
          WHERE company_id = $1 ORDER BY code",
    )
    .bind(company_id)
    .fetch_all(&mut *conn)
    .await?;
    if let Some(id) = p.analytic_account_id {
        let known: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM accounting.analytic_accounts WHERE company_id = $1 AND id = $2)",
        )
        .bind(company_id)
        .bind(id)
        .fetch_one(&mut *conn)
        .await?;
        if !known {
            return Err(AppError::NotFound("analytic account"));
        }
    }

    let mut columns: Vec<StatementColumn> = Vec::new();
    let mut sums: Vec<Sums> = Vec::new();
    let mut computed: Vec<Computed> = Vec::new();
    let column = |from_date, to_date, column_type: &str| StatementColumn {
        from_date,
        to_date,
        column_type: column_type.into(),
        analytic_account_id: None,
        analytic_name: None,
    };
    if let Some(dimension) = p.dimension_id {
        let values: Vec<(Uuid, String)> = sqlx::query_as(
            "SELECT aa.id, aa.code || ' ' || aa.name FROM accounting.analytic_accounts aa
              WHERE aa.company_id = $1 AND aa.dimension_id = $2
                AND EXISTS (SELECT 1 FROM accounting.analytic_balances b
                             JOIN accounting.fiscal_periods p ON p.company_id = b.company_id AND p.id = b.period_id
                             JOIN accounting.accounts a ON a.company_id = b.company_id AND a.id = b.account_id
                            WHERE b.company_id = aa.company_id AND b.analytic_account_id = aa.id
                              AND a.kind IN ('income', 'expense')
                              AND p.start_date >= $3 AND p.end_date <= $4)
              ORDER BY aa.code",
        )
        .bind(company_id)
        .bind(dimension)
        .bind(from)
        .bind(to)
        .fetch_all(&mut *conn)
        .await?;
        if values.len() + 2 > MAX_COLUMNS {
            return bad("the dimension has too many values for one report: choose one of them");
        }
        let total = movements(&mut *conn, company_id, Some(from), to, None, &["closing"]).await?;
        let mut without = total.clone();
        for (id, name) in values {
            let part = movements(
                &mut *conn,
                company_id,
                Some(from),
                to,
                Some(id),
                &["closing"],
            )
            .await?;
            for (account, amount) in &part {
                *without.entry(*account).or_default() -= *amount;
            }
            columns.push(StatementColumn {
                analytic_account_id: Some(id),
                analytic_name: Some(name),
                ..column(from, to, "analytic")
            });
            sums.push(part);
        }
        columns.push(column(from, to, "without_analytic"));
        sums.push(without);
        columns.push(column(from, to, "total"));
        sums.push(total);
    } else {
        let mut ranges: Vec<(Vec<Period>, &str)> = compared(&periods, &main, compare)?
            .into_iter()
            .map(|r| (r, "period"))
            .collect();
        if compare == "periods" && !sheet && main.len() > 1 {
            ranges.push((main.clone(), "total"));
        }
        if ranges.len() > MAX_COLUMNS {
            return bad("too many periods for one report");
        }
        let without: &[&str] = match p.kind.as_str() {
            "balance_sheet" => &[],
            "cash_flow" => &["closing", "opening"],
            _ => &["closing"],
        };
        for (range, column_type) in ranges {
            let (first, last) = (&range[0], &range[range.len() - 1]);
            let start = (!sheet).then_some(first.start_date);
            let all = movements(
                &mut *conn,
                company_id,
                start,
                last.end_date,
                p.analytic_account_id,
                without,
            )
            .await?;
            if sheet {
                // The accounts of the result as the ledger has them, closing entries included:
                // what those moved to equity is in the equity accounts.
                let this_year = movements(
                    &mut *conn,
                    company_id,
                    Some(last.year_start),
                    last.end_date,
                    None,
                    &[],
                )
                .await?;
                let of_year = profit(&accounts, &this_year);
                computed.push(Computed {
                    result: of_year,
                    earlier: profit(&accounts, &all) - of_year,
                    ..Computed::default()
                });
            }
            if cash_flow {
                computed.push(Computed {
                    result: profit(&accounts, &all),
                    disposals: disposals::totals(
                        &mut *conn,
                        company_id,
                        first.start_date,
                        last.end_date,
                    )
                    .await?,
                    closing: movements(&mut *conn, company_id, None, last.end_date, None, &[])
                        .await?,
                    ..Computed::default()
                });
            }
            columns.push(column(first.start_date, last.end_date, column_type));
            sums.push(all);
        }
    }

    let shown: Vec<Account> = accounts
        .iter()
        .filter(|a| a.is_result() == (p.kind == "profit_loss"))
        .cloned()
        .collect();
    let (lines, unassigned) = build(&layout.lines, &shown, &sums, &computed, &language);
    let result = if sheet {
        computed.iter().map(|c| c.result).collect()
    } else {
        sums.iter().map(|s| profit(&accounts, s)).collect()
    };
    Ok(FinancialStatement {
        kind: p.kind.clone(),
        layout_id: layout.id,
        layout_name: layout.name,
        fiscal_year_id: year,
        currency: exchange_rates::company_currency(&mut *conn, company_id).await?,
        language,
        columns,
        lines,
        unassigned,
        result,
    })
}

/// A read-only transaction with one snapshot, so that all numbers of a report belong together.
pub async fn snapshot(db: &sqlx::PgPool) -> AppResult<sqlx::Transaction<'static, sqlx::Postgres>> {
    let mut tx = db.begin().await?;
    sqlx::query("SET TRANSACTION ISOLATION LEVEL REPEATABLE READ, READ ONLY")
        .execute(&mut *tx)
        .await?;
    Ok(tx)
}

/// The profit and loss account or the cash flow statement over fiscal periods, or the balance
/// sheet at the end of one.
#[utoipa::path(get, path = "/accounting/reports/statement", tag = "accounting", params(StatementParams),
    responses((status = 200, body = FinancialStatement), (status = 403, body = ErrorBody),
              (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub(crate) async fn financial_statement(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(params): Query<StatementParams>,
) -> AppResult<Json<FinancialStatement>> {
    user.require(Permission::AccountingRead)?;
    let mut tx = snapshot(&state.db).await?;
    Ok(Json(make(&mut tx, user.company_id, &params).await?))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    fn period(year: i32, number: i32) -> Period {
        let day = |y, m| NaiveDate::from_ymd_opt(y, m, 1).unwrap();
        let next = if number == 12 {
            day(year + 1, 1)
        } else {
            day(year, number as u32 + 1)
        };
        Period {
            fiscal_year_id: Uuid::from_u128(year as u128),
            number,
            start_date: day(year, number as u32),
            end_date: next.pred_opt().unwrap(),
            year_start: day(year, 1),
        }
    }

    fn two_years() -> Vec<Period> {
        (2026..=2027)
            .flat_map(|y| (1..=12).map(move |n| period(y, n)))
            .collect()
    }

    #[test]
    fn comparisons_take_the_same_or_the_preceding_periods() {
        let all = two_years();
        let main = &all[12..15]; // January to March 2027
        assert_eq!(compared(&all, main, "").unwrap(), [main.to_vec()]);
        assert_eq!(
            compared(&all, main, "previous_year").unwrap()[1],
            all[0..3].to_vec()
        );
        assert_eq!(
            compared(&all, main, "previous_period").unwrap()[1],
            all[9..12].to_vec()
        );
        assert_eq!(compared(&all, main, "periods").unwrap().len(), 3);
        // A shorter year before has no August to compare with.
        let mut short = all.clone();
        short.drain(6..12);
        assert!(compared(&short, &short[10..14], "previous_year").is_err());
        assert!(compared(&short, &short[6..12], "previous_year").is_ok());
        // Nothing is before the first year.
        assert!(compared(&all, &all[0..3], "previous_year").is_err());
        assert!(compared(&all, &all[0..3], "previous_period").is_err());
        assert!(compared(&all, main, "budget").is_err());
    }

    fn account(id: u128, code: &str, kind: &str, subkind: &str) -> Account {
        Account {
            id: Uuid::from_u128(id),
            code: code.into(),
            name: format!("Account {code}"),
            name_translations: BTreeMap::from([("nl".into(), format!("Rekening {code}"))]),
            kind: kind.into(),
            subkind: subkind.into(),
        }
    }

    fn line<'a>(lines: &'a [FinancialStatementLine], code: &str) -> &'a FinancialStatementLine {
        lines.iter().find(|l| l.code == code).unwrap()
    }

    #[test]
    fn an_account_counts_on_the_first_line_that_takes_it() {
        let accounts = [
            account(1, "4000", "income", ""),
            account(2, "4950", "income", ""),
            account(3, "5000", "expense", ""),
            account(4, "6000", "expense", ""),
            account(5, "7000", "income", ""),
        ];
        let sums = [Sums::from([
            (Uuid::from_u128(1), dec!(-1000)),
            (Uuid::from_u128(2), dec!(-10)),
            (Uuid::from_u128(3), dec!(600)),
            (Uuid::from_u128(4), dec!(150)),
            (Uuid::from_u128(5), dec!(-40)),
        ])];
        let layout = layouts::generic("profit_loss").lines;
        let (lines, unassigned) = build(&layout, &accounts, &sums, &[], "nl");
        assert!(unassigned.is_empty());
        assert_eq!(line(&lines, "revenue").amounts, [dec!(1000)]);
        assert_eq!(line(&lines, "revenue").label, "Omzet");
        assert_eq!(line(&lines, "revenue").accounts[0].name, "Rekening 4000");
        assert_eq!(line(&lines, "gross_margin").amounts, [dec!(400)]);
        assert_eq!(line(&lines, "other_income").amounts, [dec!(50)]);
        assert_eq!(line(&lines, "result").amounts, [dec!(300)]);
        assert_eq!(profit(&accounts, &sums[0]), dec!(300));

        // Without the catch-all, what is left out is said.
        let short: Vec<LayoutLine> = layout[..3].to_vec();
        let (_, unassigned) = build(&short, &accounts, &sums, &[], "en");
        let codes: Vec<&str> = unassigned.iter().map(|a| a.code.as_str()).collect();
        assert_eq!(codes, ["4950", "6000", "7000"]);
        assert_eq!(unassigned[0].amounts, [dec!(-10)]);
    }

    #[test]
    fn a_balance_sheet_balances_with_the_results_that_are_not_closed() {
        let accounts = [
            account(1, "1000", "asset", "bank"),
            account(2, "2000", "liability", "payable"),
            account(3, "3000", "equity", ""),
        ];
        let sums = [Sums::from([
            (Uuid::from_u128(1), dec!(900)),
            (Uuid::from_u128(2), dec!(-300)),
            (Uuid::from_u128(3), dec!(-500)),
        ])];
        // 120 of this year, a loss of 20 before.
        let results = [Computed {
            result: dec!(120),
            earlier: dec!(-20),
            ..Computed::default()
        }];
        let layout = layouts::generic("balance_sheet").lines;
        let (lines, _) = build(&layout, &accounts, &sums, &results, "en");
        assert_eq!(line(&lines, "total_assets").amounts, [dec!(900)]);
        assert_eq!(line(&lines, "result_earlier").amounts, [dec!(-20)]);
        assert_eq!(line(&lines, "total_equity").amounts, [dec!(600)]);
        assert_eq!(
            line(&lines, "total_equity_and_liabilities").amounts,
            [dec!(900)]
        );
        assert!(line(&lines, "assets").amounts.is_empty());
    }

    #[test]
    fn a_cash_flow_statement_explains_the_change_in_cash() {
        let accounts = [
            account(1, "1000", "asset", "bank"),
            account(2, "1100", "asset", "receivable"),
            account(3, "1400", "asset", ""),
            account(4, "1500", "asset", "fixed_asset"),
            account(5, "1510", "asset", "fixed_asset"),
            account(6, "2300", "liability", ""),
            account(7, "2200", "liability", ""),
        ];
        let of = |amounts: &[(u128, Decimal)]| -> Sums {
            let rows = amounts.iter();
            rows.map(|(id, d)| (Uuid::from_u128(*id), *d)).collect()
        };
        // A profit of 200 after 50 of depreciation; 120 not paid by customers yet, 30 paid ahead,
        // 10 of costs still to pay, a machine of 400 with a loan of 300.
        let changes = [of(&[
            (1, dec!(10)),
            (2, dec!(120)),
            (3, dec!(30)),
            (4, dec!(400)),
            (5, dec!(-50)),
            (6, dec!(-300)),
            (7, dec!(-10)),
        ])];
        let computed = [Computed {
            result: dec!(200),
            closing: of(&[(1, dec!(75)), (2, dec!(500))]),
            ..Computed::default()
        }];
        let mut layout = layouts::generic("cash_flow").lines;
        let (lines, unassigned) = build(&layout, &accounts, &changes, &computed, "en");
        assert!(unassigned.is_empty());
        for (code, amount) in [
            ("result", dec!(200)),
            ("depreciation", dec!(50)),
            ("change_receivables", dec!(-120)),
            ("change_other", dec!(-20)),
            ("total_operating", dec!(110)),
            ("change_fixed_assets", dec!(-400)),
            ("total_financing", dec!(300)),
            ("cash_change", dec!(10)),
            ("cash_opening", dec!(65)),
            ("cash_closing", dec!(75)),
        ] {
            assert_eq!(line(&lines, code).amounts, [amount], "{code}");
        }
        assert_eq!(line(&lines, "cash_opening").accounts[0].code, "1000");

        // The same with a machine sold for 90 that had cost 200, of which 150 was depreciated: a
        // profit of 40 that is part of the 200.
        let mut sold = computed;
        sold[0].disposals = disposals::Totals {
            proceeds: dec!(90),
            result: dec!(40),
            accounts: of(&[(4, dec!(-200)), (5, dec!(150))]),
        };
        let (lines, _) = build(&layout, &accounts, &changes, &sold, "en");
        for (code, amount) in [
            ("depreciation", dec!(200)),
            ("disposal_result", dec!(-40)),
            ("change_fixed_assets", dec!(-600)),
            ("disposal_proceeds", dec!(90)),
            ("cash_change", dec!(10)),
        ] {
            assert_eq!(line(&lines, code).amounts, [amount], "{code}");
        }
        // A layout without those lines leaves the entries on the accounts.
        for l in &mut layout {
            l.add.retain(|c| !c.starts_with("disposal_"));
        }
        layout.retain(|l| !l.code.starts_with("disposal_"));
        let (lines, _) = build(&layout, &accounts, &changes, &sold, "en");
        assert_eq!(line(&lines, "depreciation").amounts, [dec!(50)]);
        assert_eq!(line(&lines, "cash_change").amounts, [dec!(10)]);
    }
}
