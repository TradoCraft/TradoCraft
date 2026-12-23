//! Aged receivables and payables (ADR 0140): what customers owe, or what is owed to suppliers,
//! at the end of a day, by how long it is overdue. What an item left open on that day comes from
//! `accounting.open_on`, whose amounts add up to the balance of each account on that day.

use std::collections::HashMap;

use axum::extract::{Query, State};
use axum::Json;
use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgConnection};
use tradocraft_accounting::revaluation::REVALUATION_SOURCE;
use tradocraft_core::{
    exchange_rates, today, AppError, AppResult, AppState, CurrentUser, Permission,
};
use utoipa::{IntoParams, ToSchema};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use uuid::Uuid;

use crate::payments::check_partner_type;

type ErrorBody = tradocraft_core::error::ErrorBody;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(aged_balances))
        .routes(routes!(aged_items))
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct AgedParams {
    /// customer (what customers owe) | supplier (what is owed to suppliers)
    pub partner_type: String,
    /// The day at whose end is counted; today when left out.
    #[serde(default, deserialize_with = "tradocraft_core::serde_util::opt_date")]
    pub day: Option<NaiveDate>,
    /// Where the columns end, in days overdue: 1 to 6 rising numbers (default `30,60,90`). The
    /// last column holds what is overdue for longer.
    pub days: Option<String>,
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct AgedItemParams {
    /// customer | supplier
    pub partner_type: String,
    /// The day at whose end is counted; today when left out.
    #[serde(default, deserialize_with = "tradocraft_core::serde_util::opt_date")]
    pub day: Option<NaiveDate>,
    /// The items of this partner; those without a partner when left out.
    pub partner_id: Option<Uuid>,
}

/// What an item left open on a day.
#[derive(Debug, Clone, Serialize, FromRow, ToSchema)]
pub struct AgedItem {
    pub line_id: Uuid,
    pub entry_id: Uuid,
    pub entry_number: Option<String>,
    #[schema(value_type = String, format = Date)]
    pub entry_date: NaiveDate,
    /// The number of the document, or what was written with a payment.
    pub reference: String,
    pub label: String,
    /// The kind of document, such as `customer_invoice` or `payment`.
    pub source_type: Option<String>,
    pub source_id: Option<Uuid>,
    /// A revaluation, its undo, or the reversal of one: not something the partner owes.
    pub revaluation: bool,
    pub account_id: Uuid,
    pub partner_type: Option<String>,
    pub partner_id: Option<Uuid>,
    /// The due date, or the date of the entry when it has none.
    #[schema(value_type = String, format = Date)]
    pub due_date: NaiveDate,
    /// The whole line in the company currency: positive for what is owed (by the customer, or to
    /// the supplier), negative for a payment or credit.
    #[schema(value_type = String)]
    pub amount: Decimal,
    #[schema(value_type = String)]
    pub open: Decimal,
    pub currency: Option<String>,
    /// The same in `currency`.
    #[schema(value_type = Option<String>)]
    pub amount_currency: Option<Decimal>,
    #[schema(value_type = Option<String>)]
    pub open_currency: Option<Decimal>,
}

/// One row of the report: a partner, or what has none.
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct AgedPartner {
    pub partner_type: Option<String>,
    pub partner_id: Option<Uuid>,
    pub partner_name: Option<String>,
    #[schema(value_type = String)]
    pub not_due: Decimal,
    /// Overdue, one amount per column.
    #[schema(value_type = Vec<String>)]
    pub overdue: Vec<Decimal>,
    #[schema(value_type = String)]
    pub total: Decimal,
}

/// An account of the report with its balance in the trial balance.
#[derive(Debug, Clone, Serialize, FromRow, ToSchema)]
pub struct AgedAccount {
    pub account_id: Uuid,
    pub code: String,
    pub name: String,
    /// What its items leave open.
    #[schema(value_type = String)]
    pub open: Decimal,
    /// Its balance on that day, from every posted line. The same as `open`, unless something is
    /// wrong in the ledger.
    #[schema(value_type = String)]
    pub balance: Decimal,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct AgedBalances {
    #[schema(value_type = String, format = Date)]
    pub day: NaiveDate,
    /// The company currency, of every amount.
    pub currency: String,
    /// Where the overdue columns end, in days. There is one column more, for what is older.
    pub days: Vec<i64>,
    /// By name; what has no partner comes last.
    pub partners: Vec<AgedPartner>,
    #[schema(value_type = String)]
    pub not_due: Decimal,
    #[schema(value_type = Vec<String>)]
    pub overdue: Vec<Decimal>,
    #[schema(value_type = String)]
    pub total: Decimal,
    pub accounts: Vec<AgedAccount>,
}

/// The posting role of the accounts of a partner type, and the sign that makes what is owed
/// positive.
fn side(partner_type: &str) -> AppResult<(&'static str, Decimal)> {
    check_partner_type(partner_type)?;
    Ok(if partner_type == "customer" {
        ("receivable", Decimal::ONE)
    } else {
        ("payable", -Decimal::ONE)
    })
}

fn parse_days(text: Option<&str>) -> AppResult<Vec<i64>> {
    let Some(text) = text.filter(|t| !t.trim().is_empty()) else {
        return Ok(vec![30, 60, 90]);
    };
    let days: Option<Vec<i64>> = text
        .split(',')
        .map(|d| d.trim().parse().ok().filter(|d| (1..=3650).contains(d)))
        .collect();
    days.filter(|d| d.len() <= 6 && d.is_sorted_by(|a, b| a < b))
        .ok_or_else(|| {
            AppError::Validation(
                "the days are 1 to 6 rising numbers between 1 and 3650, such as 30,60,90".into(),
            )
        })
}

/// The column of an item that is `late` days overdue: `None` when it is not due yet, else the
/// first column that ends at or after it.
fn column(late: i64, days: &[i64]) -> Option<usize> {
    (late > 0).then(|| {
        days.iter()
            .position(|end| late <= *end)
            .unwrap_or(days.len())
    })
}

/// Which items to read.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Of {
    Everybody,
    Partner(Option<Uuid>),
}

/// The items that were open at the end of a day, the oldest due first.
pub(crate) async fn open_items_on(
    conn: &mut PgConnection,
    company_id: Uuid,
    partner_type: &str,
    of: Of,
    day: NaiveDate,
) -> AppResult<Vec<AgedItem>> {
    let (role, sign) = side(partner_type)?;
    let (all, partner) = match of {
        Of::Everybody => (true, None),
        Of::Partner(id) => (false, id),
    };
    Ok(sqlx::query_as(
        "SELECT l.id AS line_id, e.id AS entry_id, e.number AS entry_number, e.entry_date,
                e.reference, l.label, e.source_type, e.source_id,
                COALESCE($7 IN (e.source_type, r.source_type), false) AS revaluation,
                l.account_id,
                l.partner_type, l.partner_id, COALESCE(l.due_date, e.entry_date) AS due_date,
                $4 * (l.debit - l.credit) AS amount, $4 * o.residual AS open,
                l.currency::text AS currency, $4 * l.amount_currency AS amount_currency,
                $4 * o.residual_currency AS open_currency
           FROM accounting.open_on($1, $2, $3) o
           JOIN accounting.journal_lines l ON l.company_id = $1 AND l.id = o.line_id
           JOIN accounting.journal_entries e ON e.company_id = l.company_id AND e.id = l.entry_id
           LEFT JOIN accounting.journal_entries r
             ON r.company_id = e.company_id AND r.id = e.reversed_of
          WHERE $5 OR l.partner_id IS NOT DISTINCT FROM $6
          ORDER BY COALESCE(l.due_date, e.entry_date), e.entry_date, e.number, l.line_no",
    )
    .bind(company_id)
    .bind(role)
    .bind(day)
    .bind(sign)
    .bind(all)
    .bind(partner)
    .bind(REVALUATION_SOURCE)
    .fetch_all(conn)
    .await?)
}

/// The items added up per partner and column.
fn age(
    items: &[AgedItem],
    names: &HashMap<Uuid, String>,
    day: NaiveDate,
    days: &[i64],
) -> Vec<AgedPartner> {
    let mut rows: HashMap<(Option<String>, Option<Uuid>), AgedPartner> = HashMap::new();
    for i in items {
        let row = rows
            .entry((i.partner_type.clone(), i.partner_id))
            .or_insert_with(|| AgedPartner {
                partner_type: i.partner_type.clone(),
                partner_id: i.partner_id,
                partner_name: i.partner_id.and_then(|id| names.get(&id).cloned()),
                not_due: Decimal::ZERO,
                overdue: vec![Decimal::ZERO; days.len() + 1],
                total: Decimal::ZERO,
            });
        match column((day - i.due_date).num_days(), days) {
            None => row.not_due += i.open,
            Some(c) => row.overdue[c] += i.open,
        }
        row.total += i.open;
    }
    let mut rows: Vec<AgedPartner> = rows
        .into_values()
        // A revaluation that was undone leaves two items that cancel out.
        .filter(|r| !r.not_due.is_zero() || r.overdue.iter().any(|a| !a.is_zero()))
        .collect();
    rows.sort_by_cached_key(|r| {
        (
            r.partner_id.is_none(),
            r.partner_name.as_deref().unwrap_or_default().to_lowercase(),
            r.partner_id,
        )
    });
    rows
}

/// What customers owe, or what is owed to suppliers, at the end of a day, per partner and by how
/// long it is overdue.
#[utoipa::path(get, path = "/accounting/aged-balances", tag = "accounting", params(AgedParams),
    responses((status = 200, body = AgedBalances), (status = 403, body = ErrorBody), (status = 422, body = ErrorBody)))]
async fn aged_balances(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(params): Query<AgedParams>,
) -> AppResult<Json<AgedBalances>> {
    user.require(Permission::AccountingRead)?;
    let (role, sign) = side(&params.partner_type)?;
    let days = parse_days(params.days.as_deref())?;
    let day = params.day.unwrap_or_else(today);
    // One snapshot, so that an entry posted meanwhile is in both the items and the balances, or
    // in neither.
    let mut tx = state.db.begin().await?;
    sqlx::query("SET TRANSACTION ISOLATION LEVEL REPEATABLE READ READ ONLY")
        .execute(&mut *tx)
        .await?;
    let items = open_items_on(
        &mut tx,
        user.company_id,
        &params.partner_type,
        Of::Everybody,
        day,
    )
    .await?;
    let mut ids: Vec<Uuid> = items.iter().filter_map(|i| i.partner_id).collect();
    ids.sort();
    ids.dedup();
    let names: Vec<(Uuid, String)> = sqlx::query_as(
        "SELECT id, name FROM crm.customers WHERE id = ANY($2)
         UNION ALL
         SELECT id, name FROM purchasing.suppliers WHERE company_id = $1 AND id = ANY($2)",
    )
    .bind(user.company_id)
    .bind(&ids)
    .fetch_all(&mut *tx)
    .await?;
    let partners = age(&items, &names.into_iter().collect(), day, &days);
    let mut accounts: Vec<AgedAccount> = sqlx::query_as(
        "SELECT a.id AS account_id, a.code, a.name, 0::numeric AS open,
                $4 * sum(l.debit - l.credit) AS balance
           FROM accounting.partner_accounts($1, $2) p
           JOIN accounting.accounts a ON a.company_id = $1 AND a.id = p.account_id
           JOIN accounting.journal_lines l ON l.company_id = a.company_id AND l.account_id = a.id
           JOIN accounting.journal_entries e ON e.company_id = l.company_id AND e.id = l.entry_id
          WHERE e.status = 'posted' AND e.entry_date <= $3
          GROUP BY a.id, a.code, a.name ORDER BY a.code",
    )
    .bind(user.company_id)
    .bind(role)
    .bind(day)
    .bind(sign)
    .fetch_all(&mut *tx)
    .await?;
    for account in &mut accounts {
        account.open = items
            .iter()
            .filter(|i| i.account_id == account.account_id)
            .map(|i| i.open)
            .sum();
    }
    let currency = exchange_rates::company_currency(&mut tx, user.company_id).await?;
    Ok(Json(AgedBalances {
        day,
        currency,
        not_due: partners.iter().map(|p| p.not_due).sum(),
        overdue: (0..=days.len())
            .map(|c| partners.iter().map(|p| p.overdue[c]).sum())
            .collect(),
        total: partners.iter().map(|p| p.total).sum(),
        days,
        partners,
        accounts,
    }))
}

/// The items behind one row of the aged balances, the oldest due first.
#[utoipa::path(get, path = "/accounting/aged-balances/items", tag = "accounting", params(AgedItemParams),
    responses((status = 200, body = Vec<AgedItem>), (status = 403, body = ErrorBody), (status = 422, body = ErrorBody)))]
async fn aged_items(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(params): Query<AgedItemParams>,
) -> AppResult<Json<Vec<AgedItem>>> {
    user.require(Permission::AccountingRead)?;
    let mut conn = state.db.acquire().await?;
    Ok(Json(
        open_items_on(
            &mut conn,
            user.company_id,
            &params.partner_type,
            Of::Partner(params.partner_id),
            params.day.unwrap_or_else(today),
        )
        .await?,
    ))
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    pub(crate) fn day(text: &str) -> NaiveDate {
        text.parse().unwrap()
    }

    pub(crate) fn item(partner: Option<u128>, due: &str, open: Decimal) -> AgedItem {
        AgedItem {
            line_id: Uuid::nil(),
            entry_id: Uuid::nil(),
            entry_number: Some("SAL/2027/1".into()),
            entry_date: day("2027-01-01"),
            reference: "INV-1".into(),
            label: String::new(),
            source_type: Some("customer_invoice".into()),
            source_id: None,
            revaluation: false,
            account_id: Uuid::nil(),
            partner_type: partner.map(|_| "customer".into()),
            partner_id: partner.map(Uuid::from_u128),
            due_date: day(due),
            amount: open,
            open,
            currency: None,
            amount_currency: None,
            open_currency: None,
        }
    }

    #[test]
    fn an_item_is_overdue_from_the_day_after_its_due_date() {
        let days = [30, 60, 90];
        assert_eq!(column(-5, &days), None);
        assert_eq!(column(0, &days), None);
        assert_eq!(column(1, &days), Some(0));
        assert_eq!(column(30, &days), Some(0));
        assert_eq!(column(31, &days), Some(1));
        assert_eq!(column(90, &days), Some(2));
        assert_eq!(column(91, &days), Some(3));
    }

    #[test]
    fn the_columns_are_rising_numbers_of_days() {
        assert_eq!(parse_days(None).unwrap(), [30, 60, 90]);
        assert_eq!(parse_days(Some("7, 14")).unwrap(), [7, 14]);
        for bad in ["30,30", "60,30", "0", "x", "1,2,3,4,5,6,7", "30,"] {
            assert!(parse_days(Some(bad)).is_err(), "{bad}");
        }
    }

    #[test]
    fn rows_add_up_per_partner_and_what_has_none_comes_last() {
        let names = HashMap::from([
            (Uuid::from_u128(1), "beta".to_string()),
            (Uuid::from_u128(2), "Alpha".to_string()),
        ]);
        let rows = age(
            &[
                item(None, "2027-03-01", dec!(7)),
                item(Some(1), "2027-03-31", dec!(100)),
                item(Some(1), "2027-03-01", dec!(-40)),
                item(Some(2), "2026-12-01", dec!(5)),
                // Cancels out in its column: no row.
                item(Some(3), "2027-03-31", dec!(1)),
                item(Some(3), "2027-03-31", dec!(-1)),
            ],
            &names,
            day("2027-03-31"),
            &[30, 60, 90],
        );
        let ids: Vec<_> = rows.iter().map(|r| r.partner_name.as_deref()).collect();
        assert_eq!(ids, [Some("Alpha"), Some("beta"), None]);
        assert_eq!(rows[0].overdue, [dec!(0), dec!(0), dec!(0), dec!(5)]);
        assert_eq!(
            (rows[1].not_due, rows[1].overdue[0]),
            (dec!(100), dec!(-40))
        );
        assert_eq!(rows[1].total, dec!(60));
    }
}
