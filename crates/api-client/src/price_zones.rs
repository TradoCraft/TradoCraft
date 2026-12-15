//! Price zones (`/api/v1/price-zones`): the sales price levels customers are put in.

use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::client::Client;
use crate::error::ApiError;

/// A price zone (OpenAPI schema `PriceZone`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PriceZone {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub sort_order: i32,
    /// Relative to the first zone (e.g. 1.15 = +15%).
    #[serde(default)]
    pub default_multiplier: Option<Decimal>,
    /// A rounding step such as `0.05`; none or `none` for no rounding.
    #[serde(default)]
    pub default_rounding: Option<String>,
}

/// Create/update body of a price zone (OpenAPI schema `PriceZoneInput`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PriceZoneInput {
    pub code: String,
    pub name: String,
    #[serde(default)]
    pub sort_order: i32,
    #[serde(default)]
    pub default_multiplier: Option<Decimal>,
    #[serde(default)]
    pub default_rounding: Option<String>,
}

/// The markup of one supplier in a zone (OpenAPI schema `SupplierMarkup`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SupplierMarkup {
    pub supplier_id: Uuid,
    /// The percentage added to the supplier's net price.
    pub markup_percent: Decimal,
}

/// The markup of the products of one family in a zone (OpenAPI schema `FamilyMarkup`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FamilyMarkup {
    pub family_id: Uuid,
    /// Only where this is the preferred supplier; none: whoever supplies the products.
    #[serde(default)]
    pub supplier_id: Option<Uuid>,
    pub markup_percent: Decimal,
}

/// The markups of a price zone on supplier prices (OpenAPI schema `ZoneMarkups`). The most
/// specific one counts: family at a supplier, family, supplier, then `default_percent`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ZoneMarkups {
    /// For every supplier without a markup of its own; none: only the suppliers listed are used.
    #[serde(default)]
    pub default_percent: Option<Decimal>,
    pub suppliers: Vec<SupplierMarkup>,
    pub families: Vec<FamilyMarkup>,
}

/// Replaces the markups of a zone (OpenAPI schema `ZoneMarkupsInput`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ZoneMarkupsInput {
    #[serde(default)]
    pub default_percent: Option<Decimal>,
    #[serde(default)]
    pub suppliers: Vec<SupplierMarkup>,
    #[serde(default)]
    pub families: Vec<FamilyMarkup>,
}

/// What happens to the zone price of a product (OpenAPI schema `ProposalStatus`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProposalStatus {
    New,
    Change,
    Unchanged,
    /// A different price already started on the start date and can no longer be edited.
    Fixed,
    PriceOnRequest,
    NoPrice,
    Currency,
}

impl ProposalStatus {
    /// Whether applying the proposal writes a zone price.
    pub fn writes(self) -> bool {
        matches!(self, ProposalStatus::New | ProposalStatus::Change)
    }
}

/// The proposed zone price of one product (OpenAPI schema `PriceProposal`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PriceProposal {
    pub product_id: Uuid,
    pub product_code: String,
    pub product_name: String,
    pub supplier_id: Uuid,
    pub supplier_name: String,
    #[serde(default)]
    pub net_price: Option<Decimal>,
    pub price_is_indicative: bool,
    pub markup_percent: Decimal,
    #[serde(default)]
    pub proposed_price: Option<Decimal>,
    #[serde(default)]
    pub current_price: Option<Decimal>,
    pub status: ProposalStatus,
}

/// The proposal for a zone and a start date (OpenAPI schema `ZonePriceProposal`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ZonePriceProposal {
    pub valid_from: NaiveDate,
    pub rounding: Decimal,
    pub lines: Vec<PriceProposal>,
}

/// Which proposed prices to store (OpenAPI schema `ApplyProposalInput`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApplyProposalInput {
    #[serde(default)]
    pub valid_from: Option<NaiveDate>,
    #[serde(default)]
    pub product_ids: Option<Vec<Uuid>>,
    #[serde(default)]
    pub include_indicative: bool,
}

/// What applying a proposal did (OpenAPI schema `AppliedProposal`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppliedProposal {
    pub valid_from: NaiveDate,
    pub written: i64,
    pub skipped: i64,
}

impl Client {
    /// The price zones in sort order (`GET /api/v1/price-zones`).
    pub async fn list_price_zones(&self) -> Result<Vec<PriceZone>, ApiError> {
        self.get_json("/api/v1/price-zones", &()).await
    }

    /// Adds a zone (`POST /api/v1/price-zones`).
    pub async fn create_price_zone(&self, req: &PriceZoneInput) -> Result<PriceZone, ApiError> {
        self.post_json("/api/v1/price-zones", req).await
    }

    /// Changes a zone (`PUT /api/v1/price-zones/{id}`).
    pub async fn update_price_zone(
        &self,
        id: Uuid,
        req: &PriceZoneInput,
    ) -> Result<PriceZone, ApiError> {
        self.put_json(&format!("/api/v1/price-zones/{id}"), req)
            .await
    }

    /// Deletes a zone (`DELETE /api/v1/price-zones/{id}`); refused while prices or customers use it.
    pub async fn delete_price_zone(&self, id: Uuid) -> Result<(), ApiError> {
        self.delete_empty(&format!("/api/v1/price-zones/{id}"))
            .await
    }
    /// The zone's markups on supplier prices (`GET /api/v1/price-zones/{id}/supplier-markups`).
    pub async fn get_zone_markups(&self, id: Uuid) -> Result<ZoneMarkups, ApiError> {
        self.get_json(&format!("/api/v1/price-zones/{id}/supplier-markups"), &())
            .await
    }

    /// Replaces the zone's markups (`PUT /api/v1/price-zones/{id}/supplier-markups`).
    pub async fn put_zone_markups(
        &self,
        id: Uuid,
        req: &ZoneMarkupsInput,
    ) -> Result<ZoneMarkups, ApiError> {
        self.put_json(&format!("/api/v1/price-zones/{id}/supplier-markups"), req)
            .await
    }

    /// The zone prices the markups give
    /// (`GET /api/v1/price-zones/{id}/supplier-price-proposal`).
    pub async fn get_zone_price_proposal(
        &self,
        id: Uuid,
        valid_from: Option<NaiveDate>,
    ) -> Result<ZonePriceProposal, ApiError> {
        let query: Vec<(&str, String)> = valid_from
            .map(|d| ("valid_from", d.to_string()))
            .into_iter()
            .collect();
        self.get_json(
            &format!("/api/v1/price-zones/{id}/supplier-price-proposal"),
            &query,
        )
        .await
    }

    /// Stores proposed prices (`POST /api/v1/price-zones/{id}/supplier-price-proposal`).
    pub async fn apply_zone_price_proposal(
        &self,
        id: Uuid,
        req: &ApplyProposalInput,
    ) -> Result<AppliedProposal, ApiError> {
        self.post_json(
            &format!("/api/v1/price-zones/{id}/supplier-price-proposal"),
            req,
        )
        .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_input_with_null_multiplier() {
        let input = PriceZoneInput {
            code: "B".into(),
            name: "Export".into(),
            sort_order: 2,
            ..PriceZoneInput::default()
        };
        assert_eq!(
            serde_json::to_string(&input).unwrap(),
            r#"{"code":"B","name":"Export","sort_order":2,"default_multiplier":null,"default_rounding":null}"#
        );
        let z: PriceZone = serde_json::from_str(
            r#"{"id":"00000000-0000-0000-0000-000000000001","code":"A","name":"Home",
            "sort_order":0,"default_multiplier":"1.1500","default_rounding":"0.05"}"#,
        )
        .unwrap();
        assert_eq!(
            z.default_multiplier.unwrap().normalize().to_string(),
            "1.15"
        );
    }
}
