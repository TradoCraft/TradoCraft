//! Data import (`/api/v1/imports/...`): upload a file, preview it, map its columns (with saved
//! mappings), check it in a dry run and apply it, as background jobs with a history.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::client::Client;
use crate::custom_fields::CustomFieldEntity;
use crate::error::ApiError;

/// What kind of value a column holds (OpenAPI schema `ColumnKind`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ColumnKind {
    Text,
    Code,
    Decimal,
    Integer,
    Boolean,
    Date,
}

/// One column of an entity's import file (OpenAPI schema `ImportColumn`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImportColumn {
    pub name: String,
    pub kind: ColumnKind,
    /// Must have a value when the row creates a record.
    pub required: bool,
    /// A family `<name>_<language>` (one column per ISO 639-1 code).
    #[serde(default)]
    pub per_language: bool,
    /// A family `<name>_<key>`, one column per key in [`ImportDescription::families`].
    #[serde(default)]
    pub per_key: bool,
}

/// One key of a keyed column family (OpenAPI schema `FamilyMember`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FamilyMember {
    pub key: String,
    pub label: String,
    /// How a cell is written, e.g. `number (kW)` or `min..max`.
    pub hint: String,
}

/// The keys of a keyed column family (OpenAPI schema `ColumnFamily`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ColumnFamily {
    pub prefix: String,
    pub members: Vec<FamilyMember>,
}

/// How an import finds the stored record of a row (OpenAPI schema `MatchOn`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MatchOn {
    /// By the key columns.
    #[default]
    Key,
    /// By `(external_source, external_id)` when known, by the key otherwise.
    ExternalId,
}

impl MatchOn {
    /// The default, left out of a request.
    pub fn is_key(&self) -> bool {
        *self == MatchOn::Key
    }
}

/// An id a record had in another system (OpenAPI schema `ExternalRef`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExternalRef {
    pub id: Uuid,
    pub entity: String,
    pub record_id: Uuid,
    pub source: String,
    pub external_id: String,
    pub created_at: DateTime<Utc>,
}

/// A source label in use for an entity, with its number of references (OpenAPI schema
/// `ExternalSource`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExternalSource {
    pub source: String,
    pub count: i64,
}

/// An importable entity (OpenAPI schema `ImportDescription`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImportDescription {
    /// `customers`, `products`.
    pub key: String,
    pub audit_entity: String,
    /// The first column of the key; upserts match on the key.
    pub key_column: String,
    /// The columns that together identify a record.
    #[serde(default)]
    pub key_columns: Vec<String>,
    pub file_stem: String,
    pub columns: Vec<ImportColumn>,
    /// Groups of fields of which a new record needs at least one.
    #[serde(default)]
    pub required_any: Vec<Vec<String>>,
    /// The entity keeps external references (`external_id`, `external_source`).
    #[serde(default)]
    pub external_refs: bool,
    /// A row with an external id may leave out its key when the run matches on `external_id`.
    #[serde(default)]
    pub key_optional_with_external_id: bool,
    /// The keys of the keyed column families, for the caller's company.
    #[serde(default)]
    pub families: Vec<ColumnFamily>,
    /// The entity has custom fields (ADR 0118): `customer`, `contact`, `supplier` or `product`.
    /// A file or mapping may then use `cf_<key>` for each custom field of the company.
    #[serde(default)]
    pub custom_fields: Option<String>,
}

/// An uploaded file (OpenAPI schema `ImportFile`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImportFile {
    pub id: Uuid,
    pub filename: String,
    /// `csv`, `xlsx` or `ods`, detected from the content.
    pub format: String,
    pub size_bytes: i64,
    /// The sheets of a workbook in order; empty for CSV.
    pub sheets: Vec<String>,
}

/// The start of a file (OpenAPI schema `ImportPreview`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImportPreview {
    #[serde(default)]
    pub date_cells: Vec<String>,
    pub format: String,
    pub sheets: Vec<String>,
    #[serde(default)]
    pub sheet: Option<String>,
    pub header_row: u64,
    /// The header cells as written.
    pub columns: Vec<String>,
    /// Data rows in the file.
    pub row_count: u64,
    /// The first 20 data rows as text, in header order.
    pub rows: Vec<Vec<String>>,
}

/// One distinct value or value-label pair in an uploaded import file.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ColumnValue {
    pub value: String,
    pub label: Option<String>,
    pub rows: usize,
}

/// Distinct values or value-label pairs in first appearance order.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ColumnValues {
    pub values: Vec<ColumnValue>,
    /// The file contains more entries than the API can return in one response.
    pub truncated: bool,
}

/// One problem of an import (OpenAPI schema `StoredError`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoredError {
    pub row: u64,
    #[serde(default)]
    pub column: Option<String>,
    pub message: String,
    /// The column of the file the refused value came from.
    #[serde(default)]
    pub file_column: Option<String>,
    /// That cell as the file has it.
    #[serde(default)]
    pub value: Option<String>,
}

/// One import run (OpenAPI schema `ImportJob`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImportJob {
    pub id: Uuid,
    pub entity: String,
    pub filename: String,
    pub format: String,
    #[serde(default)]
    pub sheet: Option<String>,
    pub dry_run: bool,
    /// `queued`, `running`, `done`, `failed` or `cancelled`.
    pub status: String,
    /// While running: `reading`, `validating` or `writing`.
    #[serde(default)]
    pub phase: Option<String>,
    pub total_rows: i32,
    pub processed_rows: i32,
    pub created: i32,
    pub updated: i32,
    pub unchanged: i32,
    /// Rows left out by the conditions or the duplicate rule.
    #[serde(default)]
    pub skipped: i32,
    pub error_count: i32,
    /// The first 100 errors (none in the list endpoint).
    pub errors: Vec<StoredError>,
    /// Why a `failed` job could not be carried out.
    #[serde(default)]
    pub message: Option<String>,
    #[serde(default)]
    pub requested_by: Option<Uuid>,
    #[serde(default)]
    pub requested_by_name: Option<String>,
    pub created_at: DateTime<Utc>,
    #[serde(default)]
    pub started_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub finished_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub match_on: MatchOn,
}

impl ImportJob {
    /// A job that is not finished: it is polled until it is.
    pub fn is_active(&self) -> bool {
        self.status == "queued" || self.status == "running"
    }
}

/// A page of runs, newest first (OpenAPI schema `ImportJobPage`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImportJobPage {
    pub items: Vec<ImportJob>,
    pub total: i64,
}

/// One field of a mapping, fed by a file column or a fixed value (OpenAPI schema `ColumnPair`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ColumnPair {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub column: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
    pub field: String,
    /// Replaces the cells of `column` that match an entry (ADR 0119).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub translate: Option<Translate>,
    /// How `column` writes dates (`YYYY`, `YY`, `MM`, `M`, `DD`, `D`, separators, `[time]` at
    /// the end); the cells are rewritten as `YYYY-MM-DD`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub date_format: Option<String>,
    /// The cells of `column` are ids of another system; they become the keys of the records.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lookup: Option<Lookup>,
}

impl ColumnPair {
    /// A pair that feeds `field` from the file column `column`.
    pub fn column(column: impl Into<String>, field: impl Into<String>) -> Self {
        ColumnPair {
            column: Some(column.into()),
            value: None,
            field: field.into(),
            translate: None,
            date_format: None,
            lookup: None,
        }
    }

    /// A pair that gives `field` the fixed `value` in every row.
    pub fn value(value: impl Into<String>, field: impl Into<String>) -> Self {
        ColumnPair {
            column: None,
            value: Some(value.into()),
            field: field.into(),
            translate: None,
            date_format: None,
            lookup: None,
        }
    }
}

/// What happens to a non-empty cell that no entry matches (OpenAPI schema `Otherwise`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Otherwise {
    #[default]
    Keep,
    Empty,
    Error,
}

/// One entry of a translation (OpenAPI schema `TranslateEntry`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TranslateEntry {
    /// The cell to match, trimmed and without regard to case; empty matches an empty cell.
    pub from: String,
    /// What the cell becomes, exactly as written.
    pub to: String,
}

/// Replaces cell values by others (OpenAPI schema `Translate`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Translate {
    pub values: Vec<TranslateEntry>,
    #[serde(default)]
    pub otherwise: Otherwise,
}

/// Replaces the id another system gave to a record by its key (OpenAPI schema `Lookup`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Lookup {
    /// The import entity of the record, e.g. `customers`; it must keep external references.
    pub entity: String,
    /// The label of the other system (`external_source` of the references).
    pub source: String,
}

/// How a condition compares the cell of its column (OpenAPI schema `FilterOp`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FilterOp {
    Equals,
    NotEquals,
    Empty,
    NotEmpty,
}

/// A condition on a file column; a row for which it holds is skipped (OpenAPI schema `RowFilter`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RowFilter {
    pub column: String,
    pub op: FilterOp,
    /// Required for `equals` and `not_equals`, absent otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
}

/// What a run does with rows that have the same key (OpenAPI schema `OnDuplicate`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OnDuplicate {
    #[default]
    Error,
    First,
    Last,
}

impl OnDuplicate {
    fn is_error(&self) -> bool {
        *self == OnDuplicate::Error
    }
}

/// A saved column mapping (OpenAPI schema `ImportMapping`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImportMapping {
    pub id: Uuid,
    pub entity: String,
    pub name: String,
    pub columns: Vec<ColumnPair>,
    #[serde(default)]
    pub filters: Vec<RowFilter>,
    #[serde(default)]
    pub on_duplicate: OnDuplicate,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    #[serde(default)]
    pub match_on: MatchOn,
}

/// Saves a mapping; an existing one with the same name is replaced (OpenAPI schema `MappingInput`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MappingInput {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub supports_transforms: Option<bool>,
    pub entity: String,
    pub name: String,
    pub columns: Vec<ColumnPair>,
    /// None leaves the conditions of an existing mapping as they are (none for a new one); an
    /// empty list removes them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub filters: Option<Vec<RowFilter>>,
    /// None leaves the rule of an existing mapping as it is (`error` for a new one).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on_duplicate: Option<OnDuplicate>,
    /// None leaves the setting of an existing mapping as it is (`key` for a new one).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub match_on: Option<MatchOn>,
}

/// Starts a run (OpenAPI schema `CreateJob`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreateJob {
    pub file_id: Uuid,
    pub entity: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sheet: Option<String>,
    /// Absent: the header names the entity's columns exactly.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub columns: Option<Vec<ColumnPair>>,
    /// Validate and count only.
    pub dry_run: bool,
    /// Rows for which any condition holds are skipped.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub filters: Vec<RowFilter>,
    #[serde(default, skip_serializing_if = "OnDuplicate::is_error")]
    pub on_duplicate: OnDuplicate,
    /// `external_id` needs the field `external_id` in `columns`.
    #[serde(default, skip_serializing_if = "MatchOn::is_key")]
    pub match_on: MatchOn,
    /// Skip Zone prices rows whose product code cannot be matched.
    #[serde(default, skip_serializing_if = "is_false")]
    pub skip_unmatched_products: bool,
}

fn is_false(value: &bool) -> bool {
    !value
}

/// Query parameters of `GET /api/v1/imports/jobs`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct ListImportJobsParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<i64>,
}

#[derive(Debug, Serialize)]
struct FilenameQuery<'a> {
    filename: &'a str,
}

#[derive(Debug, Serialize)]
struct SheetQuery<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    sheet: Option<&'a str>,
}

#[derive(Debug, Serialize)]
struct ColumnValuesQuery<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    sheet: Option<&'a str>,
    column: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    label: Option<&'a str>,
    group_by_label: bool,
}

#[derive(Debug, Serialize)]
struct EntityQuery<'a> {
    entity: &'a str,
}

#[derive(Debug, Serialize)]
struct RecordQuery<'a> {
    entity: &'a str,
    record_id: Uuid,
}

/// What a pack is called (`PackInfo`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackInfo {
    pub code: String,
    pub name: String,
    pub version: String,
}

/// The part of a pack an item belongs to (`PackItemKind`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PackItemKind {
    ProductFamily,
    PriceZone,
    BaselineItemType,
    AttributeDefinition,
    MatchRule,
    ZoneMarkups,
    ImportMapping,
    Configurator,
    DocumentTemplate,
}

/// What a load did, or would do, with one item (`PackOutcome`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PackOutcome {
    Created,
    Updated,
    Unchanged,
    Error,
}

/// One item of a pack in the report of a load (`PackItem`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackItem {
    pub kind: PackItemKind,
    pub key: String,
    pub outcome: PackOutcome,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

/// The report of a load or of its dry run (`PackReport`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackReport {
    pub pack: PackInfo,
    pub dry_run: bool,
    pub applied: bool,
    pub created: u32,
    pub updated: u32,
    pub unchanged: u32,
    pub errors: u32,
    pub items: Vec<PackItem>,
}

/// A pack that was loaded into the company, with its last version (`LoadedPack`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LoadedPack {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub version: String,
    pub created: i32,
    pub updated: i32,
    pub unchanged: i32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub loaded_by: Option<Uuid>,
    pub loaded_at: DateTime<Utc>,
}

/// What an import of a profile does with a stored mapping of the same entity and name that
/// differs (`OnExistingMapping`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OnExistingMapping {
    Replace,
    Skip,
    #[default]
    Error,
}

/// What an import of a profile did, or would do, with one custom field (`ProfileFieldAction`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProfileFieldAction {
    Created,
    Unchanged,
    Conflict,
    WouldCreate,
}

/// What an import of a profile did, or would do, with one mapping (`ProfileMappingAction`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProfileMappingAction {
    Created,
    Replaced,
    Skipped,
    Unchanged,
    Conflict,
    WouldCreate,
    WouldReplace,
}

/// One custom field of a profile in the report of an import (`ProfileFieldReport`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProfileFieldReport {
    pub entity: CustomFieldEntity,
    pub key: String,
    pub action: ProfileFieldAction,
    /// Why there is a conflict, or what differs from the definition that was kept.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

/// One mapping of a profile in the report of an import (`ProfileMappingReport`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProfileMappingReport {
    pub entity: String,
    pub name: String,
    pub action: ProfileMappingAction,
    /// A mapping with this entity and name is stored in the company.
    pub exists: bool,
    pub problems: Vec<String>,
}

/// The report of an import of a profile or of its dry run (`ProfileImportReport`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProfileImportReport {
    pub name: String,
    pub dry_run: bool,
    /// False for a dry run and whenever `conflicts` is not 0: then nothing was stored.
    pub applied: bool,
    pub conflicts: u32,
    pub custom_fields: Vec<ProfileFieldReport>,
    pub mappings: Vec<ProfileMappingReport>,
    pub warnings: Vec<String>,
}

/// The saved mappings to export as a profile (`ProfileExportRequest`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProfileExportRequest {
    pub mapping_ids: Vec<Uuid>,
    /// `Import profile` when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

/// The body of an import of a profile (`ProfileImportRequest`). The profile goes as the document
/// that was exported: the server decides what a profile may hold.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProfileImportRequest {
    pub profile: serde_json::Value,
    pub dry_run: bool,
    /// `error` when absent.
    #[serde(default)]
    pub on_existing_mapping: OnExistingMapping,
}

/// One document template and whether the company has its own (`DocumentTemplateInfo`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DocumentTemplateInfo {
    pub name: String,
    pub custom: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<DateTime<Utc>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub updated_by: Option<Uuid>,
}

/// A document template with the source in use (`DocumentTemplate`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DocumentTemplate {
    pub name: String,
    pub custom: bool,
    pub source: String,
}

/// The source to store as the company's own (`DocumentTemplateInput`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DocumentTemplateInput {
    pub source: String,
}

#[derive(Serialize)]
struct ExportPackQuery<'a> {
    code: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    name: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    version: Option<&'a str>,
}

#[derive(Serialize)]
struct PreviewQuery<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    language: Option<&'a str>,
}

#[derive(Serialize)]
struct DryRunQuery {
    dry_run: bool,
}

impl Client {
    /// The packs loaded into the company (`GET /api/v1/packs`).
    pub async fn list_packs(&self) -> Result<Vec<LoadedPack>, ApiError> {
        self.get_json("/api/v1/packs", &()).await
    }

    /// The configuration of the company as a pack file (`GET /api/v1/packs/export`): the bytes
    /// as the server wrote them, indented and in a fixed order, ready to be saved.
    pub async fn export_pack(
        &self,
        code: &str,
        name: Option<&str>,
        version: Option<&str>,
    ) -> Result<Vec<u8>, ApiError> {
        self.get_bytes_with_query(
            "/api/v1/packs/export",
            &ExportPackQuery {
                code,
                name,
                version,
            },
        )
        .await
    }

    /// Loads a pack, or with `dry_run` only reports what a load would do
    /// (`POST /api/v1/packs/load`). The pack goes as the document the integrator wrote: the
    /// server decides what a pack may hold.
    pub async fn load_pack(
        &self,
        pack: &serde_json::Value,
        dry_run: bool,
    ) -> Result<PackReport, ApiError> {
        self.post_json_with_query("/api/v1/packs/load", &DryRunQuery { dry_run }, pack)
            .await
    }

    /// The document templates, each with whether the company has its own
    /// (`GET /api/v1/document-templates`).
    pub async fn list_document_templates(&self) -> Result<Vec<DocumentTemplateInfo>, ApiError> {
        self.get_json("/api/v1/document-templates", &()).await
    }

    /// One template with the source in use: the company's own or the shipped file
    /// (`GET /api/v1/document-templates/{name}`).
    pub async fn get_document_template(&self, name: &str) -> Result<DocumentTemplate, ApiError> {
        self.get_json(&format!("/api/v1/document-templates/{name}"), &())
            .await
    }

    /// Stores a source as the company's own (`PUT /api/v1/document-templates/{name}`).
    pub async fn put_document_template(
        &self,
        name: &str,
        input: &DocumentTemplateInput,
    ) -> Result<DocumentTemplate, ApiError> {
        self.put_json(&format!("/api/v1/document-templates/{name}"), input)
            .await
    }

    /// A PDF of a sample document made with a source that is not stored
    /// (`POST /api/v1/document-templates/{name}/preview`).
    pub async fn preview_document_template(
        &self,
        name: &str,
        input: &DocumentTemplateInput,
        language: Option<&str>,
    ) -> Result<Vec<u8>, ApiError> {
        self.post_json_bytes_with_query(
            &format!("/api/v1/document-templates/{name}/preview"),
            &PreviewQuery { language },
            input,
        )
        .await
    }

    /// Gives the company's own source up (`DELETE /api/v1/document-templates/{name}`).
    pub async fn delete_document_template(&self, name: &str) -> Result<(), ApiError> {
        self.delete_empty(&format!("/api/v1/document-templates/{name}"))
            .await
    }

    /// The entities the caller may import (`GET /api/v1/imports/entities`).
    pub async fn list_lookup_entities(&self) -> Result<Vec<ImportDescription>, ApiError> {
        self.get_json("/api/v1/imports/entities", &[("lookup", "true")])
            .await
    }

    pub async fn list_import_entities(&self) -> Result<Vec<ImportDescription>, ApiError> {
        self.get_json("/api/v1/imports/entities", &()).await
    }

    /// Uploads a file as raw bytes (`POST /api/v1/imports/files`).
    pub async fn upload_import_file(
        &self,
        filename: &str,
        bytes: Vec<u8>,
    ) -> Result<ImportFile, ApiError> {
        self.post_bytes("/api/v1/imports/files", &FilenameQuery { filename }, bytes)
            .await
    }

    /// The header and first rows of a file (`GET /api/v1/imports/files/{id}/preview`).
    pub async fn preview_import_file(
        &self,
        id: Uuid,
        sheet: Option<&str>,
    ) -> Result<ImportPreview, ApiError> {
        self.get_json(
            &format!("/api/v1/imports/files/{id}/preview"),
            &SheetQuery { sheet },
        )
        .await
    }

    /// Distinct entries from an entire uploaded file or sheet.
    ///
    /// When `group_by_label` is true, provide a label column to retain every distinct pairing.
    pub async fn import_file_column_values(
        &self,
        id: Uuid,
        sheet: Option<&str>,
        column: &str,
        label: Option<&str>,
        group_by_label: bool,
    ) -> Result<ColumnValues, ApiError> {
        self.get_json(
            &format!("/api/v1/imports/files/{id}/values"),
            &ColumnValuesQuery {
                sheet,
                column,
                label,
                group_by_label,
            },
        )
        .await
    }

    /// The chosen saved mappings as an import profile (`POST /api/v1/imports/profiles/export`):
    /// the bytes as the server wrote them, indented, ready to be saved.
    pub async fn export_import_profile(
        &self,
        req: &ProfileExportRequest,
    ) -> Result<Vec<u8>, ApiError> {
        self.post_json_bytes_with_query("/api/v1/imports/profiles/export", &(), req)
            .await
    }

    /// Imports a profile, or with `dry_run` only reports what an import would do
    /// (`POST /api/v1/imports/profiles/import`).
    pub async fn import_import_profile(
        &self,
        req: &ProfileImportRequest,
    ) -> Result<ProfileImportReport, ApiError> {
        self.post_json("/api/v1/imports/profiles/import", req).await
    }

    /// The saved mappings of every entity (`GET /api/v1/imports/mappings` without `entity`).
    pub async fn list_all_import_mappings(&self) -> Result<Vec<ImportMapping>, ApiError> {
        self.get_json("/api/v1/imports/mappings", &()).await
    }

    /// The saved mappings of an entity (`GET /api/v1/imports/mappings`).
    pub async fn list_import_mappings(&self, entity: &str) -> Result<Vec<ImportMapping>, ApiError> {
        self.get_json("/api/v1/imports/mappings", &EntityQuery { entity })
            .await
    }

    /// Saves a mapping (`PUT /api/v1/imports/mappings`).
    pub async fn save_import_mapping(&self, req: &MappingInput) -> Result<ImportMapping, ApiError> {
        self.put_json("/api/v1/imports/mappings", req).await
    }

    /// Deletes a saved mapping (`DELETE /api/v1/imports/mappings/{id}`).
    pub async fn delete_import_mapping(&self, id: Uuid) -> Result<(), ApiError> {
        self.delete_empty(&format!("/api/v1/imports/mappings/{id}"))
            .await
    }

    /// Starts a run (`POST /api/v1/imports/jobs`): a small file comes back finished (200), a
    /// larger one queued (202).
    pub async fn create_import_job(&self, req: &CreateJob) -> Result<ImportJob, ApiError> {
        self.post_json("/api/v1/imports/jobs", req).await
    }

    /// The runs of the company, newest first (`GET /api/v1/imports/jobs`).
    pub async fn list_import_jobs(
        &self,
        params: &ListImportJobsParams,
    ) -> Result<ImportJobPage, ApiError> {
        self.get_json("/api/v1/imports/jobs", params).await
    }

    /// One run with its progress and first errors (`GET /api/v1/imports/jobs/{id}`).
    pub async fn get_import_job(&self, id: Uuid) -> Result<ImportJob, ApiError> {
        self.get_json(&format!("/api/v1/imports/jobs/{id}"), &())
            .await
    }

    /// Cancels a queued run (`POST /api/v1/imports/jobs/{id}/cancel`); 409 once it is picked up.
    pub async fn cancel_import_job(&self, id: Uuid) -> Result<ImportJob, ApiError> {
        self.post_json(&format!("/api/v1/imports/jobs/{id}/cancel"), &())
            .await
    }

    /// The external references of a record (`GET /api/v1/external-refs`).
    pub async fn list_external_refs(
        &self,
        entity: &str,
        record_id: Uuid,
    ) -> Result<Vec<ExternalRef>, ApiError> {
        self.get_json("/api/v1/external-refs", &RecordQuery { entity, record_id })
            .await
    }

    /// The sources under which records of `entity` keep external references, with a count each
    /// (`GET /api/v1/external-refs/sources`).
    pub async fn list_external_ref_sources(
        &self,
        entity: &str,
    ) -> Result<Vec<ExternalSource>, ApiError> {
        self.get_json("/api/v1/external-refs/sources", &EntityQuery { entity })
            .await
    }

    /// Removes one external reference (`DELETE /api/v1/external-refs/{id}`).
    pub async fn delete_external_ref(&self, id: Uuid) -> Result<(), ApiError> {
        self.delete_empty(&format!("/api/v1/external-refs/{id}"))
            .await
    }

    /// The error report of a run as CSV bytes (`GET /api/v1/imports/jobs/{id}/errors`).
    pub async fn download_import_errors(&self, id: Uuid) -> Result<Vec<u8>, ApiError> {
        self.get_bytes(&format!("/api/v1/imports/jobs/{id}/errors"))
            .await
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Deserialize)]
pub struct ImportScript {
    pub id: String,
    pub label: String,
    pub inputs: Vec<ImportScriptField>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Deserialize)]
pub struct ImportScriptField {
    pub key: String,
    pub label: String,
    pub kind: ImportScriptInputKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ImportScriptInputKind {
    File,
    Date,
}

#[derive(Debug, Default, Serialize)]
pub struct ImportScriptInputs {
    pub files: std::collections::BTreeMap<String, uuid::Uuid>,
    pub dates: std::collections::BTreeMap<String, String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ImportScriptPreview {
    pub has_issues: bool,
    pub files: std::collections::BTreeMap<String, String>,
}

impl crate::Client {
    pub async fn list_import_scripts(&self) -> Result<Vec<ImportScript>, crate::ApiError> {
        self.get_json("/api/v1/imports/scripts", &()).await
    }

    pub async fn preview_import_script(
        &self,
        id: &str,
        inputs: &ImportScriptInputs,
    ) -> Result<ImportScriptPreview, crate::ApiError> {
        self.post_json(&format!("/api/v1/imports/scripts/{id}/preview"), inputs)
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_job_and_decodes_preview() {
        let job = CreateJob {
            file_id: Uuid::nil(),
            entity: "customers".into(),
            sheet: None,
            columns: None,
            dry_run: true,
            filters: Vec::new(),
            on_duplicate: OnDuplicate::Error,
            match_on: MatchOn::Key,
            skip_unmatched_products: false,
        };
        assert_eq!(
            serde_json::to_string(&job).unwrap(),
            r#"{"file_id":"00000000-0000-0000-0000-000000000000","entity":"customers","dry_run":true}"#
        );
        let skip_unmatched = CreateJob {
            entity: "zone_prices".into(),
            skip_unmatched_products: true,
            ..job.clone()
        };
        assert_eq!(
            serde_json::to_value(&skip_unmatched).unwrap()["skip_unmatched_products"],
            true
        );
        let filtered = CreateJob {
            filters: vec![RowFilter {
                column: "status".into(),
                op: FilterOp::NotEquals,
                value: Some("active".into()),
            }],
            on_duplicate: OnDuplicate::Last,
            ..job.clone()
        };
        let v = serde_json::to_value(&filtered).unwrap();
        assert_eq!(
            v["filters"],
            serde_json::json!([{"column": "status", "op": "not_equals", "value": "active"}])
        );
        assert_eq!(v["on_duplicate"], "last");
        let p: ImportPreview = serde_json::from_str(
            r#"{"format":"csv","sheets":[],"sheet":null,"header_row":1,"columns":["code","name"],
            "row_count":2,"rows":[["C1","A"],["C2","B"]]}"#,
        )
        .unwrap();
        assert_eq!(p.rows[1][1], "B");
        let d: ImportDescription = serde_json::from_str(
            r#"{"key":"customers","audit_entity":"customer","key_column":"code","file_stem":"customers",
            "columns":[{"name":"code","kind":"code","required":true}]}"#,
        )
        .unwrap();
        assert_eq!(d.columns[0].kind, ColumnKind::Code);
        assert!(!d.external_refs);
        let by_ref = CreateJob {
            match_on: MatchOn::ExternalId,
            ..job
        };
        assert!(serde_json::to_string(&by_ref)
            .unwrap()
            .contains(r#""match_on":"external_id""#));
    }

    #[test]
    fn mapping_input_leaves_out_only_what_is_not_set() {
        let keep = MappingInput {
            supports_transforms: None,
            entity: "customers".into(),
            name: "Mine".into(),
            columns: Vec::new(),
            filters: None,
            on_duplicate: None,
            match_on: None,
        };
        assert_eq!(
            serde_json::to_string(&keep).unwrap(),
            r#"{"entity":"customers","name":"Mine","columns":[]}"#
        );
        let reset = MappingInput {
            filters: Some(Vec::new()),
            on_duplicate: Some(OnDuplicate::Error),
            match_on: Some(MatchOn::Key),
            ..keep
        };
        let v = serde_json::to_value(&reset).unwrap();
        assert_eq!(v["filters"], serde_json::json!([]));
        assert_eq!(v["on_duplicate"], "error");
        assert_eq!(v["match_on"], "key");
    }
}
