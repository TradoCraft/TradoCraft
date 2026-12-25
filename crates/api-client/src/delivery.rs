//! Delivery notes, picking, shipping, closure policy settings, and order delivery shortcuts
//! (`/api/v1/deliveries`, `/api/v1/delivery/settings`, `/api/v1/orders/{id}/deliveries`).

use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::client::Client;
use crate::error::ApiError;

/// Customer closure window affecting planned delivery dates (OpenAPI schema `Closure`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Closure {
    pub id: Uuid,
    pub customer_id: Uuid,
    pub customer_code: String,
    pub customer_name: String,
    pub starts_on: NaiveDate,
    pub ends_on: NaiveDate,
    pub kind: String,
    pub notes: String,
    pub source: String,
    pub created_at: DateTime<Utc>,
}

/// Warning surfaced when a planned delivery falls on a customer closure
/// (OpenAPI schema `ClosureWarning`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClosureWarning {
    pub closure: Closure,
    pub next_open_day: NaiveDate,
}

/// Ship-to address on a delivery note (OpenAPI schema `DeliveryShipTo`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeliveryShipTo {
    pub name: String,
    pub street: String,
    pub postal_code: String,
    pub city: String,
    pub country_code: String,
}

/// Editable ship-to address payload (OpenAPI schema `DeliveryShipToInput`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeliveryShipToInput {
    pub name: String,
    #[serde(default)]
    pub street: String,
    #[serde(default)]
    pub postal_code: String,
    #[serde(default)]
    pub city: String,
    pub country_code: String,
}

/// Summary row for a delivery note (OpenAPI schema `DeliverySummary`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeliverySummary {
    pub id: Uuid,
    pub number: String,
    pub order_id: Uuid,
    pub order_number: String,
    pub customer_id: Uuid,
    pub customer_name: String,
    /// `planned | shipped | cancelled`
    pub status: String,
    #[serde(default)]
    pub planned_date: Option<NaiveDate>,
    pub planned_on_closure: bool,
    #[serde(default)]
    pub shipped_at: Option<DateTime<Utc>>,
    pub carrier: String,
    pub tracking_number: String,
    pub line_count: i64,
    pub created_at: DateTime<Utc>,
}

/// Paginated response from `GET /api/v1/deliveries` (OpenAPI schema `DeliveryPage`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeliveryPage {
    pub items: Vec<DeliverySummary>,
    pub total: i64,
}

/// Query parameters for `GET /api/v1/deliveries`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct ListDeliveriesParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub q: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub planned_from: Option<NaiveDate>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub planned_to: Option<NaiveDate>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<i64>,
}

/// One picked line inside [`DeliveryNote`] (OpenAPI schema `DeliveryNoteLine`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeliveryNoteLine {
    pub id: Uuid,
    pub position: i32,
    pub order_line_id: Uuid,
    pub order_position: i32,
    pub product_id: Uuid,
    pub product_code: String,
    pub product_name: String,
    /// `none | serial | lot`
    pub tracking: String,
    pub quantity: Decimal,
    pub unit: String,
    pub location_id: Uuid,
    pub location: String,
    #[serde(default)]
    pub lot_id: Option<Uuid>,
    #[serde(default)]
    pub lot_number: Option<String>,
    #[serde(default)]
    pub serial_unit_id: Option<Uuid>,
    #[serde(default)]
    pub serial_number: Option<String>,
    #[serde(default)]
    pub stock_move_id: Option<Uuid>,
    /// Quantity of the order line, in [`Self::order_unit`].
    pub order_quantity: Decimal,
    /// The unit the order line was sold in.
    pub order_unit: String,
    /// The order line's quantity is known in this line's stock unit. A shipped line without it
    /// cannot be invoiced until the conversion is recorded
    /// ([`Client::record_shipment_conversion`]).
    pub shipment_conversion_verified: bool,
}

/// Detailed delivery note returned by `GET/PUT /api/v1/deliveries/{id}`
/// (OpenAPI schema `DeliveryNote`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeliveryNote {
    pub id: Uuid,
    pub number: String,
    pub order_id: Uuid,
    pub order_number: String,
    pub order_revision: i32,
    pub customer_id: Uuid,
    pub customer_name: String,
    /// `planned | shipped | cancelled`
    pub status: String,
    #[serde(default)]
    pub planned_date: Option<NaiveDate>,
    pub planned_on_closure: bool,
    #[serde(default)]
    pub closure_override_reason: Option<String>,
    #[serde(default)]
    pub closure_warning: Option<ClosureWarning>,
    #[serde(default)]
    pub shipped_at: Option<DateTime<Utc>>,
    pub ship_to: DeliveryShipTo,
    pub carrier: String,
    pub tracking_number: String,
    pub notes: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    /// Lines still to pick on an open pick list.
    #[serde(default)]
    pub open_picks: i64,
    #[serde(default)]
    pub package_count: i64,
    pub lines: Vec<DeliveryNoteLine>,
}

/// Line replacement payload inside [`UpdateDeliveryInput`] (OpenAPI schema `DeliveryLineInput`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeliveryLineInput {
    pub order_line_id: Uuid,
    pub quantity: Decimal,
    pub location_id: Uuid,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lot_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub serial_unit_id: Option<Uuid>,
}

/// Request payload for `POST /api/v1/orders/{id}/deliveries`
/// (OpenAPI schema `CreateDeliveryInput`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreateDeliveryInput {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub planned_date: Option<NaiveDate>,
    #[serde(default)]
    pub carrier: String,
    #[serde(default)]
    pub notes: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub closure_override_reason: Option<String>,
}

/// Request payload for `PUT /api/v1/deliveries/{id}` (OpenAPI schema `UpdateDeliveryInput`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateDeliveryInput {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub planned_date: Option<NaiveDate>,
    #[serde(default)]
    pub carrier: String,
    #[serde(default)]
    pub tracking_number: String,
    #[serde(default)]
    pub notes: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub closure_override_reason: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected_updated_at: Option<DateTime<Utc>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ship_to: Option<DeliveryShipToInput>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lines: Option<Vec<DeliveryLineInput>>,
}

/// Request payload for `POST /api/v1/deliveries/{id}/ship` (OpenAPI schema `ShipDeliveryInput`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShipDeliveryInput {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub carrier: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tracking_number: Option<String>,
}

/// Request payload for `POST /api/v1/deliveries/{id}/cancel`
/// (OpenAPI schema `CancelDeliveryInput`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CancelDeliveryInput {
    pub reason: String,
}

/// Available serial unit choice for a serial-tracked delivery line
/// (OpenAPI schema `SerialChoice`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SerialChoice {
    pub id: Uuid,
    pub serial_number: String,
}

/// Query parameters for `GET /api/v1/deliveries/{id}/lines/{line_id}/serial-units`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct SerialUnitParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub q: Option<String>,
}

/// Query parameters for `GET /api/v1/deliveries/{id}/pdf`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct DeliveryPdfParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
}

/// Request payload for `PUT /api/v1/delivery/order-lines/{id}/shipment-conversion`
/// (OpenAPI schema `ShipmentConversionInput`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShipmentConversionInput {
    /// The stock unit of the shipped delivery lines of the order line.
    pub stock_unit: String,
    /// The whole ordered quantity of the order line, in `stock_unit`.
    pub ordered_stock_quantity: Decimal,
    /// How the conversion was verified.
    pub note: String,
}

/// A recorded shipment conversion of an order line (OpenAPI schema `ShipmentConversion`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShipmentConversion {
    pub order_line_id: Uuid,
    pub stock_unit: String,
    pub ordered_stock_quantity: Decimal,
    pub shipped_stock_quantity: Decimal,
}

/// Company delivery closure policy setting (OpenAPI schema `DeliverySettings`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeliverySettings {
    /// `warn` | `override` | `block`
    pub closure_policy: String,
    /// The GS1 company prefix of generated SSCCs. When saving: none keeps it, blank clears it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gs1_company_prefix: Option<String>,
}

impl Client {
    /// Lists delivery notes matching `params` (`GET /api/v1/deliveries`).
    pub async fn list_deliveries(
        &self,
        params: &ListDeliveriesParams,
    ) -> Result<DeliveryPage, ApiError> {
        self.get_json("/api/v1/deliveries", params).await
    }

    /// Fetches a detailed delivery note (`GET /api/v1/deliveries/{id}`).
    pub async fn get_delivery(&self, id: Uuid) -> Result<DeliveryNote, ApiError> {
        self.get_json(&format!("/api/v1/deliveries/{id}"), &())
            .await
    }

    /// Updates a planned delivery note (`PUT /api/v1/deliveries/{id}`).
    pub async fn update_delivery(
        &self,
        id: Uuid,
        req: &UpdateDeliveryInput,
    ) -> Result<DeliveryNote, ApiError> {
        self.put_json(&format!("/api/v1/deliveries/{id}"), req)
            .await
    }

    /// Ships a planned delivery note (`POST /api/v1/deliveries/{id}/ship`).
    pub async fn ship_delivery(
        &self,
        id: Uuid,
        req: &ShipDeliveryInput,
    ) -> Result<DeliveryNote, ApiError> {
        self.post_json(&format!("/api/v1/deliveries/{id}/ship"), req)
            .await
    }

    /// Cancels a planned delivery note (`POST /api/v1/deliveries/{id}/cancel`).
    pub async fn cancel_delivery(
        &self,
        id: Uuid,
        req: &CancelDeliveryInput,
    ) -> Result<DeliveryNote, ApiError> {
        self.post_json(&format!("/api/v1/deliveries/{id}/cancel"), req)
            .await
    }

    /// Lists matching available serial units for a delivery line
    /// (`GET /api/v1/deliveries/{id}/lines/{line_id}/serial-units`).
    pub async fn list_delivery_line_serial_units(
        &self,
        delivery_id: Uuid,
        line_id: Uuid,
        params: &SerialUnitParams,
    ) -> Result<Vec<SerialChoice>, ApiError> {
        self.get_json(
            &format!("/api/v1/deliveries/{delivery_id}/lines/{line_id}/serial-units"),
            params,
        )
        .await
    }

    /// Downloads the delivery note PDF (`GET /api/v1/deliveries/{id}/pdf`).
    pub async fn download_delivery_pdf(
        &self,
        id: Uuid,
        params: &DeliveryPdfParams,
    ) -> Result<Vec<u8>, ApiError> {
        self.get_bytes_with_query(&format!("/api/v1/deliveries/{id}/pdf"), params)
            .await
    }

    /// Records the verified conversion of an order line that shipped before conversions were
    /// frozen at shipment (`PUT /api/v1/delivery/order-lines/{id}/shipment-conversion`).
    pub async fn record_shipment_conversion(
        &self,
        order_line_id: Uuid,
        req: &ShipmentConversionInput,
    ) -> Result<ShipmentConversion, ApiError> {
        self.put_json(
            &format!("/api/v1/delivery/order-lines/{order_line_id}/shipment-conversion"),
            req,
        )
        .await
    }

    /// Fetches delivery closure policy settings (`GET /api/v1/delivery/settings`).
    pub async fn get_delivery_settings(&self) -> Result<DeliverySettings, ApiError> {
        self.get_json("/api/v1/delivery/settings", &()).await
    }

    /// Saves delivery closure policy settings (`PUT /api/v1/delivery/settings`).
    pub async fn update_delivery_settings(
        &self,
        req: &DeliverySettings,
    ) -> Result<DeliverySettings, ApiError> {
        self.put_json("/api/v1/delivery/settings", req).await
    }

    /// Lists delivery notes for a sales order (`GET /api/v1/orders/{id}/deliveries`).
    pub async fn list_order_deliveries(
        &self,
        order_id: Uuid,
    ) -> Result<Vec<DeliverySummary>, ApiError> {
        self.get_json(&format!("/api/v1/orders/{order_id}/deliveries"), &())
            .await
    }

    /// Plans a new delivery note for a sales order (`POST /api/v1/orders/{id}/deliveries`).
    pub async fn create_order_delivery(
        &self,
        order_id: Uuid,
        req: &CreateDeliveryInput,
    ) -> Result<DeliveryNote, ApiError> {
        self.post_json(&format!("/api/v1/orders/{order_id}/deliveries"), req)
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_delivery_page_note_and_settings() {
        let note_json = r#"{
            "id": "01900000-0000-7000-8000-000000000801",
            "number": "DN-2026-0001",
            "order_id": "01900000-0000-7000-8000-000000000601",
            "order_number": "SO-2026-0001",
            "order_revision": 1,
            "customer_id": "01900000-0000-7000-8000-000000000401",
            "customer_name": "Alpha Installaties NV",
            "status": "planned",
            "planned_date": "2026-12-01",
            "planned_on_closure": false,
            "closure_override_reason": null,
            "closure_warning": null,
            "shipped_at": null,
            "ship_to": {
                "name": "Alpha Installaties NV",
                "street": "Havenlaan 10",
                "postal_code": "2000",
                "city": "Antwerpen",
                "country_code": "BE"
            },
            "carrier": "DHL",
            "tracking_number": "TRK-001",
            "notes": "",
            "created_at": "2026-11-28T09:00:00Z",
            "updated_at": "2026-11-28T09:05:00Z",
            "lines": [
                {
                    "id": "01900000-0000-7000-8000-000000000811",
                    "position": 1,
                    "order_line_id": "01900000-0000-7000-8000-000000000611",
                    "order_position": 1,
                    "product_id": "01900000-0000-7000-8000-000000000201",
                    "product_code": "P-100",
                    "product_name": "Widget",
                    "tracking": "serial",
                    "quantity": "1",
                    "unit": "pcs",
                    "location_id": "01900000-0000-7000-8000-000000000701",
                    "location": "WH1 / BIN-A",
                    "lot_id": null,
                    "lot_number": null,
                    "serial_unit_id": null,
                    "serial_number": null,
                    "stock_move_id": null,
                    "order_quantity": "1",
                    "order_unit": "pcs",
                    "shipment_conversion_verified": false
                }
            ]
        }"#;
        let note: DeliveryNote = serde_json::from_str(note_json).unwrap();
        assert_eq!(note.number, "DN-2026-0001");
        assert_eq!(note.lines[0].tracking, "serial");
        assert!(!note.lines[0].shipment_conversion_verified);

        let settings: DeliverySettings =
            serde_json::from_str(r#"{"closure_policy": "override"}"#).unwrap();
        assert_eq!(settings.closure_policy, "override");
    }

    #[test]
    fn encodes_update_and_ship_inputs() {
        let update = UpdateDeliveryInput {
            planned_date: NaiveDate::from_ymd_opt(2026, 12, 2),
            carrier: "DPD".to_string(),
            tracking_number: "DPD-9".to_string(),
            ship_to: Some(DeliveryShipToInput {
                name: "Alpha".to_string(),
                country_code: "BE".to_string(),
                ..Default::default()
            }),
            ..Default::default()
        };
        let val = serde_json::to_value(&update).unwrap();
        assert_eq!(val["carrier"], "DPD");
        assert!(val.get("lines").is_none());

        let ship = ShipDeliveryInput {
            carrier: Some("DPD".to_string()),
            tracking_number: None,
        };
        let ship_val = serde_json::to_value(&ship).unwrap();
        assert_eq!(ship_val["carrier"], "DPD");
        assert!(ship_val.get("tracking_number").is_none());
    }
}
