//! Supplier DTOs and endpoints (`/api/v1/suppliers`, `/api/v1/purchase-orders`).

use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::client::Client;
use crate::error::ApiError;

/// Supplier record returned by `GET /api/v1/suppliers`, `GET /api/v1/suppliers/{id}`,
/// `POST /api/v1/suppliers`, and `PUT /api/v1/suppliers/{id}` (OpenAPI schema `Supplier`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Supplier {
    pub id: Uuid,
    pub company_id: Uuid,
    pub name: String,
    pub code: String,
    pub country: String,
    pub currency: String,
    #[serde(default)]
    pub email: String,
    #[serde(default)]
    pub phone: String,
    #[serde(default)]
    pub contact_person: String,
    pub payment_terms_days: i32,
    #[serde(default)]
    pub tax_id: String,
    pub active: bool,
    #[serde(default)]
    pub notes: String,
    /// The discount the company receives on this supplier's list prices.
    #[serde(default)]
    pub discount_percent: Decimal,
    #[serde(default)]
    pub order_weekdays: Vec<i32>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    #[serde(default)]
    pub version: i64,
}

/// Request payload for `POST /api/v1/suppliers` (OpenAPI schema `NewSupplierInput`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SupplierInput {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    #[serde(default = "default_country")]
    pub country: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phone: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contact_person: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub payment_terms_days: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tax_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub discount_percent: Option<Decimal>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order_weekdays: Option<Vec<i32>>,
}

/// Request payload for `POST /api/v1/suppliers` (OpenAPI schema alias).
pub type NewSupplierInput = SupplierInput;

/// Request payload for `POST /api/v1/suppliers`.
pub type CreateSupplierRequest = SupplierInput;

fn default_country() -> String {
    "BE".to_string()
}

impl Default for SupplierInput {
    fn default() -> Self {
        Self {
            name: String::new(),
            code: None,
            country: default_country(),
            currency: None,
            email: None,
            phone: None,
            contact_person: None,
            payment_terms_days: None,
            tax_id: None,
            notes: None,
            discount_percent: None,
            order_weekdays: None,
        }
    }
}

/// Request payload for `PUT /api/v1/suppliers/{id}` (OpenAPI schema `UpdateSupplierInput`).
///
/// Partial update; omitted (`None`) fields keep their current value on the server.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateSupplierInput {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phone: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contact_person: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub payment_terms_days: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tax_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub discount_percent: Option<Decimal>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order_weekdays: Option<Vec<i32>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected_version: Option<i64>,
}

/// Request payload for `PUT /api/v1/suppliers/{id}`.
pub type UpdateSupplierRequest = UpdateSupplierInput;

impl UpdateSupplierInput {
    /// Builds a full update payload from a loaded [`Supplier`].
    pub fn from_supplier(supplier: &Supplier) -> Self {
        Self {
            name: Some(supplier.name.clone()),
            code: Some(supplier.code.clone()),
            country: Some(supplier.country.clone()),
            currency: Some(supplier.currency.clone()),
            email: Some(supplier.email.clone()),
            phone: Some(supplier.phone.clone()),
            contact_person: Some(supplier.contact_person.clone()),
            payment_terms_days: Some(supplier.payment_terms_days),
            tax_id: Some(supplier.tax_id.clone()),
            active: Some(supplier.active),
            notes: Some(supplier.notes.clone()),
            discount_percent: Some(supplier.discount_percent),
            order_weekdays: (!supplier.order_weekdays.is_empty())
                .then(|| supplier.order_weekdays.clone()),
            expected_version: Some(supplier.version),
        }
    }
}

/// Supplier closure period (OpenAPI schema `SupplierClosure`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SupplierClosure {
    pub id: Uuid,
    pub company_id: Uuid,
    pub supplier_id: Uuid,
    pub starts_on: NaiveDate,
    pub ends_on: NaiveDate,
    #[serde(default)]
    pub reason: String,
    pub created_at: DateTime<Utc>,
}

/// Request payload for `POST /api/v1/suppliers/{id}/closures`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SupplierClosureInput {
    pub starts_on: NaiveDate,
    pub ends_on: NaiveDate,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

/// Supplier price list entry for a product returned by
/// `GET /api/v1/suppliers/{id}/products` and `POST /api/v1/suppliers/{id}/products/{product_id}`
/// (OpenAPI schema `SupplierProduct`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SupplierProduct {
    pub id: Uuid,
    pub company_id: Uuid,
    pub supplier_id: Uuid,
    pub supplier_name: String,
    pub product_id: Uuid,
    pub product_code: String,
    pub product_name: String,
    #[serde(default)]
    pub supplier_product_code: String,
    #[serde(default)]
    pub supplier_product_name: String,
    pub currency: String,
    /// The list price in effect today at the minimum order quantity; None when there is none.
    #[serde(default)]
    pub unit_price: Option<Decimal>,
    /// `unit_price` less the supplier's discount.
    #[serde(default)]
    pub net_unit_price: Option<Decimal>,
    pub moq: Decimal,
    #[serde(default)]
    pub order_multiple: Option<Decimal>,
    pub lead_time_days: i32,
    pub is_preferred: bool,
    #[serde(default)]
    pub price_on_request: bool,
    #[serde(default)]
    pub price_is_indicative: bool,
    #[serde(default)]
    pub non_discountable: bool,
    #[serde(default)]
    pub url: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Payload to create or replace a supplier price list entry via
/// `POST /api/v1/suppliers/{id}/products/{product_id}`
/// (OpenAPI schema `SetSupplierProductInput`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SupplierProductInput {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub supplier_product_code: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub supplier_product_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    /// A list price at the minimum order quantity; when it differs from the price in effect it
    /// starts today. None leaves the prices alone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit_price: Option<Decimal>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub moq: Option<Decimal>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lead_time_days: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_preferred: Option<bool>,
    /// Zero removes the order multiple; None keeps it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order_multiple: Option<Decimal>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub price_on_request: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub price_is_indicative: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub non_discountable: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

/// One price of a set: from `min_quantity` up, a unit costs `unit_price`
/// (OpenAPI schema `PriceBreak`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PriceBreak {
    pub min_quantity: Decimal,
    pub unit_price: Decimal,
}

/// The list prices of a supplier product that start on one date (OpenAPI schema `PriceSet`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PriceSet {
    pub valid_from: NaiveDate,
    /// The set that applies today.
    pub in_effect: bool,
    /// The set has not started: it can still be replaced or deleted.
    pub planned: bool,
    /// By `min_quantity`, smallest first.
    pub breaks: Vec<PriceBreak>,
}

/// Payload to store one price set (OpenAPI schema `PriceSetInput`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PriceSetInput {
    pub valid_from: NaiveDate,
    pub breaks: Vec<PriceBreak>,
}

/// Request payload alias matching the OpenAPI schema name `SetSupplierProductInput`.
pub type SetSupplierProductInput = SupplierProductInput;

impl SupplierProductInput {
    /// Builds an upsert payload from an existing [`SupplierProduct`] entry.
    pub fn from_supplier_product(entry: &SupplierProduct) -> Self {
        Self {
            supplier_product_code: (!entry.supplier_product_code.trim().is_empty())
                .then(|| entry.supplier_product_code.clone()),
            supplier_product_name: (!entry.supplier_product_name.trim().is_empty())
                .then(|| entry.supplier_product_name.clone()),
            currency: (!entry.currency.trim().is_empty()).then(|| entry.currency.clone()),
            unit_price: entry.unit_price,
            moq: Some(entry.moq),
            lead_time_days: Some(entry.lead_time_days),
            is_preferred: Some(entry.is_preferred),
            // The server keeps what a payload leaves out.
            order_multiple: None,
            price_on_request: None,
            price_is_indicative: None,
            non_discountable: None,
            url: None,
        }
    }
}

/// Query parameters for `GET /api/v1/suppliers`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct ListSuppliersParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active_only: Option<bool>,
    /// Searches name, code, e-mail address and contact person, ignoring case and accents.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub q: Option<String>,
    /// At most this many suppliers (1 to 500); all of them when omitted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

impl ListSuppliersParams {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn active_only(mut self, active_only: bool) -> Self {
        self.active_only = Some(active_only);
        self
    }

    pub fn q(mut self, q: impl Into<String>) -> Self {
        self.q = Some(q.into());
        self
    }

    pub fn limit(mut self, limit: i64) -> Self {
        self.limit = Some(limit);
        self
    }
}

/// Purchase order header with supplier name and totals returned by `GET /api/v1/purchase-orders`
/// (OpenAPI schema `PurchaseOrderSummary`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PurchaseOrderSummary {
    pub id: Uuid,
    pub company_id: Uuid,
    pub number: String,
    pub supplier_id: Uuid,
    pub supplier_name: String,
    /// `draft | approved | sent | partially_received | received | cancelled`
    pub status: String,
    pub order_date: NaiveDate,
    #[serde(default)]
    pub expected_delivery_date: Option<NaiveDate>,
    pub currency: String,
    pub subtotal: Decimal,
    pub tax_total: Decimal,
    pub total: Decimal,
    #[serde(default)]
    pub notes: String,
    pub created_by_user_id: Uuid,
    #[serde(default)]
    pub approved_by_user_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Query parameters for `GET /api/v1/purchase-orders`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct ListPurchaseOrdersParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub supplier_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
}

impl ListPurchaseOrdersParams {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn supplier_id(mut self, supplier_id: Uuid) -> Self {
        self.supplier_id = Some(supplier_id);
        self
    }

    pub fn status(mut self, status: impl Into<String>) -> Self {
        self.status = Some(status.into());
        self
    }
}

/// Outcome of local VAT rules check (OpenAPI schema `VatStatus`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VatStatus {
    Empty,
    NotChecked,
    Valid,
    FormatOk,
    BadFormat,
    BadChecksum,
}

impl VatStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Empty => "empty",
            Self::NotChecked => "not_checked",
            Self::Valid => "valid",
            Self::FormatOk => "format_ok",
            Self::BadFormat => "bad_format",
            Self::BadChecksum => "bad_checksum",
        }
    }
}

/// Outcome of VIES lookup (OpenAPI schema `ViesState`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ViesState {
    Valid,
    Invalid,
    Unavailable,
    NotApplicable,
}

impl ViesState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Valid => "valid",
            Self::Invalid => "invalid",
            Self::Unavailable => "unavailable",
            Self::NotApplicable => "not_applicable",
        }
    }
}

/// Another record carrying the same VAT number (OpenAPI schema `VatDuplicate`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VatDuplicate {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub active: bool,
}

/// VIES registration lookup result ready to pre-fill a supplier form (OpenAPI schema `ViesLookup`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ViesLookup {
    pub state: ViesState,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub address: Option<String>,
    #[serde(default)]
    pub street: Option<String>,
    #[serde(default)]
    pub postal_code: Option<String>,
    #[serde(default)]
    pub city: Option<String>,
    #[serde(default)]
    pub reason: Option<String>,
}

/// Result of `GET /api/v1/suppliers/vat-check` (OpenAPI schema `VatCheck`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VatCheck {
    pub vat_number: String,
    #[serde(default)]
    pub normalized: Option<String>,
    pub status: VatStatus,
    #[serde(default)]
    pub message: Option<String>,
    pub duplicates: Vec<VatDuplicate>,
    #[serde(default)]
    pub vies: Option<ViesLookup>,
}

/// Query parameters for `GET /api/v1/suppliers/vat-check`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct VatCheckParams {
    pub vat_number: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_code: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exclude_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lookup: Option<bool>,
}

/// A cost centre, project or other analytic account on a purchase order or an invoice line
/// (OpenAPI schema `AnalyticTag`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnalyticTag {
    pub dimension_id: Uuid,
    pub dimension_name: String,
    pub analytic_account_id: Uuid,
    pub code: String,
    pub name: String,
}

/// Line input inside [`NewPurchaseOrderInput`] and [`UpdatePurchaseOrderInput`]
/// (OpenAPI schema `NewPoLineInput`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewPoLineInput {
    pub product_id: Uuid,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub supplier_product_code: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub quantity: Decimal,
    pub unit_price: Decimal,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vat_rate: Option<Decimal>,
}

impl Default for NewPoLineInput {
    fn default() -> Self {
        Self {
            product_id: Uuid::nil(),
            supplier_product_code: None,
            description: None,
            quantity: Decimal::ONE,
            unit_price: Decimal::ZERO,
            vat_rate: None,
        }
    }
}

/// Request payload for `POST /api/v1/purchase-orders` (OpenAPI schema `NewPurchaseOrderInput`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewPurchaseOrderInput {
    pub supplier_id: Uuid,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order_date: Option<NaiveDate>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected_delivery_date: Option<NaiveDate>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    pub lines: Vec<NewPoLineInput>,
    #[serde(default)]
    pub analytics: Vec<Uuid>,
}

/// Request payload for `PUT /api/v1/purchase-orders/{id}`
/// (OpenAPI schema `UpdatePurchaseOrderInput`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdatePurchaseOrderInput {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected_delivery_date: Option<NaiveDate>,
    /// `true` removes the expected delivery date.
    #[serde(default)]
    pub clear_expected_delivery_date: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lines: Option<Vec<NewPoLineInput>>,
    /// Left out keeps them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub analytics: Option<Vec<Uuid>>,
}

/// Line item with received progress on a [`PurchaseOrderDetail`]
/// (OpenAPI schema `PurchaseOrderLine`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PurchaseOrderLine {
    pub id: Uuid,
    pub purchase_order_id: Uuid,
    pub line_number: i32,
    pub product_id: Uuid,
    pub product_code: String,
    pub product_name: String,
    #[serde(default)]
    pub supplier_product_code: String,
    #[serde(default)]
    pub description: String,
    pub quantity: Decimal,
    pub quantity_received: Decimal,
    pub unit_price: Decimal,
    #[serde(default)]
    pub vat_rate: Option<Decimal>,
    pub line_total: Decimal,
    pub created_at: DateTime<Utc>,
}

/// Detailed purchase order returned by PO endpoints
/// (OpenAPI schema `PurchaseOrderDetail`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PurchaseOrderDetail {
    pub id: Uuid,
    pub company_id: Uuid,
    pub number: String,
    pub supplier_id: Uuid,
    pub supplier_name: String,
    /// `draft | approved | sent | partially_received | received | cancelled`
    pub status: String,
    pub order_date: NaiveDate,
    #[serde(default)]
    pub expected_delivery_date: Option<NaiveDate>,
    pub currency: String,
    pub subtotal: Decimal,
    pub tax_total: Decimal,
    pub total: Decimal,
    #[serde(default)]
    pub notes: String,
    pub created_by_user_id: Uuid,
    #[serde(default)]
    pub approved_by_user_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub lines: Vec<PurchaseOrderLine>,
    #[serde(default)]
    pub analytics: Vec<AnalyticTag>,
}

/// Goods receipt header returned by `GET /api/v1/purchase-orders/{id}/receipts`
/// (OpenAPI schema `GoodsReceiptSummary`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GoodsReceiptSummary {
    pub id: Uuid,
    pub company_id: Uuid,
    pub number: String,
    pub purchase_order_id: Uuid,
    pub purchase_order_number: String,
    pub supplier_name: String,
    pub warehouse_id: Uuid,
    pub location_id: Uuid,
    pub received_date: DateTime<Utc>,
    pub received_by_user_id: Uuid,
    #[serde(default)]
    pub carrier: String,
    #[serde(default)]
    pub tracking_number: String,
    #[serde(default)]
    pub supplier_delivery_note: String,
    #[serde(default)]
    pub notes: String,
    pub created_at: DateTime<Utc>,
}

/// One received line on a [`GoodsReceiptDetail`] (OpenAPI schema `GoodsReceiptLine`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GoodsReceiptLine {
    pub id: Uuid,
    pub goods_receipt_id: Uuid,
    pub po_line_id: Uuid,
    pub product_id: Uuid,
    pub product_code: String,
    pub product_name: String,
    pub quantity_received: Decimal,
    #[serde(default)]
    pub lot_number: Option<String>,
    pub created_at: DateTime<Utc>,
}

/// Detailed goods receipt with lines returned by receipt endpoints
/// (OpenAPI schema `GoodsReceiptDetail`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GoodsReceiptDetail {
    pub id: Uuid,
    pub company_id: Uuid,
    pub number: String,
    pub purchase_order_id: Uuid,
    pub purchase_order_number: String,
    pub supplier_name: String,
    pub warehouse_id: Uuid,
    pub location_id: Uuid,
    pub received_date: DateTime<Utc>,
    pub received_by_user_id: Uuid,
    #[serde(default)]
    pub carrier: String,
    #[serde(default)]
    pub tracking_number: String,
    #[serde(default)]
    pub supplier_delivery_note: String,
    #[serde(default)]
    pub notes: String,
    pub created_at: DateTime<Utc>,
    pub lines: Vec<GoodsReceiptLine>,
}

/// Line entry inside [`ReceiveGoodsInput`] (OpenAPI schema `ReceiveGoodsLineInput`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReceiveGoodsLineInput {
    pub po_line_id: Uuid,
    pub quantity: Decimal,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lot_number: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub serial_numbers: Option<Vec<String>>,
}

/// Request payload for `POST /api/v1/purchase-orders/{id}/receipts`
/// (OpenAPI schema `ReceiveGoodsInput`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReceiveGoodsInput {
    /// Client-chosen receipt id: a retry with the same id returns the booked receipt.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<Uuid>,
    pub warehouse_id: Uuid,
    pub location_id: Uuid,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub carrier: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tracking_number: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub supplier_delivery_note: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    pub lines: Vec<ReceiveGoodsLineInput>,
}

impl Client {
    /// Lists suppliers matching `params` (`GET /api/v1/suppliers`).
    pub async fn list_suppliers(
        &self,
        params: &ListSuppliersParams,
    ) -> Result<Vec<Supplier>, ApiError> {
        self.get_json("/api/v1/suppliers", params).await
    }

    /// Checks a supplier VAT number and optionally performs a VIES lookup
    /// (`GET /api/v1/suppliers/vat-check`).
    pub async fn check_supplier_vat(&self, params: &VatCheckParams) -> Result<VatCheck, ApiError> {
        self.get_json("/api/v1/suppliers/vat-check", params).await
    }

    /// Fetches a single supplier by ID (`GET /api/v1/suppliers/{id}`).
    pub async fn get_supplier(&self, id: Uuid) -> Result<Supplier, ApiError> {
        self.get_json(&format!("/api/v1/suppliers/{id}"), &()).await
    }

    /// Creates a new supplier (`POST /api/v1/suppliers`).
    pub async fn create_supplier(&self, req: &SupplierInput) -> Result<Supplier, ApiError> {
        self.post_json("/api/v1/suppliers", req).await
    }

    /// Updates an existing supplier (`PUT /api/v1/suppliers/{id}`).
    pub async fn update_supplier(
        &self,
        id: Uuid,
        req: &UpdateSupplierInput,
    ) -> Result<Supplier, ApiError> {
        self.put_json(&format!("/api/v1/suppliers/{id}"), req).await
    }

    /// Lists product prices for a supplier (`GET /api/v1/suppliers/{id}/products`).
    pub async fn list_supplier_products(
        &self,
        supplier_id: Uuid,
    ) -> Result<Vec<SupplierProduct>, ApiError> {
        self.get_json(&format!("/api/v1/suppliers/{supplier_id}/products"), &())
            .await
    }

    /// Creates or replaces a supplier price list entry for a product
    /// (`POST /api/v1/suppliers/{id}/products/{product_id}`).
    pub async fn set_supplier_product(
        &self,
        supplier_id: Uuid,
        product_id: Uuid,
        req: &SupplierProductInput,
    ) -> Result<SupplierProduct, ApiError> {
        self.post_json(
            &format!("/api/v1/suppliers/{supplier_id}/products/{product_id}"),
            req,
        )
        .await
    }

    /// The price sets of a supplier product, newest first
    /// (`GET /api/v1/suppliers/{id}/products/{product_id}/prices`).
    pub async fn list_supplier_prices(
        &self,
        supplier_id: Uuid,
        product_id: Uuid,
    ) -> Result<Vec<PriceSet>, ApiError> {
        self.get_json(
            &format!("/api/v1/suppliers/{supplier_id}/products/{product_id}/prices"),
            &(),
        )
        .await
    }

    /// Stores a price set; one in effect cannot be changed
    /// (`PUT /api/v1/suppliers/{id}/products/{product_id}/prices`).
    pub async fn put_supplier_prices(
        &self,
        supplier_id: Uuid,
        product_id: Uuid,
        req: &PriceSetInput,
    ) -> Result<Vec<PriceSet>, ApiError> {
        self.put_json(
            &format!("/api/v1/suppliers/{supplier_id}/products/{product_id}/prices"),
            req,
        )
        .await
    }

    /// Deletes a planned price set
    /// (`DELETE /api/v1/suppliers/{id}/products/{product_id}/prices/{valid_from}`).
    pub async fn delete_supplier_prices(
        &self,
        supplier_id: Uuid,
        product_id: Uuid,
        valid_from: NaiveDate,
    ) -> Result<(), ApiError> {
        self.delete_empty(&format!(
            "/api/v1/suppliers/{supplier_id}/products/{product_id}/prices/{valid_from}"
        ))
        .await
    }

    /// Removes a product from a supplier's price list
    /// (`DELETE /api/v1/suppliers/{id}/products/{product_id}`).
    pub async fn delete_supplier_product(
        &self,
        supplier_id: Uuid,
        product_id: Uuid,
    ) -> Result<(), ApiError> {
        self.delete_empty(&format!(
            "/api/v1/suppliers/{supplier_id}/products/{product_id}"
        ))
        .await
    }

    /// Lists a supplier's closures (`GET /api/v1/suppliers/{id}/closures`).
    pub async fn list_supplier_closures(
        &self,
        supplier_id: Uuid,
    ) -> Result<Vec<SupplierClosure>, ApiError> {
        self.get_json(&format!("/api/v1/suppliers/{supplier_id}/closures"), &())
            .await
    }

    /// Adds a supplier closure (`POST /api/v1/suppliers/{id}/closures`).
    pub async fn add_supplier_closure(
        &self,
        supplier_id: Uuid,
        req: &SupplierClosureInput,
    ) -> Result<SupplierClosure, ApiError> {
        self.post_json(&format!("/api/v1/suppliers/{supplier_id}/closures"), req)
            .await
    }

    /// Deletes a supplier closure (`DELETE /api/v1/suppliers/{id}/closures/{closure_id}`).
    pub async fn delete_supplier_closure(
        &self,
        supplier_id: Uuid,
        closure_id: Uuid,
    ) -> Result<(), ApiError> {
        self.delete_empty(&format!(
            "/api/v1/suppliers/{supplier_id}/closures/{closure_id}"
        ))
        .await
    }

    /// Lists suppliers offering a product (`GET /api/v1/products/{id}/suppliers`).
    pub async fn list_product_suppliers(
        &self,
        product_id: Uuid,
    ) -> Result<Vec<SupplierProduct>, ApiError> {
        self.get_json(&format!("/api/v1/products/{product_id}/suppliers"), &())
            .await
    }

    /// Lists purchase orders matching `params` (`GET /api/v1/purchase-orders`).
    pub async fn list_purchase_orders(
        &self,
        params: &ListPurchaseOrdersParams,
    ) -> Result<Vec<PurchaseOrderSummary>, ApiError> {
        self.get_json("/api/v1/purchase-orders", params).await
    }

    /// Creates a draft purchase order (`POST /api/v1/purchase-orders`).
    pub async fn create_purchase_order(
        &self,
        req: &NewPurchaseOrderInput,
    ) -> Result<PurchaseOrderDetail, ApiError> {
        self.post_json("/api/v1/purchase-orders", req).await
    }

    /// Fetches a purchase order with lines (`GET /api/v1/purchase-orders/{id}`).
    pub async fn get_purchase_order(&self, id: Uuid) -> Result<PurchaseOrderDetail, ApiError> {
        self.get_json(&format!("/api/v1/purchase-orders/{id}"), &())
            .await
    }

    /// Updates a draft purchase order (`PUT /api/v1/purchase-orders/{id}`).
    pub async fn update_purchase_order(
        &self,
        id: Uuid,
        req: &UpdatePurchaseOrderInput,
    ) -> Result<PurchaseOrderDetail, ApiError> {
        self.put_json(&format!("/api/v1/purchase-orders/{id}"), req)
            .await
    }

    /// Approves a draft purchase order (`POST /api/v1/purchase-orders/{id}/approve`).
    pub async fn approve_purchase_order(&self, id: Uuid) -> Result<PurchaseOrderDetail, ApiError> {
        self.post_empty_json(&format!("/api/v1/purchase-orders/{id}/approve"))
            .await
    }

    /// Marks an approved purchase order as sent (`POST /api/v1/purchase-orders/{id}/send`).
    pub async fn send_purchase_order(&self, id: Uuid) -> Result<PurchaseOrderDetail, ApiError> {
        self.post_empty_json(&format!("/api/v1/purchase-orders/{id}/send"))
            .await
    }

    /// Cancels a purchase order (`POST /api/v1/purchase-orders/{id}/cancel`).
    pub async fn cancel_purchase_order(&self, id: Uuid) -> Result<PurchaseOrderDetail, ApiError> {
        self.post_empty_json(&format!("/api/v1/purchase-orders/{id}/cancel"))
            .await
    }

    /// Lists goods receipts booked against a purchase order
    /// (`GET /api/v1/purchase-orders/{id}/receipts`).
    pub async fn list_order_receipts(
        &self,
        po_id: Uuid,
    ) -> Result<Vec<GoodsReceiptSummary>, ApiError> {
        self.get_json(&format!("/api/v1/purchase-orders/{po_id}/receipts"), &())
            .await
    }

    /// Books a goods receipt against a purchase order
    /// (`POST /api/v1/purchase-orders/{id}/receipts`).
    pub async fn receive_goods(
        &self,
        po_id: Uuid,
        req: &ReceiveGoodsInput,
    ) -> Result<GoodsReceiptDetail, ApiError> {
        self.post_json(&format!("/api/v1/purchase-orders/{po_id}/receipts"), req)
            .await
    }

    /// Fetches a single goods receipt with lines (`GET /api/v1/goods-receipts/{id}`).
    pub async fn get_goods_receipt(&self, id: Uuid) -> Result<GoodsReceiptDetail, ApiError> {
        self.get_json(&format!("/api/v1/goods-receipts/{id}"), &())
            .await
    }
}

#[cfg(test)]
mod tests {
    use std::str::FromStr;

    use super::*;

    fn sample_supplier_json() -> &'static str {
        r#"{
            "id": "01900000-0000-7000-8000-000000000500",
            "company_id": "01900000-0000-7000-8000-000000000001",
            "name": "Nordic Components GmbH",
            "code": "SUP-001",
            "country": "DE",
            "currency": "EUR",
            "email": "purchasing@nordic.example",
            "phone": "+49 40 555 0100",
            "contact_person": "Jan Weber",
            "payment_terms_days": 45,
            "tax_id": "DE123456789",
            "active": true,
            "notes": "Primary frame supplier",
            "created_at": "2026-01-15T09:30:00Z",
            "updated_at": "2026-01-16T11:00:00Z"
        }"#
    }

    #[test]
    fn closure_input_omits_empty_reason() {
        let input = SupplierClosureInput {
            starts_on: NaiveDate::from_ymd_opt(2026, 8, 1).unwrap(),
            ends_on: NaiveDate::from_ymd_opt(2026, 8, 15).unwrap(),
            reason: None,
        };
        let v = serde_json::to_value(&input).unwrap();
        assert_eq!(v["starts_on"], "2026-08-01");
        assert_eq!(v["ends_on"], "2026-08-15");
        assert!(v.get("reason").is_none());
    }

    #[test]
    fn deserialize_supplier_closure() {
        let c: SupplierClosure = serde_json::from_str(
            r#"{"id":"01900000-0000-7000-8000-000000000601",
            "company_id":"01900000-0000-7000-8000-000000000001",
            "supplier_id":"01900000-0000-7000-8000-000000000500",
            "starts_on":"2026-08-01","ends_on":"2026-08-15","reason":"Summer break",
            "created_at":"2026-01-15T09:30:00Z"}"#,
        )
        .unwrap();
        assert_eq!(c.reason, "Summer break");
        assert_eq!(c.ends_on, NaiveDate::from_ymd_opt(2026, 8, 15).unwrap());
    }

    #[test]
    fn deserialize_supplier() {
        let supplier: Supplier = serde_json::from_str(sample_supplier_json()).unwrap();
        assert_eq!(supplier.code, "SUP-001");
        assert_eq!(supplier.name, "Nordic Components GmbH");
        assert_eq!(supplier.country, "DE");
        assert_eq!(supplier.currency, "EUR");
        assert_eq!(supplier.payment_terms_days, 45);
        assert!(supplier.active);
    }

    #[test]
    fn deserialize_supplier_list() {
        let json = format!("[{}]", sample_supplier_json());
        let suppliers: Vec<Supplier> = serde_json::from_str(&json).unwrap();
        assert_eq!(suppliers.len(), 1);
        assert_eq!(suppliers[0].code, "SUP-001");
        assert_eq!(suppliers[0].contact_person, "Jan Weber");
    }

    #[test]
    fn deserialize_supplier_product_list() {
        let json = r#"[
            {
                "id": "01900000-0000-7000-8000-000000000600",
                "company_id": "01900000-0000-7000-8000-000000000001",
                "supplier_id": "01900000-0000-7000-8000-000000000500",
                "supplier_name": "Nordic Components GmbH",
                "product_id": "01900000-0000-7000-8000-000000000700",
                "product_code": "FRAME-ALU-200",
                "product_name": "Aluminium Frame 200",
                "supplier_product_code": "NC-ALU-200",
                "supplier_product_name": "Alu Frame 200cm",
                "currency": "EUR",
                "unit_price": "142.50",
                "moq": "5.00",
                "lead_time_days": 14,
                "is_preferred": true,
                "created_at": "2026-01-15T09:30:00Z",
                "updated_at": "2026-01-16T11:00:00Z"
            }
        ]"#;
        let items: Vec<SupplierProduct> = serde_json::from_str(json).unwrap();
        assert_eq!(items.len(), 1);
        let item = &items[0];
        assert_eq!(item.product_code, "FRAME-ALU-200");
        assert_eq!(item.supplier_product_code, "NC-ALU-200");
        assert_eq!(item.unit_price, Some(Decimal::from_str("142.50").unwrap()));
        assert_eq!(item.moq, Decimal::from_str("5.00").unwrap());
        assert_eq!(item.lead_time_days, 14);
        assert!(item.is_preferred);
    }

    #[test]
    fn list_suppliers_params_serialize_only_set_fields() {
        let params = ListSuppliersParams::new().active_only(true).q("Nordic");
        let req = reqwest::Client::new()
            .get("http://localhost:8080/api/v1/suppliers")
            .query(&params)
            .build()
            .unwrap();
        assert_eq!(req.url().query(), Some("active_only=true&q=Nordic"));

        let empty = ListSuppliersParams::new();
        let req_empty = reqwest::Client::new()
            .get("http://localhost:8080/api/v1/suppliers")
            .query(&empty)
            .build()
            .unwrap();
        assert_eq!(req_empty.url().query(), None);
    }

    #[test]
    fn supplier_input_serializes_defaults_and_omits_optional_none() {
        let req = SupplierInput {
            name: "Vandenberg Staal NV".to_string(),
            code: Some("SUP-010".to_string()),
            ..SupplierInput::default()
        };
        let value = serde_json::to_value(&req).unwrap();
        assert_eq!(value["name"], "Vandenberg Staal NV");
        assert_eq!(value["code"], "SUP-010");
        assert_eq!(value["country"], "BE");
        assert!(value.get("currency").is_none());
        assert!(value.get("payment_terms_days").is_none());
        assert!(value.get("tax_id").is_none());
    }

    #[test]
    fn update_supplier_input_from_supplier_and_partial_serialization() {
        let supplier: Supplier = serde_json::from_str(sample_supplier_json()).unwrap();
        let full_update = UpdateSupplierInput::from_supplier(&supplier);
        assert_eq!(full_update.name.as_deref(), Some("Nordic Components GmbH"));
        assert_eq!(full_update.code.as_deref(), Some("SUP-001"));
        assert_eq!(full_update.active, Some(true));
        assert_eq!(full_update.payment_terms_days, Some(45));

        let partial = UpdateSupplierInput {
            active: Some(false),
            ..UpdateSupplierInput::default()
        };
        let value = serde_json::to_value(&partial).unwrap();
        assert_eq!(value["active"], false);
        assert!(value.get("name").is_none());
        assert!(value.get("country").is_none());
    }

    #[test]
    fn supplier_product_input_serializes_required_and_optional_fields() {
        let req = SupplierProductInput {
            supplier_product_code: Some("NC-ALU-200".to_string()),
            currency: Some("EUR".to_string()),
            unit_price: Some(Decimal::from_str("142.50").unwrap()),
            moq: Some(Decimal::from_str("5").unwrap()),
            lead_time_days: Some(14),
            is_preferred: Some(true),
            ..SupplierProductInput::default()
        };
        let value = serde_json::to_value(&req).unwrap();
        assert_eq!(value["unit_price"], "142.50");
        assert_eq!(value["moq"], "5");
        assert_eq!(value["lead_time_days"], 14);
        assert_eq!(value["is_preferred"], true);
        assert_eq!(value["supplier_product_code"], "NC-ALU-200");
        assert!(value.get("supplier_product_name").is_none());
    }

    #[test]
    fn deserialize_purchase_order_summary_list() {
        let json = r#"[
            {
                "id": "01900000-0000-7000-8000-000000000800",
                "company_id": "01900000-0000-7000-8000-000000000001",
                "number": "PO-2026-0001",
                "supplier_id": "01900000-0000-7000-8000-000000000500",
                "supplier_name": "Nordic Components GmbH",
                "status": "sent",
                "order_date": "2026-11-20",
                "expected_delivery_date": "2026-11-27",
                "currency": "EUR",
                "subtotal": "500.00",
                "tax_total": "105.00",
                "total": "605.00",
                "notes": "",
                "created_by_user_id": "01900000-0000-7000-8000-000000000101",
                "approved_by_user_id": "01900000-0000-7000-8000-000000000101",
                "created_at": "2026-11-20T09:00:00Z",
                "updated_at": "2026-11-20T09:30:00Z"
            }
        ]"#;
        let orders: Vec<PurchaseOrderSummary> = serde_json::from_str(json).unwrap();
        assert_eq!(orders.len(), 1);
        assert_eq!(orders[0].number, "PO-2026-0001");
        assert_eq!(orders[0].supplier_name, "Nordic Components GmbH");
        assert_eq!(orders[0].total, Decimal::from_str("605.00").unwrap());
    }

    #[test]
    fn deserialize_po_detail_receipt_and_vat_check() {
        let po_json = r#"{
            "id": "01900000-0000-7000-8000-000000000800",
            "company_id": "01900000-0000-7000-8000-000000000001",
            "number": "PO-2026-0001",
            "supplier_id": "01900000-0000-7000-8000-000000000500",
            "supplier_name": "Nordic Components GmbH",
            "status": "approved",
            "order_date": "2026-11-20",
            "expected_delivery_date": "2026-11-27",
            "currency": "EUR",
            "subtotal": "500.00",
            "tax_total": "105.00",
            "total": "605.00",
            "notes": "",
            "created_by_user_id": "01900000-0000-7000-8000-000000000101",
            "approved_by_user_id": "01900000-0000-7000-8000-000000000101",
            "created_at": "2026-11-20T09:00:00Z",
            "updated_at": "2026-11-20T09:30:00Z",
            "lines": [{
                "id": "01900000-0000-7000-8000-000000000801",
                "purchase_order_id": "01900000-0000-7000-8000-000000000800",
                "line_number": 1,
                "product_id": "01900000-0000-7000-8000-000000000700",
                "product_code": "BELT-M",
                "product_name": "Belt M",
                "supplier_product_code": "NC-BELT",
                "description": "Drive belt",
                "quantity": "10",
                "quantity_received": "4",
                "unit_price": "50.00",
                "vat_rate": "21.00",
                "line_total": "500.00",
                "created_at": "2026-11-20T09:00:00Z"
            }]
        }"#;
        let po: PurchaseOrderDetail = serde_json::from_str(po_json).unwrap();
        assert_eq!(po.lines.len(), 1);
        assert_eq!(
            po.lines[0].quantity_received,
            Decimal::from_str("4").unwrap()
        );

        let vat_json = r#"{
            "vat_number": "BE0428759497",
            "normalized": "BE0428759497",
            "status": "valid",
            "message": null,
            "duplicates": [],
            "vies": {"state": "valid", "name": "Acme NV", "city": "Gent"}
        }"#;
        let vat: VatCheck = serde_json::from_str(vat_json).unwrap();
        assert_eq!(vat.status, VatStatus::Valid);
        assert_eq!(vat.vies.unwrap().state, ViesState::Valid);
    }
}
