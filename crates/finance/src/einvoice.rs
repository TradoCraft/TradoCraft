//! Customer invoices and credit notes as Peppol UBL (ADR 0133). The format itself is the crate
//! `tradocraft-einvoice` (ADR 0132); this module fills it from a document, names what has to be
//! fixed, and keeps the XML that was written.
//!
//! The parties, the amounts, the order and the delivery come from the document and cannot change.
//! The Peppol addresses, unit codes, bank account and VAT choice are read as they are now, so a
//! missing one can be added while the draft stands, or even after posting.

use std::collections::{BTreeSet, HashMap};

use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::{Decimal, RoundingStrategy};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use sqlx::types::Json;
use sqlx::{FromRow, PgConnection, PgPool};
use tradocraft_core::vat::{self, vat_exempt_for_regime, Parsed};
use tradocraft_core::{
    audit, exchange_rates, new_id, AppError, AppResult, CurrentUser, Permission,
};
use tradocraft_einvoice::{
    self as ubl, Address, CreditTransfer, Delivery, Document, Exemption, Identifier, Kind, Line,
    Party, PrecedingInvoice, Problem, TaxCurrency, VatCategory,
};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::billing::{self, BillingDocument, BillingParty};
use crate::einvoice_sending::{
    self as sending, EinvoiceEvent, EinvoiceOtherDelivery, EinvoiceTransmission,
};

/// How the company makes electronic invoices.
#[derive(Debug, Clone, Default, Serialize, FromRow, ToSchema)]
pub struct EinvoiceSettings {
    /// Refuses to post a document that needs an electronic invoice and has problems.
    pub required_to_post: bool,
    /// The company's own Peppol address (`0208:0403170701`). Empty: it follows from a Belgian VAT
    /// number.
    pub peppol_id: String,
    /// The address in use: the one above, or the one that follows from the VAT number.
    #[sqlx(skip)]
    pub effective_peppol_id: Option<String>,
    /// What a domestic line at 0 % is: `Z` (taxed at zero) or `E` (exempt). Null: not decided, and
    /// such a line cannot be written.
    pub zero_vat_category: Option<String>,
    /// Why the lines are exempt, as the customer reads it. Needed for `E`.
    pub zero_vat_reason: String,
    /// The bank account customers pay to, printed on invoices and written in electronic ones.
    #[sqlx(skip)]
    pub iban: Option<String>,
    /// When the settings were last saved; null while the defaults apply.
    pub updated_at: Option<DateTime<Utc>>,
}

/// Payload to change the settings; omitted fields keep their value.
#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(default)]
pub struct UpdateEinvoiceSettingsInput {
    pub required_to_post: Option<bool>,
    /// An empty string clears it.
    pub peppol_id: Option<String>,
    /// `Z`, `E`, or an empty string for not decided.
    pub zero_vat_category: Option<String>,
    pub zero_vat_reason: Option<String>,
    /// The company's bank account. An empty string clears it. Posted invoices keep theirs.
    pub iban: Option<String>,
}

/// Whether a document gets an electronic invoice.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum EinvoiceScope {
    /// Between two Belgian businesses.
    Required,
    /// The customer has a Peppol address, but no rule asks for it.
    Optional,
    /// A private person, or a customer without a Peppol address.
    NotApplicable,
    /// An invoice from before TradoCraft, registered for its history.
    Historical,
}

/// Where a problem is solved.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum EinvoiceFix {
    /// The customer record.
    Customer,
    /// The company's own details. A draft copies the details of both parties when it is made;
    /// `POST /customer-invoices/{id}/refresh-parties` copies them again.
    Company,
    /// The electronic invoice settings.
    Settings,
    /// The code of a unit of measure.
    Unit,
    /// The exchange rates.
    ExchangeRate,
    /// The order or the document itself.
    Document,
}

/// Something that keeps a document from being an electronic invoice.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct EinvoiceProblem {
    /// Stable name, for example `buyer_vat_number_missing`.
    pub code: String,
    /// The problem in English.
    pub message: String,
    /// The line it is about, counted from 1.
    pub line: Option<u32>,
    /// The value it is about: the unit without a code, the number that is wrong.
    pub value: Option<String>,
    pub fix: EinvoiceFix,
}

/// A document as an electronic invoice: whether it gets one and what is still wrong.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct EinvoiceState {
    pub scope: EinvoiceScope,
    /// Posting is refused until the problems are gone.
    pub blocks_posting: bool,
    /// The customer's Peppol address in use.
    pub recipient_id: Option<String>,
    /// Empty: the XML can be made.
    pub problems: Vec<EinvoiceProblem>,
    /// When the stored XML was written; null when there is none yet.
    pub written_at: Option<DateTime<Utc>>,
    /// Whether the company has an active connection to a Peppol access point.
    pub connected: bool,
    /// Whether `POST /customer-invoices/{id}/einvoice/send` would take it now.
    pub can_send: bool,
    /// The latest time it was sent.
    pub transmission: Option<EinvoiceTransmission>,
    /// Everything that happened while it was sent, oldest first.
    pub history: Vec<EinvoiceEvent>,
    /// How the customer got it without Peppol.
    pub other_delivery: Option<EinvoiceOtherDelivery>,
}

/// A stored electronic invoice.
#[derive(Debug, Clone, FromRow)]
pub struct StoredEinvoice {
    pub id: Uuid,
    pub seller_id: String,
    pub recipient_id: String,
    pub xml: String,
    pub sha256: String,
    pub created_at: DateTime<Utc>,
}

/// What the document alone does not say.
#[derive(FromRow)]
struct Context {
    customer_reference: String,
    order_number: String,
    delivery: Option<Json<DeliverySnapshot>>,
    source_date: Option<NaiveDate>,
    peppol_id: String,
    invoice_reference: String,
    current_vat_number: Option<String>,
    iban: Option<String>,
}

#[derive(Deserialize)]
struct DeliverySnapshot {
    date: NaiveDate,
    name: String,
    street: String,
    postal_code: String,
    city: String,
    country_code: String,
}

struct Built {
    scope: EinvoiceScope,
    document: Document,
    problems: Vec<EinvoiceProblem>,
}

pub async fn load_settings(
    conn: &mut PgConnection,
    company_id: Uuid,
) -> AppResult<EinvoiceSettings> {
    let mut settings = sqlx::query_as::<_, EinvoiceSettings>(
        "SELECT required_to_post, peppol_id, zero_vat_category, zero_vat_reason, updated_at
         FROM finance.einvoice_settings WHERE company_id = $1",
    )
    .bind(company_id)
    .fetch_optional(&mut *conn)
    .await?
    .unwrap_or_default();
    let (vat, country, iban): (Option<String>, String, Option<String>) = sqlx::query_as(
        "SELECT vat_number, country_code::text, iban FROM core.companies WHERE id = $1",
    )
    .bind(company_id)
    .fetch_one(conn)
    .await?;
    settings.iban = iban;
    settings.effective_peppol_id = endpoint(
        &settings.peppol_id,
        full_vat(vat.as_deref(), &country).as_deref(),
    )
    .map(|id| id.to_string());
    Ok(settings)
}

pub async fn update_settings(
    conn: &mut PgConnection,
    user: &CurrentUser,
    input: UpdateEinvoiceSettingsInput,
) -> AppResult<EinvoiceSettings> {
    user.require(Permission::EinvoicingAdmin)?;
    // The first save makes the row, so that two saves at once wait for each other.
    sqlx::query(
        "INSERT INTO finance.einvoice_settings (company_id) VALUES ($1) ON CONFLICT DO NOTHING",
    )
    .bind(user.company_id)
    .execute(&mut *conn)
    .await?;
    sqlx::query("SELECT 1 FROM finance.einvoice_settings WHERE company_id = $1 FOR UPDATE")
        .bind(user.company_id)
        .execute(&mut *conn)
        .await?;
    let before = load_settings(&mut *conn, user.company_id).await?;
    let required = input.required_to_post.unwrap_or(before.required_to_post);
    let peppol_id = input
        .peppol_id
        .map_or(before.peppol_id.clone(), |id| id.trim().to_string());
    let category = match input.zero_vat_category {
        Some(c) => Some(c.trim().to_uppercase()).filter(|c| !c.is_empty()),
        None => before.zero_vat_category.clone(),
    };
    let reason = input
        .zero_vat_reason
        .map_or(before.zero_vat_reason.clone(), |r| r.trim().to_string());
    let iban = match &input.iban {
        Some(iban) => Some(ubl::compact(iban).to_uppercase()).filter(|iban| !iban.is_empty()),
        None => before.iban.clone(),
    };
    if input.iban.is_some() && iban.as_deref().is_some_and(|iban| !ubl::is_iban(iban)) {
        return Err(AppError::Validation(
            "iban is not a valid bank account number: check it for a typing mistake".into(),
        ));
    }
    if !peppol_id.is_empty() && Identifier::parse(&peppol_id).is_none() {
        return Err(AppError::Validation(
            "peppol_id must be a scheme of four digits, a colon and a valid number, such as 0208:0403170701".into(),
        ));
    }
    if category.as_deref().is_some_and(|c| c != "Z" && c != "E") {
        return Err(AppError::Validation(
            "zero_vat_category must be Z or E".into(),
        ));
    }
    if reason.chars().count() > 200 {
        return Err(AppError::Validation(
            "zero_vat_reason can have at most 200 characters".into(),
        ));
    }
    if category.as_deref() == Some("E") && reason.is_empty() {
        return Err(AppError::Validation(
            "exempt lines need zero_vat_reason, the reason the customer reads".into(),
        ));
    }
    sqlx::query(
        "UPDATE finance.einvoice_settings
         SET required_to_post = $2, peppol_id = $3, zero_vat_category = $4, zero_vat_reason = $5,
             updated_by_user_id = $6, updated_at = now()
         WHERE company_id = $1",
    )
    .bind(user.company_id)
    .bind(required)
    .bind(&peppol_id)
    .bind(&category)
    .bind(&reason)
    .bind(user.user_id)
    .execute(&mut *conn)
    .await?;
    if iban != before.iban {
        sqlx::query("UPDATE core.companies SET iban = $2 WHERE id = $1")
            .bind(user.company_id)
            .bind(&iban)
            .execute(&mut *conn)
            .await?;
    }
    let changes = audit::Changes::new()
        .field("iban", &before.iban, &iban)
        .field("required_to_post", &before.required_to_post, &required)
        .field("peppol_id", before.peppol_id.as_str(), peppol_id.as_str())
        .field("zero_vat_category", &before.zero_vat_category, &category)
        .field(
            "zero_vat_reason",
            before.zero_vat_reason.as_str(),
            reason.as_str(),
        );
    audit::record(
        &mut *conn,
        user,
        "einvoice_settings",
        user.company_id,
        "updated",
        changes.into_data(),
    )
    .await?;
    load_settings(conn, user.company_id).await
}

/// Whether the document gets an electronic invoice, and what is wrong with it.
pub async fn state(pool: &PgPool, user: &CurrentUser, id: Uuid) -> AppResult<EinvoiceState> {
    user.require(Permission::CustomerBillingRead)?;
    let conn = &mut *pool.acquire().await?;
    let detail = billing::load(&mut *conn, user.company_id, id).await?;
    let settings = load_settings(&mut *conn, user.company_id).await?;
    let built = build(&mut *conn, user.company_id, &settings, &detail).await?;
    let stored = stored(&mut *conn, user.company_id, id).await?;
    let written_at = stored.as_ref().map(|e| e.created_at);
    let sendable = matches!(
        built.scope,
        EinvoiceScope::Required | EinvoiceScope::Optional
    );
    let trail = sending::trail(&mut *conn, user.company_id, id).await?;
    // The first time the stored XML goes out as it is; after a refusal it is written again.
    let ready = match &trail.transmission {
        None => written_at.is_some() || built.problems.is_empty(),
        Some(t) => sending::is_over(&t.status) && built.problems.is_empty(),
    };
    // The address in the XML that goes out or went out, unless it is going to be written again.
    let again = trail
        .transmission
        .as_ref()
        .is_some_and(|t| sending::is_over(&t.status));
    let recipient_id = match stored {
        Some(e) if !again => Some(e.recipient_id),
        _ => built
            .document
            .buyer
            .endpoint
            .as_ref()
            .map(ToString::to_string),
    };
    Ok(EinvoiceState {
        connected: trail.active,
        can_send: trail.active && sendable && ready && detail.document.status == "posted",
        transmission: trail.transmission,
        history: trail.history,
        other_delivery: trail.other_delivery,
        scope: built.scope,
        blocks_posting: detail.document.status == "draft" && blocks(&settings, &built),
        recipient_id,
        problems: if sendable { built.problems } else { vec![] },
        written_at,
    })
}

/// The XML of a posted document with its number: the stored one, or else one made now.
pub async fn xml(pool: &PgPool, user: &CurrentUser, id: Uuid) -> AppResult<(String, String)> {
    user.require(Permission::CustomerBillingRead)?;
    let conn = &mut *pool.acquire().await?;
    let detail = billing::load(&mut *conn, user.company_id, id).await?;
    let Some(number) = detail.document.number.clone() else {
        return Err(AppError::Validation(
            "an electronic invoice is available once the document is posted".into(),
        ));
    };
    if detail.document.is_legacy {
        return Err(AppError::Validation(
            "a registered historical invoice has no electronic invoice".into(),
        ));
    }
    if let Some(stored) = stored(&mut *conn, user.company_id, id).await? {
        return Ok((number, stored.xml));
    }
    let settings = load_settings(&mut *conn, user.company_id).await?;
    let built = build(&mut *conn, user.company_id, &settings, &detail).await?;
    Ok((number, write(built)?.xml))
}

/// The newest XML of the document.
pub(crate) async fn stored(
    conn: &mut PgConnection,
    company_id: Uuid,
    document_id: Uuid,
) -> AppResult<Option<StoredEinvoice>> {
    Ok(sqlx::query_as(
        "SELECT id, seller_id, recipient_id, xml, sha256, created_at FROM finance.einvoices
         WHERE company_id = $1 AND document_id = $2 ORDER BY created_at DESC, id DESC LIMIT 1",
    )
    .bind(company_id)
    .bind(document_id)
    .fetch_optional(conn)
    .await?)
}

/// Runs in the posting transaction, after the document got its number: refuses the posting when an
/// electronic invoice is needed and cannot be made, which gives the number back, and stores the XML.
pub(crate) async fn on_post(
    conn: &mut PgConnection,
    user: &CurrentUser,
    id: Uuid,
) -> AppResult<()> {
    let settings = load_settings(&mut *conn, user.company_id).await?;
    let send = sending::sends_on_posting(&mut *conn, user.company_id).await?;
    if !settings.required_to_post && !send {
        return Ok(());
    }
    let detail = billing::load(&mut *conn, user.company_id, id).await?;
    let mut built = build(&mut *conn, user.company_id, &settings, &detail).await?;
    // The invoice did not take over an account that is not valid, so `build` does not see it.
    // A valid one was saved only after the invoice looked for it, which is no problem.
    if detail.payment_reference.is_some()
        && detail.payment_iban.is_none()
        && let Some(iban) = settings
            .iban
            .as_ref()
            .filter(|iban| !iban.trim().is_empty() && !ubl::is_iban(iban))
    {
        built
            .problems
            .push(describe(&Problem::IbanInvalid(iban.clone())));
    }
    match built.scope {
        EinvoiceScope::Required if settings.required_to_post => {}
        // Without the switch the document is posted, and listed as not sent.
        EinvoiceScope::Required | EinvoiceScope::Optional if built.problems.is_empty() => {}
        _ => return Ok(()),
    }
    let einvoice_id = store(&mut *conn, user, id, write(built)?).await?;
    if send {
        sending::enqueue(conn, user, id, einvoice_id).await?;
    }
    Ok(())
}

/// The stored XML to send for a posted document, written now when there is none, or when `again`
/// asks for the present data. Nothing is stored for a document that gets no electronic invoice.
pub(crate) async fn ready(
    conn: &mut PgConnection,
    user: &CurrentUser,
    id: Uuid,
    again: bool,
) -> AppResult<Option<Uuid>> {
    let detail = billing::load(&mut *conn, user.company_id, id).await?;
    let settings = load_settings(&mut *conn, user.company_id).await?;
    let built = build(&mut *conn, user.company_id, &settings, &detail).await?;
    if !matches!(
        built.scope,
        EinvoiceScope::Required | EinvoiceScope::Optional
    ) {
        return Ok(None);
    }
    let stored = stored(&mut *conn, user.company_id, id).await?;
    if let Some(stored) = &stored
        && !again
    {
        return Ok(Some(stored.id));
    }
    let written = write(built)?;
    if let Some(stored) = stored
        && stored.xml == written.xml
        && stored.recipient_id == written.recipient_id
    {
        return Ok(Some(stored.id));
    }
    Ok(Some(store(conn, user, id, written).await?))
}

pub(crate) struct Written {
    seller_id: String,
    recipient_id: String,
    xml: String,
}

fn write(built: Built) -> AppResult<Written> {
    if !built.problems.is_empty() {
        return Err(refusal(&built.problems));
    }
    let id = |party: &Party| party.endpoint.as_ref().map(ToString::to_string);
    let written = Written {
        seller_id: id(&built.document.seller).unwrap_or_default(),
        recipient_id: id(&built.document.buyer).unwrap_or_default(),
        xml: ubl::to_ubl(&built.document)
            .map_err(|problems| refusal(&problems.iter().map(describe).collect::<Vec<_>>()))?,
    };
    Ok(written)
}

fn refusal(problems: &[EinvoiceProblem]) -> AppError {
    let list: Vec<&str> = problems.iter().map(|p| p.message.as_str()).collect();
    AppError::Validation(format!(
        "the electronic invoice is not complete: {}",
        list.join("; ")
    ))
}

async fn store(
    conn: &mut PgConnection,
    user: &CurrentUser,
    document_id: Uuid,
    written: Written,
) -> AppResult<Uuid> {
    let id = new_id();
    let sha256: String = Sha256::digest(written.xml.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    sqlx::query(
        "INSERT INTO finance.einvoices
             (id, company_id, document_id, seller_id, recipient_id, xml, sha256, created_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
    )
    .bind(id)
    .bind(user.company_id)
    .bind(document_id)
    .bind(&written.seller_id)
    .bind(&written.recipient_id)
    .bind(&written.xml)
    .bind(&sha256)
    .bind(user.user_id)
    .execute(&mut *conn)
    .await?;
    audit::record(
        conn,
        user,
        "customer_document",
        document_id,
        "einvoice_written",
        serde_json::json!({ "recipient_id": written.recipient_id, "sha256": sha256 }),
    )
    .await?;
    Ok(id)
}

fn blocks(settings: &EinvoiceSettings, built: &Built) -> bool {
    settings.required_to_post
        && built.scope == EinvoiceScope::Required
        && !built.problems.is_empty()
}

async fn build(
    conn: &mut PgConnection,
    company_id: Uuid,
    settings: &EinvoiceSettings,
    detail: &BillingDocument,
) -> AppResult<Built> {
    let d = &detail.document;
    let context: Context = sqlx::query_as(
        "SELECT d.customer_reference, d.order_number, d.delivery,
                (SELECT s.document_date FROM finance.customer_documents s
                 WHERE s.id = d.source_invoice_id) AS source_date,
                c.peppol_id, c.invoice_reference,
                c.vat_number AS current_vat_number,
                -- An invoice with a reference keeps the account of its posting, also when it had none.
                CASE WHEN d.payment_reference IS NULL THEN o.iban ELSE d.payment_iban END AS iban
         FROM finance.customer_documents d
         JOIN crm.customers c ON c.id = d.customer_id
         JOIN core.companies o ON o.id = d.company_id
         WHERE d.company_id = $1 AND d.id = $2",
    )
    .bind(company_id)
    .bind(d.id)
    .fetch_one(&mut *conn)
    .await?;
    let units: Vec<String> = detail.lines.iter().map(|l| l.unit.clone()).collect();
    let unit_codes: HashMap<String, String> = sqlx::query_as::<_, (String, String)>(
        "SELECT code, unece_code FROM inventory.uoms
         WHERE code = ANY($1) AND unece_code IS NOT NULL",
    )
    .bind(&units)
    .fetch_all(&mut *conn)
    .await?
    .into_iter()
    .collect();

    let mut problems = Vec::new();
    let missing: BTreeSet<&str> = units
        .iter()
        .map(String::as_str)
        .filter(|u| !unit_codes.contains_key(*u))
        .collect();
    for unit in missing {
        problems.push(EinvoiceProblem {
            code: "unit_code_missing".into(),
            message: format!("the unit {unit:?} has no UN/ECE code"),
            line: None,
            value: Some(unit.to_string()),
            fix: EinvoiceFix::Unit,
        });
    }

    let exempt = vat_exempt_for_regime(&detail.vat_regime);
    let zero_rated = !exempt && detail.lines.iter().any(|l| l.vat_rate.is_zero());
    if zero_rated && settings.zero_vat_category.is_none() {
        problems.push(EinvoiceProblem {
            code: "zero_vat_undecided".into(),
            message: "it is not decided whether domestic lines at 0 % are taxed at zero or exempt"
                .into(),
            line: None,
            value: None,
            fix: EinvoiceFix::Settings,
        });
    }
    let category = |rate: Decimal| match detail.vat_regime.as_str() {
        "domestic_reverse_charge" => VatCategory::ReverseCharge,
        "intra_eu" => VatCategory::IntraCommunity,
        "outside_eu" => VatCategory::Export,
        _ if !rate.is_zero() => VatCategory::Standard(rate.normalize()),
        _ if settings.zero_vat_category.as_deref() == Some("E") => VatCategory::Exempt,
        _ => VatCategory::ZeroRated,
    };

    let tax_currency = tax_currency(&mut *conn, company_id, detail, &mut problems).await?;
    let seller = party(&detail.seller, &settings.peppol_id);
    let buyer = party(&detail.customer, &context.peppol_id);
    // The number may have been added after the order was made. Without this the customer would pass
    // for a private person and quietly get no electronic invoice.
    let vat_added = buyer.vat_number.is_none()
        && context
            .current_vat_number
            .as_deref()
            .is_some_and(|v| !v.trim().is_empty());
    let scope = scope(d.is_legacy, &seller, &buyer, vat_added);
    let text = |s: &str| Some(s.trim().to_string()).filter(|s| !s.is_empty());
    let customer_reference = text(&context.customer_reference);
    let credit = d.kind == "credit_note";
    let document = Document {
        kind: if credit {
            Kind::CreditNote
        } else {
            Kind::Invoice
        },
        // A draft has no number yet; it gets one when it is posted.
        number: d.number.clone().unwrap_or_else(|| "DRAFT".into()),
        issue_date: d.document_date,
        due_date: d.due_date,
        currency: d.currency.clone(),
        note: text(&d.reason),
        buyer_reference: text(&context.invoice_reference).or(customer_reference.clone()),
        purchase_order: customer_reference,
        sales_order: text(&context.order_number),
        preceding_invoice: d
            .source_invoice_number
            .clone()
            .map(|number| PrecedingInvoice {
                number,
                issue_date: context.source_date,
            }),
        seller,
        buyer,
        delivery: context.delivery.map(|Json(s)| Delivery {
            date: s.date,
            name: text(&s.name),
            address: Address {
                street: s.street,
                postal_code: s.postal_code,
                city: s.city,
                country_code: s.country_code.trim().to_uppercase(),
            },
        }),
        payment: context
            .iban
            .as_deref()
            .and_then(text)
            .filter(|_| !credit)
            .map(|iban| CreditTransfer {
                iban,
                reference: detail
                    .payment_reference
                    .clone()
                    .or_else(|| d.number.clone()),
            }),
        exemption: (zero_rated && settings.zero_vat_category.as_deref() == Some("E")).then(|| {
            Exemption {
                code: None,
                text: text(&settings.zero_vat_reason),
            }
        }),
        tax_currency,
        lines: detail
            .lines
            .iter()
            .map(|l| Line {
                product_code: text(&l.product_code),
                description: l.description.clone(),
                quantity: l.quantity,
                unit_code: unit_codes.get(&l.unit).cloned().unwrap_or_default(),
                net_unit_price: l.net_unit_price,
                net_total: l.net_total,
                vat_total: l.vat_total,
                vat: category(l.vat_rate),
            })
            .collect(),
        net_total: d.net_total,
        vat_total: d.vat_total,
        gross_total: d.gross_total,
    };
    problems.extend(
        ubl::check(&document)
            .iter()
            // Reported above by the name of the unit, once for all its lines.
            .filter(|p| !matches!(p, Problem::LineUnitInvalid { code, .. } if code.is_empty()))
            .map(describe),
    );
    if vat_added
        && !problems
            .iter()
            .any(|p| p.code == Problem::BuyerVatNumberMissing.code())
    {
        problems.push(describe(&Problem::BuyerVatNumberMissing));
    }
    Ok(Built {
        scope,
        document,
        problems,
    })
}

/// The VAT in the company's currency, which a document in another one has to state.
async fn tax_currency(
    conn: &mut PgConnection,
    company_id: Uuid,
    detail: &BillingDocument,
    problems: &mut Vec<EinvoiceProblem>,
) -> AppResult<Option<TaxCurrency>> {
    let d = &detail.document;
    let own = exchange_rates::company_currency(&mut *conn, company_id).await?;
    if own == d.currency || d.vat_total.is_zero() {
        return Ok(None);
    }
    match exchange_rates::rate_on(conn, company_id, &d.currency, d.document_date).await {
        Ok(rate) => Ok(Some(TaxCurrency {
            currency: own,
            vat_total: (d.vat_total * rate)
                .round_dp_with_strategy(2, RoundingStrategy::MidpointAwayFromZero),
        })),
        Err(AppError::Validation(message)) => {
            problems.push(EinvoiceProblem {
                code: "exchange_rate_missing".into(),
                message,
                line: None,
                value: Some(d.currency.clone()),
                fix: EinvoiceFix::ExchangeRate,
            });
            Ok(None)
        }
        Err(other) => Err(other),
    }
}

fn scope(is_legacy: bool, seller: &Party, buyer: &Party, vat_added: bool) -> EinvoiceScope {
    if is_legacy {
        EinvoiceScope::Historical
    } else if (buyer.vat_number.is_some() || vat_added)
        && seller.address.country_code == "BE"
        && buyer.address.country_code == "BE"
    {
        EinvoiceScope::Required
    } else if buyer.endpoint.is_some() {
        EinvoiceScope::Optional
    } else {
        EinvoiceScope::NotApplicable
    }
}

fn party(p: &BillingParty, peppol_id: &str) -> Party {
    let country_code = p.country_code.trim().to_uppercase();
    let vat_number = full_vat(p.vat_number.as_deref(), &country_code);
    Party {
        name: p.name.clone(),
        address: Address {
            street: p.street.clone(),
            postal_code: p.postal_code.clone(),
            city: p.city.clone(),
            country_code,
        },
        legal_id: vat_number.as_deref().and_then(Identifier::from_belgian_vat),
        endpoint: endpoint(peppol_id, vat_number.as_deref()),
        vat_number,
    }
}

/// The VAT number with its country in front, which people often leave out.
fn full_vat(raw: Option<&str>, country: &str) -> Option<String> {
    match vat::parse(raw?, Some(country)) {
        Parsed::Empty => None,
        Parsed::Other(number) => Some(number),
        Parsed::Eu(number) => Some(number.full()),
    }
}

/// The given Peppol address, or the one every Belgian business has: its enterprise number.
fn endpoint(peppol_id: &str, vat_number: Option<&str>) -> Option<Identifier> {
    match peppol_id.trim().split_once(':') {
        // Not checked here, so that a wrong one is reported and not replaced in silence.
        Some((scheme, value)) => Some(Identifier::new(scheme, value)),
        None => vat_number.and_then(Identifier::from_belgian_vat),
    }
}

/// A problem of the format with the place where a user can solve it.
fn describe(problem: &Problem) -> EinvoiceProblem {
    use EinvoiceFix::{Company, Customer, Document, Settings, Unit};
    let (fix, value) = match problem {
        Problem::SellerNameMissing
        | Problem::SellerCountryInvalid
        | Problem::SellerVatNumberMissing => (Company, None),
        Problem::SellerVatNumberInvalid(v)
        | Problem::SellerLegalIdInvalid(v)
        | Problem::IbanInvalid(v) => (Company, Some(v.clone())),
        Problem::SellerEndpointMissing | Problem::ExemptionReasonMissing => (Settings, None),
        Problem::SellerEndpointInvalid(v) => (Settings, Some(v.clone())),
        Problem::BuyerNameMissing
        | Problem::BuyerCountryInvalid
        | Problem::BuyerVatNumberMissing
        | Problem::BuyerEndpointMissing
        | Problem::ReferenceMissing => (Customer, None),
        Problem::BuyerVatNumberInvalid(v)
        | Problem::BuyerEndpointInvalid(v)
        | Problem::BuyerLegalIdInvalid(v) => (Customer, Some(v.clone())),
        Problem::LineUnitInvalid { code, .. } => (Unit, Some(code.clone())),
        _ => (Document, None),
    };
    EinvoiceProblem {
        code: problem.code().into(),
        message: problem.to_string(),
        line: problem.line().and_then(|l| u32::try_from(l).ok()),
        value,
        fix,
    }
}
