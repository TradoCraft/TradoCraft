//! Invitations by e-mail with an iCalendar file (ADR 0126): to contacts and free e-mail
//! addresses always, and to colleagues who asked for them in their calendar settings (the others
//! keep the plain notice of [`crate::notify`]). Queued in the caller's transaction, like every
//! other mail; the outbox policy decides whether anything leaves the building.
//!
//! The organizer's address in the file is the company's sending address (its default helpdesk
//! mailbox, else the company address), so that the answers of calendar programs come back to an
//! inbox the system reads ([`crate::replies`]); the organizer's name is shown with it.

use chrono::{DateTime, Utc};
use chrono_tz::Tz;
use sqlx::{FromRow, PgConnection};
use tradocraft_core::mail::{self, CalendarMethod};
use tradocraft_core::{AppError, AppResult, CurrentUser, Permission};
use uuid::Uuid;

use crate::ical::{self, IcsAttendee, IcsEvent, Method, Override, Party};
use crate::model::*;
use crate::notify::{self, Footer, Kind, MeetingMail};
use crate::people;
use crate::recur;

/// The languages the mail texts exist in.
const LANGUAGES: [&str; 5] = ["en", "nl", "fr", "de", "es"];

/// Someone who gets the iCalendar file.
#[derive(Debug, Clone)]
pub(crate) struct Recipient {
    pub email: String,
    pub name: String,
    pub language: String,
    /// The zone the times in the text are written in: a colleague's own, else the meeting's.
    pub tz: Option<Tz>,
    pub role: AttendeeRole,
    pub response: AttendeeResponse,
    pub colleague: bool,
    /// The colleague's rights, to decide whether the mail may name the linked record.
    pub user: Option<CurrentUser>,
}

impl Recipient {
    fn attendee(&self) -> IcsAttendee {
        IcsAttendee {
            party: Party {
                name: self.name.clone(),
                email: self.email.clone(),
            },
            role: self.role,
            response: self.response,
        }
    }
}

#[derive(FromRow)]
struct AttendeeRow {
    user_id: Option<Uuid>,
    contact_id: Option<Uuid>,
    role: String,
    response: String,
    email: Option<String>,
    name: String,
    language: String,
}

/// Everyone invited to the event who has an address, the organizer left out. `recipient` is
/// whether they receive the file: outside people always, colleagues only when they want it and
/// may read the calendar.
pub(crate) async fn attendees(
    conn: &mut PgConnection,
    company_id: Uuid,
    event_id: Uuid,
    organizer: Uuid,
) -> AppResult<Vec<(Recipient, bool)>> {
    let rows: Vec<AttendeeRow> = sqlx::query_as(
        "SELECT a.user_id, a.contact_id, a.role, a.response,
                coalesce(u.email,
                         (SELECT ce.email FROM crm.contact_emails ce WHERE ce.contact_id = a.contact_id
                          ORDER BY ce.is_primary DESC, ce.email LIMIT 1),
                         a.email) AS email,
                coalesce(u.display_name, nullif(btrim(c.first_name || ' ' || c.last_name), ''), '') AS name,
                coalesce(c.language, cu.language, co.default_language)::text AS language
         FROM calendar.attendees a
         JOIN calendar.events e ON e.id = a.event_id
         JOIN core.companies co ON co.id = e.company_id
         LEFT JOIN core.users u ON u.id = a.user_id
         LEFT JOIN crm.contacts c ON c.id = a.contact_id
         LEFT JOIN crm.customers cu ON cu.id = c.customer_id
         WHERE a.event_id = $1 AND e.company_id = $2
         ORDER BY a.created_at, a.id",
    )
    .bind(event_id)
    .bind(company_id)
    .fetch_all(&mut *conn)
    .await?;
    let default_language: String =
        sqlx::query_scalar("SELECT default_language::text FROM core.companies WHERE id = $1")
            .bind(company_id)
            .fetch_one(&mut *conn)
            .await?;
    let colleague_ids: Vec<Uuid> = rows
        .iter()
        .filter_map(|r| r.user_id)
        .filter(|u| *u != organizer)
        .collect();
    let colleagues = people::load_for_mail(conn, company_id, &colleague_ids).await?;
    let mut out = Vec::new();
    for r in rows {
        if r.user_id == Some(organizer) {
            continue;
        }
        let Some(email) = r.email.filter(|e| e.contains('@')) else {
            continue;
        };
        let role = AttendeeRole::parse(&r.role).unwrap_or(AttendeeRole::Required);
        let response =
            AttendeeResponse::parse(&r.response).unwrap_or(AttendeeResponse::NeedsAction);
        match r.user_id {
            Some(u) => {
                let Some(p) = colleagues.iter().find(|p| p.user_id == u) else {
                    continue;
                };
                let wants = p.invite_mails
                    && p.email_notifications
                    && p.as_user().can(Permission::CalendarRead);
                out.push((
                    Recipient {
                        email,
                        name: p.display_name.clone(),
                        language: p.language.clone(),
                        tz: Some(p.tz()),
                        role,
                        response,
                        colleague: true,
                        user: Some(p.as_user()),
                    },
                    wants,
                ));
            }
            None => {
                let lang = r.language.trim().to_lowercase();
                let language = if LANGUAGES.contains(&lang.as_str()) {
                    lang
                } else {
                    default_language.clone()
                };
                let _ = r.contact_id;
                out.push((
                    Recipient {
                        email,
                        name: r.name,
                        language,
                        tz: None,
                        role,
                        response,
                        colleague: false,
                        user: None,
                    },
                    true,
                ));
            }
        }
    }
    Ok(out)
}

/// The people of the event who receive the iCalendar file.
pub(crate) async fn recipients(
    conn: &mut PgConnection,
    company_id: Uuid,
    event_id: Uuid,
    organizer: Uuid,
) -> AppResult<Vec<Recipient>> {
    Ok(attendees(conn, company_id, event_id, organizer)
        .await?
        .into_iter()
        .filter(|(_, wants)| *wants)
        .map(|(r, _)| r)
        .collect())
}

/// Hook for the calendar sync (ADR 0126): when the meeting is in the organizer's Microsoft 365
/// (ADR 0128) or Google (ADR 0130) calendar, the provider sends the invitations from the
/// organizer's own address and collects the answers, and this module stays quiet.
async fn provider_sends_invitations(
    conn: &mut PgConnection,
    company_id: Uuid,
    event_id: Uuid,
) -> AppResult<bool> {
    Ok(
        crate::microsoft::sends_invitations(conn, company_id, event_id).await?
            || crate::google::sends_invitations(conn, company_id, event_id).await?,
    )
}

async fn load(conn: &mut PgConnection, company_id: Uuid, event_id: Uuid) -> AppResult<EventRow> {
    let row: Option<EventRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{EVENT_SELECT} WHERE e.id = $1 AND e.company_id = $2"
    )))
    .bind(event_id)
    .bind(company_id)
    .fetch_optional(&mut *conn)
    .await?;
    row.ok_or(AppError::NotFound("meeting"))
}

/// The iCalendar view of a stored meeting with its exceptions. `organizer` is absent in the feed.
pub(crate) fn ics_event(
    row: &EventRow,
    excs: &[ExceptionRow],
    organizer: Option<Party>,
    attendees: Vec<IcsAttendee>,
) -> IcsEvent {
    let timing = row.timing();
    let mut exdates = Vec::new();
    let mut overrides = Vec::new();
    if row.rrule.is_some() {
        for x in excs.iter().filter(|x| x.event_id == row.id) {
            if x.cancelled {
                exdates.push(x.recurrence_id);
                continue;
            }
            let (s, e) = x.starts_at.zip(x.ends_at).unwrap_or((
                x.recurrence_id,
                recur::end_of_occurrence(&timing, x.recurrence_id),
            ));
            overrides.push(Override {
                recurrence_id: x.recurrence_id,
                starts_at: s,
                ends_at: e,
                title: x.title.clone().unwrap_or_else(|| row.title.clone()),
                description: x
                    .description
                    .clone()
                    .unwrap_or_else(|| row.description.clone()),
                location: x.location.clone().unwrap_or_else(|| row.location.clone()),
                online_url: x
                    .online_url
                    .clone()
                    .unwrap_or_else(|| row.online_url.clone()),
            });
        }
    }
    IcsEvent {
        uid: row.uid.clone(),
        sequence: row.sequence,
        title: row.title.clone(),
        description: row.description.clone(),
        location: row.location.clone(),
        online_url: row.online_url.clone(),
        starts_at: row.starts_at,
        ends_at: row.ends_at,
        all_day: row.all_day,
        tz: row.tz(),
        rrule: row.rrule.clone(),
        private: row.visibility == MeetingVisibility::Private.as_str(),
        cancelled: row.is_cancelled(),
        organizer,
        attendees,
        exdates,
        overrides,
        recurrence_id: None,
    }
}

/// What to send.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Send {
    /// The meeting as it now is (a new invitation, or an update of one).
    Request { new: bool },
    /// The meeting, or the one occurrence that starts (originally) at the given instant, is off.
    Cancel { occurrence: Option<DateTime<Utc>> },
}

/// Queues the iCalendar mail about the event for `to` (all who receive files when `None`).
/// Returns the number of mails queued.
pub(crate) async fn send(
    conn: &mut PgConnection,
    user: &CurrentUser,
    event_id: Uuid,
    what: Send,
    to: Option<Vec<Recipient>>,
) -> AppResult<usize> {
    send_as(conn, user, event_id, what, to, None).await
}

/// [`send`], with the meeting as `view` shows it (its SEQUENCE the stored one): a cancellation
/// for people taken off a meeting carries the meeting as they knew it, not what the edit that
/// removed them changed (a new link, say).
pub(crate) async fn send_as(
    conn: &mut PgConnection,
    user: &CurrentUser,
    event_id: Uuid,
    what: Send,
    to: Option<Vec<Recipient>>,
    view: Option<&EventRow>,
) -> AppResult<usize> {
    let stored = load(conn, user.company_id, event_id).await?;
    let row = match view {
        Some(v) => EventRow {
            sequence: stored.sequence,
            ..v.clone()
        },
        None => stored,
    };
    if provider_sends_invitations(conn, user.company_id, event_id).await? {
        return Ok(0);
    }
    let all = attendees(conn, user.company_id, event_id, row.organizer_id).await?;
    let to: Vec<Recipient> = match to {
        Some(list) => list,
        None => all
            .iter()
            .filter(|(_, wants)| *wants)
            .map(|(r, _)| r.clone())
            .collect(),
    };
    if to.is_empty() {
        return Ok(0);
    }
    let sender = mail::system_sender(conn, user.company_id).await?;
    let organizer_email: String = match sender {
        Some(s) => s,
        None => {
            sqlx::query_scalar("SELECT email FROM core.users WHERE id = $1")
                .bind(row.organizer_id)
                .fetch_one(&mut *conn)
                .await?
        }
    };
    let organizer = Party {
        name: row.organizer_name.clone(),
        email: organizer_email,
    };
    let excs = exceptions_of(conn, &[event_id]).await?;
    let (method, kind) = match what {
        Send::Request { new: true } => (Method::Request, Kind::Invited),
        Send::Request { new: false } => (Method::Request, Kind::Changed),
        Send::Cancel { .. } => (Method::Cancel, Kind::Cancelled),
    };
    // A cancellation to people who are no longer invited names them; otherwise everybody invited.
    let listed: Vec<IcsAttendee> = match what {
        Send::Cancel { .. }
            if to
                .iter()
                .any(|r| !all.iter().any(|(a, _)| a.email == r.email)) =>
        {
            to.iter().map(Recipient::attendee).collect()
        }
        _ => all.iter().map(|(a, _)| a.attendee()).collect(),
    };
    let mut ev = ics_event(&row, &excs, Some(organizer), listed);
    let (mut text_start, mut text_end, mut repeats) =
        (row.starts_at, row.ends_at, row.rrule.is_some());
    if let Send::Cancel {
        occurrence: Some(o),
    } = what
    {
        let end = recur::end_of_occurrence(&row.timing(), o);
        ev.recurrence_id = Some(o);
        ev.starts_at = o;
        ev.ends_at = end;
        ev.cancelled = true;
        (text_start, text_end, repeats) = (o, end, false);
    }
    let file = ical::calendar(Some(method), None, &[ev], Utc::now());
    let method = match method {
        Method::Request => CalendarMethod::Request,
        Method::Cancel => CalendarMethod::Cancel,
    };
    let label = match row.link() {
        Some((k, id)) => k.label(conn, user.company_id, id).await?,
        None => None,
    };
    let mut sent = 0;
    for r in &to {
        let m = MeetingMail {
            title: &row.title,
            starts_at: text_start,
            ends_at: text_end,
            all_day: row.all_day,
            location: &row.location,
            online_url: &row.online_url,
            organizer: &row.organizer_name,
            // What the meeting is about is internal: only colleagues who may read the record
            // see it.
            record_label: match (&r.user, row.link()) {
                (Some(u), Some((k, _))) if u.can(k.read_permission()) => label.as_deref(),
                _ => None,
            },
            record_permission: None,
            repeats,
        };
        let (subject, body) = notify::render_text(
            kind,
            &r.language,
            r.tz.unwrap_or_else(|| row.tz()),
            &m,
            &row.organizer_name,
            Footer::Invite {
                colleague: r.colleague,
            },
        );
        mail::enqueue_invite(
            conn,
            user.company_id,
            &r.email,
            &subject,
            &body,
            method,
            &file,
        )
        .await?;
        sent += 1;
    }
    Ok(sent)
}

/// The people in `before` who are not in `after` (by address).
pub(crate) fn removed(before: &[Recipient], after: &[Recipient]) -> Vec<Recipient> {
    before
        .iter()
        .filter(|b| !after.iter().any(|a| a.email == b.email))
        .cloned()
        .collect()
}

/// The people in `after` who were not in `before` (by address).
pub(crate) fn added(before: &[Recipient], after: &[Recipient]) -> Vec<Recipient> {
    removed(after, before)
}
