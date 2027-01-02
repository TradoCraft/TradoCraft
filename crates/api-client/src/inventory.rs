//! Inventory warehouses, locations, UoMs, stock balances, lots, moves, cycle counts,
//! order reservations, and integrity checks (`/api/v1/inventory/...`).

use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::client::Client;
use crate::error::ApiError;

/// Storage bin or van location within a [`Warehouse`] (OpenAPI schema `Location`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Location {
    pub id: Uuid,
    pub warehouse_id: Uuid,
    pub code: String,
    pub name: String,
    /// The code to scan on the location label.
    #[serde(default)]
    pub barcode: String,
    /// The place on the walk through the warehouse (0: none).
    #[serde(default)]
    pub pick_sequence: i32,
    #[serde(default)]
    pub zone: String,
    /// `receiving` | `storage` | `picking` | `packing` | `shipping` | `quarantine`
    #[serde(default)]
    pub purpose: String,
    #[serde(default)]
    pub max_quantity: Option<Decimal>,
    #[serde(default)]
    pub max_weight_kg: Option<Decimal>,
    #[serde(default)]
    pub max_volume_m3: Option<Decimal>,
    #[serde(default)]
    pub mixed_products: bool,
    #[serde(default)]
    pub mixed_lots: bool,
    pub active: bool,
}

/// Request payload for `POST /api/v1/inventory/locations` and `PUT /api/v1/inventory/locations/{id}`
/// (OpenAPI schema `LocationInput`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LocationInput {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub warehouse_id: Option<Uuid>,
    pub code: String,
    #[serde(default)]
    pub name: String,
    /// The code to scan; none or blank: the default (create) or unchanged (update).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub barcode: Option<String>,
    /// None: 0 (create) or unchanged (update).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pick_sequence: Option<i32>,
    /// None: no zone (create) or unchanged (update).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zone: Option<String>,
    /// None: storage (create) or unchanged (update).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub purpose: Option<String>,
    /// None: no limit (create) or unchanged (update); 0: no limit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_quantity: Option<Decimal>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_weight_kg: Option<Decimal>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_volume_m3: Option<Decimal>,
    /// None: true (create) or unchanged (update).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mixed_products: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mixed_lots: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active: Option<bool>,
}

/// Warehouse or technician service van with its locations (OpenAPI schema `Warehouse`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Warehouse {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    /// `warehouse` | `van`
    pub kind: String,
    #[serde(default)]
    pub assigned_user_id: Option<Uuid>,
    #[serde(default)]
    pub assigned_user_name: Option<String>,
    pub active: bool,
    pub locations: Vec<Location>,
}

/// Request payload for `POST /api/v1/inventory/warehouses` and
/// `PUT /api/v1/inventory/warehouses/{id}` (OpenAPI schema `WarehouseInput`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct WarehouseInput {
    pub code: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub assigned_user_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active: Option<bool>,
}

/// Unit of measure definition (OpenAPI schema `Uom`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Uom {
    pub code: String,
    pub name: String,
    /// `unit | weight | length | area | volume | time`
    pub category: String,
    pub factor: Decimal,
    pub active: bool,
    /// The UN/ECE code of the unit on an electronic invoice.
    #[serde(default)]
    pub unece_code: Option<String>,
}

/// Request payload for `POST /api/v1/inventory/uoms` (OpenAPI schema `UomInput`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UomInput {
    pub code: String,
    pub name: String,
    pub category: String,
    pub factor: Decimal,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unece_code: Option<String>,
}

/// Per-product UoM conversion factor (OpenAPI schema `ProductUom`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProductUom {
    pub uom_code: String,
    pub factor: Decimal,
}

/// Request payload for `PUT /api/v1/inventory/products/{id}/uoms`
/// (OpenAPI schema `ProductUomsInput`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProductUomsInput {
    pub uoms: Vec<ProductUom>,
}

/// Lot/batch balance summary (OpenAPI schema `Lot`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Lot {
    pub id: Uuid,
    pub product_id: Uuid,
    pub product_code: String,
    #[serde(default)]
    pub product_name: String,
    #[serde(default)]
    pub unit: String,
    pub lot_number: String,
    #[serde(default)]
    pub expiry_date: Option<NaiveDate>,
    pub notes: String,
    pub on_hand: Decimal,
    #[serde(default)]
    pub reserved: Decimal,
    /// `available` | `quarantine` | `blocked`
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub status_reason: String,
}

/// Query parameters for `GET /api/v1/inventory/lots/page`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct PageLotsParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub in_stock: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub q: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<i64>,
}

/// Lots page by page, the newest first (OpenAPI schema `LotPage`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LotPage {
    pub items: Vec<Lot>,
    pub total: i64,
}

/// One decision about a lot (OpenAPI schema `LotStatusChange`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LotStatusChange {
    pub id: Uuid,
    /// `None` when the lot arrived in quarantine.
    #[serde(default)]
    pub from_status: Option<String>,
    pub to_status: String,
    pub reason: String,
    pub changed_by_name: String,
    pub changed_at: DateTime<Utc>,
}

/// A lot, and what was decided about it (OpenAPI schema `LotDetail`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LotDetail {
    pub lot: Lot,
    /// Newest first.
    pub history: Vec<LotStatusChange>,
}

/// Request payload for `PUT /api/v1/inventory/lots/{id}/status` (OpenAPI schema `LotStatusInput`).
/// The statuses are `available`, `quarantine` and `blocked`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LotStatusInput {
    /// The status that was shown. When the lot has another one by now, nothing changes (409).
    pub from: String,
    pub to: String,
    /// Needed for quarantine and blocked.
    #[serde(default)]
    pub reason: String,
}

/// How an item of a trace is connected to one that is a step closer to the start (OpenAPI schema
/// `StockTraceLink`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StockTraceLink {
    /// The item a step closer to the start.
    pub item_id: Uuid,
    /// The production order that used the one to make the other. Empty for a unit that was built
    /// in with its serial number, and when the user may not see production orders.
    #[serde(default)]
    pub production_order_id: Option<Uuid>,
    #[serde(default)]
    pub production_order_number: Option<String>,
    /// How much of the component the production order used in all.
    pub quantity: Decimal,
    pub at: DateTime<Utc>,
    /// The component was taken out again: the trace does not go on from here.
    #[serde(default)]
    pub removed_at: Option<DateTime<Utc>>,
}

/// How goods came into stock or left it (OpenAPI schema `StockTraceEvent`). Moves of one document
/// are added up.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StockTraceEvent {
    /// Out of stock; otherwise into stock.
    pub outgoing: bool,
    /// The reason of the stock move, such as `purchase_receipt`, `shipment` or `scrap`.
    pub reason: String,
    pub quantity: Decimal,
    /// The first move.
    pub at: DateTime<Utc>,
    /// `goods_receipt | production_order | delivery_note | sales_order | stock_count | …`
    #[serde(default)]
    pub document_type: Option<String>,
    #[serde(default)]
    pub document_id: Option<Uuid>,
    #[serde(default)]
    pub document_number: Option<String>,
    #[serde(default)]
    pub supplier_id: Option<Uuid>,
    #[serde(default)]
    pub supplier_name: Option<String>,
    #[serde(default)]
    pub customer_id: Option<Uuid>,
    #[serde(default)]
    pub customer_name: Option<String>,
    pub note: String,
}

/// A lot, a unit, or what a production order made of a product without lots or serial numbers
/// (OpenAPI schema `StockTraceItem`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StockTraceItem {
    /// The lot or serial unit; for `untracked` the production order.
    pub id: Uuid,
    /// `lot | serial | untracked` (cannot be followed any further)
    pub kind: String,
    pub product_id: Uuid,
    pub product_code: String,
    pub product_name: String,
    pub unit: String,
    /// The lot or serial number.
    pub number: String,
    /// The quality of a lot, or the status of a unit.
    pub status: String,
    /// Still in our warehouses, or on its way between them. Empty for `untracked`.
    #[serde(default)]
    pub on_hand: Option<Decimal>,
    /// The customer who has the unit.
    #[serde(default)]
    pub customer_id: Option<Uuid>,
    #[serde(default)]
    pub customer_name: Option<String>,
    /// Steps from the start of the trace.
    pub level: i32,
    pub links: Vec<StockTraceLink>,
    pub events: Vec<StockTraceEvent>,
}

/// A customer who received goods of a trace (OpenAPI schema `StockTraceCustomer`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StockTraceCustomer {
    pub id: Uuid,
    pub name: String,
}

/// Where a lot or serial unit came from and where it went (OpenAPI schema `StockTrace`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StockTrace {
    /// The lot or unit the trace is of, with everything that came in and went out.
    pub item: StockTraceItem,
    /// What it was made of, step by step.
    pub sources: Vec<StockTraceItem>,
    /// What it was used in, step by step.
    pub uses: Vec<StockTraceItem>,
    /// Who received it, or something it was used in. Units that came back are left out.
    pub customers: Vec<StockTraceCustomer>,
    /// How often these goods went out without a customer being named.
    pub issues_without_customer: i64,
    /// Not everything is shown: there are more items than can be followed.
    pub truncated: bool,
    /// Numbers or names are left out that the user may not see.
    pub hidden: bool,
}

/// A count of the units with a serial number at one location (OpenAPI schema `SerialCount`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SerialCount {
    pub id: Uuid,
    pub number: String,
    pub location_id: Uuid,
    /// Warehouse and location code.
    pub location: String,
    /// Only the units of this product.
    #[serde(default)]
    pub product_id: Option<Uuid>,
    #[serde(default)]
    pub product_code: Option<String>,
    /// `counting | posted | cancelled`
    pub status: String,
    pub note: String,
    pub created_by_name: String,
    pub created_at: DateTime<Utc>,
    #[serde(default)]
    pub closed_at: Option<DateTime<Utc>>,
    /// Units that were scanned.
    pub found_count: i64,
    /// Units the system had there at the start; empty for who counts blind.
    #[serde(default)]
    pub expected_count: Option<i64>,
}

/// A unit of a serial count (OpenAPI schema `SerialCountUnit`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SerialCountUnit {
    pub serial_unit_id: Uuid,
    pub serial_number: String,
    pub product_id: Uuid,
    pub product_code: String,
    pub product_name: String,
    /// When it was scanned; empty for a unit that was not.
    #[serde(default)]
    pub found_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub found_by_name: Option<String>,
    /// `missing | left | here | elsewhere | unlocated | scrapped | unavailable | moved`
    pub result: String,
    /// `in_stock | built_in | delivered | installed | scrapped`
    pub unit_status: String,
    /// Where the system has the unit, or had it when the count was closed.
    #[serde(default)]
    pub location: Option<String>,
    /// What was decided about a missing unit: `scrap | move | keep`
    #[serde(default)]
    pub action: Option<String>,
    /// Where the count moved the unit.
    #[serde(default)]
    pub moved_to: Option<String>,
}

/// A serial count with its units (OpenAPI schema `SerialCountDetail`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SerialCountDetail {
    pub count: SerialCount,
    pub units: Vec<SerialCountUnit>,
    /// What is expected is left out.
    pub blind: bool,
}

/// A page of serial counts (OpenAPI schema `SerialCountPage`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SerialCountPage {
    pub items: Vec<SerialCount>,
    pub total: i64,
}

/// Query parameters of `GET /api/v1/inventory/serial-counts`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ListSerialCountsParams {
    /// `counting | posted | cancelled`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// Part of the count number, or of the warehouse or location code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub q: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<i64>,
}

/// Starts a serial count (OpenAPI schema `SerialCountInput`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SerialCountInput {
    pub location_id: Uuid,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub product_id: Option<Uuid>,
    #[serde(default)]
    pub note: String,
}

/// A unit that was scanned (OpenAPI schema `SerialScan`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SerialScan {
    pub serial_unit_id: Uuid,
}

/// What is done about a missing unit (OpenAPI schema `MissingUnit`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MissingUnit {
    pub serial_unit_id: Uuid,
    /// `scrap | move | keep`
    pub action: String,
    /// Where the unit is, for `move`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub location_id: Option<Uuid>,
}

/// What is approved; it names every unit that is missing or found (OpenAPI schema
/// `SerialCountPosting`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SerialCountPosting {
    pub missing: Vec<MissingUnit>,
    /// Units that are put at the location of the count.
    pub found: Vec<Uuid>,
}

/// What one customer received (OpenAPI schema `ReceivedGoods`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReceivedGoods {
    pub product_code: String,
    pub product_name: String,
    /// `lot | serial`
    pub kind: String,
    /// The lot or serial number.
    pub number: String,
    pub quantity: Decimal,
    pub unit: String,
    /// `delivery_note | sales_order`
    #[serde(default)]
    pub document_type: Option<String>,
    /// The delivery note or order, when there is one that the user may see.
    #[serde(default)]
    pub document_number: Option<String>,
    #[serde(default)]
    pub shipped_at: Option<DateTime<Utc>>,
}

/// Goods that are called back (OpenAPI schema `Recall`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Recall {
    pub id: Uuid,
    pub number: String,
    #[serde(default)]
    pub lot_id: Option<Uuid>,
    #[serde(default)]
    pub serial_unit_id: Option<Uuid>,
    pub product_id: Uuid,
    pub product_code: String,
    pub product_name: String,
    /// The lot or serial number.
    pub item_number: String,
    /// The quality of the lot, or the status of the unit.
    pub item_status: String,
    pub reason: String,
    /// `open | closed`
    pub status: String,
    pub created_by_name: String,
    pub created_at: DateTime<Utc>,
    #[serde(default)]
    pub closed_by_name: Option<String>,
    #[serde(default)]
    pub closed_at: Option<DateTime<Utc>>,
    pub customer_count: i64,
    /// Customers who were dealt with.
    pub handled_count: i64,
}

/// A page of recalls (OpenAPI schema `RecallPage`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecallPage {
    pub items: Vec<Recall>,
    pub total: i64,
}

/// A customer of a recall (OpenAPI schema `RecallCustomer`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecallCustomer {
    pub customer_id: Uuid,
    pub customer_name: String,
    /// Found by the trace; otherwise added by hand.
    pub from_trace: bool,
    pub goods: Vec<ReceivedGoods>,
    pub note: String,
    #[serde(default)]
    pub handled_by_name: Option<String>,
    #[serde(default)]
    pub handled_at: Option<DateTime<Utc>>,
    /// The last mail about this recall: `queued | sent | failed`. Empty when there was none.
    #[serde(default)]
    pub mail: Option<String>,
    #[serde(default)]
    pub mail_error: Option<String>,
    #[serde(default)]
    pub mailed_at: Option<DateTime<Utc>>,
}

/// A recall with its customers (OpenAPI schema `RecallDetail`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecallDetail {
    pub recall: Recall,
    pub customers: Vec<RecallCustomer>,
    /// Customers the trace finds now who are not on the list yet.
    pub new_customers: i64,
    /// Goods went into products without lots or serial numbers, so somebody may be missing.
    pub open_ends: bool,
    /// How often the goods went out without a customer being named.
    pub issues_without_customer: i64,
    /// There were more lots and units than can be followed.
    pub truncated: bool,
}

/// Query parameters of `GET /api/v1/inventory/recalls`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ListRecallsParams {
    /// `open | closed`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// Part of the recall, lot or serial number, or of the product code or name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub q: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<i64>,
}

/// Starts a recall of one lot or one serial unit (OpenAPI schema `RecallInput`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecallInput {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lot_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub serial_unit_id: Option<Uuid>,
    pub reason: String,
}

/// A customer the trace could not find (OpenAPI schema `RecallCustomerInput`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecallCustomerInput {
    pub customer_id: Uuid,
    #[serde(default)]
    pub note: String,
}

/// What was agreed with a customer (OpenAPI schema `RecallCustomerUpdate`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecallCustomerUpdate {
    /// Dealt with: gets no more mail about this recall.
    pub handled: bool,
    #[serde(default)]
    pub note: String,
}

/// Closes a recall or opens it again (OpenAPI schema `RecallStatusInput`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecallStatusInput {
    /// `open | closed`
    pub status: String,
}

/// A product or a supplier whose new lots start in quarantine (OpenAPI schema `QuarantineRule`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuarantineRule {
    pub id: Uuid,
    #[serde(default)]
    pub product_id: Option<Uuid>,
    #[serde(default)]
    pub product_code: Option<String>,
    #[serde(default)]
    pub product_name: Option<String>,
    #[serde(default)]
    pub supplier_id: Option<Uuid>,
    #[serde(default)]
    pub supplier_name: Option<String>,
}

/// Request payload for `POST /api/v1/inventory/quarantine-rules` (OpenAPI schema
/// `QuarantineRuleInput`): either a product with lots or a supplier.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuarantineRuleInput {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub product_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub supplier_id: Option<Uuid>,
}

/// Request payload for `PUT /api/v1/inventory/lots/{id}` (OpenAPI schema `LotInput`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LotInput {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expiry_date: Option<NaiveDate>,
    #[serde(default)]
    pub notes: String,
}

/// Query parameters for `GET /api/v1/inventory/lots`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct ListLotsParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub in_stock: Option<bool>,
}

/// Stock of one product at one location and optional lot (OpenAPI schema `StockRow`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StockRow {
    pub product_id: Uuid,
    pub product_code: String,
    pub product_name: String,
    pub unit: String,
    pub tracking: String,
    pub warehouse_id: Uuid,
    pub warehouse_kind: String,
    pub location_id: Uuid,
    pub location: String,
    #[serde(default)]
    pub lot_id: Option<Uuid>,
    #[serde(default)]
    pub lot_number: Option<String>,
    #[serde(default)]
    pub expiry_date: Option<NaiveDate>,
    /// `available` | `quarantine` | `blocked`; empty without a lot.
    #[serde(default)]
    pub lot_status: Option<String>,
    pub on_hand: Decimal,
    pub reserved: Decimal,
    pub available: Decimal,
}

/// Paginated response from `GET /api/v1/inventory/stock` (OpenAPI schema `StockRowPage`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StockRowPage {
    pub items: Vec<StockRow>,
    pub total: i64,
}

/// Query parameters for `GET /api/v1/inventory/stock`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct ListStockParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub warehouse_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lot_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub q: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_zero: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<i64>,
}

/// Aggregate stock of one product across warehouses (OpenAPI schema `ProductStock`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProductStock {
    pub product_id: Uuid,
    pub code: String,
    pub name: String,
    pub unit: String,
    pub tracking: String,
    #[serde(default)]
    pub barcodes: Vec<String>,
    #[serde(default)]
    pub lead_time_days: Option<i32>,
    #[serde(default)]
    pub reorder_min: Option<Decimal>,
    #[serde(default)]
    pub reorder_max: Option<Decimal>,
    pub on_hand: Decimal,
    pub in_vans: Decimal,
    #[serde(default)]
    pub in_transit: Decimal,
    pub reserved: Decimal,
    pub available: Decimal,
    pub below_reorder: bool,
}

/// Paginated response from `GET /api/v1/inventory/stock/products`
/// (OpenAPI schema `ProductStockPage`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProductStockPage {
    pub items: Vec<ProductStock>,
    pub total: i64,
}

/// Query parameters for `GET /api/v1/inventory/stock/products`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct ListProductStockParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub warehouse_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub q: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub in_stock: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub below_reorder: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<i64>,
}

/// One row in the stock move ledger (OpenAPI schema `StockMove`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StockMove {
    pub id: Uuid,
    pub seq: i64,
    pub product_id: Uuid,
    pub product_code: String,
    pub product_name: String,
    pub unit: String,
    #[serde(default)]
    pub entered_quantity: Option<Decimal>,
    #[serde(default)]
    pub entered_uom: Option<String>,
    pub quantity: Decimal,
    pub from_location_id: Uuid,
    pub from_location: String,
    pub to_location_id: Uuid,
    pub to_location: String,
    /// `receipt | issue | transfer | adjustment`
    pub kind: String,
    pub reason: String,
    #[serde(default)]
    pub reference_type: Option<String>,
    #[serde(default)]
    pub reference_id: Option<Uuid>,
    #[serde(default)]
    pub lot_id: Option<Uuid>,
    #[serde(default)]
    pub lot_number: Option<String>,
    #[serde(default)]
    pub serial_unit_id: Option<Uuid>,
    #[serde(default)]
    pub serial_number: Option<String>,
    #[serde(default)]
    pub unit_cost: Option<Decimal>,
    #[serde(default)]
    pub currency: Option<String>,
    #[serde(default)]
    pub exchange_rate: Option<Decimal>,
    #[serde(default)]
    pub value: Option<Decimal>,
    pub note: String,
    pub occurred_at: DateTime<Utc>,
    pub created_by_name: String,
    #[serde(default)]
    pub reversed_of: Option<Uuid>,
    #[serde(default)]
    pub reversed_by: Option<Uuid>,
    pub created_at: DateTime<Utc>,
}

/// Paginated response from `GET /api/v1/inventory/moves` (OpenAPI schema `MovePage`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MovePage {
    pub items: Vec<StockMove>,
    pub total: i64,
}

/// Query parameters for `GET /api/v1/inventory/moves`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct ListMovesParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lot_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub serial_unit_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reference_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reference_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<i64>,
}

/// Request payload for `POST /api/v1/inventory/receipts` (OpenAPI schema `ReceiptInput`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReceiptInput {
    pub id: Uuid,
    pub product_id: Uuid,
    pub location_id: Uuid,
    pub quantity: Decimal,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub uom: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lot_number: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expiry_date: Option<NaiveDate>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub serial_unit_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub serial_number: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit_cost: Option<Decimal>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    #[serde(default)]
    pub note: String,
}

/// Request payload for `POST /api/v1/inventory/issues` (OpenAPI schema `IssueInput`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IssueInput {
    pub id: Uuid,
    pub product_id: Uuid,
    pub location_id: Uuid,
    pub quantity: Decimal,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub uom: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lot_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub serial_unit_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub consume_reservation_line: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub customer_id: Option<Uuid>,
    #[serde(default)]
    pub note: String,
}

/// Request payload for `POST /api/v1/inventory/transfers` (OpenAPI schema `TransferInput`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TransferInput {
    pub id: Uuid,
    pub product_id: Uuid,
    pub from_location_id: Uuid,
    pub to_location_id: Uuid,
    pub quantity: Decimal,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub uom: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lot_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub serial_unit_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    #[serde(default)]
    pub note: String,
}

/// Request payload for `POST /api/v1/inventory/adjustments` (OpenAPI schema `AdjustmentInput`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AdjustmentInput {
    pub id: Uuid,
    pub product_id: Uuid,
    pub location_id: Uuid,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lot_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lot_number: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expiry_date: Option<NaiveDate>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub new_quantity: Option<Decimal>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub delta: Option<Decimal>,
    pub note: String,
}

/// Request payload for `POST /api/v1/inventory/moves/{id}/reverse`
/// (OpenAPI schema `ReverseInput`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReverseInput {
    pub id: Uuid,
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub force: bool,
}

/// Cycle count header (OpenAPI schema `Count`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Count {
    pub id: Uuid,
    pub number: String,
    pub warehouse_id: Uuid,
    pub warehouse_code: String,
    #[serde(default)]
    pub location_id: Option<Uuid>,
    #[serde(default)]
    pub location_code: Option<String>,
    #[serde(default)]
    pub product_id: Option<Uuid>,
    /// `counting | posted | cancelled`
    pub status: String,
    pub note: String,
    /// Made by the count plan of the warehouse.
    #[serde(default)]
    pub planned: bool,
    pub created_by_name: String,
    pub created_at: DateTime<Utc>,
    #[serde(default)]
    pub closed_at: Option<DateTime<Utc>>,
    pub line_count: i64,
    pub counted_count: i64,
    /// Lines that still have to be counted a second time.
    #[serde(default)]
    pub recount_count: i64,
}

/// Paginated response from `GET /api/v1/inventory/counts` (OpenAPI schema `CountPage`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CountPage {
    pub items: Vec<Count>,
    pub total: i64,
}

/// Query parameters for `GET /api/v1/inventory/counts`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct ListCountsParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub warehouse_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub q: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<i64>,
}

/// One line inside [`CountDetail`] (OpenAPI schema `CountLine`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CountLine {
    pub id: Uuid,
    pub product_id: Uuid,
    pub product_code: String,
    pub product_name: String,
    pub unit: String,
    pub location_id: Uuid,
    pub location: String,
    #[serde(default)]
    pub lot_id: Option<Uuid>,
    #[serde(default)]
    pub lot_number: Option<String>,
    /// Left out while the count is open, except for inventory administrators.
    #[serde(default)]
    pub expected_quantity: Option<Decimal>,
    #[serde(default)]
    pub counted_quantity: Option<Decimal>,
    /// Counted a second time because the difference was too large.
    #[serde(default)]
    pub recount: bool,
    /// Goes up each time the line has to be counted again; sent back with the quantity.
    #[serde(default)]
    pub round: i32,
    #[serde(default)]
    pub first_quantity: Option<Decimal>,
    /// What posting corrects.
    #[serde(default)]
    pub difference: Option<Decimal>,
    #[serde(default)]
    pub difference_to_expected: Option<Decimal>,
    #[serde(default)]
    pub quantity_at_post: Option<Decimal>,
    #[serde(default)]
    pub adjustment_move_id: Option<Uuid>,
}

/// Detailed cycle count with lines (OpenAPI schema `CountDetail`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CountDetail {
    pub count: Count,
    pub lines: Vec<CountLine>,
    pub moved_during_count: i64,
    /// What is expected is left out for this user.
    #[serde(default)]
    pub blind: bool,
}

/// What a class of a [`CountPlan`] holds and how far its counting is (OpenAPI schema `CountPlanClass`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CountPlanClass {
    /// `A | B | C`
    pub class: String,
    pub products: i64,
    /// Products at a location with stock, as far as they are counted.
    pub places: i64,
    /// Of those, never counted or too long ago, and not in an open count.
    pub due: i64,
    /// How many are put in a count each working day.
    pub per_day: i64,
    /// Value of what was used, in the company currency. Only with `inventory.cost`.
    #[serde(default)]
    pub value: Option<Decimal>,
}

/// The planned cycle counts of a warehouse (OpenAPI schema `CountPlan`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CountPlan {
    pub warehouse_id: Uuid,
    /// False when nothing was set up yet: the settings are then the usual ones.
    pub configured: bool,
    pub active: bool,
    pub period_months: i32,
    pub a_share: Decimal,
    pub b_share: Decimal,
    pub a_days: i32,
    pub b_days: i32,
    pub c_days: i32,
    pub classes: Vec<CountPlanClass>,
    #[serde(default)]
    pub classified_on: Option<NaiveDate>,
    /// Percentage of the value from before average costing.
    pub older_share: Decimal,
    /// Products with use that has no known cost, and no class set by hand.
    pub unknown_products: i64,
    /// No other planned count is made until this one is posted or cancelled.
    #[serde(default)]
    pub open_count_id: Option<Uuid>,
    #[serde(default)]
    pub open_count_number: Option<String>,
    #[serde(default)]
    pub tolerance_percent: Option<Decimal>,
    #[serde(default)]
    pub tolerance_value: Option<Decimal>,
    #[serde(default)]
    pub updated_at: Option<DateTime<Utc>>,
}

/// Request payload for `PUT /api/v1/inventory/count-plans/{warehouse_id}`
/// (OpenAPI schema `CountPlanInput`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CountPlanInput {
    pub active: bool,
    pub period_months: i32,
    pub a_share: Decimal,
    pub b_share: Decimal,
    pub a_days: i32,
    pub b_days: i32,
    pub c_days: i32,
    /// `None`: not looked at.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tolerance_percent: Option<Decimal>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tolerance_value: Option<Decimal>,
}

/// A product with its class in a warehouse (OpenAPI schema `CountClass`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CountClass {
    pub product_id: Uuid,
    pub product_code: String,
    pub product_name: String,
    pub unit: String,
    /// The class that is used: the one set by hand, else the computed one.
    pub class: String,
    pub computed_class: String,
    #[serde(default)]
    pub fixed_class: Option<String>,
    /// Value of what was used, in the company currency. Only with `inventory.cost`.
    #[serde(default)]
    pub value: Option<Decimal>,
    /// The part of `value` from before average costing. Only with `inventory.cost`.
    #[serde(default)]
    pub older_value: Option<Decimal>,
    /// Used without a known cost; not in `value`.
    pub unknown_quantity: Decimal,
}

/// Paginated response from `GET /api/v1/inventory/count-plans/{warehouse_id}/products`
/// (OpenAPI schema `CountClassPage`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CountClassPage {
    pub items: Vec<CountClass>,
    pub total: i64,
}

/// Query parameters for `GET /api/v1/inventory/count-plans/{warehouse_id}/products`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct ListCountClassesParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub class: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unknown_cost: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub q: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<i64>,
}

/// Request payload for `PUT /api/v1/inventory/count-plans/{warehouse_id}/products/{product_id}`
/// (OpenAPI schema `CountClassInput`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CountClassInput {
    /// `A | B | C`; `None` goes back to the computed class.
    pub class: Option<String>,
}

/// Query parameters for `GET /api/v1/inventory/count-accuracy`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct CountAccuracyParams {
    /// One warehouse; `None`: all of them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub warehouse_id: Option<Uuid>,
    /// First day the counts were posted; `None`: twelve months back.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<NaiveDate>,
    /// Last day; `None`: today.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<NaiveDate>,
}

/// Counted lines and how many of them were right (OpenAPI schema `AccuracyFigures`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccuracyFigures {
    pub counted: i64,
    /// Exactly what the system had.
    pub correct: i64,
    /// Counted a second time because the difference was too large.
    pub recounted: i64,
    /// Value of what was found more than the system had. Only with `inventory.cost`.
    #[serde(default)]
    pub surplus: Option<Decimal>,
    /// Value of what was missing. Only with `inventory.cost`.
    #[serde(default)]
    pub shortage: Option<Decimal>,
}

/// The figures of a class or a month (OpenAPI schema `AccuracyGroup`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccuracyGroup {
    /// A class (`A`, `B` or `C`) or a month (`2027-03`).
    pub name: String,
    pub figures: AccuracyFigures,
}

/// The figures of a product (OpenAPI schema `AccuracyProduct`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccuracyProduct {
    pub product_id: Uuid,
    pub product_code: String,
    pub product_name: String,
    pub figures: AccuracyFigures,
}

/// How accurate the stock was, by the counts posted in a period (OpenAPI schema `CountAccuracy`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CountAccuracy {
    pub from: NaiveDate,
    pub to: NaiveDate,
    pub total: AccuracyFigures,
    /// By the class the products have now. Without a count plan products have none.
    pub classes: Vec<AccuracyGroup>,
    /// Oldest first.
    pub months: Vec<AccuracyGroup>,
    /// With the most value of differences, or without `inventory.cost` the most wrong lines.
    pub products: Vec<AccuracyProduct>,
}

/// Request payload for `POST /api/v1/inventory/counts` (OpenAPI schema `CountInput`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CountInput {
    pub warehouse_id: Uuid,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub location_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub product_id: Option<Uuid>,
    #[serde(default)]
    pub note: String,
}

/// Entry inside [`CountEntries`] (OpenAPI schema `CountEntry`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CountEntry {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub product_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub location_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lot_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lot_number: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expiry_date: Option<NaiveDate>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub counted_quantity: Option<Decimal>,
    /// The round of the line as it was shown; the first when left out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub round: Option<i32>,
}

/// Request payload for `PUT /api/v1/inventory/counts/{id}/lines` (OpenAPI schema `CountEntries`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CountEntries {
    pub entries: Vec<CountEntry>,
}

/// Reservation allocation by location and optional lot (OpenAPI schema `Allocation`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Allocation {
    pub id: Uuid,
    pub location_id: Uuid,
    pub location: String,
    #[serde(default)]
    pub lot_id: Option<Uuid>,
    #[serde(default)]
    pub lot_number: Option<String>,
    pub quantity: Decimal,
    pub created_at: DateTime<Utc>,
}

/// Sales order line reservation summary (OpenAPI schema `LineReservation`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LineReservation {
    pub order_line_id: Uuid,
    pub product_id: Uuid,
    pub product_code: String,
    pub ordered: Decimal,
    pub consumed: Decimal,
    pub reserved: Decimal,
    pub allocations: Vec<Allocation>,
}

/// Request payload for `PUT /api/v1/inventory/order-lines/{id}/reservation`
/// (OpenAPI schema `ReserveInput`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReserveInput {
    pub quantity: Decimal,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub warehouse_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub location_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lot_id: Option<Uuid>,
}

/// Active stock reservation row returned by `GET /api/v1/inventory/reservations`
/// (OpenAPI schema `ReservationRow`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReservationRow {
    pub id: Uuid,
    pub reference_type: String,
    pub reference_id: Uuid,
    #[serde(default)]
    pub order_id: Option<Uuid>,
    #[serde(default)]
    pub order_number: Option<String>,
    #[serde(default)]
    pub order_line_id: Option<Uuid>,
    #[serde(default)]
    pub position: Option<i32>,
    #[serde(default)]
    pub customer_name: Option<String>,
    pub product_id: Uuid,
    pub product_code: String,
    pub location: String,
    #[serde(default)]
    pub lot_number: Option<String>,
    pub quantity: Decimal,
    pub consumed_quantity: Decimal,
    pub created_at: DateTime<Utc>,
}

/// Query parameters for `GET /api/v1/inventory/reservations`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct ListReservationsParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<i64>,
}

/// Available-to-promise breakdown for one sales order line (OpenAPI schema `LineAvailability`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LineAvailability {
    pub order_line_id: Uuid,
    pub position: i32,
    #[serde(default)]
    pub product_id: Option<Uuid>,
    pub product_code: String,
    pub description: String,
    pub unit: String,
    pub ordered: Decimal,
    pub ordered_stock: Decimal,
    pub consumed: Decimal,
    pub reserved: Decimal,
    pub on_hand: Decimal,
    pub reserved_total: Decimal,
    pub expired: Decimal,
    /// Of `on_hand`, in quarantine.
    #[serde(default)]
    pub quarantined: Decimal,
    pub available: Decimal,
    pub shortfall: Decimal,
    /// `reserved | available | partial | short | not_stocked`
    pub state: String,
}

/// Available-to-promise summary for a sales order (OpenAPI schema `OrderAvailability`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OrderAvailability {
    pub order_id: Uuid,
    pub order_number: String,
    pub order_status: String,
    pub reservable: bool,
    pub lines: Vec<LineAvailability>,
}

/// Mismatch between ledger moves and stock balances (OpenAPI schema `BalanceDifference`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BalanceDifference {
    pub product_id: Uuid,
    pub location_id: Uuid,
    #[serde(default)]
    pub lot_id: Option<Uuid>,
    pub ledger_quantity: Decimal,
    pub balance_quantity: Decimal,
}

/// A product whose cost projection differs from the moves and cost adjustments (OpenAPI schema
/// `CostDifference`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CostDifference {
    pub product_id: Uuid,
    pub ledger_quantity: Decimal,
    pub ledger_value: Decimal,
    pub cost_quantity: Decimal,
    pub cost_value: Decimal,
}

/// Result of `GET /api/v1/inventory/integrity` (OpenAPI schema `Integrity`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Integrity {
    pub ok: bool,
    pub differences: Vec<BalanceDifference>,
    #[serde(default)]
    pub cost_differences: Vec<CostDifference>,
}

/// Result of `POST /api/v1/inventory/balances/rebuild` (OpenAPI schema `Rebuilt`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rebuilt {
    pub balance_rows: i64,
    #[serde(default)]
    pub cost_rows: i64,
}

/// Goods that stand in receiving, with where they go (OpenAPI schema `PutAwayLine`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PutAwayLine {
    pub location_id: Uuid,
    /// `WAREHOUSE/LOCATION`
    pub location: String,
    pub product_id: Uuid,
    pub product_code: String,
    pub product_name: String,
    /// `none | serial | lot`
    pub tracking: String,
    pub unit: String,
    #[serde(default)]
    pub lot_id: Option<Uuid>,
    #[serde(default)]
    pub lot_number: Option<String>,
    /// `available | quarantine | blocked`; none without a lot.
    #[serde(default)]
    pub lot_status: Option<String>,
    /// On hand without what is reserved.
    pub quantity: Decimal,
    /// Reserved for orders: it stays there.
    pub reserved: Decimal,
    pub serial_units: Vec<PutAwayUnit>,
    /// Less than `quantity`, or nothing, when no rule names a place with room.
    pub proposals: Vec<PutAwayProposal>,
}

/// A unit with a serial number in a [`PutAwayLine`] (OpenAPI schema `PutAwayUnit`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PutAwayUnit {
    pub id: Uuid,
    pub serial_number: String,
}

/// A place for a [`PutAwayLine`] (OpenAPI schema `PutAwayProposal`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PutAwayProposal {
    pub location_id: Uuid,
    pub location: String,
    pub quantity: Decimal,
}

/// What is to be put away in a warehouse (OpenAPI schema `PutAwayList`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PutAwayList {
    pub warehouse_id: Uuid,
    pub has_receiving: bool,
    pub lines: Vec<PutAwayLine>,
}

/// Request payload for `POST /api/v1/inventory/put-away` (OpenAPI schema `PutAwayInput`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PutAwayInput {
    /// Chosen by the client; a retry with the same id changes nothing.
    pub id: Uuid,
    pub product_id: Uuid,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lot_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub serial_unit_id: Option<Uuid>,
    pub from_location_id: Uuid,
    pub to_location_id: Uuid,
    pub quantity: Decimal,
}

/// Where received goods go (OpenAPI schema `PutAwayRule`): for a product, a family or everything.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PutAwayRule {
    pub id: Uuid,
    pub warehouse_id: Uuid,
    #[serde(default)]
    pub product_id: Option<Uuid>,
    #[serde(default)]
    pub product_code: Option<String>,
    #[serde(default)]
    pub product_name: Option<String>,
    #[serde(default)]
    pub family_id: Option<Uuid>,
    #[serde(default)]
    pub family_name: Option<String>,
    #[serde(default)]
    pub location_id: Option<Uuid>,
    /// `WAREHOUSE/LOCATION`
    #[serde(default)]
    pub location: Option<String>,
    #[serde(default)]
    pub zone: Option<String>,
    pub position: i32,
}

/// Request payload for `POST /api/v1/inventory/put-away/rules` and
/// `PUT /api/v1/inventory/put-away/rules/{id}` (OpenAPI schema `PutAwayRuleInput`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PutAwayRuleInput {
    pub warehouse_id: Uuid,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub product_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub family_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub location_id: Option<Uuid>,
    /// Any storage or picking location of this zone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zone: Option<String>,
    /// The lowest comes first among rules for the same goods.
    #[serde(default)]
    pub position: i32,
}

/// A picking location that holds less of a product than its minimum
/// (OpenAPI schema `ReplenishmentLine`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReplenishmentLine {
    pub level_id: Uuid,
    pub product_id: Uuid,
    pub product_code: String,
    pub product_name: String,
    pub unit: String,
    /// `none | serial | lot`
    pub tracking: String,
    /// The picking location to fill.
    pub location_id: Uuid,
    pub location: String,
    pub on_hand: Decimal,
    pub min_quantity: Decimal,
    pub max_quantity: Decimal,
    /// What brings it to the maximum.
    pub quantity: Decimal,
    /// Less than `quantity`, or nothing, when storage does not have it or it does not fit.
    pub proposals: Vec<ReplenishmentProposal>,
    /// There is more in storage, but it does not fit in the location.
    pub no_room: bool,
}

/// Goods to take from one storage location (OpenAPI schema `ReplenishmentProposal`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReplenishmentProposal {
    pub location_id: Uuid,
    pub location: String,
    #[serde(default)]
    pub lot_id: Option<Uuid>,
    #[serde(default)]
    pub lot_number: Option<String>,
    #[serde(default)]
    pub expiry_date: Option<NaiveDate>,
    pub quantity: Decimal,
    /// The units that stand there, of a product with serial numbers; any of them will do.
    pub serial_units: Vec<ReplenishmentUnit>,
}

/// A unit with a serial number in a [`ReplenishmentProposal`] (OpenAPI schema `ReplenishmentUnit`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReplenishmentUnit {
    pub id: Uuid,
    pub serial_number: String,
}

/// The picking locations of a warehouse that need filling (OpenAPI schema `ReplenishmentList`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReplenishmentList {
    pub warehouse_id: Uuid,
    /// Whether any location of the warehouse has levels.
    pub has_levels: bool,
    pub lines: Vec<ReplenishmentLine>,
}

/// Request payload for `POST /api/v1/inventory/replenishment`
/// (OpenAPI schema `ReplenishmentInput`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReplenishmentInput {
    /// Chosen here; a retry with the same id changes nothing.
    pub id: Uuid,
    pub product_id: Uuid,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lot_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub serial_unit_id: Option<Uuid>,
    /// A storage location.
    pub from_location_id: Uuid,
    /// A picking location of the same warehouse.
    pub to_location_id: Uuid,
    /// In the stock unit; it may go over the maximum, but not over what fits.
    pub quantity: Decimal,
}

/// How much of a product a picking location should hold (OpenAPI schema `ReplenishmentLevel`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReplenishmentLevel {
    pub id: Uuid,
    pub warehouse_id: Uuid,
    pub location_id: Uuid,
    pub location: String,
    pub product_id: Uuid,
    pub product_code: String,
    pub product_name: String,
    pub unit: String,
    pub min_quantity: Decimal,
    pub max_quantity: Decimal,
}

/// One level per product and location (OpenAPI schema `ReplenishmentLevelInput`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReplenishmentLevelInput {
    /// A picking location.
    pub location_id: Uuid,
    pub product_id: Uuid,
    /// Below this the location is filled, in the stock unit of the product.
    pub min_quantity: Decimal,
    /// Up to this; at least the minimum.
    pub max_quantity: Decimal,
}

#[derive(Serialize)]
struct WarehouseQuery {
    warehouse_id: Uuid,
}

impl Client {
    /// Lists all warehouses and their locations (`GET /api/v1/inventory/warehouses`).
    pub async fn list_warehouses(&self) -> Result<Vec<Warehouse>, ApiError> {
        self.get_json("/api/v1/inventory/warehouses", &()).await
    }

    /// Creates a warehouse or service van (`POST /api/v1/inventory/warehouses`).
    pub async fn create_warehouse(&self, req: &WarehouseInput) -> Result<Warehouse, ApiError> {
        self.post_json("/api/v1/inventory/warehouses", req).await
    }

    /// Updates a warehouse or service van (`PUT /api/v1/inventory/warehouses/{id}`).
    pub async fn update_warehouse(
        &self,
        id: Uuid,
        req: &WarehouseInput,
    ) -> Result<Warehouse, ApiError> {
        self.put_json(&format!("/api/v1/inventory/warehouses/{id}"), req)
            .await
    }

    /// Creates a storage location (`POST /api/v1/inventory/locations`).
    pub async fn create_location(&self, req: &LocationInput) -> Result<Location, ApiError> {
        self.post_json("/api/v1/inventory/locations", req).await
    }

    /// Updates a storage location (`PUT /api/v1/inventory/locations/{id}`).
    pub async fn update_location(
        &self,
        id: Uuid,
        req: &LocationInput,
    ) -> Result<Location, ApiError> {
        self.put_json(&format!("/api/v1/inventory/locations/{id}"), req)
            .await
    }

    /// Lists what stands in receiving and where it goes (`GET /api/v1/inventory/put-away`).
    pub async fn put_away_list(&self, warehouse_id: Uuid) -> Result<PutAwayList, ApiError> {
        self.get_json(
            "/api/v1/inventory/put-away",
            &WarehouseQuery { warehouse_id },
        )
        .await
    }

    /// Books that goods were put away (`POST /api/v1/inventory/put-away`).
    pub async fn put_away(&self, req: &PutAwayInput) -> Result<StockMove, ApiError> {
        self.post_json("/api/v1/inventory/put-away", req).await
    }

    /// Lists the put-away rules of a warehouse (`GET /api/v1/inventory/put-away/rules`).
    pub async fn list_put_away_rules(
        &self,
        warehouse_id: Uuid,
    ) -> Result<Vec<PutAwayRule>, ApiError> {
        self.get_json(
            "/api/v1/inventory/put-away/rules",
            &WarehouseQuery { warehouse_id },
        )
        .await
    }

    /// Creates a put-away rule (`POST /api/v1/inventory/put-away/rules`).
    pub async fn create_put_away_rule(
        &self,
        req: &PutAwayRuleInput,
    ) -> Result<PutAwayRule, ApiError> {
        self.post_json("/api/v1/inventory/put-away/rules", req)
            .await
    }

    /// Changes a put-away rule (`PUT /api/v1/inventory/put-away/rules/{id}`).
    pub async fn update_put_away_rule(
        &self,
        id: Uuid,
        req: &PutAwayRuleInput,
    ) -> Result<PutAwayRule, ApiError> {
        self.put_json(&format!("/api/v1/inventory/put-away/rules/{id}"), req)
            .await
    }

    /// Deletes a put-away rule (`DELETE /api/v1/inventory/put-away/rules/{id}`).
    pub async fn delete_put_away_rule(&self, id: Uuid) -> Result<(), ApiError> {
        self.delete_empty(&format!("/api/v1/inventory/put-away/rules/{id}"))
            .await
    }

    /// Lists the picking locations that need filling (`GET /api/v1/inventory/replenishment`).
    pub async fn replenishment_list(
        &self,
        warehouse_id: Uuid,
    ) -> Result<ReplenishmentList, ApiError> {
        self.get_json(
            "/api/v1/inventory/replenishment",
            &WarehouseQuery { warehouse_id },
        )
        .await
    }

    /// Brings goods from storage to a picking location (`POST /api/v1/inventory/replenishment`).
    pub async fn replenish(&self, req: &ReplenishmentInput) -> Result<StockMove, ApiError> {
        self.post_json("/api/v1/inventory/replenishment", req).await
    }

    /// Lists the levels of a warehouse (`GET /api/v1/inventory/replenishment/levels`).
    pub async fn list_replenishment_levels(
        &self,
        warehouse_id: Uuid,
    ) -> Result<Vec<ReplenishmentLevel>, ApiError> {
        self.get_json(
            "/api/v1/inventory/replenishment/levels",
            &WarehouseQuery { warehouse_id },
        )
        .await
    }

    /// Creates a level (`POST /api/v1/inventory/replenishment/levels`).
    pub async fn create_replenishment_level(
        &self,
        req: &ReplenishmentLevelInput,
    ) -> Result<ReplenishmentLevel, ApiError> {
        self.post_json("/api/v1/inventory/replenishment/levels", req)
            .await
    }

    /// Changes a level (`PUT /api/v1/inventory/replenishment/levels/{id}`).
    pub async fn update_replenishment_level(
        &self,
        id: Uuid,
        req: &ReplenishmentLevelInput,
    ) -> Result<ReplenishmentLevel, ApiError> {
        self.put_json(&format!("/api/v1/inventory/replenishment/levels/{id}"), req)
            .await
    }

    /// Deletes a level (`DELETE /api/v1/inventory/replenishment/levels/{id}`).
    pub async fn delete_replenishment_level(&self, id: Uuid) -> Result<(), ApiError> {
        self.delete_empty(&format!("/api/v1/inventory/replenishment/levels/{id}"))
            .await
    }

    /// Lists all defined units of measure (`GET /api/v1/inventory/uoms`).
    pub async fn list_uoms(&self) -> Result<Vec<Uom>, ApiError> {
        self.get_json("/api/v1/inventory/uoms", &()).await
    }

    /// Creates a unit of measure (`POST /api/v1/inventory/uoms`).
    pub async fn create_uom(&self, req: &UomInput) -> Result<Uom, ApiError> {
        self.post_json("/api/v1/inventory/uoms", req).await
    }

    /// Lists alternate UoMs for a product (`GET /api/v1/inventory/products/{id}/uoms`).
    pub async fn get_product_uoms(&self, product_id: Uuid) -> Result<Vec<ProductUom>, ApiError> {
        self.get_json(
            &format!("/api/v1/inventory/products/{product_id}/uoms"),
            &(),
        )
        .await
    }

    /// Replaces alternate UoMs for a product (`PUT /api/v1/inventory/products/{id}/uoms`).
    pub async fn set_product_uoms(
        &self,
        product_id: Uuid,
        req: &ProductUomsInput,
    ) -> Result<Vec<ProductUom>, ApiError> {
        self.put_json(
            &format!("/api/v1/inventory/products/{product_id}/uoms"),
            req,
        )
        .await
    }

    /// Lists detailed stock balances per location/lot (`GET /api/v1/inventory/stock`).
    pub async fn list_stock(&self, params: &ListStockParams) -> Result<StockRowPage, ApiError> {
        self.get_json("/api/v1/inventory/stock", params).await
    }

    /// Lists aggregated stock balances per product (`GET /api/v1/inventory/stock/products`).
    pub async fn list_product_stock(
        &self,
        params: &ListProductStockParams,
    ) -> Result<ProductStockPage, ApiError> {
        self.get_json("/api/v1/inventory/stock/products", params)
            .await
    }

    /// Lists lots matching optional filters (`GET /api/v1/inventory/lots`).
    pub async fn list_lots(&self, params: &ListLotsParams) -> Result<Vec<Lot>, ApiError> {
        self.get_json("/api/v1/inventory/lots", params).await
    }

    /// Lists lots page by page, the newest first (`GET /api/v1/inventory/lots/page`).
    pub async fn page_lots(&self, params: &PageLotsParams) -> Result<LotPage, ApiError> {
        self.get_json("/api/v1/inventory/lots/page", params).await
    }

    /// A lot, and what was decided about it (`GET /api/v1/inventory/lots/{id}`).
    pub async fn get_lot(&self, id: Uuid) -> Result<LotDetail, ApiError> {
        self.get_json(&format!("/api/v1/inventory/lots/{id}"), &())
            .await
    }

    /// Where a lot came from, what it was used in and who received it
    /// (`GET /api/v1/inventory/lots/{id}/trace`).
    pub async fn trace_lot(&self, id: Uuid) -> Result<StockTrace, ApiError> {
        self.get_json(&format!("/api/v1/inventory/lots/{id}/trace"), &())
            .await
    }

    /// Where a serial unit came from, what it was built into and who received it
    /// (`GET /api/v1/inventory/serial-units/{id}/trace`).
    pub async fn trace_serial_unit(&self, id: Uuid) -> Result<StockTrace, ApiError> {
        self.get_json(&format!("/api/v1/inventory/serial-units/{id}/trace"), &())
            .await
    }

    /// Counts of units with a serial number, the newest first (`GET /api/v1/inventory/serial-counts`).
    pub async fn list_serial_counts(
        &self,
        params: &ListSerialCountsParams,
    ) -> Result<SerialCountPage, ApiError> {
        self.get_json("/api/v1/inventory/serial-counts", params)
            .await
    }

    /// A serial count with its units (`GET /api/v1/inventory/serial-counts/{id}`).
    pub async fn get_serial_count(&self, id: Uuid) -> Result<SerialCountDetail, ApiError> {
        self.get_json(&format!("/api/v1/inventory/serial-counts/{id}"), &())
            .await
    }

    /// Starts a count of the units at a location (`POST /api/v1/inventory/serial-counts`).
    pub async fn create_serial_count(
        &self,
        req: &SerialCountInput,
    ) -> Result<SerialCountDetail, ApiError> {
        self.post_json("/api/v1/inventory/serial-counts", req).await
    }

    /// Records that a unit is there; again is harmless (`POST /api/v1/inventory/serial-counts/{id}/units`).
    pub async fn scan_serial_unit(
        &self,
        id: Uuid,
        req: &SerialScan,
    ) -> Result<SerialCountUnit, ApiError> {
        self.post_json(&format!("/api/v1/inventory/serial-counts/{id}/units"), req)
            .await
    }

    /// Takes back a scan (`DELETE /api/v1/inventory/serial-counts/{id}/units/{unit_id}`).
    pub async fn unscan_serial_unit(
        &self,
        id: Uuid,
        unit: Uuid,
    ) -> Result<SerialCountDetail, ApiError> {
        self.delete_json(&format!(
            "/api/v1/inventory/serial-counts/{id}/units/{unit}"
        ))
        .await
    }

    /// Posts a serial count (`POST /api/v1/inventory/serial-counts/{id}/post`).
    pub async fn post_serial_count(
        &self,
        id: Uuid,
        req: &SerialCountPosting,
    ) -> Result<SerialCountDetail, ApiError> {
        self.post_json(&format!("/api/v1/inventory/serial-counts/{id}/post"), req)
            .await
    }

    /// Closes a serial count without changing stock (`POST /api/v1/inventory/serial-counts/{id}/cancel`).
    pub async fn cancel_serial_count(&self, id: Uuid) -> Result<SerialCountDetail, ApiError> {
        self.post_empty_json(&format!("/api/v1/inventory/serial-counts/{id}/cancel"))
            .await
    }

    /// Recalls, the newest first (`GET /api/v1/inventory/recalls`).
    pub async fn list_recalls(&self, params: &ListRecallsParams) -> Result<RecallPage, ApiError> {
        self.get_json("/api/v1/inventory/recalls", params).await
    }

    /// A recall with its customers (`GET /api/v1/inventory/recalls/{id}`).
    pub async fn get_recall(&self, id: Uuid) -> Result<RecallDetail, ApiError> {
        self.get_json(&format!("/api/v1/inventory/recalls/{id}"), &())
            .await
    }

    /// Starts a recall with the customers its trace finds (`POST /api/v1/inventory/recalls`).
    pub async fn create_recall(&self, req: &RecallInput) -> Result<RecallDetail, ApiError> {
        self.post_json("/api/v1/inventory/recalls", req).await
    }

    /// Adds the customers who received some since (`POST /api/v1/inventory/recalls/{id}/refresh`).
    pub async fn refresh_recall(&self, id: Uuid) -> Result<RecallDetail, ApiError> {
        self.post_empty_json(&format!("/api/v1/inventory/recalls/{id}/refresh"))
            .await
    }

    /// Adds a customer the trace could not find
    /// (`POST /api/v1/inventory/recalls/{id}/customers`).
    pub async fn add_recall_customer(
        &self,
        id: Uuid,
        req: &RecallCustomerInput,
    ) -> Result<RecallDetail, ApiError> {
        self.post_json(&format!("/api/v1/inventory/recalls/{id}/customers"), req)
            .await
    }

    /// Notes what was agreed with a customer
    /// (`PUT /api/v1/inventory/recalls/{id}/customers/{customer_id}`).
    pub async fn update_recall_customer(
        &self,
        id: Uuid,
        customer: Uuid,
        req: &RecallCustomerUpdate,
    ) -> Result<RecallDetail, ApiError> {
        let path = format!("/api/v1/inventory/recalls/{id}/customers/{customer}");
        self.put_json(&path, req).await
    }

    /// Closes a recall or opens it again (`PUT /api/v1/inventory/recalls/{id}/status`).
    pub async fn set_recall_status(
        &self,
        id: Uuid,
        req: &RecallStatusInput,
    ) -> Result<RecallDetail, ApiError> {
        self.put_json(&format!("/api/v1/inventory/recalls/{id}/status"), req)
            .await
    }

    /// Puts a lot in quarantine, blocks it or releases it
    /// (`PUT /api/v1/inventory/lots/{id}/status`).
    pub async fn set_lot_status(
        &self,
        id: Uuid,
        req: &LotStatusInput,
    ) -> Result<LotDetail, ApiError> {
        self.put_json(&format!("/api/v1/inventory/lots/{id}/status"), req)
            .await
    }

    /// Which new lots start in quarantine (`GET /api/v1/inventory/quarantine-rules`).
    pub async fn list_quarantine_rules(&self) -> Result<Vec<QuarantineRule>, ApiError> {
        self.get_json("/api/v1/inventory/quarantine-rules", &())
            .await
    }

    /// Adds a rule for a product or a supplier (`POST /api/v1/inventory/quarantine-rules`).
    pub async fn create_quarantine_rule(
        &self,
        req: &QuarantineRuleInput,
    ) -> Result<QuarantineRule, ApiError> {
        self.post_json("/api/v1/inventory/quarantine-rules", req)
            .await
    }

    /// Deletes a rule (`DELETE /api/v1/inventory/quarantine-rules/{id}`).
    pub async fn delete_quarantine_rule(&self, id: Uuid) -> Result<(), ApiError> {
        self.delete_empty(&format!("/api/v1/inventory/quarantine-rules/{id}"))
            .await
    }

    /// Updates lot expiry date and notes (`PUT /api/v1/inventory/lots/{id}`).
    pub async fn update_lot(&self, id: Uuid, req: &LotInput) -> Result<Lot, ApiError> {
        self.put_json(&format!("/api/v1/inventory/lots/{id}"), req)
            .await
    }

    /// Lists stock ledger moves (`GET /api/v1/inventory/moves`).
    pub async fn list_moves(&self, params: &ListMovesParams) -> Result<MovePage, ApiError> {
        self.get_json("/api/v1/inventory/moves", params).await
    }

    /// Fetches a single stock move (`GET /api/v1/inventory/moves/{id}`).
    pub async fn get_move(&self, id: Uuid) -> Result<StockMove, ApiError> {
        self.get_json(&format!("/api/v1/inventory/moves/{id}"), &())
            .await
    }

    /// Books a stock receipt (`POST /api/v1/inventory/receipts`).
    pub async fn receive_stock(&self, req: &ReceiptInput) -> Result<StockMove, ApiError> {
        self.post_json("/api/v1/inventory/receipts", req).await
    }

    /// Books a stock issue (`POST /api/v1/inventory/issues`).
    pub async fn issue_stock(&self, req: &IssueInput) -> Result<StockMove, ApiError> {
        self.post_json("/api/v1/inventory/issues", req).await
    }

    /// Books a stock transfer between locations (`POST /api/v1/inventory/transfers`).
    pub async fn transfer_stock(&self, req: &TransferInput) -> Result<StockMove, ApiError> {
        self.post_json("/api/v1/inventory/transfers", req).await
    }

    /// Books an inventory adjustment (`POST /api/v1/inventory/adjustments`).
    pub async fn adjust_stock(&self, req: &AdjustmentInput) -> Result<StockMove, ApiError> {
        self.post_json("/api/v1/inventory/adjustments", req).await
    }

    /// Reverses an existing stock move (`POST /api/v1/inventory/moves/{id}/reverse`).
    pub async fn reverse_move(&self, id: Uuid, req: &ReverseInput) -> Result<StockMove, ApiError> {
        self.post_json(&format!("/api/v1/inventory/moves/{id}/reverse"), req)
            .await
    }

    /// How each class is counted in a warehouse, and how far that is
    /// (`GET /api/v1/inventory/count-plans/{warehouse_id}`).
    pub async fn get_count_plan(&self, warehouse_id: Uuid) -> Result<CountPlan, ApiError> {
        self.get_json(
            &format!("/api/v1/inventory/count-plans/{warehouse_id}"),
            &(),
        )
        .await
    }

    /// Sets the plan of a warehouse and works out its classes
    /// (`PUT /api/v1/inventory/count-plans/{warehouse_id}`).
    pub async fn set_count_plan(
        &self,
        warehouse_id: Uuid,
        req: &CountPlanInput,
    ) -> Result<CountPlan, ApiError> {
        self.put_json(
            &format!("/api/v1/inventory/count-plans/{warehouse_id}"),
            req,
        )
        .await
    }

    /// Makes the next planned count now
    /// (`POST /api/v1/inventory/count-plans/{warehouse_id}/counts`).
    pub async fn plan_count_now(&self, warehouse_id: Uuid) -> Result<CountDetail, ApiError> {
        self.post_empty_json(&format!(
            "/api/v1/inventory/count-plans/{warehouse_id}/counts"
        ))
        .await
    }

    /// Lists the products of a warehouse with their class
    /// (`GET /api/v1/inventory/count-plans/{warehouse_id}/products`).
    pub async fn list_count_classes(
        &self,
        warehouse_id: Uuid,
        params: &ListCountClassesParams,
    ) -> Result<CountClassPage, ApiError> {
        self.get_json(
            &format!("/api/v1/inventory/count-plans/{warehouse_id}/products"),
            params,
        )
        .await
    }

    /// Sets the class of a product by hand, or gives it back its computed class
    /// (`PUT /api/v1/inventory/count-plans/{warehouse_id}/products/{product_id}`).
    pub async fn set_count_class(
        &self,
        warehouse_id: Uuid,
        product_id: Uuid,
        req: &CountClassInput,
    ) -> Result<(), ApiError> {
        self.put_json_empty(
            &format!("/api/v1/inventory/count-plans/{warehouse_id}/products/{product_id}"),
            req,
        )
        .await
    }

    /// How accurate the stock was, by the counts posted in a period
    /// (`GET /api/v1/inventory/count-accuracy`).
    pub async fn count_accuracy(
        &self,
        params: &CountAccuracyParams,
    ) -> Result<CountAccuracy, ApiError> {
        self.get_json("/api/v1/inventory/count-accuracy", params)
            .await
    }

    /// Lists cycle counts (`GET /api/v1/inventory/counts`).
    pub async fn list_counts(&self, params: &ListCountsParams) -> Result<CountPage, ApiError> {
        self.get_json("/api/v1/inventory/counts", params).await
    }

    /// Starts a new cycle count (`POST /api/v1/inventory/counts`).
    pub async fn create_count(&self, req: &CountInput) -> Result<CountDetail, ApiError> {
        self.post_json("/api/v1/inventory/counts", req).await
    }

    /// Fetches a cycle count with lines (`GET /api/v1/inventory/counts/{id}`).
    pub async fn get_count(&self, id: Uuid) -> Result<CountDetail, ApiError> {
        self.get_json(&format!("/api/v1/inventory/counts/{id}"), &())
            .await
    }

    /// Saves counted quantities on an open cycle count (`PUT /api/v1/inventory/counts/{id}/lines`).
    pub async fn enter_counts(
        &self,
        id: Uuid,
        req: &CountEntries,
    ) -> Result<CountDetail, ApiError> {
        self.put_json(&format!("/api/v1/inventory/counts/{id}/lines"), req)
            .await
    }

    /// Marks lines with too large a difference to be counted again (`POST /api/v1/inventory/counts/{id}/check`).
    pub async fn check_count(&self, id: Uuid) -> Result<CountDetail, ApiError> {
        self.post_empty_json(&format!("/api/v1/inventory/counts/{id}/check"))
            .await
    }

    /// Posts adjustments and closes a cycle count (`POST /api/v1/inventory/counts/{id}/post`).
    pub async fn post_count(&self, id: Uuid) -> Result<CountDetail, ApiError> {
        self.post_empty_json(&format!("/api/v1/inventory/counts/{id}/post"))
            .await
    }

    /// Cancels an open cycle count (`POST /api/v1/inventory/counts/{id}/cancel`).
    pub async fn cancel_count(&self, id: Uuid) -> Result<CountDetail, ApiError> {
        self.post_empty_json(&format!("/api/v1/inventory/counts/{id}/cancel"))
            .await
    }

    /// Lists stock reservations (`GET /api/v1/inventory/reservations`).
    pub async fn list_reservations(
        &self,
        params: &ListReservationsParams,
    ) -> Result<Vec<ReservationRow>, ApiError> {
        self.get_json("/api/v1/inventory/reservations", params)
            .await
    }

    /// Fetches reservation details for an order line
    /// (`GET /api/v1/inventory/order-lines/{id}/reservation`).
    pub async fn get_order_line_reservation(
        &self,
        order_line_id: Uuid,
    ) -> Result<LineReservation, ApiError> {
        self.get_json(
            &format!("/api/v1/inventory/order-lines/{order_line_id}/reservation"),
            &(),
        )
        .await
    }

    /// Sets reserved quantity for an order line
    /// (`PUT /api/v1/inventory/order-lines/{id}/reservation`).
    pub async fn set_order_line_reservation(
        &self,
        order_line_id: Uuid,
        req: &ReserveInput,
    ) -> Result<LineReservation, ApiError> {
        self.put_json(
            &format!("/api/v1/inventory/order-lines/{order_line_id}/reservation"),
            req,
        )
        .await
    }

    /// Fetches available-to-promise status across all lines of a sales order
    /// (`GET /api/v1/inventory/orders/{id}/availability`).
    pub async fn get_order_availability(
        &self,
        order_id: Uuid,
    ) -> Result<OrderAvailability, ApiError> {
        self.get_json(
            &format!("/api/v1/inventory/orders/{order_id}/availability"),
            &(),
        )
        .await
    }

    /// Compares balance rows against ledger sums (`GET /api/v1/inventory/integrity`).
    pub async fn inventory_integrity(&self) -> Result<Integrity, ApiError> {
        self.get_json("/api/v1/inventory/integrity", &()).await
    }

    /// Rebuilds balance tables from the ledger (`POST /api/v1/inventory/balances/rebuild`).
    pub async fn rebuild_inventory_balances(&self) -> Result<Rebuilt, ApiError> {
        self.post_empty_json("/api/v1/inventory/balances/rebuild")
            .await
    }
}

#[cfg(test)]
mod tests {
    use std::str::FromStr;

    use super::*;

    #[test]
    fn serializes_move_and_count_inputs_cleanly() {
        let req = ReceiptInput {
            id: Uuid::nil(),
            product_id: Uuid::nil(),
            location_id: Uuid::nil(),
            quantity: Decimal::from_str("5.5").unwrap(),
            uom: None,
            lot_number: Some("LOT-1".into()),
            expiry_date: None,
            serial_unit_id: None,
            serial_number: None,
            unit_cost: None,
            currency: None,
            reason: Some("manual_receipt".into()),
            note: "Initial receipt".into(),
        };
        let v = serde_json::to_value(&req).unwrap();
        assert_eq!(v["quantity"], "5.5");
        assert_eq!(v["lot_number"], "LOT-1");
        assert!(v.get("uom").is_none());

        let count_json = r#"{
            "count": {
                "id": "01900000-0000-7000-8000-000000000100",
                "number": "CNT-0001",
                "warehouse_id": "01900000-0000-7000-8000-000000000010",
                "warehouse_code": "MAIN",
                "location_id": null,
                "location_code": null,
                "product_id": null,
                "status": "counting",
                "note": "Monthly",
                "created_by_name": "Admin",
                "created_at": "2026-11-28T09:00:00Z",
                "closed_at": null,
                "line_count": 1,
                "counted_count": 0
            },
            "lines": [{
                "id": "01900000-0000-7000-8000-000000000101",
                "product_id": "01900000-0000-7000-8000-000000000200",
                "product_code": "BELT-M",
                "product_name": "Belt M",
                "unit": "pcs",
                "location_id": "01900000-0000-7000-8000-000000000020",
                "location": "MAIN/A1",
                "lot_id": null,
                "lot_number": null,
                "expected_quantity": "10",
                "counted_quantity": null,
                "difference_to_expected": null,
                "quantity_at_post": null,
                "adjustment_move_id": null
            }],
            "moved_during_count": 0
        }"#;
        let detail: CountDetail = serde_json::from_str(count_json).unwrap();
        assert_eq!(detail.count.number, "CNT-0001");
        assert_eq!(detail.lines[0].expected_quantity, Some(Decimal::from(10)));
    }

    #[test]
    fn decodes_order_availability_and_integrity() {
        let json = r#"{
            "order_id": "01900000-0000-7000-8000-000000000300",
            "order_number": "SO-001",
            "order_status": "confirmed",
            "reservable": true,
            "lines": [{
                "order_line_id": "01900000-0000-7000-8000-000000000301",
                "position": 1,
                "product_id": "01900000-0000-7000-8000-000000000200",
                "product_code": "BELT-M",
                "description": "Belt M",
                "unit": "pcs",
                "ordered": "5",
                "ordered_stock": "5",
                "consumed": "0",
                "reserved": "2",
                "on_hand": "10",
                "reserved_total": "2",
                "expired": "0",
                "available": "8",
                "shortfall": "0",
                "state": "available"
            }]
        }"#;
        let avail: OrderAvailability = serde_json::from_str(json).unwrap();
        assert!(avail.reservable);
        assert_eq!(avail.lines[0].state, "available");

        let integrity: Integrity =
            serde_json::from_str(r#"{"ok": true, "differences": []}"#).unwrap();
        assert!(integrity.ok);
    }
}
