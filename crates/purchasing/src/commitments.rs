//! Purchase orders against the budgets of cost centres and projects (ADR 0147, phase L5).
//!
//! An order line is always goods for stock, and stock is no expense: what is received of an order
//! does not reach the expense accounts of the budget. So an order that is not cancelled counts with
//! its whole net amount, in the fiscal year of its order date, as goods still to come and goods
//! received.

use std::collections::HashMap;

use axum::extract::{Path, Query, State};
use axum::Json;
use chrono::NaiveDate;
use rust_decimal::{Decimal, RoundingStrategy};
use serde::{Deserialize, Serialize};
use sqlx::PgConnection;
use tradocraft_accounting::budget_report::{self, BudgetReport, BudgetReportParams};
use tradocraft_core::{exchange_rates, AppResult, AppState, CurrentUser, Permission};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::orders;

type ErrorBody = tradocraft_core::error::ErrorBody;

#[derive(Debug, Clone, Deserialize, IntoParams)]
pub struct OrderBudgetParams {
    /// A row per value of this dimension.
    pub dimension_id: Uuid,
    /// Default: that of the budget, else the fiscal year that holds today.
    pub fiscal_year_id: Option<Uuid>,
    /// Default: the budget of the fiscal year that was approved last.
    pub budget_id: Option<Uuid>,
}

/// A cost centre, project or other analytic account. Amounts are in the company currency.
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct OrderBudgetRow {
    pub analytic_account_id: Uuid,
    pub name: String,
    /// The expenses planned for the year.
    #[schema(value_type = String)]
    pub budget: Decimal,
    /// The expenses booked in the year.
    #[schema(value_type = String)]
    pub actual: Decimal,
    /// Goods received of the purchase orders of the year, at the prices of the order without VAT.
    #[schema(value_type = String)]
    pub received: Decimal,
    /// What is still to be received of those orders.
    #[schema(value_type = String)]
    pub open: Decimal,
    /// budget - actual - received - open
    #[schema(value_type = String)]
    pub available: Decimal,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct OrderBudgetReport {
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
    pub dimension_id: Uuid,
    pub dimension_name: String,
    /// The values with a budget, an expense or an order, by code.
    pub rows: Vec<OrderBudgetRow>,
}

/// What a purchase order does to the budget of one of its analytic accounts.
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct OrderBudgetValue {
    pub analytic_account_id: Uuid,
    pub dimension_name: String,
    pub name: String,
    /// By how much the order goes over what is left of the budget; zero when it does not.
    #[schema(value_type = String)]
    pub exceeded_by: Decimal,
    /// The expenses planned for the year; only with `accounting.read`.
    #[schema(value_type = Option<String>)]
    pub budget: Option<Decimal>,
    /// What was booked and ordered of it without this order; only with `accounting.read`.
    #[schema(value_type = Option<String>)]
    pub used: Option<Decimal>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct OrderBudgetCheck {
    pub currency: String,
    /// The net amount of the order in the company currency; zero when it has no analytic accounts,
    /// as nothing is checked then.
    #[schema(value_type = String)]
    pub amount: Decimal,
    /// The analytic accounts of the order with a budget in the approved budget of its year;
    /// without `accounting.read` only those that the order goes over.
    pub values: Vec<OrderBudgetValue>,
}

fn money(v: Decimal) -> Decimal {
    v.round_dp_with_strategy(2, RoundingStrategy::MidpointAwayFromZero)
}

#[derive(Debug, Clone, Copy, Default)]
struct Ordered {
    received: Decimal,
    open: Decimal,
}

/// What the orders of the days come to per value of the dimension, in the company currency at the
/// rate of the order date.
async fn ordered(
    conn: &mut PgConnection,
    company_id: Uuid,
    (from, to): (NaiveDate, NaiveDate),
    dimension: Uuid,
    without_order: Option<Uuid>,
) -> AppResult<HashMap<Uuid, Ordered>> {
    let rows: Vec<(Uuid, String, NaiveDate, Decimal, Decimal)> = sqlx::query_as(
        "SELECT a.analytic_account_id, po.currency, po.order_date, sum(l.line_total),
                sum(round(l.line_total * LEAST(l.quantity_received, l.quantity) / l.quantity, 2))
           FROM purchasing.purchase_orders po
           JOIN purchasing.purchase_order_analytics a ON a.company_id = po.company_id AND a.order_id = po.id
           JOIN purchasing.purchase_order_lines l ON l.purchase_order_id = po.id
          WHERE po.company_id = $1 AND po.order_date BETWEEN $2 AND $3 AND a.dimension_id = $4
            AND po.status NOT IN ('draft', 'cancelled')
            AND ($5::uuid IS NULL OR po.id <> $5)
          GROUP BY po.id, 1, 2, 3",
    )
    .bind(company_id)
    .bind(from)
    .bind(to)
    .bind(dimension)
    .bind(without_order)
    .fetch_all(&mut *conn)
    .await?;
    let mut rates: HashMap<(String, NaiveDate), Decimal> = HashMap::new();
    let mut sums: HashMap<Uuid, Ordered> = HashMap::new();
    for (value, currency, date, total, received) in rows {
        let key = (currency, date);
        let rate = match rates.get(&key) {
            Some(rate) => *rate,
            None => {
                let rate = exchange_rates::rate_on(&mut *conn, company_id, &key.0, date).await?;
                rates.insert(key, rate);
                rate
            }
        };
        let (total, received) = (money(total * rate), money(received * rate));
        let sum = sums.entry(value).or_default();
        sum.received += received;
        sum.open += total - received;
    }
    Ok(sums)
}

/// The expenses planned and booked per value of the dimension of the report.
fn expenses(report: &BudgetReport) -> HashMap<Uuid, (Decimal, Decimal)> {
    report
        .groups
        .iter()
        .filter_map(|g| {
            let e = &g.totals.expense;
            g.analytic_account_id.map(|id| (id, (e.budget, e.actual)))
        })
        .collect()
}

/// Expense budget, expenses and purchase orders of a fiscal year per value of a dimension.
#[utoipa::path(get, path = "/purchase-orders/budget-report", tag = "purchasing", params(OrderBudgetParams),
    responses((status = 200, body = OrderBudgetReport), (status = 403, body = ErrorBody),
              (status = 404, body = ErrorBody),
              (status = 422, body = ErrorBody, description = "No approved budget, or no exchange rate for an order")))]
pub(crate) async fn order_budget_report(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(p): Query<OrderBudgetParams>,
) -> AppResult<Json<OrderBudgetReport>> {
    user.require(Permission::AccountingRead)?;
    user.require(Permission::PurchasingRead)?;
    let mut tx = budget_report::snapshot(&state.db).await?;
    let report = budget_report::make(
        &mut tx,
        user.company_id,
        &BudgetReportParams {
            budget_id: p.budget_id,
            fiscal_year_id: p.fiscal_year_id,
            dimension_id: Some(p.dimension_id),
            ..Default::default()
        },
    )
    .await?;
    let expenses = expenses(&report);
    let ordered = ordered(
        &mut tx,
        user.company_id,
        (report.from_date, report.to_date),
        p.dimension_id,
        None,
    )
    .await?;
    let values: Vec<(Uuid, String)> =
        budget_report::values_of(&mut tx, user.company_id, p.dimension_id).await?;
    let rows = values
        .into_iter()
        .filter_map(|(id, name)| {
            let (budget, actual) = expenses.get(&id).copied().unwrap_or_default();
            let o = ordered.get(&id).copied().unwrap_or_default();
            let used = [budget, actual, o.received, o.open];
            used.iter().any(|v| !v.is_zero()).then(|| OrderBudgetRow {
                analytic_account_id: id,
                name,
                budget,
                actual,
                received: o.received,
                open: o.open,
                available: budget - actual - o.received - o.open,
            })
        })
        .collect();
    Ok(Json(OrderBudgetReport {
        budget_id: report.budget_id,
        budget_name: report.budget_name,
        budget_status: report.budget_status,
        fiscal_year_id: report.fiscal_year_id,
        from_date: report.from_date,
        to_date: report.to_date,
        currency: report.currency,
        dimension_id: p.dimension_id,
        dimension_name: report.dimension_name.unwrap_or_default(),
        rows,
    }))
}

/// Whether a purchase order goes over what is left of the budgets of its cost centre, project or
/// other analytic accounts. It is advice: an order over budget can be approved.
#[utoipa::path(get, path = "/purchase-orders/{id}/budget-check", tag = "purchasing", params(("id" = Uuid, Path)),
    responses((status = 200, body = OrderBudgetCheck), (status = 403, body = ErrorBody),
              (status = 404, body = ErrorBody),
              (status = 422, body = ErrorBody, description = "No exchange rate for an order")))]
pub(crate) async fn order_budget_check(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<OrderBudgetCheck>> {
    user.require(Permission::PurchasingRead)?;
    let company = user.company_id;
    let mut tx = budget_report::snapshot(&state.db).await?;
    let po = orders::load(&mut tx, company, id).await?;
    let mut check = OrderBudgetCheck {
        currency: exchange_rates::company_currency(&mut tx, company).await?,
        amount: Decimal::ZERO,
        values: Vec::new(),
    };
    if po.analytics.is_empty() {
        return Ok(Json(check));
    }
    let date = po.summary.order_date;
    let rate = exchange_rates::rate_on(&mut tx, company, &po.summary.currency, date).await?;
    check.amount = money(po.summary.subtotal * rate);
    let Some(budget) = budget_report::approved_on(&mut tx, company, date).await? else {
        return Ok(Json(check));
    };
    let amounts = user.can(Permission::AccountingRead);
    for tag in po.analytics {
        let report = budget_report::make(
            &mut tx,
            company,
            &BudgetReportParams {
                budget_id: Some(budget),
                dimension_id: Some(tag.dimension_id),
                ..Default::default()
            },
        )
        .await?;
        let (planned, actual) = expenses(&report)
            .get(&tag.analytic_account_id)
            .copied()
            .unwrap_or_default();
        // Nothing planned for it: there is no budget to go over.
        if planned.is_zero() {
            continue;
        }
        let others = ordered(
            &mut tx,
            company,
            (report.from_date, report.to_date),
            tag.dimension_id,
            Some(id),
        )
        .await?;
        let o = others
            .get(&tag.analytic_account_id)
            .copied()
            .unwrap_or_default();
        let used = actual + o.received + o.open;
        // Not more than the order itself, when the budget was gone before it.
        let over = (used + check.amount - planned)
            .min(check.amount)
            .max(Decimal::ZERO);
        // Without the books only an excess is told, not that there is a budget.
        if !amounts && over.is_zero() {
            continue;
        }
        check.values.push(OrderBudgetValue {
            analytic_account_id: tag.analytic_account_id,
            dimension_name: tag.dimension_name,
            name: format!("{} {}", tag.code, tag.name),
            exceeded_by: over,
            budget: amounts.then_some(planned),
            used: amounts.then_some(used),
        });
    }
    Ok(Json(check))
}
