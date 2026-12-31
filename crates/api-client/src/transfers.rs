//! Transfers between warehouses in two steps (`/api/v1/inventory/warehouse-transfers`, ADR 0155).

use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::client::Client;
use crate::error::ApiError;

/// A transfer between two warehouses (OpenAPI schema `WarehouseTransfer`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WarehouseTransfer {
    pub id: Uuid,
    pub number: String,
    pub from_warehouse_id: Uuid,
    pub from_warehouse_code: String,
    pub from_warehouse_name: String,
    pub to_warehouse_id: Uuid,
    pub to_warehouse_code: String,
    pub to_warehouse_name: String,
    /// `draft | in_transit | done | cancelled`
    pub status: String,
    /// When the goods should arrive.
    #[serde(default)]
    pub expected_on: Option<NaiveDate>,
    pub note: String,
    pub created_by_name: String,
    pub created_at: DateTime<Utc>,
    #[serde(default)]
    pub sent_by_name: Option<String>,
    #[serde(default)]
    pub sent_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub closed_at: Option<DateTime<Utc>>,
    pub line_count: i64,
    /// Lines of which something is still on its way.
    pub open_line_count: i64,
    /// Goes up with every change; sent along when a draft is changed or sent.
    pub version: i64,
}

/// Goods on a transfer (OpenAPI schema `WarehouseTransferLine`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WarehouseTransferLine {
    pub id: Uuid,
    pub product_id: Uuid,
    pub product_code: String,
    pub product_name: String,
    pub unit: String,
    /// `none | lot | serial`
    pub tracking: String,
    pub from_location_id: Uuid,
    pub from_location: String,
    #[serde(default)]
    pub lot_id: Option<Uuid>,
    #[serde(default)]
    pub lot_number: Option<String>,
    #[serde(default)]
    pub expiry_date: Option<NaiveDate>,
    #[serde(default)]
    pub serial_unit_id: Option<Uuid>,
    #[serde(default)]
    pub serial_number: Option<String>,
    /// In the stock unit; once the transfer is sent, what was sent.
    pub quantity: Decimal,
    pub received_quantity: Decimal,
    /// Went back to the warehouse it came from.
    pub returned_quantity: Decimal,
    /// Written off: it never arrived.
    pub lost_quantity: Decimal,
    /// Still on its way; 0 for a draft.
    pub open_quantity: Decimal,
}

/// A transfer with its goods (OpenAPI schema `WarehouseTransferDetail`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WarehouseTransferDetail {
    pub transfer: WarehouseTransfer,
    pub lines: Vec<WarehouseTransferLine>,
}

/// Paginated response from `GET /api/v1/inventory/warehouse-transfers`
/// (OpenAPI schema `WarehouseTransferPage`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WarehouseTransferPage {
    pub items: Vec<WarehouseTransfer>,
    pub total: i64,
}

/// Filters of `GET /api/v1/inventory/warehouse-transfers`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct ListWarehouseTransfersParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// The warehouse the goods leave or go to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub warehouse_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub q: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<i64>,
}

/// Goods to take (OpenAPI schema `WarehouseTransferLineInput`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WarehouseTransferLineInput {
    pub product_id: Uuid,
    /// Where the goods are taken, in the warehouse they leave.
    pub from_location_id: Uuid,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lot_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub serial_unit_id: Option<Uuid>,
    /// In the stock unit of the product.
    pub quantity: Decimal,
}

/// What a draft says (OpenAPI schema `WarehouseTransferInput`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WarehouseTransferInput {
    pub from_warehouse_id: Uuid,
    pub to_warehouse_id: Uuid,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected_on: Option<NaiveDate>,
    #[serde(default)]
    pub note: String,
    pub lines: Vec<WarehouseTransferLineInput>,
}

/// Request payload for `POST /api/v1/inventory/warehouse-transfers`
/// (OpenAPI schema `NewWarehouseTransfer`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewWarehouseTransfer {
    /// Chosen here; a retry with the same id makes no second transfer.
    pub id: Uuid,
    #[serde(flatten)]
    pub transfer: WarehouseTransferInput,
}

/// Request payload for `PUT /api/v1/inventory/warehouse-transfers/{id}`
/// (OpenAPI schema `WarehouseTransferChange`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WarehouseTransferChange {
    /// The version the change was made on. When the draft has another one by now, it is refused.
    pub version: i64,
    #[serde(flatten)]
    pub transfer: WarehouseTransferInput,
}

/// Request payload for `POST /api/v1/inventory/warehouse-transfers/{id}/send`
/// (OpenAPI schema `WarehouseTransferSend`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WarehouseTransferSend {
    pub version: i64,
}

/// Goods of one line that arrive or go back (OpenAPI schema `TransferArrival`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TransferArrival {
    /// Chosen here for the stock move; a retry with the same id books nothing twice.
    pub id: Uuid,
    pub line_id: Uuid,
    pub quantity: Decimal,
    /// In the warehouse the goods go to, or for a return in the one they left.
    pub location_id: Uuid,
}

/// Request payload for `POST /api/v1/inventory/warehouse-transfers/{id}/receive` and `/return`
/// (OpenAPI schema `TransferArrivals`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TransferArrivals {
    pub entries: Vec<TransferArrival>,
}

/// Goods of one line that never arrived (OpenAPI schema `TransferLoss`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TransferLoss {
    /// Chosen here for the stock move.
    pub id: Uuid,
    pub line_id: Uuid,
    pub quantity: Decimal,
}

/// Request payload for `POST /api/v1/inventory/warehouse-transfers/{id}/write-off`
/// (OpenAPI schema `TransferLosses`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TransferLosses {
    pub entries: Vec<TransferLoss>,
    /// What happened; required.
    pub note: String,
}

impl Client {
    /// Lists transfers between warehouses, newest first
    /// (`GET /api/v1/inventory/warehouse-transfers`).
    pub async fn list_warehouse_transfers(
        &self,
        params: &ListWarehouseTransfersParams,
    ) -> Result<WarehouseTransferPage, ApiError> {
        self.get_json("/api/v1/inventory/warehouse-transfers", params)
            .await
    }

    /// Prepares a transfer; nothing moves yet (`POST /api/v1/inventory/warehouse-transfers`).
    pub async fn create_warehouse_transfer(
        &self,
        req: &NewWarehouseTransfer,
    ) -> Result<WarehouseTransferDetail, ApiError> {
        self.post_json("/api/v1/inventory/warehouse-transfers", req)
            .await
    }

    /// Reads a transfer with its goods (`GET /api/v1/inventory/warehouse-transfers/{id}`).
    pub async fn get_warehouse_transfer(
        &self,
        id: Uuid,
    ) -> Result<WarehouseTransferDetail, ApiError> {
        self.get_json(&format!("/api/v1/inventory/warehouse-transfers/{id}"), &())
            .await
    }

    /// Changes a draft; its goods are replaced (`PUT /api/v1/inventory/warehouse-transfers/{id}`).
    pub async fn update_warehouse_transfer(
        &self,
        id: Uuid,
        req: &WarehouseTransferChange,
    ) -> Result<WarehouseTransferDetail, ApiError> {
        self.put_json(&format!("/api/v1/inventory/warehouse-transfers/{id}"), req)
            .await
    }

    /// Cancels a draft (`POST /api/v1/inventory/warehouse-transfers/{id}/cancel`).
    pub async fn cancel_warehouse_transfer(
        &self,
        id: Uuid,
    ) -> Result<WarehouseTransferDetail, ApiError> {
        self.post_json(
            &format!("/api/v1/inventory/warehouse-transfers/{id}/cancel"),
            &serde_json::json!({}),
        )
        .await
    }

    /// Sends a draft: its goods are on their way
    /// (`POST /api/v1/inventory/warehouse-transfers/{id}/send`).
    pub async fn send_warehouse_transfer(
        &self,
        id: Uuid,
        req: &WarehouseTransferSend,
    ) -> Result<WarehouseTransferDetail, ApiError> {
        self.post_json(
            &format!("/api/v1/inventory/warehouse-transfers/{id}/send"),
            req,
        )
        .await
    }

    /// Receives goods that were on their way
    /// (`POST /api/v1/inventory/warehouse-transfers/{id}/receive`).
    pub async fn receive_warehouse_transfer(
        &self,
        id: Uuid,
        req: &TransferArrivals,
    ) -> Result<WarehouseTransferDetail, ApiError> {
        self.post_json(
            &format!("/api/v1/inventory/warehouse-transfers/{id}/receive"),
            req,
        )
        .await
    }

    /// Puts goods that were on their way back where they came from
    /// (`POST /api/v1/inventory/warehouse-transfers/{id}/return`).
    pub async fn return_warehouse_transfer(
        &self,
        id: Uuid,
        req: &TransferArrivals,
    ) -> Result<WarehouseTransferDetail, ApiError> {
        self.post_json(
            &format!("/api/v1/inventory/warehouse-transfers/{id}/return"),
            req,
        )
        .await
    }

    /// Writes off goods that never arrived
    /// (`POST /api/v1/inventory/warehouse-transfers/{id}/write-off`).
    pub async fn write_off_warehouse_transfer(
        &self,
        id: Uuid,
        req: &TransferLosses,
    ) -> Result<WarehouseTransferDetail, ApiError> {
        self.post_json(
            &format!("/api/v1/inventory/warehouse-transfers/{id}/write-off"),
            req,
        )
        .await
    }
}
