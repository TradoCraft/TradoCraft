//! A meeting as Microsoft Graph writes it (ADR 0128): the event, its repetition as a
//! `patternedRecurrence`, and the changes of one occurrence. Pure, so it is tested without Graph.
//!
//! Times are written as wall-clock times in the meeting's IANA zone, which Exchange accepts in
//! `dateTimeTimeZone`, so a series keeps its local time across daylight-saving changes.
//!
//! Exchange repeats in fewer ways than RRULE. A rule it cannot hold exactly is refused here
//! ([`recurrence`] returns an error), and such a meeting is not synced at all: its invitations go
//! out as iCalendar mail instead (`invites`).

use chrono::{DateTime, Datelike, NaiveDate, NaiveDateTime, NaiveTime, Utc, Weekday};
use chrono_tz::Tz;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

use crate::model::{AttendeeResponse, AttendeeRole};

/// An attendee as Graph lists it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GraphAttendee {
    pub email: String,
    pub name: String,
    pub role: AttendeeRole,
}

/// What is written for a meeting (the series for a repeating one).
#[derive(Debug, Clone)]
pub struct Meeting<'a> {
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
    pub attendees: &'a [GraphAttendee],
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

fn local(tz: Tz, t: DateTime<Utc>) -> NaiveDateTime {
    t.with_timezone(&tz).naive_local()
}

fn date_time(tz: Tz, t: DateTime<Utc>, all_day: bool) -> Value {
    let l = local(tz, t);
    let l = if all_day {
        l.date().and_time(NaiveTime::MIN)
    } else {
        l
    };
    json!({
        "dateTime": l.format("%Y-%m-%dT%H:%M:%S").to_string(),
        "timeZone": tz.name(),
    })
}

/// The text of the meeting, with the online link (Graph's own online meeting is Teams only).
fn body(description: &str, online_url: &str) -> Value {
    let mut text = description.to_string();
    if !online_url.is_empty() {
        if !text.is_empty() {
            text.push_str("\n\n");
        }
        text.push_str(online_url);
    }
    json!({ "contentType": "text", "content": text })
}

fn location(location: &str, online_url: &str) -> Value {
    let name = if location.is_empty() {
        online_url
    } else {
        location
    };
    json!({ "displayName": name })
}

/// The event to create or to update. Errors when the repetition cannot be written exactly.
pub fn event(m: &Meeting<'_>) -> Result<Value, String> {
    let mut v = json!({
        "subject": m.title,
        "body": body(m.description, m.online_url),
        "start": date_time(m.tz, m.starts_at, m.all_day),
        "end": date_time(m.tz, m.ends_at, m.all_day),
        "isAllDay": m.all_day,
        "location": location(m.location, m.online_url),
        "sensitivity": if m.private { "private" } else { "normal" },
        "showAs": "busy",
        "responseRequested": true,
        "attendees": m.attendees.iter().map(|a| json!({
            "emailAddress": { "address": a.email, "name": a.name },
            "type": match a.role {
                AttendeeRole::Required => "required",
                AttendeeRole::Optional => "optional",
            },
        })).collect::<Vec<_>>(),
        "recurrence": Value::Null,
    });
    if let Some(rule) = m.rrule {
        v["recurrence"] = recurrence(rule, m.starts_at, m.all_day, m.tz)?;
    }
    Ok(v)
}

/// The changes of one occurrence of a series.
pub fn occurrence(c: &OccurrenceChange<'_>, tz: Tz, all_day: bool) -> Value {
    json!({
        "subject": c.title,
        "body": body(c.description, c.online_url),
        "start": date_time(tz, c.starts_at, all_day),
        "end": date_time(tz, c.ends_at, all_day),
        "location": location(c.location, c.online_url),
    })
}

/// The part of an event whose change makes Exchange rebuild the occurrences of a series.
pub fn shape(event: &Value) -> Value {
    json!({
        "start": event["start"],
        "end": event["end"],
        "isAllDay": event["isAllDay"],
        "recurrence": event["recurrence"],
    })
}

/// A short stable fingerprint of a JSON value.
pub fn fingerprint(v: &Value) -> String {
    let digest = Sha256::digest(v.to_string().as_bytes());
    digest.iter().take(16).map(|b| format!("{b:02x}")).collect()
}

/// Graph's answer, as the calendar keeps answers. `None` for the organizer's own entry.
pub fn response(graph: &str) -> Option<AttendeeResponse> {
    match graph {
        "accepted" => Some(AttendeeResponse::Accepted),
        "declined" => Some(AttendeeResponse::Declined),
        "tentativelyAccepted" => Some(AttendeeResponse::Tentative),
        "none" | "notResponded" => Some(AttendeeResponse::NeedsAction),
        _ => None,
    }
}

fn weekday(code: &str) -> Option<Weekday> {
    Some(match code {
        "MO" => Weekday::Mon,
        "TU" => Weekday::Tue,
        "WE" => Weekday::Wed,
        "TH" => Weekday::Thu,
        "FR" => Weekday::Fri,
        "SA" => Weekday::Sat,
        "SU" => Weekday::Sun,
        _ => return None,
    })
}

fn day_name(d: Weekday) -> &'static str {
    match d {
        Weekday::Mon => "monday",
        Weekday::Tue => "tuesday",
        Weekday::Wed => "wednesday",
        Weekday::Thu => "thursday",
        Weekday::Fri => "friday",
        Weekday::Sat => "saturday",
        Weekday::Sun => "sunday",
    }
}

fn index_name(n: i32) -> Option<&'static str> {
    Some(match n {
        1 => "first",
        2 => "second",
        3 => "third",
        4 => "fourth",
        -1 => "last",
        _ => return None,
    })
}

/// A BYDAY entry: an optional ordinal and a day.
fn by_day(entry: &str) -> Option<(Option<i32>, Weekday)> {
    let split = entry.len().checked_sub(2)?;
    let (n, d) = (entry.get(..split)?, entry.get(split..)?);
    let day = weekday(d)?;
    if n.is_empty() {
        return Some((None, day));
    }
    let n: i32 = n.trim_start_matches('+').parse().ok()?;
    Some((Some(n), day))
}

fn single_int(v: &str) -> Option<i32> {
    if v.contains(',') {
        return None;
    }
    v.trim_start_matches('+').parse().ok()
}

/// The last date of a series that ends at `until`: the date of the last start that is not after
/// it, in the meeting's zone.
fn end_date(until: &str, start: NaiveDateTime, all_day: bool, tz: Tz) -> Result<NaiveDate, String> {
    let bad = || format!("UNTIL={until} is not a date or a time");
    if until.len() == 8 {
        return NaiveDate::parse_from_str(until, "%Y%m%d").map_err(|_| bad());
    }
    let instant = if let Some(utc) = until.strip_suffix('Z') {
        NaiveDateTime::parse_from_str(utc, "%Y%m%dT%H%M%S")
            .map_err(|_| bad())?
            .and_utc()
    } else {
        // A floating UNTIL is in the meeting's zone (RFC 5545 3.3.10).
        let l = NaiveDateTime::parse_from_str(until, "%Y%m%dT%H%M%S").map_err(|_| bad())?;
        return Ok(if l.time() < start.time() {
            l.date().pred_opt().ok_or_else(bad)?
        } else {
            l.date()
        });
    };
    let l = local(tz, instant);
    let start_time = if all_day {
        NaiveTime::MIN
    } else {
        start.time()
    };
    Ok(if l.time() < start_time {
        l.date().pred_opt().ok_or_else(bad)?
    } else {
        l.date()
    })
}

/// The RRULE (`FREQ=WEEKLY;BYDAY=MO`) of a series that starts at `starts_at` as Graph's
/// `patternedRecurrence`, when Exchange repeats exactly the same way.
pub fn recurrence(
    rule: &str,
    starts_at: DateTime<Utc>,
    all_day: bool,
    tz: Tz,
) -> Result<Value, String> {
    let start = local(tz, starts_at);
    let mut freq = None;
    let (mut interval, mut count, mut until) = (1i64, None, None);
    let (mut byday, mut bymonthday, mut bymonth, mut bysetpos) = (None, None, None, None);
    let mut wkst = Weekday::Mon;
    for part in rule.split(';').filter(|p| !p.is_empty()) {
        let (k, v) = part
            .split_once('=')
            .ok_or_else(|| format!("{part} is not a rule part"))?;
        match k {
            "FREQ" => freq = Some(v),
            "INTERVAL" => {
                interval = v
                    .parse()
                    .ok()
                    .filter(|n| (1..=99).contains(n))
                    .ok_or("the interval is not between 1 and 99")?
            }
            "COUNT" => {
                count = Some(
                    v.parse::<i64>()
                        .ok()
                        .filter(|n| (1..=999).contains(n))
                        .ok_or("the count is not between 1 and 999")?,
                )
            }
            "UNTIL" => until = Some(v),
            "BYDAY" => byday = Some(v),
            "BYMONTHDAY" => bymonthday = Some(v),
            "BYMONTH" => bymonth = Some(v),
            "BYSETPOS" => bysetpos = Some(v),
            "WKST" => wkst = weekday(v).ok_or("WKST is not a day")?,
            other => return Err(format!("Microsoft 365 cannot repeat by {other}")),
        }
    }
    let days = |v: &str| -> Result<Vec<(Option<i32>, Weekday)>, String> {
        v.split(',')
            .map(|d| by_day(d).ok_or_else(|| format!("BYDAY={v} is not a list of days")))
            .collect()
    };
    let plain = |list: &[(Option<i32>, Weekday)]| -> Option<Vec<&'static str>> {
        list.iter()
            .map(|(n, d)| n.is_none().then(|| day_name(*d)))
            .collect()
    };
    // A day of the month that every month has: Exchange moves 29-31 to the last day of a shorter
    // month, where RRULE skips that month.
    let month_day = |v: Option<&str>| -> Result<u32, String> {
        let d = match v {
            Some(v) => single_int(v).ok_or("only one day of the month can repeat")?,
            None => i32::try_from(start.day()).unwrap_or(0),
        };
        if (1..=28).contains(&d) {
            Ok(u32::try_from(d).unwrap_or(1))
        } else {
            Err("Microsoft 365 repeats a day of the month only up to the 28th".into())
        }
    };
    // One weekday at a place in the month (2TU, or TU with BYSETPOS=2).
    let relative = |byday: &str| -> Result<(Vec<&'static str>, &'static str), String> {
        let list = days(byday)?;
        let (n, names) = match (bysetpos, list.as_slice()) {
            (None, [(Some(n), d)]) => (*n, vec![day_name(*d)]),
            (Some(p), _) => (
                single_int(p).ok_or("only one BYSETPOS can repeat")?,
                plain(&list).ok_or("BYSETPOS goes with days without a number")?,
            ),
            _ => return Err("Microsoft 365 repeats one weekday of the month".into()),
        };
        Ok((
            names,
            index_name(n).ok_or("Microsoft 365 knows the first to fourth and last weekday")?,
        ))
    };
    let month = || -> Result<u32, String> {
        match bymonth {
            Some(v) => single_int(v)
                .and_then(|m| u32::try_from(m).ok())
                .filter(|m| (1..=12).contains(m))
                .ok_or_else(|| "only one month can repeat".to_string()),
            None => Ok(start.month()),
        }
    };
    let pattern = match freq.ok_or("the rule has no FREQ")? {
        "DAILY" => {
            if bymonthday.is_some() || bymonth.is_some() || bysetpos.is_some() {
                return Err("Microsoft 365 repeats daily without other limits".into());
            }
            match byday {
                None => json!({ "type": "daily", "interval": interval }),
                // Every day, but only on some weekdays, is every week on those days.
                Some(v) if interval == 1 => json!({
                    "type": "weekly", "interval": 1, "firstDayOfWeek": day_name(wkst),
                    "daysOfWeek": plain(&days(v)?).ok_or("days with a number do not repeat daily")?,
                }),
                Some(_) => {
                    return Err(
                        "Microsoft 365 cannot repeat every few days on some weekdays".into(),
                    )
                }
            }
        }
        "WEEKLY" => {
            if bymonthday.is_some() || bymonth.is_some() || bysetpos.is_some() {
                return Err("Microsoft 365 repeats weekly on weekdays only".into());
            }
            let names = match byday {
                Some(v) => plain(&days(v)?).ok_or("days with a number do not repeat weekly")?,
                None => vec![day_name(start.weekday())],
            };
            json!({
                "type": "weekly", "interval": interval, "firstDayOfWeek": day_name(wkst),
                "daysOfWeek": names,
            })
        }
        "MONTHLY" => {
            if bymonth.is_some() {
                return Err("Microsoft 365 cannot limit a monthly series to some months".into());
            }
            match byday {
                Some(v) if bymonthday.is_none() => {
                    let (names, index) = relative(v)?;
                    json!({
                        "type": "relativeMonthly", "interval": interval,
                        "daysOfWeek": names, "index": index,
                    })
                }
                Some(_) => {
                    return Err("Microsoft 365 repeats by day of the month or by weekday".into())
                }
                None if bysetpos.is_some() => return Err("BYSETPOS needs BYDAY".into()),
                None => json!({
                    "type": "absoluteMonthly", "interval": interval,
                    "dayOfMonth": month_day(bymonthday)?,
                }),
            }
        }
        "YEARLY" => match byday {
            Some(v) if bymonthday.is_none() => {
                if bymonth.is_none() {
                    return Err("a yearly series on a weekday needs its month".into());
                }
                let (names, index) = relative(v)?;
                json!({
                    "type": "relativeYearly", "interval": interval, "month": month()?,
                    "daysOfWeek": names, "index": index,
                })
            }
            Some(_) => return Err("Microsoft 365 repeats by day of the month or by weekday".into()),
            None if bysetpos.is_some() => return Err("BYSETPOS needs BYDAY".into()),
            // Without its month, a day of the month repeats every month of the year (RFC 5545).
            None if bymonthday.is_some() && bymonth.is_none() => {
                return Err("a yearly series on a day of the month needs its month".into())
            }
            None => json!({
                "type": "absoluteYearly", "interval": interval, "month": month()?,
                "dayOfMonth": month_day(bymonthday)?,
            }),
        },
        other => return Err(format!("Microsoft 365 cannot repeat {other}")),
    };
    let start_date = start.date().format("%Y-%m-%d").to_string();
    let range = match (count, until) {
        (Some(_), Some(_)) => return Err("a rule has COUNT or UNTIL, not both".into()),
        (Some(n), None) => json!({
            "type": "numbered", "startDate": start_date, "numberOfOccurrences": n,
            "recurrenceTimeZone": tz.name(),
        }),
        (None, Some(u)) => {
            let end = end_date(u, start, all_day, tz)?;
            if end < start.date() {
                return Err("the series ends before it starts".into());
            }
            json!({
                "type": "endDate", "startDate": start_date,
                "endDate": end.format("%Y-%m-%d").to_string(), "recurrenceTimeZone": tz.name(),
            })
        }
        (None, None) => json!({
            "type": "noEnd", "startDate": start_date, "recurrenceTimeZone": tz.name(),
        }),
    };
    Ok(json!({ "pattern": pattern, "range": range }))
}

#[cfg(test)]
mod tests {
    use super::*;

    const BXL: Tz = chrono_tz::Europe::Brussels;

    fn utc(s: &str) -> DateTime<Utc> {
        DateTime::parse_from_rfc3339(s).unwrap().with_timezone(&Utc)
    }

    /// Monday 2027-04-05 10:00 Brussels.
    fn rec(rule: &str) -> Result<Value, String> {
        recurrence(rule, utc("2027-04-05T08:00:00Z"), false, BXL)
    }

    #[test]
    fn weekly_and_daily_rules_become_patterns() {
        let r = rec("FREQ=WEEKLY;BYDAY=MO,WE;INTERVAL=2").unwrap();
        assert_eq!(
            r["pattern"],
            json!({"type": "weekly", "interval": 2, "firstDayOfWeek": "monday",
                   "daysOfWeek": ["monday", "wednesday"]})
        );
        assert_eq!(
            r["range"],
            json!({"type": "noEnd", "startDate": "2027-04-05", "recurrenceTimeZone": "Europe/Brussels"})
        );
        // Without BYDAY: the weekday of the start.
        assert_eq!(
            rec("FREQ=WEEKLY").unwrap()["pattern"]["daysOfWeek"],
            json!(["monday"])
        );
        assert_eq!(
            rec("FREQ=DAILY;INTERVAL=3;COUNT=5").unwrap(),
            json!({
                "pattern": {"type": "daily", "interval": 3},
                "range": {"type": "numbered", "startDate": "2027-04-05", "numberOfOccurrences": 5,
                          "recurrenceTimeZone": "Europe/Brussels"},
            })
        );
        // Every working day.
        assert_eq!(
            rec("FREQ=DAILY;BYDAY=MO,TU,WE,TH,FR").unwrap()["pattern"]["type"],
            "weekly"
        );
    }

    #[test]
    fn monthly_and_yearly_rules_become_patterns() {
        assert_eq!(
            rec("FREQ=MONTHLY").unwrap()["pattern"],
            json!({"type": "absoluteMonthly", "interval": 1, "dayOfMonth": 5})
        );
        assert_eq!(
            rec("FREQ=MONTHLY;BYDAY=-1FR").unwrap()["pattern"],
            json!({"type": "relativeMonthly", "interval": 1, "daysOfWeek": ["friday"], "index": "last"})
        );
        assert_eq!(
            rec("FREQ=MONTHLY;BYDAY=TU;BYSETPOS=2").unwrap()["pattern"]["index"],
            "second"
        );
        assert_eq!(
            rec("FREQ=YEARLY").unwrap()["pattern"],
            json!({"type": "absoluteYearly", "interval": 1, "month": 4, "dayOfMonth": 5})
        );
        assert_eq!(
            rec("FREQ=YEARLY;BYMONTH=11;BYDAY=4TH").unwrap()["pattern"],
            json!({"type": "relativeYearly", "interval": 1, "month": 11, "daysOfWeek": ["thursday"],
                   "index": "fourth"})
        );
    }

    #[test]
    fn rules_exchange_repeats_otherwise_are_refused() {
        for rule in [
            "FREQ=HOURLY",
            "FREQ=MONTHLY;BYMONTHDAY=31",
            "FREQ=MONTHLY;BYMONTHDAY=1,15",
            "FREQ=MONTHLY;BYDAY=5MO",
            "FREQ=MONTHLY;BYDAY=1MO,3MO",
            "FREQ=WEEKLY;BYDAY=1MO",
            "FREQ=DAILY;INTERVAL=2;BYDAY=MO",
            "FREQ=WEEKLY;BYHOUR=9",
            "FREQ=YEARLY;BYDAY=1MO",
            "FREQ=YEARLY;BYMONTHDAY=6",
            "FREQ=MONTHLY;BYMONTH=1",
        ] {
            assert!(rec(rule).is_err(), "{rule}");
        }
    }

    #[test]
    fn the_last_date_is_the_last_start_before_until() {
        // A series split at Monday 2027-04-19 10:00 ends one second before it: the last start is
        // the Monday before.
        let r = rec("FREQ=WEEKLY;BYDAY=MO;UNTIL=20270419T075959Z").unwrap();
        assert_eq!(r["range"]["type"], "endDate");
        assert_eq!(r["range"]["endDate"], "2027-04-18");
        // An UNTIL at the start time includes that day.
        let r = rec("FREQ=WEEKLY;BYDAY=MO;UNTIL=20270419T080000Z").unwrap();
        assert_eq!(r["range"]["endDate"], "2027-04-19");
        // A date.
        let r = rec("FREQ=DAILY;UNTIL=20270410").unwrap();
        assert_eq!(r["range"]["endDate"], "2027-04-10");
        // An all-day series: any time on the day includes it.
        let r = recurrence(
            "FREQ=DAILY;UNTIL=20270409T220000Z",
            utc("2027-04-04T22:00:00Z"),
            true,
            BXL,
        )
        .unwrap();
        assert_eq!(r["range"]["endDate"], "2027-04-10");
    }

    #[test]
    fn the_event_is_written_in_the_meetings_zone() {
        let attendees = [GraphAttendee {
            email: "jan@alpha.example".into(),
            name: "Jan".into(),
            role: AttendeeRole::Optional,
        }];
        let m = Meeting {
            title: "Review",
            description: "Agenda",
            location: "",
            online_url: "https://meet.example/x",
            starts_at: utc("2027-07-01T08:00:00Z"),
            ends_at: utc("2027-07-01T09:00:00Z"),
            all_day: false,
            tz: BXL,
            rrule: None,
            private: true,
            attendees: &attendees,
        };
        let v = event(&m).unwrap();
        assert_eq!(
            v["start"],
            json!({"dateTime": "2027-07-01T10:00:00", "timeZone": "Europe/Brussels"})
        );
        assert_eq!(v["location"]["displayName"], "https://meet.example/x");
        assert_eq!(v["body"]["content"], "Agenda\n\nhttps://meet.example/x");
        assert_eq!(v["sensitivity"], "private");
        assert_eq!(v["attendees"][0]["type"], "optional");
        assert!(v["recurrence"].is_null());
        // An all-day meeting starts and ends at midnight.
        let day = Meeting {
            all_day: true,
            starts_at: utc("2027-06-30T22:00:00Z"),
            ends_at: utc("2027-07-01T22:00:00Z"),
            ..m
        };
        let v = event(&day).unwrap();
        assert_eq!(v["start"]["dateTime"], "2027-07-01T00:00:00");
        assert_eq!(v["end"]["dateTime"], "2027-07-02T00:00:00");
        assert_eq!(v["isAllDay"], true);
    }

    #[test]
    fn graph_answers_are_read() {
        assert_eq!(
            response("tentativelyAccepted"),
            Some(AttendeeResponse::Tentative)
        );
        assert_eq!(
            response("notResponded"),
            Some(AttendeeResponse::NeedsAction)
        );
        assert_eq!(response("organizer"), None);
    }
}
