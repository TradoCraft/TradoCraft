//! Running an import job (ADR 0067 section 6). One function does the work for both callers: the
//! HTTP handler runs a small job inline, the worker runs a queued one. A job row is in `running`
//! when it gets here and leaves as `done` or `failed`.
//!
//! A run is tied to one claim: whoever sets `status = 'running'` also sets a fresh `claim_token`,
//! and progress, heartbeat and outcome are written only while that token is on the row. A run that
//! was reclaimed meanwhile therefore cannot overwrite the run that took its place.
//!
//! What a worker does:
//!
//! 1. [`claim_next`] a queued job (or any claim of its own that sets `status = 'running'`),
//! 2. [`run_claimed`] it: builds the requester as [`CurrentUser::for_member`] and calls
//!    [`run_job`] with the limits of a background job.
//!
//! A run with errors in the file is `done` with the errors listed and nothing written; `failed`
//! is only for a run that could not be carried out.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use tokio::sync::watch;
use tokio::task::JoinHandle;
use tradocraft_core::csv_io::{ImportReport, RowError};
use tradocraft_core::import::{
    bind_with_transforms, exceeds_limits, keep_one_keyless_per_reference,
    keep_one_per_normalized_key, read_raw, skip_filtered, BoxFuture, CellValue, JobCompletion,
    Limits, MatchOn, OnDuplicate, Phase, Progress, RawRow, RawTable, RowFilter, RunOptions,
    MAX_FILTER_VALUE,
};
use tradocraft_core::{AppError, AppResult, CurrentUser, Permission};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::mapping::{self, ColumnPair};
use crate::registry;

/// Most errors a job keeps; `error_count` holds the full number.
pub const MAX_STORED_ERRORS: usize = 10_000;

/// The least time between two progress writes.
const PROGRESS_THROTTLE: Duration = Duration::from_millis(500);
/// How often a running job proves it is alive even when no rows are reported.
const HEARTBEAT_EVERY: Duration = Duration::from_secs(30);

const FILE_GONE: &str = "the uploaded file is no longer available";

/// One problem of an import, as stored with the job and shown to the person.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct StoredError {
    /// Line (CSV) or sheet row where the problem is; the header is at its own row.
    pub row: usize,
    /// The column the problem concerns; null for the row as a whole.
    pub column: Option<String>,
    pub message: String,
    /// The column of the file the refused value came from, as the header names it; absent when
    /// the problem does not trace back to a cell of the file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_column: Option<String>,
    /// That cell of the row as the file has it, trimmed; absent for an empty cell and for one
    /// too long to be the value of a condition.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
}

impl From<&RowError> for StoredError {
    fn from(e: &RowError) -> Self {
        StoredError {
            row: e.row,
            column: e.column.clone(),
            message: e.message.clone(),
            file_column: None,
            value: None,
        }
    }
}

/// What is needed to say which cell of the file an error is about.
struct ErrorSource {
    bytes: Vec<u8>,
    sheet: Option<String>,
    limits: Limits,
    /// (file column, field) of the mapping; `None` when columns are fields by their names.
    pairs: Option<Vec<(String, String)>>,
}

/// Fills `file_column` and `value` of the errors that concern one cell. `found` are the errors
/// `errors` were stored from, in the same order: each says whether its column is the file's own
/// (transforms and lookups) or a field (checks of the entity), which can share a name.
fn locate_cells(
    errors: &mut [StoredError],
    found: &[bool],
    raw: &RawTable,
    pairs: Option<&[(String, String)]>,
) {
    let same = |a: &str, b: &str| a.trim().to_lowercase() == b.trim().to_lowercase();
    let position = |name: &str| raw.header.iter().position(|h| same(h, name));
    let rows: HashMap<usize, &RawRow> = raw.rows.iter().map(|r| (r.row, r)).collect();
    let mut columns: HashMap<(String, bool), Option<usize>> = HashMap::new();
    for (error, &of_file) in errors.iter_mut().zip(found) {
        let (Some(column), Some(row)) = (&error.column, rows.get(&error.row)) else {
            continue;
        };
        let at = *columns
            .entry((column.clone(), of_file))
            .or_insert_with(|| match pairs {
                Some(pairs) => pairs
                    .iter()
                    .find(|(file, field)| same(if of_file { file } else { field }, column))
                    .and_then(|(file, _)| position(file)),
                None => position(column),
            });
        let Some(at) = at else { continue };
        error.file_column = Some(raw.header[at].trim().to_string());
        error.value = row
            .cells
            .get(at)
            .and_then(CellValue::render)
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty() && v.chars().count() <= MAX_FILTER_VALUE);
    }
}

/// The errors to store (at most `max`) and the full number of errors.
pub fn cap_errors(errors: &[RowError], max: usize) -> (usize, Vec<StoredError>) {
    (
        errors.len(),
        errors.iter().take(max).map(StoredError::from).collect(),
    )
}

/// A job a worker has claimed.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct ClaimedJob {
    pub id: Uuid,
    pub company_id: Uuid,
    pub requested_by: Option<Uuid>,
    /// The token of this claim; every write of the run is conditioned on it.
    pub claim: Uuid,
}

/// Takes the oldest queued job and marks it running (`FOR UPDATE SKIP LOCKED`, so several workers
/// never take the same one). Counts the attempt.
pub async fn claim_next(pool: &PgPool) -> AppResult<Option<ClaimedJob>> {
    Ok(sqlx::query_as(
        "UPDATE core.import_jobs
         SET status = 'running', phase = 'reading', started_at = now(), heartbeat_at = now(),
             attempts = attempts + 1, processed_rows = 0, claim_token = gen_random_uuid()
         WHERE id = (SELECT id FROM core.import_jobs WHERE status = 'queued'
                     ORDER BY created_at LIMIT 1 FOR UPDATE SKIP LOCKED)
         RETURNING id, company_id, requested_by, claim_token AS claim",
    )
    .fetch_optional(pool)
    .await?)
}

/// Runs a claimed job as its requester with the limits of a background job. A requester who is
/// gone, deactivated or no longer a member of the company fails the job.
pub async fn run_claimed(
    pool: &PgPool,
    blobs: &tradocraft_core::BlobStore,
    job: &ClaimedJob,
    limits: &Limits,
) -> AppResult<()> {
    let Some(requested_by) = job.requested_by else {
        return fail_job(
            pool,
            job.id,
            job.claim,
            "the user who started the import no longer exists",
        )
        .await;
    };
    match CurrentUser::for_member(pool, requested_by, job.company_id).await {
        Ok(user) => run_job(pool, blobs, job.id, job.claim, &user, limits).await,
        Err(AppError::Forbidden(message)) => fail_job(pool, job.id, job.claim, &message).await,
        // The database is unreachable: leave the job running; its heartbeat goes stale and it is
        // queued again.
        Err(e) => Err(e),
    }
}

/// What a job needs to run.
#[derive(sqlx::FromRow)]
struct JobToRun {
    entity: String,
    file_id: Option<Uuid>,
    sheet: Option<String>,
    #[sqlx(json(nullable))]
    columns: Option<Vec<ColumnPair>>,
    dry_run: bool,
    requested_by: Option<Uuid>,
    #[sqlx(json)]
    filters: Vec<RowFilter>,
    #[sqlx(try_from = "String")]
    on_duplicate: OnDuplicate,
    #[sqlx(try_from = "String")]
    match_on: MatchOn,
    skip_unmatched_products: bool,
}

/// Why a job could not be carried out: the text stored as its `message`.
enum Failure {
    Terminal(String),
    Retry(AppError),
}

impl From<AppError> for Failure {
    fn from(e: AppError) -> Self {
        match e {
            AppError::Forbidden(m) => Failure::Terminal(format!("not allowed: {m}")),
            AppError::Internal(e) => {
                tracing::error!(error = ?e, "import job failed");
                Failure::Terminal("internal error while importing".into())
            }
            other => Failure::Terminal(other.to_string()),
        }
    }
}

impl From<sqlx::Error> for Failure {
    fn from(e: sqlx::Error) -> Self {
        AppError::from(e).into()
    }
}

struct Finished {
    total_rows: usize,
    /// Rows left out by conditions, the duplicate rule, or the unmatched-product rule.
    skipped: usize,
    report: ImportReport,
    /// To locate the errors of the report in the file.
    source: Option<Arc<ErrorSource>>,
}

/// Runs the job `job_id` (status `running` under the token `claim`, in `user`'s company) as `user`
/// and writes its outcome:
/// `done` with the counts or the errors, or `failed` with a message. `Err` only when the job row
/// could not be read or written at all (database trouble, no such running job, a user who is not
/// the requester), or storage could not be read for an operational reason; the job then stays as it is and is picked up again by the heartbeat rule.
///
/// The file is read and bound with `limits`; the permission to write the entity and `imports.admin`
/// are checked for `user` here, so a role changed since the job was queued counts.
pub async fn run_job(
    pool: &PgPool,
    blobs: &tradocraft_core::BlobStore,
    job_id: Uuid,
    claim: Uuid,
    user: &CurrentUser,
    limits: &Limits,
) -> AppResult<()> {
    let job: JobToRun = sqlx::query_as(
        "SELECT entity, file_id, sheet,
                CASE WHEN columns->>0 = 'transforms-v1' THEN columns - 0 ELSE columns END AS columns,
                dry_run, requested_by, filters, on_duplicate,
                match_on, skip_unmatched_products
         FROM core.import_jobs
         WHERE id = $1 AND company_id = $2 AND status = 'running' AND claim_token = $3",
    )
    .bind(job_id)
    .bind(user.company_id)
    .bind(claim)
    .fetch_optional(pool)
    .await?
    .ok_or(AppError::NotFound("running import job"))?;
    if job.requested_by.is_some_and(|r| r != user.user_id) {
        return Err(AppError::Forbidden(
            "an import job runs as the user who requested it".into(),
        ));
    }
    match execute(pool, blobs, job_id, claim, &job, user, limits).await {
        // The engine committed the result together with the writes.
        Ok(finished) if !job.dry_run && finished.report.errors.is_empty() => Ok(()),
        Ok(finished) => {
            let mut conn = pool.acquire().await?;
            let written = finish_done(
                &mut conn,
                job_id,
                claim,
                finished.total_rows,
                finished.skipped,
                &finished.report,
                finished.source.as_ref(),
            )
            .await?;
            lost_claim_notice(job_id, written);
            Ok(())
        }
        // StopOnDrop ends the heartbeat; the worker's stale-claim recovery retries this job.
        Err(Failure::Retry(error)) => Err(error),
        Err(Failure::Terminal(message)) => fail_job(pool, job_id, claim, &message).await,
    }
}

async fn execute(
    pool: &PgPool,
    blobs: &tradocraft_core::BlobStore,
    job_id: Uuid,
    claim: Uuid,
    job: &JobToRun,
    user: &CurrentUser,
    limits: &Limits,
) -> Result<Finished, Failure> {
    let entity = registry::entity(&job.entity).ok_or_else(|| {
        Failure::Terminal(format!("'{}' is not an importable entity", job.entity))
    })?;
    user.require(Permission::ImportsAdmin)?;
    user.require(entity.write_permission())?;

    sqlx::query(
        "UPDATE core.import_jobs SET phase = 'reading', heartbeat_at = now()
         WHERE id = $1 AND claim_token = $2",
    )
    .bind(job_id)
    .bind(claim)
    .execute(pool)
    .await?;
    // The heartbeat runs from here to the end, reading the file included: reading 50 MiB takes
    // long enough for the job to look dead to another worker.
    let (sink, writer) = progress_writer(pool.clone(), job_id, claim);
    let writer = StopOnDrop(writer);
    let file_id = job
        .file_id
        .ok_or_else(|| Failure::Terminal(FILE_GONE.into()))?;
    let storage_key: String = sqlx::query_scalar(
        "SELECT storage_key FROM core.import_files WHERE id = $1 AND company_id = $2",
    )
    .bind(file_id)
    .bind(user.company_id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| Failure::Terminal(FILE_GONE.into()))?;
    let bytes = blobs.get(&storage_key).await.map_err(|error| match error {
        AppError::NotFound(_) => Failure::Terminal(FILE_GONE.into()),
        other => Failure::Retry(other),
    })?;

    // Reading is CPU work on up to 50 MiB: keep it off the async threads.
    let (pairs, fixed, transforms) = match job.columns.as_deref() {
        Some(columns) => {
            let (pairs, fixed) = mapping::to_pairs(columns);
            (Some(pairs), fixed, mapping::to_transforms(columns))
        }
        None => (None, Vec::new(), Vec::new()),
    };
    let source = Arc::new(ErrorSource {
        bytes,
        sheet: job.sheet.clone(),
        limits: *limits,
        pairs: pairs.clone(),
    });
    let file = source.clone();
    let sheet = job.sheet.clone();
    let filters = job.filters.clone();
    let match_on = job.match_on;
    let limits = *limits;
    let reader = entity.clone();
    let read = tokio::task::spawn_blocking(move || {
        // The reserved fields of external references (ADR 0103) too.
        let known = reader.fields();
        let known: Vec<&str> = known.iter().map(String::as_str).collect();
        let key_columns: Vec<&str> = reader
            .describe()
            .key_columns
            .iter()
            .map(String::as_str)
            .collect();
        let (format, mut raw) = read_raw(&file.bytes, sheet.as_deref(), &limits)?;
        // A run that matches on external ids may leave the key out (ADR 0121); each row then
        // needs its key or its external id, which the import checks row by row.
        let has_external_id = match pairs.as_deref() {
            Some(pairs) => pairs.iter().any(|(_, field)| field_is_external_id(field)),
            None => raw.header.iter().any(|h| field_is_external_id(h)),
        } || fixed.iter().any(|(field, _)| field_is_external_id(field));
        let required: Vec<&str> = if reader.key_optional_with_external_id()
            && match_on == MatchOn::ExternalId
            && has_external_id
        {
            Vec::new()
        } else {
            key_columns.clone()
        };
        // Skipped rows are left out before binding: they are neither checked nor counted.
        let filtered = skip_filtered(&mut raw, &filters)?;
        let table = bind_with_transforms(
            raw,
            &known,
            &required,
            pairs.as_deref(),
            &fixed,
            &transforms,
        )?;
        Ok((format, table, filtered))
    })
    .await
    .map_err(|e| {
        tracing::error!(error = ?e, "reading an import file panicked");
        Failure::Terminal("internal error while reading the file".into())
    })?;
    // Problems of the header or the file as a whole are the result of the run, not a failure.
    let (format, mut table, filtered) = match read {
        Ok(read) => read,
        Err(errors) => {
            return Ok(Finished {
                total_rows: 0,
                skipped: 0,
                report: ImportReport::failed(errors),
                source: None,
            })
        }
    };

    // Ids of another system become keys (one query per lookup column) before the duplicate rule,
    // which must see the keys the engine will see.
    let lookups = resolve_lookups(pool, user, &mut table).await?;
    let required: Vec<&str> = entity
        .describe()
        .key_columns
        .iter()
        .map(String::as_str)
        .collect();
    let mut duplicates =
        keep_one_per_normalized_key(&mut table, &required, job.on_duplicate, |key| {
            entity.normalize_key(key)
        });
    if entity.key_optional_with_external_id() && match_on == MatchOn::ExternalId {
        duplicates += keep_one_keyless_per_reference(&mut table, &required, job.on_duplicate);
    }
    let skipped = filtered + duplicates;

    let total_rows = table.rows.len() + table.failed_rows;
    sqlx::query(
        "UPDATE core.import_jobs SET phase = 'validating', total_rows = $2, processed_rows = 0,
                heartbeat_at = now() WHERE id = $1 AND claim_token = $3",
    )
    .bind(job_id)
    .bind(clamp(total_rows))
    .bind(claim)
    .execute(pool)
    .await?;

    let outcome = JobOutcome {
        source: source.clone(),
        lookups,
        job_id,
        claim,
        total_rows,
        skipped,
    };
    let mut options = RunOptions::new(format)
        .dry_run(job.dry_run)
        .import_job(job_id)
        .claim(claim)
        .match_on(job.match_on)
        .skip_unmatched_products(job.skip_unmatched_products)
        .progress(&sink);
    options.completion = Some(&outcome);
    let result = entity.run(pool, user, &table, &options).await;
    // Progress updates only match running jobs, so they cannot overwrite a committed result.
    writer.stop().await;
    let report = result?;
    Ok(Finished {
        total_rows: total_rows - report.skipped,
        skipped: skipped + report.skipped,
        report,
        source: Some(source),
    })
}

fn field_is_external_id(field: &str) -> bool {
    field
        .trim()
        .eq_ignore_ascii_case(tradocraft_core::import::EXTERNAL_ID)
}

/// Replaces the ids of the lookup columns of `table` by the keys of the records they name
/// (ADR 0119): one non-locking query per column. A row with an unknown id is left out of the
/// table and reported with the other rows the binding could not use.
async fn resolve_lookups(
    pool: &PgPool,
    user: &CurrentUser,
    table: &mut tradocraft_core::import::Table,
) -> Result<Vec<LookupCheck>, Failure> {
    let mut checks = Vec::new();
    for n in 0..table.lookups().len() {
        let lookup = table.lookups()[n].clone();
        let target = registry::entity(&lookup.entity).ok_or_else(|| {
            Failure::Terminal(format!("'{}' is not an importable entity", lookup.entity))
        })?;
        user.require(target.read_permission())?;
        let ids = table.lookup_ids(n);
        if ids.is_empty() {
            continue;
        }
        let mut conn = pool.acquire().await?;
        let found = tradocraft_core::import::external_refs::resolve(
            &mut conn,
            user,
            &target,
            &lookup.source,
            &ids,
        )
        .await?;
        table.apply_lookup(n, &found.values);
        checks.push(LookupCheck {
            entity: lookup.entity,
            source: lookup.source,
            found,
        });
    }
    Ok(checks)
}

fn clamp(n: usize) -> i32 {
    i32::try_from(n).unwrap_or(i32::MAX)
}

/// The progress task of a run; it ends with the run on every path, an early return included.
struct StopOnDrop(JoinHandle<()>);

impl StopOnDrop {
    async fn stop(mut self) {
        self.0.abort();
        let _ = (&mut self.0).await;
    }
}

impl Drop for StopOnDrop {
    fn drop(&mut self) {
        self.0.abort();
    }
}

/// Hands the progress of the import, a synchronous callback inside its transaction, to a task that
/// writes it on a connection of its own. Only the latest state is kept, so the import never waits
/// and the writes are throttled; the task also keeps the heartbeat alive.
struct JobProgress {
    tx: watch::Sender<(Phase, usize)>,
}

impl Progress for JobProgress {
    fn report(&self, phase: Phase, processed: usize) {
        self.tx.send_replace((phase, processed));
    }
}

fn progress_writer(pool: PgPool, job_id: Uuid, claim: Uuid) -> (JobProgress, JoinHandle<()>) {
    let (tx, mut rx) = watch::channel((Phase::Validating, 0usize));
    let task = tokio::spawn(async move {
        let mut beat = tokio::time::interval_at(
            tokio::time::Instant::now() + HEARTBEAT_EVERY,
            HEARTBEAT_EVERY,
        );
        loop {
            tokio::select! {
                changed = rx.changed() => {
                    if changed.is_err() {
                        break;
                    }
                    let (phase, processed) = *rx.borrow_and_update();
                    let written = sqlx::query(
                        "UPDATE core.import_jobs SET phase = $2, processed_rows = $3,
                                heartbeat_at = now()
                         WHERE id = $1 AND status = 'running' AND claim_token = $4",
                    )
                    .bind(job_id)
                    .bind(phase.as_str())
                    .bind(clamp(processed))
                    .bind(claim)
                    .execute(&pool)
                    .await;
                    if let Err(e) = written {
                        tracing::warn!(job = %job_id, error = %e, "writing import progress failed");
                    }
                    tokio::time::sleep(PROGRESS_THROTTLE).await;
                }
                _ = beat.tick() => {
                    let _ = sqlx::query(
                        "UPDATE core.import_jobs SET heartbeat_at = now()
                         WHERE id = $1 AND status = 'running' AND claim_token = $2",
                    )
                    .bind(job_id)
                    .bind(claim)
                    .execute(&pool)
                    .await;
                }
            }
        }
    });
    (JobProgress { tx }, task)
}

struct LookupCheck {
    entity: String,
    source: String,
    found: tradocraft_core::import::external_refs::LookupResult,
}

struct JobOutcome {
    source: Arc<ErrorSource>,
    lookups: Vec<LookupCheck>,
    job_id: Uuid,
    claim: Uuid,
    total_rows: usize,
    skipped: usize,
}

impl JobCompletion for JobOutcome {
    fn verify<'a>(
        &'a self,
        conn: &'a mut sqlx::PgConnection,
        user: &'a CurrentUser,
    ) -> BoxFuture<'a, AppResult<()>> {
        Box::pin(async move {
            for check in &self.lookups {
                // Both the reference and the mutable key must still name the same record.
                // Lock both so a rename or reassignment cannot race destination planning.
                let (table, id, key) = match check.entity.as_str() {
                    "customers" => ("crm.customers", "id", "code"),
                    "products" => ("products.products", "id", "code"),
                    "suppliers" => ("purchasing.suppliers", "id", "code"),
                    "contacts" => ("crm.contact_emails", "contact_id", "email"),
                    _ => return Err(AppError::Validation("unsupported lookup target".into())),
                };
                let ids: Vec<_> = check.found.values.keys().collect();
                if ids.is_empty() {
                    continue;
                }
                let primary = if check.entity == "contacts" {
                    "AND t.is_primary"
                } else {
                    ""
                };
                let rows: Vec<(String, Uuid, String)> =
                    sqlx::query_as(sqlx::AssertSqlSafe(format!(
                        "SELECT r.external_id, r.record_id, t.{key} FROM core.external_refs r
                     JOIN {table} t ON t.{id} = r.record_id
                     WHERE r.company_id = $1 AND r.entity = $2 AND r.source = $3
                     AND r.external_id = ANY($4) {primary}
                     ORDER BY r.id FOR SHARE OF r,t"
                    )))
                    .bind(user.company_id)
                    .bind(&check.entity)
                    .bind(&check.source)
                    .bind(&ids)
                    .fetch_all(&mut *conn)
                    .await?;
                if rows.len() != ids.len()
                    || rows.iter().any(|(id, record, key)| {
                        check.found.records.get(id) != Some(record)
                            || check.found.values.get(id) != Some(key)
                    })
                {
                    return Err(AppError::Conflict(
                        "a lookup changed during import; check the file again".into(),
                    ));
                }
            }
            Ok(())
        })
    }

    fn complete<'a>(
        &'a self,
        conn: &'a mut sqlx::PgConnection,
        report: &'a ImportReport,
    ) -> BoxFuture<'a, AppResult<()>> {
        Box::pin(async move {
            let written = finish_done(
                conn,
                self.job_id,
                self.claim,
                self.total_rows - report.skipped,
                self.skipped + report.skipped,
                report,
                Some(&self.source),
            )
            .await?;
            if written != 1 {
                return Err(AppError::ConflictCode(
                    "import_claim_lost",
                    "the import job could not be completed".into(),
                ));
            }
            Ok(())
        })
    }
}

async fn finish_done(
    conn: &mut sqlx::PgConnection,
    job_id: Uuid,
    claim: Uuid,
    total_rows: usize,
    skipped: usize,
    report: &ImportReport,
    source: Option<&Arc<ErrorSource>>,
) -> AppResult<u64> {
    let (error_count, mut errors) = cap_errors(&report.errors, MAX_STORED_ERRORS);
    if let Some(source) = source
        && !errors.is_empty()
    {
        let source = source.clone();
        let of_file: Vec<bool> = report
            .errors
            .iter()
            .take(errors.len())
            .map(|e| e.names_file_column)
            .collect();
        errors = tokio::task::spawn_blocking(move || {
            // The file was read once already; should it not read again, the errors stay as
            // they are.
            if let Ok((_, raw)) = read_raw(&source.bytes, source.sheet.as_deref(), &source.limits) {
                locate_cells(&mut errors, &of_file, &raw, source.pairs.as_deref());
            }
            errors
        })
        .await
        .map_err(|e| AppError::Internal(e.into()))?;
    }
    // A run with errors wrote nothing, whatever the engine counted on the way.
    let (created, updated, unchanged) = if error_count > 0 {
        (0, 0, 0)
    } else {
        (report.created, report.updated, report.unchanged)
    };
    let written = sqlx::query(
        "UPDATE core.import_jobs
         SET status = 'done', phase = NULL, total_rows = $2, processed_rows = $2,
             created_count = $3, updated_count = $4, unchanged_count = $5,
             error_count = $6, errors = $7, message = NULL, skipped_count = $9,
             finished_at = now(), heartbeat_at = now()
         WHERE id = $1 AND status = 'running' AND claim_token = $8",
    )
    .bind(job_id)
    .bind(clamp(total_rows))
    .bind(clamp(created))
    .bind(clamp(updated))
    .bind(clamp(unchanged))
    .bind(clamp(error_count))
    .bind(sqlx::types::Json(errors))
    .bind(claim)
    .bind(clamp(skipped))
    .execute(conn)
    .await?;
    Ok(written.rows_affected())
}

/// A run whose claim is gone (the job was reclaimed or ended) writes nothing; say so in the log.
fn lost_claim_notice(job_id: Uuid, rows_affected: u64) {
    if rows_affected == 0 {
        tracing::warn!(job = %job_id, "an import run lost its claim; its outcome was not stored");
    }
}

/// Ends the job `job_id` as `failed` with `message`, if it is still running under `claim`.
pub async fn fail_job(pool: &PgPool, job_id: Uuid, claim: Uuid, message: &str) -> AppResult<()> {
    let written = sqlx::query(
        "UPDATE core.import_jobs
         SET status = 'failed', phase = NULL, message = $2, finished_at = now(), heartbeat_at = now()
         WHERE id = $1 AND status = 'running' AND claim_token = $3",
    )
    .bind(job_id)
    .bind(message)
    .bind(claim)
    .execute(pool)
    .await?;
    lost_claim_notice(job_id, written.rows_affected());
    Ok(())
}

/// Whether a file can be run within one request: it is within the request limits. A file that is
/// refused for any other reason also counts, so the inline run reports that problem as the result
/// of the job instead of queueing something that can never succeed.
pub async fn fits_one_request(bytes: Vec<u8>, sheet: Option<String>) -> AppResult<bool> {
    let limits = Limits::request();
    if bytes.len() > limits.file_bytes {
        return Ok(false);
    }
    let read = tokio::task::spawn_blocking(move || {
        read_raw(&bytes, sheet.as_deref(), &limits).map(|_| ())
    })
    .await
    .map_err(|e| AppError::Internal(e.into()))?;
    Ok(match read {
        Ok(()) => true,
        Err(errors) => !exceeds_limits(&errors),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn error(row: usize) -> RowError {
        RowError {
            row,
            column: Some("code".into()),
            message: format!("problem {row}"),
            limit: false,
            names_file_column: false,
        }
    }

    #[test]
    fn errors_are_traced_to_their_cell_of_the_file() {
        let (_, raw) = read_raw(
            b"Code,VAT ,Name,vat_number\nA1, BE0 ,Acme,x\nA2,,Beta,y\n",
            None,
            &Limits::request(),
        )
        .unwrap();
        let pairs = vec![
            ("code".to_string(), "code".to_string()),
            ("vat".to_string(), "vat_number".to_string()),
            ("vat_number".to_string(), "city".to_string()),
        ];
        let stored = |row, column: &str| StoredError {
            row,
            column: Some(column.into()),
            message: "bad".into(),
            file_column: None,
            value: None,
        };
        // By field, by file column, an empty cell, a fixed value and the header row.
        let mut errors = vec![
            stored(2, "vat_number"),
            stored(2, "VAT"),
            stored(3, "vat_number"),
            stored(2, "country_code"),
            stored(1, "vat_number"),
        ];
        locate_cells(
            &mut errors,
            &[false, true, false, false, false],
            &raw,
            Some(&pairs),
        );
        // A file column named like another field is told apart by where the error came from.
        let mut same_name = vec![stored(2, "vat_number"), stored(2, "vat_number")];
        locate_cells(&mut same_name, &[true, false], &raw, Some(&pairs));
        assert_eq!(same_name[0].value.as_deref(), Some("x"));
        assert_eq!(same_name[1].value.as_deref(), Some("BE0"));
        let found: Vec<_> = errors
            .iter()
            .map(|e| (e.file_column.as_deref(), e.value.as_deref()))
            .collect();
        assert_eq!(
            found,
            [
                (Some("VAT"), Some("BE0")),
                (Some("VAT"), Some("BE0")),
                (Some("VAT"), None),
                (None, None),
                (None, None),
            ]
        );
        // Without a mapping a field is the column of its name.
        let mut errors = vec![stored(2, "name")];
        locate_cells(&mut errors, &[false], &raw, None);
        assert_eq!(errors[0].value.as_deref(), Some("Acme"));
    }

    #[test]
    fn stored_errors_are_capped_but_the_full_count_is_kept() {
        let errors: Vec<RowError> = (2..2 + MAX_STORED_ERRORS + 5).map(error).collect();
        let (count, stored) = cap_errors(&errors, MAX_STORED_ERRORS);
        assert_eq!(count, MAX_STORED_ERRORS + 5);
        assert_eq!(stored.len(), MAX_STORED_ERRORS);
        assert_eq!(stored[0].row, 2);
        assert_eq!(stored[MAX_STORED_ERRORS - 1].row, MAX_STORED_ERRORS + 1);
        let (count, stored) = cap_errors(&errors[..3], MAX_STORED_ERRORS);
        assert_eq!((count, stored.len()), (3, 3));
        assert_eq!(cap_errors(&[], MAX_STORED_ERRORS), (0, vec![]));
    }
}
