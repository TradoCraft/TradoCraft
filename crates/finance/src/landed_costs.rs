//! Landed costs (ADR 0148, phase L7): a free line of an approved supplier invoice, such as freight
//! or customs duties, spread over goods receipt lines by value, quantity or weight.
//!
//! The approval booked the line as an expense. Spreading it raises the average cost of the products
//! for the share of the received goods that is still in stock (`costing::revalue_for_invoice`, as an
//! invoice price that differs from the order does); the share already issued is a price difference.
//! The ledger follows in one entry: the expense is credited, stock and price difference debited.
//! Taking it back undoes both.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::Json;
use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::{Decimal, RoundingStrategy};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgConnection};
use tradocraft_accounting as accounting;
use tradocraft_accounting::{LineInput, NewEntry, Source};
use tradocraft_core::{
    audit, exchange_rates, new_id, today, AppError, AppResult, AppState, CurrentUser, Permission,
};
use tradocraft_inventory::costing;
use utoipa::{IntoParams, ToSchema};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use uuid::Uuid;

use crate::invoices::{self, InvoiceLine, InvoiceSummary};
use crate::ledger;

type ErrorBody = tradocraft_core::error::ErrorBody;

/// Source kind of the entries. Their source id is the invoice; the purpose names the landed cost.
pub(crate) const SOURCE: &str = "landed_cost";

/// Source kind of the entry of a landed cost that was taken back and whose invoice was deleted
/// since. Its source id is the landed cost, which has no screen.
const ORPHAN_SOURCE: &str = "deleted_landed_cost";

/// The label of the line that takes the cost off the expense account.
const COST_LABEL: &str = "Landed cost";

/// Goods receipt lines one cost can be spread over at most.
const MAX_LINES: usize = 500;

/// What decides the share of each goods receipt line.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type, ToSchema)]
#[serde(rename_all = "snake_case")]
#[sqlx(type_name = "text", rename_all = "snake_case")]
pub enum LandedCostBasis {
    /// What the goods were received at.
    Value,
    /// The number of units.
    Quantity,
    /// The units times the weight of the product.
    Weight,
}

/// The goods receipt lines an invoice line is spread over.
#[derive(Debug, Deserialize, ToSchema)]
pub struct LandedCostInput {
    pub basis: LandedCostBasis,
    pub goods_receipt_line_ids: Vec<Uuid>,
}

/// The share of one goods receipt line, in the company currency.
#[derive(Debug, Clone, Serialize, FromRow, ToSchema)]
pub struct LandedCostLine {
    pub id: Uuid,
    #[serde(skip)]
    #[schema(ignore)]
    landed_cost_id: Uuid,
    pub goods_receipt_line_id: Uuid,
    pub goods_receipt_number: String,
    pub purchase_order_id: Uuid,
    pub purchase_order_number: String,
    pub product_id: Uuid,
    pub product_code: String,
    pub product_name: String,
    #[schema(value_type = String)]
    pub quantity: Decimal,
    #[schema(value_type = String)]
    pub amount: Decimal,
    /// What it added to the value of the stock, less what taking it back took out.
    #[schema(value_type = String)]
    pub in_stock: Decimal,
    /// The share of the goods that had left the stock already.
    #[schema(value_type = String)]
    pub price_difference: Decimal,
}

/// An invoice line spread over goods receipt lines.
#[derive(Debug, Clone, Serialize, FromRow, ToSchema)]
pub struct LandedCostSummary {
    pub id: Uuid,
    /// Empty when the line was replaced after the landed cost was taken back.
    pub invoice_line_id: Option<Uuid>,
    pub description: String,
    pub basis: LandedCostBasis,
    /// In the company currency.
    #[schema(value_type = String)]
    pub amount: Decimal,
    pub currency: String,
    pub created_at: DateTime<Utc>,
    pub created_by_name: String,
    /// When it was taken back; empty while it counts.
    pub cancelled_at: Option<DateTime<Utc>>,
}

/// An invoice line spread over goods receipt lines, with the share of each.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct LandedCost {
    #[serde(flatten)]
    pub summary: LandedCostSummary,
    pub lines: Vec<LandedCostLine>,
}

/// A goods receipt line that a cost can be spread over.
#[derive(Debug, Clone, Serialize, FromRow, ToSchema)]
pub struct ReceiptLineOption {
    pub id: Uuid,
    pub goods_receipt_id: Uuid,
    pub goods_receipt_number: String,
    pub received_date: DateTime<Utc>,
    pub purchase_order_number: String,
    pub supplier_name: String,
    pub product_id: Uuid,
    pub product_code: String,
    pub product_name: String,
    #[schema(value_type = String)]
    pub quantity: Decimal,
    /// What it was received at, in the company currency.
    #[schema(value_type = String)]
    pub value: Decimal,
    /// The weight of the line in grams; empty when the product has none.
    #[schema(value_type = Option<String>)]
    pub weight_g: Option<Decimal>,
    /// Landed costs spread over the line before.
    #[schema(value_type = String)]
    pub landed_costs: Decimal,
}

/// Which goods receipt lines to offer.
#[derive(Debug, Deserialize, IntoParams)]
pub struct ReceiptLinesParams {
    /// Searches the numbers of the receipt and the order, the supplier and the product.
    pub q: Option<String>,
    /// At most this many receipts, newest first (default 50, at most 200).
    pub limit: Option<i64>,
}

/// Divides `amount` over the measures in proportion, to the cent. Each share is rounded from the
/// running total, so the shares add up to the amount and none is more than a cent off.
fn spread(amount: Decimal, measures: &[Decimal]) -> Option<Vec<Decimal>> {
    let total: Decimal = measures.iter().sum();
    if total <= Decimal::ZERO {
        return None;
    }
    let mut sum = Decimal::ZERO;
    let mut given = Decimal::ZERO;
    let mut shares = Vec::with_capacity(measures.len());
    for m in measures {
        sum += *m;
        // Divided first: amount × measure could overflow, and the last ratio is exactly 1.
        let until = money(amount * (sum / total));
        shares.push(until - given);
        given = until;
    }
    Some(shares)
}

fn money(value: Decimal) -> Decimal {
    value.round_dp_with_strategy(2, RoundingStrategy::MidpointAwayFromZero)
}

/// A goods receipt line as it takes its share.
#[derive(FromRow)]
struct Received {
    id: Uuid,
    goods_receipt_id: Uuid,
    number: String,
    product_id: Uuid,
    product_code: String,
    quantity: Decimal,
    value: Decimal,
    weight_g: Option<i32>,
    reversed: bool,
}

/// The receipt lines `ids` of the company, in the order of the receipts.
async fn received(
    conn: &mut PgConnection,
    company_id: Uuid,
    ids: &[Uuid],
) -> AppResult<Vec<Received>> {
    Ok(sqlx::query_as(
        "SELECT grl.id, gr.id AS goods_receipt_id, gr.number, grl.product_id,
                p.code AS product_code, grl.quantity_received AS quantity,
                COALESCE(grl.value, 0) AS value, p.weight_g,
                NOT EXISTS (
                    SELECT 1 FROM inventory.stock_moves m
                     WHERE m.company_id = gr.company_id AND m.reference_type = 'goods_receipt'
                       AND m.reference_id = gr.id AND m.product_id = grl.product_id
                       AND m.reversed_of IS NULL
                       AND NOT EXISTS (SELECT 1 FROM inventory.stock_moves r
                                        WHERE r.company_id = m.company_id AND r.reversed_of = m.id)
                ) AS reversed
           FROM purchasing.goods_receipt_lines grl
           JOIN purchasing.goods_receipts gr ON gr.id = grl.goods_receipt_id
           JOIN products.products p ON p.id = grl.product_id
          WHERE gr.company_id = $1 AND grl.id = ANY($2)
          ORDER BY gr.created_at, gr.id, grl.created_at, grl.id",
    )
    .bind(company_id)
    .bind(ids)
    .fetch_all(conn)
    .await?)
}

/// The share of each receipt line; a 422 names the line that has no value or weight to go by.
fn shares(amount: Decimal, basis: LandedCostBasis, lines: &[Received]) -> AppResult<Vec<Decimal>> {
    let mut measures = Vec::with_capacity(lines.len());
    for l in lines {
        measures.push(match basis {
            LandedCostBasis::Value => l.value,
            LandedCostBasis::Quantity => l.quantity,
            LandedCostBasis::Weight => match l.weight_g {
                Some(w) => l.quantity * Decimal::from(w),
                None => {
                    return Err(AppError::Validation(format!(
                        "product {} has no weight: enter it on the product, or spread by value or quantity",
                        l.product_code
                    )))
                }
            },
        });
    }
    spread(amount, &measures).ok_or_else(|| {
        AppError::Validation("the goods were received at no value: spread by quantity".into())
    })
}

/// What the invoice line cost in its currency: its net less its approved credit notes.
pub(crate) async fn net_of_credits(
    conn: &mut PgConnection,
    company_id: Uuid,
    line: &InvoiceLine,
) -> AppResult<Decimal> {
    let credited: Decimal = sqlx::query_scalar(
        "SELECT COALESCE(sum(l.line_net), 0) FROM finance.supplier_invoice_lines l
           JOIN finance.supplier_invoices i ON i.id = l.invoice_id
          WHERE i.company_id = $1 AND i.kind = 'credit_note' AND i.status = 'approved'
            AND l.credited_line_id = $2",
    )
    .bind(company_id)
    .bind(line.id)
    .fetch_one(conn)
    .await?;
    Ok(line.line_net - credited)
}

/// What the approvals of the invoice and of its credit notes left of the line on its expense
/// `account`, when the invoice was booked at `rate`: a credit note is booked at its own rate. `Err`
/// has the number of an approved credit note that is not in the ledger, or not on that account. One
/// that credits nothing has no entry and does not count.
async fn expense_left(
    conn: &mut PgConnection,
    company_id: Uuid,
    line: &InvoiceLine,
    account: Uuid,
    rate: Decimal,
) -> AppResult<Result<Decimal, String>> {
    let credits: Vec<(Uuid, String, Uuid, Decimal)> = sqlx::query_as(
        "SELECT i.id, i.number, l.id, l.line_net FROM finance.supplier_invoice_lines l
           JOIN finance.supplier_invoices i ON i.id = l.invoice_id
          WHERE i.company_id = $1 AND i.kind = 'credit_note' AND i.status = 'approved'
            AND l.credited_line_id = $2 AND l.line_net <> 0
          ORDER BY i.number, l.id",
    )
    .bind(company_id)
    .bind(line.id)
    .fetch_all(&mut *conn)
    .await?;
    let mut left = money(line.line_net * rate);
    for (note, number, credit, net) in credits {
        match ledger::rate_of_credit(&mut *conn, company_id, note, credit, account).await? {
            Some(rate) => left -= money(net * rate),
            None => return Ok(Err(number)),
        }
    }
    Ok(Ok(left))
}

/// Refuses `what` (`disputed`, `credited`) while a line of an invoice is spread over receipts:
/// one of `lines`, or any without them.
pub(crate) async fn refuse_if_spread(
    conn: &mut PgConnection,
    company_id: Uuid,
    invoice: &InvoiceSummary,
    lines: Option<&[Uuid]>,
    what: &str,
) -> AppResult<()> {
    let spread: Vec<String> = sqlx::query_scalar(
        "SELECT description FROM finance.landed_costs
          WHERE company_id = $1 AND invoice_id = $2 AND cancelled_at IS NULL
            AND ($3::uuid[] IS NULL OR invoice_line_id = ANY($3))
          ORDER BY created_at, id",
    )
    .bind(company_id)
    .bind(invoice.id)
    .bind(lines)
    .fetch_all(conn)
    .await?;
    if spread.is_empty() {
        return Ok(());
    }
    Err(AppError::Conflict(format!(
        "invoice {} has costs spread over goods receipts ({}): take them back before it is {what}",
        invoice.number,
        spread.join(", ")
    )))
}

/// Locks the cost rows of the products in one order (by product id), as invoices lock them.
async fn lock_costs(
    conn: &mut PgConnection,
    company_id: Uuid,
    lines: impl Iterator<Item = &Received>,
) -> AppResult<()> {
    let products: BTreeSet<Uuid> = lines.map(|l| l.product_id).collect();
    for product in products {
        costing::lock_product_cost(&mut *conn, company_id, product).await?;
    }
    Ok(())
}

/// Brings the revaluation of every receipt line to its share, or to nothing when `live` is false.
/// Returns the last revaluation there was before.
async fn revalue(
    conn: &mut PgConnection,
    user: &CurrentUser,
    invoice_id: Uuid,
    lines: &[(Uuid, Received, Decimal)],
    live: bool,
) -> AppResult<i64> {
    lock_costs(&mut *conn, user.company_id, lines.iter().map(|l| &l.1)).await?;
    let ids: Vec<Uuid> = lines.iter().map(|l| l.0).collect();
    let before =
        costing::last_revaluation(&mut *conn, user.company_id, costing::LANDED_COST_LINE, &ids)
            .await?;
    for (id, r, amount) in lines {
        costing::revalue_for_invoice(
            &mut *conn,
            user.company_id,
            user.user_id,
            r.product_id,
            &[("goods_receipt", r.goods_receipt_id, r.quantity)],
            r.quantity,
            r.quantity,
            if live { *amount } else { Decimal::ZERO },
            "landed_cost",
            (costing::LANDED_COST_LINE, *id),
            invoice_id,
        )
        .await?;
    }
    Ok(before)
}

/// Spreads a line of an approved invoice over goods receipt lines, in the caller's transaction.
async fn create(
    conn: &mut PgConnection,
    user: &CurrentUser,
    invoice_id: Uuid,
    line_id: Uuid,
    input: &LandedCostInput,
) -> AppResult<Uuid> {
    let company_id = user.company_id;
    let mut ids = input.goods_receipt_line_ids.clone();
    ids.sort();
    ids.dedup();
    if ids.is_empty() || ids.len() > MAX_LINES {
        return Err(AppError::Validation(format!(
            "choose between 1 and {MAX_LINES} goods receipt lines"
        )));
    }
    // Locked, so that a dispute, a credit note or a second request waits and then finds this one.
    let inv = invoices::lock(&mut *conn, company_id, invoice_id).await?;
    let lines = invoices::load_lines(&mut *conn, invoice_id).await?;
    let line = lines
        .iter()
        .find(|l| l.id == line_id)
        .ok_or(AppError::NotFound("invoice line"))?;
    if inv.kind != "invoice" || inv.status != "approved" {
        return Err(AppError::Conflict(format!(
            "{} is not an approved invoice: its costs are spread once it is approved",
            inv.number
        )));
    }
    if line.purchase_order_line_id.is_some() {
        return Err(AppError::Validation(
            "the line bills goods of a purchase order: its price is in the stock value already"
                .into(),
        ));
    }
    refuse_if_spread(
        &mut *conn,
        company_id,
        &inv,
        Some(&[line_id]),
        "spread again",
    )
    .await?;
    let assets = accounting::assets::of_source(
        &mut *conn,
        company_id,
        invoices::source_of(&inv.kind),
        invoice_id,
        Some(line_id),
    )
    .await?;
    if !assets.is_empty() {
        return Err(AppError::Conflict(format!(
            "the line is a fixed asset: {}",
            assets.join(", ")
        )));
    }
    let rate = if accounting::posting_active(&mut *conn, company_id).await?
        || ledger::approval_is_posted(&mut *conn, company_id, &inv).await?
    {
        // The expense is taken off the account the approval booked it on, at its rate, also when
        // automatic posting was switched off since: the backfill then posts this one.
        ledger::expense_of_line(&mut *conn, company_id, &inv, line)
            .await?
            .1
    } else {
        exchange_rates::rate_on(&mut *conn, company_id, &inv.currency, inv.invoice_date).await?
    };
    let net = net_of_credits(&mut *conn, company_id, line).await?;
    let amount = money(net * rate);
    if amount <= Decimal::ZERO {
        return Err(AppError::Validation(
            "nothing is left of the line after its credit notes".into(),
        ));
    }
    // Read again under the lock of the costs: a receipt that is being reversed holds it.
    let found = received(&mut *conn, company_id, &ids).await?;
    lock_costs(&mut *conn, company_id, found.iter()).await?;
    let received = received(&mut *conn, company_id, &ids).await?;
    if received.len() != ids.len() {
        return Err(AppError::NotFound("goods receipt line"));
    }
    if let Some(r) = received.iter().find(|r| r.reversed) {
        return Err(AppError::Conflict(format!(
            "the receipt of {} on {} was reversed",
            r.product_code, r.number
        )));
    }
    let shares = shares(amount, input.basis, &received)?;

    let id = new_id();
    let description: String = match line.description.trim() {
        "" => inv.invoice_number.clone(),
        d => d.to_string(),
    };
    sqlx::query(
        "INSERT INTO finance.landed_costs
                (id, company_id, invoice_id, invoice_line_id, description, basis, amount, created_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
    )
    .bind(id)
    .bind(company_id)
    .bind(invoice_id)
    .bind(line_id)
    .bind(&description)
    .bind(input.basis)
    .bind(amount)
    .bind(user.user_id)
    .execute(&mut *conn)
    .await?;
    let shared: Vec<(Uuid, Received, Decimal)> = received
        .into_iter()
        .zip(shares)
        .map(|(r, share)| (new_id(), r, share))
        .collect();
    let line_ids: Vec<Uuid> = shared.iter().map(|l| l.0).collect();
    let receipt_ids: Vec<Uuid> = shared.iter().map(|l| l.1.id).collect();
    let amounts: Vec<Decimal> = shared.iter().map(|l| l.2).collect();
    sqlx::query(
        "INSERT INTO finance.landed_cost_lines
                (id, company_id, landed_cost_id, position, goods_receipt_line_id, amount)
         SELECT t.id, $1, $2, t.position, t.receipt, t.amount
           FROM unnest($3::uuid[], $4::uuid[], $5::numeric[])
                WITH ORDINALITY AS t(id, receipt, amount, position)",
    )
    .bind(company_id)
    .bind(id)
    .bind(&line_ids)
    .bind(&receipt_ids)
    .bind(&amounts)
    .execute(&mut *conn)
    .await?;
    let before = revalue(&mut *conn, user, invoice_id, &shared, true).await?;
    post(&mut *conn, user, &inv, line, id, &line_ids, before, today()).await?;
    audit::record(
        conn,
        user,
        "supplier_invoice",
        invoice_id,
        "landed_cost_spread",
        serde_json::json!({
            "number": inv.number,
            "line": line.line_number,
            "description": description,
            "basis": input.basis,
            "amount": amount.to_string(),
            "receipt_lines": line_ids.len(),
        }),
    )
    .await?;
    Ok(id)
}

/// What the revaluations after `before` added to the value of the stock, per stock account.
async fn stock_parts(
    conn: &mut PgConnection,
    company_id: Uuid,
    line_ids: &[Uuid],
    before: i64,
) -> AppResult<Vec<(Uuid, Decimal)>> {
    let booked = costing::revaluations(
        &mut *conn,
        company_id,
        costing::LANDED_COST_LINE,
        line_ids,
        before,
    )
    .await?;
    let ids: Vec<Uuid> = booked.iter().map(|b| b.0).collect();
    let products = ledger::products(&mut *conn, &ids).await?;
    let mut stock: BTreeMap<Uuid, Decimal> = BTreeMap::new();
    for (product, amount, _) in booked {
        let account = accounting::account_for(
            &mut *conn,
            company_id,
            "stock",
            ledger::product_ref(&products, Some(product)),
        )
        .await?;
        *stock.entry(account).or_default() += amount;
    }
    Ok(stock.into_iter().map(|(a, v)| (a, money(v))).collect())
}

/// Posts what a landed cost moved: `stock` per account (positive: debit), `expense` off or back on
/// the expense account, and the rest to the price difference account, with the analytic accounts
/// of the invoice line.
#[allow(clippy::too_many_arguments)]
async fn post_entry(
    conn: &mut PgConnection,
    user: &CurrentUser,
    source: (&str, Uuid),
    reference: String,
    memo: String,
    purpose: String,
    entry_date: NaiveDate,
    stock: Vec<(Uuid, Decimal)>,
    expense: Option<(Uuid, Decimal)>,
    analytics: Vec<Uuid>,
) -> AppResult<()> {
    let company_id = user.company_id;
    let line = |account_id: Uuid, label: &str, amount: Decimal, analytics: Vec<Uuid>| LineInput {
        account_id,
        label: label.into(),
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
        analytics,
    };
    let mut lines: Vec<LineInput> = stock
        .into_iter()
        .map(|(account, amount)| line(account, ledger::REVALUATION_LABEL, amount, vec![]))
        .collect();
    if let Some((account, amount)) = expense {
        lines.push(line(account, COST_LABEL, amount, analytics.clone()));
    }
    let rest: Decimal = lines.iter().map(|l| l.credit - l.debit).sum();
    if !rest.is_zero() {
        let difference =
            accounting::account_for(&mut *conn, company_id, "price_difference", None).await?;
        lines.push(line(difference, "", rest, analytics));
    }
    lines.retain(|l| !(l.debit.is_zero() && l.credit.is_zero()));
    if lines.is_empty() {
        return Ok(());
    }
    let journal_id = accounting::journal_of_kind(&mut *conn, company_id, "stock").await?;
    accounting::posting::post_document_entry(
        &mut *conn,
        user,
        NewEntry {
            journal_id,
            entry_date,
            reference,
            memo,
            source: Some(Source {
                kind: source.0.into(),
                id: source.1,
                purpose,
            }),
            lines,
        },
    )
    .await?;
    Ok(())
}

/// Posts a landed cost that was spread. Does nothing while automatic posting is off. All that
/// is booked of the line leaves the expense account, so nothing stays behind on it; when that is
/// not what the stock was revalued by, the price difference account takes the rest.
#[allow(clippy::too_many_arguments)]
async fn post(
    conn: &mut PgConnection,
    user: &CurrentUser,
    inv: &InvoiceSummary,
    line: &InvoiceLine,
    id: Uuid,
    line_ids: &[Uuid],
    before: i64,
    entry_date: NaiveDate,
) -> AppResult<()> {
    let company_id = user.company_id;
    if !accounting::posting_active(&mut *conn, company_id).await? {
        return Ok(());
    }
    let (expense, rate) = ledger::expense_of_line(&mut *conn, company_id, inv, line).await?;
    let left = expense_left(&mut *conn, company_id, line, expense, rate)
        .await?
        .map_err(|note| {
            AppError::Conflict(format!(
                "credit note {note} is not in the ledger on the expense account of its invoice: post the earlier documents first (Accounting, Posting), or book it by hand"
            ))
        })?;
    let stock = stock_parts(&mut *conn, company_id, line_ids, before).await?;
    post_entry(
        conn,
        user,
        (SOURCE, inv.id),
        inv.number.clone(),
        format!("{} {}", inv.supplier_name, inv.invoice_number),
        format!("spread {id}"),
        entry_date,
        stock,
        Some((expense, -left)),
        accounting::tags::tag_ids(&line.analytics),
    )
    .await
}

/// A landed cost under the lock of its invoice.
#[derive(FromRow)]
struct Stored {
    invoice_id: Option<Uuid>,
    invoice_line_id: Option<Uuid>,
    description: String,
    amount: Decimal,
    cancelled: bool,
}

async fn stored(conn: &mut PgConnection, company_id: Uuid, id: Uuid) -> AppResult<Stored> {
    sqlx::query_as(
        "SELECT invoice_id, invoice_line_id, description, amount,
                cancelled_at IS NOT NULL AS cancelled
           FROM finance.landed_costs WHERE company_id = $1 AND id = $2",
    )
    .bind(company_id)
    .bind(id)
    .fetch_optional(conn)
    .await?
    .ok_or(AppError::NotFound("landed cost"))
}

/// Takes a landed cost back: what is still in stock of it leaves the stock value and the expense
/// returns. The ledger follows when it has the entry, whether automatic posting is on or not.
async fn cancel(conn: &mut PgConnection, user: &CurrentUser, id: Uuid) -> AppResult<Uuid> {
    let company_id = user.company_id;
    let Some(invoice_id) = stored(&mut *conn, company_id, id).await?.invoice_id else {
        return Err(AppError::Conflict("it was taken back already".into()));
    };
    let inv = invoices::lock(&mut *conn, company_id, invoice_id).await?;
    // Read again under the lock.
    let cost = stored(&mut *conn, company_id, id).await?;
    if cost.cancelled {
        return Err(AppError::Conflict("it was taken back already".into()));
    }
    let shares: Vec<(Uuid, Uuid, Decimal)> = sqlx::query_as(
        "SELECT id, goods_receipt_line_id, amount FROM finance.landed_cost_lines
          WHERE company_id = $1 AND landed_cost_id = $2 ORDER BY position",
    )
    .bind(company_id)
    .bind(id)
    .fetch_all(&mut *conn)
    .await?;
    let receipts: Vec<Uuid> = shares.iter().map(|s| s.1).collect();
    let mut by_id: HashMap<Uuid, Received> = received(&mut *conn, company_id, &receipts)
        .await?
        .into_iter()
        .map(|r| (r.id, r))
        .collect();
    let lines: Vec<(Uuid, Received, Decimal)> = shares
        .into_iter()
        .filter_map(|(id, receipt, amount)| by_id.remove(&receipt).map(|r| (id, r, amount)))
        .collect();
    let line_ids: Vec<Uuid> = lines.iter().map(|l| l.0).collect();
    let before = revalue(&mut *conn, user, invoice_id, &lines, false).await?;
    sqlx::query(
        "UPDATE finance.landed_costs SET cancelled_by = $3, cancelled_at = now()
          WHERE company_id = $1 AND id = $2",
    )
    .bind(company_id)
    .bind(id)
    .bind(user.user_id)
    .execute(&mut *conn)
    .await?;
    let entry: Option<Uuid> = sqlx::query_scalar(
        "SELECT e.id FROM accounting.journal_entries e
          WHERE e.company_id = $1 AND e.source_type = $2 AND e.source_id = $3 AND e.purpose = $4
            AND e.status = 'posted'
            AND NOT EXISTS (SELECT 1 FROM accounting.journal_entries r
                             WHERE r.company_id = e.company_id AND r.reversed_of = e.id)",
    )
    .bind(company_id)
    .bind(SOURCE)
    .bind(invoice_id)
    .bind(format!("spread {id}"))
    .fetch_optional(&mut *conn)
    .await?;
    if let Some(entry) = entry {
        let entry = accounting::posting::load_entry(&mut *conn, company_id, entry).await?;
        // Back to the account and the analytic accounts it was taken off.
        let expense = entry.lines.iter().find(|l| l.label == COST_LABEL);
        let stock = stock_parts(&mut *conn, company_id, &line_ids, before).await?;
        post_entry(
            &mut *conn,
            user,
            (SOURCE, invoice_id),
            entry.reference.clone(),
            entry.memo.clone(),
            format!("take back {id}"),
            today(),
            stock,
            expense.map(|l| (l.account_id, l.credit - l.debit)),
            expense
                .map(|l| l.analytics.iter().map(|a| a.analytic_account_id).collect())
                .unwrap_or_default(),
        )
        .await?;
    }
    audit::record(
        conn,
        user,
        "supplier_invoice",
        invoice_id,
        "landed_cost_taken_back",
        serde_json::json!({
            "number": inv.number,
            "description": cost.description,
            "amount": cost.amount.to_string(),
        }),
    )
    .await?;
    Ok(invoice_id)
}

/// The landed costs without an entry that the backfill posts: `(id, invoice number, day)`. One that
/// was taken back is there only when it left something in the stock value.
pub(crate) async fn unposted(
    conn: &mut PgConnection,
    company_id: Uuid,
) -> AppResult<Vec<(Uuid, String, NaiveDate)>> {
    Ok(sqlx::query_as(
        "SELECT c.id, c.description, (c.created_at AT TIME ZONE 'UTC')::date
           FROM finance.landed_costs c
          WHERE c.company_id = $1
            AND NOT EXISTS (
                SELECT 1 FROM accounting.journal_entries e
                 WHERE e.company_id = c.company_id AND e.source_type IN ($2, $4)
                   AND e.purpose = 'spread ' || c.id::text)
            AND (c.cancelled_at IS NULL OR EXISTS (
                SELECT 1 FROM inventory.cost_adjustments a
                  JOIN finance.landed_cost_lines l
                    ON l.company_id = a.company_id AND l.id = a.reference_id
                 WHERE a.company_id = c.company_id AND a.reference_type = $3
                   AND l.landed_cost_id = c.id
                 GROUP BY a.product_id HAVING abs(sum(a.amount)) >= 0.005))
          ORDER BY c.created_at, c.id",
    )
    .bind(company_id)
    .bind(SOURCE)
    .bind(costing::LANDED_COST_LINE)
    .bind(ORPHAN_SOURCE)
    .fetch_all(conn)
    .await?)
}

/// What the backfill did with a landed cost.
pub(crate) enum Posted {
    /// Posted, with this source kind.
    As(&'static str),
    /// Left out, to be booked by hand: the invoice or credit note with this number has no
    /// outstanding approval in the ledger on the expense account.
    BlockedBy(String),
    /// It was taken back meanwhile.
    Nothing,
}

/// Posts a landed cost that was spread, and perhaps taken back, while automatic posting was off,
/// after the approval of its invoice.
pub(crate) async fn post_unposted(
    conn: &mut PgConnection,
    user: &CurrentUser,
    id: Uuid,
    day: NaiveDate,
) -> AppResult<Posted> {
    let company_id = user.company_id;
    let cost = stored(&mut *conn, company_id, id).await?;
    let line_ids: Vec<Uuid> = sqlx::query_scalar(
        "SELECT id FROM finance.landed_cost_lines WHERE company_id = $1 AND landed_cost_id = $2",
    )
    .bind(company_id)
    .bind(id)
    .fetch_all(&mut *conn)
    .await?;
    let (Some(invoice_id), Some(line_id), false) =
        (cost.invoice_id, cost.invoice_line_id, cost.cancelled)
    else {
        // The expense never left its account: only what stayed in the stock value moves.
        let source = match cost.invoice_id {
            Some(invoice) => (SOURCE, invoice),
            None => (ORPHAN_SOURCE, id),
        };
        let stock = stock_parts(&mut *conn, company_id, &line_ids, 0).await?;
        post_entry(
            conn,
            user,
            source,
            COST_LABEL.into(),
            cost.description,
            format!("spread {id}"),
            day,
            stock,
            None,
            vec![],
        )
        .await?;
        return Ok(Posted::As(source.0));
    };
    let inv = invoices::lock(&mut *conn, company_id, invoice_id).await?;
    if stored(&mut *conn, company_id, id).await?.cancelled {
        return Ok(Posted::Nothing);
    }
    if !ledger::approval_is_posted(&mut *conn, company_id, &inv).await? {
        return Ok(Posted::BlockedBy(inv.number));
    }
    let lines = invoices::load_lines(&mut *conn, invoice_id).await?;
    let line = lines
        .iter()
        .find(|l| l.id == line_id)
        .ok_or(AppError::NotFound("invoice line"))?;
    // The approval is posted, so a conflict says that the account of the line cannot be told.
    let (expense, rate) = match ledger::expense_of_line(&mut *conn, company_id, &inv, line).await {
        Err(AppError::Conflict(_)) => return Ok(Posted::BlockedBy(inv.number)),
        found => found?,
    };
    if let Err(note) = expense_left(&mut *conn, company_id, line, expense, rate).await? {
        return Ok(Posted::BlockedBy(note));
    }
    post(conn, user, &inv, line, id, &line_ids, 0, day).await?;
    Ok(Posted::As(SOURCE))
}

/// The landed costs of an invoice, newest first, or the one with `id`.
async fn load(
    conn: &mut PgConnection,
    company_id: Uuid,
    invoice_id: Uuid,
    id: Option<Uuid>,
) -> AppResult<Vec<LandedCost>> {
    let currency = exchange_rates::company_currency(&mut *conn, company_id).await?;
    let costs: Vec<LandedCostSummary> = sqlx::query_as(
        "SELECT c.id, c.invoice_line_id, c.description, c.basis, c.amount, $4::text AS currency,
                c.created_at, u.display_name AS created_by_name, c.cancelled_at
           FROM finance.landed_costs c JOIN core.users u ON u.id = c.created_by
          WHERE c.company_id = $1 AND c.invoice_id = $2 AND ($3::uuid IS NULL OR c.id = $3)
          ORDER BY c.created_at DESC, c.id DESC",
    )
    .bind(company_id)
    .bind(invoice_id)
    .bind(id)
    .bind(currency)
    .fetch_all(&mut *conn)
    .await?;
    let ids: Vec<Uuid> = costs.iter().map(|c| c.id).collect();
    let mut lines: HashMap<Uuid, Vec<LandedCostLine>> = HashMap::new();
    let rows: Vec<LandedCostLine> = sqlx::query_as(
        "SELECT l.id, l.landed_cost_id, l.goods_receipt_line_id,
                gr.number AS goods_receipt_number, gr.purchase_order_id,
                po.number AS purchase_order_number, grl.product_id, p.code AS product_code,
                p.name AS product_name, grl.quantity_received AS quantity, l.amount,
                COALESCE(a.amount, 0) AS in_stock, COALESCE(a.difference, 0) AS price_difference
           FROM finance.landed_cost_lines l
           JOIN purchasing.goods_receipt_lines grl ON grl.id = l.goods_receipt_line_id
           JOIN purchasing.goods_receipts gr ON gr.id = grl.goods_receipt_id
           JOIN purchasing.purchase_orders po ON po.id = gr.purchase_order_id
           JOIN products.products p ON p.id = grl.product_id
           LEFT JOIN LATERAL (
                SELECT round(sum(amount), 2) AS amount, round(sum(price_difference), 2) AS difference
                  FROM inventory.cost_adjustments
                 WHERE company_id = l.company_id AND reference_type = $3 AND reference_id = l.id
                ) a ON true
          WHERE l.company_id = $1 AND l.landed_cost_id = ANY($2)
          ORDER BY l.position",
    )
    .bind(company_id)
    .bind(&ids)
    .bind(costing::LANDED_COST_LINE)
    .fetch_all(conn)
    .await?;
    for row in rows {
        lines.entry(row.landed_cost_id).or_default().push(row);
    }
    Ok(costs
        .into_iter()
        .map(|summary| LandedCost {
            lines: lines.remove(&summary.id).unwrap_or_default(),
            summary,
        })
        .collect())
}

async fn load_one(
    conn: &mut PgConnection,
    company_id: Uuid,
    invoice_id: Uuid,
    id: Uuid,
) -> AppResult<LandedCost> {
    load(conn, company_id, invoice_id, Some(id))
        .await?
        .pop()
        .ok_or(AppError::NotFound("landed cost"))
}

/// The landed costs of a supplier invoice, newest first, with those taken back.
#[utoipa::path(get, path = "/supplier-invoices/{id}/landed-costs", tag = "finance",
    params(("id" = Uuid, Path, description = "Supplier invoice ID")),
    responses((status = 200, body = Vec<LandedCost>), (status = 403, body = ErrorBody),
              (status = 404, body = ErrorBody)))]
async fn list_landed_costs(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<Vec<LandedCost>>> {
    user.require(Permission::FinanceRead)?;
    let mut conn = state.db.acquire().await?;
    let known: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM finance.supplier_invoices WHERE company_id = $1 AND id = $2)",
    )
    .bind(user.company_id)
    .bind(id)
    .fetch_one(&mut *conn)
    .await?;
    if !known {
        return Err(AppError::NotFound("supplier invoice"));
    }
    Ok(Json(load(&mut conn, user.company_id, id, None).await?))
}

/// The goods receipt lines costs can be spread over, of the newest receipts first.
#[utoipa::path(get, path = "/landed-costs/receipt-lines", tag = "finance",
    params(ReceiptLinesParams),
    responses((status = 200, body = Vec<ReceiptLineOption>), (status = 403, body = ErrorBody)))]
async fn list_landed_cost_receipt_lines(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(p): Query<ReceiptLinesParams>,
) -> AppResult<Json<Vec<ReceiptLineOption>>> {
    user.require(Permission::FinanceRead)?;
    let q =
        p.q.as_deref()
            .map(str::trim)
            .unwrap_or_default()
            .replace('\\', "\\\\")
            .replace('%', "\\%")
            .replace('_', "\\_");
    let mut conn = state.db.acquire().await?;
    let rows: Vec<ReceiptLineOption> = sqlx::query_as(
        "WITH lines AS (
             SELECT grl.id, grl.created_at AS line_created_at, gr.id AS goods_receipt_id,
                    gr.number AS goods_receipt_number, gr.received_date,
                    po.number AS purchase_order_number, s.name AS supplier_name, grl.product_id,
                    p.code AS product_code, p.name AS product_name,
                    grl.quantity_received AS quantity, round(COALESCE(grl.value, 0), 2) AS value,
                    grl.quantity_received * p.weight_g AS weight_g,
                    dense_rank() OVER (ORDER BY gr.received_date DESC, gr.id DESC) AS nth
               FROM purchasing.goods_receipt_lines grl
               JOIN purchasing.goods_receipts gr ON gr.id = grl.goods_receipt_id
               JOIN purchasing.purchase_orders po ON po.id = gr.purchase_order_id
               JOIN purchasing.suppliers s ON s.id = po.supplier_id
               JOIN products.products p ON p.id = grl.product_id
              WHERE gr.company_id = $1
                AND ($2 = '' OR gr.number ILIKE '%' || $2 || '%' OR po.number ILIKE '%' || $2 || '%'
                     OR s.name ILIKE '%' || $2 || '%' OR p.code ILIKE '%' || $2 || '%'
                     OR p.name ILIKE '%' || $2 || '%')
                AND EXISTS (
                    SELECT 1 FROM inventory.stock_moves m
                     WHERE m.company_id = gr.company_id AND m.reference_type = 'goods_receipt'
                       AND m.reference_id = gr.id AND m.product_id = grl.product_id
                       AND m.reversed_of IS NULL
                       AND NOT EXISTS (SELECT 1 FROM inventory.stock_moves r
                                        WHERE r.company_id = m.company_id AND r.reversed_of = m.id)))
         SELECT x.*, COALESCE((
                    SELECT sum(l.amount) FROM finance.landed_cost_lines l
                      JOIN finance.landed_costs c
                        ON c.company_id = l.company_id AND c.id = l.landed_cost_id
                     WHERE l.company_id = $1 AND l.goods_receipt_line_id = x.id
                       AND c.cancelled_at IS NULL), 0) AS landed_costs
           FROM lines x WHERE x.nth <= $3
          ORDER BY x.nth, x.line_created_at, x.id",
    )
    .bind(user.company_id)
    .bind(q)
    .bind(p.limit.unwrap_or(50).clamp(1, 200))
    .fetch_all(&mut *conn)
    .await?;
    Ok(Json(rows))
}

/// Spreads a free line of an approved supplier invoice over goods receipt lines (ADR 0148).
#[utoipa::path(post, path = "/supplier-invoices/{id}/lines/{line_id}/landed-cost", tag = "finance",
    params(("id" = Uuid, Path), ("line_id" = Uuid, Path)), request_body = LandedCostInput,
    responses((status = 201, body = LandedCost), (status = 403, body = ErrorBody),
              (status = 404, body = ErrorBody),
              (status = 409, body = ErrorBody, description = "Not approved, not in the ledger, or the line is spread or a fixed asset already"),
              (status = 422, body = ErrorBody)))]
async fn create_landed_cost(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, line_id)): Path<(Uuid, Uuid)>,
    Json(input): Json<LandedCostInput>,
) -> AppResult<(StatusCode, Json<LandedCost>)> {
    user.require(Permission::FinanceApprove)?;
    let mut tx = state.db.begin().await?;
    let made = create(&mut tx, &user, id, line_id, &input).await?;
    let made = load_one(&mut tx, user.company_id, id, made).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(made)))
}

/// What spreading the line would do, without doing it: the share of each receipt line, and how
/// much of it is for goods still in stock.
#[utoipa::path(post, path = "/supplier-invoices/{id}/lines/{line_id}/landed-cost/preview",
    tag = "finance",
    params(("id" = Uuid, Path), ("line_id" = Uuid, Path)), request_body = LandedCostInput,
    responses((status = 200, body = LandedCost), (status = 403, body = ErrorBody),
              (status = 404, body = ErrorBody), (status = 409, body = ErrorBody),
              (status = 422, body = ErrorBody)))]
async fn preview_landed_cost(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, line_id)): Path<(Uuid, Uuid)>,
    Json(input): Json<LandedCostInput>,
) -> AppResult<Json<LandedCost>> {
    user.require(Permission::FinanceApprove)?;
    let mut tx = state.db.begin().await?;
    let made = create(&mut tx, &user, id, line_id, &input).await?;
    let made = load_one(&mut tx, user.company_id, id, made).await?;
    tx.rollback().await?;
    Ok(Json(made))
}

/// Takes a landed cost back: the cost returns to the expense account (ADR 0148).
#[utoipa::path(post, path = "/landed-costs/{id}/cancel", tag = "finance",
    params(("id" = Uuid, Path, description = "Landed cost ID")),
    responses((status = 200, body = LandedCost), (status = 403, body = ErrorBody),
              (status = 404, body = ErrorBody),
              (status = 409, body = ErrorBody, description = "Taken back already")))]
async fn cancel_landed_cost(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<LandedCost>> {
    user.require(Permission::FinanceApprove)?;
    let mut tx = state.db.begin().await?;
    let invoice_id = cancel(&mut tx, &user, id).await?;
    let cost = load_one(&mut tx, user.company_id, invoice_id, id).await?;
    tx.commit().await?;
    Ok(Json(cost))
}

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(list_landed_costs))
        .routes(routes!(list_landed_cost_receipt_lines))
        .routes(routes!(create_landed_cost))
        .routes(routes!(preview_landed_cost))
        .routes(routes!(cancel_landed_cost))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    #[test]
    fn the_shares_add_up_to_the_amount() {
        assert_eq!(
            spread(dec!(100), &[dec!(1), dec!(1), dec!(1)]).unwrap(),
            [dec!(33.33), dec!(33.34), dec!(33.33)]
        );
        assert_eq!(
            spread(dec!(90), &[dec!(400), dec!(0), dec!(500)]).unwrap(),
            [dec!(40), dec!(0), dec!(50)]
        );
        assert_eq!(
            spread(dec!(0.01), &[dec!(1), dec!(1)])
                .unwrap()
                .iter()
                .sum::<Decimal>(),
            dec!(0.01)
        );
        assert_eq!(spread(dec!(10), &[dec!(0)]), None);
    }
}
