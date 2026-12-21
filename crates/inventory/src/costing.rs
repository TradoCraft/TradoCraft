//! Average cost (ADR 0019, ADR 0123 decision 4): one weighted average cost per company and
//! product, kept in `inventory.product_costs` in the transaction of every move.
//!
//! * A move into stock adds its quantity and its value (in the company currency) and the average
//!   becomes value / quantity.
//! * A move out of stock is booked at the current average (rounded to four decimals), which it
//!   leaves unchanged.
//! * A transfer between internal locations changes nothing (one average per company).
//! * A reversal moves stock at the cost of the move it undoes, and a cost adjustment then sets the
//!   value back to the remaining quantity × the average before the reversal: a reversal never
//!   changes the average.
//! * Whenever the quantity reaches zero (or less) the value left over is taken out by a rounding
//!   adjustment.
//!
//! Cost adjustments (`inventory.cost_adjustments`) take their `seq` from the stock move sequence,
//! so moves and adjustments together are the ledger of stock value: the projection is their sum.

use chrono::NaiveDate;
use rust_decimal::{Decimal, RoundingStrategy};
use serde::Serialize;
use sqlx::{FromRow, PgConnection};
use utoipa::ToSchema;
use uuid::Uuid;

use tradocraft_core::{AppError, AppResult};

/// Scale of stored values (company currency).
pub const VALUE_SCALE: u32 = 8;
/// Scale of the stored average cost.
pub const AVERAGE_SCALE: u32 = 6;
/// Scale of `unit_cost` on a move.
pub const UNIT_COST_SCALE: u32 = 4;

pub(crate) fn round_value(d: Decimal) -> Decimal {
    d.round_dp_with_strategy(VALUE_SCALE, RoundingStrategy::MidpointAwayFromZero)
}

pub(crate) fn round_average(d: Decimal) -> Decimal {
    d.round_dp_with_strategy(AVERAGE_SCALE, RoundingStrategy::MidpointAwayFromZero)
}

pub(crate) fn round_unit_cost(d: Decimal) -> Decimal {
    d.round_dp_with_strategy(UNIT_COST_SCALE, RoundingStrategy::MidpointAwayFromZero)
}

/// The cost projection of one product.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, FromRow)]
pub struct CostState {
    pub quantity: Decimal,
    pub value: Decimal,
    pub average_cost: Option<Decimal>,
}

/// What a move does to the stock of the company.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct CostStep {
    /// Signed: positive into stock, negative out of it, zero for a transfer.
    pub quantity: Decimal,
    /// Signed value in the company currency, the same sign as `quantity`.
    pub value: Decimal,
    /// The move is a reversal: the average must not change.
    pub reversal: bool,
}

/// Applies a move to the projection. Returns the new state and the cost adjustment the move needs
/// (amount and reason), if any.
pub(crate) fn apply_step(
    state: CostState,
    step: CostStep,
) -> (CostState, Option<(Decimal, &'static str)>) {
    if step.quantity.is_zero() && step.value.is_zero() {
        return (state, None);
    }
    let before = state.average_cost;
    let quantity = state.quantity + step.quantity;
    let mut value = round_value(state.value + step.value);
    let mut adjustment = None;
    let average_cost = if step.reversal {
        // The remaining stock keeps the average it had: zero when none is left, never negative.
        let target = if quantity > Decimal::ZERO {
            match before {
                Some(avg) => round_value(quantity * avg),
                None => value.max(Decimal::ZERO),
            }
        } else {
            Decimal::ZERO
        };
        if target != value {
            adjustment = Some((target - value, "reversal"));
            value = target;
        }
        before.or_else(|| {
            (quantity > Decimal::ZERO).then(|| round_average(value / quantity).max(Decimal::ZERO))
        })
    } else if quantity <= Decimal::ZERO {
        if !value.is_zero() {
            adjustment = Some((-value, "rounding"));
            value = Decimal::ZERO;
        }
        if step.quantity > Decimal::ZERO {
            Some(round_average(step.value / step.quantity).max(Decimal::ZERO))
        } else {
            before
        }
    } else if step.quantity > Decimal::ZERO || before.is_none() {
        Some(round_average(value / quantity).max(Decimal::ZERO))
    } else {
        // Out of stock at the average (rounded to the unit cost scale): the average stays.
        before
    };
    // An issue at the rounded unit cost can take out a little more than the value left while some
    // stock remains: the overshoot is a rounding adjustment, and the stock keeps no negative value.
    if !step.reversal && quantity > Decimal::ZERO && value < Decimal::ZERO {
        adjustment = Some((-value, "rounding"));
        value = Decimal::ZERO;
    }
    (
        CostState {
            quantity,
            value,
            average_cost,
        },
        adjustment,
    )
}

/// Locks the cost row of a product (creating it with zero stock when it does not exist) and
/// returns it. Every path that changes stock takes this lock before it locks any balance of the
/// product, so the two never deadlock.
pub async fn lock_product_cost(
    conn: &mut PgConnection,
    company_id: Uuid,
    product_id: Uuid,
) -> AppResult<CostState> {
    sqlx::query(
        "INSERT INTO inventory.product_costs (company_id, product_id) VALUES ($1, $2)
         ON CONFLICT (company_id, product_id) DO NOTHING",
    )
    .bind(company_id)
    .bind(product_id)
    .execute(&mut *conn)
    .await?;
    Ok(sqlx::query_as(
        "SELECT quantity, value, average_cost FROM inventory.product_costs
         WHERE company_id = $1 AND product_id = $2 FOR UPDATE",
    )
    .bind(company_id)
    .bind(product_id)
    .fetch_one(conn)
    .await?)
}

/// Writes the projection of a product (its row must be locked).
pub(crate) async fn store_product_cost(
    conn: &mut PgConnection,
    company_id: Uuid,
    product_id: Uuid,
    state: &CostState,
) -> AppResult<()> {
    sqlx::query(
        "UPDATE inventory.product_costs SET quantity = $3, value = $4, average_cost = $5, updated_at = now()
         WHERE company_id = $1 AND product_id = $2",
    )
    .bind(company_id)
    .bind(product_id)
    .bind(state.quantity)
    .bind(state.value)
    .bind(state.average_cost)
    .execute(conn)
    .await?;
    Ok(())
}

/// A cost adjustment to append.
pub(crate) struct NewAdjustment<'a> {
    pub company_id: Uuid,
    pub product_id: Uuid,
    pub move_id: Option<Uuid>,
    pub amount: Decimal,
    pub price_difference: Decimal,
    pub reason: &'static str,
    pub reference: Option<(&'a str, Uuid)>,
    pub user_id: Option<Uuid>,
}

/// Appends a cost adjustment, next in ledger order.
pub(crate) async fn add_adjustment(
    conn: &mut PgConnection,
    a: &NewAdjustment<'_>,
) -> AppResult<()> {
    sqlx::query(
        "INSERT INTO inventory.cost_adjustments
             (seq, company_id, product_id, move_id, amount, price_difference, reason, reference_type, reference_id, created_by)
         VALUES (nextval(pg_get_serial_sequence('inventory.stock_moves', 'seq')), $1, $2, $3, $4, $5, $6, $7, $8, $9)",
    )
    .bind(a.company_id)
    .bind(a.product_id)
    .bind(a.move_id)
    .bind(a.amount)
    .bind(a.price_difference)
    .bind(a.reason)
    .bind(a.reference.map(|r| r.0))
    .bind(a.reference.map(|r| r.1))
    .bind(a.user_id)
    .execute(conn)
    .await?;
    Ok(())
}

/// The currency of the company.
pub async fn company_currency(conn: &mut PgConnection, company_id: Uuid) -> AppResult<String> {
    Ok(
        sqlx::query_scalar("SELECT currency::text FROM core.companies WHERE id = $1")
            .bind(company_id)
            .fetch_one(conn)
            .await?,
    )
}

/// The rate of `currency` on `date` (in units of the company currency per unit): the latest rate
/// dated on or before it. 1 for the company currency. A missing rate is a 422 that names it.
pub async fn rate_on(
    conn: &mut PgConnection,
    company_id: Uuid,
    currency: &str,
    date: NaiveDate,
) -> AppResult<Decimal> {
    if currency == company_currency(&mut *conn, company_id).await? {
        return Ok(Decimal::ONE);
    }
    let rate: Option<Decimal> = sqlx::query_scalar(
        "SELECT rate FROM core.exchange_rates
         WHERE company_id = $1 AND currency = $2 AND rate_date <= $3
         ORDER BY rate_date DESC LIMIT 1",
    )
    .bind(company_id)
    .bind(currency)
    .bind(date)
    .fetch_optional(conn)
    .await?;
    rate.ok_or_else(|| {
        AppError::Validation(format!(
            "no exchange rate for {currency} on {date}: enter the rate of {currency} for that date first"
        ))
    })
}

/// Today's date as the database sees it (the date of a move posted now).
pub(crate) async fn today(conn: &mut PgConnection) -> AppResult<NaiveDate> {
    Ok(sqlx::query_scalar("SELECT CURRENT_DATE")
        .fetch_one(conn)
        .await?)
}

/// The cost of a product right now: its average, else its standard cost, else zero.
pub(crate) fn current_cost(state: &CostState, standard_cost: Option<Decimal>) -> Decimal {
    state
        .average_cost
        .or(standard_cost)
        .unwrap_or(Decimal::ZERO)
}

/// The value in the company currency of the moves out of stock that a document posted with these
/// reasons (production: the components it consumed and scrapped). Reversals are subtracted.
pub async fn issued_value(
    conn: &mut PgConnection,
    company_id: Uuid,
    reference: (&str, Uuid),
    reasons: &[&str],
) -> AppResult<Decimal> {
    let reasons: Vec<String> = reasons.iter().map(|r| r.to_string()).collect();
    Ok(sqlx::query_scalar(
        "SELECT COALESCE(sum(COALESCE(m.value, 0)), 0) - COALESCE(sum(COALESCE(r.value, 0)), 0)
         FROM inventory.stock_moves m
         LEFT JOIN inventory.stock_moves r ON r.reversed_of = m.id AND r.company_id = m.company_id
         WHERE m.company_id = $1 AND m.reference_type = $2 AND m.reference_id = $3
           AND m.kind = 'issue' AND m.reason = ANY($4)",
    )
    .bind(company_id)
    .bind(reference.0)
    .bind(reference.1)
    .bind(&reasons)
    .fetch_one(conn)
    .await?)
}

// -------------------------------------------------------------------------------------------
// Supplier invoice prices
// -------------------------------------------------------------------------------------------

/// Revalues stock for a supplier invoice price (ADR 0123 decision 4). `difference` is what the
/// invoice line should now add in total, in the company currency, for `invoiced` units
/// (received units only): the price difference while the invoice is approved, zero once that is
/// withdrawn. What earlier calls booked for this reference is subtracted, so the change is booked
/// once and a repeated call is a no-op.
///
/// The new total is split by the stock on hand now: the share for the units still in stock (at
/// most `invoiced`, after the `claimed` units other lines of the same invoice took) changes the
/// value and so the average; the share for what was already issued is kept as the price
/// difference (posted to the price difference account once the accounting ledger is active).
/// What earlier bookings put into stock is taken out only as far as it is still there: under
/// average cost every move out of stock since a booking took its share of that booking along.
/// Returns the units on hand this line claimed.
#[allow(clippy::too_many_arguments)]
pub async fn revalue_for_invoice(
    conn: &mut PgConnection,
    company_id: Uuid,
    user_id: Uuid,
    product_id: Uuid,
    invoiced: Decimal,
    claimed: Decimal,
    difference: Decimal,
    reference: (&str, Uuid),
) -> AppResult<Decimal> {
    let state = lock_product_cost(&mut *conn, company_id, product_id).await?;
    let available = (state.quantity - claimed).max(Decimal::ZERO);
    let claims = available.min(invoiced.max(Decimal::ZERO));
    let bookings: Vec<(i64, Decimal, Decimal)> = sqlx::query_as(
        "SELECT seq, amount, price_difference FROM inventory.cost_adjustments
         WHERE company_id = $1 AND reference_type = $2 AND reference_id = $3 AND product_id = $4
         ORDER BY seq",
    )
    .bind(company_id)
    .bind(reference.0)
    .bind(reference.1)
    .bind(product_id)
    .fetch_all(&mut *conn)
    .await?;
    let booked: Decimal = bookings.iter().map(|b| b.1 + b.2).sum();
    let change = round_value(difference - booked);
    if change.is_zero() {
        return Ok(claims);
    }
    let represented = match bookings.first() {
        None => Decimal::ZERO,
        Some((first_seq, _, _)) => {
            let moves: Vec<(i64, Decimal)> = sqlx::query_as(
                "SELECT m.seq,
                        CASE WHEN tl.kind = 'internal' THEN m.quantity ELSE 0 END
                      - CASE WHEN fl.kind = 'internal' THEN m.quantity ELSE 0 END
                   FROM inventory.stock_moves m
                   JOIN inventory.locations fl ON fl.id = m.from_location_id AND fl.company_id = m.company_id
                   JOIN inventory.locations tl ON tl.id = m.to_location_id AND tl.company_id = m.company_id
                  WHERE m.company_id = $1 AND m.product_id = $2 AND m.seq > $3
                  ORDER BY m.seq",
            )
            .bind(company_id)
            .bind(product_id)
            .bind(first_seq)
            .fetch_all(&mut *conn)
            .await?;
            let bookings: Vec<(i64, Decimal)> = bookings.iter().map(|b| (b.0, b.1)).collect();
            still_in_stock(state.quantity, &bookings, &moves)
        }
    };
    let (in_stock, issued) =
        split_invoice_difference(available, invoiced, difference, represented, change);
    let mut next = state;
    next.value = round_value(state.value + in_stock);
    if next.quantity > Decimal::ZERO {
        next.average_cost = Some(round_average(next.value / next.quantity).max(Decimal::ZERO));
    }
    if next != state {
        store_product_cost(&mut *conn, company_id, product_id, &next).await?;
    }
    add_adjustment(
        conn,
        &NewAdjustment {
            company_id,
            product_id,
            move_id: None,
            amount: in_stock,
            price_difference: issued,
            reason: "invoice_price",
            reference: Some(reference),
            user_id: Some(user_id),
        },
    )
    .await?;
    Ok(claims)
}

/// How much of earlier value bookings `(seq, amount)` is still in stock, given the quantity on
/// hand now and the moves `(seq, change of the quantity in stock)` since the first booking. Under
/// average cost a move out of stock takes the same share of every part of the value as of the
/// quantity, and nothing is left once the stock reaches zero; a move into stock takes none.
pub(crate) fn still_in_stock(
    now: Decimal,
    bookings: &[(i64, Decimal)],
    moves: &[(i64, Decimal)],
) -> Decimal {
    let mut total = Decimal::ZERO;
    for (seq, amount) in bookings {
        let later: Vec<Decimal> = moves.iter().filter(|(s, _)| s > seq).map(|m| m.1).collect();
        let mut quantity = now - later.iter().copied().sum::<Decimal>();
        let mut share = Decimal::ONE;
        for delta in later {
            if delta < Decimal::ZERO {
                share = if quantity <= Decimal::ZERO || quantity + delta <= Decimal::ZERO {
                    Decimal::ZERO
                } else {
                    (share * (quantity + delta) / quantity).round_dp(12)
                };
            }
            quantity += delta;
            if share.is_zero() {
                break;
            }
        }
        total += amount * share;
    }
    round_value(total)
}

/// Splits the change of an invoice line's booking into the part that changes the stock value and
/// the price difference. The line should now have `difference × on hand / invoiced` in stock
/// (`on_hand` capped at `invoiced`); `represented` is what its earlier bookings still have there.
pub(crate) fn split_invoice_difference(
    on_hand: Decimal,
    invoiced: Decimal,
    difference: Decimal,
    represented: Decimal,
    change: Decimal,
) -> (Decimal, Decimal) {
    let target = if invoiced <= Decimal::ZERO {
        Decimal::ZERO
    } else {
        let remaining = on_hand.max(Decimal::ZERO).min(invoiced);
        round_value(difference * remaining / invoiced)
    };
    let in_stock = round_value(target - represented);
    (in_stock, round_value(change - in_stock))
}

// -------------------------------------------------------------------------------------------
// Integrity, rebuild and valuation
// -------------------------------------------------------------------------------------------

/// The value side of the ledger per product: quantity at internal locations and the value of the
/// moves plus the cost adjustments. `$1` company, `$2` cut-off time (NULL: all).
const COST_SUMS: &str = "SELECT product_id, sum(q) AS quantity, sum(v) AS value FROM (
        SELECT m.product_id,
               CASE WHEN tl.kind = 'internal' THEN m.quantity ELSE 0 END
             - CASE WHEN fl.kind = 'internal' THEN m.quantity ELSE 0 END AS q,
               CASE WHEN tl.kind = 'internal' AND fl.kind <> 'internal' THEN COALESCE(m.value, 0)
                    WHEN fl.kind = 'internal' AND tl.kind <> 'internal' THEN -COALESCE(m.value, 0)
                    ELSE 0 END AS v
        FROM inventory.stock_moves m
        JOIN inventory.locations fl ON fl.id = m.from_location_id
        JOIN inventory.locations tl ON tl.id = m.to_location_id
        WHERE m.company_id = $1 AND ($2::timestamptz IS NULL OR m.occurred_at <= $2)
        UNION ALL
        SELECT product_id, 0, amount FROM inventory.cost_adjustments
        WHERE company_id = $1 AND ($2::timestamptz IS NULL OR created_at <= $2)
    ) t GROUP BY product_id";

#[derive(Debug, Clone, Serialize, FromRow, ToSchema)]
pub struct CostDifference {
    pub product_id: Uuid,
    /// Sum of the ledger.
    #[schema(value_type = String)]
    pub ledger_quantity: Decimal,
    #[schema(value_type = String)]
    pub ledger_value: Decimal,
    /// What the projection holds.
    #[schema(value_type = String)]
    pub cost_quantity: Decimal,
    #[schema(value_type = String)]
    pub cost_value: Decimal,
}

/// Compares the cost projection with the sum of the moves and cost adjustments. Empty when they
/// agree. (The average is kept through issues and reversals; a rebuild sets it to value / quantity.)
pub async fn check_costs(
    conn: &mut PgConnection,
    company_id: Uuid,
) -> AppResult<Vec<CostDifference>> {
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT COALESCE(l.product_id, c.product_id) AS product_id,
                COALESCE(l.quantity, 0) AS ledger_quantity, COALESCE(l.value, 0) AS ledger_value,
                COALESCE(c.quantity, 0) AS cost_quantity, COALESCE(c.value, 0) AS cost_value
         FROM ({COST_SUMS}) l
         FULL OUTER JOIN (SELECT * FROM inventory.product_costs WHERE company_id = $1) c
           ON c.product_id = l.product_id
         WHERE COALESCE(l.quantity, 0) <> COALESCE(c.quantity, 0)
            OR COALESCE(l.value, 0) <> COALESCE(c.value, 0)
         ORDER BY 1"
    )))
    .bind(company_id)
    .bind(None::<chrono::DateTime<chrono::Utc>>)
    .fetch_all(conn)
    .await?)
}

/// Recomputes the cost projection from the moves and cost adjustments. The average is value /
/// quantity where there is stock; where there is none the last known average is kept. Returns
/// the number of rows.
pub async fn rebuild_costs(conn: &mut PgConnection, company_id: Uuid) -> AppResult<u64> {
    // Every move locks its product's cost row; this waits for running moves and holds new ones.
    sqlx::query("LOCK TABLE inventory.product_costs IN SHARE ROW EXCLUSIVE MODE")
        .execute(&mut *conn)
        .await?;
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "INSERT INTO inventory.product_costs (company_id, product_id)
         SELECT $1, product_id FROM ({COST_SUMS}) s
         ON CONFLICT (company_id, product_id) DO NOTHING"
    )))
    .bind(company_id)
    .bind(None::<chrono::DateTime<chrono::Utc>>)
    .execute(&mut *conn)
    .await?;
    let rows = sqlx::query(sqlx::AssertSqlSafe(format!(
        "UPDATE inventory.product_costs c
         SET quantity = COALESCE(s.quantity, 0), value = COALESCE(s.value, 0),
             average_cost = CASE WHEN COALESCE(s.quantity, 0) > 0
                                 THEN GREATEST(round(s.value / s.quantity, 6), 0)
                                 ELSE c.average_cost END,
             updated_at = now()
         FROM (SELECT p.product_id, s.quantity, s.value
               FROM (SELECT product_id FROM inventory.product_costs WHERE company_id = $1) p
               LEFT JOIN ({COST_SUMS}) s ON s.product_id = p.product_id) s
         WHERE c.company_id = $1 AND c.product_id = s.product_id"
    )))
    .bind(company_id)
    .bind(None::<chrono::DateTime<chrono::Utc>>)
    .execute(conn)
    .await?;
    Ok(rows.rows_affected())
}

/// One product in the stock valuation.
#[derive(Debug, Clone, Serialize, FromRow, ToSchema)]
pub struct ValuationLine {
    pub product_id: Uuid,
    pub product_code: String,
    pub product_name: String,
    pub unit: String,
    #[schema(value_type = String)]
    pub quantity: Decimal,
    /// In the company currency.
    #[schema(value_type = String)]
    pub value: Decimal,
    /// value / quantity; empty without stock.
    #[schema(value_type = Option<String>)]
    pub average_cost: Option<Decimal>,
}

/// The value of the stock at internal locations at the end of `at` (UTC), from the ledger: every
/// product with stock or a value left.
pub async fn valuation_at(
    conn: &mut PgConnection,
    company_id: Uuid,
    at: Option<chrono::DateTime<chrono::Utc>>,
) -> AppResult<Vec<ValuationLine>> {
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT s.product_id, p.code AS product_code, p.name AS product_name, p.unit,
                s.quantity, round(s.value, 4) AS value,
                CASE WHEN s.quantity > 0 THEN round(s.value / s.quantity, 4) END AS average_cost
         FROM ({COST_SUMS}) s
         JOIN products.products p ON p.id = s.product_id
         WHERE s.quantity <> 0 OR s.value <> 0
         ORDER BY p.code"
    )))
    .bind(company_id)
    .bind(at)
    .fetch_all(conn)
    .await?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    fn receive(state: CostState, q: Decimal, cost: Decimal) -> CostState {
        apply_step(
            state,
            CostStep {
                quantity: q,
                value: q * cost,
                reversal: false,
            },
        )
        .0
    }

    fn issue(state: CostState, q: Decimal) -> (CostState, Option<(Decimal, &'static str)>) {
        let cost = round_unit_cost(state.average_cost.unwrap());
        apply_step(
            state,
            CostStep {
                quantity: -q,
                value: -q * cost,
                reversal: false,
            },
        )
    }

    fn reverse_receipt(
        state: CostState,
        q: Decimal,
        cost: Decimal,
    ) -> (CostState, Option<(Decimal, &'static str)>) {
        apply_step(
            state,
            CostStep {
                quantity: -q,
                value: -q * cost,
                reversal: true,
            },
        )
    }

    #[test]
    fn receipts_average_and_issues_keep_it() {
        let s = receive(CostState::default(), dec!(10), dec!(100));
        let s = receive(s, dec!(10), dec!(0));
        assert_eq!(s.average_cost, Some(dec!(50)));
        assert_eq!(s.value, dec!(1000));
        let (s, adj) = issue(s, dec!(5));
        assert_eq!(adj, None);
        assert_eq!(
            (s.quantity, s.value, s.average_cost),
            (dec!(15), dec!(750), Some(dec!(50)))
        );
    }

    /// ADR 0123 decision 4, first example: nothing left, the value left over goes.
    #[test]
    fn reversal_with_nothing_left_takes_the_value_out() {
        let s = receive(CostState::default(), dec!(1), dec!(100));
        let s = receive(s, dec!(1), dec!(0));
        assert_eq!(s.average_cost, Some(dec!(50)));
        let (s, _) = issue(s, dec!(1));
        let (s, adj) = reverse_receipt(s, dec!(1), dec!(0));
        assert_eq!(adj, Some((dec!(-50), "reversal")));
        assert_eq!(
            (s.quantity, s.value, s.average_cost),
            (dec!(0), dec!(0), Some(dec!(50)))
        );
    }

    /// ADR 0123 decision 4, second example: a negative value is brought to quantity × average.
    #[test]
    fn reversal_never_leaves_a_negative_value() {
        let s = receive(CostState::default(), dec!(10), dec!(100));
        let s = receive(s, dec!(10), dec!(0));
        let (s, _) = issue(s, dec!(5));
        let (s, adj) = reverse_receipt(s, dec!(10), dec!(100));
        assert_eq!(adj, Some((dec!(500), "reversal")));
        assert_eq!(
            (s.quantity, s.value, s.average_cost),
            (dec!(5), dec!(250), Some(dec!(50)))
        );
    }

    #[test]
    fn rounding_residue_is_cleared_at_zero() {
        let s = receive(CostState::default(), dec!(1), dec!(1));
        let s = receive(s, dec!(2), dec!(0));
        assert_eq!(s.average_cost, Some(dec!(0.333333)));
        // Booked at 0.3333 each: 0.9999 goes out and 0.0001 is left over.
        let (s, adj) = issue(s, dec!(3));
        assert_eq!((s.quantity, s.value), (dec!(0), dec!(0)));
        assert_eq!(adj, Some((dec!(-0.0001), "rounding")));
        assert_eq!(s.average_cost, Some(dec!(0.333333)));
    }

    #[test]
    fn an_issue_rounded_up_leaves_no_negative_value() {
        // 3 units worth 0.0002: the average 0.000067 is booked at 0.0001 a unit, so issuing 2.5
        // takes out 0.00025 while 0.5 unit stays.
        let s = receive(CostState::default(), dec!(3), dec!(0));
        let s = CostState {
            value: dec!(0.0002),
            average_cost: Some(dec!(0.000067)),
            ..s
        };
        let (s, adj) = issue(s, dec!(2.5));
        assert_eq!(adj, Some((dec!(0.00005), "rounding")));
        assert_eq!(
            (s.quantity, s.value, s.average_cost),
            (dec!(0.5), dec!(0), Some(dec!(0.000067)))
        );
    }

    #[test]
    fn transfers_change_nothing() {
        let s = receive(CostState::default(), dec!(2), dec!(7));
        let (t, adj) = apply_step(
            s,
            CostStep {
                quantity: dec!(0),
                value: dec!(0),
                reversal: false,
            },
        );
        assert_eq!((t, adj), (s, None));
    }

    #[test]
    fn invoice_difference_splits_by_what_is_left() {
        // A first booking: the share for what is on hand goes to stock.
        assert_eq!(
            split_invoice_difference(dec!(4), dec!(10), dec!(20), dec!(0), dec!(20)),
            (dec!(8), dec!(12))
        );
        assert_eq!(
            split_invoice_difference(dec!(50), dec!(10), dec!(20), dec!(0), dec!(20)),
            (dec!(20), dec!(0))
        );
        // Withdrawn at once: what went to stock comes out of it again.
        assert_eq!(
            split_invoice_difference(dec!(4), dec!(10), dec!(0), dec!(8), dec!(-20)),
            (dec!(-8), dec!(-12))
        );
        // Withdrawn after the stock was issued and replenished: only what is still there comes
        // out, however much is on hand now.
        assert_eq!(
            split_invoice_difference(dec!(100), dec!(10), dec!(0), dec!(3), dec!(-20)),
            (dec!(-3), dec!(-17))
        );
    }

    #[test]
    fn a_booking_leaves_stock_with_the_moves_out() {
        // 20 booked on 10 units; 6 issued, 100 received, 2 issued of 106.
        let moves = [(2, dec!(-6)), (3, dec!(100)), (4, dec!(-2))];
        let left = still_in_stock(dec!(102), &[(1, dec!(20))], &moves);
        // 20 × 4/10 × 104/106
        assert_eq!(left, dec!(7.84615385));
        // A withdrawal booked after the moves takes out what was left: nothing remains.
        assert_eq!(
            still_in_stock(dec!(102), &[(1, dec!(20)), (5, dec!(-7.84615385))], &moves),
            dec!(0)
        );
        // Stock that ran out took everything along.
        assert_eq!(
            still_in_stock(dec!(5), &[(1, dec!(20))], &[(2, dec!(-10)), (3, dec!(5))]),
            dec!(0)
        );
        // Nothing moved: all of it is still there.
        assert_eq!(still_in_stock(dec!(10), &[(1, dec!(20))], &[]), dec!(20));
    }
}
