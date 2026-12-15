//! A company's own document templates (ADR 0116): the Typst source that replaces a shipped
//! template for this company. They are deployed configuration, like packs, which carry them:
//! reading and changing them needs `imports.admin`.

use axum::extract::{Path, Query, State};
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::PgConnection;
use tradocraft_core::error::Repairable;
use tradocraft_core::import::{BinaryFile, Upsert};
use tradocraft_core::{audit, new_id, AppError, AppResult, AppState, CurrentUser, Permission};
use tradocraft_documents::{check_template, render_preview, shipped_source, TEMPLATE_NAMES};
use utoipa::ToSchema;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use uuid::Uuid;

type ErrorBody = tradocraft_core::error::ErrorBody;

/// One document template and whether the company has its own.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct DocumentTemplateInfo {
    /// `quotation`, `order_confirmation`, ...: the name of the shipped file without `.typ`.
    pub name: String,
    /// Whether the company's documents are made with its own source instead of the shipped file.
    pub custom: bool,
    /// When the company's own source was last changed, and by whom.
    pub updated_at: Option<DateTime<Utc>>,
    pub updated_by: Option<Uuid>,
}

/// A document template with the source the company's documents are made with.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct DocumentTemplate {
    pub name: String,
    pub custom: bool,
    /// Typst source: the company's own, or the shipped file.
    pub source: String,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct DocumentTemplateInput {
    /// Typst source, at most 256 KiB.
    pub source: String,
}

fn known(name: &str) -> AppResult<()> {
    if TEMPLATE_NAMES.contains(&name) {
        Ok(())
    } else {
        Err(AppError::NotFound("document template"))
    }
}

/// The names and sources of the company's own templates, by name.
pub async fn own(conn: &mut PgConnection, company_id: Uuid) -> AppResult<Vec<(String, String)>> {
    Ok(sqlx::query_as(
        "SELECT name, source FROM core.document_templates WHERE company_id = $1 ORDER BY name",
    )
    .bind(company_id)
    .fetch_all(conn)
    .await?)
}

/// Stores the company's own source for a template, or leaves it alone when it is the same.
pub async fn upsert(
    conn: &mut PgConnection,
    user: &CurrentUser,
    name: &str,
    source: &str,
) -> AppResult<Upsert> {
    user.require(Permission::ImportsAdmin)?;
    let name = name.trim();
    check_template(name, source).map_err(AppError::Validation)?;
    let stored: Option<(Uuid, String)> = sqlx::query_as(
        "SELECT id, source FROM core.document_templates
         WHERE company_id = $1 AND name = $2 FOR UPDATE",
    )
    .bind(user.company_id)
    .bind(name)
    .fetch_optional(&mut *conn)
    .await?;
    let (id, action, outcome) = match stored {
        Some((_, old)) if old == source => return Ok(Upsert::Unchanged),
        Some((id, _)) => {
            sqlx::query(
                "UPDATE core.document_templates
                 SET source = $3, updated_by = $4, updated_at = now()
                 WHERE id = $1 AND company_id = $2",
            )
            .bind(id)
            .bind(user.company_id)
            .bind(source)
            .bind(user.user_id)
            .execute(&mut *conn)
            .await?;
            (id, "updated", Upsert::Updated)
        }
        None => {
            let id = new_id();
            sqlx::query(
                "INSERT INTO core.document_templates (id, company_id, name, source, updated_by)
                 VALUES ($1, $2, $3, $4, $5)",
            )
            .bind(id)
            .bind(user.company_id)
            .bind(name)
            .bind(source)
            .bind(user.user_id)
            .execute(&mut *conn)
            .await?;
            (id, "created", Upsert::Created)
        }
    };
    audit::record(
        conn,
        user,
        "document_template",
        id,
        action,
        serde_json::json!({ "name": name, "bytes": source.len() }),
    )
    .await?;
    Ok(outcome)
}

/// The document templates, each with whether the company has its own source for it.
#[utoipa::path(get, path = "/document-templates", tag = "documents",
    operation_id = "list_document_templates",
    responses((status = 200, body = Vec<DocumentTemplateInfo>), (status = 403, body = ErrorBody)))]
async fn list_templates(
    State(state): State<AppState>,
    user: CurrentUser,
) -> AppResult<Json<Vec<DocumentTemplateInfo>>> {
    user.require(Permission::ImportsAdmin)?;
    let rows: Vec<(String, DateTime<Utc>, Option<Uuid>)> = sqlx::query_as(
        "SELECT name, updated_at, updated_by FROM core.document_templates WHERE company_id = $1",
    )
    .bind(user.company_id)
    .fetch_all(&state.db)
    .await?;
    Ok(Json(
        TEMPLATE_NAMES
            .iter()
            .map(|name| {
                let row = rows.iter().find(|r| r.0 == *name);
                DocumentTemplateInfo {
                    name: (*name).to_string(),
                    custom: row.is_some(),
                    updated_at: row.map(|r| r.1),
                    updated_by: row.and_then(|r| r.2),
                }
            })
            .collect(),
    ))
}

/// One template with the source in use: the company's own, or the shipped file. The shipped
/// source is the place to start a template of one's own from.
#[utoipa::path(get, path = "/document-templates/{name}", tag = "documents",
    operation_id = "get_document_template", params(("name" = String, Path)),
    responses((status = 200, body = DocumentTemplate), (status = 403, body = ErrorBody),
              (status = 404, body = ErrorBody)))]
async fn get_template(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(name): Path<String>,
) -> AppResult<Json<DocumentTemplate>> {
    user.require(Permission::ImportsAdmin)?;
    known(&name)?;
    let stored: Option<String> = sqlx::query_scalar(
        "SELECT source FROM core.document_templates WHERE company_id = $1 AND name = $2",
    )
    .bind(user.company_id)
    .bind(&name)
    .fetch_optional(&state.db)
    .await?;
    let custom = stored.is_some();
    let source = match stored {
        Some(source) => source,
        None => shipped_source(&state.documents, &name)
            .await
            .map_err(AppError::Internal)?,
    };
    Ok(Json(DocumentTemplate {
        name,
        custom,
        source,
    }))
}

/// Gives the company its own source for a template. The next document of that kind is made
/// with it. Whether the source is good Typst shows only then: make a document to check.
#[utoipa::path(put, path = "/document-templates/{name}", tag = "documents",
    operation_id = "put_document_template", params(("name" = String, Path)),
    request_body = DocumentTemplateInput,
    responses((status = 200, body = DocumentTemplate), (status = 403, body = ErrorBody),
              (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
async fn put_template(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(name): Path<String>,
    Json(input): Json<DocumentTemplateInput>,
) -> AppResult<Json<DocumentTemplate>> {
    user.require(Permission::ImportsAdmin)?;
    known(&name)?;
    let mut tx = state.db.begin().await?;
    upsert(&mut tx, &user, &name, &input.source).await?;
    tx.commit().await?;
    Ok(Json(DocumentTemplate {
        name,
        custom: true,
        source: input.source,
    }))
}

/// Removes the company's own source: its documents are made with the shipped template again.
#[utoipa::path(delete, path = "/document-templates/{name}", tag = "documents",
    operation_id = "delete_document_template", params(("name" = String, Path)),
    responses((status = 204), (status = 403, body = ErrorBody), (status = 404, body = ErrorBody)))]
async fn delete_template(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(name): Path<String>,
) -> AppResult<StatusCode> {
    user.require(Permission::ImportsAdmin)?;
    known(&name)?;
    let mut tx = state.db.begin().await?;
    let id: Option<Uuid> = sqlx::query_scalar(
        "DELETE FROM core.document_templates WHERE company_id = $1 AND name = $2 RETURNING id",
    )
    .bind(user.company_id)
    .bind(&name)
    .fetch_optional(&mut *tx)
    .await?;
    let id = id.ok_or(AppError::NotFound("own document template"))?;
    audit::record(
        &mut tx,
        &user,
        "document_template",
        id,
        "deleted",
        serde_json::json!({ "name": name }),
    )
    .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Debug, Deserialize, utoipa::IntoParams)]
pub struct PreviewParams {
    /// Language of the fixed words on the document, two letters. English when left out.
    pub language: Option<String>,
}

/// A PDF of a sample document made with the source in the request, to look at a template
/// before it is stored. The data is invented and the same for every company; the labels are
/// the company's, in the language asked for. Nothing is stored. A mistake in the source is
/// answered with what Typst said.
#[utoipa::path(post, path = "/document-templates/{name}/preview", tag = "documents",
    operation_id = "preview_document_template",
    params(("name" = String, Path), PreviewParams),
    request_body = DocumentTemplateInput,
    responses((status = 200, content_type = "application/pdf", body = inline(BinaryFile)),
              (status = 403, body = ErrorBody), (status = 404, body = ErrorBody),
              (status = 422, body = ErrorBody)))]
async fn preview_template(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(name): Path<String>,
    Query(params): Query<PreviewParams>,
    Json(input): Json<DocumentTemplateInput>,
) -> AppResult<Response> {
    user.require(Permission::ImportsAdmin)?;
    known(&name)?;
    check_template(&name, &input.source).map_err(AppError::Validation)?;
    let language = params.language.as_deref().unwrap_or("en").trim();
    if language.len() != 2 || !language.bytes().all(|b| b.is_ascii_lowercase()) {
        return Err(AppError::Validation(
            "language is two lowercase letters, such as en or nl".into(),
        ));
    }
    let labels =
        tradocraft_core::translations::document_labels(&state.db, user.company_id, language)
            .await?;
    let pdf = render_preview(&state.documents, &name, &input.source, &labels, language)
        .await
        .map_err(|e| {
            // The sentence of a stored template speaks of documents that could not be made;
            // here only the template was tried.
            match e.chain().find_map(|c| c.downcast_ref::<Repairable>()) {
                Some(told) => AppError::Validation(format!(
                    "The template has a mistake. {}",
                    told.0
                        .split_once("Typst says: ")
                        .map_or(told.0.clone(), |(_, said)| format!("Typst says: {said}"))
                )),
                None => AppError::Internal(e),
            }
        })?;
    Ok((
        [
            (header::CONTENT_TYPE, "application/pdf".to_string()),
            (
                header::CONTENT_DISPOSITION,
                format!("inline; filename=\"{name}-preview.pdf\""),
            ),
        ],
        pdf,
    )
        .into_response())
}

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(list_templates))
        .routes(routes!(get_template, put_template, delete_template))
        .routes(routes!(preview_template))
}
