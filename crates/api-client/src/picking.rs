//! Pick lists, packages and scanned codes (ADR 0125 and 0144).

use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::client::Client;
use crate::error::ApiError;

/// A pick list without its lines (OpenAPI schema `PickListSummary`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PickListSummary {
    pub id: Uuid,
    pub number: String,
    /// `open | completed | cancelled`
    pub status: String,
    pub warehouse_id: Uuid,
    pub warehouse_code: String,
    /// Empty: the whole warehouse.
    pub zone: String,
    /// Shared by the lists that were made together.
    #[serde(default)]
    pub wave_number: Option<String>,
    #[serde(default)]
    pub assigned_to: Option<Uuid>,
    #[serde(default)]
    pub assigned_to_name: Option<String>,
    pub notes: String,
    pub note_count: i64,
    pub line_count: i64,
    /// Lines still to pick.
    pub open_count: i64,
    pub created_at: DateTime<Utc>,
    #[serde(default)]
    pub closed_at: Option<DateTime<Utc>>,
}

/// A page of pick lists (OpenAPI schema `PickListPage`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PickListPage {
    pub items: Vec<PickListSummary>,
    pub total: i64,
}

/// Filters of `GET /api/v1/pick-lists`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct ListPickListsParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub warehouse_id: Option<Uuid>,
    /// Only the lists assigned to the signed-in user.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mine: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub q: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<i64>,
}

/// One pick (OpenAPI schema `PickListLine`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PickListLine {
    pub id: Uuid,
    /// `open | picked | short | released | cancelled`
    pub status: String,
    pub delivery_note_id: Uuid,
    pub delivery_note_number: String,
    pub customer_name: String,
    pub product_id: Uuid,
    pub product_code: String,
    pub product_name: String,
    /// `none | serial | lot`
    pub tracking: String,
    pub unit: String,
    pub location_id: Uuid,
    pub location: String,
    pub zone: String,
    #[serde(default)]
    pub lot_id: Option<Uuid>,
    #[serde(default)]
    pub lot_number: Option<String>,
    #[serde(default)]
    pub serial_unit_id: Option<Uuid>,
    #[serde(default)]
    pub serial_number: Option<String>,
    /// What has to be picked, in the stock unit.
    pub quantity: Decimal,
    #[serde(default)]
    pub picked_quantity: Option<Decimal>,
    #[serde(default)]
    pub picked_at: Option<DateTime<Utc>>,
    /// `not_found | too_few | damaged | other`
    #[serde(default)]
    pub short_reason: Option<String>,
    pub short_note: String,
    /// The part of the shortage that was found elsewhere and added to the list.
    pub reallocated_quantity: Decimal,
}

/// A pick list with its lines in walking order (OpenAPI schema `PickList`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PickList {
    #[serde(flatten)]
    pub summary: PickListSummary,
    pub lines: Vec<PickListLine>,
}

/// A planned delivery note with lines to put on a pick list (OpenAPI schema `PickCandidate`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct PickCandidate {
    pub delivery_note_id: Uuid,
    pub delivery_note_number: String,
    pub order_number: String,
    pub customer_name: String,
    #[serde(default)]
    pub planned_date: Option<NaiveDate>,
    pub carrier: String,
    pub line_count: i64,
    pub warehouses: Vec<String>,
    /// An empty string stands for locations without a zone.
    pub zones: Vec<String>,
}

/// Filters of `GET /api/v1/pick-lists/candidates`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct PickCandidatesParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub warehouse_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub zone: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub carrier: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub planned_from: Option<NaiveDate>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub planned_to: Option<NaiveDate>,
}

/// What the pick lists of a wave are made of (OpenAPI schema `CreatePickListsInput`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreatePickListsInput {
    pub delivery_note_ids: Vec<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub warehouse_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zone: Option<String>,
    #[serde(default)]
    pub split_by_zone: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub assigned_to: Option<Uuid>,
    #[serde(default)]
    pub notes: String,
}

/// Who picks a list (OpenAPI schema `AssignPickListInput`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AssignPickListInput {
    #[serde(default)]
    pub user_id: Option<Uuid>,
}

/// What was taken for a pick (OpenAPI schema `ConfirmPickInput`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConfirmPickInput {
    pub quantity: Decimal,
    /// The scanned location, lot and serial unit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub location_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lot_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub serial_unit_id: Option<Uuid>,
    /// Needed when less was picked: `not_found | too_few | damaged | other`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub short_reason: Option<String>,
    #[serde(default)]
    pub short_note: String,
    /// `back_order` (default) or `reallocate`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub short_action: Option<String>,
}

/// A line of a delivery note with how much of it is packed (OpenAPI schema `PackingLine`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackingLine {
    pub delivery_note_line_id: Uuid,
    pub order_position: i32,
    pub product_id: Uuid,
    pub product_code: String,
    pub product_name: String,
    /// `none | serial | lot`
    pub tracking: String,
    pub unit: String,
    pub quantity: Decimal,
    pub packed: Decimal,
    /// Still to be picked on an open pick list.
    pub to_pick: bool,
    #[serde(default)]
    pub lot_id: Option<Uuid>,
    #[serde(default)]
    pub lot_number: Option<String>,
    #[serde(default)]
    pub serial_unit_id: Option<Uuid>,
    #[serde(default)]
    pub serial_number: Option<String>,
}

/// How much of a line is in a package (OpenAPI schema `DeliveryPackageContent`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeliveryPackageContent {
    pub delivery_note_line_id: Uuid,
    pub quantity: Decimal,
}

/// A package of a delivery note (OpenAPI schema `DeliveryPackage`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeliveryPackage {
    pub id: Uuid,
    pub position: i32,
    /// `box | pallet | crate | envelope | other`
    pub package_type: String,
    #[serde(default)]
    pub weight_kg: Option<Decimal>,
    #[serde(default)]
    pub length_cm: Option<Decimal>,
    #[serde(default)]
    pub width_cm: Option<Decimal>,
    #[serde(default)]
    pub height_cm: Option<Decimal>,
    #[serde(default)]
    pub sscc: Option<String>,
    pub contents: Vec<DeliveryPackageContent>,
}

/// The packages of a delivery note and what is still to pack (OpenAPI schema `Packing`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Packing {
    pub delivery_note_id: Uuid,
    pub delivery_note_number: String,
    /// `planned | shipped | cancelled`
    pub status: String,
    pub customer_name: String,
    pub carrier: String,
    pub tracking_number: String,
    /// Everything on the note is in a package.
    pub complete: bool,
    pub lines: Vec<PackingLine>,
    pub packages: Vec<DeliveryPackage>,
}

/// A new or changed package (OpenAPI schema `DeliveryPackageInput`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeliveryPackageInput {
    /// Chosen by the client when creating, so that sending the request again is harmless.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub package_type: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub weight_kg: Option<Decimal>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub length_cm: Option<Decimal>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width_cm: Option<Decimal>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height_cm: Option<Decimal>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sscc: Option<String>,
    /// Gives a package without an SSCC the next one of the company.
    #[serde(default)]
    pub generate_sscc: bool,
}

/// How much of a line is in a package from now on (OpenAPI schema `PackQuantityInput`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackQuantityInput {
    /// 0 takes the line out.
    pub quantity: Decimal,
    /// What the screen shows in it now; refused when somebody else packed meanwhile.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected_quantity: Option<Decimal>,
}

/// Which packing documents to print, and how.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct PackingDocumentParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub package_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
    /// Of a label, in millimetres: `100x150 | 100x50`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<String>,
}

/// One thing a scanned code stands for (OpenAPI schema `ScanMatch`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScanMatch {
    /// `product | location | lot | serial_unit | delivery_note | package | pick_list |
    /// purchase_order | goods_receipt`
    pub kind: String,
    pub id: Uuid,
    pub label: String,
    #[serde(default)]
    pub product_id: Option<Uuid>,
    #[serde(default)]
    pub product_code: Option<String>,
    #[serde(default)]
    pub product_name: Option<String>,
    #[serde(default)]
    pub tracking: Option<String>,
    #[serde(default)]
    pub unit: Option<String>,
    #[serde(default)]
    pub uom_code: Option<String>,
    /// Stock units one scan stands for.
    #[serde(default)]
    pub quantity: Option<Decimal>,
    #[serde(default)]
    pub lot_id: Option<Uuid>,
    /// Also set for a lot that is not known yet; then there is no `lot_id`.
    #[serde(default)]
    pub lot_number: Option<String>,
    #[serde(default)]
    pub expiry_date: Option<NaiveDate>,
    #[serde(default)]
    pub serial_unit_id: Option<Uuid>,
    #[serde(default)]
    pub serial_number: Option<String>,
    #[serde(default)]
    pub location_id: Option<Uuid>,
    #[serde(default)]
    pub warehouse_id: Option<Uuid>,
    #[serde(default)]
    pub delivery_note_id: Option<Uuid>,
    #[serde(default)]
    pub number: Option<String>,
    #[serde(default)]
    pub status: Option<String>,
}

/// What a scanned code is. The elements of a GS1 code are left out: the matches say what they mean.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScanResult {
    pub code: String,
    /// Why the code was not understood completely.
    #[serde(default)]
    pub problem: Option<String>,
    pub matches: Vec<ScanMatch>,
}

#[derive(Serialize)]
struct ScanParams<'a> {
    code: &'a str,
}

impl Client {
    /// Looks up a scanned code (`GET /api/v1/inventory/scan`).
    pub async fn scan(&self, code: &str) -> Result<ScanResult, ApiError> {
        self.get_json("/api/v1/inventory/scan", &ScanParams { code })
            .await
    }

    /// Lists pick lists (`GET /api/v1/pick-lists`).
    pub async fn list_pick_lists(
        &self,
        params: &ListPickListsParams,
    ) -> Result<PickListPage, ApiError> {
        self.get_json("/api/v1/pick-lists", params).await
    }

    /// Makes the pick lists of a wave (`POST /api/v1/pick-lists`).
    pub async fn create_pick_lists(
        &self,
        req: &CreatePickListsInput,
    ) -> Result<Vec<PickListSummary>, ApiError> {
        self.post_json("/api/v1/pick-lists", req).await
    }

    /// Lists the delivery notes a wave can be made of (`GET /api/v1/pick-lists/candidates`).
    pub async fn pick_candidates(
        &self,
        params: &PickCandidatesParams,
    ) -> Result<Vec<PickCandidate>, ApiError> {
        self.get_json("/api/v1/pick-lists/candidates", params).await
    }

    /// Fetches a pick list (`GET /api/v1/pick-lists/{id}`).
    pub async fn get_pick_list(&self, id: Uuid) -> Result<PickList, ApiError> {
        self.get_json(&format!("/api/v1/pick-lists/{id}"), &())
            .await
    }

    /// Says who picks a list (`PUT /api/v1/pick-lists/{id}/assignee`).
    pub async fn assign_pick_list(
        &self,
        id: Uuid,
        req: &AssignPickListInput,
    ) -> Result<PickList, ApiError> {
        self.put_json(&format!("/api/v1/pick-lists/{id}/assignee"), req)
            .await
    }

    /// Closes a list and releases what is still open (`POST /api/v1/pick-lists/{id}/close`).
    pub async fn close_pick_list(&self, id: Uuid) -> Result<PickList, ApiError> {
        self.post_empty_json(&format!("/api/v1/pick-lists/{id}/close"))
            .await
    }

    /// Confirms a pick (`POST /api/v1/pick-lists/{id}/lines/{line_id}/confirm`).
    pub async fn confirm_pick(
        &self,
        id: Uuid,
        line_id: Uuid,
        req: &ConfirmPickInput,
    ) -> Result<PickList, ApiError> {
        self.post_json(
            &format!("/api/v1/pick-lists/{id}/lines/{line_id}/confirm"),
            req,
        )
        .await
    }

    /// Fetches the packages of a delivery note (`GET /api/v1/deliveries/{id}/packing`).
    pub async fn get_packing(&self, note_id: Uuid) -> Result<Packing, ApiError> {
        self.get_json(&format!("/api/v1/deliveries/{note_id}/packing"), &())
            .await
    }

    /// Adds a package (`POST /api/v1/deliveries/{id}/packages`).
    pub async fn create_delivery_package(
        &self,
        note_id: Uuid,
        req: &DeliveryPackageInput,
    ) -> Result<Packing, ApiError> {
        self.post_json(&format!("/api/v1/deliveries/{note_id}/packages"), req)
            .await
    }

    /// Changes a package (`PUT /api/v1/deliveries/{id}/packages/{package_id}`).
    pub async fn update_delivery_package(
        &self,
        note_id: Uuid,
        package_id: Uuid,
        req: &DeliveryPackageInput,
    ) -> Result<Packing, ApiError> {
        self.put_json(
            &format!("/api/v1/deliveries/{note_id}/packages/{package_id}"),
            req,
        )
        .await
    }

    /// Removes a package (`DELETE /api/v1/deliveries/{id}/packages/{package_id}`).
    pub async fn delete_delivery_package(
        &self,
        note_id: Uuid,
        package_id: Uuid,
    ) -> Result<Packing, ApiError> {
        self.delete_json(&format!(
            "/api/v1/deliveries/{note_id}/packages/{package_id}"
        ))
        .await
    }

    /// Sets how much of a line is in a package
    /// (`PUT /api/v1/deliveries/{id}/packages/{package_id}/lines/{line_id}`).
    pub async fn pack_delivery_line(
        &self,
        note_id: Uuid,
        package_id: Uuid,
        line_id: Uuid,
        req: &PackQuantityInput,
    ) -> Result<Packing, ApiError> {
        self.put_json(
            &format!("/api/v1/deliveries/{note_id}/packages/{package_id}/lines/{line_id}"),
            req,
        )
        .await
    }

    /// Downloads the packing slips (`GET /api/v1/deliveries/{id}/packing-slips`).
    pub async fn download_packing_slips(
        &self,
        note_id: Uuid,
        params: &PackingDocumentParams,
    ) -> Result<Vec<u8>, ApiError> {
        self.get_bytes_with_query(
            &format!("/api/v1/deliveries/{note_id}/packing-slips"),
            params,
        )
        .await
    }

    /// Downloads the package labels (`GET /api/v1/deliveries/{id}/package-labels`).
    pub async fn download_package_labels(
        &self,
        note_id: Uuid,
        params: &PackingDocumentParams,
    ) -> Result<Vec<u8>, ApiError> {
        self.get_bytes_with_query(
            &format!("/api/v1/deliveries/{note_id}/package-labels"),
            params,
        )
        .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pick_list_holds_its_summary_and_lines() {
        let list: PickList = serde_json::from_value(serde_json::json!({
            "id": Uuid::nil(), "number": "PL-1", "status": "open", "warehouse_id": Uuid::nil(),
            "warehouse_code": "MAIN", "zone": "", "notes": "", "note_count": 1, "line_count": 1,
            "open_count": 1, "created_at": "2026-12-30T10:00:00Z",
            "lines": [{
                "id": Uuid::nil(), "status": "open", "delivery_note_id": Uuid::nil(),
                "delivery_note_number": "DN-1", "customer_name": "Alpha", "product_id": Uuid::nil(),
                "product_code": "PUMP", "product_name": "Pump", "tracking": "none", "unit": "pcs",
                "location_id": Uuid::nil(), "location": "MAIN/A-01", "zone": "", "quantity": "5",
                "short_note": "", "reallocated_quantity": "0"
            }]
        }))
        .unwrap();
        assert_eq!(list.summary.number, "PL-1");
        assert_eq!(list.lines[0].quantity, Decimal::from(5));
    }

    #[test]
    fn what_was_not_scanned_is_left_out_of_a_confirmation() {
        let body = serde_json::to_value(ConfirmPickInput {
            quantity: Decimal::from(4),
            ..Default::default()
        })
        .unwrap();
        assert_eq!(body, serde_json::json!({"quantity": "4", "short_note": ""}));
    }
}
