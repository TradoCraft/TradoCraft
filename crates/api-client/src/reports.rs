//! Custom reports, result sets and delivery schedules.

use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

use crate::{ApiError, Client};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SavedReport {
    pub created_at: DateTime<Utc>,
    pub definition: ReportDefinition,
    pub description: String,
    pub id: Uuid,
    pub mine: bool,
    pub name: String,
    pub object: String,
    pub owner_id: Uuid,
    pub owner_name: String,
    pub shared: bool,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ReportDefinition {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chart: Option<ReportChart>,
    pub columns: Vec<ReportColumn>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter_logic: Option<ReportLogic>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filters: Option<Vec<ReportFilter>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group_by: Option<Vec<ReportGroupBy>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub joins: Option<Vec<String>>,
    pub object: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<Vec<ReportSort>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReportChart {
    pub kind: ReportChartKind,
    pub x: String,
    pub y: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReportChartKind {
    #[serde(rename = "bar")]
    Bar,
    #[serde(rename = "line")]
    Line,
    #[serde(rename = "pie")]
    Pie,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReportColumn {
    pub field: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<ReportSummary>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReportSummary {
    #[serde(rename = "count")]
    Count,
    #[serde(rename = "sum")]
    Sum,
    #[serde(rename = "avg")]
    Avg,
    #[serde(rename = "min")]
    Min,
    #[serde(rename = "max")]
    Max,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReportLogic {
    #[serde(rename = "and")]
    And,
    #[serde(rename = "or")]
    Or,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReportFilter {
    pub field: String,
    pub op: ReportOp,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<Value>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReportOp {
    #[serde(rename = "eq")]
    Eq,
    #[serde(rename = "ne")]
    Ne,
    #[serde(rename = "gt")]
    Gt,
    #[serde(rename = "gte")]
    Gte,
    #[serde(rename = "lt")]
    Lt,
    #[serde(rename = "lte")]
    Lte,
    #[serde(rename = "contains")]
    Contains,
    #[serde(rename = "starts_with")]
    StartsWith,
    #[serde(rename = "in")]
    In,
    #[serde(rename = "is_null")]
    IsNull,
    #[serde(rename = "not_null")]
    NotNull,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReportGroupBy {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bucket: Option<ReportBucket>,
    pub field: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReportBucket {
    #[serde(rename = "day")]
    Day,
    #[serde(rename = "month")]
    Month,
    #[serde(rename = "year")]
    Year,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReportSort {
    pub column: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dir: Option<ReportDir>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReportDir {
    #[serde(rename = "asc")]
    Asc,
    #[serde(rename = "desc")]
    Desc,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SavedReportInput {
    pub definition: ReportDefinition,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shared: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReportCatalog {
    pub links: Vec<ReportCatalogLink>,
    pub objects: Vec<ReportCatalogObject>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReportCatalogLink {
    pub a: String,
    pub b: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReportCatalogObject {
    pub fields: Vec<ReportCatalogField>,
    pub label: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReportCatalogField {
    pub count_only: bool,
    pub label: String,
    pub name: String,
    #[serde(rename = "type")]
    pub kind: ReportFieldType,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReportFieldType {
    #[serde(rename = "text")]
    Text,
    #[serde(rename = "number")]
    Number,
    #[serde(rename = "date")]
    Date,
    #[serde(rename = "datetime")]
    Datetime,
    #[serde(rename = "bool")]
    Bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReportRunRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub as_of: Option<String>,
    pub definition: ReportDefinition,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReportRunResult {
    pub as_of: NaiveDate,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chart: Option<ReportChart>,
    pub columns: Vec<ReportRunColumn>,
    pub rows: Vec<Vec<Value>>,
    pub total: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub totals: Option<Vec<Value>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReportRunColumn {
    pub key: String,
    pub kind: ReportColumnKind,
    pub label: String,
    #[serde(rename = "type")]
    pub field_type: ReportFieldType,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReportColumnKind {
    #[serde(rename = "plain")]
    Plain,
    #[serde(rename = "group")]
    Group,
    #[serde(rename = "summary")]
    Summary,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ExportReportParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub as_of: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RunReportParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub as_of: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReportSchedule {
    pub active: bool,
    pub addresses: Vec<String>,
    pub created_at: DateTime<Utc>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub day_of_month: Option<i32>,
    pub format: String,
    pub frequency: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub financial: Option<FinancialReportSpec>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub helpdesk: Option<HelpdeskReportSpec>,
    pub id: Uuid,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_error: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_run_at: Option<DateTime<Utc>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_status: Option<String>,
    pub name: String,
    pub next_run_at: DateTime<Utc>,
    pub owner_id: Uuid,
    pub owner_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub report_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub report_name: Option<String>,
    pub send_time: String,
    pub source: String,
    pub time_zone: String,
    pub updated_at: DateTime<Utc>,
    pub user_ids: Vec<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub weekday: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HelpdeskReportSpec {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owner_id: Option<Uuid>,
    pub period: String,
    pub table: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub team_id: Option<Uuid>,
}

/// A financial report over periods that are counted from the day it is sent.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FinancialReportSpec {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub analytic_account_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub compare: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dimension_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub layout_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lines_only: Option<bool>,
    pub period: String,
    pub report: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReportScheduleInput {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub addresses: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub day_of_month: Option<i32>,
    pub format: String,
    pub frequency: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub financial: Option<FinancialReportSpec>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub helpdesk: Option<HelpdeskReportSpec>,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub report_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub send_time: Option<String>,
    pub source: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_zone: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_ids: Option<Vec<Uuid>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub weekday: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SendNowResult {
    pub mails: i64,
}

impl Client {
    pub async fn list_reports(&self) -> Result<Vec<SavedReport>, ApiError> {
        self.get_json("/api/v1/custom-reports", &()).await
    }

    pub async fn create_report(&self, input: &SavedReportInput) -> Result<SavedReport, ApiError> {
        self.post_json("/api/v1/custom-reports", input).await
    }

    /// The objects and fields a report can use, with their names in `language`.
    pub async fn report_catalog(&self, language: &str) -> Result<ReportCatalog, ApiError> {
        self.get_json("/api/v1/custom-reports/catalog", &[("language", language)])
            .await
    }

    pub async fn run_report_definition(
        &self,
        input: &ReportRunRequest,
    ) -> Result<ReportRunResult, ApiError> {
        self.post_json("/api/v1/custom-reports/run", input).await
    }

    pub async fn get_report(&self, id: Uuid) -> Result<SavedReport, ApiError> {
        self.get_json(&format!("/api/v1/custom-reports/{id}"), &())
            .await
    }

    pub async fn update_report(
        &self,
        id: Uuid,
        input: &SavedReportInput,
    ) -> Result<SavedReport, ApiError> {
        self.put_json(&format!("/api/v1/custom-reports/{id}"), input)
            .await
    }

    pub async fn delete_report(&self, id: Uuid) -> Result<(), ApiError> {
        self.delete_empty(&format!("/api/v1/custom-reports/{id}"))
            .await
    }

    pub async fn export_report(
        &self,
        id: Uuid,
        params: &ExportReportParams,
    ) -> Result<Vec<u8>, ApiError> {
        self.get_bytes_with_query(&format!("/api/v1/custom-reports/{id}/export"), params)
            .await
    }

    pub async fn run_report(
        &self,
        id: Uuid,
        params: &RunReportParams,
    ) -> Result<ReportRunResult, ApiError> {
        self.get_json(&format!("/api/v1/custom-reports/{id}/run"), params)
            .await
    }

    pub async fn list_report_schedules(&self) -> Result<Vec<ReportSchedule>, ApiError> {
        self.get_json("/api/v1/report-schedules", &()).await
    }

    pub async fn create_report_schedule(
        &self,
        input: &ReportScheduleInput,
    ) -> Result<ReportSchedule, ApiError> {
        self.post_json("/api/v1/report-schedules", input).await
    }

    pub async fn update_report_schedule(
        &self,
        id: Uuid,
        input: &ReportScheduleInput,
    ) -> Result<ReportSchedule, ApiError> {
        self.put_json(&format!("/api/v1/report-schedules/{id}"), input)
            .await
    }

    pub async fn delete_report_schedule(&self, id: Uuid) -> Result<(), ApiError> {
        self.delete_empty(&format!("/api/v1/report-schedules/{id}"))
            .await
    }

    pub async fn send_report_schedule(&self, id: Uuid) -> Result<SendNowResult, ApiError> {
        self.post_without_body(&format!("/api/v1/report-schedules/{id}/send"))
            .await
    }
}
