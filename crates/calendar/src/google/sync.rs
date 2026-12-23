//! The worker's pass over the Google calendar sync (ADR 0130).
//!
//! For every company whose connection is in force:
//!
//! 1. **Write.** Each synced meeting changed since it was last written is created, changed or
//!    deleted in the organizer's calendar, acting as the organizer. The event id is TradoCraft's
//!    own, so a create tried again after a lost answer (409) and a cancel need no lookup. The
//!    occurrences of a series that were moved, changed or cancelled follow, one by one, found by
//!    their original start; what was written for each is remembered. A failure is tried again
//!    later, waiting longer each time (up to six hours). A meeting deleted in Google is brought
//!    back by the next change (`status: confirmed`), or created again if it is gone for good.
//! 2. **Read the answers and the organizer's changes.** Every ten minutes per meeting, once its
//!    current version is written; the title, text, place and times the organizer changed in
//!    Google are taken into the meeting, and one deleted there is cancelled (ADR 0138).
//!    Google gives no time with an answer, so only an answer that changed in Google since the
//!    last read is recorded, at the event's `updated` time, if that is newer than the answer on
//!    record.
//!
//! As for Microsoft 365, a pass works for one generation of the connection and holds its row FOR
//! SHARE per meeting; no other database lock is held while Google is asked.

use std::collections::BTreeMap;

use chrono::{DateTime, Utc};
use sqlx::{FromRow, PgPool, Postgres, Transaction};
use tradocraft_helpdesk::mailboxes::{
    SecretLookup, SecretRequest, BIND_ENV_PREFIX, SECRET_ENV_PREFIX,
};
use uuid::Uuid;

use super::api::{is_gone, status_of, Account, GoogleClient};
use super::mapping::{self, GoogleAttendee, Meeting, OccurrenceChange};
use crate::model::*;
use crate::readback::{self, Seen};
use crate::replies;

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
    /// Meetings changed or deleted in Google whose change was taken.
    pub taken: usize,
    /// Meetings that could not be written or read; tried again later.
    pub failed: usize,
}

#[derive(FromRow)]
struct ConnectionRow {
    company_id: Uuid,
    client_email: String,
    secret_ref: String,
    generation: Uuid,
}

/// One pass over every company's connection. Errors of one company or meeting are written to its
/// status and do not stop the others.
pub async fn sync_google(
    db: &PgPool,
    client: &GoogleClient,
    secrets: SecretLookup<'_>,
) -> anyhow::Result<SyncReport> {
    // The poller over all companies; each company's rows are reached through its connection.
    let connections: Vec<ConnectionRow> = sqlx::query_as(
        "SELECT company_id, client_email, secret_ref, generation
         FROM calendar.google_connections WHERE active ORDER BY company_id",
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
                false,
            )
            .await?;
            continue;
        };
        let account = match Account::from_secret(&c.client_email, &secret) {
            Ok(a) => a,
            Err(e) => {
                status(
                    db,
                    c.company_id,
                    c.generation,
                    Some(format!("{e:#}")),
                    false,
                )
                .await?;
                continue;
            }
        };
        // One worker at a time per company: two would write the same occurrence twice. The lock
        // belongs to this connection and goes with it if the worker dies.
        let mut lock = db.acquire().await?;
        let key = format!("calendar-google-{}", c.company_id);
        let mine: bool = sqlx::query_scalar("SELECT pg_try_advisory_lock(hashtextextended($1, 0))")
            .bind(&key)
            .fetch_one(&mut *lock)
            .await?;
        if !mine {
            continue;
        }
        let pass = Pass {
            db,
            client,
            account: &account,
            company_id: c.company_id,
            generation: c.generation,
        };
        let outcome = pass.run(&mut report).await;
        sqlx::query("SELECT pg_advisory_unlock(hashtextextended($1, 0))")
            .bind(&key)
            .execute(&mut *lock)
            .await?;
        outcome?;
    }
    Ok(report)
}

/// Meetings that failed earlier and wait for their next try: the connection is not clear while
/// they do, even in a pass that did not try them.
async fn pending(db: &PgPool, company_id: Uuid) -> anyhow::Result<Option<String>> {
    let (n, error): (i64, Option<String>) = sqlx::query_as(
        "SELECT count(*), min(g.last_error) FROM calendar.google_events g
         JOIN calendar.events e ON e.id = g.event_id AND e.company_id = g.company_id
         WHERE g.company_id = $1 AND g.last_error IS NOT NULL AND e.synced_to = 'google'",
    )
    .bind(company_id)
    .fetch_one(db)
    .await?;
    if let Some(e) = error {
        return Ok(Some(format!(
            "{n} meeting(s) wait to be written again: {e}"
        )));
    }
    let (n, error): (i64, Option<String>) = sqlx::query_as(
        "SELECT count(*), min(g.answers_error) FROM calendar.google_events g
         JOIN calendar.events e ON e.id = g.event_id AND e.company_id = g.company_id
         WHERE g.company_id = $1 AND g.answers_error IS NOT NULL AND e.synced_to = 'google'
           AND NOT g.cancelled",
    )
    .bind(company_id)
    .fetch_one(db)
    .await?;
    Ok(error.map(|e| format!("the answers of {n} meeting(s) could not be read: {e}")))
}

/// Writes the outcome of a pass on the connection, if it is still the generation the pass
/// worked for.
async fn status(
    db: &PgPool,
    company_id: Uuid,
    generation: Uuid,
    error: Option<String>,
    answered: bool,
) -> anyhow::Result<()> {
    let error = error.map(|e| e.chars().take(500).collect::<String>());
    sqlx::query(
        "UPDATE calendar.google_connections
         SET last_error = $2,
             last_ok_at = CASE WHEN $2 IS NULL AND $4 THEN now() ELSE last_ok_at END
         WHERE company_id = $1 AND generation = $3",
    )
    .bind(company_id)
    .bind(error)
    .bind(generation)
    .bind(answered)
    .execute(db)
    .await?;
    Ok(())
}

struct Pass<'a> {
    db: &'a PgPool,
    client: &'a GoogleClient,
    account: &'a Account,
    company_id: Uuid,
    generation: Uuid,
}

#[derive(FromRow)]
struct MapRow {
    mailbox: String,
    master_hash: Option<String>,
    shape_hash: Option<String>,
    applied: sqlx::types::Json<BTreeMap<String, Applied>>,
    cancelled: bool,
    attempts: i32,
    submitted: bool,
    creates: i32,
    created: bool,
}

/// What was written for one occurrence of a series.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
struct Applied {
    /// Fingerprint of the occurrence's change.
    fp: String,
    /// The occurrence in the calendar, once found.
    id: Option<String>,
}

/// What has been written so far, saved whatever happens next.
struct Progress {
    master_hash: Option<String>,
    shape_hash: Option<String>,
    applied: BTreeMap<String, Applied>,
    cancelled: bool,
    /// Google may hold the meeting (a create was sent), how many creates were sent, and whether
    /// the latest is known to exist.
    submitted: bool,
    creates: i32,
    created: bool,
    /// Made again under a new id: the answers start over.
    remade: bool,
    /// The meeting itself (not only an occurrence) was written in this pass.
    wrote_master: bool,
}

fn occurrence_fingerprint(x: &ExceptionRow) -> String {
    mapping::fingerprint(&serde_json::json!({
        "cancelled": x.cancelled, "start": x.starts_at, "end": x.ends_at, "title": x.title,
        "description": x.description, "location": x.location, "online": x.online_url,
    }))
}

impl Pass<'_> {
    async fn run(&self, report: &mut SyncReport) -> anyhow::Result<()> {
        let mut first_error = None;
        // Google answered at least once: only then is the connection shown as synced.
        let mut answered = false;
        for id in self.due_writes().await? {
            // The connection changed meanwhile: what remains is for the new one.
            let Some(fence) = self.fence().await? else {
                return Ok(());
            };
            match self.write(id).await {
                Ok(true) => {
                    report.written += 1;
                    answered = true;
                }
                Ok(false) => {}
                Err(e) => {
                    report.failed += 1;
                    tracing::warn!(event = %id, error = %e, "writing a meeting to Google failed");
                    first_error.get_or_insert_with(|| format!("{e:#}"));
                }
            }
            fence.commit().await?;
        }
        for (id, mailbox, creates, version) in self.due_reads().await? {
            let Some(fence) = self.fence().await? else {
                return Ok(());
            };
            match self.read(id, &mailbox, creates, version).await {
                Ok((n, taken)) => {
                    report.answers += n;
                    report.taken += usize::from(taken);
                    answered = true;
                }
                Err(e) => {
                    report.failed += 1;
                    tracing::warn!(event = %id, error = %e, "reading answers from Google failed");
                    first_error.get_or_insert_with(|| format!("{e:#}"));
                }
            }
            fence.commit().await?;
        }
        let error = match first_error {
            Some(e) => Some(e),
            None => pending(self.db, self.company_id).await?,
        };
        // Nothing asked of Google: an earlier error is cleared, but the last sync stays as it was.
        status(self.db, self.company_id, self.generation, error, answered).await
    }

    /// Holds the connection as this pass knows it (FOR SHARE) for one meeting; `None` once it was
    /// switched off, changed or removed.
    async fn fence(&self) -> anyhow::Result<Option<Transaction<'static, Postgres>>> {
        let mut tx = self.db.begin().await?;
        let held: Option<i32> = sqlx::query_scalar(
            "SELECT 1 FROM calendar.google_connections
             WHERE company_id = $1 AND generation = $2 AND active FOR SHARE",
        )
        .bind(self.company_id)
        .bind(self.generation)
        .fetch_optional(&mut *tx)
        .await?;
        Ok(held.map(|_| tx))
    }

    /// Records, before Google is asked to create the meeting, that it may hold it from now on.
    async fn submit(&self, id: Uuid, creates: i32) -> anyhow::Result<()> {
        sqlx::query(
            "UPDATE calendar.google_events
             SET submitted_at = coalesce(submitted_at, now()), creates = $3, created = false,
                 updated_at = now()
             WHERE event_id = $1 AND company_id = $2",
        )
        .bind(id)
        .bind(self.company_id)
        .bind(creates)
        .execute(self.db)
        .await?;
        Ok(())
    }

    /// Synced meetings changed since they were last written, and due.
    async fn due_writes(&self) -> anyhow::Result<Vec<Uuid>> {
        Ok(sqlx::query_scalar(
            "SELECT e.id FROM calendar.events e
             LEFT JOIN calendar.google_events g ON g.event_id = e.id AND g.company_id = e.company_id
             WHERE e.company_id = $1 AND e.synced_to = 'google'
               AND (g.pushed_version IS NULL OR g.pushed_version < e.updated_at)
               AND (g.next_try_at IS NULL OR g.next_try_at <= now())
             ORDER BY e.updated_at, e.id
             LIMIT $2",
        )
        .bind(self.company_id)
        .bind(WRITES_PER_PASS)
        .fetch_all(self.db)
        .await?)
    }

    /// Written meetings whose answers are due to be read: not cancelled, not over (a series is
    /// read as long as it exists), and written as they are now. With the version they are read
    /// for.
    async fn due_reads(&self) -> anyhow::Result<Vec<(Uuid, String, i32, DateTime<Utc>)>> {
        Ok(sqlx::query_as(
            "SELECT g.event_id, g.mailbox, g.creates, e.updated_at FROM calendar.google_events g
             JOIN calendar.events e ON e.id = g.event_id AND e.company_id = g.company_id
             WHERE g.company_id = $1 AND g.created AND NOT g.cancelled
               AND g.pushed_version >= e.updated_at
               AND e.status = 'confirmed' AND (e.rrule IS NOT NULL OR e.ends_at > now())
               AND (g.answers_read_at IS NULL
                    OR g.answers_read_at < now() - make_interval(mins => $3))
             ORDER BY g.answers_read_at NULLS FIRST, g.event_id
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
            "INSERT INTO calendar.google_events (event_id, company_id, mailbox)
             VALUES ($1, $2, $3) ON CONFLICT (event_id) DO NOTHING",
        )
        .bind(id)
        .bind(self.company_id)
        .bind(&organizer_email)
        .execute(&mut *conn)
        .await?;
        let map: MapRow = sqlx::query_as(
            "SELECT mailbox, master_hash, shape_hash, applied, cancelled, attempts,
                    submitted_at IS NOT NULL AS submitted, creates, created
             FROM calendar.google_events WHERE event_id = $1 AND company_id = $2",
        )
        .bind(id)
        .bind(self.company_id)
        .fetch_one(&mut *conn)
        .await?;
        let attendees: Vec<GoogleAttendee> =
            crate::invites::attendees(&mut conn, self.company_id, id, row.organizer_id)
                .await?
                .into_iter()
                .map(|(r, _)| GoogleAttendee {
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
            master_hash: map.master_hash.clone(),
            shape_hash: map.shape_hash.clone(),
            applied: map.applied.0.clone(),
            cancelled: map.cancelled,
            submitted: map.submitted,
            creates: map.creates,
            created: map.created,
            remade: false,
            wrote_master: false,
        };
        let outcome = self
            .push(&row, &map.mailbox, &attendees, &exceptions, &mut p)
            .await;
        // What Google shows once the meeting itself is written: a change made there later is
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

    fn gid(&self, row: &EventRow, p: &Progress) -> String {
        mapping::event_id(row.id, p.creates)
    }

    async fn push(
        &self,
        row: &EventRow,
        mailbox: &str,
        attendees: &[GoogleAttendee],
        exceptions: &[ExceptionRow],
        p: &mut Progress,
    ) -> anyhow::Result<()> {
        if mailbox.is_empty() {
            anyhow::bail!("the organizer has no e-mail address");
        }
        if row.is_cancelled() {
            // Its id is known, so even a create whose answer was lost is found and deleted.
            if p.submitted && !p.cancelled {
                // Gone already counts as cancelled.
                self.client
                    .delete(self.account, mailbox, &self.gid(row, p))
                    .await?;
            }
            p.cancelled = true;
            return Ok(());
        }
        if !p.submitted {
            p.creates = 1;
            self.submit(row.id, p.creates).await?;
            p.submitted = true;
        }
        let event = self.event(row, attendees, p);
        let master = mapping::fingerprint(&event);
        let shape = mapping::fingerprint(&mapping::shape(&event));
        if !p.created {
            if !self.client.insert(self.account, mailbox, &event).await? {
                // Made by a create whose answer was lost, perhaps as an older version: written
                // over below.
                p.master_hash = None;
            } else {
                p.master_hash = Some(master.clone());
                p.wrote_master = true;
            }
            p.created = true;
            p.applied.clear();
        }
        if p.master_hash.as_deref() != Some(master.as_str()) {
            match self
                .client
                .patch(
                    self.account,
                    mailbox,
                    &self.gid(row, p),
                    &mapping::changes(&event),
                )
                .await
            {
                Ok(()) => {
                    p.wrote_master = true;
                    // New times or another repetition: Google starts the occurrences over.
                    if p.shape_hash.as_deref() != Some(shape.as_str()) {
                        p.applied.clear();
                    }
                }
                Err(e) if is_gone(&e) => self.recreate(row, mailbox, attendees, p).await?,
                Err(e) => return Err(e),
            }
        }
        p.master_hash = Some(master);
        p.shape_hash = Some(shape);
        p.cancelled = false;
        if row.rrule.is_none() {
            return Ok(());
        }
        // A series deleted in Google is also found missing when only an occurrence changed: it
        // is brought back (or made again), and its occurrences with it.
        if !self.occurrences(row, mailbox, exceptions, p).await? {
            match self
                .client
                .patch(
                    self.account,
                    mailbox,
                    &self.gid(row, p),
                    &mapping::changes(&event),
                )
                .await
            {
                Ok(()) => {
                    p.applied.clear();
                    p.wrote_master = true;
                }
                Err(e) if is_gone(&e) => self.recreate(row, mailbox, attendees, p).await?,
                Err(e) => return Err(e),
            }
            if !self.occurrences(row, mailbox, exceptions, p).await? {
                anyhow::bail!("the series written again is not found in Google");
            }
        }
        Ok(())
    }

    fn event(
        &self,
        row: &EventRow,
        attendees: &[GoogleAttendee],
        p: &Progress,
    ) -> serde_json::Value {
        let gid = self.gid(row, p);
        mapping::event(&Meeting {
            id: &gid,
            title: &row.title,
            description: &row.description,
            location: &row.location,
            online_url: &row.online_url,
            starts_at: row.starts_at,
            ends_at: row.ends_at,
            all_day: row.all_day,
            tz: row.tz(),
            rrule: row.rrule.as_deref(),
            private: row.visibility == MeetingVisibility::Private.as_str(),
            attendees,
        })
    }

    /// The meeting is gone from Google for good: TradoCraft's meeting stands, so it is made again
    /// under the next id, and Google invites the attendees again.
    async fn recreate(
        &self,
        row: &EventRow,
        mailbox: &str,
        attendees: &[GoogleAttendee],
        p: &mut Progress,
    ) -> anyhow::Result<()> {
        tracing::info!(event = %row.id, "meeting gone from Google; created again");
        p.creates += 1;
        p.created = false;
        self.submit(row.id, p.creates).await?;
        let event = self.event(row, attendees, p);
        if !self.client.insert(self.account, mailbox, &event).await? {
            self.client
                .patch(
                    self.account,
                    mailbox,
                    &self.gid(row, p),
                    &mapping::changes(&event),
                )
                .await?;
        }
        p.created = true;
        p.remade = true;
        p.applied.clear();
        p.wrote_master = true;
        Ok(())
    }

    /// Writes the changed and cancelled occurrences of a series. False when the series itself is
    /// not in the calendar (deleted in Google).
    async fn occurrences(
        &self,
        row: &EventRow,
        mailbox: &str,
        exceptions: &[ExceptionRow],
        p: &mut Progress,
    ) -> anyhow::Result<bool> {
        let gid = self.gid(row, p);
        let timing = row.timing();
        let tz = row.tz();
        for x in exceptions {
            let key = x.recurrence_id.to_rfc3339();
            let fp = occurrence_fingerprint(x);
            let before = p.applied.get(&key).cloned();
            if before.as_ref().is_some_and(|a| a.fp == fp) {
                continue;
            }
            let find = || async {
                match self
                    .client
                    .instance(
                        self.account,
                        mailbox,
                        &gid,
                        x.recurrence_id,
                        row.all_day,
                        tz,
                    )
                    .await
                {
                    Ok(i) => Ok(Some(i)),
                    Err(e) if is_gone(&e) => Ok(None),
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
                let (s, e) = x.starts_at.zip(x.ends_at).unwrap_or((
                    x.recurrence_id,
                    crate::recur::end_of_occurrence(&timing, x.recurrence_id),
                ));
                mapping::occurrence(
                    &OccurrenceChange {
                        starts_at: s,
                        ends_at: e,
                        title: x.title.as_deref().unwrap_or(&row.title),
                        description: x.description.as_deref().unwrap_or(&row.description),
                        location: x.location.as_deref().unwrap_or(&row.location),
                        online_url: x.online_url.as_deref().unwrap_or(&row.online_url),
                    },
                    tz,
                    row.all_day,
                )
            });
            // Writes the occurrence; false when it is not there.
            let send = |i: String| {
                let change = &change;
                async move {
                    match change {
                        None => self.client.delete(self.account, mailbox, &i).await,
                        Some(c) => match self.client.patch(self.account, mailbox, &i, c).await {
                            Ok(()) => Ok(true),
                            Err(err) if is_gone(&err) => Ok(false),
                            Err(err) => Err(err),
                        },
                    }
                }
            };
            // Not in the calendar: never an occurrence there.
            let found = match instance.clone() {
                None => true,
                Some(i) => send(i).await?,
            };
            // The occurrence remembered is gone: either with its series, or on its own, or Google
            // holds it under another id, which is then written instead.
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
        }
        Ok(true)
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
            "UPDATE calendar.google_events SET
                pushed_version = coalesce($3, pushed_version),
                master_hash = $4, shape_hash = $5, applied = $6, cancelled = $7,
                attempts = $8,
                next_try_at = CASE WHEN $9::bigint IS NULL THEN NULL
                                   ELSE now() + make_interval(mins => $9::int) END,
                last_error = $10, creates = $11, created = $12,
                answers_seen = CASE WHEN $13 THEN '{}'::jsonb ELSE answers_seen END,
                seen = coalesce($14, seen),
                -- The first read comes a while after the meeting is made.
                answers_read_at = CASE WHEN answers_read_at IS NULL AND $12 THEN now()
                                       ELSE answers_read_at END,
                updated_at = now()
             WHERE event_id = $1 AND company_id = $2",
        )
        .bind(id)
        .bind(self.company_id)
        .bind(pushed)
        .bind(&p.master_hash)
        .bind(&p.shape_hash)
        .bind(sqlx::types::Json(&p.applied))
        .bind(p.cancelled)
        .bind(attempts)
        .bind(wait)
        .bind(message)
        .bind(p.creates)
        .bind(p.created)
        .bind(p.remade)
        .bind(seen.map(sqlx::types::Json))
        .execute(self.db)
        .await?;
        Ok(())
    }

    /// Reads `version` of the meeting in the calendar: takes what the organizer changed or
    /// deleted there, and records the answers that changed in Google since the last read.
    /// Returns how many answers were recorded, and whether a change was taken.
    async fn read(
        &self,
        id: Uuid,
        mailbox: &str,
        creates: i32,
        version: DateTime<Utc>,
    ) -> anyhow::Result<(usize, bool)> {
        let gid = mapping::event_id(id, creates);
        // Deleted there: kept by Google as cancelled, or gone (410). A 404 can also mean that
        // the calendar cannot be reached: nothing is read then, and nothing is cancelled.
        let (read, deleted) = match self.client.read(self.account, mailbox, &gid).await {
            Ok(a) => {
                let deleted = a.cancelled;
                (Some(a), deleted)
            }
            Err(e) if status_of(&e) == Some(410) => (None, true),
            Err(e) if is_gone(&e) => (None, false),
            Err(e) => {
                // Tried: the meeting goes to the back of the queue, so a calendar that refuses
                // does not keep the others from being read.
                sqlx::query(
                    "UPDATE calendar.google_events SET answers_read_at = now(), answers_error = $3
                     WHERE event_id = $1 AND company_id = $2",
                )
                .bind(id)
                .bind(self.company_id)
                .bind(format!("{e:#}").chars().take(500).collect::<String>())
                .execute(self.db)
                .await?;
                return Err(e);
            }
        };
        let mut tx = self.db.begin().await?;
        // Changed while the answers were read: they may be about the version before. Read again
        // once the change is written.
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
        let shown_before: Option<sqlx::types::Json<Seen>> = sqlx::query_scalar(
            "SELECT seen FROM calendar.google_events
             WHERE event_id = $1 AND company_id = $2 FOR UPDATE",
        )
        .bind(id)
        .bind(self.company_id)
        .fetch_one(&mut *tx)
        .await?;
        let shown_before = shown_before.map(|j| j.0);
        // Changes there are taken only while the organizer may still change the meeting here.
        let allowed = (deleted || read.is_some())
            && readback::may_change(self.db, self.company_id, row.organizer_id).await?;
        let deleted = deleted && allowed;
        let mut hold_answers = false;
        let taken = match read.as_ref().filter(|_| !deleted) {
            Some(_) if !allowed => false,
            None if !deleted => false,
            None => {
                let taken = readback::cancel(&mut tx, self.company_id, &row, "google").await?;
                if let Some(v) = taken {
                    // Deleted in Google, which told the attendees: nothing to write.
                    sqlx::query(
                        "UPDATE calendar.google_events SET cancelled = true, pushed_version = $3
                         WHERE event_id = $1 AND company_id = $2",
                    )
                    .bind(id)
                    .bind(self.company_id)
                    .bind(v)
                    .execute(&mut *tx)
                    .await?;
                }
                taken.is_some()
            }
            Some(r) => {
                let shown = Seen::read(&r.title, &r.body, &r.location, r.times);
                let t = readback::take(
                    &mut tx,
                    self.company_id,
                    &row,
                    shown_before.as_ref(),
                    shown,
                    r.private,
                    "google",
                )
                .await?;
                hold_answers = t.hold_answers;
                let applied = t.applied;
                let taken = applied.version;
                if let Some(why) = &applied.refused {
                    // TradoCraft's time stands: the meeting is written whole again, over the
                    // calendar's time.
                    tracing::warn!(event = %id, reason = %why, "a new time from the calendar was refused");
                    sqlx::query(
                        "UPDATE calendar.google_events SET pushed_version = NULL, master_hash = NULL
                         WHERE event_id = $1 AND company_id = $2",
                    )
                    .bind(id)
                    .bind(self.company_id)
                    .execute(&mut *tx)
                    .await?;
                }
                if let Some(v) = taken.filter(|_| applied.refused.is_none()) {
                    // TradoCraft holds what Google holds: nothing to write back, and the next
                    // change here writes the meeting whole.
                    sqlx::query(
                        "UPDATE calendar.google_events SET pushed_version = $3, master_hash = NULL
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
                        "UPDATE calendar.google_events SET seen = $3
                         WHERE event_id = $1 AND company_id = $2",
                    )
                    .bind(id)
                    .bind(self.company_id)
                    .bind(sqlx::types::Json(seen))
                    .execute(&mut *tx)
                    .await?;
                }
                taken.is_some()
            }
        };
        // A new time taken starts the answers over: read again from nothing.
        let seen: sqlx::types::Json<BTreeMap<String, String>> = sqlx::query_scalar(
            "SELECT answers_seen FROM calendar.google_events
             WHERE event_id = $1 AND company_id = $2",
        )
        .bind(id)
        .bind(self.company_id)
        .fetch_one(&mut *tx)
        .await?;
        let mut seen = seen.0;
        let event: Option<replies::EventHit> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
            "{} WHERE id = $1 AND company_id = $2 AND status = 'confirmed' FOR UPDATE",
            replies::EVENT_HIT_SELECT
        )))
        .bind(id)
        .bind(self.company_id)
        .fetch_optional(&mut *tx)
        .await?;
        let mut recorded = 0;
        // Answers about a time the meeting does not have are not recorded.
        if let (Some(event), Some(read)) = (event, read.filter(|_| !hold_answers)) {
            let mut now_seen = BTreeMap::new();
            for a in read.answers {
                let changed = seen.get(&a.email) != Some(&a.response);
                now_seen.insert(a.email.clone(), a.response.clone());
                if !changed {
                    continue;
                }
                let Some(response) = mapping::response(&a.response) else {
                    continue;
                };
                if replies::record_provider_answer(
                    &mut tx,
                    self.company_id,
                    &event,
                    &a.email,
                    response,
                    read.updated,
                    "google",
                )
                .await?
                {
                    recorded += 1;
                }
            }
            seen = now_seen;
        }
        sqlx::query(
            "UPDATE calendar.google_events
             SET answers_read_at = now(), answers_seen = $3, answers_error = NULL
             WHERE event_id = $1 AND company_id = $2",
        )
        .bind(id)
        .bind(self.company_id)
        .bind(sqlx::types::Json(&seen))
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok((recorded, taken))
    }
}
