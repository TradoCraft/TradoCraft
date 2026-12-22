//! Posting goods receipts to the general ledger (ADR 0129, phase L2). The posting runs in the
//! transaction of the receipt, so the receipt and its entry commit together or not at all.
//! Nothing is posted while automatic posting is off for the company.
//!
//! A receipt debits the stock account of each product and credits goods received not invoiced
//! with the total, at the value its stock moves were booked at in the company currency (the
//! order price converted at the rate of the receipt). The supplier invoice clears that account.

use std::collections::BTreeMap;

use chrono::{DateTime, Utc};
use rust_decimal::{Decimal, RoundingStrategy};
use sqlx::{FromRow, PgConnection};
use tradocraft_accounting as accounting;
use tradocraft_accounting::{LineInput, NewEntry, ProductRef, Source};
use tradocraft_core::{AppResult, CurrentUser};
use uuid::Uuid;

/// Source kind of the entry of a goods receipt.
pub const GOODS_RECEIPT_SOURCE: &str = "goods_receipt";

#[derive(FromRow)]
struct ReceiptRow {
    number: String,
    received_date: DateTime<Utc>,
    supplier_id: Uuid,
    supplier_name: String,
}

#[derive(FromRow)]
struct ProductValue {
    product_id: Uuid,
    product_code: String,
    family_id: Option<Uuid>,
    value: Decimal,
}

/// A value in the company currency, rounded to the cent as the ledger keeps it.
fn money(value: Decimal) -> Decimal {
    value.round_dp_with_strategy(2, RoundingStrategy::MidpointAwayFromZero)
}

fn line(account_id: Uuid, label: String, amount: Decimal) -> LineInput {
    LineInput {
        account_id,
        label,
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

/// Posts a goods receipt that was just booked. Does nothing while automatic posting is off, or
/// for a receipt worth nothing (every product received at a cost of 0).
pub async fn post_goods_receipt(
    conn: &mut PgConnection,
    user: &CurrentUser,
    id: Uuid,
) -> AppResult<()> {
    let company_id = user.company_id;
    if !accounting::posting_active(&mut *conn, company_id).await? {
        return Ok(());
    }
    let receipt: ReceiptRow = sqlx::query_as(
        "SELECT gr.number, gr.received_date, po.supplier_id, s.name AS supplier_name
           FROM purchasing.goods_receipts gr
           JOIN purchasing.purchase_orders po ON po.id = gr.purchase_order_id
           JOIN purchasing.suppliers s ON s.id = po.supplier_id
          WHERE gr.company_id = $1 AND gr.id = $2",
    )
    .bind(company_id)
    .bind(id)
    .fetch_one(&mut *conn)
    .await?;
    let values: Vec<ProductValue> = sqlx::query_as(
        "SELECT m.product_id, p.code AS product_code, p.family_id,
                COALESCE(SUM(m.value), 0) AS value
           FROM inventory.stock_moves m
           JOIN products.products p ON p.id = m.product_id
          WHERE m.company_id = $1 AND m.reference_type = $2 AND m.reference_id = $3
          GROUP BY m.product_id, p.code, p.family_id
          ORDER BY p.code",
    )
    .bind(company_id)
    .bind(GOODS_RECEIPT_SOURCE)
    .bind(id)
    .fetch_all(&mut *conn)
    .await?;
    let mut stock: BTreeMap<Uuid, Decimal> = BTreeMap::new();
    let mut stock_of: BTreeMap<Uuid, Uuid> = BTreeMap::new();
    for v in &values {
        let product = ProductRef {
            id: v.product_id,
            family_id: v.family_id,
            code: &v.product_code,
        };
        let account =
            accounting::account_for(&mut *conn, company_id, "stock", Some(product)).await?;
        stock_of.insert(v.product_id, account);
        *stock.entry(account).or_default() += v.value;
    }
    // Stock values have 8 decimals and the ledger 2: each account is rounded, and goods received
    // not invoiced takes the sum of what was rounded, so the entry balances.
    let mut lines: Vec<LineInput> = stock
        .into_iter()
        .map(|(account, value)| (account, money(value)))
        .filter(|(_, value)| !value.is_zero())
        .map(|(account, value)| line(account, receipt.number.clone(), value))
        .collect();
    let total: Decimal = lines.iter().map(|l| l.debit - l.credit).sum();
    if total.is_zero() {
        return Ok(());
    }
    let grni = accounting::account_for(&mut *conn, company_id, "goods_received_not_invoiced", None)
        .await?;
    let mut credit = line(grni, receipt.number.clone(), -total);
    credit.partner_type = Some("supplier".into());
    credit.partner_id = Some(receipt.supplier_id);
    lines.push(credit);
    let journal_id = accounting::journal_of_kind(&mut *conn, company_id, "stock").await?;
    accounting::post_entry(
        &mut *conn,
        user,
        NewEntry {
            journal_id,
            entry_date: receipt.received_date.date_naive(),
            reference: receipt.number,
            memo: receipt.supplier_name,
            source: Some(Source {
                kind: GOODS_RECEIPT_SOURCE.into(),
                id,
                purpose: String::new(),
            }),
            lines,
        },
    )
    .await?;
    // A reversal of a receipt move posts back to these accounts, with the supplier.
    let moves: Vec<(Uuid, Uuid)> = sqlx::query_as(
        "SELECT id, product_id FROM inventory.stock_moves
          WHERE company_id = $1 AND reference_type = $2 AND reference_id = $3",
    )
    .bind(company_id)
    .bind(GOODS_RECEIPT_SOURCE)
    .bind(id)
    .fetch_all(&mut *conn)
    .await?;
    let accounts: Vec<tradocraft_inventory::posting::MoveAccounts> = moves
        .into_iter()
        .filter_map(|(move_id, product)| {
            stock_of.get(&product).map(|stock| {
                (
                    move_id,
                    *stock,
                    grni,
                    Some(("supplier".to_string(), receipt.supplier_id)),
                )
            })
        })
        .collect();
    tradocraft_inventory::posting::record_move_accounts(conn, company_id, &accounts).await
}
