//! Supplier invoices: registration, the live three-way match, approval and dispute (ADR 0046);
//! whether they are paid follows from the ledger, and a supplier credit note credits an approved
//! invoice line by line (ADR 0135). Purchase order, goods receipt and
//! supplier data are read only through the public `tradocraft_purchasing` functions.

use crate::matching::{self, LineInput, MatchReport, PoFigures};
use crate::settings;
use chrono::{DateTime, Datelike, Duration, NaiveDate, Utc};
use rust_decimal::{Decimal, RoundingStrategy};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgConnection, QueryBuilder};
use std::collections::{BTreeMap, HashMap, HashSet};
use tradocraft_accounting::tags::{check_tags, describe_tags, tag_ids, AnalyticTag};
use tradocraft_accounting::vat_details::NATURES;
use tradocraft_core::{audit, new_id, numbering, today, AppError, AppResult, CurrentUser};
use tradocraft_inventory::costing;
use tradocraft_purchasing::orders::PurchaseOrderDetail;
use tradocraft_purchasing::{orders as po_orders, receipts, suppliers};
use utoipa::ToSchema;
use uuid::Uuid;

/// Source kind of the ledger entries of an invoice's approvals and withdrawals.
const SOURCE: &str = "supplier_invoice";
/// Source kind of the ledger entries of a credit note's approvals and withdrawals.
pub(crate) const CREDIT_SOURCE: &str = "supplier_credit_note";
/// Both, for what follows from the ledger.
const SOURCES: [&str; 2] = [SOURCE, CREDIT_SOURCE];

/// Document kinds.
pub const KINDS: [&str; 2] = ["invoice", "credit_note"];

/// Source kind of the ledger entries of a document of this kind.
pub(crate) fn source_of(kind: &str) -> &'static str {
    if kind == "credit_note" {
        CREDIT_SOURCE
    } else {
        SOURCE
    }
}

/// Invoice statuses.
pub const STATUSES: [&str; 4] = ["draft", "matched", "disputed", "approved"];

/// A supplier invoice header.
#[derive(Debug, Clone, Serialize, FromRow, ToSchema)]
pub struct InvoiceSummary {
    /// Invoice id.
    pub id: Uuid,
    /// Owning company.
    pub company_id: Uuid,
    /// Internal document number, e.g. `SI2027-00001`.
    pub number: String,
    /// invoice | credit_note
    pub kind: String,
    /// The invoice a credit note credits.
    pub credited_invoice_id: Option<Uuid>,
    /// Internal number of that invoice.
    #[sqlx(default)]
    pub credited_invoice_number: Option<String>,
    /// Supplier (purchasing).
    pub supplier_id: Uuid,
    /// Supplier name, read through purchasing.
    #[sqlx(default)]
    pub supplier_name: String,
    /// The purchase order the invoice is matched against, if any.
    pub purchase_order_id: Option<Uuid>,
    /// Number of that purchase order, read through purchasing.
    #[sqlx(default)]
    pub purchase_order_number: Option<String>,
    /// The supplier's own invoice number; unique per supplier.
    pub invoice_number: String,
    /// Date on the invoice.
    pub invoice_date: NaiveDate,
    /// Payment due date (default: invoice date plus the supplier's payment terms).
    pub due_date: NaiveDate,
    /// Currency; equals the purchase order's currency when there is one.
    pub currency: String,
    /// draft | matched | disputed | approved
    pub status: String,
    /// domestic (the supplier charged VAT or none is due) | domestic_reverse_charge | intra_eu |
    /// outside_eu
    pub vat_regime: String,
    /// Sum of the line net amounts.
    #[schema(value_type = String)]
    pub net_total: Decimal,
    /// Sum of the line VAT amounts.
    #[schema(value_type = String)]
    pub vat_total: Decimal,
    /// Net plus VAT.
    #[schema(value_type = String)]
    pub gross_total: Decimal,
    /// The reference the supplier asks to be paid with; empty pays with the invoice number.
    pub remittance_reference: String,
    /// Free notes.
    pub notes: String,
    /// Why the invoice was disputed (while disputed).
    pub dispute_reason: String,
    /// Reason given when the invoice was approved against a failed match.
    pub override_reason: String,
    /// Who registered the invoice.
    pub created_by_user_id: Uuid,
    /// Who approved it.
    pub approved_by_user_id: Option<Uuid>,
    /// When it was approved.
    pub approved_at: Option<DateTime<Utc>>,
    /// What is still to be paid, in the invoice currency, from the payments matched with its
    /// approval in the ledger. Null while the approval is not in the ledger.
    #[sqlx(default)]
    #[schema(value_type = Option<String>)]
    pub amount_due: Option<Decimal>,
    /// not_paid | partial | paid, from the same matching, or in_payment while an open invoice
    /// is in a payment run; null while not in the ledger.
    #[sqlx(default)]
    pub payment_state: Option<String>,
    /// Creation time.
    pub created_at: DateTime<Utc>,
    /// Last change.
    pub updated_at: DateTime<Utc>,
}

/// A supplier invoice line.
#[derive(Debug, Clone, Serialize, FromRow, ToSchema)]
pub struct InvoiceLine {
    /// Line id.
    pub id: Uuid,
    /// Invoice id.
    pub invoice_id: Uuid,
    /// Position on the invoice, from 1.
    pub line_number: i32,
    /// The purchase order line this line bills; `None` for a free-text line.
    pub purchase_order_line_id: Option<Uuid>,
    /// The invoice line a credit note line credits.
    pub credited_line_id: Option<Uuid>,
    /// Product, when known.
    pub product_id: Option<Uuid>,
    /// Description.
    pub description: String,
    /// Invoiced quantity.
    #[schema(value_type = String)]
    pub quantity: Decimal,
    /// Unit price excluding VAT.
    #[schema(value_type = String)]
    pub unit_price: Decimal,
    /// VAT rate in percent.
    #[schema(value_type = String)]
    pub vat_rate: Decimal,
    /// The rate at which the company itself owes the VAT (reverse charge), in percent; 0 when the
    /// supplier charged it or none is due. It is not part of the line amounts.
    #[schema(value_type = String)]
    pub reverse_charge_rate: Decimal,
    /// What it is for the VAT return: goods (to sell or use in production) | other_goods |
    /// services | investment.
    pub nature: String,
    /// Quantity times price, 2 decimals.
    #[schema(value_type = String)]
    pub line_net: Decimal,
    /// VAT on the net amount, 2 decimals.
    #[schema(value_type = String)]
    pub line_vat: Decimal,
    /// Net plus VAT.
    #[schema(value_type = String)]
    pub line_gross: Decimal,
    /// The cost centre, project and other analytic accounts it is booked on, by dimension.
    #[sqlx(skip)]
    pub analytics: Vec<AnalyticTag>,
}

/// An invoice with its lines and the live match report.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct InvoiceDetail {
    /// The header fields.
    #[serde(flatten)]
    pub summary: InvoiceSummary,
    /// The lines in order.
    pub lines: Vec<InvoiceLine>,
    /// The VAT the company owes itself on the lines (reverse charge), in the invoice currency. It
    /// is not part of the totals.
    #[schema(value_type = String)]
    pub reverse_charge_vat: Decimal,
    /// The three-way match evaluated now.
    pub match_report: MatchReport,
}

/// A page of invoices.
#[derive(Debug, Serialize, ToSchema)]
pub struct InvoicePage {
    /// The invoices on this page, newest first.
    pub items: Vec<InvoiceSummary>,
    /// Number of invoices matching the filters.
    pub total: i64,
}

/// A line of an invoice being created or replaced.
#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct InvoiceLineInput {
    /// The purchase order line billed; requires the invoice to have a purchase order.
    pub purchase_order_line_id: Option<Uuid>,
    /// Product for a free-text line; taken from the order line otherwise.
    pub product_id: Option<Uuid>,
    /// Description; required for a free-text line, defaults to the product name otherwise.
    pub description: Option<String>,
    /// Invoiced quantity (greater than zero, at most 4 decimals).
    #[schema(value_type = String)]
    pub quantity: Decimal,
    /// Unit price excluding VAT (at most 4 decimals).
    #[schema(value_type = String)]
    pub unit_price: Decimal,
    /// VAT rate in percent (defaults to linked PO line rate, else company standard rate for
    /// domestic suppliers and 0 for foreign suppliers).
    #[schema(value_type = Option<String>)]
    pub vat_rate: Option<Decimal>,
    /// The rate of the reverse charge, for a regime without VAT. Default: that of the order line,
    /// else the company's standard rate; 0 for goods from outside the EU, whose VAT customs
    /// charges.
    #[schema(value_type = Option<String>)]
    pub reverse_charge_rate: Option<Decimal>,
    /// goods (to sell or use in production) | other_goods | services | investment. Default: goods
    /// for a product that is no service, else services.
    pub nature: Option<String>,
    /// Analytic accounts, at most one per dimension; omitted or null takes those of the purchase
    /// order. When a change gives them for no line at all, the lines it leaves in place keep theirs.
    pub analytics: Option<Vec<Uuid>>,
}

/// Payload to register a draft invoice.
#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct NewInvoiceInput {
    /// Supplier; may be left out when a purchase order is given.
    pub supplier_id: Option<Uuid>,
    /// Purchase order to match against. Without `lines` the lines are prefilled from what was
    /// received and not yet invoiced.
    pub purchase_order_id: Option<Uuid>,
    /// The supplier's invoice number.
    pub invoice_number: String,
    /// Date on the invoice.
    #[serde(deserialize_with = "tradocraft_core::serde_util::date")]
    pub invoice_date: NaiveDate,
    /// Due date; default invoice date plus the supplier's payment terms.
    #[serde(default, deserialize_with = "tradocraft_core::serde_util::opt_date")]
    pub due_date: Option<NaiveDate>,
    /// Currency; defaults to the order's (or the supplier's) and must equal the order's.
    pub currency: Option<String>,
    /// The reference the supplier asks to be paid with: a Belgian structured communication, an
    /// ISO 11649 reference (both checked) or free text. Empty pays with the invoice number.
    pub remittance_reference: Option<String>,
    /// domestic | domestic_reverse_charge | intra_eu | outside_eu. Default: domestic when a line
    /// has VAT, else by the country of the supplier.
    pub vat_regime: Option<String>,
    /// Free notes.
    pub notes: Option<String>,
    /// Lines; optional when a purchase order is given.
    pub lines: Option<Vec<InvoiceLineInput>>,
}

/// Payload to change a draft invoice; omitted fields keep their value.
#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct UpdateInvoiceInput {
    /// New supplier invoice number.
    pub invoice_number: Option<String>,
    /// New invoice date.
    #[serde(default, deserialize_with = "tradocraft_core::serde_util::opt_date")]
    pub invoice_date: Option<NaiveDate>,
    /// New due date.
    #[serde(default, deserialize_with = "tradocraft_core::serde_util::opt_date")]
    pub due_date: Option<NaiveDate>,
    /// New payment reference.
    pub remittance_reference: Option<String>,
    /// New VAT regime; needs the lines as well. When omitted it becomes domestic if a line has
    /// VAT, and else stays as it is.
    pub vat_regime: Option<String>,
    /// New notes.
    pub notes: Option<String>,
    /// Replaces all lines when present.
    pub lines: Option<Vec<InvoiceLineInput>>,
}

/// A line of a credit note: what it credits of a line of the invoice.
#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct CreditNoteLineInput {
    /// The invoice line credited.
    pub credited_line_id: Uuid,
    /// Quantity credited (greater than zero, at most 4 decimals).
    #[schema(value_type = String)]
    pub quantity: Decimal,
    /// Unit price credited, excluding VAT; defaults to the invoice line's.
    #[schema(value_type = Option<String>)]
    pub unit_price: Option<Decimal>,
}

/// Payload to register a draft credit note for an approved invoice.
#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct NewCreditNoteInput {
    /// The supplier's credit note number.
    pub invoice_number: String,
    /// Date on the credit note.
    #[serde(deserialize_with = "tradocraft_core::serde_util::date")]
    pub invoice_date: NaiveDate,
    /// Due date; defaults to the credit note date.
    #[serde(default, deserialize_with = "tradocraft_core::serde_util::opt_date")]
    pub due_date: Option<NaiveDate>,
    /// Free notes.
    pub notes: Option<String>,
    /// What it credits; at least one line.
    pub lines: Vec<CreditNoteLineInput>,
}

/// Payload to approve an invoice.
#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
pub struct ApproveInvoiceInput {
    /// Required to approve an invoice whose match is not clean; recorded and audited.
    pub override_reason: Option<String>,
}

/// Payload to dispute an invoice.
#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct DisputeInvoiceInput {
    /// Why the invoice is disputed (required).
    pub reason: String,
}

/// Filters for listing invoices.
#[derive(Debug, Clone, Default)]
pub struct InvoiceFilter {
    /// Only this status.
    pub status: Option<String>,
    /// Only this kind: invoice or credit_note.
    pub kind: Option<String>,
    /// Only the credit notes of this invoice.
    pub credited_invoice_id: Option<Uuid>,
    /// Only this supplier.
    pub supplier_id: Option<Uuid>,
    /// Only this purchase order.
    pub purchase_order_id: Option<Uuid>,
    /// Only invoices in this payment state: not_paid, partial, paid or in_payment.
    pub payment_state: Option<String>,
    /// Substring of the supplier invoice number or the internal number.
    pub q: Option<String>,
    /// Page size (default 50, at most 200).
    pub limit: Option<i64>,
    /// Rows to skip.
    pub offset: Option<i64>,
}

/// Columns and table shared by every invoice header query.
const SELECT_SUMMARY: &str =
    "SELECT id, company_id, number, kind, credited_invoice_id, supplier_id, purchase_order_id,
    invoice_number, invoice_date, due_date, currency, status, vat_regime, net_total, vat_total, gross_total,
    notes, remittance_reference, dispute_reason, override_reason, created_by_user_id,
    approved_by_user_id, approved_at, created_at, updated_at
    FROM finance.supplier_invoices";

/// Checks the payment reference a supplier asks for; `None` is empty.
fn remittance_reference(text: Option<&str>) -> AppResult<String> {
    crate::payment_reference::remittance(text.unwrap_or_default())
        .map(|r| r.stored)
        .map_err(AppError::Validation)
}

/// Rounds an amount to 2 decimals, half away from zero.
/// Largest quantity or unit price the `numeric(15,4)` columns hold.
const MAX_QUANTITY: Decimal = Decimal::from_parts(2_764_472_319, 232_830, 0, false, 4);
/// Largest amount the `numeric(15,2)` line and total columns hold.
const MAX_AMOUNT: Decimal = Decimal::from_parts(2_764_472_319, 232_830, 0, false, 2);

fn money(v: Decimal) -> Decimal {
    v.round_dp_with_strategy(2, RoundingStrategy::MidpointAwayFromZero)
}

/// Maps a unique violation to the duplicate-invoice-number conflict; other errors pass through.
fn duplicate_or(e: sqlx::Error) -> AppError {
    if let sqlx::Error::Database(d) = &e
        && d.code().as_deref() == Some("23505")
    {
        return AppError::Conflict(
            "this supplier already has an invoice with that invoice number".into(),
        );
    }
    e.into()
}

/// A validated line ready to be stored.
struct ValidLine {
    po_line_id: Option<Uuid>,
    credited_line_id: Option<Uuid>,
    product_id: Option<Uuid>,
    description: String,
    quantity: Decimal,
    unit_price: Decimal,
    vat_rate: Decimal,
    reverse_charge_rate: Decimal,
    nature: String,
    net: Decimal,
    vat: Decimal,
    analytics: Vec<AnalyticTag>,
}

/// How the supplier charges VAT when nobody said: in the company's country, and when there is VAT
/// on a line, as at home; else by the supplier's country.
fn default_regime(
    company_country: &str,
    supplier_country: &str,
    inputs: &[InvoiceLineInput],
    po: Option<&PurchaseOrderDetail>,
) -> &'static str {
    use tradocraft_core::vat::is_eu_vat_country;
    let of_order = |id: Uuid| {
        let lines = po.map(|p| p.lines.as_slice()).unwrap_or_default();
        lines.iter().find(|l| l.id == id).map(|l| l.vat_rate)
    };
    let charged = inputs.iter().any(|l| {
        let rate = l
            .vat_rate
            .or_else(|| l.purchase_order_line_id.and_then(of_order));
        rate.is_some_and(|r| !r.is_zero())
    });
    let (company, supplier) = (company_country.trim(), supplier_country.trim());
    if charged || company.eq_ignore_ascii_case(supplier) {
        "domestic"
    } else if is_eu_vat_country(company) && is_eu_vat_country(supplier) {
        "intra_eu"
    } else {
        "outside_eu"
    }
}

/// The VAT the company owes itself on the lines, per rate, in the invoice currency.
pub(crate) fn reverse_charge(lines: &[InvoiceLine]) -> BTreeMap<Decimal, Decimal> {
    let mut nets: BTreeMap<Decimal, Decimal> = BTreeMap::new();
    for l in lines.iter().filter(|l| !l.reverse_charge_rate.is_zero()) {
        *nets.entry(l.reverse_charge_rate).or_default() += l.line_net;
    }
    nets.into_iter()
        .map(|(rate, net)| (rate, money(net * rate / Decimal::ONE_HUNDRED)))
        .collect()
}

/// Validates line input against the purchase order (if any), resolves the VAT regime and default VAT rates, and computes the line amounts.
#[allow(clippy::too_many_arguments)]
async fn validate_lines(
    conn: &mut PgConnection,
    company_id: Uuid,
    supplier_country: &str,
    invoice_date: NaiveDate,
    inputs: Vec<InvoiceLineInput>,
    po: Option<&PurchaseOrderDetail>,
    kept: &[Uuid],
    vat_regime: Option<&str>,
) -> AppResult<(String, Vec<ValidLine>)> {
    if inputs.is_empty() {
        return Err(AppError::Validation(
            "invoice must contain at least one line".into(),
        ));
    }
    let company = tradocraft_core::company::get_company(&mut *conn, company_id).await?;
    let regime = match vat_regime {
        Some(r) if tradocraft_core::vat::is_valid_vat_regime(r) => r,
        Some(_) => {
            return Err(AppError::Validation(format!(
                "the VAT regime is one of {}",
                tradocraft_core::vat::VAT_REGIMES.join(", ")
            )))
        }
        None => default_regime(&company.country_code, supplier_country, &inputs, po),
    };
    let without_vat = tradocraft_core::vat::vat_exempt_for_regime(regime);
    let context = tradocraft_core::vat_rates::VatResolutionContext {
        country_code: &company.country_code,
        category: "standard",
        product_override: None,
        vat_regime: Some("domestic"),
        purpose: None,
        building_construction_year: None,
        as_of: invoice_date,
    };
    let standard = tradocraft_core::vat_rates::resolve_vat_rate(&mut *conn, &context).await?;
    // Only a line that gives no rate needs it.
    let standard_rate =
        || standard.ok_or_else(|| tradocraft_core::vat_rates::missing_rate(&context));
    // A supplier abroad that charges VAT gives the rate; nobody guesses it.
    let at_home = supplier_country
        .trim()
        .eq_ignore_ascii_case(&company.country_code);
    let product_ids: Vec<Uuid> = inputs
        .iter()
        .filter_map(|l| l.product_id)
        .chain(po.iter().flat_map(|p| p.lines.iter().map(|l| l.product_id)))
        .collect();
    let goods: HashSet<Uuid> = sqlx::query_scalar(
        "SELECT id FROM products.products WHERE id = ANY($1) AND product_type <> 'service'",
    )
    .bind(&product_ids)
    .fetch_all(&mut *conn)
    .await?
    .into_iter()
    .collect();

    let of_order = po.map(|p| tag_ids(&p.analytics)).unwrap_or_default();
    let kept: Vec<Uuid> = kept.iter().chain(&of_order).copied().collect();
    let mut out = Vec::new();
    for (idx, l) in inputs.into_iter().enumerate() {
        let n = idx + 1;
        let bad = |m: &str| AppError::Validation(format!("line {n}: {m}"));
        if l.quantity <= Decimal::ZERO {
            return Err(bad("quantity must be greater than zero"));
        }
        if l.unit_price < Decimal::ZERO {
            return Err(bad("unit price cannot be negative"));
        }
        if l.quantity > MAX_QUANTITY || l.unit_price > MAX_QUANTITY {
            return Err(bad("quantity or unit price too large"));
        }
        if l.quantity.scale() > 4 || l.unit_price.scale() > 4 {
            return Err(bad(
                "quantity and unit price allow at most 4 decimal places",
            ));
        }
        let mut product_id = l.product_id;
        let mut description = l.description.unwrap_or_default().trim().to_string();
        let mut po_line_vat = None;
        if let Some(pl_id) = l.purchase_order_line_id {
            let po =
                po.ok_or_else(|| bad("an order line needs an invoice with a purchase order"))?;
            let pl = po
                .lines
                .iter()
                .find(|x| x.id == pl_id)
                .ok_or_else(|| bad("order line does not belong to the purchase order"))?;
            product_id = Some(pl.product_id);
            po_line_vat = Some(pl.vat_rate);
            if description.is_empty() {
                description = pl.product_name.clone();
            }
        } else if description.is_empty() {
            return Err(bad("a free-text line needs a description"));
        }
        let nature = match l.nature.as_deref() {
            Some(n) if NATURES.contains(&n) => n,
            Some(_) => {
                return Err(bad(&format!(
                    "the kind of purchase is one of {}",
                    NATURES.join(", ")
                )))
            }
            None if product_id.is_some_and(|p| goods.contains(&p)) => "goods",
            None => "services",
        };
        let valid_rate =
            |r: Decimal| r >= Decimal::ZERO && r <= Decimal::ONE_HUNDRED && r.scale() <= 2;
        let (vat_rate, reverse_charge_rate) = if without_vat {
            if l.vat_rate.is_some_and(|r| !r.is_zero()) {
                return Err(bad(
                    "the supplier charges no VAT in this VAT regime: its rate is 0",
                ));
            }
            let from_order = po_line_vat.filter(|r| !r.is_zero());
            let reverse_charge_rate = match (l.reverse_charge_rate, from_order) {
                (Some(rate), _) => rate,
                // Customs charges the VAT of goods from outside the EU.
                _ if regime == "outside_eu" && nature != "services" => Decimal::ZERO,
                (None, Some(rate)) => rate,
                (None, None) => standard_rate()?,
            };
            (Decimal::ZERO, reverse_charge_rate)
        } else {
            if l.reverse_charge_rate.is_some_and(|r| !r.is_zero()) {
                return Err(bad("a reverse charge rate needs a VAT regime without VAT"));
            }
            let rate = match l.vat_rate.or(po_line_vat) {
                Some(rate) => rate,
                None if at_home => standard_rate()?,
                None => Decimal::ZERO,
            };
            (rate, Decimal::ZERO)
        };
        if !valid_rate(vat_rate) || !valid_rate(reverse_charge_rate) {
            return Err(bad(
                "VAT rate must be between 0 and 100 with at most 2 decimals",
            ));
        }
        let overflow = || bad("amount too large");
        let net = money(l.quantity.checked_mul(l.unit_price).ok_or_else(overflow)?);
        let vat = money(net.checked_mul(vat_rate).ok_or_else(overflow)? / Decimal::from(100));
        // The line amounts must fit the `numeric(15,2)` columns; within that bound the gross and
        // the invoice totals below cannot leave the `Decimal` range.
        if net.checked_add(vat).is_none_or(|gross| gross > MAX_AMOUNT) {
            return Err(overflow());
        }
        let ids = l.analytics.as_ref().unwrap_or(&of_order);
        let analytics = check_tags(&mut *conn, company_id, ids, &kept)
            .await
            .map_err(|e| match e {
                AppError::Validation(m) => bad(&m),
                other => other,
            })?;
        out.push(ValidLine {
            po_line_id: l.purchase_order_line_id,
            credited_line_id: None,
            product_id,
            description,
            quantity: l.quantity,
            unit_price: l.unit_price,
            vat_rate,
            reverse_charge_rate,
            nature: nature.to_string(),
            net,
            vat,
            analytics,
        });
    }
    Ok((regime.to_string(), out))
}

/// Stores the validated lines and returns the net and VAT totals.
async fn insert_lines(
    conn: &mut PgConnection,
    company_id: Uuid,
    invoice_id: Uuid,
    lines: &[ValidLine],
) -> AppResult<(Decimal, Decimal)> {
    let (mut net, mut vat) = (Decimal::ZERO, Decimal::ZERO);
    for (i, l) in lines.iter().enumerate() {
        let line_id = new_id();
        sqlx::query(
            "INSERT INTO finance.supplier_invoice_lines
                (id, invoice_id, line_number, purchase_order_line_id, product_id, description,
                 quantity, unit_price, vat_rate, line_net, line_vat, line_gross, credited_line_id,
                 reverse_charge_rate, nature)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15)",
        )
        .bind(line_id)
        .bind(invoice_id)
        .bind(i as i32 + 1)
        .bind(l.po_line_id)
        .bind(l.product_id)
        .bind(&l.description)
        .bind(l.quantity)
        .bind(l.unit_price)
        .bind(l.vat_rate)
        .bind(l.net)
        .bind(l.vat)
        .bind(l.net + l.vat)
        .bind(l.credited_line_id)
        .bind(l.reverse_charge_rate)
        .bind(&l.nature)
        .execute(&mut *conn)
        .await?;
        for t in &l.analytics {
            sqlx::query(
                "INSERT INTO finance.supplier_invoice_line_analytics
                    (company_id, line_id, dimension_id, analytic_account_id)
                 VALUES ($1, $2, $3, $4)",
            )
            .bind(company_id)
            .bind(line_id)
            .bind(t.dimension_id)
            .bind(t.analytic_account_id)
            .execute(&mut *conn)
            .await?;
        }
        net += l.net;
        vat += l.vat;
        if net + vat > MAX_AMOUNT {
            return Err(AppError::Validation("invoice total too large".into()));
        }
    }
    Ok((net, vat))
}

/// Quantity invoiced per purchase order line by non-disputed invoices, leaving out one invoice
/// (the one being matched) when given.
async fn invoiced_by_po_line(
    conn: &mut PgConnection,
    company_id: Uuid,
    po_line_ids: &[Uuid],
    exclude_invoice: Option<Uuid>,
) -> AppResult<HashMap<Uuid, Decimal>> {
    let rows = sqlx::query_as::<_, (Uuid, Decimal)>(
        "SELECT l.purchase_order_line_id, SUM(l.quantity)
         FROM finance.supplier_invoice_lines l
         JOIN finance.supplier_invoices i ON i.id = l.invoice_id
         WHERE i.company_id = $1 AND i.status <> 'disputed'
           AND l.purchase_order_line_id = ANY($2)
           AND ($3::uuid IS NULL OR i.id <> $3)
         GROUP BY l.purchase_order_line_id",
    )
    .bind(company_id)
    .bind(po_line_ids)
    .bind(exclude_invoice)
    .fetch_all(conn)
    .await?;
    Ok(rows.into_iter().collect())
}

/// Evaluates the three-way match of an invoice now.
pub async fn match_report(
    conn: &mut PgConnection,
    company_id: Uuid,
    invoice: &InvoiceSummary,
    lines: &[InvoiceLine],
) -> AppResult<MatchReport> {
    let tol = settings::tolerance(conn, company_id).await?;
    if invoice.kind == "credit_note" {
        return credit_report(conn, company_id, invoice, lines, &tol).await;
    }
    let mut figures: HashMap<Uuid, PoFigures> = HashMap::new();
    let mut elsewhere = HashMap::new();
    if let Some(po_id) = invoice.purchase_order_id {
        let po = po_orders::load(conn, company_id, po_id).await?;
        let received: HashMap<Uuid, Decimal> =
            receipts::received_quantities(conn, company_id, po_id)
                .await?
                .into_iter()
                .collect();
        for pl in &po.lines {
            figures.insert(
                pl.id,
                PoFigures {
                    ordered: pl.quantity,
                    received: received.get(&pl.id).copied().unwrap_or(Decimal::ZERO),
                    unit_price: pl.unit_price,
                },
            );
        }
        let ids: Vec<Uuid> = figures.keys().copied().collect();
        elsewhere = invoiced_by_po_line(conn, company_id, &ids, Some(invoice.id)).await?;
    }
    // Quantity of this invoice's own lines per order line, to count lines that repeat one.
    let mut own: HashMap<Uuid, Decimal> = HashMap::new();
    for l in lines {
        if let Some(p) = l.purchase_order_line_id {
            *own.entry(p).or_default() += l.quantity;
        }
    }
    let inputs: Vec<LineInput> = lines
        .iter()
        .map(|l| {
            let po = l
                .purchase_order_line_id
                .and_then(|p| figures.get(&p).copied());
            let other = l
                .purchase_order_line_id
                .map(|p| {
                    elsewhere.get(&p).copied().unwrap_or_default()
                        + own.get(&p).copied().unwrap_or_default()
                        - l.quantity
                })
                .unwrap_or_default();
            LineInput {
                po,
                quantity: l.quantity,
                unit_price: l.unit_price,
                other_invoiced: other,
            }
        })
        .collect();
    let mut report = matching::match_invoice(&inputs, &tol);
    for (m, l) in report.lines.iter_mut().zip(lines) {
        m.invoice_line_id = l.id;
    }
    Ok(report)
}

/// The match of a credit note: each line may credit at most what its invoice line billed, less
/// what the other approved credit notes credited of it.
async fn credit_report(
    conn: &mut PgConnection,
    company_id: Uuid,
    note: &InvoiceSummary,
    lines: &[InvoiceLine],
    tol: &matching::Tolerance,
) -> AppResult<MatchReport> {
    let credited: Vec<Uuid> = lines.iter().filter_map(|l| l.credited_line_id).collect();
    // Net and VAT apart: credits of parts of a line may each round their VAT up.
    let billed: HashMap<Uuid, (Decimal, Decimal)> = sqlx::query_as::<_, (Uuid, Decimal, Decimal)>(
        "SELECT l.id, l.line_net, l.line_vat FROM finance.supplier_invoice_lines l
           JOIN finance.supplier_invoices i ON i.id = l.invoice_id
          WHERE i.company_id = $1 AND l.id = ANY($2)",
    )
    .bind(company_id)
    .bind(&credited)
    .fetch_all(&mut *conn)
    .await?
    .into_iter()
    .map(|(id, net, vat)| (id, (net, vat)))
    .collect();
    let before: HashMap<Uuid, (Decimal, Decimal)> = sqlx::query_as::<_, (Uuid, Decimal, Decimal)>(
        "SELECT l.credited_line_id, sum(l.line_net), sum(l.line_vat) FROM finance.supplier_invoice_lines l
           JOIN finance.supplier_invoices i ON i.id = l.invoice_id
          WHERE i.company_id = $1 AND i.kind = 'credit_note' AND i.status = 'approved'
            AND i.id <> $2 AND l.credited_line_id = ANY($3)
          GROUP BY l.credited_line_id",
    )
    .bind(company_id)
    .bind(note.id)
    .bind(&credited)
    .fetch_all(&mut *conn)
    .await?
    .into_iter()
    .map(|(id, net, vat)| (id, (net, vat)))
    .collect();
    let mut taken: HashMap<Uuid, (Decimal, Decimal)> = HashMap::new();
    let report_lines: Vec<matching::LineMatch> = lines
        .iter()
        .map(|l| {
            let mut status = matching::LineStatus::Ok;
            if let Some(c) = l.credited_line_id {
                let so_far = taken
                    .entry(c)
                    .or_insert_with(|| before.get(&c).copied().unwrap_or_default());
                so_far.0 += l.line_net;
                so_far.1 += l.line_vat;
                let (net, vat) = billed.get(&c).copied().unwrap_or_default();
                // What credits the rest of a line takes the rest of its VAT: a draft whose VAT was
                // worked out before other credits were approved is registered again.
                if so_far.0 > net || so_far.1 > vat || (so_far.0 == net && so_far.1 != vat) {
                    status = matching::LineStatus::OverCredited;
                }
            }
            matching::LineMatch {
                invoice_line_id: l.id,
                status,
                issues: if status == matching::LineStatus::Ok {
                    vec![]
                } else {
                    vec![status]
                },
                ordered_quantity: None,
                received_quantity: None,
                invoiced_quantity: None,
                line_quantity: l.quantity,
                po_unit_price: None,
                invoice_unit_price: l.unit_price,
                price_variance_pct: None,
            }
        })
        .collect();
    Ok(MatchReport {
        matched: !report_lines.is_empty()
            && report_lines
                .iter()
                .all(|l| l.status == matching::LineStatus::Ok),
        quantity_tolerance_pct: tol.quantity_pct,
        price_tolerance_pct: tol.price_pct,
        lines: report_lines,
    })
}

/// Fills supplier names and purchase order numbers, read through purchasing, and the payment
/// state from the ledger.
async fn fill_names(
    conn: &mut PgConnection,
    company_id: Uuid,
    items: &mut [InvoiceSummary],
) -> AppResult<()> {
    let sup_ids: Vec<Uuid> = items.iter().map(|i| i.supplier_id).collect();
    let po_ids: Vec<Uuid> = items.iter().filter_map(|i| i.purchase_order_id).collect();
    let sup: HashMap<Uuid, String> = suppliers::names_by_id(conn, company_id, &sup_ids)
        .await?
        .into_iter()
        .collect();
    let pos: HashMap<Uuid, String> = po_orders::numbers_by_id(conn, company_id, &po_ids)
        .await?
        .into_iter()
        .collect();
    let ids: Vec<Uuid> = items.iter().map(|i| i.id).collect();
    let paid = crate::settlement::of(conn, company_id, &SOURCES, &ids).await?;
    let in_run: Vec<Uuid> = crate::payment_runs::in_payment(conn, company_id, &ids).await?;
    let credited_ids: Vec<Uuid> = items.iter().filter_map(|i| i.credited_invoice_id).collect();
    let credited: HashMap<Uuid, String> = sqlx::query_as::<_, (Uuid, String)>(
        "SELECT id, number FROM finance.supplier_invoices WHERE company_id = $1 AND id = ANY($2)",
    )
    .bind(company_id)
    .bind(&credited_ids)
    .fetch_all(&mut *conn)
    .await?
    .into_iter()
    .collect();
    for i in items {
        i.supplier_name = sup.get(&i.supplier_id).cloned().unwrap_or_default();
        i.purchase_order_number = i.purchase_order_id.and_then(|p| pos.get(&p).cloned());
        i.credited_invoice_number = i
            .credited_invoice_id
            .and_then(|c| credited.get(&c).cloned());
        if let Some(s) = paid.get(&i.id) {
            i.amount_due = Some(s.amount_due);
            i.payment_state = Some(s.state.to_string());
            if s.state != "paid" && in_run.contains(&i.id) {
                i.payment_state = Some("in_payment".into());
            }
        }
    }
    Ok(())
}

/// Loads an invoice header of the company, optionally locking the row.
async fn load_summary(
    conn: &mut PgConnection,
    company_id: Uuid,
    id: Uuid,
    lock: bool,
) -> AppResult<InvoiceSummary> {
    let sql = format!(
        "{SELECT_SUMMARY} WHERE company_id = $1 AND id = $2{}",
        if lock { " FOR UPDATE" } else { "" }
    );
    let mut s = sqlx::query_as::<_, InvoiceSummary>(sqlx::AssertSqlSafe(sql))
        .bind(company_id)
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or(AppError::NotFound("supplier invoice"))?;
    fill_names(conn, company_id, std::slice::from_mut(&mut s)).await?;
    Ok(s)
}

/// Loads the lines of an invoice in order.
pub(crate) async fn load_lines(
    conn: &mut PgConnection,
    invoice_id: Uuid,
) -> AppResult<Vec<InvoiceLine>> {
    let mut lines = sqlx::query_as::<_, InvoiceLine>(
        "SELECT id, invoice_id, line_number, purchase_order_line_id, credited_line_id, product_id,
                description, quantity, unit_price, vat_rate, reverse_charge_rate, nature, line_net,
                line_vat, line_gross
         FROM finance.supplier_invoice_lines WHERE invoice_id = $1 ORDER BY line_number",
    )
    .bind(invoice_id)
    .fetch_all(&mut *conn)
    .await?;
    let tags: Vec<(Uuid, Uuid, Uuid)> = sqlx::query_as(
        "SELECT a.company_id, a.line_id, a.analytic_account_id
           FROM finance.supplier_invoice_line_analytics a
           JOIN finance.supplier_invoice_lines l ON l.id = a.line_id
          WHERE l.invoice_id = $1",
    )
    .bind(invoice_id)
    .fetch_all(&mut *conn)
    .await?;
    let Some(company_id) = tags.first().map(|t| t.0) else {
        return Ok(lines);
    };
    let ids: Vec<Uuid> = tags.iter().map(|t| t.2).collect();
    let known = describe_tags(conn, company_id, &ids).await?;
    for line in &mut lines {
        let of_line = |k: &&AnalyticTag| {
            tags.iter()
                .any(|t| t.1 == line.id && t.2 == k.analytic_account_id)
        };
        line.analytics = known.iter().filter(of_line).cloned().collect();
    }
    Ok(lines)
}

/// Loads an invoice with its lines and the live match report.
pub async fn load(conn: &mut PgConnection, company_id: Uuid, id: Uuid) -> AppResult<InvoiceDetail> {
    let summary = load_summary(conn, company_id, id, false).await?;
    let lines = load_lines(conn, id).await?;
    let match_report = match_report(conn, company_id, &summary, &lines).await?;
    Ok(InvoiceDetail {
        reverse_charge_vat: reverse_charge(&lines).into_values().sum(),
        summary,
        lines,
        match_report,
    })
}

/// Lists invoices of the company, newest first.
pub async fn list(
    conn: &mut PgConnection,
    company_id: Uuid,
    f: InvoiceFilter,
) -> AppResult<InvoicePage> {
    /// Appends the WHERE clause of the list filters to the query.
    fn filters(qb: &mut QueryBuilder<sqlx::Postgres>, company_id: Uuid, f: &InvoiceFilter) {
        qb.push(" WHERE company_id = ").push_bind(company_id);
        if let Some(s) = &f.status {
            qb.push(" AND status = ").push_bind(s.as_str());
        }
        if let Some(k) = &f.kind {
            qb.push(" AND kind = ").push_bind(k.as_str());
        }
        if let Some(c) = f.credited_invoice_id {
            qb.push(" AND credited_invoice_id = ").push_bind(c);
        }
        if let Some(s) = f.supplier_id {
            qb.push(" AND supplier_id = ").push_bind(s);
        }
        if let Some(p) = f.purchase_order_id {
            qb.push(" AND purchase_order_id = ").push_bind(p);
        }
        if let Some(s) = &f.payment_state {
            // In a live payment run, and not paid yet: the other open states leave those out.
            let in_run = " id IN (SELECT invoice_id FROM finance.payment_run_items WHERE live AND company_id = ";
            if s == "in_payment" {
                qb.push(" AND").push(in_run).push_bind(company_id).push(")");
                crate::settlement::push_filter(
                    qb,
                    company_id,
                    "id",
                    &SOURCES,
                    "not_paid_or_partial",
                );
            } else {
                crate::settlement::push_filter(qb, company_id, "id", &SOURCES, s);
                if s != "paid" {
                    qb.push(" AND NOT")
                        .push(in_run)
                        .push_bind(company_id)
                        .push(")");
                }
            }
        }
        if let Some(like) = tradocraft_core::search::pattern(f.q.as_deref()) {
            qb.push(" AND (core.search_fold(invoice_number) LIKE core.search_fold(")
                .push_bind(like.clone())
                .push(") ESCAPE '\\' OR core.search_fold(number) LIKE core.search_fold(")
                .push_bind(like)
                .push(") ESCAPE '\\')");
        }
    }
    if let Some(s) = &f.status
        && !STATUSES.contains(&s.as_str())
    {
        return Err(AppError::Validation(format!(
            "status must be one of {}",
            STATUSES.join(", ")
        )));
    }
    if let Some(s) = &f.payment_state
        && s != "in_payment"
    {
        crate::settlement::check_state(s)?;
    }
    if let Some(k) = &f.kind
        && !KINDS.contains(&k.as_str())
    {
        return Err(AppError::Validation(format!(
            "kind must be one of {}",
            KINDS.join(", ")
        )));
    }
    let mut count = QueryBuilder::new("SELECT count(*) FROM finance.supplier_invoices");
    filters(&mut count, company_id, &f);
    let total: i64 = count.build_query_scalar().fetch_one(&mut *conn).await?;

    let mut qb = QueryBuilder::new(SELECT_SUMMARY);
    filters(&mut qb, company_id, &f);
    qb.push(" ORDER BY created_at DESC, id DESC LIMIT ")
        .push_bind(f.limit.unwrap_or(50).clamp(1, 200))
        .push(" OFFSET ")
        .push_bind(f.offset.unwrap_or(0).max(0));
    let mut items: Vec<InvoiceSummary> = qb.build_query_as().fetch_all(&mut *conn).await?;
    fill_names(conn, company_id, &mut items).await?;
    Ok(InvoicePage { items, total })
}

/// Order lines of an invoice's purchase order, prefilled with what is received and not yet
/// invoiced (all non-disputed invoices counted).
async fn prefill(
    conn: &mut PgConnection,
    company_id: Uuid,
    po: &PurchaseOrderDetail,
) -> AppResult<Vec<InvoiceLineInput>> {
    let received: HashMap<Uuid, Decimal> =
        receipts::received_quantities(conn, company_id, po.summary.id)
            .await?
            .into_iter()
            .collect();
    let ids: Vec<Uuid> = po.lines.iter().map(|l| l.id).collect();
    let invoiced = invoiced_by_po_line(conn, company_id, &ids, None).await?;
    Ok(po
        .lines
        .iter()
        .filter_map(|l| {
            let open = received.get(&l.id).copied().unwrap_or_default()
                - invoiced.get(&l.id).copied().unwrap_or_default();
            (open > Decimal::ZERO).then_some(InvoiceLineInput {
                purchase_order_line_id: Some(l.id),
                product_id: Some(l.product_id),
                description: None,
                quantity: open,
                unit_price: l.unit_price,
                vat_rate: None,
                reverse_charge_rate: None,
                nature: None,
                analytics: None,
            })
        })
        .collect())
}

/// Trims the supplier invoice number and rejects an empty or overlong one.
fn required_number(raw: &str) -> AppResult<String> {
    let n = raw.trim();
    if n.is_empty() || n.len() > 64 {
        return Err(AppError::Validation(
            "invoice number is required (at most 64 characters)".into(),
        ));
    }
    Ok(n.to_string())
}

/// Registers a draft invoice (optionally from a purchase order), audited.
pub async fn create(
    conn: &mut PgConnection,
    user: &CurrentUser,
    input: NewInvoiceInput,
) -> AppResult<InvoiceDetail> {
    let invoice_number = required_number(&input.invoice_number)?;
    let remittance = remittance_reference(input.remittance_reference.as_deref())?;
    let po = match input.purchase_order_id {
        Some(po_id) => {
            po_orders::lock(conn, user.company_id, po_id).await?;
            let po = po_orders::load(conn, user.company_id, po_id).await?;
            if matches!(po.summary.status.as_str(), "draft" | "cancelled") {
                return Err(AppError::Conflict(format!(
                    "purchase order {} is {} and cannot be invoiced",
                    po.summary.number, po.summary.status
                )));
            }
            Some(po)
        }
        None => None,
    };
    let supplier_id = match (&po, input.supplier_id) {
        (Some(po), Some(s)) if po.summary.supplier_id != s => {
            return Err(AppError::Validation(
                "the supplier is not the supplier of the purchase order".into(),
            ))
        }
        (Some(po), _) => po.summary.supplier_id,
        (None, Some(s)) => s,
        (None, None) => {
            return Err(AppError::Validation(
                "supplier_id or purchase_order_id is required".into(),
            ))
        }
    };
    let supplier = suppliers::load(conn, user.company_id, supplier_id).await?;
    let currency = match &po {
        Some(po) => {
            let c = match &input.currency {
                Some(c) => suppliers::normalize_currency(c)?,
                None => po.summary.currency.clone(),
            };
            if c != po.summary.currency {
                return Err(AppError::Validation(format!(
                    "invoice currency {c} differs from the purchase order currency {}",
                    po.summary.currency
                )));
            }
            c
        }
        None => {
            suppliers::normalize_currency(input.currency.as_deref().unwrap_or(&supplier.currency))?
        }
    };
    let lines = match input.lines.filter(|l| !l.is_empty()) {
        Some(l) => l,
        None => match &po {
            Some(po) => {
                let l = prefill(conn, user.company_id, po).await?;
                if l.is_empty() {
                    return Err(AppError::Validation(
                        "nothing received on this purchase order is left to invoice".into(),
                    ));
                }
                l
            }
            None => {
                return Err(AppError::Validation(
                    "invoice must contain at least one line".into(),
                ))
            }
        },
    };
    let (vat_regime, valid) = validate_lines(
        conn,
        user.company_id,
        &supplier.country,
        input.invoice_date,
        lines,
        po.as_ref(),
        &[],
        input.vat_regime.as_deref(),
    )
    .await?;
    let due_date = input
        .due_date
        .unwrap_or(input.invoice_date + Duration::days(supplier.payment_terms_days as i64));

    let id = new_id();
    let year = today().year();
    let seq = numbering::next_number(conn, user.company_id, "SI", year).await?;
    let number = format!("SI{year}-{seq:05}");
    sqlx::query(
        "INSERT INTO finance.supplier_invoices
            (id, company_id, number, supplier_id, purchase_order_id, invoice_number, invoice_date,
             due_date, currency, status, notes, created_by_user_id, remittance_reference,
             vat_regime)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, 'draft', $10, $11, $12, $13)",
    )
    .bind(id)
    .bind(user.company_id)
    .bind(&number)
    .bind(supplier_id)
    .bind(input.purchase_order_id)
    .bind(&invoice_number)
    .bind(input.invoice_date)
    .bind(due_date)
    .bind(&currency)
    .bind(input.notes.unwrap_or_default().trim())
    .bind(user.user_id)
    .bind(&remittance)
    .bind(&vat_regime)
    .execute(&mut *conn)
    .await
    .map_err(duplicate_or)?;
    let (net, vat) = insert_lines(conn, user.company_id, id, &valid).await?;
    set_totals(conn, id, net, vat).await?;
    audit::record(
        conn,
        user,
        "supplier_invoice",
        id,
        "created",
        serde_json::json!({
            "number": number,
            "invoice_number": invoice_number,
            "supplier_id": supplier_id,
            "purchase_order_id": input.purchase_order_id,
            "vat_regime": vat_regime,
            "gross_total": (net + vat).to_string(),
        }),
    )
    .await?;
    load(conn, user.company_id, id).await
}

/// Registers a draft credit note for an approved invoice (audited). Each line credits a line of
/// the invoice, at its VAT rate and, unless given, its unit price; the credit note takes the
/// invoice's supplier and currency.
pub async fn create_credit_note(
    conn: &mut PgConnection,
    user: &CurrentUser,
    invoice_id: Uuid,
    input: NewCreditNoteInput,
) -> AppResult<InvoiceDetail> {
    let invoice_number = required_number(&input.invoice_number)?;
    let inv = lock(conn, user.company_id, invoice_id).await?;
    if inv.kind != "invoice" || inv.status != "approved" {
        return Err(AppError::Conflict(format!(
            "{} is not an approved invoice: only an approved invoice can be credited",
            inv.number
        )));
    }
    if input.lines.is_empty() {
        return Err(AppError::Validation(
            "a credit note must contain at least one line".into(),
        ));
    }
    let invoice_lines = load_lines(conn, invoice_id).await?;
    // What approved credit notes credited of each line, net and VAT: the VAT of a credit is cut to
    // what is left of the line's, so that crediting a line in parts does not credit more VAT than
    // it billed, and the part that credits the rest of the line takes the rest of its VAT.
    let mut credited: HashMap<Uuid, (Decimal, Decimal)> =
        sqlx::query_as::<_, (Uuid, Decimal, Decimal)>(
            "SELECT l.credited_line_id, sum(l.line_net), sum(l.line_vat)
               FROM finance.supplier_invoice_lines l
               JOIN finance.supplier_invoices i ON i.id = l.invoice_id
              WHERE i.company_id = $1 AND i.kind = 'credit_note' AND i.status = 'approved'
                AND i.credited_invoice_id = $2 AND l.credited_line_id IS NOT NULL
              GROUP BY l.credited_line_id",
        )
        .bind(user.company_id)
        .bind(invoice_id)
        .fetch_all(&mut *conn)
        .await?
        .into_iter()
        .map(|(id, net, vat)| (id, (net, vat)))
        .collect();
    let mut valid = Vec::new();
    for (idx, l) in input.lines.into_iter().enumerate() {
        let n = idx + 1;
        let bad = |m: &str| AppError::Validation(format!("line {n}: {m}"));
        let line = invoice_lines
            .iter()
            .find(|x| x.id == l.credited_line_id)
            .ok_or_else(|| bad("the credited line is not a line of the invoice"))?;
        let unit_price = l.unit_price.unwrap_or(line.unit_price);
        if l.quantity <= Decimal::ZERO {
            return Err(bad("quantity must be greater than zero"));
        }
        if unit_price < Decimal::ZERO {
            return Err(bad("unit price cannot be negative"));
        }
        if l.quantity > MAX_QUANTITY || unit_price > MAX_QUANTITY {
            return Err(bad("quantity or unit price too large"));
        }
        if l.quantity.scale() > 4 || unit_price.scale() > 4 {
            return Err(bad(
                "quantity and unit price allow at most 4 decimal places",
            ));
        }
        let net = money(l.quantity * unit_price);
        let so_far = credited.entry(line.id).or_default();
        let vat_left = (line.line_vat - so_far.1).max(Decimal::ZERO);
        let vat = if so_far.0 + net >= line.line_net {
            vat_left
        } else {
            money(net * line.vat_rate / Decimal::from(100)).min(vat_left)
        };
        so_far.0 += net;
        so_far.1 += vat;
        if net + vat > MAX_AMOUNT {
            return Err(bad("amount too large"));
        }
        valid.push(ValidLine {
            po_line_id: None,
            credited_line_id: Some(line.id),
            product_id: line.product_id,
            description: line.description.clone(),
            quantity: l.quantity,
            unit_price,
            vat_rate: line.vat_rate,
            reverse_charge_rate: line.reverse_charge_rate,
            nature: line.nature.clone(),
            net,
            vat,
            analytics: line.analytics.clone(),
        });
    }
    let id = new_id();
    let year = today().year();
    let seq = numbering::next_number(conn, user.company_id, "SI", year).await?;
    let number = format!("SI{year}-{seq:05}");
    sqlx::query(
        "INSERT INTO finance.supplier_invoices
            (id, company_id, number, kind, credited_invoice_id, supplier_id, invoice_number,
             invoice_date, due_date, currency, status, notes, created_by_user_id,
             vat_regime)
         VALUES ($1, $2, $3, 'credit_note', $4, $5, $6, $7, $8, $9, 'draft', $10, $11, $12)",
    )
    .bind(id)
    .bind(user.company_id)
    .bind(&number)
    .bind(invoice_id)
    .bind(inv.supplier_id)
    .bind(&invoice_number)
    .bind(input.invoice_date)
    .bind(input.due_date.unwrap_or(input.invoice_date))
    .bind(&inv.currency)
    .bind(input.notes.unwrap_or_default().trim())
    .bind(user.user_id)
    .bind(&inv.vat_regime)
    .execute(&mut *conn)
    .await
    .map_err(duplicate_or)?;
    let (net, vat) = insert_lines(conn, user.company_id, id, &valid).await?;
    set_totals(conn, id, net, vat).await?;
    audit::record(
        conn,
        user,
        "supplier_invoice",
        id,
        "created",
        serde_json::json!({
            "number": number,
            "kind": "credit_note",
            "invoice_number": invoice_number,
            "credited_invoice": inv.number,
            "gross_total": (net + vat).to_string(),
        }),
    )
    .await?;
    load(conn, user.company_id, id).await
}

/// Stores the invoice totals.
async fn set_totals(
    conn: &mut PgConnection,
    id: Uuid,
    net: Decimal,
    vat: Decimal,
) -> AppResult<()> {
    sqlx::query(
        "UPDATE finance.supplier_invoices
         SET net_total = $2, vat_total = $3, gross_total = $4, updated_at = now() WHERE id = $1",
    )
    .bind(id)
    .bind(net)
    .bind(vat)
    .bind(net + vat)
    .execute(conn)
    .await?;
    Ok(())
}

/// The 409 for an action the invoice status does not allow.
fn conflict_status(inv: &InvoiceSummary, what: &str) -> AppError {
    AppError::Conflict(format!(
        "invoice {} is {} and cannot be {what}",
        inv.number, inv.status
    ))
}

/// Locks the invoice (and its purchase order, in the same order everywhere) and returns it.
pub(crate) async fn lock(
    conn: &mut PgConnection,
    company_id: Uuid,
    id: Uuid,
) -> AppResult<InvoiceSummary> {
    let pre = load_summary(conn, company_id, id, false).await?;
    if let Some(po) = pre.purchase_order_id {
        po_orders::lock(conn, company_id, po).await?;
    }
    load_summary(conn, company_id, id, true).await
}

/// What each line keeps of the stored lines, for a program that does not send it. Unchanged lines are
/// found first, each stored line once; then those at the same place with only another description.
/// One that changed takes that of the lines it can be, when they
/// all have the same; else nothing.
fn kept<T: PartialEq>(
    lines: &[InvoiceLineInput],
    old: &[InvoiceLine],
    of: impl Fn(&InvoiceLine) -> T,
) -> Vec<Option<T>> {
    let alike = |l: &InvoiceLineInput, o: &InvoiceLine| {
        let description = l.description.as_deref().unwrap_or_default().trim();
        o.purchase_order_line_id == l.purchase_order_line_id
            && (l.purchase_order_line_id.is_some() || o.description == description)
    };
    let same_amounts = |l: &InvoiceLineInput, o: &InvoiceLine| {
        (o.quantity, o.unit_price) == (l.quantity, l.unit_price)
            && l.vat_rate.is_none_or(|v| v == o.vat_rate)
            && l.reverse_charge_rate
                .is_none_or(|v| v == o.reverse_charge_rate)
    };
    let unchanged = |l: &InvoiceLineInput, o: &InvoiceLine| {
        let description = l.description.as_deref().unwrap_or_default().trim();
        alike(l, o)
            && (description.is_empty() || o.description == description)
            && same_amounts(l, o)
    };
    let mut left: Vec<&InvoiceLine> = old.iter().collect();
    let mut out: Vec<Option<T>> = lines
        .iter()
        .map(|l| {
            let same = left.iter().position(|o| unchanged(l, o))?;
            Some(of(left.remove(same)))
        })
        .collect();
    if lines.len() == old.len() {
        for ((l, o), slot) in lines.iter().zip(old).zip(&mut out) {
            let renamed = slot.is_none()
                && o.purchase_order_line_id == l.purchase_order_line_id
                && o.product_id == l.product_id
                && same_amounts(l, o);
            if let Some(at) = left.iter().position(|x| renamed && x.id == o.id) {
                *slot = Some(of(left.remove(at)));
            }
        }
    }
    for (l, slot) in lines.iter().zip(&mut out).filter(|(_, s)| s.is_none()) {
        let mut can_be = left.iter().filter(|o| alike(l, o));
        let first = can_be.next().map(|o| of(o));
        if can_be.all(|o| Some(of(o)) == first) {
            *slot = first;
        }
    }
    out
}

/// A program that does not know analytic accounts sends the lines without any. That is not a choice:
/// the lines that are still there keep those they have; else they take those of the order.
fn keep_analytics(lines: &mut [InvoiceLineInput], old: &[InvoiceLine]) {
    if lines.iter().any(|l| l.analytics.is_some()) {
        return;
    }
    let found = kept(lines, old, |o| tag_ids(&o.analytics));
    for (l, tags) in lines.iter_mut().zip(found) {
        l.analytics = tags;
    }
}

/// The same for a program that does not know the reverse charge.
fn keep_reverse_charge(lines: &mut [InvoiceLineInput], old: &[InvoiceLine]) {
    let found = kept(lines, old, |o| o.reverse_charge_rate);
    for (l, rate) in lines.iter_mut().zip(found) {
        l.reverse_charge_rate = l.reverse_charge_rate.or(rate);
    }
}

/// The same for a program that does not know the kinds of purchase.
fn keep_nature(lines: &mut [InvoiceLineInput], old: &[InvoiceLine]) {
    let found = kept(lines, old, |o| o.nature.clone());
    for (l, nature) in lines.iter_mut().zip(found) {
        l.nature = l.nature.take().or(nature);
    }
}

/// Changes a draft invoice and replaces its lines when given (audited); other statuses give 409.
pub async fn update(
    conn: &mut PgConnection,
    user: &CurrentUser,
    id: Uuid,
    input: UpdateInvoiceInput,
) -> AppResult<InvoiceDetail> {
    let inv = lock(conn, user.company_id, id).await?;
    if inv.status != "draft" {
        return Err(conflict_status(&inv, "edited"));
    }
    let invoice_number = match &input.invoice_number {
        Some(n) => required_number(n)?,
        None => inv.invoice_number.clone(),
    };
    let remittance = match input.remittance_reference.as_deref() {
        Some(r) => remittance_reference(Some(r))?,
        None => inv.remittance_reference.clone(),
    };
    // VAT on a line means that the supplier charged it, as when the invoice is registered.
    let charged = input.lines.as_ref().is_some_and(|lines| {
        let mut rates = lines.iter().filter_map(|l| l.vat_rate);
        rates.any(|r| !r.is_zero())
    });
    let vat_regime = match input.vat_regime.as_deref() {
        Some(r) => r,
        None if charged && inv.kind == "invoice" => "domestic",
        None => inv.vat_regime.as_str(),
    };
    let changed = vat_regime != inv.vat_regime;
    if changed && inv.kind == "credit_note" {
        return Err(AppError::Validation(
            "a credit note has the VAT regime of its invoice".into(),
        ));
    }
    if changed && input.lines.is_none() {
        return Err(AppError::Validation(
            "a change of the VAT regime needs the lines, with their rates".into(),
        ));
    }
    sqlx::query(
        "UPDATE finance.supplier_invoices
         SET invoice_number = $2, invoice_date = $3, due_date = $4, notes = $5,
             remittance_reference = $6, vat_regime = $7, updated_at = now()
         WHERE id = $1 AND company_id = $8",
    )
    .bind(id)
    .bind(&invoice_number)
    .bind(input.invoice_date.unwrap_or(inv.invoice_date))
    .bind(input.due_date.unwrap_or(inv.due_date))
    .bind(
        input
            .notes
            .as_deref()
            .map(str::trim)
            .unwrap_or(inv.notes.as_str()),
    )
    .bind(&remittance)
    .bind(vat_regime)
    .bind(user.company_id)
    .execute(&mut *conn)
    .await
    .map_err(duplicate_or)?;
    if let Some(mut lines) = input.lines {
        if inv.kind == "credit_note" {
            return Err(AppError::Validation(
                "the lines of a credit note are not replaced: delete the draft and register it again"
                    .into(),
            ));
        }
        refuse_if_credited(conn, user.company_id, &inv, "replaced").await?;
        let po = match inv.purchase_order_id {
            Some(p) => Some(po_orders::load(conn, user.company_id, p).await?),
            None => None,
        };
        let supplier = suppliers::load(conn, user.company_id, inv.supplier_id).await?;
        let old = load_lines(conn, id).await?;
        keep_analytics(&mut lines, &old);
        if !changed {
            keep_reverse_charge(&mut lines, &old);
        }
        keep_nature(&mut lines, &old);
        let kept: Vec<Uuid> = old.iter().flat_map(|l| tag_ids(&l.analytics)).collect();
        let invoice_date = input.invoice_date.unwrap_or(inv.invoice_date);
        let (_, valid) = validate_lines(
            conn,
            user.company_id,
            &supplier.country,
            invoice_date,
            lines,
            po.as_ref(),
            &kept,
            Some(vat_regime),
        )
        .await?;
        sqlx::query("DELETE FROM finance.supplier_invoice_lines WHERE invoice_id = $1")
            .bind(id)
            .execute(&mut *conn)
            .await?;
        let (net, vat) = insert_lines(conn, user.company_id, id, &valid).await?;
        set_totals(conn, id, net, vat).await?;
    }
    audit::record(
        conn,
        user,
        "supplier_invoice",
        id,
        "updated",
        serde_json::json!({ "number": inv.number, "invoice_number": invoice_number }),
    )
    .await?;
    load(conn, user.company_id, id).await
}

/// Deletes a draft invoice (audited); other statuses give 409.
pub async fn delete(conn: &mut PgConnection, user: &CurrentUser, id: Uuid) -> AppResult<()> {
    let inv = lock(conn, user.company_id, id).await?;
    if inv.status != "draft" {
        return Err(conflict_status(&inv, "deleted"));
    }
    refuse_if_credited(conn, user.company_id, &inv, "deleted").await?;
    sqlx::query("DELETE FROM finance.supplier_invoices WHERE id = $1")
        .bind(id)
        .execute(&mut *conn)
        .await?;
    audit::record(
        conn,
        user,
        "supplier_invoice",
        id,
        "deleted",
        serde_json::json!({ "number": inv.number, "invoice_number": inv.invoice_number }),
    )
    .await?;
    Ok(())
}

/// Numbers of the credit notes of an invoice, only the approved ones when asked.
async fn credit_notes_of(
    conn: &mut PgConnection,
    company_id: Uuid,
    invoice_id: Uuid,
    approved_only: bool,
) -> AppResult<Vec<String>> {
    Ok(sqlx::query_scalar(
        "SELECT number FROM finance.supplier_invoices
          WHERE company_id = $1 AND credited_invoice_id = $2
            AND (NOT $3 OR status = 'approved')
          ORDER BY number",
    )
    .bind(company_id)
    .bind(invoice_id)
    .bind(approved_only)
    .fetch_all(conn)
    .await?)
}

/// The 409 for an invoice whose lines credit notes point at.
async fn refuse_if_credited(
    conn: &mut PgConnection,
    company_id: Uuid,
    inv: &InvoiceSummary,
    what: &str,
) -> AppResult<()> {
    let notes = credit_notes_of(conn, company_id, inv.id, false).await?;
    if notes.is_empty() {
        return Ok(());
    }
    Err(AppError::Conflict(format!(
        "invoice {} has credit notes ({}) and its lines cannot be {what}: delete the draft or disputed credit notes first",
        inv.number,
        notes.join(", ")
    )))
}

/// Sets the invoice status.
async fn set_status(conn: &mut PgConnection, id: Uuid, status: &str) -> AppResult<()> {
    sqlx::query(
        "UPDATE finance.supplier_invoices SET status = $2, updated_at = now() WHERE id = $1",
    )
    .bind(id)
    .bind(status)
    .execute(conn)
    .await?;
    Ok(())
}

/// Re-evaluates the match of a draft or matched invoice: all lines ok makes it `matched`,
/// otherwise it is (back) in `draft`. Returns the invoice with the report.
pub async fn submit_match(
    conn: &mut PgConnection,
    user: &CurrentUser,
    id: Uuid,
) -> AppResult<InvoiceDetail> {
    let inv = lock(conn, user.company_id, id).await?;
    if !matches!(inv.status.as_str(), "draft" | "matched") {
        return Err(conflict_status(&inv, "matched again"));
    }
    let lines = load_lines(conn, id).await?;
    let report = match_report(conn, user.company_id, &inv, &lines).await?;
    let status = if report.matched { "matched" } else { "draft" };
    set_status(conn, id, status).await?;
    audit::record(
        conn,
        user,
        "supplier_invoice",
        id,
        "match_evaluated",
        serde_json::json!({
            "number": inv.number,
            "matched": report.matched,
            "issues": report.lines.iter().filter(|l| !l.issues.is_empty()).count(),
        }),
    )
    .await?;
    load(conn, user.company_id, id).await
}

/// Revalues the stock of the products on an invoice whose price differs from the purchase order
/// (ADR 0123 decision 4): for the received quantity of each order line it bills, the price
/// difference converted at the rate of the invoice date. `approved` false withdraws what an
/// earlier approval booked.
///
/// The received units of an order line are billed once: lines of other approved invoices
/// and earlier lines of this one come first. What is left of the line's receipts in stock is
/// shared by the invoices in proportion to the units they bill (see
/// `costing::revalue_for_invoice`).
async fn revalue_stock(
    conn: &mut PgConnection,
    user: &CurrentUser,
    inv: &InvoiceSummary,
    lines: &[InvoiceLine],
    approved: bool,
) -> AppResult<()> {
    let Some(po_id) = inv.purchase_order_id else {
        return Ok(());
    };
    let po = po_orders::load(conn, user.company_id, po_id).await?;
    let billed: Vec<(Uuid, Decimal)> = sqlx::query_as(
        "SELECT l.purchase_order_line_id, sum(l.quantity)
           FROM finance.supplier_invoice_lines l
           JOIN finance.supplier_invoices i ON i.id = l.invoice_id
          WHERE i.company_id = $1 AND i.purchase_order_id = $2 AND i.id <> $3
            AND i.status = 'approved' AND l.purchase_order_line_id IS NOT NULL
          GROUP BY l.purchase_order_line_id",
    )
    .bind(user.company_id)
    .bind(po_id)
    .bind(inv.id)
    .fetch_all(&mut *conn)
    .await?;
    let mut used: HashMap<Uuid, Decimal> = billed.into_iter().collect();
    let receipt_lines = receipts::receipt_lines(&mut *conn, user.company_id, po_id).await?;
    // The cost rows are locked in one order (by product id), so two invoices that list the same
    // products in another order cannot deadlock.
    let mut products: Vec<Uuid> = lines
        .iter()
        .filter_map(|l| l.purchase_order_line_id)
        .filter_map(|p| po.lines.iter().find(|pl| pl.id == p))
        .map(|pl| pl.product_id)
        .collect();
    products.sort();
    products.dedup();
    for product in products {
        costing::lock_product_cost(&mut *conn, user.company_id, product).await?;
    }
    let mut rate = None;
    for l in lines {
        let Some(pl) = l
            .purchase_order_line_id
            .and_then(|p| po.lines.iter().find(|pl| pl.id == p))
        else {
            continue;
        };
        let used = used.entry(pl.id).or_default();
        let received = l
            .quantity
            .min(pl.quantity_received - *used)
            .max(Decimal::ZERO);
        *used += received;
        let difference = if approved && l.unit_price != pl.unit_price && received > Decimal::ZERO {
            let rate = match rate {
                Some(r) => r,
                None => {
                    let r = costing::rate_on(
                        &mut *conn,
                        user.company_id,
                        &inv.currency,
                        inv.invoice_date,
                    )
                    .await?;
                    rate = Some(r);
                    r
                }
            };
            (l.unit_price - pl.unit_price)
                .checked_mul(received)
                .and_then(|d| d.checked_mul(rate))
                .ok_or_else(|| {
                    AppError::Validation(format!(
                        "line {}: the price difference is too large to value the stock",
                        l.line_number
                    ))
                })?
        } else {
            Decimal::ZERO
        };
        let receipts: Vec<(&str, Uuid, Decimal)> = receipt_lines
            .iter()
            .filter(|r| r.0 == pl.id)
            .map(|r| ("goods_receipt", r.1, r.2))
            .collect();
        costing::revalue_for_invoice(
            &mut *conn,
            user.company_id,
            user.user_id,
            pl.product_id,
            &receipts,
            pl.quantity_received,
            received,
            difference,
            "invoice_price",
            (costing::INVOICE_LINE, l.id),
            inv.id,
        )
        .await?;
    }
    Ok(())
}

/// Refuses an approval that would bill more of an order line than has been received, counting the
/// other approved invoices. An override does not cover it: the received units are what an
/// approval revalues, so billing ahead of a receipt would make the stock value depend on the order
/// of approvals and receipts. The order is locked, as a receipt does, so the two cannot interleave.
async fn check_billed_within_received(
    conn: &mut PgConnection,
    user: &CurrentUser,
    inv: &InvoiceSummary,
    lines: &[InvoiceLine],
) -> AppResult<()> {
    let Some(po_id) = inv.purchase_order_id else {
        return Ok(());
    };
    let mut billing: HashMap<Uuid, Decimal> = HashMap::new();
    for l in lines {
        if let Some(p) = l.purchase_order_line_id {
            *billing.entry(p).or_default() += l.quantity;
        }
    }
    if billing.is_empty() {
        return Ok(());
    }
    po_orders::lock(&mut *conn, user.company_id, po_id).await?;
    let po = po_orders::load(&mut *conn, user.company_id, po_id).await?;
    let billed: HashMap<Uuid, Decimal> = sqlx::query_as::<_, (Uuid, Decimal)>(
        "SELECT l.purchase_order_line_id, sum(l.quantity)
           FROM finance.supplier_invoice_lines l
           JOIN finance.supplier_invoices i ON i.id = l.invoice_id
          WHERE i.company_id = $1 AND i.purchase_order_id = $2 AND i.id <> $3
            AND i.status = 'approved' AND l.purchase_order_line_id IS NOT NULL
          GROUP BY l.purchase_order_line_id",
    )
    .bind(user.company_id)
    .bind(po_id)
    .bind(inv.id)
    .fetch_all(&mut *conn)
    .await?
    .into_iter()
    .collect();
    let mut over: Vec<String> = Vec::new();
    for pl in &po.lines {
        let Some(this) = billing.get(&pl.id) else {
            continue;
        };
        let total = billed.get(&pl.id).copied().unwrap_or_default() + this;
        if total > pl.quantity_received {
            over.push(format!(
                "{} (billed {}, received {})",
                pl.product_code,
                total.normalize(),
                pl.quantity_received.normalize()
            ));
        }
    }
    if !over.is_empty() {
        return Err(AppError::Conflict(format!(
            "invoice {} would bill more than has been received of: {}; approve it once the goods are received, or correct the quantities",
            inv.number,
            over.join(", ")
        )));
    }
    Ok(())
}

/// Approves an invoice. Needs a clean match now; otherwise an `override_reason` is required and
/// recorded. An override does not allow billing more than has been received (see
/// [`check_billed_within_received`]). Only draft and matched invoices can be approved (audited).
pub async fn approve(
    conn: &mut PgConnection,
    user: &CurrentUser,
    id: Uuid,
    input: ApproveInvoiceInput,
) -> AppResult<InvoiceDetail> {
    let inv = lock(conn, user.company_id, id).await?;
    if !matches!(inv.status.as_str(), "draft" | "matched") {
        return Err(conflict_status(&inv, "approved"));
    }
    let lines = load_lines(conn, id).await?;
    if inv.kind == "credit_note" {
        return approve_credit_note(conn, user, &inv, &lines).await;
    }
    let report = match_report(conn, user.company_id, &inv, &lines).await?;
    let reason = input
        .override_reason
        .as_deref()
        .map(str::trim)
        .unwrap_or_default()
        .to_string();
    let clean = report.matched;
    if !clean && reason.is_empty() {
        return Err(AppError::Conflict(format!(
            "invoice {} does not match its purchase order and receipts; an override_reason is required to approve it",
            inv.number
        )));
    }
    check_billed_within_received(conn, user, &inv, &lines).await?;
    let override_reason = if clean { "" } else { reason.as_str() };
    sqlx::query(
        "UPDATE finance.supplier_invoices
         SET status = 'approved', approved_by_user_id = $2, approved_at = now(),
             override_reason = $3, dispute_reason = '', updated_at = now()
         WHERE id = $1",
    )
    .bind(id)
    .bind(user.user_id)
    .bind(override_reason)
    .execute(&mut *conn)
    .await?;
    let line_ids: Vec<Uuid> = lines.iter().map(|l| l.id).collect();
    let revalued_after = costing::last_revaluation(
        &mut *conn,
        user.company_id,
        costing::INVOICE_LINE,
        &line_ids,
    )
    .await?;
    revalue_stock(conn, user, &inv, &lines, true).await?;
    // Post the approval to the ledger (ADR 0129), in this transaction.
    crate::ledger::post_supplier_invoice_approval(conn, user, &inv, &lines, revalued_after).await?;
    audit::record(
        conn,
        user,
        "supplier_invoice",
        id,
        "approved",
        serde_json::json!({
            "number": inv.number,
            "override": !clean,
            "override_reason": override_reason,
            "problem_lines": report.lines.iter().filter(|l| !l.issues.is_empty()).count(),
            "gross_total": inv.gross_total.to_string(),
        }),
    )
    .await?;
    load(conn, user.company_id, id).await
}

/// Approves a credit note: it may not credit more of an invoice line than the line billed, and
/// its invoice must still be approved (audited). The approval is posted to the ledger.
async fn approve_credit_note(
    conn: &mut PgConnection,
    user: &CurrentUser,
    note: &InvoiceSummary,
    lines: &[InvoiceLine],
) -> AppResult<InvoiceDetail> {
    let invoice_id = note
        .credited_invoice_id
        .ok_or(AppError::NotFound("supplier invoice"))?;
    let invoice = load_summary(conn, user.company_id, invoice_id, true).await?;
    if invoice.status != "approved" {
        return Err(AppError::Conflict(format!(
            "invoice {} is {}: a credit note is approved only while its invoice is approved",
            invoice.number, invoice.status
        )));
    }
    let credited: Vec<Uuid> = lines.iter().filter_map(|l| l.credited_line_id).collect();
    crate::landed_costs::refuse_if_spread(
        &mut *conn,
        user.company_id,
        &invoice,
        Some(&credited),
        "credited",
    )
    .await?;
    // A run pays the invoice in full: crediting it meanwhile would pay too much. Its payable lines
    // are locked as a run being prepared locks them, so neither slips past the other.
    sqlx::query(
        "SELECT 1 FROM accounting.journal_lines l
           JOIN accounting.journal_entries e ON e.company_id = l.company_id AND e.id = l.entry_id
          WHERE l.company_id = $1 AND e.source_type = 'supplier_invoice' AND e.source_id = $2
            AND l.partner_type = 'supplier'
          ORDER BY l.id FOR UPDATE OF l",
    )
    .bind(user.company_id)
    .bind(invoice_id)
    .execute(&mut *conn)
    .await?;
    crate::payment_runs::refuse_if_in_run(conn, user.company_id, invoice_id, "credited").await?;
    // Read under the invoice's lock, which every credit note approval takes, so two credit notes
    // approved at once cannot together credit more than the invoice billed.
    let report = match_report(conn, user.company_id, note, lines).await?;
    if !report.matched {
        return Err(AppError::Conflict(format!(
            "credit note {} credits more of invoice {} than it billed",
            note.number, invoice.number
        )));
    }
    sqlx::query(
        "UPDATE finance.supplier_invoices
         SET status = 'approved', approved_by_user_id = $2, approved_at = now(),
             override_reason = '', dispute_reason = '', updated_at = now()
         WHERE id = $1",
    )
    .bind(note.id)
    .bind(user.user_id)
    .execute(&mut *conn)
    .await?;
    crate::ledger::post_supplier_credit_note(conn, user, note, lines).await?;
    audit::record(
        conn,
        user,
        "supplier_invoice",
        note.id,
        "approved",
        serde_json::json!({
            "number": note.number,
            "kind": "credit_note",
            "credited_invoice": invoice.number,
            "gross_total": note.gross_total.to_string(),
        }),
    )
    .await?;
    load(conn, user.company_id, note.id).await
}

/// Disputes a draft, matched or approved invoice with a reason (audited). An approval is
/// withdrawn. An invoice with approved credit notes is not disputed until they are.
pub async fn dispute(
    conn: &mut PgConnection,
    user: &CurrentUser,
    id: Uuid,
    input: DisputeInvoiceInput,
) -> AppResult<InvoiceDetail> {
    let reason = input.reason.trim().to_string();
    if reason.is_empty() {
        return Err(AppError::Validation("a dispute reason is required".into()));
    }
    let inv = lock(conn, user.company_id, id).await?;
    if !matches!(inv.status.as_str(), "draft" | "matched" | "approved") {
        return Err(conflict_status(&inv, "disputed"));
    }
    crate::payment_runs::refuse_if_in_run(conn, user.company_id, id, "disputed").await?;
    let notes = credit_notes_of(conn, user.company_id, id, true).await?;
    if !notes.is_empty() {
        return Err(AppError::Conflict(format!(
            "invoice {} has approved credit notes ({}): dispute them first",
            inv.number,
            notes.join(", ")
        )));
    }
    let assets = tradocraft_accounting::assets::of_source(
        &mut *conn,
        user.company_id,
        source_of(&inv.kind),
        id,
        None,
    )
    .await?;
    if !assets.is_empty() {
        return Err(AppError::Conflict(format!(
            "invoice {} has fixed assets ({}): take them back to draft and delete them first",
            inv.number,
            assets.join(", ")
        )));
    }
    crate::landed_costs::refuse_if_spread(&mut *conn, user.company_id, &inv, None, "disputed")
        .await?;
    if let (Some(credited), "approved") = (inv.credited_invoice_id, inv.status.as_str()) {
        // The credit was counted when the line was spread. The invoice is locked after its credit
        // note, as the approval does it.
        let invoice = load_summary(&mut *conn, user.company_id, credited, true).await?;
        let lines: Vec<Uuid> = load_lines(&mut *conn, id)
            .await?
            .iter()
            .filter_map(|l| l.credited_line_id)
            .collect();
        crate::landed_costs::refuse_if_spread(
            &mut *conn,
            user.company_id,
            &invoice,
            Some(&lines),
            "changed by its credit note",
        )
        .await?;
    }
    sqlx::query(
        "UPDATE finance.supplier_invoices
         SET status = 'disputed', dispute_reason = $2, override_reason = '',
             approved_by_user_id = NULL, approved_at = NULL, updated_at = now()
         WHERE id = $1",
    )
    .bind(id)
    .bind(&reason)
    .execute(&mut *conn)
    .await?;
    if inv.status == "approved" && inv.kind == "credit_note" {
        crate::ledger::withdraw_supplier_credit_note(conn, user, &inv).await?;
    } else if inv.status == "approved" {
        let lines = load_lines(conn, id).await?;
        let line_ids: Vec<Uuid> = lines.iter().map(|l| l.id).collect();
        let revalued_after = costing::last_revaluation(
            &mut *conn,
            user.company_id,
            costing::INVOICE_LINE,
            &line_ids,
        )
        .await?;
        revalue_stock(conn, user, &inv, &lines, false).await?;
        // Withdraw the approval from the ledger (ADR 0129), in this transaction.
        crate::ledger::post_supplier_invoice_withdrawal(conn, user, &inv, &lines, revalued_after)
            .await?;
    }
    audit::record(
        conn,
        user,
        "supplier_invoice",
        id,
        "disputed",
        serde_json::json!({ "number": inv.number, "from": inv.status, "reason": reason }),
    )
    .await?;
    load(conn, user.company_id, id).await
}

/// Takes a disputed or matched invoice back to draft so it can be edited (audited). While
/// disputed an invoice does not count as invoiced on its order lines; reopening makes it count.
pub async fn reopen(
    conn: &mut PgConnection,
    user: &CurrentUser,
    id: Uuid,
) -> AppResult<InvoiceDetail> {
    let inv = lock(conn, user.company_id, id).await?;
    if !matches!(inv.status.as_str(), "disputed" | "matched") {
        return Err(conflict_status(&inv, "reopened"));
    }
    sqlx::query(
        "UPDATE finance.supplier_invoices
         SET status = 'draft', dispute_reason = '', updated_at = now() WHERE id = $1",
    )
    .bind(id)
    .execute(&mut *conn)
    .await?;
    audit::record(
        conn,
        user,
        "supplier_invoice",
        id,
        "reopened",
        serde_json::json!({ "number": inv.number, "from": inv.status }),
    )
    .await?;
    load(conn, user.company_id, id).await
}

/// Posts the approval of an invoice that was approved while automatic posting was off (the
/// backfill, ADR 0129). Its stock part is every revaluation of its lines since its last
/// withdrawal was posted, or all of them when no approval of it was ever posted: what the
/// approvals and disputes that never reached the ledger left in the stock value.
pub(crate) async fn post_unposted_approval(
    conn: &mut PgConnection,
    user: &CurrentUser,
    id: Uuid,
) -> AppResult<bool> {
    let inv = lock(conn, user.company_id, id).await?;
    // Read again under the lock: a dispute, or a dispute and a new approval, may have committed
    // since the backfill chose the invoice.
    let outstanding: i64 = sqlx::query_scalar(
        "SELECT count(*) FILTER (WHERE purpose LIKE 'approval %')
              - count(*) FILTER (WHERE purpose LIKE 'withdrawal %')
           FROM accounting.journal_entries
          WHERE company_id = $1 AND source_type = $3 AND source_id = $2",
    )
    .bind(user.company_id)
    .bind(id)
    .bind(source_of(&inv.kind))
    .fetch_one(&mut *conn)
    .await?;
    if inv.status != "approved" || outstanding != 0 {
        return Ok(false);
    }
    let lines = load_lines(conn, id).await?;
    if inv.kind == "credit_note" {
        crate::ledger::post_supplier_credit_note(conn, user, &inv, &lines).await?;
        return Ok(true);
    }
    let line_ids: Vec<Uuid> = lines.iter().map(|l| l.id).collect();
    let revalued_after: i64 = sqlx::query_scalar(
        "SELECT COALESCE(MAX(a.seq), 0) FROM inventory.cost_adjustments a
          WHERE a.company_id = $1 AND a.reference_type = 'supplier_invoice_line'
            AND a.reference_id = ANY($2)
            AND a.created_at <= (SELECT max(e.created_at) FROM accounting.journal_entries e
                                  WHERE e.company_id = $1 AND e.source_type = 'supplier_invoice'
                                    AND e.source_id = $3 AND e.purpose LIKE 'withdrawal %')",
    )
    .bind(user.company_id)
    .bind(&line_ids)
    .bind(id)
    .fetch_one(&mut *conn)
    .await?;
    crate::ledger::post_supplier_invoice_approval(conn, user, &inv, &lines, revalued_after).await?;
    Ok(true)
}
