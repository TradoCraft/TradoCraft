//! The list prices of a supplier product (ADR 0112): dated price sets with quantity breaks.
//!
//! The rows that share a `valid_from` are one price set. The set in effect on a date is the one
//! with the latest `valid_from` on or before it; a new set replaces the previous one entirely.
//! Within a set the price of a quantity is the row with the largest `min_quantity` at or below
//! it. A set that is or was in effect is history and is never edited or deleted; one that has not
//! started can be replaced or deleted. [`quote`] is the one place that answers what a quantity
//! costs on a date.

use chrono::NaiveDate;
use rust_decimal::{Decimal, RoundingStrategy};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgConnection};
use tradocraft_core::{audit, new_id, AppError, AppResult, CurrentUser};
use utoipa::ToSchema;
use uuid::Uuid;

/// Most quantity breaks of one price set.
pub const MAX_BREAKS: usize = 50;

/// Largest value `numeric(15,4)` holds.
pub fn max_amount() -> Decimal {
    Decimal::new(999_999_999_999_999, 4)
}

/// One price of a set: from `min_quantity` up, a unit costs `unit_price`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, FromRow, ToSchema)]
pub struct PriceBreak {
    #[schema(value_type = String)]
    pub min_quantity: Decimal,
    #[schema(value_type = String)]
    pub unit_price: Decimal,
}

/// The prices of a supplier product that start on one date.
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct PriceSet {
    pub valid_from: NaiveDate,
    /// The set that applies today.
    pub in_effect: bool,
    /// The set has not started: it can still be replaced or deleted.
    pub planned: bool,
    /// By `min_quantity`, smallest first.
    pub breaks: Vec<PriceBreak>,
}

/// Payload to store one price set.
#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct PriceSetInput {
    #[serde(deserialize_with = "tradocraft_core::serde_util::date")]
    pub valid_from: NaiveDate,
    pub breaks: Vec<PriceBreak>,
}

/// What a quantity of a supplier product costs on a date.
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct Quote {
    /// The supplier's list price per unit.
    #[schema(value_type = String)]
    pub list: Decimal,
    /// The list price less the supplier's discount; equal to `list` for a non-discountable
    /// product.
    #[schema(value_type = String)]
    pub net: Decimal,
    /// The start date of the price set the price comes from.
    pub valid_from: NaiveDate,
}

/// A stored price row.
#[derive(Debug, Clone, PartialEq, FromRow)]
pub struct PriceRow {
    pub valid_from: NaiveDate,
    pub min_quantity: Decimal,
    pub unit_price: Decimal,
}

/// The list price of `quantity` on `date` among `rows` (any order), with the start date of its
/// set. None when no set has started by `date` or the quantity is below every break of the set.
pub fn list_price(rows: &[PriceRow], quantity: Decimal, date: NaiveDate) -> Option<&PriceRow> {
    let set = rows
        .iter()
        .map(|r| r.valid_from)
        .filter(|from| *from <= date)
        .max()?;
    rows.iter()
        .filter(|r| r.valid_from == set && r.min_quantity <= quantity)
        .max_by_key(|r| r.min_quantity)
}

/// The list price less `discount_percent`, to four decimals; the list price itself for a
/// non-discountable product.
pub fn net_price(list: Decimal, discount_percent: Decimal, non_discountable: bool) -> Decimal {
    if non_discountable || discount_percent.is_zero() {
        return list;
    }
    (list * (Decimal::ONE_HUNDRED - discount_percent) / Decimal::ONE_HUNDRED)
        .round_dp_with_strategy(4, RoundingStrategy::MidpointAwayFromZero)
}

/// Checks the breaks of one set and returns them by quantity.
pub fn validate_breaks(breaks: &[PriceBreak]) -> AppResult<Vec<PriceBreak>> {
    if breaks.is_empty() {
        return Err(AppError::Validation(
            "a price set needs at least one price".into(),
        ));
    }
    if breaks.len() > MAX_BREAKS {
        return Err(AppError::Validation(format!(
            "a price set has at most {MAX_BREAKS} quantity breaks"
        )));
    }
    let mut sorted: Vec<PriceBreak> = Vec::with_capacity(breaks.len());
    for b in breaks {
        if let Some(problem) = quantity_problem(b.min_quantity) {
            return Err(AppError::Validation(format!("min_quantity {problem}")));
        }
        if let Some(problem) = price_problem(b.unit_price) {
            return Err(AppError::Validation(format!("unit_price {problem}")));
        }
        sorted.push(PriceBreak {
            min_quantity: b.min_quantity.normalize(),
            unit_price: b.unit_price.normalize(),
        });
    }
    sorted.sort_by_key(|b| b.min_quantity);
    if sorted
        .windows(2)
        .any(|w| w[0].min_quantity == w[1].min_quantity)
    {
        return Err(AppError::Validation(
            "a quantity appears twice in the price set".into(),
        ));
    }
    Ok(sorted)
}

/// Why `quantity` cannot be a break quantity, a minimum order quantity or an order multiple.
pub fn quantity_problem(quantity: Decimal) -> Option<&'static str> {
    if quantity <= Decimal::ZERO {
        Some("must be greater than zero")
    } else if quantity.normalize().scale() > 4 {
        Some("has at most 4 decimals")
    } else if quantity > max_amount() {
        Some("is too large")
    } else {
        None
    }
}

/// Why `price` cannot be a unit price.
pub fn price_problem(price: Decimal) -> Option<&'static str> {
    if price < Decimal::ZERO {
        Some("cannot be negative")
    } else if price.normalize().scale() > 4 {
        Some("has at most 4 decimals")
    } else if price > max_amount() {
        Some("is too large")
    } else {
        None
    }
}

/// The supplier product of a supplier and a product, locked for the rest of the transaction.
async fn lock_supplier_product(
    conn: &mut PgConnection,
    company_id: Uuid,
    supplier_id: Uuid,
    product_id: Uuid,
) -> AppResult<Uuid> {
    sqlx::query_scalar(
        "SELECT id FROM purchasing.supplier_products
         WHERE company_id = $1 AND supplier_id = $2 AND product_id = $3 FOR UPDATE",
    )
    .bind(company_id)
    .bind(supplier_id)
    .bind(product_id)
    .fetch_optional(conn)
    .await?
    .ok_or(AppError::NotFound("supplier_product"))
}

async fn rows(
    conn: &mut PgConnection,
    company_id: Uuid,
    supplier_product_id: Uuid,
) -> AppResult<Vec<PriceRow>> {
    Ok(sqlx::query_as(
        "SELECT valid_from, min_quantity, unit_price FROM purchasing.supplier_prices
         WHERE company_id = $1 AND supplier_product_id = $2
         ORDER BY valid_from DESC, min_quantity",
    )
    .bind(company_id)
    .bind(supplier_product_id)
    .fetch_all(conn)
    .await?)
}

/// Groups price rows (newest set first, breaks ascending) into sets.
fn into_sets(rows: Vec<PriceRow>, today: NaiveDate) -> Vec<PriceSet> {
    let current = rows
        .iter()
        .map(|r| r.valid_from)
        .filter(|from| *from <= today)
        .max();
    let mut sets: Vec<PriceSet> = Vec::new();
    for r in rows {
        let price = PriceBreak {
            min_quantity: r.min_quantity.normalize(),
            unit_price: r.unit_price.normalize(),
        };
        match sets.last_mut() {
            Some(set) if set.valid_from == r.valid_from => set.breaks.push(price),
            _ => sets.push(PriceSet {
                valid_from: r.valid_from,
                in_effect: Some(r.valid_from) == current,
                planned: r.valid_from > today,
                breaks: vec![price],
            }),
        }
    }
    sets
}

/// Every price set of a supplier product, newest first.
pub async fn list(
    conn: &mut PgConnection,
    company_id: Uuid,
    supplier_id: Uuid,
    product_id: Uuid,
) -> AppResult<Vec<PriceSet>> {
    let id: Uuid = sqlx::query_scalar(
        "SELECT id FROM purchasing.supplier_products
         WHERE company_id = $1 AND supplier_id = $2 AND product_id = $3",
    )
    .bind(company_id)
    .bind(supplier_id)
    .bind(product_id)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or(AppError::NotFound("supplier_product"))?;
    Ok(into_sets(
        rows(conn, company_id, id).await?,
        tradocraft_core::today(),
    ))
}

/// Stores one price set: a new start date, or a replacement of a set that has not started. A
/// set that is or was in effect is refused (409) unless the input equals it.
pub async fn put_set(
    conn: &mut PgConnection,
    user: &CurrentUser,
    supplier_id: Uuid,
    product_id: Uuid,
    input: PriceSetInput,
) -> AppResult<Vec<PriceSet>> {
    let breaks = validate_breaks(&input.breaks)?;
    let id = lock_supplier_product(conn, user.company_id, supplier_id, product_id).await?;
    let today = tradocraft_core::today();
    let stored: Vec<PriceBreak> = sqlx::query_as(
        "SELECT min_quantity, unit_price FROM purchasing.supplier_prices
         WHERE company_id = $1 AND supplier_product_id = $2 AND valid_from = $3
         ORDER BY min_quantity",
    )
    .bind(user.company_id)
    .bind(id)
    .bind(input.valid_from)
    .fetch_all(&mut *conn)
    .await?;
    let same = stored.len() == breaks.len()
        && stored
            .iter()
            .zip(&breaks)
            .all(|(a, b)| a.min_quantity == b.min_quantity && a.unit_price == b.unit_price);
    if !same {
        if !stored.is_empty() && input.valid_from <= today {
            return Err(AppError::Conflict(format!(
                "the prices of {} are or were in effect; add a set with a new start date instead",
                input.valid_from
            )));
        }
        sqlx::query(
            "DELETE FROM purchasing.supplier_prices
             WHERE company_id = $1 AND supplier_product_id = $2 AND valid_from = $3",
        )
        .bind(user.company_id)
        .bind(id)
        .bind(input.valid_from)
        .execute(&mut *conn)
        .await?;
        for b in &breaks {
            insert(conn, user, id, input.valid_from, b).await?;
        }
        audit::record(
            conn,
            user,
            "supplier_product",
            id,
            if stored.is_empty() {
                "prices_added"
            } else {
                "prices_corrected"
            },
            serde_json::json!({
                "supplier_id": supplier_id,
                "product_id": product_id,
                "valid_from": input.valid_from,
                "old": stored,
                "new": breaks,
            }),
        )
        .await?;
    }
    Ok(into_sets(rows(conn, user.company_id, id).await?, today))
}

/// Deletes a price set that has not started; one that is or was in effect is refused (409).
pub async fn delete_set(
    conn: &mut PgConnection,
    user: &CurrentUser,
    supplier_id: Uuid,
    product_id: Uuid,
    valid_from: NaiveDate,
) -> AppResult<()> {
    let id = lock_supplier_product(conn, user.company_id, supplier_id, product_id).await?;
    let stored: Vec<PriceBreak> = sqlx::query_as(
        "SELECT min_quantity, unit_price FROM purchasing.supplier_prices
         WHERE company_id = $1 AND supplier_product_id = $2 AND valid_from = $3
         ORDER BY min_quantity",
    )
    .bind(user.company_id)
    .bind(id)
    .bind(valid_from)
    .fetch_all(&mut *conn)
    .await?;
    if stored.is_empty() {
        return Err(AppError::NotFound("price set"));
    }
    if valid_from <= tradocraft_core::today() {
        return Err(AppError::Conflict(format!(
            "the prices of {valid_from} are or were in effect and cannot be deleted"
        )));
    }
    sqlx::query(
        "DELETE FROM purchasing.supplier_prices
         WHERE company_id = $1 AND supplier_product_id = $2 AND valid_from = $3",
    )
    .bind(user.company_id)
    .bind(id)
    .bind(valid_from)
    .execute(&mut *conn)
    .await?;
    audit::record(
        conn,
        user,
        "supplier_product",
        id,
        "prices_deleted",
        serde_json::json!({
            "supplier_id": supplier_id,
            "product_id": product_id,
            "valid_from": valid_from,
            "old": stored,
        }),
    )
    .await?;
    Ok(())
}

/// Inserts one price row.
pub(crate) async fn insert(
    conn: &mut PgConnection,
    user: &CurrentUser,
    supplier_product_id: Uuid,
    valid_from: NaiveDate,
    price: &PriceBreak,
) -> AppResult<Uuid> {
    let id = new_id();
    sqlx::query(
        "INSERT INTO purchasing.supplier_prices
            (id, company_id, supplier_product_id, valid_from, min_quantity, unit_price, created_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7)",
    )
    .bind(id)
    .bind(user.company_id)
    .bind(supplier_product_id)
    .bind(valid_from)
    .bind(price.min_quantity)
    .bind(price.unit_price)
    .bind(user.user_id)
    .execute(conn)
    .await?;
    Ok(id)
}

/// What `quantity` (default: the minimum order quantity) of the product costs at the supplier
/// on `date`: the list price of the set in
/// effect and the price after the supplier's discount. None when the supplier does not offer the
/// product, the product is priced on request, or no list price applies to the quantity.
pub async fn quote(
    conn: &mut PgConnection,
    company_id: Uuid,
    supplier_id: Uuid,
    product_id: Uuid,
    quantity: Option<Decimal>,
    date: NaiveDate,
) -> AppResult<Option<Quote>> {
    #[derive(FromRow)]
    struct Terms {
        id: Uuid,
        moq: Decimal,
        price_on_request: bool,
        non_discountable: bool,
        discount_percent: Decimal,
    }
    let terms: Option<Terms> = sqlx::query_as(
        "SELECT sp.id, sp.moq, sp.price_on_request, sp.non_discountable, s.discount_percent
         FROM purchasing.supplier_products sp
         JOIN purchasing.suppliers s ON s.id = sp.supplier_id
         WHERE sp.company_id = $1 AND sp.supplier_id = $2 AND sp.product_id = $3",
    )
    .bind(company_id)
    .bind(supplier_id)
    .bind(product_id)
    .fetch_optional(&mut *conn)
    .await?;
    let Some(terms) = terms.filter(|t| !t.price_on_request) else {
        return Ok(None);
    };
    let rows = rows(conn, company_id, terms.id).await?;
    let quantity = quantity.unwrap_or(terms.moq);
    Ok(list_price(&rows, quantity, date).map(|r| Quote {
        list: r.unit_price.normalize(),
        net: net_price(r.unit_price, terms.discount_percent, terms.non_discountable).normalize(),
        valid_from: r.valid_from,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(s: &str) -> NaiveDate {
        NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap()
    }

    fn dec(s: &str) -> Decimal {
        s.parse().unwrap()
    }

    fn row(from: &str, quantity: &str, price: &str) -> PriceRow {
        PriceRow {
            valid_from: d(from),
            min_quantity: dec(quantity),
            unit_price: dec(price),
        }
    }

    #[test]
    fn the_latest_started_set_applies_and_replaces_the_earlier_one_entirely() {
        let rows = [
            row("2027-01-01", "1", "10"),
            row("2027-01-01", "100", "8"),
            row("2027-06-01", "1", "11"),
            row("2028-01-01", "1", "12"),
        ];
        let price = |q: &str, on: &str| {
            list_price(&rows, dec(q), d(on)).map(|r| (r.unit_price, r.valid_from))
        };
        assert_eq!(price("1", "2026-12-31"), None);
        assert_eq!(price("1", "2027-01-01"), Some((dec("10"), d("2027-01-01"))));
        assert_eq!(
            price("99.9999", "2027-03-01"),
            Some((dec("10"), d("2027-01-01")))
        );
        assert_eq!(
            price("100", "2027-03-01"),
            Some((dec("8"), d("2027-01-01")))
        );
        // The set of June has no break at 100: the old break does not live on.
        assert_eq!(
            price("500", "2027-06-01"),
            Some((dec("11"), d("2027-06-01")))
        );
        assert_eq!(price("1", "2029-01-01"), Some((dec("12"), d("2028-01-01"))));
    }

    #[test]
    fn a_quantity_below_every_break_has_no_list_price() {
        let rows = [row("2027-01-01", "10", "5")];
        assert!(list_price(&rows, dec("9"), d("2027-02-01")).is_none());
        assert!(list_price(&rows, dec("10"), d("2027-02-01")).is_some());
        assert!(list_price(&[], dec("10"), d("2027-02-01")).is_none());
    }

    #[test]
    fn the_net_price_is_the_list_price_less_the_discount() {
        assert_eq!(net_price(dec("100"), dec("12.5"), false), dec("87.5"));
        assert_eq!(net_price(dec("100"), dec("12.5"), true), dec("100"));
        assert_eq!(net_price(dec("100"), dec("0"), false), dec("100"));
        assert_eq!(net_price(dec("0.0005"), dec("10"), false), dec("0.0005"));
        assert_eq!(net_price(dec("1.0001"), dec("50"), false), dec("0.5001"));
        assert_eq!(net_price(dec("10"), dec("100"), false), dec("0"));
    }

    #[test]
    fn breaks_are_checked_and_sorted() {
        let b = |q: &str, p: &str| PriceBreak {
            min_quantity: dec(q),
            unit_price: dec(p),
        };
        let sorted = validate_breaks(&[b("100", "8"), b("1.0", "10.50")]).unwrap();
        assert_eq!(sorted, vec![b("1", "10.5"), b("100", "8")]);
        for bad in [
            vec![],
            vec![b("0", "1")],
            vec![b("1", "-1")],
            vec![b("1.00001", "1")],
            vec![b("1", "1.00001")],
            vec![b("1", "1"), b("1.0", "2")],
            vec![b("1", "100000000000")],
        ] {
            assert!(validate_breaks(&bad).is_err(), "{bad:?}");
        }
        let many: Vec<PriceBreak> = (1..=51).map(|n| b(&n.to_string(), "1")).collect();
        assert!(validate_breaks(&many).is_err());
    }

    #[test]
    fn sets_are_grouped_newest_first_and_marked() {
        let rows = vec![
            row("2028-01-01", "1", "12"),
            row("2027-06-01", "1", "11"),
            row("2027-06-01", "50", "9"),
            row("2027-01-01", "1", "10"),
        ];
        let sets = into_sets(rows, d("2027-07-01"));
        let marks: Vec<(NaiveDate, bool, bool, usize)> = sets
            .iter()
            .map(|s| (s.valid_from, s.in_effect, s.planned, s.breaks.len()))
            .collect();
        assert_eq!(
            marks,
            vec![
                (d("2028-01-01"), false, true, 1),
                (d("2027-06-01"), true, false, 2),
                (d("2027-01-01"), false, false, 1),
            ]
        );
    }
}
