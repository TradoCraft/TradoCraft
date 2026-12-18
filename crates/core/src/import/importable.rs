//! What an entity supplies to the shared import engine (ADR 0067 section 1).
//!
//! The engine ([`super::engine`]) does everything that is the same for every entity: header
//! binding, the key column, duplicate keys, locking the named records, classifying rows as create,
//! update or unchanged, the dry run, the write loop with its audit events, replanning and the
//! report. An entity implements [`Importable`] with only what is its own.

use std::future::Future;

use serde::Serialize;
use sqlx::PgConnection;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::auth::{CurrentUser, Permission};
use crate::error::AppResult;
use crate::import::{CellValue, Cells, Row, Table};
use sqlx::PgPool;

/// What kind of value a column holds. It tells a person (and a mapping screen) how a cell is read
/// and tells an export how to type the cell: text columns are always text cells, so `00123` and
/// `=x` survive a spreadsheet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ColumnKind {
    /// Free text, kept exactly as written.
    Text,
    /// A code or keyword: surrounding spaces are removed.
    Code,
    /// A decimal number (`.` or `,` as decimal mark in text cells).
    Decimal,
    /// A whole number.
    Integer,
    /// `true`/`false` (also `1`/`0`, `yes`/`no`).
    Boolean,
    /// A calendar date, written `YYYY-MM-DD` (a date cell of a spreadsheet is read as such).
    Date,
}

/// One column of an entity's import file and export, in export order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[schema(as = ImportColumn)]
pub struct Column {
    /// The column name; for a per-language family the prefix (`name` for `name_nl`, `name_fr`).
    pub name: &'static str,
    pub kind: ColumnKind,
    /// Must have a value when the row creates a record (the key column is always required in the
    /// file itself).
    pub required: bool,
    /// A family of columns `<name>_<language>`, one per ISO 639-1 language code (`name_nl`,
    /// `name_fr`); a file has any number of them.
    pub per_language: bool,
    /// A family of columns `<name>_<key>`, one per key the entity knows (`attr_kw`, `attr_ip`);
    /// a file has any number of them. The keys are listed in
    /// [`ImportDescription::families`].
    #[schema(required = false)]
    pub per_key: bool,
}

impl Column {
    pub const fn new(name: &'static str, kind: ColumnKind, required: bool) -> Self {
        Column {
            name,
            kind,
            required,
            per_language: false,
            per_key: false,
        }
    }

    /// A per-language family `<prefix>_<language>`; never required.
    pub const fn per_language(prefix: &'static str, kind: ColumnKind) -> Self {
        Column {
            name: prefix,
            kind,
            required: false,
            per_language: true,
            per_key: false,
        }
    }

    /// A keyed family `<prefix>_<key>`; never required. The entity decides which keys exist and
    /// how a cell of each is read ([`Importable::family_members`]).
    pub const fn per_key(prefix: &'static str, kind: ColumnKind) -> Self {
        Column {
            name: prefix,
            kind,
            required: false,
            per_language: false,
            per_key: true,
        }
    }

    /// The name a file is bound against: the name, `<prefix>_*` for a per-language family or
    /// `<prefix>_<key>` for a keyed one.
    pub fn field(&self) -> String {
        if self.per_key {
            format!("{}{KEYED_SUFFIX}", self.name)
        } else if self.per_language {
            format!("{}{FAMILY_SUFFIX}", self.name)
        } else {
            self.name.to_string()
        }
    }
}

/// The suffix that marks a per-language column family in the list of known fields a file is
/// bound against: `name_*` stands for `name_nl`, `name_fr`, ... (see [`Column::per_language`]).
pub const FAMILY_SUFFIX: &str = "_*";

/// The language code of `field` when it belongs to the family `prefix`: `name_fr` -> `fr` for
/// `name`. The code must be an ISO 639-1 code ([`crate::language::is_iso_639_1`]).
pub fn family_language<'a>(field: &'a str, prefix: &str) -> Option<&'a str> {
    let code = field.strip_prefix(prefix)?.strip_prefix('_')?;
    crate::language::is_iso_639_1(code).then_some(code)
}

/// The suffix that marks a keyed column family in the list of known fields: `attr_<key>` stands
/// for `attr_kw`, `attr_ip`, ... (see [`Column::per_key`]).
pub const KEYED_SUFFIX: &str = "_<key>";

/// Longest key of a keyed family.
const MAX_FAMILY_KEY: usize = 64;

/// The key of `field` when it belongs to the keyed family `prefix`: `attr_kw` -> `kw` for
/// `attr`. A key is snake_case: a lowercase letter, then lowercase letters, digits and `_`.
/// Whether the key exists is the entity's to check.
pub fn family_key<'a>(field: &'a str, prefix: &str) -> Option<&'a str> {
    let key = field.strip_prefix(prefix)?.strip_prefix('_')?;
    let mut chars = key.chars();
    (chars.next().is_some_and(|c| c.is_ascii_lowercase())
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
        && key.len() <= MAX_FAMILY_KEY)
        .then_some(key)
}

/// The keys of the keyed family `prefix` among `columns` (bound field names), sorted.
pub fn family_keys(columns: &[String], prefix: &str) -> Vec<String> {
    let mut keys: Vec<String> = columns
        .iter()
        .filter_map(|c| family_key(c, prefix))
        .map(str::to_string)
        .collect();
    keys.sort();
    keys.dedup();
    keys
}

/// Whether `field` is one of `known`: equal to a name, or a member of a family `prefix_*` or
/// `prefix_<key>`. A name wins over a family, so `name_nl` of a per-language family is never
/// taken for a key.
pub fn is_known_field(known: &[&str], field: &str) -> bool {
    known.iter().any(|k| {
        if let Some(prefix) = k.strip_suffix(KEYED_SUFFIX) {
            family_key(field, prefix).is_some()
        } else if let Some(prefix) = k.strip_suffix(FAMILY_SUFFIX) {
            family_language(field, prefix).is_some()
        } else {
            *k == field
        }
    })
}

/// The field of the custom fields of an entity ([`Importable::CUSTOM_FIELDS`]) in the list of
/// known fields: `cf_<key>` stands for the column of every custom field the company defined
/// (ADR 0118). A keyed family like the attributes of a product, but handled by the engine.
pub const CUSTOM_FIELD_FIELD: &str = "cf_<key>";

/// One key of a keyed column family, as a mapping screen offers it.
#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
pub struct FamilyMember {
    /// The key: the column is `<prefix>_<key>`.
    pub key: String,
    /// What a person calls it.
    pub label: String,
    /// How a cell is written, e.g. `number`, `text`, `true/false`, `min..max`, or the options of
    /// a choice.
    pub hint: String,
}

/// The keys a keyed column family ([`Column::per_key`]) has for the caller's company.
#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
pub struct ColumnFamily {
    pub prefix: String,
    pub members: Vec<FamilyMember>,
}

/// The languages of the family `prefix` among `columns` (bound field names), sorted.
pub fn family_languages(columns: &[String], prefix: &str) -> Vec<String> {
    let mut languages: Vec<String> = columns
        .iter()
        .filter_map(|c| family_language(c, prefix))
        .map(str::to_string)
        .collect();
    languages.sort();
    languages.dedup();
    languages
}

impl ExportTable {
    /// The rows of an entity whose columns are all fixed: the header is [`Importable::COLUMNS`].
    pub fn fixed<E: Importable>(rows: Vec<Vec<CellValue>>) -> Self {
        ExportTable {
            header: E::COLUMNS.iter().map(|c| c.name.to_string()).collect(),
            rows,
            record_ids: Vec::new(),
        }
    }

    /// The ids of the records the rows are, in row order. An entity with custom fields
    /// ([`Importable::CUSTOM_FIELDS`]) must give them: the engine appends the values of the
    /// custom fields to every row.
    pub fn with_record_ids(mut self, ids: Vec<Uuid>) -> Self {
        self.record_ids = ids;
        self
    }
}

/// What an export writes: the header (fixed columns and, for a per-language family, one column
/// per language that occurs in the data) and the rows as typed cells in header order.
#[derive(Debug, Clone, PartialEq)]
pub struct ExportTable {
    pub header: Vec<String>,
    pub rows: Vec<Vec<CellValue>>,
    /// The id of the record of each row, for an entity with custom fields; empty otherwise.
    pub record_ids: Vec<Uuid>,
}

/// One audit event of an imported record: by default `created`/`updated` of the entity itself,
/// see [`Importable::audit_event`].
#[derive(Debug, Clone, PartialEq)]
pub struct AuditEvent {
    pub entity: &'static str,
    pub id: Uuid,
    pub action: &'static str,
    /// Fields of `data`; the engine adds `source` and `import_job`.
    pub data: serde_json::Map<String, serde_json::Value>,
}

/// The serialisable description of an importable entity: what a later admin endpoint lists.
#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
pub struct ImportDescription {
    /// Stable key of the entity (`customers`, `products`).
    pub key: String,
    /// Name of the entity in audit events (`customer`, `product`).
    pub audit_entity: String,
    /// The first (for most entities the only) column of the key; upserts match on the key.
    pub key_column: String,
    /// The columns that together identify a record, e.g. `product_code`, `zone`, `valid_from`.
    pub key_columns: Vec<String>,
    /// File stem of an export and name of its sheet.
    pub file_stem: String,
    pub columns: Vec<Column>,
    /// Groups of fields of which a new record needs at least one (e.g. a VAT rate or a VAT
    /// category): no single field of a group is required on its own.
    pub required_any: Vec<Vec<String>>,
    /// The entity keeps external references (ADR 0103): a mapping may use the reserved fields
    /// `external_id` and `external_source`, and a run may match rows on `external_id`.
    #[serde(default)]
    pub external_refs: bool,
    /// A row without a key value is allowed when the run matches on `external_id` and the row
    /// has an external id (ADR 0121): the row is then identified by its reference alone. A
    /// mapping screen need not require the key column for such a run.
    #[serde(default)]
    pub key_optional_with_external_id: bool,
    /// The keys of the entity's keyed column families, for the caller's company. Empty in the
    /// static description ([`Importable::describe`]); filled by the listing of entities.
    #[serde(default)]
    pub families: Vec<ColumnFamily>,
    /// The record has custom fields (ADR 0118): the name of the entity there (`customer`,
    /// `contact`, `supplier`, `product`). A mapping or a file may then use the field `cf_<key>`
    /// for every ACTIVE custom field the company defined for it (`GET /custom-field-definitions`;
    /// a retired definition is refused), and an export has one such column per active
    /// definition. Null when the entity has none.
    pub custom_fields: Option<String>,
}

/// The key of a record from the trimmed values of its key columns (see
/// [`Importable::KEY_COLUMNS`]). A key of one column is its value as it is; a key of several is a
/// JSON array of the values, so no character of a value (a code may hold any) can be mistaken for
/// the boundary between two parts.
pub fn composite_key(parts: &[&str]) -> String {
    match parts {
        [one] => one.to_string(),
        _ => serde_json::to_string(parts).unwrap_or_default(),
    }
}

/// The `count` parts of a key made by [`composite_key`]; None when it is not such a key.
pub fn key_parts(key: &str, count: usize) -> Option<Vec<String>> {
    if count == 1 {
        return Some(vec![key.to_string()]);
    }
    let parts: Vec<String> = serde_json::from_str(key).ok()?;
    (parts.len() == count).then_some(parts)
}

/// How many parts the key of an entity has: its key columns and its optional key columns.
pub fn key_width<E: Importable>() -> usize {
    E::KEY_COLUMNS.len() + E::OPTIONAL_KEY_COLUMNS.len()
}

/// A step of an import that a progress sink is told about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    /// Rows are being checked.
    Validating,
    /// The checked changes are being written.
    Writing,
}

impl Phase {
    /// The name a job stores.
    pub fn as_str(self) -> &'static str {
        match self {
            Phase::Validating => "validating",
            Phase::Writing => "writing",
        }
    }
}

/// Receives the progress of an import: the phase and how many rows of it are done. It is called
/// from inside the import and must be quick and must not use the import's transaction (a job
/// writes it on a separate connection, e.g. by sending it on a channel).
pub trait Progress: Send + Sync {
    fn report(&self, phase: Phase, processed: usize);
}

/// The progress sink that ignores everything.
#[derive(Debug, Default, Clone, Copy)]
pub struct NoProgress;

impl Progress for NoProgress {
    fn report(&self, _phase: Phase, _processed: usize) {}
}

/// An entity that can be imported and exported through the shared engine.
///
/// The futures are `Send` so that a background worker can run an import. The engine calls the
/// methods in this order for one attempt: [`load`](Importable::load) (locks the named records),
/// [`context`](Importable::context), [`plan_row`](Importable::plan_row) per row, and, when the
/// plan is clean and no dry run, [`create`](Importable::create) / [`update`](Importable::update).
pub trait Importable: Send + Sync + 'static {
    /// A stored record, as loaded for comparison.
    type Stored: Send + Sync;
    /// What one valid row would write.
    type Change: Send + Sync;
    /// Per-run state: lookups loaded once and cross-row state (for example barcodes seen so far).
    type Context: Send;

    /// Stable key of the entity.
    const KEY: &'static str;
    /// Entity name in audit events.
    const AUDIT_ENTITY: &'static str;
    /// Needed to export.
    const READ: Permission;
    /// Needed to import.
    const WRITE: Permission;
    /// File stem of an export and name of its sheet.
    const FILE_STEM: &'static str;
    /// The columns, in export order (a per-language family stands for its columns).
    const COLUMNS: &'static [Column];
    /// The column that identifies a record.
    const KEY_COLUMN: &'static str = "code";
    /// The columns that together identify a record; the engine encodes their trimmed values with
    /// [`composite_key`] into the key passed to [`Importable::load`] and
    /// [`Importable::plan_row`]. One column ([`Importable::KEY_COLUMN`]) unless an entity says
    /// otherwise.
    const KEY_COLUMNS: &'static [&'static str] = &[Self::KEY_COLUMN];
    /// Columns that are part of a record's identity but may be left out of a file or left blank
    /// in a row, where the entity gives them a default (a start quantity, a kind of code). Their
    /// trimmed values (the empty text when absent or blank) follow those of
    /// [`Importable::KEY_COLUMNS`] in the key, which then has [`key_width`] parts. They are
    /// columns of the entity like any other and never required in a file.
    const OPTIONAL_KEY_COLUMNS: &'static [&'static str] = &[];
    /// Canonicalises the key from a file before looking up or comparing records.
    fn normalize_key(key: String) -> String {
        key
    }

    /// Groups of fields of which a row that creates a record needs at least one; told to the
    /// mapping screen so it can warn before a file is read. The entity still checks the rows.
    const REQUIRED_ANY: &'static [&'static [&'static str]] = &[];
    /// The entity keeps external references (ADR 0103): its import knows the reserved fields
    /// [`EXTERNAL_ID`](crate::import::EXTERNAL_ID) and
    /// [`EXTERNAL_SOURCE`](crate::import::EXTERNAL_SOURCE), which the engine handles. An entity
    /// that opts in also implements [`Importable::keys_of`].
    const EXTERNAL_REFS: bool = false;
    /// Opt-in (ADR 0121, needs [`Importable::EXTERNAL_REFS`] and a single key column): when a run
    /// matches on `external_id` and a row has an external id, the key column may be empty or left
    /// out. The row is then identified by its external reference alone and passes the empty text
    /// as `key` to [`Importable::plan_row`] when the reference is not stored yet (a record that
    /// is created has no key value); a stored reference gives the key the record has
    /// ([`Importable::keys_of`]). Any other row still needs its key.
    const KEY_OPTIONAL_WITH_EXTERNAL_ID: bool = false;
    /// The entity has integrator-defined custom fields (ADR 0118): the name of the entity in
    /// [`crate::custom_fields::Entity`]. The engine then handles the columns `cf_<key>` of the
    /// file and of the export, for every entity alike; the entity needs only
    /// [`Importable::export`] to supply the record ids (see [`ExportTable::with_record_ids`]).
    const CUSTOM_FIELDS: Option<&'static str> = None;

    /// The keys (as [`Importable::load`] takes them) of the stored records among `ids`; a record
    /// that does not exist is left out. The engine uses it to find the record an external
    /// reference names. None (the default) when the entity cannot do this: matching on external
    /// ids is then refused and a stored reference counts as pointing at a record that exists.
    fn keys_of(
        _conn: &mut PgConnection,
        _user: &CurrentUser,
        _ids: &[Uuid],
    ) -> impl Future<Output = AppResult<Option<Vec<(Uuid, String)>>>> + Send {
        async { Ok(None) }
    }

    /// Whether a stored key can be copied into a file column. Internal matching
    /// identifiers must stay inside the engine.
    fn is_lookup_key(_key: &str) -> bool {
        true
    }

    /// The keys of the entity's keyed column families ([`Column::per_key`]) for the company of
    /// `user`, for a mapping screen. None by default.
    fn family_members(
        _pool: &PgPool,
        _user: &CurrentUser,
    ) -> impl Future<Output = AppResult<Vec<ColumnFamily>>> + Send {
        async { Ok(Vec::new()) }
    }

    /// The audit event of a written record (`id` is the record's id, `key` its key). By default
    /// `created` (with the key column) or `updated` of [`Importable::AUDIT_ENTITY`]; an entity whose
    /// manual edits are audited on another record (a price on its product) says so here.
    fn audit_event(id: Uuid, key: &str, _change: &Self::Change, created: bool) -> AuditEvent {
        let mut data = serde_json::Map::new();
        if created {
            data.insert(Self::KEY_COLUMN.to_string(), key.into());
        }
        AuditEvent {
            entity: Self::AUDIT_ENTITY,
            id,
            action: if created { "created" } else { "updated" },
            data,
        }
    }

    /// Loads the lookups the rows need (and the state shared between rows) once per attempt.
    fn context(
        conn: &mut PgConnection,
        user: &CurrentUser,
        table: &Table,
    ) -> impl Future<Output = AppResult<Self::Context>> + Send;

    /// Reads and locks (`FOR UPDATE`) the stored records named by `keys` in one statement, so a
    /// concurrent edit cannot slip in between the read and the lock. Returns them with their key.
    fn load(
        conn: &mut PgConnection,
        user: &CurrentUser,
        keys: &[String],
    ) -> impl Future<Output = AppResult<Vec<(String, Self::Stored)>>> + Send;

    /// The primary key of a stored record.
    fn stored_id(stored: &Self::Stored) -> Uuid;

    /// Turns one row into the change it would write: start from the stored record (or the
    /// defaults), overlay the cells, run the entity's checks. Problems are recorded on `cells`;
    /// the engine drops the row when any were added. `key` is the trimmed key and is not
    /// duplicated in the file.
    fn plan_row(
        conn: &mut PgConnection,
        user: &CurrentUser,
        context: &mut Self::Context,
        key: &str,
        current: Option<&Self::Stored>,
        row: &Row,
        cells: &mut Cells<'_>,
    ) -> impl Future<Output = AppResult<Self::Change>> + Send;

    /// Whether the stored record already equals what the change would write.
    fn unchanged(stored: &Self::Stored, change: &Self::Change) -> bool;

    /// Creates the record with id `id`.
    fn create(
        conn: &mut PgConnection,
        user: &CurrentUser,
        id: Uuid,
        change: &Self::Change,
    ) -> impl Future<Output = AppResult<()>> + Send;

    /// Updates the stored record `id`.
    fn update(
        conn: &mut PgConnection,
        user: &CurrentUser,
        id: Uuid,
        change: &Self::Change,
    ) -> impl Future<Output = AppResult<()>> + Send;

    /// All records of the active company, ordered by key: the header and the typed cells
    /// ([`ExportTable::fixed`] for an entity without per-language columns).
    fn export(
        pool: &PgPool,
        user: &CurrentUser,
    ) -> impl Future<Output = AppResult<ExportTable>> + Send;

    /// The description of the entity.
    fn describe() -> ImportDescription {
        ImportDescription {
            key: Self::KEY.to_string(),
            audit_entity: Self::AUDIT_ENTITY.to_string(),
            key_column: Self::KEY_COLUMNS[0].to_string(),
            key_columns: Self::KEY_COLUMNS.iter().map(|c| c.to_string()).collect(),
            file_stem: Self::FILE_STEM.to_string(),
            columns: Self::COLUMNS.to_vec(),
            required_any: Self::REQUIRED_ANY
                .iter()
                .map(|g| g.iter().map(|f| f.to_string()).collect())
                .collect(),
            external_refs: Self::EXTERNAL_REFS,
            key_optional_with_external_id: Self::KEY_OPTIONAL_WITH_EXTERNAL_ID,
            families: Vec::new(),
            custom_fields: Self::CUSTOM_FIELDS.map(str::to_string),
        }
    }
}
