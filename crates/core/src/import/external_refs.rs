//! External references (ADR 0103): the ids a record had in another system.
//!
//! An entity opts in with [`Importable::EXTERNAL_REFS`](super::Importable::EXTERNAL_REFS). Its
//! import then knows two reserved fields that are not columns of the entity: [`EXTERNAL_ID`]
//! (usually a file column) and [`EXTERNAL_SOURCE`] (usually a fixed value). The engine handles
//! them for every entity alike: after a row created or updated a record (or left it unchanged),
//! the reference `(source, external_id) -> record` is stored in `core.external_refs`; an id that
//! already names another record is an error of the row. With [`MatchOn::ExternalId`] a row whose
//! id is known is the record that id names.

use std::collections::HashMap;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::PgConnection;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::auth::CurrentUser;
use crate::error::{AppError, AppResult};
use crate::import::ImportEntity;

/// The reserved field of the id a record had in the other system.
pub const EXTERNAL_ID: &str = "external_id";
/// The reserved field of the label of the other system.
pub const EXTERNAL_SOURCE: &str = "external_source";
/// Both reserved fields, in the order a mapping screen offers them.
pub const RESERVED_FIELDS: [&str; 2] = [EXTERNAL_ID, EXTERNAL_SOURCE];
/// Longest source label, in characters.
pub const MAX_SOURCE: usize = 64;
/// Longest external id, in characters.
pub const MAX_EXTERNAL_ID: usize = 200;
/// The entity name of the audit events of a reference.
pub const AUDIT_ENTITY: &str = "external_ref";

/// How an import finds the stored record of a row.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum MatchOn {
    /// By the key columns of the entity.
    #[default]
    Key,
    /// By `(external_source, external_id)` when that reference is known; by the key otherwise.
    /// A row found by its reference keeps the record's own key: the key in the file is not
    /// written.
    ExternalId,
}

impl MatchOn {
    /// The name stored with a job or a mapping.
    pub fn as_str(self) -> &'static str {
        match self {
            MatchOn::Key => "key",
            MatchOn::ExternalId => "external_id",
        }
    }
}

impl TryFrom<String> for MatchOn {
    type Error = String;

    fn try_from(s: String) -> Result<Self, Self::Error> {
        match s.as_str() {
            "key" => Ok(MatchOn::Key),
            "external_id" => Ok(MatchOn::ExternalId),
            other => Err(format!("unknown match_on '{other}'")),
        }
    }
}

/// One stored reference.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, sqlx::FromRow, ToSchema)]
pub struct ExternalRef {
    pub id: Uuid,
    /// The key of the entity (`products`, `customers`).
    pub entity: String,
    pub record_id: Uuid,
    /// The label of the other system.
    pub source: String,
    /// The id the record had there.
    pub external_id: String,
    pub created_at: DateTime<Utc>,
}

/// `(source, external_id)`, both trimmed.
pub type RefKey = (String, String);

/// A stored reference as an import found it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnownRef {
    pub id: Uuid,
    pub record_id: Uuid,
}

/// Checks the trimmed `source` and `external_id` of a row; the message names what is wrong.
pub fn check(source: Option<&str>, external_id: &str) -> Result<RefKey, (&'static str, String)> {
    if external_id.chars().count() > MAX_EXTERNAL_ID {
        return Err((
            EXTERNAL_ID,
            format!("{EXTERNAL_ID} is longer than {MAX_EXTERNAL_ID} characters"),
        ));
    }
    let Some(source) = source else {
        return Err((
            EXTERNAL_SOURCE,
            format!("{EXTERNAL_SOURCE} is required when {EXTERNAL_ID} is given"),
        ));
    };
    if source.chars().count() > MAX_SOURCE {
        return Err((
            EXTERNAL_SOURCE,
            format!("{EXTERNAL_SOURCE} is longer than {MAX_SOURCE} characters"),
        ));
    }
    Ok((source.to_string(), external_id.to_string()))
}

/// Reads and locks the stored references of `entity` among `keys`.
pub async fn load(
    conn: &mut PgConnection,
    user: &CurrentUser,
    entity: &str,
    keys: &[RefKey],
) -> AppResult<HashMap<RefKey, KnownRef>> {
    if keys.is_empty() {
        return Ok(HashMap::new());
    }
    let (sources, ids): (Vec<&str>, Vec<&str>) =
        keys.iter().map(|(s, i)| (s.as_str(), i.as_str())).unzip();
    let rows: Vec<(Uuid, String, String, Uuid)> = sqlx::query_as(
        "SELECT r.id, r.source, r.external_id, r.record_id FROM core.external_refs r
         JOIN unnest($3::text[], $4::text[]) AS k(source, external_id)
           ON k.source = r.source AND k.external_id = r.external_id
         WHERE r.company_id = $1 AND r.entity = $2
         ORDER BY r.id FOR UPDATE OF r",
    )
    .bind(user.company_id)
    .bind(entity)
    .bind(&sources)
    .bind(&ids)
    .fetch_all(conn)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(id, source, external_id, record_id)| {
            ((source, external_id), KnownRef { id, record_id })
        })
        .collect())
}

/// The keys of the records of `entity` that the ids `ids` of `source` name in the other system,
/// as `id -> key`, for a lookup in an import mapping (ADR 0119). An id without a reference, and
/// one whose record is gone, is left out. Reads without locking: nothing is written. References
/// of other companies are never visible.
pub struct LookupResult {
    pub values: HashMap<String, String>,
    pub records: HashMap<String, Uuid>,
}

pub async fn resolve(
    conn: &mut PgConnection,
    user: &CurrentUser,
    entity: &ImportEntity,
    source: &str,
    ids: &[String],
) -> AppResult<LookupResult> {
    let rows: Vec<(String, Uuid)> = sqlx::query_as(
        "SELECT external_id, record_id FROM core.external_refs
         WHERE company_id = $1 AND entity = $2 AND source = $3 AND external_id = ANY($4)",
    )
    .bind(user.company_id)
    .bind(&entity.describe().key)
    .bind(source)
    .bind(ids)
    .fetch_all(&mut *conn)
    .await?;
    let mut record_ids: Vec<Uuid> = rows.iter().map(|(_, r)| *r).collect();
    record_ids.sort();
    record_ids.dedup();
    let keys: HashMap<Uuid, String> = entity
        .keys_of(conn, user, &record_ids)
        .await?
        .ok_or_else(|| {
            AppError::Validation(format!(
                "{} cannot be looked up by external id",
                entity.describe().key
            ))
        })?
        .into_iter()
        .collect();
    let values = rows
        .iter()
        .filter_map(|(id, record)| keys.get(record).map(|key| (id.clone(), key.clone())))
        .collect();
    Ok(LookupResult {
        values,
        records: rows.into_iter().collect(),
    })
}

/// Stores the reference `key -> record_id` of `entity` and returns its id. `stale` is a stored
/// reference with the same key whose record is gone: it is replaced. A reference that another
/// run stored meanwhile is a conflict, so the import plans again.
pub async fn attach(
    conn: &mut PgConnection,
    user: &CurrentUser,
    entity: &str,
    record_id: Uuid,
    key: &RefKey,
    stale: Option<Uuid>,
) -> AppResult<Uuid> {
    if let Some(stale) = stale {
        sqlx::query("DELETE FROM core.external_refs WHERE id = $1 AND company_id = $2")
            .bind(stale)
            .bind(user.company_id)
            .execute(&mut *conn)
            .await?;
    }
    let id: Option<Uuid> = sqlx::query_scalar(
        "INSERT INTO core.external_refs
            (id, company_id, entity, record_id, source, external_id, created_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7)
         ON CONFLICT (company_id, entity, source, external_id) DO NOTHING
         RETURNING id",
    )
    .bind(crate::new_id())
    .bind(user.company_id)
    .bind(entity)
    .bind(record_id)
    .bind(&key.0)
    .bind(&key.1)
    .bind(user.user_id)
    .fetch_optional(conn)
    .await?;
    id.ok_or_else(|| {
        AppError::Conflict(format!(
            "{EXTERNAL_ID} {} of {} was stored by another run",
            key.1, key.0
        ))
    })
}

/// The data of the audit event of a reference.
pub fn audit_data(
    entity: &str,
    record_id: Uuid,
    key: &RefKey,
) -> serde_json::Map<String, serde_json::Value> {
    let mut data = serde_json::Map::new();
    data.insert("entity".into(), entity.into());
    data.insert("record_id".into(), record_id.to_string().into());
    data.insert(EXTERNAL_SOURCE.into(), key.0.clone().into());
    data.insert(EXTERNAL_ID.into(), key.1.clone().into());
    data
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn match_on_reads_and_writes_its_names() {
        for m in [MatchOn::Key, MatchOn::ExternalId] {
            assert_eq!(MatchOn::try_from(m.as_str().to_string()), Ok(m));
            assert_eq!(serde_json::to_value(m).unwrap(), m.as_str());
        }
        assert!(MatchOn::try_from("code".to_string()).is_err());
        assert_eq!(MatchOn::default(), MatchOn::Key);
    }

    #[test]
    fn a_reference_needs_a_source_and_bounded_values() {
        assert_eq!(
            check(Some("legacy"), "X-1"),
            Ok(("legacy".into(), "X-1".into()))
        );
        assert_eq!(check(None, "X-1").unwrap_err().0, EXTERNAL_SOURCE);
        let long_id = "x".repeat(MAX_EXTERNAL_ID + 1);
        assert_eq!(check(Some("legacy"), &long_id).unwrap_err().0, EXTERNAL_ID);
        assert!(check(Some("legacy"), &"x".repeat(MAX_EXTERNAL_ID)).is_ok());
        let long_source = "s".repeat(MAX_SOURCE + 1);
        assert_eq!(
            check(Some(&long_source), "X-1").unwrap_err().0,
            EXTERNAL_SOURCE
        );
    }

    #[test]
    fn the_audit_data_names_the_record_and_the_reference() {
        let id = Uuid::nil();
        assert_eq!(
            serde_json::Value::from(audit_data("products", id, &("legacy".into(), "X-1".into()))),
            serde_json::json!({
                "entity": "products",
                "record_id": id.to_string(),
                "external_source": "legacy",
                "external_id": "X-1",
            })
        );
    }
}
