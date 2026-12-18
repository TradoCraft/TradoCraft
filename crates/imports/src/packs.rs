//! Integrator packs (ADR 0114): one JSON document with the product families, attribute
//! definitions, import mappings and configurators of an integrator, loaded as often as wanted.
//! Every item goes through the rules of its own endpoint and is found again by its natural key,
//! so a second load of the same pack changes nothing. A load is all or nothing.

use std::collections::HashSet;

use axum::extract::rejection::JsonRejection;
use axum::extract::{DefaultBodyLimit, Query, State};
use axum::http::header;
use axum::response::{IntoResponse, Response};
use axum::Json;
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::{Acquire, FromRow, PgConnection};
use tradocraft_configurator::store::ModelExport;
use tradocraft_core::error::RETRY;
use tradocraft_core::import::{MatchOn, OnDuplicate, RowFilter, Upsert};
use tradocraft_core::{audit, new_id, AppError, AppResult, AppState, CurrentUser, Permission};
use tradocraft_crm::baseline_types::{self, BaselineItemTypeInput};
use tradocraft_crm::match_rules::{self, MatchRuleInput};
use tradocraft_products::attribute_definitions::{self, AttributeDefinitionInput};
use tradocraft_products::families::{self, ProductFamilyInput};
use tradocraft_products::PriceZoneInput;
use tradocraft_purchasing::zone_markups::{self, FamilyMarkup, SupplierMarkup, ZoneMarkupsInput};
use utoipa::{IntoParams, ToSchema};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use uuid::Uuid;

use crate::document_templates;
use crate::mapping::{self, ColumnPair};
use crate::registry;
use crate::routes::{find_mapping, store_mapping, MappingInput};

type ErrorBody = tradocraft_core::error::ErrorBody;

/// The `format` of a pack file.
pub const PACK_FORMAT: &str = "tradocraft.pack";
/// Most items of one kind in a pack.
pub const MAX_ITEMS: usize = 500;
const MAX_CODE: usize = 60;
const MAX_NAME: usize = 200;
const MAX_VERSION: usize = 40;

/// What a pack is called. `code` identifies it across versions.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct PackInfo {
    /// Lowercase letters, digits, `.`, `_` and `-`; starts with a letter or digit.
    pub code: String,
    pub name: String,
    /// Free text, e.g. `2027.03` or a commit id.
    pub version: String,
}

/// A saved column mapping in a pack. Unlike the endpoint that saves one mapping, a pack states
/// the whole mapping: what is left out gets its default, not the stored value.
#[derive(Debug, Clone, Serialize, Deserialize, FromRow, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct PackMapping {
    pub entity: String,
    pub name: String,
    #[sqlx(json)]
    pub columns: Vec<ColumnPair>,
    #[serde(default)]
    #[sqlx(json)]
    pub filters: Vec<RowFilter>,
    #[serde(default)]
    #[sqlx(try_from = "String")]
    pub on_duplicate: OnDuplicate,
    /// `key` when absent.
    #[serde(default)]
    #[sqlx(try_from = "String")]
    pub match_on: MatchOn,
}

/// The markup of one supplier in a zone, as a pack states it.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct PackSupplierMarkup {
    /// The code of the supplier. Suppliers are data, not configuration: the supplier must
    /// exist in the company and have a code.
    pub supplier: String,
    #[schema(value_type = String, example = "35")]
    pub markup_percent: Decimal,
}

/// The markup of one product family in a zone, as a pack states it.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct PackFamilyMarkup {
    /// The code of the product family.
    pub family: String,
    /// The code of a supplier, when the markup is only for the family's products from it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub supplier: Option<String>,
    #[schema(value_type = String, example = "60")]
    pub markup_percent: Decimal,
}

/// The percentages one price zone adds to supplier prices (ADR 0112, section 6). The pack
/// states all of them: a markup of the zone that is not listed is removed.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct PackZoneMarkups {
    /// The code of the price zone, from the pack or already in the company.
    pub zone: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schema(value_type = Option<String>, example = "40")]
    pub default_percent: Option<Decimal>,
    #[serde(default)]
    pub suppliers: Vec<PackSupplierMarkup>,
    #[serde(default)]
    pub families: Vec<PackFamilyMarkup>,
}

/// A company's own source for a document template (ADR 0116), as a pack states it.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct PackDocumentTemplate {
    /// The template it replaces: `quotation`, `order_confirmation`, `delivery_note`, ...
    pub name: String,
    /// The Typst source, one entry per line, so that a change shows as changed lines in a
    /// repository. The lines are joined with a line feed.
    pub lines: Vec<String>,
}

/// An integrator's pack. Sections are loaded in this order: product families, price zones,
/// baseline item types, attribute definitions, match rules, zone markups, import mappings,
/// configurators, document templates.
#[derive(Debug, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct Pack {
    /// Always `tradocraft.pack`.
    pub format: String,
    pub format_version: u32,
    pub pack: PackInfo,
    /// Found again by `code`.
    #[serde(default)]
    pub product_families: Vec<ProductFamilyInput>,
    /// Found again by `code`.
    #[serde(default)]
    pub price_zones: Vec<PriceZoneInput>,
    /// Site baseline item types (ADR 0068), found again by `code`. A type may name another type
    /// of the same pack as a parent, whatever their order.
    #[serde(default)]
    pub baseline_item_types: Vec<BaselineItemTypeInput>,
    /// Found again by `key`.
    #[serde(default)]
    pub attribute_definitions: Vec<AttributeDefinitionInput>,
    /// Match rules (ADR 0068), found again by `name`.
    #[serde(default)]
    pub match_rules: Vec<MatchRuleInput>,
    /// Found again by `zone`.
    #[serde(default)]
    pub zone_markups: Vec<PackZoneMarkups>,
    /// Found again by `entity` and `name`.
    #[serde(default)]
    pub import_mappings: Vec<PackMapping>,
    /// Configurator exports (`tradocraft.configurator`), found again by the code of the model.
    /// Each is installed as the active revision.
    #[serde(default)]
    pub configurators: Vec<ModelExport>,
    /// The company's own document templates, found again by `name`.
    #[serde(default)]
    pub document_templates: Vec<PackDocumentTemplate>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ToSchema)]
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum PackOutcome {
    Created,
    Updated,
    Unchanged,
    Error,
}

/// What the load did, or would do, with one item of the pack.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct PackItem {
    pub kind: PackItemKind,
    /// The natural key: the code of a family, zone, baseline type or model, the key of an
    /// attribute, the name of a match rule or document template, the zone of its markups,
    /// `entity/name` of a mapping.
    pub key: String,
    pub outcome: PackOutcome,
    /// Why the item was refused; only with the outcome `error`.
    pub message: Option<String>,
}

/// The result of a load or of a dry run.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct PackReport {
    pub pack: PackInfo,
    pub dry_run: bool,
    /// Whether the changes were stored: false for a dry run.
    pub applied: bool,
    pub created: u32,
    pub updated: u32,
    pub unchanged: u32,
    pub errors: u32,
    pub items: Vec<PackItem>,
}

/// A pack as it was last loaded into the company.
#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct LoadedPack {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub version: String,
    /// Items the last load created, updated and left unchanged.
    pub created: i32,
    pub updated: i32,
    pub unchanged: i32,
    pub loaded_by: Option<Uuid>,
    pub loaded_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct LoadParams {
    /// Check the pack and report what a load would do, without storing anything.
    #[serde(default)]
    pub dry_run: bool,
}

fn invalid(message: impl Into<String>) -> AppError {
    AppError::Validation(message.into())
}

/// The pack's own header and size; the items are checked when they are loaded.
pub fn check_header(pack: &Pack) -> AppResult<PackInfo> {
    if pack.format != PACK_FORMAT {
        return Err(invalid(format!("format must be {PACK_FORMAT}")));
    }
    let transformed = pack
        .import_mappings
        .iter()
        .any(|m| !mapping::to_transforms(&m.columns).is_empty());
    // Version 2 adds transforms: a pack with them must say 2, one without may say either.
    if !matches!((pack.format_version, transformed), (1, false) | (2, _)) {
        return Err(invalid(format!(
            "unsupported format_version {}",
            pack.format_version
        )));
    }
    let code = pack.pack.code.trim();
    let mut chars = code.chars();
    let first_ok = chars
        .next()
        .is_some_and(|c| c.is_ascii_lowercase() || c.is_ascii_digit());
    let rest_ok =
        chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '.' | '_' | '-'));
    if !first_ok || !rest_ok || code.len() > MAX_CODE {
        return Err(invalid(format!(
            "pack.code must be lowercase letters, digits, '.', '_' and '-', starting with a \
             letter or digit (at most {MAX_CODE} characters)"
        )));
    }
    let name = pack.pack.name.trim();
    if name.is_empty() || name.chars().count() > MAX_NAME {
        return Err(invalid(format!(
            "pack.name is required (at most {MAX_NAME} characters)"
        )));
    }
    let version = pack.pack.version.trim();
    if version.is_empty() || version.chars().count() > MAX_VERSION {
        return Err(invalid(format!(
            "pack.version is required (at most {MAX_VERSION} characters)"
        )));
    }
    for (section, len) in [
        ("product_families", pack.product_families.len()),
        ("price_zones", pack.price_zones.len()),
        ("baseline_item_types", pack.baseline_item_types.len()),
        ("attribute_definitions", pack.attribute_definitions.len()),
        ("match_rules", pack.match_rules.len()),
        ("zone_markups", pack.zone_markups.len()),
        ("import_mappings", pack.import_mappings.len()),
        ("configurators", pack.configurators.len()),
        ("document_templates", pack.document_templates.len()),
    ] {
        if len > MAX_ITEMS {
            return Err(invalid(format!(
                "{section} has {len} items; a pack takes at most {MAX_ITEMS} of a kind"
            )));
        }
    }
    Ok(PackInfo {
        code: code.to_string(),
        name: name.to_string(),
        version: version.to_string(),
    })
}

/// The permissions a pack needs beyond `imports.admin`, by what it contains. A configurator
/// that reads purchase prices also needs `purchasing.read`; that is checked with the item.
fn require_parts(user: &CurrentUser, pack: &Pack) -> AppResult<()> {
    if !pack.product_families.is_empty()
        || !pack.attribute_definitions.is_empty()
        || !pack.baseline_item_types.is_empty()
        || !pack.match_rules.is_empty()
    {
        user.require(Permission::ProductsWrite)?;
    }
    if !pack.price_zones.is_empty() || !pack.zone_markups.is_empty() {
        user.require(Permission::PricesWrite)?;
    }
    // Markups are set on purchase prices, so both sides are involved, as on their own screen.
    if !pack.zone_markups.is_empty() {
        user.require(Permission::PurchasingRead)?;
    }
    if !pack.configurators.is_empty() {
        user.require(Permission::ConfiguratorDesign)?;
    }
    Ok(())
}

/// Saves a mapping of a pack, or leaves it alone when the stored one is the same.
async fn upsert_mapping(
    conn: &mut PgConnection,
    user: &CurrentUser,
    m: &PackMapping,
) -> AppResult<Upsert> {
    let entity = registry::entity(m.entity.trim())
        .ok_or_else(|| invalid(format!("'{}' is not an importable entity", m.entity)))?;
    let key = entity.describe().key.clone();
    let name = mapping::clean_name(&m.name)?;
    let columns = mapping::validate(&entity, &m.columns)?;
    let filters = mapping::validate_filters(&m.filters)?;
    mapping::validate_match_on(&entity, Some(&columns), m.match_on)?;
    if let Some(stored) = find_mapping(conn, user.company_id, &key, &name).await?
        && stored.columns == columns
        && stored.filters == filters
        && stored.on_duplicate == m.on_duplicate
        && stored.match_on == m.match_on
    {
        return Ok(Upsert::Unchanged);
    }
    let input = MappingInput {
        supports_transforms: true,
        entity: key,
        name,
        columns,
        filters: Some(filters),
        on_duplicate: Some(m.on_duplicate),
        match_on: Some(m.match_on),
    };
    let (_, inserted) = store_mapping(conn, user, &input).await?;
    Ok(if inserted {
        Upsert::Created
    } else {
        Upsert::Updated
    })
}

async fn supplier_by_code(
    conn: &mut PgConnection,
    company_id: Uuid,
    code: &str,
) -> AppResult<Uuid> {
    let code = code.trim();
    let id: Option<Uuid> = if code.is_empty() {
        None
    } else {
        sqlx::query_scalar(
            "SELECT id FROM purchasing.suppliers WHERE company_id = $1 AND code = $2",
        )
        .bind(company_id)
        .bind(code)
        .fetch_optional(conn)
        .await?
    };
    id.ok_or_else(|| invalid(format!("there is no supplier with the code '{code}'")))
}

/// Brings the markups of a zone to what the pack states, with the zone, the suppliers and the
/// families found by their codes.
async fn upsert_zone_markups(
    conn: &mut PgConnection,
    user: &CurrentUser,
    m: &PackZoneMarkups,
) -> AppResult<Upsert> {
    user.require(Permission::PurchasingRead)?;
    user.require(Permission::PricesWrite)?;
    let zone = m.zone.trim();
    let zone_id: Uuid = sqlx::query_scalar(
        "SELECT id FROM pricing.price_zones WHERE company_id = $1 AND code = $2 FOR UPDATE",
    )
    .bind(user.company_id)
    .bind(zone)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or_else(|| invalid(format!("there is no price zone with the code '{zone}'")))?;
    let mut input = ZoneMarkupsInput {
        default_percent: m.default_percent,
        suppliers: Vec::with_capacity(m.suppliers.len()),
        families: Vec::with_capacity(m.families.len()),
    };
    for s in &m.suppliers {
        input.suppliers.push(SupplierMarkup {
            supplier_id: supplier_by_code(conn, user.company_id, &s.supplier).await?,
            markup_percent: s.markup_percent,
        });
    }
    for f in &m.families {
        let code = f.family.trim();
        let family_id: Uuid =
            sqlx::query_scalar("SELECT id FROM products.product_families WHERE code = $1")
                .bind(code)
                .fetch_optional(&mut *conn)
                .await?
                .ok_or_else(|| {
                    invalid(format!("there is no product family with the code '{code}'"))
                })?;
        let supplier_id = match &f.supplier {
            Some(code) => Some(supplier_by_code(conn, user.company_id, code).await?),
            None => None,
        };
        input.families.push(FamilyMarkup {
            family_id,
            supplier_id,
            markup_percent: f.markup_percent,
        });
    }
    zone_markups::upsert(conn, user, zone_id, input).await
}

#[derive(FromRow)]
struct MarkupRow {
    zone: String,
    supplier: Option<String>,
    supplier_name: Option<String>,
    family: Option<String>,
    percent: Decimal,
}

/// The markups of every zone that has any, with suppliers and families by their codes. A
/// markup of a supplier without a code cannot be written down: the export says which.
async fn export_zone_markups(
    conn: &mut PgConnection,
    user: &CurrentUser,
) -> AppResult<Vec<PackZoneMarkups>> {
    let rows: Vec<MarkupRow> = sqlx::query_as(
        "SELECT z.code AS zone, s.code AS supplier, s.name AS supplier_name, f.code AS family,
                m.markup_percent AS percent
         FROM pricing.zone_supplier_markups m
         JOIN pricing.price_zones z ON z.id = m.zone_id
         LEFT JOIN purchasing.suppliers s ON s.id = m.supplier_id
         LEFT JOIN products.product_families f ON f.id = m.family_id
         WHERE m.company_id = $1
         ORDER BY z.code, f.code NULLS FIRST, s.code NULLS FIRST",
    )
    .bind(user.company_id)
    .fetch_all(conn)
    .await?;
    if !rows.is_empty() {
        user.require(Permission::PurchasingRead)?;
        user.require(Permission::PricesWrite)?;
    }
    let mut out: Vec<PackZoneMarkups> = Vec::new();
    for MarkupRow {
        zone,
        supplier,
        supplier_name,
        family,
        percent,
    } in rows
    {
        if supplier.as_deref() == Some("") {
            return Err(invalid(format!(
                "price zone {zone} has a markup for the supplier '{}', which has no code; give \
                 the supplier a code to export the markups",
                supplier_name.unwrap_or_default()
            )));
        }
        if out.last().is_none_or(|z| z.zone != zone) {
            out.push(PackZoneMarkups {
                zone,
                default_percent: None,
                suppliers: Vec::new(),
                families: Vec::new(),
            });
        }
        let Some(entry) = out.last_mut() else {
            continue;
        };
        let markup_percent = percent.normalize();
        match (family, supplier) {
            (Some(family), supplier) => entry.families.push(PackFamilyMarkup {
                family,
                supplier,
                markup_percent,
            }),
            (None, Some(supplier)) => entry.suppliers.push(PackSupplierMarkup {
                supplier,
                markup_percent,
            }),
            (None, None) => entry.default_percent = Some(markup_percent),
        }
    }
    Ok(out)
}

struct Loader<'a> {
    user: &'a CurrentUser,
    seen: HashSet<(PackItemKind, String)>,
    items: Vec<PackItem>,
}

impl Loader<'_> {
    /// Records the outcome of one item. A refusal (validation, conflict, missing permission) is
    /// an item of the report; anything else is a failure of the load itself, and so is a passing
    /// conflict with another transaction (a deadlock), which keeps its `retry` code so the client
    /// can send the whole pack again.
    fn record(
        &mut self,
        kind: PackItemKind,
        key: String,
        result: AppResult<Upsert>,
    ) -> AppResult<()> {
        let (outcome, message) = match result {
            Ok(Upsert::Created) => (PackOutcome::Created, None),
            Ok(Upsert::Updated) => (PackOutcome::Updated, None),
            Ok(Upsert::Unchanged) => (PackOutcome::Unchanged, None),
            Err(e @ AppError::ConflictCode(RETRY, _)) => return Err(e),
            Err(
                e @ (AppError::Validation(_)
                | AppError::Conflict(_)
                | AppError::ConflictCode(..)
                | AppError::Forbidden(_)
                | AppError::NotFound(_)),
            ) => (PackOutcome::Error, Some(e.to_string())),
            Err(e) => return Err(e),
        };
        self.items.push(PackItem {
            kind,
            key,
            outcome,
            message,
        });
        Ok(())
    }

    /// False, with an error item, when the pack names this item twice.
    fn first(&mut self, kind: PackItemKind, key: &str) -> bool {
        if self.seen.insert((kind, key.to_string())) {
            return true;
        }
        self.items.push(PackItem {
            kind,
            key: key.to_string(),
            outcome: PackOutcome::Error,
            message: Some("the pack contains this item twice".into()),
        });
        false
    }
}

/// Runs one item inside a savepoint, so a refused item leaves nothing behind and the following
/// items are still checked.
macro_rules! item {
    ($loader:expr, $conn:expr, $kind:expr, $key:expr, |$sp:ident| $body:expr) => {{
        let key: String = $key;
        if $loader.first($kind, &key) {
            let mut savepoint = $conn.begin().await?;
            let result = {
                let $sp: &mut PgConnection = &mut savepoint;
                $body.await
            };
            if result.is_ok() {
                savepoint.commit().await?;
            } else {
                savepoint.rollback().await?;
            }
            $loader.record($kind, key, result)?;
        }
    }};
}

/// Loads a pack in the caller's transaction and reports what happened to every item. The caller
/// commits only when the report has no errors.
pub async fn load(
    conn: &mut PgConnection,
    user: &CurrentUser,
    pack: &Pack,
    dry_run: bool,
) -> AppResult<PackReport> {
    let info = check_header(pack)?;
    require_parts(user, pack)?;
    let mut loader = Loader {
        user,
        seen: HashSet::new(),
        items: Vec::new(),
    };
    let user = loader.user;
    for f in &pack.product_families {
        item!(
            loader,
            conn,
            PackItemKind::ProductFamily,
            f.code.trim().to_string(),
            |sp| families::upsert(sp, user, f)
        );
    }
    for z in &pack.price_zones {
        item!(
            loader,
            conn,
            PackItemKind::PriceZone,
            z.code.trim().to_string(),
            |sp| tradocraft_products::upsert_price_zone(sp, user, z)
        );
    }
    let type_codes: Vec<String> = pack
        .baseline_item_types
        .iter()
        .map(|t| t.code.trim().to_string())
        .collect();
    for t in &pack.baseline_item_types {
        item!(
            loader,
            conn,
            PackItemKind::BaselineItemType,
            t.code.trim().to_string(),
            |sp| baseline_types::upsert(sp, user, t, &type_codes)
        );
    }
    for d in &pack.attribute_definitions {
        item!(
            loader,
            conn,
            PackItemKind::AttributeDefinition,
            d.key.clone(),
            |sp| attribute_definitions::upsert(sp, user, d)
        );
    }
    for r in &pack.match_rules {
        item!(
            loader,
            conn,
            PackItemKind::MatchRule,
            r.name.trim().to_string(),
            |sp| match_rules::upsert(sp, user, r)
        );
    }
    for m in &pack.zone_markups {
        item!(
            loader,
            conn,
            PackItemKind::ZoneMarkups,
            m.zone.trim().to_string(),
            |sp| upsert_zone_markups(sp, user, m)
        );
    }
    for m in &pack.import_mappings {
        item!(
            loader,
            conn,
            PackItemKind::ImportMapping,
            format!("{}/{}", m.entity.trim(), m.name.trim()),
            |sp| upsert_mapping(sp, user, m)
        );
    }
    for c in &pack.configurators {
        item!(
            loader,
            conn,
            PackItemKind::Configurator,
            c.model.code.trim().to_string(),
            |sp| tradocraft_configurator::routes::install_export(sp, user, c)
        );
    }
    for t in &pack.document_templates {
        let source = t.lines.join("\n");
        item!(
            loader,
            conn,
            PackItemKind::DocumentTemplate,
            t.name.trim().to_string(),
            |sp| document_templates::upsert(sp, user, &t.name, &source)
        );
    }
    let count = |o: PackOutcome| loader.items.iter().filter(|i| i.outcome == o).count() as u32;
    Ok(PackReport {
        pack: info,
        dry_run,
        applied: false,
        created: count(PackOutcome::Created),
        updated: count(PackOutcome::Updated),
        unchanged: count(PackOutcome::Unchanged),
        errors: count(PackOutcome::Error),
        items: loader.items,
    })
}

/// Notes the load on the company's list of packs and in the audit trail.
async fn remember(conn: &mut PgConnection, user: &CurrentUser, r: &PackReport) -> AppResult<()> {
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO core.loaded_packs
            (id, company_id, code, name, version, created, updated, unchanged, loaded_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
         ON CONFLICT (company_id, code)
         DO UPDATE SET name = EXCLUDED.name, version = EXCLUDED.version,
                       created = EXCLUDED.created, updated = EXCLUDED.updated,
                       unchanged = EXCLUDED.unchanged, loaded_by = EXCLUDED.loaded_by,
                       loaded_at = now()
         RETURNING id",
    )
    .bind(new_id())
    .bind(user.company_id)
    .bind(&r.pack.code)
    .bind(&r.pack.name)
    .bind(&r.pack.version)
    .bind(r.created as i32)
    .bind(r.updated as i32)
    .bind(r.unchanged as i32)
    .bind(user.user_id)
    .fetch_one(&mut *conn)
    .await?;
    audit::record(
        conn,
        user,
        "pack",
        id,
        "loaded",
        serde_json::json!({
            "code": r.pack.code,
            "version": r.pack.version,
            "created": r.created,
            "updated": r.updated,
            "unchanged": r.unchanged,
        }),
    )
    .await?;
    Ok(())
}

fn problems(report: &PackReport) -> AppError {
    let shown: Vec<String> = report
        .items
        .iter()
        .filter(|i| i.outcome == PackOutcome::Error)
        .take(10)
        .map(|i| {
            let kind = serde_json::to_value(i.kind)
                .ok()
                .and_then(|v| v.as_str().map(str::to_string))
                .unwrap_or_default();
            format!(
                "{kind} {}: {}",
                i.key,
                i.message.as_deref().unwrap_or("refused")
            )
        })
        .collect();
    AppError::Validation(format!(
        "the pack has {} problem(s) and was not loaded: {}",
        report.errors,
        shown.join("; ")
    ))
}

/// Loads an integrator's pack: creates what is missing, updates what differs and leaves the rest
/// alone, so loading the same pack again changes nothing. A load is all or nothing: with one
/// refused item nothing is stored and the answer is 422 naming the problems. `dry_run=true`
/// stores nothing and always answers with the full report, problems included. Items that are no
/// longer in a pack are not removed. Needs `imports.admin`, plus `products.write` for families,
/// attribute definitions, baseline item types and match rules, `prices.write` for price zones
/// (with `purchasing.read` for their markups) and `configurator.design` for configurators. A
/// document that is not a pack (a part with an unknown name, a value of the wrong kind) is
/// refused with 422 too.
#[utoipa::path(post, path = "/packs/load", tag = "imports", operation_id = "load_pack",
    params(LoadParams), request_body = Pack,
    responses((status = 200, body = PackReport), (status = 403, body = ErrorBody),
              (status = 413, description = "The pack is larger than 50 MiB"),
              (status = 422, body = ErrorBody)))]
async fn load_pack(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(params): Query<LoadParams>,
    document: Result<Json<Pack>, JsonRejection>,
) -> AppResult<Response> {
    user.require(Permission::ImportsAdmin)?;
    // A file that is not a pack gets the same kind of answer as a pack with a problem: a sentence
    // a screen can show. Other refusals (not JSON, too large) keep their own status.
    let pack = match document {
        Ok(Json(pack)) => pack,
        Err(JsonRejection::JsonDataError(e)) => {
            let detail = std::error::Error::source(&e)
                .map(ToString::to_string)
                .unwrap_or_else(|| e.body_text());
            return Err(AppError::Validation(format!(
                "this is not a pack: {detail}"
            )));
        }
        Err(other) => return Ok(other.into_response()),
    };
    let mut tx = state.db.begin().await?;
    let mut report = load(&mut tx, &user, &pack, params.dry_run).await?;
    if params.dry_run {
        tx.rollback().await?;
        return Ok(Json(report).into_response());
    }
    if report.errors > 0 {
        tx.rollback().await?;
        return Err(problems(&report));
    }
    remember(&mut tx, &user, &report).await?;
    tx.commit().await?;
    report.applied = true;
    Ok(Json(report).into_response())
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct ExportParams {
    /// The code of the pack: lowercase letters, digits, `.`, `_` and `-`.
    pub code: String,
    /// The name of the pack; the code when absent.
    pub name: Option<String>,
    /// The version of the pack; today's date (UTC, `2027-03-24`) when absent.
    pub version: Option<String>,
}

/// The company's configuration as a pack: everything of the kinds a pack can hold, each kind in
/// the order of its natural key, so two exports of the same state are the same text.
pub async fn export(
    conn: &mut PgConnection,
    user: &CurrentUser,
    params: &ExportParams,
) -> AppResult<Pack> {
    let mut pack = Pack {
        format: PACK_FORMAT.into(),
        format_version: 1,
        pack: PackInfo {
            code: params.code.clone(),
            name: match params.name.as_deref().map(str::trim) {
                Some(name) if !name.is_empty() => name.to_string(),
                _ => params.code.clone(),
            },
            version: match params.version.as_deref().map(str::trim) {
                Some(version) if !version.is_empty() => version.to_string(),
                _ => Utc::now().format("%Y-%m-%d").to_string(),
            },
        },
        product_families: Vec::new(),
        price_zones: Vec::new(),
        baseline_item_types: Vec::new(),
        attribute_definitions: Vec::new(),
        match_rules: Vec::new(),
        zone_markups: Vec::new(),
        import_mappings: Vec::new(),
        configurators: Vec::new(),
        document_templates: Vec::new(),
    };
    pack.pack = check_header(&pack)?;
    pack.product_families = families::export_all(conn, user).await?;
    pack.price_zones = tradocraft_products::export_price_zones(conn, user).await?;
    pack.baseline_item_types = baseline_types::export_all(conn, user).await?;
    pack.attribute_definitions = attribute_definitions::export_all(conn, user).await?;
    pack.match_rules = match_rules::export_all(conn, user).await?;
    pack.zone_markups = export_zone_markups(conn, user).await?;
    pack.import_mappings = sqlx::query_as(
        "SELECT entity, name, columns, filters, on_duplicate, match_on
         FROM core.import_mappings WHERE company_id = $1 ORDER BY entity, name",
    )
    .bind(user.company_id)
    .fetch_all(&mut *conn)
    .await?;
    if pack
        .import_mappings
        .iter()
        .any(|m| !mapping::to_transforms(&m.columns).is_empty())
    {
        pack.format_version = 2;
    }
    pack.configurators = tradocraft_configurator::routes::active_exports(conn, user).await?;
    pack.document_templates = document_templates::own(conn, user.company_id)
        .await?
        .into_iter()
        .map(|(name, source)| PackDocumentTemplate {
            name,
            lines: source.split('\n').map(str::to_string).collect(),
        })
        .collect();
    // More than a pack takes of one kind: say so now, not when the file is loaded elsewhere.
    check_header(&pack)?;
    Ok(pack)
}

/// The configuration of the company as a pack file, to keep in a repository or to load into
/// another installation: every product family, price zone with its markups on supplier prices,
/// baseline item type, attribute definition, match rule and saved import mapping, the active
/// revision of every configurator in use, and the company's own document templates. Loading the file back into the same
/// company changes nothing. The answer is indented JSON with the keys in a fixed order, so two
/// exports can be compared line by line. Needs `imports.admin`, `products.read` and
/// `configurator.design`, `purchasing.read` when a configurator reads purchase prices, and
/// `purchasing.read` with `prices.write` when a zone has markups.
#[utoipa::path(get, path = "/packs/export", tag = "imports", operation_id = "export_pack",
    params(ExportParams),
    responses((status = 200, body = Pack), (status = 403, body = ErrorBody),
              (status = 422, body = ErrorBody)))]
async fn export_pack(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(params): Query<ExportParams>,
) -> AppResult<Response> {
    user.require(Permission::ImportsAdmin)?;
    // One snapshot, so the parts of the file belong together.
    let mut tx = state.db.begin().await?;
    sqlx::query("SET TRANSACTION ISOLATION LEVEL REPEATABLE READ, READ ONLY")
        .execute(&mut *tx)
        .await?;
    let pack = export(&mut tx, &user, &params).await?;
    tx.rollback().await?;
    let mut text = serde_json::to_string_pretty(&pack).map_err(|e| AppError::Internal(e.into()))?;
    text.push('\n');
    Ok(([(header::CONTENT_TYPE, "application/json")], text).into_response())
}

/// The packs loaded into the company, each with its last version.
#[utoipa::path(get, path = "/packs", tag = "imports", operation_id = "list_packs",
    responses((status = 200, body = Vec<LoadedPack>), (status = 403, body = ErrorBody)))]
async fn list_packs(
    State(state): State<AppState>,
    user: CurrentUser,
) -> AppResult<Json<Vec<LoadedPack>>> {
    user.require(Permission::ImportsAdmin)?;
    Ok(Json(
        sqlx::query_as(
            "SELECT id, code, name, version, created, updated, unchanged, loaded_by, loaded_at
             FROM core.loaded_packs WHERE company_id = $1 ORDER BY code",
        )
        .bind(user.company_id)
        .fetch_all(&state.db)
        .await?,
    ))
}

/// The largest pack body. Above Axum's default of 2 MiB, because a valid pack (500 items per
/// section, select attributes with long option lists) can be larger, and splitting it over several
/// requests would lose its all-or-nothing load.
const PACK_BYTES: usize = 50 * 1024 * 1024;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .merge(
            OpenApiRouter::new()
                .routes(routes!(load_pack))
                .layer(DefaultBodyLimit::max(PACK_BYTES)),
        )
        .routes(routes!(list_packs))
        .routes(routes!(export_pack))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pack(code: &str) -> Pack {
        serde_json::from_value(serde_json::json!({
            "format": PACK_FORMAT,
            "format_version": 1,
            "pack": { "code": code, "name": "Acme drives", "version": "2027.03" },
        }))
        .unwrap()
    }

    #[test]
    fn the_header_is_checked() {
        assert_eq!(
            check_header(&pack(" acme-drives ")).unwrap().code,
            "acme-drives"
        );
        assert!(check_header(&pack("Acme Drives")).is_err());
        assert!(check_header(&pack("")).is_err());
        let mut other = pack("acme");
        other.format = "tradocraft.configurator".into();
        assert!(check_header(&other).is_err());
        let mut newer = pack("acme");
        newer.format_version = 3;
        assert!(check_header(&newer).is_err());
        // Version 2 without transforms reads the same as version 1.
        let mut two = pack("acme");
        two.format_version = 2;
        assert!(check_header(&two).is_ok());
        let mut blank = pack("acme");
        blank.pack.version = " ".into();
        assert!(check_header(&blank).is_err());
    }

    #[test]
    fn transformed_mappings_need_pack_version_two() {
        let mut p = pack("acme");
        p.import_mappings.push(
            serde_json::from_value(serde_json::json!({
                "name":"legacy", "entity":"customers",
                "columns":[{"column":"When","field":"notes","date_format":"DD/MM/YYYY"}]
            }))
            .unwrap(),
        );
        assert!(check_header(&p).is_err());
        p.format_version = 2;
        assert!(check_header(&p).is_ok());
    }

    #[test]
    fn unknown_sections_are_refused() {
        let r: Result<Pack, _> = serde_json::from_value(serde_json::json!({
            "format": PACK_FORMAT,
            "format_version": 1,
            "pack": { "code": "acme", "name": "Acme", "version": "1" },
            "atribute_definitions": [],
        }));
        assert!(r.is_err());
    }
}
