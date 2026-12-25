//! Budget against actual (ADR 0146): what was planned and what was booked on the income and expense
//! accounts over whole fiscal periods, for the company, for one analytic account, or per value of
//! a dimension.

use std::collections::{BTreeMap, BTreeSet, HashMap};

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
use crate::layouts::localized;
pub use crate::statements::snapshot;
use crate::statements::{movements, report_language};

type ErrorBody = tradocraft_core::error::ErrorBody;

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
pub struct BudgetReportParams {
    /// Default: the budget of the fiscal year that was approved last.
    pub budget_id: Option<Uuid>,
    /// Default: that of the budget, else the fiscal year that holds today.
    pub fiscal_year_id: Option<Uuid>,
    /// First period number (default 1).
    pub from_period: Option<i32>,
    /// Last period number (default: the last of the year).
    pub to_period: Option<i32>,
    /// A group per value of this dimension, and one for what has no value.
    pub dimension_id: Option<Uuid>,
    /// Only what is planned and booked on this analytic account.
    pub analytic_account_id: Option<Uuid>,
    /// The language of the account names; default: that of the company.
    pub language: Option<String>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, ToSchema)]
pub struct BudgetAmounts {
    #[schema(value_type = String)]
    pub budget: Decimal,
    #[schema(value_type = String)]
    pub actual: Decimal,
    /// actual - budget
    #[schema(value_type = String)]
    pub difference: Decimal,
    /// The actual amount in percent of the budget; none without a budget above zero.
    #[schema(value_type = Option<String>)]
    pub percentage: Option<Decimal>,
}

impl BudgetAmounts {
    fn new(budget: Decimal, actual: Decimal) -> Self {
        BudgetAmounts {
            budget,
            actual,
            difference: actual - budget,
            percentage: (budget > Decimal::ZERO)
                .then(|| (actual / budget * Decimal::ONE_HUNDRED).round_dp(1)),
        }
    }

    fn sum<'a>(of: impl Iterator<Item = &'a BudgetAmounts>) -> Self {
        let (budget, actual) = of.fold((Decimal::ZERO, Decimal::ZERO), |(b, a), x| {
            (b + x.budget, a + x.actual)
        });
        Self::new(budget, actual)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct BudgetReportLine {
    pub account_id: Uuid,
    pub code: String,
    pub name: String,
    /// income | expense
    pub kind: String,
    /// Positive for a revenue on an income account and for a cost on an expense account.
    pub amounts: BudgetAmounts,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, ToSchema)]
pub struct BudgetReportTotals {
    pub income: BudgetAmounts,
    pub expense: BudgetAmounts,
    /// Income less expenses.
    pub result: BudgetAmounts,
}

impl BudgetReportTotals {
    fn of<'a>(lines: impl Iterator<Item = &'a BudgetReportLine> + Clone) -> Self {
        let kind = |k: &'static str| {
            BudgetAmounts::sum(
                lines
                    .clone()
                    .filter(move |l| l.kind == k)
                    .map(|l| &l.amounts),
            )
        };
        let (income, expense) = (kind("income"), kind("expense"));
        BudgetReportTotals {
            income,
            expense,
            result: BudgetAmounts::new(
                income.budget - expense.budget,
                income.actual - expense.actual,
            ),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct BudgetReportGroup {
    /// The value of the dimension, or the analytic account asked; none for the whole company and
    /// for what has no value.
    pub analytic_account_id: Option<Uuid>,
    pub analytic_name: Option<String>,
    /// Income before expenses, by account code.
    pub lines: Vec<BudgetReportLine>,
    pub totals: BudgetReportTotals,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct BudgetReport {
    pub budget_id: Uuid,
    pub budget_name: String,
    /// draft | approved
    pub budget_status: String,
    pub fiscal_year_id: Uuid,
    #[schema(value_type = String, format = Date)]
    pub from_date: NaiveDate,
    #[schema(value_type = String, format = Date)]
    pub to_date: NaiveDate,
    pub currency: String,
    pub dimension_id: Option<Uuid>,
    pub dimension_name: Option<String>,
    /// One, or one per value of the dimension with an amount.
    pub groups: Vec<BudgetReportGroup>,
    pub totals: BudgetReportTotals,
}

#[derive(Debug, Clone, FromRow)]
struct Account {
    id: Uuid,
    code: String,
    name: String,
    #[sqlx(json)]
    name_translations: BTreeMap<String, String>,
    kind: String,
}

/// Amounts per analytic account (none: without one) and account.
type Sums = HashMap<(Option<Uuid>, Uuid), Decimal>;

pub(crate) fn check_choices(dimension: Option<Uuid>, analytic: Option<Uuid>) -> AppResult<()> {
    if dimension.is_some() && analytic.is_some() {
        return Err(AppError::Validation(
            "choose either a group per value of a dimension, or one analytic account".into(),
        ));
    }
    Ok(())
}

/// The budget of the periods, positive on the side of the account. With an analytic account only
/// the lines that have it, with a dimension each line under its value.
async fn planned(
    conn: &mut PgConnection,
    company_id: Uuid,
    budget_id: Uuid,
    (from, to): (NaiveDate, NaiveDate),
    dimension: Option<Uuid>,
    analytic: Option<Uuid>,
) -> AppResult<Sums> {
    let rows: Vec<(Option<Uuid>, Uuid, Decimal)> = sqlx::query_as(
        "SELECT v.analytic_account_id, l.account_id, sum(m.amount)
           FROM accounting.budget_lines l
           JOIN accounting.budget_amounts m ON m.company_id = l.company_id AND m.line_id = l.id
           JOIN accounting.fiscal_periods p ON p.company_id = m.company_id AND p.id = m.period_id
           LEFT JOIN accounting.budget_line_analytics v
             ON v.company_id = l.company_id AND v.line_id = l.id
            AND (v.dimension_id = $5 OR v.analytic_account_id = $6)
          WHERE l.company_id = $1 AND l.budget_id = $2 AND p.start_date >= $3 AND p.end_date <= $4
            AND ($6::uuid IS NULL OR v.analytic_account_id IS NOT NULL)
          GROUP BY 1, 2",
    )
    .bind(company_id)
    .bind(budget_id)
    .bind(from)
    .bind(to)
    .bind(dimension)
    .bind(analytic)
    .fetch_all(conn)
    .await?;
    Ok(rows.into_iter().map(|(v, a, m)| ((v, a), m)).collect())
}

/// What was booked in the periods as debit minus credit, under the same keys. The entries of a
/// closing journal only move the result to equity, so they do not count.
async fn booked(
    conn: &mut PgConnection,
    company_id: Uuid,
    (from, to): (NaiveDate, NaiveDate),
    dimension: Option<Uuid>,
    analytic: Option<Uuid>,
) -> AppResult<Sums> {
    let total = movements(
        &mut *conn,
        company_id,
        Some(from),
        to,
        analytic,
        &["closing"],
    )
    .await?;
    let mut sums: Sums = total
        .into_iter()
        .map(|(account, amount)| ((analytic, account), amount))
        .collect();
    let Some(dimension) = dimension else {
        return Ok(sums);
    };
    let rows: Vec<(Uuid, Uuid, Decimal)> = sqlx::query_as(
        "SELECT s.analytic_account_id, s.account_id, sum(s.amount) FROM (
             SELECT b.analytic_account_id, b.account_id, b.debit - b.credit AS amount
               FROM accounting.analytic_balances b
               JOIN accounting.analytic_accounts v ON v.company_id = b.company_id AND v.id = b.analytic_account_id
               JOIN accounting.fiscal_periods p ON p.company_id = b.company_id AND p.id = b.period_id
              WHERE b.company_id = $1 AND v.dimension_id = $4 AND p.start_date >= $2 AND p.end_date <= $3
             UNION ALL
             SELECT x.analytic_account_id, l.account_id, l.credit - l.debit
               FROM accounting.journal_lines l
               JOIN accounting.journal_entries e ON e.company_id = l.company_id AND e.id = l.entry_id
               JOIN accounting.journals j ON j.company_id = e.company_id AND j.id = e.journal_id
               JOIN accounting.journal_line_analytics x ON x.company_id = l.company_id AND x.line_id = l.id
              WHERE l.company_id = $1 AND x.dimension_id = $4 AND j.kind = 'closing'
                AND e.status = 'posted' AND e.entry_date BETWEEN $2 AND $3
         ) s GROUP BY 1, 2",
    )
    .bind(company_id)
    .bind(from)
    .bind(to)
    .bind(dimension)
    .fetch_all(conn)
    .await?;
    for (value, account, amount) in rows {
        // A line has at most one value per dimension, so the rest has none.
        *sums.entry((None, account)).or_default() -= amount;
        sums.insert((Some(value), account), amount);
    }
    Ok(sums)
}

/// The lines of one group: every account with a budget or an actual amount.
fn group(
    accounts: &[Account],
    planned: &Sums,
    booked: &Sums,
    value: Option<Uuid>,
    name: Option<String>,
    language: &str,
) -> BudgetReportGroup {
    let of = |sums: &Sums, a: &Account| sums.get(&(value, a.id)).copied().unwrap_or_default();
    let lines: Vec<BudgetReportLine> = accounts
        .iter()
        .filter_map(|a| {
            let actual = match a.kind.as_str() {
                "income" => -of(booked, a),
                _ => of(booked, a),
            };
            let budget = of(planned, a);
            (!budget.is_zero() || !actual.is_zero()).then(|| BudgetReportLine {
                account_id: a.id,
                code: a.code.clone(),
                name: localized(&a.name, &a.name_translations, language).to_string(),
                kind: a.kind.clone(),
                amounts: BudgetAmounts::new(budget, actual),
            })
        })
        .collect();
    BudgetReportGroup {
        analytic_account_id: value,
        analytic_name: name,
        totals: BudgetReportTotals::of(lines.iter()),
        lines,
    }
}

/// The budget asked, or the one of the year that was approved last: id, name, status, year.
async fn choose(
    conn: &mut PgConnection,
    company_id: Uuid,
    p: &BudgetReportParams,
) -> AppResult<(Uuid, String, String, Uuid)> {
    if let Some(id) = p.budget_id {
        let budget: (Uuid, String, String, Uuid) = sqlx::query_as(
            "SELECT id, name, status, fiscal_year_id FROM accounting.budgets
              WHERE company_id = $1 AND id = $2",
        )
        .bind(company_id)
        .bind(id)
        .fetch_optional(conn)
        .await?
        .ok_or(AppError::NotFound("budget"))?;
        if p.fiscal_year_id.is_some_and(|y| y != budget.3) {
            return Err(AppError::Validation(
                "the budget is of another fiscal year".into(),
            ));
        }
        return Ok(budget);
    }
    let (year, _, _) = period_range(&mut *conn, company_id, p.fiscal_year_id, None, None).await?;
    sqlx::query_as(
        "SELECT id, name, status, fiscal_year_id FROM accounting.budgets
          WHERE company_id = $1 AND fiscal_year_id = $2 AND status = 'approved'
          ORDER BY approved_at DESC, id DESC LIMIT 1",
    )
    .bind(company_id)
    .bind(year)
    .fetch_optional(conn)
    .await?
    .ok_or_else(|| {
        AppError::Validation(
            "the fiscal year has no approved budget: approve one, or choose a draft".into(),
        )
    })
}

/// The budget of the fiscal year holding the day that was approved last, if there is one.
pub async fn approved_on(
    conn: &mut PgConnection,
    company_id: Uuid,
    day: NaiveDate,
) -> AppResult<Option<Uuid>> {
    Ok(sqlx::query_scalar(
        "SELECT b.id FROM accounting.budgets b
           JOIN accounting.fiscal_years y ON y.company_id = b.company_id AND y.id = b.fiscal_year_id
          WHERE b.company_id = $1 AND $2 BETWEEN y.start_date AND y.end_date AND b.status = 'approved'
          ORDER BY b.approved_at DESC, b.id DESC LIMIT 1",
    )
    .bind(company_id)
    .bind(day)
    .fetch_optional(conn)
    .await?)
}

/// The analytic accounts of a dimension with their code and name, by code.
pub async fn values_of(
    conn: &mut PgConnection,
    company_id: Uuid,
    dimension: Uuid,
) -> AppResult<Vec<(Uuid, String)>> {
    Ok(sqlx::query_as(
        "SELECT id, code || ' ' || name FROM accounting.analytic_accounts
          WHERE company_id = $1 AND dimension_id = $2 ORDER BY code",
    )
    .bind(company_id)
    .bind(dimension)
    .fetch_all(conn)
    .await?)
}

/// Makes the report, in the caller's transaction (one snapshot).
pub async fn make(
    conn: &mut PgConnection,
    company_id: Uuid,
    p: &BudgetReportParams,
) -> AppResult<BudgetReport> {
    check_choices(p.dimension_id, p.analytic_account_id)?;
    let language = report_language(&mut *conn, company_id, p.language.as_deref()).await?;
    let (budget_id, budget_name, budget_status, year) = choose(&mut *conn, company_id, p).await?;
    let (_, from, to) = period_range(
        &mut *conn,
        company_id,
        Some(year),
        p.from_period,
        p.to_period,
    )
    .await?;
    let mut dimension_name = None;
    if let Some(id) = p.dimension_id {
        dimension_name = sqlx::query_scalar::<_, String>(
            "SELECT name FROM accounting.analytic_dimensions WHERE company_id = $1 AND id = $2",
        )
        .bind(company_id)
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
        if dimension_name.is_none() {
            return Err(AppError::NotFound("analytic dimension"));
        }
    }
    // Those of the dimension, or the one asked.
    let values: Vec<(Uuid, String)> = sqlx::query_as(
        "SELECT id, code || ' ' || name FROM accounting.analytic_accounts
          WHERE company_id = $1 AND (dimension_id = $2 OR id = $3) ORDER BY code",
    )
    .bind(company_id)
    .bind(p.dimension_id)
    .bind(p.analytic_account_id)
    .fetch_all(&mut *conn)
    .await?;
    if p.analytic_account_id.is_some() && values.is_empty() {
        return Err(AppError::NotFound("analytic account"));
    }
    let accounts: Vec<Account> = sqlx::query_as(
        "SELECT id, code, name, name_translations, kind FROM accounting.accounts
          WHERE company_id = $1 AND kind IN ('income', 'expense') ORDER BY kind DESC, code",
    )
    .bind(company_id)
    .fetch_all(&mut *conn)
    .await?;
    let days = (from, to);
    let planned = planned(
        &mut *conn,
        company_id,
        budget_id,
        days,
        p.dimension_id,
        p.analytic_account_id,
    )
    .await?;
    let booked = booked(
        &mut *conn,
        company_id,
        days,
        p.dimension_id,
        p.analytic_account_id,
    )
    .await?;
    let used: BTreeSet<Option<Uuid>> = planned.keys().chain(booked.keys()).map(|k| k.0).collect();
    let mut groups = Vec::new();
    for (id, name) in values {
        if used.contains(&Some(id)) || p.analytic_account_id.is_some() {
            groups.push(group(
                &accounts,
                &planned,
                &booked,
                Some(id),
                Some(name),
                &language,
            ));
        }
    }
    if p.analytic_account_id.is_none() {
        groups.push(group(&accounts, &planned, &booked, None, None, &language));
    }
    if p.dimension_id.is_some() {
        groups.retain(|g| !g.lines.is_empty());
    }
    Ok(BudgetReport {
        budget_id,
        budget_name,
        budget_status,
        fiscal_year_id: year,
        from_date: from,
        to_date: to,
        currency: exchange_rates::company_currency(&mut *conn, company_id).await?,
        dimension_id: p.dimension_id,
        dimension_name,
        totals: BudgetReportTotals::of(groups.iter().flat_map(|g| g.lines.iter())),
        groups,
    })
}

/// Budget against actual per account over whole fiscal periods.
#[utoipa::path(get, path = "/accounting/budget-report", tag = "accounting", params(BudgetReportParams),
    responses((status = 200, body = BudgetReport), (status = 403, body = ErrorBody),
              (status = 404, body = ErrorBody),
              (status = 422, body = ErrorBody, description = "A wrong choice, or no approved budget")))]
pub(crate) async fn budget_report(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(p): Query<BudgetReportParams>,
) -> AppResult<Json<BudgetReport>> {
    user.require(Permission::AccountingRead)?;
    let mut tx = snapshot(&state.db).await?;
    Ok(Json(make(&mut tx, user.company_id, &p).await?))
}

#[cfg(test)]
mod tests {
    use rust_decimal_macros::dec;

    use super::*;

    #[test]
    fn a_percentage_needs_a_budget() {
        let a = BudgetAmounts::new(dec!(300), dec!(100));
        assert_eq!((a.difference, a.percentage), (dec!(-200), Some(dec!(33.3))));
        assert_eq!(BudgetAmounts::new(dec!(0), dec!(5)).percentage, None);
        assert_eq!(BudgetAmounts::new(dec!(-10), dec!(5)).percentage, None);
    }
}
