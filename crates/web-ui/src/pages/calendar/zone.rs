//! The zone the calendar screens show times in: the person's own, else the company's (the
//! `effective_time_zone` of the calendar settings), and the browser's until that is known or
//! when it is not a zone this build knows. "Local" times in the calendar pages are clock times
//! of that zone.

use std::cell::Cell;

#[cfg(target_arch = "wasm32")]
use chrono::Datelike;
use chrono::{DateTime, Duration, NaiveDate, NaiveDateTime, Offset, TimeZone, Timelike, Utc};
use chrono_tz::Tz;
use leptos::prelude::*;

thread_local! {
    static VIEW_ZONE: Cell<Option<Tz>> = const { Cell::new(None) };
}

/// Sets the zone of the calendar screens; an empty or unknown name means the browser's.
/// Returns the zone in force.
pub fn set_view_zone(name: Option<&str>) -> Option<Tz> {
    let zone = name.and_then(parse_zone);
    VIEW_ZONE.with(|z| z.set(zone));
    zone
}

/// The zone of the calendar screens; `None` while it is the browser's.
pub fn view_zone() -> Option<Tz> {
    VIEW_ZONE.with(Cell::get)
}

/// An IANA zone name, trimmed; `None` when empty or unknown.
pub fn parse_zone(name: &str) -> Option<Tz> {
    let n = name.trim();
    (!n.is_empty()).then(|| n.parse().ok()).flatten()
}

/// The zones offered in the pickers, sorted: the regions of the world and `UTC`, not the old
/// aliases (`US/Pacific`, `Etc/GMT+5`) the server still accepts.
pub fn zone_names() -> Vec<&'static str> {
    const REGIONS: [&str; 10] = [
        "Africa/",
        "America/",
        "Antarctica/",
        "Arctic/",
        "Asia/",
        "Atlantic/",
        "Australia/",
        "Europe/",
        "Indian/",
        "Pacific/",
    ];
    let mut names: Vec<&'static str> = chrono_tz::TZ_VARIANTS
        .iter()
        .map(|z| z.name())
        .filter(|n| *n == "UTC" || REGIONS.iter().any(|r| n.starts_with(r)))
        .collect();
    names.sort_unstable();
    names
}

/// The instant of a clock time in `zone`, as the server reads it: a time that comes twice is
/// the first of the two; one that does not exist is read with the offset from before the
/// change, which is the same clock time after the gap.
pub fn zone_to_utc(zone: Tz, local: NaiveDateTime) -> DateTime<Utc> {
    match zone.from_local_datetime(&local) {
        chrono::LocalResult::Single(t) => t.with_timezone(&Utc),
        chrono::LocalResult::Ambiguous(first, _) => first.with_timezone(&Utc),
        chrono::LocalResult::None => {
            let before = zone
                .offset_from_utc_datetime(&(local - Duration::hours(24)))
                .fix()
                .local_minus_utc();
            DateTime::from_naive_utc_and_offset(local - Duration::seconds(i64::from(before)), Utc)
        }
    }
}

/// The clock of `zone` at `dt`, to the minute.
pub fn zone_clock(zone: Tz, dt: DateTime<Utc>) -> NaiveDateTime {
    to_minute(dt.with_timezone(&zone).naive_local())
}

fn to_minute(t: NaiveDateTime) -> NaiveDateTime {
    t.with_second(0)
        .and_then(|t| t.with_nanosecond(0))
        .unwrap_or(t)
}

/// A clock time of the calendar screens as an instant.
pub fn local_to_utc(n: NaiveDateTime) -> DateTime<Utc> {
    match view_zone() {
        Some(z) => zone_to_utc(z, n),
        None => device_to_utc(n),
    }
}

/// An instant as a clock time of the calendar screens.
pub fn utc_to_local(dt: DateTime<Utc>) -> NaiveDateTime {
    match view_zone() {
        Some(z) => zone_clock(z, dt),
        None => device_clock(dt),
    }
}

/// The calendar date of `dt` in the IANA zone `zone`; `None` for a zone this build does not
/// know.
pub fn zone_date(dt: DateTime<Utc>, zone: &str) -> Option<NaiveDate> {
    parse_zone(zone).map(|z| dt.with_timezone(&z).date_naive())
}

/// Today in the zone of the calendar screens.
pub fn view_today() -> NaiveDate {
    utc_to_local(now_utc()).date()
}

/// How far `zone` is from UTC at `at`, e.g. `UTC+01:00`.
pub fn offset_label(zone: Tz, at: DateTime<Utc>) -> String {
    let secs = zone
        .offset_from_utc_datetime(&at.naive_utc())
        .fix()
        .local_minus_utc();
    let sign = if secs < 0 { '-' } else { '+' };
    let m = secs.abs() / 60;
    format!("UTC{sign}{:02}:{:02}", m / 60, m % 60)
}

/// A time-zone field: typing filters the list of zones the browser offers under it.
#[component]
pub fn ZoneInput(
    value: RwSignal<String>,
    /// `data-target` of the input; the list is `<target>-list`.
    target: &'static str,
    #[prop(optional)] placeholder: Option<String>,
) -> impl IntoView {
    let list = format!("{target}-list");
    let now = now_utc();
    let options = zone_names()
        .into_iter()
        .map(|z| {
            let label = parse_zone(z)
                .map(|tz| offset_label(tz, now))
                .unwrap_or_default();
            view! { <option value=z>{label}</option> }
        })
        .collect_view();
    view! {
        <input class="tc-input" type="text" autocomplete="off" list=list.clone()
            placeholder=placeholder.unwrap_or_default()
            prop:value=move || value.get()
            on:input=move |ev| value.set(event_target_value(&ev))
            data-target=target />
        <datalist id=list>{options}</datalist>
    }
}

/// Whether `text` is empty or a zone this build knows: anything else is refused before saving.
pub fn zone_ok(text: &str) -> bool {
    text.trim().is_empty() || parse_zone(text).is_some()
}

#[cfg(target_arch = "wasm32")]
pub fn now_utc() -> DateTime<Utc> {
    DateTime::from_timestamp_millis(js_sys::Date::now() as i64).unwrap_or_default()
}

#[cfg(not(target_arch = "wasm32"))]
pub fn now_utc() -> DateTime<Utc> {
    let ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis();
    DateTime::from_timestamp_millis(ms as i64).unwrap_or_default()
}

#[cfg(target_arch = "wasm32")]
fn device_to_utc(n: NaiveDateTime) -> DateTime<Utc> {
    let d = js_sys::Date::new_with_year_month_day_hr_min_sec(
        n.year() as u32,
        n.month0() as i32,
        n.day() as i32,
        n.hour() as i32,
        n.minute() as i32,
        0,
    );
    DateTime::from_timestamp_millis(d.get_time() as i64).unwrap_or_default()
}

#[cfg(target_arch = "wasm32")]
fn device_clock(dt: DateTime<Utc>) -> NaiveDateTime {
    let d = js_sys::Date::new(&wasm_bindgen::JsValue::from_f64(
        dt.timestamp_millis() as f64
    ));
    NaiveDate::from_ymd_opt(d.get_full_year() as i32, d.get_month() + 1, d.get_date())
        .and_then(|date| date.and_hms_opt(d.get_hours(), d.get_minutes(), 0))
        .unwrap_or_default()
}

/// Without a browser (tests) the device's zone is UTC.
#[cfg(not(target_arch = "wasm32"))]
fn device_to_utc(n: NaiveDateTime) -> DateTime<Utc> {
    Utc.from_utc_datetime(&n)
}

#[cfg(not(target_arch = "wasm32"))]
fn device_clock(dt: DateTime<Utc>) -> NaiveDateTime {
    to_minute(dt.naive_utc())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(s: &str) -> NaiveDateTime {
        NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M").unwrap()
    }

    #[test]
    fn clock_times_of_the_zone_follow_its_changes_like_the_server() {
        let z: Tz = "Europe/Brussels".parse().unwrap();
        let utc = |s| Utc.from_utc_datetime(&at(s));
        assert_eq!(
            zone_to_utc(z, at("2027-07-01 09:30")),
            utc("2027-07-01 07:30")
        );
        assert_eq!(
            zone_clock(z, utc("2027-01-05 08:00")),
            at("2027-01-05 09:00")
        );
        // Twice: the first. Skipped: the same clock time after the gap.
        assert_eq!(
            zone_to_utc(z, at("2027-10-31 02:30")),
            utc("2027-10-31 00:30")
        );
        assert_eq!(
            zone_clock(z, zone_to_utc(z, at("2027-03-28 02:30"))),
            at("2027-03-28 03:30")
        );
    }

    #[test]
    fn the_view_zone_decides_what_local_means() {
        set_view_zone(Some("America/New_York"));
        let instant = Utc.from_utc_datetime(&at("2027-03-02 14:00"));
        assert_eq!(utc_to_local(instant), at("2027-03-02 09:00"));
        assert_eq!(local_to_utc(at("2027-03-02 09:00")), instant);
        // Unknown or empty: the browser's (UTC without one).
        assert_eq!(set_view_zone(Some("Mars/Olympus")), None);
        assert_eq!(utc_to_local(instant), at("2027-03-02 14:00"));
        set_view_zone(Some(" "));
        assert_eq!(view_zone(), None);
    }

    #[test]
    fn only_known_zones_or_nothing_pass() {
        assert!(zone_ok("") && zone_ok("  ") && zone_ok("Europe/Brussels") && zone_ok(" UTC "));
        assert!(!zone_ok("Europe/Brusels") && !zone_ok("Brussels"));
    }

    #[test]
    fn zones_offered_dates_and_offsets() {
        let names = zone_names();
        assert!(names.contains(&"Europe/Brussels") && names.contains(&"UTC"));
        assert!(!names.contains(&"US/Pacific") && !names.contains(&"Etc/GMT+5"));
        assert!(names.windows(2).all(|w| w[0] < w[1]));
        let instant = Utc.from_utc_datetime(&at("2027-03-02 03:00"));
        assert_eq!(
            zone_date(instant, "America/Los_Angeles"),
            NaiveDate::from_ymd_opt(2027, 3, 1)
        );
        assert_eq!(zone_date(instant, "nope"), None);
        let jan = Utc.from_utc_datetime(&at("2027-01-01 00:00"));
        assert_eq!(
            offset_label(parse_zone("Asia/Kolkata").unwrap(), jan),
            "UTC+05:30"
        );
        assert_eq!(
            offset_label(parse_zone("America/New_York").unwrap(), jan),
            "UTC-05:00"
        );
    }
}
