//! Changes the organizer makes to a synced meeting in their own calendar (Outlook or Google),
//! read back into TradoCraft (ADR 0138).
//!
//! What a calendar holds is compared, field by field, with what was last seen there: what the
//! worker wrote, or what it read the time before. Only a field that changed there is taken, so a
//! calendar that shows a text a little differently from how it was written does not undo a
//! change, and a field changed in TradoCraft since is not overwritten by an old value. The worker
//! reads only once TradoCraft's latest version is written, and takes a change only if the meeting
//! did not change meanwhile: a change made in TradoCraft wins.
//!
//! Taken: the title, the text, the place and, for a meeting on its own that is not all-day, its
//! times. A meeting deleted there is cancelled. Not taken: the times or the repetition of a
//! series, an occurrence changed on its own, attendees, all-day meetings' days.

use chrono::{DateTime, Timelike, Utc};
use serde::{Deserialize, Serialize};
use sqlx::{PgConnection, PgPool};
use tradocraft_core::{audit, time_zone, AppError, CurrentUser, Permission};
use uuid::Uuid;

use crate::events::{MAX_DESCRIPTION, MAX_LOCATION, MAX_TITLE};
use crate::model::{EventRow, MeetingVisibility, EVENT_SELECT};
use crate::notify::{self, Kind, MeetingMail};
use crate::tz;

/// A meeting as a calendar shows it, in the calendar's own terms: the text has the online link
/// at its end, and the place is the link when there is no place.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Seen {
    pub title: String,
    pub body: String,
    pub location: String,
    /// The times of a meeting on its own that is not all-day; absent otherwise.
    #[serde(default)]
    pub starts_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub ends_at: Option<DateTime<Utc>>,
}

/// A text as compared: line ends and the blanks at their end do not count.
pub fn norm(s: &str) -> String {
    s.replace("\r\n", "\n")
        .replace('\r', "\n")
        .lines()
        .map(str::trim_end)
        .collect::<Vec<_>>()
        .join("\n")
        .trim()
        .to_string()
}

/// The text of a meeting with its online link, as both calendars are given it.
pub fn body_with_link(description: &str, online_url: &str) -> String {
    let mut text = description.to_string();
    if !online_url.is_empty() {
        if !text.is_empty() {
            text.push_str("\n\n");
        }
        text.push_str(online_url);
    }
    text
}

/// The place as both calendars are given it: the online link when there is no place.
pub fn place_or_link<'a>(location: &'a str, online_url: &'a str) -> &'a str {
    if location.is_empty() {
        online_url
    } else {
        location
    }
}

impl Seen {
    /// Built from what a calendar shows; the times only when the meeting there is not all-day.
    pub fn read(
        title: &str,
        body: &str,
        location: &str,
        times: Option<(DateTime<Utc>, DateTime<Utc>)>,
    ) -> Seen {
        Seen {
            title: norm(title),
            body: norm(body),
            location: norm(location),
            starts_at: times.map(|t| t.0),
            ends_at: times.map(|t| t.1),
        }
    }

    /// What the worker writes for the meeting.
    pub(crate) fn written(row: &EventRow) -> Seen {
        // Whole seconds, as both calendars are given them.
        let whole = |t: DateTime<Utc>| t.with_nanosecond(0).unwrap_or(t);
        let times = (row.rrule.is_none() && !row.all_day)
            .then_some((whole(row.starts_at), whole(row.ends_at)));
        Seen::read(
            &row.title,
            &body_with_link(&row.description, &row.online_url),
            place_or_link(&row.location, &row.online_url),
            times,
        )
    }
}

fn cap(s: &str, max: usize) -> String {
    s.chars().take(max).collect()
}

/// The fields of the meeting that changed in the calendar since `before`, in TradoCraft's
/// terms. Each is `None` when it did not change there or cannot be taken.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Changes {
    pub title: Option<String>,
    pub description: Option<String>,
    pub location: Option<String>,
    pub times: Option<(DateTime<Utc>, DateTime<Utc>)>,
}

impl Changes {
    pub(crate) fn between(row: &EventRow, before: &Seen, now: &Seen) -> Changes {
        let mut c = Changes::default();
        if now.title != before.title {
            let t = cap(now.title.trim(), MAX_TITLE);
            // A meeting has a title: one emptied there is not taken.
            if !t.is_empty() && t != row.title {
                c.title = Some(t);
            }
        }
        if now.body != before.body {
            // The online link was written at the end of the text; it stays the meeting's own.
            let link = norm(&row.online_url);
            let text = if link.is_empty() {
                now.body.as_str()
            } else {
                now.body
                    .strip_suffix(link.as_str())
                    .map(str::trim_end)
                    .unwrap_or(&now.body)
            };
            let d = cap(text, MAX_DESCRIPTION);
            if d != norm(&row.description) {
                c.description = Some(d);
            }
        }
        if now.location != before.location {
            let l = if !row.online_url.is_empty() && now.location == norm(&row.online_url) {
                String::new()
            } else {
                cap(&now.location, MAX_LOCATION)
            };
            if l != row.location {
                c.location = Some(l);
            }
        }
        // A meeting on its own, not all-day here nor there; the times as they were seen before
        // are known, so a change there is told from one here.
        if row.rrule.is_none()
            && !row.all_day
            && let (Some(bs), Some(be), Some(ns), Some(ne)) =
                (before.starts_at, before.ends_at, now.starts_at, now.ends_at)
            && (bs, be) != (ns, ne)
            && ne > ns
            && (ns, ne) != (row.starts_at, row.ends_at)
        {
            c.times = Some((ns, ne));
        }
        c
    }

    pub(crate) fn is_empty(&self) -> bool {
        *self == Changes::default()
    }
}

/// The organizer's zone, for the line on the linked record.
async fn organizer_zone(
    conn: &mut PgConnection,
    company_id: Uuid,
    organizer: Uuid,
) -> anyhow::Result<chrono_tz::Tz> {
    let own = time_zone::user_zone(conn, organizer).await?;
    let company = time_zone::company_zone(conn, company_id).await?;
    Ok(tz::effective(own.as_deref(), &company))
}

/// The colleagues invited, who get the plain notices (ADR 0124).
async fn colleagues(conn: &mut PgConnection, event_id: Uuid) -> anyhow::Result<Vec<Uuid>> {
    Ok(sqlx::query_scalar(
        "SELECT user_id FROM calendar.attendees WHERE event_id = $1 AND user_id IS NOT NULL",
    )
    .bind(event_id)
    .fetch_all(&mut *conn)
    .await?)
}

/// Tells the colleagues and the linked record, as a change made in TradoCraft would.
async fn tell(
    conn: &mut PgConnection,
    company_id: Uuid,
    row: &EventRow,
    kind: Kind,
    field: &str,
) -> anyhow::Result<()> {
    let link = row.link();
    let label = match link {
        Some((k, id)) => k.label(conn, company_id, id).await?,
        None => None,
    };
    let mail = MeetingMail {
        title: &row.title,
        starts_at: row.starts_at,
        ends_at: row.ends_at,
        all_day: row.all_day,
        location: &row.location,
        online_url: &row.online_url,
        organizer: &row.organizer_name,
        record_label: label.as_deref(),
        record_permission: link.map(|(k, _)| k.read_permission()),
        repeats: row.rrule.is_some(),
    };
    let to = colleagues(conn, row.id).await?;
    notify::send(
        conn,
        company_id,
        row.organizer_id,
        &row.organizer_name,
        kind,
        &mail,
        &to,
    )
    .await?;
    // A new time and a cancellation go on the linked record; a private meeting leaves no trace
    // there (ADR 0124).
    if !field.is_empty()
        && row.visibility != MeetingVisibility::Private.as_str()
        && let Some((k, id)) = link
        && let Some(ck) = k.chatter()
    {
        let zone = organizer_zone(conn, company_id, row.organizer_id).await?;
        let when = notify::when_text(&mail, zone);
        let (from, to) = if field == "meeting_cancelled" {
            (serde_json::json!(row.title), serde_json::Value::Null)
        } else {
            (serde_json::Value::Null, serde_json::json!(row.title))
        };
        tradocraft_chatter::log(
            conn,
            company_id,
            Some(row.organizer_id),
            ck,
            id,
            field,
            from,
            to,
            &when,
        )
        .await?;
    }
    Ok(())
}

async fn load(conn: &mut PgConnection, company_id: Uuid, id: Uuid) -> anyhow::Result<EventRow> {
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{EVENT_SELECT} WHERE e.id = $1 AND e.company_id = $2"
    )))
    .bind(id)
    .bind(company_id)
    .fetch_one(&mut *conn)
    .await?)
}

/// What [`apply`] did.
#[derive(Debug, Default)]
pub(crate) struct Applied {
    /// The meeting's new version, when a change was taken.
    pub version: Option<DateTime<Utc>>,
    /// Why the new time was not taken (a booked room or resource is taken then): the meeting
    /// keeps its time, which is written back over the calendar's.
    pub refused: Option<String>,
    /// Whether the rooms and resources could not be checked completely for the new time: it is
    /// not taken now, and stays to be read again.
    pub unsure: bool,
}

/// What a read of a meeting in a calendar does.
#[derive(Debug, Default)]
pub(crate) struct Taken {
    pub applied: Applied,
    /// What is kept as seen there; `None` keeps what was kept.
    pub seen: Option<Seen>,
    /// Whether the answers read with it are left unrecorded: they are about a time the meeting
    /// does not have.
    pub hold_answers: bool,
}

/// Whether the organizer may still change the meeting in TradoCraft: their changes in their
/// calendar are taken only as long as they may (a deactivated member, or one without
/// `calendar.write`, may not).
pub(crate) async fn may_change(
    db: &PgPool,
    company_id: Uuid,
    organizer: Uuid,
) -> anyhow::Result<bool> {
    match CurrentUser::for_member(db, organizer, company_id).await {
        Ok(u) => Ok(u.can(Permission::CalendarWrite)),
        Err(AppError::Forbidden(_)) => Ok(false),
        Err(e) => Err(e.into()),
    }
}

/// Takes what the calendar shows now (`now`) into the meeting, against what was seen there
/// `before`. `private_there` tells a meeting made private in the calendar: the title, text and
/// place of one that is public here are then not taken, and stay to be taken once it is not.
pub(crate) async fn take(
    conn: &mut PgConnection,
    company_id: Uuid,
    row: &EventRow,
    before: Option<&Seen>,
    mut now: Seen,
    private_there: bool,
    by: &str,
) -> anyhow::Result<Taken> {
    // Seen for the first time (written before this was kept): from now on.
    let Some(b) = before else {
        return Ok(Taken {
            seen: Some(now),
            ..Taken::default()
        });
    };
    if private_there && row.visibility == MeetingVisibility::Public.as_str() {
        now.title = b.title.clone();
        now.body = b.body.clone();
        now.location = b.location.clone();
    }
    let c = Changes::between(row, b, &now);
    let applied = apply(conn, company_id, row, &c, by).await?;
    if applied.unsure {
        now.starts_at = b.starts_at;
        now.ends_at = b.ends_at;
    }
    let hold_answers = applied.refused.is_some() || applied.unsure;
    Ok(Taken {
        applied,
        seen: Some(now),
        hold_answers,
    })
}

/// Takes the changes into the meeting, whose row the caller holds locked.
pub(crate) async fn apply(
    conn: &mut PgConnection,
    company_id: Uuid,
    row: &EventRow,
    c: &Changes,
    by: &str,
) -> anyhow::Result<Applied> {
    let mut out = Applied::default();
    let mut c = Changes {
        title: c.title.clone(),
        description: c.description.clone(),
        location: c.location.clone(),
        times: c.times,
    };
    // A new time must leave the meeting's rooms and resources free, as for a change made here
    // (ADR 0137): tried on its own first, and kept only if they are.
    if let Some((s, e)) = c.times {
        sqlx::query("SAVEPOINT readback_times")
            .execute(&mut *conn)
            .await?;
        sqlx::query(
            "UPDATE calendar.events SET starts_at = $3, ends_at = $4
             WHERE id = $1 AND company_id = $2",
        )
        .bind(row.id)
        .bind(company_id)
        .bind(s)
        .bind(e)
        .execute(&mut *conn)
        .await?;
        match crate::resources::check_free(conn, company_id, row.id).await {
            Ok(()) => {
                sqlx::query("RELEASE SAVEPOINT readback_times")
                    .execute(&mut *conn)
                    .await?;
            }
            // A room or resource taken then: TradoCraft's time stands.
            Err(AppError::ConflictCode(_, why)) => {
                sqlx::query("ROLLBACK TO SAVEPOINT readback_times")
                    .execute(&mut *conn)
                    .await?;
                let why = format!("the new time from the calendar was not taken: {why}");
                audit::record_system(
                    conn,
                    company_id,
                    "calendar_event",
                    row.id,
                    "change_refused",
                    serde_json::json!({ "by": by, "starts_at": s, "reason": why }),
                )
                .await?;
                out.refused = Some(why);
                c.times = None;
            }
            // Not checked completely: neither taken nor refused.
            Err(AppError::Validation(why)) => {
                sqlx::query("ROLLBACK TO SAVEPOINT readback_times")
                    .execute(&mut *conn)
                    .await?;
                tracing::warn!(event = %row.id, reason = %why, "a new time from the calendar could not be checked");
                out.unsure = true;
                c.times = None;
            }
            Err(e) => return Err(e.into()),
        }
    }
    if c.is_empty() {
        return Ok(out);
    }
    let (starts_at, ends_at) = c.times.unwrap_or((row.starts_at, row.ends_at));
    let moved = c.times.is_some();
    let location = c.location.clone().unwrap_or_else(|| row.location.clone());
    // Raised when the time or the place changes, as for a change made here.
    let bump = moved || location != row.location;
    let version: DateTime<Utc> = sqlx::query_scalar(
        "UPDATE calendar.events SET title = $3, description = $4, location = $5,
            starts_at = $6, ends_at = $7, sequence = sequence + $8,
            updated_at = greatest(clock_timestamp(), updated_at + interval '1 microsecond')
         WHERE id = $1 AND company_id = $2
         RETURNING updated_at",
    )
    .bind(row.id)
    .bind(company_id)
    .bind(c.title.as_deref().unwrap_or(&row.title))
    .bind(c.description.as_deref().unwrap_or(&row.description))
    .bind(&location)
    .bind(starts_at)
    .bind(ends_at)
    .bind(i32::from(bump))
    .fetch_one(&mut *conn)
    .await?;
    if moved {
        // A new time starts the answers over, here as in the calendar.
        sqlx::query(
            "UPDATE calendar.attendees SET response = 'needs_action', responded_at = NULL,
                reply_stamp = NULL
             WHERE event_id = $1 AND user_id IS DISTINCT FROM $2",
        )
        .bind(row.id)
        .bind(row.organizer_id)
        .execute(&mut *conn)
        .await?;
        sqlx::query(
            "UPDATE calendar.google_events SET answers_seen = '{}'::jsonb
             WHERE event_id = $1 AND company_id = $2",
        )
        .bind(row.id)
        .bind(company_id)
        .execute(&mut *conn)
        .await?;
    }
    let mut fields = Vec::new();
    for (name, changed) in [
        ("title", c.title.is_some()),
        ("description", c.description.is_some()),
        ("location", c.location.is_some()),
        ("times", moved),
    ] {
        if changed {
            fields.push(name);
        }
    }
    audit::record_system(
        conn,
        company_id,
        "calendar_event",
        row.id,
        "updated",
        serde_json::json!({
            "title": c.title.as_deref().unwrap_or(&row.title), "starts_at": starts_at,
            "scope": "all", "by": by, "fields": fields,
        }),
    )
    .await?;
    let now = load(conn, company_id, row.id).await?;
    // Colleagues hear of a new time, title or place, as for a change made here.
    if moved || c.title.is_some() || c.location.is_some() {
        let field = if moved { "meeting_rescheduled" } else { "" };
        tell(conn, company_id, &now, Kind::Changed, field).await?;
    }
    out.version = Some(version);
    Ok(out)
}

/// Cancels the meeting, deleted in the organizer's calendar; the caller holds its row locked.
/// Returns its new version, or `None` when it was cancelled already.
pub(crate) async fn cancel(
    conn: &mut PgConnection,
    company_id: Uuid,
    row: &EventRow,
    by: &str,
) -> anyhow::Result<Option<DateTime<Utc>>> {
    if row.is_cancelled() {
        return Ok(None);
    }
    let version: DateTime<Utc> = sqlx::query_scalar(
        "UPDATE calendar.events SET status = 'cancelled', sequence = sequence + 1,
            updated_at = greatest(clock_timestamp(), updated_at + interval '1 microsecond')
         WHERE id = $1 AND company_id = $2
         RETURNING updated_at",
    )
    .bind(row.id)
    .bind(company_id)
    .fetch_one(&mut *conn)
    .await?;
    audit::record_system(
        conn,
        company_id,
        "calendar_event",
        row.id,
        "cancelled",
        serde_json::json!({ "scope": "all", "occurrence": null, "by": by }),
    )
    .await?;
    tell(conn, company_id, row, Kind::Cancelled, "meeting_cancelled").await?;
    Ok(Some(version))
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    fn row() -> EventRow {
        EventRow {
            id: Uuid::nil(),
            uid: String::new(),
            sequence: 0,
            title: "Review".into(),
            description: "Agenda".into(),
            location: String::new(),
            online_url: "https://meet.example/abc".into(),
            starts_at: Utc.with_ymd_and_hms(2027, 4, 6, 8, 0, 0).unwrap(),
            ends_at: Utc.with_ymd_and_hms(2027, 4, 6, 9, 0, 0).unwrap(),
            all_day: false,
            time_zone: "Europe/Brussels".into(),
            rrule: None,
            organizer_id: Uuid::nil(),
            organizer_name: String::new(),
            visibility: "public".into(),
            status: "confirmed".into(),
            record_kind: None,
            record_id: None,
            client_id: None,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        }
    }

    #[test]
    fn what_was_written_reads_back_as_no_change() {
        let r = row();
        let w = Seen::written(&r);
        assert_eq!(w.body, "Agenda\n\nhttps://meet.example/abc");
        assert_eq!(w.location, "https://meet.example/abc");
        // Shown with other line ends and blanks: still the same.
        let shown = Seen::read(
            "Review ",
            "Agenda\r\n\r\nhttps://meet.example/abc\r\n",
            "https://meet.example/abc",
            Some((r.starts_at, r.ends_at)),
        );
        assert_eq!(shown, w);
        assert!(Changes::between(&r, &w, &shown).is_empty());
    }

    #[test]
    fn a_time_with_parts_of_a_second_reads_back_as_no_change() {
        let mut r = row();
        r.starts_at += chrono::Duration::milliseconds(500);
        let w = Seen::written(&r);
        let shown = Seen::read(
            &r.title,
            &w.body,
            &w.location,
            Some((
                Utc.with_ymd_and_hms(2027, 4, 6, 8, 0, 0).unwrap(),
                r.ends_at,
            )),
        );
        assert!(Changes::between(&r, &w, &shown).is_empty());
    }

    #[test]
    fn only_the_fields_changed_there_are_taken() {
        let r = row();
        let before = Seen::written(&r);
        let start = Utc.with_ymd_and_hms(2027, 4, 7, 12, 0, 0).unwrap();
        let end = Utc.with_ymd_and_hms(2027, 4, 7, 13, 0, 0).unwrap();
        let now = Seen::read(
            "Review",
            "New agenda\n\nhttps://meet.example/abc",
            "Room 2",
            Some((start, end)),
        );
        let c = Changes::between(&r, &before, &now);
        assert_eq!(c.title, None);
        assert_eq!(c.description.as_deref(), Some("New agenda"));
        assert_eq!(c.location.as_deref(), Some("Room 2"));
        assert_eq!(c.times, Some((start, end)));
    }

    #[test]
    fn a_field_changed_here_since_is_not_undone() {
        // Changed in TradoCraft to "Kick-off" and written; the calendar still shows what it
        // showed: nothing is taken.
        let mut r = row();
        let before = Seen::written(&r);
        r.title = "Kick-off".into();
        assert!(Changes::between(&r, &before, &before.clone()).is_empty());
    }

    #[test]
    fn an_emptied_title_and_series_times_are_not_taken() {
        let mut r = row();
        r.rrule = Some("FREQ=WEEKLY".into());
        let before = Seen::written(&r);
        assert_eq!(before.starts_at, None);
        let start = Utc.with_ymd_and_hms(2027, 4, 7, 12, 0, 0).unwrap();
        let now = Seen::read(
            "",
            &before.body,
            &before.location,
            Some((start, start + chrono::Duration::hours(1))),
        );
        assert!(Changes::between(&r, &before, &now).is_empty());
    }

    #[test]
    fn the_link_alone_as_place_leaves_the_place_empty() {
        let mut r = row();
        r.location = "Room 1".into();
        let before = Seen::written(&r);
        let now = Seen {
            location: "https://meet.example/abc".into(),
            ..before.clone()
        };
        let c = Changes::between(&r, &before, &now);
        assert_eq!(c.location.as_deref(), Some(""));
    }
}
