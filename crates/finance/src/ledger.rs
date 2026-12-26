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
use tradocraft_accounting::tags::tag_ids;
use tradocraft_accounting::{LineInput, NewEntry, ProductRef, Source, TaxMapping, VatDetail};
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
    source_invoice_id: Option<Uuid>,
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
                document_date, due_date, vat_regime, source_invoice_id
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
    let mut nets: BTreeMap<(Decimal, &str), Decimal> = BTreeMap::new();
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
        let nature = if role == "sales_services" {
            "services"
        } else {
            "goods"
        };
        *nets.entry((rate, nature)).or_default() += row.net_total;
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
    for (&rate, &amount) in &vat {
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
    // The live entries of the other side: the invoice a credit note credits, or the credit notes
    // of an invoice that reaches the ledger after them (automatic posting switched on in between).
    let related: Vec<Uuid> = match doc.source_invoice_id {
        Some(invoice) => {
            sqlx::query_scalar(
                "SELECT e.id FROM accounting.journal_entries e
                  WHERE e.company_id = $1 AND e.source_type = 'customer_invoice' AND e.source_id = $2
                    AND e.status = 'posted'
                    AND NOT EXISTS (SELECT 1 FROM accounting.journal_entries v
                                     WHERE v.company_id = e.company_id AND v.reversed_of = e.id)",
            )
            .bind(company_id)
            .bind(invoice)
            .fetch_all(&mut *conn)
            .await?
        }
        None => {
            sqlx::query_scalar(
                "SELECT e.id FROM accounting.journal_entries e
                   JOIN finance.customer_documents d
                     ON d.company_id = e.company_id AND d.id = e.source_id
                  WHERE e.company_id = $1 AND e.source_type = 'customer_credit_note'
                    AND e.status = 'posted' AND d.source_invoice_id = $2
                    AND NOT EXISTS (SELECT 1 FROM accounting.journal_entries v
                                     WHERE v.company_id = e.company_id AND v.reversed_of = e.id)",
            )
            .bind(company_id)
            .bind(id)
            .fetch_all(&mut *conn)
            .await?
        }
    };
    // Their lines are locked before this entry writes its balances, in the order reconciliation
    // takes them, so that a payment matching them at the same time cannot lock the other way.
    if !related.is_empty() {
        sqlx::query(
            "SELECT 1 FROM accounting.journal_lines
              WHERE company_id = $1 AND entry_id = ANY($2) ORDER BY id FOR UPDATE",
        )
        .bind(company_id)
        .bind(&related)
        .execute(&mut *conn)
        .await?;
    }
    // The document goes to the receivable the other side was booked on, so the two can be
    // matched even when the receivable mapping changed in between. An account deactivated since
    // is left alone: the document goes to the current mapping and both stay open, for the
    // accountant to correct (or the account to be reactivated first).
    let related_receivable: Option<Uuid> = if related.is_empty() {
        None
    } else {
        sqlx::query_scalar(
            "SELECT l.account_id FROM accounting.journal_lines l
               JOIN accounting.journal_entries e ON e.company_id = l.company_id AND e.id = l.entry_id
               JOIN accounting.accounts a ON a.company_id = l.company_id AND a.id = l.account_id
              WHERE l.company_id = $1 AND l.entry_id = ANY($2) AND l.partner_id IS NOT NULL
                AND a.active
              ORDER BY e.entry_date DESC, e.created_at DESC LIMIT 1",
        )
        .bind(company_id)
        .bind(&related)
        .fetch_optional(&mut *conn)
        .await?
    };
    let receivable = match related_receivable {
        Some(account) => account,
        None => accounting::account_for(&mut *conn, company_id, "receivable", None).await?,
    };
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
    let entry = accounting::post_entry(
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
    accounting::record_vat(
        &mut *conn,
        company_id,
        entry.id,
        "sales",
        doc.kind == "credit_note",
        doc.customer_id,
        &vat_details(&doc.vat_regime, &nets, &vat, |a| money(a * rate)),
    )
    .await?;
    // A credit note settles the invoice it credits, as far as that is still open (ADR 0135), and
    // an invoice that reaches the ledger after its credit notes is settled by them in the same way.
    if !related.is_empty() {
        let mut entries = vec![entry.id];
        entries.extend(related);
        match_partner_lines(conn, user, &entries).await?;
    }
    Ok(())
}

/// Matches customer and supplier credit notes with the invoices they credit where both are in the
/// ledger and still open (a supplier invoice may be posted by the backfill after its credit note):
/// the backfill runs it last, so that a pair posted at the same time by two transactions, each
/// before the other was committed, is matched by the next run.
pub(crate) async fn match_open_credit_notes(
    conn: &mut PgConnection,
    user: &CurrentUser,
) -> AppResult<()> {
    let pairs: Vec<(Uuid, Uuid, bool)> = sqlx::query_as(
        "SELECT e.id, c.id, d.note_source = 'supplier_credit_note' FROM (
                SELECT d.company_id, 'customer_credit_note' AS note_source, d.id AS note_id,
                       'customer_invoice' AS invoice_source, d.source_invoice_id AS invoice_id
                  FROM finance.customer_documents d WHERE d.company_id = $1
                UNION ALL
                SELECT v.company_id, 'supplier_credit_note', v.id, 'supplier_invoice',
                       v.credited_invoice_id
                  FROM finance.supplier_invoices v
                 WHERE v.company_id = $1 AND v.kind = 'credit_note' AND v.status = 'approved'
                ) d
           JOIN accounting.journal_entries c
             ON c.company_id = d.company_id AND c.source_type = d.note_source
            AND c.source_id = d.note_id AND c.status = 'posted'
           JOIN accounting.journal_entries e
             ON e.company_id = d.company_id AND e.source_type = d.invoice_source
            AND e.source_id = d.invoice_id AND e.status = 'posted'
          WHERE EXISTS (SELECT 1 FROM accounting.journal_lines l
                          JOIN accounting.line_residuals r
                            ON r.company_id = l.company_id AND r.line_id = l.id
                         WHERE l.company_id = c.company_id AND l.entry_id = c.id
                           AND l.partner_id IS NOT NULL AND r.residual <> 0)
            AND EXISTS (SELECT 1 FROM accounting.journal_lines l
                          JOIN accounting.line_residuals r
                            ON r.company_id = l.company_id AND r.line_id = l.id
                         WHERE l.company_id = e.company_id AND l.entry_id = e.id
                           AND l.partner_id IS NOT NULL AND r.residual <> 0)
          ORDER BY e.id, c.id",
    )
    .bind(user.company_id)
    .fetch_all(&mut *conn)
    .await?;
    let mut by_invoice: BTreeMap<Uuid, Vec<Uuid>> = BTreeMap::new();
    for (invoice, credit, supplier) in pairs {
        if !supplier {
            by_invoice.entry(invoice).or_default().push(credit);
            continue;
        }
        // Each supplier credit note is matched on its own, as its withdrawal undoes only its own
        // match, and not while a payment run holds one of the two: the run pays what it took.
        let entries = [invoice, credit];
        sqlx::query(
            "SELECT 1 FROM accounting.journal_lines
              WHERE company_id = $1 AND entry_id = ANY($2) ORDER BY id FOR UPDATE",
        )
        .bind(user.company_id)
        .bind(&entries[..])
        .execute(&mut *conn)
        .await?;
        let in_run: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM finance.payment_run_items i
                              JOIN accounting.journal_lines l
                                ON l.company_id = i.company_id AND l.id = i.line_id
                             WHERE i.company_id = $1 AND i.live AND l.entry_id = ANY($2))",
        )
        .bind(user.company_id)
        .bind(&entries[..])
        .fetch_one(&mut *conn)
        .await?;
        if !in_run {
            match_partner_lines(conn, user, &entries).await?;
        }
    }
    for (invoice, credits) in by_invoice {
        let mut entries = vec![invoice];
        entries.extend(credits);
        match_partner_lines(conn, user, &entries).await?;
    }
    Ok(())
}

/// Matches the open partner lines of the given entries with each other, per account and partner,
/// where some are open on each side.
pub(crate) async fn match_partner_lines(
    conn: &mut PgConnection,
    user: &CurrentUser,
    entry_ids: &[Uuid],
) -> AppResult<()> {
    // Lock the lines in the order reconciliation does, so a payment matched at the same time is
    // waited for and what it took is read below.
    sqlx::query(
        "SELECT 1 FROM accounting.journal_lines
          WHERE company_id = $1 AND entry_id = ANY($2) ORDER BY id FOR UPDATE",
    )
    .bind(user.company_id)
    .bind(entry_ids)
    .execute(&mut *conn)
    .await?;
    let lines: Vec<(Uuid, Uuid, Uuid, bool)> = sqlx::query_as(
        "SELECT l.id, l.account_id, l.partner_id,
                CASE WHEN r.residual <> 0 THEN r.residual > 0 ELSE r.residual_currency > 0 END
           FROM accounting.journal_lines l
           JOIN accounting.line_residuals r ON r.company_id = l.company_id AND r.line_id = l.id
           JOIN accounting.journal_entries e ON e.company_id = l.company_id AND e.id = l.entry_id
          WHERE l.company_id = $1 AND l.entry_id = ANY($2) AND l.partner_id IS NOT NULL
            AND e.status = 'posted'
            AND NOT EXISTS (SELECT 1 FROM accounting.journal_entries v
                             WHERE v.company_id = e.company_id AND v.reversed_of = e.id)
            AND (r.residual <> 0 OR COALESCE(r.residual_currency, 0) <> 0)
          ORDER BY l.id",
    )
    .bind(user.company_id)
    .bind(entry_ids)
    .fetch_all(&mut *conn)
    .await?;
    let mut groups: BTreeMap<(Uuid, Uuid), (Vec<Uuid>, bool, bool)> = BTreeMap::new();
    for (id, account, partner, debit) in lines {
        let g = groups.entry((account, partner)).or_default();
        g.0.push(id);
        if debit {
            g.1 = true;
        } else {
            g.2 = true;
        }
    }
    for (ids, debits, credits) in groups.into_values() {
        if debits && credits {
            accounting::reconcile(&mut *conn, user, &ids).await?;
        }
    }
    Ok(())
}

/// The label of the lines that carry what an approval or a withdrawal changed in the stock value.
/// A withdrawal reverses every other line of the approval as it was posted, and these as the
/// withdrawal revalued the stock.
pub(crate) const REVALUATION_LABEL: &str = "Stock revaluation";

const SUPPLIER_INVOICE_SOURCE: &str = "supplier_invoice";

/// A product as the account mappings need it.
#[derive(FromRow)]
pub(crate) struct ProductRow {
    id: Uuid,
    code: String,
    family_id: Option<Uuid>,
}

pub(crate) async fn products(
    conn: &mut PgConnection,
    ids: &[Uuid],
) -> AppResult<BTreeMap<Uuid, ProductRow>> {
    let rows: Vec<ProductRow> =
        sqlx::query_as("SELECT id, code, family_id FROM products.products WHERE id = ANY($1)")
            .bind(ids)
            .fetch_all(conn)
            .await?;
    Ok(rows.into_iter().map(|p| (p.id, p)).collect())
}

pub(crate) fn product_ref(
    products: &BTreeMap<Uuid, ProductRow>,
    id: Option<Uuid>,
) -> Option<ProductRef<'_>> {
    id.and_then(|id| products.get(&id)).map(|p| ProductRef {
        id: p.id,
        family_id: p.family_id,
        code: &p.code,
    })
}

/// Account, VAT rate and analytic accounts of invoice lines that become one entry line.
type BaseKey = (Uuid, Decimal, Vec<Uuid>);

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
    analytics: Vec<Uuid>,
}

impl Part {
    fn plain(account_id: Uuid, label: &str, amount: Decimal) -> Part {
        Part {
            account_id,
            label: label.to_string(),
            amount,
            foreign: None,
            tax_code: None,
            tax_tags: vec![],
            partner: false,
            analytics: vec![],
        }
    }
}

/// The analytic accounts of what an entry leaves for the price difference account: those of the lines
/// that bill an order (of every line without them) when they agree, else none.
fn shared_analytics(lines: &[crate::invoices::InvoiceLine]) -> Vec<Uuid> {
    let on_order = lines.iter().any(|l| l.purchase_order_line_id.is_some());
    let mut sets = lines
        .iter()
        .filter(|l| !on_order || l.purchase_order_line_id.is_some())
        .map(|l| tag_ids(&l.analytics));
    let first = sets.next().unwrap_or_default();
    if sets.all(|s| s == first) {
        first
    } else {
        vec![]
    }
}

/// The value of the first `units` of an order line's posted receipt lines, oldest first, and the
/// goods received not invoiced account of the receipt line holding the last of those units.
pub(crate) fn value_of_first(
    received: &[(Decimal, Decimal, Uuid)],
    units: Decimal,
) -> (Decimal, Option<Uuid>) {
    let mut left = units;
    let mut value = Decimal::ZERO;
    let mut account = None;
    for (quantity, line_value, grni) in received {
        if left <= Decimal::ZERO {
            break;
        }
        if *quantity <= Decimal::ZERO {
            continue;
        }
        let take = left.min(*quantity);
        value += *line_value * take / *quantity;
        account = Some(*grni);
        left -= take;
    }
    (value, account)
}

/// The revaluation lines of an approval or withdrawal: what costing booked for the lines of the
/// reference type `kind` after `revalued_after`, per stock account.
async fn revaluation_parts(
    conn: &mut PgConnection,
    company_id: Uuid,
    kind: &str,
    line_ids: &[Uuid],
    revalued_after: i64,
) -> AppResult<Vec<Part>> {
    let revaluations =
        costing::revaluations(&mut *conn, company_id, kind, line_ids, revalued_after).await?;
    let ids: Vec<Uuid> = revaluations.iter().map(|r| r.0).collect();
    let products = products(&mut *conn, &ids).await?;
    let mut stock: BTreeMap<Uuid, Decimal> = BTreeMap::new();
    for (product, amount, _) in &revaluations {
        let account = accounting::account_for(
            &mut *conn,
            company_id,
            "stock",
            product_ref(&products, Some(*product)),
        )
        .await?;
        *stock.entry(account).or_default() += *amount;
    }
    Ok(stock
        .into_iter()
        .map(|(account, amount)| Part::plain(account, REVALUATION_LABEL, money(amount)))
        .collect())
}

/// Turns the parts into entry lines and posts them in the purchase journal. None when nothing is
/// left to post.
#[allow(clippy::too_many_arguments)]
async fn post_parts(
    conn: &mut PgConnection,
    user: &CurrentUser,
    inv: &crate::invoices::InvoiceSummary,
    mut parts: Vec<Part>,
    rest_analytics: Vec<Uuid>,
    rate: Option<Decimal>,
    purpose: String,
    entry_date: NaiveDate,
) -> AppResult<Option<Uuid>> {
    let company_id = user.company_id;
    // The price difference account takes what is left: the share of a price difference that was
    // already issued, an exchange difference between receipt and invoice, and rounding.
    let rest: Decimal = -parts.iter().map(|p| p.amount).sum::<Decimal>();
    if !rest.is_zero() {
        let difference =
            accounting::account_for(&mut *conn, company_id, "price_difference", None).await?;
        parts.push(Part {
            analytics: rest_analytics,
            ..Part::plain(difference, "", rest)
        });
    }
    let lines: Vec<LineInput> = parts
        .into_iter()
        .filter(|p| !p.amount.is_zero())
        .map(|p| {
            let foreign = p.foreign.zip(rate);
            LineInput {
                account_id: p.account_id,
                label: p.label,
                debit: p.amount.max(Decimal::ZERO),
                credit: (-p.amount).max(Decimal::ZERO),
                currency: foreign.map(|_| inv.currency.clone()),
                amount_currency: foreign.map(|f| f.0),
                rate: foreign.map(|f| f.1),
                partner_type: p.partner.then(|| "supplier".to_string()),
                partner_id: p.partner.then_some(inv.supplier_id),
                tax_code: p.tax_code.filter(|c| !c.is_empty()),
                tax_tags: p.tax_tags,
                due_date: p.partner.then_some(inv.due_date),
                analytics: p.analytics,
            }
        })
        .collect();
    if lines.is_empty() {
        return Ok(None);
    }
    let journal_id = accounting::journal_of_kind(&mut *conn, company_id, "purchase").await?;
    let entry = accounting::posting::post_document_entry(
        &mut *conn,
        user,
        NewEntry {
            journal_id,
            entry_date,
            reference: inv.number.clone(),
            memo: format!("{} {}", inv.supplier_name, inv.invoice_number),
            source: Some(Source {
                kind: crate::invoices::source_of(&inv.kind).into(),
                id: inv.id,
                purpose,
            }),
            lines,
        },
    )
    .await?;
    Ok(Some(entry.id))
}

/// The VAT figures of a document in the company currency, from its net amounts per rate and kind of
/// supply and the VAT that was booked per rate.
fn vat_details(
    vat_regime: &str,
    nets: &BTreeMap<(Decimal, &str), Decimal>,
    vat: &BTreeMap<Decimal, Decimal>,
    convert: impl Fn(Decimal) -> Decimal,
) -> Vec<VatDetail> {
    let mut out = Vec::new();
    for (rate, amount) in vat {
        let of_rate: Vec<(&str, Decimal)> = nets
            .iter()
            .filter(|((r, _), _)| r == rate)
            .map(|((_, nature), net)| (*nature, *net))
            .collect();
        let shares: Vec<Decimal> = of_rate.iter().map(|x| x.1).collect();
        let parts = accounting::vat_details::split(convert(*amount), &shares);
        for ((nature, net), vat) in of_rate.into_iter().zip(parts) {
            out.push(VatDetail {
                vat_regime: vat_regime.to_string(),
                vat_rate: *rate,
                nature: nature.to_string(),
                base: convert(net),
                vat,
            });
        }
    }
    out
}

/// The VAT figures of a supplier invoice or credit note, with the VAT the company owes itself.
fn purchase_vat(
    inv: &crate::invoices::InvoiceSummary,
    lines: &[crate::invoices::InvoiceLine],
    convert: impl Fn(Decimal) -> Decimal,
) -> Vec<VatDetail> {
    let mut nets: BTreeMap<(Decimal, &str), Decimal> = BTreeMap::new();
    let mut vat: BTreeMap<Decimal, Decimal> = BTreeMap::new();
    for l in lines {
        *nets.entry((mapped_rate(l), l.nature.as_str())).or_default() += l.line_net;
        *vat.entry(mapped_rate(l)).or_default() += l.line_vat;
    }
    for (rate, amount) in crate::invoices::reverse_charge(lines) {
        *vat.entry(rate).or_default() += amount;
    }
    vat_details(&inv.vat_regime, &nets, &vat, convert)
}

/// The rate of the VAT mapping of a line: what the supplier charged, or what the company owes
/// itself. One of the two is 0.
fn mapped_rate(l: &crate::invoices::InvoiceLine) -> Decimal {
    l.vat_rate.max(l.reverse_charge_rate)
}

/// The VAT a company owes itself on what a supplier charged none on: deductible on one account and
/// due on the other, for the same amount, so the payable stays what the supplier asks. `sign` is
/// -1 for a credit note.
fn reverse_charge_parts(
    inv: &crate::invoices::InvoiceSummary,
    lines: &[crate::invoices::InvoiceLine],
    taxes: &BTreeMap<Decimal, TaxMapping>,
    sign: Decimal,
    convert: impl Fn(Decimal) -> Decimal,
) -> AppResult<Vec<Part>> {
    let mut parts = Vec::new();
    for (rate, amount) in crate::invoices::reverse_charge(lines) {
        if amount.is_zero() {
            continue;
        }
        let tax = &taxes[&rate];
        let (Some(deductible), Some(due)) = (tax.account_id, tax.due_account_id) else {
            return Err(AppError::Validation(format!(
                "the VAT mapping for purchase, {}, {}% needs an account for the deductible VAT and one for the VAT due: add them in the accounting settings",
                inv.vat_regime,
                rate.normalize()
            )));
        };
        for (account_id, tags, sign) in [
            (deductible, &tax.tax_tags, sign),
            (due, &tax.due_tags, -sign),
        ] {
            parts.push(Part {
                account_id,
                label: format!("VAT {}%", rate.normalize()),
                amount: sign * convert(amount),
                foreign: Some(sign * amount),
                tax_code: Some(tax.tax_code.clone()),
                tax_tags: tags.clone(),
                partner: false,
                analytics: vec![],
            });
        }
    }
    Ok(parts)
}

/// Posts the approval of a supplier invoice in the purchase journal, dated on the invoice date.
/// Does nothing while automatic posting is off. `revalued_after` is the last revaluation of the
/// invoice's lines before the approval revalued the stock (see
/// `costing::last_revaluation`).
///
/// The payable is credited with the gross amount and VAT receivable debited per rate, at the rate
/// of the invoice date. A line of an order clears goods received not invoiced for the units of
/// receipts that were posted: the value of the first units of the order line's posted receipts
/// that the approved lines now bill, less what those lines cleared before, so the approvals of an
/// order line together clear what its receipts credited, in any order of approvals and disputes.
/// Units of receipts that were not posted (booked before automatic posting) never reached goods
/// received not invoiced: their receipt value goes to stock. A free line debits purchase expense.
/// Stock takes the revaluation the approval booked, and the price difference account the rest.
pub(crate) async fn post_supplier_invoice_approval(
    conn: &mut PgConnection,
    user: &CurrentUser,
    inv: &crate::invoices::InvoiceSummary,
    lines: &[crate::invoices::InvoiceLine],
    revalued_after: i64,
) -> AppResult<()> {
    let company_id = user.company_id;
    if !accounting::posting_active(&mut *conn, company_id).await? {
        return Ok(());
    }
    let approvals: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM accounting.journal_entries
          WHERE company_id = $1 AND source_type = $2 AND source_id = $3
            AND purpose LIKE 'approval %'",
    )
    .bind(company_id)
    .bind(SUPPLIER_INVOICE_SOURCE)
    .bind(inv.id)
    .fetch_one(&mut *conn)
    .await?;
    let company_currency = exchange_rates::company_currency(&mut *conn, company_id).await?;
    let rate =
        exchange_rates::rate_on(&mut *conn, company_id, &inv.currency, inv.invoice_date).await?;
    let foreign_rate = (inv.currency != company_currency).then_some(rate);
    let convert = |v: Decimal| money(v * rate);
    let product_ids: Vec<Uuid> = lines.iter().filter_map(|l| l.product_id).collect();
    let products = products(&mut *conn, &product_ids).await?;

    // The order's receipt lines: the posted ones per order line, oldest first, and the value per
    // unit of the ones that were not posted.
    let mut posted: BTreeMap<Uuid, Vec<(Decimal, Decimal, Uuid)>> = BTreeMap::new();
    let mut unposted: BTreeMap<Uuid, (Decimal, Decimal)> = BTreeMap::new();
    // What the other approved invoices of the order cleared per order line: (units, value).
    let mut cleared: BTreeMap<Uuid, (Decimal, Decimal)> = BTreeMap::new();
    if let Some(po) = inv.purchase_order_id {
        for r in
            tradocraft_purchasing::receipts::received_values(&mut *conn, company_id, po).await?
        {
            match r.grni_account_id {
                Some(account) => posted
                    .entry(r.po_line_id)
                    .or_default()
                    .push((r.quantity, r.value, account)),
                None => {
                    let slot = unposted.entry(r.po_line_id).or_default();
                    slot.0 += r.quantity;
                    slot.1 += r.value;
                }
            }
        }
        let rows: Vec<(Uuid, Decimal, Decimal)> = sqlx::query_as(
            "SELECT l.purchase_order_line_id, SUM(l.grni_quantity), SUM(l.grni_value)
               FROM finance.supplier_invoice_lines l
               JOIN finance.supplier_invoices i ON i.id = l.invoice_id
              WHERE i.company_id = $1 AND i.purchase_order_id = $2 AND i.id <> $3
                AND i.status = 'approved' AND l.purchase_order_line_id IS NOT NULL
              GROUP BY l.purchase_order_line_id",
        )
        .bind(company_id)
        .bind(po)
        .bind(inv.id)
        .fetch_all(&mut *conn)
        .await?;
        cleared = rows.into_iter().map(|(l, q, v)| (l, (q, v))).collect();
    }

    let mut parts: Vec<Part> = Vec::new();
    let mut taxes: BTreeMap<Decimal, TaxMapping> = BTreeMap::new();
    let mut vat: BTreeMap<Decimal, Decimal> = BTreeMap::new();
    // Amounts: (company currency, invoice currency or None)
    let mut base: BTreeMap<BaseKey, (Decimal, Option<Decimal>)> = BTreeMap::new();
    let mut stock: BTreeMap<Uuid, Decimal> = BTreeMap::new();
    for l in lines {
        if let std::collections::btree_map::Entry::Vacant(slot) = taxes.entry(mapped_rate(l)) {
            slot.insert(
                accounting::tax_for(
                    &mut *conn,
                    company_id,
                    "purchase",
                    &inv.vat_regime,
                    mapped_rate(l),
                )
                .await?,
            );
        }
        *vat.entry(l.vat_rate).or_default() += l.line_vat;
        let Some(po_line) = l.purchase_order_line_id else {
            let account = accounting::account_for(
                &mut *conn,
                company_id,
                "purchase_expense",
                product_ref(&products, l.product_id),
            )
            .await?;
            keep_expense_account(&mut *conn, company_id, l.id, account).await?;
            let key = (account, mapped_rate(l), tag_ids(&l.analytics));
            let slot = base.entry(key).or_default();
            slot.0 += convert(l.line_net);
            slot.1 = Some(slot.1.unwrap_or_default() + l.line_net);
            continue;
        };
        let receipts = posted.get(&po_line).map(Vec::as_slice).unwrap_or(&[]);
        let on_receipts: Decimal = receipts.iter().map(|r| r.0).sum();
        let (before_units, before_value) = cleared.get(&po_line).copied().unwrap_or_default();
        let units = l
            .quantity
            .min(on_receipts - before_units)
            .max(Decimal::ZERO);
        let (until, account) = value_of_first(receipts, before_units + units);
        let value = if units > Decimal::ZERO {
            money(until) - before_value
        } else {
            Decimal::ZERO
        };
        if let Some(account) = account.filter(|_| !value.is_zero()) {
            // No expense: the analytic accounts are for what is left as a price difference.
            let slot = base.entry((account, mapped_rate(l), vec![])).or_default();
            slot.0 += value;
        }
        cleared.insert(po_line, (before_units + units, before_value + value));
        sqlx::query(
            "UPDATE finance.supplier_invoice_lines SET grni_quantity = $2, grni_value = $3
              WHERE id = $1",
        )
        .bind(l.id)
        .bind(units)
        .bind(value)
        .execute(&mut *conn)
        .await?;
        // Units of receipts that were not posted: their receipt value is not in the ledger yet.
        let rest = l.quantity - units;
        if rest > Decimal::ZERO
            && let Some((quantity, value)) = unposted.get(&po_line).filter(|u| u.0 > Decimal::ZERO)
        {
            let account = accounting::account_for(
                &mut *conn,
                company_id,
                "stock",
                product_ref(&products, l.product_id),
            )
            .await?;
            *stock.entry(account).or_default() += *value * rest / *quantity;
        }
    }
    for ((account_id, rate, analytics), (amount, net)) in base {
        let tax = &taxes[&rate];
        parts.push(Part {
            account_id,
            label: String::new(),
            amount,
            foreign: net,
            tax_code: Some(tax.tax_code.clone()),
            tax_tags: tax.base_tags.clone(),
            partner: false,
            analytics,
        });
    }
    for (account_id, amount) in stock {
        parts.push(Part::plain(account_id, "", money(amount)));
    }
    for (rate, amount) in vat {
        if amount.is_zero() {
            continue;
        }
        let tax = &taxes[&rate];
        let account_id = tax.account_id.ok_or_else(|| {
            AppError::Validation(format!(
                "the VAT mapping for purchase, {}, {}% has no account: add one in the accounting settings",
                inv.vat_regime,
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
            analytics: vec![],
        });
    }
    parts.extend(reverse_charge_parts(
        inv,
        lines,
        &taxes,
        Decimal::ONE,
        convert,
    )?);
    let line_ids: Vec<Uuid> = lines.iter().map(|l| l.id).collect();
    parts.extend(
        revaluation_parts(
            &mut *conn,
            company_id,
            costing::INVOICE_LINE,
            &line_ids,
            revalued_after,
        )
        .await?,
    );
    let payable = accounting::account_for(&mut *conn, company_id, "payable", None).await?;
    parts.push(Part {
        account_id: payable,
        label: inv.invoice_number.clone(),
        amount: -convert(inv.gross_total),
        foreign: Some(-inv.gross_total),
        tax_code: None,
        tax_tags: vec![],
        partner: true,
        analytics: vec![],
    });
    let entry = post_parts(
        &mut *conn,
        user,
        inv,
        parts,
        shared_analytics(lines),
        foreign_rate,
        format!("approval {}", approvals + 1),
        inv.invoice_date,
    )
    .await?;
    if let Some(entry) = entry {
        let details = purchase_vat(inv, lines, convert);
        accounting::record_vat(
            conn,
            company_id,
            entry,
            "purchase",
            false,
            inv.supplier_id,
            &details,
        )
        .await?;
    }
    Ok(())
}

/// The entry of the latest approval of a document and its purpose, if it is neither withdrawn nor
/// reversed.
async fn outstanding_approval(
    conn: &mut PgConnection,
    company_id: Uuid,
    kind: &str,
    id: Uuid,
) -> AppResult<Option<(Uuid, String)>> {
    Ok(sqlx::query_as(
        "SELECT e.id, e.purpose FROM accounting.journal_entries e
          WHERE e.company_id = $1 AND e.source_type = $2 AND e.source_id = $3
            AND e.purpose LIKE 'approval %' AND e.status = 'posted'
            AND NOT EXISTS (
                SELECT 1 FROM accounting.journal_entries w
                 WHERE w.company_id = e.company_id AND w.source_type = e.source_type
                   AND w.source_id = e.source_id
                   AND w.purpose = 'withdrawal ' || substr(e.purpose, 10))
            AND NOT EXISTS (
                SELECT 1 FROM accounting.journal_entries r
                 WHERE r.company_id = e.company_id AND r.reversed_of = e.id)
          ORDER BY e.created_at DESC, e.purpose DESC LIMIT 1",
    )
    .bind(company_id)
    .bind(crate::invoices::source_of(kind))
    .bind(id)
    .fetch_optional(conn)
    .await?)
}

/// Whether the approval of an invoice has an entry that is neither withdrawn nor reversed.
pub(crate) async fn approval_is_posted(
    conn: &mut PgConnection,
    company_id: Uuid,
    inv: &crate::invoices::InvoiceSummary,
) -> AppResult<bool> {
    Ok(outstanding_approval(conn, company_id, &inv.kind, inv.id)
        .await?
        .is_some())
}

/// Keeps the account the approval booked a free line on.
async fn keep_expense_account(
    conn: &mut PgConnection,
    company_id: Uuid,
    line_id: Uuid,
    account: Uuid,
) -> AppResult<()> {
    sqlx::query(
        "UPDATE finance.supplier_invoice_lines l SET expense_account_id = $3
           FROM finance.supplier_invoices i
          WHERE i.id = l.invoice_id AND i.company_id = $1 AND l.id = $2",
    )
    .bind(company_id)
    .bind(line_id)
    .bind(account)
    .execute(conn)
    .await?;
    Ok(())
}

/// The account the approval booked a line on. None for one booked before it was kept.
async fn kept_expense_account(
    conn: &mut PgConnection,
    company_id: Uuid,
    line_id: Uuid,
) -> AppResult<Option<Uuid>> {
    Ok(sqlx::query_scalar(
        "SELECT l.expense_account_id FROM finance.supplier_invoice_lines l
           JOIN finance.supplier_invoices i ON i.id = l.invoice_id
          WHERE i.company_id = $1 AND l.id = $2",
    )
    .bind(company_id)
    .bind(line_id)
    .fetch_optional(conn)
    .await?
    .flatten())
}

/// For lines whose account was not kept: what the free ones among `lines` come to on `account`, booked at `rate` with the accounts mapped
/// now. An entry with less on that account booked at least one of them on another.
async fn expense_on(
    conn: &mut PgConnection,
    company_id: Uuid,
    lines: &[crate::invoices::InvoiceLine],
    account: Uuid,
    rate: Decimal,
) -> AppResult<Decimal> {
    let ids: Vec<Uuid> = lines.iter().filter_map(|l| l.product_id).collect();
    let products = products(&mut *conn, &ids).await?;
    let mut sum = Decimal::ZERO;
    for l in lines.iter().filter(|l| l.purchase_order_line_id.is_none()) {
        let product = product_ref(&products, l.product_id);
        if accounting::account_for(&mut *conn, company_id, "purchase_expense", product).await?
            == account
        {
            sum += money(l.line_net * rate);
        }
    }
    Ok(sum)
}

/// The rate of the approval of a credit note, when it has an entry that is neither withdrawn nor
/// reversed and that took its line `line_id` off `account`.
pub(crate) async fn rate_of_credit(
    conn: &mut PgConnection,
    company_id: Uuid,
    note_id: Uuid,
    line_id: Uuid,
    account: Uuid,
) -> AppResult<Option<Decimal>> {
    let Some((entry_id, _)) =
        outstanding_approval(&mut *conn, company_id, "credit_note", note_id).await?
    else {
        return Ok(None);
    };
    let entry = accounting::posting::load_entry(&mut *conn, company_id, entry_id).await?;
    let rate = entry.lines.iter().find_map(|l| l.rate);
    let rate = rate.unwrap_or(Decimal::ONE);
    if let Some(kept) = kept_expense_account(&mut *conn, company_id, line_id).await? {
        return Ok((kept == account).then_some(rate));
    }
    // A credit on an order line went to the price differences.
    let free: Vec<Uuid> = sqlx::query_scalar(
        "SELECT l.id FROM finance.supplier_invoice_lines l
           JOIN finance.supplier_invoices i ON i.id = l.invoice_id
           JOIN finance.supplier_invoice_lines c ON c.id = l.credited_line_id
          WHERE i.company_id = $1 AND i.id = $2 AND c.purchase_order_line_id IS NULL",
    )
    .bind(company_id)
    .bind(note_id)
    .fetch_all(&mut *conn)
    .await?;
    let mut lines = crate::invoices::load_lines(&mut *conn, note_id).await?;
    lines.retain(|l| free.contains(&l.id));
    let on_account = entry.lines.iter().filter(|l| l.account_id == account);
    let booked: Decimal = on_account.map(|l| l.credit).sum();
    let expected = expense_on(&mut *conn, company_id, &lines, account, rate).await?;
    Ok((booked >= expected).then_some(rate))
}

/// The account that the approval of an invoice booked a free line on, and the rate it used. A 409
/// says so when the approval is not in the ledger. For a line whose account was not kept it is the one
/// mapped now, and a 409 when not all that is mapped to it was booked there.
pub(crate) async fn expense_of_line(
    conn: &mut PgConnection,
    company_id: Uuid,
    inv: &crate::invoices::InvoiceSummary,
    line: &crate::invoices::InvoiceLine,
) -> AppResult<(Uuid, Decimal)> {
    let Some((entry_id, _)) =
        outstanding_approval(&mut *conn, company_id, &inv.kind, inv.id).await?
    else {
        return Err(AppError::Conflict(format!(
            "invoice {} is not in the ledger: post the earlier documents first (Accounting, Posting), or book it by hand",
            inv.number
        )));
    };
    let entry = accounting::posting::load_entry(&mut *conn, company_id, entry_id).await?;
    let rate = entry.lines.iter().find_map(|l| l.rate);
    let rate = rate.unwrap_or(Decimal::ONE);
    if let Some(kept) = kept_expense_account(&mut *conn, company_id, line.id).await? {
        return Ok((kept, rate));
    }
    let ids: Vec<Uuid> = line.product_id.into_iter().collect();
    let products = products(&mut *conn, &ids).await?;
    let account = accounting::account_for(
        &mut *conn,
        company_id,
        "purchase_expense",
        product_ref(&products, line.product_id),
    )
    .await?;
    let lines = crate::invoices::load_lines(&mut *conn, inv.id).await?;
    let on_account = entry.lines.iter().filter(|l| l.account_id == account);
    let booked: Decimal = on_account.map(|l| l.debit).sum();
    if booked.is_zero()
        || booked < expense_on(&mut *conn, company_id, &lines, account, rate).await?
    {
        return Err(AppError::Conflict(format!(
            "invoice {} was booked before the account of its purchases changed: book it by hand",
            inv.number
        )));
    }
    Ok((account, rate))
}

/// Withdraws the approval of a supplier invoice that a dispute undid, dated today. It reverses
/// every line of the approval's entry as it was posted, on the same accounts, except the stock
/// revaluation, which it takes as the withdrawal booked it; the price difference account takes the
/// rest. It posts whether automatic posting is on or not, but only while the approval's entry is
/// outstanding: not when the approval was never posted, nor when an accountant reversed its entry.
pub(crate) async fn post_supplier_invoice_withdrawal(
    conn: &mut PgConnection,
    user: &CurrentUser,
    inv: &crate::invoices::InvoiceSummary,
    lines: &[crate::invoices::InvoiceLine],
    revalued_after: i64,
) -> AppResult<()> {
    let company_id = user.company_id;
    // The invoice no longer clears anything.
    sqlx::query(
        "UPDATE finance.supplier_invoice_lines
            SET grni_quantity = 0, grni_value = 0, expense_account_id = NULL
          WHERE invoice_id = $1",
    )
    .bind(inv.id)
    .execute(&mut *conn)
    .await?;
    let outstanding = outstanding_approval(&mut *conn, company_id, &inv.kind, inv.id).await?;
    let Some((approval_id, purpose)) = outstanding else {
        return Ok(());
    };
    // Payments matched with the approval stay with it: they are undone first.
    if accounting::reconcile::entry_is_reconciled(&mut *conn, company_id, approval_id).await? {
        return Err(AppError::Conflict(format!(
            "supplier invoice {} has payments matched with it: undo them on the Open items screen first",
            inv.number
        )));
    }
    let approval = accounting::posting::load_entry(&mut *conn, company_id, approval_id).await?;
    let mut parts: Vec<Part> = approval
        .lines
        .iter()
        .filter(|l| l.label != REVALUATION_LABEL)
        .map(|l| Part {
            account_id: l.account_id,
            label: l.label.clone(),
            amount: l.credit - l.debit,
            foreign: l.amount_currency.map(|a| -a),
            tax_code: l.tax_code.clone(),
            tax_tags: l.tax_tags.clone(),
            partner: l.partner_type.is_some(),
            analytics: l.analytics.iter().map(|a| a.analytic_account_id).collect(),
        })
        .collect();
    let line_ids: Vec<Uuid> = lines.iter().map(|l| l.id).collect();
    parts.extend(
        revaluation_parts(
            &mut *conn,
            company_id,
            costing::INVOICE_LINE,
            &line_ids,
            revalued_after,
        )
        .await?,
    );
    let rate = approval.lines.iter().find_map(|l| l.rate);
    let purpose = purpose.replacen("approval", "withdrawal", 1);
    let entry = post_parts(
        conn,
        user,
        inv,
        parts,
        shared_analytics(lines),
        rate,
        purpose.clone(),
        today(),
    )
    .await?;
    if let Some(entry) = entry {
        accounting::take_vat_back(&mut *conn, company_id, entry, approval_id).await?;
    }
    // The withdrawal settles the approval's partner lines, which it mirrors.
    let withdrawal: Uuid = sqlx::query_scalar(
        "SELECT id FROM accounting.journal_entries
          WHERE company_id = $1 AND source_type = $2 AND source_id = $3 AND purpose = $4",
    )
    .bind(company_id)
    .bind(crate::invoices::source_of(&inv.kind))
    .bind(inv.id)
    .bind(&purpose)
    .fetch_one(&mut *conn)
    .await?;
    match_partner_lines(conn, user, &[approval_id, withdrawal]).await
}

/// The partner account of the latest posted approval of a supplier invoice, if any: a credit note
/// is booked on it so that the two can be matched after a change of the payable mapping.
async fn payable_of_invoice(
    conn: &mut PgConnection,
    company_id: Uuid,
    invoice_id: Uuid,
) -> AppResult<Option<Uuid>> {
    Ok(sqlx::query_scalar(
        "SELECT l.account_id FROM accounting.journal_lines l
           JOIN accounting.journal_entries e ON e.company_id = l.company_id AND e.id = l.entry_id
          WHERE e.company_id = $1 AND e.source_type = $2 AND e.source_id = $3
            AND e.purpose LIKE 'approval %' AND e.status = 'posted' AND l.partner_id IS NOT NULL
          ORDER BY e.created_at DESC LIMIT 1",
    )
    .bind(company_id)
    .bind(SUPPLIER_INVOICE_SOURCE)
    .bind(invoice_id)
    .fetch_optional(&mut *conn)
    .await?)
}

/// Posts the approval of a supplier credit note in the purchase journal, dated on its date (ADR
/// 0135). Does nothing while automatic posting is off. It mirrors what its lines took of the
/// invoice: the payable is debited with the gross amount, VAT receivable credited per rate, and
/// the net credited to the price difference account for a line that credits an order line, or to
/// purchase expense for a free line. The stock is not revalued. The payable line is matched with
/// the invoice's, as far as the invoice is open.
pub(crate) async fn post_supplier_credit_note(
    conn: &mut PgConnection,
    user: &CurrentUser,
    note: &crate::invoices::InvoiceSummary,
    lines: &[crate::invoices::InvoiceLine],
) -> AppResult<()> {
    let company_id = user.company_id;
    if !accounting::posting_active(&mut *conn, company_id).await? {
        return Ok(());
    }
    let invoice_id = note
        .credited_invoice_id
        .ok_or(AppError::NotFound("supplier invoice"))?;
    let source = crate::invoices::CREDIT_SOURCE;
    let approvals: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM accounting.journal_entries
          WHERE company_id = $1 AND source_type = $2 AND source_id = $3
            AND purpose LIKE 'approval %'",
    )
    .bind(company_id)
    .bind(source)
    .bind(note.id)
    .fetch_one(&mut *conn)
    .await?;
    let company_currency = exchange_rates::company_currency(&mut *conn, company_id).await?;
    let rate =
        exchange_rates::rate_on(&mut *conn, company_id, &note.currency, note.invoice_date).await?;
    let foreign_rate = (note.currency != company_currency).then_some(rate);
    let convert = |v: Decimal| money(v * rate);
    // Whether each credited invoice line bills an order line.
    let credited_ids: Vec<Uuid> = lines.iter().filter_map(|l| l.credited_line_id).collect();
    let ordered: BTreeMap<Uuid, bool> = sqlx::query_as::<_, (Uuid, bool)>(
        "SELECT l.id, l.purchase_order_line_id IS NOT NULL
           FROM finance.supplier_invoice_lines l
           JOIN finance.supplier_invoices i ON i.id = l.invoice_id
          WHERE i.company_id = $1 AND l.id = ANY($2)",
    )
    .bind(company_id)
    .bind(&credited_ids)
    .fetch_all(&mut *conn)
    .await?
    .into_iter()
    .collect();
    let product_ids: Vec<Uuid> = lines.iter().filter_map(|l| l.product_id).collect();
    let products = products(&mut *conn, &product_ids).await?;

    let mut taxes: BTreeMap<Decimal, TaxMapping> = BTreeMap::new();
    let mut vat: BTreeMap<Decimal, Decimal> = BTreeMap::new();
    // Amounts: (company currency, credit note currency)
    let mut base: BTreeMap<BaseKey, (Decimal, Decimal)> = BTreeMap::new();
    for l in lines {
        if let std::collections::btree_map::Entry::Vacant(slot) = taxes.entry(mapped_rate(l)) {
            slot.insert(
                accounting::tax_for(
                    &mut *conn,
                    company_id,
                    "purchase",
                    &note.vat_regime,
                    mapped_rate(l),
                )
                .await?,
            );
        }
        *vat.entry(l.vat_rate).or_default() += l.line_vat;
        let on_order = l
            .credited_line_id
            .and_then(|c| ordered.get(&c).copied())
            .unwrap_or(false);
        let account = if on_order {
            accounting::account_for(&mut *conn, company_id, "price_difference", None).await?
        } else {
            let account = accounting::account_for(
                &mut *conn,
                company_id,
                "purchase_expense",
                product_ref(&products, l.product_id),
            )
            .await?;
            keep_expense_account(&mut *conn, company_id, l.id, account).await?;
            account
        };
        let key = (account, mapped_rate(l), tag_ids(&l.analytics));
        let slot = base.entry(key).or_default();
        slot.0 -= convert(l.line_net);
        slot.1 -= l.line_net;
    }
    let mut parts: Vec<Part> = Vec::new();
    for ((account_id, rate, analytics), (amount, net)) in base {
        let tax = &taxes[&rate];
        parts.push(Part {
            account_id,
            label: String::new(),
            amount,
            foreign: Some(net),
            tax_code: Some(tax.tax_code.clone()),
            tax_tags: tax.base_tags.clone(),
            partner: false,
            analytics,
        });
    }
    for (rate, amount) in vat {
        if amount.is_zero() {
            continue;
        }
        let tax = &taxes[&rate];
        let account_id = tax.account_id.ok_or_else(|| {
            AppError::Validation(format!(
                "the VAT mapping for purchase, {}, {}% has no account: add one in the accounting settings",
                note.vat_regime,
                rate.normalize()
            ))
        })?;
        parts.push(Part {
            account_id,
            label: format!("VAT {}%", rate.normalize()),
            amount: -convert(amount),
            foreign: Some(-amount),
            tax_code: Some(tax.tax_code.clone()),
            tax_tags: tax.tax_tags.clone(),
            partner: false,
            analytics: vec![],
        });
    }
    parts.extend(reverse_charge_parts(
        note,
        lines,
        &taxes,
        -Decimal::ONE,
        convert,
    )?);
    let payable = match payable_of_invoice(&mut *conn, company_id, invoice_id).await? {
        Some(account) => account,
        None => accounting::account_for(&mut *conn, company_id, "payable", None).await?,
    };
    parts.push(Part {
        account_id: payable,
        label: note.invoice_number.clone(),
        amount: convert(note.gross_total),
        foreign: Some(note.gross_total),
        tax_code: None,
        tax_tags: vec![],
        partner: true,
        analytics: vec![],
    });
    let purpose = format!("approval {}", approvals + 1);
    let entry = post_parts(
        conn,
        user,
        note,
        parts,
        shared_analytics(lines),
        foreign_rate,
        purpose.clone(),
        note.invoice_date,
    )
    .await?;
    if let Some(entry) = entry {
        let details = purchase_vat(note, lines, convert);
        accounting::record_vat(
            &mut *conn,
            company_id,
            entry,
            "purchase",
            true,
            note.supplier_id,
            &details,
        )
        .await?;
    }
    // The credit note settles the invoice it credits, as far as that is still open.
    let mut entries: Vec<Uuid> = sqlx::query_scalar(
        "SELECT id FROM accounting.journal_entries
          WHERE company_id = $1 AND source_type = $2 AND source_id = $3 AND purpose = $4",
    )
    .bind(company_id)
    .bind(source)
    .bind(note.id)
    .bind(&purpose)
    .fetch_all(&mut *conn)
    .await?;
    let invoice_entries: Vec<Uuid> = sqlx::query_scalar(
        "SELECT id FROM accounting.journal_entries
          WHERE company_id = $1 AND source_type = $2 AND source_id = $3 AND status = 'posted'",
    )
    .bind(company_id)
    .bind(SUPPLIER_INVOICE_SOURCE)
    .bind(invoice_id)
    .fetch_all(&mut *conn)
    .await?;
    if entries.is_empty() || invoice_entries.is_empty() {
        return Ok(());
    }
    entries.extend(invoice_entries);
    match_partner_lines(conn, user, &entries).await
}

/// Withdraws the approval of a supplier credit note that a dispute undid (ADR 0135). The matches
/// posting made between the credit note and its invoice are undone first; a credit note that is
/// matched with anything else (a refund) is refused until that is undone.
pub(crate) async fn withdraw_supplier_credit_note(
    conn: &mut PgConnection,
    user: &CurrentUser,
    note: &crate::invoices::InvoiceSummary,
) -> AppResult<()> {
    let company_id = user.company_id;
    let invoice_id = note
        .credited_invoice_id
        .ok_or(AppError::NotFound("supplier invoice"))?;
    // The reconciliations that take a line of the credit note's entries, and whether each takes
    // only lines of the credit note, its invoice and its own exchange difference.
    let found: Vec<(Uuid, bool)> = sqlx::query_as(
        "SELECT r.reconciliation_id,
                bool_and(COALESCE((e.source_type = $2 AND e.source_id = $3)
                               OR (e.source_type = $4 AND e.source_id = $5)
                               OR (e.source_type = $6 AND e.source_id = r.reconciliation_id),
                                  false))
           FROM accounting.reconciliation_lines r
           JOIN accounting.journal_lines l ON l.company_id = r.company_id AND l.id = r.line_id
           JOIN accounting.journal_entries e ON e.company_id = l.company_id AND e.id = l.entry_id
          WHERE r.company_id = $1
            AND r.reconciliation_id IN (
                SELECT r2.reconciliation_id FROM accounting.reconciliation_lines r2
                  JOIN accounting.journal_lines l2 ON l2.company_id = r2.company_id AND l2.id = r2.line_id
                  JOIN accounting.journal_entries e2 ON e2.company_id = l2.company_id AND e2.id = l2.entry_id
                 WHERE r2.company_id = $1 AND e2.source_type = $2 AND e2.source_id = $3)
          GROUP BY r.reconciliation_id
          -- An earlier approval matched with its withdrawal is settled: it stays as it is.
         HAVING NOT bool_and(COALESCE(e.source_type = $2 AND e.source_id = $3, false))",
    )
    .bind(company_id)
    .bind(crate::invoices::CREDIT_SOURCE)
    .bind(note.id)
    .bind(SUPPLIER_INVOICE_SOURCE)
    .bind(invoice_id)
    .bind(accounting::reconcile::EXCHANGE_SOURCE)
    .fetch_all(&mut *conn)
    .await?;
    if found.iter().any(|(_, own)| !own) {
        return Err(AppError::Conflict(format!(
            "credit note {} has payments matched with it: undo them on the Open items screen first",
            note.number
        )));
    }
    for (id, _) in found {
        accounting::reconcile::unreconcile(&mut *conn, user, id).await?;
    }
    let lines: Vec<crate::invoices::InvoiceLine> = Vec::new();
    post_supplier_invoice_withdrawal(conn, user, note, &lines, i64::MAX).await
}

/// Source kind of the entry of the revaluations booked on supplier invoice lines that were
/// replaced since (a draft's lines are replaced when it is edited) or deleted with their invoice.
pub(crate) const REPLACED_LINES_SOURCE: &str = "replaced_invoice_lines";

#[derive(FromRow)]
struct ReplacedRevaluation {
    id: Uuid,
    seq: i64,
    product_id: Uuid,
    amount: Decimal,
    day: NaiveDate,
}

/// Posts the revaluations booked on supplier invoice lines that no longer exist and were not
/// posted (no entry of an invoice was made with them), in one entry of the company: the stock
/// takes what they added to its value and the price difference account the opposite, as the
/// approvals and withdrawals of those lines would have posted together. The purpose names the last
/// revaluation taken, so a later run takes only newer ones. Returns whether an entry was posted.
pub(crate) async fn post_replaced_line_revaluations(
    conn: &mut PgConnection,
    user: &CurrentUser,
) -> AppResult<bool> {
    let company_id = user.company_id;
    if !accounting::posting_active(&mut *conn, company_id).await? {
        return Ok(false);
    }
    let rows: Vec<ReplacedRevaluation> = sqlx::query_as(
        "SELECT a.id, a.seq, a.product_id, a.amount, (a.created_at AT TIME ZONE 'UTC')::date AS day
           FROM inventory.cost_adjustments a
          WHERE a.company_id = $1 AND a.reference_type = 'supplier_invoice_line'
            AND NOT EXISTS (SELECT 1 FROM finance.supplier_invoice_lines l
                             WHERE l.id = a.reference_id)
            AND NOT EXISTS (SELECT 1 FROM accounting.journal_entries e
                             WHERE e.company_id = a.company_id AND e.source_type = $2
                               AND e.created_at = a.created_at)
            AND NOT EXISTS (SELECT 1 FROM accounting.posted_revaluations p
                             WHERE p.company_id = $1 AND p.adjustment_id = a.id)
          ORDER BY a.seq",
    )
    .bind(company_id)
    .bind(SUPPLIER_INVOICE_SOURCE)
    .fetch_all(&mut *conn)
    .await?;
    let (Some(last), Some(day)) = (
        rows.iter().map(|r| r.seq).max(),
        rows.iter().map(|r| r.day).max(),
    ) else {
        return Ok(false);
    };
    let ids: Vec<Uuid> = rows.iter().map(|r| r.product_id).collect();
    let products = products(&mut *conn, &ids).await?;
    let mut amounts: BTreeMap<Uuid, Decimal> = BTreeMap::new();
    let mut difference_account = None;
    for r in &rows {
        let product = product_ref(&products, Some(r.product_id));
        let stock = accounting::account_for(&mut *conn, company_id, "stock", product).await?;
        let difference =
            accounting::account_for(&mut *conn, company_id, "price_difference", product).await?;
        *amounts.entry(stock).or_default() += r.amount;
        *amounts.entry(difference).or_default() -= r.amount;
        difference_account.get_or_insert(difference);
    }
    let mut rounded: BTreeMap<Uuid, Decimal> =
        amounts.into_iter().map(|(a, v)| (a, money(v))).collect();
    // Each account is rounded; the price difference takes the cent that leaves.
    let rest: Decimal = rounded.values().sum();
    if let Some(account) = difference_account {
        *rounded.entry(account).or_default() -= rest;
    }
    let lines: Vec<LineInput> = rounded
        .into_iter()
        .filter(|(_, v)| !v.is_zero())
        .map(|(account_id, v)| LineInput {
            account_id,
            label: REVALUATION_LABEL.into(),
            debit: v.max(Decimal::ZERO),
            credit: (-v).max(Decimal::ZERO),
            currency: None,
            amount_currency: None,
            rate: None,
            partner_type: None,
            partner_id: None,
            tax_code: None,
            tax_tags: vec![],
            due_date: None,
            analytics: vec![],
        })
        .collect();
    if lines.is_empty() {
        return Ok(false);
    }
    let journal_id = accounting::journal_of_kind(&mut *conn, company_id, "stock").await?;
    let entry = accounting::post_entry(
        &mut *conn,
        user,
        NewEntry {
            journal_id,
            entry_date: day,
            reference: "Replaced invoice lines".into(),
            memo: "Revaluations booked on supplier invoice lines that were replaced".into(),
            source: Some(Source {
                kind: REPLACED_LINES_SOURCE.into(),
                id: company_id,
                purpose: format!("through {last}"),
            }),
            lines,
        },
    )
    .await?;
    let posted: Vec<Uuid> = rows.iter().map(|r| r.id).collect();
    sqlx::query(
        "INSERT INTO accounting.posted_revaluations (adjustment_id, entry_id, company_id)
         SELECT unnest($1::uuid[]), $2, $3",
    )
    .bind(&posted)
    .bind(entry.id)
    .bind(company_id)
    .execute(&mut *conn)
    .await?;
    Ok(true)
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
    fn the_first_units_take_the_oldest_receipts_value() {
        let (a, b) = (Uuid::from_u128(1), Uuid::from_u128(2));
        let received = [(dec!(5), dec!(40), a), (dec!(5), dec!(45), b)];
        assert_eq!(value_of_first(&received, dec!(0)), (dec!(0), None));
        assert_eq!(value_of_first(&received, dec!(5)), (dec!(40), Some(a)));
        // Billed in two parts, the order line clears what its receipts credited.
        assert_eq!(value_of_first(&received, dec!(10)), (dec!(85), Some(b)));
        assert_eq!(value_of_first(&received, dec!(7)).0, dec!(58));
        // More than was received clears no more.
        assert_eq!(value_of_first(&received, dec!(12)).0, dec!(85));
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
