//! HTTP endpoints of the import admin screen (ADR 0067 section 5). All need `imports.admin`;
//! running a job also needs the write permission of the entity. Everything is scoped to the
//! caller's company: another company's file, mapping or job is a 404.

use axum::body::Bytes;
use axum::extract::{DefaultBodyLimit, Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::Json;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgPool};
use tradocraft_core::audit;
use tradocraft_core::csv_io::{self, RowError};
use tradocraft_core::files::clean_filename;
use tradocraft_core::import::{
    download, read_raw, sheet_names, write, BinaryFile, ExportParams, Format, ImportDescription,
    Limits, MatchOn, OnDuplicate, RowFilter, EXTERNAL_ID,
};
use tradocraft_core::{new_id, AppError, AppResult, AppState, CurrentUser, Permission};
use utoipa::{IntoParams, ToSchema};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use uuid::Uuid;

use crate::mapping::{self, ColumnPair};
use crate::registry;
use crate::run::{self, StoredError};

type ErrorBody = tradocraft_core::error::ErrorBody;

const PREVIEW_ROWS: usize = 20;
/// Most distinct values answered by [`column_values`].
const MAX_VALUES: usize = 500;
const JOB_ERRORS_SHOWN: i64 = 100;
const STATUSES: [&str; 5] = ["queued", "running", "done", "failed", "cancelled"];

// ---------------------------------------------------------------------------------------------
// Types
// ---------------------------------------------------------------------------------------------

/// An uploaded file.
#[derive(Debug, Serialize, ToSchema)]
pub struct ImportFile {
    pub id: Uuid,
    pub filename: String,
    /// `csv`, `xlsx` or `ods`, detected from the content.
    pub format: String,
    pub size_bytes: i64,
    /// The sheets of a workbook in order; empty for CSV.
    pub sheets: Vec<String>,
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct UploadParams {
    /// The original file name.
    pub filename: Option<String>,
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct PreviewParams {
    /// The sheet to read; the first one when absent. Ignored for CSV.
    pub sheet: Option<String>,
}

/// The start of a file as the person will see it.
#[derive(Debug, Serialize, ToSchema)]
pub struct ImportPreview {
    /// Spreadsheet dates and date-times, as zero-based row:column positions in rows.
    #[serde(default)]
    pub date_cells: Vec<String>,
    pub format: String,
    pub sheets: Vec<String>,
    /// The sheet that was read; null for CSV.
    pub sheet: Option<String>,
    /// The row of the header in the file.
    pub header_row: usize,
    /// The header cells as written.
    pub columns: Vec<String>,
    /// Data rows in the file.
    pub row_count: usize,
    /// The first 20 data rows as text, in header order.
    pub rows: Vec<Vec<String>>,
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct ValuesParams {
    /// The sheet to read; the first one when absent. Ignored for CSV.
    pub sheet: Option<String>,
    /// The file column whose distinct values are answered (header compared trimmed and
    /// case-insensitively).
    pub column: String,
    /// Another file column: each value gets the first non-empty cell of it on a row with that
    /// value, e.g. a name to propose for a code.
    pub label: Option<String>,
    /// Return one entry per distinct pair, including pairs whose label cell is empty.
    #[serde(default)]
    pub group_by_label: bool,
}

/// One distinct value or value-label pair.
#[derive(Debug, Serialize, ToSchema)]
pub struct ColumnValue {
    /// The cell as text, trimmed.
    pub value: String,
    /// The paired label in grouped mode, otherwise the first non-empty label for this value.
    /// Null when the applicable label is empty or when no label column was requested.
    pub label: Option<String>,
    /// Rows represented by this entry.
    pub rows: usize,
}

/// Distinct values or value-label pairs, in order of first appearance.
#[derive(Debug, Serialize, ToSchema)]
pub struct ColumnValues {
    pub values: Vec<ColumnValue>,
    /// More than 500 distinct entries: only the first 500 are listed.
    pub truncated: bool,
}

/// A saved column mapping.
#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct ImportMapping {
    pub id: Uuid,
    pub entity: String,
    pub name: String,
    #[sqlx(json)]
    pub columns: Vec<ColumnPair>,
    /// Conditions that skip a row of the file (absent from older servers: none).
    #[serde(default)]
    #[sqlx(json)]
    pub filters: Vec<RowFilter>,
    /// What to do with rows that have the same key (absent from older servers: `error`).
    #[serde(default)]
    #[sqlx(try_from = "String")]
    pub on_duplicate: OnDuplicate,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    /// How a run with this mapping matches rows (ADR 0103).
    #[serde(default)]
    #[sqlx(try_from = "String")]
    pub match_on: MatchOn,
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct MappingQuery {
    /// Only the mappings of this entity.
    pub entity: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct MappingInput {
    /// Set when the editor understands transforms and can intentionally remove them.
    #[serde(default)]
    pub supports_transforms: bool,
    pub entity: String,
    /// Saving under an existing name replaces that mapping.
    pub name: String,
    pub columns: Vec<ColumnPair>,
    /// Conditions that skip a row; absent keeps those of an existing mapping, `[]` removes them.
    #[serde(default)]
    pub filters: Option<Vec<RowFilter>>,
    /// The rule for duplicate keys; absent keeps that of an existing mapping (`error` if new).
    #[serde(default)]
    pub on_duplicate: Option<OnDuplicate>,
    /// How runs match rows (ADR 0103); absent keeps it (`key` if new or `external_id` unmapped).
    #[serde(default)]
    pub match_on: Option<MatchOn>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateJob {
    pub file_id: Uuid,
    pub entity: String,
    /// The sheet of a workbook; the first one when absent.
    pub sheet: Option<String>,
    /// `file column -> field` pairs; absent or empty means the header names our columns exactly.
    pub columns: Option<Vec<ColumnPair>>,
    /// Validate and count only.
    pub dry_run: bool,
    /// Rows for which any of these conditions holds are skipped: not checked, not imported.
    #[serde(default)]
    pub filters: Vec<RowFilter>,
    /// What to do with rows that have the same key: `error` (default) reports them, `first` or
    /// `last` uses that row and skips the others.
    #[serde(default)]
    pub on_duplicate: OnDuplicate,
    /// How rows find their stored record; `key` when absent. `external_id` needs the field
    /// `external_id` in the mapping (ADR 0103).
    #[serde(default)]
    pub match_on: MatchOn,
    /// For Zone prices only, omit rows that refer to a product code that is not in TradoCraft.
    #[serde(default)]
    pub skip_unmatched_products: bool,
}

/// One import run.
#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct ImportJob {
    pub id: Uuid,
    pub entity: String,
    pub filename: String,
    pub format: String,
    pub sheet: Option<String>,
    pub dry_run: bool,
    /// `queued`, `running`, `done`, `failed` or `cancelled`.
    pub status: String,
    /// While running: `reading`, `validating` or `writing`.
    pub phase: Option<String>,
    pub total_rows: i32,
    pub processed_rows: i32,
    pub created: i32,
    pub updated: i32,
    pub unchanged: i32,
    /// Rows left out by the conditions of the run or by its duplicate rule (absent from older
    /// servers: 0).
    #[serde(default)]
    pub skipped: i32,
    /// All errors found; `errors` holds the first 100 (the list endpoint none), the CSV all that
    /// were kept (at most 10 000).
    pub error_count: i32,
    #[sqlx(json)]
    pub errors: Vec<StoredError>,
    /// Why a `failed` job could not be carried out.
    pub message: Option<String>,
    pub requested_by: Option<Uuid>,
    pub requested_by_name: Option<String>,
    pub created_at: DateTime<Utc>,
    pub started_at: Option<DateTime<Utc>>,
    pub finished_at: Option<DateTime<Utc>>,
    /// How the rows found their stored record (ADR 0103).
    #[serde(default)]
    #[sqlx(try_from = "String")]
    pub match_on: MatchOn,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ImportJobPage {
    pub items: Vec<ImportJob>,
    pub total: i64,
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct JobListParams {
    /// Only jobs in this status.
    pub status: Option<String>,
    /// Page size, 50 by default, at most 200.
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

// ---------------------------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------------------------

fn admin(user: &CurrentUser) -> AppResult<()> {
    user.require(Permission::ImportsAdmin)
}

/// The keys of the entities whose runs the caller may see: a run shows the rows and errors of
/// its entity, so it needs that entity's read permission, not only the import screen's.
fn readable_entities(user: &CurrentUser) -> Vec<String> {
    registry::entities()
        .into_iter()
        .filter(|e| user.can(e.read_permission()))
        .map(|e| e.describe().key.clone())
        .collect()
}

fn messages(errors: &[RowError]) -> String {
    errors
        .iter()
        .map(|e| e.message.as_str())
        .collect::<Vec<_>>()
        .join("; ")
}

fn refused(errors: Vec<RowError>) -> AppError {
    AppError::Validation(messages(&errors))
}

fn blocking_failed(e: tokio::task::JoinError) -> AppError {
    AppError::Internal(e.into())
}

fn trim_sheet(sheet: Option<String>) -> Option<String> {
    sheet
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

/// A name safe to show: no path, no control characters; a default when nothing is left.
fn file_name(raw: Option<&str>, format: Format) -> String {
    let default = format!("import.{}", format.extension());
    let raw = raw.unwrap_or("").trim();
    let cleaned = clean_filename(raw, "");
    // `clean_filename` answers an empty name with a photo name; this is not a photo.
    if raw.is_empty() || (cleaned == "photo.jpg" && raw != "photo.jpg") {
        default
    } else {
        cleaned
    }
}

pub(crate) struct StoredFile {
    filename: String,
    pub(crate) format: String,
    pub(crate) size_bytes: i64,
}

pub(crate) async fn file_meta(db: &PgPool, company_id: Uuid, id: Uuid) -> AppResult<StoredFile> {
    let row: Option<(String, String, i64)> = sqlx::query_as(
        "SELECT filename, format, size_bytes FROM core.import_files
         WHERE id = $1 AND company_id = $2",
    )
    .bind(id)
    .bind(company_id)
    .fetch_optional(db)
    .await?;
    let (filename, format, size_bytes) = row.ok_or(AppError::NotFound("import file"))?;
    Ok(StoredFile {
        filename,
        format,
        size_bytes,
    })
}

pub(crate) async fn file_bytes(
    db: &PgPool,
    blobs: &tradocraft_core::BlobStore,
    company_id: Uuid,
    id: Uuid,
) -> AppResult<Vec<u8>> {
    let key: String = sqlx::query_scalar(
        "SELECT storage_key FROM core.import_files WHERE id = $1 AND company_id = $2",
    )
    .bind(id)
    .bind(company_id)
    .fetch_optional(db)
    .await?
    .ok_or(AppError::NotFound("import file"))?;
    blobs.get(&key).await
}

const SELECT_JOB: &str =
    "SELECT j.id, j.entity, j.filename, j.format, j.sheet, j.dry_run, j.status,
        j.phase, j.total_rows, j.processed_rows, j.created_count AS created,
        j.updated_count AS updated, j.unchanged_count AS unchanged,
        j.skipped_count AS skipped, j.error_count,
        {errors} AS errors, j.message, j.requested_by, u.display_name AS requested_by_name,
        j.created_at, j.started_at, j.finished_at, j.match_on
     FROM core.import_jobs j LEFT JOIN core.users u ON u.id = j.requested_by";

fn select_job(with_errors: bool) -> String {
    let errors = if with_errors {
        format!(
            "jsonb_path_query_array(j.errors, '$[0 to {}]')",
            JOB_ERRORS_SHOWN - 1
        )
    } else {
        "'[]'::jsonb".to_string()
    };
    SELECT_JOB.replace("{errors}", &errors)
}

/// A run the caller may see (see [`readable_entities`]); any other is not found.
async fn visible_job(db: &PgPool, user: &CurrentUser, id: Uuid) -> AppResult<ImportJob> {
    let job = fetch_job(db, user.company_id, id).await?;
    let readable = readable_entities(user);
    let allowed: bool = sqlx::query_scalar(
        "SELECT NOT EXISTS (SELECT 1 FROM jsonb_array_elements(j.columns) c
         WHERE c->'lookup'->>'entity' IS NOT NULL AND NOT (c->'lookup'->>'entity' = ANY($2)))
         FROM core.import_jobs j WHERE j.id = $1 AND j.company_id = $3",
    )
    .bind(id)
    .bind(&readable)
    .bind(user.company_id)
    .fetch_one(db)
    .await?;
    if allowed && readable.contains(&job.entity) {
        Ok(job)
    } else {
        Err(AppError::NotFound("import job"))
    }
}

async fn fetch_job(db: &PgPool, company_id: Uuid, id: Uuid) -> AppResult<ImportJob> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{} WHERE j.id = $1 AND j.company_id = $2",
        select_job(true)
    )))
    .bind(id)
    .bind(company_id)
    .fetch_optional(db)
    .await?
    .ok_or(AppError::NotFound("import job"))
}

// ---------------------------------------------------------------------------------------------
// Entities and files
// ---------------------------------------------------------------------------------------------

#[derive(Deserialize, IntoParams)]
pub struct EntityQuery {
    /// Only list readable external-reference targets for a lookup.
    pub lookup: Option<bool>,
}

/// The entities the caller may import, with their columns.
#[utoipa::path(get, path = "/imports/entities", tag = "imports", operation_id = "list_import_entities", params(EntityQuery),
    responses((status = 200, body = Vec<ImportDescription>), (status = 403, body = ErrorBody)))]
async fn list_entities(
    Query(q): Query<EntityQuery>,
    State(state): State<AppState>,
    user: CurrentUser,
) -> AppResult<Json<Vec<ImportDescription>>> {
    admin(&user)?;
    let mut out = Vec::new();
    for entity in registry::entities() {
        if q.lookup.unwrap_or_default() {
            if entity.external_refs() && user.can(entity.read_permission()) {
                out.push(entity.describe().clone());
            }
        } else if user.can(entity.write_permission()) {
            out.push(entity.describe_for(&state.db, &user).await?);
        }
    }
    Ok(Json(out))
}

/// Exports the entity in import columns (CSV, XLSX or ODS). Requires read permission.
/// Contact exports include people without an email and omit external references.
/// Before re-import, omit those rows or supply their existing external source and ID and match by external ID.
#[utoipa::path(get, path = "/imports/entities/{key}/export", tag = "imports", operation_id = "export_import_entity",
    params(("key" = String, Path), ExportParams),
    responses((status = 200, content(
            (String = "text/csv"),
            (inline(BinaryFile) = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"),
            (inline(BinaryFile) = "application/vnd.oasis.opendocument.spreadsheet"))),
        (status = 403, body = ErrorBody), (status = 404, body = ErrorBody)))]
async fn export_entity(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(key): Path<String>,
    Query(p): Query<ExportParams>,
) -> AppResult<(HeaderMap, Vec<u8>)> {
    admin(&user)?;
    let entity = registry::entity(key.trim()).ok_or(AppError::NotFound("importable entity"))?;
    let format = Format::from(p.format.unwrap_or_default());
    let export = entity.export(&state.db, &user).await?;
    let stem = entity.describe().file_stem.clone();
    let sheet = stem.clone();
    let body = tokio::task::spawn_blocking(move || {
        let header: Vec<&str> = export.header.iter().map(String::as_str).collect();
        write(format, &sheet, &header, export.rows)
    })
    .await
    .map_err(blocking_failed)??;
    Ok(download(format, &stem, body))
}

/// Uploads a file (CSV, XLSX or ODS, at most 50 MiB): the request body is the file itself. A file
/// of another type, or one that exceeds the archive limits, is refused and not stored.
#[utoipa::path(post, path = "/imports/files", tag = "imports", operation_id = "upload_import_file",
    params(UploadParams),
    request_body(content = inline(BinaryFile), content_type = "application/octet-stream"),
    responses((status = 201, body = ImportFile), (status = 403, body = ErrorBody),
              (status = 413, description = "The file is larger than 50 MiB"),
              (status = 422, body = ErrorBody)))]
async fn upload_file(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(p): Query<UploadParams>,
    body: Bytes,
) -> AppResult<(StatusCode, Json<ImportFile>)> {
    admin(&user)?;
    let bytes = body.clone();
    let (format, sheets) = tokio::task::spawn_blocking(move || sheet_names(&bytes, &Limits::job()))
        .await
        .map_err(blocking_failed)?
        .map_err(refused)?;
    let id = new_id();
    let filename = file_name(p.filename.as_deref(), format);
    let storage_key = state.blobs.put(&body).await?;
    let res = sqlx::query(
        "INSERT INTO core.import_files (id, company_id, filename, format, size_bytes, storage_key, uploaded_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7)",
    )
    .bind(id)
    .bind(user.company_id)
    .bind(&filename)
    .bind(format.extension())
    .bind(body.len() as i64)
    .bind(&storage_key)
    .bind(user.user_id)
    .execute(&state.db)
    .await;
    if let Err(e) = res {
        // Transport errors may arrive after the autocommitted INSERT succeeded.
        if matches!(e, sqlx::Error::Database(_)) {
            let _ = state.blobs.delete(&storage_key).await;
        }
        return Err(e.into());
    }
    Ok((
        StatusCode::CREATED,
        Json(ImportFile {
            id,
            filename,
            format: format.extension().to_string(),
            size_bytes: body.len() as i64,
            sheets,
        }),
    ))
}

/// The header, the number of rows and the first 20 rows of an uploaded file.
#[utoipa::path(get, path = "/imports/files/{id}/preview", tag = "imports", operation_id = "preview_import_file",
    params(("id" = Uuid, Path), PreviewParams),
    responses((status = 200, body = ImportPreview), (status = 403, body = ErrorBody),
              (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
async fn preview_file(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Query(q): Query<PreviewParams>,
) -> AppResult<Json<ImportPreview>> {
    admin(&user)?;
    let bytes = file_bytes(&state.db, &state.blobs, user.company_id, id).await?;
    let wanted = trim_sheet(q.sheet);
    let asked = wanted.clone();
    let (format, raw) = tokio::task::spawn_blocking(move || {
        // Twenty rows are shown; the others are only counted, not held.
        read_raw(
            &bytes,
            wanted.as_deref(),
            &Limits::job().preview(PREVIEW_ROWS),
        )
    })
    .await
    .map_err(blocking_failed)?
    .map_err(refused)?;
    let sheet = match format {
        Format::Csv => None,
        _ => asked.or_else(|| raw.sheets.first().cloned()),
    };
    let mut date_cells = Vec::new();
    for (row, r) in raw.rows.iter().take(PREVIEW_ROWS).enumerate() {
        for (col, cell) in r.cells.iter().enumerate() {
            use tradocraft_core::import::CellValue;
            if matches!(cell, CellValue::Date(_) | CellValue::DateTime(_)) {
                date_cells.push(format!("{row}:{col}"));
            }
        }
    }
    Ok(Json(ImportPreview {
        date_cells,
        format: format.extension().to_string(),
        sheets: raw.sheets,
        sheet,
        header_row: raw.header_row,
        columns: raw.header,
        row_count: raw.rows.len() + raw.failed_rows + raw.dropped_rows,
        rows: raw
            .rows
            .iter()
            .take(PREVIEW_ROWS)
            .map(|r| {
                r.cells
                    .iter()
                    .map(|c| c.render().unwrap_or_default())
                    .collect()
            })
            .collect(),
    }))
}

/// Position of the header cell named `name`, compared trimmed and case-insensitively.
fn header_index(header: &[String], name: &str) -> Option<usize> {
    let wanted = name.trim().to_lowercase();
    header
        .iter()
        .position(|h| h.trim().to_lowercase() == wanted)
}

/// Distinct non-empty values, optionally grouped by the label cell on the same row.
fn distinct_values(
    rows: &[tradocraft_core::import::RawRow],
    column: usize,
    label: Option<usize>,
    group_by_label: bool,
) -> ColumnValues {
    let text = |r: &tradocraft_core::import::RawRow, i: usize| {
        r.cells
            .get(i)
            .and_then(|c| c.render())
            .map(|t| t.trim().to_string())
            .filter(|t| !t.is_empty())
    };
    let mut values: Vec<ColumnValue> = Vec::new();
    let mut index = std::collections::HashMap::<(String, Option<String>), usize>::new();
    let mut truncated = false;
    for r in rows {
        let Some(value) = text(r, column) else {
            continue;
        };
        let mut row_label = group_by_label
            .then(|| label.and_then(|i| text(r, i)))
            .flatten();
        let key = (value.clone(), row_label.clone());
        let at = match index.get(&key) {
            Some(&at) => at,
            None if values.len() == MAX_VALUES => {
                truncated = true;
                continue;
            }
            None => {
                index.insert(key, values.len());
                values.push(ColumnValue {
                    value,
                    label: None,
                    rows: 0,
                });
                values.len() - 1
            }
        };
        let v = &mut values[at];
        v.rows += 1;
        if v.label.is_none() {
            if !group_by_label {
                row_label = label.and_then(|l| text(r, l));
            }
            v.label = row_label;
        }
    }
    ColumnValues { values, truncated }
}

/// The distinct values of a column of an uploaded file, each with a label from another column:
/// what a screen needs to offer creating the records a file refers to before importing it.
#[utoipa::path(get, path = "/imports/files/{id}/values", tag = "imports", operation_id = "import_file_column_values",
    params(("id" = Uuid, Path), ValuesParams),
    responses((status = 200, body = ColumnValues), (status = 403, body = ErrorBody),
              (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
async fn column_values(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Query(q): Query<ValuesParams>,
) -> AppResult<Json<ColumnValues>> {
    admin(&user)?;
    if q.group_by_label && q.label.is_none() {
        return Err(AppError::Validation(
            "group_by_label requires a label column".into(),
        ));
    }
    let bytes = file_bytes(&state.db, &state.blobs, user.company_id, id).await?;
    let wanted = trim_sheet(q.sheet);
    let (_, raw) =
        tokio::task::spawn_blocking(move || read_raw(&bytes, wanted.as_deref(), &Limits::job()))
            .await
            .map_err(blocking_failed)?
            .map_err(refused)?;
    let unknown = |name: &str| AppError::Validation(format!("the file has no column {name:?}"));
    let column = header_index(&raw.header, &q.column).ok_or_else(|| unknown(&q.column))?;
    let label = match q.label.as_deref() {
        None => None,
        Some(l) => Some(header_index(&raw.header, l).ok_or_else(|| unknown(l))?),
    };
    Ok(Json(distinct_values(
        &raw.rows,
        column,
        label,
        q.group_by_label,
    )))
}

#[cfg(test)]
mod distinct_value_tests {
    use super::distinct_values;
    use tradocraft_core::import::{CellValue, RawRow};

    #[test]
    fn groups_a_pricebook_by_every_zone_and_retains_missing_zones() {
        let rows: Vec<_> = ["1", "2", "1", ""]
            .into_iter()
            .enumerate()
            .map(|(i, zone)| RawRow {
                row: i + 2,
                cells: vec![CellValue::text("Regional prices"), CellValue::text(zone)],
            })
            .collect();

        let grouped = distinct_values(&rows, 0, Some(1), true);
        assert!(!grouped.truncated);
        assert_eq!(grouped.values.len(), 3);
        assert_eq!(grouped.values[0].label.as_deref(), Some("1"));
        assert_eq!(grouped.values[0].rows, 2);
        assert_eq!(grouped.values[1].label.as_deref(), Some("2"));
        assert_eq!(grouped.values[2].label, None);

        let ungrouped = distinct_values(&rows, 0, Some(1), false);
        assert_eq!(ungrouped.values.len(), 1);
        assert_eq!(ungrouped.values[0].label.as_deref(), Some("1"));
        assert_eq!(ungrouped.values[0].rows, 4);
    }
}

// ---------------------------------------------------------------------------------------------
// Mappings
// ---------------------------------------------------------------------------------------------

/// The saved mappings of the company, by name.
#[utoipa::path(get, path = "/imports/mappings", tag = "imports", operation_id = "list_import_mappings",
    params(MappingQuery),
    responses((status = 200, body = Vec<ImportMapping>), (status = 403, body = ErrorBody)))]
async fn list_mappings(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(q): Query<MappingQuery>,
) -> AppResult<Json<Vec<ImportMapping>>> {
    admin(&user)?;
    Ok(Json(
        sqlx::query_as(
            "SELECT id, entity, name, columns, filters, on_duplicate, created_at, updated_at,
                    match_on
             FROM core.import_mappings
             WHERE company_id = $1 AND ($2::text IS NULL OR entity = $2)
             ORDER BY entity, lower(name), name",
        )
        .bind(user.company_id)
        .bind(q.entity.as_deref().map(str::trim).filter(|e| !e.is_empty()))
        .fetch_all(&state.db)
        .await?,
    ))
}

/// Saves a mapping; an existing one with the same entity and name is replaced.
#[utoipa::path(put, path = "/imports/mappings", tag = "imports", operation_id = "save_import_mapping",
    request_body = MappingInput,
    responses((status = 200, body = ImportMapping), (status = 403, body = ErrorBody),
              (status = 422, body = ErrorBody)))]
async fn save_mapping(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(input): Json<MappingInput>,
) -> AppResult<Json<ImportMapping>> {
    admin(&user)?;
    let mut tx = state.db.begin().await?;
    let (saved, _) = store_mapping(&mut tx, &user, &input).await?;
    tx.commit().await?;
    Ok(Json(saved))
}

/// The stored mapping with this entity and name, if any.
pub(crate) async fn find_mapping(
    conn: &mut sqlx::PgConnection,
    company_id: Uuid,
    entity: &str,
    name: &str,
) -> AppResult<Option<ImportMapping>> {
    Ok(sqlx::query_as(
        "SELECT id, entity, name, columns, filters, on_duplicate, created_at, updated_at,
                match_on
         FROM core.import_mappings
         WHERE company_id = $1 AND entity = $2 AND name = $3 FOR UPDATE",
    )
    .bind(company_id)
    .bind(entity)
    .bind(name)
    .fetch_optional(conn)
    .await?)
}

/// Validates and saves a mapping in the caller's transaction; the flag says whether it is new.
pub(crate) async fn store_mapping(
    conn: &mut sqlx::PgConnection,
    user: &CurrentUser,
    input: &MappingInput,
) -> AppResult<(ImportMapping, bool)> {
    let entity = registry::entity(input.entity.trim()).ok_or_else(|| {
        AppError::Validation(format!("'{}' is not an importable entity", input.entity))
    })?;
    let key = entity.describe().key.clone();
    let name = mapping::clean_name(&input.name)?;
    let columns = mapping::validate(&entity, &input.columns)?;
    // Settings absent from the request keep the stored ones: clients that do not know a setting
    // must not reset it by saving the columns.
    let filters = input
        .filters
        .as_deref()
        .map(mapping::validate_filters)
        .transpose()?;
    if let Some(match_on) = input.match_on {
        mapping::validate_match_on(&entity, Some(&columns), match_on)?;
    }
    let maps_external_id = columns.iter().any(|c| c.field == EXTERNAL_ID);
    let (saved, inserted): (ImportMapping, bool) = {
        #[derive(FromRow)]
        struct Row {
            #[sqlx(flatten)]
            mapping: ImportMapping,
            inserted: bool,
        }
        let row: Row = sqlx::query_as(
            "INSERT INTO core.import_mappings
                (id, company_id, entity, name, columns, created_by, filters, on_duplicate,
                 match_on)
             VALUES ($1, $2, $3, $4, $5, $6, COALESCE($7, '[]'::jsonb), COALESCE($8, 'error'),
                     COALESCE($9, 'key'))
             ON CONFLICT (company_id, entity, name)
             DO UPDATE SET columns = EXCLUDED.columns,
                           filters = COALESCE($7, core.import_mappings.filters),
                           on_duplicate = COALESCE($8, core.import_mappings.on_duplicate),
                           match_on = COALESCE($9, CASE WHEN $10 THEN core.import_mappings.match_on
                                                        ELSE 'key' END),
                           updated_at = now()
             WHERE $11 OR NOT EXISTS (
                 SELECT 1 FROM jsonb_array_elements(core.import_mappings.columns) c
                 WHERE c ?| ARRAY['translate','date_format','lookup'])
             RETURNING id, entity, name, columns, filters, on_duplicate, created_at, updated_at,
                       match_on,
                       (xmax = 0) AS inserted",
        )
        .bind(new_id())
        .bind(user.company_id)
        .bind(&key)
        .bind(&name)
        .bind(sqlx::types::Json(&columns))
        .bind(user.user_id)
        .bind(filters.as_ref().map(sqlx::types::Json))
        .bind(input.on_duplicate.map(OnDuplicate::as_str))
        .bind(input.match_on.map(MatchOn::as_str))
        .bind(maps_external_id)
        .bind(input.supports_transforms || !mapping::to_transforms(&columns).is_empty())
        .fetch_optional(&mut *conn)
        .await?
        .ok_or_else(|| {
            AppError::Conflict(
                "upgrade your editor before replacing a mapping with transforms".into(),
            )
        })?;
        (row.mapping, row.inserted)
    };
    audit::record(
        conn,
        user,
        "import_mapping",
        saved.id,
        if inserted { "created" } else { "updated" },
        serde_json::json!({
            "entity": key,
            "name": name,
            "columns": columns,
            "filters": saved.filters,
            "on_duplicate": saved.on_duplicate,
            "match_on": saved.match_on,
        }),
    )
    .await?;
    Ok((saved, inserted))
}

/// Deletes a saved mapping.
#[utoipa::path(delete, path = "/imports/mappings/{id}", tag = "imports", operation_id = "delete_import_mapping",
    params(("id" = Uuid, Path)),
    responses((status = 204), (status = 403, body = ErrorBody), (status = 404, body = ErrorBody)))]
async fn delete_mapping(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> AppResult<StatusCode> {
    admin(&user)?;
    let mut tx = state.db.begin().await?;
    let gone: Option<(String, String)> = sqlx::query_as(
        "DELETE FROM core.import_mappings WHERE id = $1 AND company_id = $2 RETURNING entity, name",
    )
    .bind(id)
    .bind(user.company_id)
    .fetch_optional(&mut *tx)
    .await?;
    let (entity, name) = gone.ok_or(AppError::NotFound("import mapping"))?;
    audit::record(
        &mut tx,
        &user,
        "import_mapping",
        id,
        "deleted",
        serde_json::json!({ "entity": entity, "name": name }),
    )
    .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

// ---------------------------------------------------------------------------------------------
// Jobs
// ---------------------------------------------------------------------------------------------

/// Starts an import. A file within the limits of one request runs now and the finished job is
/// returned (200); a larger one is queued for the worker (202).
#[utoipa::path(post, path = "/imports/jobs", tag = "imports", operation_id = "create_import_job",
    request_body = CreateJob,
    responses((status = 200, body = ImportJob), (status = 202, body = ImportJob),
              (status = 403, body = ErrorBody), (status = 404, body = ErrorBody),
              (status = 422, body = ErrorBody)))]
async fn create_job(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(input): Json<CreateJob>,
) -> AppResult<(StatusCode, Json<ImportJob>)> {
    admin(&user)?;
    let entity = registry::entity(input.entity.trim()).ok_or_else(|| {
        AppError::Validation(format!("'{}' is not an importable entity", input.entity))
    })?;
    user.require(entity.write_permission())?;
    if input.skip_unmatched_products && entity.describe().key != "zone_prices" {
        return Err(AppError::Validation(
            "skipping unmatched products is available only for Zone prices".into(),
        ));
    }
    let file = file_meta(&state.db, user.company_id, input.file_id).await?;
    let sheet = trim_sheet(input.sheet);
    let columns = match input.columns.as_deref() {
        None | Some([]) => None,
        Some(c) => Some(mapping::validate(&entity, c)?),
    };
    let filters = mapping::validate_filters(&input.filters)?;
    let on_duplicate = input.on_duplicate;
    mapping::validate_match_on(&entity, columns.as_deref(), input.match_on)?;
    let inline = if file.size_bytes as usize > Limits::request().file_bytes {
        false
    } else {
        let bytes = file_bytes(&state.db, &state.blobs, user.company_id, input.file_id).await?;
        run::fits_one_request(bytes, sheet.clone()).await?
    };
    let id = new_id();
    let claim = new_id();
    let company_id = user.company_id;
    let pool = state.db.clone();
    let blobs = state.blobs;
    let (inserted_tx, inserted_rx) = tokio::sync::oneshot::channel::<()>();
    let create_and_run = async move {
        sqlx::query(
            "INSERT INTO core.import_jobs
                (id, company_id, entity, file_id, filename, format, sheet, columns, dry_run, status,
                 requested_by, started_at, heartbeat_at, attempts, phase, inline, claim_token,
                 filters, on_duplicate, match_on, skip_unmatched_products)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9,
                     CASE WHEN $10 THEN 'running' ELSE 'queued' END, $11,
                     CASE WHEN $10 THEN now() END, CASE WHEN $10 THEN now() END,
                     CASE WHEN $10 THEN 1 ELSE 0 END, CASE WHEN $10 THEN 'reading' END,
                     $10, CASE WHEN $10 THEN $12 END, $13, $14, $15, $16)",
        )
        .bind(id)
        .bind(user.company_id)
        .bind(&entity.describe().key)
        .bind(input.file_id)
        .bind(&file.filename)
        .bind(&file.format)
        .bind(&sheet)
        .bind(columns.as_ref().map(|pairs| {
            // A legacy worker must fail decoding before it can apply raw cells.
            let mut stored = serde_json::json!(pairs);
            if !mapping::to_transforms(pairs).is_empty() {
                stored
                    .as_array_mut()
                    .expect("column list")
                    .insert(0, serde_json::json!("transforms-v1"));
            }
            stored
        }))
        .bind(input.dry_run)
        .bind(inline)
        .bind(user.user_id)
        .bind(claim)
        .bind(sqlx::types::Json(&filters))
        .bind(on_duplicate.as_str())
        .bind(input.match_on.as_str())
        .bind(input.skip_unmatched_products)
        .execute(&pool)
        .await?;
        let _ = inserted_tx.send(());
        if inline {
            run::run_job(&pool, &blobs, id, claim, &user, &Limits::request()).await?;
        }
        Ok::<(), AppError>(())
    };
    let status = if inline {
        // A disconnect can drop the handler even while the INSERT is awaiting a reply.
        // The detached task must own the INSERT as well as the run to avoid stranding a job.
        // Wait up to 45s (below the 60s API request timeout); if the job has been persisted and
        // is still running, return 202 Accepted with its trackable ID while it finishes.
        let mut handle = tokio::spawn(create_and_run);
        match tokio::time::timeout(std::time::Duration::from_secs(45), &mut handle).await {
            Ok(joined) => {
                joined.map_err(blocking_failed)??;
                StatusCode::OK
            }
            Err(_) => match inserted_rx.await {
                Ok(()) => StatusCode::ACCEPTED,
                Err(_) => {
                    handle.await.map_err(blocking_failed)??;
                    StatusCode::OK
                }
            },
        }
    } else {
        create_and_run.await?;
        StatusCode::ACCEPTED
    };
    Ok((status, Json(fetch_job(&state.db, company_id, id).await?)))
}

/// The runs of the company, newest first: those of the entities the caller may read.
#[utoipa::path(get, path = "/imports/jobs", tag = "imports", operation_id = "list_import_jobs",
    params(JobListParams),
    responses((status = 200, body = ImportJobPage), (status = 403, body = ErrorBody),
              (status = 422, body = ErrorBody)))]
async fn list_jobs(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(p): Query<JobListParams>,
) -> AppResult<Json<ImportJobPage>> {
    admin(&user)?;
    let status = p.status.as_deref().map(str::trim).filter(|s| !s.is_empty());
    if let Some(s) = status
        && !STATUSES.contains(&s)
    {
        return Err(AppError::Validation(format!("unknown status '{s}'")));
    }
    let entities = readable_entities(&user);
    let items = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{} WHERE j.company_id = $1 AND ($2::text IS NULL OR j.status = $2)
           AND j.entity = ANY($5)
           AND NOT EXISTS (SELECT 1 FROM jsonb_array_elements(j.columns) c
             WHERE c->'lookup'->>'entity' IS NOT NULL AND NOT (c->'lookup'->>'entity' = ANY($5)))
         ORDER BY j.created_at DESC, j.id DESC LIMIT $3 OFFSET $4",
        select_job(false)
    )))
    .bind(user.company_id)
    .bind(status)
    .bind(p.limit.unwrap_or(50).clamp(1, 200))
    .bind(p.offset.unwrap_or(0).max(0))
    .bind(&entities)
    .fetch_all(&state.db)
    .await?;
    let total = sqlx::query_scalar(
        "SELECT count(*) FROM core.import_jobs
         WHERE company_id = $1 AND ($2::text IS NULL OR status = $2) AND entity = ANY($3)
           AND NOT EXISTS (SELECT 1 FROM jsonb_array_elements(columns) c
             WHERE c->'lookup'->>'entity' IS NOT NULL AND NOT (c->'lookup'->>'entity' = ANY($3)))",
    )
    .bind(user.company_id)
    .bind(status)
    .bind(&entities)
    .fetch_one(&state.db)
    .await?;
    Ok(Json(ImportJobPage { items, total }))
}

/// One run with its progress and the first 100 errors.
#[utoipa::path(get, path = "/imports/jobs/{id}", tag = "imports", operation_id = "get_import_job",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = ImportJob), (status = 403, body = ErrorBody),
              (status = 404, body = ErrorBody)))]
async fn get_job(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<ImportJob>> {
    admin(&user)?;
    Ok(Json(visible_job(&state.db, &user, id).await?))
}

/// The errors of a run as CSV (`row`, `column`, `message`).
#[utoipa::path(get, path = "/imports/jobs/{id}/errors", tag = "imports", operation_id = "download_import_errors",
    params(("id" = Uuid, Path)),
    responses((status = 200, content_type = "text/csv", body = String), (status = 403, body = ErrorBody),
              (status = 404, body = ErrorBody)))]
async fn job_errors(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> AppResult<(HeaderMap, String)> {
    admin(&user)?;
    visible_job(&state.db, &user, id).await?;
    let stored: Option<sqlx::types::Json<Vec<StoredError>>> =
        sqlx::query_scalar("SELECT errors FROM core.import_jobs WHERE id = $1 AND company_id = $2")
            .bind(id)
            .bind(user.company_id)
            .fetch_optional(&state.db)
            .await?;
    let errors = stored.ok_or(AppError::NotFound("import job"))?.0;
    let body = csv_io::write_csv(
        &["row", "column", "message"],
        errors
            .into_iter()
            .map(|e| vec![e.row.to_string(), e.column.unwrap_or_default(), e.message]),
    );
    let short = &id.simple().to_string()[..8];
    Ok(csv_io::download(
        &format!("import-errors-{short}.csv"),
        body,
    ))
}

/// Cancels a job that is still queued.
#[utoipa::path(post, path = "/imports/jobs/{id}/cancel", tag = "imports", operation_id = "cancel_import_job",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = ImportJob), (status = 403, body = ErrorBody),
              (status = 404, body = ErrorBody), (status = 409, body = ErrorBody)))]
async fn cancel_job(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<ImportJob>> {
    admin(&user)?;
    let job = visible_job(&state.db, &user, id).await?;
    if let Some(entity) = registry::entity(&job.entity) {
        user.require(entity.write_permission())?;
    }
    let done = sqlx::query(
        "UPDATE core.import_jobs SET status = 'cancelled', finished_at = now()
         WHERE id = $1 AND company_id = $2 AND status = 'queued'",
    )
    .bind(id)
    .bind(user.company_id)
    .execute(&state.db)
    .await?;
    let job = fetch_job(&state.db, user.company_id, id).await?;
    if done.rows_affected() == 0 {
        return Err(AppError::Conflict(format!(
            "only a queued import can be cancelled; this one is {}",
            job.status
        )));
    }
    Ok(Json(job))
}

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .merge(crate::scripts::router())
        .routes(routes!(list_entities))
        .routes(routes!(export_entity))
        .routes(routes!(preview_file))
        .routes(routes!(column_values))
        .routes(routes!(list_mappings, save_mapping))
        .routes(routes!(delete_mapping))
        .routes(routes!(create_job, list_jobs))
        .routes(routes!(get_job))
        .routes(routes!(job_errors))
        .routes(routes!(cancel_job))
        .merge(
            OpenApiRouter::new()
                .routes(routes!(upload_file))
                .layer(DefaultBodyLimit::max(Limits::job().file_bytes)),
        )
}
