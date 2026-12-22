//! Repeating events: expansion of an RRULE inside a window, in the event's own time zone, and the
//! merge of one-off exceptions. Pure functions: nothing here reads the database or the clock.
//!
//! The rule is stored as RRULE text without DTSTART (`FREQ=WEEKLY;BYDAY=MO,WE`). The start comes
//! from the event and the rule is expanded in the event's zone, so "every Monday at 09:00" stays
//! at 09:00 local time when the clocks change. The length of an occurrence is the local
//! wall-clock length of the event (a one-day all-day event stays one local day long).

use std::str::FromStr;

use chrono::{DateTime, Datelike, Duration, NaiveDateTime, Utc};
use chrono_tz::Tz;
use rrule::{RRule, RRuleSet, Unvalidated};

use crate::tz::{local_to_utc, to_local};

/// The most occurrences one expansion returns. A longer answer is cut and flagged.
pub const MAX_OCCURRENCES: u16 = 1000;

/// How many batches of [`MAX_OCCURRENCES`] starts one expansion reads before it gives up.
const MAX_BATCHES: usize = 20;

/// The part of an event that decides when it happens.
#[derive(Debug, Clone)]
pub struct Timing {
    pub starts_at: DateTime<Utc>,
    pub ends_at: DateTime<Utc>,
    pub tz: Tz,
    pub rrule: Option<String>,
}

/// One occurrence of an event. A one-off event has exactly one, without a `recurrence_id`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Occurrence {
    /// The original start of this occurrence in a series: what exceptions are keyed on.
    pub recurrence_id: Option<DateTime<Utc>>,
    pub starts_at: DateTime<Utc>,
    pub ends_at: DateTime<Utc>,
    /// Index into the exceptions that were passed in, when one changes this occurrence.
    pub exception: Option<usize>,
}

/// A difference of one occurrence from the series, as stored.
#[derive(Debug, Clone)]
pub struct Exception {
    pub recurrence_id: DateTime<Utc>,
    pub cancelled: bool,
    /// The moved occurrence, when it was moved.
    pub moved: Option<(DateTime<Utc>, DateTime<Utc>)>,
}

#[derive(Debug, Default)]
pub struct Expansion {
    pub occurrences: Vec<Occurrence>,
    /// More occurrences exist in the window than were returned.
    pub truncated: bool,
}

/// Normalises a rule typed or sent by a client: trims, drops a leading `RRULE:`, and refuses
/// anything that is not one plain rule line (a `DTSTART`, `EXDATE`, several lines).
pub fn clean_rule(text: &str) -> Result<String, String> {
    let t = text.trim();
    let t = t
        .strip_prefix("RRULE:")
        .or_else(|| t.strip_prefix("rrule:"))
        .unwrap_or(t)
        .trim();
    if t.is_empty() || t.chars().count() > 500 {
        return Err("the recurrence rule must be 1 to 500 characters".into());
    }
    if t.contains(['\n', '\r', ':']) || t.to_ascii_uppercase().contains("DTSTART") {
        return Err(
            "the recurrence rule is only the RRULE value, e.g. FREQ=WEEKLY;BYDAY=MO".into(),
        );
    }
    Ok(t.to_string())
}

fn set_for(timing: &Timing, rule: &str) -> Result<RRuleSet, String> {
    let tz = rrule::Tz::from(timing.tz);
    let start = timing.starts_at.with_timezone(&tz);
    let parsed = RRule::<Unvalidated>::from_str(rule).map_err(|e| e.to_string())?;
    let valid = parsed.validate(start).map_err(|e| e.to_string())?;
    Ok(RRuleSet::new(start).rrule(valid))
}

/// Refuses a rule the expansion would not accept (syntax, or inconsistent with the start). A
/// weekly rule with days must repeat on the weekday the first meeting falls on in the meeting's
/// zone: otherwise the first meeting would silently not take place (a client that picks the days
/// in another zone than the meeting's can end up a day off).
pub fn validate(timing: &Timing) -> Result<(), String> {
    let Some(rule) = &timing.rrule else {
        return Ok(());
    };
    set_for(timing, rule)?;
    let parts: Vec<(String, String)> = rule
        .split(';')
        .filter_map(|p| p.split_once('='))
        .map(|(k, v)| (k.trim().to_ascii_uppercase(), v.trim().to_ascii_uppercase()))
        .collect();
    let get = |k: &str| {
        parts
            .iter()
            .find(|(key, _)| key == k)
            .map(|(_, v)| v.as_str())
    };
    if get("FREQ") == Some("WEEKLY")
        && let Some(days) = get("BYDAY")
    {
        let first = timing.starts_at.with_timezone(&timing.tz).weekday();
        let code = &format!("{first:?}")[..2].to_ascii_uppercase();
        let listed = days.split(',').any(|d| d.trim().ends_with(code.as_str()));
        if !listed {
            return Err(format!(
                "the first meeting is on a {first} in {zone}, but the rule repeats on {days}: \
                 include that day or move the start",
                zone = timing.tz.name(),
            ));
        }
    }
    Ok(())
}

fn local_len(timing: &Timing) -> Duration {
    to_local(timing.tz, timing.ends_at) - to_local(timing.tz, timing.starts_at)
}

fn end_of(tz: Tz, start: DateTime<Utc>, len: Duration) -> DateTime<Utc> {
    let local: NaiveDateTime = to_local(tz, start) + len;
    local_to_utc(tz, local)
}

/// The end of the occurrence of the series that starts at `start` (before any exception moves it).
pub fn end_of_occurrence(timing: &Timing, start: DateTime<Utc>) -> DateTime<Utc> {
    end_of(timing.tz, start, local_len(timing))
}

/// The occurrences that overlap `from..to`, with the exceptions applied: cancelled occurrences are
/// left out, moved ones carry their new times (and are found when the new time is in the window
/// even if the original is not). At most [`MAX_OCCURRENCES`].
pub fn expand(
    timing: &Timing,
    exceptions: &[Exception],
    from: DateTime<Utc>,
    to: DateTime<Utc>,
) -> Result<Expansion, String> {
    let Some(rule) = &timing.rrule else {
        let overlaps = timing.starts_at < to
            && timing.ends_at.max(timing.starts_at + Duration::seconds(1)) > from;
        return Ok(Expansion {
            occurrences: if overlaps {
                vec![Occurrence {
                    recurrence_id: None,
                    starts_at: timing.starts_at,
                    ends_at: timing.ends_at,
                    exception: None,
                }]
            } else {
                Vec::new()
            },
            truncated: false,
        });
    };
    let len = local_len(timing);
    // An occurrence that started before `from` can still be running: look back one length plus
    // a day (the length is a wall-clock length, which can differ by an hour from elapsed time).
    let back = len + Duration::days(1);
    let tz = rrule::Tz::from(timing.tz);
    let base = set_for(timing, rule)?.before(to.with_timezone(&tz));
    // Starts are read in batches from `from - back` on, and only those that overlap the window
    // count towards the cap: a minutely rule has more starts in the look-back than the cap.
    let mut starts: Vec<DateTime<Utc>> = Vec::new();
    let mut truncated = false;
    let mut cursor = from - back;
    let mut overlapping = 0usize;
    for batch in 0.. {
        if batch == MAX_BATCHES {
            truncated = true;
            break;
        }
        let found = base
            .clone()
            .after(cursor.with_timezone(&tz))
            .all(MAX_OCCURRENCES);
        for d in &found.dates {
            let start = d.with_timezone(&Utc);
            if end_of(timing.tz, start, len).max(start + Duration::seconds(1)) > from {
                overlapping += 1;
            }
            starts.push(start);
        }
        if overlapping > usize::from(MAX_OCCURRENCES) {
            truncated = true;
            break;
        }
        match found.dates.last() {
            Some(last) if found.limited => cursor = last.with_timezone(&Utc) + Duration::seconds(1),
            _ => break,
        }
    }
    let by_id = |id: DateTime<Utc>| exceptions.iter().position(|e| e.recurrence_id == id);
    let mut out: Vec<Occurrence> = Vec::new();
    let mut seen: Vec<usize> = Vec::new();
    for start in starts {
        let (mut s, mut e, mut exc) = (start, end_of(timing.tz, start, len), None);
        if let Some(i) = by_id(start) {
            seen.push(i);
            let x = &exceptions[i];
            if x.cancelled {
                continue;
            }
            if let Some((ms, me)) = x.moved {
                (s, e) = (ms, me);
            }
            exc = Some(i);
        }
        if s < to && e.max(s + Duration::seconds(1)) > from {
            out.push(Occurrence {
                recurrence_id: Some(start),
                starts_at: s,
                ends_at: e,
                exception: exc,
            });
        }
    }
    // Occurrences moved into the window from an original start outside of it.
    for (i, x) in exceptions.iter().enumerate() {
        if x.cancelled || seen.contains(&i) {
            continue;
        }
        if let Some((s, e)) = x.moved
            && s < to
            && e.max(s + Duration::seconds(1)) > from
            && is_occurrence(timing, x.recurrence_id)
        {
            out.push(Occurrence {
                recurrence_id: Some(x.recurrence_id),
                starts_at: s,
                ends_at: e,
                exception: Some(i),
            });
        }
    }
    out.sort_by_key(|o| (o.starts_at, o.recurrence_id));
    if out.len() > usize::from(MAX_OCCURRENCES) {
        out.truncate(usize::from(MAX_OCCURRENCES));
        truncated = true;
    }
    Ok(Expansion {
        occurrences: out,
        truncated,
    })
}

/// Whether `start` is one of the series' own occurrence starts (the rule's, before exceptions).
pub fn is_occurrence(timing: &Timing, start: DateTime<Utc>) -> bool {
    let Some(rule) = &timing.rrule else {
        return false;
    };
    let tz = rrule::Tz::from(timing.tz);
    let Ok(set) = set_for(timing, rule) else {
        return false;
    };
    let one = Duration::seconds(1);
    set.after((start - one).with_timezone(&tz))
        .before((start + one).with_timezone(&tz))
        .all(2)
        .dates
        .iter()
        .any(|d| d.with_timezone(&Utc) == start)
}

/// The places in the series of the meetings before and after one, when there are.
pub type Neighbours = (Option<DateTime<Utc>>, Option<DateTime<Utc>>);

/// The places in the series (original starts) of the meetings just before and just after the one
/// at `place`, leaving out cancelled ones, however far away they are. An error when the meetings
/// before it are too many to look through.
pub fn neighbours(
    timing: &Timing,
    exceptions: &[Exception],
    place: DateTime<Utc>,
) -> Result<Neighbours, String> {
    let Some(rule) = &timing.rrule else {
        return Ok((None, None));
    };
    let set = set_for(timing, rule)?;
    let tz = rrule::Tz::from(timing.tz);
    let gone = |d: &DateTime<Utc>| {
        exceptions
            .iter()
            .any(|x| x.cancelled && x.recurrence_id == *d)
    };
    // Every meeting passed over on the way to the next is a cancelled one, so no more than those
    // (and the meeting itself) are read.
    let cancelled = exceptions.iter().filter(|x| x.cancelled).count();
    let n = u16::try_from(cancelled + 2)
        .map_err(|_| "the series has too many cancelled meetings to check".to_string())?;
    let next = set
        .clone()
        .after(place.with_timezone(&tz))
        .all(n)
        .dates
        .iter()
        .map(|d| d.with_timezone(&Utc))
        .find(|d| *d > place && !gone(d));
    // The one before: looked for in a span before the meeting that doubles until it holds one,
    // or reaches back to the start of the series.
    let mut previous = None;
    let mut span = Duration::minutes(1);
    while previous.is_none() && place > timing.starts_at {
        let from = place - span;
        let found = set
            .clone()
            .after(from.with_timezone(&tz))
            .before(place.with_timezone(&tz))
            .all(MAX_OCCURRENCES);
        if found.limited {
            return Err("the series has too many meetings just before this one to check".into());
        }
        previous = found
            .dates
            .iter()
            .rev()
            .map(|d| d.with_timezone(&Utc))
            .find(|d| *d < place && !gone(d));
        if from <= timing.starts_at {
            break;
        }
        span = span * 2;
    }
    Ok((previous, next))
}

/// How many occurrences the rule has strictly before `before` (for splitting a series with a
/// COUNT). Capped, a rule with more than the cap before the split is not supported.
pub fn count_before(timing: &Timing, before: DateTime<Utc>) -> Result<usize, String> {
    let Some(rule) = &timing.rrule else {
        return Ok(0);
    };
    let tz = rrule::Tz::from(timing.tz);
    let found = set_for(timing, rule)?
        .before((before - Duration::seconds(1)).with_timezone(&tz))
        .all(MAX_OCCURRENCES);
    if found.limited {
        return Err("the series has too many earlier occurrences to split".into());
    }
    Ok(found.dates.len())
}

/// The starts in the series `now` of the meetings that start at `starts` in the series `was`,
/// when `now` is `was` moved to other times (the same meetings in the same order): the n-th
/// meeting of one is the n-th of the other. `None` for a start that is not a meeting of `was`
/// (or past the end of `now`). An error when the series has more meetings up to the last of
/// `starts` than are counted, rather than an answer that would lose the later ones.
pub fn same_meetings(
    was: &Timing,
    now: &Timing,
    starts: &[DateTime<Utc>],
) -> Result<Vec<Option<DateTime<Utc>>>, String> {
    let (Some(last), Some(was_rule), Some(now_rule)) = (
        starts.iter().max(),
        was.rrule.as_deref(),
        now.rrule.as_deref(),
    ) else {
        return Ok(vec![None; starts.len()]);
    };
    let tz = rrule::Tz::from(was.tz);
    let found = set_for(was, was_rule)?
        .before(last.with_timezone(&tz))
        .all(u16::MAX);
    if found.limited {
        return Err("the series has too many meetings before its last changed one to move".into());
    }
    let old: Vec<DateTime<Utc>> = found.dates.iter().map(|d| d.with_timezone(&Utc)).collect();
    if old.is_empty() {
        return Ok(vec![None; starts.len()]);
    }
    // Fewer than `u16::MAX`, since the count above was not cut.
    let new = set_for(now, now_rule)?
        .all(u16::try_from(old.len()).unwrap_or(u16::MAX))
        .dates;
    Ok(starts
        .iter()
        .map(|s| {
            old.binary_search(s)
                .ok()
                .and_then(|i| new.get(i))
                .map(|d| d.with_timezone(&Utc))
        })
        .collect())
}

/// The rule with its end replaced: `UNTIL` set to the instant, `COUNT` removed. Used to end the
/// earlier part of a split series just before the split.
pub fn ended_before(rule: &str, split: DateTime<Utc>) -> String {
    let until = (split - Duration::seconds(1)).format("%Y%m%dT%H%M%SZ");
    let mut parts: Vec<String> = rule
        .split(';')
        .filter(|p| {
            let k = p.split('=').next().unwrap_or("").to_ascii_uppercase();
            k != "UNTIL" && k != "COUNT"
        })
        .map(str::to_string)
        .collect();
    parts.push(format!("UNTIL={until}"));
    parts.join(";")
}

/// The rule for the later part of a split series: the same rule, with `COUNT` reduced by the
/// occurrences that stay in the earlier part. `None` when nothing is left of a counted rule.
pub fn rest_after(rule: &str, done: usize) -> Option<String> {
    let mut parts: Vec<String> = Vec::new();
    for p in rule.split(';') {
        let mut kv = p.splitn(2, '=');
        let (k, v) = (kv.next().unwrap_or(""), kv.next().unwrap_or(""));
        if k.eq_ignore_ascii_case("COUNT") {
            let n: usize = v.parse().ok()?;
            if n <= done {
                return None;
            }
            parts.push(format!("COUNT={}", n - done));
        } else {
            parts.push(p.to_string());
        }
    }
    Some(parts.join(";"))
}

/// The rule of a weekly series moved by `days` days: its `BYDAY` weekdays move along, so the
/// moved first meeting still falls on one of them ("every Monday", dragged a day later,
/// becomes "every Tuesday"). A series that skips weeks, or picks days by position in a week
/// (`BYSETPOS`), also moves the day its weeks begin (`WKST`, Monday when unnamed), so the
/// moved meetings stay grouped in the same weeks.
/// Other rules, and moves by whole weeks, keep the rule as it is.
pub fn shift_weekdays(rule: &str, days: i64) -> String {
    const DAYS: [&str; 7] = ["MO", "TU", "WE", "TH", "FR", "SA", "SU"];
    let shift = days.rem_euclid(7) as usize;
    let value = |key: &str| {
        rule.split(';').find_map(|p| {
            p.split_once('=')
                .filter(|(k, _)| k.trim().eq_ignore_ascii_case(key))
                .map(|(_, v)| v.trim().to_ascii_uppercase())
        })
    };
    if shift == 0 || value("FREQ").as_deref() != Some("WEEKLY") {
        return rule.to_string();
    }
    let move_day = |d: &str| {
        // Upper case as the expansion reads it (`ſU` is `SU` there). Split by bytes only where
        // that is a character boundary: a value with other letters is left as it is.
        let d = d.trim().to_uppercase();
        let cut = d.len().saturating_sub(2);
        match (d.get(..cut), d.get(cut..)) {
            (Some(prefix), Some(code)) => match DAYS.iter().position(|x| *x == code) {
                Some(i) => format!("{prefix}{}", DAYS[(i + shift) % 7]),
                None => d.clone(),
            },
            _ => d.clone(),
        }
    };
    let skips_weeks = value("INTERVAL")
        .and_then(|v| v.parse::<u32>().ok())
        .unwrap_or(1)
        > 1;
    let mut parts: Vec<String> = rule
        .split(';')
        .map(|p| match p.split_once('=') {
            Some((k, v)) if k.trim().eq_ignore_ascii_case("BYDAY") => {
                let moved: Vec<String> = v.split(',').map(move_day).collect();
                format!("{k}={}", moved.join(","))
            }
            Some((k, v)) if k.trim().eq_ignore_ascii_case("WKST") => {
                format!("{k}={}", move_day(v))
            }
            _ => p.to_string(),
        })
        .collect();
    // Weeks also matter when a position picks one of the days of each week.
    if (skips_weeks || value("BYSETPOS").is_some()) && value("WKST").is_none() {
        parts.push(format!("WKST={}", move_day("MO")));
    }
    parts.join(";")
}

/// The rule of a series moved from `from` to `to` (its first meeting, in its zone) by a change
/// of its times alone: the weekdays move along ([`shift_weekdays`]), and so does an end given
/// as `UNTIL`, by the same wall-clock span, so the last meeting is still in the series. An
/// error when the meetings up to that end are too many to find the last one.
pub fn moved_series(
    rule: &str,
    tz: Tz,
    from: DateTime<Utc>,
    to: DateTime<Utc>,
) -> Result<String, String> {
    let (was, now) = (to_local(tz, from), to_local(tz, to));
    let shifted = shift_weekdays(rule, (now.date() - was.date()).num_days());
    let by = now - was;
    if by.is_zero() {
        return Ok(shifted);
    }
    let parts = shifted
        .split(';')
        .map(|p| match p.split_once('=') {
            Some((k, v)) if k.trim().eq_ignore_ascii_case("UNTIL") => {
                let v = v.trim();
                let moved = if let Ok(d) = chrono::NaiveDate::parse_from_str(v, "%Y%m%d") {
                    // A date: by whole days.
                    let days = Duration::days((now.date() - was.date()).num_days());
                    d.checked_add_signed(days)
                        .map(|d| d.format("%Y%m%d").to_string())
                } else if let Some(utc) = v.strip_suffix(['Z', 'z']) {
                    match NaiveDateTime::parse_from_str(utc, "%Y%m%dT%H%M%S") {
                        Ok(u) => {
                            let until = u.and_utc();
                            let moved = |t| local_to_utc(tz, to_local(tz, t) + by);
                            // An end in the hour that repeats when the clocks go back can be
                            // later than a meeting whose clock time is after it; the moved last
                            // meeting keeps its place before the end.
                            let end = match last_until(rule, tz, from, until)? {
                                Some(last) => moved(until).max(moved(last)),
                                None => moved(until),
                            };
                            Some(end.format("%Y%m%dT%H%M%SZ").to_string())
                        }
                        Err(_) => None,
                    }
                } else {
                    NaiveDateTime::parse_from_str(v, "%Y%m%dT%H%M%S")
                        .ok()
                        .map(|u| (u + by).format("%Y%m%dT%H%M%S").to_string())
                };
                Ok(match moved {
                    Some(m) => format!("{k}={m}"),
                    None => p.to_string(),
                })
            }
            _ => Ok(p.to_string()),
        })
        .collect::<Result<Vec<_>, String>>()?;
    Ok(parts.join(";"))
}

/// The last meeting of the series `rule` starting at `start` that is not after `until`; an
/// error when they are too many to count.
fn last_until(
    rule: &str,
    tz: Tz,
    start: DateTime<Utc>,
    until: DateTime<Utc>,
) -> Result<Option<DateTime<Utc>>, String> {
    let timing = Timing {
        starts_at: start,
        ends_at: start,
        tz,
        rrule: None,
    };
    let Ok(set) = set_for(&timing, rule) else {
        return Ok(None);
    };
    let found = set.all(u16::MAX);
    if found.limited {
        return Err(
            "the series has too many meetings to move them all; change its times in the form"
                .into(),
        );
    }
    Ok(found
        .dates
        .into_iter()
        .map(|t| t.with_timezone(&Utc))
        .rfind(|t| *t <= until))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_weekly_rule_moves_its_weekdays_with_the_series() {
        assert_eq!(
            shift_weekdays("FREQ=WEEKLY;INTERVAL=1;BYDAY=MO,WE;COUNT=5", 1),
            "FREQ=WEEKLY;INTERVAL=1;BYDAY=TU,TH;COUNT=5"
        );
        assert_eq!(
            shift_weekdays("FREQ=WEEKLY;BYDAY=MO", -1),
            "FREQ=WEEKLY;BYDAY=SU"
        );
        assert_eq!(
            shift_weekdays("FREQ=WEEKLY;BYDAY=SU", 8),
            "FREQ=WEEKLY;BYDAY=MO"
        );
        assert_eq!(
            shift_weekdays("FREQ=WEEKLY;BYDAY=MO", 7),
            "FREQ=WEEKLY;BYDAY=MO"
        );
        assert_eq!(
            shift_weekdays("FREQ=MONTHLY;BYDAY=1MO", 1),
            "FREQ=MONTHLY;BYDAY=1MO"
        );
        assert_eq!(shift_weekdays("FREQ=DAILY", 3), "FREQ=DAILY");
        // A series that skips weeks moves the start of its weeks too.
        assert_eq!(
            shift_weekdays("FREQ=WEEKLY;INTERVAL=2;BYDAY=MO,SU;COUNT=4", 1),
            "FREQ=WEEKLY;INTERVAL=2;BYDAY=TU,MO;COUNT=4;WKST=TU"
        );
        assert_eq!(
            shift_weekdays("FREQ=WEEKLY;INTERVAL=2;BYDAY=MO;WKST=SU", -1),
            "FREQ=WEEKLY;INTERVAL=2;BYDAY=SU;WKST=SA"
        );
    }

    #[test]
    fn a_weekday_with_other_letters_moves_as_the_expansion_reads_it() {
        // `ſU` upper-cases to `SU`, the day the expansion reads.
        assert_eq!(
            shift_weekdays("FREQ=WEEKLY;BYDAY=MO;WKST=\u{17f}U", 1),
            "FREQ=WEEKLY;BYDAY=TU;WKST=MO"
        );
        // A value that is still not a day code is left as it is, without a panic.
        assert_eq!(
            shift_weekdays("FREQ=WEEKLY;BYDAY=MO;WKST=\u{e9}U", 1),
            "FREQ=WEEKLY;BYDAY=TU;WKST=\u{c9}U"
        );
    }

    #[test]
    fn a_series_ending_in_the_repeated_hour_keeps_its_last_meeting_when_moved() {
        let tz = chrono_tz::Europe::Brussels;
        // Sundays at 02:30 summer time; the end, 01:00Z on 31 October, is the second 02:00 of
        // that night, after the first 02:30 (00:30Z) of the last meeting.
        let rule = "FREQ=WEEKLY;BYDAY=SU;UNTIL=20271031T010000Z";
        let from = utc("2027-10-17T00:30:00Z");
        let to = utc("2027-10-16T23:30:00Z");
        let moved = moved_series(rule, tz, from, to).unwrap();
        let t = Timing {
            starts_at: to,
            ends_at: to + Duration::minutes(30),
            tz,
            rrule: Some(moved),
        };
        let x = expand(&t, &[], to, to + Duration::days(30)).unwrap();
        let starts: Vec<_> = x.occurrences.iter().map(|o| o.starts_at).collect();
        assert_eq!(
            starts,
            [
                utc("2027-10-16T23:30:00Z"),
                utc("2027-10-23T23:30:00Z"),
                utc("2027-10-30T23:30:00Z")
            ]
        );
    }

    #[test]
    fn the_same_meetings_are_found_by_their_place_in_the_moved_series() {
        let tz = chrono_tz::UTC;
        let series = |start: &str, rule: &str| Timing {
            starts_at: utc(start),
            ends_at: utc(start) + Duration::hours(1),
            tz,
            rrule: Some(rule.to_string()),
        };
        let was = series("2027-01-04T08:00:00Z", "FREQ=WEEKLY;BYDAY=MO;COUNT=3");
        let now = series("2027-01-05T09:00:00Z", "FREQ=WEEKLY;BYDAY=TU;COUNT=3");
        assert_eq!(
            same_meetings(
                &was,
                &now,
                &[
                    utc("2027-01-18T08:00:00Z"),
                    utc("2027-01-11T08:00:00Z"),
                    // Not a meeting of the series.
                    utc("2027-01-12T08:00:00Z"),
                ]
            )
            .unwrap(),
            [
                Some(utc("2027-01-19T09:00:00Z")),
                Some(utc("2027-01-12T09:00:00Z")),
                None
            ]
        );
        // More meetings before the last one than are counted: refused, not cut short.
        let daily = series("2027-01-01T08:00:00Z", "FREQ=DAILY");
        assert!(same_meetings(&daily, &daily, &[utc("2227-01-01T08:00:00Z")]).is_err());
    }

    #[test]
    fn a_moved_series_keeps_its_last_meeting() {
        let tz = chrono_tz::Europe::Brussels;
        // Every Monday at 09:00 up to the one of 29 March, dragged a day and an hour later.
        let rule = "FREQ=WEEKLY;BYDAY=MO;UNTIL=20270329T070000Z";
        let from = utc("2027-03-22T08:00:00Z");
        let to = utc("2027-03-23T09:00:00Z");
        let moved = moved_series(rule, tz, from, to).unwrap();
        // 29 March is summer time (07:00Z is 09:00); its move is 30 March 10:00, 08:00Z.
        assert_eq!(moved, "FREQ=WEEKLY;BYDAY=TU;UNTIL=20270330T080000Z");
        let t = Timing {
            starts_at: to,
            ends_at: to + Duration::hours(1),
            tz,
            rrule: Some(moved),
        };
        let x = expand(&t, &[], to, to + Duration::days(30)).unwrap();
        let starts: Vec<_> = x.occurrences.iter().map(|o| o.starts_at).collect();
        assert_eq!(
            starts,
            [utc("2027-03-23T09:00:00Z"), utc("2027-03-30T08:00:00Z")]
        );
        // A date as the end moves by whole days; a move within the day keeps it.
        assert_eq!(
            moved_series("FREQ=DAILY;UNTIL=20270330", tz, from, to).unwrap(),
            "FREQ=DAILY;UNTIL=20270331"
        );
        assert_eq!(
            moved_series("FREQ=DAILY;COUNT=3", tz, from, from + Duration::hours(2)).unwrap(),
            "FREQ=DAILY;COUNT=3"
        );
        // Too many meetings up to the end to find the last one: refused, not cut short.
        assert!(moved_series(
            "FREQ=HOURLY;UNTIL=20350101T000000Z",
            tz,
            from,
            from + Duration::hours(1)
        )
        .is_err());
    }

    #[test]
    fn a_series_that_skips_weeks_keeps_its_weeks_when_moved() {
        let starts = |start: &str, rule: &str| {
            let at = utc(start);
            let t = Timing {
                starts_at: at,
                ends_at: at + Duration::hours(1),
                tz: chrono_tz::UTC,
                rrule: Some(rule.into()),
            };
            expand(&t, &[], at, at + Duration::days(60))
                .unwrap()
                .occurrences
                .iter()
                .map(|o| o.starts_at)
                .collect::<Vec<_>>()
        };
        // Monday 22 March, Sunday 28 March, Monday 5 April, Sunday 11 April; and the first day
        // of each week, Monday.
        for rule in [
            "FREQ=WEEKLY;INTERVAL=2;BYDAY=MO,SU;COUNT=4",
            "FREQ=WEEKLY;BYDAY=MO,SU;BYSETPOS=1;COUNT=4",
        ] {
            let before = starts("2027-03-22T08:00:00Z", rule);
            for days in [1, -1, 3] {
                let moved = starts(
                    &(utc("2027-03-22T08:00:00Z") + Duration::days(days)).to_rfc3339(),
                    &shift_weekdays(rule, days),
                );
                let expected: Vec<_> = before.iter().map(|s| *s + Duration::days(days)).collect();
                assert_eq!(moved, expected, "{rule} moved by {days} days");
            }
        }
    }

    fn utc(s: &str) -> DateTime<Utc> {
        DateTime::parse_from_rfc3339(s).unwrap().with_timezone(&Utc)
    }

    /// 09:00-10:00 in Brussels on Monday 2027-03-22, weekly.
    fn weekly() -> Timing {
        Timing {
            starts_at: utc("2027-03-22T08:00:00Z"),
            ends_at: utc("2027-03-22T09:00:00Z"),
            tz: chrono_tz::Europe::Brussels,
            rrule: Some("FREQ=WEEKLY;BYDAY=MO".into()),
        }
    }

    #[test]
    fn a_minutely_series_still_has_its_occurrences_in_a_window_after_a_long_look_back() {
        let t = Timing {
            starts_at: utc("2027-03-01T08:00:00Z"),
            ends_at: utc("2027-03-01T08:05:00Z"),
            tz: chrono_tz::Europe::Brussels,
            rrule: Some("FREQ=MINUTELY;INTERVAL=1".into()),
        };
        let x = expand(
            &t,
            &[],
            utc("2027-03-10T12:00:00Z"),
            utc("2027-03-10T12:30:00Z"),
        )
        .unwrap();
        // Starts from 11:56 on still overlap 12:00 (five minutes long), up to 12:29.
        assert_eq!(x.occurrences.len(), 34);
        assert_eq!(x.occurrences[0].starts_at, utc("2027-03-10T11:56:00Z"));
        assert!(!x.truncated);
        let wide = expand(
            &t,
            &[],
            utc("2027-03-10T00:00:00Z"),
            utc("2027-03-12T00:00:00Z"),
        )
        .unwrap();
        assert_eq!(wide.occurrences.len(), usize::from(MAX_OCCURRENCES));
        assert!(wide.truncated);
    }

    #[test]
    fn a_weekly_rule_must_repeat_on_the_weekday_of_its_start_in_the_meeting_zone() {
        // Monday 2027-03-01 20:00 in Los Angeles is Tuesday 05:00 in Brussels.
        let mut t = Timing {
            starts_at: utc("2027-03-02T04:00:00Z"),
            ends_at: utc("2027-03-02T05:00:00Z"),
            tz: chrono_tz::Europe::Brussels,
            rrule: Some("FREQ=WEEKLY;BYDAY=MO".into()),
        };
        let err = validate(&t).unwrap_err();
        assert!(
            err.contains("Tue") && err.contains("Europe/Brussels"),
            "{err}"
        );
        t.rrule = Some("FREQ=WEEKLY;BYDAY=MO,TU".into());
        assert!(validate(&t).is_ok());
        t.rrule = Some("FREQ=WEEKLY;COUNT=3".into());
        assert!(validate(&t).is_ok());
        t.tz = chrono_tz::America::Los_Angeles;
        t.rrule = Some("FREQ=WEEKLY;BYDAY=MO".into());
        assert!(validate(&t).is_ok());
    }

    #[test]
    fn a_weekly_meeting_keeps_its_local_time_across_the_change_to_summer_time() {
        let x = expand(
            &weekly(),
            &[],
            utc("2027-03-22T00:00:00Z"),
            utc("2027-04-06T00:00:00Z"),
        )
        .unwrap();
        let starts: Vec<String> = x
            .occurrences
            .iter()
            .map(|o| o.starts_at.to_rfc3339())
            .collect();
        // 09:00 local is 08:00Z before the change on 28 March and 07:00Z after it.
        assert_eq!(
            starts,
            [
                "2027-03-22T08:00:00+00:00",
                "2027-03-29T07:00:00+00:00",
                "2027-04-05T07:00:00+00:00"
            ]
        );
        assert!(x
            .occurrences
            .iter()
            .all(|o| o.ends_at - o.starts_at == Duration::hours(1)));
        assert!(!x.truncated);
    }

    #[test]
    fn a_cancelled_occurrence_is_skipped_and_a_moved_one_is_found_where_it_went() {
        let t = weekly();
        let ex = [
            Exception {
                recurrence_id: utc("2027-03-29T07:00:00Z"),
                cancelled: true,
                moved: None,
            },
            Exception {
                recurrence_id: utc("2027-04-05T07:00:00Z"),
                cancelled: false,
                moved: Some((utc("2027-04-07T12:00:00Z"), utc("2027-04-07T13:00:00Z"))),
            },
        ];
        let x = expand(
            &t,
            &ex,
            utc("2027-03-22T00:00:00Z"),
            utc("2027-04-04T00:00:00Z"),
        )
        .unwrap();
        assert_eq!(x.occurrences.len(), 1, "{:?}", x.occurrences);
        // The window of the moved occurrence does not contain its original start.
        let x = expand(
            &t,
            &ex,
            utc("2027-04-07T00:00:00Z"),
            utc("2027-04-08T00:00:00Z"),
        )
        .unwrap();
        assert_eq!(x.occurrences.len(), 1);
        assert_eq!(x.occurrences[0].starts_at, utc("2027-04-07T12:00:00Z"));
        assert_eq!(
            x.occurrences[0].recurrence_id,
            Some(utc("2027-04-05T07:00:00Z"))
        );
        assert_eq!(x.occurrences[0].exception, Some(1));
    }

    #[test]
    fn count_and_until_end_the_series_and_a_long_series_is_cut() {
        let mut t = weekly();
        t.rrule = Some("FREQ=WEEKLY;COUNT=3".into());
        let x = expand(
            &t,
            &[],
            utc("2027-01-01T00:00:00Z"),
            utc("2028-01-01T00:00:00Z"),
        )
        .unwrap();
        assert_eq!(x.occurrences.len(), 3);
        t.rrule = Some("FREQ=DAILY".into());
        let x = expand(
            &t,
            &[],
            utc("2027-03-22T00:00:00Z"),
            utc("2035-01-01T00:00:00Z"),
        )
        .unwrap();
        assert!(x.truncated);
        assert_eq!(x.occurrences.len(), usize::from(MAX_OCCURRENCES));
    }

    #[test]
    fn an_occurrence_that_started_before_the_window_but_still_runs_is_included() {
        let mut t = weekly();
        t.ends_at = utc("2027-03-22T12:00:00Z");
        let x = expand(
            &t,
            &[],
            utc("2027-03-29T09:30:00Z"),
            utc("2027-03-29T10:00:00Z"),
        )
        .unwrap();
        assert_eq!(x.occurrences.len(), 1);
    }

    #[test]
    fn an_all_day_series_stays_a_local_day_long_over_the_clock_change() {
        // 2027-03-27 00:00 to 2027-03-28 00:00 Brussels (23h later in March is the 28th: 24h);
        // the occurrence of the 28th itself is only 23 hours long.
        let tz = chrono_tz::Europe::Brussels;
        let t = Timing {
            starts_at: crate::tz::local_midnight(
                tz,
                chrono::NaiveDate::from_ymd_opt(2027, 3, 27).unwrap(),
            ),
            ends_at: crate::tz::local_midnight(
                tz,
                chrono::NaiveDate::from_ymd_opt(2027, 3, 28).unwrap(),
            ),
            tz,
            rrule: Some("FREQ=DAILY;COUNT=3".into()),
        };
        let x = expand(
            &t,
            &[],
            utc("2027-03-26T00:00:00Z"),
            utc("2027-04-05T00:00:00Z"),
        )
        .unwrap();
        let ends: Vec<_> = x
            .occurrences
            .iter()
            .map(|o| to_local(tz, o.ends_at).to_string())
            .collect();
        assert_eq!(
            ends,
            [
                "2027-03-28 00:00:00",
                "2027-03-29 00:00:00",
                "2027-03-30 00:00:00"
            ]
        );
    }

    #[test]
    fn rules_are_cleaned_and_bad_ones_refused() {
        assert_eq!(clean_rule(" RRULE:FREQ=DAILY ").unwrap(), "FREQ=DAILY");
        assert!(clean_rule("DTSTART:20270101T090000Z").is_err());
        assert!(clean_rule("FREQ=DAILY\nRRULE:FREQ=WEEKLY").is_err());
        assert!(clean_rule("  ").is_err());
        let mut t = weekly();
        t.rrule = Some("FREQ=SOMETIMES".into());
        assert!(validate(&t).is_err());
        t.rrule = Some("FREQ=WEEKLY;BYDAY=MO".into());
        assert!(validate(&t).is_ok());
    }

    #[test]
    fn occurrences_of_the_rule_are_told_from_other_instants() {
        let t = weekly();
        assert!(is_occurrence(&t, utc("2027-03-29T07:00:00Z")));
        assert!(!is_occurrence(&t, utc("2027-03-29T08:00:00Z")));
        assert!(!is_occurrence(&t, utc("2027-03-30T07:00:00Z")));
    }

    #[test]
    fn splitting_a_series_ends_the_first_part_and_shares_out_the_count() {
        assert_eq!(
            ended_before("FREQ=WEEKLY;COUNT=10;BYDAY=MO", utc("2027-04-05T07:00:00Z")),
            "FREQ=WEEKLY;BYDAY=MO;UNTIL=20270405T065959Z"
        );
        assert_eq!(
            rest_after("FREQ=WEEKLY;COUNT=10", 3).unwrap(),
            "FREQ=WEEKLY;COUNT=7"
        );
        assert_eq!(rest_after("FREQ=WEEKLY;COUNT=3", 3), None);
        assert_eq!(
            rest_after("FREQ=WEEKLY;UNTIL=20271231T000000Z", 3).unwrap(),
            "FREQ=WEEKLY;UNTIL=20271231T000000Z"
        );
        let t = weekly();
        assert_eq!(count_before(&t, utc("2027-04-05T07:00:00Z")).unwrap(), 2);
    }

    #[test]
    fn the_neighbours_of_a_meeting_are_found_however_far_they_are() {
        let utc_timing = |start: &str, rule: &str| Timing {
            starts_at: utc(start),
            ends_at: utc(start) + Duration::hours(1),
            tz: chrono_tz::UTC,
            rrule: Some(rule.into()),
        };
        // Five years apart.
        let t = utc_timing("2027-04-06T08:00:00Z", "FREQ=YEARLY;INTERVAL=5;COUNT=3");
        assert_eq!(
            neighbours(&t, &[], utc("2032-04-06T08:00:00Z")).unwrap(),
            (
                Some(utc("2027-04-06T08:00:00Z")),
                Some(utc("2037-04-06T08:00:00Z"))
            )
        );
        assert_eq!(
            neighbours(&t, &[], utc("2027-04-06T08:00:00Z")).unwrap(),
            (None, Some(utc("2032-04-06T08:00:00Z")))
        );
        // Daily, with the next 400 meetings cancelled: the next is the one after them, and the
        // one before a meeting after them is the first.
        let t = utc_timing("2027-01-01T08:00:00Z", "FREQ=DAILY");
        let first = utc("2027-01-01T08:00:00Z");
        let gone: Vec<Exception> = (1..=400)
            .map(|d| Exception {
                recurrence_id: first + Duration::days(d),
                cancelled: true,
                moved: None,
            })
            .collect();
        let after = first + Duration::days(401);
        assert_eq!(neighbours(&t, &gone, first).unwrap(), (None, Some(after)));
        assert_eq!(
            neighbours(&t, &gone, after).unwrap(),
            (Some(first), Some(after + Duration::days(1)))
        );
    }
}
