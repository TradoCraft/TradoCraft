//! Mrp API types and endpoints.

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{ApiError, Client};

/// A proposal to buy or build.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MrpProposal {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub converted_at: Option<chrono::DateTime<chrono::Utc>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub converted_to: Option<Uuid>,
    pub id: Uuid,
    pub kind: String,
    pub late: bool,
    pub need_date: chrono::NaiveDate,
    pub order_date: chrono::NaiveDate,
    pub pegging: Vec<MrpPeg>,
    pub product_code: String,
    pub product_id: Uuid,
    pub product_name: String,
    pub quantity: String,
    pub reason: String,
    pub run_id: Uuid,
    pub run_number: String,
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub supplier_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub supplier_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_kind: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_order_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_order_number: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_order_status: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub current_date: Option<chrono::NaiveDate>,
}

/// What a proposed quantity is for.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MrpPeg {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<Uuid>,
    pub kind: String,
    pub number: String,
    pub quantity: String,
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct ListMrpProposalsParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub run_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub after: Option<Uuid>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MrpConversion {
    pub converted_to: Uuid,
    pub number: String,
    pub proposal: MrpProposal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MrpConvertInput {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub division_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub supplier_id: Option<Uuid>,
}

/// A planning run.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MrpRun {
    pub automatic: bool,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub horizon_days: i32,
    pub id: Uuid,
    pub number: String,
    pub planned_on: chrono::NaiveDate,
    pub proposals: i32,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RunMode {
    Regenerative,
    NetChange,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MrpRunInput {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub horizon_days: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<RunMode>,
}

/// What the company expects to sell of a product in a period.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MrpForecast {
    pub id: Uuid,
    pub notes: String,
    pub period_end: NaiveDate,
    pub period_start: NaiveDate,
    pub product_code: String,
    pub product_id: Uuid,
    pub product_name: String,
    pub quantity: String,
    pub remaining: String,
    pub sold: String,
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct ListMrpForecastsParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub past: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub after: Option<Uuid>,
}

/// A period, both days included, and what is expected to be sold in it.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MrpForecastPeriod {
    pub period_end: NaiveDate,
    pub period_start: NaiveDate,
    pub quantity: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MrpForecastInput {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    pub periods: Vec<MrpForecastPeriod>,
    pub product_id: Uuid,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MrpForecastUpdate {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    pub period_end: NaiveDate,
    pub period_start: NaiveDate,
    pub quantity: String,
}

impl Client {
    /// `GET /api/v1/mrp/forecasts`.
    pub async fn list_mrp_forecasts(
        &self,
        params: &ListMrpForecastsParams,
    ) -> Result<Vec<MrpForecast>, ApiError> {
        self.get_json("/api/v1/mrp/forecasts", params).await
    }

    /// `POST /api/v1/mrp/forecasts`.
    pub async fn create_mrp_forecasts(
        &self,
        body: &MrpForecastInput,
    ) -> Result<Vec<MrpForecast>, ApiError> {
        self.post_json("/api/v1/mrp/forecasts", body).await
    }

    /// `PUT /api/v1/mrp/forecasts/{id}`.
    pub async fn update_mrp_forecast(
        &self,
        id: Uuid,
        body: &MrpForecastUpdate,
    ) -> Result<MrpForecast, ApiError> {
        self.put_json(&format!("/api/v1/mrp/forecasts/{id}"), body)
            .await
    }

    /// `DELETE /api/v1/mrp/forecasts/{id}`.
    pub async fn delete_mrp_forecast(&self, id: Uuid) -> Result<(), ApiError> {
        self.delete_empty(&format!("/api/v1/mrp/forecasts/{id}"))
            .await
    }

    /// `GET /api/v1/mrp/proposals`.
    pub async fn list_mrp_proposals(
        &self,
        params: &ListMrpProposalsParams,
    ) -> Result<Vec<MrpProposal>, ApiError> {
        self.get_json("/api/v1/mrp/proposals", params).await
    }

    /// `POST /api/v1/mrp/proposals/{id}/convert`.
    pub async fn convert_mrp_proposal(
        &self,
        id: Uuid,
        body: &MrpConvertInput,
    ) -> Result<MrpConversion, ApiError> {
        self.post_json(&format!("/api/v1/mrp/proposals/{id}/convert"), body)
            .await
    }

    /// `POST /api/v1/mrp/proposals/{id}/dismiss`.
    pub async fn dismiss_mrp_proposal(&self, id: Uuid) -> Result<MrpProposal, ApiError> {
        self.post_without_body(&format!("/api/v1/mrp/proposals/{id}/dismiss"))
            .await
    }

    /// `GET /api/v1/mrp/runs`.
    pub async fn list_mrp_runs(&self) -> Result<Vec<MrpRun>, ApiError> {
        self.get_json("/api/v1/mrp/runs", &()).await
    }

    /// `POST /api/v1/mrp/runs`.
    pub async fn start_mrp_run(&self, body: &MrpRunInput) -> Result<MrpRun, ApiError> {
        self.post_json("/api/v1/mrp/runs", body).await
    }
}
