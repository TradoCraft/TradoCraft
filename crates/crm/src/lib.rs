//! CRM: customers and their per-company commercial terms.
//!
//! Other modules use the public service functions here (e.g. [`get_customer_for_quoting`])
//! and never query `crm.*` tables directly.

pub mod baseline;
pub mod baseline_types;
pub mod closures;
pub mod contacts;
pub mod import;
pub mod match_rules;
pub mod matching;
pub mod product_matches;
pub use import::{customers_import, Customers};
pub mod opportunities;
pub mod rebates;
pub mod tower_import;

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::{Extension, Json};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgExecutor};
use tradocraft_core::vat_check::{self, VatCheck, VatCheckParams, VatDuplicate};
use tradocraft_core::vies::ViesConfig;
use tradocraft_core::{
    audit, new_id, search, vat, AppError, AppResult, AppState, CurrentUser, Permission,
};
use utoipa::{IntoParams, ToSchema};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use uuid::Uuid;

/// The VAT regimes of a customer: VAT charged, domestic construction reverse charge,
/// reverse charge inside the EU, or export outside the EU VAT area.
pub use tradocraft_core::vat::VAT_REGIMES;

#[derive(Debug, Clone, Serialize, FromRow, ToSchema)]
pub struct Customer {
    pub id: Uuid,
    /// Raised on every change. Send it back as `expected_version` when saving: a customer someone
    /// else changed meanwhile is refused (409 `record_changed`).
    #[schema(required = false)]
    pub version: i64,
    pub code: String,
    pub name: String,
    pub vat_number: Option<String>,
    /// `domestic` (VAT charged), `domestic_reverse_charge`, `intra_eu` (reverse charge) or `outside_eu`.
    pub vat_regime: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub street: String,
    pub postal_code: String,
    pub city: String,
    pub country_code: String,
    pub language: String,
    pub active: bool,
    // The general fields are not marked required in the schema (like `version`), so that clients
    // built before them keep reading customers.
    /// Delivery address, when it differs from the main address. All four empty or null: deliveries
    /// go to the main address. When any is set, `delivery_country_code` is set too.
    #[schema(required = false)]
    pub delivery_street: String,
    #[schema(required = false)]
    pub delivery_postal_code: String,
    #[schema(required = false)]
    pub delivery_city: String,
    #[schema(required = false)]
    pub delivery_country_code: Option<String>,
    /// A blocked customer gets no new quotations or orders (existing documents, invoicing and the
    /// portal are not affected). Not the same as inactive. Applies in every company (ADR 0120).
    #[schema(required = false)]
    pub blocked: bool,
    /// Why the customer is blocked; empty when not blocked.
    #[schema(required = false)]
    pub blocked_reason: String,
    #[schema(required = false)]
    pub website: String,
    #[schema(required = false)]
    pub mobile: String,
    #[schema(required = false)]
    pub fax: String,
    /// The customer's address on the Peppol network as `scheme:value`, for example
    /// `0208:0403170701`. Empty: unknown, or the one that follows from a Belgian VAT number.
    #[schema(required = false)]
    pub peppol_id: String,
    /// What the customer wants to see on every electronic invoice, such as a department.
    #[schema(required = false)]
    pub invoice_reference: String,
    // Commercial terms in the active company (null if the customer has none there).
    pub price_zone_id: Option<Uuid>,
    pub price_zone_code: Option<String>,
    #[schema(value_type = Option<String>, example = "5.00")]
    pub discount_percent: Option<Decimal>,
    pub payment_terms_days: Option<i32>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CustomerInput {
    pub code: String,
    pub name: String,
    pub vat_number: Option<String>,
    /// `domestic`, `domestic_reverse_charge`, `intra_eu` or `outside_eu`. When omitted on create,
    /// derived automatically from the active company's country, the customer's country, and `vat_number`.
    #[serde(default)]
    #[schema(required = false)]
    pub vat_regime: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    #[serde(default)]
    pub street: String,
    #[serde(default)]
    pub postal_code: String,
    #[serde(default)]
    pub city: String,
    #[serde(default = "default_country")]
    pub country_code: String,
    #[serde(default = "default_language")]
    pub language: String,
    #[serde(default = "default_true")]
    pub active: bool,
    /// Delivery address when it differs from the main address (all empty: same as the main one).
    /// Left out, the stored value is kept (on create: empty). Setting any of the four needs
    /// `delivery_country_code`. An empty string clears.
    #[serde(default)]
    #[schema(required = false)]
    pub delivery_street: Option<String>,
    #[serde(default)]
    #[schema(required = false)]
    pub delivery_postal_code: Option<String>,
    #[serde(default)]
    #[schema(required = false)]
    pub delivery_city: Option<String>,
    /// Two-letter country code, or an empty string to clear. Left out: the stored value is kept.
    #[serde(default)]
    #[schema(required = false)]
    pub delivery_country_code: Option<String>,
    /// Blocks new quotations and orders. Left out: the stored value is kept (on create: false).
    #[serde(default)]
    #[schema(required = false)]
    pub blocked: Option<bool>,
    /// Why the customer is blocked (at most 500 characters). Cleared when the customer is not
    /// blocked. Left out: the stored value is kept.
    #[serde(default)]
    #[schema(required = false)]
    pub blocked_reason: Option<String>,
    /// At most 200 characters, no scheme required. Left out: the stored value is kept.
    #[serde(default)]
    #[schema(required = false)]
    pub website: Option<String>,
    /// At most 50 characters. Left out: the stored value is kept.
    #[serde(default)]
    #[schema(required = false)]
    pub mobile: Option<String>,
    /// At most 50 characters. Left out: the stored value is kept.
    #[serde(default)]
    #[schema(required = false)]
    pub fax: Option<String>,
    /// The Peppol address as `scheme:value`, for example `0208:0403170701`. Empty clears it. Left
    /// out: the stored value is kept.
    #[serde(default)]
    #[schema(required = false)]
    pub peppol_id: Option<String>,
    /// At most 100 characters. Left out: the stored value is kept.
    #[serde(default)]
    #[schema(required = false)]
    pub invoice_reference: Option<String>,
    pub price_zone_id: Uuid,
    #[serde(default)]
    #[schema(value_type = String, example = "0")]
    pub discount_percent: Decimal,
    #[serde(default = "default_payment_terms")]
    pub payment_terms_days: i32,
    /// The `version` the form was loaded with. On an update, a customer that has changed since is
    /// refused (409 `record_changed`); left out, the save always goes through. Ignored on create.
    #[serde(default)]
    pub expected_version: Option<i64>,
}

fn default_country() -> String {
    "BE".into()
}
fn default_language() -> String {
    "nl".into()
}
fn default_true() -> bool {
    true
}
fn default_payment_terms() -> i32 {
    30
}

/// The longest values of the general customer fields, in characters.
const MAX_DELIVERY_STREET: usize = 200;
const MAX_DELIVERY_POSTAL_CODE: usize = 30;
const MAX_DELIVERY_CITY: usize = 100;
const MAX_BLOCKED_REASON: usize = 500;
const MAX_WEBSITE: usize = 200;
const MAX_PHONE_LIKE: usize = 50;
const MAX_INVOICE_FIELD: usize = 100;

impl Customer {
    /// Whether the customer has a delivery address of its own: at least one delivery line.
    /// A delivery country without lines is no address, so goods go to the main address (ADR 0120).
    pub fn has_delivery_address(&self) -> bool {
        !self.delivery_street.is_empty()
            || !self.delivery_postal_code.is_empty()
            || !self.delivery_city.is_empty()
    }

    /// The general fields as stored, for comparing with an input.
    pub(crate) fn general(&self) -> GeneralFields {
        GeneralFields {
            delivery_street: self.delivery_street.clone(),
            delivery_postal_code: self.delivery_postal_code.clone(),
            delivery_city: self.delivery_city.clone(),
            delivery_country_code: self.delivery_country_code.clone(),
            blocked: self.blocked,
            blocked_reason: self.blocked_reason.clone(),
            website: self.website.clone(),
            mobile: self.mobile.clone(),
            fax: self.fax.clone(),
            peppol_id: self.peppol_id.clone(),
            invoice_reference: self.invoice_reference.clone(),
        }
    }

    /// The country goods go to by default: the country of [`Self::shipping_address`], so a
    /// delivery country without delivery lines counts no more than for the delivery note and the
    /// main country applies. An installation quotation starts with it (ADR 0120).
    pub fn delivery_country(&self) -> &str {
        self.shipping_address().3
    }

    /// Where goods go: the delivery address when there is one, else the main address.
    /// Street, postal code, city and country code.
    pub fn shipping_address(&self) -> (&str, &str, &str, &str) {
        match (&self.delivery_country_code, self.has_delivery_address()) {
            (Some(country), true) => (
                &self.delivery_street,
                &self.delivery_postal_code,
                &self.delivery_city,
                country,
            ),
            _ => (
                &self.street,
                &self.postal_code,
                &self.city,
                &self.country_code,
            ),
        }
    }
}

/// The general fields of a customer with every default resolved (see
/// [`CustomerInput::resolve_general`]); what is written to the row.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct GeneralFields {
    pub delivery_street: String,
    pub delivery_postal_code: String,
    pub delivery_city: String,
    pub delivery_country_code: Option<String>,
    pub blocked: bool,
    pub blocked_reason: String,
    pub website: String,
    pub mobile: String,
    pub fax: String,
    pub peppol_id: String,
    pub invoice_reference: String,
}

impl GeneralFields {
    fn audit_changes(&self, changes: audit::Changes, before: &Self) -> audit::Changes {
        changes
            .field(
                "delivery_street",
                before.delivery_street.as_str(),
                self.delivery_street.as_str(),
            )
            .field(
                "delivery_postal_code",
                before.delivery_postal_code.as_str(),
                self.delivery_postal_code.as_str(),
            )
            .field(
                "delivery_city",
                before.delivery_city.as_str(),
                self.delivery_city.as_str(),
            )
            .field(
                "delivery_country_code",
                &before.delivery_country_code,
                &self.delivery_country_code,
            )
            .field("blocked", &before.blocked, &self.blocked)
            .field(
                "blocked_reason",
                before.blocked_reason.as_str(),
                self.blocked_reason.as_str(),
            )
            .field("website", before.website.as_str(), self.website.as_str())
            .field("mobile", before.mobile.as_str(), self.mobile.as_str())
            .field("fax", before.fax.as_str(), self.fax.as_str())
            .field(
                "peppol_id",
                before.peppol_id.as_str(),
                self.peppol_id.as_str(),
            )
            .field(
                "invoice_reference",
                before.invoice_reference.as_str(),
                self.invoice_reference.as_str(),
            )
    }
}

impl CustomerInput {
    /// Fills the general fields that were left out (`None`) from the stored customer, or with
    /// empty values for a new one, and trims and normalises the rest. Afterwards every general
    /// field is `Some`, so a whole-record save from a client that does not know them keeps them.
    pub(crate) fn resolve_general(&mut self, current: Option<&Customer>) {
        fn text(given: &mut Option<String>, stored: Option<&str>) {
            *given = Some(match given.take() {
                Some(v) => v.trim().to_string(),
                None => stored.unwrap_or_default().to_string(),
            });
        }
        text(
            &mut self.delivery_street,
            current.map(|c| c.delivery_street.as_str()),
        );
        text(
            &mut self.delivery_postal_code,
            current.map(|c| c.delivery_postal_code.as_str()),
        );
        text(
            &mut self.delivery_city,
            current.map(|c| c.delivery_city.as_str()),
        );
        text(&mut self.website, current.map(|c| c.website.as_str()));
        text(&mut self.mobile, current.map(|c| c.mobile.as_str()));
        text(&mut self.fax, current.map(|c| c.fax.as_str()));
        text(&mut self.peppol_id, current.map(|c| c.peppol_id.as_str()));
        text(
            &mut self.invoice_reference,
            current.map(|c| c.invoice_reference.as_str()),
        );
        text(
            &mut self.delivery_country_code,
            current.and_then(|c| c.delivery_country_code.as_deref()),
        );
        self.delivery_country_code = self.delivery_country_code.take().map(|c| c.to_uppercase());
        let blocked = self
            .blocked
            .unwrap_or_else(|| current.is_some_and(|c| c.blocked));
        self.blocked = Some(blocked);
        text(
            &mut self.blocked_reason,
            current.map(|c| c.blocked_reason.as_str()),
        );
        if !blocked {
            self.blocked_reason = Some(String::new());
        }
    }

    /// The general fields as they are stored. Call [`Self::resolve_general`] first.
    pub(crate) fn general(&self) -> GeneralFields {
        let s = |v: &Option<String>| v.clone().unwrap_or_default();
        GeneralFields {
            delivery_street: s(&self.delivery_street),
            delivery_postal_code: s(&self.delivery_postal_code),
            delivery_city: s(&self.delivery_city),
            delivery_country_code: self.delivery_country_code.clone().filter(|c| !c.is_empty()),
            blocked: self.blocked.unwrap_or(false),
            blocked_reason: s(&self.blocked_reason),
            website: s(&self.website),
            mobile: s(&self.mobile),
            fax: s(&self.fax),
            peppol_id: s(&self.peppol_id),
            invoice_reference: s(&self.invoice_reference),
        }
    }

    /// Every rule the input breaks, each as the message of a validation error.
    pub(crate) fn problems(&self) -> Vec<String> {
        let mut out = Vec::new();
        if self.code.trim().is_empty() || self.name.trim().is_empty() {
            out.push("code and name are required".to_string());
        }
        if tradocraft_core::filter::country_code(&self.country_code).is_none() {
            out.push("country_code must be a 2-letter code".to_string());
        }
        if !tradocraft_core::is_language(&self.language.to_lowercase()) {
            out.push("language must be an ISO 639-1 language code".to_string());
        }
        if self.discount_percent < -Decimal::ONE_HUNDRED
            || self.discount_percent > Decimal::ONE_HUNDRED
        {
            out.push("discount_percent must be between -100 and 100".to_string());
        }
        if let Some(ref regime) = self.vat_regime {
            let trimmed = regime.trim();
            if !trimmed.is_empty() && !vat::is_valid_vat_regime(trimmed) {
                out.push(format!(
                    "vat_regime must be one of {}",
                    VAT_REGIMES.join(", ")
                ));
            }
        }
        if self.payment_terms_days < 0 {
            out.push("payment_terms_days cannot be negative".to_string());
        }
        out.extend(self.general_problems());
        out
    }

    /// The rules of the general fields. Values left out count as empty.
    fn general_problems(&self) -> Vec<String> {
        let g = self.general();
        let mut out = Vec::new();
        let too_long = |value: &str, max: usize, name: &str, out: &mut Vec<String>| {
            if value.chars().count() > max {
                out.push(format!("{name} can have at most {max} characters"));
            }
        };
        too_long(
            &g.delivery_street,
            MAX_DELIVERY_STREET,
            "delivery_street",
            &mut out,
        );
        too_long(
            &g.delivery_postal_code,
            MAX_DELIVERY_POSTAL_CODE,
            "delivery_postal_code",
            &mut out,
        );
        too_long(
            &g.delivery_city,
            MAX_DELIVERY_CITY,
            "delivery_city",
            &mut out,
        );
        too_long(
            &g.blocked_reason,
            MAX_BLOCKED_REASON,
            "blocked_reason",
            &mut out,
        );
        too_long(&g.website, MAX_WEBSITE, "website", &mut out);
        too_long(&g.mobile, MAX_PHONE_LIKE, "mobile", &mut out);
        too_long(&g.fax, MAX_PHONE_LIKE, "fax", &mut out);
        too_long(&g.peppol_id, MAX_INVOICE_FIELD, "peppol_id", &mut out);
        too_long(
            &g.invoice_reference,
            MAX_INVOICE_FIELD,
            "invoice_reference",
            &mut out,
        );
        if !g.peppol_id.is_empty() && tradocraft_einvoice::Identifier::parse(&g.peppol_id).is_none()
        {
            out.push(
                "peppol_id must be a scheme of four digits, a colon and a valid number, such as 0208:0403170701"
                    .to_string(),
            );
        }
        let any_delivery = !g.delivery_street.is_empty()
            || !g.delivery_postal_code.is_empty()
            || !g.delivery_city.is_empty();
        match &self.delivery_country_code {
            Some(c) if !c.is_empty() => {
                if tradocraft_core::filter::country_code(c).is_none() {
                    out.push("delivery_country_code must be a 2-letter code".to_string());
                }
            }
            _ if any_delivery => out.push(
                "delivery_country_code is required when a delivery address is given".to_string(),
            ),
            _ => {}
        }
        out
    }

    /// The VAT rule the number breaks, when it is new or changed (ADR 0058). `current` is the
    /// stored number: one entered before numbers were checked must not block editing the rest of
    /// the customer, so an unchanged number is left alone.
    pub(crate) fn vat_problem(&self, current: Option<&str>) -> Option<String> {
        let number = self.vat_number.as_deref()?;
        let country = Some(self.country_code.as_str());
        if current.is_some_and(|c| vat::same_number(number, c, country)) {
            return None;
        }
        vat::problem(number, country)
    }

    /// The first broken rule as a validation error.
    pub(crate) fn validate(&self) -> AppResult<()> {
        match self.problems().into_iter().next() {
            Some(m) => Err(AppError::Validation(m)),
            None => Ok(()),
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CustomerPage {
    pub items: Vec<Customer>,
    pub total: i64,
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct ListParams {
    /// Searches code, name, VAT number and city, ignoring case and accents ("Liege" finds "Liège").
    pub q: Option<String>,
    /// Sort order: `field` ascending or `-field` descending, comma-separated for several keys (at
    /// most 3). Fields: code, name, vat_number, email, phone, city, country_code, active, blocked.
    /// Default: name.
    pub sort: Option<String>,
    /// Only active (`true`) or inactive (`false`) customers.
    pub active: Option<bool>,
    /// Only blocked (`true`) or not blocked (`false`) customers.
    pub blocked: Option<bool>,
    /// Only customers in these countries: one two-letter code or a comma-separated list
    /// (`BE,NL`, at most 20), case-insensitive. Values combine with OR.
    pub country_code: Option<String>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

/// API sort keys of `GET /customers` and the SQL they stand for.
const CUSTOMER_SORT: &[(&str, &str)] = &[
    ("code", "c.code"),
    ("name", "c.name"),
    ("vat_number", "c.vat_number"),
    ("email", "c.email"),
    ("phone", "c.phone"),
    ("city", "c.city"),
    ("country_code", "c.country_code"),
    ("active", "c.active"),
    ("blocked", "c.blocked"),
];

/// Read as [`CustomerRow`], which gives a customer without terms in the company its VAT regime.
pub(crate) const SELECT_CUSTOMER: &str = r#"
    SELECT c.id, c.version, c.code, c.name, c.vat_number, COALESCE(t.vat_regime, c.vat_regime) AS vat_regime,
           c.email, c.phone, c.street, c.postal_code, c.city,
           c.country_code::text AS country_code, c.language::text AS language, c.active,
           c.delivery_street, c.delivery_postal_code, c.delivery_city,
           c.delivery_country_code::text AS delivery_country_code,
           c.blocked, c.blocked_reason, c.website, c.mobile, c.fax, c.peppol_id, c.invoice_reference,
           t.price_zone_id, z.code AS price_zone_code, t.discount_percent, t.payment_terms_days,
           (SELECT co.country_code::text FROM core.companies co WHERE co.id = $1) AS company_country
    FROM crm.customers c
    LEFT JOIN crm.customer_terms t ON t.customer_id = c.id AND t.company_id = $1
    LEFT JOIN pricing.price_zones z ON z.id = t.price_zone_id
"#;

/// A row of [`SELECT_CUSTOMER`].
#[derive(FromRow)]
pub(crate) struct CustomerRow {
    #[sqlx(flatten)]
    customer: Customer,
    company_country: String,
}

impl From<CustomerRow> for Customer {
    fn from(row: CustomerRow) -> Self {
        let mut customer = row.customer;
        // Without terms in this company the stored regime is the one of the company that has them.
        // `customer_terms.price_zone_id` is NOT NULL: none means no terms.
        if customer.price_zone_id.is_none() {
            customer.vat_regime = vat::default_vat_regime(
                &row.company_country,
                &customer.country_code,
                customer.vat_number.as_deref(),
            )
            .to_string();
        }
        customer
    }
}

pub async fn get_customer<'e>(
    db: impl PgExecutor<'e>,
    company_id: Uuid,
    id: Uuid,
) -> AppResult<Customer> {
    sqlx::query_as::<_, CustomerRow>(sqlx::AssertSqlSafe(format!(
        "{SELECT_CUSTOMER} WHERE c.id = $2"
    )))
    .bind(company_id)
    .bind(id)
    .fetch_optional(db)
    .await?
    .map(Customer::from)
    .ok_or(AppError::NotFound("customer"))
}

/// Like [`get_customer`], for the row an update is about to change: locks it until the transaction
/// ends, so that what an update records as "before" (the audit trail, ADR 0059) is the latest
/// committed state and not one that a concurrent update is replacing.
///
/// Two statements, on purpose. A single `SELECT ... FOR UPDATE OF c` over the joins would re-read
/// the locked customer after waiting, but keep the terms and price zone rows of the snapshot it
/// started with, so a concurrent change of the discount would be reported as it was before that
/// change. The lock is taken first; the read that follows sees everything committed up to then.
async fn get_customer_for_update(
    conn: &mut sqlx::PgConnection,
    company_id: Uuid,
    id: Uuid,
) -> AppResult<Customer> {
    sqlx::query_scalar::<_, Uuid>("SELECT id FROM crm.customers WHERE id = $1 FOR UPDATE")
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or(AppError::NotFound("customer"))?;
    get_customer(&mut *conn, company_id, id).await
}

/// Hold the customer's credit decision through the sales transaction. This does
/// not require current terms or an active account when copying an existing quote.
pub async fn check_sales_hold(
    conn: &mut sqlx::PgConnection,
    company_id: Uuid,
    id: Uuid,
) -> AppResult<()> {
    let customer = sqlx::query_as::<_, CustomerRow>(sqlx::AssertSqlSafe(format!(
        "{SELECT_CUSTOMER} WHERE c.id = $2 FOR SHARE OF c"
    )))
    .bind(company_id)
    .bind(id)
    .fetch_optional(conn)
    .await?
    .map(Customer::from)
    .ok_or(AppError::NotFound("customer"))?;
    if customer.blocked {
        return Err(blocked_error(&customer));
    }
    Ok(())
}

/// Everything sales needs to quote a customer in a company.
#[derive(Debug, Clone)]
pub struct QuotingCustomer {
    pub customer: Customer,
    pub price_zone_id: Uuid,
    pub price_zone_code: String,
    pub discount_percent: Decimal,
}

pub async fn get_customer_for_quoting<'e>(
    db: impl PgExecutor<'e>,
    company_id: Uuid,
    id: Uuid,
) -> AppResult<QuotingCustomer> {
    let customer = get_customer(db, company_id, id).await?;
    if !customer.active {
        return Err(AppError::Validation(format!(
            "customer {} is inactive",
            customer.code
        )));
    }
    if customer.blocked {
        return Err(blocked_error(&customer));
    }
    match (
        customer.price_zone_id,
        customer.price_zone_code.clone(),
        customer.discount_percent,
    ) {
        (Some(zone_id), Some(zone_code), Some(discount)) => Ok(QuotingCustomer {
            price_zone_id: zone_id,
            price_zone_code: zone_code,
            discount_percent: discount,
            customer,
        }),
        _ => Err(AppError::Validation(format!(
            "customer {} has no commercial terms (price zone) in this company",
            customer.code
        ))),
    }
}

/// The refusal of a new document for a blocked customer, with the reason when there is one.
pub fn blocked_error(customer: &Customer) -> AppError {
    let reason = customer.blocked_reason.trim();
    AppError::Validation(if reason.is_empty() {
        format!("customer {} is blocked", customer.code)
    } else {
        format!("customer {} is blocked: {reason}", customer.code)
    })
}

/// The parsed search pattern and country filter shared by the customer list and its groups.
fn customer_filter_values(
    q: Option<&str>,
    country_code: Option<&str>,
) -> AppResult<(Option<String>, Option<Vec<String>>)> {
    let countries = tradocraft_core::filter::values_with(
        country_code,
        "country_code",
        "two-letter country codes",
        tradocraft_core::filter::country_code,
    )?;
    Ok((search::pattern(q), countries))
}

/// The `WHERE` clause of the customer list (alias `c`). The arguments are the numbers of the
/// parameters that carry the search pattern, the `active` flag, the country list and the `blocked` flag.
fn customer_where(q: usize, active: usize, countries: usize, blocked: usize) -> String {
    let qp = format!("${q}");
    format!(
        "WHERE (${q}::text IS NULL OR {} OR {} OR {} OR {})
                  AND (${active}::boolean IS NULL OR c.active = ${active})
                  AND (${countries}::text[] IS NULL OR c.country_code::text = ANY(${countries}))
                  AND (${blocked}::boolean IS NULL OR c.blocked = ${blocked})",
        search::matches("c.code", &qp),
        search::matches("c.name", &qp),
        search::matches("c.vat_number", &qp),
        search::matches("c.city", &qp),
    )
}

/// API group keys of `GET /customers/groups` and the SQL (text) they stand for. Never NULL.
const CUSTOMER_GROUPS: &[(&str, &str)] = &[
    ("active", "c.active"),
    ("blocked", "c.blocked"),
    ("country_code", "c.country_code"),
];

#[derive(Debug, Deserialize, IntoParams)]
pub struct GroupParams {
    /// What to count by: `active`, `blocked` or `country_code`.
    #[param(required = true, nullable = false)]
    pub group_by: Option<String>,
    /// Same as the list.
    pub q: Option<String>,
    /// Same as the list.
    pub active: Option<bool>,
    /// Same as the list.
    pub blocked: Option<bool>,
    /// Same as the list.
    pub country_code: Option<String>,
}

#[utoipa::path(get, path = "/customers/groups", tag = "crm", params(GroupParams),
    responses((status = 200, body = tradocraft_core::group::GroupPage)))]
async fn customer_groups(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(p): Query<GroupParams>,
) -> AppResult<Json<tradocraft_core::group::GroupPage>> {
    user.require(Permission::CustomersRead)?;
    let expr = tradocraft_core::group::expr(p.group_by.as_deref(), CUSTOMER_GROUPS)?;
    let (pattern, countries) = customer_filter_values(p.q.as_deref(), p.country_code.as_deref())?;
    let sql = tradocraft_core::group::count_sql(
        expr,
        &format!("crm.customers c {}", customer_where(1, 2, 3, 4)),
    );
    let rows: Vec<(String, i64)> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(&pattern)
        .bind(p.active)
        .bind(&countries)
        .bind(p.blocked)
        .fetch_all(&state.db)
        .await?;
    Ok(Json(tradocraft_core::group::page(
        p.group_by.as_deref().unwrap_or_default(),
        rows,
    )?))
}

#[utoipa::path(get, path = "/customers", tag = "crm", params(ListParams),
    responses((status = 200, body = CustomerPage)))]
async fn list_customers(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(p): Query<ListParams>,
) -> AppResult<Json<CustomerPage>> {
    user.require(Permission::CustomersRead)?;
    let (pattern, countries) = customer_filter_values(p.q.as_deref(), p.country_code.as_deref())?;
    let filter = customer_where(2, 5, 6, 7);
    let order =
        tradocraft_core::sort::order_by(p.sort.as_deref(), CUSTOMER_SORT, "c.id", "c.name")?;
    let items: Vec<CustomerRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{SELECT_CUSTOMER} {filter} ORDER BY {order} LIMIT $3 OFFSET $4"
    )))
    .bind(user.company_id)
    .bind(&pattern)
    .bind(p.limit.unwrap_or(50).clamp(1, 500))
    .bind(p.offset.unwrap_or(0).max(0))
    .bind(p.active)
    .bind(&countries)
    .bind(p.blocked)
    .fetch_all(&state.db)
    .await?;
    // The count query has no company or paging binds: the filter uses $1 to $4.
    let total = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "SELECT count(*) FROM crm.customers c {}",
        customer_where(1, 2, 3, 4)
    )))
    .bind(&pattern)
    .bind(p.active)
    .bind(&countries)
    .bind(p.blocked)
    .fetch_one(&state.db)
    .await?;
    Ok(Json(CustomerPage {
        items: items.into_iter().map(Customer::from).collect(),
        total,
    }))
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CustomerCounts {
    pub contacts: i64,
    pub closures: i64,
    pub product_rebates: i64,
    pub equipment: Option<i64>,
}

#[utoipa::path(get, path = "/customers/{id}/counts", tag = "crm", operation_id = "get_customer_counts", params(("id" = Uuid, Path)),
    responses((status = 200, body = CustomerCounts), (status = 404, body = tradocraft_core::error::ErrorBody)))]
async fn get_customer_counts(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<CustomerCounts>> {
    user.require(Permission::CustomersRead)?;
    get_customer(&state.db, user.company_id, id).await?;
    let (contacts, closures, product_rebates): (i64, i64, i64) = sqlx::query_as(
        "SELECT
           (SELECT count(*) FROM crm.contacts WHERE customer_id = $2 AND active),
           (SELECT count(*) FROM crm.customer_closures WHERE customer_id = $2),
           (SELECT count(*) FROM crm.customer_rebates WHERE company_id = $1 AND customer_id = $2)",
    )
    .bind(user.company_id)
    .bind(id)
    .fetch_one(&state.db)
    .await?;
    let equipment = if user.require(Permission::FieldRead).is_ok() {
        let n: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM engineering.serial_units WHERE company_id = $1 AND customer_id = $2",
        )
        .bind(user.company_id)
        .bind(id)
        .fetch_one(&state.db)
        .await?;
        Some(n)
    } else {
        None
    };
    Ok(Json(CustomerCounts {
        contacts,
        closures,
        product_rebates,
        equipment,
    }))
}

#[utoipa::path(get, path = "/customers/{id}", tag = "crm", operation_id = "get_customer", params(("id" = Uuid, Path)),
    responses((status = 200, body = Customer), (status = 404, body = tradocraft_core::error::ErrorBody)))]
async fn get_customer_handler(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<Customer>> {
    user.require(Permission::CustomersRead)?;
    Ok(Json(get_customer(&state.db, user.company_id, id).await?))
}

async fn ensure_zone_in_company(
    conn: &mut sqlx::PgConnection,
    company_id: Uuid,
    zone_id: Uuid,
) -> AppResult<()> {
    let ok: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM pricing.price_zones WHERE id = $1 AND company_id = $2)",
    )
    .bind(zone_id)
    .bind(company_id)
    .fetch_one(conn)
    .await?;
    if ok {
        Ok(())
    } else {
        Err(AppError::Validation(
            "price zone does not belong to the active company".into(),
        ))
    }
}

pub(crate) async fn resolve_customer_vat_regime(
    conn: &mut sqlx::PgConnection,
    company_id: Uuid,
    input: &CustomerInput,
    existing: Option<&str>,
) -> AppResult<(String, bool)> {
    let company = tradocraft_core::company::get_company(&mut *conn, company_id).await?;
    let regime = if let Some(explicit) = input
        .vat_regime
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        explicit.to_string()
    } else if let Some(prev) = existing {
        prev.to_string()
    } else {
        vat::default_vat_regime(
            &company.country_code,
            &input.country_code,
            input.vat_number.as_deref(),
        )
        .to_string()
    };
    Ok((regime, company.is_primary))
}

pub(crate) async fn upsert_terms(
    conn: &mut sqlx::PgConnection,
    company_id: Uuid,
    id: Uuid,
    input: &CustomerInput,
    vat_regime: &str,
) -> AppResult<()> {
    ensure_zone_in_company(conn, company_id, input.price_zone_id).await?;
    sqlx::query(
        "INSERT INTO crm.customer_terms (customer_id, company_id, price_zone_id, discount_percent, payment_terms_days, vat_regime)
         VALUES ($1, $2, $3, $4, $5, $6)
         ON CONFLICT (customer_id, company_id) DO UPDATE
         SET price_zone_id = EXCLUDED.price_zone_id, discount_percent = EXCLUDED.discount_percent,
             payment_terms_days = EXCLUDED.payment_terms_days, vat_regime = EXCLUDED.vat_regime",
    )
    .bind(id)
    .bind(company_id)
    .bind(input.price_zone_id)
    .bind(input.discount_percent)
    .bind(input.payment_terms_days)
    .bind(vat_regime)
    .execute(conn)
    .await?;
    Ok(())
}

/// Inserts a customer row (validation and the commercial terms are the caller's job).
pub(crate) async fn insert_customer(
    conn: &mut sqlx::PgConnection,
    id: Uuid,
    input: &CustomerInput,
    vat_regime: &str,
) -> AppResult<()> {
    let g = input.general();
    sqlx::query(
        "INSERT INTO crm.customers (id, code, name, vat_number, email, phone, street, postal_code, city,
                                    country_code, language, active, vat_regime,
                                    delivery_street, delivery_postal_code, delivery_city,
                                    delivery_country_code, blocked, blocked_reason, website,
                                    mobile, fax, peppol_id, invoice_reference)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13,
                 $14, $15, $16, $17, $18, $19, $20, $21, $22, $23, $24)",
    )
    .bind(id)
    .bind(input.code.trim())
    .bind(input.name.trim())
    .bind(&input.vat_number)
    .bind(&input.email)
    .bind(&input.phone)
    .bind(&input.street)
    .bind(&input.postal_code)
    .bind(&input.city)
    .bind(input.country_code.to_uppercase())
    .bind(input.language.to_lowercase())
    .bind(input.active)
    .bind(vat_regime)
    .bind(&g.delivery_street)
    .bind(&g.delivery_postal_code)
    .bind(&g.delivery_city)
    .bind(&g.delivery_country_code)
    .bind(g.blocked)
    .bind(&g.blocked_reason)
    .bind(&g.website)
    .bind(&g.mobile)
    .bind(&g.fax)
    .bind(&g.peppol_id)
    .bind(&g.invoice_reference)
    .execute(conn)
    .await?;
    Ok(())
}

/// Updates a customer row (not its terms); `NotFound` if the id is unknown.
/// Only writes `crm.customers.vat_regime` when `global_regime` is `Some` (e.g. primary company or termless customer).
pub(crate) async fn update_customer_row(
    conn: &mut sqlx::PgConnection,
    id: Uuid,
    input: &CustomerInput,
    global_regime: Option<&str>,
) -> AppResult<()> {
    let g = input.general();
    let updated = sqlx::query(
        "UPDATE crm.customers SET code = $2, name = $3, vat_number = $4, email = $5, phone = $6, street = $7,
                postal_code = $8, city = $9, country_code = $10, language = $11, active = $12,
                vat_regime = COALESCE($13, vat_regime),
                delivery_street = $14, delivery_postal_code = $15, delivery_city = $16,
                delivery_country_code = $17, blocked = $18, blocked_reason = $19,
                website = $20, mobile = $21, fax = $22,
                peppol_id = $23, invoice_reference = $24, updated_at = now()
         WHERE id = $1",
    )
    .bind(id)
    .bind(input.code.trim())
    .bind(input.name.trim())
    .bind(&input.vat_number)
    .bind(&input.email)
    .bind(&input.phone)
    .bind(&input.street)
    .bind(&input.postal_code)
    .bind(&input.city)
    .bind(input.country_code.to_uppercase())
    .bind(input.language.to_lowercase())
    .bind(input.active)
    .bind(global_regime)
    .bind(&g.delivery_street)
    .bind(&g.delivery_postal_code)
    .bind(&g.delivery_city)
    .bind(&g.delivery_country_code)
    .bind(g.blocked)
    .bind(&g.blocked_reason)
    .bind(&g.website)
    .bind(&g.mobile)
    .bind(&g.fax)
    .bind(&g.peppol_id)
    .bind(&g.invoice_reference)
    .execute(&mut *conn)
    .await?;
    if updated.rows_affected() == 0 {
        return Err(AppError::NotFound("customer"));
    }
    if !input.active {
        // A deactivated customer ends its contacts' portal sessions at once (ADR 0014), so
        // setting it active again does not bring the old sessions back.
        sqlx::query(
            "UPDATE portal.sessions SET revoked_at = now()
             WHERE revoked_at IS NULL
               AND contact_id IN (SELECT id FROM crm.contacts WHERE customer_id = $1)",
        )
        .bind(id)
        .execute(&mut *conn)
        .await?;
    }
    Ok(())
}

#[utoipa::path(post, path = "/customers", tag = "crm", request_body = CustomerInput,
    responses((status = 201, body = Customer), (status = 409, body = tradocraft_core::error::ErrorBody)))]
async fn create_customer(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(mut input): Json<CustomerInput>,
) -> AppResult<(StatusCode, Json<Customer>)> {
    user.require(Permission::CustomersWrite)?;
    input.resolve_general(None);
    input.validate()?;
    if let Some(m) = input.vat_problem(None) {
        return Err(AppError::Validation(m));
    }
    let id = new_id();
    let mut tx = state.db.begin().await?;
    let (vat_regime, _) =
        resolve_customer_vat_regime(&mut tx, user.company_id, &input, None).await?;
    insert_customer(&mut tx, id, &input, &vat_regime).await?;
    upsert_terms(&mut tx, user.company_id, id, &input, &vat_regime).await?;
    audit::record(
        &mut tx,
        &user,
        "customer",
        id,
        "created",
        serde_json::json!({ "code": input.code }),
    )
    .await?;
    tx.commit().await?;
    Ok((
        StatusCode::CREATED,
        Json(get_customer(&state.db, user.company_id, id).await?),
    ))
}

/// The customer fields the chatter shows as a change message (ADR 0086). The rest (street,
/// postal code, payment terms, ...) stays in the audit trail only.
const CUSTOMER_TRACKED: &[&str] = &[
    "name",
    "vat_number",
    "vat_regime",
    "email",
    "phone",
    "language",
    "active",
    "discount_percent",
];

#[utoipa::path(put, path = "/customers/{id}", tag = "crm", params(("id" = Uuid, Path)),
    request_body = CustomerInput,
    responses((status = 200, body = Customer), (status = 409, body = tradocraft_core::error::ErrorBody)))]
async fn update_customer(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(mut input): Json<CustomerInput>,
) -> AppResult<Json<Customer>> {
    user.require(Permission::CustomersWrite)?;
    let mut tx = state.db.begin().await?;
    let before = get_customer_for_update(&mut tx, user.company_id, id).await?;
    // Fields the client left out keep their stored value, so validate the merged record.
    input.resolve_general(Some(&before));
    input.validate()?;
    tradocraft_core::concurrency::check_version(
        input.expected_version,
        before.version,
        &format!("customer {}", before.code),
    )?;
    if let Some(m) = input.vat_problem(before.vat_number.as_deref()) {
        return Err(AppError::Validation(m));
    }
    // Terms the company does not have yet start from its own default, not from a stored regime.
    let own_regime = before.price_zone_id.map(|_| before.vat_regime.as_str());
    let (vat_regime, is_primary) =
        resolve_customer_vat_regime(&mut tx, user.company_id, &input, own_regime).await?;
    update_customer_row(
        &mut tx,
        id,
        &input,
        is_primary.then_some(vat_regime.as_str()),
    )
    .await?;
    upsert_terms(&mut tx, user.company_id, id, &input, &vat_regime).await?;
    // What changed, field by field, for the audit viewer (ADR 0059).
    let general = input.general();
    let changes = audit::Changes::new()
        .field("code", before.code.as_str(), input.code.trim())
        .field("name", before.name.as_str(), input.name.trim())
        .field("vat_number", &before.vat_number, &input.vat_number)
        .field("vat_regime", &before.vat_regime, &vat_regime)
        .field("email", &before.email, &input.email)
        .field("phone", &before.phone, &input.phone)
        .field("street", &before.street, &input.street)
        .field("postal_code", &before.postal_code, &input.postal_code)
        .field("city", &before.city, &input.city)
        .field(
            "country_code",
            before.country_code.as_str(),
            input.country_code.to_uppercase().as_str(),
        )
        .field(
            "language",
            before.language.as_str(),
            input.language.to_lowercase().as_str(),
        )
        .field("active", &before.active, &input.active);
    let changes = general
        .audit_changes(changes, &before.general())
        .field(
            "price_zone_id",
            &before.price_zone_id,
            &Some(input.price_zone_id),
        )
        .field(
            "discount_percent",
            &before.discount_percent.map(|d| d.normalize()),
            &Some(input.discount_percent.normalize()),
        )
        .field(
            "payment_terms_days",
            &before.payment_terms_days,
            &Some(input.payment_terms_days),
        );
    let audit_data = changes.into_data();
    // The readable subset, for everyone who can read the customer (ADR 0086).
    tradocraft_chatter::track(
        &mut tx,
        &user,
        tradocraft_chatter::RecordKind::Customer,
        id,
        &audit_data,
        CUSTOMER_TRACKED,
    )
    .await?;
    audit::record(&mut tx, &user, "customer", id, "updated", audit_data).await?;
    tx.commit().await?;
    let customer = get_customer(&state.db, user.company_id, id).await?;
    state.live_events.publish_record_change(
        &user,
        "customer",
        id,
        customer.version,
        "updated",
        None,
    );
    Ok(Json(customer))
}

/// Customers that carry the same VAT number (ADR 0058). Customers are shared master data
/// (ADR 0003), so this looks across the whole table, which is also what the customer list shows.
async fn vat_duplicates(
    db: &sqlx::PgPool,
    a: &vat_check::Assessment,
    exclude: Option<Uuid>,
) -> AppResult<Vec<VatDuplicate>> {
    let (bare, countries) = a.bare.clone().unwrap_or_default();
    Ok(sqlx::query_as(
        "SELECT id, code, name, active FROM crm.customers
         WHERE vat_number IS NOT NULL AND vat_number <> ''
           AND (core.vat_key(vat_number) = ANY($1)
                OR (core.vat_key(vat_number) = ANY($2) AND upper(country_code::text) = ANY($3)))
           AND ($4::uuid IS NULL OR id <> $4)
         ORDER BY active DESC, name LIMIT 10",
    )
    .bind(&a.keys)
    .bind(bare)
    .bind(countries)
    .bind(exclude)
    .fetch_all(db)
    .await?)
}

/// Checks a VAT number for the customer form: the format and check digits, other customers with
/// the same number, and with `lookup=true` the name and address VIES has for it. Advice only;
/// nothing is stored. The lookup needs `customers.write`: it makes the server call VIES.
#[utoipa::path(get, path = "/customers/vat-check", tag = "crm", operation_id = "check_customer_vat",
    params(VatCheckParams), responses((status = 200, body = VatCheck),
    (status = 403, body = tradocraft_core::error::ErrorBody)))]
async fn check_vat(
    State(state): State<AppState>,
    user: CurrentUser,
    Extension(vies): Extension<ViesConfig>,
    Query(p): Query<VatCheckParams>,
) -> AppResult<Json<VatCheck>> {
    user.require(Permission::CustomersRead)?;
    let lookup = p.lookup.unwrap_or(false);
    if lookup {
        user.require(Permission::CustomersWrite)?;
    }
    let a = vat_check::assess(&p.vat_number, p.country_code.as_deref());
    let duplicates = if a.has_number() {
        vat_duplicates(&state.db, &a, p.exclude_id).await?
    } else {
        Vec::new()
    };
    Ok(Json(a.build(duplicates, lookup.then_some(&vies)).await))
}

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(check_vat))
        .routes(routes!(list_customers, create_customer))
        .routes(routes!(customer_groups))
        .routes(routes!(get_customer_handler, update_customer))
        .routes(routes!(get_customer_counts))
        .merge(import::router())
        .merge(contacts::router())
        .merge(opportunities::router())
        .merge(baseline::router())
        .merge(tower_import::router())
        .merge(baseline_types::router())
        .merge(match_rules::router())
        .merge(product_matches::router())
        .merge(rebates::router())
        .merge(closures::router())
}
