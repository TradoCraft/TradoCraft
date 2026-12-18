//! The external references of a record (ADR 0103): listed on the record's screen, and removed
//! one by one when an import stored a wrong one, and the sources in use for an entity (ADR 0119),
//! which a lookup of an import mapping names. Reading needs the entity's read permission,
//! removing its write permission; all are scoped to the caller's company.

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::Json;
use serde::{Deserialize, Serialize};
use tradocraft_core::audit;
use tradocraft_core::import::external_refs::{self, ExternalRef};
use tradocraft_core::import::ImportEntity;
use tradocraft_core::{AppError, AppResult, AppState, CurrentUser};
use utoipa::{IntoParams, ToSchema};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use uuid::Uuid;

use crate::registry;

type ErrorBody = tradocraft_core::error::ErrorBody;

#[derive(Debug, Deserialize, IntoParams)]
pub struct ExternalRefQuery {
    /// The key of the entity (`products`, `customers`).
    pub entity: String,
    /// The record whose references are listed.
    pub record_id: Uuid,
}

/// The entity `key` when it keeps external references.
fn entity_with_refs(key: &str) -> AppResult<ImportEntity> {
    registry::entity(key.trim())
        .filter(ImportEntity::external_refs)
        .ok_or_else(|| AppError::Validation(format!("'{key}' has no external references")))
}

/// The external references of one record, by source and id.
#[utoipa::path(get, path = "/external-refs", tag = "imports", operation_id = "list_external_refs",
    params(ExternalRefQuery),
    responses((status = 200, body = Vec<ExternalRef>), (status = 403, body = ErrorBody),
              (status = 422, body = ErrorBody)))]
async fn list_external_refs(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(q): Query<ExternalRefQuery>,
) -> AppResult<Json<Vec<ExternalRef>>> {
    let entity = entity_with_refs(&q.entity)?;
    user.require(entity.read_permission())?;
    Ok(Json(
        sqlx::query_as(
            "SELECT id, entity, record_id, source, external_id, created_at
             FROM core.external_refs
             WHERE company_id = $1 AND entity = $2 AND record_id = $3
             ORDER BY source, external_id",
        )
        .bind(user.company_id)
        .bind(&entity.describe().key)
        .bind(q.record_id)
        .fetch_all(&state.db)
        .await?,
    ))
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct ExternalSourceQuery {
    /// The key of the entity (`products`, `customers`).
    pub entity: String,
}

/// A source label in use for an entity, with the number of references stored under it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, sqlx::FromRow, ToSchema)]
pub struct ExternalSource {
    /// The label of the other system.
    pub source: String,
    /// How many references of the entity carry this label.
    pub count: i64,
}

/// At most this many sources are listed; a company names a handful of other systems.
const MAX_SOURCES: i64 = 200;

/// The sources in use for the external references of an entity, with a count each.
///
/// Ordered by source without regard to case; at most the first 200.
#[utoipa::path(get, path = "/external-refs/sources", tag = "imports", operation_id = "list_external_ref_sources",
    params(ExternalSourceQuery),
    responses((status = 200, body = Vec<ExternalSource>), (status = 403, body = ErrorBody),
              (status = 422, body = ErrorBody)))]
async fn list_external_ref_sources(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(q): Query<ExternalSourceQuery>,
) -> AppResult<Json<Vec<ExternalSource>>> {
    let entity = entity_with_refs(&q.entity)?;
    user.require(entity.read_permission())?;
    Ok(Json(
        sqlx::query_as(
            "SELECT source, count(*) AS count
             FROM core.external_refs
             WHERE company_id = $1 AND entity = $2
             GROUP BY source
             ORDER BY lower(source), source
             LIMIT $3",
        )
        .bind(user.company_id)
        .bind(&entity.describe().key)
        .bind(MAX_SOURCES)
        .fetch_all(&state.db)
        .await?,
    ))
}

/// Removes one external reference; a later import may store the id again, for any record.
#[utoipa::path(delete, path = "/external-refs/{id}", tag = "imports", operation_id = "delete_external_ref",
    params(("id" = Uuid, Path)),
    responses((status = 204), (status = 403, body = ErrorBody), (status = 404, body = ErrorBody)))]
async fn delete_external_ref(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> AppResult<StatusCode> {
    let mut tx = state.db.begin().await?;
    let found: Option<ExternalRef> = sqlx::query_as(
        "SELECT id, entity, record_id, source, external_id, created_at
         FROM core.external_refs WHERE id = $1 AND company_id = $2 FOR UPDATE",
    )
    .bind(id)
    .bind(user.company_id)
    .fetch_optional(&mut *tx)
    .await?;
    let found = found.ok_or(AppError::NotFound("external reference"))?;
    // The reference of an entity that no longer keeps them is removed with imports.admin.
    let permission = match registry::entity(&found.entity) {
        Some(entity) => entity.write_permission(),
        None => tradocraft_core::Permission::ImportsAdmin,
    };
    user.require(permission)?;
    sqlx::query("DELETE FROM core.external_refs WHERE id = $1 AND company_id = $2")
        .bind(id)
        .bind(user.company_id)
        .execute(&mut *tx)
        .await?;
    let key = (found.source, found.external_id);
    audit::record(
        &mut tx,
        &user,
        external_refs::AUDIT_ENTITY,
        id,
        "deleted",
        external_refs::audit_data(&found.entity, found.record_id, &key).into(),
    )
    .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(list_external_refs))
        .routes(routes!(list_external_ref_sources))
        .routes(routes!(delete_external_ref))
}
