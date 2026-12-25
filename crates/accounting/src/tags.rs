//! The analytic accounts that a document of another module carries (ADR 0147): a purchase order
//! and the lines of a supplier invoice. The module keeps them; this checks and names them.

use std::collections::HashMap;

use serde::Serialize;
use sqlx::{FromRow, PgConnection};
use tradocraft_core::{AppError, AppResult};
use utoipa::ToSchema;
use uuid::Uuid;

/// An analytic account on a document.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, FromRow, ToSchema)]
pub struct AnalyticTag {
    pub dimension_id: Uuid,
    pub dimension_name: String,
    pub analytic_account_id: Uuid,
    pub code: String,
    pub name: String,
}

/// The ids of analytic accounts, in an order that does not depend on how they were given.
pub fn tag_ids(tags: &[AnalyticTag]) -> Vec<Uuid> {
    let mut ids: Vec<Uuid> = tags.iter().map(|t| t.analytic_account_id).collect();
    ids.sort_unstable();
    ids
}

/// The analytic accounts of the company with these ids, by dimension code.
pub async fn describe_tags(
    conn: &mut PgConnection,
    company_id: Uuid,
    ids: &[Uuid],
) -> AppResult<Vec<AnalyticTag>> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    Ok(sqlx::query_as(
        "SELECT v.dimension_id, d.name AS dimension_name, v.id AS analytic_account_id, v.code, v.name
           FROM accounting.analytic_accounts v
           JOIN accounting.analytic_dimensions d ON d.company_id = v.company_id AND d.id = v.dimension_id
          WHERE v.company_id = $1 AND v.id = ANY($2) ORDER BY d.code",
    )
    .bind(company_id)
    .bind(ids)
    .fetch_all(conn)
    .await?)
}

/// Checks the analytic accounts chosen for a document: of the company, at most one per dimension,
/// and active unless they are in `kept`, which the document has already.
pub async fn check_tags(
    conn: &mut PgConnection,
    company_id: Uuid,
    ids: &[Uuid],
    kept: &[Uuid],
) -> AppResult<Vec<AnalyticTag>> {
    let found = describe_tags(&mut *conn, company_id, ids).await?;
    let mut dimensions = HashMap::new();
    for id in ids {
        let Some(tag) = found.iter().find(|t| t.analytic_account_id == *id) else {
            return Err(AppError::Validation("unknown analytic account".into()));
        };
        if dimensions.insert(tag.dimension_id, id).is_some() {
            return Err(AppError::Validation(
                "at most one analytic account per dimension".into(),
            ));
        }
    }
    let new: Vec<Uuid> = ids.iter().filter(|i| !kept.contains(i)).copied().collect();
    let inactive: Option<String> = sqlx::query_scalar(
        "SELECT v.code FROM accounting.analytic_accounts v
           JOIN accounting.analytic_dimensions d ON d.company_id = v.company_id AND d.id = v.dimension_id
          WHERE v.company_id = $1 AND v.id = ANY($2) AND NOT (v.active AND d.active)
          ORDER BY v.code LIMIT 1",
    )
    .bind(company_id)
    .bind(&new)
    .fetch_optional(conn)
    .await?;
    match inactive {
        Some(code) => Err(AppError::Validation(format!(
            "the analytic account {code} is not active"
        ))),
        None => Ok(found),
    }
}
