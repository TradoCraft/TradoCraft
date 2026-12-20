//! Time zones: parsing, and turning local wall-clock times into instants.

use chrono::{DateTime, Duration, NaiveDate, NaiveDateTime, Offset, TimeZone, Utc};
use chrono_tz::Tz;
use tradocraft_core::AppError;

pub fn parse(name: &str) -> Result<Tz, AppError> {
    name.trim()
        .parse::<Tz>()
        .map_err(|_| AppError::Validation(format!("unknown time zone: {}", name.trim())))
}

/// The zone of a person: their own when set and known, else the company's, else the default.
pub fn effective(user: Option<&str>, company: &str) -> Tz {
    user.and_then(|z| z.parse().ok())
        .or_else(|| company.parse().ok())
        .unwrap_or(chrono_tz::Europe::Brussels)
}

/// The instant of a local wall-clock time. An ambiguous time (clocks go back) takes the first
/// occurrence; one that does not exist (clocks go forward) takes the same wall-clock time after
/// the gap, as calendar programs do.
pub fn local_to_utc(tz: Tz, local: NaiveDateTime) -> DateTime<Utc> {
    match tz.from_local_datetime(&local) {
        chrono::LocalResult::Single(t) => t.with_timezone(&Utc),
        chrono::LocalResult::Ambiguous(first, _) => first.with_timezone(&Utc),
        chrono::LocalResult::None => {
            // Shift by the size of the gap: interpret the time with the offset from before it. A
            // day earlier (read as UTC) is before the gap whatever the zone's offset, and no zone
            // changes its offset twice within a day.
            let before = tz
                .offset_from_utc_datetime(&(local - Duration::hours(24)))
                .fix()
                .local_minus_utc();
            let utc = local - Duration::seconds(i64::from(before));
            DateTime::from_naive_utc_and_offset(utc, Utc)
        }
    }
}

pub fn local_midnight(tz: Tz, date: NaiveDate) -> DateTime<Utc> {
    local_to_utc(tz, date.and_hms_opt(0, 0, 0).expect("midnight exists"))
}

pub fn to_local(tz: Tz, t: DateTime<Utc>) -> NaiveDateTime {
    t.with_timezone(&tz).naive_local()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn naive(s: &str) -> NaiveDateTime {
        NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M").unwrap()
    }

    #[test]
    fn local_times_follow_the_zone_across_daylight_saving() {
        let tz = chrono_tz::Europe::Brussels;
        // Winter: UTC+1, summer: UTC+2.
        assert_eq!(
            local_to_utc(tz, naive("2027-03-27 09:00")).to_rfc3339(),
            "2027-03-27T08:00:00+00:00"
        );
        assert_eq!(
            local_to_utc(tz, naive("2027-03-29 09:00")).to_rfc3339(),
            "2027-03-29T07:00:00+00:00"
        );
    }

    #[test]
    fn a_time_inside_the_spring_gap_lands_after_it_and_an_ambiguous_one_takes_the_first() {
        let tz = chrono_tz::Europe::Brussels;
        // 2027-03-28 02:30 does not exist: clocks jump from 02:00 to 03:00.
        assert_eq!(
            local_to_utc(tz, naive("2027-03-28 02:30")).to_rfc3339(),
            "2027-03-28T01:30:00+00:00"
        );
        // 2027-10-31 02:30 happens twice; the first is still summer time (UTC+2).
        assert_eq!(
            local_to_utc(tz, naive("2027-10-31 02:30")).to_rfc3339(),
            "2027-10-31T00:30:00+00:00"
        );
        // Sydney skips 02:00-03:00 on 2027-10-03 (+10 to +11): 02:30 becomes 03:30 local.
        assert_eq!(
            local_to_utc(chrono_tz::Australia::Sydney, naive("2027-10-03 02:30")).to_rfc3339(),
            "2027-10-02T16:30:00+00:00"
        );
    }

    #[test]
    fn unknown_zones_are_refused_and_bad_stored_zones_fall_back() {
        assert!(parse("Mars/Olympus").is_err());
        assert!(parse(" Europe/Paris ").is_ok());
        assert_eq!(
            effective(Some("nope"), "Europe/Paris"),
            chrono_tz::Europe::Paris
        );
        assert_eq!(effective(None, "nope"), chrono_tz::Europe::Brussels);
    }
}
