//! The worker's pass over the Microsoft 365 calendar sync (ADR 0128).
//!
//! For every company whose connection is in force:
//!
//! 1. **Write.** Each synced meeting changed since it was last written (its `updated_at` is
//!    newer than `pushed_version`) is created, changed or cancelled in the organizer's calendar.
//!    The occurrences of a series that were moved, changed or cancelled follow, one by one; what
//!    was written for each is remembered, so an occurrence is only written again when it changed.
//!    A failure is tried again later, waiting longer each time (up to six hours). A meeting
//!    deleted in Outlook is created again: TradoCraft's meeting stands.
//! 2. **Read the answers and the organizer's changes.** Every ten minutes per meeting, once its
//!    current version is written, the attendees' answers that Exchange collected are read and
//!    recorded like an answer by mail: only one given after the answer on record counts, and none
//!    when the meeting changed while they were read. The title, text, place and times the
//!    organizer changed in Outlook are taken into the meeting, and a meeting deleted there is
//!    cancelled (ADR 0138).
//!
//! A pass works for one generation of the connection. While it writes or reads a meeting it holds
//! the connection's row FOR SHARE, so switching the connection off or changing it waits for that
//! one meeting, and the next meeting sees the change and ends the pass; its status is written
//! only onto the generation it worked for. No other database lock is held while Graph is asked.

use std::collections::BTreeMap;

use chrono::{DateTime, Duration, Utc};
use serde_json::json;
use sqlx::{FromRow, PgPool, Postgres, Transaction};
use tradocraft_helpdesk::mailboxes::{
    SecretLookup, SecretRequest, BIND_ENV_PREFIX, SECRET_ENV_PREFIX,
};
use uuid::Uuid;

use super::graph::{code_of, status_of, App, CalendarClient, Remote};
use super::mapping::{self, GraphAttendee, Meeting, OccurrenceChange};
use crate::model::*;
use crate::readback::{self, Seen};
use crate::replies;

/// Exchange refuses to move an occurrence onto or past the day of its neighbour.
const CROSSING: &str = "ErrorOccurrenceCrossingBoundary";
/// The meeting is not in the mailbox (as opposed to a mailbox that is not there).
const NOT_FOUND: &str = "ErrorItemNotFound";

/// Meetings written per company and pass; the rest follow in the next pass.
const WRITES_PER_PASS: i64 = 50;
/// Meetings whose answers are read per company and pass.
const READS_PER_PASS: i64 = 50;
/// How often the answers of one meeting are read.
const READ_EVERY_MINUTES: i32 = 10;
/// The longest wait before a failed meeting is tried again.
const MAX_BACKOFF_MINUTES: i64 = 360;

/// What a pass did.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct SyncReport {
    /// Meetings written (created, changed or cancelled).
    pub written: usize,
    /// Answers recorded.
    pub answers: usize,
    /// Meetings changed or deleted in Outlook whose change was taken.
    pub taken: usize,
    /// Meetings that could not be written or read; tried again later.
    pub failed: usize,
}

#[derive(FromRow)]
struct ConnectionRow {
    company_id: Uuid,
    tenant_id: String,
    client_id: String,
    secret_ref: String,
    generation: Uuid,
}

/// One pass over every company's connection. Errors of one company or meeting are written to its
/// status and do not stop the others.
pub async fn sync_microsoft(
    db: &PgPool,
    client: &CalendarClient,
    secrets: SecretLookup<'_>,
) -> anyhow::Result<SyncReport> {
    // The poller over all companies; each company's rows are reached through its connection.
    let connections: Vec<ConnectionRow> = sqlx::query_as(
        "SELECT company_id, tenant_id, client_id, secret_ref, generation
         FROM calendar.microsoft_connections WHERE active ORDER BY company_id",
    )
    .fetch_all(db)
    .await?;
    let mut report = SyncReport::default();
    for c in connections {
        let req = SecretRequest {
            reference: &c.secret_ref,
            company_id: c.company_id,
            hosts: Vec::new(),
        };
        let Some(secret) = secrets(&req) else {
            status(
                db,
                c.company_id,
                c.generation,
                Some(format!(
                    "the worker has no {SECRET_ENV_PREFIX}{r} variable, or {BIND_ENV_PREFIX}{r} does not allow this company",
                    r = c.secret_ref
                )),
            )
            .await?;
            continue;
        };
        // One worker at a time per company: two would write the same occurrence twice. The lock
        // belongs to this connection and goes with it if the worker dies.
        let mut lock = db.acquire().await?;
        let key = format!("calendar-microsoft-{}", c.company_id);
        let mine: bool = sqlx::query_scalar("SELECT pg_try_advisory_lock(hashtextextended($1, 0))")
            .bind(&key)
            .fetch_one(&mut *lock)
            .await?;
        if !mine {
            continue;
        }
        let outcome = sync_company(db, client, &c, secret, &mut report).await;
        sqlx::query("SELECT pg_advisory_unlock(hashtextextended($1, 0))")
            .bind(&key)
            .execute(&mut *lock)
            .await?;
        outcome?;
    }
    Ok(report)
}

async fn sync_company(
    db: &PgPool,
    client: &CalendarClient,
    c: &ConnectionRow,
    secret: String,
    report: &mut SyncReport,
) -> anyhow::Result<()> {
    {
        let app = App {
            tenant_id: c.tenant_id.clone(),
            client_id: c.client_id.clone(),
            client_secret: secret,
        };
        if let Err(e) = client.sign_in(&app).await {
            tracing::warn!(company = %c.company_id, error = %e, "Microsoft 365 sign-in failed");
            status(db, c.company_id, c.generation, Some(format!("{e:#}"))).await?;
            return Ok(());
        }
        let mut first_error = None;
        let pass = Pass {
            db,
            client,
            app: &app,
            company_id: c.company_id,
            generation: c.generation,
        };
        for id in pass.due_writes().await? {
            // The connection changed meanwhile: what remains is for the new one.
            let Some(fence) = pass.fence().await? else {
                return Ok(());
            };
            match pass.write(id).await {
                Ok(true) => report.written += 1,
                Ok(false) => {}
                Err(e) => {
                    report.failed += 1;
                    tracing::warn!(event = %id, error = %e, "writing a meeting to Microsoft 365 failed");
                    first_error.get_or_insert_with(|| format!("{e:#}"));
                }
            }
            fence.commit().await?;
        }
        for (id, graph_id, mailbox, version) in pass.due_reads().await? {
            let Some(fence) = pass.fence().await? else {
                return Ok(());
            };
            match pass.read(id, &graph_id, &mailbox, version).await {
                Ok((n, taken)) => {
                    report.answers += n;
                    report.taken += usize::from(taken);
                }
                Err(e) => {
                    report.failed += 1;
                    tracing::warn!(event = %id, error = %e, "reading answers from Microsoft 365 failed");
                    first_error.get_or_insert_with(|| format!("{e:#}"));
                }
            }
            fence.commit().await?;
        }
        let error = match first_error {
            Some(e) => Some(e),
            None => pending(db, c.company_id).await?,
        };
        status(db, c.company_id, c.generation, error).await?;
    }
    Ok(())
}

/// Meetings that failed earlier and wait for their next try: the connection is not clear while
/// they do, even in a pass that did not try them.
async fn pending(db: &PgPool, company_id: Uuid) -> anyhow::Result<Option<String>> {
    let (n, error): (i64, Option<String>) = sqlx::query_as(
        "SELECT count(*), min(m.last_error) FROM calendar.microsoft_events m
         JOIN calendar.events e ON e.id = m.event_id AND e.company_id = m.company_id
         WHERE m.company_id = $1 AND m.last_error IS NOT NULL AND e.synced_to = 'microsoft'",
    )
    .bind(company_id)
    .fetch_one(db)
    .await?;
    Ok(error.map(|e| format!("{n} meeting(s) wait to be written again: {e}")))
}

/// Writes the outcome of a pass on the connection, if it is still the generation the pass
/// worked for.
async fn status(
    db: &PgPool,
    company_id: Uuid,
    generation: Uuid,
    error: Option<String>,
) -> anyhow::Result<()> {
    let error = error.map(|e| e.chars().take(500).collect::<String>());
    sqlx::query(
        "UPDATE calendar.microsoft_connections
         SET last_error = $2, last_ok_at = CASE WHEN $2 IS NULL THEN now() ELSE last_ok_at END
         WHERE company_id = $1 AND generation = $3",
    )
    .bind(company_id)
    .bind(error)
    .bind(generation)
    .execute(db)
    .await?;
    Ok(())
}

/// The transaction id of the `n`-th create of a meeting (the first is the meeting's id).
fn transaction_id(id: Uuid, n: i32) -> String {
    if n <= 1 {
        id.to_string()
    } else {
        format!("{id}-{n}")
    }
}

struct Pass<'a> {
    db: &'a PgPool,
    client: &'a CalendarClient,
    app: &'a App,
    company_id: Uuid,
    generation: Uuid,
}

#[derive(FromRow)]
struct MapRow {
    mailbox: String,
    graph_id: Option<String>,
    master_hash: Option<String>,
    shape_hash: Option<String>,
    applied: sqlx::types::Json<BTreeMap<String, Applied>>,
    cancelled: bool,
    attempts: i32,
    submitted: bool,
    creates: i32,
    tenant_id: Option<String>,
}

/// What a read found of a meeting in the mailbox.
enum Found {
    Meeting(Box<Remote>),
    /// Deleted in Outlook.
    Deleted,
    /// Not to be read now (the mailbox does not answer for it).
    Nothing,
    /// Read, but the organizer may no longer change the meeting here: only the answers count.
    Unauthorized(Box<Remote>),
}

/// What was written for one occurrence of a series.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
struct Applied {
    /// Fingerprint of the occurrence's change.
    fp: String,
    /// The occurrence in the mailbox, once found.
    id: Option<String>,
}

/// What has been written so far, saved whatever happens next.
struct Progress {
    graph_id: Option<String>,
    master_hash: Option<String>,
    shape_hash: Option<String>,
    applied: BTreeMap<String, Applied>,
    cancelled: bool,
    /// Exchange may hold the meeting (a create was sent), and how many creates were sent.
    submitted: bool,
    creates: i32,
    /// The meeting itself (not only an occurrence) was written in this pass.
    wrote_master: bool,
}

fn occurrence_fingerprint(x: &ExceptionRow) -> String {
    mapping::fingerprint(&json!({
        "cancelled": x.cancelled, "start": x.starts_at, "end": x.ends_at, "title": x.title,
        "description": x.description, "location": x.location, "online": x.online_url,
    }))
}

impl Pass<'_> {
    /// Holds the connection as this pass knows it (FOR SHARE) for one meeting; `None` once it was
    /// switched off, changed or removed.
    async fn fence(&self) -> anyhow::Result<Option<Transaction<'static, Postgres>>> {
        let mut tx = self.db.begin().await?;
        let held: Option<i32> = sqlx::query_scalar(
            "SELECT 1 FROM calendar.microsoft_connections
             WHERE company_id = $1 AND generation = $2 AND active FOR SHARE",
        )
        .bind(self.company_id)
        .bind(self.generation)
        .fetch_optional(&mut *tx)
        .await?;
        Ok(held.map(|_| tx))
    }

    /// Records, before Exchange is asked to create the meeting, that it may hold it from now on.
    async fn submit(&self, id: Uuid, creates: i32) -> anyhow::Result<()> {
        sqlx::query(
            "UPDATE calendar.microsoft_events
             SET submitted_at = coalesce(submitted_at, now()), creates = $3, graph_id = NULL,
                 tenant_id = coalesce(tenant_id, $4), updated_at = now()
             WHERE event_id = $1 AND company_id = $2",
        )
        .bind(id)
        .bind(self.company_id)
        .bind(creates)
        .bind(self.app.tenant_id.to_lowercase())
        .execute(self.db)
        .await?;
        Ok(())
    }

    /// Synced meetings changed since they were last written, and due.
    async fn due_writes(&self) -> anyhow::Result<Vec<Uuid>> {
        Ok(sqlx::query_scalar(
            "SELECT e.id FROM calendar.events e
             LEFT JOIN calendar.microsoft_events m ON m.event_id = e.id AND m.company_id = e.company_id
             WHERE e.company_id = $1 AND e.synced_to = 'microsoft'
               AND (m.pushed_version IS NULL OR m.pushed_version < e.updated_at)
               AND (m.next_try_at IS NULL OR m.next_try_at <= now())
             ORDER BY e.updated_at, e.id
             LIMIT $2",
        )
        .bind(self.company_id)
        .bind(WRITES_PER_PASS)
        .fetch_all(self.db)
        .await?)
    }

    /// Written meetings whose answers are due to be read: not cancelled, not over (a series is
    /// read as long as it exists), and written as they are now, so the answers in Exchange are
    /// about this version. With the version they are read for.
    async fn due_reads(&self) -> anyhow::Result<Vec<(Uuid, String, String, DateTime<Utc>)>> {
        Ok(sqlx::query_as(
            "SELECT m.event_id, m.graph_id, m.mailbox, e.updated_at FROM calendar.microsoft_events m
             JOIN calendar.events e ON e.id = m.event_id AND e.company_id = m.company_id
             WHERE m.company_id = $1 AND m.graph_id IS NOT NULL AND NOT m.cancelled
               AND m.pushed_version >= e.updated_at
               AND e.status = 'confirmed' AND (e.rrule IS NOT NULL OR e.ends_at > now())
               AND (m.answers_read_at IS NULL
                    OR m.answers_read_at < now() - make_interval(mins => $3))
             ORDER BY m.answers_read_at NULLS FIRST, m.event_id
             LIMIT $2",
        )
        .bind(self.company_id)
        .bind(READS_PER_PASS)
        .bind(READ_EVERY_MINUTES)
        .fetch_all(self.db)
        .await?)
    }

    /// Writes one meeting, and records how far it got. False when it was left for the next pass
    /// (changed while it was read), so nothing was written.
    async fn write(&self, id: Uuid) -> anyhow::Result<bool> {
        let mut conn = self.db.acquire().await?;
        let row: EventRow = sqlx::query_as(sqlx::AssertSqlSafe(format!(
            "{EVENT_SELECT} WHERE e.id = $1 AND e.company_id = $2"
        )))
        .bind(id)
        .bind(self.company_id)
        .fetch_one(&mut *conn)
        .await?;
        let organizer_email: String = sqlx::query_scalar(
            "SELECT lower(u.email) FROM core.users u
             JOIN core.user_companies uc ON uc.user_id = u.id AND uc.company_id = $2
             WHERE u.id = $1",
        )
        .bind(row.organizer_id)
        .bind(self.company_id)
        .fetch_optional(&mut *conn)
        .await?
        .unwrap_or_default();
        sqlx::query(
            "INSERT INTO calendar.microsoft_events (event_id, company_id, mailbox)
             VALUES ($1, $2, $3) ON CONFLICT (event_id) DO NOTHING",
        )
        .bind(id)
        .bind(self.company_id)
        .bind(&organizer_email)
        .execute(&mut *conn)
        .await?;
        let map: MapRow = sqlx::query_as(
            "SELECT mailbox, graph_id, master_hash, shape_hash, applied, cancelled, attempts,
                    submitted_at IS NOT NULL AS submitted, creates, tenant_id
             FROM calendar.microsoft_events WHERE event_id = $1 AND company_id = $2",
        )
        .bind(id)
        .bind(self.company_id)
        .fetch_one(&mut *conn)
        .await?;
        let attendees: Vec<GraphAttendee> =
            crate::invites::attendees(&mut conn, self.company_id, id, row.organizer_id)
                .await?
                .into_iter()
                .map(|(r, _)| GraphAttendee {
                    email: r.email,
                    name: r.name,
                    role: r.role,
                })
                .collect();
        let exceptions = exceptions_of(&mut conn, &[id]).await?;
        // The meeting and its occurrences are read one after the other: a change saved in
        // between (a dragged series carries its occurrences to their new places) would pair the
        // old series with the new occurrences. Left to the next pass, which reads them anew.
        let current: Option<DateTime<Utc>> = sqlx::query_scalar(
            "SELECT updated_at FROM calendar.events WHERE id = $1 AND company_id = $2",
        )
        .bind(id)
        .bind(self.company_id)
        .fetch_optional(&mut *conn)
        .await?;
        if current != Some(row.updated_at) {
            return Ok(false);
        }
        drop(conn);
        let mut p = Progress {
            graph_id: map.graph_id.clone(),
            master_hash: map.master_hash.clone(),
            shape_hash: map.shape_hash.clone(),
            applied: map.applied.0.clone(),
            cancelled: map.cancelled,
            submitted: map.submitted,
            creates: map.creates,
            wrote_master: false,
        };
        // Handed to another tenant (the connection's tenant changed since): this one cannot reach
        // it, and writing it here would invite the attendees a second time.
        let outcome = match map.tenant_id.as_deref() {
            Some(t) if !t.eq_ignore_ascii_case(&self.app.tenant_id) => Err(anyhow::anyhow!(
                "this meeting is in the Microsoft 365 calendars of tenant {t}, which the connection no longer reaches"
            )),
            _ => {
                self.push(&row, &map.mailbox, &attendees, &exceptions, &mut p)
                    .await
            }
        };
        // What Outlook shows once the meeting itself is written: a change made there later is
        // told from it.
        let seen = p.wrote_master.then(|| Seen::written(&row));
        self.save(
            id,
            row.updated_at,
            &p,
            map.attempts,
            outcome.as_ref().err(),
            seen.as_ref(),
        )
        .await?;
        outcome.map(|()| true)
    }

    async fn push(
        &self,
        row: &EventRow,
        mailbox: &str,
        attendees: &[GraphAttendee],
        exceptions: &[ExceptionRow],
        p: &mut Progress,
    ) -> anyhow::Result<()> {
        if mailbox.is_empty() {
            anyhow::bail!("the organizer has no e-mail address");
        }
        let tz = row.tz();
        let event = mapping::event(&Meeting {
            title: &row.title,
            description: &row.description,
            location: &row.location,
            online_url: &row.online_url,
            starts_at: row.starts_at,
            ends_at: row.ends_at,
            all_day: row.all_day,
            tz,
            rrule: row.rrule.as_deref(),
            private: row.visibility == MeetingVisibility::Private.as_str(),
            attendees,
        });
        if row.is_cancelled() {
            // A create was sent and its answer lost: Exchange may have invited. The same create
            // (same transaction id) finds the meeting, so that it can be cancelled.
            if p.graph_id.is_none()
                && p.submitted
                && !p.cancelled
                && let Ok(event) = &event
            {
                let gid = self
                    .client
                    .create(self.app, mailbox, event, &transaction_id(row.id, p.creates))
                    .await?;
                p.graph_id = Some(gid);
            }
            if let Some(gid) = &p.graph_id
                && !p.cancelled
            {
                // Gone already counts as cancelled.
                self.client.cancel(self.app, mailbox, gid).await?;
            }
            p.cancelled = true;
            return Ok(());
        }
        let event = event
            .map_err(|why| anyhow::anyhow!("Microsoft 365 cannot repeat this meeting: {why}"))?;
        let master = mapping::fingerprint(&event);
        let shape = mapping::fingerprint(&mapping::shape(&event));
        match p.graph_id.clone() {
            None => {
                // A create sent before whose answer was lost is sent again as it was (same
                // transaction id): Exchange finds the first.
                let again = p.submitted;
                if !p.submitted {
                    p.creates += 1;
                    self.submit(row.id, p.creates).await?;
                    p.submitted = true;
                }
                let gid = self
                    .client
                    .create(
                        self.app,
                        mailbox,
                        &event,
                        &transaction_id(row.id, p.creates),
                    )
                    .await?;
                // The first may hold an older version of the meeting: written over with this one.
                // Kept first: a write over it that fails leaves it known, to be written again.
                p.graph_id = Some(gid.clone());
                if again {
                    self.client.update(self.app, mailbox, &gid, &event).await?;
                }
                p.applied.clear();
                p.wrote_master = true;
            }
            Some(gid) if p.master_hash.as_deref() != Some(master.as_str()) => {
                match self.client.update(self.app, mailbox, &gid, &event).await {
                    Ok(()) => {
                        p.wrote_master = true;
                        // New times or another repetition: Exchange starts the occurrences over.
                        if p.shape_hash.as_deref() != Some(shape.as_str()) {
                            p.applied.clear();
                        }
                    }
                    // Deleted in Outlook: TradoCraft's meeting stands, so it is made again, under
                    // a new transaction id, and Exchange invites the attendees again.
                    Err(e) if status_of(&e) == Some(404) => {
                        self.recreate(row.id, mailbox, &event, p).await?;
                    }
                    Err(e) => return Err(e),
                }
            }
            Some(_) => {}
        }
        p.master_hash = Some(master);
        p.shape_hash = Some(shape);
        p.cancelled = false;
        if row.rrule.is_none() {
            return Ok(());
        }
        // A series deleted in Outlook is found missing here too when only an occurrence changed
        // (the series itself is not written then): it is made again, and its occurrences with it.
        if !self.occurrences(row, mailbox, exceptions, p).await? {
            self.recreate(row.id, mailbox, &event, p).await?;
            if !self.occurrences(row, mailbox, exceptions, p).await? {
                anyhow::bail!("the series made again is not found in Microsoft 365");
            }
        }
        Ok(())
    }

    /// The meeting was deleted in Outlook: TradoCraft's meeting stands, so it is made again, under
    /// a new transaction id, and Exchange invites the attendees again.
    async fn recreate(
        &self,
        id: Uuid,
        mailbox: &str,
        event: &serde_json::Value,
        p: &mut Progress,
    ) -> anyhow::Result<()> {
        tracing::info!(event = %id, "meeting deleted in Outlook; created again");
        p.graph_id = None;
        p.creates += 1;
        self.submit(id, p.creates).await?;
        let gid = self
            .client
            .create(self.app, mailbox, event, &transaction_id(id, p.creates))
            .await?;
        p.graph_id = Some(gid);
        p.applied.clear();
        p.wrote_master = true;
        Ok(())
    }

    /// Writes the changed and cancelled occurrences of a series. False when the series itself is
    /// not in the mailbox (deleted in Outlook).
    async fn occurrences(
        &self,
        row: &EventRow,
        mailbox: &str,
        exceptions: &[ExceptionRow],
        p: &mut Progress,
    ) -> anyhow::Result<bool> {
        let gid = p.graph_id.clone().unwrap_or_default();
        let timing = row.timing();
        // Cancellations first: Exchange does not move an occurrence past the day of its
        // neighbour, so a neighbour that is gone has to be gone before a move that needs that.
        // Moves are sent in the series' order, but one can depend on another made later (a
        // meeting moved onto a day its next one leaves): one that Exchange refuses for that is
        // sent again after the others, for as long as that gets any further.
        let mut pending: Vec<&ExceptionRow> = exceptions
            .iter()
            .filter(|x| x.cancelled)
            .chain(exceptions.iter().filter(|x| !x.cancelled))
            .collect();
        loop {
            let mut deferred = Vec::new();
            let mut refused = None;
            let mut progress = false;
            for x in pending {
                let key = x.recurrence_id.to_rfc3339();
                let fp = occurrence_fingerprint(x);
                let before = p.applied.get(&key).cloned();
                if before.as_ref().is_some_and(|a| a.fp == fp) {
                    continue;
                }
                let (s, e) = x.starts_at.zip(x.ends_at).unwrap_or((
                    x.recurrence_id,
                    crate::recur::end_of_occurrence(&timing, x.recurrence_id),
                ));
                let from = s.min(x.recurrence_id) - Duration::days(1);
                let to = e.max(x.recurrence_id) + Duration::days(2);
                // The occurrence in the mailbox, if any; None for the outer level when the series is
                // not there at all.
                let find = || async {
                    match self
                        .client
                        .instances(self.app, mailbox, &gid, from, to)
                        .await
                    {
                        Ok(list) => Ok(Some(
                            list.into_iter()
                                .find(|i| i.original_start == x.recurrence_id)
                                .map(|i| i.id),
                        )),
                        Err(e) if status_of(&e) == Some(404) => Ok(None),
                        Err(e) => Err(e),
                    }
                };
                let known = before.and_then(|a| a.id);
                let mut instance = match known.clone() {
                    Some(i) => Some(i),
                    None => match find().await? {
                        Some(i) => i,
                        None => return Ok(false),
                    },
                };
                let change = (!x.cancelled).then(|| {
                    mapping::occurrence(
                        &OccurrenceChange {
                            starts_at: s,
                            ends_at: e,
                            title: x.title.as_deref().unwrap_or(&row.title),
                            description: x.description.as_deref().unwrap_or(&row.description),
                            location: x.location.as_deref().unwrap_or(&row.location),
                            online_url: x.online_url.as_deref().unwrap_or(&row.online_url),
                        },
                        timing.tz,
                        row.all_day,
                    )
                });
                // Writes the occurrence; false when it is not there.
                let send = |i: String| {
                    let change = &change;
                    async move {
                        match change {
                            None => self.client.cancel(self.app, mailbox, &i).await,
                            Some(c) => match self.client.update(self.app, mailbox, &i, c).await {
                                Ok(()) => Ok(true),
                                Err(err) if status_of(&err) == Some(404) => Ok(false),
                                Err(err) => Err(err),
                            },
                        }
                    }
                };
                // Not in the mailbox: already gone, or never an occurrence there.
                let found = match instance.clone() {
                    None => true,
                    Some(i) => match send(i).await {
                        Ok(found) => found,
                        Err(err) if code_of(&err) == Some(CROSSING) => {
                            deferred.push(x);
                            refused = Some(err);
                            continue;
                        }
                        Err(err) => return Err(err),
                    },
                };
                // The occurrence remembered is gone: either the series went with it, or only the
                // occurrence was deleted in Outlook, or Outlook holds it under another id, which is
                // then written instead.
                if !found && known.is_some() {
                    match find().await? {
                        None => return Ok(false),
                        Some(Some(other)) if Some(&other) != known.as_ref() => {
                            instance = send(other.clone()).await?.then_some(other);
                        }
                        Some(_) => instance = None,
                    }
                }
                p.applied.insert(key, Applied { fp, id: instance });
                progress = true;
            }
            match refused {
                None => return Ok(true),
                Some(err) if !progress => return Err(err),
                Some(_) => pending = deferred,
            }
        }
    }

    /// Saves what was written; on success the meeting is done up to `version`, else it is tried
    /// again after a wait that doubles with every failure.
    async fn save(
        &self,
        id: Uuid,
        version: DateTime<Utc>,
        p: &Progress,
        attempts: i32,
        error: Option<&anyhow::Error>,
        seen: Option<&Seen>,
    ) -> anyhow::Result<()> {
        let (pushed, attempts, wait, message) = match error {
            None => (Some(version), 0, None, None),
            Some(e) => {
                let n = attempts.saturating_add(1);
                let minutes = 1i64
                    .checked_shl(u32::try_from(n.clamp(0, 20)).unwrap_or(20))
                    .unwrap_or(i64::MAX)
                    .min(MAX_BACKOFF_MINUTES);
                (
                    None,
                    n,
                    Some(minutes),
                    Some(format!("{e:#}").chars().take(500).collect::<String>()),
                )
            }
        };
        sqlx::query(
            "UPDATE calendar.microsoft_events SET
                graph_id = $3, master_hash = $4, shape_hash = $5, applied = $6, cancelled = $7,
                pushed_version = coalesce($8, pushed_version), attempts = $9, creates = $12,
                next_try_at = CASE WHEN $10::bigint IS NULL THEN NULL
                                   ELSE now() + make_interval(mins => $10::int) END,
                last_error = $11, updated_at = now(), seen = coalesce($13, seen),
                -- Nobody has answered a meeting just written: first read in ten minutes.
                answers_read_at = CASE WHEN answers_read_at IS NULL AND $3::text IS NOT NULL
                                       THEN now() ELSE answers_read_at END
             WHERE event_id = $1 AND company_id = $2",
        )
        .bind(id)
        .bind(self.company_id)
        .bind(&p.graph_id)
        .bind(&p.master_hash)
        .bind(&p.shape_hash)
        .bind(sqlx::types::Json(&p.applied))
        .bind(p.cancelled)
        .bind(pushed)
        .bind(attempts)
        .bind(wait)
        .bind(message)
        .bind(p.creates)
        .bind(seen.map(sqlx::types::Json))
        .execute(self.db)
        .await?;
        Ok(())
    }

    /// Reads `version` of the meeting in the mailbox: takes what the organizer changed or
    /// deleted there, and records the answers Exchange collected that are newer than those on
    /// record. Returns how many answers, and whether a change was taken.
    async fn read(
        &self,
        id: Uuid,
        graph_id: &str,
        mailbox: &str,
        version: DateTime<Utc>,
    ) -> anyhow::Result<(usize, bool)> {
        let found = match self.client.read(self.app, mailbox, graph_id).await {
            // Cancelled there, and still returned: cancelled as one deleted.
            Ok(r) if r.cancelled => Found::Deleted,
            Ok(r) => Found::Meeting(Box::new(r)),
            // Deleted in Outlook: the organizer cancelled it there.
            Err(e) if status_of(&e) == Some(404) && code_of(&e) == Some(NOT_FOUND) => {
                Found::Deleted
            }
            // The mailbox does not answer for it: nothing to read.
            Err(e) if status_of(&e) == Some(404) => Found::Nothing,
            Err(e) => {
                // Tried: the meeting goes to the back of the queue, so a mailbox that refuses
                // does not keep the others from being read.
                sqlx::query(
                    "UPDATE calendar.microsoft_events SET answers_read_at = now()
                     WHERE event_id = $1 AND company_id = $2",
                )
                .bind(id)
                .bind(self.company_id)
                .execute(self.db)
                .await?;
                return Err(e);
            }
        };
        let mut tx = self.db.begin().await?;
        // Changed while the answers were read: they may be about the version before (a new time
        // starts the answers over). Read again once the change is written.
        let now: Option<DateTime<Utc>> = sqlx::query_scalar(
            "SELECT updated_at FROM calendar.events WHERE id = $1 AND company_id = $2 FOR UPDATE",
        )
        .bind(id)
        .bind(self.company_id)
        .fetch_optional(&mut *tx)
        .await?;
        if now != Some(version) {
            return Ok((0, false));
        }
        let row: EventRow = sqlx::query_as(sqlx::AssertSqlSafe(format!(
            "{EVENT_SELECT} WHERE e.id = $1 AND e.company_id = $2"
        )))
        .bind(id)
        .bind(self.company_id)
        .fetch_one(&mut *tx)
        .await?;
        let before: Option<sqlx::types::Json<Seen>> = sqlx::query_scalar(
            "SELECT seen FROM calendar.microsoft_events
             WHERE event_id = $1 AND company_id = $2 FOR UPDATE",
        )
        .bind(id)
        .bind(self.company_id)
        .fetch_one(&mut *tx)
        .await?;
        let before = before.map(|j| j.0);
        // Changes there are taken only while the organizer may still change the meeting here.
        let found = match found {
            Found::Deleted | Found::Meeting(_)
                if !readback::may_change(self.db, self.company_id, row.organizer_id).await? =>
            {
                match found {
                    Found::Meeting(r) => Found::Unauthorized(r),
                    _ => Found::Nothing,
                }
            }
            found => found,
        };
        let (answers, taken) = match found {
            Found::Deleted => {
                let taken = readback::cancel(&mut tx, self.company_id, &row, "microsoft").await?;
                if let Some(v) = taken {
                    // Gone from Outlook, and Exchange told the attendees: nothing to write.
                    sqlx::query(
                        "UPDATE calendar.microsoft_events SET cancelled = true, pushed_version = $3
                         WHERE event_id = $1 AND company_id = $2",
                    )
                    .bind(id)
                    .bind(self.company_id)
                    .bind(v)
                    .execute(&mut *tx)
                    .await?;
                }
                (Vec::new(), taken.is_some())
            }
            Found::Nothing => (Vec::new(), false),
            Found::Unauthorized(r) => (r.answers, false),
            Found::Meeting(r) => {
                let r = *r;
                let written = Seen::written(&row);
                let body = r.body.clone().unwrap_or_else(|| {
                    before
                        .as_ref()
                        .map_or(written.body.clone(), |b| b.body.clone())
                });
                let shown = Seen::read(&r.title, &body, &r.location, r.times);
                let t = readback::take(
                    &mut tx,
                    self.company_id,
                    &row,
                    before.as_ref(),
                    shown,
                    r.private,
                    "microsoft",
                )
                .await?;
                let applied = t.applied;
                let taken = applied.version;
                if let Some(why) = &applied.refused {
                    // TradoCraft's time stands: the meeting is written whole again, over the
                    // calendar's time.
                    tracing::warn!(event = %id, reason = %why, "a new time from the calendar was refused");
                    sqlx::query(
                        "UPDATE calendar.microsoft_events SET pushed_version = NULL, master_hash = NULL
                         WHERE event_id = $1 AND company_id = $2",
                    )
                    .bind(id)
                    .bind(self.company_id)
                    .execute(&mut *tx)
                    .await?;
                }
                if let Some(v) = taken.filter(|_| applied.refused.is_none()) {
                    // TradoCraft holds what Outlook holds: nothing to write back, and the next
                    // change here writes the meeting whole.
                    sqlx::query(
                        "UPDATE calendar.microsoft_events SET pushed_version = $3, master_hash = NULL
                         WHERE event_id = $1 AND company_id = $2",
                    )
                    .bind(id)
                    .bind(self.company_id)
                    .bind(v)
                    .execute(&mut *tx)
                    .await?;
                }
                if let Some(seen) = &t.seen {
                    sqlx::query(
                        "UPDATE calendar.microsoft_events SET seen = $3
                         WHERE event_id = $1 AND company_id = $2",
                    )
                    .bind(id)
                    .bind(self.company_id)
                    .bind(sqlx::types::Json(seen))
                    .execute(&mut *tx)
                    .await?;
                }
                // Answers about a time the meeting does not have are not recorded.
                let answers = if t.hold_answers {
                    Vec::new()
                } else {
                    r.answers
                };
                (answers, taken.is_some())
            }
        };
        // Read after a change was taken: the answers are recorded against the meeting as it is
        // now (a new time started them over).
        let event: Option<replies::EventHit> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
            "{} WHERE id = $1 AND company_id = $2 AND status = 'confirmed' FOR UPDATE",
            replies::EVENT_HIT_SELECT
        )))
        .bind(id)
        .bind(self.company_id)
        .fetch_optional(&mut *tx)
        .await?;
        let mut recorded = 0;
        if let Some(event) = event {
            for a in answers {
                let Some(response) = mapping::response(&a.response) else {
                    continue;
                };
                if replies::record_provider_answer(
                    &mut tx,
                    self.company_id,
                    &event,
                    &a.email,
                    response,
                    a.time,
                    "microsoft",
                )
                .await?
                {
                    recorded += 1;
                }
            }
        }
        sqlx::query(
            "UPDATE calendar.microsoft_events SET answers_read_at = now()
             WHERE event_id = $1 AND company_id = $2",
        )
        .bind(id)
        .bind(self.company_id)
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok((recorded, taken))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    #[test]
    fn an_occurrence_is_written_again_only_when_it_changed() {
        let x = ExceptionRow {
            event_id: Uuid::nil(),
            recurrence_id: Utc::now(),
            cancelled: false,
            starts_at: None,
            ends_at: None,
            title: Some("A".into()),
            description: None,
            location: None,
            online_url: None,
        };
        let same = occurrence_fingerprint(&x.clone());
        assert_eq!(occurrence_fingerprint(&x), same);
        let y = ExceptionRow {
            title: Some("B".into()),
            ..x
        };
        assert_ne!(occurrence_fingerprint(&y), same);
    }

    #[test]
    fn applied_occurrences_read_back() {
        let mut m = BTreeMap::new();
        m.insert(
            "2027-04-05T08:00:00+00:00".to_string(),
            Applied {
                fp: "ab".into(),
                id: Some("AAMk".into()),
            },
        );
        let v: Value = serde_json::to_value(&m).unwrap();
        let back: BTreeMap<String, Applied> = serde_json::from_value(v).unwrap();
        assert_eq!(back, m);
    }
}
