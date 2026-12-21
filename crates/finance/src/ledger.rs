//! Posting finance documents to the general ledger (ADR 0123, phase L2). Each posting runs in
//! the transaction of the document, so the document and its entry commit together or not at all.
//! Nothing is posted while automatic posting is off for the company.
//!
//! A customer invoice debits the receivable for the gross amount and credits revenue and VAT;
//! a credit note does the opposite. Revenue goes to the account of `sales_services` for service
//! products and of `sales_goods` for everything else, by product, product family or company. VAT
//! goes by the sales tax mapping of the document's VAT regime and the line's rate (rate 0 for the
//! regimes without VAT).

use std::collections::BTreeMap;

use chrono::NaiveDate;
use rust_decimal::{Decimal, RoundingStrategy};
use sqlx::{FromRow, PgConnection};
use tradocraft_accounting as accounting;
use tradocraft_accounting::{LineInput, NewEntry, ProductRef, Source, TaxMapping};
use tradocraft_core::{
    exchange_rates, today, vat::vat_exempt_for_regime, AppError, AppResult, CurrentUser,
};
use tradocraft_inventory::costing;
use uuid::Uuid;

#[derive(FromRow)]
struct DocumentRow {
    kind: String,
    number: Option<String>,
    customer_id: Uuid,
    customer_name: String,
    currency: String,
    document_date: NaiveDate,
    due_date: Option<NaiveDate>,
    vat_regime: String,
}

#[derive(FromRow)]
struct LineRow {
    product_id: Option<Uuid>,
    product_code: String,
    product_type: Option<String>,
    family_id: Option<Uuid>,
    net_total: Decimal,
    vat_rate: Decimal,
    vat_total: Decimal,
}

fn money(value: Decimal) -> Decimal {
    value.round_dp_with_strategy(2, RoundingStrategy::MidpointAwayFromZero)
}

/// One line of the entry before it becomes a [`LineInput`]: `amount` in the document currency,
/// positive for a debit and negative for a credit.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Leg {
    pub account_id: Uuid,
    pub label: String,
    pub amount: Decimal,
    pub tax_code: Option<String>,
    pub tax_tags: Vec<String>,
    pub partner: bool,
}

/// Turns the legs into entry lines in the company currency at `rate`. Each leg is converted on
/// its own; the last leg (the receivable or payable) takes the rest, so the entry balances in the
/// company currency whatever the rounding. Legs worth nothing in the company currency are left
/// out.
pub(crate) fn to_lines(
    legs: Vec<Leg>,
    rate: Decimal,
    currency: Option<&str>,
    partner: (&str, Uuid),
    due_date: Option<NaiveDate>,
) -> Vec<LineInput> {
    let count = legs.len();
    let mut balance = Decimal::ZERO;
    let mut lines = Vec::with_capacity(count);
    for (i, leg) in legs.into_iter().enumerate() {
        let company = if i + 1 == count {
            -balance
        } else {
            money(leg.amount * rate)
        };
        balance += company;
        if company.is_zero() {
            continue;
        }
        lines.push(LineInput {
            account_id: leg.account_id,
            label: leg.label,
            debit: company.max(Decimal::ZERO),
            credit: (-company).max(Decimal::ZERO),
            currency: currency.map(str::to_string),
            amount_currency: currency.map(|_| leg.amount),
            rate: currency.map(|_| rate),
            partner_type: leg.partner.then(|| partner.0.to_string()),
            partner_id: leg.partner.then_some(partner.1),
            tax_code: leg.tax_code.filter(|c| !c.is_empty()),
            tax_tags: leg.tax_tags,
            due_date: if leg.partner { due_date } else { None },
            analytics: vec![],
        });
    }
    lines
}

/// Posts a customer invoice or credit note that was just posted. Does nothing while automatic
/// posting is off, or for a document worth nothing.
pub(crate) async fn post_customer_document(
    conn: &mut PgConnection,
    user: &CurrentUser,
    id: Uuid,
) -> AppResult<()> {
    let company_id = user.company_id;
    if !accounting::posting_active(&mut *conn, company_id).await? {
        return Ok(());
    }
    let doc: DocumentRow = sqlx::query_as(
        "SELECT kind, number, customer_id, customer_name, currency::text AS currency,
                document_date, due_date, vat_regime
           FROM finance.customer_documents WHERE company_id = $1 AND id = $2",
    )
    .bind(company_id)
    .bind(id)
    .fetch_one(&mut *conn)
    .await?;
    let rows: Vec<LineRow> = sqlx::query_as(
        "SELECT l.product_id, l.product_code, p.product_type, p.family_id,
                l.net_total, l.vat_rate, l.vat_total
           FROM finance.customer_document_lines l
           LEFT JOIN products.products p ON p.id = l.product_id
          WHERE l.document_id = $1 ORDER BY l.position",
    )
    .bind(id)
    .fetch_all(&mut *conn)
    .await?;
    let exempt = vat_exempt_for_regime(&doc.vat_regime);
    // An invoice credits revenue and VAT; a credit note debits them.
    let sign = if doc.kind == "credit_note" {
        Decimal::ONE
    } else {
        -Decimal::ONE
    };
    let mut taxes: BTreeMap<Decimal, TaxMapping> = BTreeMap::new();
    let mut revenue: BTreeMap<(Uuid, Decimal), Decimal> = BTreeMap::new();
    let mut vat: BTreeMap<Decimal, Decimal> = BTreeMap::new();
    for row in &rows {
        let rate = if exempt { Decimal::ZERO } else { row.vat_rate };
        if let std::collections::btree_map::Entry::Vacant(slot) = taxes.entry(rate) {
            slot.insert(
                accounting::tax_for(&mut *conn, company_id, "sales", &doc.vat_regime, rate).await?,
            );
        }
        let role = if row.product_type.as_deref() == Some("service") {
            "sales_services"
        } else {
            "sales_goods"
        };
        let product = row.product_id.map(|pid| ProductRef {
            id: pid,
            family_id: row.family_id,
            code: &row.product_code,
        });
        let account = accounting::account_for(&mut *conn, company_id, role, product).await?;
        *revenue.entry((account, rate)).or_default() += row.net_total;
        *vat.entry(rate).or_default() += row.vat_total;
    }
    let mut legs = Vec::new();
    for ((account_id, rate), net) in revenue {
        let tax = &taxes[&rate];
        legs.push(Leg {
            account_id,
            label: String::new(),
            amount: sign * net,
            tax_code: Some(tax.tax_code.clone()),
            tax_tags: tax.base_tags.clone(),
            partner: false,
        });
    }
    for (rate, amount) in vat {
        if amount.is_zero() {
            continue;
        }
        let tax = &taxes[&rate];
        let account_id = tax.account_id.ok_or_else(|| {
            AppError::Validation(format!(
                "the VAT mapping for sales, {}, {}% has no account: add one in the accounting settings",
                doc.vat_regime,
                rate.normalize()
            ))
        })?;
        legs.push(Leg {
            account_id,
            label: format!("VAT {}%", rate.normalize()),
            amount: sign * amount,
            tax_code: Some(tax.tax_code.clone()),
            tax_tags: tax.tax_tags.clone(),
            partner: false,
        });
    }
    if legs.iter().all(|l| l.amount.is_zero()) {
        return Ok(());
    }
    let gross: Decimal = -legs.iter().map(|l| l.amount).sum::<Decimal>();
    let number = doc.number.clone().unwrap_or_default();
    let receivable = accounting::account_for(&mut *conn, company_id, "receivable", None).await?;
    legs.push(Leg {
        account_id: receivable,
        label: number.clone(),
        amount: gross,
        tax_code: None,
        tax_tags: vec![],
        partner: true,
    });
    let company_currency = exchange_rates::company_currency(&mut *conn, company_id).await?;
    let foreign = doc.currency != company_currency;
    let rate =
        exchange_rates::rate_on(&mut *conn, company_id, &doc.currency, doc.document_date).await?;
    let lines = to_lines(
        legs,
        rate,
        foreign.then_some(doc.currency.as_str()),
        ("customer", doc.customer_id),
        doc.due_date,
    );
    if lines.is_empty() {
        return Ok(());
    }
    let journal_id = accounting::journal_of_kind(&mut *conn, company_id, "sales").await?;
    accounting::post_entry(
        &mut *conn,
        user,
        NewEntry {
            journal_id,
            entry_date: doc.document_date,
            reference: number,
            memo: doc.customer_name,
            source: Some(Source {
                kind: if doc.kind == "credit_note" {
                    "customer_credit_note".into()
                } else {
                    "customer_invoice".into()
                },
                id,
                purpose: String::new(),
            }),
            lines,
        },
    )
    .await?;
    Ok(())
}

/// What a supplier invoice approval changes in the ledger: posting it, or withdrawing it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Approval {
    Approved,
    Withdrawn,
}

#[derive(FromRow)]
struct ProductRow {
    id: Uuid,
    code: String,
    family_id: Option<Uuid>,
}

async fn products(conn: &mut PgConnection, ids: &[Uuid]) -> AppResult<BTreeMap<Uuid, ProductRow>> {
    let rows: Vec<ProductRow> =
        sqlx::query_as("SELECT id, code, family_id FROM products.products WHERE id = ANY($1)")
            .bind(ids)
            .fetch_all(conn)
            .await?;
    Ok(rows.into_iter().map(|p| (p.id, p)).collect())
}

/// One line of a supplier invoice entry, in the company currency (positive: debit). `foreign` is
/// the amount in the invoice currency when that is another currency.
struct Part {
    account_id: Uuid,
    label: String,
    amount: Decimal,
    foreign: Option<Decimal>,
    tax_code: Option<String>,
    tax_tags: Vec<String>,
    partner: bool,
}

/// Posts the approval of a supplier invoice, or its withdrawal, in the purchase journal. Does
/// nothing while automatic posting is off; a withdrawal posts only when the approval it undoes was
/// posted. `revalued_after` is the last revaluation of the invoice's lines before the call that
/// booked this one (see `costing::last_invoice_revaluation`).
///
/// The payable is credited with the gross amount and VAT receivable debited per rate, both at the
/// rate of the invoice date. A line of an order debits goods received not invoiced with what its
/// receipts credited there for the units it bills; a free line debits purchase expense. Stock is
/// debited with what the approval added to the stock value, and the price difference account
/// takes the rest: the share of the price difference already issued, an exchange difference
/// between receipt and invoice, and rounding. A withdrawal posts the same with the sides swapped
/// and the stock part as the withdrawal booked it.
pub(crate) async fn post_supplier_invoice(
    conn: &mut PgConnection,
    user: &CurrentUser,
    inv: &crate::invoices::InvoiceSummary,
    lines: &[crate::invoices::InvoiceLine],
    approval: Approval,
    revalued_after: i64,
) -> AppResult<()> {
    let company_id = user.company_id;
    if !accounting::posting_active(&mut *conn, company_id).await? {
        return Ok(());
    }
    // How many approvals and withdrawals of this invoice the ledger has, to name the next entry
    // and to post a withdrawal only for an approval it has.
    let (approvals, withdrawals): (i64, i64) = sqlx::query_as(
        "SELECT count(*) FILTER (WHERE purpose LIKE 'approval%'),
                count(*) FILTER (WHERE purpose LIKE 'withdrawal%')
           FROM accounting.journal_entries
          WHERE company_id = $1 AND source_type = 'supplier_invoice' AND source_id = $2",
    )
    .bind(company_id)
    .bind(inv.id)
    .fetch_one(&mut *conn)
    .await?;
    if approval == Approval::Withdrawn && approvals <= withdrawals {
        return Ok(());
    }
    let sign = match approval {
        Approval::Approved => Decimal::ONE,
        Approval::Withdrawn => -Decimal::ONE,
    };
    let company_currency = exchange_rates::company_currency(&mut *conn, company_id).await?;
    let foreign = inv.currency != company_currency;
    let rate =
        exchange_rates::rate_on(&mut *conn, company_id, &inv.currency, inv.invoice_date).await?;
    let convert = |v: Decimal| money(v * rate);
    let line_ids: Vec<Uuid> = lines.iter().map(|l| l.id).collect();
    let revaluations =
        costing::invoice_revaluations(&mut *conn, company_id, &line_ids, revalued_after).await?;
    let mut product_ids: Vec<Uuid> = lines.iter().filter_map(|l| l.product_id).collect();
    product_ids.extend(revaluations.iter().map(|r| r.0));
    let products = products(&mut *conn, &product_ids).await?;
    let product_ref = |id: Option<Uuid>| {
        id.and_then(|id| products.get(&id)).map(|p| ProductRef {
            id: p.id,
            family_id: p.family_id,
            code: &p.code,
        })
    };

    // Goods received not invoiced: the receipts' value per unit of each order line.
    let received: BTreeMap<Uuid, (Decimal, Decimal)> = match inv.purchase_order_id {
        Some(po) => tradocraft_purchasing::receipts::received_values(&mut *conn, company_id, po)
            .await?
            .into_iter()
            .map(|(line, quantity, value)| (line, (quantity, value)))
            .collect(),
        None => BTreeMap::new(),
    };
    let mut parts: Vec<Part> = Vec::new();
    let mut taxes: BTreeMap<Decimal, TaxMapping> = BTreeMap::new();
    let mut vat: BTreeMap<Decimal, Decimal> = BTreeMap::new();
    let mut base: BTreeMap<(Uuid, Decimal), (Decimal, Decimal)> = BTreeMap::new();
    let mut grni_total = Decimal::ZERO;
    let mut grni_base: BTreeMap<Decimal, Decimal> = BTreeMap::new();
    for l in lines {
        if let std::collections::btree_map::Entry::Vacant(slot) = taxes.entry(l.vat_rate) {
            slot.insert(
                accounting::tax_for(&mut *conn, company_id, "purchase", "domestic", l.vat_rate)
                    .await?,
            );
        }
        *vat.entry(l.vat_rate).or_default() += l.line_vat;
        match l.purchase_order_line_id.and_then(|p| received.get(&p)) {
            Some((quantity, value)) if *quantity > Decimal::ZERO => {
                let amount = money(*value * l.quantity / *quantity);
                grni_total += amount;
                *grni_base.entry(l.vat_rate).or_default() += amount;
            }
            _ => {
                let account = accounting::account_for(
                    &mut *conn,
                    company_id,
                    "purchase_expense",
                    product_ref(l.product_id),
                )
                .await?;
                let slot = base.entry((account, l.vat_rate)).or_default();
                slot.0 += convert(l.line_net);
                slot.1 += l.line_net;
            }
        }
    }
    if !grni_total.is_zero() {
        let grni =
            accounting::account_for(&mut *conn, company_id, "goods_received_not_invoiced", None)
                .await?;
        for (rate, amount) in grni_base {
            let tax = &taxes[&rate];
            parts.push(Part {
                account_id: grni,
                label: String::new(),
                amount,
                foreign: None,
                tax_code: Some(tax.tax_code.clone()),
                tax_tags: tax.base_tags.clone(),
                partner: false,
            });
        }
    }
    for ((account_id, rate), (amount, net)) in base {
        let tax = &taxes[&rate];
        parts.push(Part {
            account_id,
            label: String::new(),
            amount,
            foreign: Some(net),
            tax_code: Some(tax.tax_code.clone()),
            tax_tags: tax.base_tags.clone(),
            partner: false,
        });
    }
    for (rate, amount) in vat {
        if amount.is_zero() {
            continue;
        }
        let tax = &taxes[&rate];
        let account_id = tax.account_id.ok_or_else(|| {
            AppError::Validation(format!(
                "the VAT mapping for purchase, domestic, {}% has no account: add one in the accounting settings",
                rate.normalize()
            ))
        })?;
        parts.push(Part {
            account_id,
            label: format!("VAT {}%", rate.normalize()),
            amount: convert(amount),
            foreign: Some(amount),
            tax_code: Some(tax.tax_code.clone()),
            tax_tags: tax.tax_tags.clone(),
            partner: false,
        });
    }
    // The approval's (or the withdrawal's) revaluation of the stock, as costing booked it.
    let mut stock: BTreeMap<Uuid, Decimal> = BTreeMap::new();
    for (product, amount, _) in &revaluations {
        let account =
            accounting::account_for(&mut *conn, company_id, "stock", product_ref(Some(*product)))
                .await?;
        *stock.entry(account).or_default() += money(*amount);
    }
    let payable = accounting::account_for(&mut *conn, company_id, "payable", None).await?;
    // The parts so far are the approval's; a withdrawal swaps them. The stock part is already
    // signed as booked.
    for p in &mut parts {
        p.amount *= sign;
        p.foreign = p.foreign.map(|f| f * sign);
    }
    for (account_id, amount) in stock {
        parts.push(Part {
            account_id,
            label: String::new(),
            amount,
            foreign: None,
            tax_code: None,
            tax_tags: vec![],
            partner: false,
        });
    }
    let gross = sign * convert(inv.gross_total);
    let rest: Decimal = gross - parts.iter().map(|p| p.amount).sum::<Decimal>();
    if !rest.is_zero() {
        let difference =
            accounting::account_for(&mut *conn, company_id, "price_difference", None).await?;
        parts.push(Part {
            account_id: difference,
            label: String::new(),
            amount: rest,
            foreign: None,
            tax_code: None,
            tax_tags: vec![],
            partner: false,
        });
    }
    parts.push(Part {
        account_id: payable,
        label: inv.invoice_number.clone(),
        amount: -gross,
        foreign: Some(-sign * inv.gross_total),
        tax_code: None,
        tax_tags: vec![],
        partner: true,
    });
    let entry_lines: Vec<LineInput> = parts
        .into_iter()
        .filter(|p| !p.amount.is_zero())
        .map(|p| LineInput {
            account_id: p.account_id,
            label: p.label,
            debit: p.amount.max(Decimal::ZERO),
            credit: (-p.amount).max(Decimal::ZERO),
            currency: p.foreign.filter(|_| foreign).map(|_| inv.currency.clone()),
            amount_currency: p.foreign.filter(|_| foreign),
            rate: p.foreign.filter(|_| foreign).map(|_| rate),
            partner_type: p.partner.then(|| "supplier".to_string()),
            partner_id: p.partner.then_some(inv.supplier_id),
            tax_code: p.tax_code.filter(|c| !c.is_empty()),
            tax_tags: p.tax_tags,
            due_date: p.partner.then_some(inv.due_date),
            analytics: vec![],
        })
        .collect();
    if entry_lines.is_empty() {
        return Ok(());
    }
    let journal_id = accounting::journal_of_kind(&mut *conn, company_id, "purchase").await?;
    let (purpose, entry_date) = match approval {
        Approval::Approved => (format!("approval {}", approvals + 1), inv.invoice_date),
        Approval::Withdrawn => (format!("withdrawal {}", withdrawals + 1), today()),
    };
    accounting::post_entry(
        &mut *conn,
        user,
        NewEntry {
            journal_id,
            entry_date,
            reference: inv.number.clone(),
            memo: format!("{} {}", inv.supplier_name, inv.invoice_number),
            source: Some(Source {
                kind: "supplier_invoice".into(),
                id: inv.id,
                purpose,
            }),
            lines: entry_lines,
        },
    )
    .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    fn leg(n: u128, amount: Decimal) -> Leg {
        Leg {
            account_id: Uuid::from_u128(n),
            label: String::new(),
            amount,
            tax_code: None,
            tax_tags: vec![],
            partner: n == 9,
        }
    }

    #[test]
    fn the_partner_leg_takes_the_rounding_and_the_entry_balances() {
        let legs = vec![
            leg(1, dec!(-33.33)),
            leg(2, dec!(-33.33)),
            leg(3, dec!(-7.00)),
            leg(9, dec!(73.66)),
        ];
        let lines = to_lines(
            legs,
            dec!(0.92345),
            Some("USD"),
            ("customer", Uuid::nil()),
            None,
        );
        let debit: Decimal = lines.iter().map(|l| l.debit).sum();
        let credit: Decimal = lines.iter().map(|l| l.credit).sum();
        assert_eq!(debit, credit);
        assert_eq!(lines[0].credit, dec!(30.78));
        assert_eq!(lines[3].debit, dec!(30.78) + dec!(30.78) + dec!(6.46));
        assert_eq!(lines[3].amount_currency, Some(dec!(73.66)));
        assert_eq!(lines[3].partner_type.as_deref(), Some("customer"));
        assert!(lines[0].partner_id.is_none());
    }

    #[test]
    fn a_negative_line_changes_side_and_nothing_worth_nothing_is_written() {
        let legs = vec![
            leg(1, dec!(-100)),
            leg(2, dec!(10)),
            leg(3, dec!(0)),
            leg(9, dec!(90)),
        ];
        let lines = to_lines(legs, Decimal::ONE, None, ("customer", Uuid::nil()), None);
        assert_eq!(lines.len(), 3);
        assert_eq!(lines[1].debit, dec!(10));
        assert!(lines[1].currency.is_none() && lines[1].amount_currency.is_none());
    }
}
