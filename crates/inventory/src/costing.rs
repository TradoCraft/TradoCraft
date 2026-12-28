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

/// The largest value, quantity on hand and average cost the projection and the ledger can hold
/// (`numeric(28,8)`, `numeric(20,4)` and `numeric(20,6)`): 20, 16 and 14 integer digits.
fn limit(digits: u32) -> Decimal {
    Decimal::from_i128_with_scale(10_i128.pow(digits), 0)
}

/// The value of `quantity` at `cost` and `rate`, rounded; a 422 when it cannot be stored.
pub(crate) fn move_value(quantity: Decimal, cost: Decimal, rate: Decimal) -> AppResult<Decimal> {
    quantity
        .checked_mul(cost)
        .and_then(|v| v.checked_mul(rate))
        .map(round_value)
        .filter(|v| v.abs() < limit(20))
        .ok_or_else(|| {
            AppError::Validation(
                "the value of the move is too large: at most 20 integer digits in the company currency"
                    .into(),
            )
        })
}

/// Refuses a projection that the columns cannot hold, so the caller gets a 422 instead of a
/// database error.
pub(crate) fn check_capacity(state: &CostState) -> AppResult<()> {
    if state.value.abs() >= limit(20)
        || state.quantity.abs() >= limit(16)
        || state.average_cost.is_some_and(|a| a >= limit(14))
    {
        return Err(AppError::Validation(
            "the stock value of the product would be too large to store: at most 20 integer digits, \
             16 for the quantity on hand and 14 for the average cost"
                .into(),
        ));
    }
    Ok(())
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
                // Saturates instead of overflowing; `check_capacity` then refuses the result.
                Some(avg) => round_value(quantity.saturating_mul(avg)),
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
/// returns it. Every path that changes stock takes this lock first, before it locks a serial unit
/// or any balance of the product, so they never deadlock. Taking it again in the same
/// transaction is free.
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

pub use tradocraft_core::exchange_rates::{company_currency, rate_on};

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

/// A change of the stock of a product since some point of the ledger: the quantity it moved
/// into (positive) or out of (negative) the company's stock (in transit included), and the move it reverses, if any.
#[derive(Debug, Clone, Copy, PartialEq, Eq, FromRow)]
pub(crate) struct StockChange {
    pub seq: i64,
    pub id: Uuid,
    pub delta: Decimal,
    pub reversed_of: Option<Uuid>,
}

/// Reference type of the revaluations of a supplier invoice line whose price differs from its order.
pub const INVOICE_LINE: &str = "supplier_invoice_line";
/// Reference type of the revaluations of a goods receipt line that landed costs were spread over.
pub const LANDED_COST_LINE: &str = "landed_cost_line";

/// Revalues stock for a supplier invoice price (ADR 0123 decision 4), or for landed costs (ADR
/// 0148): `reason` is the one of the cost adjustment. `difference` is what the
/// invoice line should now add in total, in the company currency, for the `invoiced` units of
/// its order line: the price difference while the invoice is approved, zero once that is
/// withdrawn. What earlier calls booked for this reference is subtracted, so the change is booked
/// once and a repeated call is a no-op.
///
/// The new total is split by what is left of the order line's goods: `receipts` are the receipt
/// documents `(reference type, id, units)` that brought the `received` units of the line into
/// stock. Under average cost every move out of stock since a receipt took the same share of it
/// as of the stock, and a reversal brings that share back. Of the units still in stock, the line
/// claims its part (`invoiced / received`), so separate invoices for one order line share them in
/// proportion and in any order. The share for the units still in stock changes the value and so
/// the average; the rest is kept as the price difference (posted to the price difference account
/// once the accounting ledger is active). Earlier bookings are taken out only as far as they are
/// still in stock, and a reduction never takes the stock value below zero: what it cannot take
/// out is price difference too.
#[allow(clippy::too_many_arguments)]
pub async fn revalue_for_invoice(
    conn: &mut PgConnection,
    company_id: Uuid,
    user_id: Uuid,
    product_id: Uuid,
    receipts: &[(&str, Uuid, Decimal)],
    received: Decimal,
    invoiced: Decimal,
    difference: Decimal,
    reason: &'static str,
    reference: (&str, Uuid),
) -> AppResult<()> {
    let state = lock_product_cost(&mut *conn, company_id, product_id).await?;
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
        return Ok(());
    }
    // Where each receipt entered the ledger: its first move of the product.
    let mut arrivals: Vec<(i64, Decimal)> = Vec::with_capacity(receipts.len());
    for (kind, id, units) in receipts {
        let seq: Option<i64> = sqlx::query_scalar(
            "SELECT min(seq) FROM inventory.stock_moves
              WHERE company_id = $1 AND product_id = $2 AND reference_type = $3 AND reference_id = $4",
        )
        .bind(company_id)
        .bind(product_id)
        .bind(*kind)
        .bind(*id)
        .fetch_one(&mut *conn)
        .await?;
        if let Some(seq) = seq {
            arrivals.push((seq, *units));
        }
    }
    let bookings_in: Vec<(i64, Decimal)> = bookings.iter().map(|b| (b.0, b.1)).collect();
    let since = arrivals.iter().chain(bookings_in.iter()).map(|p| p.0).min();
    let moves: Vec<StockChange> = match since {
        None => Vec::new(),
        Some(since) => {
            sqlx::query_as(
                "SELECT m.seq, m.id,
                        CASE WHEN tl.kind IN ('internal', 'transit') THEN m.quantity ELSE 0 END
                      - CASE WHEN fl.kind IN ('internal', 'transit') THEN m.quantity ELSE 0 END AS delta,
                        m.reversed_of
                   FROM inventory.stock_moves m
                   JOIN inventory.locations fl ON fl.id = m.from_location_id AND fl.company_id = m.company_id
                   JOIN inventory.locations tl ON tl.id = m.to_location_id AND tl.company_id = m.company_id
                  WHERE m.company_id = $1 AND m.product_id = $2 AND m.seq > $3
                  ORDER BY m.seq",
            )
            .bind(company_id)
            .bind(product_id)
            .bind(since)
            .fetch_all(&mut *conn)
            .await?
        }
    };
    let left = still_in_stock_exact(state.quantity, &arrivals, &moves);
    let on_hand = if received > Decimal::ZERO {
        left * invoiced.max(Decimal::ZERO) / received
    } else {
        Decimal::ZERO
    };
    let represented = still_in_stock(state.quantity, &bookings_in, &moves);
    let (mut in_stock, _) =
        split_invoice_difference(on_hand, invoiced, difference, represented, change);
    // A reduction takes out at most the value there is.
    if state.value + in_stock < Decimal::ZERO {
        in_stock = -state.value.max(Decimal::ZERO);
    }
    let issued = round_value(change - in_stock);
    let mut next = state;
    next.value = round_value(state.value + in_stock);
    if next.quantity > Decimal::ZERO {
        next.average_cost = Some(round_average(next.value / next.quantity).max(Decimal::ZERO));
    }
    check_capacity(&next)?;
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
            reason,
            reference: Some(reference),
            user_id: Some(user_id),
        },
    )
    .await
}

/// The highest `seq` of the revaluations booked for the lines `lines` of the reference type `kind`
/// (0 when there are none), to tell the revaluations a later call books apart.
pub async fn last_revaluation(
    conn: &mut PgConnection,
    company_id: Uuid,
    kind: &str,
    lines: &[Uuid],
) -> AppResult<i64> {
    Ok(sqlx::query_scalar(
        "SELECT COALESCE(MAX(seq), 0) FROM inventory.cost_adjustments
          WHERE company_id = $1 AND reference_type = $2 AND reference_id = ANY($3)",
    )
    .bind(company_id)
    .bind(kind)
    .bind(lines)
    .fetch_one(conn)
    .await?)
}

/// The revaluations booked for the lines `lines` of the reference type `kind` after `after` (a
/// `seq`), per product: `(product, added to the stock value, price difference)`, in the company currency.
pub async fn revaluations(
    conn: &mut PgConnection,
    company_id: Uuid,
    kind: &str,
    lines: &[Uuid],
    after: i64,
) -> AppResult<Vec<(Uuid, Decimal, Decimal)>> {
    Ok(sqlx::query_as(
        "SELECT product_id, SUM(amount), SUM(price_difference) FROM inventory.cost_adjustments
          WHERE company_id = $1 AND reference_type = $2 AND reference_id = ANY($3) AND seq > $4
          GROUP BY product_id ORDER BY product_id",
    )
    .bind(company_id)
    .bind(kind)
    .bind(lines)
    .bind(after)
    .fetch_all(conn)
    .await?)
}

/// How much of earlier additions `(seq, amount)` is still in stock, given the quantity on hand now
/// and the stock changes since the first of them. Under average cost a move out of stock takes
/// the same share of every part of the stock as of the quantity, and nothing is left once the
/// stock reaches zero; a move into stock takes none. A reversal keeps the average, so it scales
/// every part with the quantity; into an empty stock it brings back units at the average the
/// stock had before it emptied, so each part comes back with the share it had of that stock.
/// `amount` can be a value or a quantity; the result is rounded as a value.
pub(crate) fn still_in_stock(
    now: Decimal,
    additions: &[(i64, Decimal)],
    moves: &[StockChange],
) -> Decimal {
    round_value(still_in_stock_exact(now, additions, moves))
}

/// [`still_in_stock`] without the final rounding, for a quantity that is multiplied further.
fn still_in_stock_exact(
    now: Decimal,
    additions: &[(i64, Decimal)],
    moves: &[StockChange],
) -> Decimal {
    let mut total = Decimal::ZERO;
    for (seq, amount) in additions {
        let later: Vec<&StockChange> = moves.iter().filter(|m| m.seq > *seq).collect();
        let mut quantity = now - later.iter().map(|m| m.delta).sum::<Decimal>();
        let mut share = Decimal::ONE;
        // The share and quantity just before the stock last ran out: the restored units carry
        // that stock's average.
        let mut emptied: Option<(Decimal, Decimal)> = None;
        for m in later {
            let delta = m.delta;
            if delta < Decimal::ZERO {
                if quantity <= Decimal::ZERO || quantity + delta <= Decimal::ZERO {
                    if quantity > Decimal::ZERO {
                        emptied = Some((share, quantity));
                    }
                    share = Decimal::ZERO;
                } else {
                    share = (share * (quantity + delta) / quantity).round_dp(12);
                }
            } else if delta > Decimal::ZERO && m.reversed_of.is_some() {
                share = if quantity > Decimal::ZERO {
                    (share * (quantity + delta) / quantity).round_dp(12)
                } else if let Some((before, held)) = emptied {
                    (before * delta / held).round_dp(12)
                } else {
                    share
                };
            } else if delta > Decimal::ZERO && quantity <= Decimal::ZERO {
                // A new arrival into an empty stock sets a new average.
                emptied = None;
            }
            quantity += delta;
        }
        total += amount * share;
    }
    total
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

/// The value side of the ledger per product: quantity at internal locations and in transit, and the value of the
/// moves plus the cost adjustments. `$1` company, `$2` cut-off time (NULL: all).
const COST_SUMS: &str = "SELECT product_id, sum(q) AS quantity, sum(v) AS value FROM (
        SELECT m.product_id,
               CASE WHEN tl.kind IN ('internal', 'transit') THEN m.quantity ELSE 0 END
             - CASE WHEN fl.kind IN ('internal', 'transit') THEN m.quantity ELSE 0 END AS q,
               CASE WHEN tl.kind IN ('internal', 'transit') AND fl.kind NOT IN ('internal', 'transit') THEN COALESCE(m.value, 0)
                    WHEN fl.kind IN ('internal', 'transit') AND tl.kind NOT IN ('internal', 'transit') THEN -COALESCE(m.value, 0)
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

/// The value of the stock, what is on its way between warehouses included, at the end of `at` (UTC), from the ledger: every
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

/// Something that changed the value of the stock of a product: goods that came into the stock, a
/// reversal, or an invoice price or landed costs booked later.
#[derive(Debug, Clone, Serialize, FromRow, ToSchema)]
pub struct CostChange {
    /// Position in the ledger; newest first by this number.
    pub seq: i64,
    pub occurred_at: chrono::DateTime<chrono::Utc>,
    /// The reason of the stock move, or `opening`, `invoice_price` or `landed_cost`.
    pub reason: String,
    /// What came into the stock (negative: what left it again); zero when only the value changed.
    #[schema(value_type = String)]
    pub quantity: Decimal,
    /// What was added to the stock value, in the company currency.
    #[schema(value_type = String)]
    pub amount: Decimal,
    /// The part of an invoice price or landed cost for goods that had left the stock already.
    #[schema(value_type = String)]
    pub price_difference: Decimal,
    /// The average cost before; empty without stock.
    #[schema(value_type = Option<String>)]
    pub average_before: Option<Decimal>,
    /// The average cost after; empty without stock.
    #[schema(value_type = Option<String>)]
    pub average_after: Option<Decimal>,
    /// The document behind it: `purchase_order` (with `purchasing.read`) or `supplier_invoice`
    /// (with `finance.read`).
    pub document_type: Option<String>,
    pub document_id: Option<Uuid>,
    /// The number of the goods receipt or of the supplier invoice.
    pub document_number: Option<String>,
    pub note: String,
    pub created_by_name: Option<String>,
}

/// The ledger of stock value of one product with the average cost around every entry. The
/// adjustments of a move belong to that move, and what one booking of an invoice added for several
/// receipts is one entry. Goods that leave the stock count in the averages, but are not shown: they
/// leave at the average cost. `$1` company, `$2` product.
const COST_CHANGES: &str = "WITH ledger AS (
        SELECT m.seq, 'm' || m.id AS entry, true AS is_move, m.occurred_at, m.reason,
               CASE WHEN tl.kind IN ('internal', 'transit') THEN m.quantity ELSE -m.quantity END AS quantity,
               CASE WHEN tl.kind IN ('internal', 'transit') THEN COALESCE(m.value, 0) ELSE -COALESCE(m.value, 0) END AS amount,
               0::numeric AS price_difference,
               tl.kind IN ('internal', 'transit') OR m.reversed_of IS NOT NULL AS shown,
               gr.id AS receipt_id, NULL::uuid AS invoice_id, m.note, m.created_by
        FROM inventory.stock_moves m
        JOIN inventory.locations fl ON fl.id = m.from_location_id
        JOIN inventory.locations tl ON tl.id = m.to_location_id
        LEFT JOIN purchasing.goods_receipts gr
          ON m.reference_type = 'goods_receipt' AND gr.id = m.reference_id AND gr.company_id = m.company_id
        WHERE m.company_id = $1 AND m.product_id = $2
          AND (tl.kind IN ('internal', 'transit')) <> (fl.kind IN ('internal', 'transit'))
        UNION ALL
        SELECT a.seq,
               COALESCE('m' || a.move_id, concat_ws('/', a.reason, si.id, a.created_at)),
               false, a.created_at, a.reason, 0, a.amount, a.price_difference, a.move_id IS NULL,
               NULL, si.id, '', a.created_by
        FROM inventory.cost_adjustments a
        LEFT JOIN finance.landed_cost_lines ll
          ON a.reference_type = 'landed_cost_line' AND ll.id = a.reference_id AND ll.company_id = a.company_id
        LEFT JOIN finance.landed_costs lc ON lc.id = ll.landed_cost_id
        LEFT JOIN finance.supplier_invoice_lines sl
          ON a.reference_type = 'supplier_invoice_line' AND sl.id = a.reference_id
        LEFT JOIN finance.supplier_invoices si
          ON si.id = COALESCE(lc.invoice_id, sl.invoice_id) AND si.company_id = a.company_id
        WHERE a.company_id = $1 AND a.product_id = $2
     ), entries AS (
        SELECT min(seq) AS seq, bool_or(shown) AS shown,
               (array_agg(occurred_at ORDER BY is_move DESC, seq))[1] AS occurred_at,
               (array_agg(reason ORDER BY is_move DESC, seq))[1] AS reason,
               (array_agg(receipt_id ORDER BY is_move DESC, seq))[1] AS receipt_id,
               (array_agg(invoice_id ORDER BY is_move DESC, seq))[1] AS invoice_id,
               (array_agg(note ORDER BY is_move DESC, seq))[1] AS note,
               (array_agg(created_by ORDER BY is_move DESC, seq))[1] AS created_by,
               sum(quantity) AS quantity, sum(amount) AS amount, sum(price_difference) AS price_difference
        FROM ledger GROUP BY entry
     ), running AS (
        SELECT e.*, sum(quantity) OVER w AS quantity_after, sum(amount) OVER w AS value_after
        FROM entries e WINDOW w AS (ORDER BY seq)
     )";

/// What changed the value of the stock of a product, newest first, and how many there are.
pub async fn cost_changes(
    conn: &mut PgConnection,
    company_id: Uuid,
    product_id: Uuid,
    limit: i64,
    offset: i64,
) -> AppResult<(Vec<CostChange>, i64)> {
    let items = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{COST_CHANGES}
         SELECT r.seq, r.occurred_at, r.reason, r.quantity, round(r.amount, 4) AS amount,
                round(r.price_difference, 4) AS price_difference,
                CASE WHEN r.quantity_after - r.quantity > 0
                     THEN round((r.value_after - r.amount) / (r.quantity_after - r.quantity), 4) END AS average_before,
                CASE WHEN r.quantity_after > 0 THEN round(r.value_after / r.quantity_after, 4) END AS average_after,
                CASE WHEN gr.id IS NOT NULL THEN 'purchase_order'
                     WHEN si.id IS NOT NULL THEN 'supplier_invoice' END AS document_type,
                COALESCE(gr.purchase_order_id, si.id) AS document_id,
                COALESCE(gr.number, si.invoice_number) AS document_number,
                r.note, u.display_name AS created_by_name
         FROM running r
         LEFT JOIN purchasing.goods_receipts gr ON gr.id = r.receipt_id
         LEFT JOIN finance.supplier_invoices si ON si.id = r.invoice_id
         LEFT JOIN core.users u ON u.id = r.created_by
         WHERE r.shown ORDER BY r.seq DESC LIMIT $3 OFFSET $4"
    )))
    .bind(company_id)
    .bind(product_id)
    .bind(limit)
    .bind(offset)
    .fetch_all(&mut *conn)
    .await?;
    let total = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "{COST_CHANGES} SELECT count(*) FROM running WHERE shown"
    )))
    .bind(company_id)
    .bind(product_id)
    .fetch_one(conn)
    .await?;
    Ok((items, total))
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

    fn change(seq: i64, delta: Decimal) -> StockChange {
        StockChange {
            seq,
            id: Uuid::from_u128(seq as u128),
            delta,
            reversed_of: None,
        }
    }

    fn reversal(seq: i64, delta: Decimal, of: i64) -> StockChange {
        StockChange {
            reversed_of: Some(Uuid::from_u128(of as u128)),
            ..change(seq, delta)
        }
    }

    #[test]
    fn a_booking_leaves_stock_with_the_moves_out() {
        // 20 booked on 10 units; 6 issued, 100 received, 2 issued of 104.
        let moves = [
            change(2, dec!(-6)),
            change(3, dec!(100)),
            change(4, dec!(-2)),
        ];
        let left = still_in_stock(dec!(102), &[(1, dec!(20))], &moves);
        // 20 × 4/10 × 102/104
        assert_eq!(left, dec!(7.84615385));
        // A withdrawal booked after the moves takes out what was left: nothing remains.
        assert_eq!(
            still_in_stock(dec!(102), &[(1, dec!(20)), (5, dec!(-7.84615385))], &moves),
            dec!(0)
        );
        // Stock that ran out took everything along.
        assert_eq!(
            still_in_stock(
                dec!(5),
                &[(1, dec!(20))],
                &[change(2, dec!(-10)), change(3, dec!(5))]
            ),
            dec!(0)
        );
        // Nothing moved: all of it is still there.
        assert_eq!(still_in_stock(dec!(10), &[(1, dec!(20))], &[]), dec!(20));
    }

    #[test]
    fn a_reversed_issue_brings_its_share_back() {
        // 10 booked on 10 units; all 10 issued, then the issue reversed.
        assert_eq!(
            still_in_stock(
                dec!(10),
                &[(1, dec!(10))],
                &[change(2, dec!(-10)), reversal(3, dec!(10), 2)]
            ),
            dec!(10)
        );
        // 4 of 10 issued, 6 received, then the issue reversed: the average is kept, so the
        // booking grows with the quantity, 10 × 6/10 × 16/12.
        assert_eq!(
            still_in_stock(
                dec!(16),
                &[(1, dec!(10))],
                &[
                    change(2, dec!(-4)),
                    change(3, dec!(6)),
                    reversal(4, dec!(4), 2)
                ]
            ),
            dec!(8)
        );
        // A receipt reversed after the booking takes its share like an issue.
        assert_eq!(
            still_in_stock(
                dec!(5),
                &[(1, dec!(10))],
                &[change(2, dec!(5)), reversal(3, dec!(-10), 0)]
            ),
            dec!(3.33333333)
        );
    }
}
