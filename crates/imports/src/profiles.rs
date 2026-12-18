//! Portable import profiles (ADR 0122): the saved mappings of a migration, with the custom-field
//! definitions they use, as one JSON document. An integrator builds them on a test installation,
//! exports the profile, keeps the file with the customer's project and imports it into the
//! production installation. A profile holds set-up only: no ids, no company, no user, no rows and
//! no file contents.
//!
//! An import is all or nothing. It never alters what the target company already has unless the
//! caller asks for it: an existing custom field is kept as it is, and an existing mapping that
//! differs is replaced or skipped only on request.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use axum::extract::{DefaultBodyLimit, State};
use axum::http::{header, HeaderValue};
use axum::response::{IntoResponse, Response};
use axum::Json;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::PgConnection;
use tradocraft_core::custom_fields::{
    self, ChoiceOption, CustomFieldDefinition, CustomFieldDefinitionInput, Entity, Kind,
};
use tradocraft_core::import::ImportEntity;
use tradocraft_core::modules::permission_module;
use tradocraft_core::{audit, new_id, AppError, AppResult, AppState, CurrentUser, Permission};
use utoipa::ToSchema;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use uuid::Uuid;

use crate::mapping::{self, ColumnPair};
use crate::packs::PackMapping;
use crate::registry;
use crate::routes::{find_mapping, store_mapping, ImportMapping, MappingInput};

type ErrorBody = tradocraft_core::error::ErrorBody;

/// The `format` of a profile file.
pub const PROFILE_FORMAT: &str = "tradocraft-import-profile";
/// The version of the format this server writes, and the newest it reads.
pub const PROFILE_VERSION: u32 = 1;
/// Most mappings in one profile.
pub const MAX_MAPPINGS: usize = 100;
/// Most custom-field definitions in one profile.
pub const MAX_DEFINITIONS: usize = 500;
/// The largest profile document, in bytes.
pub const PROFILE_BYTES: usize = 8 * 1024 * 1024;
/// Room for the other keys of the import request around the profile.
const REQUEST_SLACK: usize = 64 * 1024;
/// The name of a profile when the export names none.
const DEFAULT_NAME: &str = "Import profile";

// ---------------------------------------------------------------------------------------------
// The document
// ---------------------------------------------------------------------------------------------

/// One option of a `choice` field in a profile: [`ChoiceOption`], with unknown keys refused.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct ProfileOption {
    pub value: String,
    #[serde(default)]
    pub labels: BTreeMap<String, String>,
}

/// A custom-field definition in a profile: the body that creates a definition
/// (`CustomFieldDefinitionInput`), with unknown keys refused.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct ProfileCustomField {
    pub entity: Entity,
    pub key: String,
    pub labels: BTreeMap<String, String>,
    pub kind: Kind,
    #[serde(default)]
    pub options: Vec<ProfileOption>,
    #[serde(default)]
    pub sort_order: i32,
    #[serde(default = "yes")]
    pub active: bool,
}

fn yes() -> bool {
    true
}

// Both conversions name every field of the core types, so a field added there does not compile
// here until the profile carries it too.
impl From<&ProfileCustomField> for CustomFieldDefinitionInput {
    fn from(f: &ProfileCustomField) -> Self {
        CustomFieldDefinitionInput {
            entity: f.entity,
            key: f.key.clone(),
            labels: f.labels.clone(),
            kind: f.kind,
            options: f
                .options
                .iter()
                .map(|o| ChoiceOption {
                    value: o.value.clone(),
                    labels: o.labels.clone(),
                })
                .collect(),
            sort_order: f.sort_order,
            active: f.active,
        }
    }
}

impl From<CustomFieldDefinition> for ProfileCustomField {
    fn from(d: CustomFieldDefinition) -> Self {
        let CustomFieldDefinition {
            id: _,
            entity,
            key,
            labels,
            kind,
            options,
            sort_order,
            active,
        } = d;
        ProfileCustomField {
            entity,
            key,
            labels,
            kind,
            options: options
                .into_iter()
                .map(|ChoiceOption { value, labels }| ProfileOption { value, labels })
                .collect(),
            sort_order,
            active,
        }
    }
}

/// An import profile: the mappings of a migration and the custom fields they use.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct ImportProfile {
    /// Always `tradocraft-import-profile`.
    pub format: String,
    /// The version of the format; this server writes and reads 1.
    pub version: u32,
    /// What the profile is called, e.g. the name of the migration.
    pub name: String,
    /// When the profile was exported.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exported_at: Option<DateTime<Utc>>,
    /// The saved mappings, each stated in full: columns with their transforms and fixed values,
    /// row conditions, the duplicate rule and how rows are matched.
    #[serde(default)]
    pub mappings: Vec<PackMapping>,
    /// The definitions of the custom fields the mappings use (`cf_<key>`).
    #[serde(default)]
    pub custom_fields: Vec<ProfileCustomField>,
    /// What the export noticed, e.g. a mapping that uses a custom field that is not defined.
    /// Informative: an import ignores it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<String>,
}

/// The name of a profile, trimmed; blank or overlong names are refused.
fn clean_profile_name(name: &str) -> Result<String, String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("the profile needs a name".into());
    }
    if name.chars().any(char::is_control) {
        return Err("the name of the profile contains a control character".into());
    }
    if name.chars().count() > mapping::MAX_NAME {
        return Err(format!(
            "the name of the profile is longer than {} characters",
            mapping::MAX_NAME
        ));
    }
    Ok(name.to_string())
}

fn check_sizes(mappings: usize, definitions: usize) -> Result<(), String> {
    if mappings > MAX_MAPPINGS {
        return Err(format!(
            "the profile has {mappings} mappings; a profile takes at most {MAX_MAPPINGS}"
        ));
    }
    if definitions > MAX_DEFINITIONS {
        return Err(format!(
            "the profile has {definitions} custom fields; a profile takes at most {MAX_DEFINITIONS}"
        ));
    }
    Ok(())
}

/// Reads a profile document. The format and the version are checked before the shape, so a
/// profile of a newer version is refused by name and never half-read; after that every key must
/// be known. Also checked: the name, the limits, and that no mapping (entity and name) or custom
/// field (entity and key) is listed twice.
pub fn read_profile(document: &serde_json::Value) -> Result<ImportProfile, String> {
    let object = document
        .as_object()
        .ok_or("this is not an import profile: it must be one JSON object")?;
    if object.get("format").and_then(|f| f.as_str()) != Some(PROFILE_FORMAT) {
        return Err(format!(
            "this is not an import profile: format must be {PROFILE_FORMAT}"
        ));
    }
    match object.get("version").and_then(|v| v.as_u64()) {
        None | Some(0) => {
            return Err("this is not an import profile: version must be a positive number".into())
        }
        Some(v) if v > u64::from(PROFILE_VERSION) => {
            return Err(format!(
                "this profile has version {v}, which is newer than this installation reads \
                 (version {PROFILE_VERSION}); update the application, or export the profile from \
                 an installation of this version"
            ))
        }
        Some(_) => {}
    }
    let mut profile: ImportProfile = serde_json::from_value(document.clone())
        .map_err(|e| format!("this is not an import profile: {e}"))?;
    profile.name = clean_profile_name(&profile.name)?;
    check_sizes(profile.mappings.len(), profile.custom_fields.len())?;
    let mut seen = HashSet::new();
    for m in &profile.mappings {
        if !seen.insert((m.entity.trim(), m.name.trim())) {
            return Err(format!(
                "the profile lists the mapping {} of {} twice",
                m.name.trim(),
                m.entity.trim()
            ));
        }
    }
    let mut seen = HashSet::new();
    for f in &profile.custom_fields {
        if !seen.insert((f.entity, f.key.as_str())) {
            return Err(format!(
                "the profile lists the custom field {} of {} twice",
                f.key,
                f.entity.as_str()
            ));
        }
    }
    Ok(profile)
}

/// The entity whose custom fields the import entity `key` reads (`customers` -> customer).
fn custom_entity(entity: &ImportEntity) -> Option<Entity> {
    entity
        .describe()
        .custom_fields
        .as_deref()
        .and_then(Entity::parse)
}

/// The custom fields the columns of a mapping name (`cf_<key>`, fed by a file column or by a
/// fixed value), in order and once each.
fn referenced_keys(columns: &[ColumnPair]) -> Vec<&str> {
    let mut keys: Vec<&str> = Vec::new();
    let mut seen = HashSet::new();
    for c in columns {
        if let Some(key) = custom_fields::column_key(&c.field)
            && seen.insert(key)
        {
            keys.push(key);
        }
    }
    keys
}

/// How a sentence names a mapping: `the mapping "Legacy customers" of customers`.
fn mapping_label(entity: &str, name: &str) -> String {
    format!("the mapping {name:?} of {entity}")
}

// ---------------------------------------------------------------------------------------------
// The plan of an import (pure)
// ---------------------------------------------------------------------------------------------

/// What happens to existing mappings of the same entity and name that differ from the profile's.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum OnExistingMapping {
    /// The profile's mapping takes the place of the stored one.
    Replace,
    /// The stored mapping is kept.
    Skip,
    /// The import is refused (the default).
    #[default]
    Error,
}

/// What an import did, or would do, with one custom field.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ProfileFieldAction {
    /// The definition was created.
    Created,
    /// A definition with this key and kind exists and is kept as it is.
    Unchanged,
    /// The import is refused because of this field; `detail` says why.
    Conflict,
    /// The definition is missing and an import creates it.
    WouldCreate,
}

/// What an import did, or would do, with one mapping.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ProfileMappingAction {
    Created,
    Replaced,
    /// A different mapping with this name exists and was kept (`on_existing_mapping: skip`).
    Skipped,
    /// The stored mapping is the same as the profile's.
    Unchanged,
    /// The import is refused because of this mapping; `problems` says why.
    Conflict,
    WouldCreate,
    WouldReplace,
}

/// One custom field of a profile in the report of an import.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct ProfileFieldReport {
    pub entity: Entity,
    pub key: String,
    pub action: ProfileFieldAction,
    /// Why there is a conflict, or what differs from the definition that was kept.
    pub detail: Option<String>,
}

/// One mapping of a profile in the report of an import.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct ProfileMappingReport {
    pub entity: String,
    pub name: String,
    pub action: ProfileMappingAction,
    /// A mapping with this entity and name is stored in the company.
    pub exists: bool,
    /// Why the mapping cannot be imported; empty unless `action` is `conflict`.
    pub problems: Vec<String>,
}

/// The report of an import of a profile, or of its dry run.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct ProfileImportReport {
    /// The name of the profile.
    pub name: String,
    pub dry_run: bool,
    /// Whether the profile was stored. False for a dry run and whenever `conflicts` is not 0:
    /// then nothing was stored at all.
    pub applied: bool,
    /// How many custom fields and mappings have the action `conflict`.
    pub conflicts: u32,
    pub custom_fields: Vec<ProfileFieldReport>,
    pub mappings: Vec<ProfileMappingReport>,
    /// What does not stop the import but is worth reading, e.g. options of a choice that the
    /// existing definition lacks.
    pub warnings: Vec<String>,
}

/// What the plan says about one custom field.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct FieldPlan {
    pub action: ProfileFieldAction,
    pub detail: Option<String>,
    pub warning: Option<String>,
}

fn list(values: &[&str]) -> String {
    values.join(", ")
}

/// Plans one custom field of a profile against the definition the company has, if any. `wanted`
/// has been through [`custom_fields::validate_input`]; `used_by` names a mapping of the profile
/// that uses the field.
///
/// A missing definition is created. An existing one is never altered: another kind is a
/// conflict; one that is inactive while a mapping uses it is a conflict; otherwise it is kept,
/// `detail` names what differs, and options the profile has and the existing choice lacks are a
/// warning.
pub(crate) fn plan_field(
    existing: Option<&CustomFieldDefinition>,
    wanted: &CustomFieldDefinitionInput,
    used_by: Option<&str>,
) -> FieldPlan {
    let name = format!("{} of {}", wanted.key, wanted.entity.as_str());
    let Some(existing) = existing else {
        return FieldPlan {
            action: ProfileFieldAction::WouldCreate,
            detail: None,
            warning: None,
        };
    };
    let conflict = |detail: String| FieldPlan {
        action: ProfileFieldAction::Conflict,
        detail: Some(detail),
        warning: None,
    };
    if existing.kind != wanted.kind {
        return conflict(format!(
            "the custom field {name} exists with the kind {}; the profile needs the kind {}. \
             An existing field is never changed by an import",
            existing.kind.as_str(),
            wanted.kind.as_str()
        ));
    }
    if !existing.active
        && let Some(user) = used_by
    {
        return conflict(format!(
            "the custom field {name} exists but is inactive, and {user} uses it; \
             activate the field first"
        ));
    }
    let mut differs = Vec::new();
    if existing.labels != wanted.labels {
        differs.push("labels");
    }
    if existing.sort_order != wanted.sort_order {
        differs.push("sort order");
    }
    if existing.active != wanted.active {
        differs.push("active");
    }
    let missing: Vec<&str> = wanted
        .options
        .iter()
        .map(|o| o.value.as_str())
        .filter(|v| existing.options.iter().all(|o| o.value != *v))
        .collect();
    if existing.options != wanted.options {
        differs.push("options");
    }
    let detail = (!differs.is_empty()).then(|| {
        format!(
            "kept as it is; differs from the profile in: {}",
            list(&differs)
        )
    });
    let warning = (!missing.is_empty()).then(|| {
        format!(
            "the custom field {name} lacks options the profile has: {}. Rows with these values \
             are refused until the options are added",
            list(&missing)
        )
    });
    FieldPlan {
        action: ProfileFieldAction::Unchanged,
        detail,
        warning,
    }
}

/// A mapping of a profile that passed the checks of the target installation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CleanMapping {
    pub entity: String,
    pub name: String,
    pub columns: Vec<ColumnPair>,
    pub filters: Vec<tradocraft_core::import::RowFilter>,
    pub on_duplicate: tradocraft_core::import::OnDuplicate,
    pub match_on: tradocraft_core::import::MatchOn,
}

fn said(e: AppError) -> String {
    match e {
        AppError::Validation(m) => m,
        other => other.to_string(),
    }
}

/// Checks a mapping of a profile against this installation with the rules of the endpoint that
/// saves one (unknown entity or field, transforms, lookups, conditions, matching) and against
/// the modules of the company. All problems are reported together.
pub(crate) fn check_mapping(
    user: &CurrentUser,
    m: &PackMapping,
) -> Result<CleanMapping, Vec<String>> {
    let Some(entity) = registry::entity(m.entity.trim()) else {
        return Err(vec![format!(
            "'{}' is not an importable entity of this installation",
            m.entity.trim()
        )]);
    };
    let mut problems = Vec::new();
    if let Some(module) = permission_module(entity.write_permission())
        && !user.module_enabled(module)
    {
        problems.push(format!(
            "the module {} is switched off in this company, so {} cannot be imported",
            module.code(),
            entity.describe().key
        ));
    }
    let name = mapping::clean_name(&m.name)
        .map_err(|e| problems.push(said(e)))
        .ok();
    let columns = mapping::validate(&entity, &m.columns)
        .map_err(|e| problems.push(said(e)))
        .ok();
    let filters = mapping::validate_filters(&m.filters)
        .map_err(|e| problems.push(said(e)))
        .ok();
    if let Some(columns) = &columns
        && let Err(e) = mapping::validate_match_on(&entity, Some(columns), m.match_on)
    {
        problems.push(said(e));
    }
    match (name, columns, filters) {
        (Some(name), Some(columns), Some(filters)) if problems.is_empty() => Ok(CleanMapping {
            entity: entity.describe().key.clone(),
            name,
            columns,
            filters,
            on_duplicate: m.on_duplicate,
            match_on: m.match_on,
        }),
        _ => Err(problems),
    }
}

/// Plans a checked mapping against the stored one with the same entity and name, if any: the
/// action, and the problem when the action is a conflict.
pub(crate) fn plan_mapping(
    stored: Option<&ImportMapping>,
    wanted: &CleanMapping,
    on_existing: OnExistingMapping,
) -> (ProfileMappingAction, Option<String>) {
    let Some(stored) = stored else {
        return (ProfileMappingAction::WouldCreate, None);
    };
    let same = stored.columns == wanted.columns
        && stored.filters == wanted.filters
        && stored.on_duplicate == wanted.on_duplicate
        && stored.match_on == wanted.match_on;
    if same {
        return (ProfileMappingAction::Unchanged, None);
    }
    match on_existing {
        OnExistingMapping::Replace => (ProfileMappingAction::WouldReplace, None),
        OnExistingMapping::Skip => (ProfileMappingAction::Skipped, None),
        OnExistingMapping::Error => (
            ProfileMappingAction::Conflict,
            Some(
                "a different mapping with this name exists; choose to replace it or to skip it"
                    .into(),
            ),
        ),
    }
}

/// What an import that would create definitions needs beyond `imports.admin`.
pub(crate) fn extra_permission(fields: &[ProfileFieldReport]) -> Option<Permission> {
    fields
        .iter()
        .any(|f| f.action == ProfileFieldAction::WouldCreate)
        .then_some(Permission::CustomFieldsAdmin)
}

// ---------------------------------------------------------------------------------------------
// Import
// ---------------------------------------------------------------------------------------------

type DefinitionsByKey = HashMap<(Entity, String), CustomFieldDefinition>;

/// The definitions of the company for `entities`, retired ones included.
async fn stored_definitions(
    conn: &mut PgConnection,
    company_id: Uuid,
    entities: &BTreeSet<&'static str>,
) -> AppResult<DefinitionsByKey> {
    let mut out = HashMap::new();
    for entity in entities.iter().filter_map(|e| Entity::parse(e)) {
        for d in custom_fields::definitions(conn, company_id, entity, true).await? {
            out.insert((entity, d.key.clone()), d);
        }
    }
    Ok(out)
}

/// Imports a profile in the caller's transaction, or with `dry_run` only says what an import
/// would do. Nothing is written unless the answer has `applied`: with a single conflict the
/// whole profile is left out. The caller holds `imports.admin`; `custom_fields.admin` is
/// required here when a definition would be created, for a dry run too.
pub async fn import(
    conn: &mut PgConnection,
    user: &CurrentUser,
    profile: &ImportProfile,
    dry_run: bool,
    on_existing: OnExistingMapping,
) -> AppResult<ProfileImportReport> {
    // The custom-field lock of the company (ADR 0118), shared and first: no definition checked
    // below can be changed or retired before the commit.
    if !dry_run {
        custom_fields::lock_definitions(conn, user.company_id, false).await?;
    }
    // Which custom fields each mapping uses, and for each field one mapping that uses it.
    let mut used_by: HashMap<(Entity, String), String> = HashMap::new();
    let mut uses: Vec<Vec<(Entity, String)>> = Vec::with_capacity(profile.mappings.len());
    let mut entities: BTreeSet<&'static str> = profile
        .custom_fields
        .iter()
        .map(|f| f.entity.as_str())
        .collect();
    for m in &profile.mappings {
        let target = registry::entity(m.entity.trim())
            .as_ref()
            .and_then(custom_entity);
        let mut of_mapping = Vec::new();
        if let Some(target) = target {
            entities.insert(target.as_str());
            for key in referenced_keys(&m.columns) {
                used_by
                    .entry((target, key.to_string()))
                    .or_insert_with(|| mapping_label(m.entity.trim(), m.name.trim()));
                of_mapping.push((target, key.to_string()));
            }
        }
        uses.push(of_mapping);
    }
    let stored = stored_definitions(conn, user.company_id, &entities).await?;

    let mut warnings = Vec::new();
    let mut fields = Vec::with_capacity(profile.custom_fields.len());
    let mut to_create: Vec<Option<CustomFieldDefinitionInput>> = Vec::new();
    let mut in_profile: HashMap<(Entity, String), bool> = HashMap::new();
    for f in &profile.custom_fields {
        let id = (f.entity, f.key.clone());
        let (plan, wanted) = match custom_fields::validate_input(&f.into()) {
            Err(problem) => (
                FieldPlan {
                    action: ProfileFieldAction::Conflict,
                    detail: Some(problem),
                    warning: None,
                },
                None,
            ),
            Ok(wanted) => (
                plan_field(
                    stored.get(&id),
                    &wanted,
                    used_by.get(&id).map(String::as_str),
                ),
                Some(wanted),
            ),
        };
        in_profile.insert(id, wanted.as_ref().is_none_or(|w| w.active));
        to_create.push(wanted.filter(|_| plan.action == ProfileFieldAction::WouldCreate));
        warnings.extend(plan.warning);
        fields.push(ProfileFieldReport {
            entity: f.entity,
            key: f.key.clone(),
            action: plan.action,
            detail: plan.detail,
        });
    }

    // The stored mappings the profile names, read (and locked) in one stable order so that two
    // imports at the same time cannot wait for each other; a mapping that does not pass the
    // checks is still looked up when its entity and name are valid.
    let identity = |m: &PackMapping| {
        let entity = registry::entity(m.entity.trim())?.describe().key.clone();
        Some((entity, mapping::clean_name(&m.name).ok()?))
    };
    let names: BTreeSet<(String, String)> = profile.mappings.iter().filter_map(identity).collect();
    let mut found = HashMap::with_capacity(names.len());
    for (entity, name) in names {
        let stored = find_mapping(conn, user.company_id, &entity, &name).await?;
        found.insert((entity, name), stored);
    }

    let mut mappings = Vec::with_capacity(profile.mappings.len());
    let mut to_store: Vec<Option<CleanMapping>> = Vec::with_capacity(profile.mappings.len());
    for (m, uses) in profile.mappings.iter().zip(&uses) {
        let label = mapping_label(m.entity.trim(), m.name.trim());
        let saved = identity(m)
            .and_then(|id| found.get(&id))
            .and_then(Option::as_ref);
        let exists = saved.is_some();
        let (mut action, mut problems, clean) = match check_mapping(user, m) {
            Err(problems) => (ProfileMappingAction::Conflict, problems, None),
            Ok(clean) => {
                let (action, problem) = plan_mapping(saved, &clean, on_existing);
                (action, problem.into_iter().collect(), Some(clean))
            }
        };
        // The custom fields the mapping uses, as the company will have them after the import.
        for id in uses {
            let column = custom_fields::column_name(&id.1);
            match (stored.get(id), in_profile.get(id)) {
                // Reported with the field when the profile lists it.
                (Some(d), listed) if !d.active => {
                    if listed.is_none() {
                        problems.push(format!(
                            "the column {column} names a custom field of {} that is inactive in \
                             this company; activate the field first",
                            id.0.as_str()
                        ));
                        action = ProfileMappingAction::Conflict;
                    }
                }
                (Some(_), _) => {}
                (None, Some(true)) => {}
                (None, Some(false)) => warnings.push(format!(
                    "{label} uses the column {column}, and the profile defines that custom \
                     field as inactive: a run refuses the column until the field is activated"
                )),
                (None, None) => warnings.push(format!(
                    "{label} uses the column {column}, but neither the profile nor this company \
                     defines that custom field: a run refuses the column until it is defined"
                )),
            }
        }
        to_store.push(
            matches!(
                action,
                ProfileMappingAction::WouldCreate | ProfileMappingAction::WouldReplace
            )
            .then_some(clean)
            .flatten(),
        );
        mappings.push(ProfileMappingReport {
            entity: m.entity.trim().to_string(),
            name: m.name.trim().to_string(),
            action,
            exists,
            problems,
        });
    }

    if let Some(permission) = extra_permission(&fields) {
        user.require(permission)?;
    }
    let conflicts = fields
        .iter()
        .filter(|f| f.action == ProfileFieldAction::Conflict)
        .count()
        + mappings
            .iter()
            .filter(|m| m.action == ProfileMappingAction::Conflict)
            .count();
    let mut report = ProfileImportReport {
        name: profile.name.clone(),
        dry_run,
        applied: false,
        conflicts: conflicts as u32,
        custom_fields: fields,
        mappings,
        warnings,
    };
    if dry_run || conflicts > 0 {
        return Ok(report);
    }

    for (entry, input) in report.custom_fields.iter_mut().zip(&to_create) {
        if let Some(input) = input {
            custom_fields::create(conn, user, input).await?;
            entry.action = ProfileFieldAction::Created;
        }
    }
    for (entry, clean) in report.mappings.iter_mut().zip(to_store) {
        let Some(clean) = clean else { continue };
        let planned_create = entry.action == ProfileMappingAction::WouldCreate;
        let input = MappingInput {
            supports_transforms: true,
            entity: clean.entity,
            name: clean.name,
            columns: clean.columns,
            filters: Some(clean.filters),
            on_duplicate: Some(clean.on_duplicate),
            match_on: Some(clean.match_on),
        };
        let (_, inserted) = store_mapping(conn, user, &input).await?;
        // Saved by someone else since it was looked up: only an explicit replace may overwrite
        // it. The error rolls the whole import back.
        if planned_create && !inserted && on_existing != OnExistingMapping::Replace {
            return Err(AppError::Conflict(format!(
                "{} was saved meanwhile; import the profile again",
                mapping_label(&entry.entity, &entry.name)
            )));
        }
        entry.action = if inserted {
            ProfileMappingAction::Created
        } else {
            ProfileMappingAction::Replaced
        };
    }
    let count_fields = |a: ProfileFieldAction| {
        report
            .custom_fields
            .iter()
            .filter(|f| f.action == a)
            .count()
    };
    let count_mappings =
        |a: ProfileMappingAction| report.mappings.iter().filter(|m| m.action == a).count();
    audit::record(
        conn,
        user,
        "import_profile",
        new_id(),
        "imported",
        serde_json::json!({
            "name": report.name,
            "custom_fields_created": count_fields(ProfileFieldAction::Created),
            "custom_fields_unchanged": count_fields(ProfileFieldAction::Unchanged),
            "mappings_created": count_mappings(ProfileMappingAction::Created),
            "mappings_replaced": count_mappings(ProfileMappingAction::Replaced),
            "mappings_skipped": count_mappings(ProfileMappingAction::Skipped),
            "mappings_unchanged": count_mappings(ProfileMappingAction::Unchanged),
        }),
    )
    .await?;
    report.applied = true;
    Ok(report)
}

/// The body of an import of a profile.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct ProfileImportRequest {
    /// The profile as it was exported (`ImportProfile`). It is taken as a plain JSON object:
    /// the server reads its format and version before its shape, so a profile of a newer version
    /// is refused by name.
    #[schema(value_type = Object)]
    pub profile: serde_json::Value,
    /// Check the profile and report what an import would do, without storing anything.
    pub dry_run: bool,
    /// What to do with a stored mapping of the same entity and name that differs; `error` when
    /// absent.
    #[serde(default)]
    pub on_existing_mapping: OnExistingMapping,
}

/// Imports a profile into the caller's company, or with `dry_run` reports what an import would
/// do (the actions `would_create` and `would_replace`). All or nothing: when a custom field or a
/// mapping has the action `conflict`, nothing is stored, `applied` is false and the report says
/// why. A missing custom field is created; an existing one is never altered (another kind, or an
/// inactive field that a mapping uses, is a conflict; other differences are noted). A mapping is
/// checked as when it is saved here; one that is stored already and differs is replaced, skipped
/// or a conflict, as `on_existing_mapping` says. Needs `imports.admin`, and `custom_fields.admin`
/// when a custom field would be created (for a dry run too). A document that is not a profile, or
/// one of a newer version, is refused with 422.
#[utoipa::path(post, path = "/imports/profiles/import", tag = "imports", operation_id = "import_import_profile",
    request_body = ProfileImportRequest,
    responses((status = 200, body = ProfileImportReport), (status = 403, body = ErrorBody),
              (status = 409, body = ErrorBody),
              (status = 413, description = "The profile is larger than 8 MiB"),
              (status = 422, body = ErrorBody)))]
async fn import_profile(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(request): Json<ProfileImportRequest>,
) -> AppResult<Json<ProfileImportReport>> {
    user.require(Permission::ImportsAdmin)?;
    let profile = read_profile(&request.profile).map_err(AppError::Validation)?;
    let mut tx = state.db.begin().await?;
    let report = import(
        &mut tx,
        &user,
        &profile,
        request.dry_run,
        request.on_existing_mapping,
    )
    .await?;
    if report.applied {
        tx.commit().await?;
    } else {
        tx.rollback().await?;
    }
    Ok(Json(report))
}

// ---------------------------------------------------------------------------------------------
// Export
// ---------------------------------------------------------------------------------------------

/// The body of an export of a profile.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct ProfileExportRequest {
    /// The saved mappings to put in the profile: 1 to 100, of any entities.
    pub mapping_ids: Vec<Uuid>,
    /// What the profile is called; `Import profile` when absent.
    #[serde(default)]
    pub name: Option<String>,
}

/// The profile of the mappings `ids` of the caller's company: the mappings by entity and name,
/// and exactly the custom-field definitions their columns name. A column `cf_<key>` without a
/// definition, or with an inactive one, is a warning in the profile, not a refusal.
pub async fn export(
    conn: &mut PgConnection,
    user: &CurrentUser,
    ids: &[Uuid],
    name: Option<&str>,
) -> AppResult<ImportProfile> {
    let ids: Vec<Uuid> = ids
        .iter()
        .copied()
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    if ids.is_empty() {
        return Err(AppError::Validation(
            "choose at least one mapping to export".into(),
        ));
    }
    check_sizes(ids.len(), 0).map_err(AppError::Validation)?;
    let name = match name.map(str::trim) {
        Some(n) if !n.is_empty() => clean_profile_name(n).map_err(AppError::Validation)?,
        _ => DEFAULT_NAME.to_string(),
    };
    let mappings: Vec<PackMapping> = sqlx::query_as(
        "SELECT entity, name, columns, filters, on_duplicate, match_on
         FROM core.import_mappings WHERE company_id = $1 AND id = ANY($2)
         ORDER BY entity, lower(name), name",
    )
    .bind(user.company_id)
    .bind(&ids)
    .fetch_all(&mut *conn)
    .await?;
    if mappings.len() != ids.len() {
        return Err(AppError::NotFound("import mapping"));
    }
    // The fields the mappings use, by entity and key, each with the first mapping that uses it.
    let mut wanted: BTreeMap<(&'static str, String), String> = BTreeMap::new();
    for m in &mappings {
        let Some(target) = registry::entity(&m.entity).as_ref().and_then(custom_entity) else {
            continue;
        };
        for key in referenced_keys(&m.columns) {
            wanted
                .entry((target.as_str(), key.to_string()))
                .or_insert_with(|| mapping_label(&m.entity, &m.name));
        }
    }
    let entities: BTreeSet<&'static str> = wanted.keys().map(|(e, _)| *e).collect();
    // A definition shows the labels and options of the entity's records: as for the list of
    // definitions, the caller reads the entity or administers the custom fields.
    for entity in entities.iter().filter_map(|e| Entity::parse(e)) {
        if !user.can(Permission::CustomFieldsAdmin) {
            user.require(entity.read_permission())?;
        }
    }
    let mut stored = stored_definitions(conn, user.company_id, &entities).await?;
    let mut fields = Vec::new();
    let mut warnings = Vec::new();
    for ((entity, key), label) in wanted {
        let column = custom_fields::column_name(&key);
        let found = Entity::parse(entity).and_then(|e| stored.remove(&(e, key)));
        match found {
            Some(d) => {
                if !d.active {
                    warnings.push(format!(
                        "{label} uses the column {column}, and that custom field is inactive"
                    ));
                }
                fields.push(ProfileCustomField::from(d));
            }
            None => warnings.push(format!(
                "{label} uses the column {column}, but no custom field of {entity} has that key; \
                 the profile does not define it"
            )),
        }
    }
    check_sizes(mappings.len(), fields.len()).map_err(AppError::Validation)?;
    Ok(ImportProfile {
        format: PROFILE_FORMAT.into(),
        version: PROFILE_VERSION,
        name,
        exported_at: Some(Utc::now()),
        mappings,
        custom_fields: fields,
        warnings,
    })
}

/// The file name of a profile: `<name>.import-profile.json`, with whatever could not be part of
/// a file name replaced by `-`.
pub fn file_name(name: &str) -> String {
    let stem: String = name
        .trim()
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-') {
                c
            } else {
                '-'
            }
        })
        .collect();
    let stem = stem.trim_matches(|c| c == '-' || c == '.');
    let stem = if stem.is_empty() { "profile" } else { stem };
    format!("{stem}.import-profile.json")
}

/// The chosen saved mappings as an import profile: one JSON document with the mappings in full
/// (columns with their transforms and fixed values, row conditions, duplicate rule, matching) and
/// the definitions of exactly the custom fields their columns name (`cf_<key>`). It holds no ids,
/// no company, no user and no rows, so it can be kept with a project's files and imported into
/// another installation or company. A column that names a custom field without a definition is
/// listed under `warnings`. The answer is indented JSON, offered as a download. Needs
/// `imports.admin`, and for the definitions `custom_fields.admin` or the read permission of their
/// entity. A mapping of another company is a 404.
#[utoipa::path(post, path = "/imports/profiles/export", tag = "imports", operation_id = "export_import_profile",
    request_body = ProfileExportRequest,
    responses((status = 200, body = ImportProfile), (status = 403, body = ErrorBody),
              (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
async fn export_profile(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(request): Json<ProfileExportRequest>,
) -> AppResult<Response> {
    user.require(Permission::ImportsAdmin)?;
    // One snapshot, so the mappings and the definitions belong together.
    let mut tx = state.db.begin().await?;
    sqlx::query("SET TRANSACTION ISOLATION LEVEL REPEATABLE READ, READ ONLY")
        .execute(&mut *tx)
        .await?;
    let profile = export(
        &mut tx,
        &user,
        &request.mapping_ids,
        request.name.as_deref(),
    )
    .await?;
    tx.rollback().await?;
    let mut text =
        serde_json::to_string_pretty(&profile).map_err(|e| AppError::Internal(e.into()))?;
    text.push('\n');
    if text.len() > PROFILE_BYTES {
        return Err(AppError::Validation(format!(
            "the profile would be larger than {} MiB; export fewer mappings at a time",
            PROFILE_BYTES / (1024 * 1024)
        )));
    }
    let disposition = HeaderValue::from_str(&format!(
        "attachment; filename=\"{}\"",
        file_name(&profile.name)
    ))
    .unwrap_or_else(|_| HeaderValue::from_static("attachment"));
    Ok((
        [
            (
                header::CONTENT_TYPE,
                HeaderValue::from_static("application/json"),
            ),
            (header::CONTENT_DISPOSITION, disposition),
        ],
        text,
    )
        .into_response())
}

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new().routes(routes!(export_profile)).merge(
        OpenApiRouter::new()
            .routes(routes!(import_profile))
            .layer(DefaultBodyLimit::max(PROFILE_BYTES + REQUEST_SLACK)),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use tradocraft_core::import::{MatchOn, OnDuplicate};

    fn labels(text: &str) -> BTreeMap<String, String> {
        BTreeMap::from([("en".to_string(), text.to_string())])
    }

    fn option(value: &str) -> ChoiceOption {
        ChoiceOption {
            value: value.into(),
            labels: BTreeMap::new(),
        }
    }

    fn wanted(kind: Kind, options: &[&str]) -> CustomFieldDefinitionInput {
        CustomFieldDefinitionInput {
            entity: Entity::Customer,
            key: "service_region".into(),
            labels: labels("Service region"),
            kind,
            options: options.iter().map(|o| option(o)).collect(),
            sort_order: 0,
            active: true,
        }
    }

    fn existing(kind: Kind, options: &[&str], active: bool) -> CustomFieldDefinition {
        CustomFieldDefinition {
            id: Uuid::nil(),
            entity: Entity::Customer,
            key: "service_region".into(),
            labels: labels("Service region"),
            kind,
            options: options.iter().map(|o| option(o)).collect(),
            sort_order: 0,
            active,
        }
    }

    fn document() -> serde_json::Value {
        json!({
            "format": PROFILE_FORMAT,
            "version": 1,
            "name": " Legacy migration ",
            "mappings": [{
                "entity": "customers", "name": "Legacy customers",
                "columns": [
                    {"column": "Number", "field": "code"},
                    {"column": "Region", "field": "cf_service_region"},
                    {"value": "yes", "field": "cf_vip"}
                ]
            }],
            "custom_fields": [{
                "entity": "customer", "key": "service_region", "kind": "choice",
                "labels": {"en": "Service region"},
                "options": [{"value": "north"}]
            }]
        })
    }

    #[test]
    fn a_missing_field_is_created_and_an_equal_one_is_left_alone() {
        let plan = plan_field(None, &wanted(Kind::Text, &[]), None);
        assert_eq!(plan.action, ProfileFieldAction::WouldCreate);
        assert_eq!((plan.detail, plan.warning), (None, None));
        let same = existing(Kind::Text, &[], true);
        let plan = plan_field(Some(&same), &wanted(Kind::Text, &[]), Some("a mapping"));
        assert_eq!(
            plan,
            FieldPlan {
                action: ProfileFieldAction::Unchanged,
                detail: None,
                warning: None
            }
        );
    }

    #[test]
    fn another_kind_is_a_conflict_and_never_a_change() {
        let stored = existing(Kind::Number, &[], true);
        let plan = plan_field(Some(&stored), &wanted(Kind::Text, &[]), None);
        assert_eq!(plan.action, ProfileFieldAction::Conflict);
        let detail = plan.detail.unwrap();
        assert!(
            detail.contains("kind number") && detail.contains("kind text"),
            "{detail}"
        );
    }

    #[test]
    fn an_inactive_field_is_a_conflict_only_when_a_mapping_uses_it() {
        let stored = existing(Kind::Text, &[], false);
        let used = plan_field(
            Some(&stored),
            &wanted(Kind::Text, &[]),
            Some("the mapping \"Legacy\" of customers"),
        );
        assert_eq!(used.action, ProfileFieldAction::Conflict);
        assert!(used.detail.unwrap().contains("inactive"));
        let unused = plan_field(Some(&stored), &wanted(Kind::Text, &[]), None);
        assert_eq!(unused.action, ProfileFieldAction::Unchanged);
        assert!(unused.detail.unwrap().contains("active"));
    }

    #[test]
    fn differences_are_noted_and_missing_options_are_a_warning() {
        let mut stored = existing(Kind::Choice, &["north", "south"], true);
        stored.labels = labels("Region");
        stored.sort_order = 5;
        let plan = plan_field(
            Some(&stored),
            &wanted(Kind::Choice, &["north", "east", "west"]),
            None,
        );
        assert_eq!(plan.action, ProfileFieldAction::Unchanged);
        let detail = plan.detail.unwrap();
        for part in ["labels", "sort order", "options"] {
            assert!(detail.contains(part), "{detail}");
        }
        let warning = plan.warning.unwrap();
        assert!(warning.contains("east, west"), "{warning}");
        assert!(!warning.contains("north"), "{warning}");
        // The existing choice has more options than the profile: nothing is missing.
        let plan = plan_field(Some(&stored), &wanted(Kind::Choice, &["south"]), None);
        assert_eq!(plan.warning, None);
        assert!(plan.detail.unwrap().contains("options"));
    }

    fn clean(columns: Vec<ColumnPair>) -> CleanMapping {
        CleanMapping {
            entity: "customers".into(),
            name: "Legacy customers".into(),
            columns,
            filters: Vec::new(),
            on_duplicate: OnDuplicate::Error,
            match_on: MatchOn::Key,
        }
    }

    fn stored_mapping(columns: Vec<ColumnPair>) -> ImportMapping {
        ImportMapping {
            id: Uuid::nil(),
            entity: "customers".into(),
            name: "Legacy customers".into(),
            columns,
            filters: Vec::new(),
            on_duplicate: OnDuplicate::Error,
            created_at: Utc::now(),
            updated_at: Utc::now(),
            match_on: MatchOn::Key,
        }
    }

    #[test]
    fn a_stored_mapping_is_replaced_skipped_or_a_conflict_as_asked() {
        let new = clean(vec![ColumnPair::column("Number", "code")]);
        for on in [
            OnExistingMapping::Replace,
            OnExistingMapping::Skip,
            OnExistingMapping::Error,
        ] {
            assert_eq!(
                plan_mapping(None, &new, on).0,
                ProfileMappingAction::WouldCreate
            );
            let same = stored_mapping(vec![ColumnPair::column("Number", "code")]);
            assert_eq!(
                plan_mapping(Some(&same), &new, on),
                (ProfileMappingAction::Unchanged, None)
            );
        }
        let other = stored_mapping(vec![ColumnPair::column("Nr", "code")]);
        assert_eq!(
            plan_mapping(Some(&other), &new, OnExistingMapping::Replace).0,
            ProfileMappingAction::WouldReplace
        );
        assert_eq!(
            plan_mapping(Some(&other), &new, OnExistingMapping::Skip).0,
            ProfileMappingAction::Skipped
        );
        let (action, problem) = plan_mapping(Some(&other), &new, OnExistingMapping::Error);
        assert_eq!(action, ProfileMappingAction::Conflict);
        assert!(problem.unwrap().contains("replace it or to skip it"));
        // A rule of the run that differs is a difference too.
        let mut rule = stored_mapping(vec![ColumnPair::column("Number", "code")]);
        rule.on_duplicate = OnDuplicate::First;
        assert_eq!(
            plan_mapping(Some(&rule), &new, OnExistingMapping::Replace).0,
            ProfileMappingAction::WouldReplace
        );
    }

    #[test]
    fn creating_a_definition_needs_the_permission_of_the_custom_fields() {
        let field = |action| ProfileFieldReport {
            entity: Entity::Customer,
            key: "service_region".into(),
            action,
            detail: None,
        };
        assert_eq!(
            extra_permission(&[
                field(ProfileFieldAction::Unchanged),
                field(ProfileFieldAction::WouldCreate)
            ]),
            Some(Permission::CustomFieldsAdmin)
        );
        assert_eq!(
            extra_permission(&[
                field(ProfileFieldAction::Unchanged),
                field(ProfileFieldAction::Conflict)
            ]),
            None
        );
        assert_eq!(extra_permission(&[]), None);
    }

    #[test]
    fn a_document_is_read_with_its_defaults() {
        let profile = read_profile(&document()).unwrap();
        assert_eq!(profile.name, "Legacy migration");
        assert_eq!(profile.exported_at, None);
        assert_eq!(profile.mappings[0].on_duplicate, OnDuplicate::Error);
        assert_eq!(profile.mappings[0].match_on, MatchOn::Key);
        assert!(profile.custom_fields[0].active);
        assert_eq!(
            referenced_keys(&profile.mappings[0].columns),
            ["service_region", "vip"]
        );
        // What an export noticed travels with the file and is not an unknown key.
        let mut with_warnings = document();
        with_warnings["warnings"] = json!(["a note"]);
        with_warnings["exported_at"] = json!("2027-01-05T10:00:00Z");
        assert!(read_profile(&with_warnings).is_ok());
    }

    #[test]
    fn what_is_not_a_profile_is_refused_by_name() {
        assert!(read_profile(&json!([1]))
            .unwrap_err()
            .contains("one JSON object"));
        let mut other = document();
        other["format"] = json!("tradocraft.pack");
        assert!(read_profile(&other).unwrap_err().contains("format must be"));
        let mut newer = document();
        newer["version"] = json!(2);
        // A key of the newer version must not hide the reason.
        newer["price_zones"] = json!([]);
        let message = read_profile(&newer).unwrap_err();
        assert!(
            message.contains("version 2") && message.contains("newer"),
            "{message}"
        );
        let mut none = document();
        none.as_object_mut().unwrap().remove("version");
        assert!(read_profile(&none).unwrap_err().contains("version"));
        let mut zero = document();
        zero["version"] = json!(0);
        assert!(read_profile(&zero).is_err());
    }

    #[test]
    fn unknown_keys_are_refused_at_every_level() {
        let mut top = document();
        top["company_id"] = json!("x");
        assert!(read_profile(&top).unwrap_err().contains("company_id"));
        let mut mapping = document();
        mapping["mappings"][0]["id"] = json!("x");
        assert!(read_profile(&mapping)
            .unwrap_err()
            .contains("unknown field"));
        let mut pair = document();
        pair["mappings"][0]["columns"][0]["translte"] = json!({});
        assert!(read_profile(&pair).unwrap_err().contains("translte"));
        let mut field = document();
        field["custom_fields"][0]["sortorder"] = json!(3);
        assert!(read_profile(&field).unwrap_err().contains("sortorder"));
        let mut option = document();
        option["custom_fields"][0]["options"][0]["label"] = json!("North");
        assert!(read_profile(&option).unwrap_err().contains("label"));
        let mut filter = document();
        filter["mappings"][0]["filters"] =
            json!([{"column": "Status", "op": "empty", "colour": "red"}]);
        assert!(read_profile(&filter).unwrap_err().contains("colour"));
    }

    #[test]
    fn names_limits_and_duplicates_are_checked() {
        let mut blank = document();
        blank["name"] = json!("  ");
        assert!(read_profile(&blank).unwrap_err().contains("needs a name"));
        let mut long = document();
        long["name"] = json!("n".repeat(mapping::MAX_NAME + 1));
        assert!(read_profile(&long).unwrap_err().contains("longer"));
        let mut control = document();
        control["name"] = json!("Legacy\u{0}migration");
        assert!(read_profile(&control)
            .unwrap_err()
            .contains("control character"));

        let one = document()["mappings"][0].clone();
        let mut twice = document();
        let mut again = one.clone();
        again["name"] = json!(" Legacy customers ");
        twice["mappings"] = json!([one, again]);
        assert!(read_profile(&twice).unwrap_err().contains("twice"));

        let mut many = document();
        many["mappings"] = (0..=MAX_MAPPINGS)
            .map(|i| {
                let mut m = one.clone();
                m["name"] = json!(format!("m{i}"));
                m
            })
            .collect();
        assert!(read_profile(&many).unwrap_err().contains("at most 100"));
        many["mappings"].as_array_mut().unwrap().pop();
        assert!(read_profile(&many).is_ok());

        let field = document()["custom_fields"][0].clone();
        let mut twice = document();
        twice["custom_fields"] = json!([field, field]);
        assert!(read_profile(&twice).unwrap_err().contains("twice"));
        let mut many = document();
        many["custom_fields"] = (0..=MAX_DEFINITIONS)
            .map(|i| {
                let mut f = field.clone();
                f["key"] = json!(format!("k{i}"));
                f
            })
            .collect();
        assert!(read_profile(&many).unwrap_err().contains("at most 500"));
    }

    #[test]
    fn a_definition_keeps_every_field_on_the_way_out_and_in() {
        let mut stored = existing(Kind::Choice, &["north"], false);
        stored.sort_order = 7;
        stored.options[0].labels = labels("North");
        let in_profile = ProfileCustomField::from(stored.clone());
        let text = serde_json::to_value(&in_profile).unwrap();
        assert!(text.get("id").is_none(), "{text}");
        let back: CustomFieldDefinitionInput =
            (&serde_json::from_value::<ProfileCustomField>(text).unwrap()).into();
        assert_eq!(back.key, stored.key);
        assert_eq!(back.kind, stored.kind);
        assert_eq!(back.labels, stored.labels);
        assert_eq!(back.options, stored.options);
        assert_eq!(back.sort_order, 7);
        assert!(!back.active);
    }

    #[test]
    fn a_profile_file_is_named_after_the_profile() {
        assert_eq!(file_name("Legacy 2027"), "Legacy-2027.import-profile.json");
        assert_eq!(file_name(" a/b\\c "), "a-b-c.import-profile.json");
        assert_eq!(file_name("../.."), "profile.import-profile.json");
        assert_eq!(file_name("été"), "t.import-profile.json");
    }
}
