//! Posting stock moves to the general ledger (ADR 0129, phase L2). The module that moves the stock
//! calls [`post_moves`] in its own transaction with the moves it just made, so the moves and their
//! entry commit together or not at all. Nothing is posted while automatic posting is off.
//!
//! Each move changes the stock account of its product by its value in the company currency, and
//! the other side goes to the account of where the stock went or came from:
//!
//! | other side of the move                      | account                         |
//! |---------------------------------------------|---------------------------------|
//! | a customer (shipments, returns)             | `cost_of_goods_sold`            |
//! | a production order (components, its scrap, its output) | `work_in_progress` of the company |
//! | repair use                                  | `service_cost`                  |
//! | scrap                                       | `scrap`                         |
//! | counts, corrections, other receipts and consumption | `stock_adjustment`      |
//! | a supplier, for a goods receipt             | `goods_received_not_invoiced`   |
//!
//! Transfers between locations of the company post nothing. A reversal takes the account of the
//! move it reverses, so it posts the opposite. A cost adjustment a move needed (a reversal that
//! restores the average, the rounding left when the stock reaches zero) goes to
//! `price_difference`. Values have 8 decimals and the ledger 2: each account is rounded, and the
//! cent that is left goes to `price_difference` too.

use std::collections::BTreeMap;

use rust_decimal::{Decimal, RoundingStrategy};
use sqlx::{FromRow, PgConnection};
use tradocraft_accounting as accounting;
use tradocraft_accounting::{LineInput, NewEntry, ProductRef, Source};
use tradocraft_core::{AppResult, CurrentUser};
use uuid::Uuid;

/// Source kind of the entry of a move posted on its own (a manual receipt, issue or correction,
/// or a reversal).
pub const STOCK_MOVE_SOURCE: &str = "stock_move";

/// The entry the moves post to.
pub struct MovesEntry<'a> {
    pub source_kind: &'a str,
    pub source_id: Uuid,
    /// The document number, or a short description.
    pub reference: String,
    pub memo: String,
    /// For a production order: the labour it added to the cost of its output. Work in progress is
    /// then cleared: the output was valued at its components plus this labour, which is credited
    /// to `production_labour`.
    pub labour: Option<Decimal>,
}

#[derive(FromRow)]
struct MoveRow {
    product_id: Uuid,
    product_code: String,
    family_id: Option<Uuid>,
    value: Option<Decimal>,
    from_kind: String,
    to_kind: String,
    /// Of the move, or of the move it reverses.
    reference_type: Option<String>,
    reason: String,
}

#[derive(FromRow)]
struct AdjustmentRow {
    product_id: Uuid,
    product_code: String,
    family_id: Option<Uuid>,
    amount: Decimal,
}

/// A value in the company currency, rounded to the cent as the ledger keeps it.
fn money(value: Decimal) -> Decimal {
    value.round_dp_with_strategy(2, RoundingStrategy::MidpointAwayFromZero)
}

/// The posting role of the other side of a move, and whether it is the company's account (not
/// one per product). `None` for a move between locations of the company.
pub(crate) fn counter_role(
    virtual_kind: &str,
    reference_type: Option<&str>,
    reason: &str,
) -> Option<(&'static str, bool)> {
    let production = reference_type == Some("production_order");
    Some(match virtual_kind {
        "customer" => ("cost_of_goods_sold", false),
        "supplier" if reference_type == Some("goods_receipt") => {
            ("goods_received_not_invoiced", false)
        }
        "production_consumption" | "production_output" | "scrap" if production => {
            ("work_in_progress", true)
        }
        "production_consumption" if reason == "repair_use" => ("service_cost", false),
        "scrap" => ("scrap", false),
        "supplier" | "production_consumption" | "production_output" | "adjustment" => {
            ("stock_adjustment", false)
        }
        _ => return None,
    })
}

fn line(account_id: Uuid, label: &str, amount: Decimal) -> LineInput {
    LineInput {
        account_id,
        label: label.to_string(),
        debit: amount.max(Decimal::ZERO),
        credit: (-amount).max(Decimal::ZERO),
        currency: None,
        amount_currency: None,
        rate: None,
        partner_type: None,
        partner_id: None,
        tax_code: None,
        tax_tags: vec![],
        due_date: None,
        analytics: vec![],
    }
}

/// Posts `moves` (made in this transaction) as one entry in the stock journal. Does nothing while
/// automatic posting is off, or when the moves change no account (transfers, moves worth
/// nothing). Posting the same source again returns the entry it posted.
pub async fn post_moves(
    conn: &mut PgConnection,
    user: &CurrentUser,
    entry: MovesEntry<'_>,
    moves: &[Uuid],
) -> AppResult<()> {
    let company_id = user.company_id;
    if moves.is_empty() || !accounting::posting_active(&mut *conn, company_id).await? {
        return Ok(());
    }
    let rows: Vec<MoveRow> = sqlx::query_as(
        "SELECT m.product_id, p.code AS product_code, p.family_id, m.value,
                f.kind AS from_kind, t.kind AS to_kind,
                COALESCE(o.reference_type, m.reference_type) AS reference_type,
                COALESCE(o.reason, m.reason) AS reason
           FROM inventory.stock_moves m
           JOIN products.products p ON p.id = m.product_id
           JOIN inventory.locations f ON f.id = m.from_location_id
           JOIN inventory.locations t ON t.id = m.to_location_id
           LEFT JOIN inventory.stock_moves o ON o.id = m.reversed_of
          WHERE m.company_id = $1 AND m.id = ANY($2)
          ORDER BY m.seq",
    )
    .bind(company_id)
    .bind(moves)
    .fetch_all(&mut *conn)
    .await?;
    let mut amounts: BTreeMap<Uuid, Decimal> = BTreeMap::new();
    for r in &rows {
        let (stock_sign, virtual_kind) = match (r.from_kind.as_str(), r.to_kind.as_str()) {
            ("internal", "internal") => continue,
            ("internal", to) => (Decimal::NEGATIVE_ONE, to),
            (from, "internal") => (Decimal::ONE, from),
            _ => continue,
        };
        let Some((role, company_wide)) =
            counter_role(virtual_kind, r.reference_type.as_deref(), &r.reason)
        else {
            continue;
        };
        let value = r.value.unwrap_or_default() * stock_sign;
        if value.is_zero() {
            continue;
        }
        let product = ProductRef {
            id: r.product_id,
            family_id: r.family_id,
            code: &r.product_code,
        };
        let stock = accounting::account_for(&mut *conn, company_id, "stock", Some(product)).await?;
        let counter = accounting::account_for(
            &mut *conn,
            company_id,
            role,
            (!company_wide).then_some(product),
        )
        .await?;
        *amounts.entry(stock).or_default() += value;
        *amounts.entry(counter).or_default() -= value;
    }
    let adjustments: Vec<AdjustmentRow> = sqlx::query_as(
        "SELECT a.product_id, p.code AS product_code, p.family_id, a.amount
           FROM inventory.cost_adjustments a
           JOIN products.products p ON p.id = a.product_id
          WHERE a.company_id = $1 AND a.move_id = ANY($2)
            AND a.reason IN ('reversal', 'rounding')
          ORDER BY a.seq",
    )
    .bind(company_id)
    .bind(moves)
    .fetch_all(&mut *conn)
    .await?;
    for a in &adjustments {
        let product = ProductRef {
            id: a.product_id,
            family_id: a.family_id,
            code: &a.product_code,
        };
        let stock = accounting::account_for(&mut *conn, company_id, "stock", Some(product)).await?;
        let difference =
            accounting::account_for(&mut *conn, company_id, "price_difference", Some(product))
                .await?;
        *amounts.entry(stock).or_default() += a.amount;
        *amounts.entry(difference).or_default() -= a.amount;
    }
    if let Some(labour) = entry.labour {
        // The output went into stock at its components plus the labour: what is left on work in
        // progress is that labour, credited here, and the rounding of the output's unit cost, which
        // balances below on the price difference account.
        let wip = accounting::account_for(&mut *conn, company_id, "work_in_progress", None).await?;
        amounts.insert(wip, Decimal::ZERO);
        let labour = money(labour);
        if !labour.is_zero() {
            let account =
                accounting::account_for(&mut *conn, company_id, "production_labour", None).await?;
            *amounts.entry(account).or_default() -= labour;
        }
    }
    let mut lines: Vec<LineInput> = amounts
        .into_iter()
        .map(|(account, amount)| (account, money(amount)))
        .filter(|(_, amount)| !amount.is_zero())
        .map(|(account, amount)| line(account, &entry.reference, amount))
        .collect();
    let rest: Decimal = lines.iter().map(|l| l.debit - l.credit).sum();
    if !rest.is_zero() {
        let difference =
            accounting::account_for(&mut *conn, company_id, "price_difference", None).await?;
        match lines.iter_mut().find(|l| l.account_id == difference) {
            Some(l) => {
                let amount = l.debit - l.credit - rest;
                *l = line(difference, &entry.reference, amount);
            }
            None => lines.push(line(difference, &entry.reference, -rest)),
        }
        lines.retain(|l| !(l.debit.is_zero() && l.credit.is_zero()));
    }
    if lines.is_empty() {
        return Ok(());
    }
    let journal_id = accounting::journal_of_kind(&mut *conn, company_id, "stock").await?;
    accounting::post_entry(
        &mut *conn,
        user,
        NewEntry {
            journal_id,
            entry_date: tradocraft_core::today(),
            reference: entry.reference,
            memo: entry.memo,
            source: Some(Source {
                kind: entry.source_kind.into(),
                id: entry.source_id,
                purpose: String::new(),
            }),
            lines,
        },
    )
    .await?;
    Ok(())
}

/// Whether the move was posted to the ledger: an entry stands for it, or for the document it
/// belongs to, that was not
/// reversed by hand. A reversal posts only then, so it never posts the opposite of nothing, or
/// undoes what was undone already.
pub async fn move_was_posted(
    conn: &mut PgConnection,
    company_id: Uuid,
    move_id: Uuid,
) -> AppResult<bool> {
    Ok(sqlx::query_scalar(
        "SELECT EXISTS (
             SELECT 1 FROM inventory.stock_moves m
               JOIN accounting.journal_entries e
                 ON e.company_id = m.company_id AND e.status = 'posted'
                AND ((e.source_type = $3 AND e.source_id = m.id)
                     OR (e.source_type = m.reference_type AND e.source_id = m.reference_id))
                AND NOT EXISTS (SELECT 1 FROM accounting.journal_entries r WHERE r.reversed_of = e.id)
              WHERE m.company_id = $1 AND m.id = $2)",
    )
    .bind(company_id)
    .bind(move_id)
    .bind(STOCK_MOVE_SOURCE)
    .fetch_one(conn)
    .await?)
}

#[cfg(test)]
mod tests {
    use super::counter_role;

    #[test]
    fn the_other_side_of_a_move_decides_the_account() {
        assert_eq!(
            counter_role("customer", Some("delivery_note"), "shipment"),
            Some(("cost_of_goods_sold", false))
        );
        assert_eq!(
            counter_role("supplier", Some("goods_receipt"), "purchase"),
            Some(("goods_received_not_invoiced", false))
        );
        assert_eq!(
            counter_role("supplier", None, "purchase"),
            Some(("stock_adjustment", false))
        );
        for kind in ["production_consumption", "production_output", "scrap"] {
            assert_eq!(
                counter_role(kind, Some("production_order"), "consumption"),
                Some(("work_in_progress", true))
            );
        }
        assert_eq!(
            counter_role("production_consumption", None, "repair_use"),
            Some(("service_cost", false))
        );
        assert_eq!(counter_role("scrap", None, "scrap"), Some(("scrap", false)));
        assert_eq!(
            counter_role("adjustment", Some("stock_count"), "count"),
            Some(("stock_adjustment", false))
        );
        assert_eq!(counter_role("transit", None, "transfer"), None);
    }
}
