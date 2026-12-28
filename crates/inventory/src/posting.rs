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
//! | an opening balance (import)                | `opening_balance` of the company |
//! | a supplier, for a goods receipt             | `goods_received_not_invoiced`   |
//!
//! Transfers between locations of the company post nothing, also through `transit`. A reversal takes the account of the
//! move it reverses, so it posts the opposite. A cost adjustment a move needed (a reversal that
//! restores the average, the rounding left when the stock reaches zero) goes to
//! `price_difference`. Values have 8 decimals and the ledger 2: each account is rounded, and the
//! cent that is left goes to `price_difference` too.

use std::collections::BTreeMap;

use chrono::NaiveDate;
use rust_decimal::{Decimal, RoundingStrategy};
use sqlx::{FromRow, PgConnection};
use tradocraft_accounting as accounting;
use tradocraft_accounting::{LineInput, NewEntry, ProductRef, Source};
use tradocraft_core::{AppError, AppResult, CurrentUser};
use uuid::Uuid;

/// Source kind of the entry of a move posted on its own (a manual receipt, issue or correction,
/// or a reversal).
pub const STOCK_MOVE_SOURCE: &str = "stock_move";

/// Reason of the moves of the stock opening balance imports.
pub const OPENING_BALANCE: &str = "opening_balance";

/// Source kind of the entry of the opening values of the average cost: what the stock on hand was
/// worth when the stock was first valued (inventory.cost_adjustments, reason `opening`).
pub const OPENING_VALUE_SOURCE: &str = "stock_opening_value";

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
    /// The day of the moves: today when they are made, the day of the last one in the backfill.
    pub entry_date: NaiveDate,
}

#[derive(FromRow)]
struct MoveRow {
    id: Uuid,
    product_id: Uuid,
    product_code: String,
    family_id: Option<Uuid>,
    value: Option<Decimal>,
    from_kind: String,
    to_kind: String,
    /// Of the move, or of the move it reverses.
    reference_type: Option<String>,
    reason: String,
    /// For a reversal: the accounts the move it reverses was posted to.
    original_stock: Option<Uuid>,
    original_counter: Option<Uuid>,
    original_partner_type: Option<String>,
    original_partner_id: Option<Uuid>,
    /// A reversal of a goods receipt move posted before the accounts of each move were kept, in a
    /// receipt entry that debited several stock accounts: which one was its own is not known.
    unknown_original: bool,
}

#[derive(FromRow)]
struct AdjustmentRow {
    product_id: Uuid,
    product_code: String,
    family_id: Option<Uuid>,
    amount: Decimal,
    /// For the adjustment of a reversal: the stock account the reversed move was posted to.
    original_stock: Option<Uuid>,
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
        "adjustment" if reason == OPENING_BALANCE => ("opening_balance", true),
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

/// A partner on a line: (type, id).
type Partner = Option<(String, Uuid)>;

/// The accounts a move was posted to: (move, stock account, other account, partner on the other
/// account). A reversal posts back to them, even when a mapping changed in between.
pub type MoveAccounts = (Uuid, Uuid, Uuid, Partner);

/// Records the accounts `moves` were posted to (inventory.move_postings). A move recorded before
/// keeps its accounts.
pub async fn record_move_accounts(
    conn: &mut PgConnection,
    company_id: Uuid,
    moves: &[MoveAccounts],
) -> AppResult<()> {
    for (move_id, stock, counter, partner) in moves {
        sqlx::query(
            "INSERT INTO inventory.move_postings
                 (move_id, company_id, stock_account_id, counter_account_id, partner_type, partner_id)
             VALUES ($1, $2, $3, $4, $5, $6) ON CONFLICT (move_id) DO NOTHING",
        )
        .bind(move_id)
        .bind(company_id)
        .bind(stock)
        .bind(counter)
        .bind(partner.as_ref().map(|p| p.0.as_str()))
        .bind(partner.as_ref().map(|p| p.1))
        .execute(&mut *conn)
        .await?;
    }
    Ok(())
}

/// `text` cut to `max` characters, for a generated reference or memo the ledger limits.
fn bounded(text: String, max: usize) -> String {
    if text.chars().count() <= max {
        text
    } else {
        text.chars().take(max).collect()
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
        "SELECT m.id, m.product_id, p.code AS product_code, p.family_id, m.value,
                f.kind AS from_kind, t.kind AS to_kind,
                COALESCE(o.reference_type, m.reference_type) AS reference_type,
                COALESCE(o.reason, m.reason) AS reason,
                mp.stock_account_id AS original_stock, mp.counter_account_id AS original_counter,
                mp.partner_type AS original_partner_type, mp.partner_id AS original_partner_id,
                COALESCE(m.reversed_of IS NOT NULL AND mp.move_id IS NULL
                   AND o.reference_type = 'goods_receipt'
                   AND (SELECT count(*) FROM accounting.journal_lines l
                          JOIN accounting.journal_entries e ON e.id = l.entry_id
                         WHERE e.company_id = m.company_id AND e.source_type = 'goods_receipt'
                           AND e.source_id = o.reference_id AND e.status = 'posted'
                           AND e.reversed_of IS NULL AND l.debit > 0) > 1, false) AS unknown_original
           FROM inventory.stock_moves m
           JOIN products.products p ON p.id = m.product_id
           JOIN inventory.locations f ON f.id = m.from_location_id
           JOIN inventory.locations t ON t.id = m.to_location_id
           LEFT JOIN inventory.stock_moves o ON o.id = m.reversed_of
           LEFT JOIN inventory.move_postings mp
                  ON mp.move_id = m.reversed_of AND mp.company_id = m.company_id
          WHERE m.company_id = $1 AND m.id = ANY($2)
          ORDER BY m.seq",
    )
    .bind(company_id)
    .bind(moves)
    .fetch_all(&mut *conn)
    .await?;
    let mut amounts: BTreeMap<(Uuid, Partner), Decimal> = BTreeMap::new();
    let mut posted: Vec<MoveAccounts> = Vec::new();
    // What the moves put on work in progress, which a production order clears.
    let mut on_wip = Decimal::ZERO;
    for r in &rows {
        let (stock_sign, virtual_kind) = match (r.from_kind.as_str(), r.to_kind.as_str()) {
            // Stock on its way between two warehouses is still in the stock account.
            ("internal" | "transit", "internal" | "transit") => continue,
            ("internal" | "transit", to) => (Decimal::NEGATIVE_ONE, to),
            (from, "internal" | "transit") => (Decimal::ONE, from),
            _ => continue,
        };
        let Some((role, company_wide)) =
            counter_role(virtual_kind, r.reference_type.as_deref(), &r.reason)
        else {
            continue;
        };
        let value = r.value.unwrap_or_default() * stock_sign;
        if r.unknown_original {
            return Err(AppError::Validation(format!(
                "{}: the goods receipt of this move was posted to several stock accounts before the \
                 accounts of each move were kept, so its reversal cannot tell which one to credit; \
                 turn automatic posting off for the reversal and post its entry by hand",
                r.product_code
            )));
        }
        let (stock, counter, partner) = match (r.original_stock, r.original_counter) {
            // A reversal goes back to the accounts the move it reverses was posted to.
            (Some(stock), Some(counter)) => (
                stock,
                counter,
                r.original_partner_type.clone().zip(r.original_partner_id),
            ),
            _ => {
                let product = ProductRef {
                    id: r.product_id,
                    family_id: r.family_id,
                    code: &r.product_code,
                };
                let stock =
                    accounting::account_for(&mut *conn, company_id, "stock", Some(product)).await?;
                let counter = accounting::account_for(
                    &mut *conn,
                    company_id,
                    role,
                    (!company_wide).then_some(product),
                )
                .await?;
                (stock, counter, None)
            }
        };
        // A move worth nothing still keeps its accounts: the adjustment of its reversal uses them.
        posted.push((r.id, stock, counter, partner.clone()));
        if value.is_zero() {
            continue;
        }
        if role == "work_in_progress" {
            on_wip -= value;
        }
        *amounts.entry((stock, None)).or_default() += value;
        *amounts.entry((counter, partner)).or_default() -= value;
    }
    let adjustments: Vec<AdjustmentRow> = sqlx::query_as(
        "SELECT a.product_id, p.code AS product_code, p.family_id, a.amount,
                mp.stock_account_id AS original_stock
           FROM inventory.cost_adjustments a
           JOIN products.products p ON p.id = a.product_id
           JOIN inventory.stock_moves m ON m.id = a.move_id
           LEFT JOIN inventory.move_postings mp
                  ON mp.move_id = m.reversed_of AND mp.company_id = m.company_id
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
        let stock = match a.original_stock {
            Some(stock) => stock,
            None => accounting::account_for(&mut *conn, company_id, "stock", Some(product)).await?,
        };
        let difference =
            accounting::account_for(&mut *conn, company_id, "price_difference", Some(product))
                .await?;
        *amounts.entry((stock, None)).or_default() += a.amount;
        *amounts.entry((difference, None)).or_default() -= a.amount;
    }
    if let Some(labour) = entry.labour {
        // The output went into stock at its components plus the labour: what the moves left on
        // work in progress is that labour, credited here, and the rounding of the output's unit
        // cost, which balances below on the price difference account. Only what the moves put
        // there is cleared, also when stock and work in progress share an account.
        let wip = accounting::account_for(&mut *conn, company_id, "work_in_progress", None).await?;
        *amounts.entry((wip, None)).or_default() -= on_wip;
        let labour = money(labour);
        if !labour.is_zero() {
            let account =
                accounting::account_for(&mut *conn, company_id, "production_labour", None).await?;
            *amounts.entry((account, None)).or_default() -= labour;
        }
    }
    let reference = bounded(entry.reference, 200);
    let mut lines: Vec<LineInput> = amounts
        .into_iter()
        .map(|(key, amount)| (key, money(amount)))
        .filter(|(_, amount)| !amount.is_zero())
        .map(|((account, partner), amount)| {
            let mut l = line(account, &reference, amount);
            if let Some((kind, id)) = partner {
                l.partner_type = Some(kind);
                l.partner_id = Some(id);
            }
            l
        })
        .collect();
    let rest: Decimal = lines.iter().map(|l| l.debit - l.credit).sum();
    if !rest.is_zero() {
        let difference =
            accounting::account_for(&mut *conn, company_id, "price_difference", None).await?;
        match lines
            .iter_mut()
            .find(|l| l.account_id == difference && l.partner_id.is_none())
        {
            Some(l) => {
                let amount = l.debit - l.credit - rest;
                *l = line(difference, &reference, amount);
            }
            None => lines.push(line(difference, &reference, -rest)),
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
            entry_date: entry.entry_date,
            reference,
            memo: bounded(entry.memo, 2000),
            source: Some(Source {
                kind: entry.source_kind.into(),
                id: entry.source_id,
                purpose: String::new(),
            }),
            lines,
        },
    )
    .await?;
    record_move_accounts(conn, company_id, &posted).await
}

/// The entry the move was posted in, for it or for the document it belongs to, if it stands (not
/// reversed by hand). The entry is locked for the rest of the transaction, as a reversal by hand
/// locks it, so the two cannot both take it back. A reversal posts only when there is one, so it
/// never posts the opposite of nothing, or undoes what was undone already.
pub async fn posted_entry_of_move(
    conn: &mut PgConnection,
    company_id: Uuid,
    move_id: Uuid,
) -> AppResult<Option<Uuid>> {
    let entries: Vec<Uuid> = sqlx::query_scalar(
        "SELECT e.id FROM inventory.stock_moves m
           JOIN accounting.journal_entries e
             ON e.company_id = m.company_id AND e.status = 'posted'
            AND ((e.source_type = $3 AND e.source_id = m.id)
                 OR (e.source_type = m.reference_type AND e.source_id = m.reference_id))
          WHERE m.company_id = $1 AND m.id = $2
          ORDER BY e.id",
    )
    .bind(company_id)
    .bind(move_id)
    .bind(STOCK_MOVE_SOURCE)
    .fetch_all(&mut *conn)
    .await?;
    for entry in entries {
        if accounting::posting::lock_posted_entry(&mut *conn, company_id, entry).await? {
            return Ok(Some(entry));
        }
    }
    Ok(None)
}

/// Whether the move was posted to the ledger (see [`posted_entry_of_move`]).
pub async fn move_was_posted(
    conn: &mut PgConnection,
    company_id: Uuid,
    move_id: Uuid,
) -> AppResult<bool> {
    Ok(posted_entry_of_move(conn, company_id, move_id)
        .await?
        .is_some())
}

/// Whether the reversal `reversal_id` reverses a goods receipt move whose accounts are not known
/// (see the refusal in [`post_moves`]): its entry is posted by hand, with automatic posting off.
pub async fn reversal_needs_manual_posting(
    conn: &mut PgConnection,
    company_id: Uuid,
    reversal_id: Uuid,
) -> AppResult<bool> {
    Ok(sqlx::query_scalar(
        "SELECT COALESCE(o.reference_type = 'goods_receipt'
                AND NOT EXISTS (SELECT 1 FROM inventory.move_postings mp
                                 WHERE mp.company_id = m.company_id AND mp.move_id = o.id)
                AND (SELECT count(*) FROM accounting.journal_lines l
                       JOIN accounting.journal_entries e ON e.id = l.entry_id
                      WHERE e.company_id = m.company_id AND e.source_type = 'goods_receipt'
                        AND e.source_id = o.reference_id AND e.status = 'posted'
                        AND e.reversed_of IS NULL AND l.debit > 0) > 1, false)
           FROM inventory.stock_moves m
           JOIN inventory.stock_moves o ON o.id = m.reversed_of
          WHERE m.company_id = $1 AND m.id = $2",
    )
    .bind(company_id)
    .bind(reversal_id)
    .fetch_optional(conn)
    .await?
    .unwrap_or(false))
}

/// Posts the reversal `reversal_id` of `original_id`, dated `entry_date`, when the original was
/// posted; returns whether it was. The entry of the original is then marked as taken back in part,
/// so it cannot be reversed by hand on top of this.
pub async fn post_reversal(
    conn: &mut PgConnection,
    user: &CurrentUser,
    reversal_id: Uuid,
    original_id: Uuid,
    entry_date: NaiveDate,
) -> AppResult<bool> {
    let company_id = user.company_id;
    let Some(original_entry) = posted_entry_of_move(&mut *conn, company_id, original_id).await?
    else {
        return Ok(false);
    };
    post_stock_move(&mut *conn, user, reversal_id, entry_date).await?;
    let entry: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM accounting.journal_entries
          WHERE company_id = $1 AND source_type = $2 AND source_id = $3",
    )
    .bind(company_id)
    .bind(STOCK_MOVE_SOURCE)
    .bind(reversal_id)
    .fetch_optional(&mut *conn)
    .await?;
    if let Some(entry) = entry {
        accounting::posting::record_partial_reversal(conn, company_id, original_entry, entry)
            .await?;
    }
    Ok(true)
}

/// The day of the last of `moves` (UTC), for an entry posted after the moves were made; `None`
/// without moves.
pub async fn moves_date(
    conn: &mut PgConnection,
    company_id: Uuid,
    moves: &[Uuid],
) -> AppResult<Option<NaiveDate>> {
    Ok(sqlx::query_scalar(
        "SELECT (max(occurred_at) AT TIME ZONE 'UTC')::date FROM inventory.stock_moves
          WHERE company_id = $1 AND id = ANY($2)",
    )
    .bind(company_id)
    .bind(moves)
    .fetch_one(conn)
    .await?)
}

/// Posts a move made on its own (a manual receipt, issue or correction, a reversal, an opening
/// balance), as the stock screens and the imports do when the move is made, dated `entry_date`.
pub async fn post_stock_move(
    conn: &mut PgConnection,
    user: &CurrentUser,
    move_id: Uuid,
    entry_date: NaiveDate,
) -> AppResult<()> {
    let (code, reason, note): (String, String, String) = sqlx::query_as(
        "SELECT p.code, m.reason, m.note FROM inventory.stock_moves m
           JOIN products.products p ON p.id = m.product_id
          WHERE m.company_id = $1 AND m.id = $2",
    )
    .bind(user.company_id)
    .bind(move_id)
    .fetch_one(&mut *conn)
    .await?;
    post_moves(
        conn,
        user,
        MovesEntry {
            source_kind: STOCK_MOVE_SOURCE,
            source_id: move_id,
            reference: format!("{code} {reason}"),
            memo: note,
            labour: None,
            entry_date,
        },
        &[move_id],
    )
    .await
}

/// Posts the moves of a posted stock count, dated `entry_date`.
pub async fn post_stock_count(
    conn: &mut PgConnection,
    user: &CurrentUser,
    count_id: Uuid,
    entry_date: NaiveDate,
) -> AppResult<()> {
    let number: String =
        sqlx::query_scalar("SELECT number FROM inventory.counts WHERE company_id = $1 AND id = $2")
            .bind(user.company_id)
            .bind(count_id)
            .fetch_one(&mut *conn)
            .await?;
    let moves: Vec<Uuid> = sqlx::query_scalar(
        "SELECT id FROM inventory.stock_moves
          WHERE company_id = $1 AND reference_type = 'stock_count' AND reference_id = $2
          ORDER BY seq",
    )
    .bind(user.company_id)
    .bind(count_id)
    .fetch_all(&mut *conn)
    .await?;
    post_moves(
        conn,
        user,
        MovesEntry {
            source_kind: "stock_count",
            source_id: count_id,
            reference: number,
            memo: String::new(),
            labour: None,
            entry_date,
        },
        &moves,
    )
    .await
}

/// Posts the opening values of the average cost (what the stock on hand was worth when the stock
/// was first valued) as one entry in the stock journal, dated on the day they were booked: stock
/// per product account against `opening_balance`. Does nothing while automatic posting is off,
/// when there are none, or when they were posted already.
pub async fn post_opening_values(conn: &mut PgConnection, user: &CurrentUser) -> AppResult<()> {
    let company_id = user.company_id;
    if !accounting::posting_active(&mut *conn, company_id).await? {
        return Ok(());
    }
    let rows: Vec<AdjustmentRow> = sqlx::query_as(
        "SELECT a.product_id, p.code AS product_code, p.family_id, a.amount,
                NULL::uuid AS original_stock
           FROM inventory.cost_adjustments a
           JOIN products.products p ON p.id = a.product_id
          WHERE a.company_id = $1 AND a.reason = 'opening'
          ORDER BY a.seq",
    )
    .bind(company_id)
    .fetch_all(&mut *conn)
    .await?;
    let Some(entry_date): Option<NaiveDate> = sqlx::query_scalar(
        "SELECT (max(created_at) AT TIME ZONE 'UTC')::date FROM inventory.cost_adjustments
          WHERE company_id = $1 AND reason = 'opening'",
    )
    .bind(company_id)
    .fetch_one(&mut *conn)
    .await?
    else {
        return Ok(());
    };
    let mut amounts: BTreeMap<Uuid, Decimal> = BTreeMap::new();
    for a in &rows {
        let product = ProductRef {
            id: a.product_id,
            family_id: a.family_id,
            code: &a.product_code,
        };
        let stock = accounting::account_for(&mut *conn, company_id, "stock", Some(product)).await?;
        *amounts.entry(stock).or_default() += a.amount;
    }
    let reference = "Opening stock value";
    let mut lines: Vec<LineInput> = amounts
        .into_iter()
        .map(|(account, amount)| (account, money(amount)))
        .filter(|(_, amount)| !amount.is_zero())
        .map(|(account, amount)| line(account, reference, amount))
        .collect();
    let total: Decimal = lines.iter().map(|l| l.debit - l.credit).sum();
    if lines.is_empty() {
        return Ok(());
    }
    let opening = accounting::account_for(&mut *conn, company_id, "opening_balance", None).await?;
    lines.push(line(opening, reference, -total));
    lines.retain(|l| !(l.debit.is_zero() && l.credit.is_zero()));
    let journal_id = accounting::journal_of_kind(&mut *conn, company_id, "stock").await?;
    accounting::post_entry(
        &mut *conn,
        user,
        NewEntry {
            journal_id,
            entry_date,
            reference: reference.into(),
            memo: String::new(),
            source: Some(Source {
                kind: OPENING_VALUE_SOURCE.into(),
                id: company_id,
                purpose: String::new(),
            }),
            lines,
        },
    )
    .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{bounded, counter_role};

    #[test]
    fn a_generated_memo_is_cut_to_what_the_ledger_takes() {
        assert_eq!(bounded("short".into(), 2000), "short");
        let long = "é".repeat(2001);
        assert_eq!(bounded(long, 2000).chars().count(), 2000);
    }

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
