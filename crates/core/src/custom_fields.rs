//! Integrator-defined custom fields (ADR 0118): extra fields an administrator defines per company
//! for customers, contacts, suppliers and products, for the columns a company brings from its
//! previous system that are not fields of the core model.
//!
//! Customers, contacts and products are shared between the companies, so the definitions belong
//! to a company and the values live in a side table keyed by `(company, entity, record)`
//! (`core.custom_field_values`), like the external references (ADR 0103), not on the record. The
//! values have their own endpoints, so saving a whole record never wipes them.
//!
//! How a value is stored (one JSON value per key, whatever the kind):
//!
//! | kind      | stored as                                                        |
//! |-----------|------------------------------------------------------------------|
//! | `text`    | a JSON string, trimmed, at most [`MAX_TEXT`] characters          |
//! | `number`  | a JSON **string** with the normalised decimal (`"12.5"`, no trailing zeros), so no precision is lost; `,` or `.` is accepted as decimal mark on the way in |
//! | `boolean` | a JSON boolean                                                   |
//! | `date`    | a JSON string `YYYY-MM-DD`                                       |
//! | `choice`  | a JSON string equal to the `value` of one of the definition's options |
//!
//! [`validate_value`] is the one place that reads a value; the API passes typed JSON, the importer
//! passes the text of a cell. A JSON null or an empty string clears a key ([`is_clear`]).

use std::collections::{BTreeMap, HashMap, HashSet};

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::Json;
use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;
use serde_json::{Map, Value};
use sqlx::types::Json as SqlJson;
use sqlx::{FromRow, PgConnection};
use utoipa::{IntoParams, ToSchema};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use uuid::Uuid;

use crate::auth::Permission;
use crate::concurrency::check_version;
use crate::csv_io::{format_decimal, parse_bool, parse_decimal};
use crate::language::is_iso_639_1;
use crate::{audit, new_id, AppError, AppResult, AppState, CurrentUser};

type ErrorBody = crate::error::ErrorBody;

/// Longest key, in characters.
pub const MAX_KEY: usize = 64;
/// Longest label of a definition or an option, in characters.
pub const MAX_LABEL: usize = 200;
/// Longest value of a `text` field and longest option value, in characters.
pub const MAX_TEXT: usize = 2000;
/// Most options of a `choice`.
pub const MAX_OPTIONS: usize = 200;
/// Most keys one record can hold values for.
pub const MAX_VALUES: usize = 200;
/// The prefix of the import and export column of a custom field: `cf_<key>`.
pub const COLUMN_PREFIX: &str = "cf_";
/// The entity name of the audit events of a record's values.
pub const AUDIT_ENTITY: &str = "custom_field_values";

/// The records custom fields can be defined for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = CustomFieldEntity)]
pub enum Entity {
    Customer,
    Contact,
    Supplier,
    Product,
}

impl Entity {
    pub const ALL: [Entity; 4] = [
        Entity::Customer,
        Entity::Contact,
        Entity::Supplier,
        Entity::Product,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Entity::Customer => "customer",
            Entity::Contact => "contact",
            Entity::Supplier => "supplier",
            Entity::Product => "product",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        Entity::ALL.into_iter().find(|e| e.as_str() == s)
    }

    /// Needed to read the definitions and the values of the entity.
    pub fn read_permission(self) -> Permission {
        match self {
            Entity::Customer | Entity::Contact => Permission::CustomersRead,
            Entity::Supplier => Permission::PurchasingRead,
            Entity::Product => Permission::ProductsRead,
        }
    }

    /// Needed to change the values of a record of the entity.
    pub fn write_permission(self) -> Permission {
        match self {
            Entity::Customer => Permission::CustomersWrite,
            Entity::Contact => Permission::ContactsWrite,
            Entity::Supplier => Permission::PurchasingWrite,
            Entity::Product => Permission::ProductsWrite,
        }
    }

    /// Whether the record exists and the company of the caller may see it: suppliers belong to
    /// one company, customers, contacts and products are shared.
    async fn record_exists(
        self,
        conn: &mut PgConnection,
        company_id: Uuid,
        id: Uuid,
    ) -> AppResult<bool> {
        let sql = match self {
            Entity::Customer => "SELECT EXISTS (SELECT 1 FROM crm.customers WHERE id = $1)",
            Entity::Contact => "SELECT EXISTS (SELECT 1 FROM crm.contacts WHERE id = $1)",
            Entity::Product => "SELECT EXISTS (SELECT 1 FROM products.products WHERE id = $1)",
            Entity::Supplier => {
                "SELECT EXISTS (SELECT 1 FROM purchasing.suppliers
                                WHERE id = $1 AND company_id = $2)"
            }
        };
        let query = sqlx::query_scalar(sql).bind(id);
        let query = if self == Entity::Supplier {
            query.bind(company_id)
        } else {
            query
        };
        Ok(query.fetch_one(conn).await?)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = CustomFieldKind)]
pub enum Kind {
    Text,
    Number,
    Boolean,
    Date,
    Choice,
}

impl Kind {
    pub fn as_str(self) -> &'static str {
        match self {
            Kind::Text => "text",
            Kind::Number => "number",
            Kind::Boolean => "boolean",
            Kind::Date => "date",
            Kind::Choice => "choice",
        }
    }

    fn parse(s: &str) -> Option<Self> {
        [
            Kind::Text,
            Kind::Number,
            Kind::Boolean,
            Kind::Date,
            Kind::Choice,
        ]
        .into_iter()
        .find(|k| k.as_str() == s)
    }
}

/// One option of a `choice`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct ChoiceOption {
    /// What is stored and what an import file holds.
    pub value: String,
    /// What a person sees, by ISO 639-1 language code; a client shows `value` when it has none.
    #[serde(default)]
    pub labels: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct CustomFieldDefinition {
    pub id: Uuid,
    pub entity: Entity,
    pub key: String,
    /// What a person sees, by ISO 639-1 language code; at least one.
    pub labels: BTreeMap<String, String>,
    pub kind: Kind,
    /// The options of a `choice`; empty for the other kinds.
    pub options: Vec<ChoiceOption>,
    pub sort_order: i32,
    /// A retired definition keeps its stored values readable but accepts no new ones.
    pub active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CustomFieldDefinitionInput {
    pub entity: Entity,
    /// snake_case: a lowercase letter first, then lowercase letters, digits and `_`; at most 64
    /// characters. The import and export column is `cf_<key>`.
    pub key: String,
    /// At least one label, by ISO 639-1 language code.
    pub labels: BTreeMap<String, String>,
    pub kind: Kind,
    /// At least one for `choice`, forbidden for the other kinds.
    #[serde(default)]
    pub options: Vec<ChoiceOption>,
    #[serde(default)]
    pub sort_order: i32,
    #[serde(default = "default_true")]
    pub active: bool,
}

fn default_true() -> bool {
    true
}

/// A key is snake_case: starts with a lowercase letter, then lowercase letters, digits, `_`.
pub fn validate_key(key: &str) -> Result<(), String> {
    let mut chars = key.chars();
    let first_ok = chars.next().is_some_and(|c| c.is_ascii_lowercase());
    let rest_ok = chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
    if !first_ok || !rest_ok || key.len() > MAX_KEY {
        return Err(format!(
            "key must be snake_case (a-z, 0-9, _; starting with a letter; at most {MAX_KEY} characters)"
        ));
    }
    Ok(())
}

/// The key of an import or export column `cf_<key>`; None when `column` is no such column. The
/// key has the shape of [`validate_key`]; whether it is defined is for the caller to check.
pub fn column_key(column: &str) -> Option<&str> {
    let key = column.strip_prefix(COLUMN_PREFIX)?;
    validate_key(key).ok().map(|_| key)
}

/// The import and export column of `key`.
pub fn column_name(key: &str) -> String {
    format!("{COLUMN_PREFIX}{key}")
}

/// Refuses a NUL character: Postgres cannot store `\u0000` in a jsonb value.
fn no_nul(s: &str, what: &str) -> Result<(), String> {
    if s.contains('\0') {
        Err(format!("{what} must not contain a NUL character"))
    } else {
        Ok(())
    }
}

fn clean_labels(
    what: &str,
    labels: &BTreeMap<String, String>,
    at_least_one: bool,
) -> Result<BTreeMap<String, String>, String> {
    if at_least_one && labels.is_empty() {
        return Err(format!("{what} needs at least one label"));
    }
    let mut out = BTreeMap::new();
    for (language, label) in labels {
        if !is_iso_639_1(language) {
            return Err(format!(
                "'{language}' is not an ISO 639-1 language code (a label of {what})"
            ));
        }
        no_nul(label, &format!("a label of {what}"))?;
        let label = label.trim();
        if label.is_empty() || label.chars().count() > MAX_LABEL {
            return Err(format!(
                "a label of {what} must have 1 to {MAX_LABEL} characters"
            ));
        }
        out.insert(language.clone(), label.to_string());
    }
    Ok(out)
}

/// Validates and normalises a definition (trims labels and option values).
pub fn validate_input(
    input: &CustomFieldDefinitionInput,
) -> Result<CustomFieldDefinitionInput, String> {
    validate_key(&input.key)?;
    let labels = clean_labels("the field", &input.labels, true)?;
    let options = match input.kind {
        Kind::Choice => {
            if input.options.is_empty() || input.options.len() > MAX_OPTIONS {
                return Err(format!("a choice needs 1 to {MAX_OPTIONS} options"));
            }
            let mut seen = HashSet::new();
            let mut out = Vec::new();
            for o in &input.options {
                no_nul(&o.value, "an option value")?;
                let value = o.value.trim();
                if value.is_empty() || value.chars().count() > MAX_LABEL {
                    return Err(format!(
                        "an option value must have 1 to {MAX_LABEL} characters"
                    ));
                }
                if !seen.insert(value.to_string()) {
                    return Err(format!("duplicate option value {value}"));
                }
                out.push(ChoiceOption {
                    value: value.to_string(),
                    labels: clean_labels(&format!("option {value}"), &o.labels, false)?,
                });
            }
            out
        }
        _ => {
            if !input.options.is_empty() {
                return Err("options are only allowed for a choice".into());
            }
            Vec::new()
        }
    };
    Ok(CustomFieldDefinitionInput {
        entity: input.entity,
        key: input.key.clone(),
        labels,
        kind: input.kind,
        options,
        sort_order: input.sort_order,
        active: input.active,
    })
}

fn checked(input: &CustomFieldDefinitionInput) -> AppResult<CustomFieldDefinitionInput> {
    validate_input(input).map_err(AppError::Validation)
}

/// Whether a value given to the API or read from a cell means "no value": a JSON null, or text
/// that is empty or only spaces. It removes the key.
pub fn is_clear(raw: &Value) -> bool {
    match raw {
        Value::Null => true,
        Value::String(s) => s.trim().is_empty(),
        _ => false,
    }
}

/// The decimal text of an unquoted JSON number. JSON parsing turns a fraction into an `f64`, which
/// silently rounds digits beyond about 15, so a fraction is accepted only when it has at most 15
/// significant digits and no exponent (then the shortest decimal of the `f64` is what was sent);
/// whole numbers are exact. Anything else must be sent as a string.
fn json_number_text(n: &serde_json::Number) -> Result<String, String> {
    if n.is_i64() || n.is_u64() {
        return Ok(n.to_string());
    }
    let text = n.to_string();
    let digits = text.trim_start_matches('-').replace('.', "");
    let significant = digits.trim_matches('0').len();
    if text.contains(['e', 'E']) || significant > 15 {
        return Err(format!(
            "{text} cannot be read as an exact number from JSON; send it as a string"
        ));
    }
    Ok(text)
}

/// Checks `raw` against the definition and returns what is stored (see the table in the module
/// documentation). `raw` is typed JSON from the API or the text of a cell of an import file
/// (`Value::String`); a value that [`is_clear`] is not a value and is refused here. The error
/// names what is wrong, not the field.
pub fn validate_value(def: &CustomFieldDefinition, raw: &Value) -> Result<Value, String> {
    let text = |raw: &Value| -> Result<String, String> {
        match raw {
            Value::String(s) => {
                no_nul(s, "a value")?;
                Ok(s.trim().to_string())
            }
            other => Err(format!("{other} is not text")),
        }
    };
    match def.kind {
        Kind::Text => {
            let s = text(raw)?;
            if s.is_empty() {
                return Err("a value is required".into());
            }
            if s.chars().count() > MAX_TEXT {
                return Err(format!("the text is longer than {MAX_TEXT} characters"));
            }
            Ok(Value::String(s))
        }
        Kind::Number => {
            let s = match raw {
                Value::Number(n) => json_number_text(n)?,
                Value::String(s) => s.trim().to_string(),
                other => return Err(format!("{other} is not a number")),
            };
            let d = parse_decimal(&s)?;
            Ok(Value::String(format_decimal(d)))
        }
        Kind::Boolean => match raw {
            Value::Bool(b) => Ok(Value::Bool(*b)),
            Value::String(s) => parse_bool(s.trim()).map(Value::Bool),
            other => Err(format!("{other} is not true or false")),
        },
        Kind::Date => {
            let s = text(raw)?;
            let ok = s.len() == 10
                && NaiveDate::parse_from_str(&s, "%Y-%m-%d")
                    .is_ok_and(|d| d.format("%Y-%m-%d").to_string() == s);
            if ok {
                Ok(Value::String(s))
            } else {
                Err(format!("{s:?} is not a date (YYYY-MM-DD)"))
            }
        }
        Kind::Choice => {
            let s = text(raw)?;
            if def.options.iter().any(|o| o.value == s) {
                Ok(Value::String(s))
            } else {
                let allowed: Vec<&str> = def.options.iter().map(|o| o.value.as_str()).collect();
                Err(format!(
                    "{s:?} is not one of the options ({})",
                    allowed.join(", ")
                ))
            }
        }
    }
}

/// How an import or a client writes the stored `value` of a field as text (the cell of an export).
pub fn value_text(value: &Value) -> String {
    match value {
        Value::String(s) => s.clone(),
        Value::Bool(b) => b.to_string(),
        Value::Null => String::new(),
        other => other.to_string(),
    }
}

// ---------------------------------------------------------------------------------------------
// Definitions
// ---------------------------------------------------------------------------------------------

#[derive(FromRow)]
struct Row {
    id: Uuid,
    entity: String,
    key: String,
    labels: SqlJson<BTreeMap<String, String>>,
    kind: String,
    options: SqlJson<Vec<ChoiceOption>>,
    sort_order: i32,
    active: bool,
}

impl Row {
    fn into_api(self) -> CustomFieldDefinition {
        CustomFieldDefinition {
            id: self.id,
            // The table CHECKs admit only the known entities and kinds.
            entity: Entity::parse(&self.entity).unwrap_or(Entity::Customer),
            key: self.key,
            labels: self.labels.0,
            kind: Kind::parse(&self.kind).unwrap_or(Kind::Text),
            options: self.options.0,
            sort_order: self.sort_order,
            active: self.active,
        }
    }
}

const SELECT: &str = "SELECT id, entity, key, labels, kind, options, sort_order, active
                      FROM core.custom_field_definitions";

/// The definitions of `entity` of a company in display order, the retired ones too when
/// `with_retired`.
pub async fn definitions(
    conn: &mut PgConnection,
    company_id: Uuid,
    entity: Entity,
    with_retired: bool,
) -> AppResult<Vec<CustomFieldDefinition>> {
    let rows: Vec<Row> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{SELECT} WHERE company_id = $1 AND entity = $2 AND (active OR $3)
         ORDER BY sort_order, key"
    )))
    .bind(company_id)
    .bind(entity.as_str())
    .bind(with_retired)
    .fetch_all(conn)
    .await?;
    Ok(rows.into_iter().map(Row::into_api).collect())
}

async fn load(
    conn: &mut PgConnection,
    company_id: Uuid,
    id: Uuid,
) -> AppResult<CustomFieldDefinition> {
    sqlx::query_as::<_, Row>(sqlx::AssertSqlSafe(format!(
        "{SELECT} WHERE id = $1 AND company_id = $2"
    )))
    .bind(id)
    .bind(company_id)
    .fetch_optional(conn)
    .await?
    .map(Row::into_api)
    .ok_or(AppError::NotFound("custom field definition"))
}

/// Locking protocol between value writes and definition changes (ADR 0118). A transaction that
/// writes values takes the company's custom-field lock in shared mode ([`definitions_for_write`])
/// BEFORE it reads the definitions, and keeps it to the commit, so it validates against definitions
/// nobody can change meanwhile. An administrator's change or delete of a definition takes the same
/// lock exclusively before it looks at what is stored, so it waits for writers in flight and sees
/// their values as in use; one that commits first is seen by the writer, who validates against it.
/// It is one transaction-level advisory lock per company, always the first lock of a transaction,
/// so it cannot take part in a deadlock.
pub async fn lock_definitions(
    conn: &mut PgConnection,
    company_id: Uuid,
    exclusive: bool,
) -> AppResult<()> {
    let sql = if exclusive {
        "SELECT pg_advisory_xact_lock(hashtextextended('custom_fields:' || $1::text, 0))"
    } else {
        "SELECT pg_advisory_xact_lock_shared(hashtextextended('custom_fields:' || $1::text, 0))"
    };
    sqlx::query(sql).bind(company_id).execute(conn).await?;
    Ok(())
}

/// The active definitions of `entity` for a transaction that writes values: takes the shared lock
/// of the protocol above, then reads them. Every writer of values ([`apply`]) gets its definitions
/// here, in the transaction that writes.
pub async fn definitions_for_write(
    conn: &mut PgConnection,
    company_id: Uuid,
    entity: Entity,
) -> AppResult<Vec<CustomFieldDefinition>> {
    lock_definitions(conn, company_id, false).await?;
    definitions(conn, company_id, entity, false).await
}

/// How many records of the company hold a value for `key`, and, with `option`, that option.
async fn stored_uses(
    conn: &mut PgConnection,
    company_id: Uuid,
    entity: Entity,
    key: &str,
    option: Option<&str>,
) -> AppResult<i64> {
    Ok(sqlx::query_scalar(
        "SELECT count(*) FROM core.custom_field_values
         WHERE company_id = $1 AND entity = $2 AND jsonb_exists(\"values\", $3)
           AND ($4::text IS NULL OR \"values\" ->> $3 = $4)",
    )
    .bind(company_id)
    .bind(entity.as_str())
    .bind(key)
    .bind(option)
    .fetch_one(conn)
    .await?)
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct ListQuery {
    /// Only the definitions of this entity; without it, those of every entity the caller may
    /// read.
    entity: Option<Entity>,
}

/// The definitions of the company, retired ones included (a record keeps showing a retired
/// field's stored value). Needs the read permission of the entity: `customers.read` (customers,
/// contacts), `purchasing.read` (suppliers) or `products.read` (products); `custom_fields.admin`
/// is enough for every entity, so an administrator can list what they administer.
#[utoipa::path(get, path = "/custom-field-definitions", tag = "custom_fields", params(ListQuery),
    responses((status = 200, body = Vec<CustomFieldDefinition>), (status = 403, body = ErrorBody)))]
async fn list_definitions(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(q): Query<ListQuery>,
) -> AppResult<Json<Vec<CustomFieldDefinition>>> {
    let admin = user.can(Permission::CustomFieldsAdmin);
    let entities: Vec<Entity> = match q.entity {
        Some(e) => {
            if !admin {
                user.require(e.read_permission())?;
            }
            vec![e]
        }
        None => Entity::ALL
            .into_iter()
            .filter(|e| admin || user.can(e.read_permission()))
            .collect(),
    };
    let mut conn = state.db.acquire().await?;
    let mut out = Vec::new();
    for e in entities {
        out.extend(definitions(&mut conn, user.company_id, e, true).await?);
    }
    Ok(Json(out))
}

/// Stores a new definition in the caller's transaction and records its audit event; a definition
/// with the same entity and key is a 409. `input` has been through [`validate_input`] and the
/// caller has checked `custom_fields.admin`. Returns the id of the definition.
pub async fn create(
    conn: &mut PgConnection,
    user: &CurrentUser,
    input: &CustomFieldDefinitionInput,
) -> AppResult<Uuid> {
    let id = new_id();
    let inserted = sqlx::query(
        "INSERT INTO core.custom_field_definitions
            (id, company_id, entity, key, labels, kind, options, sort_order, active, created_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
         ON CONFLICT (company_id, entity, key) DO NOTHING",
    )
    .bind(id)
    .bind(user.company_id)
    .bind(input.entity.as_str())
    .bind(&input.key)
    .bind(SqlJson(&input.labels))
    .bind(input.kind.as_str())
    .bind(SqlJson(&input.options))
    .bind(input.sort_order)
    .bind(input.active)
    .bind(user.user_id)
    .execute(&mut *conn)
    .await?
    .rows_affected();
    if inserted == 0 {
        return Err(AppError::Conflict(format!(
            "a custom field {} of {} exists already",
            input.key,
            input.entity.as_str()
        )));
    }
    audit::record(
        conn,
        user,
        "custom_field_definition",
        id,
        "created",
        serde_json::json!({ "entity": input.entity.as_str(), "key": input.key }),
    )
    .await?;
    Ok(id)
}

#[utoipa::path(post, path = "/custom-field-definitions", tag = "custom_fields",
    request_body = CustomFieldDefinitionInput,
    responses((status = 201, body = CustomFieldDefinition), (status = 403, body = ErrorBody),
        (status = 409, body = ErrorBody), (status = 422, body = ErrorBody)))]
async fn create_definition(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(input): Json<CustomFieldDefinitionInput>,
) -> AppResult<(StatusCode, Json<CustomFieldDefinition>)> {
    user.require(Permission::CustomFieldsAdmin)?;
    let input = checked(&input)?;
    let mut tx = state.db.begin().await?;
    let id = create(&mut tx, &user, &input).await?;
    let created = load(&mut tx, user.company_id, id).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(created)))
}

/// Replaces a definition. Its entity, key and kind cannot change once a record holds a value for
/// it (409), and an option that a record uses cannot be removed (409).
#[utoipa::path(put, path = "/custom-field-definitions/{id}", tag = "custom_fields",
    params(("id" = Uuid, Path)), request_body = CustomFieldDefinitionInput,
    responses((status = 200, body = CustomFieldDefinition), (status = 403, body = ErrorBody),
        (status = 404, body = ErrorBody), (status = 409, body = ErrorBody),
        (status = 422, body = ErrorBody)))]
async fn update_definition(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<CustomFieldDefinitionInput>,
) -> AppResult<Json<CustomFieldDefinition>> {
    user.require(Permission::CustomFieldsAdmin)?;
    let input = checked(&input)?;
    let mut tx = state.db.begin().await?;
    lock_definitions(&mut tx, user.company_id, true).await?;
    let old: CustomFieldDefinition = {
        let row: Row = sqlx::query_as(sqlx::AssertSqlSafe(format!(
            "{SELECT} WHERE id = $1 AND company_id = $2 FOR UPDATE"
        )))
        .bind(id)
        .bind(user.company_id)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or(AppError::NotFound("custom field definition"))?;
        row.into_api()
    };
    if old.entity != input.entity || old.key != input.key || old.kind != input.kind {
        let used = stored_uses(&mut tx, user.company_id, old.entity, &old.key, None).await?;
        if used > 0 {
            return Err(AppError::Conflict(format!(
                "custom field {} is in use on {used} records; its entity, key and kind cannot change",
                old.key
            )));
        }
    } else if old.kind == Kind::Choice {
        for o in &old.options {
            if input.options.iter().all(|n| n.value.trim() != o.value) {
                let used = stored_uses(
                    &mut tx,
                    user.company_id,
                    old.entity,
                    &old.key,
                    Some(&o.value),
                )
                .await?;
                if used > 0 {
                    return Err(AppError::Conflict(format!(
                        "option {} of {} is in use on {used} records and cannot be removed",
                        o.value, old.key
                    )));
                }
            }
        }
    }
    let updated = sqlx::query(
        "UPDATE core.custom_field_definitions
         SET entity = $3, key = $4, labels = $5, kind = $6, options = $7, sort_order = $8,
             active = $9, updated_at = now()
         WHERE id = $1 AND company_id = $2
           AND NOT EXISTS (SELECT 1 FROM core.custom_field_definitions o
                           WHERE o.company_id = $2 AND o.entity = $3 AND o.key = $4 AND o.id <> $1)",
    )
    .bind(id)
    .bind(user.company_id)
    .bind(input.entity.as_str())
    .bind(&input.key)
    .bind(SqlJson(&input.labels))
    .bind(input.kind.as_str())
    .bind(SqlJson(&input.options))
    .bind(input.sort_order)
    .bind(input.active)
    .execute(&mut *tx)
    .await?
    .rows_affected();
    if updated == 0 {
        return Err(AppError::Conflict(format!(
            "a custom field {} of {} exists already",
            input.key,
            input.entity.as_str()
        )));
    }
    audit::record(
        &mut tx,
        &user,
        "custom_field_definition",
        id,
        "updated",
        serde_json::json!({ "entity": input.entity.as_str(), "key": input.key }),
    )
    .await?;
    let saved = load(&mut tx, user.company_id, id).await?;
    tx.commit().await?;
    Ok(Json(saved))
}

/// Deletes an unused definition. One that a record holds a value for is refused with 409:
/// deactivate it with `active: false` instead, which keeps the values readable.
#[utoipa::path(delete, path = "/custom-field-definitions/{id}", tag = "custom_fields",
    params(("id" = Uuid, Path)),
    responses((status = 204), (status = 403, body = ErrorBody), (status = 404, body = ErrorBody),
        (status = 409, body = ErrorBody)))]
async fn delete_definition(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> AppResult<StatusCode> {
    user.require(Permission::CustomFieldsAdmin)?;
    let mut tx = state.db.begin().await?;
    lock_definitions(&mut tx, user.company_id, true).await?;
    let (entity, key): (String, String) = sqlx::query_as(
        "SELECT entity, key FROM core.custom_field_definitions
         WHERE id = $1 AND company_id = $2 FOR UPDATE",
    )
    .bind(id)
    .bind(user.company_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or(AppError::NotFound("custom field definition"))?;
    let entity_kind = Entity::parse(&entity).unwrap_or(Entity::Customer);
    let used = stored_uses(&mut tx, user.company_id, entity_kind, &key, None).await?;
    if used > 0 {
        return Err(AppError::Conflict(format!(
            "custom field {key} is in use on {used} records and cannot be deleted; deactivate it instead"
        )));
    }
    sqlx::query("DELETE FROM core.custom_field_definitions WHERE id = $1 AND company_id = $2")
        .bind(id)
        .bind(user.company_id)
        .execute(&mut *tx)
        .await?;
    audit::record(
        &mut tx,
        &user,
        "custom_field_definition",
        id,
        "deleted",
        serde_json::json!({ "entity": entity, "key": key }),
    )
    .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

// ---------------------------------------------------------------------------------------------
// Values
// ---------------------------------------------------------------------------------------------

/// The custom values of one record for the caller's company.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct CustomFieldValues {
    pub entity: Entity,
    pub record_id: Uuid,
    /// `{key: value}`, the values as stored (see the module documentation of the kinds): text,
    /// date and choice as strings, number as a decimal string, boolean as a boolean. Includes
    /// the keys of retired definitions.
    #[schema(value_type = Object)]
    pub values: Map<String, Value>,
    /// 0 means the record has no stored row, which is not the same as an empty `values` object:
    /// send the `version` you read back as `expected_version` even when `values` is empty.
    pub version: i64,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct CustomFieldValuesInput {
    /// The keys to change: each key of an active definition; a JSON null or an empty string
    /// clears the key. The keys not named keep their value.
    // Read as the tokens sent, so a number can be checked against what JSON parsing makes of it.
    #[schema(value_type = Object)]
    pub values: BTreeMap<String, Box<RawValue>>,
    /// The `version` the client read, echoed back as it was returned (0 for a record with no
    /// stored row, also when `values` came back empty); a save against another one is refused
    /// (409 `record_changed`). Without it the last write wins.
    #[serde(default)]
    pub expected_version: Option<i64>,
}

/// One change of one key: the new value, or None to remove it.
pub type Change = (String, Option<Value>);

async fn stored(
    conn: &mut PgConnection,
    company_id: Uuid,
    entity: Entity,
    record_id: Uuid,
    lock: bool,
) -> AppResult<Option<(Map<String, Value>, i64)>> {
    let sql = if lock {
        "SELECT \"values\", version FROM core.custom_field_values
         WHERE company_id = $1 AND entity = $2 AND record_id = $3 FOR UPDATE"
    } else {
        "SELECT \"values\", version FROM core.custom_field_values
         WHERE company_id = $1 AND entity = $2 AND record_id = $3"
    };
    let row: Option<(SqlJson<Map<String, Value>>, i64)> = sqlx::query_as(sql)
        .bind(company_id)
        .bind(entity.as_str())
        .bind(record_id)
        .fetch_optional(conn)
        .await?;
    Ok(row.map(|(v, version)| (v.0, version)))
}

/// The stored values of the records `ids` of one entity for a company, with `lock` locked until
/// the end of the transaction. Records without values are left out.
pub async fn load_values(
    conn: &mut PgConnection,
    company_id: Uuid,
    entity: Entity,
    ids: &[Uuid],
    lock: bool,
) -> AppResult<HashMap<Uuid, Map<String, Value>>> {
    if ids.is_empty() {
        return Ok(HashMap::new());
    }
    let sql = if lock {
        "SELECT record_id, \"values\" FROM core.custom_field_values
         WHERE company_id = $1 AND entity = $2 AND record_id = ANY($3)
         ORDER BY record_id FOR UPDATE"
    } else {
        "SELECT record_id, \"values\" FROM core.custom_field_values
         WHERE company_id = $1 AND entity = $2 AND record_id = ANY($3)"
    };
    let rows: Vec<(Uuid, SqlJson<Map<String, Value>>)> = sqlx::query_as(sql)
        .bind(company_id)
        .bind(entity.as_str())
        .bind(ids)
        .fetch_all(conn)
        .await?;
    Ok(rows.into_iter().map(|(id, v)| (id, v.0)).collect())
}

/// What `changes` would change in `current`: the keys whose value differs (a removal of a key
/// that is not stored is no change).
pub fn effective_changes(
    current: Option<&Map<String, Value>>,
    changes: Vec<Change>,
) -> Vec<Change> {
    changes
        .into_iter()
        .filter(|(key, value)| current.and_then(|c| c.get(key)) != value.as_ref())
        .collect()
}

/// The message of the per-record limit, for the plan of an import and the write.
pub fn too_many_values() -> String {
    format!("a record holds at most {MAX_VALUES} custom values")
}

/// How many values a record would hold after `changes` (already reduced by [`effective_changes`])
/// are applied to `current`: removals count, so a replacement at the limit stays valid.
pub fn merged_len(current: Option<&Map<String, Value>>, changes: &[Change]) -> usize {
    let mut len = current.map_or(0, Map::len);
    for (key, value) in changes {
        let stored = current.is_some_and(|c| c.contains_key(key));
        match (value, stored) {
            (Some(_), false) => len += 1,
            (None, true) => len -= 1,
            _ => {}
        }
    }
    len
}

/// Applies `changes` to the stored values of a record in the caller's transaction: merges them,
/// writes the row and records one audit event naming the changed keys. Nothing is written when
/// nothing differs. `expected_version` is the optimistic lock (0 stands for a record without
/// values). The transaction must have read its definitions with [`definitions_for_write`]
/// (see the locking protocol at [`lock_definitions`]). `extra` is added to the data of the audit event (the source of an import). The caller
/// has checked the permission and the record. Returns the values and version now stored.
pub async fn apply(
    conn: &mut PgConnection,
    user: &CurrentUser,
    entity: Entity,
    record_id: Uuid,
    changes: Vec<Change>,
    expected_version: Option<i64>,
    extra: Map<String, Value>,
) -> AppResult<(Map<String, Value>, i64)> {
    let existing = stored(conn, user.company_id, entity, record_id, true).await?;
    let version = existing.as_ref().map_or(0, |(_, v)| *v);
    check_version(
        expected_version,
        version,
        &format!("the custom fields of this {}", entity.as_str()),
    )?;
    let current = existing.map(|(v, _)| v);
    let changes = effective_changes(current.as_ref(), changes);
    let mut values = current.clone().unwrap_or_default();
    if changes.is_empty() {
        return Ok((values, version));
    }
    for (key, value) in &changes {
        match value {
            Some(v) => values.insert(key.clone(), v.clone()),
            None => values.remove(key),
        };
    }
    if values.len() > MAX_VALUES {
        return Err(AppError::Validation(too_many_values()));
    }
    let new_version = if current.is_some() {
        sqlx::query_scalar(
            "UPDATE core.custom_field_values SET \"values\" = $4, updated_by = $5, updated_at = now()
             WHERE company_id = $1 AND entity = $2 AND record_id = $3
             RETURNING version",
        )
        .bind(user.company_id)
        .bind(entity.as_str())
        .bind(record_id)
        .bind(SqlJson(&values))
        .bind(user.user_id)
        .fetch_one(&mut *conn)
        .await?
    } else {
        let inserted: Option<i64> = sqlx::query_scalar(
            "INSERT INTO core.custom_field_values (company_id, entity, record_id, \"values\", updated_by)
             VALUES ($1, $2, $3, $4, $5)
             ON CONFLICT (company_id, entity, record_id) DO NOTHING
             RETURNING version",
        )
        .bind(user.company_id)
        .bind(entity.as_str())
        .bind(record_id)
        .bind(SqlJson(&values))
        .bind(user.user_id)
        .fetch_optional(&mut *conn)
        .await?;
        // Another transaction stored the first values meanwhile. A request that read a version
        // is told its version is stale; one that did not (an import) plans again.
        inserted.ok_or_else(|| {
            if expected_version.is_some() {
                AppError::ConflictCode(
                    crate::concurrency::RECORD_CHANGED,
                    format!(
                        "the custom fields of this {} were changed by someone else; reload it before saving",
                        entity.as_str()
                    ),
                )
            } else {
                AppError::ConflictCode(
                    crate::error::RETRY,
                    "the custom fields were changed by someone else; try again".into(),
                )
            }
        })?
    };
    let keys: Vec<&str> = changes.iter().map(|(k, _)| k.as_str()).collect();
    let mut data = extra;
    data.insert("entity".into(), entity.as_str().into());
    data.insert("keys".into(), keys.into());
    audit::record(
        conn,
        user,
        AUDIT_ENTITY,
        record_id,
        "updated",
        Value::Object(data),
    )
    .await?;
    Ok((values, new_version))
}

/// The definitions by key, for validating the cells of an import or the body of a request.
pub fn by_key(defs: Vec<CustomFieldDefinition>) -> HashMap<String, CustomFieldDefinition> {
    defs.into_iter().map(|d| (d.key.clone(), d)).collect()
}

/// The values of a request as typed JSON. JSON parsing turns a fraction into an `f64`, which can
/// round it to a shorter number (`0.1000000000000000055` becomes `0.1`) that would then pass as
/// what was sent; so an unquoted number that is not a whole number must be, digit for digit, the
/// number it was parsed into, without exponent. Anything else must be sent as a string.
fn typed_values(raw: &BTreeMap<String, Box<RawValue>>) -> AppResult<Map<String, Value>> {
    let mut problems = Vec::new();
    let mut values = Map::new();
    for (key, token) in raw {
        let token = token.get().trim();
        let value: Value =
            serde_json::from_str(token).map_err(|e| AppError::Validation(format!("{key}: {e}")))?;
        if let Value::Number(n) = &value
            && !number_token_is_exact(token, n)
        {
            problems.push(format!(
                "{key}: {token} cannot be read as an exact number from JSON; send it as a string"
            ));
            continue;
        }
        values.insert(key.clone(), value);
    }
    if problems.is_empty() {
        Ok(values)
    } else {
        Err(AppError::Validation(problems.join("; ")))
    }
}

/// Whether the number JSON parsing made of `token` is exactly the number written there.
fn number_token_is_exact(token: &str, parsed: &serde_json::Number) -> bool {
    if parsed.is_i64() || parsed.is_u64() {
        return true;
    }
    match (
        Decimal::from_str_exact(token),
        Decimal::from_str_exact(&parsed.to_string()),
    ) {
        (Ok(sent), Ok(read)) => sent == read,
        _ => false,
    }
}

/// Turns the body of a request into changes: every key must have an active definition and every
/// value must be valid for it. All problems are reported together.
fn changes_of(
    defs: &HashMap<String, CustomFieldDefinition>,
    values: &Map<String, Value>,
) -> AppResult<Vec<Change>> {
    let mut problems = Vec::new();
    let mut changes = Vec::new();
    let mut keys: Vec<&String> = values.keys().collect();
    keys.sort();
    for key in keys {
        let raw = &values[key];
        let Some(def) = defs.get(key) else {
            problems.push(format!("{key}: no active custom field with this key"));
            continue;
        };
        if is_clear(raw) {
            changes.push((key.clone(), None));
        } else {
            match validate_value(def, raw) {
                Ok(v) => changes.push((key.clone(), Some(v))),
                Err(m) => problems.push(format!("{key}: {m}")),
            }
        }
    }
    if problems.is_empty() {
        Ok(changes)
    } else {
        Err(AppError::Validation(problems.join("; ")))
    }
}

async fn require_record(
    conn: &mut PgConnection,
    user: &CurrentUser,
    entity: Entity,
    record_id: Uuid,
) -> AppResult<()> {
    if entity
        .record_exists(conn, user.company_id, record_id)
        .await?
    {
        Ok(())
    } else {
        Err(AppError::NotFound("record"))
    }
}

/// The custom values of a record. Needs the read permission of the entity.
#[utoipa::path(get, path = "/custom-fields/{entity}/{record_id}", tag = "custom_fields",
    params(("entity" = Entity, Path), ("record_id" = Uuid, Path)),
    responses((status = 200, body = CustomFieldValues), (status = 403, body = ErrorBody),
        (status = 404, body = ErrorBody)))]
async fn get_values(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((entity, record_id)): Path<(Entity, Uuid)>,
) -> AppResult<Json<CustomFieldValues>> {
    user.require(entity.read_permission())?;
    let mut conn = state.db.acquire().await?;
    require_record(&mut conn, &user, entity, record_id).await?;
    let (values, version) = stored(&mut conn, user.company_id, entity, record_id, false)
        .await?
        .unwrap_or_default();
    Ok(Json(CustomFieldValues {
        entity,
        record_id,
        values,
        version,
    }))
}

/// Sets and clears custom values of a record: the keys named are changed, the others keep their
/// value. A key needs an active definition (422 otherwise); a null or empty string clears it.
/// Needs the write permission of the entity. 409 `record_changed` when `expected_version` is old.
#[utoipa::path(put, path = "/custom-fields/{entity}/{record_id}", tag = "custom_fields",
    params(("entity" = Entity, Path), ("record_id" = Uuid, Path)),
    request_body = CustomFieldValuesInput,
    responses((status = 200, body = CustomFieldValues), (status = 403, body = ErrorBody),
        (status = 404, body = ErrorBody), (status = 409, body = ErrorBody),
        (status = 422, body = ErrorBody)))]
async fn put_values(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((entity, record_id)): Path<(Entity, Uuid)>,
    Json(input): Json<CustomFieldValuesInput>,
) -> AppResult<Json<CustomFieldValues>> {
    user.require(entity.write_permission())?;
    let mut tx = state.db.begin().await?;
    require_record(&mut tx, &user, entity, record_id).await?;
    let defs = by_key(definitions_for_write(&mut tx, user.company_id, entity).await?);
    let changes = changes_of(&defs, &typed_values(&input.values)?)?;
    let mut extra = Map::new();
    extra.insert("source".into(), "api".into());
    let (values, version) = apply(
        &mut tx,
        &user,
        entity,
        record_id,
        changes,
        input.expected_version,
        extra,
    )
    .await?;
    tx.commit().await?;
    Ok(Json(CustomFieldValues {
        entity,
        record_id,
        values,
        version,
    }))
}

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(list_definitions, create_definition))
        .routes(routes!(update_definition, delete_definition))
        .routes(routes!(get_values, put_values))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn def(kind: Kind, options: &[&str]) -> CustomFieldDefinition {
        CustomFieldDefinition {
            id: Uuid::nil(),
            entity: Entity::Customer,
            key: "service_region".into(),
            labels: BTreeMap::from([("en".into(), "Service region".into())]),
            kind,
            options: options
                .iter()
                .map(|v| ChoiceOption {
                    value: v.to_string(),
                    labels: BTreeMap::new(),
                })
                .collect(),
            sort_order: 0,
            active: true,
        }
    }

    fn input(kind: Kind) -> CustomFieldDefinitionInput {
        CustomFieldDefinitionInput {
            entity: Entity::Product,
            key: "max_weight".into(),
            labels: BTreeMap::from([("en".into(), " Maximum weight ".into())]),
            kind,
            options: Vec::new(),
            sort_order: 0,
            active: true,
        }
    }

    #[test]
    fn text_is_trimmed_and_bounded() {
        let d = def(Kind::Text, &[]);
        assert_eq!(validate_value(&d, &json!("  north ")), Ok(json!("north")));
        assert!(validate_value(&d, &json!(5)).is_err());
        assert!(validate_value(&d, &json!("   ")).is_err());
        let long = "x".repeat(MAX_TEXT + 1);
        assert!(validate_value(&d, &json!(long)).is_err());
        assert!(validate_value(&d, &json!("x".repeat(MAX_TEXT))).is_ok());
    }

    #[test]
    fn numbers_are_stored_as_normalised_decimal_strings() {
        let d = def(Kind::Number, &[]);
        assert_eq!(validate_value(&d, &json!("12,50")), Ok(json!("12.5")));
        assert_eq!(validate_value(&d, &json!("12.50")), Ok(json!("12.5")));
        assert_eq!(validate_value(&d, &json!(7)), Ok(json!("7")));
        assert_eq!(validate_value(&d, &json!(0.25)), Ok(json!("0.25")));
        assert_eq!(validate_value(&d, &json!(" -3 ")), Ok(json!("-3")));
        assert!(validate_value(&d, &json!("1.234,5")).is_err());
        assert!(validate_value(&d, &json!("abc")).is_err());
        assert!(validate_value(&d, &json!(true)).is_err());
    }

    #[test]
    fn booleans_take_the_words_of_the_importer() {
        let d = def(Kind::Boolean, &[]);
        assert_eq!(validate_value(&d, &json!(true)), Ok(json!(true)));
        for yes in ["true", "YES", "1", "y", " Y "] {
            assert_eq!(validate_value(&d, &json!(yes)), Ok(json!(true)), "{yes}");
        }
        for no in ["false", "No", "0", "n"] {
            assert_eq!(validate_value(&d, &json!(no)), Ok(json!(false)), "{no}");
        }
        assert!(validate_value(&d, &json!("maybe")).is_err());
        assert!(validate_value(&d, &json!(1)).is_err());
    }

    #[test]
    fn json_numbers_keep_their_digits_or_are_refused() {
        let d = def(Kind::Number, &[]);
        let body = |raw: &str| serde_json::from_str::<Value>(raw).unwrap();
        assert_eq!(
            validate_value(&d, &body("12345678901234567")),
            Ok(json!("12345678901234567"))
        );
        assert_eq!(validate_value(&d, &body("-0.125")), Ok(json!("-0.125")));
        assert_eq!(validate_value(&d, &body("100.0")), Ok(json!("100")));
        for rounded in [
            "0.12345678901234567890",
            "1e300",
            "1.5e-7",
            "123456789012.3456789",
        ] {
            let e = validate_value(&d, &body(rounded)).unwrap_err();
            assert!(e.contains("send it as a string"), "{rounded}: {e}");
        }
        // The same digits as a string are exact.
        assert_eq!(
            validate_value(&d, &json!("0.12345678901234567890")),
            Ok(json!("0.1234567890123456789"))
        );
    }

    #[test]
    fn nul_characters_are_refused_everywhere() {
        let text = def(Kind::Text, &[]);
        assert!(validate_value(&text, &json!("a\u{0}b")).is_err());
        assert_eq!(
            validate_value(&text, &json!("é 日本 😀")),
            Ok(json!("é 日本 😀"))
        );
        let choice = def(Kind::Choice, &["a"]);
        assert!(validate_value(&choice, &json!("a\u{0}")).is_err());
        let mut i = input(Kind::Number);
        i.labels.insert("en".into(), "Max\u{0}".into());
        assert!(validate_input(&i).is_err());
        let mut c = input(Kind::Choice);
        c.options = vec![ChoiceOption {
            value: "x\u{0}".into(),
            labels: BTreeMap::new(),
        }];
        assert!(validate_input(&c).is_err());
        c.options[0].value = "x".into();
        c.options[0].labels.insert("en".into(), "X\u{0}".into());
        assert!(validate_input(&c).is_err());
    }

    #[test]
    fn merged_length_counts_removals() {
        let current: Map<String, Value> = (0..MAX_VALUES)
            .map(|i| (format!("k{i}"), json!("v")))
            .collect();
        let replace = vec![("k0".to_string(), Some(json!("w")))];
        assert_eq!(merged_len(Some(&current), &replace), MAX_VALUES);
        let add = vec![("new".to_string(), Some(json!("w")))];
        assert_eq!(merged_len(Some(&current), &add), MAX_VALUES + 1);
        let swap = vec![
            ("k0".to_string(), None),
            ("new".to_string(), Some(json!("w"))),
        ];
        assert_eq!(merged_len(Some(&current), &swap), MAX_VALUES);
        assert_eq!(merged_len(None, &add), 1);
    }

    #[test]
    fn dates_are_iso_calendar_dates() {
        let d = def(Kind::Date, &[]);
        assert_eq!(
            validate_value(&d, &json!("2027-02-28")),
            Ok(json!("2027-02-28"))
        );
        assert!(validate_value(&d, &json!("2027-02-30")).is_err());
        assert!(validate_value(&d, &json!("28/02/2027")).is_err());
        assert!(validate_value(&d, &json!("2027-2-8")).is_err());
        // chrono accepts a signed or padded year; only the canonical form is stored.
        for odd in ["+2027-02-28", "2027-02-+8", "2027- 2-28", "20270-2-28"] {
            assert!(validate_value(&d, &json!(odd)).is_err(), "{odd}");
        }
        assert!(validate_value(&d, &json!("2027-02-28T10:00:00")).is_err());
    }

    #[test]
    fn a_choice_must_equal_an_option() {
        let d = def(Kind::Choice, &["north", "south"]);
        assert_eq!(validate_value(&d, &json!(" north")), Ok(json!("north")));
        let e = validate_value(&d, &json!("east")).unwrap_err();
        assert!(e.contains("north, south"), "{e}");
        assert!(validate_value(&d, &json!("North")).is_err());
    }

    #[test]
    fn null_and_blank_text_clear() {
        assert!(is_clear(&json!(null)));
        assert!(is_clear(&json!("")));
        assert!(is_clear(&json!("  ")));
        assert!(!is_clear(&json!(0)));
        assert!(!is_clear(&json!(false)));
        assert!(!is_clear(&json!("x")));
    }

    #[test]
    fn keys_are_snake_case() {
        for ok in ["a", "service_region", "x1_y2", &"a".repeat(MAX_KEY)] {
            assert!(validate_key(ok).is_ok(), "{ok}");
        }
        for bad in [
            "",
            "1a",
            "_a",
            "A",
            "a-b",
            "a b",
            "é",
            &"a".repeat(MAX_KEY + 1),
        ] {
            assert!(validate_key(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn the_column_of_a_field_is_cf_and_its_key() {
        assert_eq!(column_name("max_weight"), "cf_max_weight");
        assert_eq!(column_key("cf_max_weight"), Some("max_weight"));
        assert_eq!(column_key("cf_"), None);
        assert_eq!(column_key("cf_Max"), None);
        assert_eq!(column_key("cf_1x"), None);
        assert_eq!(column_key("max_weight"), None);
        assert_eq!(column_key("name_nl"), None);
    }

    #[test]
    fn a_definition_needs_a_key_a_label_and_known_languages() {
        let ok = validate_input(&input(Kind::Number)).unwrap();
        assert_eq!(ok.labels["en"], "Maximum weight");
        let mut i = input(Kind::Text);
        i.key = "Max".into();
        assert!(validate_input(&i).is_err());
        let mut i = input(Kind::Text);
        i.labels.clear();
        assert!(validate_input(&i)
            .unwrap_err()
            .contains("at least one label"));
        let mut i = input(Kind::Text);
        i.labels.insert("xx".into(), "Weight".into());
        assert!(validate_input(&i).unwrap_err().contains("ISO 639-1"));
        let mut i = input(Kind::Text);
        i.labels.insert("nl".into(), "  ".into());
        assert!(validate_input(&i).is_err());
    }

    #[test]
    fn options_belong_to_a_choice_only() {
        let opt = |v: &str| ChoiceOption {
            value: v.into(),
            labels: BTreeMap::new(),
        };
        let mut i = input(Kind::Choice);
        assert!(validate_input(&i).is_err(), "a choice needs options");
        i.options = vec![opt("a"), opt(" b ")];
        let ok = validate_input(&i).unwrap();
        assert_eq!(ok.options[1].value, "b");
        i.options = vec![opt("a"), opt("a ")];
        assert!(validate_input(&i).unwrap_err().contains("duplicate"));
        i.options = vec![opt("")];
        assert!(validate_input(&i).is_err());
        let mut i = input(Kind::Text);
        i.options = vec![opt("a")];
        assert!(validate_input(&i).is_err(), "only a choice has options");
        let mut i = input(Kind::Choice);
        i.options = vec![ChoiceOption {
            value: "a".into(),
            labels: BTreeMap::from([("xx".into(), "A".into())]),
        }];
        assert!(validate_input(&i).is_err(), "option labels use ISO codes");
    }

    #[test]
    fn only_a_difference_is_a_change() {
        let current: Map<String, Value> =
            json!({"a": "1", "b": true}).as_object().cloned().unwrap();
        let changes = vec![
            ("a".to_string(), Some(json!("1"))),
            ("b".to_string(), Some(json!(false))),
            ("c".to_string(), None),
            ("d".to_string(), Some(json!("x"))),
        ];
        let effective = effective_changes(Some(&current), changes.clone());
        assert_eq!(
            effective,
            vec![
                ("b".to_string(), Some(json!(false))),
                ("d".to_string(), Some(json!("x")))
            ]
        );
        assert_eq!(effective_changes(None, changes).len(), 3);
    }

    #[test]
    fn a_json_number_is_taken_only_when_parsing_kept_it_exact() {
        let body: CustomFieldValuesInput = serde_json::from_str(
            r#"{"values": {"a": 7, "b": 0.25, "c": -12.50, "d": "1.5", "e": null,
                "f": 18446744073709551615}}"#,
        )
        .unwrap();
        let typed = typed_values(&body.values).unwrap();
        assert_eq!(typed["a"], json!(7));
        assert_eq!(typed["b"], json!(0.25));
        assert_eq!(typed["c"], json!(-12.5));
        assert_eq!(typed["d"], json!("1.5"));
        assert_eq!(typed["e"], Value::Null);
        assert_eq!(typed["f"], json!(u64::MAX));
        // Rounded by f64 parsing to a short number that would pass the later checks.
        for lossy in [
            "0.1000000000000000055511151231257827",
            "1.00000000000000001",
            "123456789012345678901234567890",
            "1e2",
        ] {
            let body: CustomFieldValuesInput =
                serde_json::from_str(&format!(r#"{{"values": {{"n": {lossy}}}}}"#)).unwrap();
            let err = typed_values(&body.values).unwrap_err();
            let AppError::Validation(m) = err else {
                panic!("{err:?}")
            };
            assert!(m.contains("send it as a string"), "{lossy}: {m}");
        }
    }

    #[test]
    fn a_body_with_unknown_keys_and_bad_values_reports_them_together() {
        let defs = by_key(vec![def(Kind::Number, &[])]);
        let body = json!({"service_region": "x", "nope": 1});
        let err = changes_of(&defs, body.as_object().unwrap()).unwrap_err();
        let AppError::Validation(m) = err else {
            panic!("{err:?}")
        };
        assert!(m.contains("nope") && m.contains("service_region"), "{m}");
        let ok = changes_of(&defs, json!({"service_region": null}).as_object().unwrap()).unwrap();
        assert_eq!(ok, vec![("service_region".to_string(), None)]);
    }

    #[test]
    fn entities_know_their_permissions() {
        for e in Entity::ALL {
            assert_eq!(Entity::parse(e.as_str()), Some(e));
        }
        assert_eq!(Entity::parse("order"), None);
        assert_eq!(Entity::Contact.read_permission(), Permission::CustomersRead);
        assert_eq!(
            Entity::Contact.write_permission(),
            Permission::ContactsWrite
        );
        assert_eq!(
            Entity::Supplier.write_permission(),
            Permission::PurchasingWrite
        );
    }
}
