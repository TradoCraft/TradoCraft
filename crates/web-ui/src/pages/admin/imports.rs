//! Administration, section "Import" (`imports.admin`): a new import in five numbered steps on one
//! page (file, what and where, columns, check, import) and the history of the runs. Mirrors
//! `app/lib/features/admin/imports/` (wizard state, mapping rules, job widgets and history).
//! Leaving the page stops the polling of a job; the job goes on and shows in the history.

use std::time::Duration;

use leptos::ev::SubmitEvent;
use leptos::prelude::*;
use tradocraft_api_client::custom_fields::{
    CustomFieldDefinition, CustomFieldEntity, CustomFieldKind,
};
use tradocraft_api_client::imports::{
    ColumnKind, ColumnPair, CreateJob, FilterOp, ImportColumn, ImportDescription, ImportFile,
    ImportJob, ImportMapping, ImportPreview, ListImportJobsParams, MappingInput, MatchOn,
    OnDuplicate, Otherwise, RowFilter, StoredError, Translate, TranslateEntry,
};
use uuid::Uuid;

use super::import_columns::{family_prefix_members, field_options, field_suggestions};
use super::import_new_fields::{focus_by_id, NewFieldDialog, NewFieldResult, NewFieldsDialog};
use super::import_transforms::{ColumnTransform, TransformDialog};
use super::{
    begin_file_read, bump, file_size, is_current, save_file, spawn_api, Feedback, FeedbackView,
    PickedFile,
};
use crate::pages::set_alive;
use crate::state::AppContext;

/// The server's upload limit (50 MiB).
const MAX_FILE_BYTES: usize = 50 * 1024 * 1024;
const TOO_LARGE: &str = "The file is larger than the limit of 50 MiB.";
/// How often a queued or running job of the wizard is asked for its progress.
const POLL: Duration = Duration::from_secs(2);
/// How often the history and a job's detail refresh while a job is queued or running.
const HISTORY_REFRESH: Duration = Duration::from_secs(3);
/// Runs per request of the history (the API allows at most 200).
const PAGE_SIZE: i64 = 50;

// ---------------------------------------------------------------------------------------------
// Pure rules of the column mapping step (mapping_logic.dart).

/// `header` without surrounding space and without what Salesforce appends to the names of
/// custom fields, relations and the parts of compound fields (`Colour__c`): the name to
/// recognize it by.
pub(crate) fn bare_name(header: &str) -> &str {
    let text = header.trim();
    ["__c", "__pc", "__r", "__pr", "__s"]
        .iter()
        .find_map(|suffix| {
            let at = text.len().checked_sub(suffix.len())?;
            let end = text.get(at..)?;
            (at > 0 && end.eq_ignore_ascii_case(suffix)).then(|| &text[..at])
        })
        .unwrap_or(text)
}

/// File column names are compared trimmed and case-insensitively, as the server does.
pub(crate) fn normalize_name(s: &str) -> String {
    s.trim().to_lowercase()
}

/// The saved mapping whose file columns all occur in `header`; the one covering most columns when
/// several do. None when none fits.
pub(crate) fn best_saved_mapping<'a>(
    header: &[String],
    saved: &'a [ImportMapping],
) -> Option<&'a ImportMapping> {
    let present: Vec<String> = header.iter().map(|h| normalize_name(h)).collect();
    let mut best: Option<&ImportMapping> = None;
    for m in saved {
        if m.columns.is_empty()
            || !m.columns.iter().all(|p| {
                p.column
                    .as_deref()
                    .is_none_or(|c| present.contains(&normalize_name(c)))
            })
        {
            continue;
        }
        if best.is_none_or(|b| m.columns.len() > b.columns.len()) {
            best = Some(m);
        }
    }
    best
}

/// The field of a per-language family (`name` for `name_fr`) that the file column `header` names:
/// the prefix, `_` and a two-letter code (the server checks the code against ISO 639-1).
pub(crate) fn family_field(column: &ImportColumn, header: &str) -> Option<String> {
    if !column.per_language {
        return None;
    }
    let h = normalize_name(header);
    let code = h.strip_prefix(&column.name)?.strip_prefix('_')?;
    (code.len() == 2 && code.chars().all(|c| c.is_ascii_lowercase())).then_some(h)
}

/// The members of the keyed family `column` (`attr_kw`, `attr_ip`, ...) with what a person
/// calls each and how a cell is written; none for another column.
pub(crate) fn keyed_members(
    entity: &ImportDescription,
    column: &ImportColumn,
) -> Vec<(String, String)> {
    if !column.per_key {
        return Vec::new();
    }
    entity
        .families
        .iter()
        .filter(|f| f.prefix == column.name)
        .flat_map(|f| f.members.iter())
        .map(|m| {
            (
                format!("{}_{}", column.name, m.key),
                format!("{} \u{2014} {}", m.label, m.hint),
            )
        })
        .collect()
}

/// The member of a keyed family that the file column `header` names: by its field name
/// (`attr_kw`), or by the key or the label alone (`kw`, `Power`), as a technical sheet has them.
pub(crate) fn keyed_field(entity: &ImportDescription, header: &str) -> Option<String> {
    let h = normalize_name(header);
    entity.columns.iter().filter(|c| c.per_key).find_map(|c| {
        entity
            .families
            .iter()
            .filter(|f| f.prefix == c.name)
            .flat_map(|f| f.members.iter())
            .find(|m| {
                h == format!("{}_{}", c.name, m.key) || h == m.key || h == normalize_name(&m.label)
            })
            .map(|m| format!("{}_{}", c.name, m.key))
    })
}

/// Whether `field` is a field of the entity: a column name or a member of a family.
fn is_field(entity: &ImportDescription, field: &str) -> bool {
    (entity.external_refs && EXTERNAL_REF_FIELDS.contains(&field))
        || entity
            .columns
            .iter()
            .any(|c| (!c.per_key && c.name == field) || family_field(c, field).is_some())
        || entity.columns.iter().any(|c| {
            keyed_members(entity, c)
                .iter()
                .any(|(name, _)| name == field)
        })
}

/// The prefix of the field of a custom field in an import file and a mapping (ADR 0118).
pub(crate) const CUSTOM_PREFIX: &str = "cf_";

/// The custom-field entity of an import entity, when it has custom fields.
/// The per-language family among `families` that `field` is a member of, and its language
/// (`name_fr` gives `("name", "fr")`).
fn language_member(families: &[String], field: &str) -> Option<(String, String)> {
    families.iter().find_map(|family| {
        let code = field.strip_prefix(family.as_str())?.strip_prefix('_')?;
        crate::i18n::is_language_code(code).then(|| (family.clone(), code.to_string()))
    })
}

pub(crate) fn custom_entity(entity: &ImportDescription) -> Option<CustomFieldEntity> {
    let name = entity.custom_fields.as_deref()?;
    CustomFieldEntity::ALL
        .into_iter()
        .find(|e| e.as_str() == name)
}

/// The entity with one column `cf_<key>` per active definition after its own columns, so the
/// rules above (is it a field, same-name pairing, the check) treat them as any other field.
pub(crate) fn with_custom_fields(
    mut entity: ImportDescription,
    defs: &[CustomFieldDefinition],
) -> ImportDescription {
    let mut active: Vec<&CustomFieldDefinition> = defs.iter().filter(|d| d.active).collect();
    active.sort_by(|a, b| (a.sort_order, &a.key).cmp(&(b.sort_order, &b.key)));
    for d in active {
        let name = format!("{CUSTOM_PREFIX}{}", d.key);
        if entity.columns.iter().any(|c| c.name == name) {
            continue;
        }
        entity.columns.push(ImportColumn {
            name,
            kind: match d.kind {
                CustomFieldKind::Number => ColumnKind::Decimal,
                CustomFieldKind::Boolean => ColumnKind::Boolean,
                CustomFieldKind::Date => ColumnKind::Date,
                CustomFieldKind::Text | CustomFieldKind::Choice => ColumnKind::Text,
            },
            required: false,
            per_language: false,
            per_key: false,
        });
    }
    entity
}

/// `(field, label)` of the active definitions, for the dropdowns: `cf_<key>` and the label in
/// the interface language.
pub(crate) fn custom_field_labels(
    defs: &[CustomFieldDefinition],
    lang: &str,
) -> Vec<(String, String)> {
    defs.iter()
        .filter(|d| d.active)
        .map(|d| {
            (
                format!("{CUSTOM_PREFIX}{}", d.key),
                crate::components::custom_fields_section::field_label(d, lang),
            )
        })
        .collect()
}

/// How a dropdown shows a custom field: `Service region (cf_service_region)`.
pub(crate) fn custom_option_label(field: &str, labels: &[(String, String)]) -> Option<String> {
    labels
        .iter()
        .find(|(f, _)| f == field)
        .map(|(f, l)| format!("{l} ({f})"))
}

/// The custom fields a saved mapping names that the entity does not offer (the definition was
/// removed or deactivated since): they are left out of the proposal, so say so.
pub(crate) fn unknown_custom_in_mapping(
    entity: &ImportDescription,
    m: &ImportMapping,
) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for p in &m.columns {
        if p.field.starts_with(CUSTOM_PREFIX)
            && !is_field(entity, &p.field)
            && !out.contains(&p.field)
        {
            out.push(p.field.clone());
        }
    }
    out
}

/// File columns paired with the field of the same name; a repeated header name is paired once.
/// A column left unpaired then takes the member of a per-language family it names by its parts
/// ([`family_prefix_members`]), when it names exactly one and no other column is paired with, or
/// names, that member.
pub(crate) fn same_name_fields(
    header: &[String],
    entity: &ImportDescription,
) -> Vec<Option<String>> {
    let field = |h: &str| {
        entity
            .columns
            .iter()
            .find(|c| !c.per_language && !c.per_key && normalize_name(&c.name) == normalize_name(h))
            .map(|c| c.name.clone())
            .or_else(|| entity.columns.iter().find_map(|c| family_field(c, h)))
            .or_else(|| keyed_field(entity, h))
            .or_else(|| {
                EXTERNAL_REF_FIELDS
                    .iter()
                    .find(|f| entity.external_refs && normalize_name(f) == normalize_name(h))
                    .map(|f| (*f).to_owned())
            })
    };
    let as_written: Vec<Option<String>> = header.iter().map(|h| field(h)).collect();
    // A header with a source suffix takes a field no other header is named exactly.
    let named: Vec<Option<String>> = header
        .iter()
        .zip(&as_written)
        .map(|(h, written)| {
            written.clone().or_else(|| {
                field(bare_name(h)).filter(|f| !as_written.iter().flatten().any(|w| w == f))
            })
        })
        .collect();
    let mut used: Vec<String> = Vec::new();
    let mut fields: Vec<Option<String>> = named
        .iter()
        .map(|field| {
            let field = field.clone()?;
            if used.contains(&field) {
                return None;
            }
            used.push(field.clone());
            Some(field)
        })
        .collect();
    // Members named by parts. Every unpaired column's claims count, also those of a column that
    // names two members; a column is paired only when it names one member, no other column names
    // it, and no column is paired with it.
    let claimed: Vec<Vec<String>> = header
        .iter()
        .zip(&named)
        .map(|(h, named)| {
            if named.is_some() {
                return Vec::new();
            }
            entity
                .columns
                .iter()
                .flat_map(|c| family_prefix_members(c, h))
                .collect()
        })
        .collect();
    for (i, members) in claimed.iter().enumerate() {
        if let [m] = members.as_slice()
            && claimed.iter().filter(|o| o.contains(m)).count() == 1
            && !used.contains(m)
        {
            fields[i] = Some(m.clone());
        }
    }
    fields
}

/// The pair a saved mapping gives to each file column in `header`; a column it does not name is
/// None, and so is a pair whose field the entity no longer has or that repeats the field of an
/// earlier column.
fn mapped_pairs<'a>(
    header: &[String],
    entity: &ImportDescription,
    m: &'a ImportMapping,
) -> Vec<Option<&'a ColumnPair>> {
    let mut by_column: Vec<(String, &ColumnPair)> = Vec::new();
    for p in &m.columns {
        let Some(column) = p.column.as_deref() else {
            continue; // a fixed value: not shown on this screen
        };
        if is_field(entity, &p.field) {
            let key = normalize_name(column);
            if !by_column.iter().any(|(k, _)| *k == key) {
                by_column.push((key, p));
            }
        }
    }
    let mut used: Vec<&str> = Vec::new();
    header
        .iter()
        .map(|h| {
            let key = normalize_name(h);
            let pair = by_column.iter().find(|(k, _)| *k == key).map(|(_, p)| *p)?;
            if used.contains(&pair.field.as_str()) {
                return None;
            }
            used.push(pair.field.as_str());
            Some(pair)
        })
        .collect()
}

/// The fields a saved mapping gives to the file columns in `header`; a column it does not name is
/// ignored, and so is a pair whose field the entity no longer has.
pub(crate) fn fields_from_mapping(
    header: &[String],
    entity: &ImportDescription,
    m: &ImportMapping,
) -> Vec<Option<String>> {
    mapped_pairs(header, entity, m)
        .into_iter()
        .map(|p| p.map(|p| p.field.clone()))
        .collect()
}

/// The changes to values (ADR 0119) a saved mapping gives to the file columns in `header`, in the
/// order of [`fields_from_mapping`]: a column that is ignored there has none.
pub(crate) fn transforms_from_mapping(
    header: &[String],
    entity: &ImportDescription,
    m: &ImportMapping,
) -> Vec<Option<ColumnTransform>> {
    mapped_pairs(header, entity, m)
        .into_iter()
        .map(|p| p.and_then(ColumnTransform::from_pair))
        .collect()
}

/// The first proposal: a fitting saved mapping, else pairing by name. Returns the fields and the
/// name of the saved mapping used.
pub(crate) fn propose_mapping(
    header: &[String],
    entity: &ImportDescription,
    saved: &[ImportMapping],
) -> (Vec<Option<String>>, Option<String>) {
    match best_saved_mapping(header, saved) {
        Some(m) => (fields_from_mapping(header, entity, m), Some(m.name.clone())),
        None => (same_name_fields(header, entity), None),
    }
}

/// The changes to values of the first proposal: those of the fitting saved mapping, none when the
/// columns are paired by name.
pub(crate) fn propose_transforms(
    header: &[String],
    entity: &ImportDescription,
    saved: &[ImportMapping],
) -> Vec<Option<ColumnTransform>> {
    match best_saved_mapping(header, saved) {
        Some(m) => transforms_from_mapping(header, entity, m),
        None => vec![None; header.len()],
    }
}

/// The fixed values of a saved mapping (pairs without a file column) whose fields the entity still
/// has. They can be used as-is or adjusted before running or saving the mapping.
pub(crate) fn fixed_from_mapping(entity: &ImportDescription, m: &ImportMapping) -> Vec<ColumnPair> {
    m.columns
        .iter()
        .filter(|p| p.column.is_none() && p.value.is_some() && is_field(entity, &p.field))
        .cloned()
        .collect()
}

// Getting past a refused value of a check without editing the file.

/// Most conditions the server takes.
const MAX_FILTERS: usize = 50;

fn same_text(a: &str, b: &str) -> bool {
    a.trim().to_lowercase() == b.trim().to_lowercase()
}

/// The condition that skips the rows holding the refused value of `error`; `None` when the
/// problem does not trace back to a cell.
/// Also `None` for a value that reads as yes or no: the server takes `1`, `yes` and `true` for
/// one another, so the condition would leave out rows that hold something else.
fn leave_row_filter(error: &StoredError) -> Option<RowFilter> {
    let value = error.value.clone()?;
    let aliases = ["true", "1", "yes", "false", "0", "no"];
    if aliases.iter().any(|a| same_text(a, &value)) {
        return None;
    }
    Some(RowFilter {
        column: error.file_column.clone()?,
        op: FilterOp::Equals,
        value: Some(value),
    })
}

/// Whether two translation keys are one, compared as the server does (`σ` and `ς` are).
fn same_key(a: &str, b: &str) -> bool {
    let fold = |s: &str| unicase::UniCase::new(s.trim()).to_folded_case();
    fold(a) == fold(b)
}

/// Whether `filters` already hold `wanted`.
fn has_filter(filters: &[RowFilter], wanted: &RowFilter) -> bool {
    filters.iter().any(|f| {
        f.op == wanted.op
            && same_text(&f.column, &wanted.column)
            && same_text(
                f.value.as_deref().unwrap_or(""),
                wanted.value.as_deref().unwrap_or(""),
            )
    })
}

/// Whether `field` may be left empty by a change of values: not a key, not required, and not part
/// of an external reference.
fn can_blank_field(entity: &ImportDescription, field: &str) -> bool {
    !field.starts_with("external_")
        && !entity.key_columns.iter().any(|k| k == field)
        && !entity.columns.iter().any(|c| c.name == field && c.required)
}

/// What reading `value` as empty does to a column: `None` when the column cannot do it,
/// `Some(None)` when it already does, else the new change.
fn blanked_change(
    change: Option<&ColumnTransform>,
    value: &str,
) -> Option<Option<ColumnTransform>> {
    let (mut values, otherwise) = match change {
        None => (Vec::new(), Otherwise::Keep),
        Some(ColumnTransform::Translate(t)) => (t.values.clone(), t.otherwise),
        Some(_) => return None,
    };
    if values
        .iter()
        .any(|e| e.to.is_empty() && same_key(&e.from, value))
    {
        return Some(None);
    }
    values.retain(|e| !same_key(&e.from, value));
    values.push(TranslateEntry {
        from: value.to_string(),
        to: String::new(),
    });
    let next = ColumnTransform::Translate(Translate { values, otherwise });
    super::import_transforms::clean(&next).ok()?;
    Some(Some(next))
}

/// The row filters, duplicate policy and match mode sent with a run and used in its signature.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct RowRules {
    pub filters: Vec<RowFilter>,
    pub on_duplicate: OnDuplicate,
    pub match_on: MatchOn,
}

/// The reserved field of the id a record had in another system (ADR 0103).
const EXTERNAL_ID_FIELD: &str = "external_id";
pub(crate) const EXTERNAL_REF_FIELDS: [&str; 2] = [EXTERNAL_ID_FIELD, "external_source"];

pub(crate) fn add_external_fields(columns: &mut Vec<ImportColumn>, enabled: bool) {
    if enabled {
        for field in EXTERNAL_REF_FIELDS {
            if !columns.iter().any(|column| column.name == field) {
                columns.push(ImportColumn {
                    name: field.into(),
                    kind: ColumnKind::Text,
                    required: false,
                    per_language: false,
                    per_key: false,
                });
            }
        }
    }
}

/// The rules of a saved mapping for a file with `header`: a condition on a column the file does
/// not have is left out (the server would refuse it).
pub(crate) fn rules_from_mapping(m: &ImportMapping, header: &[String]) -> RowRules {
    let present: Vec<String> = header.iter().map(|h| normalize_name(h)).collect();
    RowRules {
        filters: m
            .filters
            .iter()
            .filter(|f| present.contains(&normalize_name(&f.column)))
            .cloned()
            .collect(),
        on_duplicate: m.on_duplicate,
        match_on: m.match_on,
    }
}

/// The rules as a run sends them: matching on external ids only while `external_id` has a file
/// column or a fixed value (the server refuses it otherwise), on the key else.
pub(crate) fn rules_to_send(
    rules: &RowRules,
    fields: &[Option<String>],
    fixed: &[ColumnPair],
) -> RowRules {
    let has_external_id = fields.iter().flatten().any(|f| f == EXTERNAL_ID_FIELD)
        || fixed.iter().any(|p| p.field == EXTERNAL_ID_FIELD);
    RowRules {
        match_on: if rules.match_on == MatchOn::ExternalId && has_external_id {
            MatchOn::ExternalId
        } else {
            MatchOn::Key
        },
        ..rules.clone()
    }
}

const FILTER_OPERATIONS: [(FilterOp, &str, &str); 4] = [
    (FilterOp::Equals, "equals", "is"),
    (FilterOp::NotEquals, "not_equals", "is not"),
    (FilterOp::Empty, "empty", "is empty"),
    (FilterOp::NotEmpty, "not_empty", "is not empty"),
];

fn filter_text(filter: &RowFilter) -> String {
    let op = FILTER_OPERATIONS
        .iter()
        .find(|(op, _, _)| *op == filter.op)
        .map_or("", |(_, _, label)| label);
    match &filter.value {
        Some(value) if filter_takes_value(filter.op) => format!("{} {op} {value}", filter.column),
        _ => format!("{} {op}", filter.column),
    }
}

fn filter_takes_value(op: FilterOp) -> bool {
    matches!(op, FilterOp::Equals | FilterOp::NotEquals)
}

/// The rules for rows that are not the defaults, as a person reads them; None when all are.
pub(crate) fn rules_text(rules: &RowRules) -> Option<String> {
    let mut parts = Vec::new();
    if !rules.filters.is_empty() {
        let conditions: Vec<String> = rules.filters.iter().map(filter_text).collect();
        parts.push(format!(
            "rows are skipped where {}",
            conditions.join(" or ")
        ));
    }
    match rules.on_duplicate {
        OnDuplicate::Error => {}
        OnDuplicate::First => parts.push("of rows with the same key the first is used".into()),
        OnDuplicate::Last => parts.push("of rows with the same key the last is used".into()),
    }
    if rules.match_on == MatchOn::ExternalId {
        parts.push("rows are matched on their external id".into());
    }
    (!parts.is_empty()).then(|| format!("Row rules: {}.", parts.join("; ")))
}

/// What is wrong with, or missing from, a mapping.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct MappingCheck {
    /// Key columns without a file column or fixed value.
    pub missing_keys: Vec<String>,
    /// Fields chosen for more than one file column.
    pub duplicates: Vec<String>,
    pub incomplete_reference: bool,
    /// Fields without a file column.
    pub unmapped: Vec<String>,
    /// Fields without a file column that a new record needs.
    pub unmapped_required: Vec<String>,
    /// Additional fields (`cf_<key>`) chosen that the entity does not offer.
    pub unknown_custom: Vec<String>,
}

impl MappingCheck {
    pub fn blocked(&self) -> bool {
        self.incomplete_reference
            || !self.missing_keys.is_empty()
            || !self.duplicates.is_empty()
            || !self.unknown_custom.is_empty()
    }
}

/// Checks the fields chosen for the file columns together with the `fixed` values. `match_on` is
/// how the run is sent ([`rules_to_send`]): an entity that allows rows without a key
/// (`key_optional_with_external_id`) needs none while rows are matched on their external id.
pub(crate) fn check_mapping(
    fields: &[Option<String>],
    fixed: &[ColumnPair],
    entity: &ImportDescription,
    match_on: MatchOn,
) -> MappingCheck {
    let by_reference = entity.key_optional_with_external_id && match_on == MatchOn::ExternalId;
    let mut seen: Vec<&str> = Vec::new();
    let mut dup: Vec<String> = Vec::new();
    for f in fields
        .iter()
        .flatten()
        .chain(fixed.iter().map(|p| &p.field))
    {
        if seen.contains(&f.as_str()) {
            if !dup.contains(f) {
                dup.push(f.clone());
            }
        } else {
            seen.push(f);
        }
    }
    MappingCheck {
        // A legacy description names only `key_column`.
        missing_keys: if entity.key_columns.is_empty() {
            std::slice::from_ref(&entity.key_column)
        } else {
            entity.key_columns.as_slice()
        }
        .iter()
        .filter(|k| !by_reference && !seen.contains(&k.as_str()))
        .cloned()
        .collect(),
        duplicates: dup,
        incomplete_reference: entity.external_refs
            && seen.contains(&EXTERNAL_ID_FIELD) != seen.contains(&"external_source"),
        unknown_custom: seen
            .iter()
            .filter(|f| f.starts_with(CUSTOM_PREFIX) && !is_field(entity, f))
            .map(|f| f.to_string())
            .collect(),
        unmapped: entity
            .columns
            .iter()
            .filter(|c| !c.per_language && !c.per_key && !seen.contains(&c.name.as_str()))
            .map(|c| c.name.clone())
            .collect(),
        unmapped_required: entity
            .columns
            .iter()
            .filter(|c| {
                c.required
                    && !(by_reference && c.name == entity.key_column)
                    && !seen.contains(&c.name.as_str())
            })
            .map(|c| c.name.clone())
            .collect(),
    }
}

/// The pairs of the mapped file columns: each carries the change to values of its column. A
/// column without a field has none (its changes are dropped when it is set to Ignore).
pub(crate) fn column_pairs(
    header: &[String],
    fields: &[Option<String>],
    transforms: &[Option<ColumnTransform>],
) -> Vec<ColumnPair> {
    header
        .iter()
        .zip(fields)
        .enumerate()
        .filter_map(|(i, (h, f))| {
            let f = f.as_ref()?;
            let transform = transforms.get(i).and_then(Option::as_ref);
            Some(ColumnTransform::pair(transform, h.clone(), f.clone()))
        })
        .collect()
}

/// The pairs to send with a job: none when every file column is the field of the same name,
/// nothing is ignored and no values are changed (the strict header of the server is exact too);
/// the non-ignored pairs otherwise, followed by the `fixed` values.
pub(crate) fn columns_to_send(
    header: &[String],
    fields: &[Option<String>],
    transforms: &[Option<ColumnTransform>],
    fixed: &[ColumnPair],
) -> Option<Vec<ColumnPair>> {
    let identity = fixed.is_empty()
        && transforms.iter().all(Option::is_none)
        && header
            .iter()
            .zip(fields)
            .all(|(h, f)| f.as_deref() == Some(h.as_str()));
    if identity {
        return None;
    }
    Some(
        column_pairs(header, fields, transforms)
            .into_iter()
            .chain(fixed.iter().cloned())
            .collect(),
    )
}

/// Identifies what a check was run for; Import is possible only when it equals the current one.
pub(crate) fn run_signature(
    file_id: Uuid,
    entity: &str,
    sheet: Option<&str>,
    columns: Option<&[ColumnPair]>,
    rules: &RowRules,
    skip_unmatched_products: bool,
) -> String {
    let cols = columns.map(|c| {
        c.iter()
            .map(|p| {
                serde_json::json!([
                    p.column,
                    p.value,
                    p.field,
                    p.translate,
                    p.date_format,
                    p.lookup
                ])
            })
            .collect::<Vec<_>>()
    });
    let filters: Vec<_> = rules
        .filters
        .iter()
        .map(|f| serde_json::json!([normalize_name(&f.column), f.op, f.value]))
        .collect();
    serde_json::json!([
        file_id,
        entity,
        sheet,
        cols,
        filters,
        rules.on_duplicate,
        rules.match_on,
        skip_unmatched_products
    ])
    .to_string()
}

// ---------------------------------------------------------------------------------------------
// Labels (job_widgets.dart, imports_api.dart).

pub(crate) fn entity_label(key: &str) -> &str {
    match key {
        "customers" => "Customers",
        "contacts" => "Contacts",
        "suppliers" => "Suppliers",
        "products" => "Products",
        "stock_opening_balances" => "Stock opening balances",
        "lot_opening_balances" => "Lot-tracked opening balances",
        "serial_opening_balances" => "Serial-tracked opening balances",
        "open_sales_orders" => "Open sales orders",
        "open_quotations" => "Open quotations",
        "open_helpdesk_tickets" => "Open Helpdesk tickets",
        "budget_lines" => "Budget lines",
        other => other,
    }
}

fn format_name(format: &str) -> &str {
    match format {
        "csv" => "CSV",
        "xlsx" => "Excel (XLSX)",
        "ods" => "OpenDocument (ODS)",
        other => other,
    }
}

/// The label of a job's status; "done with N errors" is told apart from a clean "done".
pub(crate) fn job_status_label(j: &ImportJob) -> String {
    match j.status.as_str() {
        "queued" => "Queued".into(),
        "running" => "Running".into(),
        "done" if j.error_count == 1 => "Done with 1 error".into(),
        "done" if j.error_count > 0 => format!("Done with {} errors", j.error_count),
        "done" => "Done".into(),
        "failed" => "Failed".into(),
        "cancelled" => "Cancelled".into(),
        other => other.into(),
    }
}

fn status_badge(j: &ImportJob) -> &'static str {
    match j.status.as_str() {
        "done" if j.error_count > 0 => "tc-badge tc-badge-warning",
        "done" => "tc-badge tc-badge-success",
        "failed" => "tc-badge tc-badge-error",
        "running" => "tc-badge tc-badge-primary",
        _ => "tc-badge",
    }
}

fn phase_label(j: &ImportJob) -> String {
    match j.phase.as_deref() {
        Some("reading") => "Reading the file".into(),
        Some("validating") => "Validating the rows".into(),
        Some("writing") => "Writing the records".into(),
        _ => job_status_label(j),
    }
}

fn rows_text(n: u64) -> String {
    if n == 1 {
        "1 data row".into()
    } else {
        format!("{n} data rows")
    }
}

fn problems_text(n: i32) -> String {
    if n == 1 {
        "1 problem found. Nothing has been imported.".into()
    } else {
        format!("{n} problems found. Nothing has been imported.")
    }
}

#[cfg(target_arch = "wasm32")]
fn format_when(t: chrono::DateTime<chrono::Utc>) -> String {
    let d = js_sys::Date::new(&wasm_bindgen::JsValue::from_f64(t.timestamp_millis() as f64));
    format!(
        "{:02}/{:02}/{:04} {:02}:{:02}",
        d.get_date(),
        d.get_month() + 1,
        d.get_full_year(),
        d.get_hours(),
        d.get_minutes()
    )
}

#[cfg(not(target_arch = "wasm32"))]
fn format_when(t: chrono::DateTime<chrono::Utc>) -> String {
    t.timestamp().to_string()
}

// ---------------------------------------------------------------------------------------------
// The wizard state (import_wizard.dart).

/// One run (the check or the import): the job as last seen, whether the request is under way and
/// what it was run for.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct RunState {
    job: Option<ImportJob>,
    starting: bool,
    error: Option<String>,
    signature: Option<String>,
    /// What the run's errors are about, see `Wizard::targets`.
    targets: Option<String>,
}

/// Every signal of the import screen; all fields are `Copy`.
#[derive(Clone, Copy)]
struct Wizard {
    ctx: AppContext,
    fb: Feedback,
    file: RwSignal<Option<ImportFile>>,
    uploading: RwSignal<bool>,
    upload_error: RwSignal<Option<String>>,
    entities: RwSignal<Option<Result<Vec<ImportDescription>, String>>>,
    lookup_entities: RwSignal<Option<Result<Vec<ImportDescription>, String>>>,
    entity: RwSignal<Option<ImportDescription>>,
    /// `(cf_<key>, label)` of the active custom fields of the chosen entity.
    custom_labels: RwSignal<Vec<(String, String)>>,
    /// The keys of every definition of the chosen entity, inactive ones included: a new
    /// definition needs another key.
    custom_keys: RwSignal<Vec<String>>,
    /// Additional fields a saved mapping names that no longer exist, left out of the proposal.
    missing_custom: RwSignal<Vec<String>>,
    sheet: RwSignal<Option<String>>,
    preview: RwSignal<Option<ImportPreview>>,
    preview_loading: RwSignal<bool>,
    preview_error: RwSignal<Option<String>>,
    saved: RwSignal<Vec<ImportMapping>>,
    saved_error: RwSignal<Option<String>>,
    fields: RwSignal<Vec<Option<String>>>,
    /// The change to the values of each file column (ADR 0119), parallel to `fields`; a column
    /// that is ignored has none.
    transforms: RwSignal<Vec<Option<ColumnTransform>>>,
    /// Fields supplied with a fixed value instead of a file column.
    fixed: RwSignal<Vec<ColumnPair>>,
    rules: RwSignal<RowRules>,
    skip_unmatched_products: RwSignal<bool>,
    filters_edited: StoredValue<bool>,
    duplicates_edited: StoredValue<bool>,
    match_edited: StoredValue<bool>,
    proposed_from: RwSignal<Option<String>>,
    proposed_fields: StoredValue<Option<Vec<Option<String>>>>,
    dry: RwSignal<RunState>,
    apply: RwSignal<RunState>,
    /// One generation per run slot (check, import): a response is accepted only while its
    /// generation is current and the slot still holds the job it asked about.
    gen_dry: StoredValue<u64>,
    gen_apply: StoredValue<u64>,
    preview_seq: StoredValue<u64>,
    entity_seq: StoredValue<u64>,
    /// The newest load of the additional-field definitions of the chosen entity. Unlike
    /// `entity_seq` a file reset leaves it alone, so definitions still wanted are kept.
    defs_seq: StoredValue<u64>,
    /// Why the definitions of the chosen entity could not be loaded; the mapping waits for a retry.
    defs_error: RwSignal<Option<String>>,
    /// The definitions and the saved mappings of the chosen entity are known: only then is a
    /// mapping proposed, and only then may it be checked or run (it could lack the additional
    /// fields and the rules of a saved mapping otherwise).
    defs_ready: RwSignal<bool>,
    /// The interface language, captured while the screen is built (a response handler has no
    /// reactive owner to find it from); `None` outside the app shell.
    language: Option<RwSignal<String>>,
    /// The newest saved-mappings request.
    saved_seq: StoredValue<u64>,
    /// Counts the saves and deletes of a mapping of the chosen entity that succeeded: a list read
    /// while one of them finished may predate it, so it is read again.
    saved_changes: StoredValue<u64>,
    /// The newest file choice: a slower read or upload of an earlier choice is ignored.
    upload_seq: StoredValue<u64>,
}

impl Wizard {
    fn new(ctx: AppContext, fb: Feedback) -> Self {
        Self {
            ctx,
            fb,
            file: RwSignal::new(None),
            uploading: RwSignal::new(false),
            upload_error: RwSignal::new(None),
            entities: RwSignal::new(None),
            lookup_entities: RwSignal::new(None),
            entity: RwSignal::new(None),
            custom_labels: RwSignal::new(Vec::new()),
            custom_keys: RwSignal::new(Vec::new()),
            missing_custom: RwSignal::new(Vec::new()),
            sheet: RwSignal::new(None),
            preview: RwSignal::new(None),
            preview_loading: RwSignal::new(false),
            preview_error: RwSignal::new(None),
            saved: RwSignal::new(Vec::new()),
            saved_error: RwSignal::new(None),
            fields: RwSignal::new(Vec::new()),
            transforms: RwSignal::new(Vec::new()),
            fixed: RwSignal::new(Vec::new()),
            rules: RwSignal::new(RowRules::default()),
            skip_unmatched_products: RwSignal::new(false),
            filters_edited: StoredValue::new(false),
            duplicates_edited: StoredValue::new(false),
            match_edited: StoredValue::new(false),
            proposed_from: RwSignal::new(None),
            proposed_fields: StoredValue::new(None),
            dry: RwSignal::new(RunState::default()),
            apply: RwSignal::new(RunState::default()),
            gen_dry: StoredValue::new(0),
            gen_apply: StoredValue::new(0),
            preview_seq: StoredValue::new(0),
            entity_seq: StoredValue::new(0),
            defs_seq: StoredValue::new(0),
            defs_error: RwSignal::new(None),
            defs_ready: RwSignal::new(false),
            language: crate::i18n::I18n::current().map(|i| i.language),
            saved_seq: StoredValue::new(0),
            saved_changes: StoredValue::new(0),
            upload_seq: StoredValue::new(0),
        }
    }

    fn slot(self, dry: bool) -> RwSignal<RunState> {
        if dry {
            self.dry
        } else {
            self.apply
        }
    }

    fn generation(self, dry: bool) -> StoredValue<u64> {
        if dry {
            self.gen_dry
        } else {
            self.gen_apply
        }
    }

    /// Drops every response still on its way for the slot (and stops its polling).
    fn restart(self, dry: bool) -> u64 {
        bump(self.generation(dry))
    }

    fn restart_all(self) {
        self.restart(true);
        self.restart(false);
    }

    /// A response for job `id` asked for in generation `generation` still belongs to the slot (and the
    /// page is still there).
    fn owns(self, dry: bool, generation: u64, id: Uuid) -> bool {
        self.generation(dry).try_get_value() == Some(generation)
            && self
                .slot(dry)
                .try_with_untracked(|r| r.job.as_ref().map(|j| j.id) == Some(id))
                .unwrap_or(false)
    }

    fn header(self) -> Vec<String> {
        self.preview
            .with(|p| p.as_ref().map(|p| p.columns.clone()).unwrap_or_default())
    }

    fn mappable(self) -> bool {
        self.file.with(Option::is_some)
            && self.entity.with(Option::is_some)
            && self.preview.with(|p| {
                p.as_ref()
                    .is_some_and(|p| self.fields.with(|f| f.len() == p.columns.len()))
            })
    }

    fn check(self) -> Option<MappingCheck> {
        if !self.mappable() {
            return None;
        }
        self.entity.with(|e| {
            e.as_ref().map(|e| {
                self.fields.with(|f| {
                    self.fixed.with(|x| {
                        let match_on = self.rules.with(|r| rules_to_send(r, f, x)).match_on;
                        check_mapping(f, x, e, match_on)
                    })
                })
            })
        })
    }

    fn mapping_ok(self) -> bool {
        self.defs_ready.get() && self.check().is_some_and(|c| !c.blocked())
    }

    fn columns(self) -> Option<Vec<ColumnPair>> {
        let header = self.header();
        self.fields.with(|f| {
            self.transforms
                .with(|t| self.fixed.with(|x| columns_to_send(&header, f, t, x)))
        })
    }

    /// The rules for rows a run started now sends.
    fn sent_rules(self) -> RowRules {
        self.rules.with(|r| {
            self.fields
                .with(|f| self.fixed.with(|x| rules_to_send(r, f, x)))
        })
    }

    /// What a run started now would be for.
    fn signature(self) -> Option<String> {
        if !self.mappable() {
            return None;
        }
        let file = self.file.with(|f| f.as_ref().map(|f| f.id))?;
        let entity = self.entity.with(|e| e.as_ref().map(|e| e.key.clone()))?;
        let cols = self.columns();
        Some(run_signature(
            file,
            &entity,
            self.sheet.get().as_deref(),
            cols.as_deref(),
            &self.sent_rules(),
            self.skip_unmatched_products.get(),
        ))
    }

    /// The file and the field each of its columns feeds: what the buttons on a check's errors
    /// act on. Rules added since the check leave it as it is.
    fn targets(self) -> String {
        format!(
            "{:?}",
            (
                self.file.with(|f| f.as_ref().map(|f| f.id)),
                self.entity.with(|e| e.as_ref().map(|e| e.key.clone())),
                self.sheet.get(),
                self.fields.get(),
            )
        )
    }

    /// The last check was run for the columns mapped as they are now.
    fn errors_apply(self) -> bool {
        self.dry
            .with(|r| r.targets.as_ref() == Some(&self.targets()))
    }

    /// The check ended `done` without errors for exactly what is chosen now.
    fn checked_clean(self) -> bool {
        self.mapping_ok()
            && self.dry.with(|r| {
                r.job
                    .as_ref()
                    .is_some_and(|j| j.status == "done" && j.error_count == 0)
                    && r.signature == self.signature()
            })
    }

    /// A check exists but was run for other settings.
    fn check_outdated(self) -> bool {
        self.dry
            .with(|r| r.job.is_some() && r.signature != self.signature())
    }

    /// The entities a lookup can name (those the person may read).
    fn load_lookup_entities(self) {
        spawn_api(
            self.ctx,
            |c| async move { c.list_lookup_entities().await },
            move |res| {
                set_alive(
                    self.lookup_entities,
                    Some(res.map_err(|e| e.user_message())),
                );
            },
        );
    }

    fn load_entities(self) {
        self.entities.set(None);
        self.load_lookup_entities();
        spawn_api(
            self.ctx,
            |c| async move { c.list_import_entities().await },
            move |res| {
                set_alive(self.entities, Some(res.map_err(|e| e.user_message())));
            },
        );
    }

    /// Back to the first step; the chosen entity and its saved mappings stay.
    fn reset(self) {
        self.restart_all();
        bump(self.preview_seq);
        bump(self.entity_seq);
        self.proposed_fields.set_value(None);
        self.file.set(None);
        self.uploading.set(false);
        self.upload_error.set(None);
        self.sheet.set(None);
        self.preview.set(None);
        self.preview_loading.set(false);
        self.preview_error.set(None);
        self.fields.set(Vec::new());
        self.transforms.set(Vec::new());
        self.fixed.set(Vec::new());
        self.rules.set(RowRules::default());
        self.skip_unmatched_products.set(false);
        self.filters_edited.set_value(false);
        self.duplicates_edited.set_value(false);
        self.match_edited.set_value(false);
        self.proposed_from.set(None);
        self.dry.set(RunState::default());
        self.apply.set(RunState::default());
    }

    /// Uploads the file of the choice `generation` (from [`Self::upload_seq`]), unless a newer file was
    /// chosen meanwhile.
    fn upload(self, picked: PickedFile, generation: u64) {
        if !is_current(self.upload_seq, generation) {
            return;
        }
        if picked.bytes.is_empty() {
            self.upload_error.set(Some("The file is empty.".into()));
            return;
        }
        self.reset();
        self.uploading.set(true);
        let name = picked.name;
        let bytes = picked.bytes;
        spawn_api(
            self.ctx,
            move |c| async move { c.upload_import_file(&name, bytes).await },
            move |res| {
                if !is_current(self.upload_seq, generation) || !set_alive(self.uploading, false) {
                    return;
                }
                match res {
                    Ok(file) => {
                        self.sheet.set(file.sheets.first().cloned());
                        self.file.set(Some(file));
                        self.load_preview();
                    }
                    Err(err) if err.status() == Some(413) => {
                        self.upload_error.set(Some(TOO_LARGE.into()));
                    }
                    Err(err) => self.upload_error.set(Some(err.user_message())),
                }
            },
        );
    }

    fn load_preview(self) {
        let Some(file_id) = self.file.with_untracked(|f| f.as_ref().map(|f| f.id)) else {
            return;
        };
        let seq = bump(self.preview_seq);
        self.preview.set(None);
        self.preview_loading.set(true);
        self.preview_error.set(None);
        self.fields.set(Vec::new());
        self.transforms.set(Vec::new());
        let sheet = self.sheet.get_untracked();
        spawn_api(
            self.ctx,
            move |c| async move { c.preview_import_file(file_id, sheet.as_deref()).await },
            move |res| {
                if self.preview_seq.try_get_value() != Some(seq) {
                    return;
                }
                self.preview_loading.set(false);
                match res {
                    Ok(p) => {
                        self.preview.set(Some(p));
                        // Until the definitions are known the proposal waits (see `load_definitions`).
                        if self.defs_ready.get_untracked() {
                            self.propose();
                        }
                    }
                    Err(err) => self.preview_error.set(Some(err.user_message())),
                }
            },
        );
    }

    /// The person changed the columns or their fixed values since the last proposal.
    fn edited(self) -> bool {
        let f = self.fields.get_untracked();
        if f.is_empty() {
            return false;
        }
        self.proposed_fields.with_value(|p| p.as_ref() != Some(&f))
    }

    fn propose(self) {
        let (Some(e), Some(p)) = (self.entity.get_untracked(), self.preview.get_untracked()) else {
            return;
        };
        let (fields, transforms, fixed, rules, from) = self.saved.with_untracked(|s| {
            let (fields, from) = propose_mapping(&p.columns, &e, s);
            let transforms = propose_transforms(&p.columns, &e, s);
            let best = best_saved_mapping(&p.columns, s);
            let fixed = best.map(|m| fixed_from_mapping(&e, m)).unwrap_or_default();
            // Without a fitting mapping the defaults apply, not the rules of an earlier sheet.
            let rules = best
                .map(|m| rules_from_mapping(m, &p.columns))
                .unwrap_or_default();
            (fields, transforms, fixed, rules, from)
        });
        let missing = self.saved.with_untracked(|s| {
            best_saved_mapping(&p.columns, s)
                .map(|m| unknown_custom_in_mapping(&e, m))
                .unwrap_or_default()
        });
        self.missing_custom.set(missing);
        self.proposed_fields.set_value(Some(fields.clone()));
        self.fields.set(fields);
        self.transforms.set(transforms);
        self.fixed.set(fixed);
        self.rules.set(rules);
        self.filters_edited.set_value(false);
        self.duplicates_edited.set_value(false);
        self.match_edited.set_value(false);
        self.proposed_from.set(from);
    }

    fn select_entity(self, key: &str) {
        let Some(e) = self.entities.with_untracked(|l| {
            l.as_ref()
                .and_then(|r| r.as_ref().ok())
                .and_then(|l| l.iter().find(|e| e.key == key).cloned())
        }) else {
            return;
        };
        if self
            .entity
            .with_untracked(|cur| cur.as_ref().map(|c| c.key.clone()))
            == Some(e.key.clone())
        {
            return;
        }
        bump(self.entity_seq);
        self.restart_all();
        self.proposed_fields.set_value(None);
        self.entity.set(Some(e));
        self.custom_labels.set(Vec::new());
        self.custom_keys.set(Vec::new());
        self.missing_custom.set(Vec::new());
        self.saved.set(Vec::new());
        self.saved_error.set(None);
        self.defs_error.set(None);
        self.fields.set(Vec::new());
        self.transforms.set(Vec::new());
        self.fixed.set(Vec::new());
        self.rules.set(RowRules::default());
        self.skip_unmatched_products.set(false);
        self.filters_edited.set_value(false);
        self.duplicates_edited.set_value(false);
        self.match_edited.set_value(false);
        self.proposed_from.set(None);
        self.dry.set(RunState::default());
        self.apply.set(RunState::default());
        self.load_definitions();
    }

    /// Loads the additional fields of the company for the chosen entity, joins them to its fields
    /// and only then proposes a mapping, so a saved mapping or a header naming `cf_<key>` is
    /// recognised. When the request fails the error is shown with a retry: proposing without the
    /// definitions would mark every `cf_` target of a saved mapping as removed.
    fn load_definitions(self) {
        let custom = self
            .entity
            .with_untracked(|e| e.as_ref().and_then(custom_entity));
        let seq = bump(self.defs_seq);
        self.defs_error.set(None);
        self.defs_ready.set(false);
        let proceed = move |w: Wizard| {
            let entity_seq = w.entity_seq.get_value();
            w.refresh_saved(move |w| {
                // Another entity was chosen meanwhile.
                if w.defs_seq.try_get_value() != Some(seq) {
                    return;
                }
                w.defs_ready.set(true);
                // A preview that arrived meanwhile waited for this; otherwise the proposal stays
                // when the person already changed the columns or chose another file.
                if w.fields.with_untracked(Vec::is_empty)
                    || (w.entity_seq.try_get_value() == Some(entity_seq) && !w.edited())
                {
                    w.propose();
                }
            });
        };
        let Some(custom) = custom else {
            proceed(self);
            return;
        };
        spawn_api(
            self.ctx,
            move |c| async move { c.list_custom_field_definitions(Some(custom)).await },
            move |res| {
                if self.defs_seq.try_get_value() != Some(seq) {
                    return;
                }
                match res {
                    Ok(defs) => {
                        let lang = self
                            .language
                            .and_then(|l| l.try_get_untracked())
                            .unwrap_or_else(|| "en".to_string());
                        set_alive(self.custom_labels, custom_field_labels(&defs, &lang));
                        set_alive(
                            self.custom_keys,
                            defs.iter().map(|d| d.key.clone()).collect(),
                        );
                        self.entity.update(|e| {
                            if let Some(cur) = e.take() {
                                *e = Some(with_custom_fields(cur, &defs));
                            }
                        });
                        proceed(self);
                    }
                    Err(err) => {
                        set_alive(self.defs_error, Some(err.user_message()));
                    }
                }
            },
        );
    }

    fn select_sheet(self, sheet: String) {
        if self.sheet.get_untracked().as_deref() == Some(sheet.as_str()) {
            return;
        }
        self.restart_all();
        self.sheet.set(Some(sheet));
        self.dry.set(RunState::default());
        self.apply.set(RunState::default());
        self.load_preview();
    }

    /// Reloads the saved mappings of the chosen entity, then calls `then`. When a save or a delete
    /// of one of them finished while the list was read, the list may predate it: it is read again
    /// before `then` runs.
    fn refresh_saved(self, then: impl FnOnce(Wizard) + 'static) {
        let Some(key) = self
            .entity
            .with_untracked(|e| e.as_ref().map(|e| e.key.clone()))
        else {
            return;
        };
        self.saved_error.set(None);
        let key_check = key.clone();
        let generation = bump(self.saved_seq);
        let changes = self.saved_changes.get_value();
        spawn_api(
            self.ctx,
            move |c| async move { c.list_import_mappings(&key).await },
            move |res| {
                // A newer request (another entity, a save or a delete) answers instead.
                if !is_current(self.saved_seq, generation) {
                    return;
                }
                let current = self
                    .entity
                    .try_with_untracked(|e| e.as_ref().map(|e| e.key.clone()));
                if current != Some(Some(key_check)) {
                    return;
                }
                if self.saved_changes.try_get_value() != Some(changes) {
                    self.refresh_saved(then);
                    return;
                }
                match res {
                    Ok(list) => self.saved.set(list),
                    Err(err) => self.saved_error.set(Some(err.user_message())),
                }
                then(self);
            },
        );
    }

    /// Takes the columns of a saved mapping that the file has; the others are ignored.
    fn use_mapping(self, m: &ImportMapping) {
        let (Some(e), Some(p)) = (self.entity.get_untracked(), self.preview.get_untracked()) else {
            return;
        };
        // Without the definitions every additional-field target would count as removed.
        if !self.defs_ready.get_untracked() {
            return;
        }
        self.missing_custom.set(unknown_custom_in_mapping(&e, m));
        self.fields.set(fields_from_mapping(&p.columns, &e, m));
        self.transforms
            .set(transforms_from_mapping(&p.columns, &e, m));
        self.fixed.set(fixed_from_mapping(&e, m));
        self.rules.set(rules_from_mapping(m, &p.columns));
        self.filters_edited.set_value(false);
        self.duplicates_edited.set_value(false);
        self.match_edited.set_value(false);
        self.proposed_from.set(Some(m.name.clone()));
    }

    /// A definition created from file column `index` (ADR 0118): it joins the fields of the
    /// entity without reloading the definitions (what was edited stays), and the column takes its
    /// field, with the date pattern its values are written in when they are not `YYYY-MM-DD`.
    /// Nothing happens to the columns when another entity or file was chosen meanwhile. Whether
    /// the column was paired with the field.
    fn add_custom_field(self, entity: &str, created: NewFieldResult) -> bool {
        if self
            .entity
            .with_untracked(|e| e.as_ref().map(|e| e.key.as_str() != entity))
            .unwrap_or(true)
        {
            return false;
        }
        let def = created.definition;
        let lang = self
            .language
            .and_then(|l| l.try_get_untracked())
            .unwrap_or_else(|| "en".to_string());
        self.custom_keys.update(|k| {
            if !k.contains(&def.key) {
                k.push(def.key.clone());
            }
        });
        if !def.active {
            return false;
        }
        self.custom_labels.update(|labels| {
            for label in custom_field_labels(std::slice::from_ref(&def), &lang) {
                if !labels.iter().any(|(f, _)| *f == label.0) {
                    labels.push(label);
                }
            }
        });
        self.entity.update(|e| {
            if let Some(cur) = e.take() {
                *e = Some(with_custom_fields(cur, std::slice::from_ref(&def)));
            }
        });
        let field = format!("{CUSTOM_PREFIX}{}", def.key);
        let still_free = self.header().get(created.index) == Some(&created.column)
            && self
                .fields
                .with_untracked(|f| f.get(created.index).is_some_and(Option::is_none));
        if !still_free {
            return false;
        }
        self.set_field(created.index, Some(field));
        if let Some(pattern) = created.date_format {
            self.set_transform(created.index, Some(ColumnTransform::Date(pattern)));
        }
        true
    }

    /// A definition created here was deleted again: it leaves the fields of the entity, and the
    /// columns that had it are ignored.
    fn remove_custom_field(self, key: &str) {
        let name = format!("{CUSTOM_PREFIX}{key}");
        let paired: Vec<usize> = self.fields.with_untracked(|f| {
            (0..f.len())
                .filter(|i| f[*i].as_deref() == Some(name.as_str()))
                .collect()
        });
        for i in paired {
            self.set_field(i, None);
        }
        self.custom_keys.update(|k| k.retain(|k| k != key));
        self.custom_labels.update(|l| l.retain(|(f, _)| *f != name));
        self.entity.update(|e| {
            if let Some(e) = e {
                e.columns.retain(|c| c.name != name);
            }
        });
    }

    /// Chooses the field of a file column. The change to its values stays with the file column
    /// when the field changes; Ignore drops it (and says so).
    fn set_field(self, index: usize, field: Option<String>) {
        let ignored = field.is_none();
        self.fields.update(|f| {
            if let Some(slot) = f.get_mut(index) {
                *slot = field;
            }
        });
        if ignored
            && self
                .transforms
                .with_untracked(|t| t.get(index).is_some_and(Option::is_some))
        {
            self.set_transform(index, None);
            let column = self.header().get(index).cloned().unwrap_or_default();
            self.fb.ok(format!(
                "{} {column}",
                crate::i18n::tr(
                    "imports.transform.dropped",
                    "The changes to values were removed because this column is now ignored:"
                )
            ));
        }
        self.proposed_from.set(None);
    }

    /// Sets (or clears) the change to the values of a file column. A check made before no longer
    /// matches (the run signature carries the pairs).
    fn set_transform(self, index: usize, transform: Option<ColumnTransform>) {
        self.transforms.update(|t| {
            if t.len() <= index {
                t.resize(index + 1, None);
            }
            t[index] = transform;
        });
        self.proposed_fields.set_value(None);
        self.proposed_from.set(None);
    }

    fn set_fixed(self, field: &str, value: Option<&str>) {
        self.fixed.update(|fixed| {
            let index = fixed.iter().position(|p| p.field == field);
            let pair = value.map(|value| ColumnPair::value(value, field));
            match (index, pair) {
                (Some(index), Some(pair)) => fixed[index] = pair,
                (None, Some(pair)) => fixed.push(pair),
                (Some(index), None) => {
                    fixed.remove(index);
                }
                (None, None) => {}
            }
        });
        // A late saved-mapping response must not replace a value entered for this file.
        self.proposed_fields.set_value(None);
        self.proposed_from.set(None);
    }

    fn edit_filters(self, edit: impl FnOnce(&mut Vec<RowFilter>)) {
        self.rules.update(|rules| edit(&mut rules.filters));
        self.filters_edited.set_value(true);
        self.proposed_from.set(None);
        self.proposed_fields.set_value(None);
    }

    /// The file column of `error` and its change with the refused value read as empty.
    fn blanked(self, error: &StoredError) -> Option<(usize, Option<ColumnTransform>)> {
        let column = error.file_column.as_deref()?;
        let value = error.value.as_deref()?;
        let index = self.header().iter().position(|h| same_text(h, column))?;
        let field = self.fields.with(|f| f.get(index).cloned().flatten())?;
        self.entity.with(|e| {
            e.as_ref()
                .filter(|e| can_blank_field(e, &field))
                .map(|_| ())
        })?;
        let next = self
            .transforms
            .with(|t| blanked_change(t.get(index).and_then(Option::as_ref), value))?;
        Some((index, next))
    }

    fn set_duplicate_rule(self, rule: OnDuplicate) {
        self.rules.update(|rules| rules.on_duplicate = rule);
        self.duplicates_edited.set_value(true);
        self.proposed_from.set(None);
        self.proposed_fields.set_value(None);
    }

    /// Saves the current pairs and edited rules under `name`.
    fn save_mapping(self, name: String) {
        let Some(entity) = self
            .entity
            .with_untracked(|e| e.as_ref().map(|e| e.key.clone()))
        else {
            return;
        };
        let header = self.header();
        let columns = self.fields.with_untracked(|f| {
            self.transforms.with_untracked(|t| {
                column_pairs(&header, f, t)
                    .into_iter()
                    .chain(self.fixed.get_untracked())
                    .collect::<Vec<_>>()
            })
        });
        let rules = self.sent_rules();
        let is_new = !self
            .saved
            .with_untracked(|saved| saved.iter().any(|mapping| mapping.name == name));
        let body = MappingInput {
            supports_transforms: Some(true),
            entity,
            name: name.clone(),
            columns,
            filters: (is_new || self.filters_edited.get_value()).then_some(rules.filters),
            on_duplicate: (is_new || self.duplicates_edited.get_value())
                .then_some(rules.on_duplicate),
            match_on: (is_new || self.match_edited.get_value()).then_some(rules.match_on),
        };
        let key = body.entity.clone();
        spawn_api(
            self.ctx,
            move |c| async move { c.save_import_mapping(&body).await },
            move |res| match res {
                Ok(_) => {
                    if self.fb.ok(format!("Mapping {name} saved")) {
                        self.refresh_saved_after_change(&key);
                    }
                }
                Err(err) => {
                    self.fb.fail(err.user_message());
                }
            },
        );
    }

    /// After a save or a delete of a mapping of `entity`: when that entity is the chosen one, its
    /// saved list is brought up to date. With no load of the definitions pending, the list is read
    /// again here. A pending load reads it itself: either after this change, or a read under way
    /// sees the change and reads again before it makes the definitions ready (`refresh_saved`).
    /// Reading here would supersede that read and drop the step that makes them ready.
    fn refresh_saved_after_change(self, entity: &str) {
        let chosen = self
            .entity
            .try_with_untracked(|e| e.as_ref().is_some_and(|e| e.key == entity));
        if chosen != Some(true) {
            return;
        }
        self.saved_changes.update_value(|n| *n += 1);
        let pending = !self.defs_ready.get_untracked() && self.defs_error.get_untracked().is_none();
        if !pending {
            self.refresh_saved(|_| {});
        }
    }

    fn delete_mapping(self, m: ImportMapping) {
        spawn_api(
            self.ctx,
            move |c| async move { c.delete_import_mapping(m.id).await },
            move |res| match res {
                Ok(()) => {
                    if self.fb.ok(format!("Mapping {} deleted", m.name)) {
                        self.refresh_saved_after_change(&m.entity);
                    }
                }
                Err(err) => {
                    self.fb.fail(err.user_message());
                }
            },
        );
    }

    /// Runs the file through the importer: a check (`dry`) or the real import. A finished job
    /// comes back at once; a queued one is polled until it ends.
    fn run(self, dry: bool) {
        let Some(sig) = self.signature() else {
            return;
        };
        if !self.mapping_ok() {
            return;
        }
        // The real import only for exactly what was checked without problems.
        if !dry && !self.checked_clean() {
            return;
        }
        let (Some(file_id), Some(entity)) = (
            self.file.with_untracked(|f| f.as_ref().map(|f| f.id)),
            self.entity
                .with_untracked(|e| e.as_ref().map(|e| e.key.clone())),
        ) else {
            return;
        };
        let targets = self.targets();
        let rules = self.sent_rules();
        let body = CreateJob {
            file_id,
            entity,
            sheet: self.sheet.get_untracked(),
            columns: self.columns(),
            dry_run: dry,
            filters: rules.filters,
            on_duplicate: rules.on_duplicate,
            match_on: rules.match_on,
            skip_unmatched_products: self.skip_unmatched_products.get_untracked(),
        };
        let generation = self.restart(dry);
        self.slot(dry).set(RunState {
            starting: true,
            ..RunState::default()
        });
        spawn_api(
            self.ctx,
            move |c| async move { c.create_import_job(&body).await },
            move |res| {
                // The settings changed or another run was started meanwhile.
                if self.generation(dry).try_get_value() != Some(generation) {
                    return;
                }
                match res {
                    Ok(job) => {
                        let id = job.id;
                        let active = job.is_active();
                        self.slot(dry).set(RunState {
                            job: Some(job),
                            starting: false,
                            error: None,
                            signature: Some(sig),
                            targets: Some(targets),
                        });
                        if active {
                            self.schedule_poll(dry, id);
                        }
                    }
                    Err(err) => self.slot(dry).update(|r| {
                        r.starting = false;
                        r.error = Some(err.user_message());
                    }),
                }
            },
        );
    }

    fn schedule_poll(self, dry: bool, id: Uuid) {
        let Some(generation) = self.generation(dry).try_get_value() else {
            return;
        };
        set_timeout(move || self.poll(dry, id, generation), POLL);
    }

    fn poll(self, dry: bool, id: Uuid, generation: u64) {
        if !self.owns(dry, generation, id) {
            return;
        }
        spawn_api(
            self.ctx,
            move |c| async move { c.get_import_job(id).await },
            move |res| {
                if !self.owns(dry, generation, id) {
                    return;
                }
                match res {
                    Ok(job) => {
                        let active = job.is_active();
                        self.slot(dry).update(|r| {
                            r.job = Some(job);
                            r.error = None;
                        });
                        if active {
                            self.schedule_poll(dry, id);
                        }
                    }
                    Err(err) => {
                        // A failed poll (a network blip) is shown and tried again.
                        self.slot(dry)
                            .update(|r| r.error = Some(err.user_message()));
                        self.schedule_poll(dry, id);
                    }
                }
            },
        );
    }

    /// Cancels the job of a run that is still queued.
    fn cancel(self, dry: bool) {
        let Some(id) = self
            .slot(dry)
            .with_untracked(|r| r.job.as_ref().map(|j| j.id))
        else {
            return;
        };
        // A poll still on its way would bring back the job as it was before the cancellation.
        let generation = self.restart(dry);
        spawn_api(
            self.ctx,
            move |c| async move { c.cancel_import_job(id).await },
            move |res| {
                if !self.owns(dry, generation, id) {
                    return;
                }
                match res {
                    Ok(job) => self.slot(dry).update(|r| {
                        r.job = Some(job);
                        r.error = None;
                    }),
                    Err(err) => {
                        // 409: the worker picked it up meanwhile. Show why and look again.
                        self.slot(dry)
                            .update(|r| r.error = Some(err.user_message()));
                        self.schedule_poll(dry, id);
                    }
                }
            },
        );
    }
}

/// Saves the error report of a job as CSV.
fn download_errors(ctx: AppContext, fb: Feedback, job_id: Uuid) {
    let first = job_id.to_string();
    let name = format!(
        "import-errors-{}.csv",
        first.split('-').next().unwrap_or("job")
    );
    spawn_api(
        ctx,
        move |c| async move { c.download_import_errors(job_id).await },
        move |res| match res {
            Ok(bytes) => match save_file(&name, "text/csv", &bytes) {
                Ok(()) => {
                    fb.ok(format!("Saved {name}"));
                }
                Err(msg) => {
                    fb.fail(format!("Export failed: {msg}"));
                }
            },
            Err(err) => {
                fb.fail(format!("Export failed: {}", err.user_message()));
            }
        },
    );
}

// ---------------------------------------------------------------------------------------------
// Views.

/// The buttons that add a rule to get past the refused value of `error`; nothing for a problem
/// that does not trace back to a cell of the file.
fn error_actions(w: Wizard, error: StoredError) -> impl IntoView {
    let (Some(column), Some(value)) = (error.file_column.clone(), error.value.clone()) else {
        return ().into_any();
    };
    let help = |key: &'static str, english: &'static str| {
        let (column, value) = (column.clone(), value.clone());
        move || {
            crate::i18n::tr(key, english)
                .replace("{column}", &column)
                .replace("{value}", &value)
        }
    };
    let leave_help = help(
        "imports.errors.leave_row_help",
        "Adds a condition under Skip rows: every row where {column} is “{value}” is left out.",
    );
    let blank_help = help(
        "imports.errors.blank_value_help",
        "Changes the values of {column}: “{value}” is read as an empty cell. On an existing record the field is cleared, or keeps its value if it cannot be empty.",
    );
    let leave = leave_row_filter(&error);
    let added = {
        let leave = leave.clone();
        move || {
            leave.as_ref().is_some_and(|f| {
                w.rules
                    .with(|r| r.filters.len() >= MAX_FILTERS || has_filter(&r.filters, f))
            })
        }
    };
    let blank_error = error.clone();
    let blank = move || w.blanked(&blank_error);
    let blank_open = blank.clone();
    let blank_button = move || {
        let blank = blank.clone();
        let open = blank_open.clone();
        let help = blank_help.clone();
        blank_open().map(|_| {
            view! {
                <button type="button" class="tc-btn tc-btn-sm" title=help
                    data-target=format!("admin-import-blank-value-{}", error.row)
                    disabled=move || open().is_none_or(|(_, next)| next.is_none())
                    on:click=move |_| {
                        if let Some((index, Some(next))) = blank() {
                            w.set_transform(index, Some(next));
                        }
                    }>
                    {crate::i18n::trs("imports.errors.blank_value", "Import without this value")}
                </button>
            }
        })
    };
    view! {
        <span class="tc-block" style:display=move || if w.errors_apply() { "" } else { "none" }>
            <button type="button" class="tc-btn tc-btn-sm" title=leave_help
                data-target=format!("admin-import-leave-row-{}", error.row)
                disabled=added
                on:click=move |_| {
                    if let Some(filter) = leave.clone() {
                        w.edit_filters(|filters| {
                            if filters.len() < MAX_FILTERS && !has_filter(filters, &filter) {
                                filters.push(filter);
                            }
                        });
                    }
                }>
                {crate::i18n::trs("imports.errors.leave_row", "Leave this row out")}
            </button>
            " "
            {blank_button}
        </span>
    }
    .into_any()
}

/// What a job shows by status: progress while it runs, the failure message, the errors of a
/// finished run, or its counts. `planned` = a check (nothing was written).
#[component]
fn JobOutcome(
    job: ImportJob,
    planned: bool,
    #[prop(optional)] on_cancel: Option<Callback<()>>,
    /// The wizard to add rules to; without it the problems are only listed.
    #[prop(optional)]
    wizard: Option<Wizard>,
    prefix: &'static str,
) -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let fb = expect_context::<Feedback>();
    let status = job_status_label(&job);
    let badge = status_badge(&job);
    let body = if job.is_active() {
        let known = job.total_rows > 0;
        let mut text = phase_label(&job);
        if known {
            text.push_str(&format!(
                ", {} of {} rows",
                job.processed_rows, job.total_rows
            ));
        }
        let cancel = (job.status == "queued")
            .then_some(on_cancel)
            .flatten()
            .map(|cb| {
                view! {
                    <button type="button" class="tc-btn tc-btn-sm" data-target=format!("{prefix}-cancel-job")
                        on:click=move |_| cb.run(())>
                        "Cancel job"
                    </button>
                }
            });
        view! {
            <div role="status" aria-live="polite">
                <p style="margin: var(--space-xs) 0;">{text}</p>
                {known.then(|| view! {
                    <progress max=job.total_rows.to_string() value=job.processed_rows.to_string() style="width: 100%;"></progress>
                })}
            </div>
            {cancel}
        }
        .into_any()
    } else if job.status == "failed" {
        view! {
            <p role="alert" class="tc-text-error">{job.message.clone().unwrap_or_else(|| "Failed".into())}</p>
        }
        .into_any()
    } else if job.status == "done" && job.error_count > 0 {
        let shown = job.errors.len().min(100);
        let total = job.error_count;
        let id = job.id;
        view! {
            <div data-target=format!("{prefix}-errors")>
                <p role="alert" style="font-weight: 600;">{problems_text(total)}</p>
                {(job.skipped > 0).then(|| view! {
                    <p>"Skipped rows: " <span data-target=format!("{prefix}-count-skipped")>{job.skipped}</span></p>
                })}
                <ul style="max-height: 280px; overflow: auto; margin: 0; padding-left: var(--space-lg);">
                    {job.errors.iter().take(100).map(|e| {
                        let place = match &e.column {
                            Some(c) => format!("Row {}, column {}", e.row, c),
                            None => format!("Row {}", e.row),
                        };
                        let actions = wizard.map(|w| error_actions(w, e.clone()));
                        view! {
                            <li data-target=format!("{prefix}-error-row")>
                                <span>{e.message.clone()}</span>
                                <span class="tc-label tc-block">{place}</span>
                                {actions}
                            </li>
                        }
                    }).collect_view()}
                </ul>
                {((total as usize) > shown).then(|| view! {
                    <p class="tc-label">{format!("Showing the first {shown} of {total} problems. The error report lists the same problems. A file with very many problems lists only the first ones: fix these and check again.")}</p>
                })}
                <button type="button" class="tc-btn tc-btn-sm" data-target=format!("{prefix}-download-errors")
                    on:click=move |_| download_errors(ctx, fb, id)>
                    "Download error report"
                </button>
            </div>
        }
        .into_any()
    } else if job.status == "done" {
        let rows = [
            (
                if planned { "To create" } else { "Created" },
                job.created,
                "created",
            ),
            (
                if planned { "To update" } else { "Updated" },
                job.updated,
                "updated",
            ),
            ("Unchanged", job.unchanged, "unchanged"),
            ("Skipped", job.skipped, "skipped"),
        ];
        view! {
            <p data-target=format!("{prefix}-done")>
                {if planned { "No problems found. Nothing has been imported yet." } else { "Import complete" }}
            </p>
            <dl class="tc-form-grid" style="max-width: 360px; margin: 0;">
                {rows.into_iter().filter(|(_, n, key)| *key != "skipped" || *n > 0).map(|(label, n, key)| view! {
                    <dt>{label}</dt>
                    <dd style="margin: 0; font-weight: 600; text-align: right;" data-target=format!("{prefix}-count-{key}")>{n}</dd>
                }).collect_view()}
            </dl>
        }
        .into_any()
    } else {
        view! { <span></span> }.into_any()
    };
    view! {
        <div data-target=format!("{prefix}-outcome")>
            <span class=badge data-target=format!("{prefix}-status")>{status}</span>
            {body}
        </div>
    }
}

/// A numbered step; without content (an earlier step is not finished) only the title shows.
#[component]
fn Step(
    number: u8,
    title: &'static str,
    done: Signal<bool>,
    active: Signal<bool>,
    children: ChildrenFn,
) -> impl IntoView {
    let heading = format!("{number}. {title}");
    view! {
        <section class="tc-card tc-mb-md" data-target=format!("admin-import-step-{number}")
            aria-labelledby=format!("admin-import-step-{number}-title")>
            <h3 id=format!("admin-import-step-{number}-title") style=move || if active.get() { "margin: 0;" } else { "margin: 0; color: var(--on-surface-variant);" }>
                {heading}
                {move || done.get().then(|| view! { " " <span class="tc-badge tc-badge-success">"Done"</span> })}
            </h3>
            <Show when=move || active.get()>
                <div class="tc-mt-md">{children()}</div>
            </Show>
        </section>
    }
}

#[component]
fn FileStep(w: Wizard) -> impl IntoView {
    let on_choose = move |ev: leptos::ev::Event| {
        let generation = bump(w.upload_seq);
        begin_file_read(ev, MAX_FILE_BYTES, TOO_LARGE, move |res| {
            if !is_current(w.upload_seq, generation) {
                return;
            }
            match res {
                Ok(picked) => w.upload(picked, generation),
                Err(msg) if msg.is_empty() => {}
                Err(msg) => {
                    set_alive(w.upload_error, Some(msg));
                }
            }
        });
    };
    view! {
        <p>"CSV, Excel (XLSX) or OpenDocument (ODS) file, up to 50 MiB. The file is stored for a week."</p>
        <div class="tc-field">
            <label class="tc-label" for="admin-import-file">
                {move || if w.file.with(Option::is_some) { "Choose another file" } else { "Choose file" }}
            </label>
            <input id="admin-import-file" data-target="admin-import-file" type="file" class="tc-input"
                accept=".csv,.xlsx,.xlsm,.ods,text/csv"
                disabled=move || w.uploading.get()
                on:change=on_choose />
        </div>
        <Show when=move || w.uploading.get()>
            <p role="status">"Uploading..."</p>
        </Show>
        {move || w.upload_error.get().map(|msg| view! {
            <div class="tc-alert-error" role="alert" data-target="admin-import-upload-error">{msg}</div>
        })}
        {move || w.file.get().map(|f| view! {
            <p data-target="admin-import-file-info">
                <strong>{f.filename.clone()}</strong>
                <span class="tc-label tc-block">
                    {format!("Format: {}, size: {}", format_name(&f.format), file_size(f.size_bytes))}
                </span>
            </p>
        })}
    }
}

#[component]
fn WhatStep(w: Wizard) -> impl IntoView {
    view! {
        {move || match w.entities.get() {
            None => view! { <p class="tc-label">"Loading..."</p> }.into_any(),
            Some(Err(msg)) => view! {
                <div class="tc-alert-error" role="alert">
                    {msg}
                    " "
                    <button type="button" class="tc-btn tc-btn-sm" on:click=move |_| w.load_entities()>"Retry"</button>
                </div>
            }.into_any(),
            Some(Ok(list)) if list.is_empty() => view! {
                <p role="status" data-target="admin-import-no-entities">
                    "You need the permission to write an entity, for example customers or products, to import it here."
                </p>
            }.into_any(),
            Some(Ok(list)) => view! {
                <div class="tc-field">
                    <label class="tc-label" for="admin-import-entity">"What do you import?"</label>
                    <select id="admin-import-entity" data-target="admin-import-entity" class="tc-select"
                        on:change=move |ev| w.select_entity(&event_target_value(&ev))>
                        <option value="" disabled=true selected=move || w.entity.with(Option::is_none)>"Choose..."</option>
                        {list.into_iter().map(|e| {
                            let key = e.key.clone();
                            let key_sel = key.clone();
                            view! {
                                <option value=key.clone() selected=move || w.entity.with(|c| c.as_ref().map(|c| c.key == key_sel).unwrap_or(false))>
                                    {entity_label(&key).to_string()}
                                </option>
                            }
                        }).collect_view()}
                    </select>
                </div>
            }.into_any(),
        }}
        // Here, not in the columns step: that step waits for the definitions, so it is not shown
        // while they are missing.
        {move || w.defs_error.get().map(|msg| view! {
            <div class="tc-alert-error" role="alert" data-target="admin-import-definitions-error">
                <p>{format!("The additional fields could not be loaded: {msg}")}</p>
                <button type="button" class="tc-btn" data-target="admin-import-definitions-retry"
                    on:click=move |_| w.load_definitions()>
                    "Retry"
                </button>
            </div>
        })}
        {move || w.file.get().filter(|f| !f.sheets.is_empty()).map(|f| view! {
            <div class="tc-field tc-mt-sm">
                <label class="tc-label" for="admin-import-sheet">"Sheet"</label>
                <select id="admin-import-sheet" data-target="admin-import-sheet" class="tc-select"
                    on:change=move |ev| w.select_sheet(event_target_value(&ev))>
                    {f.sheets.into_iter().map(|s| {
                        let s_sel = s.clone();
                        let s_val = s.clone();
                        view! { <option value=s_val selected=move || w.sheet.get().as_deref() == Some(s_sel.as_str())>{s}</option> }
                    }).collect_view()}
                </select>
            </div>
        })}
        <h4 class="tc-mb-xs">"Preview"</h4>
        <Show when=move || w.preview_loading.get()>
            <p class="tc-label" role="status">"Loading preview..."</p>
        </Show>
        {move || w.preview_error.get().map(|msg| view! {
            <div class="tc-alert-error" role="alert">
                {msg}
                " "
                <button type="button" class="tc-btn tc-btn-sm" on:click=move |_| w.load_preview()>"Retry"</button>
            </div>
        })}
        {move || w.preview.get().map(|p| {
            if p.columns.is_empty() {
                return view! { <p>"The file has no header row."</p> }.into_any();
            }
            let mut summary = rows_text(p.row_count);
            if (p.rows.len() as u64) < p.row_count {
                summary.push_str(&format!(". The first {} rows are shown.", p.rows.len()));
            }
            let width = p.columns.len();
            view! {
                <p data-target="admin-import-row-count">{summary}</p>
                <div class="tc-table-wrap" style="max-height: 320px; overflow: auto;">
                    <table class="tc-table" data-target="admin-import-preview">
                        <thead>
                            <tr>{p.columns.iter().map(|c| view! { <th scope="col">{c.clone()}</th> }).collect_view()}</tr>
                        </thead>
                        <tbody>
                            {p.rows.iter().map(|r| view! {
                                <tr>{(0..width).map(|i| view! { <td>{r.get(i).cloned().unwrap_or_default()}</td> }).collect_view()}</tr>
                            }).collect_view()}
                        </tbody>
                    </table>
                </div>
            }.into_any()
        })}
    }
}

#[component]
fn FixedValues(w: Wizard, entity: ImportDescription) -> impl IntoView {
    let mut columns = entity
        .columns
        .into_iter()
        .filter(|column| !column.per_language && !column.per_key)
        .collect::<Vec<_>>();
    add_external_fields(&mut columns, entity.external_refs);
    // The additional fields are offered in a group of their own, with their labels.
    let core_columns: Vec<ImportColumn> = columns
        .iter()
        .filter(|c| {
            !c.name.starts_with(CUSTOM_PREFIX)
                || !w
                    .custom_labels
                    .with_untracked(|l| l.iter().any(|(f, _)| *f == c.name))
        })
        .cloned()
        .collect();
    let fields = StoredValue::new(columns.clone());
    let field = RwSignal::new(String::new());
    let input = NodeRef::<leptos::html::Input>::new();
    let is_date = move || {
        field.with(|name| {
            fields.with_value(|options| {
                options
                    .iter()
                    .any(|c| &c.name == name && c.kind == ColumnKind::Date)
            })
        })
    };
    let on_submit = move |event: SubmitEvent| {
        event.prevent_default();
        let Some(input) = input.get_untracked() else {
            return;
        };
        let value = input.value();
        let value = value.trim();
        let name = field.get_untracked();
        if !name.is_empty() && !value.is_empty() {
            w.set_fixed(&name, Some(value));
            field.set(String::new());
        }
    };

    view! {
        <section aria-labelledby="admin-import-fixed-title" data-target="admin-import-fixed">
            <h3 id="admin-import-fixed-title">"Fixed values"</h3>
            <p class="tc-label">"Use a single value for every row when the field has no file column."</p>
            <ul>
                {move || w.fixed.get().into_iter().map(|pair| {
                    let field = pair.field;
                    let label = format!("{field} = {}", pair.value.unwrap_or_default());
                    view! {
                        <li>
                            {label} " "
                            <button type="button" class="tc-btn tc-btn-sm"
                                aria-label=format!("Remove fixed value for {field}")
                                on:click=move |_| w.set_fixed(&field, None)>
                                "Remove"
                            </button>
                        </li>
                    }
                }).collect_view()}
            </ul>
            <form class="tc-toolbar" on:submit=on_submit>
                <label class="tc-field">
                    <span class="tc-label">"Field"</span>
                    <select class="tc-select" data-target="admin-import-fixed-field" required
                        prop:value=move || field.get()
                        on:change=move |event| field.set(event_target_value(&event))>
                        <option value="">"Choose a field"</option>
                        {core_columns.into_iter().map(|column| {
                            let name = column.name;
                            let value = name.clone();
                            view! { <option value=value>{name}</option> }
                        }).collect_view()}
                        {move || {
                            let custom = w.custom_labels.get();
                            (!custom.is_empty()).then(|| view! {
                                <optgroup label=crate::i18n::trs("custom_fields.section", "Additional fields")>
                                    {custom.into_iter().map(|(name, label)| {
                                        let value = name.clone();
                                        view! { <option value=value>{format!("{label} ({name})")}</option> }
                                    }).collect_view()}
                                </optgroup>
                            })
                        }}
                    </select>
                </label>
                <label class="tc-field">
                    <span class="tc-label">"Value"</span>
                    <input class="tc-input" data-target="admin-import-fixed-value" required
                        node_ref=input
                        type=move || if is_date() { "date" } else { "text" }
                        min=move || is_date().then_some("0001-01-01")
                        max=move || is_date().then_some("9999-12-31")
                        disabled=move || field.with(String::is_empty)
                        prop:value=move || field.with(|name| {
                            w.fixed.with(|pairs| {
                                pairs.iter().find(|p| &p.field == name).and_then(|p| p.value.clone()).unwrap_or_default()
                            })
                        })
                    />
                </label>
                <button type="submit" class="tc-btn" data-target="admin-import-fixed-set"
                    disabled=move || field.with(String::is_empty)>
                    "Set fixed value"
                </button>
            </form>
        </section>
    }
}

#[component]
fn RowRulesEditor(w: Wizard, headers: Vec<String>) -> impl IntoView {
    let column = RwSignal::new(String::new());
    let operation = RwSignal::new(FilterOp::Equals);
    let value = RwSignal::new(String::new());
    let suggestions = RwSignal::new(Vec::<String>::new());
    let generation = StoredValue::new(0);
    let takes_value = move || filter_takes_value(operation.get());
    Effect::new(move |_| {
        let request = bump(generation);
        suggestions.set(Vec::new());
        let chosen = column.get();
        if chosen.is_empty() || !takes_value() {
            return;
        }
        let Some(file_id) = w.file.with(|f| f.as_ref().map(|f| f.id)) else {
            return;
        };
        let sheet = w.sheet.get();
        spawn_api(
            w.ctx,
            move |client| async move {
                client
                    .import_file_column_values(file_id, sheet.as_deref(), &chosen, None, false)
                    .await
            },
            move |result| {
                if let Ok(values) = result
                    && is_current(generation, request)
                {
                    set_alive(
                        suggestions,
                        values.values.into_iter().map(|v| v.value).collect(),
                    );
                }
            },
        );
    });

    let add_filter = move |event: SubmitEvent| {
        event.prevent_default();
        let column = column.get_untracked();
        let op = operation.get_untracked();
        let supplied = value.get_untracked();
        let comparison = filter_takes_value(op).then(|| supplied.trim().to_string());
        if column.is_empty() || comparison.as_deref() == Some("") {
            return;
        }
        w.edit_filters(|filters| {
            filters.push(RowFilter {
                column,
                op,
                value: comparison,
            })
        });
        value.set(String::new());
    };

    view! {
        <section aria-labelledby="admin-import-filters-title" data-target="admin-import-filters">
            <h3 id="admin-import-filters-title">"Skip rows"</h3>
            <p class="tc-label">"Rows matching any condition are skipped during check and import."</p>
            <p class="tc-label" data-target="admin-import-filters-original">
                {crate::i18n::trs(
                    "imports.transform.rules_original",
                    "Conditions look at the values as they are in the file, before any changes made with Change values.",
                )}
            </p>
            <ul>
                {move || w.rules.with(|rules| rules.filters.iter().enumerate().map(|(index, filter)| {
                    view! {
                        <li>
                            {filter_text(filter)} " "
                            <button type="button" class="tc-btn tc-btn-sm"
                                data-target=format!("admin-import-filter-remove-{index}")
                                aria-label=format!("Remove condition for {}", filter.column)
                                on:click=move |_| w.edit_filters(|filters| { filters.remove(index); })>
                                "Remove"
                            </button>
                        </li>
                    }
                }).collect_view())}
            </ul>
            <form class="tc-toolbar" on:submit=add_filter>
                <label class="tc-field">
                    <span class="tc-label">"File column"</span>
                    <select class="tc-select" data-target="admin-import-filter-column" required
                        prop:value=move || column.get()
                        on:change=move |event| {
                            column.set(event_target_value(&event));
                            value.set(String::new());
                        }>
                        <option value="">"Choose a column"</option>
                        {headers.into_iter().map(|header| {
                            let value = header.clone();
                            view! { <option value=value>{header}</option> }
                        }).collect_view()}
                    </select>
                </label>
                <label class="tc-field">
                    <span class="tc-label">"Condition"</span>
                    <select class="tc-select" data-target="admin-import-filter-operation"
                        on:change=move |event| {
                            let selected = event_target_value(&event);
                            if let Some((op, _, _)) =
                                FILTER_OPERATIONS.iter().find(|(_, key, _)| *key == selected)
                            {
                                if !filter_takes_value(*op) {
                                    value.set(String::new());
                                }
                                operation.set(*op);
                            }
                        }>
                        {FILTER_OPERATIONS.into_iter().map(|(_, key, label)| view! {
                            <option value=key>{label}</option>
                        }).collect_view()}
                    </select>
                </label>
                <Show when=takes_value>
                    <label class="tc-field">
                        <span class="tc-label">"Value"</span>
                        <input class="tc-input" data-target="admin-import-filter-value" required
                            list="admin-import-filter-values" prop:value=move || value.get()
                            on:input=move |event| value.set(event_target_value(&event)) />
                    </label>
                    <datalist id="admin-import-filter-values">
                        {move || suggestions.get().into_iter().map(|value| view! {
                            <option value=value></option>
                        }).collect_view()}
                    </datalist>
                </Show>
                <button type="submit" class="tc-btn" data-target="admin-import-add-filter">
                    "Add condition"
                </button>
            </form>
        </section>
        <label class="tc-field">
            <span class="tc-label">"Duplicate keys"</span>
            <select class="tc-select" data-target="admin-import-on-duplicate"
                prop:value=move || w.rules.with(|rules| match rules.on_duplicate {
                    OnDuplicate::Error => "error",
                    OnDuplicate::First => "first",
                    OnDuplicate::Last => "last",
                })
                on:change=move |event| {
                    let rule = match event_target_value(&event).as_str() {
                        "first" => OnDuplicate::First,
                        "last" => OnDuplicate::Last,
                        _ => OnDuplicate::Error,
                    };
                    w.set_duplicate_rule(rule);
                }>
                <option value="error">"Report an error"</option>
                <option value="first">"Keep the first row"</option>
                <option value="last">"Keep the last row"</option>
            </select>
        </label>
    }
}

/// What the "Change values" button of column `index` says.
fn transform_summary(w: Wizard, index: usize) -> String {
    let transform = w.transforms.with(|t| t.get(index).cloned().flatten());
    ColumnTransform::summary(transform.as_ref(), &|key| entity_label(key).to_string())
}

/// Gives the button of column `index` the focus again once its dialog is gone.
fn focus_transform_button(index: usize) {
    set_timeout(
        move || {
            #[cfg(target_arch = "wasm32")]
            {
                use leptos::wasm_bindgen::JsCast;
                if let Some(button) = document()
                    .get_element_by_id(&format!("admin-import-transform-{index}"))
                    .and_then(|el| el.dyn_into::<leptos::web_sys::HtmlElement>().ok())
                {
                    let _ = button.focus();
                }
            }
            #[cfg(not(target_arch = "wasm32"))]
            let _ = index;
        },
        Duration::from_millis(0),
    );
}

/// The `(key, label)` of the entities a lookup can name and why they could not be read, from the
/// state of their read (`None` while it is under way).
fn lookup_choices(
    state: Option<&Result<Vec<ImportDescription>, String>>,
) -> (Vec<(String, String)>, Option<String>) {
    match state {
        Some(Ok(list)) => (
            list.iter()
                .filter(|e| e.external_refs)
                .map(|e| (e.key.clone(), entity_label(&e.key).to_string()))
                .collect(),
            None,
        ),
        Some(Err(msg)) => (Vec::new(), Some(msg.clone())),
        None => (Vec::new(), None),
    }
}

/// The dialog that edits the change to the values of file column `index`.
fn transform_dialog(w: Wizard, index: usize, editing: RwSignal<Option<usize>>) -> Option<AnyView> {
    let preview = w.preview.get_untracked()?;
    let entity = w.entity.get_untracked()?;
    let column = preview.columns.get(index)?.clone();
    let field = w
        .fields
        .with_untracked(|f| f.get(index).cloned().flatten())?;
    let file_id = w.file.with_untracked(|f| f.as_ref().map(|f| f.id))?;
    let date_field = entity
        .columns
        .iter()
        .any(|c| c.name == field && c.kind == ColumnKind::Date);
    let current = w
        .transforms
        .with_untracked(|t| t.get(index).cloned().flatten());
    let samples: Vec<(String, bool)> = preview
        .rows
        .iter()
        .enumerate()
        .filter_map(|(i, r)| {
            r.get(index).map(|s| {
                (
                    s.clone(),
                    preview.date_cells.contains(&format!("{i}:{index}")),
                )
            })
        })
        .collect();
    // A failed read is said in the dialog and asked again; the dialog follows the answer, so a
    // retry that succeeds offers the lookup without closing it.
    if w.lookup_entities
        .with_untracked(|l| matches!(l, Some(Err(_))))
    {
        w.load_lookup_entities();
    }
    let lookups = w.lookup_entities;
    let lookup_error = Signal::derive(move || lookups.with(|l| lookup_choices(l.as_ref()).1));
    let lookup_entities = Signal::derive(move || lookups.with(|l| lookup_choices(l.as_ref()).0));
    let original_field = field.clone();
    let original_change = current.clone();
    let original_sheet = w.sheet.get_untracked();
    let close = Callback::new(move |()| {
        editing.set(None);
        focus_transform_button(index);
    });
    Some(
        view! {
            <TransformDialog ctx=w.ctx column field date_field current samples lookup_entities lookup_error
                file_id sheet=w.sheet.get_untracked()
                on_save=Callback::new(move |transform| {
                    if w.fields.with_untracked(|f| f.get(index).and_then(Option::as_ref) == Some(&original_field))
                        && w.transforms.with_untracked(|t| t.get(index).cloned().flatten() == original_change)
                        && w.file.with_untracked(|f| f.as_ref().map(|f| f.id)) == Some(file_id)
                        && w.sheet.get_untracked() == original_sheet
                        && w.entity.with_untracked(|e| e.as_ref().is_some_and(|e| e.key == entity.key)) {
                        w.set_transform(index, transform);
                    }
                    close.run(());
                })
                on_close=close />
        }
        .into_any(),
    )
}

/// The dialog that creates an additional field for file column `index`, or (None) for several
/// columns without a field. Each definition created is added to the wizard and its column paired;
/// the focus goes back to the button that opened the dialog.
fn new_field_dialog(
    w: Wizard,
    index: Option<usize>,
    single: RwSignal<Option<usize>>,
    bulk: RwSignal<bool>,
) -> Option<AnyView> {
    let entity = w
        .entity
        .with_untracked(|e| e.as_ref().map(|e| (e.key.clone(), custom_entity(e))))?;
    let (entity_key, Some(custom)) = entity else {
        return None;
    };
    let file_id = w.file.with_untracked(|f| f.as_ref().map(|f| f.id))?;
    let header = w.header();
    let taken = w.custom_keys.get_untracked();
    let lang = w
        .language
        .and_then(|l| l.try_get_untracked())
        .filter(|l| crate::i18n::is_language_code(l))
        .unwrap_or_else(|| "en".to_string());
    let sheet = w.sheet.get_untracked();
    let entity_key = StoredValue::new(entity_key);
    let on_created = Callback::new(move |created: NewFieldResult| {
        entity_key.with_value(|k| w.add_custom_field(k, created))
    });
    Some(match index {
        Some(index) => {
            let column = header.get(index)?.clone();
            let close = Callback::new(move |()| {
                single.set(None);
                focus_by_id(format!("admin-import-new-field-{index}"));
            });
            let created = Callback::new(move |r: NewFieldResult| {
                let (column, key, existed) =
                    (r.column.clone(), r.definition.key.clone(), r.existed);
                let paired = on_created.run(r);
                let what = match (paired, existed) {
                    (false, _) => crate::i18n::tr(
                        "imports.new_field.not_paired",
                        "The additional field is there, but the column was not paired with it; choose it in the column's list:",
                    ),
                    (true, true) => crate::i18n::tr(
                        "imports.new_field.existed",
                        "The additional field already existed and was chosen for the column:",
                    ),
                    (true, false) => crate::i18n::tr(
                        "imports.new_field.created",
                        "Additional field created and chosen for the column:",
                    ),
                };
                w.fb.ok(format!("{what} {column} ({key})"));
                single.set(None);
                // The button is gone with the pairing: the field's dropdown takes the focus.
                focus_by_id(if paired {
                    format!("admin-import-field-{index}")
                } else {
                    format!("admin-import-new-field-{index}")
                });
                paired
            });
            view! {
                <NewFieldDialog ctx=w.ctx index column file_id sheet entity=custom taken lang
                    on_created=created on_close=close />
            }
            .into_any()
        }
        None => {
            let columns: Vec<(usize, String)> = w.fields.with_untracked(|f| {
                f.iter()
                    .enumerate()
                    .filter(|(_, f)| f.is_none())
                    .filter_map(|(i, _)| header.get(i).map(|h| (i, h.clone())))
                    .collect()
            });
            let close = Callback::new(move |()| {
                bulk.set(false);
                focus_by_id("admin-import-new-fields".to_string());
            });
            view! {
                <NewFieldsDialog ctx=w.ctx columns file_id sheet entity=custom taken lang
                    on_created on_removed=Callback::new(move |key: String| w.remove_custom_field(&key))
                    on_close=close />
            }
            .into_any()
        }
    })
}

// Price-book creation reads the file directly. Its raw zone codes must agree
// with the codes the import will actually use.
fn raw_zone_column(
    fields: &[Option<String>],
    transforms: &[Option<ColumnTransform>],
) -> Option<usize> {
    let index = fields
        .iter()
        .position(|field| field.as_deref() == Some("zone"))?;
    transforms
        .get(index)
        .is_none_or(Option::is_none)
        .then_some(index)
}

#[component]
fn MappingStep(w: Wizard) -> impl IntoView {
    let show_saved = RwSignal::new(false);
    let naming = RwSignal::new(Option::<String>::None);
    let overwrite = RwSignal::new(Option::<String>::None);
    let confirm_delete = RwSignal::new(Option::<Uuid>::None);
    let check = Memo::new(move |_| w.check());
    // Whether the run matches on external ids, so the key column is not required.
    let by_reference = Memo::new(move |_| w.sent_rules().match_on == MatchOn::ExternalId);
    // The file column whose "Change values" dialog is open.
    let editing = RwSignal::new(Option::<usize>::None);
    // The file column whose "New additional field" dialog is open, and the dialog for several.
    let new_field = RwSignal::new(Option::<usize>::None);
    let new_fields = RwSignal::new(false);
    // Additional fields can be created from columns: the entity has them, their definitions are
    // known and the person may define them.
    let can_create_fields = Memo::new(move |_| {
        w.defs_ready.get()
            && w.entity
                .with(|e| e.as_ref().and_then(custom_entity).is_some())
            && crate::pages::phase2::can("custom_fields.admin")
    });
    let fixed_date = Signal::derive(move || {
        w.fixed.with(|pairs| {
            pairs
                .iter()
                .find(|pair| pair.field == "valid_from")
                .and_then(|pair| pair.value.clone())
        })
    });
    let price_books = Memo::new(move |_| {
        if !w
            .entity
            .with(|entity| entity.as_ref().is_some_and(|e| e.key == "zone_prices"))
        {
            return None;
        }
        let preview = w.preview.get()?;
        let name_column = preview
            .columns
            .iter()
            .find(|column| column.trim().eq_ignore_ascii_case("pricebook_name"))?
            .clone();
        let fixed_zone = w.fixed.with(|pairs| {
            pairs
                .iter()
                .find(|pair| pair.field == "zone")
                .and_then(|pair| pair.value.clone())
        });
        let zone_column = w.fields.with(|fields| {
            w.transforms
                .with(|transforms| raw_zone_column(fields, transforms))
                .and_then(|index| preview.columns.get(index).cloned())
        });
        if fixed_zone.is_some() == zone_column.is_some() {
            return None;
        }
        let file_id = w.file.with(|file| file.as_ref().map(|file| file.id))?;
        Some((file_id, w.sheet.get(), name_column, zone_column, fixed_zone))
    });

    let on_name = move |ev: SubmitEvent| {
        ev.prevent_default();
        let name = naming
            .get_untracked()
            .unwrap_or_default()
            .trim()
            .to_string();
        if name.is_empty() {
            return;
        }
        if w.saved.with_untracked(|s| s.iter().any(|m| m.name == name)) {
            overwrite.set(Some(name));
        } else {
            naming.set(None);
            w.save_mapping(name);
        }
    };

    view! {
        <div class="tc-toolbar">
            <button type="button" class="tc-btn" data-target="admin-import-saved-mappings"
                aria-expanded=move || show_saved.get().to_string()
                on:click=move |_| show_saved.update(|s| *s = !*s)>
                "Saved mappings"
            </button>
            <button type="button" class="tc-btn" data-target="admin-import-save-mapping"
                on:click=move |_| {
                    overwrite.set(None);
                    naming.set(Some(w.proposed_from.get_untracked().unwrap_or_default()));
                }>
                "Save mapping"
            </button>
            <super::import_profiles::ProfileActions ctx=w.ctx fb=w.fb
                on_imported=Callback::new(move |()| w.load_definitions()) />
            <Show when=move || can_create_fields.get()>
                <button type="button" class="tc-btn" id="admin-import-new-fields"
                    data-target="admin-import-new-fields-open" aria-haspopup="dialog"
                    on:click=move |_| new_fields.set(true)>
                    {crate::i18n::trs("imports.new_field.bulk_open", "New additional fields for unpaired columns…")}
                </button>
            </Show>
        </div>
        {move || w.saved_error.get().map(|msg| view! { <div class="tc-alert-error" role="alert">{msg}</div> })}
        <Show when=move || show_saved.get()>
            <div class="tc-card" data-target="admin-import-mappings" style="margin: var(--space-sm) 0;">
                {move || {
                    let list = w.saved.get();
                    if list.is_empty() {
                        return view! { <p class="tc-m-0">"No saved mappings for this entity yet."</p> }.into_any();
                    }
                    view! {
                        <ul class="tc-unstyled-list">
                            {list.into_iter().map(|m| {
                                let id = m.id;
                                let name = m.name.clone();
                                let use_m = m.clone();
                                let del_m = m.clone();
                                view! {
                                    <li class="tc-toolbar" data-target=format!("admin-import-mapping-{name}")>
                                        <span class="tc-flex-1">{name.clone()}</span>
                                        <button type="button" class="tc-btn tc-btn-sm" data-target=format!("admin-import-mapping-use-{name}")
                                            on:click=move |_| {
                                                w.use_mapping(&use_m);
                                                show_saved.set(false);
                                            }>
                                            "Use"
                                        </button>
                                        <button type="button" class="tc-btn tc-btn-sm" aria-label=format!("Delete mapping {name}")
                                            on:click=move |_| confirm_delete.set(Some(id))>
                                            "Delete"
                                        </button>
                                        <Show when=move || confirm_delete.get() == Some(id)>
                                            {
                                                let del_m = del_m.clone();
                                                let question = format!("Delete the saved mapping {}?", del_m.name);
                                                view! {
                                                    <span role="alert">{question}</span>
                                                    <button type="button" class="tc-btn tc-btn-primary tc-btn-sm"
                                                        on:click=move |_| {
                                                            confirm_delete.set(None);
                                                            w.delete_mapping(del_m.clone());
                                                        }>
                                                        "Delete"
                                                    </button>
                                                    <button type="button" class="tc-btn tc-btn-sm" on:click=move |_| confirm_delete.set(None)>"Cancel"</button>
                                                }
                                            }
                                        </Show>
                                    </li>
                                }
                            }).collect_view()}
                        </ul>
                    }.into_any()
                }}
            </div>
        </Show>
        {move || naming.get().map(|_| view! {
            <form class="tc-toolbar" data-target="admin-import-mapping-form" on:submit=on_name style="margin: var(--space-sm) 0;">
                <label class="tc-label" for="admin-import-mapping-name">"Name of the mapping"</label>
                <input id="admin-import-mapping-name" data-target="admin-import-mapping-name" class="tc-input" type="text"
                    prop:value=move || naming.get().unwrap_or_default()
                    on:input=move |ev| naming.set(Some(event_target_value(&ev))) />
                <button type="submit" class="tc-btn tc-btn-primary tc-btn-sm" data-target="admin-import-mapping-name-ok">"Save"</button>
                <button type="button" class="tc-btn tc-btn-sm" on:click=move |_| naming.set(None)>"Cancel"</button>
            </form>
        })}
        {move || overwrite.get().map(|name| {
            let name_ok = name.clone();
            view! {
                <div class="tc-toolbar" role="alert" data-target="admin-import-overwrite">
                    <span>{format!("A mapping named {name} already exists. Replace it with the current one?")}</span>
                    <button type="button" class="tc-btn tc-btn-primary tc-btn-sm" data-target="admin-import-overwrite-confirm"
                        on:click=move |_| {
                            overwrite.set(None);
                            naming.set(None);
                            w.save_mapping(name_ok.clone());
                        }>
                        "Replace"
                    </button>
                    <button type="button" class="tc-btn tc-btn-sm" on:click=move |_| overwrite.set(None)>"Cancel"</button>
                </div>
            }
        })}
        <p class="tc-label" data-target="admin-import-proposal">
            {move || match w.proposed_from.get() {
                Some(name) => format!("Columns taken from the saved mapping {name}."),
                None => "Columns paired with fields of the same name. Check them before you continue.".into(),
            }}
        </p>
        <div data-target="admin-import-columns">
            {move || {
                let Some(entity) = w.entity.get() else { return view! { <span></span> }.into_any() };
                let Some(preview) = w.preview.get() else { return view! { <span></span> }.into_any() };
                let languages = crate::i18n::content_languages(&w.ctx);
                let custom_labels = w.custom_labels.get();
                // Through a memo: the rows are rebuilt when it flips, not on every field change.
                let by_reference = entity.key_optional_with_external_id && by_reference.get();
                preview.columns.iter().enumerate().map(|(i, col)| {
                    let sample = preview
                        .rows
                        .iter()
                        .filter_map(|r| r.get(i))
                        .find(|v| !v.trim().is_empty())
                        .cloned();
                    let select_id = format!("admin-import-field-{i}");
                    // Every field: a keyed family as all its members, a per-language family as
                    // the members the file column names and the member of every company language.
                    // The fields the header's parts suggest come first, in their own group.
                    let all_options = field_options(&entity, col, &languages);
                    let suggested = field_suggestions(&entity, col);
                    let suggested_options: Vec<ImportColumn> = suggested
                        .iter()
                        .filter_map(|f| all_options.iter().find(|c| c.name == *f).cloned())
                        .collect();
                    let options: Vec<ImportColumn> = all_options
                        .iter()
                        .filter(|c| !suggested.contains(&c.name))
                        .cloned()
                        .collect();
                    let hints: std::collections::HashMap<String, String> = entity
                        .columns
                        .iter()
                        .flat_map(|c| keyed_members(&entity, c))
                        .collect();
                    let offered: Vec<String> = all_options.iter().map(|c| c.name.clone()).collect();
                    let key_column = entity.key_column.clone();
                    let option_view = {
                        let custom_labels = custom_labels.clone();
                        move |c: ImportColumn| {
                                        let name = c.name.clone();
                                        let custom_label = custom_option_label(&name, &custom_labels);
                                        let name_sel = name.clone();
                                        let mut label = name.clone();
                                        if name == key_column {
                                            label.push_str(" (Key)");
                                        }
                                        if c.required && !(by_reference && name == key_column) {
                                            label.push_str(" *");
                                        }
                                        if let Some(hint) = hints.get(&name) {
                                            label = format!("{name}: {hint}");
                                        }
                                        if let Some(l) = custom_label {
                                            label = l;
                                        }
                                        view! {
                                            <option value=name selected=move || w.fields.with(|f| f.get(i).cloned().flatten().as_deref() == Some(name_sel.as_str()))>
                                                {label}
                                            </option>
                                        }
                        }
                    };
                    // A per-language field can be given in any ISO 639-1 language.
                    let families: Vec<String> = entity
                        .columns
                        .iter()
                        .filter(|c| c.per_language)
                        .map(|c| c.name.clone())
                        .collect();
                    let language_field = Memo::new(move |_| {
                        let field = w.fields.with(|f| f.get(i).cloned().flatten())?;
                        language_member(&families, &field)
                    });
                    let header_name = col.clone();
                    let new_field_column = col.clone();
                    let new_field_name = Signal::derive(move || format!(
                        "{} {new_field_column}",
                        crate::i18n::tr("imports.new_field.for", "New additional field for")
                    ));
                    let dup = move || {
                        let f = w.fields.with(|f| f.get(i).cloned().flatten());
                        f.filter(|f| check.with(|c| c.as_ref().is_some_and(|c| c.duplicates.contains(f))))
                    };
                    view! {
                        <div class="tc-form-grid" style="align-items: start; margin-bottom: var(--space-sm);" data-target=format!("admin-import-row-{i}")>
                            <div>
                                <strong>{col.clone()}</strong>
                                <span class="tc-label tc-block">
                                    {sample.map(|s| format!("Example: {s}")).unwrap_or_else(|| "\u{2014}".into())}
                                </span>
                            </div>
                            <div class="tc-field">
                                <label class="tc-label" for=select_id.clone()>{format!("Field for {col}")}</label>
                                <select id=select_id.clone() data-target=select_id class="tc-select"
                                    aria-invalid=move || dup().is_some().to_string()
                                    prop:value=move || w.fields.with(|f| f.get(i).cloned().flatten().unwrap_or_default())
                                    on:change=move |ev| {
                                        let v = event_target_value(&ev);
                                        w.set_field(i, (!v.is_empty()).then_some(v));
                                    }>
                                    <option value="" style="font-weight: bold;" selected=move || w.fields.with(|f| f.get(i).cloned().flatten().is_none())>"Ignore"</option>
                                    {(!suggested_options.is_empty()).then(|| view! {
                                        <optgroup label=crate::i18n::trs("imports.columns.suggested", "Suggested")
                                            data-target=format!("admin-import-suggested-{i}")>
                                            {suggested_options.clone().into_iter().map(option_view.clone()).collect_view()}
                                        </optgroup>
                                    })}
                                    {if suggested_options.is_empty() {
                                        options.into_iter().map(option_view.clone()).collect_view().into_any()
                                    } else {
                                        view! {
                                            <optgroup label=crate::i18n::trs("imports.columns.other_fields", "Other fields")>
                                                {options.into_iter().map(option_view.clone()).collect_view()}
                                            </optgroup>
                                        }.into_any()
                                    }}
                                    {move || {
                                        let chosen = w.fields.with(|fields| fields.get(i).cloned().flatten());
                                        chosen.filter(|name| !offered.contains(name)).map(|name| {
                                            let value = name.clone();
                                            view! { <option value=value selected=true>{name}</option> }
                                        })
                                    }}
                                </select>
                                {move || dup().map(|f| view! {
                                    <span class="tc-label tc-text-error">{format!("The field {f} is chosen for more than one column.")}</span>
                                })}
                                {move || language_field.get().map(|(family, code)| view! {
                                    <label class="tc-label" for=format!("admin-import-language-{i}")>
                                        {crate::i18n::trs("imports.columns.language", "Language")}
                                    </label>
                                    <select id=format!("admin-import-language-{i}")
                                        data-target=format!("admin-import-language-{i}") class="tc-select"
                                        on:change=move |ev| {
                                            w.set_field(i, Some(format!("{family}_{}", event_target_value(&ev))));
                                        }>
                                        {crate::i18n::language_choices().map(|(c, name)| view! {
                                            <option value=c selected=c == code>{format!("{c} \u{b7} {name}")}</option>
                                        }).collect_view()}
                                    </select>
                                })}
                                <button type="button" class="tc-btn tc-btn-sm"
                                    id=format!("admin-import-transform-{i}")
                                    data-target=format!("admin-import-transform-{i}")
                                    aria-haspopup="dialog"
                                    title=move || w.fields.with(|f| f.get(i).cloned().flatten().is_none())
                                        .then(|| crate::i18n::tr("imports.transform.needs_field", "Choose a field for this column first."))
                                    disabled=move || w.fields.with(|f| f.get(i).cloned().flatten().is_none())
                                    aria-label=move || format!(
                                        "{} {}: {}",
                                        crate::i18n::tr("imports.transform.title", "Change values of"),
                                        header_name.clone(),
                                        transform_summary(w, i),
                                    )
                                    on:click=move |_| editing.set(Some(i))>
                                    {move || transform_summary(w, i)}
                                </button>
                                <Show when=move || can_create_fields.get()
                                    && w.fields.with(|f| f.get(i).is_some_and(Option::is_none))>
                                    <button type="button" class="tc-btn tc-btn-sm"
                                        id=format!("admin-import-new-field-{i}")
                                        data-target=format!("admin-import-new-field-{i}")
                                        aria-haspopup="dialog"
                                        aria-label=new_field_name
                                        on:click=move |_| new_field.set(Some(i))>
                                        {crate::i18n::trs("imports.new_field.open", "New additional field…")}
                                    </button>
                                </Show>
                            </div>
                        </div>
                    }
                }).collect_view().into_any()
            }}
        </div>
        <p class="tc-label">"* Required for new records"</p>
        <Show when=move || w.entity.with(|e| e.as_ref().is_some_and(|e| e.external_refs))
            && (w.fields.with(|f| f.iter().flatten().any(|v| v == EXTERNAL_ID_FIELD))
                || w.fixed.with(|x| x.iter().any(|p| p.field == EXTERNAL_ID_FIELD)))>
            <label class="tc-field">
                <span class="tc-label">"Match rows on"</span>
                <select class="tc-select" data-target="admin-import-match-on"
                    prop:value=move || w.rules.with(|r| if r.match_on == MatchOn::ExternalId { "external_id" } else { "key" })
                    on:change=move |ev| {
                        let mode = if event_target_value(&ev) == EXTERNAL_ID_FIELD { MatchOn::ExternalId } else { MatchOn::Key };
                        w.rules.update(|r| r.match_on = mode);
                        w.match_edited.set_value(true);
                        w.proposed_from.set(None);
                        w.proposed_fields.set_value(None);
                    }>
                    <option value="key">"Record key"</option>
                    <option value="external_id">"External ID and source"</option>
                </select>
            </label>
        </Show>
        <p class="tc-label" data-target="admin-import-transform-help">
            {crate::i18n::trs(
                "imports.transform.column_help",
                "Change values converts what a column holds while importing (for example NET30 to 30, 31/12/2026 to a date, or another system's id to our code). Ignoring a column removes its changes.",
            )}
        </p>
        {move || editing.get().and_then(|index| transform_dialog(w, index, editing))}
        {move || new_field.get().and_then(|index| new_field_dialog(w, Some(index), new_field, new_fields))}
        {move || new_fields.get().then(|| new_field_dialog(w, None, new_field, new_fields)).flatten()}
        {move || w.entity.get().map(|entity| view! { <FixedValues w entity /> })}
        {move || w.preview.get().map(|preview| {
            let headers = preview.columns;
            view! { <RowRulesEditor w headers /> }
        })}
        {move || price_books.get().map(|(file_id, sheet, name_column, zone_column, fixed_zone)| {
            view! {
                <super::import_price_books::ImportPriceBooks file_id sheet name_column zone_column fixed_zone fixed_date />
            }
        })}
        <div role="status" aria-live="polite" data-target="admin-import-mapping-notes">
            {move || check.get().map(|c| {
                let keys = c.missing_keys.join(", ");
                view! {
                    {c.incomplete_reference.then(|| view! {
                        <p class="tc-text-error">"Map external_id and external_source together. The source can be a fixed value."</p>
                    })}
                    {(!c.missing_keys.is_empty()).then(|| view! {
                        <p class="tc-text-error" data-target="admin-import-key-missing">
                            {format!("Choose a file column or fixed value for the key field(s) {keys}: rows are matched on them.")}
                        </p>
                    })}
                    {rules_text(&w.sent_rules()).map(|text| view! {
                        <p data-target="admin-import-rules">{text}</p>
                    })}
                    {c.duplicates.iter().map(|f| view! {
                        <p class="tc-text-error">{format!("The field {f} is chosen for more than one column.")}</p>
                    }).collect_view()}
                    {c.unknown_custom.iter().map(|f| view! {
                        <p class="tc-text-error" data-target="admin-import-unknown-custom">
                            {format!("{} {f}", crate::i18n::tr("custom_fields.import.unknown", "There is no active additional field for"))}
                        </p>
                    }).collect_view()}
                    {move || {
                        let missing = w.missing_custom.get();
                        (!missing.is_empty()).then(|| view! {
                            <p class="tc-text-error" role="alert" data-target="admin-import-missing-custom">
                                {format!(
                                    "{} {}",
                                    crate::i18n::tr(
                                        "custom_fields.import.missing",
                                        "The saved mapping uses additional fields that no longer exist or are inactive, so those columns are set to Ignore and their fixed values are left out:",
                                    ),
                                    missing.join(", ")
                                )}
                            </p>
                        })
                    }}
                    {(!c.unmapped_required.is_empty()).then(|| view! {
                        <p>{format!("Needed to create new records: {}", c.unmapped_required.join(", "))}</p>
                    })}
                    {if c.unmapped.is_empty() {
                        view! { <p data-target="admin-import-all-mapped">"Every field has a column."</p> }.into_any()
                    } else {
                        view! { <p class="tc-label">{format!("Fields without a column: {}", c.unmapped.join(", "))}</p> }.into_any()
                    }}
                }
            })}
        </div>
    }
}

#[component]
fn CheckStep(w: Wizard) -> impl IntoView {
    let busy = move || {
        w.dry
            .with(|r| r.starting || r.job.as_ref().is_some_and(ImportJob::is_active))
    };
    view! {
        <p>"Large files run in the background. You can leave this page: the job appears in the history."</p>
        <Show when=move || w.entity.with(|entity| entity.as_ref().is_some_and(|e| e.key == "zone_prices"))>
            <p>
                <label>
                    <input type="checkbox" data-target="admin-import-skip-unmatched-products"
                        prop:checked=move || w.skip_unmatched_products.get()
                        disabled=busy
                        on:change=move |event| w.skip_unmatched_products.set(event_target_checked(&event)) />
                    " Skip rows with unmatched product codes"
                </label>
            </p>
        </Show>
        <div class="tc-toolbar">
            <button type="button" class="tc-btn tc-btn-primary" data-target="admin-import-run-check"
                disabled=move || busy() || !w.mapping_ok()
                on:click=move |_| w.run(true)>
                "Check the file"
            </button>
            <Show when=move || w.dry.with(|r| r.starting)>
                <span role="status">"Checking the file..."</span>
            </Show>
        </div>
        {move || w.dry.with(|r| r.error.clone()).map(|msg| view! {
            <div class="tc-alert-error" role="alert" data-target="admin-import-check-error">{msg}</div>
        })}
        <Show when=move || w.check_outdated()>
            <p role="status" style="color: var(--warning, var(--error));" data-target="admin-import-outdated">
                "The import settings changed after this check. Run the check again."
            </p>
        </Show>
        <Show when=move || w.transforms.with(|t| t.iter().any(Option::is_some))>
            <p class="tc-label" data-target="admin-import-transform-errors-help">
                {crate::i18n::trs(
                    "imports.transform.errors_help",
                    "A problem with changed values names the column of your file and the value it could not change.",
                )}
            </p>
        </Show>
        {move || w.dry.with(|r| r.job.clone()).map(|job| view! {
            <JobOutcome job planned=true on_cancel=Callback::new(move |_| w.cancel(true)) wizard=w prefix="admin-import-check" />
        })}
    }
}

#[component]
fn ApplyStep(w: Wizard) -> impl IntoView {
    let confirming = RwSignal::new(false);
    let started = move || w.apply.with(|r| r.job.is_some() || r.starting);
    let busy = move || {
        w.apply
            .with(|r| r.starting || r.job.as_ref().is_some_and(ImportJob::is_active))
    };
    view! {
        <Show when=move || !started()>
            <Show when=move || !w.checked_clean()>
                <p>"Importing is possible after a check without problems."</p>
            </Show>
            <button type="button" class="tc-btn tc-btn-primary" data-target="admin-import-apply"
                disabled=move || !w.checked_clean()
                on:click=move |_| confirming.set(true)>
                "Import now"
            </button>
        </Show>
        {move || (confirming.get() && !started()).then(|| {
            let entity = w.entity.with(|e| e.as_ref().map(|e| entity_label(&e.key).to_string()).unwrap_or_default());
            let (created, updated) = w.dry.with(|r| r.job.as_ref().map(|j| (j.created, j.updated)).unwrap_or((0, 0)));
            view! {
                <div class="tc-card tc-mt-sm" role="alertdialog" aria-labelledby="admin-import-confirm-title" data-target="admin-import-apply-confirm-box">
                    <h4 id="admin-import-confirm-title" class="tc-mt-0">{format!("Import {entity}?")}</h4>
                    <p>{format!("{created} will be created and {updated} updated. This changes data.")}</p>
                    <Show when=move || !w.checked_clean()>
                        <p role="status" class="tc-text-error" data-target="admin-import-apply-confirm-stale">
                            "The settings changed after the check. Run the check again before importing."
                        </p>
                    </Show>
                    <div class="tc-toolbar">
                        <button type="button" class="tc-btn tc-btn-primary" data-target="admin-import-apply-confirm"
                            disabled=move || !w.checked_clean()
                            on:click=move |_| {
                                if !w.checked_clean() {
                                    return;
                                }
                                confirming.set(false);
                                w.run(false);
                            }>
                            "Import"
                        </button>
                        <button type="button" class="tc-btn" on:click=move |_| confirming.set(false)>"Cancel"</button>
                    </div>
                </div>
            }
        })}
        <Show when=move || w.apply.with(|r| r.starting)>
            <p role="status">"Importing..."</p>
        </Show>
        {move || w.apply.with(|r| r.error.clone()).map(|msg| view! {
            <div class="tc-alert-error" role="alert" data-target="admin-import-apply-error">{msg}</div>
        })}
        {move || w.apply.with(|r| r.job.clone()).map(|job| view! {
            <JobOutcome job planned=false on_cancel=Callback::new(move |_| w.cancel(false)) prefix="admin-import-apply" />
        })}
        <Show when=move || w.apply.with(|r| r.job.is_some()) && !busy()>
            <button type="button" class="tc-btn tc-mt-sm" data-target="admin-import-another"
                on:click=move |_| w.reset()>
                "Import another file"
            </button>
        </Show>
    }
}

/// The most runs one history request may ask for (the API's cap).
const MAX_JOBS_PER_REQUEST: i64 = 200;

/// Appends the runs of `page` that `list` does not hold yet: the offsets of the history shift
/// when runs are added meanwhile, so a later page can repeat earlier runs.
pub(crate) fn push_unique(list: &mut Vec<ImportJob>, page: Vec<ImportJob>) {
    for job in page {
        if !list.iter().any(|j| j.id == job.id) {
            list.push(job);
        }
    }
}

/// The `(offset, limit)` requests that cover the newest `want` runs within the API's cap.
pub(crate) fn history_batches(want: i64) -> Vec<(i64, i64)> {
    let mut out = Vec::new();
    let mut offset = 0;
    while offset < want {
        let limit = (want - offset).min(MAX_JOBS_PER_REQUEST);
        out.push((offset, limit));
        offset += limit;
    }
    out
}

/// The newest `want` runs (fewer when there are not that many) and the total. The API has no
/// stable cursor, only offsets: the whole range is read again in batches, and read once more when
/// the total changed between batches (runs added or removed meanwhile).
async fn fetch_history(
    c: tradocraft_api_client::Client,
    want: i64,
) -> Result<(Vec<ImportJob>, i64), tradocraft_api_client::ApiError> {
    let mut attempt = 0;
    'attempt: loop {
        attempt += 1;
        let mut items = Vec::new();
        let mut total = None;
        for (offset, limit) in history_batches(want) {
            let page = c
                .list_import_jobs(&ListImportJobsParams {
                    limit: Some(limit),
                    offset: Some(offset),
                    ..ListImportJobsParams::default()
                })
                .await?;
            if attempt < 3 && total.is_some_and(|t| t != page.total) {
                continue 'attempt;
            }
            total = Some(page.total);
            let short = (page.items.len() as i64) < limit;
            push_unique(&mut items, page.items);
            if short {
                break;
            }
        }
        return Ok((items, total.unwrap_or(0)));
    }
}

/// The runs of the company, newest first, refreshed while one is queued or running.
#[component]
fn JobHistory() -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let jobs = RwSignal::new(Option::<Vec<ImportJob>>::None);
    let total = RwSignal::new(0_i64);
    let error = RwSignal::new(Option::<String>::None);
    let loading = RwSignal::new(false);
    let seq = StoredValue::new(0_u64);
    // How many runs the last request asked for: Retry repeats exactly that request, so a failed
    // "Load more" is not lost.
    let wanted = StoredValue::new(PAGE_SIZE);
    let selected = RwSignal::new(Option::<Uuid>::None);

    #[derive(Clone, Copy)]
    struct History {
        ctx: AppContext,
        jobs: RwSignal<Option<Vec<ImportJob>>>,
        total: RwSignal<i64>,
        error: RwSignal<Option<String>>,
        loading: RwSignal<bool>,
        seq: StoredValue<u64>,
        wanted: StoredValue<i64>,
    }

    impl History {
        fn shown(self) -> i64 {
            self.jobs
                .with_untracked(|j| j.as_ref().map(Vec::len).unwrap_or(0)) as i64
        }

        fn has_active(self) -> bool {
            self.jobs.with_untracked(|j| {
                j.as_ref()
                    .is_some_and(|j| j.iter().any(ImportJob::is_active))
            })
        }

        /// Loads the newest `want` runs (the whole range on screen, in batches), replacing the
        /// list, and follows active jobs; a failed refresh while a job is active is tried again
        /// after a while. Every start drops the answers and timers of earlier ones.
        fn load(self, want: i64) {
            let want = want.max(PAGE_SIZE);
            let my = bump(self.seq);
            self.wanted.set_value(want);
            self.loading.set(true);
            spawn_api(
                self.ctx,
                move |c| fetch_history(c, want),
                move |res| {
                    if !is_current(self.seq, my) || !set_alive(self.loading, false) {
                        return;
                    }
                    let follow = match res {
                        Ok((items, total)) => {
                            let active = items.iter().any(ImportJob::is_active);
                            self.error.set(None);
                            self.total.set(total);
                            self.jobs.set(Some(items));
                            active
                        }
                        Err(err) => {
                            self.error.set(Some(err.user_message()));
                            self.has_active()
                        }
                    };
                    if follow {
                        set_timeout(
                            move || {
                                if is_current(self.seq, my) {
                                    self.load(self.shown().max(want));
                                }
                            },
                            HISTORY_REFRESH,
                        );
                    }
                },
            );
        }
    }

    let h = History {
        ctx,
        jobs,
        total,
        error,
        loading,
        seq,
        wanted,
    };
    let reload = move || h.load(h.shown());
    let retry = move || h.load(wanted.try_get_value().unwrap_or(PAGE_SIZE));
    reload();

    // The next page is read together with the pages on screen, so runs added meanwhile neither
    // repeat nor push older ones out of reach.
    let load_more = move |_| h.load(h.shown() + PAGE_SIZE);

    view! {
        <div data-target="admin-import-history">
            <div class="tc-page-header tc-mb-sm">
                <h3 class="tc-m-0">"History"</h3>
                <button type="button" class="tc-btn" data-target="admin-import-history-refresh"
                    disabled=move || loading.get() on:click=move |_| reload()>
                    "Refresh"
                </button>
            </div>
            {move || error.get().map(|msg| view! {
                <div class="tc-alert-error" role="alert">
                    {msg}
                    " "
                    <button type="button" class="tc-btn tc-btn-sm" data-target="admin-import-history-retry" disabled=move || loading.get() on:click=move |_| retry()>"Retry"</button>
                </div>
            })}
            {move || selected.get().map(|id| view! { <JobDetail id on_close=Callback::new(move |_| selected.set(None)) on_changed=Callback::new(move |_| reload()) /> })}
            {move || match jobs.get() {
                None => view! { <p class="tc-label">"Loading..."</p> }.into_any(),
                Some(list) if list.is_empty() => view! { <p data-target="admin-import-history-empty">"No imports yet."</p> }.into_any(),
                Some(list) => view! {
                    <ul class="tc-unstyled-list" data-target="admin-import-jobs">
                        {list.into_iter().map(|j| {
                            let id = j.id;
                            let mut meta = vec![
                                entity_label(&j.entity).to_string(),
                                if j.dry_run { "Check only".to_string() } else { "Imported".to_string() },
                                format_when(j.created_at),
                            ];
                            if let Some(n) = &j.requested_by_name {
                                meta.push(format!("By {n}"));
                            }
                            let counts = (j.status == "done" && j.error_count == 0).then(|| if j.dry_run {
                                format!("{} to create, {} to update, {} unchanged", j.created, j.updated, j.unchanged)
                            } else {
                                format!("{} created, {} updated, {} unchanged", j.created, j.updated, j.unchanged)
                            });
                            view! {
                                <li class="tc-card tc-mb-sm" data-target=format!("admin-import-job-{id}")>
                                    <button type="button" class="tc-btn tc-btn-ghost" style="width: 100%; text-align: left; display: block;"
                                        data-target="admin-import-history-open"
                                        aria-label=format!("Details of the import of {}", j.filename)
                                        on:click=move |_| selected.set(Some(id))>
                                        <strong>{j.filename.clone()}</strong>
                                        <span class="tc-label tc-block">{meta.join(" \u{b7} ")}</span>
                                        <span class=status_badge(&j) data-target="admin-import-history-status">{job_status_label(&j)}</span>
                                        {counts.map(|c| view! { <span class="tc-label tc-block" data-target="admin-import-history-counts">{c}</span> })}
                                    </button>
                                </li>
                            }
                        }).collect_view()}
                    </ul>
                }.into_any(),
            }}
            <Show when=move || jobs.with(|j| j.as_ref().is_some_and(|j| (j.len() as i64) < total.get()))>
                <button type="button" class="tc-btn" data-target="admin-import-history-more" disabled=move || loading.get() on:click=load_more>
                    "Load more"
                </button>
            </Show>
        </div>
    }
}

/// One run in full, followed while it is queued or running, with Cancel while it is queued.
#[component]
fn JobDetail(id: Uuid, on_close: Callback<()>, on_changed: Callback<()>) -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let job = RwSignal::new(Option::<ImportJob>::None);
    let error = RwSignal::new(Option::<String>::None);
    let seq = StoredValue::new(0_u64);

    fn load(
        ctx: AppContext,
        id: Uuid,
        job: RwSignal<Option<ImportJob>>,
        error: RwSignal<Option<String>>,
        seq: StoredValue<u64>,
    ) {
        let my = bump(seq);
        spawn_api(
            ctx,
            move |c| async move { c.get_import_job(id).await },
            move |res| {
                if seq.try_get_value() != Some(my) {
                    return;
                }
                let follow = match res {
                    Ok(j) => {
                        let active = j.is_active();
                        error.set(None);
                        job.set(Some(j));
                        active
                    }
                    // A failed refresh of an active job (a network blip) is tried again.
                    Err(err) => {
                        error.set(Some(err.user_message()));
                        job.with_untracked(|j| j.as_ref().is_some_and(ImportJob::is_active))
                    }
                };
                if follow {
                    set_timeout(
                        move || {
                            if is_current(seq, my) {
                                load(ctx, id, job, error, seq);
                            }
                        },
                        HISTORY_REFRESH,
                    );
                }
            },
        );
    }
    load(ctx, id, job, error, seq);

    let cancel = Callback::new(move |_| {
        spawn_api(
            ctx,
            move |c| async move { c.cancel_import_job(id).await },
            move |res| {
                // A 409 means the worker took it meanwhile; either way show what the job is now.
                if let Err(err) = &res
                    && !set_alive(error, Some(err.user_message()))
                {
                    return;
                }
                if seq.try_get_value().is_some() {
                    load(ctx, id, job, error, seq);
                    if res.is_ok() {
                        on_changed.run(());
                    }
                }
            },
        );
    });

    view! {
        <div class="tc-card tc-mb-md" role="region" aria-labelledby="admin-import-detail-title" data-target="admin-import-detail">
            <div class="tc-page-header tc-mb-sm">
                <h4 id="admin-import-detail-title" class="tc-m-0">"Import details"</h4>
                <button type="button" class="tc-btn tc-btn-sm" data-target="admin-import-detail-close" on:click=move |_| on_close.run(())>"Close"</button>
            </div>
            {move || error.get().map(|msg| view! {
                <div class="tc-alert-error" role="alert">
                    {msg}
                    " "
                    <button type="button" class="tc-btn tc-btn-sm" on:click=move |_| load(ctx, id, job, error, seq)>"Retry"</button>
                </div>
            })}
            {move || match job.get() {
                None => view! { <p class="tc-label">"Loading..."</p> }.into_any(),
                Some(j) => {
                    let rows = [
                        ("What do you import?", Some(entity_label(&j.entity).to_string())),
                        ("Sheet", j.sheet.clone()),
                        ("Status", Some(if j.dry_run { "Check only".to_string() } else { "Imported".to_string() })),
                        ("By", j.requested_by_name.clone()),
                        ("Date", Some(format_when(j.created_at))),
                    ];
                    let planned = j.dry_run;
                    view! {
                        <p><strong>{j.filename.clone()}</strong></p>
                        <dl class="tc-m-0 tc-mb-sm">
                            {rows.into_iter().filter_map(|(label, value)| value.map(|v| view! {
                                <div><dt style="display: inline; font-weight: 600;">{format!("{label}: ")}</dt><dd style="display: inline; margin: 0;">{v}</dd></div>
                            })).collect_view()}
                        </dl>
                        <JobOutcome job=j planned on_cancel=cancel prefix="admin-import-detail" />
                    }.into_any()
                }
            }}
        </div>
    }
}

#[component]
pub fn ImportsSection() -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let fb = Feedback::new();
    provide_context(fb);
    let w = Wizard::new(ctx, fb);
    w.load_entities();
    let history = RwSignal::new(false);

    let file_done = Signal::derive(move || w.file.with(Option::is_some));
    let columns_ready = Signal::derive(move || w.mappable());
    let check_ready = Signal::derive(move || w.mapping_ok());
    let checked_clean = Signal::derive(move || w.checked_clean());
    // A valid mapping with a check opens the step for a new import; a running import keeps it
    // open (progress and Cancel) whatever happens to the mapping.
    let apply_active = Signal::derive(move || {
        (w.mapping_ok() && w.dry.with(|r| r.job.is_some()))
            || w.apply
                .with(|r| r.starting || r.job.as_ref().is_some_and(ImportJob::is_active))
    });
    let applied = Signal::derive(move || {
        w.apply
            .with(|r| r.job.as_ref().is_some_and(|j| j.status == "done"))
    });

    view! {
        <section data-target="admin-import" aria-labelledby="admin-import-title">
            <h2 id="admin-import-title" class="tc-page-title tc-fs-18">"Import"</h2>
            <div class="tc-inline-tabs tc-mb-md" role="group" aria-label="Import view" data-target="admin-import-view">
                <button type="button" data-target="admin-import-view-new"
                    class=move || if history.get() { "tc-inline-tab-btn" } else { "tc-inline-tab-btn tc-inline-tab-active" }
                    aria-pressed=move || (!history.get()).to_string()
                    on:click=move |_| history.set(false)>
                    "New import"
                </button>
                <button type="button" data-target="admin-import-view-history"
                    class=move || if history.get() { "tc-inline-tab-btn tc-inline-tab-active" } else { "tc-inline-tab-btn" }
                    aria-pressed=move || history.get().to_string()
                    on:click=move |_| history.set(true)>
                    "History"
                </button>
            </div>
            <FeedbackView fb prefix="admin-import" />
            <div style:display=move || if history.get() { "none" } else { "block" }>
                <super::import_scripts::ImportScripts history=history.read_only() />
            </div>
            <Show when=move || history.get()>
                <JobHistory />
            </Show>
            // The wizard stays mounted while the history is shown, so its state and polling survive.
            <div style:display=move || if history.get() { "none" } else { "block" } style="max-width: 960px;">
                <Step number=1 title="File" done=file_done active=Signal::derive(|| true)>
                    <FileStep w />
                </Step>
                <Step number=2 title="What and where" done=columns_ready active=file_done>
                    <WhatStep w />
                </Step>
                <Step number=3 title="Columns" done=check_ready active=columns_ready>
                    <MappingStep w />
                </Step>
                <Step number=4 title="Check" done=checked_clean active=check_ready>
                    <CheckStep w />
                </Step>
                <Step number=5 title="Import" done=applied active=apply_active>
                    <ApplyStep w />
                </Step>
            </div>
        </section>
    }
}

#[cfg(test)]
mod tests {
    use chrono::DateTime;
    use tradocraft_api_client::imports::{
        ColumnKind, ImportColumn, Lookup, Otherwise, Translate, TranslateEntry,
    };

    use super::*;

    fn entity() -> ImportDescription {
        let col = |name: &str, required: bool| ImportColumn {
            name: name.into(),
            kind: ColumnKind::Text,
            required,
            per_language: false,
            per_key: false,
        };
        ImportDescription {
            key: "customers".into(),
            audit_entity: "customer".into(),
            key_column: "code".into(),
            key_columns: vec!["code".into()],
            file_stem: "customers".into(),
            columns: vec![col("code", true), col("name", true), col("city", false)],
            required_any: vec![],
            external_refs: false,
            key_optional_with_external_id: false,
            families: Vec::new(),
            custom_fields: None,
        }
    }

    fn mapping(name: &str, pairs: &[(&str, &str)]) -> ImportMapping {
        ImportMapping {
            id: Uuid::new_v4(),
            entity: "customers".into(),
            name: name.into(),
            columns: pairs
                .iter()
                .map(|(c, f)| ColumnPair::column(c.to_string(), f.to_string()))
                .collect(),
            filters: Vec::new(),
            on_duplicate: Default::default(),
            created_at: DateTime::UNIX_EPOCH,
            updated_at: DateTime::UNIX_EPOCH,
            match_on: Default::default(),
        }
    }

    fn header(cols: &[&str]) -> Vec<String> {
        cols.iter().map(|c| c.to_string()).collect()
    }

    fn some(f: &str) -> Option<String> {
        Some(f.to_string())
    }

    #[test]
    fn pairs_by_name_case_insensitively_and_once() {
        let fields = same_name_fields(&header(&[" Code ", "NAME", "name", "extra"]), &entity());
        assert_eq!(fields, vec![some("code"), some("name"), None, None]);
    }

    #[test]
    fn prefers_the_saved_mapping_covering_most_columns() {
        let h = header(&["Klantnr", "Naam", "Stad"]);
        let small = mapping("small", &[("klantnr", "code")]);
        let big = mapping("big", &[("Klantnr", "code"), ("naam", "name")]);
        let misfit = mapping("misfit", &[("Klantnr", "code"), ("Land", "country")]);
        let saved = [small, big, misfit];
        assert_eq!(best_saved_mapping(&h, &saved).unwrap().name, "big");
        let (fields, from) = propose_mapping(&h, &entity(), &saved);
        assert_eq!(fields, vec![some("code"), some("name"), None]);
        assert_eq!(from.as_deref(), Some("big"));
        let (fields, from) = propose_mapping(&header(&["code", "name"]), &entity(), &[]);
        assert_eq!(fields, vec![some("code"), some("name")]);
        assert_eq!(from, None);
    }

    #[test]
    fn saved_mapping_skips_vanished_fields() {
        let m = mapping("m", &[("A", "code"), ("B", "gone"), ("a", "name")]);
        assert_eq!(
            fields_from_mapping(&header(&["a", "b"]), &entity(), &m),
            vec![some("code"), None]
        );
    }

    fn custom_def(key: &str, kind: CustomFieldKind, active: bool) -> CustomFieldDefinition {
        CustomFieldDefinition {
            id: Uuid::nil(),
            entity: CustomFieldEntity::Customer,
            key: key.into(),
            labels: std::collections::BTreeMap::from([("en".to_string(), format!("Label {key}"))]),
            kind,
            options: Vec::new(),
            sort_order: 0,
            active,
        }
    }

    fn entity_with_custom() -> ImportDescription {
        let mut e = entity();
        e.custom_fields = Some("customer".into());
        with_custom_fields(
            e,
            &[
                custom_def("service_region", CustomFieldKind::Text, true),
                custom_def("max_weight", CustomFieldKind::Number, true),
                custom_def("retired", CustomFieldKind::Text, false),
            ],
        )
    }

    #[test]
    fn custom_fields_join_the_entity_after_its_own_fields() {
        assert_eq!(custom_entity(&entity()), None);
        let e = entity_with_custom();
        assert_eq!(custom_entity(&e), Some(CustomFieldEntity::Customer));
        let names: Vec<&str> = e.columns.iter().map(|c| c.name.as_str()).collect();
        // Ordered by sort order then key; the inactive one is not offered.
        assert_eq!(
            names,
            ["code", "name", "city", "cf_max_weight", "cf_service_region"]
        );
        assert_eq!(e.columns[3].kind, ColumnKind::Decimal);
        assert!(!e.columns[3].required);
        assert!(is_field(&e, "cf_service_region"));
        assert!(!is_field(&e, "cf_retired"));
        assert!(!is_field(&e, "cf_unknown"));
    }

    #[test]
    fn headers_naming_a_custom_field_are_paired() {
        let e = entity_with_custom();
        let fields = same_name_fields(&header(&["Code", "CF_Service_Region", "cf_retired"]), &e);
        assert_eq!(fields, vec![some("code"), some("cf_service_region"), None]);
    }

    #[test]
    fn dropdown_labels_show_the_label_and_the_field() {
        let labels = custom_field_labels(
            &[
                custom_def("service_region", CustomFieldKind::Text, true),
                custom_def("retired", CustomFieldKind::Text, false),
            ],
            "en",
        );
        assert_eq!(labels.len(), 1);
        assert_eq!(
            custom_option_label("cf_service_region", &labels).as_deref(),
            Some("Label service_region (cf_service_region)")
        );
        assert_eq!(custom_option_label("code", &labels), None);
    }

    #[test]
    fn a_saved_mapping_with_a_removed_custom_field_is_reported() {
        let e = entity_with_custom();
        let m = mapping(
            "m",
            &[("A", "code"), ("B", "cf_service_region"), ("C", "cf_gone")],
        );
        assert_eq!(unknown_custom_in_mapping(&e, &m), vec!["cf_gone"]);
        // The pair is left out of the fields, and the check refuses one chosen anyway.
        assert_eq!(
            fields_from_mapping(&header(&["a", "b", "c"]), &e, &m),
            vec![some("code"), some("cf_service_region"), None]
        );
        let c = check_mapping(&[some("code"), some("cf_gone")], &[], &e, MatchOn::Key);
        assert_eq!(c.unknown_custom, vec!["cf_gone"]);
        assert!(c.blocked());
        let ok = check_mapping(
            &[some("code"), some("cf_service_region")],
            &[],
            &e,
            MatchOn::Key,
        );
        assert!(ok.unknown_custom.is_empty() && !ok.blocked());
    }

    #[test]
    fn check_finds_missing_key_duplicates_and_unmapped() {
        let c = check_mapping(
            &[some("name"), some("name"), None],
            &[],
            &entity(),
            MatchOn::Key,
        );
        assert_eq!(c.missing_keys, ["code"]);
        assert_eq!(c.duplicates, vec!["name"]);
        assert_eq!(c.unmapped, vec!["code", "city"]);
        assert_eq!(c.unmapped_required, vec!["code"]);
        assert!(c.blocked());
        let ok = check_mapping(
            &[some("code"), some("name"), some("city")],
            &[],
            &entity(),
            MatchOn::Key,
        );
        assert!(!ok.blocked() && ok.unmapped.is_empty());
    }

    #[test]
    fn identity_header_sends_no_columns() {
        let h = header(&["code", "name"]);
        assert_eq!(
            columns_to_send(&h, &[some("code"), some("name")], &[], &[]),
            None
        );
        let pairs =
            columns_to_send(&header(&["Klantnr", "x"]), &[some("code"), None], &[], &[]).unwrap();
        assert_eq!(pairs.len(), 1);
        assert_eq!(pairs[0].column.as_deref(), Some("Klantnr"));
        // Ignoring a column is not the identity either.
        assert!(columns_to_send(&h, &[some("code"), None], &[], &[]).is_some());
    }

    #[test]
    fn signature_changes_with_every_setting() {
        let id = Uuid::nil();
        let none = RowRules::default();
        let a = run_signature(id, "customers", None, None, &none, false);
        assert_ne!(a, run_signature(id, "products", None, None, &none, false));
        assert_ne!(
            a,
            run_signature(id, "customers", Some("Sheet1"), None, &none, false)
        );
        let pairs = [ColumnPair::column("A", "code")];
        assert_ne!(
            a,
            run_signature(id, "customers", None, Some(&pairs), &none, false)
        );
        assert_eq!(a, run_signature(id, "customers", None, None, &none, false));
        assert_ne!(
            run_signature(id, "zone_prices", None, None, &none, false),
            run_signature(id, "zone_prices", None, None, &none, true)
        );
        // So do the rules for rows: a check for other ones does not allow the import.
        let filtered = RowRules {
            filters: vec![filter("city", FilterOp::Equals, Some("Gent"))],
            ..RowRules::default()
        };
        assert_ne!(
            a,
            run_signature(id, "customers", None, None, &filtered, false)
        );
        let last = RowRules {
            on_duplicate: OnDuplicate::Last,
            ..RowRules::default()
        };
        assert_ne!(a, run_signature(id, "customers", None, None, &last, false));
        let external = RowRules {
            match_on: MatchOn::ExternalId,
            ..RowRules::default()
        };
        assert_ne!(
            a,
            run_signature(id, "customers", None, None, &external, false)
        );
    }

    fn filter(column: &str, op: FilterOp, value: Option<&str>) -> RowFilter {
        RowFilter {
            column: column.into(),
            op,
            value: value.map(Into::into),
        }
    }

    #[test]
    fn a_saved_mapping_brings_its_rules_for_rows() {
        let mut m = mapping("rules", &[("code", "code")]);
        m.filters = vec![
            filter("City", FilterOp::Equals, Some("Gent")),
            // The file has no such column: left out.
            filter("gone", FilterOp::NotEmpty, None),
        ];
        m.on_duplicate = OnDuplicate::First;
        m.match_on = MatchOn::ExternalId;
        let rules = rules_from_mapping(&m, &header(&[" city ", "code"]));
        assert_eq!(
            rules,
            RowRules {
                filters: vec![filter("City", FilterOp::Equals, Some("Gent"))],
                on_duplicate: OnDuplicate::First,
                match_on: MatchOn::ExternalId,
            }
        );
        assert_eq!(
            rules_from_mapping(&mapping("plain", &[]), &[]),
            RowRules::default()
        );
        // Matching on external ids is sent only while external_id has a column or a value.
        let sent = rules_to_send(&rules, &[some("code")], &[]);
        assert_eq!(sent.match_on, MatchOn::Key);
        assert_eq!(sent.filters, rules.filters);
        assert_eq!(sent.on_duplicate, OnDuplicate::First);
        let sent = rules_to_send(&rules, &[some("code"), some("external_id")], &[]);
        assert_eq!(sent.match_on, MatchOn::ExternalId);
        let sent = rules_to_send(&rules, &[some("code")], &[value("X", "external_id")]);
        assert_eq!(sent.match_on, MatchOn::ExternalId);
        // They are shown, as they are not edited here.
        assert_eq!(rules_text(&RowRules::default()), None);
        assert_eq!(
            rules_text(&RowRules {
                filters: vec![
                    filter("City", FilterOp::Equals, Some("Gent")),
                    filter("name", FilterOp::Empty, None),
                ],
                ..rules.clone()
            })
            .as_deref(),
            Some(
                "Row rules: rows are skipped where City is Gent or name is empty; \
                 of rows with the same key the first is used; rows are matched on their external id."
            )
        );
    }

    fn job(n: u8) -> ImportJob {
        serde_json::from_str(&format!(
            r#"{{"id":"00000000-0000-0000-0000-0000000000{n:02}","entity":"customers","filename":"c.csv",
            "format":"csv","dry_run":true,"status":"done","total_rows":0,"processed_rows":0,
            "created":0,"updated":0,"unchanged":0,"error_count":0,"errors":[],
            "created_at":"2026-11-26T10:00:00Z"}}"#
        ))
        .unwrap()
    }

    #[test]
    fn history_batches_stay_within_the_cap() {
        assert_eq!(history_batches(50), vec![(0, 50)]);
        assert_eq!(history_batches(200), vec![(0, 200)]);
        assert_eq!(history_batches(450), vec![(0, 200), (200, 200), (400, 50)]);
        assert!(history_batches(0).is_empty());
    }

    #[test]
    fn shifted_pages_do_not_repeat_runs() {
        let mut list = vec![job(1), job(2)];
        push_unique(&mut list, vec![job(2), job(3)]);
        let ids: Vec<_> = list.iter().map(|j| j.id.as_u128()).collect();
        assert_eq!(ids, vec![1, 2, 3]);
    }

    #[test]
    fn a_refused_value_is_left_empty_or_its_row_left_out() {
        let error = StoredError {
            row: 3,
            column: Some("vat_number".into()),
            message: "bad".into(),
            file_column: Some("VAT".into()),
            value: Some("BE0".into()),
        };
        let condition = leave_row_filter(&error).unwrap();
        assert_eq!(condition, filter("VAT", FilterOp::Equals, Some("BE0")));
        assert!(has_filter(
            &[filter("vat", FilterOp::Equals, Some("be0"))],
            &condition
        ));
        let first = blanked_change(None, "BE0").unwrap().unwrap();
        assert_eq!(blanked_change(Some(&first), "be0"), Some(None));
        let greek = blanked_change(None, "ΟΔΟΣ").unwrap().unwrap();
        assert_eq!(blanked_change(Some(&greek), "οδοσ"), Some(None));
        let yes = StoredError {
            value: Some("Yes".into()),
            ..error.clone()
        };
        assert_eq!(leave_row_filter(&yes), None);
        let date = ColumnTransform::Date("DD/MM/YYYY".into());
        assert_eq!(blanked_change(Some(&date), "x"), None);
        assert_eq!(blanked_change(None, &"x".repeat(201)), None);
    }

    #[test]
    fn status_labels_tell_errors_apart() {
        let mut j: ImportJob = serde_json::from_str(
            r#"{"id":"00000000-0000-0000-0000-000000000001","entity":"customers","filename":"c.csv",
            "format":"csv","dry_run":true,"status":"done","total_rows":2,"processed_rows":2,
            "created":1,"updated":1,"unchanged":0,"error_count":0,"errors":[],
            "created_at":"2026-11-26T10:00:00Z"}"#,
        )
        .unwrap();
        assert_eq!(job_status_label(&j), "Done");
        j.error_count = 3;
        assert_eq!(job_status_label(&j), "Done with 3 errors");
        j.status = "queued".into();
        assert!(j.is_active());
        assert_eq!(job_status_label(&j), "Queued");
    }

    #[test]
    fn a_keyed_family_offers_its_members_and_pairs_technical_columns() {
        use tradocraft_api_client::imports::{ColumnFamily, FamilyMember};
        let mut e = entity();
        e.columns.push(ImportColumn {
            name: "attr".into(),
            kind: ColumnKind::Text,
            required: false,
            per_language: false,
            per_key: true,
        });
        e.families = vec![ColumnFamily {
            prefix: "attr".into(),
            members: vec![FamilyMember {
                key: "kw".into(),
                label: "Power".into(),
                hint: "number (kW)".into(),
            }],
        }];
        let attr = e.columns.last().unwrap().clone();
        assert_eq!(
            keyed_members(&e, &attr),
            vec![(
                "attr_kw".to_string(),
                "Power \u{2014} number (kW)".to_string()
            )]
        );
        // By field name, by key and by label; an undefined key is not a field.
        for header in ["attr_kw", "KW", " power "] {
            assert_eq!(
                keyed_field(&e, header).as_deref(),
                Some("attr_kw"),
                "{header}"
            );
        }
        assert_eq!(keyed_field(&e, "attr_ip"), None);
        assert!(is_field(&e, "attr_kw"));
        assert!(!is_field(&e, "attr_ip"));
        assert!(!is_field(&e, "attr"));
        let header: Vec<String> = vec!["Power".into(), "attr_kw".into()];
        let paired = same_name_fields(&header, &e);
        assert_eq!(
            paired,
            vec![Some("attr_kw".to_string()), None],
            "paired once"
        );
    }

    #[test]
    fn a_per_language_family_takes_the_member_the_file_names() {
        let mut e = entity();
        e.columns.push(ImportColumn {
            name: "name".into(),
            kind: ColumnKind::Text,
            required: false,
            per_language: true,
            per_key: false,
        });
        let family = e.columns.last().unwrap().clone();
        assert_eq!(family_field(&family, " Name_FR "), Some("name_fr".into()));
        assert_eq!(family_field(&family, "name"), None);
        assert_eq!(family_field(&family, "name_fra"), None);
        let named = |h: &str| super::super::import_columns::family_members_named(&family, h);
        assert_eq!(named(" Product_name_EN "), ["name_en"]);
        assert_eq!(named("title_pricelist_nl"), ["name_nl"]);
        assert!(named("description_xx").is_empty());
        assert!(named("description").is_empty());
        // A member named by its parts is paired once, and only when no other column has it.
        let parts = [
            "code".to_string(),
            "ITEM_NAME_EN_OLD".to_string(),
            "title_fr".to_string(),
        ];
        assert_eq!(
            same_name_fields(&parts, &e),
            [Some("code".into()), Some("name_en".into()), None]
        );
        let twice = [
            "ITEM_NAME_EN_OLD".to_string(),
            "ITEM_NAME_EN_NEW".to_string(),
        ];
        assert_eq!(same_name_fields(&twice, &e), [None, None]);
        // A column that names two members still competes for each of them.
        let competing = [
            "ITEM_NAME_EN_OLD".to_string(),
            "item_name_en_fr".to_string(),
        ];
        assert_eq!(same_name_fields(&competing, &e), [None, None]);
        let other = [
            "ITEM_NAME_EN_OLD".to_string(),
            "item_name_fr_de".to_string(),
        ];
        assert_eq!(same_name_fields(&other, &e), [Some("name_en".into()), None]);
        let exact = ["name_en".to_string(), "ITEM_NAME_EN_OLD".to_string()];
        assert_eq!(same_name_fields(&exact, &e), [Some("name_en".into()), None]);
        let header = [
            "code".to_string(),
            "name_it".to_string(),
            "name".to_string(),
        ];
        assert_eq!(
            same_name_fields(&header, &e),
            [
                Some("code".into()),
                Some("name_it".into()),
                Some("name".into())
            ]
        );
        let check = check_mapping(&[Some("code".into())], &[], &e, MatchOn::Key);
        assert!(check.missing_keys.is_empty());
        // The family is never "unmapped": a file has any number of its members.
        assert_eq!(check.unmapped, ["name", "city"]);
    }

    fn value(value: &str, field: &str) -> ColumnPair {
        ColumnPair::value(value, field)
    }

    #[test]
    fn fixed_values_of_a_saved_mapping_are_kept_and_sent() {
        let mut m = mapping("with fixed", &[("Nr", "code")]);
        m.columns.push(value("Gent", "city"));
        m.columns.push(value("x", "gone"));
        let e = entity();
        let fixed = fixed_from_mapping(&e, &m);
        assert_eq!(fixed, [value("Gent", "city")]);
        // A mapping of only fixed values and covered columns is still proposed.
        assert!(best_saved_mapping(&header(&["nr"]), std::slice::from_ref(&m)).is_some());
        let sent = columns_to_send(&header(&["code"]), &[some("code")], &[], &fixed).unwrap();
        assert_eq!(
            sent,
            [ColumnPair::column("code", "code"), value("Gent", "city")]
        );
        let id = Uuid::nil();
        let none = RowRules::default();
        assert_ne!(
            run_signature(id, "customers", None, Some(&sent), &none, false),
            run_signature(id, "customers", None, Some(&sent[..1]), &none, false)
        );
        // A fixed key counts as mapped; a field with both a column and a value is doubled.
        let c = check_mapping(&[some("name")], &[value("C1", "code")], &e, MatchOn::Key);
        assert!(c.missing_keys.is_empty());
        let c = check_mapping(&[some("city")], &fixed, &e, MatchOn::Key);
        assert_eq!(c.duplicates, ["city"]);
    }

    #[test]
    fn the_missing_key_parts_are_named() {
        let mut e = entity();
        e.key_columns = vec!["code".into(), "zone".into(), "valid_from".into()];
        let c = check_mapping(&[some("code"), some("zone")], &[], &e, MatchOn::Key);
        assert_eq!(c.missing_keys, ["valid_from"]);
        e.key_columns.clear();
        let c = check_mapping(&[some("name")], &[], &e, MatchOn::Key);
        assert_eq!(c.missing_keys, ["code"], "falls back to key_column");
    }

    #[test]
    fn reference_fields_are_offered_and_must_be_mapped_together() {
        let mut e = entity();
        e.external_refs = true;
        e.key_optional_with_external_id = true;
        let mut options = e.columns.clone();
        add_external_fields(&mut options, true);
        let fields = same_name_fields(&header(&["external_id", "external_source"]), &e);
        assert_eq!(fields, [some("external_id"), some("external_source")]);
        assert!(EXTERNAL_REF_FIELDS
            .iter()
            .all(|f| options.iter().any(|c| c.name == *f)));
        assert!(check_mapping(&fields[..1], &[], &e, MatchOn::ExternalId).blocked());
        assert!(!check_mapping(&fields, &[], &e, MatchOn::ExternalId).blocked());
    }

    #[test]
    fn an_entity_that_allows_it_needs_no_key_when_rows_are_matched_on_external_ids() {
        let mut e = entity();
        let fields = [some("name"), some("external_id"), some("external_source")];
        // Matched on the key, the key is needed whatever the entity says.
        e.key_optional_with_external_id = true;
        let c = check_mapping(&fields, &[], &e, MatchOn::Key);
        assert_eq!(c.missing_keys, ["code"]);
        assert!(c.blocked());
        // Matched on external ids it is not, and the run is not blocked.
        let c = check_mapping(&fields, &[], &e, MatchOn::ExternalId);
        assert!(c.missing_keys.is_empty());
        assert!(c.unmapped_required.is_empty());
        assert!(!c.blocked());
        // An entity that does not allow it still needs its key.
        e.key_optional_with_external_id = false;
        let c = check_mapping(&fields, &[], &e, MatchOn::ExternalId);
        assert_eq!(c.missing_keys, ["code"]);
        // The wizard sends external ids only while `external_id` is mapped: the page checks
        // the rules as they are sent.
        e.key_optional_with_external_id = true;
        let rules = RowRules {
            match_on: MatchOn::ExternalId,
            ..RowRules::default()
        };
        let sent = rules_to_send(&rules, &[some("name")], &[]);
        let c = check_mapping(&[some("name")], &[], &e, sent.match_on);
        assert_eq!(c.missing_keys, ["code"]);
    }

    // ---- changes to values (ADR 0119) ----

    #[test]
    fn price_books_only_use_untransformed_zone_codes() {
        let fields = [some("code"), some("zone")];
        assert_eq!(raw_zone_column(&fields, &[]), Some(1));
        assert_eq!(raw_zone_column(&fields, &[Some(lookup_t()), None]), Some(1));
        assert_eq!(raw_zone_column(&fields, &[None, Some(translate_t())]), None);
    }

    fn translate_t() -> ColumnTransform {
        ColumnTransform::Translate(Translate {
            values: vec![
                TranslateEntry {
                    from: "NET30".into(),
                    to: "30".into(),
                },
                TranslateEntry {
                    from: "".into(),
                    to: "0".into(),
                },
            ],
            otherwise: Otherwise::Error,
        })
    }

    fn lookup_t() -> ColumnTransform {
        ColumnTransform::Lookup(Lookup {
            entity: "customers".into(),
            source: "legacy".into(),
        })
    }

    fn transformed_mapping() -> ImportMapping {
        let mut m = mapping("with changes", &[]);
        m.columns = vec![
            ColumnTransform::pair(Some(&translate_t()), "Terms", "name"),
            ColumnTransform::pair(
                Some(&ColumnTransform::Date("DD/MM/YYYY[time]".into())),
                "Since",
                "city",
            ),
            ColumnTransform::pair(Some(&lookup_t()), "Owner", "code"),
            ColumnPair::column("Plain", "gone_field"),
        ];
        m
    }

    #[test]
    fn a_saved_mapping_brings_its_changes_and_sends_identical_pairs() {
        let e = entity();
        let m = transformed_mapping();
        let h = header(&["Terms", "Since", "Owner", "Plain", "Other"]);
        let fields = fields_from_mapping(&h, &e, &m);
        let transforms = transforms_from_mapping(&h, &e, &m);
        assert_eq!(
            fields,
            [some("name"), some("city"), some("code"), None, None]
        );
        assert_eq!(transforms.len(), h.len());
        assert_eq!(transforms[0], Some(translate_t()));
        assert_eq!(
            transforms[1],
            Some(ColumnTransform::Date("DD/MM/YYYY[time]".into()))
        );
        assert_eq!(transforms[2], Some(lookup_t()));
        assert_eq!(&transforms[3..], [None, None]);
        // Loaded and sent again: the pairs are the ones that were saved (a vanished field is gone).
        let sent = columns_to_send(&h, &fields, &transforms, &[]).unwrap();
        assert_eq!(sent, m.columns[..3]);
        assert_eq!(column_pairs(&h, &fields, &transforms), m.columns[..3]);
        // Through the first proposal as well.
        let saved = [m.clone()];
        let (f, from) = propose_mapping(&h, &e, &saved);
        assert_eq!(from.as_deref(), Some("with changes"));
        assert_eq!(f, fields);
        assert_eq!(propose_transforms(&h, &e, &saved), transforms);
        // Without a saved mapping nothing is changed.
        assert_eq!(propose_transforms(&h, &e, &[]), vec![None; h.len()]);
    }

    #[test]
    fn a_repeated_field_keeps_no_changes_on_the_ignored_column() {
        let e = entity();
        let mut m = mapping("twice", &[]);
        m.columns = vec![
            ColumnTransform::pair(Some(&translate_t()), "A", "name"),
            ColumnTransform::pair(Some(&lookup_t()), "B", "name"),
        ];
        let h = header(&["A", "B"]);
        assert_eq!(fields_from_mapping(&h, &e, &m), [some("name"), None]);
        assert_eq!(
            transforms_from_mapping(&h, &e, &m),
            [Some(translate_t()), None]
        );
    }

    #[test]
    fn changes_make_the_pairs_not_the_identity() {
        let h = header(&["code", "name"]);
        let f = [some("code"), some("name")];
        let t = [None, Some(translate_t())];
        let pairs = columns_to_send(&h, &f, &t, &[]).unwrap();
        assert_eq!(pairs.len(), 2);
        assert_eq!(pairs[0], ColumnPair::column("code", "code"));
        assert!(pairs[1].translate.is_some());
        // Changes of an ignored column are not sent.
        let pairs = column_pairs(&h, &[some("code"), None], &[None, Some(translate_t())]);
        assert_eq!(pairs, [ColumnPair::column("code", "code")]);
    }

    #[test]
    fn a_change_to_values_invalidates_a_check() {
        let id = Uuid::nil();
        let none = RowRules::default();
        let plain = [ColumnPair::column("Terms", "name")];
        let translated = [ColumnTransform::pair(Some(&translate_t()), "Terms", "name")];
        let other = [ColumnTransform::pair(
            Some(&ColumnTransform::Translate(Translate {
                values: vec![TranslateEntry {
                    from: "NET30".into(),
                    to: "31".into(),
                }],
                otherwise: Otherwise::Keep,
            })),
            "Terms",
            "name",
        )];
        let dated = [ColumnTransform::pair(
            Some(&ColumnTransform::Date("DD/MM/YYYY".into())),
            "Terms",
            "name",
        )];
        let dated_time = [ColumnTransform::pair(
            Some(&ColumnTransform::Date("DD/MM/YYYY[time]".into())),
            "Terms",
            "name",
        )];
        let looked = [ColumnTransform::pair(Some(&lookup_t()), "Terms", "name")];
        let sig = |p: &[ColumnPair]| run_signature(id, "customers", None, Some(p), &none, false);
        let all = [
            sig(&plain),
            sig(&translated),
            sig(&other),
            sig(&dated),
            sig(&dated_time),
            sig(&looked),
        ];
        for (i, a) in all.iter().enumerate() {
            for (j, b) in all.iter().enumerate() {
                assert_eq!(i == j, a == b, "{i} {j}");
            }
        }
    }

    #[test]
    fn a_change_stays_with_the_file_column_when_the_field_changes() {
        let h = header(&["Terms"]);
        let t = [Some(translate_t())];
        let a = column_pairs(&h, &[some("name")], &t);
        let b = column_pairs(&h, &[some("city")], &t);
        assert_eq!(a[0].translate, b[0].translate);
        assert_eq!(a[0].column, b[0].column);
        assert_ne!(a[0].field, b[0].field);
    }

    #[test]
    fn lookup_choices_follow_the_read_of_the_entities() {
        assert_eq!(lookup_choices(None), (Vec::new(), None));
        let failed = Err("offline".to_string());
        assert_eq!(
            lookup_choices(Some(&failed)),
            (Vec::new(), Some("offline".to_string()))
        );
        // A retry that succeeds clears the error and offers the entities with external ids.
        let refs = ImportDescription {
            external_refs: true,
            ..entity()
        };
        let products = ImportDescription {
            key: "products".into(),
            ..entity()
        };
        let read = Ok(vec![refs, products]);
        assert_eq!(
            lookup_choices(Some(&read)),
            (
                vec![("customers".to_string(), "Customers".to_string())],
                None
            )
        );
    }
}
