//! The shared import and export engine (ADR 0067 section 1). An entity supplies an
//! [`Importable`]; everything else lives here.
//!
//! [`run_import`] is callable outside an HTTP handler (a background job calls it): it takes the
//! pool, the user to run as and the bound table, and returns the [`ImportReport`] as a value.

use std::collections::HashMap;

use axum::http::{HeaderMap, StatusCode};
use axum::Json;
use serde::Deserialize;
use serde_json::{Map, Value};
use sqlx::{PgConnection, PgPool};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::auth::CurrentUser;
use crate::csv_io::{self, ImportParams, ImportReport, RowError};
use crate::custom_fields::{self, Change, CustomFieldDefinition};
use crate::error::{AppError, AppResult};
use crate::import::external_refs::{self, KnownRef, MatchOn, RefKey, EXTERNAL_ID, EXTERNAL_SOURCE};
use crate::import::importable::{
    key_width, Importable, NoProgress, Phase, Progress, CUSTOM_FIELD_FIELD,
};
use crate::import::{
    composite_key, download, key_parts, read_table, write, Cell, CellValue, Cells, ExportTable,
    Format, Limits, Row, Table,
};
use crate::{audit, new_id};

/// How often (in rows) the progress sink is told how far an import is.
pub const PROGRESS_EVERY: usize = 500;

/// Records a successful job in the same transaction as its writes. A worker that
/// dies after commit must never replay a file against potentially changed references.
pub trait JobCompletion: Send + Sync {
    /// Recheck the identities used in binding under locks held until the attempt ends.
    fn verify<'a>(
        &'a self,
        conn: &'a mut PgConnection,
        user: &'a CurrentUser,
    ) -> super::BoxFuture<'a, AppResult<()>>;

    fn complete<'a>(
        &'a self,
        conn: &'a mut PgConnection,
        report: &'a ImportReport,
    ) -> super::BoxFuture<'a, AppResult<()>>;
}

/// How one run of the engine is carried out.
pub struct RunOptions<'a> {
    /// The format of the file; it only decides `data.source` of the audit events.
    pub format: Format,
    /// Validate and count only; nothing is written.
    pub dry_run: bool,
    /// The import job this run belongs to; added to every audit event as `data.import_job`.
    pub import_job: Option<Uuid>,
    /// The claim (`core.import_jobs.claim_token`) the run of `import_job` was started under. When
    /// set, the run checks before it writes and before it commits that the job is still running
    /// under this claim; a run that was reclaimed meanwhile stops and writes nothing.
    pub claim: Option<Uuid>,
    /// Only called for a clean, non-preview run, after the final claim check.
    pub completion: Option<&'a dyn JobCompletion>,
    /// Told how far the run is (see [`Progress`]).
    pub progress: &'a dyn Progress,
    /// How a row finds its stored record (ADR 0103); [`MatchOn::Key`] by default.
    pub match_on: MatchOn,
    /// Skip rows whose product lookup fails, even when the rest of the row is valid.
    pub skip_unmatched_products: bool,
}

impl RunOptions<'static> {
    /// A run of a file of `format` that writes, belongs to no job and reports no progress.
    pub fn new(format: Format) -> Self {
        RunOptions {
            format,
            dry_run: false,
            import_job: None,
            claim: None,
            completion: None,
            progress: &NoProgress,
            match_on: MatchOn::Key,
            skip_unmatched_products: false,
        }
    }
}

impl<'a> RunOptions<'a> {
    pub fn dry_run(mut self, dry_run: bool) -> Self {
        self.dry_run = dry_run;
        self
    }

    pub fn import_job(mut self, job: Uuid) -> Self {
        self.import_job = Some(job);
        self
    }

    pub fn claim(mut self, claim: Uuid) -> Self {
        self.claim = Some(claim);
        self
    }

    pub fn progress<'b>(self, progress: &'b dyn Progress) -> RunOptions<'b>
    where
        'a: 'b,
    {
        RunOptions {
            format: self.format,
            dry_run: self.dry_run,
            import_job: self.import_job,
            claim: self.claim,
            completion: self.completion,
            progress,
            match_on: self.match_on,
            skip_unmatched_products: self.skip_unmatched_products,
        }
    }

    pub fn skip_unmatched_products(mut self, enabled: bool) -> Self {
        self.skip_unmatched_products = enabled;
        self
    }

    pub fn match_on(mut self, match_on: MatchOn) -> Self {
        self.match_on = match_on;
        self
    }
}

/// Tells the sink after every [`PROGRESS_EVERY`] rows and when the phase is complete.
fn tick(progress: &dyn Progress, phase: Phase, done: usize, total: usize) {
    if done == total || done.is_multiple_of(PROGRESS_EVERY) {
        progress.report(phase, done);
    }
}

/// An external reference a row stores once it is written (ADR 0103).
struct NewRef {
    key: RefKey,
    /// A stored reference with the same key whose record is gone: it is replaced.
    stale: Option<Uuid>,
}

/// What an import does with one valid row.
enum Action<E: Importable> {
    Create {
        key: String,
        change: E::Change,
        new_ref: Option<NewRef>,
        /// The custom values the row sets or clears (ADR 0118).
        custom: Vec<Change>,
    },
    Update {
        id: Uuid,
        key: String,
        change: E::Change,
        new_ref: Option<NewRef>,
        custom: Vec<Change>,
    },
    /// The record itself is as the file says, only its custom values differ: counted as updated,
    /// nothing but the values is written.
    CustomOnly { id: Uuid, custom: Vec<Change> },
}

/// The custom fields of one run (ADR 0118): the company's active definitions, the columns
/// `cf_<key>` the file has, and the stored values of the records the rows name.
struct CustomRun {
    entity: custom_fields::Entity,
    defs: HashMap<String, CustomFieldDefinition>,
    /// `(column, key)` of the custom field columns of the file, sorted by key.
    columns: Vec<(String, String)>,
    stored: HashMap<Uuid, Map<String, Value>>,
}

/// The entity of the custom fields of `E`, if it has any.
fn custom_entity<E: Importable>() -> AppResult<Option<custom_fields::Entity>> {
    E::CUSTOM_FIELDS
        .map(|name| {
            custom_fields::Entity::parse(name).ok_or_else(|| {
                AppError::Internal(anyhow::anyhow!(
                    "{} has the unknown custom entity {name}",
                    E::KEY
                ))
            })
        })
        .transpose()
}

/// The columns `cf_<key>` of the file as `(column, key)`, sorted by key.
fn custom_columns(table: &Table) -> Vec<(String, String)> {
    let mut columns: Vec<(String, String)> = table
        .columns
        .iter()
        .filter_map(|c| custom_fields::column_key(c).map(|k| (c.clone(), k.to_string())))
        .collect();
    columns.sort_by(|a, b| a.1.cmp(&b.1));
    columns
}

/// Checks that every `cf_<key>` column of the file names an active custom field of the company
/// (header errors otherwise) and loads the definitions. None when the file has no such column.
async fn load_custom<E: Importable>(
    conn: &mut PgConnection,
    user: &CurrentUser,
    table: &Table,
) -> AppResult<Result<Option<CustomRun>, Vec<RowError>>> {
    let Some(entity) = custom_entity::<E>()? else {
        return Ok(Ok(None));
    };
    let columns = custom_columns(table);
    if columns.is_empty() {
        return Ok(Ok(None));
    }
    let defs = custom_fields::by_key(
        custom_fields::definitions_for_write(conn, user.company_id, entity).await?,
    );
    let errors: Vec<RowError> = columns
        .iter()
        .filter(|(_, key)| !defs.contains_key(key))
        .map(|(column, key)| RowError {
            row: table.header_row,
            column: Some(column.clone()),
            message: format!(
                "no active custom field '{key}' is defined for {}; define it first",
                entity.as_str()
            ),
            limit: false,
            names_file_column: false,
        })
        .collect();
    if !errors.is_empty() {
        return Ok(Err(errors));
    }
    Ok(Ok(Some(CustomRun {
        entity,
        defs,
        columns,
        stored: HashMap::new(),
    })))
}

/// The custom values a row sets or clears, each checked against its definition (a bad cell is an
/// error of its column). Like the other optional columns, an empty cell clears the value.
fn row_custom(custom: &CustomRun, cells: &mut Cells<'_>) -> Vec<Change> {
    let mut changes = Vec::new();
    for (column, key) in &custom.columns {
        let Some(def) = custom.defs.get(key) else {
            continue;
        };
        match cells.text(column) {
            Cell::Absent => {}
            Cell::Blank => changes.push((key.clone(), None)),
            Cell::Value(text) => {
                let raw = Value::String(text);
                if custom_fields::is_clear(&raw) {
                    changes.push((key.clone(), None));
                } else {
                    match custom_fields::validate_value(def, &raw) {
                        Ok(v) => changes.push((key.clone(), Some(v))),
                        Err(m) => cells.error(Some(column), m),
                    }
                }
            }
        }
    }
    changes
}

/// The outcome of checking a whole file: what to write and what was found wrong.
struct Plan<E: Importable> {
    actions: Vec<Action<E>>,
    unchanged: usize,
    skipped: usize,
    /// Records that get a new external reference without being written (unchanged ones, and
    /// those whose only change is in their custom values).
    attach: Vec<(Uuid, NewRef)>,
    errors: Vec<RowError>,
    /// Planning stopped at [`csv_io::MAX_REPORTED_ERRORS`] errors; later rows were not checked.
    stopped: bool,
}

/// The record a stored external reference names.
enum Target {
    /// The record exists; its key when the entity can tell it ([`Importable::keys_of`]).
    Record { id: Uuid, key: Option<String> },
    /// The record is gone.
    Gone,
}

/// The external references of one run: those the file names that are stored, and the rows that
/// named each reference so far.
struct Refs {
    known: HashMap<RefKey, (KnownRef, Target)>,
    seen: HashMap<RefKey, usize>,
    /// Rows are matched on their reference first ([`MatchOn::ExternalId`]).
    by_ref: bool,
}

/// The external reference of a row: None when the row has no external id, the checked
/// `(source, external_id)` or the column and message of what is wrong with it.
fn row_ref(row: &Row) -> Option<Result<RefKey, (&'static str, String)>> {
    let id = row.get_trimmed(EXTERNAL_ID)?;
    Some(external_refs::check(row.get_trimmed(EXTERNAL_SOURCE), id))
}

/// Reads and locks the stored references the file names, and finds their records.
async fn load_refs<E: Importable>(
    conn: &mut PgConnection,
    user: &CurrentUser,
    table: &Table,
    match_on: MatchOn,
) -> AppResult<Refs> {
    let mut wanted: Vec<RefKey> = table
        .rows
        .iter()
        .filter_map(row_ref)
        .filter_map(Result::ok)
        .collect();
    wanted.sort();
    wanted.dedup();
    let stored = external_refs::load(conn, user, E::KEY, &wanted).await?;
    let mut ids: Vec<Uuid> = stored.values().map(|r| r.record_id).collect();
    ids.sort();
    ids.dedup();
    let keys: Option<HashMap<Uuid, String>> = E::keys_of(conn, user, &ids)
        .await?
        .map(|k| k.into_iter().collect());
    let by_ref = match_on == MatchOn::ExternalId;
    if by_ref && keys.is_none() {
        return Err(AppError::Validation(format!(
            "{} cannot be matched on {EXTERNAL_ID}",
            E::KEY
        )));
    }
    let known = stored
        .into_iter()
        .map(|(k, r)| {
            let target = match &keys {
                None => Target::Record {
                    id: r.record_id,
                    key: None,
                },
                Some(keys) => match keys.get(&r.record_id) {
                    Some(key) => Target::Record {
                        id: r.record_id,
                        key: Some(key.clone()),
                    },
                    None => Target::Gone,
                },
            };
            (k, (r, target))
        })
        .collect();
    Ok(Refs {
        known,
        seen: HashMap::new(),
        by_ref,
    })
}

/// Whether the first [`csv_io::MAX_REPORTED_ERRORS`] problems in file order are known once the row
/// at `line` is checked: the `planned` errors so far plus the reader's errors up to that line.
/// Reader errors of later rows do not count, so they cannot stop the check of earlier rows.
/// `width_errors` is ordered by row.
fn limit_reached(width_errors: &[RowError], planned: usize, line: usize) -> bool {
    let earlier = width_errors.partition_point(|e| e.row <= line);
    planned + earlier >= csv_io::MAX_REPORTED_ERRORS
}

/// The key of a row: the trimmed values of the key columns, followed by those of the optional
/// key columns (empty when absent or blank), as one [`composite_key`]; None when a key column is
/// missing.
pub(super) fn row_key<E: Importable>(row: &crate::import::Row) -> Option<String> {
    let mut parts: Vec<&str> = E::KEY_COLUMNS
        .iter()
        .map(|c| row.get_trimmed(c))
        .collect::<Option<_>>()?;
    parts.extend(
        E::OPTIONAL_KEY_COLUMNS
            .iter()
            .map(|c| row.get_trimmed(c).unwrap_or_default()),
    );
    Some(E::normalize_key(composite_key(&parts)))
}

/// The message of a missing key value. An entity that can do without one when rows are matched on
/// their external id says so (ADR 0121).
fn key_required<E: Importable>(column: &str) -> String {
    if E::KEY_OPTIONAL_WITH_EXTERNAL_ID {
        format!("{column} is required unless the row is matched on an external id")
    } else {
        format!("{column} is required")
    }
}

/// A key as a person reads it: its parts joined with ` / `, without the optional parts that
/// are empty.
fn shown_key<E: Importable>(key: &str) -> String {
    shown_parts(key, E::KEY_COLUMNS.len(), key_width::<E>())
}

/// [`shown_key`] for a key of `width` parts of which the first `required` are always shown.
fn shown_parts(key: &str, required: usize, width: usize) -> String {
    match key_parts(key, width) {
        Some(parts) => parts
            .iter()
            .enumerate()
            .filter(|(n, part)| *n < required || !part.is_empty())
            .map(|(_, part)| part.as_str())
            .collect::<Vec<_>>()
            .join(" / "),
        None => key.to_string(),
    }
}

/// Checks every row against the database and decides what each one would do.
async fn plan<E: Importable>(
    conn: &mut PgConnection,
    user: &CurrentUser,
    table: &Table,
    options: &RunOptions<'_>,
) -> AppResult<Plan<E>> {
    let progress = options.progress;
    let mut refs = if E::EXTERNAL_REFS && table.has(EXTERNAL_ID) {
        Some(load_refs::<E>(conn, user, table, options.match_on).await?)
    } else {
        None
    };
    let mut keys: Vec<String> = table
        .rows
        .iter()
        .filter_map(row_key::<E>)
        .filter(|key| !key.is_empty())
        .collect();
    // The records the rows' references name are rows of this run too.
    if let Some(refs) = refs.as_ref().filter(|r| r.by_ref) {
        keys.extend(refs.known.values().filter_map(|(_, t)| match t {
            Target::Record { key, .. } => key.clone(),
            Target::Gone => None,
        }));
    }
    let mut plan = Plan {
        actions: Vec::new(),
        unchanged: 0,
        skipped: 0,
        attach: Vec::new(),
        errors: Vec::new(),
        stopped: false,
    };
    let mut custom = match load_custom::<E>(conn, user, table).await? {
        Ok(custom) => custom,
        Err(header_errors) => {
            // A column of a custom field that does not exist: refused before any row is read.
            plan.errors = header_errors;
            return Ok(plan);
        }
    };
    let stored: HashMap<String, E::Stored> =
        E::load(conn, user, &keys).await?.into_iter().collect();
    if let Some(custom) = custom.as_mut() {
        let ids: Vec<Uuid> = stored.values().map(E::stored_id).collect();
        custom.stored =
            custom_fields::load_values(conn, user.company_id, custom.entity, &ids, true).await?;
    }
    let mut context = E::context(conn, user, table).await?;

    let mut seen: HashMap<String, usize> = HashMap::new();
    let total = table.rows.len();
    for (n, row) in table.rows.iter().enumerate() {
        let state = RowState {
            stored: &stored,
            seen: &mut seen,
            refs: refs.as_mut(),
            custom: custom.as_ref(),
            skip_unmatched_products: options.skip_unmatched_products,
        };
        plan_one::<E>(conn, user, &mut context, state, row, &mut plan).await?;
        tick(progress, Phase::Validating, n + 1, total);
        // A file this wrong is refused whatever else is in it; do not keep collecting.
        if limit_reached(&table.width_errors, plan.errors.len(), row.line) && n + 1 < total {
            plan.stopped = true;
            break;
        }
    }
    Ok(plan)
}

/// What the rows of a run share: the stored records by key, the keys seen so far and the
/// external references.
struct RowState<'a, E: Importable> {
    stored: &'a HashMap<String, E::Stored>,
    seen: &'a mut HashMap<String, usize>,
    refs: Option<&'a mut Refs>,
    custom: Option<&'a CustomRun>,
    skip_unmatched_products: bool,
}

/// The shared part of one row: the key is present and unique, the external reference (if any)
/// is consistent, the rest is the entity's.
async fn plan_one<E: Importable>(
    conn: &mut PgConnection,
    user: &CurrentUser,
    context: &mut E::Context,
    state: RowState<'_, E>,
    row: &Row,
    plan: &mut Plan<E>,
) -> AppResult<()> {
    let RowState {
        stored,
        seen,
        refs,
        custom,
        skip_unmatched_products,
    } = state;
    let mut cells =
        Cells::new(row, &mut plan.errors).skip_unmatched_products(skip_unmatched_products);
    let before = cells.error_count();
    // A row without a key value that is matched on its external reference (ADR 0121).
    let keyless = E::KEY_OPTIONAL_WITH_EXTERNAL_ID
        && refs.as_ref().is_some_and(|r| r.by_ref)
        && row_ref(row).is_some()
        && E::KEY_COLUMNS.iter().all(|c| row.get_trimmed(c).is_none());
    let mut key = if keyless {
        String::new()
    } else {
        let mut missing = false;
        for column in E::KEY_COLUMNS {
            if cells.trimmed(column).value().is_none() {
                cells.error(Some(column), key_required::<E>(column));
                missing = true;
            }
        }
        let Some(key) = row_key::<E>(row).filter(|_| !missing) else {
            return Ok(());
        };
        key
    };
    // The external reference of the row (ADR 0103): the record it names, or the one to store.
    let mut named: Option<(RefKey, Uuid, Option<String>)> = None;
    let mut new_ref = None;
    if let Some(refs) = refs {
        match row_ref(row) {
            None => {}
            Some(Err((column, message))) => {
                cells.error(Some(column), message);
                return Ok(());
            }
            Some(Ok(rk)) => {
                if let Some(first) = refs.seen.insert(rk.clone(), row.line) {
                    cells.error(
                        Some(EXTERNAL_ID),
                        format!(
                            "{EXTERNAL_ID} {} of {} appears twice (first on line {first})",
                            rk.1, rk.0
                        ),
                    );
                    return Ok(());
                }
                match refs.known.get(&rk) {
                    Some((
                        _,
                        Target::Record {
                            id,
                            key: record_key,
                        },
                    )) => {
                        if refs.by_ref
                            && let Some(k) = record_key
                        {
                            key = k.clone();
                        }
                        named = Some((rk, *id, record_key.clone()));
                    }
                    Some((stale, Target::Gone)) => {
                        new_ref = Some(NewRef {
                            key: rk,
                            stale: Some(stale.id),
                        })
                    }
                    None => {
                        new_ref = Some(NewRef {
                            key: rk,
                            stale: None,
                        })
                    }
                }
            }
        }
    }
    // A record to create from a row without a key has no key to be found twice by: its reference
    // is what tells two such rows apart, and that is checked above.
    let unkeyed = keyless && key.is_empty();
    if let Some(first) = (!unkeyed)
        .then(|| seen.insert(key.clone(), row.line))
        .flatten()
    {
        cells.error(
            Some(E::KEY_COLUMNS[0]),
            format!(
                "{} {} appears twice (first on line {first})",
                E::KEY_COLUMNS.join(" / "),
                shown_key::<E>(&key)
            ),
        );
        return Ok(());
    }
    let current = stored.get(&key);
    if let Some((rk, id, record_key)) = &named
        && current.map(E::stored_id) != Some(*id)
    {
        if record_key.as_ref() == Some(&key) {
            // Matched by the reference, but the record was renamed after it was looked up:
            // plan again against the committed data.
            return Err(AppError::Conflict(format!(
                "{} {} changed while it was imported",
                E::AUDIT_ENTITY,
                shown_key::<E>(&key)
            )));
        }
        let owner = record_key
            .as_deref()
            .map(|k| format!(" ({})", shown_key::<E>(k)))
            .unwrap_or_default();
        cells.error(
            Some(EXTERNAL_ID),
            format!(
                "{EXTERNAL_ID} {} of {} already belongs to another {}{owner}",
                rk.1,
                rk.0,
                E::AUDIT_ENTITY
            ),
        );
        return Ok(());
    }
    let change = E::plan_row(conn, user, context, &key, current, row, &mut cells).await?;
    // The custom values of the row (ADR 0118): only what differs from the stored ones counts.
    let custom_changes = match custom {
        Some(c) => {
            let stored = current.and_then(|s| c.stored.get(&E::stored_id(s)));
            let changes = custom_fields::effective_changes(stored, row_custom(c, &mut cells));
            // The write checks the limit too; here the row is reported instead of the run failing.
            if custom_fields::merged_len(stored, &changes) > custom_fields::MAX_VALUES {
                cells.error(None, custom_fields::too_many_values());
            }
            changes
        }
        None => Vec::new(),
    };
    if cells.error_count() > before {
        return Ok(());
    }
    if cells.skipped_unmatched_product() {
        plan.skipped += 1;
        return Ok(());
    }
    match current {
        Some(c) if E::unchanged(c, &change) => {
            let id = E::stored_id(c);
            if custom_changes.is_empty() {
                plan.unchanged += 1;
            } else {
                plan.actions.push(Action::CustomOnly {
                    id,
                    custom: custom_changes,
                });
            }
            if let Some(r) = new_ref {
                plan.attach.push((id, r));
            }
        }
        Some(c) => plan.actions.push(Action::Update {
            id: E::stored_id(c),
            key,
            change,
            new_ref,
            custom: custom_changes,
        }),
        None => plan.actions.push(Action::Create {
            key,
            change,
            new_ref,
            custom: custom_changes,
        }),
    }
    Ok(())
}

/// Stores the external reference of a written record with its audit event.
async fn store_ref<E: Importable>(
    conn: &mut PgConnection,
    user: &CurrentUser,
    options: &RunOptions<'_>,
    record_id: Uuid,
    new_ref: &NewRef,
) -> AppResult<()> {
    let id =
        external_refs::attach(conn, user, E::KEY, record_id, &new_ref.key, new_ref.stale).await?;
    let data = audit_data(
        options,
        external_refs::audit_data(E::KEY, record_id, &new_ref.key),
    );
    audit::record(conn, user, external_refs::AUDIT_ENTITY, id, "created", data).await?;
    Ok(())
}

/// The `data` of an audit event: the entity's fields, the source of the file and the job, if any.
fn audit_data(
    options: &RunOptions<'_>,
    mut data: serde_json::Map<String, serde_json::Value>,
) -> serde_json::Value {
    data.insert("source".into(), options.format.audit_source().into());
    if let Some(job) = options.import_job {
        data.insert("import_job".into(), job.to_string().into());
    }
    data.into()
}

/// Writes the custom values a row sets or clears, with their audit event (ADR 0118).
async fn store_custom<E: Importable>(
    conn: &mut PgConnection,
    user: &CurrentUser,
    options: &RunOptions<'_>,
    record_id: Uuid,
    custom: Vec<Change>,
) -> AppResult<()> {
    if custom.is_empty() {
        return Ok(());
    }
    let Some(entity) = custom_entity::<E>()? else {
        return Ok(());
    };
    let mut extra = Map::new();
    extra.insert("source".into(), options.format.audit_source().into());
    if let Some(job) = options.import_job {
        extra.insert("import_job".into(), job.to_string().into());
    }
    custom_fields::apply(conn, user, entity, record_id, custom, None, extra).await?;
    Ok(())
}

/// Fails when the run belongs to a job that is no longer running under its claim. With `lock` the
/// job row is also locked until the transaction ends, so a reclaim cannot take the job over
/// between this check and the commit.
async fn still_claimed(
    conn: &mut PgConnection,
    options: &RunOptions<'_>,
    lock: bool,
) -> AppResult<()> {
    let (Some(job), Some(claim)) = (options.import_job, options.claim) else {
        return Ok(());
    };
    let query = if lock {
        "SELECT id FROM core.import_jobs
         WHERE id = $1 AND status = 'running' AND claim_token = $2 FOR UPDATE"
    } else {
        "SELECT id FROM core.import_jobs
         WHERE id = $1 AND status = 'running' AND claim_token = $2"
    };
    let held: Option<Uuid> = sqlx::query_scalar(query)
        .bind(job)
        .bind(claim)
        .fetch_optional(conn)
        .await?;
    if held.is_some() {
        Ok(())
    } else {
        Err(AppError::ConflictCode(
            "import_claim_lost",
            "the import was taken over by another run; nothing was written".into(),
        ))
    }
}

/// One attempt: plan in a transaction and, when the plan is clean and this is no dry run, write
/// it. A unique-key conflict at write time (a concurrent creation of the same key or barcode)
/// fails the attempt; [`csv_io::with_replan`] then plans again against the committed data.
async fn attempt<E: Importable>(
    pool: &PgPool,
    user: &CurrentUser,
    table: &Table,
    options: &RunOptions<'_>,
) -> AppResult<ImportReport> {
    let mut tx = pool.begin().await?;
    // The custom-field lock is the first lock of the transaction (ADR 0118): `verify` and
    // `load_refs` take row locks, and a shared request queued behind an administrator's exclusive
    // one while holding them could deadlock. `load_custom` takes it again later, which is a no-op.
    if custom_entity::<E>()?.is_some() && !custom_columns(table).is_empty() {
        custom_fields::lock_definitions(&mut tx, user.company_id, false).await?;
    }
    if let Some(job) = options.completion {
        job.verify(&mut tx, user).await?;
    }
    let plan = plan::<E>(&mut tx, user, table, options).await?;
    let more = plan.stopped || table.errors_truncated;
    let mut report = ImportReport::planned(plan.unchanged, &table.width_errors, plan.errors, more);
    report.skipped = plan.skipped;
    for a in &plan.actions {
        match a {
            Action::Create { .. } => report.created += 1,
            Action::Update { .. } | Action::CustomOnly { .. } => report.updated += 1,
        }
    }
    if !report.errors.is_empty() || options.dry_run {
        return Ok(report);
    }
    still_claimed(&mut tx, options, false).await?;
    let total = plan.actions.len();
    for (n, a) in plan.actions.into_iter().enumerate() {
        match a {
            Action::Create {
                key,
                change,
                new_ref,
                custom,
            } => {
                let id = new_id();
                E::create(&mut tx, user, id, &change).await?;
                let event = E::audit_event(id, &key, &change, true);
                let data = audit_data(options, event.data);
                audit::record(&mut tx, user, event.entity, event.id, event.action, data).await?;
                if let Some(r) = &new_ref {
                    store_ref::<E>(&mut tx, user, options, id, r).await?;
                }
                store_custom::<E>(&mut tx, user, options, id, custom).await?;
            }
            Action::Update {
                id,
                key,
                change,
                new_ref,
                custom,
            } => {
                E::update(&mut tx, user, id, &change).await?;
                let event = E::audit_event(id, &key, &change, false);
                let data = audit_data(options, event.data);
                audit::record(&mut tx, user, event.entity, event.id, event.action, data).await?;
                if let Some(r) = &new_ref {
                    store_ref::<E>(&mut tx, user, options, id, r).await?;
                }
                store_custom::<E>(&mut tx, user, options, id, custom).await?;
            }
            Action::CustomOnly { id, custom } => {
                store_custom::<E>(&mut tx, user, options, id, custom).await?;
            }
        }
        tick(options.progress, Phase::Writing, n + 1, total);
    }
    for (id, r) in &plan.attach {
        store_ref::<E>(&mut tx, user, options, *id, r).await?;
    }
    still_claimed(&mut tx, options, true).await?;
    if let Some(completion) = options.completion {
        completion.complete(&mut tx, &report).await?;
    }
    tx.commit().await?;
    Ok(report)
}

/// Runs an import of the bound `table` as `user`: checks every row, and unless there are errors or
/// `options.dry_run`, writes everything in one transaction with one audit event per created or
/// updated record. A concurrent unique-key conflict makes it plan again, at most
/// [`csv_io::MAX_PLAN_ATTEMPTS`] times. The report holds the counts, or the errors with nothing
/// written; turning it into a response is up to the caller ([`ImportReport::into_response`]).
///
/// The permission is the caller's to check (the HTTP helper [`import_request`] and a job do).
pub async fn run_import<E: Importable>(
    pool: &PgPool,
    user: &CurrentUser,
    table: &Table,
    options: &RunOptions<'_>,
) -> AppResult<ImportReport> {
    csv_io::with_replan(|| attempt::<E>(pool, user, table, options)).await
}

/// The fields a file of the entity is bound against, in export order: the column names, and
/// `<prefix>_*` for a per-language family (see [`crate::import::is_known_field`]).
pub fn column_names<E: Importable>() -> Vec<String> {
    let mut names: Vec<String> = E::COLUMNS.iter().map(|c| c.field()).collect();
    // The columns of the custom fields (ADR 0118): any `cf_<key>`; the engine checks the keys.
    if E::CUSTOM_FIELDS.is_some() {
        names.push(CUSTOM_FIELD_FIELD.to_string());
    }
    names
}

/// The HTTP side of an import: checks the write permission, reads `body` (any of the three
/// formats, detected from the bytes) with the limits of one request, runs the import and returns
/// the report.
pub async fn import_request<E: Importable>(
    pool: &PgPool,
    user: &CurrentUser,
    params: &ImportParams,
    body: &[u8],
) -> AppResult<(StatusCode, Json<ImportReport>)> {
    user.require(E::WRITE)?;
    let (bytes, sheet) = (body.to_vec(), params.sheet.clone());
    // Parsing is CPU work on up to a request's worth of file: keep it off the async threads.
    let read = tokio::task::spawn_blocking(move || {
        let known = column_names::<E>();
        let known: Vec<&str> = known.iter().map(String::as_str).collect();
        read_table(
            &bytes,
            sheet.as_deref(),
            &Limits::request(),
            &known,
            E::KEY_COLUMNS,
            None,
        )
    })
    .await
    .map_err(|e| AppError::Internal(e.into()))?;
    let (format, table) = match read {
        Ok(read) => read,
        Err(errors) => return Ok(ImportReport::failed(errors).into_response()),
    };
    let options = RunOptions::new(format).dry_run(params.dry_run);
    Ok(run_import::<E>(pool, user, &table, &options)
        .await?
        .into_response())
}

/// The formats an export can be asked for.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum ExportFormat {
    #[default]
    Csv,
    Xlsx,
    Ods,
}

impl From<ExportFormat> for Format {
    fn from(f: ExportFormat) -> Self {
        match f {
            ExportFormat::Csv => Format::Csv,
            ExportFormat::Xlsx => Format::Xlsx,
            ExportFormat::Ods => Format::Ods,
        }
    }
}

/// Query parameters of the export endpoints.
#[derive(Debug, Default, Deserialize, IntoParams)]
pub struct ExportParams {
    /// `csv` (default), `xlsx` or `ods`.
    #[param(inline)]
    pub format: Option<ExportFormat>,
}

/// The header and typed rows of an export as `user` (checks the read permission).
pub async fn export_rows<E: Importable>(
    pool: &PgPool,
    user: &CurrentUser,
) -> AppResult<ExportTable> {
    user.require(E::READ)?;
    let mut table = E::export(pool, user).await?;
    if let Some(entity) = custom_entity::<E>()? {
        append_custom_columns(pool, user, entity, &mut table).await?;
    }
    Ok(table)
}

/// Appends one column `cf_<key>` per active custom field of the company, ordered by sort order
/// and key, with the stored values of the record of each row (ADR 0118). Numbers and booleans
/// are typed cells, the rest text, so an export imports back as unchanged.
async fn append_custom_columns(
    pool: &PgPool,
    user: &CurrentUser,
    entity: custom_fields::Entity,
    table: &mut ExportTable,
) -> AppResult<()> {
    if table.record_ids.len() != table.rows.len() {
        return Err(AppError::Internal(anyhow::anyhow!(
            "the export of {entity:?} does not name the record of every row"
        )));
    }
    let mut conn = pool.acquire().await?;
    let defs = custom_fields::definitions(&mut conn, user.company_id, entity, false).await?;
    if defs.is_empty() {
        return Ok(());
    }
    let values =
        custom_fields::load_values(&mut conn, user.company_id, entity, &table.record_ids, false)
            .await?;
    table
        .header
        .extend(defs.iter().map(|d| custom_fields::column_name(&d.key)));
    for (row, id) in table.rows.iter_mut().zip(&table.record_ids) {
        let stored = values.get(id);
        row.extend(
            defs.iter()
                .map(|d| export_cell(d, stored.and_then(|s| s.get(&d.key)))),
        );
    }
    Ok(())
}

/// The cell of a stored custom value (see the kinds in [`custom_fields`]).
fn export_cell(def: &CustomFieldDefinition, value: Option<&Value>) -> CellValue {
    use custom_fields::Kind;
    let Some(value) = value else {
        return CellValue::Empty;
    };
    match (def.kind, value) {
        (Kind::Number, Value::String(s)) => csv_io::parse_decimal(s)
            .map(CellValue::Number)
            .unwrap_or_else(|_| CellValue::text(s.clone())),
        (Kind::Boolean, Value::Bool(b)) => CellValue::Bool(*b),
        _ => CellValue::text(custom_fields::value_text(value)),
    }
}

/// An export as a download in `format`: one sheet named after the entity for the spreadsheet
/// formats, the CSV of ADR 0029 for `csv`.
pub async fn export_request<E: Importable>(
    pool: &PgPool,
    user: &CurrentUser,
    params: &ExportParams,
) -> AppResult<(HeaderMap, Vec<u8>)> {
    let format = Format::from(params.format.unwrap_or_default());
    let table = export_rows::<E>(pool, user).await?;
    let body = tokio::task::spawn_blocking(move || {
        let header: Vec<&str> = table.header.iter().map(String::as_str).collect();
        write(format, E::FILE_STEM, &header, table.rows)
    })
    .await
    .map_err(|e| AppError::Internal(e.into()))??;
    Ok(download(format, E::FILE_STEM, body))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    #[derive(Default)]
    struct Recorder(Mutex<Vec<(Phase, usize)>>);

    impl Progress for Recorder {
        fn report(&self, phase: Phase, processed: usize) {
            if let Ok(mut v) = self.0.lock() {
                v.push((phase, processed));
            }
        }
    }

    #[test]
    fn progress_is_reported_every_so_often_and_at_the_end() {
        let r = Recorder::default();
        let total = PROGRESS_EVERY * 2 + 3;
        for done in 1..=total {
            tick(&r, Phase::Validating, done, total);
        }
        let got = r.0.lock().map(|v| v.clone()).unwrap_or_default();
        let counts: Vec<usize> = got.iter().map(|(_, n)| *n).collect();
        assert_eq!(counts, [PROGRESS_EVERY, PROGRESS_EVERY * 2, total]);
        assert!(got.iter().all(|(p, _)| *p == Phase::Validating));
        assert_eq!(Phase::Writing.as_str(), "writing");
    }

    #[test]
    fn later_reader_errors_do_not_stop_the_check_of_earlier_rows() {
        let at = |row| RowError {
            row,
            column: None,
            message: String::new(),
            limit: false,
            names_file_column: false,
        };
        let max = csv_io::MAX_REPORTED_ERRORS;
        // The reader's errors are all on lines after 10: row 10 is checked whatever they are.
        let late: Vec<RowError> = (11..11 + max).map(at).collect();
        assert!(!limit_reached(&late, 0, 10));
        assert!(!limit_reached(&late, max - 1, 10));
        assert!(limit_reached(&late, max, 10));
        // Once the lines up to the row hold enough problems, the first `max` are known.
        assert!(limit_reached(&late, 0, 10 + max));
        assert!(!limit_reached(&late, 0, 10 + max - 1));
    }

    #[test]
    fn options_builder_and_audit_data() {
        let job = Uuid::nil();
        let options = RunOptions::new(Format::Xlsx).dry_run(true).import_job(job);
        assert!(options.dry_run);
        let mut extra = serde_json::Map::new();
        extra.insert("code".into(), "C1".into());
        assert_eq!(
            audit_data(&options, extra),
            serde_json::json!({
                "code": "C1",
                "source": "xlsx_import",
                "import_job": job.to_string(),
            })
        );
        let plain = RunOptions::new(Format::Csv);
        assert_eq!(
            audit_data(&plain, Default::default()),
            serde_json::json!({ "source": "csv_import" })
        );
        assert_eq!(
            audit_data(&RunOptions::new(Format::Ods), Default::default())["source"],
            "ods_import"
        );
    }

    #[test]
    fn a_key_of_several_columns_is_shown_with_slashes() {
        let key = composite_key(&["P-100", "Z1", "2027-01-01"]);
        assert_eq!(shown_parts(&key, 3, 3), "P-100 / Z1 / 2027-01-01");
        assert_eq!(shown_parts("C1", 1, 1), "C1");
        // Optional parts are shown only when they have a value.
        assert_eq!(shown_parts(&key, 2, 3), "P-100 / Z1 / 2027-01-01");
        let open = composite_key(&["S1", "P-100", "", "supplier"]);
        assert_eq!(shown_parts(&open, 2, 4), "S1 / P-100 / supplier");
        // No value can fake a boundary between parts.
        let odd = composite_key(&["A\u{1f}B", "\",\""]);
        assert_eq!(
            key_parts(&odd, 2),
            Some(vec!["A\u{1f}B".to_string(), "\",\"".to_string()])
        );
        assert_ne!(odd, composite_key(&["A", "B\u{1f}\",\""]));
        assert_eq!(composite_key(&["C1"]), "C1");
        assert_eq!(key_parts("C1", 1), Some(vec!["C1".to_string()]));
        assert_eq!(key_parts("C1", 2), None);
    }

    #[test]
    fn export_formats_are_lowercase_and_default_to_csv() {
        let p: ExportParams = serde_json::from_str(r#"{"format":"ods"}"#).unwrap();
        assert_eq!(Format::from(p.format.unwrap()), Format::Ods);
        assert!(serde_json::from_str::<ExportParams>(r#"{"format":"xls"}"#).is_err());
        assert_eq!(ExportFormat::default(), ExportFormat::Csv);
        assert!(ExportParams::default().format.is_none());
    }
}
