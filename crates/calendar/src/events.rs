//! HTTP endpoints for meetings: list, read, create, change (one occurrence, this and the following
//! ones, or all), cancel, and answering an invitation.
//!
//! MeetingVisibility: a public meeting is visible to everyone with `calendar.read`; a private one only to
//! its organizer and attendees (anyone else gets 404, and sees a busy block in the agenda, see
//! [`crate::agenda`]). Only the organizer changes or cancels a meeting.

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::Json;
use chrono::{DateTime, Duration, NaiveDate, NaiveDateTime, Utc};
use chrono_tz::Tz;
use serde::Deserialize;
use sqlx::PgConnection;
use tradocraft_core::audit;
use tradocraft_core::{new_id, AppError, AppResult, AppState, CurrentUser, Permission};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::invites::{self, Send};
use crate::link::MeetingRecordKind;
use crate::model::*;
use crate::notify::{self, Kind, MeetingMail};
use crate::people;
use crate::recur::{self, Exception, Timing};
use crate::tz;

type ErrorBody = tradocraft_core::error::ErrorBody;

pub const MAX_TITLE: usize = 200;
pub const MAX_DESCRIPTION: usize = 10_000;
pub const MAX_LOCATION: usize = 300;
pub const MAX_URL: usize = 500;
pub const MAX_ATTENDEES: usize = 200;
/// The longest one occurrence may run.
const MAX_LENGTH_DAYS: i64 = 366;
const LIST_LIMIT: i64 = 500;
/// Pages of [`LIST_LIMIT`] candidates one listing reads at most.
const LIST_PAGES: usize = 10;

// ---------------------------------------------------------------------------------------------
// Inputs
// ---------------------------------------------------------------------------------------------

/// One invited person: give exactly one of `user_id`, `contact_id` and `email`.
#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct AttendeeInput {
    pub user_id: Option<Uuid>,
    pub contact_id: Option<Uuid>,
    pub email: Option<String>,
    /// Defaults to required.
    pub role: Option<AttendeeRole>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct EventInput {
    /// Chosen by the client; a repeated create with the same id returns the meeting that exists.
    pub client_id: Option<Uuid>,
    pub title: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub location: String,
    /// An `http://` or `https://` link to an online meeting.
    #[serde(default)]
    pub online_url: String,
    #[serde(default)]
    pub all_day: bool,
    /// Timed meetings: start and end (the end is after the start).
    pub starts_at: Option<DateTime<Utc>>,
    pub ends_at: Option<DateTime<Utc>>,
    /// All-day meetings: first and last day (the last defaults to the first).
    #[serde(default, deserialize_with = "tradocraft_core::serde_util::opt_date")]
    pub start_date: Option<NaiveDate>,
    #[serde(default, deserialize_with = "tradocraft_core::serde_util::opt_date")]
    pub end_date: Option<NaiveDate>,
    /// IANA zone the meeting is planned and repeats in. Defaults to the caller's zone.
    pub time_zone: Option<String>,
    /// RRULE value, e.g. `FREQ=WEEKLY;BYDAY=MO,WE;COUNT=10`.
    pub rrule: Option<String>,
    /// Defaults to public.
    pub visibility: Option<MeetingVisibility>,
    pub record_kind: Option<MeetingRecordKind>,
    pub record_id: Option<Uuid>,
    /// The organizer is always an attendee and need not be listed.
    #[serde(default)]
    pub attendees: Vec<AttendeeInput>,
    /// Adds every member of these teams as a required attendee.
    #[serde(default)]
    pub team_ids: Vec<Uuid>,
    /// Rooms and other resources to book (ADR 0137); none is booked by another meeting then.
    #[serde(default)]
    pub resource_ids: Vec<Uuid>,
}

/// What to change. Absent fields stay as they are. Times follow the rules of [`EventInput`]; a
/// change of start without an end moves the end with it.
#[derive(Debug, Default, Deserialize, ToSchema)]
pub struct EventPatch {
    pub title: Option<String>,
    pub description: Option<String>,
    pub location: Option<String>,
    pub online_url: Option<String>,
    pub all_day: Option<bool>,
    pub starts_at: Option<DateTime<Utc>>,
    pub ends_at: Option<DateTime<Utc>>,
    #[serde(default, deserialize_with = "tradocraft_core::serde_util::opt_date")]
    pub start_date: Option<NaiveDate>,
    #[serde(default, deserialize_with = "tradocraft_core::serde_util::opt_date")]
    pub end_date: Option<NaiveDate>,
    pub time_zone: Option<String>,
    pub rrule: Option<String>,
    /// Makes a repeating meeting a one-off.
    #[serde(default)]
    pub clear_rrule: bool,
    pub visibility: Option<MeetingVisibility>,
    pub record_kind: Option<MeetingRecordKind>,
    pub record_id: Option<Uuid>,
    #[serde(default)]
    pub clear_record: bool,
    /// Replaces the invited people (the organizer stays).
    pub attendees: Option<Vec<AttendeeInput>>,
    #[serde(default)]
    pub team_ids: Vec<Uuid>,
    /// Replaces the booked resources.
    pub resource_ids: Option<Vec<Uuid>>,
}

impl EventPatch {
    /// The change only moves the meeting in time, as a drag on the calendar does. Then the
    /// weekdays of a weekly series move with it. A change made in the form keeps the weekdays
    /// the form shows, even when its dates move.
    fn moves_only(&self) -> bool {
        let EventPatch {
            title,
            description,
            location,
            online_url,
            all_day,
            starts_at: _,
            ends_at: _,
            start_date: _,
            end_date: _,
            time_zone,
            rrule,
            clear_rrule,
            visibility,
            record_kind,
            record_id,
            clear_record,
            attendees,
            team_ids,
            resource_ids,
        } = self;
        title.is_none()
            && description.is_none()
            && location.is_none()
            && online_url.is_none()
            && all_day.is_none()
            && time_zone.is_none()
            && rrule.is_none()
            && !clear_rrule
            && visibility.is_none()
            && record_kind.is_none()
            && record_id.is_none()
            && !clear_record
            && attendees.is_none()
            && team_ids.is_empty()
            && resource_ids.is_none()
    }
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct ScopeQuery {
    /// For a repeating meeting: `this` occurrence, `following` (this and the later ones) or `all`
    /// (default). With `all`, the times given are those of `occurrence` and the whole series is
    /// shifted by the same amount.
    pub scope: Option<RecurrenceScope>,
    /// The original start of the occurrence (`recurrence_id` of an agenda item). Required for
    /// `this` and `following`.
    pub occurrence: Option<DateTime<Utc>>,
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct OccurrenceQuery {
    /// Returns this occurrence of a repeating meeting, with its own changes applied.
    pub occurrence: Option<DateTime<Utc>>,
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct ListQuery {
    /// Only meetings that have an occurrence overlapping `from..to`.
    pub from: Option<DateTime<Utc>>,
    pub to: Option<DateTime<Utc>>,
    pub record_kind: Option<MeetingRecordKind>,
    pub record_id: Option<Uuid>,
    pub organizer_id: Option<Uuid>,
    /// Part of the title.
    pub q: Option<String>,
    #[serde(default)]
    pub include_cancelled: bool,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct RespondInput {
    pub response: AttendeeResponse,
}

// ---------------------------------------------------------------------------------------------
// Validation
// ---------------------------------------------------------------------------------------------

fn clean_title(t: &str) -> AppResult<String> {
    let t = t.trim();
    if t.is_empty() || t.chars().count() > MAX_TITLE {
        return Err(AppError::Validation(format!(
            "the title must be 1 to {MAX_TITLE} characters"
        )));
    }
    Ok(t.to_string())
}

fn clean_text(name: &str, t: &str, max: usize) -> AppResult<String> {
    if t.chars().count() > max {
        return Err(AppError::Validation(format!(
            "the {name} is limited to {max} characters"
        )));
    }
    Ok(t.trim().to_string())
}

fn clean_url(u: &str) -> AppResult<String> {
    let u = u.trim();
    if u.is_empty() {
        return Ok(String::new());
    }
    let ok = (u.starts_with("https://") || u.starts_with("http://"))
        && u.chars().count() <= MAX_URL
        && !u.chars().any(|c| c.is_whitespace() || c.is_control());
    if !ok {
        return Err(AppError::Validation(format!(
            "the online link must be an http(s) address of at most {MAX_URL} characters"
        )));
    }
    Ok(u.to_string())
}

fn clean_email(e: &str) -> AppResult<String> {
    let e = e.trim().to_lowercase();
    let ok = e.chars().count() <= 254
        && !e.chars().any(|c| c.is_whitespace() || c.is_control())
        && e.split_once('@')
            .is_some_and(|(l, d)| !l.is_empty() && !d.is_empty() && !d.contains('@'));
    if !ok {
        return Err(AppError::Validation(format!("not an e-mail address: {e}")));
    }
    Ok(e)
}

fn midnight(d: NaiveDate) -> NaiveDateTime {
    d.and_hms_opt(0, 0, 0).expect("midnight exists")
}

/// Local start and end of a meeting.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Local {
    start: NaiveDateTime,
    end: NaiveDateTime,
}

impl Local {
    fn check(self, all_day: bool) -> AppResult<Local> {
        let _ = all_day;
        if self.end <= self.start {
            return Err(AppError::Validation(
                "the meeting must end after it starts".into(),
            ));
        }
        if self.end - self.start > Duration::days(MAX_LENGTH_DAYS) {
            return Err(AppError::Validation(format!(
                "a meeting can last at most {MAX_LENGTH_DAYS} days"
            )));
        }
        Ok(self)
    }
}

/// The local times a create asks for.
fn times_for_create(tz: Tz, i: &EventInput) -> AppResult<Local> {
    if i.all_day {
        let start = i
            .start_date
            .ok_or_else(|| AppError::Validation("an all-day meeting needs start_date".into()))?;
        let last = i.end_date.unwrap_or(start);
        return Local {
            start: midnight(start),
            end: midnight(last + Duration::days(1)),
        }
        .check(true);
    }
    match (i.starts_at, i.ends_at) {
        (Some(s), Some(e)) => Local {
            start: tz::to_local(tz, s),
            end: tz::to_local(tz, e),
        }
        .check(false),
        _ => Err(AppError::Validation(
            "a meeting needs starts_at and ends_at".into(),
        )),
    }
}

/// The times after a patch, `None` when it does not touch the time. `cur` are the times the patch
/// refers to, in the (new) zone.
fn times_for_patch(
    cur: Local,
    cur_all_day: bool,
    p: &EventPatch,
) -> AppResult<Option<(bool, Local)>> {
    let touched = p.all_day.is_some()
        || p.starts_at.is_some()
        || p.ends_at.is_some()
        || p.start_date.is_some()
        || p.end_date.is_some();
    if !touched {
        return Ok(None);
    }
    let all_day = p.all_day.unwrap_or(cur_all_day);
    if all_day {
        let cur_first = cur.start.date();
        let cur_last = if cur_all_day {
            (cur.end - Duration::seconds(1)).date().max(cur_first)
        } else {
            cur.end.date().max(cur_first)
        };
        let first = p.start_date.unwrap_or(cur_first);
        let last = p.end_date.unwrap_or_else(|| cur_last + (first - cur_first));
        return Ok(Some((
            true,
            Local {
                start: midnight(first),
                end: midnight(last + Duration::days(1)),
            }
            .check(true)?,
        )));
    }
    if cur_all_day && (p.starts_at.is_none() || p.ends_at.is_none()) {
        return Err(AppError::Validation(
            "a timed meeting needs starts_at and ends_at".into(),
        ));
    }
    Ok(Some((
        false,
        Local {
            start: cur.start,
            end: cur.end,
        },
    )))
}

/// The instant of one end of a meeting after a patch: the one the client gave, else the instant
/// it had when its local time did not change, else the local time read in the zone. Avoids
/// turning the second 02:30 of the night the clocks go back into the first.
fn instant(
    zone: Tz,
    local: NaiveDateTime,
    before_local: NaiveDateTime,
    before: DateTime<Utc>,
    given: Option<DateTime<Utc>>,
) -> DateTime<Utc> {
    given.unwrap_or_else(|| {
        if local == before_local {
            before
        } else {
            tz::local_to_utc(zone, local)
        }
    })
}

/// Both instants of new local times `l`: [`instant`] for each end, except that an end left out
/// next to a given start follows that start (on the night the clocks go back the old end's
/// instant can lie before it). The pair is checked in UTC, whatever the scope.
fn instants(
    zone: Tz,
    l: Local,
    before: Local,
    before_at: (DateTime<Utc>, DateTime<Utc>),
    given: (Option<DateTime<Utc>>, Option<DateTime<Utc>>),
) -> AppResult<(DateTime<Utc>, DateTime<Utc>)> {
    let s = instant(zone, l.start, before.start, before_at.0, given.0);
    let mut e = instant(zone, l.end, before.end, before_at.1, given.1);
    if given.0.is_some() && given.1.is_none() && e <= s {
        e = s + (l.end - l.start);
    }
    if e <= s {
        return Err(AppError::Validation(
            "the meeting must end after it starts".into(),
        ));
    }
    Ok((s, e))
}

/// Applies `starts_at`/`ends_at` of a patch to the current local times (in `tz`).
fn apply_instants(tz: Tz, cur: Local, p: &EventPatch) -> Local {
    let start = p.starts_at.map_or(cur.start, |s| tz::to_local(tz, s));
    let end = match (p.ends_at, p.starts_at) {
        (Some(e), _) => tz::to_local(tz, e),
        (None, Some(_)) => start + (cur.end - cur.start),
        (None, None) => cur.end,
    };
    Local { start, end }
}

fn merged_times(
    tz: Tz,
    cur: Local,
    cur_all_day: bool,
    p: &EventPatch,
) -> AppResult<Option<(bool, Local)>> {
    let Some((all_day, l)) = times_for_patch(cur, cur_all_day, p)? else {
        return Ok(None);
    };
    if all_day {
        return Ok(Some((true, l)));
    }
    Ok(Some((false, apply_instants(tz, cur, p).check(false)?)))
}

/// The people to invite, checked: colleagues are active members of the company, contacts exist,
/// addresses are well formed. The organizer is left out; duplicates collapse.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum Key {
    User(Uuid),
    Contact(Uuid),
    Email(String),
}

#[derive(Debug, Clone)]
struct NewAttendee {
    key: Key,
    role: AttendeeRole,
}

async fn clean_attendees(
    conn: &mut PgConnection,
    user: &CurrentUser,
    organizer: Uuid,
    input: &[AttendeeInput],
    team_ids: &[Uuid],
) -> AppResult<Vec<NewAttendee>> {
    let mut out: Vec<NewAttendee> = Vec::new();
    let push = |key: Key, role: AttendeeRole, out: &mut Vec<NewAttendee>| {
        if key == Key::User(organizer) || out.iter().any(|a| a.key == key) {
            return;
        }
        out.push(NewAttendee { key, role });
    };
    for a in input {
        let given = [
            a.user_id.is_some(),
            a.contact_id.is_some(),
            a.email.is_some(),
        ]
        .into_iter()
        .filter(|g| *g)
        .count();
        if given != 1 {
            return Err(AppError::Validation(
                "an attendee has exactly one of user_id, contact_id and email".into(),
            ));
        }
        let role = a.role.unwrap_or(AttendeeRole::Required);
        let key = match (&a.user_id, &a.contact_id, &a.email) {
            (Some(u), _, _) => Key::User(*u),
            (_, Some(c), _) => Key::Contact(*c),
            (_, _, Some(e)) => Key::Email(clean_email(e)?),
            _ => unreachable!("exactly one is given"),
        };
        push(key, role, &mut out);
    }
    if !team_ids.is_empty() {
        for u in
            tradocraft_helpdesk::teams::team_member_ids(conn, user.company_id, team_ids).await?
        {
            push(Key::User(u), AttendeeRole::Required, &mut out);
        }
    }
    if out.len() > MAX_ATTENDEES {
        return Err(AppError::Validation(format!(
            "a meeting has at most {MAX_ATTENDEES} attendees"
        )));
    }
    let users: Vec<Uuid> = out
        .iter()
        .filter_map(|a| {
            if let Key::User(u) = a.key {
                Some(u)
            } else {
                None
            }
        })
        .collect();
    if !users.is_empty() {
        let found = people::load(conn, user.company_id, &users).await?;
        if found.len() != users.len() {
            return Err(AppError::Validation(
                "an attendee is not an active colleague of this company".into(),
            ));
        }
    }
    let contacts: Vec<Uuid> = out
        .iter()
        .filter_map(|a| {
            if let Key::Contact(c) = a.key {
                Some(c)
            } else {
                None
            }
        })
        .collect();
    if !contacts.is_empty() {
        let found: i64 =
            sqlx::query_scalar("SELECT count(*) FROM crm.contacts WHERE id = ANY($1) AND active")
                .bind(&contacts)
                .fetch_one(&mut *conn)
                .await?;
        if usize::try_from(found).ok() != Some(contacts.len()) {
            return Err(AppError::Validation(
                "a contact attendee does not exist".into(),
            ));
        }
        user.require(Permission::CustomersRead)?;
    }
    Ok(out)
}

async fn insert_attendee(
    conn: &mut PgConnection,
    event_id: Uuid,
    a: &NewAttendee,
    accepted: bool,
) -> AppResult<()> {
    let (user_id, contact_id, email) = match &a.key {
        Key::User(u) => (Some(*u), None, None),
        Key::Contact(c) => (None, Some(*c), None),
        Key::Email(e) => (None, None, Some(e.clone())),
    };
    sqlx::query(
        "INSERT INTO calendar.attendees (id, event_id, user_id, contact_id, email, role, response,
                                         responded_at)
         VALUES ($1, $2, $3, $4, $5, $6, $7, CASE WHEN $8 THEN now() END)",
    )
    .bind(new_id())
    .bind(event_id)
    .bind(user_id)
    .bind(contact_id)
    .bind(email)
    .bind(a.role.as_str())
    .bind(
        if accepted {
            AttendeeResponse::Accepted
        } else {
            AttendeeResponse::NeedsAction
        }
        .as_str(),
    )
    .bind(accepted)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

type AttendeeKeyRow = (Uuid, Option<Uuid>, Option<Uuid>, Option<String>, String);

/// A reminder already sent, to be put back under another place: the person, the new place, the
/// start and when it was sent.
type ReceiptRow = (Uuid, DateTime<Utc>, DateTime<Utc>, DateTime<Utc>);

/// An exception as stored, to be put back under another start.
type CarriedRow = (
    Uuid,
    DateTime<Utc>,
    bool,
    Option<DateTime<Utc>>,
    Option<DateTime<Utc>>,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
    DateTime<Utc>,
);

/// Moves the exceptions of the series `from` (all of them, or those from `since` on) onto the
/// same meetings of `to`, the series as it is after a change of its times alone: a cancelled or
/// edited meeting stays cancelled or edited where it went, and one moved on its own keeps its
/// time. An exception whose meeting is past the end of the moved series is dropped. Refused when
/// the meetings cannot be counted, or when a synced calendar cannot hold a meeting moved on its
/// own where it now is among the moved ones.
async fn carry_exceptions(
    conn: &mut PgConnection,
    company_id: Uuid,
    (from, was): (Uuid, &Timing),
    (to, now): (Uuid, &Timing),
    since: Option<DateTime<Utc>>,
) -> AppResult<()> {
    let found: Vec<CarriedRow> = sqlx::query_as(
        "SELECT id, recurrence_id, cancelled, starts_at, ends_at, title, description, location,
                online_url, created_at
         FROM calendar.exceptions
         WHERE event_id = $1 AND ($2::timestamptz IS NULL OR recurrence_id >= $2)",
    )
    .bind(from)
    .bind(since)
    .fetch_all(&mut *conn)
    .await?;
    if found.is_empty() {
        return Ok(());
    }
    let starts: Vec<DateTime<Utc>> = found.iter().map(|x| x.1).collect();
    let mapped = recur::same_meetings(was, now, &starts).map_err(AppError::Validation)?;
    // Taken out first and put back after, in two statements: a new start may be another's old
    // one, and the key on (event, start) is checked row by row.
    let ids: Vec<Uuid> = found.iter().map(|x| x.0).collect();
    sqlx::query("DELETE FROM calendar.exceptions WHERE id = ANY($1)")
        .bind(&ids)
        .execute(&mut *conn)
        .await?;
    let mut moved_alone = Vec::new();
    let mut kept = Vec::new();
    for (x, start) in found.into_iter().zip(mapped) {
        let Some(start) = start else { continue };
        let (id, was_at, cancelled, s, e, title, description, location, online_url, created) = x;
        sqlx::query(
            "INSERT INTO calendar.exceptions
                 (id, event_id, recurrence_id, cancelled, starts_at, ends_at, title, description,
                  location, online_url, created_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)",
        )
        .bind(id)
        .bind(to)
        .bind(start)
        .bind(cancelled)
        .bind(s)
        .bind(e)
        .bind(title)
        .bind(description)
        .bind(location)
        .bind(online_url)
        .bind(created)
        .execute(&mut *conn)
        .await?;
        if let (Some(s), false) = (s, cancelled) {
            moved_alone.push((start, s));
            kept.push((was_at, start, s));
        }
    }
    // A meeting moved on its own is still at its own time: the reminders already sent for it
    // stay sent, under its new place. Taken from the old place (which can now be another
    // meeting's) and put under the new one in two statements, as the exceptions above.
    let (was_at, now_at, at): (Vec<_>, Vec<_>, Vec<_>) = kept.into_iter().fold(
        (Vec::new(), Vec::new(), Vec::new()),
        |(mut a, mut b, mut c), (x, y, z)| {
            a.push(x);
            b.push(y);
            c.push(z);
            (a, b, c)
        },
    );
    let receipts: Vec<ReceiptRow> = sqlx::query_as(
        "DELETE FROM calendar.sent_reminders r
         USING unnest($2::timestamptz[], $3::timestamptz[], $4::timestamptz[]) AS m(old_place, new_place, start_at)
         WHERE r.event_id = $1 AND r.recurrence_id = m.old_place AND r.occurrence_start = m.start_at
         RETURNING r.user_id, m.new_place, r.occurrence_start, r.sent_at",
    )
    .bind(from)
    .bind(&was_at)
    .bind(&now_at)
    .bind(&at)
    .fetch_all(&mut *conn)
    .await?;
    for (user, place, start, sent) in receipts {
        sqlx::query(
            "INSERT INTO calendar.sent_reminders
                 (event_id, user_id, recurrence_id, occurrence_start, sent_at)
             VALUES ($1, $2, $3, $4, $5) ON CONFLICT DO NOTHING",
        )
        .bind(to)
        .bind(user)
        .bind(place)
        .bind(start)
        .bind(sent)
        .execute(&mut *conn)
        .await?;
    }
    // Checked once all are in place: the neighbours are where they are now.
    for (start, at) in moved_alone {
        crate::microsoft::check_move(conn, company_id, to, start, at).await?;
    }
    Ok(())
}

/// Makes the attendees of the event the wanted ones (the organizer stays). Returns the colleagues
/// added and removed.
async fn sync_attendees(
    conn: &mut PgConnection,
    event_id: Uuid,
    organizer: Uuid,
    wanted: &[NewAttendee],
) -> AppResult<(Vec<Uuid>, Vec<Uuid>)> {
    let current: Vec<AttendeeKeyRow> = sqlx::query_as(
        "SELECT id, user_id, contact_id, email, role FROM calendar.attendees WHERE event_id = $1",
    )
    .bind(event_id)
    .fetch_all(&mut *conn)
    .await?;
    let key_of = |u: &Option<Uuid>, c: &Option<Uuid>, e: &Option<String>| match (u, c, e) {
        (Some(u), _, _) => Key::User(*u),
        (_, Some(c), _) => Key::Contact(*c),
        (_, _, e) => Key::Email(e.clone().unwrap_or_default()),
    };
    let (mut added, mut removed) = (Vec::new(), Vec::new());
    for (id, u, c, e, role) in &current {
        let key = key_of(u, c, e);
        if key == Key::User(organizer) {
            continue;
        }
        match wanted.iter().find(|w| w.key == key) {
            None => {
                sqlx::query("DELETE FROM calendar.attendees WHERE id = $1")
                    .bind(id)
                    .execute(&mut *conn)
                    .await?;
                if let Key::User(u) = key {
                    removed.push(u);
                }
            }
            Some(w) if w.role.as_str() != role => {
                sqlx::query("UPDATE calendar.attendees SET role = $2 WHERE id = $1")
                    .bind(id)
                    .bind(w.role.as_str())
                    .execute(&mut *conn)
                    .await?;
            }
            Some(_) => {}
        }
    }
    for w in wanted {
        if current
            .iter()
            .any(|(_, u, c, e, _)| key_of(u, c, e) == w.key)
        {
            continue;
        }
        insert_attendee(conn, event_id, w, false).await?;
        if let Key::User(u) = w.key {
            added.push(u);
        }
    }
    Ok((added, removed))
}

async fn user_attendees(conn: &mut PgConnection, event_id: Uuid) -> AppResult<Vec<Uuid>> {
    Ok(sqlx::query_scalar(
        "SELECT user_id FROM calendar.attendees WHERE event_id = $1 AND user_id IS NOT NULL",
    )
    .bind(event_id)
    .fetch_all(&mut *conn)
    .await?)
}

/// The zone of the calling user (their own, else the company's).
pub(crate) async fn caller_zone(conn: &mut PgConnection, user: &CurrentUser) -> AppResult<Tz> {
    let own = tradocraft_core::time_zone::user_zone(conn, user.user_id).await?;
    let company = tradocraft_core::time_zone::company_zone(conn, user.company_id).await?;
    Ok(tz::effective(own.as_deref(), &company))
}

fn check_rule(timing: &Timing) -> AppResult<()> {
    recur::validate(timing).map_err(|e| AppError::Validation(format!("recurrence rule: {e}")))
}

// ---------------------------------------------------------------------------------------------
// Chatter and mail around a change
// ---------------------------------------------------------------------------------------------

/// Writes a meeting's lifecycle message on the record it is about. Not for a private meeting:
/// whoever may read the record would read the meeting's title and time there.
async fn log_chatter(
    conn: &mut PgConnection,
    user: &CurrentUser,
    row: &EventRow,
    field: &str,
    title: &str,
    when: &str,
) -> AppResult<()> {
    if row.visibility == MeetingVisibility::Private.as_str() {
        return Ok(());
    }
    if let Some((kind, id)) = row.link()
        && let Some(ck) = kind.chatter()
    {
        let (from, to) = if field == "meeting_cancelled" {
            (serde_json::json!(title), serde_json::Value::Null)
        } else {
            (serde_json::Value::Null, serde_json::json!(title))
        };
        tradocraft_chatter::log(
            conn,
            user.company_id,
            Some(user.user_id),
            ck,
            id,
            field,
            from,
            to,
            when,
        )
        .await?;
    }
    Ok(())
}

struct MailData {
    title: String,
    starts_at: DateTime<Utc>,
    ends_at: DateTime<Utc>,
    all_day: bool,
    location: String,
    online_url: String,
    organizer: String,
    record_label: Option<String>,
    record_permission: Option<Permission>,
    repeats: bool,
}

impl MailData {
    fn of(r: &EventRow, record_label: Option<String>) -> MailData {
        MailData {
            title: r.title.clone(),
            starts_at: r.starts_at,
            ends_at: r.ends_at,
            all_day: r.all_day,
            location: r.location.clone(),
            online_url: r.online_url.clone(),
            organizer: r.organizer_name.clone(),
            record_label,
            record_permission: r.link().map(|(k, _)| k.read_permission()),
            repeats: r.rrule.is_some(),
        }
    }

    fn mail(&self) -> MeetingMail<'_> {
        MeetingMail {
            title: &self.title,
            starts_at: self.starts_at,
            ends_at: self.ends_at,
            all_day: self.all_day,
            location: &self.location,
            online_url: &self.online_url,
            organizer: &self.organizer,
            record_label: self.record_label.as_deref(),
            record_permission: self.record_permission,
            repeats: self.repeats,
        }
    }
}

async fn record_label_of(
    conn: &mut PgConnection,
    company_id: Uuid,
    link: Option<(MeetingRecordKind, Uuid)>,
) -> AppResult<Option<String>> {
    match link {
        Some((k, id)) => k.label(conn, company_id, id).await,
        None => Ok(None),
    }
}

async fn send_mail(
    conn: &mut PgConnection,
    user: &CurrentUser,
    kind: Kind,
    data: &MailData,
    recipients: &[Uuid],
) -> AppResult<()> {
    notify::send(
        conn,
        user.company_id,
        user.user_id,
        &user.display_name,
        kind,
        &data.mail(),
        recipients,
    )
    .await?;
    Ok(())
}

fn when_for_log(user_tz: Tz, start: DateTime<Utc>, end: DateTime<Utc>, all_day: bool) -> String {
    let m = MeetingMail {
        title: "",
        starts_at: start,
        ends_at: end,
        all_day,
        location: "",
        online_url: "",
        organizer: "",
        record_label: None,
        record_permission: None,
        repeats: false,
    };
    notify::when_text(&m, user_tz)
}

// ---------------------------------------------------------------------------------------------
// Reading
// ---------------------------------------------------------------------------------------------

#[utoipa::path(get, path = "/calendar/events", tag = "calendar", operation_id = "calendar_events_list",
    params(ListQuery),
    responses((status = 200, body = Vec<CalendarEvent>), (status = 403, body = ErrorBody),
              (status = 422, body = ErrorBody)))]
pub(crate) async fn list_events(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(q): Query<ListQuery>,
) -> AppResult<Json<Vec<CalendarEvent>>> {
    user.require(Permission::CalendarRead)?;
    if q.record_kind.is_some() != q.record_id.is_some() {
        return Err(AppError::Validation(
            "record_kind and record_id go together".into(),
        ));
    }
    if let (Some(f), Some(t)) = (q.from, q.to)
        && t < f
    {
        return Err(AppError::Validation("to is before from".into()));
    }
    let mut conn = state.db.acquire().await?;
    // Repeating meetings pass the SQL filter on their series and are checked occurrence by
    // occurrence below, so the limit applies to what is left after that check: candidates are
    // read page by page (keyset on start and id) until enough match.
    let mut rows: Vec<EventRow> = Vec::new();
    let mut after: Option<(DateTime<Utc>, Uuid)> = None;
    for _ in 0..LIST_PAGES {
        let page = list_page(&mut conn, &user, &q, after).await?;
        let full = page.len() as i64 == LIST_LIMIT;
        after = page.last().map(|r| (r.starts_at, r.id));
        let page = in_window(&mut conn, page, q.from, q.to).await?;
        rows.extend(page);
        if !full || rows.len() as i64 >= LIST_LIMIT {
            break;
        }
    }
    rows.truncate(LIST_LIMIT as usize);
    Ok(Json(to_events(&mut conn, &user, rows).await?))
}

/// One page of candidate meetings for [`list_events`], after the keyset `after`.
async fn list_page(
    conn: &mut PgConnection,
    user: &CurrentUser,
    q: &ListQuery,
    after: Option<(DateTime<Utc>, Uuid)>,
) -> AppResult<Vec<EventRow>> {
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{EVENT_SELECT}
         WHERE {VISIBLE}
           AND ($3::timestamptz IS NULL OR e.ends_at >= $3 OR e.rrule IS NOT NULL)
           AND ($4::timestamptz IS NULL OR e.starts_at < $4
                OR (e.rrule IS NOT NULL AND EXISTS (
                    SELECT 1 FROM calendar.exceptions x
                    WHERE x.event_id = e.id AND NOT x.cancelled AND x.starts_at < $4)))
           AND ($10::timestamptz IS NULL OR (e.starts_at, e.id) > ($10, $11))
           AND ($5::text IS NULL OR (e.record_kind = $5 AND e.record_id = $6))
           AND ($7::uuid IS NULL OR e.organizer_id = $7)
           AND ($8::text IS NULL OR e.title ILIKE '%' || replace(replace(replace($8, '\\', '\\\\'), '%', '\\%'), '_', '\\_') || '%')
           AND ($9 OR e.status = 'confirmed')
         ORDER BY e.starts_at, e.id
         LIMIT {LIST_LIMIT}"
    )))
    .bind(user.company_id)
    .bind(user.user_id)
    .bind(q.from)
    .bind(q.to)
    .bind(q.record_kind.map(|k| k.as_str()))
    .bind(q.record_id)
    .bind(q.organizer_id)
    .bind(q.q.as_deref().map(str::trim).filter(|s| !s.is_empty()))
    .bind(q.include_cancelled)
    .bind(after.map(|(s, _)| s))
    .bind(after.map(|(_, i)| i))
    .fetch_all(&mut *conn)
    .await?)
}

/// Drops the repeating meetings none of whose occurrences overlaps `from..to`.
async fn in_window(
    conn: &mut PgConnection,
    rows: Vec<EventRow>,
    from: Option<DateTime<Utc>>,
    to: Option<DateTime<Utc>>,
) -> AppResult<Vec<EventRow>> {
    Ok(match (from, to) {
        (Some(from), Some(to)) => {
            let ids: Vec<Uuid> = rows
                .iter()
                .filter(|r| r.rrule.is_some())
                .map(|r| r.id)
                .collect();
            let excs = exceptions_of(conn, &ids).await?;
            rows.into_iter()
                .filter(|r| {
                    if r.rrule.is_none() {
                        return true;
                    }
                    let own: Vec<Exception> = excs
                        .iter()
                        .filter(|x| x.event_id == r.id)
                        .map(ExceptionRow::as_exception)
                        .collect();
                    recur::expand(&r.timing(), &own, from, to)
                        .map(|x| !x.occurrences.is_empty())
                        .unwrap_or(true)
                })
                .collect()
        }
        _ => rows,
    })
}

/// The event with one occurrence's own times and changes applied.
async fn occurrence_view(
    conn: &mut PgConnection,
    user: &CurrentUser,
    row: EventRow,
    occurrence: DateTime<Utc>,
) -> AppResult<CalendarEvent> {
    let timing = row.timing();
    if !recur::is_occurrence(&timing, occurrence) {
        return Err(AppError::NotFound("occurrence"));
    }
    let excs = exceptions_of(conn, &[row.id]).await?;
    let exc = excs.iter().find(|x| x.recurrence_id == occurrence);
    if exc.is_some_and(|x| x.cancelled) {
        return Err(AppError::NotFound("occurrence"));
    }
    let mut row = row;
    let (s, e) = exc
        .and_then(|x| x.starts_at.zip(x.ends_at))
        .unwrap_or((occurrence, recur::end_of_occurrence(&timing, occurrence)));
    row.starts_at = s;
    row.ends_at = e;
    if let Some(x) = exc {
        if let Some(v) = &x.title {
            row.title = v.clone();
        }
        if let Some(v) = &x.description {
            row.description = v.clone();
        }
        if let Some(v) = &x.location {
            row.location = v.clone();
        }
        if let Some(v) = &x.online_url {
            row.online_url = v.clone();
        }
    }
    let mut ev = to_events(conn, user, vec![row]).await?.remove(0);
    ev.recurrence_id = Some(occurrence);
    if ev.all_day {
        let tz: Tz = ev.time_zone.parse().unwrap_or(chrono_tz::Europe::Brussels);
        let first = tz::to_local(tz, ev.starts_at).date();
        ev.start_date = Some(first);
        ev.end_date = Some(
            (tz::to_local(tz, ev.ends_at) - Duration::seconds(1))
                .date()
                .max(first),
        );
    }
    Ok(ev)
}

#[utoipa::path(get, path = "/calendar/events/{id}", tag = "calendar", operation_id = "calendar_event_get",
    params(("id" = Uuid, Path), OccurrenceQuery),
    responses((status = 200, body = CalendarEvent), (status = 403, body = ErrorBody),
              (status = 404, body = ErrorBody)))]
pub(crate) async fn get_event(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Query(q): Query<OccurrenceQuery>,
) -> AppResult<Json<CalendarEvent>> {
    user.require(Permission::CalendarRead)?;
    let mut conn = state.db.acquire().await?;
    let row = load_row(&mut conn, &user, id, false).await?;
    match q.occurrence {
        Some(o) if row.rrule.is_some() => {
            Ok(Json(occurrence_view(&mut conn, &user, row, o).await?))
        }
        _ => Ok(Json(
            to_events(&mut conn, &user, vec![row]).await?.remove(0),
        )),
    }
}

// ---------------------------------------------------------------------------------------------
// Create
// ---------------------------------------------------------------------------------------------

#[utoipa::path(post, path = "/calendar/events", tag = "calendar", operation_id = "calendar_event_create",
    request_body = EventInput,
    responses((status = 201, body = CalendarEvent),
              (status = 200, body = CalendarEvent, description = "The meeting of this client_id already existed"),
              (status = 403, body = ErrorBody), (status = 404, body = ErrorBody),
              (status = 422, body = ErrorBody)))]
pub(crate) async fn create_event(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(input): Json<EventInput>,
) -> AppResult<(StatusCode, Json<CalendarEvent>)> {
    user.require(Permission::CalendarWrite)?;
    let mut tx = state.db.begin().await?;
    if let Some(client_id) = input.client_id {
        let existing: Option<Uuid> = sqlx::query_scalar(
            "SELECT id FROM calendar.events WHERE company_id = $1 AND client_id = $2 AND created_by = $3",
        )
        .bind(user.company_id)
        .bind(client_id)
        .bind(user.user_id)
        .fetch_optional(&mut *tx)
        .await?;
        if let Some(id) = existing {
            return Ok((StatusCode::OK, Json(load_event(&mut tx, &user, id).await?)));
        }
    }
    let title = clean_title(&input.title)?;
    let description = clean_text("description", &input.description, MAX_DESCRIPTION)?;
    let location = clean_text("location", &input.location, MAX_LOCATION)?;
    let online_url = clean_url(&input.online_url)?;
    let zone = match &input.time_zone {
        Some(z) => tz::parse(z)?,
        None => caller_zone(&mut tx, &user).await?,
    };
    let local = times_for_create(zone, &input)?;
    // A timed meeting keeps the instants it was given (a local time that happens twice when the
    // clocks go back would otherwise become its first occurrence); days become local midnights.
    let (starts_at, ends_at) = match (input.all_day, input.starts_at, input.ends_at) {
        (false, Some(s), Some(e)) => (s, e),
        _ => (
            tz::local_to_utc(zone, local.start),
            tz::local_to_utc(zone, local.end),
        ),
    };
    let rrule = input
        .rrule
        .as_deref()
        .map(recur::clean_rule)
        .transpose()
        .map_err(AppError::Validation)?;
    check_rule(&Timing {
        starts_at,
        ends_at,
        tz: zone,
        rrule: rrule.clone(),
    })?;
    let link = match (input.record_kind, input.record_id) {
        (None, None) => None,
        (Some(k), Some(i)) => {
            k.check(&mut tx, &user, i).await?;
            Some((k, i))
        }
        _ => {
            return Err(AppError::Validation(
                "record_kind and record_id go together".into(),
            ))
        }
    };
    let attendees = clean_attendees(
        &mut tx,
        &user,
        user.user_id,
        &input.attendees,
        &input.team_ids,
    )
    .await?;
    let resource_ids =
        crate::resources::clean_ids(&mut tx, user.company_id, &input.resource_ids, &[]).await?;

    let id = new_id();
    let inserted: Option<Uuid> = sqlx::query_scalar(
        "INSERT INTO calendar.events
            (id, company_id, uid, title, description, location, online_url, starts_at, ends_at,
             all_day, time_zone, rrule, organizer_id, visibility, record_kind, record_id,
             client_id, created_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, $13)
         ON CONFLICT (company_id, created_by, client_id) WHERE client_id IS NOT NULL DO NOTHING
         RETURNING id",
    )
    .bind(id)
    .bind(user.company_id)
    .bind(format!("{id}@tradocraft"))
    .bind(&title)
    .bind(&description)
    .bind(&location)
    .bind(&online_url)
    .bind(starts_at)
    .bind(ends_at)
    .bind(input.all_day)
    .bind(zone.name())
    .bind(&rrule)
    .bind(user.user_id)
    .bind(
        input
            .visibility
            .unwrap_or(MeetingVisibility::Public)
            .as_str(),
    )
    .bind(link.map(|(k, _)| k.as_str()))
    .bind(link.map(|(_, i)| i))
    .bind(input.client_id)
    .fetch_optional(&mut *tx)
    .await?;
    if inserted.is_none() {
        // Another request with the same client id won the race.
        let existing: Uuid = sqlx::query_scalar(
            "SELECT id FROM calendar.events
             WHERE company_id = $1 AND client_id = $2 AND created_by = $3",
        )
        .bind(user.company_id)
        .bind(input.client_id)
        .bind(user.user_id)
        .fetch_one(&mut *tx)
        .await?;
        return Ok((
            StatusCode::OK,
            Json(load_event(&mut tx, &user, existing).await?),
        ));
    }
    insert_attendee(
        &mut tx,
        id,
        &NewAttendee {
            key: Key::User(user.user_id),
            role: AttendeeRole::Required,
        },
        true,
    )
    .await?;
    for a in &attendees {
        insert_attendee(&mut tx, id, a, false).await?;
    }
    crate::resources::set(&mut tx, user.company_id, id, &resource_ids).await?;
    crate::resources::check_free(&mut tx, user.company_id, id).await?;
    audit::record(
        &mut tx,
        &user,
        "calendar_event",
        id,
        "created",
        serde_json::json!({ "title": title, "starts_at": starts_at, "attendees": attendees.len() }),
    )
    .await?;
    let row = load_row(&mut tx, &user, id, false).await?;
    let label = record_label_of(&mut tx, user.company_id, link).await?;
    log_chatter(
        &mut tx,
        &user,
        &row,
        "meeting_scheduled",
        &title,
        &when_for_log(zone, starts_at, ends_at, input.all_day),
    )
    .await?;
    let invited: Vec<Uuid> = attendees
        .iter()
        .filter_map(|a| {
            if let Key::User(u) = a.key {
                Some(u)
            } else {
                None
            }
        })
        .collect();
    send_mail(
        &mut tx,
        &user,
        Kind::Invited,
        &MailData::of(&row, label),
        &invited,
    )
    .await?;
    // In the organizer's Microsoft 365 or Google calendar when they sync it (ADR 0128, 0130); the
    // provider then sends the invitations and the call below sends none.
    crate::microsoft::claim(&mut tx, user.company_id, id).await?;
    crate::google::claim(&mut tx, user.company_id, id).await?;
    invites::send(&mut tx, &user, id, Send::Request { new: true }, None).await?;
    let ev = to_events(&mut tx, &user, vec![row]).await?.remove(0);
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(ev)))
}

// ---------------------------------------------------------------------------------------------
// Change
// ---------------------------------------------------------------------------------------------

/// The organizer's event, locked; 404 when it is not visible, 403 for anyone else.
async fn lock_own(conn: &mut PgConnection, user: &CurrentUser, id: Uuid) -> AppResult<EventRow> {
    let row = load_row(conn, user, id, true).await?;
    if row.organizer_id != user.user_id {
        return Err(AppError::Forbidden(
            "only the organizer can change or cancel a meeting".into(),
        ));
    }
    if row.is_cancelled() {
        return Err(AppError::Conflict("the meeting is cancelled".into()));
    }
    Ok(row)
}

/// The occurrence a `this`/`following` request names, checked against the rule.
fn check_occurrence(
    timing: &Timing,
    occurrence: Option<DateTime<Utc>>,
) -> AppResult<DateTime<Utc>> {
    let o = occurrence.ok_or_else(|| {
        AppError::Validation("scope this and following need the occurrence".into())
    })?;
    if !recur::is_occurrence(timing, o) {
        return Err(AppError::Validation(
            "the occurrence is not part of the series".into(),
        ));
    }
    Ok(o)
}

/// What a patch changes in the text fields, validated.
struct TextChanges {
    title: Option<String>,
    description: Option<String>,
    location: Option<String>,
    online_url: Option<String>,
}

impl TextChanges {
    fn of(p: &EventPatch) -> AppResult<TextChanges> {
        Ok(TextChanges {
            title: p.title.as_deref().map(clean_title).transpose()?,
            description: p
                .description
                .as_deref()
                .map(|d| clean_text("description", d, MAX_DESCRIPTION))
                .transpose()?,
            location: p
                .location
                .as_deref()
                .map(|d| clean_text("location", d, MAX_LOCATION))
                .transpose()?,
            online_url: p.online_url.as_deref().map(clean_url).transpose()?,
        })
    }

    /// A change a colleague should hear about.
    fn material(&self, row: &EventRow) -> bool {
        self.title.as_ref().is_some_and(|t| *t != row.title)
            || self.location.as_ref().is_some_and(|t| *t != row.location)
            || self
                .online_url
                .as_ref()
                .is_some_and(|t| *t != row.online_url)
    }
}

fn series_only_fields(p: &EventPatch) -> bool {
    p.rrule.is_some()
        || p.clear_rrule
        || p.visibility.is_some()
        || p.record_kind.is_some()
        || p.record_id.is_some()
        || p.clear_record
        || p.attendees.is_some()
        || !p.team_ids.is_empty()
        || p.resource_ids.is_some()
        || p.time_zone.is_some()
        || p.all_day.is_some()
}

#[utoipa::path(patch, path = "/calendar/events/{id}", tag = "calendar", operation_id = "calendar_event_patch",
    params(("id" = Uuid, Path), ScopeQuery), request_body = EventPatch,
    responses((status = 200, body = CalendarEvent, description = "The changed meeting; for scope `following` the new series that starts at the occurrence"),
              (status = 403, body = ErrorBody), (status = 404, body = ErrorBody),
              (status = 409, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub(crate) async fn patch_event(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Query(q): Query<ScopeQuery>,
    Json(p): Json<EventPatch>,
) -> AppResult<Json<CalendarEvent>> {
    user.require(Permission::CalendarWrite)?;
    let mut tx = state.db.begin().await?;
    // A change of a series (all of it or from an occurrence on) can take the reminders already
    // sent along to the meetings' new places: not while a reminder pass, which read the meetings
    // before, is still sending. Shared, so changes do not wait for each other, and a pass waits
    // for those under way rather than being skipped. Taken before the meeting's row, which that
    // pass may wait for.
    if q.scope != Some(RecurrenceScope::This) {
        sqlx::query("SELECT pg_advisory_xact_lock_shared(hashtext('calendar.reminder_receipts'))")
            .execute(&mut *tx)
            .await?;
    }
    let cur = lock_own(&mut tx, &user, id).await?;
    let timing = cur.timing();
    let recurring = cur.rrule.is_some();
    let mut scope = if recurring {
        q.scope.unwrap_or(RecurrenceScope::All)
    } else {
        RecurrenceScope::All
    };
    let occ = if recurring && (scope != RecurrenceScope::All || q.occurrence.is_some()) {
        Some(check_occurrence(&timing, q.occurrence)?)
    } else {
        None
    };
    if scope == RecurrenceScope::Following && occ == Some(cur.starts_at) {
        scope = RecurrenceScope::All;
    }
    let text = TextChanges::of(&p)?;
    let zone = match &p.time_zone {
        Some(z) => tz::parse(z)?,
        None => cur.tz(),
    };
    let excs = exceptions_of(&mut tx, &[id]).await?;

    // The local times the patch refers to: those of the occurrence it names (as moved, for
    // `this`), else the series.
    let series_local = Local {
        start: tz::to_local(zone, cur.starts_at),
        end: tz::to_local(zone, cur.ends_at),
    };
    let base: (Local, (DateTime<Utc>, DateTime<Utc>)) = match occ {
        Some(o) => {
            let moved = excs
                .iter()
                .find(|x| x.recurrence_id == o && scope == RecurrenceScope::This)
                .and_then(|x| x.starts_at.zip(x.ends_at));
            let (s, e) = moved.unwrap_or((o, recur::end_of_occurrence(&timing, o)));
            (
                Local {
                    start: tz::to_local(zone, s),
                    end: tz::to_local(zone, e),
                },
                (s, e),
            )
        }
        None => (series_local, (cur.starts_at, cur.ends_at)),
    };
    let (base, base_at) = base;
    let merged = merged_times(zone, base, cur.all_day, &p)?;
    let new_all_day = merged.map_or(cur.all_day, |(a, _)| a);
    let visibility = p.visibility;
    let link = if p.clear_record {
        None
    } else {
        match (p.record_kind, p.record_id) {
            (None, None) => cur.link(),
            (Some(k), Some(i)) => {
                k.check(&mut tx, &user, i).await?;
                Some((k, i))
            }
            _ => {
                return Err(AppError::Validation(
                    "record_kind and record_id go together".into(),
                ))
            }
        }
    };
    let wanted = match &p.attendees {
        Some(list) => {
            Some(clean_attendees(&mut tx, &user, cur.organizer_id, list, &p.team_ids).await?)
        }
        None if !p.team_ids.is_empty() => {
            return Err(AppError::Validation("team_ids need attendees".into()));
        }
        None => None,
    };
    let resource_ids = match &p.resource_ids {
        Some(list) => {
            let booked = crate::resources::ids_of(&mut tx, user.company_id, id).await?;
            Some(crate::resources::clean_ids(&mut tx, user.company_id, list, &booked).await?)
        }
        None => None,
    };

    match scope {
        RecurrenceScope::This => {
            if series_only_fields(&p) {
                return Err(AppError::Validation(
                    "one occurrence can only change its times, title, description, location and link".into(),
                ));
            }
            let o = occ.expect("this has an occurrence");
            if excs.iter().any(|x| x.recurrence_id == o && x.cancelled) {
                // Editing must not bring a cancelled occurrence back.
                return Err(AppError::NotFound("occurrence"));
            }
            let (s, e) = match merged {
                Some((_, l)) => {
                    let (s, e) = instants(zone, l, base, base_at, (p.starts_at, p.ends_at))?;
                    (Some(s), Some(e))
                }
                None => (None, None),
            };
            if let Some(start) = s {
                crate::microsoft::check_move(&mut tx, user.company_id, id, o, start).await?;
            }
            sqlx::query(
                "INSERT INTO calendar.exceptions
                    (id, event_id, recurrence_id, cancelled, starts_at, ends_at, title, description,
                     location, online_url)
                 VALUES ($1, $2, $3, false, $4, $5, $6, $7, $8, $9)
                 ON CONFLICT (event_id, recurrence_id) DO UPDATE SET
                    starts_at = coalesce(excluded.starts_at, calendar.exceptions.starts_at),
                    ends_at = coalesce(excluded.ends_at, calendar.exceptions.ends_at),
                    title = coalesce(excluded.title, calendar.exceptions.title),
                    description = coalesce(excluded.description, calendar.exceptions.description),
                    location = coalesce(excluded.location, calendar.exceptions.location),
                    online_url = coalesce(excluded.online_url, calendar.exceptions.online_url)",
            )
            .bind(new_id())
            .bind(id)
            .bind(o)
            .bind(s)
            .bind(e)
            .bind(&text.title)
            .bind(&text.description)
            .bind(&text.location)
            .bind(&text.online_url)
            .execute(&mut *tx)
            .await?;
            // Moved when either end differs from the occurrence as it was (moved or not).
            let timed = s.zip(e).is_some_and(|t| t != base_at);
            let bump = timed || text.location.as_ref().is_some_and(|l| *l != cur.location);
            sqlx::query(
                "UPDATE calendar.events SET sequence = sequence + $2, updated_at = greatest(clock_timestamp(), updated_at + interval '1 microsecond') WHERE id = $1",
            )
            .bind(id)
            .bind(i32::from(bump))
            .execute(&mut *tx)
            .await?;
            if timed {
                crate::resources::check_free(&mut tx, user.company_id, id).await?;
            }
            audit::record(
                &mut tx,
                &user,
                "calendar_event",
                id,
                "occurrence_changed",
                serde_json::json!({ "occurrence": o }),
            )
            .await?;
            let fresh = load_row(&mut tx, &user, id, false).await?;
            let view = occurrence_view(&mut tx, &user, fresh, o).await?;
            if timed || text.material(&cur) {
                let label = record_label_of(&mut tx, user.company_id, cur.link()).await?;
                let mut data = MailData::of(&cur, label);
                data.title = view.title.clone();
                data.starts_at = view.starts_at;
                data.ends_at = view.ends_at;
                data.location = view.location.clone();
                data.online_url = view.online_url.clone();
                data.repeats = false;
                let to = user_attendees(&mut tx, id).await?;
                send_mail(&mut tx, &user, Kind::Changed, &data, &to).await?;
                // The whole series goes out again, with this occurrence as its own VEVENT.
                invites::send(&mut tx, &user, id, Send::Request { new: false }, None).await?;
            }
            if timed {
                let utz = caller_zone(&mut tx, &user).await?;
                log_chatter(
                    &mut tx,
                    &user,
                    &cur,
                    "meeting_rescheduled",
                    &view.title,
                    &when_for_log(utz, view.starts_at, view.ends_at, view.all_day),
                )
                .await?;
            }
            tx.commit().await?;
            Ok(Json(view))
        }
        RecurrenceScope::All => {
            // The new times of the series: the patch times when the patch names no occurrence,
            // else the series shifted by what the occurrence moved.
            let new_local = match (merged, occ) {
                (Some((_, l)), Some(o)) => {
                    let o_local = tz::to_local(zone, o);
                    let start = series_local.start + (l.start - o_local);
                    Some(Local {
                        start,
                        end: start + (l.end - l.start),
                    })
                }
                (Some((_, l)), None) => Some(l),
                // Only the zone of an all-day series changes: the same days, as midnights of
                // the new zone (whichever occurrence the patch came from).
                (None, _) if cur.all_day && zone != cur.tz() => Some(Local {
                    start: tz::to_local(cur.tz(), cur.starts_at),
                    end: tz::to_local(cur.tz(), cur.ends_at),
                }),
                (None, _) => None,
            };
            let tz_changed = zone != cur.tz();
            // Unchanged ends keep their instants; given instants are taken as they are.
            let (starts_at, ends_at) = match (new_local, occ) {
                (None, _) => (cur.starts_at, cur.ends_at),
                (Some(l), Some(_)) => instants(
                    zone,
                    l,
                    series_local,
                    (cur.starts_at, cur.ends_at),
                    (None, None),
                )?,
                (Some(l), None) => instants(
                    zone,
                    l,
                    series_local,
                    (cur.starts_at, cur.ends_at),
                    (
                        p.starts_at.filter(|_| !new_all_day),
                        p.ends_at.filter(|_| !new_all_day),
                    ),
                )?,
            };
            let time_changed = starts_at != cur.starts_at
                || ends_at != cur.ends_at
                || new_all_day != cur.all_day
                || tz_changed;
            let rrule = if p.clear_rrule {
                None
            } else {
                match &p.rrule {
                    Some(r) => Some(recur::clean_rule(r).map_err(AppError::Validation)?),
                    // A dragged series keeps its weekdays and its end in step with its start.
                    // A change of times alone keeps the zone.
                    None if p.moves_only() => cur
                        .rrule
                        .as_deref()
                        .map(|r| recur::moved_series(r, zone, cur.starts_at, starts_at))
                        .transpose()
                        .map_err(AppError::Validation)?,
                    None => cur.rrule.clone(),
                }
            };
            let rule_changed = rrule != cur.rrule;
            check_rule(&Timing {
                starts_at,
                ends_at,
                tz: zone,
                rrule: rrule.clone(),
            })?;
            let title = text.title.clone().unwrap_or_else(|| cur.title.clone());
            let description = text
                .description
                .clone()
                .unwrap_or_else(|| cur.description.clone());
            let location = text
                .location
                .clone()
                .unwrap_or_else(|| cur.location.clone());
            let online_url = text
                .online_url
                .clone()
                .unwrap_or_else(|| cur.online_url.clone());
            let bump = time_changed || rule_changed || location != cur.location;
            let before =
                invites::recipients(&mut tx, user.company_id, id, cur.organizer_id).await?;
            sqlx::query(
                "UPDATE calendar.events SET title = $2, description = $3, location = $4,
                    online_url = $5, starts_at = $6, ends_at = $7, all_day = $8, time_zone = $9,
                    rrule = $10, visibility = coalesce($11, visibility), record_kind = $12,
                    record_id = $13, sequence = sequence + $14, updated_at = greatest(clock_timestamp(), updated_at + interval '1 microsecond')
                 WHERE id = $1",
            )
            .bind(id)
            .bind(&title)
            .bind(&description)
            .bind(&location)
            .bind(&online_url)
            .bind(starts_at)
            .bind(ends_at)
            .bind(new_all_day)
            .bind(zone.name())
            .bind(&rrule)
            .bind(visibility.map(MeetingVisibility::as_str))
            .bind(link.map(|(k, _)| k.as_str()))
            .bind(link.map(|(_, i)| i))
            .bind(i32::from(bump))
            .execute(&mut *tx)
            .await?;
            if (time_changed || rule_changed) && p.moves_only() && rrule.is_some() {
                // A dragged series keeps its cancelled and edited meetings: they go with it.
                let now = Timing {
                    starts_at,
                    ends_at,
                    tz: zone,
                    rrule: rrule.clone(),
                };
                carry_exceptions(&mut tx, user.company_id, (id, &timing), (id, &now), None).await?;
            } else if time_changed || rule_changed {
                // Exceptions are keyed on original starts, which just changed.
                sqlx::query("DELETE FROM calendar.exceptions WHERE event_id = $1")
                    .bind(id)
                    .execute(&mut *tx)
                    .await?;
            }
            if time_changed || rule_changed {
                sqlx::query(
                    "UPDATE calendar.attendees SET response = 'needs_action', responded_at = NULL,
                        reply_stamp = NULL
                     WHERE event_id = $1 AND user_id IS DISTINCT FROM $2",
                )
                .bind(id)
                .bind(cur.organizer_id)
                .execute(&mut *tx)
                .await?;
                // The answers last seen in Google are for the old time: the next read takes
                // every answer as new.
                sqlx::query(
                    "UPDATE calendar.google_events SET answers_seen = '{}'::jsonb
                     WHERE event_id = $1 AND company_id = $2",
                )
                .bind(id)
                .bind(user.company_id)
                .execute(&mut *tx)
                .await?;
            }
            let (added, removed) = match &wanted {
                Some(w) => sync_attendees(&mut tx, id, cur.organizer_id, w).await?,
                None => (Vec::new(), Vec::new()),
            };
            if let Some(r) = &resource_ids {
                crate::resources::set(&mut tx, user.company_id, id, r).await?;
            }
            if resource_ids.is_some() || time_changed || rule_changed {
                crate::resources::check_free(&mut tx, user.company_id, id).await?;
            }
            audit::record(
                &mut tx,
                &user,
                "calendar_event",
                id,
                "updated",
                serde_json::json!({ "title": title, "starts_at": starts_at, "scope": "all" }),
            )
            .await?;
            let row = load_row(&mut tx, &user, id, false).await?;
            let label = record_label_of(&mut tx, user.company_id, row.link()).await?;
            let data = MailData::of(&row, label.clone());
            let all = user_attendees(&mut tx, id).await?;
            let stayed: Vec<Uuid> = all.iter().copied().filter(|u| !added.contains(u)).collect();
            if time_changed || rule_changed || text.material(&cur) {
                send_mail(&mut tx, &user, Kind::Changed, &data, &stayed).await?;
            }
            send_mail(&mut tx, &user, Kind::Invited, &data, &added).await?;
            let old = MailData::of(&cur, label);
            send_mail(&mut tx, &user, Kind::Cancelled, &old, &removed).await?;
            let after = invites::recipients(&mut tx, user.company_id, id, cur.organizer_id).await?;
            let new_people = invites::added(&before, &after);
            let gone = invites::removed(&before, &after);
            // A cancellation must come with a SEQUENCE above the invitation it cancels.
            if !gone.is_empty() && !bump {
                sqlx::query(
                    "UPDATE calendar.events SET sequence = sequence + $2, updated_at = greatest(clock_timestamp(), updated_at + interval '1 microsecond') WHERE id = $1",
                )
                .bind(id)
                .bind(1)
                .execute(&mut *tx)
                .await?;
            }
            if time_changed || rule_changed || text.material(&cur) {
                let stayed = invites::removed(&after, &new_people);
                invites::send(
                    &mut tx,
                    &user,
                    id,
                    Send::Request { new: false },
                    Some(stayed),
                )
                .await?;
            }
            invites::send(
                &mut tx,
                &user,
                id,
                Send::Request { new: true },
                Some(new_people),
            )
            .await?;
            // Those taken off get the meeting as they knew it, not what this edit changed.
            invites::send_as(
                &mut tx,
                &user,
                id,
                Send::Cancel { occurrence: None },
                Some(gone),
                Some(&cur),
            )
            .await?;
            if time_changed || rule_changed {
                let utz = caller_zone(&mut tx, &user).await?;
                log_chatter(
                    &mut tx,
                    &user,
                    &row,
                    "meeting_rescheduled",
                    &row.title,
                    &when_for_log(utz, row.starts_at, row.ends_at, row.all_day),
                )
                .await?;
            }
            let ev = to_events(&mut tx, &user, vec![row]).await?.remove(0);
            crate::microsoft::check_change(&mut tx, user.company_id, id).await?;
            tx.commit().await?;
            Ok(Json(ev))
        }
        RecurrenceScope::Following => {
            // Who had the invitation before: the new series is a change for them and a first
            // invitation for people added now.
            let before =
                invites::recipients(&mut tx, user.company_id, id, cur.organizer_id).await?;
            let o = occ.expect("following has an occurrence");
            let o_local = tz::to_local(zone, o);
            let local = match merged {
                Some((_, l)) => l,
                None => Local {
                    start: o_local,
                    end: o_local + (series_local.end - series_local.start),
                },
            };
            let o_end = recur::end_of_occurrence(&timing, o);
            let (starts_at, ends_at) = instants(
                zone,
                local,
                Local {
                    start: o_local,
                    end: tz::to_local(zone, o_end),
                },
                (o, o_end),
                (
                    p.starts_at.filter(|_| !new_all_day),
                    p.ends_at.filter(|_| !new_all_day),
                ),
            )?;
            let old_rule = cur.rrule.clone().expect("recurring");
            let done = recur::count_before(&timing, o).map_err(AppError::Validation)?;
            let rule = if p.clear_rrule {
                None
            } else {
                match &p.rrule {
                    Some(r) => Some(recur::clean_rule(r).map_err(AppError::Validation)?),
                    None => {
                        let rest = recur::rest_after(&old_rule, done).ok_or_else(|| {
                            AppError::Validation("no occurrence is left in the series".into())
                        })?;
                        // A change of times alone keeps the zone.
                        Some(if p.moves_only() {
                            recur::moved_series(&rest, zone, o, starts_at)
                                .map_err(AppError::Validation)?
                        } else {
                            rest
                        })
                    }
                }
            };
            check_rule(&Timing {
                starts_at,
                ends_at,
                tz: zone,
                rrule: rule.clone(),
            })?;
            let new_id_ = new_id();
            let title = text.title.clone().unwrap_or_else(|| cur.title.clone());
            let description = text
                .description
                .clone()
                .unwrap_or_else(|| cur.description.clone());
            let location = text
                .location
                .clone()
                .unwrap_or_else(|| cur.location.clone());
            let online_url = text
                .online_url
                .clone()
                .unwrap_or_else(|| cur.online_url.clone());
            // The earlier part ends just before the occurrence.
            sqlx::query(
                "UPDATE calendar.events SET rrule = $2, sequence = sequence + 1, updated_at = greatest(clock_timestamp(), updated_at + interval '1 microsecond')
                 WHERE id = $1",
            )
            .bind(id)
            .bind(recur::ended_before(&old_rule, o))
            .execute(&mut *tx)
            .await?;
            sqlx::query(
                "INSERT INTO calendar.events
                    (id, company_id, uid, title, description, location, online_url, starts_at,
                     ends_at, all_day, time_zone, rrule, organizer_id, visibility, record_kind,
                     record_id, created_by, synced_to)
                 SELECT $2, company_id, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, organizer_id,
                        coalesce($13, visibility), $14, $15, $16, synced_to
                 FROM calendar.events WHERE id = $1",
            )
            .bind(id)
            .bind(new_id_)
            .bind(format!("{new_id_}@tradocraft"))
            .bind(&title)
            .bind(&description)
            .bind(&location)
            .bind(&online_url)
            .bind(starts_at)
            .bind(ends_at)
            .bind(new_all_day)
            .bind(zone.name())
            .bind(&rule)
            .bind(visibility.map(MeetingVisibility::as_str))
            .bind(link.map(|(k, _)| k.as_str()))
            .bind(link.map(|(_, i)| i))
            .bind(user.user_id)
            .execute(&mut *tx)
            .await?;
            // Who is invited: the patch's list, else the same people (answers start over).
            sqlx::query(
                "INSERT INTO calendar.attendees (id, event_id, user_id, contact_id, email, role,
                                                 response, responded_at)
                 SELECT gen_random_uuid(), $2, user_id, contact_id, email, role,
                        CASE WHEN user_id = $3 THEN 'accepted' ELSE 'needs_action' END,
                        CASE WHEN user_id = $3 THEN now() END
                 FROM calendar.attendees WHERE event_id = $1",
            )
            .bind(id)
            .bind(new_id_)
            .bind(cur.organizer_id)
            .execute(&mut *tx)
            .await?;
            let (added, removed) = match &wanted {
                Some(w) => sync_attendees(&mut tx, new_id_, cur.organizer_id, w).await?,
                None => (Vec::new(), Vec::new()),
            };
            // The new series books what the patch names, else what the series booked.
            let booked = match resource_ids {
                Some(r) => r,
                None => crate::resources::ids_of(&mut tx, user.company_id, id).await?,
            };
            crate::resources::set(&mut tx, user.company_id, new_id_, &booked).await?;
            // Exceptions from the occurrence on belong to the new series: as they are when it did
            // not move, onto the same meetings when it was dragged, else they are dropped.
            let moved = starts_at != o || ends_at != o_end;
            if moved && p.moves_only() && rule.is_some() {
                // Counted from the occurrence on, in the old series and the new one.
                let was = Timing {
                    starts_at: o,
                    ends_at: o_end,
                    tz: timing.tz,
                    rrule: recur::rest_after(&old_rule, done),
                };
                let now = Timing {
                    starts_at,
                    ends_at,
                    tz: zone,
                    rrule: rule.clone(),
                };
                carry_exceptions(
                    &mut tx,
                    user.company_id,
                    (id, &was),
                    (new_id_, &now),
                    Some(o),
                )
                .await?;
            } else if starts_at == o && ends_at == recur::end_of_occurrence(&timing, o) {
                sqlx::query(
                    "UPDATE calendar.exceptions SET event_id = $2
                     WHERE event_id = $1 AND recurrence_id >= $3",
                )
                .bind(id)
                .bind(new_id_)
                .bind(o)
                .execute(&mut *tx)
                .await?;
                // The meetings are where they were: the reminders already sent stay sent.
                sqlx::query(
                    "INSERT INTO calendar.sent_reminders
                         (event_id, user_id, recurrence_id, occurrence_start, sent_at)
                     SELECT $2, user_id, recurrence_id, occurrence_start, sent_at
                     FROM calendar.sent_reminders WHERE event_id = $1 AND recurrence_id >= $3
                     ON CONFLICT DO NOTHING",
                )
                .bind(id)
                .bind(new_id_)
                .bind(o)
                .execute(&mut *tx)
                .await?;
            } else {
                sqlx::query(
                    "DELETE FROM calendar.exceptions WHERE event_id = $1 AND recurrence_id >= $2",
                )
                .bind(id)
                .bind(o)
                .execute(&mut *tx)
                .await?;
            }
            // Checked once its exceptions are its own: a moved or cancelled meeting counts as such.
            crate::resources::check_free(&mut tx, user.company_id, new_id_).await?;
            audit::record(
                &mut tx,
                &user,
                "calendar_event",
                id,
                "series_split",
                serde_json::json!({ "from": o, "new_event": new_id_ }),
            )
            .await?;
            let row = load_row(&mut tx, &user, new_id_, false).await?;
            let label = record_label_of(&mut tx, user.company_id, row.link()).await?;
            let data = MailData::of(&row, label.clone());
            let to: Vec<Uuid> = user_attendees(&mut tx, new_id_)
                .await?
                .into_iter()
                .filter(|u| !added.contains(u))
                .collect();
            send_mail(&mut tx, &user, Kind::Changed, &data, &to).await?;
            send_mail(&mut tx, &user, Kind::Invited, &data, &added).await?;
            // People taken off the later meetings: those are cancelled for them.
            let mut gone = MailData::of(&cur, label);
            gone.starts_at = o;
            gone.ends_at = o_end;
            send_mail(&mut tx, &user, Kind::Cancelled, &gone, &removed).await?;
            if starts_at != o || ends_at != o_end || p.rrule.is_some() || p.clear_rrule {
                let utz = caller_zone(&mut tx, &user).await?;
                log_chatter(
                    &mut tx,
                    &user,
                    &row,
                    "meeting_rescheduled",
                    &row.title,
                    &when_for_log(utz, row.starts_at, row.ends_at, row.all_day),
                )
                .await?;
            }
            // Calendar programs end the old series (its rule now has an UNTIL) and take the new
            // one, which has a UID of its own.
            invites::send(&mut tx, &user, id, Send::Request { new: false }, None).await?;
            let after =
                invites::recipients(&mut tx, user.company_id, new_id_, cur.organizer_id).await?;
            let new_people = invites::added(&before, &after);
            let stayed = invites::removed(&after, &new_people);
            invites::send(
                &mut tx,
                &user,
                new_id_,
                Send::Request { new: false },
                Some(stayed),
            )
            .await?;
            invites::send(
                &mut tx,
                &user,
                new_id_,
                Send::Request { new: true },
                Some(new_people),
            )
            .await?;
            let ev = to_events(&mut tx, &user, vec![row]).await?.remove(0);
            // Both parts stay in the organizer's Microsoft 365 calendar when the old one was.
            crate::microsoft::check_change(&mut tx, user.company_id, id).await?;
            crate::microsoft::check_change(&mut tx, user.company_id, new_id_).await?;
            tx.commit().await?;
            Ok(Json(ev))
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Cancel
// ---------------------------------------------------------------------------------------------

#[utoipa::path(delete, path = "/calendar/events/{id}", tag = "calendar", operation_id = "calendar_event_cancel",
    params(("id" = Uuid, Path), ScopeQuery),
    responses((status = 204, description = "Cancelled (also when it already was)"),
              (status = 403, body = ErrorBody), (status = 404, body = ErrorBody),
              (status = 422, body = ErrorBody)))]
pub(crate) async fn cancel_event(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Query(q): Query<ScopeQuery>,
) -> AppResult<StatusCode> {
    user.require(Permission::CalendarWrite)?;
    let mut tx = state.db.begin().await?;
    let row = load_row(&mut tx, &user, id, true).await?;
    if row.organizer_id != user.user_id {
        return Err(AppError::Forbidden(
            "only the organizer can change or cancel a meeting".into(),
        ));
    }
    if row.is_cancelled() {
        return Ok(StatusCode::NO_CONTENT);
    }
    let timing = row.timing();
    let mut scope = if row.rrule.is_some() {
        q.scope.unwrap_or(RecurrenceScope::All)
    } else {
        RecurrenceScope::All
    };
    let occ = if scope == RecurrenceScope::All {
        None
    } else {
        Some(check_occurrence(&timing, q.occurrence)?)
    };
    if scope == RecurrenceScope::Following && occ == Some(row.starts_at) {
        scope = RecurrenceScope::All;
    }
    let label = record_label_of(&mut tx, user.company_id, row.link()).await?;
    let mut data = MailData::of(&row, label);
    match (scope, occ) {
        (RecurrenceScope::This, Some(o)) => {
            sqlx::query(
                "INSERT INTO calendar.exceptions (id, event_id, recurrence_id, cancelled)
                 VALUES ($1, $2, $3, true)
                 ON CONFLICT (event_id, recurrence_id) DO UPDATE
                    SET cancelled = true, starts_at = NULL, ends_at = NULL",
            )
            .bind(new_id())
            .bind(id)
            .bind(o)
            .execute(&mut *tx)
            .await?;
            sqlx::query("UPDATE calendar.events SET sequence = sequence + 1, updated_at = greatest(clock_timestamp(), updated_at + interval '1 microsecond') WHERE id = $1")
                .bind(id)
                .execute(&mut *tx)
                .await?;
            data.starts_at = o;
            data.ends_at = recur::end_of_occurrence(&timing, o);
            data.repeats = false;
        }
        (RecurrenceScope::Following, Some(o)) => {
            sqlx::query(
                "UPDATE calendar.events SET rrule = $2, sequence = sequence + 1, updated_at = greatest(clock_timestamp(), updated_at + interval '1 microsecond')
                 WHERE id = $1",
            )
            .bind(id)
            .bind(recur::ended_before(
                row.rrule.as_deref().unwrap_or_default(),
                o,
            ))
            .execute(&mut *tx)
            .await?;
            sqlx::query(
                "DELETE FROM calendar.exceptions WHERE event_id = $1 AND recurrence_id >= $2",
            )
            .bind(id)
            .bind(o)
            .execute(&mut *tx)
            .await?;
            data.starts_at = o;
            data.ends_at = recur::end_of_occurrence(&timing, o);
        }
        _ => {
            sqlx::query(
                "UPDATE calendar.events SET status = 'cancelled', sequence = sequence + 1,
                    updated_at = greatest(clock_timestamp(), updated_at + interval '1 microsecond') WHERE id = $1",
            )
            .bind(id)
            .execute(&mut *tx)
            .await?;
        }
    }
    // The record's history says what was cancelled: the meeting, one occurrence, or the
    // meetings from one on.
    let utz = caller_zone(&mut tx, &user).await?;
    log_chatter(
        &mut tx,
        &user,
        &row,
        "meeting_cancelled",
        &row.title,
        &when_for_log(utz, data.starts_at, data.ends_at, row.all_day),
    )
    .await?;
    audit::record(
        &mut tx,
        &user,
        "calendar_event",
        id,
        "cancelled",
        serde_json::json!({ "scope": scope.as_str(), "occurrence": occ }),
    )
    .await?;
    let to = user_attendees(&mut tx, id).await?;
    send_mail(&mut tx, &user, Kind::Cancelled, &data, &to).await?;
    let what = match (scope, occ) {
        (RecurrenceScope::This, Some(o)) => Send::Cancel {
            occurrence: Some(o),
        },
        // The series goes on until just before the occurrence.
        (RecurrenceScope::Following, Some(_)) => Send::Request { new: false },
        _ => Send::Cancel { occurrence: None },
    };
    invites::send(&mut tx, &user, id, what, None).await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

// ---------------------------------------------------------------------------------------------
// Answer an invitation
// ---------------------------------------------------------------------------------------------

#[utoipa::path(post, path = "/calendar/events/{id}/respond", tag = "calendar", operation_id = "calendar_event_respond",
    params(("id" = Uuid, Path)), request_body = RespondInput,
    responses((status = 200, body = CalendarEvent), (status = 403, body = ErrorBody),
              (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub(crate) async fn respond(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<RespondInput>,
) -> AppResult<Json<CalendarEvent>> {
    user.require(Permission::CalendarWrite)?;
    let mut tx = state.db.begin().await?;
    let row = load_row(&mut tx, &user, id, true).await?;
    if row.is_cancelled() {
        return Err(AppError::Conflict("the meeting is cancelled".into()));
    }
    if row.organizer_id == user.user_id {
        return Err(AppError::Validation(
            "the organizer of a meeting has accepted it".into(),
        ));
    }
    if input.response == AttendeeResponse::NeedsAction {
        return Err(AppError::Validation(
            "answer accepted, declined or tentative".into(),
        ));
    }
    let n = sqlx::query(
        "UPDATE calendar.attendees SET response = $3, responded_at = now()
         WHERE event_id = $1 AND user_id = $2",
    )
    .bind(id)
    .bind(user.user_id)
    .bind(input.response.as_str())
    .execute(&mut *tx)
    .await?
    .rows_affected();
    if n == 0 {
        return Err(AppError::Forbidden(
            "you are not invited to this meeting".into(),
        ));
    }
    audit::record(
        &mut tx,
        &user,
        "calendar_event",
        id,
        "responded",
        serde_json::json!({ "response": input.response.as_str() }),
    )
    .await?;
    let ev = load_event(&mut tx, &user, id).await?;
    tx.commit().await?;
    Ok(Json(ev))
}
