//! iCalendar (RFC 5545, iTIP RFC 5546): the invitation and cancellation that go out with a
//! meeting mail, the feed of a person's meetings, and reading an attendee's answer.
//!
//! Pure functions: nothing here reads the database or the clock (the stamp is passed in).
//!
//! Times of a meeting are written as local wall-clock times with the meeting's `TZID`, and the
//! calendar carries a `VTIMEZONE` for every zone it uses, so a repeating meeting keeps its local
//! time across a clock change in the receiving program too. A meeting planned in UTC is written in
//! UTC (`...Z`) without a `VTIMEZONE`. All-day meetings are `VALUE=DATE`, the end exclusive.

use chrono::{
    DateTime, Datelike, Duration, NaiveDate, NaiveDateTime, Offset, TimeZone, Utc, Weekday,
};
use chrono_tz::{OffsetComponents, OffsetName, Tz};
use icalendar::{Component, Event, Property};

use crate::model::{AttendeeResponse, AttendeeRole};
use crate::tz::to_local;

pub const PRODID: &str = "-//TradoCraft//Calendar//EN";

/// What a calendar file asks of its receiver.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Method {
    /// An invitation, or an update of one (same UID, higher SEQUENCE).
    Request,
    /// The meeting, or one occurrence of it, no longer takes place.
    Cancel,
}

impl Method {
    pub fn as_str(self) -> &'static str {
        match self {
            Method::Request => "REQUEST",
            Method::Cancel => "CANCEL",
        }
    }
}

/// A person on the invitation.
#[derive(Debug, Clone)]
pub struct Party {
    pub name: String,
    pub email: String,
}

#[derive(Debug, Clone)]
pub struct IcsAttendee {
    pub party: Party,
    pub role: AttendeeRole,
    pub response: AttendeeResponse,
}

/// One occurrence of a series that differs from it: written as its own VEVENT with RECURRENCE-ID.
#[derive(Debug, Clone)]
pub struct Override {
    /// The original start of the occurrence.
    pub recurrence_id: DateTime<Utc>,
    pub starts_at: DateTime<Utc>,
    pub ends_at: DateTime<Utc>,
    pub title: String,
    pub description: String,
    pub location: String,
    pub online_url: String,
}

/// A meeting (a series when `rrule` is set) as it goes into a calendar file.
#[derive(Debug, Clone)]
pub struct IcsEvent {
    pub uid: String,
    pub sequence: i32,
    pub title: String,
    pub description: String,
    pub location: String,
    pub online_url: String,
    pub starts_at: DateTime<Utc>,
    /// Exclusive; local midnight after the last day for an all-day meeting.
    pub ends_at: DateTime<Utc>,
    pub all_day: bool,
    pub tz: Tz,
    /// RRULE value without DTSTART.
    pub rrule: Option<String>,
    pub private: bool,
    pub cancelled: bool,
    /// Absent in the feed: there the meeting is not an invitation.
    pub organizer: Option<Party>,
    pub attendees: Vec<IcsAttendee>,
    /// Original starts of cancelled occurrences.
    pub exdates: Vec<DateTime<Utc>>,
    pub overrides: Vec<Override>,
    /// Set for a file about one occurrence only (the cancellation of it).
    pub recurrence_id: Option<DateTime<Utc>>,
}

fn is_utc(tz: Tz) -> bool {
    matches!(
        tz,
        chrono_tz::UTC | chrono_tz::Etc::UTC | chrono_tz::Etc::GMT | chrono_tz::GMT
    ) || tz.name() == "Etc/Universal"
        || tz.name() == "Etc/Zulu"
        || tz.name() == "Zulu"
        || tz.name() == "Universal"
}

/// Whether `t` is the second instant of a local time that happens twice in `tz`.
fn in_repeated_hour(tz: Tz, t: DateTime<Utc>) -> bool {
    tz.from_local_datetime(&to_local(tz, t))
        .earliest()
        .is_some_and(|first| first.with_timezone(&Utc) != t)
}

fn utc_stamp(t: DateTime<Utc>) -> String {
    t.format("%Y%m%dT%H%M%SZ").to_string()
}

fn local_stamp(t: NaiveDateTime) -> String {
    t.format("%Y%m%dT%H%M%S").to_string()
}

fn date_stamp(d: NaiveDate) -> String {
    d.format("%Y%m%d").to_string()
}

/// A date-time property (DTSTART, DTEND, EXDATE, RECURRENCE-ID) of an instant of `ev`.
///
/// A local time that happens twice (the hour the clocks go back) means its first instant
/// (RFC 5545 3.3.5); an instant in the repeated hour is therefore written in UTC when `exact`.
/// The start and end of a series stay local, so that the series repeats in its zone.
fn time_property(key: &str, ev: &IcsEvent, t: DateTime<Utc>, exact: bool) -> Property {
    if ev.all_day {
        let mut p = Property::new(key, date_stamp(to_local(ev.tz, t).date()));
        p.add_parameter("VALUE", "DATE");
        p
    } else if is_utc(ev.tz) || (exact && in_repeated_hour(ev.tz, t)) {
        Property::new(key, utc_stamp(t))
    } else {
        let mut p = Property::new(key, local_stamp(to_local(ev.tz, t)));
        p.add_parameter("TZID", ev.tz.name());
        p
    }
}

/// Puts `UNTIL` in the form RFC 5545 asks for the start's value type: a date for an all-day
/// meeting, a UTC date-time otherwise. The calendar stores a split series' end as UTC and a client
/// may have sent a date.
pub fn rule_for_file(rule: &str, all_day: bool, tz: Tz) -> String {
    rule.split(';')
        .map(|part| {
            let Some(value) = part
                .strip_prefix("UNTIL=")
                .or_else(|| part.strip_prefix("until="))
            else {
                return part.to_string();
            };
            let parsed_utc = NaiveDateTime::parse_from_str(value, "%Y%m%dT%H%M%SZ")
                .ok()
                .map(|n| Utc.from_utc_datetime(&n));
            let parsed_local = NaiveDateTime::parse_from_str(value, "%Y%m%dT%H%M%S").ok();
            let parsed_date = NaiveDate::parse_from_str(value, "%Y%m%d").ok();
            match (all_day, parsed_utc, parsed_local, parsed_date) {
                (true, Some(u), _, _) => format!("UNTIL={}", date_stamp(to_local(tz, u).date())),
                (true, None, Some(l), _) => format!("UNTIL={}", date_stamp(l.date())),
                (false, None, Some(l), _) => {
                    format!("UNTIL={}", utc_stamp(crate::tz::local_to_utc(tz, l)))
                }
                (false, None, None, Some(d)) => {
                    let end = d.and_hms_opt(23, 59, 59).expect("valid time");
                    format!("UNTIL={}", utc_stamp(crate::tz::local_to_utc(tz, end)))
                }
                _ => part.to_string(),
            }
        })
        .collect::<Vec<_>>()
        .join(";")
}

fn description_with_link(description: &str, online_url: &str) -> String {
    match (description.trim().is_empty(), online_url.is_empty()) {
        (_, true) => description.to_string(),
        (true, false) => online_url.to_string(),
        (false, false) => format!("{description}\n\n{online_url}"),
    }
}

fn mailto(email: &str) -> String {
    format!("mailto:{email}")
}

fn clean_name(name: &str) -> String {
    name.replace(['"', '\r', '\n'], "").trim().to_string()
}

fn partstat(r: AttendeeResponse) -> &'static str {
    match r {
        AttendeeResponse::NeedsAction => "NEEDS-ACTION",
        AttendeeResponse::Accepted => "ACCEPTED",
        AttendeeResponse::Declined => "DECLINED",
        AttendeeResponse::Tentative => "TENTATIVE",
    }
}

fn texts(e: &mut Event, title: &str, description: &str, location: &str, online_url: &str) {
    e.append_property(Property::new("SUMMARY", title));
    let d = description_with_link(description, online_url);
    if !d.is_empty() {
        e.append_property(Property::new("DESCRIPTION", d));
    }
    if !location.is_empty() {
        e.append_property(Property::new("LOCATION", location));
    }
    if !online_url.is_empty() {
        e.append_property(Property::new("URL", online_url));
    }
}

fn people(e: &mut Event, ev: &IcsEvent, method: Option<Method>) {
    if let Some(o) = &ev.organizer {
        let mut p = Property::new("ORGANIZER", mailto(&o.email));
        let name = clean_name(&o.name);
        if !name.is_empty() {
            p.add_parameter("CN", &name);
        }
        e.append_property(p);
    }
    for a in &ev.attendees {
        let mut p = Property::new("ATTENDEE", mailto(&a.party.email));
        let name = clean_name(&a.party.name);
        if !name.is_empty() {
            p.add_parameter("CN", &name);
        }
        p.add_parameter("CUTYPE", "INDIVIDUAL");
        p.add_parameter(
            "ROLE",
            match a.role {
                AttendeeRole::Required => "REQ-PARTICIPANT",
                AttendeeRole::Optional => "OPT-PARTICIPANT",
            },
        );
        p.add_parameter("PARTSTAT", partstat(a.response));
        if method == Some(Method::Request) {
            p.add_parameter("RSVP", "TRUE");
        }
        e.append_multi_property(p);
    }
}

fn base_event(ev: &IcsEvent, stamp: DateTime<Utc>) -> Event {
    let mut e = Event::new();
    e.append_property(Property::new("UID", &ev.uid));
    e.append_property(Property::new("SEQUENCE", ev.sequence.to_string()));
    e.append_property(Property::new("DTSTAMP", utc_stamp(stamp)));
    e.append_property(Property::new("TRANSP", "OPAQUE"));
    e.append_property(Property::new(
        "CLASS",
        if ev.private { "PRIVATE" } else { "PUBLIC" },
    ));
    e
}

fn master(ev: &IcsEvent, method: Option<Method>, stamp: DateTime<Utc>) -> Event {
    let mut e = base_event(ev, stamp);
    let (start, end) = match ev.recurrence_id {
        // One occurrence of a series: its own times.
        Some(o) => (o, o + (ev.ends_at - ev.starts_at)),
        None => (ev.starts_at, ev.ends_at),
    };
    let series = ev.rrule.is_some() && ev.recurrence_id.is_none();
    e.append_property(time_property("DTSTART", ev, start, !series));
    e.append_property(time_property("DTEND", ev, end, !series));
    match ev.recurrence_id {
        Some(o) => {
            e.append_property(time_property("RECURRENCE-ID", ev, o, true));
        }
        None => {
            if let Some(rule) = &ev.rrule {
                e.append_property(Property::new(
                    "RRULE",
                    rule_for_file(rule, ev.all_day, ev.tz),
                ));
                for x in &ev.exdates {
                    e.append_multi_property(time_property("EXDATE", ev, *x, true));
                }
            }
        }
    }
    texts(
        &mut e,
        &ev.title,
        &ev.description,
        &ev.location,
        &ev.online_url,
    );
    people(&mut e, ev, method);
    e.append_property(Property::new(
        "STATUS",
        if ev.cancelled || method == Some(Method::Cancel) {
            "CANCELLED"
        } else {
            "CONFIRMED"
        },
    ));
    e.done()
}

fn override_event(
    ev: &IcsEvent,
    o: &Override,
    method: Option<Method>,
    stamp: DateTime<Utc>,
) -> Event {
    let mut e = base_event(ev, stamp);
    e.append_property(time_property("RECURRENCE-ID", ev, o.recurrence_id, true));
    e.append_property(time_property("DTSTART", ev, o.starts_at, true));
    e.append_property(time_property("DTEND", ev, o.ends_at, true));
    texts(&mut e, &o.title, &o.description, &o.location, &o.online_url);
    people(&mut e, ev, method);
    e.append_property(Property::new("STATUS", "CONFIRMED"));
    e.done()
}

/// The VEVENTs of one meeting: the series (or the one occurrence) and, for an invitation or the
/// feed, its changed occurrences.
fn vevents(ev: &IcsEvent, method: Option<Method>, stamp: DateTime<Utc>) -> Vec<Event> {
    let mut out = vec![master(ev, method, stamp)];
    if ev.recurrence_id.is_none() && ev.rrule.is_some() && method != Some(Method::Cancel) {
        for o in &ev.overrides {
            out.push(override_event(ev, o, method, stamp));
        }
    }
    out
}

/// A complete calendar file. `method` is absent for the feed; `name` names the feed.
pub fn calendar(
    method: Option<Method>,
    name: Option<&str>,
    events: &[IcsEvent],
    stamp: DateTime<Utc>,
) -> String {
    let mut cal = icalendar::Calendar::empty();
    cal.append_property(Property::new("VERSION", "2.0"));
    cal.append_property(Property::new("PRODID", PRODID));
    cal.append_property(Property::new("CALSCALE", "GREGORIAN"));
    if let Some(m) = method {
        cal.append_property(Property::new("METHOD", m.as_str()));
    }
    if let Some(n) = name {
        cal.append_property(Property::new("X-WR-CALNAME", n));
    }
    for ev in events {
        for e in vevents(ev, method, stamp) {
            cal.push(e);
        }
    }
    let text = cal.to_string();
    // icalendar has no VTIMEZONE builder (and adds DTSTAMP/UID to any component it writes), so
    // the zones are written here and put before the first event.
    // The years each zone is used in: from the first start to the last end, and for a series
    // that keeps going, ZONE_YEARS_AHEAD past the later of its start and now.
    let mut zones: Vec<(Tz, i32, i32)> = Vec::new();
    for ev in events.iter().filter(|e| !e.all_day && !is_utc(e.tz)) {
        // A moved occurrence can be moved before the series starts: its year counts too, as
        // does the original start its RECURRENCE-ID names.
        let first = ev
            .overrides
            .iter()
            .flat_map(|o| [o.starts_at, o.recurrence_id])
            .chain([ev.starts_at])
            .map(|t| to_local(ev.tz, t).year())
            .min()
            .unwrap_or_default();
        let mut last = ev
            .overrides
            .iter()
            .map(|o| o.ends_at)
            .chain([ev.ends_at])
            .map(|t| to_local(ev.tz, t).year())
            .max()
            .unwrap_or(first);
        if ev.rrule.is_some() && ev.recurrence_id.is_none() {
            last = last.max(stamp.year()) + ZONE_YEARS_AHEAD;
        }
        match zones.iter_mut().find(|(z, _, _)| *z == ev.tz) {
            Some((_, a, b)) => {
                *a = (*a).min(first);
                *b = (*b).max(last);
            }
            None => zones.push((ev.tz, first, last)),
        }
    }
    if zones.is_empty() {
        return text;
    }
    let block: String = zones
        .iter()
        .map(|(z, a, b)| vtimezone(*z, *a, *b))
        .collect();
    match text.find("BEGIN:VEVENT") {
        Some(i) => format!("{}{}{}", &text[..i], block, &text[i..]),
        None => text.replacen("END:VCALENDAR", &format!("{block}END:VCALENDAR"), 1),
    }
}

// ---------------------------------------------------------------------------------------------
// VTIMEZONE
// ---------------------------------------------------------------------------------------------

fn offset_at(tz: Tz, t: DateTime<Utc>) -> i32 {
    tz.offset_from_utc_datetime(&t.naive_utc())
        .fix()
        .local_minus_utc()
}

fn offset_text(seconds: i32) -> String {
    let sign = if seconds < 0 { '-' } else { '+' };
    let s = seconds.abs();
    let (h, m, sec) = (s / 3600, (s % 3600) / 60, s % 60);
    if sec == 0 {
        format!("{sign}{h:02}{m:02}")
    } else {
        format!("{sign}{h:02}{m:02}{sec:02}")
    }
}

struct Transition {
    /// The instant the offset changes.
    at: DateTime<Utc>,
    from: i32,
    to: i32,
}

impl Transition {
    fn copy(&self) -> Transition {
        Transition {
            at: self.at,
            from: self.from,
            to: self.to,
        }
    }
}

/// The changes of offset of `tz` during `year`.
fn transitions(tz: Tz, year: i32) -> Vec<Transition> {
    let start = Utc
        .with_ymd_and_hms(year, 1, 1, 0, 0, 0)
        .single()
        .expect("valid");
    let end = Utc
        .with_ymd_and_hms(year + 1, 1, 1, 0, 0, 0)
        .single()
        .expect("valid");
    let mut out = Vec::new();
    let mut t = start;
    let mut cur = offset_at(tz, t);
    while t < end {
        let next = t + Duration::hours(1);
        let o = offset_at(tz, next);
        if o != cur {
            // Find the minute inside the hour.
            let (mut lo, mut hi) = (t, next);
            while hi - lo > Duration::minutes(1) {
                let mid = lo + (hi - lo) / 2;
                if offset_at(tz, mid) == cur {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            out.push(Transition {
                at: hi,
                from: cur,
                to: o,
            });
            cur = o;
        }
        t = next;
    }
    out
}

fn weekday_code(w: Weekday) -> &'static str {
    match w {
        Weekday::Mon => "MO",
        Weekday::Tue => "TU",
        Weekday::Wed => "WE",
        Weekday::Thu => "TH",
        Weekday::Fri => "FR",
        Weekday::Sat => "SA",
        Weekday::Sun => "SU",
    }
}

fn days_in_month(year: i32, month: u32) -> u32 {
    let next = if month == 12 {
        NaiveDate::from_ymd_opt(year + 1, 1, 1)
    } else {
        NaiveDate::from_ymd_opt(year, month + 1, 1)
    }
    .expect("valid");
    (next - Duration::days(1)).day()
}

/// The `n`-th (from 1, or -1 for the last) `weekday` of the month.
fn nth_weekday(year: i32, month: u32, weekday: Weekday, n: i32) -> NaiveDate {
    if n < 0 {
        let last = NaiveDate::from_ymd_opt(year, month, days_in_month(year, month)).expect("valid");
        let back = (7 + last.weekday().num_days_from_monday() as i64
            - weekday.num_days_from_monday() as i64)
            % 7;
        last - Duration::days(back)
    } else {
        let first = NaiveDate::from_ymd_opt(year, month, 1).expect("valid");
        let ahead = (7 + weekday.num_days_from_monday() as i64
            - first.weekday().num_days_from_monday() as i64)
            % 7;
        first + Duration::days(ahead + 7 * i64::from(n - 1))
    }
}

/// How many years past now (or past its start) the zone rules of a repeating meeting are written.
const ZONE_YEARS_AHEAD: i32 = 10;

/// One yearly change of offset: "the last Sunday of March at 02:00, from +0100 to +0200".
#[derive(Debug, Clone, PartialEq)]
struct Rule {
    daylight: bool,
    month: u32,
    /// From 1, or -1 for the last.
    n: i32,
    weekday: Weekday,
    /// The local time before the change.
    time: chrono::NaiveTime,
    from: i32,
    to: i32,
    name: Option<String>,
}

/// The rules of one year: its changes of offset, or one offset all year.
#[derive(Debug, Clone, PartialEq)]
enum YearRules {
    Fixed { offset: i32, name: Option<String> },
    Changes(Vec<Rule>),
}

fn year_rules(tz: Tz, year: i32) -> (YearRules, Vec<Transition>) {
    let changes = transitions(tz, year);
    if changes.is_empty() {
        let t = Utc
            .with_ymd_and_hms(year, 7, 1, 0, 0, 0)
            .single()
            .expect("valid");
        let off = tz.offset_from_utc_datetime(&t.naive_utc());
        let rules = YearRules::Fixed {
            offset: off.fix().local_minus_utc(),
            name: off.abbreviation().map(str::to_string),
        };
        return (rules, changes);
    }
    let rules = changes
        .iter()
        .map(|c| {
            let after = tz.offset_from_utc_datetime(&c.at.naive_utc());
            let local = c.at.naive_utc() + Duration::seconds(i64::from(c.from));
            let d = local.date();
            let n = if d.day() + 7 > days_in_month(d.year(), d.month()) {
                -1
            } else {
                ((d.day() - 1) / 7 + 1) as i32
            };
            Rule {
                daylight: !after.dst_offset().is_zero(),
                month: d.month(),
                n,
                weekday: d.weekday(),
                time: local.time(),
                from: c.from,
                to: c.to,
                name: after.abbreviation().map(str::to_string),
            }
        })
        .collect();
    (YearRules::Changes(rules), changes)
}

/// A VTIMEZONE for `tz` covering the years `first` to `last`. Years with the same rules share
/// one set of yearly observances ("the last Sunday of March at 02:00"); a set that a later
/// change of rules replaces ends with an UNTIL, and the next starts at its first change. The
/// first set is anchored in 1970, as calendar programs do. A year without changes is one fixed
/// offset.
pub fn vtimezone(tz: Tz, first: i32, last: i32) -> String {
    let mut out = format!("BEGIN:VTIMEZONE\r\nTZID:{}\r\n", tz.name());
    // (rules, first year, its changes, last year's changes)
    let mut groups: Vec<(YearRules, i32, Vec<Transition>, Vec<Transition>)> = Vec::new();
    for year in first..=last.max(first) {
        let (rules, changes) = year_rules(tz, year);
        match groups.last_mut() {
            Some(g) if g.0 == rules => g.3 = changes,
            _ => {
                let copy = changes.iter().map(Transition::copy).collect();
                groups.push((rules, year, changes, copy));
            }
        }
    }
    let count = groups.len();
    for (gi, (rules, year, first_changes, last_changes)) in groups.iter().enumerate() {
        let ends = gi + 1 < count;
        match rules {
            YearRules::Fixed { offset, name } => {
                let begin = if gi == 0 {
                    "19700101T000000".to_string()
                } else {
                    local_stamp(
                        NaiveDate::from_ymd_opt(*year, 1, 1)
                            .expect("valid")
                            .and_hms_opt(0, 0, 0)
                            .expect("valid"),
                    )
                };
                let from = if gi == 0 {
                    *offset
                } else {
                    let before = Utc
                        .with_ymd_and_hms(*year, 1, 1, 0, 0, 0)
                        .single()
                        .expect("valid")
                        - Duration::days(1);
                    offset_at(tz, before)
                };
                out.push_str(&format!("BEGIN:STANDARD\r\nDTSTART:{begin}\r\n"));
                out.push_str(&format!(
                    "TZOFFSETFROM:{}\r\nTZOFFSETTO:{}\r\n",
                    offset_text(from),
                    offset_text(*offset)
                ));
                if let Some(name) = name {
                    out.push_str(&format!("TZNAME:{name}\r\n"));
                }
                out.push_str("END:STANDARD\r\n");
            }
            YearRules::Changes(list) => {
                for (i, r) in list.iter().enumerate() {
                    let kind = if r.daylight { "DAYLIGHT" } else { "STANDARD" };
                    let begin = if gi == 0 {
                        nth_weekday(1970, r.month, r.weekday, r.n).and_time(r.time)
                    } else {
                        first_changes[i].at.naive_utc() + Duration::seconds(i64::from(r.from))
                    };
                    let until = if ends {
                        format!(";UNTIL={}", utc_stamp(last_changes[i].at))
                    } else {
                        String::new()
                    };
                    out.push_str(&format!("BEGIN:{kind}\r\n"));
                    out.push_str(&format!("DTSTART:{}\r\n", local_stamp(begin)));
                    out.push_str(&format!(
                        "RRULE:FREQ=YEARLY;BYMONTH={};BYDAY={}{}{until}\r\n",
                        r.month,
                        r.n,
                        weekday_code(r.weekday)
                    ));
                    out.push_str(&format!(
                        "TZOFFSETFROM:{}\r\nTZOFFSETTO:{}\r\n",
                        offset_text(r.from),
                        offset_text(r.to)
                    ));
                    if let Some(name) = &r.name {
                        out.push_str(&format!("TZNAME:{name}\r\n"));
                    }
                    out.push_str(&format!("END:{kind}\r\n"));
                }
            }
        }
    }
    out.push_str("END:VTIMEZONE\r\n");
    out
}

// ---------------------------------------------------------------------------------------------
// Answers (METHOD:REPLY)
// ---------------------------------------------------------------------------------------------

/// What an attendee's calendar program answered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reply {
    pub uid: String,
    /// The attendee the answer is from, lower case, without `mailto:`.
    pub attendee: Option<String>,
    /// `None` for a PARTSTAT the calendar does not keep (DELEGATED, ...).
    pub response: Option<AttendeeResponse>,
    pub sequence: Option<i32>,
    /// The answer is about one occurrence only.
    pub recurrence_id: bool,
    /// When the attendee's program wrote the answer (DTSTAMP, UTC); orders answers that arrive
    /// out of order.
    pub stamp: Option<DateTime<Utc>>,
}

/// Reads a `METHOD:REPLY` calendar; `None` for anything else.
pub fn parse_reply(text: &str) -> Option<Reply> {
    let unfolded = icalendar::parser::unfold(text);
    let cal = icalendar::parser::read_calendar(&unfolded).ok()?;
    let method = cal
        .properties
        .iter()
        .find(|p| p.name.as_str().eq_ignore_ascii_case("METHOD"))?;
    if !method.val.as_str().trim().eq_ignore_ascii_case("REPLY") {
        return None;
    }
    let ev = cal
        .components
        .iter()
        .find(|c| c.name.as_str().eq_ignore_ascii_case("VEVENT"))?;
    let prop = |name: &str| {
        ev.properties
            .iter()
            .find(|p| p.name.as_str().eq_ignore_ascii_case(name))
    };
    let uid = prop("UID")?.val.as_str().trim().to_string();
    if uid.is_empty() {
        return None;
    }
    let attendee = prop("ATTENDEE");
    let email = attendee.map(|a| {
        let v = a.val.as_str().trim();
        let v = v
            .get(..7)
            .filter(|p| p.eq_ignore_ascii_case("mailto:"))
            .map_or(v, |_| &v[7..]);
        v.trim().to_lowercase()
    });
    let response = attendee.and_then(|a| {
        let p = a
            .params
            .iter()
            .find(|p| p.key.as_str().eq_ignore_ascii_case("PARTSTAT"))?;
        match p
            .val
            .as_ref()?
            .as_str()
            .trim()
            .to_ascii_uppercase()
            .as_str()
        {
            "ACCEPTED" => Some(AttendeeResponse::Accepted),
            "DECLINED" => Some(AttendeeResponse::Declined),
            "TENTATIVE" => Some(AttendeeResponse::Tentative),
            "NEEDS-ACTION" => Some(AttendeeResponse::NeedsAction),
            _ => None,
        }
    });
    let stamp = prop("DTSTAMP").and_then(|p| {
        NaiveDateTime::parse_from_str(p.val.as_str().trim(), "%Y%m%dT%H%M%SZ")
            .ok()
            .map(|n| Utc.from_utc_datetime(&n))
    });
    Some(Reply {
        stamp,
        uid,
        attendee: email.filter(|e| e.contains('@')),
        response,
        sequence: prop("SEQUENCE").and_then(|p| p.val.as_str().trim().parse().ok()),
        recurrence_id: prop("RECURRENCE-ID").is_some(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn utc(s: &str) -> DateTime<Utc> {
        DateTime::parse_from_rfc3339(s).unwrap().with_timezone(&Utc)
    }

    fn event() -> IcsEvent {
        IcsEvent {
            uid: "0190-abc@tradocraft".into(),
            sequence: 2,
            title: "Review, Q2; plan".into(),
            description: "Line one\nLine two".into(),
            location: "Room 1".into(),
            online_url: "https://meet.example/x".into(),
            starts_at: utc("2027-04-06T08:00:00Z"),
            ends_at: utc("2027-04-06T09:00:00Z"),
            all_day: false,
            tz: chrono_tz::Europe::Brussels,
            rrule: None,
            private: false,
            cancelled: false,
            organizer: Some(Party {
                name: "Ann \"the boss\" Smith".into(),
                email: "office@company.example".into(),
            }),
            attendees: vec![
                IcsAttendee {
                    party: Party {
                        name: "Jan Peeters".into(),
                        email: "jan@alpha.example".into(),
                    },
                    role: AttendeeRole::Required,
                    response: AttendeeResponse::NeedsAction,
                },
                IcsAttendee {
                    party: Party {
                        name: String::new(),
                        email: "guest@free.example".into(),
                    },
                    role: AttendeeRole::Optional,
                    response: AttendeeResponse::Accepted,
                },
            ],
            exdates: Vec::new(),
            overrides: Vec::new(),
            recurrence_id: None,
        }
    }

    fn stamp() -> DateTime<Utc> {
        utc("2027-04-01T12:00:00Z")
    }

    type Parsed = Vec<(String, Vec<(String, String)>, String)>;

    /// The properties of the `n`-th component named `name`, unescaped, through the parser.
    fn props(text: &str, name: &str, n: usize) -> Parsed {
        let unfolded = icalendar::parser::unfold(text);
        let cal = icalendar::parser::read_calendar(&unfolded).unwrap();
        let c = cal
            .components
            .iter()
            .filter(|c| c.name.as_str() == name)
            .nth(n)
            .unwrap_or_else(|| panic!("no {name} #{n} in\n{text}"));
        c.properties
            .iter()
            .map(|p| {
                (
                    p.name.as_str().to_string(),
                    p.params
                        .iter()
                        .map(|x| {
                            (
                                x.key.as_str().to_string(),
                                x.val
                                    .as_ref()
                                    .map(|v| v.as_str().to_string())
                                    .unwrap_or_default(),
                            )
                        })
                        .collect(),
                    p.val.as_str().to_string(),
                )
            })
            .collect()
    }

    fn value(p: &Parsed, key: &str) -> Option<String> {
        p.iter()
            .find(|(k, _, _)| k == key)
            .map(|(_, _, v)| v.clone())
    }

    fn param(p: &Parsed, key: &str, param: &str) -> Option<String> {
        p.iter()
            .find(|(k, _, _)| k == key)
            .and_then(|(_, ps, _)| ps.iter().find(|(k, _)| k == param))
            .map(|(_, v)| v.clone())
    }

    fn count(text: &str, needle: &str) -> usize {
        text.matches(needle).count()
    }

    #[test]
    fn an_invitation_has_what_outlook_and_gmail_need() {
        let text = calendar(Some(Method::Request), None, &[event()], stamp());
        assert!(text.starts_with("BEGIN:VCALENDAR\r\n"), "{text}");
        assert!(text.ends_with("END:VCALENDAR\r\n"));
        // Every line ends in CRLF and none is longer than 75 octets.
        for line in text.split("\r\n") {
            assert!(line.len() <= 75, "{line}");
            assert!(!line.contains('\n'));
        }
        let unfolded = icalendar::parser::unfold(&text);
        let cal = icalendar::parser::read_calendar(&unfolded).unwrap();
        let method = cal.properties.iter().find(|p| p.name.as_str() == "METHOD");
        assert_eq!(method.unwrap().val.as_str(), "REQUEST");
        let e = props(&text, "VEVENT", 0);
        assert_eq!(value(&e, "UID").unwrap(), "0190-abc@tradocraft");
        assert_eq!(value(&e, "SEQUENCE").unwrap(), "2");
        assert_eq!(value(&e, "DTSTAMP").unwrap(), "20270401T120000Z");
        assert_eq!(value(&e, "DTSTART").unwrap(), "20270406T100000");
        assert_eq!(param(&e, "DTSTART", "TZID").unwrap(), "Europe/Brussels");
        assert_eq!(value(&e, "DTEND").unwrap(), "20270406T110000");
        assert_eq!(value(&e, "STATUS").unwrap(), "CONFIRMED");
        assert_eq!(
            value(&e, "ORGANIZER").unwrap(),
            "mailto:office@company.example"
        );
        assert_eq!(param(&e, "ORGANIZER", "CN").unwrap(), "Ann the boss Smith");
        // Text is escaped on the way out.
        assert!(unfolded.contains("SUMMARY:Review\\, Q2\\; plan"));
        assert!(unfolded.contains("Line one\\nLine two\\n\\nhttps://meet.example/x"));
        assert_eq!(count(&text, "ATTENDEE"), 2);
        assert!(unfolded.contains(
            "ATTENDEE;CN=Jan Peeters;CUTYPE=INDIVIDUAL;PARTSTAT=NEEDS-ACTION;ROLE=REQ-PARTICIPANT;RSVP=TRUE:mailto:jan@alpha.example"
        ), "{unfolded}");
        assert!(unfolded.contains(
            "ATTENDEE;CUTYPE=INDIVIDUAL;PARTSTAT=ACCEPTED;ROLE=OPT-PARTICIPANT;RSVP=TRUE:mailto:guest@free.example"
        ));
        // The zone the times are in is described.
        let z = props(&text, "VTIMEZONE", 0);
        assert_eq!(value(&z, "TZID").unwrap(), "Europe/Brussels");
        assert!(text.find("BEGIN:VTIMEZONE").unwrap() < text.find("BEGIN:VEVENT").unwrap());
    }

    #[test]
    fn the_brussels_zone_has_its_summer_and_winter_rules() {
        let z = vtimezone(chrono_tz::Europe::Brussels, 2027, 2027);
        assert!(z.contains(
            "BEGIN:DAYLIGHT\r\nDTSTART:19700329T020000\r\nRRULE:FREQ=YEARLY;BYMONTH=3;BYDAY=-1SU\r\nTZOFFSETFROM:+0100\r\nTZOFFSETTO:+0200\r\nTZNAME:CEST\r\nEND:DAYLIGHT"
        ), "{z}");
        assert!(z.contains(
            "BEGIN:STANDARD\r\nDTSTART:19701025T030000\r\nRRULE:FREQ=YEARLY;BYMONTH=10;BYDAY=-1SU\r\nTZOFFSETFROM:+0200\r\nTZOFFSETTO:+0100\r\nTZNAME:CET\r\nEND:STANDARD"
        ), "{z}");
        // New York: second Sunday of March, first Sunday of November.
        let ny = vtimezone(chrono_tz::America::New_York, 2027, 2027);
        assert!(ny.contains("RRULE:FREQ=YEARLY;BYMONTH=3;BYDAY=2SU"), "{ny}");
        assert!(
            ny.contains("RRULE:FREQ=YEARLY;BYMONTH=11;BYDAY=1SU"),
            "{ny}"
        );
        assert!(ny.contains("DTSTART:19700308T020000"), "{ny}");
        // A zone without summer time has one fixed offset.
        let tokyo = vtimezone(chrono_tz::Asia::Tokyo, 2027, 2027);
        assert!(
            tokyo.contains("TZOFFSETFROM:+0900\r\nTZOFFSETTO:+0900"),
            "{tokyo}"
        );
        assert_eq!(count(&tokyo, "BEGIN:STANDARD"), 1);
        assert_eq!(count(&tokyo, "BEGIN:DAYLIGHT"), 0);
        // Half-hour offsets.
        assert!(vtimezone(chrono_tz::Asia::Kolkata, 2027, 2027).contains("+0530"));
    }

    #[test]
    fn a_change_of_the_zone_rules_ends_the_old_rules_and_starts_the_new() {
        // The United States moved summer time in 2007: April/October before, March/November
        // after. A series from 2006 must carry both, the old ending with an UNTIL.
        let ny = vtimezone(chrono_tz::America::New_York, 2006, 2008);
        assert!(
            ny.contains("RRULE:FREQ=YEARLY;BYMONTH=4;BYDAY=1SU;UNTIL=20060402T070000Z"),
            "{ny}"
        );
        assert!(
            ny.contains("RRULE:FREQ=YEARLY;BYMONTH=10;BYDAY=-1SU;UNTIL=20061029T060000Z"),
            "{ny}"
        );
        assert!(
            ny.contains("DTSTART:20070311T020000\r\nRRULE:FREQ=YEARLY;BYMONTH=3;BYDAY=2SU\r\n"),
            "{ny}"
        );
        assert!(
            ny.contains("DTSTART:20071104T020000\r\nRRULE:FREQ=YEARLY;BYMONTH=11;BYDAY=1SU\r\n"),
            "{ny}"
        );
        assert_eq!(count(&ny, "BEGIN:DAYLIGHT"), 2);
        // A series written now covers ten years ahead in one set while the rules hold.
        let ev = IcsEvent {
            rrule: Some("FREQ=WEEKLY".into()),
            ..event()
        };
        let text = calendar(
            Some(Method::Request),
            None,
            &[ev],
            utc("2027-01-01T00:00:00Z"),
        );
        assert_eq!(count(&text, "BEGIN:DAYLIGHT"), 1, "{text}");
    }

    #[test]
    fn a_time_in_the_repeated_hour_is_written_in_utc() {
        // 7 November 2027, New York: 01:30 happens at 05:30Z (EDT) and again at 06:30Z (EST).
        let second = IcsEvent {
            tz: chrono_tz::America::New_York,
            starts_at: utc("2027-11-07T06:30:00Z"),
            ends_at: utc("2027-11-07T07:30:00Z"),
            ..event()
        };
        let text = calendar(
            Some(Method::Request),
            None,
            &[second],
            utc("2027-01-01T00:00:00Z"),
        );
        assert!(text.contains("DTSTART:20271107T063000Z"), "{text}");
        assert!(
            text.contains("DTEND;TZID=America/New_York:20271107T023000"),
            "{text}"
        );
        let first = IcsEvent {
            tz: chrono_tz::America::New_York,
            starts_at: utc("2027-11-07T05:30:00Z"),
            ends_at: utc("2027-11-07T06:00:00Z"),
            ..event()
        };
        let text = calendar(
            Some(Method::Request),
            None,
            &[first],
            utc("2027-01-01T00:00:00Z"),
        );
        assert!(
            text.contains("DTSTART;TZID=America/New_York:20271107T013000"),
            "{text}"
        );
    }

    /// The rules in the VTIMEZONE give the same instants as the zone database for every
    /// occurrence of a weekly series across both changes of the clock.
    #[test]
    fn a_weekly_series_across_daylight_saving_keeps_its_local_time() {
        let mut ev = event();
        ev.rrule = Some("FREQ=WEEKLY;BYDAY=TU;COUNT=40".into());
        // 2027-03-23 is a Tuesday, still winter time: 10:00 local is 09:00Z.
        ev.starts_at = utc("2027-03-23T09:00:00Z");
        ev.ends_at = utc("2027-03-23T10:00:00Z");
        let text = calendar(Some(Method::Request), None, &[ev], stamp());
        let e = props(&text, "VEVENT", 0);
        assert_eq!(value(&e, "DTSTART").unwrap(), "20270323T100000");
        assert_eq!(value(&e, "RRULE").unwrap(), "FREQ=WEEKLY;BYDAY=TU;COUNT=40");
        // Expand the file's own RRULE with the file's VTIMEZONE semantics: the local time is the
        // same, the offset follows the zone (checked against the zone database).
        let tz = chrono_tz::Europe::Brussels;
        let start = tz.with_ymd_and_hms(2027, 3, 23, 10, 0, 0).unwrap();
        let set: rrule::RRuleSet = format!(
            "DTSTART;TZID=Europe/Brussels:20270323T100000\nRRULE:{}",
            value(&e, "RRULE").unwrap()
        )
        .parse()
        .unwrap();
        let occ = set.all(100).dates;
        assert_eq!(occ.len(), 40);
        assert_eq!(occ[0].naive_utc(), start.naive_utc());
        // The first after the spring change is 10:00 CEST = 08:00Z; after autumn 10:00 CET = 09:00Z.
        assert_eq!(occ[1].with_timezone(&Utc), utc("2027-03-30T08:00:00Z"));
        let nov = occ
            .iter()
            .find(|d| d.date_naive() == NaiveDate::from_ymd_opt(2027, 11, 2).unwrap())
            .unwrap();
        assert_eq!(nov.with_timezone(&Utc), utc("2027-11-02T09:00:00Z"));
        // The VTIMEZONE says the same: summer offset from the last Sunday of March.
        let unfolded = icalendar::parser::unfold(&text);
        let cal = icalendar::parser::read_calendar(&unfolded).unwrap();
        let zone = cal
            .components
            .iter()
            .find(|c| c.name.as_str() == "VTIMEZONE")
            .unwrap();
        let daylight = zone
            .components
            .iter()
            .find(|c| c.name.as_str() == "DAYLIGHT")
            .unwrap();
        assert_eq!(
            daylight.find_prop("TZOFFSETTO").unwrap().val.as_str(),
            "+0200"
        );
    }

    #[test]
    fn exceptions_become_exdates_and_recurrence_ids() {
        let mut ev = event();
        ev.rrule = Some("FREQ=WEEKLY;BYDAY=TU;UNTIL=20270601T215959Z".into());
        ev.exdates = vec![utc("2027-04-13T08:00:00Z")];
        ev.overrides = vec![Override {
            recurrence_id: utc("2027-04-20T08:00:00Z"),
            starts_at: utc("2027-04-20T12:00:00Z"),
            ends_at: utc("2027-04-20T13:30:00Z"),
            title: "Review (moved)".into(),
            description: String::new(),
            location: "Room 2".into(),
            online_url: String::new(),
        }];
        let text = calendar(Some(Method::Request), None, &[ev], stamp());
        let m = props(&text, "VEVENT", 0);
        assert_eq!(value(&m, "EXDATE").unwrap(), "20270413T100000");
        assert_eq!(param(&m, "EXDATE", "TZID").unwrap(), "Europe/Brussels");
        assert_eq!(
            value(&m, "RRULE").unwrap(),
            "FREQ=WEEKLY;BYDAY=TU;UNTIL=20270601T215959Z"
        );
        let o = props(&text, "VEVENT", 1);
        assert_eq!(value(&o, "UID").unwrap(), "0190-abc@tradocraft");
        assert_eq!(value(&o, "RECURRENCE-ID").unwrap(), "20270420T100000");
        assert_eq!(
            param(&o, "RECURRENCE-ID", "TZID").unwrap(),
            "Europe/Brussels"
        );
        assert_eq!(value(&o, "DTSTART").unwrap(), "20270420T140000");
        assert_eq!(value(&o, "DTEND").unwrap(), "20270420T153000");
        assert_eq!(value(&o, "SUMMARY").unwrap(), "Review (moved)");
        assert_eq!(value(&o, "LOCATION").unwrap(), "Room 2");
        assert_eq!(value(&o, "SEQUENCE").unwrap(), "2");
        assert!(value(&o, "RRULE").is_none());
    }

    #[test]
    fn all_day_meetings_are_dates_and_the_end_is_exclusive() {
        let mut ev = event();
        ev.all_day = true;
        // 6 and 7 April in Brussels: local midnight to local midnight after the last day.
        ev.starts_at = utc("2027-04-05T22:00:00Z");
        ev.ends_at = utc("2027-04-07T22:00:00Z");
        // A split series' end as the calendar stores it (UTC) becomes a date.
        ev.rrule = Some("FREQ=MONTHLY;UNTIL=20270905T215959Z".into());
        ev.exdates = vec![utc("2027-05-05T22:00:00Z")];
        let text = calendar(Some(Method::Request), None, &[ev], stamp());
        let e = props(&text, "VEVENT", 0);
        assert_eq!(value(&e, "DTSTART").unwrap(), "20270406");
        assert_eq!(param(&e, "DTSTART", "VALUE").unwrap(), "DATE");
        assert_eq!(value(&e, "DTEND").unwrap(), "20270408");
        assert_eq!(param(&e, "DTEND", "VALUE").unwrap(), "DATE");
        assert_eq!(value(&e, "EXDATE").unwrap(), "20270506");
        assert_eq!(value(&e, "RRULE").unwrap(), "FREQ=MONTHLY;UNTIL=20270905");
        // No time zone is needed for dates.
        assert!(!text.contains("VTIMEZONE"));
    }

    #[test]
    fn until_takes_the_form_of_the_start() {
        let tz = chrono_tz::Europe::Brussels;
        assert_eq!(
            rule_for_file("FREQ=DAILY;UNTIL=20270410", false, tz),
            "FREQ=DAILY;UNTIL=20270410T215959Z"
        );
        assert_eq!(
            rule_for_file("FREQ=DAILY;UNTIL=20270410T120000", false, tz),
            "FREQ=DAILY;UNTIL=20270410T100000Z"
        );
        assert_eq!(
            rule_for_file("FREQ=DAILY;UNTIL=20270410T120000Z", false, tz),
            "FREQ=DAILY;UNTIL=20270410T120000Z"
        );
        assert_eq!(
            rule_for_file("FREQ=DAILY;COUNT=3", true, tz),
            "FREQ=DAILY;COUNT=3"
        );
    }

    #[test]
    fn a_cancellation_names_the_meeting_or_the_one_occurrence() {
        let mut ev = event();
        ev.cancelled = true;
        ev.sequence = 3;
        let text = calendar(Some(Method::Cancel), None, &[ev.clone()], stamp());
        assert!(text.contains("METHOD:CANCEL"));
        let e = props(&text, "VEVENT", 0);
        assert_eq!(value(&e, "STATUS").unwrap(), "CANCELLED");
        assert_eq!(value(&e, "SEQUENCE").unwrap(), "3");
        assert!(!text.contains("RSVP"));

        ev.cancelled = false;
        ev.rrule = Some("FREQ=DAILY;COUNT=5".into());
        ev.recurrence_id = Some(utc("2027-04-08T08:00:00Z"));
        let one = calendar(Some(Method::Cancel), None, &[ev], stamp());
        let e = props(&one, "VEVENT", 0);
        assert_eq!(value(&e, "RECURRENCE-ID").unwrap(), "20270408T100000");
        assert_eq!(value(&e, "DTSTART").unwrap(), "20270408T100000");
        assert_eq!(value(&e, "STATUS").unwrap(), "CANCELLED");
        assert!(value(&e, "RRULE").is_none());
    }

    #[test]
    fn utc_meetings_need_no_zone_and_the_feed_has_no_method() {
        let mut ev = event();
        ev.tz = chrono_tz::UTC;
        ev.organizer = None;
        ev.attendees.clear();
        ev.private = true;
        let text = calendar(None, Some("Ann"), &[ev], stamp());
        assert!(!text.contains("METHOD"));
        assert!(!text.contains("VTIMEZONE"));
        assert!(text.contains("X-WR-CALNAME:Ann"));
        let e = props(&text, "VEVENT", 0);
        assert_eq!(value(&e, "DTSTART").unwrap(), "20270406T080000Z");
        assert_eq!(value(&e, "CLASS").unwrap(), "PRIVATE");
        assert!(value(&e, "ORGANIZER").is_none());
    }

    #[test]
    fn replies_are_read_from_outlook_and_gmail() {
        // As Outlook sends it (folded, upper-case mailto, organizer included).
        let outlook = "BEGIN:VCALENDAR\r\nMETHOD:REPLY\r\nPRODID:Microsoft Exchange Server 2010\r\nVERSION:2.0\r\n\
BEGIN:VEVENT\r\nATTENDEE;PARTSTAT=ACCEPTED;CN=Jan Peeters:MAILTO:Jan@Alpha.example\r\n\
ORGANIZER;CN=Ann:mailto:office@company.example\r\nUID:0190-abc@tradocraft\r\n\
RECURRENCE-ID;TZID=Romance Standard Time:20270406T100000\r\nSEQUENCE:2\r\n\
DTSTART;TZID=Romance Standard Time:20270406T100000\r\nDTSTAMP:20270402T080000Z\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";
        let r = parse_reply(outlook).unwrap();
        assert_eq!(r.uid, "0190-abc@tradocraft");
        assert_eq!(r.attendee.as_deref(), Some("jan@alpha.example"));
        assert_eq!(r.response, Some(AttendeeResponse::Accepted));
        assert_eq!(r.sequence, Some(2));
        assert!(r.recurrence_id);

        let gmail = "BEGIN:VCALENDAR\r\nPRODID:-//Google Inc//Google Calendar 70.9054//EN\r\nVERSION:2.0\r\n\
CALSCALE:GREGORIAN\r\nMETHOD:REPLY\r\nBEGIN:VEVENT\r\nDTSTART:20270406T080000Z\r\n\
DTEND:20270406T090000Z\r\nDTSTAMP:20270402T080000Z\r\nORGANIZER;CN=Ann:mailto:office@company.example\r\n\
UID:0190-abc@tradocraft\r\nATTENDEE;CUTYPE=INDIVIDUAL;ROLE=REQ-PARTICIPANT;PARTSTAT=DECLINED;CN=guest@\r\n free.example;X-NUM-GUESTS=0:mailto:guest@free.example\r\nSEQUENCE:0\r\nSTATUS:CONFIRMED\r\n\
SUMMARY:Declined: Review\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";
        let r = parse_reply(gmail).unwrap();
        assert_eq!(r.attendee.as_deref(), Some("guest@free.example"));
        assert_eq!(r.response, Some(AttendeeResponse::Declined));
        assert_eq!(r.sequence, Some(0));
        assert!(!r.recurrence_id);

        let tentative = gmail.replace("DECLINED", "TENTATIVE");
        assert_eq!(
            parse_reply(&tentative).unwrap().response,
            Some(AttendeeResponse::Tentative)
        );
        let delegated = gmail.replace("DECLINED", "DELEGATED");
        assert_eq!(parse_reply(&delegated).unwrap().response, None);
        // An invitation or junk is not a reply.
        assert!(parse_reply(&gmail.replace("METHOD:REPLY", "METHOD:REQUEST")).is_none());
        assert!(parse_reply("not a calendar").is_none());
        let invite = calendar(Some(Method::Request), None, &[event()], stamp());
        assert!(parse_reply(&invite).is_none());
    }
    #[test]
    fn the_zone_covers_an_occurrence_moved_before_the_series() {
        // Mexico City kept summer time until 2022; the series starts in 2023 and one
        // occurrence is moved to June 2022.
        let mut ev = event();
        ev.tz = chrono_tz::America::Mexico_City;
        ev.starts_at = utc("2023-01-10T16:00:00Z");
        ev.ends_at = utc("2023-01-10T17:00:00Z");
        ev.rrule = Some("FREQ=WEEKLY;COUNT=4".into());
        let plain = calendar(Some(Method::Request), None, &[ev.clone()], stamp());
        assert!(!plain.contains("BEGIN:DAYLIGHT"), "{plain}");
        ev.overrides.push(Override {
            recurrence_id: utc("2023-01-17T16:00:00Z"),
            starts_at: utc("2022-06-01T15:00:00Z"),
            ends_at: utc("2022-06-01T16:00:00Z"),
            title: ev.title.clone(),
            description: String::new(),
            location: String::new(),
            online_url: String::new(),
        });
        let moved = calendar(Some(Method::Request), None, &[ev], stamp());
        assert!(moved.contains("BEGIN:DAYLIGHT"), "{moved}");
        assert!(moved.contains("DTSTART;TZID=America/Mexico_City:20220601T100000"));
    }
}
