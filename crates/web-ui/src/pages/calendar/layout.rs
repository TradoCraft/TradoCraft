//! Pure calendar logic: where an entry sits in a day column, and the repeat rule of the form.

use chrono::{Datelike, Days, NaiveDate, NaiveDateTime, Timelike, Weekday};

/// A timed entry (local time) cut to one day and placed next to the entries it overlaps.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Placed {
    /// Index into the slice handed to [`place_day`].
    pub index: usize,
    /// Minutes after midnight, `0..=1440`.
    pub start: i64,
    pub end: i64,
    pub column: usize,
    pub columns: usize,
}

/// Lays out the timed `(start, end)` entries (end exclusive) that fall on `day`, so that
/// overlapping entries stand side by side. Entries that only touch do not overlap.
pub fn place_day(day: NaiveDate, entries: &[(NaiveDateTime, NaiveDateTime)]) -> Vec<Placed> {
    let from = day.and_hms_opt(0, 0, 0).expect("midnight exists");
    let to = from + chrono::Duration::days(1);
    let mut cuts: Vec<(usize, i64, i64)> = entries
        .iter()
        .enumerate()
        .filter(|(_, (s, e))| *s < to && *e > from)
        .map(|(i, (s, e))| {
            let start = if *s < from {
                0
            } else {
                (*s - from).num_minutes()
            };
            let mut end = if *e > to {
                1440
            } else {
                (*e - from).num_minutes()
            };
            if end <= start {
                end = start + 1;
            }
            (i, start, end)
        })
        .collect();
    cuts.sort_by(|a, b| a.1.cmp(&b.1).then(b.2.cmp(&a.2)));

    let mut placed = Vec::new();
    let mut group: Vec<(usize, i64, i64, usize)> = Vec::new();
    let mut group_end = -1_i64;
    let mut lanes: Vec<i64> = Vec::new();

    fn flush(
        placed: &mut Vec<Placed>,
        group: &mut Vec<(usize, i64, i64, usize)>,
        lanes: &mut Vec<i64>,
    ) {
        for (index, start, end, column) in group.drain(..) {
            placed.push(Placed {
                index,
                start,
                end,
                column,
                columns: lanes.len(),
            });
        }
        lanes.clear();
    }

    for (index, start, end) in cuts {
        if !group.is_empty() && start >= group_end {
            flush(&mut placed, &mut group, &mut lanes);
            group_end = -1;
        }
        let lane = match lanes.iter().position(|e| *e <= start) {
            Some(l) => {
                lanes[l] = end;
                l
            }
            None => {
                lanes.push(end);
                lanes.len() - 1
            }
        };
        group.push((index, start, end, lane));
        group_end = group_end.max(end);
    }
    flush(&mut placed, &mut group, &mut lanes);
    placed
}

/// Monday of the week of `day`.
pub fn week_start(day: NaiveDate) -> NaiveDate {
    day - Days::new(u64::from(day.weekday().num_days_from_monday()))
}

/// How a meeting repeats, as the form edits it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Freq {
    None,
    Daily,
    Weekly,
    Monthly,
}

impl Freq {
    pub fn parse(value: &str) -> Self {
        match value {
            "daily" => Freq::Daily,
            "weekly" => Freq::Weekly,
            "monthly" => Freq::Monthly,
            _ => Freq::None,
        }
    }
}

/// How the repeat ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RepeatEnd {
    Never,
    /// Through the whole of this day (UTC stamp of its end, given by the caller).
    Until(NaiveDateTime),
    Count(u32),
}

const DAYS: [&str; 7] = ["MO", "TU", "WE", "TH", "FR", "SA", "SU"];

/// The RRULE of the form, or `None` for a meeting that does not repeat. `until` is the end of
/// the last day as a UTC instant.
pub fn build_rrule(
    freq: Freq,
    interval: u32,
    weekdays: &[Weekday],
    end: RepeatEnd,
) -> Option<String> {
    let name = match freq {
        Freq::None => return None,
        Freq::Daily => "DAILY",
        Freq::Weekly => "WEEKLY",
        Freq::Monthly => "MONTHLY",
    };
    let mut parts = vec![format!("FREQ={name}")];
    if interval > 1 {
        parts.push(format!("INTERVAL={interval}"));
    }
    if freq == Freq::Weekly && !weekdays.is_empty() {
        let mut days: Vec<usize> = weekdays
            .iter()
            .map(|d| d.num_days_from_monday() as usize)
            .collect();
        days.sort_unstable();
        days.dedup();
        let list: Vec<&str> = days.into_iter().map(|d| DAYS[d]).collect();
        parts.push(format!("BYDAY={}", list.join(",")));
    }
    match end {
        RepeatEnd::Never => {}
        RepeatEnd::Count(n) => parts.push(format!("COUNT={n}")),
        RepeatEnd::Until(at) => parts.push(format!(
            "UNTIL={:04}{:02}{:02}T{:02}{:02}{:02}Z",
            at.year(),
            at.month(),
            at.day(),
            at.hour(),
            at.minute(),
            at.second()
        )),
    }
    Some(parts.join(";"))
}

/// The `UNTIL` of a stored rule: a UTC instant (`...T085959Z`) or a floating date.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Until {
    Utc(NaiveDateTime),
    Date(NaiveDate),
}

/// What the form can show of a stored rule; a rule it cannot edit is kept as it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedRule {
    pub freq: Freq,
    pub interval: u32,
    pub weekdays: Vec<Weekday>,
    pub count: Option<u32>,
    pub until: Option<Until>,
    /// The rule, when the form cannot edit it.
    pub custom: Option<String>,
}

pub fn parse_rrule(rule: &str) -> ParsedRule {
    let custom = |rule: &str| ParsedRule {
        freq: Freq::None,
        interval: 1,
        weekdays: Vec::new(),
        count: None,
        until: None,
        custom: Some(rule.to_string()),
    };
    let mut freq = Freq::None;
    let mut interval = 1;
    let mut weekdays = Vec::new();
    let mut count = None;
    let mut until = None;
    for part in rule.split(';') {
        let Some((key, value)) = part.split_once('=') else {
            return custom(rule);
        };
        match key.to_ascii_uppercase().as_str() {
            "FREQ" => {
                freq = match value {
                    "DAILY" => Freq::Daily,
                    "WEEKLY" => Freq::Weekly,
                    "MONTHLY" => Freq::Monthly,
                    _ => return custom(rule),
                }
            }
            "INTERVAL" => match value.parse::<u32>() {
                Ok(n) if n >= 1 => interval = n,
                _ => return custom(rule),
            },
            "COUNT" => match value.parse::<u32>() {
                Ok(n) if n >= 1 => count = Some(n),
                _ => return custom(rule),
            },
            "UNTIL" => match parse_until(value) {
                Some(u) => until = Some(u),
                None => return custom(rule),
            },
            "BYDAY" => {
                for d in value.split(',') {
                    match DAYS.iter().position(|x| x.eq_ignore_ascii_case(d)) {
                        Some(i) => weekdays.push(weekday_of(i)),
                        None => return custom(rule),
                    }
                }
            }
            _ => return custom(rule),
        }
    }
    // Only a weekly rule has weekday chips in the form; any other rule with BYDAY would lose it
    // when the form builds the rule again.
    if freq == Freq::None
        || (count.is_some() && until.is_some())
        || (!weekdays.is_empty() && freq != Freq::Weekly)
    {
        return custom(rule);
    }
    ParsedRule {
        freq,
        interval,
        weekdays,
        count,
        until,
        custom: None,
    }
}

fn parse_until(value: &str) -> Option<Until> {
    if let Some(stamp) = value.strip_suffix('Z') {
        NaiveDateTime::parse_from_str(stamp, "%Y%m%dT%H%M%S")
            .ok()
            .map(Until::Utc)
    } else if value.len() == 8 {
        NaiveDate::parse_from_str(value, "%Y%m%d")
            .ok()
            .map(Until::Date)
    } else {
        None
    }
}

/// Weekday chips moved by `days` (the meeting zone's date of the start minus the device's), so
/// that a day picked on the device's calendar names the same day in the meeting's zone, where
/// the server repeats the meeting.
pub fn shift_weekdays(weekdays: &[Weekday], days: i64) -> Vec<Weekday> {
    weekdays
        .iter()
        .map(|d| {
            let i = (i64::from(d.num_days_from_monday()) + days).rem_euclid(7);
            weekday_of(i as usize)
        })
        .collect()
}

fn weekday_of(index: usize) -> Weekday {
    [
        Weekday::Mon,
        Weekday::Tue,
        Weekday::Wed,
        Weekday::Thu,
        Weekday::Fri,
        Weekday::Sat,
        Weekday::Sun,
    ][index]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(d: u32, h: u32, m: u32) -> NaiveDateTime {
        NaiveDate::from_ymd_opt(2027, 3, d)
            .unwrap()
            .and_hms_opt(h, m, 0)
            .unwrap()
    }

    #[test]
    fn overlapping_entries_share_the_width_and_touching_ones_do_not() {
        let day = NaiveDate::from_ymd_opt(2027, 3, 1).unwrap();
        let placed = place_day(
            day,
            &[
                (at(1, 9, 0), at(1, 11, 0)),
                (at(1, 10, 0), at(1, 12, 0)),
                (at(1, 10, 30), at(1, 11, 0)),
                (at(1, 13, 0), at(1, 14, 0)),
                (at(1, 14, 0), at(1, 15, 0)),
            ],
        );
        let of = |i: usize| placed.iter().find(|p| p.index == i).unwrap();
        assert_eq!(of(0).columns, 3);
        let mut cols = [of(0).column, of(1).column, of(2).column];
        cols.sort_unstable();
        assert_eq!(cols, [0, 1, 2]);
        assert_eq!((of(3).columns, of(3).column), (1, 0));
        assert_eq!((of(4).columns, of(4).column), (1, 0));
    }

    #[test]
    fn a_meeting_past_midnight_is_cut_to_each_day() {
        let entries = [(at(1, 22, 0), at(2, 2, 0))];
        let first = place_day(NaiveDate::from_ymd_opt(2027, 3, 1).unwrap(), &entries);
        assert_eq!((first[0].start, first[0].end), (22 * 60, 1440));
        let second = place_day(NaiveDate::from_ymd_opt(2027, 3, 2).unwrap(), &entries);
        assert_eq!((second[0].start, second[0].end), (0, 120));
        assert!(place_day(NaiveDate::from_ymd_opt(2027, 3, 3).unwrap(), &entries).is_empty());
    }

    #[test]
    fn a_week_starts_on_monday() {
        let thursday = NaiveDate::from_ymd_opt(2027, 3, 4).unwrap();
        assert_eq!(
            week_start(thursday),
            NaiveDate::from_ymd_opt(2027, 3, 1).unwrap()
        );
    }

    #[test]
    fn the_rule_is_built_from_the_form() {
        assert_eq!(build_rrule(Freq::None, 1, &[], RepeatEnd::Never), None);
        assert_eq!(
            build_rrule(Freq::Daily, 1, &[], RepeatEnd::Never).unwrap(),
            "FREQ=DAILY"
        );
        assert_eq!(
            build_rrule(
                Freq::Weekly,
                2,
                &[Weekday::Fri, Weekday::Mon, Weekday::Mon],
                RepeatEnd::Count(6)
            )
            .unwrap(),
            "FREQ=WEEKLY;INTERVAL=2;BYDAY=MO,FR;COUNT=6"
        );
        assert_eq!(
            build_rrule(
                Freq::Monthly,
                1,
                &[Weekday::Mon],
                RepeatEnd::Until(at(31, 22, 59))
            )
            .unwrap(),
            "FREQ=MONTHLY;UNTIL=20270331T225900Z"
        );
    }

    #[test]
    fn its_own_rules_are_read_back_and_foreign_ones_kept() {
        let p = parse_rrule("FREQ=WEEKLY;INTERVAL=2;BYDAY=TU,TH;COUNT=4");
        assert_eq!(p.freq, Freq::Weekly);
        assert_eq!(p.interval, 2);
        assert_eq!(p.weekdays, vec![Weekday::Tue, Weekday::Thu]);
        assert_eq!(p.count, Some(4));
        assert!(p.custom.is_none());
        let u = parse_rrule("FREQ=DAILY;UNTIL=20270630T215959Z");
        assert_eq!(
            u.until,
            NaiveDate::from_ymd_opt(2027, 6, 30)
                .and_then(|d| d.and_hms_opt(21, 59, 59))
                .map(Until::Utc)
        );
        let d = parse_rrule("FREQ=DAILY;UNTIL=20270630");
        assert_eq!(
            d.until,
            NaiveDate::from_ymd_opt(2027, 6, 30).map(Until::Date)
        );
        for foreign in [
            "FREQ=YEARLY",
            "FREQ=MONTHLY;BYDAY=2TU",
            "FREQ=MONTHLY;BYDAY=MO",
            "BYDAY=MO;FREQ=MONTHLY",
            "FREQ=DAILY;BYDAY=MO,TU,WE,TH,FR",
            "FREQ=DAILY;UNTIL=2027063",
            "FREQ=DAILY;BYHOUR=3",
            "nonsense",
        ] {
            assert_eq!(parse_rrule(foreign).custom.as_deref(), Some(foreign));
        }
    }

    #[test]
    fn weekday_chips_move_to_the_meeting_zone_and_back() {
        let days = [Weekday::Sun, Weekday::Wed];
        assert_eq!(shift_weekdays(&days, 1), vec![Weekday::Mon, Weekday::Thu]);
        assert_eq!(shift_weekdays(&days, -1), vec![Weekday::Sat, Weekday::Tue]);
        assert_eq!(shift_weekdays(&shift_weekdays(&days, 1), -1), days.to_vec());
        assert_eq!(shift_weekdays(&days, 0), days.to_vec());
    }
}
