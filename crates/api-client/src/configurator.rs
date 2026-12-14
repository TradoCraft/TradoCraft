//! Product configurator models, revisions and saved configurations.

use std::collections::BTreeMap;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

use crate::{ApiError, Client};

pub type FieldValues = BTreeMap<String, Value>;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ListConfigurationsParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_id: Option<Uuid>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfigurationSummary {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_name: Option<String>,
    pub id: Uuid,
    pub model_code: String,
    pub model_id: Uuid,
    pub model_name: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub newer_revision: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quotation_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quotation_number: Option<String>,
    pub revision: i32,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ConfigurationInput {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inputs: Option<Inputs>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub revision_id: Option<Uuid>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct Inputs {
    #[serde(default)]
    pub groups: BTreeMap<String, FieldValues>,
    #[serde(default)]
    pub items: BTreeMap<String, Vec<FieldValues>>,
    #[serde(default)]
    pub pins: Vec<Pin>,
    #[serde(default)]
    pub project: FieldValues,
    /// The solution chosen among the definition's alternatives; none: the recommended one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub solution: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Pin {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub calculated: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub row: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub table: Option<String>,
    pub value: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Configuration {
    pub created_at: DateTime<Utc>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_name: Option<String>,
    pub id: Uuid,
    pub inputs: Inputs,
    pub model_code: String,
    pub model_id: Uuid,
    pub model_name: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub newer_revision_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quotation_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quotation_number: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<Value>,
    pub revision: i32,
    pub revision_id: Uuid,
    pub revision_status: String,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct QuoteInput {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub purpose: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub valid_days: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfiguredImportResult {
    pub action: String,
    pub quotation: crate::sales::Quotation,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExpressionCheckInput {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub definition: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locals: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scope: Option<RuleScope>,
    pub source: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub table: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template: Option<bool>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RuleScope {
    #[serde(rename = "project")]
    Project,
    #[serde(rename = "group")]
    Group,
    #[serde(rename = "item")]
    Item,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExpressionCheckResult {
    pub errors: Vec<ExprError>,
    pub ok: bool,
    #[serde(rename = "type")]
    pub kind: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExprError {
    pub end: usize,
    pub message: String,
    pub start: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Signature {
    pub description: String,
    pub group: String,
    pub name: String,
    pub usage: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelSummary {
    pub active: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active_revision: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active_revision_id: Option<Uuid>,
    pub code: String,
    pub description: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub draft_revision: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub draft_revision_id: Option<Uuid>,
    pub id: Uuid,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_id: Option<Uuid>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewModelInput {
    pub code: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub definition: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub translations: Option<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Model {
    pub active: bool,
    pub code: String,
    pub created_at: DateTime<Utc>,
    pub description: String,
    pub id: Uuid,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_id: Option<Uuid>,
    pub revisions: Vec<RevisionSummary>,
    pub translations: Value,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RevisionSummary {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub activated_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub id: Uuid,
    pub model_id: Uuid,
    pub notes: String,
    pub revision: i32,
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelExport {
    pub definition: Value,
    pub format: String,
    pub format_version: i32,
    pub model: ExportedModel,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportedModel {
    pub code: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub translations: Option<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Revision {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub activated_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub definition: Value,
    pub errors: Vec<DefinitionError>,
    pub id: Uuid,
    pub model_code: String,
    pub model_id: Uuid,
    pub model_name: String,
    pub notes: String,
    pub revision: i32,
    pub status: String,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DefinitionError {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end: Option<usize>,
    pub message: String,
    pub path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start: Option<usize>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelUpdate {
    pub active: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub translations: Option<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewRevisionInput {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub copy_from: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RevisionUpdate {
    pub definition: Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct EvaluateConfigurationParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Evaluation {
    pub groups: Vec<GroupResult>,
    pub issues: Vec<Issue>,
    pub items: Vec<ItemTableResult>,
    pub lines: Vec<Line>,
    pub project: Vec<ValueResult>,
    pub steps: i64,
    /// The solution the values, lines and issues are of, in a definition with alternatives.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub solution: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub solutions: Vec<SolutionResult>,
}

/// One alternative solution of an evaluation (OpenAPI schema `SolutionResult`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SolutionResult {
    pub id: String,
    pub label: String,
    pub applicable: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub score: Option<String>,
    pub recommended: bool,
    pub selected: bool,
    pub errors: i64,
    pub lines: Vec<Line>,
    pub issues: Vec<Issue>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroupResult {
    pub name: String,
    pub values: Vec<ValueResult>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValueResult {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub calculated: Option<Value>,
    pub enabled: bool,
    pub kind: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub options: Option<Vec<Value>>,
    pub source: ValueSource,
    pub value: Value,
    pub visible: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ValueSource {
    #[serde(rename = "input")]
    Input,
    #[serde(rename = "default")]
    Default,
    #[serde(rename = "empty")]
    Empty,
    #[serde(rename = "hidden")]
    Hidden,
    #[serde(rename = "calculated")]
    Calculated,
    #[serde(rename = "pinned")]
    Pinned,
    #[serde(rename = "stale")]
    Stale,
    #[serde(rename = "error")]
    Error,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Issue {
    pub code: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub field: Option<String>,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rule: Option<String>,
    pub scope: String,
    pub severity: IssueSeverity,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum IssueSeverity {
    #[serde(rename = "error")]
    Error,
    #[serde(rename = "warning")]
    Warning,
    #[serde(rename = "info")]
    Info,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ItemTableResult {
    pub rows: Vec<ItemResult>,
    pub table: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ItemResult {
    pub group: String,
    pub index: usize,
    pub label: String,
    pub values: Vec<ValueResult>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Line {
    pub children: Vec<Line>,
    pub code: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comment: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub percent_base: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub percent_of_parent: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_name: Option<String>,
    pub quantity: String,
    pub rule: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub section: Option<String>,
    pub trace: Trace,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Trace {
    pub rule: String,
    pub rule_path: String,
    pub sources: Vec<TraceSource>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TraceSource {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub each: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    pub scope: String,
    pub values: Value,
}

impl Client {
    pub async fn list_configurations(
        &self,
        params: &ListConfigurationsParams,
    ) -> Result<Vec<ConfigurationSummary>, ApiError> {
        self.get_json("/api/v1/configurator/configurations", params)
            .await
    }

    pub async fn create_configuration(
        &self,
        input: &ConfigurationInput,
    ) -> Result<Configuration, ApiError> {
        self.post_json("/api/v1/configurator/configurations", input)
            .await
    }

    pub async fn get_configuration(&self, id: Uuid) -> Result<Configuration, ApiError> {
        self.get_json(&format!("/api/v1/configurator/configurations/{id}"), &())
            .await
    }

    pub async fn update_configuration(
        &self,
        id: Uuid,
        input: &ConfigurationInput,
    ) -> Result<Configuration, ApiError> {
        self.put_json(&format!("/api/v1/configurator/configurations/{id}"), input)
            .await
    }

    pub async fn delete_configuration(&self, id: Uuid) -> Result<(), ApiError> {
        self.delete_empty(&format!("/api/v1/configurator/configurations/{id}"))
            .await
    }

    pub async fn quote_configuration(
        &self,
        id: Uuid,
        input: &QuoteInput,
    ) -> Result<ConfiguredImportResult, ApiError> {
        self.post_json(
            &format!("/api/v1/configurator/configurations/{id}/quote"),
            input,
        )
        .await
    }

    pub async fn check_configurator_expression(
        &self,
        input: &ExpressionCheckInput,
    ) -> Result<ExpressionCheckResult, ApiError> {
        self.post_json("/api/v1/configurator/expressions/check", input)
            .await
    }

    pub async fn list_configurator_functions(&self) -> Result<Vec<Signature>, ApiError> {
        self.get_json("/api/v1/configurator/functions", &()).await
    }

    pub async fn list_configurator_models(&self) -> Result<Vec<ModelSummary>, ApiError> {
        self.get_json("/api/v1/configurator/models", &()).await
    }

    pub async fn create_configurator_model(
        &self,
        input: &NewModelInput,
    ) -> Result<Model, ApiError> {
        self.post_json("/api/v1/configurator/models", input).await
    }

    pub async fn import_configurator_model(
        &self,
        input: &ModelExport,
    ) -> Result<Revision, ApiError> {
        self.post_json("/api/v1/configurator/models/import", input)
            .await
    }

    pub async fn get_configurator_model(&self, id: Uuid) -> Result<Model, ApiError> {
        self.get_json(&format!("/api/v1/configurator/models/{id}"), &())
            .await
    }

    pub async fn update_configurator_model(
        &self,
        id: Uuid,
        input: &ModelUpdate,
    ) -> Result<Model, ApiError> {
        self.put_json(&format!("/api/v1/configurator/models/{id}"), input)
            .await
    }

    pub async fn create_configurator_revision(
        &self,
        id: Uuid,
        input: &NewRevisionInput,
    ) -> Result<Revision, ApiError> {
        self.post_json(
            &format!("/api/v1/configurator/models/{id}/revisions"),
            input,
        )
        .await
    }

    pub async fn get_configurator_revision(&self, id: Uuid) -> Result<Revision, ApiError> {
        self.get_json(&format!("/api/v1/configurator/revisions/{id}"), &())
            .await
    }

    pub async fn update_configurator_revision(
        &self,
        id: Uuid,
        input: &RevisionUpdate,
    ) -> Result<Revision, ApiError> {
        self.put_json(&format!("/api/v1/configurator/revisions/{id}"), input)
            .await
    }

    pub async fn activate_configurator_revision(&self, id: Uuid) -> Result<Revision, ApiError> {
        self.post_without_body(&format!("/api/v1/configurator/revisions/{id}/activate"))
            .await
    }

    pub async fn evaluate_configuration(
        &self,
        id: Uuid,
        params: &EvaluateConfigurationParams,
        input: &Inputs,
    ) -> Result<Evaluation, ApiError> {
        self.post_json_with_query(
            &format!("/api/v1/configurator/revisions/{id}/evaluate"),
            params,
            input,
        )
        .await
    }

    pub async fn export_configurator_revision(&self, id: Uuid) -> Result<ModelExport, ApiError> {
        self.get_json(&format!("/api/v1/configurator/revisions/{id}/export"), &())
            .await
    }
}
