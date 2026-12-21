//! A meeting as the Google Calendar API writes it (ADR 0130): the event with its RRULE, and the
//! changes of one occurrence. Pure, so it is tested without Google.
//!
//! Times are wall-clock times with the meeting's IANA zone, so a series keeps its local time
//! across daylight-saving changes; an all-day meeting has dates (the end one day after the last).

use chrono::{DateTime, Utc};
use chrono_tz::Tz;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::model::{AttendeeResponse, AttendeeRole};

/// An attendee as Google lists it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GoogleAttendee {
    pub email: String,
    pub name: String,
    pub role: AttendeeRole,
}

/// What is written for a meeting (the series for a repeating one).
#[derive(Debug, Clone)]
pub struct Meeting<'a> {
    pub id: &'a str,
    pub title: &'a str,
    pub description: &'a str,
    pub location: &'a str,
    pub online_url: &'a str,
    pub starts_at: DateTime<Utc>,
    pub ends_at: DateTime<Utc>,
    pub all_day: bool,
    pub tz: Tz,
    pub rrule: Option<&'a str>,
    pub private: bool,
    pub attendees: &'a [GoogleAttendee],
}

/// A changed occurrence of a series.
#[derive(Debug, Clone)]
pub struct OccurrenceChange<'a> {
    pub starts_at: DateTime<Utc>,
    pub ends_at: DateTime<Utc>,
    pub title: &'a str,
    pub description: &'a str,
    pub location: &'a str,
    pub online_url: &'a str,
}

/// The event id of the `n`-th create of a meeting: its id in hex (Google takes the letters a to v
/// and digits), then `v<n>` from the second create on.
pub fn event_id(id: Uuid, n: i32) -> String {
    let hex = id.simple().to_string();
    if n <= 1 {
        hex
    } else {
        format!("{hex}v{n}")
    }
}

/// A time as Google takes it: the wall-clock time with its offset (so the hour that comes twice
/// when the clocks go back is told apart), and the zone the series repeats in.
fn when(tz: Tz, t: DateTime<Utc>, all_day: bool) -> Value {
    let l = t.with_timezone(&tz);
    if all_day {
        json!({ "date": l.date_naive().format("%Y-%m-%d").to_string() })
    } else {
        json!({
            "dateTime": l.format("%Y-%m-%dT%H:%M:%S%:z").to_string(),
            "timeZone": tz.name(),
        })
    }
}

/// The text of the meeting, with the online link.
fn description(description: &str, online_url: &str) -> String {
    let mut text = description.to_string();
    if !online_url.is_empty() {
        if !text.is_empty() {
            text.push_str("\n\n");
        }
        text.push_str(online_url);
    }
    text
}

fn location<'a>(location: &'a str, online_url: &'a str) -> &'a str {
    if location.is_empty() {
        online_url
    } else {
        location
    }
}

/// The event to create or to update. `status: confirmed` brings back a meeting deleted in Google
/// (Google keeps it as cancelled).
pub fn event(m: &Meeting<'_>) -> Value {
    let recurrence = m.rrule.map(|rule| {
        vec![format!(
            "RRULE:{}",
            crate::ical::rule_for_file(rule, m.all_day, m.tz)
        )]
    });
    json!({
        "id": m.id,
        "status": "confirmed",
        "summary": m.title,
        "description": description(m.description, m.online_url),
        "location": location(m.location, m.online_url),
        "start": when(m.tz, m.starts_at, m.all_day),
        "end": when(m.tz, m.ends_at, m.all_day),
        "recurrence": recurrence,
        "visibility": if m.private { "private" } else { "default" },
        "transparency": "opaque",
        "guestsCanModify": false,
        "attendees": m.attendees.iter().map(|a| json!({
            "email": a.email,
            "displayName": a.name,
            "optional": a.role == AttendeeRole::Optional,
        })).collect::<Vec<_>>(),
    })
}

/// The event without its id: what a change writes.
pub fn changes(event: &Value) -> Value {
    let mut v = event.clone();
    if let Some(o) = v.as_object_mut() {
        o.remove("id");
    }
    v
}

/// The changes of one occurrence of a series.
pub fn occurrence(c: &OccurrenceChange<'_>, tz: Tz, all_day: bool) -> Value {
    json!({
        "status": "confirmed",
        "summary": c.title,
        "description": description(c.description, c.online_url),
        "location": location(c.location, c.online_url),
        "start": when(tz, c.starts_at, all_day),
        "end": when(tz, c.ends_at, all_day),
    })
}

/// The part of an event whose change makes Google rebuild the occurrences of a series.
pub fn shape(event: &Value) -> Value {
    json!({
        "start": event["start"],
        "end": event["end"],
        "recurrence": event["recurrence"],
    })
}

/// A short stable fingerprint of a JSON value.
pub fn fingerprint(v: &Value) -> String {
    let digest = Sha256::digest(v.to_string().as_bytes());
    digest.iter().take(16).map(|b| format!("{b:02x}")).collect()
}

/// Google's answer, as the calendar keeps answers.
pub fn response(google: &str) -> Option<AttendeeResponse> {
    match google {
        "accepted" => Some(AttendeeResponse::Accepted),
        "declined" => Some(AttendeeResponse::Declined),
        "tentative" => Some(AttendeeResponse::Tentative),
        "needsAction" => Some(AttendeeResponse::NeedsAction),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;
    #[test]
    fn the_hour_that_comes_twice_keeps_its_offset() {
        let tz: Tz = "Europe/Brussels".parse().unwrap();
        let first = Utc.with_ymd_and_hms(2027, 10, 31, 0, 30, 0).unwrap();
        let second = Utc.with_ymd_and_hms(2027, 10, 31, 1, 30, 0).unwrap();
        assert_eq!(
            when(tz, first, false)["dateTime"],
            "2027-10-31T02:30:00+02:00"
        );
        assert_eq!(
            when(tz, second, false)["dateTime"],
            "2027-10-31T02:30:00+01:00"
        );
        assert_eq!(when(tz, second, true), json!({"date": "2027-10-31"}));
    }

    fn meeting<'a>(attendees: &'a [GoogleAttendee]) -> Meeting<'a> {
        Meeting {
            id: "0a1b",
            title: "Review",
            description: "Agenda",
            location: "",
            online_url: "https://meet.example/abc",
            starts_at: Utc.with_ymd_and_hms(2027, 4, 6, 8, 0, 0).unwrap(),
            ends_at: Utc.with_ymd_and_hms(2027, 4, 6, 9, 0, 0).unwrap(),
            all_day: false,
            tz: chrono_tz::Europe::Brussels,
            rrule: None,
            private: false,
            attendees,
        }
    }

    #[test]
    fn ids_use_only_what_google_allows() {
        let id = Uuid::parse_str("6f9619ff-8b86-d011-b42d-00c04fc964ff").unwrap();
        assert_eq!(event_id(id, 1), "6f9619ff8b86d011b42d00c04fc964ff");
        assert_eq!(event_id(id, 0), event_id(id, 1));
        assert_eq!(event_id(id, 3), "6f9619ff8b86d011b42d00c04fc964ffv3");
        assert!(event_id(id, 12)
            .chars()
            .all(|c| c.is_ascii_digit() || ('a'..='v').contains(&c)));
    }

    #[test]
    fn a_meeting_is_written_in_its_zone_with_its_attendees() {
        let people = [GoogleAttendee {
            email: "jan@example.com".into(),
            name: "Jan".into(),
            role: AttendeeRole::Optional,
        }];
        let v = event(&meeting(&people));
        assert_eq!(
            v["start"],
            json!({"dateTime": "2027-04-06T10:00:00+02:00", "timeZone": "Europe/Brussels"})
        );
        assert_eq!(v["status"], "confirmed");
        assert_eq!(v["location"], "https://meet.example/abc");
        assert_eq!(v["description"], "Agenda\n\nhttps://meet.example/abc");
        assert_eq!(v["recurrence"], Value::Null);
        assert_eq!(
            v["attendees"],
            json!([{"email": "jan@example.com", "displayName": "Jan", "optional": true}])
        );
        assert!(changes(&v).get("id").is_none());
    }

    #[test]
    fn a_series_keeps_its_rule_with_until_in_utc() {
        let mut m = meeting(&[]);
        m.rrule = Some("FREQ=MONTHLY;BYMONTHDAY=31;UNTIL=20271231T100000");
        assert_eq!(
            event(&m)["recurrence"],
            json!(["RRULE:FREQ=MONTHLY;BYMONTHDAY=31;UNTIL=20271231T090000Z"])
        );
        m.all_day = true;
        m.ends_at = Utc.with_ymd_and_hms(2027, 4, 7, 22, 0, 0).unwrap();
        let v = event(&m);
        assert_eq!(v["start"], json!({"date": "2027-04-06"}));
        assert_eq!(v["end"], json!({"date": "2027-04-08"}));
        assert_eq!(
            v["recurrence"],
            json!(["RRULE:FREQ=MONTHLY;BYMONTHDAY=31;UNTIL=20271231"])
        );
    }

    #[test]
    fn answers_are_read_as_the_calendar_keeps_them() {
        assert_eq!(response("tentative"), Some(AttendeeResponse::Tentative));
        assert_eq!(response("needsAction"), Some(AttendeeResponse::NeedsAction));
        assert_eq!(response("maybe"), None);
    }
}
