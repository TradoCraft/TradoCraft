//! The shared import and export engine (ADR 0067 section 1). An entity supplies an
//! [`Importable`]; everything else lives here.
//!
//! [`run_import`] is callable outside an HTTP handler (a background job calls it): it takes the
//! pool, the user to run as and the bound table, and returns the [`ImportReport`] as a value.

use std::collections::HashMap;

use axum::http::{HeaderMap, StatusCode};
use axum::Json;
use serde::Deserialize;
use sqlx::{PgConnection, PgPool};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::auth::CurrentUser;
use crate::csv_io::{self, ImportParams, ImportReport, RowError};
use crate::error::{AppError, AppResult};
use crate::import::external_refs::{self, KnownRef, MatchOn, RefKey, EXTERNAL_ID, EXTERNAL_SOURCE};
use crate::import::importable::{key_width, Importable, NoProgress, Phase, Progress};
use crate::import::{
    composite_key, download, key_parts, read_table, write, Cells, ExportTable, Format, Limits, Row,
    Table,
};
use crate::{audit, new_id};

/// How often (in rows) the progress sink is told how far an import is.
pub const PROGRESS_EVERY: usize = 500;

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

    pub fn progress<'b>(self, progress: &'b dyn Progress) -> RunOptions<'b> {
        RunOptions {
            format: self.format,
            dry_run: self.dry_run,
            import_job: self.import_job,
            claim: self.claim,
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
    },
    Update {
        id: Uuid,
        key: String,
        change: E::Change,
        new_ref: Option<NewRef>,
    },
}

/// The outcome of checking a whole file: what to write and what was found wrong.
struct Plan<E: Importable> {
    actions: Vec<Action<E>>,
    unchanged: usize,
    skipped: usize,
    /// Unchanged records that get a new external reference.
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
fn row_key<E: Importable>(row: &crate::import::Row) -> Option<String> {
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
    let mut keys: Vec<String> = table.rows.iter().filter_map(row_key::<E>).collect();
    // The records the rows' references name are rows of this run too.
    if let Some(refs) = refs.as_ref().filter(|r| r.by_ref) {
        keys.extend(refs.known.values().filter_map(|(_, t)| match t {
            Target::Record { key, .. } => key.clone(),
            Target::Gone => None,
        }));
    }
    let stored: HashMap<String, E::Stored> =
        E::load(conn, user, &keys).await?.into_iter().collect();
    let mut context = E::context(conn, user, table).await?;

    let mut plan = Plan {
        actions: Vec::new(),
        unchanged: 0,
        skipped: 0,
        attach: Vec::new(),
        errors: Vec::new(),
        stopped: false,
    };
    let mut seen: HashMap<String, usize> = HashMap::new();
    let total = table.rows.len();
    for (n, row) in table.rows.iter().enumerate() {
        let state = RowState {
            stored: &stored,
            seen: &mut seen,
            refs: refs.as_mut(),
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
        skip_unmatched_products,
    } = state;
    let mut cells =
        Cells::new(row, &mut plan.errors).skip_unmatched_products(skip_unmatched_products);
    let before = cells.error_count();
    let mut missing = false;
    for column in E::KEY_COLUMNS {
        if cells.trimmed(column).value().is_none() {
            cells.error(Some(column), format!("{column} is required"));
            missing = true;
        }
    }
    let Some(mut key) = row_key::<E>(row).filter(|_| !missing) else {
        return Ok(());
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
    if let Some(first) = seen.insert(key.clone(), row.line) {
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
    if cells.error_count() > before {
        return Ok(());
    }
    if cells.skipped_unmatched_product() {
        plan.skipped += 1;
        return Ok(());
    }
    match current {
        Some(c) if E::unchanged(c, &change) => {
            plan.unchanged += 1;
            if let Some(r) = new_ref {
                plan.attach.push((E::stored_id(c), r));
            }
        }
        Some(c) => plan.actions.push(Action::Update {
            id: E::stored_id(c),
            key,
            change,
            new_ref,
        }),
        None => plan.actions.push(Action::Create {
            key,
            change,
            new_ref,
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
    let plan = plan::<E>(&mut tx, user, table, options).await?;
    let more = plan.stopped || table.errors_truncated;
    let mut report = ImportReport::planned(plan.unchanged, &table.width_errors, plan.errors, more);
    report.skipped = plan.skipped;
    for a in &plan.actions {
        match a {
            Action::Create { .. } => report.created += 1,
            Action::Update { .. } => report.updated += 1,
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
            } => {
                let id = new_id();
                E::create(&mut tx, user, id, &change).await?;
                let event = E::audit_event(id, &key, &change, true);
                let data = audit_data(options, event.data);
                audit::record(&mut tx, user, event.entity, event.id, event.action, data).await?;
                if let Some(r) = &new_ref {
                    store_ref::<E>(&mut tx, user, options, id, r).await?;
                }
            }
            Action::Update {
                id,
                key,
                change,
                new_ref,
            } => {
                E::update(&mut tx, user, id, &change).await?;
                let event = E::audit_event(id, &key, &change, false);
                let data = audit_data(options, event.data);
                audit::record(&mut tx, user, event.entity, event.id, event.action, data).await?;
                if let Some(r) = &new_ref {
                    store_ref::<E>(&mut tx, user, options, id, r).await?;
                }
            }
        }
        tick(options.progress, Phase::Writing, n + 1, total);
    }
    for (id, r) in &plan.attach {
        store_ref::<E>(&mut tx, user, options, *id, r).await?;
    }
    still_claimed(&mut tx, options, true).await?;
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
    E::COLUMNS.iter().map(|c| c.field()).collect()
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
    E::export(pool, user).await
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
