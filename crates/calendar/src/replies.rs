//! Answers to invitations that come back by e-mail (ADR 0126): the helpdesk's ingest finds a
//! `text/calendar` part with `METHOD:REPLY` and hands it here instead of making a ticket.
//!
//! The answer is matched on the meeting's UID in the company and the attendee's address (the
//! ATTENDEE of the answer, else the sender). The sender must be that attendee: one of the
//! contact's addresses, the free address, or the colleague's. An answer to one occurrence only,
//! to a cancelled meeting, or to an older version of the meeting (a lower SEQUENCE: the time
//! changed since and the answers started over) changes nothing, and so does one written before
//! the answer on record (DTSTAMP): answers may arrive out of order or twice. An unknown UID is
//! only logged.

use std::sync::Arc;

use chrono::{DateTime, Utc};
use sqlx::{FromRow, PgConnection};
use tradocraft_core::audit;
use tradocraft_helpdesk::ingest::{
    CalendarReplyFuture, CalendarReplyHandler, CalendarReplyOutcome,
};
use uuid::Uuid;

use crate::ical;
use crate::link::MeetingRecordKind;
use crate::model::{AttendeeResponse, EventStatus};

struct Replies;

impl CalendarReplyHandler for Replies {
    fn apply<'a>(
        &'a self,
        conn: &'a mut PgConnection,
        company_id: Uuid,
        from: &'a str,
        ics: &'a str,
    ) -> CalendarReplyFuture<'a> {
        Box::pin(apply(conn, company_id, from, ics))
    }
}

/// Registers the handler with the helpdesk's ingest. Call once at start-up (the API and the
/// worker do).
pub fn install_reply_handler() {
    tradocraft_helpdesk::ingest::set_calendar_reply_handler(Arc::new(Replies));
}

#[derive(FromRow)]
pub(crate) struct EventHit {
    pub id: Uuid,
    sequence: i32,
    status: String,
    pub title: String,
    record_kind: Option<String>,
    record_id: Option<Uuid>,
    visibility: String,
}

/// The meeting, locked: an edit by the organizer (which may start the answers over) and an
/// answer happen one after the other.
pub(crate) const EVENT_HIT_SELECT: &str =
    "SELECT id, sequence, status, title, record_kind, record_id, visibility
     FROM calendar.events";

#[derive(FromRow)]
struct AttendeeHit {
    id: Uuid,
    name: String,
    /// The sender is an address of this attendee.
    from_matches: bool,
    responded_at: Option<DateTime<Utc>>,
    reply_stamp: Option<DateTime<Utc>>,
}

fn ignored(why: &str) -> anyhow::Result<CalendarReplyOutcome> {
    Ok(CalendarReplyOutcome::Ignored(why.to_string()))
}

/// Records the answer in `ics` from `from` (lower case) in the company.
pub async fn apply(
    conn: &mut PgConnection,
    company_id: Uuid,
    from: &str,
    ics: &str,
) -> anyhow::Result<CalendarReplyOutcome> {
    let Some(reply) = ical::parse_reply(ics) else {
        tracing::info!("calendar answer could not be read");
        return ignored("not a readable answer");
    };
    let event: Option<EventHit> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{EVENT_HIT_SELECT} WHERE company_id = $1 AND uid = $2 FOR UPDATE"
    )))
    .bind(company_id)
    .bind(&reply.uid)
    .fetch_optional(&mut *conn)
    .await?;
    let Some(event) = event else {
        tracing::info!(uid = %reply.uid, "answer to an unknown meeting ignored");
        return Ok(CalendarReplyOutcome::UnknownMeeting);
    };
    if event.status == EventStatus::Cancelled.as_str() {
        return ignored("the meeting is cancelled");
    }
    if reply.recurrence_id {
        // Answers are kept per series (ADR 0124); one for a single occurrence would be wrong
        // for the others.
        tracing::info!(event = %event.id, "answer to one occurrence ignored");
        return ignored("answers to one occurrence are not kept");
    }
    // A reply without SEQUENCE answers version 0 (RFC 5545 3.8.7.4).
    if reply.sequence.unwrap_or(0) < event.sequence {
        tracing::info!(event = %event.id, "answer to an older version of the meeting ignored");
        return ignored("the answer is about an older version of the meeting");
    }
    let response = match reply.response {
        Some(r) if r != AttendeeResponse::NeedsAction => r,
        _ => return ignored("no answer in the reply"),
    };
    let address = reply
        .attendee
        .clone()
        .unwrap_or_else(|| from.trim().to_lowercase());
    let from = from.trim().to_lowercase();
    let hit: Option<AttendeeHit> = sqlx::query_as(
        "SELECT a.id,
                coalesce(u.display_name, nullif(btrim(c.first_name || ' ' || c.last_name), ''),
                         a.email, '') AS name,
                coalesce(a.email = $4 OR lower(u.email) = $4
                         OR EXISTS (SELECT 1 FROM crm.contact_emails f
                                    WHERE f.contact_id = a.contact_id AND f.email = $4),
                         false) AS from_matches,
                a.responded_at, a.reply_stamp
         FROM calendar.attendees a
         JOIN calendar.events e ON e.id = a.event_id
         LEFT JOIN core.users u ON u.id = a.user_id
         LEFT JOIN crm.contacts c ON c.id = a.contact_id
         WHERE a.event_id = $1 AND e.company_id = $2
           AND a.user_id IS DISTINCT FROM e.organizer_id
           AND (a.email = $3 OR lower(u.email) = $3
                OR EXISTS (SELECT 1 FROM crm.contact_emails m
                           WHERE m.contact_id = a.contact_id AND m.email = $3))
         ORDER BY a.created_at, a.id
         LIMIT 1",
    )
    .bind(event.id)
    .bind(company_id)
    .bind(&address)
    .bind(&from)
    .fetch_optional(&mut *conn)
    .await?;
    let Some(attendee) = hit else {
        tracing::info!(event = %event.id, "answer from someone who is not invited ignored");
        return ignored("the sender is not invited");
    };
    if !attendee.from_matches {
        tracing::warn!(event = %event.id, "answer for an attendee sent from another address ignored");
        return ignored("the answer was sent from another address than the attendee's");
    }
    // Answers can arrive out of order, or the same mail twice: only one written after the
    // answer on record counts (one without DTSTAMP only when there is none yet). The DTSTAMP
    // as written is kept as well: one ahead of the clock is recorded as now, and the same mail
    // imported again later must not count a second time.
    if let (Some(raw), Some(seen)) = (reply.stamp, attendee.reply_stamp)
        && raw <= seen
    {
        tracing::info!(event = %event.id, "answer already recorded ignored");
        return ignored("a more recent answer is already recorded");
    }
    let stamp = reply.stamp.map(|s| s.min(Utc::now()));
    if let Some(before) = attendee.responded_at
        && stamp.is_none_or(|s| s <= before)
    {
        tracing::info!(event = %event.id, "answer older than the one on record ignored");
        return ignored("a more recent answer is already recorded");
    }
    record(
        conn,
        company_id,
        &event,
        attendee.id,
        &attendee.name,
        response,
        stamp,
        reply.stamp,
        "email",
    )
    .await?;
    Ok(CalendarReplyOutcome::Recorded)
}

/// An answer a calendar provider collected (ADR 0128, 0130), for the attendee with that address:
/// recorded when it is newer than the answer on record (`stamp`, capped at now). The same answer
/// given again later moves its time on without a new message, so an older answer by mail that
/// arrives late does not count as newer. Returns whether a new answer was recorded.
pub(crate) async fn record_provider_answer(
    conn: &mut PgConnection,
    company_id: Uuid,
    event: &EventHit,
    email: &str,
    response: AttendeeResponse,
    stamp: Option<DateTime<Utc>>,
    by: &str,
) -> anyhow::Result<bool> {
    if response == AttendeeResponse::NeedsAction {
        return Ok(false);
    }
    let hit: Option<(Uuid, String, String, Option<DateTime<Utc>>)> = sqlx::query_as(
        "SELECT a.id,
                coalesce(u.display_name, nullif(btrim(c.first_name || ' ' || c.last_name), ''),
                         a.email, '') AS name,
                a.response, a.responded_at
         FROM calendar.attendees a
         JOIN calendar.events e ON e.id = a.event_id
         LEFT JOIN core.users u ON u.id = a.user_id
         LEFT JOIN crm.contacts c ON c.id = a.contact_id
         WHERE a.event_id = $1 AND e.company_id = $2
           AND a.user_id IS DISTINCT FROM e.organizer_id
           AND (a.email = $3 OR lower(u.email) = $3
                OR EXISTS (SELECT 1 FROM crm.contact_emails m
                           WHERE m.contact_id = a.contact_id AND m.email = $3))
         ORDER BY a.created_at, a.id
         LIMIT 1",
    )
    .bind(event.id)
    .bind(company_id)
    .bind(email)
    .fetch_optional(&mut *conn)
    .await?;
    let Some((attendee, name, current, responded_at)) = hit else {
        return Ok(false);
    };
    let stamp = stamp.map(|t| t.min(Utc::now()));
    let newer = match (responded_at, stamp) {
        (None, _) => true,
        (Some(before), Some(s)) => s > before,
        (Some(_), None) => false,
    };
    if !newer {
        return Ok(false);
    }
    if current == response.as_str() {
        if let Some(s) = stamp {
            sqlx::query(
                "UPDATE calendar.attendees SET responded_at = $2
                 WHERE id = $1 AND event_id IN (SELECT id FROM calendar.events
                                                 WHERE id = $3 AND company_id = $4)",
            )
            .bind(attendee)
            .bind(s)
            .bind(event.id)
            .bind(company_id)
            .execute(&mut *conn)
            .await?;
        }
        return Ok(false);
    }
    record(
        conn, company_id, event, attendee, &name, response, stamp, None, by,
    )
    .await?;
    Ok(true)
}

/// Writes an attendee's answer, with its audit entry and the message on the linked record.
/// `stamp` is when it was given (now when unknown); `mail_stamp` the DTSTAMP of an answer by
/// mail as written (kept, so the same mail does not count twice); `by` says how it came in.
#[allow(clippy::too_many_arguments)]
pub(crate) async fn record(
    conn: &mut PgConnection,
    company_id: Uuid,
    event: &EventHit,
    attendee_id: Uuid,
    attendee_name: &str,
    response: AttendeeResponse,
    stamp: Option<DateTime<Utc>>,
    mail_stamp: Option<DateTime<Utc>>,
    by: &str,
) -> anyhow::Result<()> {
    sqlx::query(
        "UPDATE calendar.attendees SET response = $2, responded_at = coalesce($3, now()),
                reply_stamp = coalesce($4, reply_stamp)
         WHERE id = $1",
    )
    .bind(attendee_id)
    .bind(response.as_str())
    .bind(stamp)
    .bind(mail_stamp)
    .execute(&mut *conn)
    .await?;
    audit::record_system(
        conn,
        company_id,
        "calendar_event",
        event.id,
        "responded",
        serde_json::json!({
            "response": response.as_str(), "attendee": attendee_id, "by": by,
        }),
    )
    .await?;
    // A private meeting leaves no trace in the record's chatter (ADR 0124).
    let link = event
        .record_kind
        .as_deref()
        .filter(|_| event.visibility != "private")
        .and_then(MeetingRecordKind::parse)
        .zip(event.record_id);
    if let Some((kind, id)) = link
        && let Some(ck) = kind.chatter()
    {
        tradocraft_chatter::log(
            conn,
            company_id,
            None,
            ck,
            id,
            "meeting_answered",
            serde_json::json!(attendee_name),
            serde_json::json!(response.as_str()),
            &event.title,
        )
        .await?;
    }
    Ok(())
}
