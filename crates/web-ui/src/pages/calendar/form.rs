//! The meeting form: create or change a meeting, with repeat rule, guests and a look at who is
//! busy.

use chrono::{
    DateTime, Datelike, Days, NaiveDate, NaiveDateTime, TimeZone, Timelike, Utc, Weekday,
};
use leptos::prelude::*;
use tradocraft_api_client::{
    AttendeeInput, AttendeeRole, CalendarDirectory, CalendarEvent, CalendarResource, EventInput,
    EventPatch, FreeBusyParams, MeetingVisibility, RecurrenceScope, ScopeParams, SuggestionParams,
};
use uuid::Uuid;

use super::layout::{build_rrule, parse_rrule, shift_weekdays, Freq, RepeatEnd, Until};
use super::zone::{view_today, view_zone, zone_ok, ZoneInput};
use super::{day_label, local_to_utc, time_label, utc_to_local, zone_date};
use crate::components::async_ops::{set_alive, spawn_api, RequestGuard};
use crate::components::feedback::{Feedback, FeedbackView};
use crate::i18n::tr;
use crate::state::AppContext;

/// What the form starts from.
#[derive(Clone)]
pub struct FormSeed {
    /// The meeting being changed (an occurrence of a series when it has a `recurrence_id`).
    pub existing: Option<CalendarEvent>,
    /// For a repeating meeting: which occurrences the change is for.
    pub scope: Option<RecurrenceScope>,
    /// Start of a new meeting.
    pub start: Option<NaiveDateTime>,
}

impl FormSeed {
    pub fn new_at(start: Option<NaiveDateTime>) -> Self {
        Self {
            existing: None,
            scope: None,
            start,
        }
    }

    pub fn edit(event: CalendarEvent, scope: Option<RecurrenceScope>) -> Self {
        Self {
            existing: Some(event),
            scope,
            start: None,
        }
    }
}

const WEEKDAYS: [(Weekday, &str); 7] = [
    (Weekday::Mon, "Mon"),
    (Weekday::Tue, "Tue"),
    (Weekday::Wed, "Wed"),
    (Weekday::Thu, "Thu"),
    (Weekday::Fri, "Fri"),
    (Weekday::Sat, "Sat"),
    (Weekday::Sun, "Sun"),
];

fn local_input(t: NaiveDateTime) -> String {
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}",
        t.year(),
        t.month(),
        t.day(),
        t.hour(),
        t.minute()
    )
}

fn parse_local(raw: &str) -> Option<NaiveDateTime> {
    NaiveDateTime::parse_from_str(raw.trim(), "%Y-%m-%dT%H:%M").ok()
}

fn parse_day(raw: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(raw.trim(), "%Y-%m-%d").ok()
}

fn looks_like_email(text: &str) -> bool {
    let Some((local, domain)) = text.split_once('@') else {
        return false;
    };
    !local.is_empty()
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.')
        && !text.contains(char::is_whitespace)
}

/// Days between the date of a timed start in the meeting's zone and on the device: `+1` when a
/// Sunday evening in Los Angeles is already Monday in Brussels. The server repeats a weekly
/// meeting on the weekdays of the meeting's zone, so the form moves its weekday chips by this.
/// `0` without a zone or when the browser does not know it.
fn zone_shift(local_start: NaiveDateTime, zone: Option<&str>) -> i64 {
    zone.filter(|z| !z.trim().is_empty())
        .and_then(|z| zone_date(local_to_utc(local_start), z.trim()))
        .map_or(0, |d| (d - local_start.date()).num_days())
}

/// The last day the form shows for a stored `UNTIL`: the device's date of a UTC instant.
fn until_day(until: Until) -> NaiveDate {
    match until {
        Until::Date(d) => d,
        Until::Utc(at) => utc_to_local(Utc.from_utc_datetime(&at)).date(),
    }
}

/// Splits what was typed into e-mail addresses; the second list holds what is not an address.
pub fn split_emails(raw: &str) -> (Vec<String>, Vec<String>) {
    let mut good: Vec<String> = Vec::new();
    let mut bad = Vec::new();
    for word in raw
        .split([',', ';', '\n', ' '])
        .map(str::trim)
        .filter(|w| !w.is_empty())
    {
        if looks_like_email(word) {
            if !good.iter().any(|g| g.eq_ignore_ascii_case(word)) {
                good.push(word.to_string());
            }
        } else {
            bad.push(word.to_string());
        }
    }
    (good, bad)
}

#[component]
pub fn MeetingForm(
    seed: FormSeed,
    directory: RwSignal<Option<CalendarDirectory>>,
    on_done: Callback<bool>,
) -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let fb = Feedback::new();
    let existing = seed.existing.clone();
    let scope = seed.scope;
    let editing = existing.is_some();
    let occurrence = existing
        .as_ref()
        .and_then(|e| e.recurrence_id.or(Some(e.starts_at)));
    let me = ctx
        .session
        .with_untracked(|s| s.as_ref().map(|x| x.me.user_id));

    let (start0, end0, all_day0) = match &existing {
        Some(e) if e.all_day => {
            let s = e
                .start_date
                .unwrap_or_else(|| utc_to_local(e.starts_at).date());
            let en = e.end_date.unwrap_or(s);
            (
                s.and_hms_opt(9, 0, 0).unwrap_or_default(),
                en.and_hms_opt(10, 0, 0).unwrap_or_default(),
                true,
            )
        }
        Some(e) => (utc_to_local(e.starts_at), utc_to_local(e.ends_at), false),
        None => {
            let s = seed
                .start
                .unwrap_or_else(|| view_today().and_hms_opt(9, 0, 0).unwrap_or_default());
            (s, s + chrono::Duration::hours(1), false)
        }
    };
    let rule0 = existing
        .as_ref()
        .and_then(|e| e.rrule.as_deref())
        .map(parse_rrule);

    let title = RwSignal::new(
        existing
            .as_ref()
            .map(|e| e.title.clone())
            .unwrap_or_default(),
    );
    let all_day = RwSignal::new(all_day0);
    let start = RwSignal::new(local_input(start0));
    let end = RwSignal::new(local_input(end0));
    let start_day = RwSignal::new(start0.date().to_string());
    let end_day = RwSignal::new(end0.date().to_string());
    // A new meeting is planned in the zone the times are shown in.
    let zone = RwSignal::new(
        existing
            .as_ref()
            .map(|e| e.time_zone.clone())
            .or_else(|| view_zone().map(|z| z.name().to_string()))
            .unwrap_or_default(),
    );
    let location = RwSignal::new(
        existing
            .as_ref()
            .map(|e| e.location.clone())
            .unwrap_or_default(),
    );
    let url = RwSignal::new(
        existing
            .as_ref()
            .map(|e| e.online_url.clone())
            .unwrap_or_default(),
    );
    let description = RwSignal::new(
        existing
            .as_ref()
            .map(|e| e.description.clone())
            .unwrap_or_default(),
    );
    let private = RwSignal::new(
        existing
            .as_ref()
            .is_some_and(|e| e.visibility == MeetingVisibility::Private),
    );
    let freq = RwSignal::new(
        match rule0.as_ref().map(|r| (r.custom.is_some(), r.freq)) {
            Some((false, Freq::Daily)) => "daily",
            Some((false, Freq::Weekly)) => "weekly",
            Some((false, Freq::Monthly)) => "monthly",
            Some((true, _)) => "custom",
            _ => "none",
        }
        .to_string(),
    );
    let interval = RwSignal::new(rule0.as_ref().map_or(1, |r| r.interval).to_string());
    // A stored rule names weekdays of the meeting's zone; the chips show those of the device.
    let shift0 = match &existing {
        Some(e) if !e.all_day => zone_shift(start0, Some(&e.time_zone)),
        _ => 0,
    };
    let weekdays = RwSignal::new(
        rule0
            .as_ref()
            .map(|r| shift_weekdays(&r.weekdays, -shift0))
            .filter(|d| !d.is_empty())
            .unwrap_or_else(|| vec![start0.weekday()]),
    );
    let ends = RwSignal::new(
        match rule0.as_ref() {
            Some(r) if r.count.is_some() => "count",
            Some(r) if r.until.is_some() => "until",
            _ => "never",
        }
        .to_string(),
    );
    let count = RwSignal::new(
        rule0
            .as_ref()
            .and_then(|r| r.count)
            .unwrap_or(10)
            .to_string(),
    );
    let until = RwSignal::new(
        rule0
            .as_ref()
            .and_then(|r| r.until)
            .map(until_day)
            .unwrap_or_else(|| start0.date() + Days::new(90))
            .to_string(),
    );
    let custom_rule = rule0.as_ref().and_then(|r| r.custom.clone());

    // Guests: colleagues by id (with the optional ones), contacts kept as they are, e-mails typed.
    type Guest = (Option<Uuid>, Option<Uuid>, Option<String>, AttendeeRole);
    let before: Vec<Guest> = existing
        .as_ref()
        .map(|e| {
            e.attendees
                .iter()
                .filter(|a| !a.is_organizer)
                .map(|a| (a.user_id, a.contact_id, a.email.clone(), a.role))
                .collect()
        })
        .unwrap_or_default();
    let users = RwSignal::new(
        before
            .iter()
            .filter_map(|(u, _, _, _)| *u)
            .collect::<Vec<Uuid>>(),
    );
    // The rooms and other resources the meeting books (ADR 0137), with their names: a resource
    // no longer bookable stays shown while the meeting has it. And those that can be booked.
    let booked = RwSignal::new(
        existing
            .as_ref()
            .map(|e| {
                e.resources
                    .iter()
                    .map(|r| (r.id, r.name.clone()))
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default(),
    );
    let booked0: Vec<Uuid> = booked.with_untracked(|b| b.iter().map(|(id, _)| *id).collect());
    // Those booked when the form opened stay offered, also when no longer bookable, so that
    // untaking one can be undone.
    let booked_before = StoredValue::new(booked.get_untracked());
    let bookable = RwSignal::new(Vec::<CalendarResource>::new());
    spawn_api(
        ctx,
        move |client| async move { client.calendar_resources(false).await },
        move |res| {
            // Without the list, nothing new can be booked; what the meeting has stays.
            if let Ok(list) = res {
                set_alive(bookable, list);
            }
        },
    );
    let resource_csv = move || {
        let ids = booked.with_untracked(|b| {
            b.iter()
                .map(|(id, _)| id.to_string())
                .collect::<Vec<_>>()
                .join(",")
        });
        (!ids.is_empty()).then_some(ids)
    };
    let optional = RwSignal::new(
        before
            .iter()
            .filter_map(|(u, _, _, r)| u.filter(|_| *r == AttendeeRole::Optional))
            .collect::<Vec<Uuid>>(),
    );
    let contacts: Vec<AttendeeInput> = before
        .iter()
        .filter_map(|(_, c, _, r)| {
            c.map(|c| AttendeeInput {
                contact_id: Some(c),
                role: Some(*r),
                ..Default::default()
            })
        })
        .collect();
    let emails = RwSignal::new(
        before
            .iter()
            .filter(|(u, c, _, _)| u.is_none() && c.is_none())
            .filter_map(|(_, _, e, _)| e.clone())
            .collect::<Vec<_>>()
            .join(", "),
    );
    let busy_note = RwSignal::new(Option::<String>::None);
    let busy_guard = RequestGuard::new();
    // Free times found for the meeting's length, from its day on.
    let found = RwSignal::new(Option::<Vec<(DateTime<Utc>, DateTime<Utc>)>>::None);
    let found_guard = RequestGuard::new();
    // The start and end of the free time taken, each with the clock time it filled in: while
    // that is unchanged the meeting keeps the instant, also when a clock time comes twice
    // (clocks going back); each end on its own, so changing one keeps the other.
    let picked_start = StoredValue::new(Option::<(String, DateTime<Utc>)>::None);
    let picked_end = StoredValue::new(Option::<(String, DateTime<Utc>)>::None);
    // The instant kept for the clock time shown, if it is still the one picked.
    let kept = move |p: StoredValue<Option<(String, DateTime<Utc>)>>, shown: &str| {
        p.with_value(|p| {
            p.as_ref()
                .filter(|(text, _)| text == shown)
                .map(|(_, at)| *at)
        })
    };
    let saving = RwSignal::new(false);
    // One id for this form, so that saving again after a lost answer finds the meeting the
    // server already made instead of making a second one.
    let client_id = Uuid::new_v4();
    // One occurrence can only change its times and texts; the series fields are locked.
    let series_locked = scope == Some(RecurrenceScope::This);
    // The repeat controls as they were, to keep the stored rule (and its exact UNTIL) when the
    // user leaves them alone.
    let controls = move || {
        let mut days = weekdays.get_untracked();
        days.sort_by_key(|d| d.num_days_from_monday());
        (
            freq.get_untracked(),
            interval.get_untracked(),
            days,
            ends.get_untracked(),
            count.get_untracked(),
            until.get_untracked(),
        )
    };
    let controls0 = StoredValue::new(controls());
    // The times as they were, to leave them out of a change that does not touch them.
    let times0 = StoredValue::new((
        all_day0,
        start.get_untracked(),
        end.get_untracked(),
        start_day.get_untracked(),
        end_day.get_untracked(),
    ));
    let effective_zone = move || -> Option<String> {
        let typed = zone.get_untracked().trim().to_string();
        if !typed.is_empty() {
            return Some(typed);
        }
        directory.with_untracked(|d| {
            d.as_ref()
                .and_then(|d| d.users.iter().find(|u| Some(u.id) == me))
                .map(|u| u.time_zone.clone())
        })
    };

    // A free/busy answer is about the times and people it was asked for: any change drops it,
    // and an answer still on its way is ignored.
    Effect::new(move |_| {
        let (whole_days, s, e) = (all_day.get(), start.get(), end.get());
        let _ = (start_day.get(), end_day.get(), users.get(), booked.get());
        // An end of a free time taken stops counting once the time shown is no longer its own,
        // even if it is typed back.
        if whole_days || kept(picked_start, &s).is_none() {
            picked_start.set_value(None);
        }
        if whole_days || kept(picked_end, &e).is_none() {
            picked_end.set_value(None);
        }
        busy_guard.bump();
        busy_note.set(None);
        // Free times found for other times or people are stale, also one still on its way.
        found_guard.bump();
        found.set(None);
    });
    let contacts_sv = StoredValue::new(contacts);
    let existing_sv = StoredValue::new(existing.clone());
    let custom_sv = StoredValue::new(custom_rule);

    // The window of the meeting (first occurrence) as UTC instants, or why there is none.
    let window = move || -> Result<(DateTime<Utc>, DateTime<Utc>), String> {
        if all_day.get_untracked() {
            let s = parse_day(&start_day.get_untracked())
                .ok_or_else(|| tr("calendar.err_start", "Enter a start date."))?;
            let e = parse_day(&end_day.get_untracked())
                .ok_or_else(|| tr("calendar.err_end_missing", "Enter an end date."))?;
            if e < s {
                return Err(tr("calendar.err_end", "The end must be after the start."));
            }
            Ok((
                local_to_utc(s.and_hms_opt(0, 0, 0).unwrap_or_default()),
                local_to_utc((e + Days::new(1)).and_hms_opt(0, 0, 0).unwrap_or_default()),
            ))
        } else {
            let (s_text, e_text) = (start.get_untracked(), end.get_untracked());
            let s = parse_local(&s_text)
                .ok_or_else(|| tr("calendar.err_start", "Enter a start date."))?;
            let e = parse_local(&e_text)
                .ok_or_else(|| tr("calendar.err_end_missing", "Enter an end date."))?;
            // The instants decide the order: a free time across the night the clocks go back
            // can end at an earlier clock time than it starts.
            let from = kept(picked_start, &s_text).unwrap_or_else(|| local_to_utc(s));
            let to = kept(picked_end, &e_text).unwrap_or_else(|| local_to_utc(e));
            if to <= from {
                return Err(tr("calendar.err_end", "The end must be after the start."));
            }
            Ok((from, to))
        }
    };

    let check_busy = move |_| {
        busy_note.set(None);
        let seq = busy_guard.bump();
        let (from, to) = match window() {
            Ok(w) => w,
            Err(msg) => {
                fb.fail(msg);
                return;
            }
        };
        let mut ids = users.get_untracked();
        if let Some(me) = me {
            ids.push(me);
        }
        let exclude = existing_sv.with_value(|e| e.as_ref().map(|e| e.id));
        let resources = resource_csv();
        spawn_api(
            ctx,
            move |client| async move {
                client
                    .calendar_free_busy(&FreeBusyParams {
                        from,
                        to,
                        users: Some(
                            ids.iter()
                                .map(Uuid::to_string)
                                .collect::<Vec<_>>()
                                .join(","),
                        ),
                        teams: None,
                        resources,
                        exclude_event: exclude,
                    })
                    .await
            },
            move |res| match res {
                _ if !busy_guard.is_current(seq) => {}
                Ok(fbusy) => {
                    let touches =
                        |b: &tradocraft_api_client::BusyBlock| b.starts_at < to && b.ends_at > from;
                    let names = |outside: bool| -> Vec<String> {
                        fbusy
                            .users
                            .iter()
                            .filter(|u| {
                                if outside {
                                    u.outside_hours.iter().any(touches)
                                } else {
                                    u.busy.iter().any(touches)
                                }
                            })
                            .map(|u| u.display_name.clone())
                            .collect()
                    };
                    let (mut busy, outside) = (names(false), names(true));
                    // Rooms and other resources booked by another meeting then.
                    busy.extend(
                        fbusy
                            .resources
                            .iter()
                            .filter(|r| r.busy.iter().any(touches))
                            .map(|r| r.name.clone()),
                    );
                    let mut parts = Vec::new();
                    if !busy.is_empty() {
                        parts.push(format!(
                            "{}: {}",
                            tr("calendar.busy_then", "Busy at this time"),
                            busy.join(", ")
                        ));
                    }
                    if !outside.is_empty() {
                        parts.push(format!(
                            "{}: {}",
                            tr("calendar.outside_hours", "Outside working hours"),
                            outside.join(", ")
                        ));
                    }
                    let text = if parts.is_empty() {
                        tr("calendar.all_free", "Everybody is free at this time.")
                    } else {
                        parts.join(". ")
                    };
                    set_alive(busy_note, Some(text));
                }
                Err(err) => {
                    fb.fail(err.user_message());
                }
            },
        );
    };

    // Free times for everybody, for the length of the meeting, from the start of its day on and
    // for two weeks.
    let find_time = move |_| {
        found.set(None);
        fb.clear();
        let seq = found_guard.bump();
        let (from, to) = match window() {
            Ok(w) => w,
            Err(msg) => {
                fb.fail(msg);
                return;
            }
        };
        let minutes = (to - from).num_minutes();
        if !(5..=1440).contains(&minutes) {
            fb.fail(tr(
                "calendar.find_length",
                "Free times are found for meetings of 5 minutes to a day.",
            ));
            return;
        }
        let day = local_to_utc(
            utc_to_local(from)
                .date()
                .and_hms_opt(0, 0, 0)
                .unwrap_or_default(),
        );
        let mut ids = users.get_untracked();
        if let Some(me) = me {
            ids.push(me);
        }
        let exclude = existing_sv.with_value(|e| e.as_ref().map(|e| e.id));
        let resources = resource_csv();
        spawn_api(
            ctx,
            move |client| async move {
                client
                    .calendar_suggestions(&SuggestionParams {
                        from: day,
                        to: day + chrono::Duration::days(14),
                        duration_minutes: minutes,
                        users: Some(
                            ids.iter()
                                .map(Uuid::to_string)
                                .collect::<Vec<_>>()
                                .join(","),
                        ),
                        teams: None,
                        resources,
                        exclude_event: exclude,
                        limit: Some(6),
                        any_time: false,
                    })
                    .await
            },
            move |res| match res {
                _ if !found_guard.is_current(seq) => {}
                Ok(s) => {
                    set_alive(
                        found,
                        Some(
                            s.slots
                                .into_iter()
                                .map(|b| (b.starts_at, b.ends_at))
                                .collect(),
                        ),
                    );
                }
                Err(err) => {
                    fb.fail(err.user_message());
                }
            },
        );
    };
    let take_time = move |(s, e): (DateTime<Utc>, DateTime<Utc>)| {
        let (s_text, e_text) = (local_input(utc_to_local(s)), local_input(utc_to_local(e)));
        picked_start.set_value(Some((s_text.clone(), s)));
        picked_end.set_value(Some((e_text.clone(), e)));
        start.set(s_text);
        end.set(e_text);
        found.set(None);
    };

    let save = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        fb.clear();
        let title_text = title.get_untracked().trim().to_string();
        if title_text.is_empty() {
            fb.fail(tr("calendar.err_title", "Enter a title."));
            return;
        }
        if !zone_ok(&zone.get_untracked()) {
            fb.fail(tr(
                "calendar.zone_unknown",
                "Choose a time zone from the list.",
            ));
            return;
        }
        let (from, to) = match window() {
            Ok(w) => w,
            Err(msg) => {
                fb.fail(msg);
                return;
            }
        };
        let link = url.get_untracked().trim().to_string();
        if !link.is_empty() && !link.starts_with("http://") && !link.starts_with("https://") {
            fb.fail(tr(
                "calendar.err_url",
                "The link must start with http:// or https://.",
            ));
            return;
        }
        let (mails, bad) = split_emails(&emails.get_untracked());
        if !bad.is_empty() {
            fb.fail(format!(
                "{}: {}",
                tr("calendar.err_email", "Not a valid e-mail address"),
                bad.join(", ")
            ));
            return;
        }
        // The repeat rule.
        let kind = freq.get_untracked();
        let all = all_day.get_untracked();
        let current_start = if all {
            parse_day(&start_day.get_untracked()).and_then(|d| d.and_hms_opt(0, 0, 0))
        } else {
            parse_local(&start.get_untracked())
        };
        let stored_rule = existing_sv.with_value(|e| e.as_ref().map(|e| e.rrule.clone()));
        let rule: Option<String> = if kind == "custom" {
            custom_sv.get_value()
        } else if let Some(stored) =
            stored_rule.filter(|_| controls0.with_value(|c0| *c0 == controls()))
        {
            stored
        } else {
            let f = Freq::parse(&kind);
            let days = weekdays.get_untracked();
            if f == Freq::Weekly && days.is_empty() {
                fb.fail(tr("calendar.err_weekdays", "Pick at least one weekday."));
                return;
            }
            let end_rule = match ends.get_untracked().as_str() {
                "count" => match count.get_untracked().trim().parse::<u32>() {
                    Ok(n) if n >= 1 => RepeatEnd::Count(n),
                    _ => {
                        fb.fail(tr("calendar.err_count", "Enter a number of 1 or more."));
                        return;
                    }
                },
                "until" => match parse_day(&until.get_untracked()) {
                    Some(d) => {
                        if current_start
                            .is_some_and(|s| d.and_hms_opt(23, 59, 59).unwrap_or_default() < s)
                        {
                            fb.fail(tr(
                                "calendar.err_until",
                                "The last day must not be before the first meeting.",
                            ));
                            return;
                        }
                        // Through the whole of the chosen day, as a UTC instant.
                        let at = local_to_utc(d.and_hms_opt(23, 59, 0).unwrap_or_default());
                        RepeatEnd::Until(at.naive_utc() + chrono::Duration::seconds(59))
                    }
                    None => {
                        fb.fail(tr(
                            "calendar.err_until",
                            "The last day must not be before the first meeting.",
                        ));
                        return;
                    }
                },
                _ => RepeatEnd::Never,
            };
            let n = interval
                .get_untracked()
                .trim()
                .parse::<u32>()
                .unwrap_or(1)
                .max(1);
            // The chips are days of the device; the server repeats in the meeting's zone.
            let shift = match current_start {
                Some(s) if !all && f == Freq::Weekly => zone_shift(s, effective_zone().as_deref()),
                _ => 0,
            };
            build_rrule(f, n, &shift_weekdays(&days, shift), end_rule)
        };

        let mut attendees: Vec<AttendeeInput> = users
            .get_untracked()
            .into_iter()
            .map(|u| AttendeeInput {
                user_id: Some(u),
                role: Some(if optional.get_untracked().contains(&u) {
                    AttendeeRole::Optional
                } else {
                    AttendeeRole::Required
                }),
                ..Default::default()
            })
            .collect();
        attendees.extend(contacts_sv.get_value());
        attendees.extend(mails.into_iter().map(|m| AttendeeInput {
            email: Some(m),
            role: Some(AttendeeRole::Required),
            ..Default::default()
        }));

        let zone_text = zone.get_untracked().trim().to_string();
        let visibility = if private.get_untracked() {
            MeetingVisibility::Private
        } else {
            MeetingVisibility::Public
        };
        let (day_from, day_to) = (
            parse_day(&start_day.get_untracked()),
            parse_day(&end_day.get_untracked()),
        );
        let description_text = description.get_untracked().trim().to_string();
        let location_text = location.get_untracked().trim().to_string();
        saving.set(true);

        match existing_sv.get_value() {
            None => {
                let input = EventInput {
                    client_id: Some(client_id),
                    title: title_text,
                    description: description_text,
                    location: location_text,
                    online_url: link,
                    all_day: all,
                    starts_at: (!all).then_some(from),
                    ends_at: (!all).then_some(to),
                    start_date: day_from.filter(|_| all),
                    end_date: day_to.filter(|_| all),
                    time_zone: Some(zone_text).filter(|z| !z.is_empty()),
                    rrule: rule,
                    visibility: Some(visibility),
                    attendees,
                    resource_ids: booked.with_untracked(|b| b.iter().map(|(id, _)| *id).collect()),
                    ..Default::default()
                };
                spawn_api(
                    ctx,
                    move |client| async move { client.create_calendar_event(&input).await },
                    move |res| {
                        set_alive(saving, false);
                        match res {
                            Ok(_) => on_done.run(true),
                            Err(err) => {
                                fb.fail(err.user_message());
                            }
                        }
                    },
                );
            }
            Some(ev) => {
                // One occurrence can only change its times and texts; the series fields
                // follow only for `following` and `all`.
                let series = !series_locked;
                // Times the user did not touch stay out: sending the shown occurrence's times
                // with "All meetings" would move the whole series to it.
                // A free time taken can show the same clock times as the meeting and still be
                // another hour (one that comes twice): its instants decide.
                let picked_moved = !all
                    && (kept(picked_start, &start.get_untracked()).is_some()
                        || kept(picked_end, &end.get_untracked()).is_some())
                    && (from != ev.starts_at || to != ev.ends_at);
                let times_changed = picked_moved
                    || times0.with_value(|(a0, s0, e0, sd0, ed0)| {
                        all != *a0
                            || if all {
                                start_day.get_untracked() != *sd0 || end_day.get_untracked() != *ed0
                            } else {
                                start.get_untracked() != *s0 || end.get_untracked() != *e0
                            }
                    });
                let before_roles: Vec<(Uuid, AttendeeRole)> = ev
                    .attendees
                    .iter()
                    .filter(|a| !a.is_organizer)
                    .filter_map(|a| a.user_id.map(|u| (u, a.role)))
                    .collect();
                let now_roles: Vec<(Uuid, AttendeeRole)> = attendees
                    .iter()
                    .filter_map(|a| a.user_id.map(|u| (u, a.role.unwrap_or_default())))
                    .collect();
                let people_changed = {
                    let mut a = before_roles.clone();
                    let mut b = now_roles.clone();
                    a.sort_by_key(|x| x.0);
                    b.sort_by_key(|x| x.0);
                    a != b
                } || attendees.len()
                    != ev.attendees.iter().filter(|a| !a.is_organizer).count()
                    || mails_changed(&ev, &attendees);
                let rule_changed = rule != ev.rrule;
                let resources_now: Vec<Uuid> =
                    booked.with_untracked(|b| b.iter().map(|(id, _)| *id).collect());
                let resources_changed = {
                    let mut a = resources_now.clone();
                    let mut b = booked0.clone();
                    a.sort();
                    b.sort();
                    a != b
                };
                let patch = EventPatch {
                    title: Some(title_text),
                    description: Some(description_text),
                    location: Some(location_text),
                    online_url: Some(link),
                    all_day: (series && all != ev.all_day).then_some(all),
                    starts_at: (!all && times_changed).then_some(from),
                    ends_at: (!all && times_changed).then_some(to),
                    start_date: day_from.filter(|_| all && times_changed),
                    end_date: day_to.filter(|_| all && times_changed),
                    time_zone: (series && !zone_text.is_empty() && zone_text != ev.time_zone)
                        .then_some(zone_text),
                    rrule: if series && rule_changed {
                        rule.clone()
                    } else {
                        None
                    },
                    clear_rrule: series && rule_changed && rule.is_none(),
                    visibility: (series && visibility != ev.visibility).then_some(visibility),
                    attendees: (series && people_changed).then_some(attendees),
                    resource_ids: (series && resources_changed).then_some(resources_now),
                    ..Default::default()
                };
                let params = ScopeParams {
                    scope,
                    occurrence: scope.and(occurrence),
                };
                let id = ev.id;
                spawn_api(
                    ctx,
                    move |client| async move { client.update_calendar_event(id, &params, &patch).await },
                    move |res| {
                        set_alive(saving, false);
                        match res {
                            Ok(_) => on_done.run(true),
                            Err(err) => {
                                fb.fail(err.user_message());
                            }
                        }
                    },
                );
            }
        }
    };

    view! {
        <form class="tc-stack" on:submit=save data-target="calendar-form-body">
            <FeedbackView fb prefix="calendar-form" dismissible=true />
            <label class="tc-field">
                <span>{tr("calendar.field_title", "Title")}</span>
                <input class="tc-input" type="text" required=true
                    prop:value=move || title.get()
                    on:input=move |ev| title.set(event_target_value(&ev))
                    data-target="calendar-form-title" />
            </label>
            {series_locked.then(|| view! {
                <p class="tc-muted" data-target="calendar-form-locked">
                    {tr(
                        "calendar.series_only",
                        "For this meeting only you can change its times and texts. To change all day, the time zone, the repeat, privacy or the invited people, choose \"This and the following\" or \"All meetings\".",
                    )}
                </p>
            })}
            <fieldset class="tc-fieldset-plain" disabled=series_locked>
                <label class="tc-checkbox">
                    <input type="checkbox" prop:checked=move || all_day.get()
                        on:change=move |ev| all_day.set(event_target_checked(&ev))
                        data-target="calendar-form-allday" />
                    <span>{tr("calendar.all_day", "All day")}</span>
                </label>
            </fieldset>
            <Show
                when=move || all_day.get()
                fallback=move || view! {
                    <div class="tc-grid-2">
                        <label class="tc-field">
                            <span>{tr("calendar.starts", "Starts")}</span>
                            <input class="tc-input" type="datetime-local"
                                prop:value=move || start.get()
                                on:input=move |ev| {
                                    let value = event_target_value(&ev);
                                    // The end moves with the start.
                                    if let (Some(old), Some(new), Some(e)) =
                                        (parse_local(&start.get_untracked()), parse_local(&value), parse_local(&end.get_untracked()))
                                    {
                                        end.set(local_input(e + (new - old)));
                                    }
                                    start.set(value);
                                }
                                data-target="calendar-form-start" />
                        </label>
                        <label class="tc-field">
                            <span>{tr("calendar.ends", "Ends")}</span>
                            <input class="tc-input" type="datetime-local"
                                prop:value=move || end.get()
                                on:input=move |ev| end.set(event_target_value(&ev))
                                data-target="calendar-form-end" />
                        </label>
                    </div>
                }
            >
                <div class="tc-grid-2">
                    <label class="tc-field">
                        <span>{tr("calendar.first_day", "First day")}</span>
                        <input class="tc-input" type="date"
                            prop:value=move || start_day.get()
                            on:input=move |ev| start_day.set(event_target_value(&ev))
                            data-target="calendar-form-start-day" />
                    </label>
                    <label class="tc-field">
                        <span>{tr("calendar.last_day", "Last day")}</span>
                        <input class="tc-input" type="date"
                            prop:value=move || end_day.get()
                            on:input=move |ev| end_day.set(event_target_value(&ev))
                            data-target="calendar-form-end-day" />
                    </label>
                </div>
            </Show>
            <fieldset class="tc-fieldset-plain tc-stack" disabled=series_locked>
            <label class="tc-field">
                <span>{tr("calendar.time_zone", "Time zone (empty: yours)")}</span>
                <ZoneInput value=zone target="calendar-form-zone" />
            </label>

            <label class="tc-field">
                <span>{tr("calendar.repeat", "Repeat")}</span>
                <select class="tc-select" data-target="calendar-form-repeat"
                    prop:value=move || freq.get()
                    on:change=move |ev| freq.set(event_target_value(&ev))>
                    <option value="none">{tr("calendar.repeat_none", "Does not repeat")}</option>
                    <option value="daily">{tr("calendar.repeat_daily", "Daily")}</option>
                    <option value="weekly">{tr("calendar.repeat_weekly", "Weekly")}</option>
                    <option value="monthly">{tr("calendar.repeat_monthly", "Monthly")}</option>
                    <Show when=move || freq.get() == "custom">
                        <option value="custom">{tr("calendar.repeat_custom", "Custom rule (kept as it is)")}</option>
                    </Show>
                </select>
            </label>
            <Show when=move || matches!(freq.get().as_str(), "daily" | "weekly" | "monthly")>
                <div class="tc-grid-2">
                    <label class="tc-field">
                        <span>{tr("calendar.every", "Every (number)")}</span>
                        <input class="tc-input" type="number" min="1"
                            prop:value=move || interval.get()
                            on:input=move |ev| interval.set(event_target_value(&ev))
                            data-target="calendar-form-interval" />
                    </label>
                    <label class="tc-field">
                        <span>{tr("calendar.ends_label", "Ends")}</span>
                        <select class="tc-select" data-target="calendar-form-ends"
                            prop:value=move || ends.get()
                            on:change=move |ev| ends.set(event_target_value(&ev))>
                            <option value="never">{tr("calendar.ends_never", "Never")}</option>
                            <option value="until">{tr("calendar.ends_until", "On a date")}</option>
                            <option value="count">{tr("calendar.ends_count", "After a number of times")}</option>
                        </select>
                    </label>
                </div>
                <Show when=move || freq.get() == "weekly">
                    <div class="tc-inline-actions" role="group" aria-label=tr("calendar.on_days", "On")>
                        {WEEKDAYS.into_iter().map(|(day, name)| view! {
                            <label class="tc-checkbox">
                                <input type="checkbox"
                                    prop:checked=move || weekdays.get().contains(&day)
                                    on:change=move |ev| {
                                        let on = event_target_checked(&ev);
                                        weekdays.update(|v| {
                                            v.retain(|d| *d != day);
                                            if on { v.push(day); }
                                        });
                                    } />
                                <span>{name}</span>
                            </label>
                        }).collect_view()}
                    </div>
                </Show>
                <Show when=move || ends.get() == "until">
                    <label class="tc-field">
                        <span>{tr("calendar.last_day", "Last day")}</span>
                        <input class="tc-input" type="date"
                            prop:value=move || until.get()
                            on:input=move |ev| until.set(event_target_value(&ev))
                            data-target="calendar-form-until" />
                    </label>
                </Show>
                <Show when=move || ends.get() == "count">
                    <label class="tc-field">
                        <span>{tr("calendar.times", "Times")}</span>
                        <input class="tc-input" type="number" min="1"
                            prop:value=move || count.get()
                            on:input=move |ev| count.set(event_target_value(&ev))
                            data-target="calendar-form-count" />
                    </label>
                </Show>
            </Show>
            </fieldset>

            <label class="tc-field">
                <span>{tr("calendar.location", "Place")}</span>
                <input class="tc-input" type="text"
                    prop:value=move || location.get()
                    on:input=move |ev| location.set(event_target_value(&ev))
                    data-target="calendar-form-location" />
            </label>
            <label class="tc-field">
                <span>{tr("calendar.online_url", "Link to online meeting")}</span>
                <input class="tc-input" type="url"
                    prop:value=move || url.get()
                    on:input=move |ev| url.set(event_target_value(&ev))
                    data-target="calendar-form-url" />
            </label>
            <label class="tc-field">
                <span>{tr("calendar.description", "Description")}</span>
                <textarea class="tc-input" rows="3"
                    prop:value=move || description.get()
                    on:input=move |ev| description.set(event_target_value(&ev))
                    data-target="calendar-form-description"></textarea>
            </label>
            <fieldset class="tc-fieldset-plain tc-stack" disabled=series_locked>
            <label class="tc-checkbox">
                <input type="checkbox" prop:checked=move || private.get()
                    on:change=move |ev| private.set(event_target_checked(&ev))
                    data-target="calendar-form-private" />
                <span>{tr("calendar.private", "Private: others see only \"busy\"")}</span>
            </label>

            <div>
                <p class="tc-label">{tr("calendar.attendees", "Invited")}</p>
                <Show when=move || directory.get().is_some_and(|d| !d.teams.is_empty())>
                    <div class="tc-inline-actions">
                        {move || directory.get().map(|d| d.teams).unwrap_or_default().into_iter().map(|t| {
                            let members = t.member_ids.clone();
                            let name = t.name.clone();
                            view! {
                                <button type="button" class="tc-btn tc-btn-secondary"
                                    on:click=move |_| users.update(|v| {
                                        for m in &members {
                                            if Some(*m) != me && !v.contains(m) { v.push(*m); }
                                        }
                                    })>
                                    {format!("{} {}", tr("calendar.add_team", "Add team"), name)}
                                </button>
                            }
                        }).collect_view()}
                    </div>
                </Show>
                <div class="tc-checkbox-grid" data-target="calendar-form-colleagues">
                    {move || directory.get().map(|d| d.users).unwrap_or_default().into_iter()
                        .filter(|u| Some(u.id) != me)
                        .map(|u| {
                            let id = u.id;
                            view! {
                                <div class="tc-checkbox-row">
                                    <label class="tc-checkbox">
                                        <input type="checkbox"
                                            prop:checked=move || users.get().contains(&id)
                                            on:change=move |ev| {
                                                let on = event_target_checked(&ev);
                                                users.update(|v| {
                                                    v.retain(|x| *x != id);
                                                    if on { v.push(id); }
                                                });
                                            } />
                                        <span>{u.display_name}</span>
                                    </label>
                                    <Show when=move || users.get().contains(&id)>
                                        <label class="tc-checkbox">
                                            <input type="checkbox"
                                                prop:checked=move || optional.get().contains(&id)
                                                on:change=move |ev| {
                                                    let on = event_target_checked(&ev);
                                                    optional.update(|v| {
                                                        v.retain(|x| *x != id);
                                                        if on { v.push(id); }
                                                    });
                                                } />
                                            <span>{tr("calendar.optional", "optional")}</span>
                                        </label>
                                    </Show>
                                </div>
                            }
                        }).collect_view()}
                </div>
                <Show when=move || !bookable.with(Vec::is_empty) || !booked_before.with_value(Vec::is_empty)>
                    <div class="tc-stack" data-target="calendar-form-resources">
                        <span class="tc-label">{tr("calendar.resources", "Rooms and resources")}</span>
                        <div class="tc-checkbox-grid">
                            {move || {
                                let mut shown: Vec<(Uuid, String)> = bookable
                                    .get()
                                    .into_iter()
                                    .map(|r| (r.id, r.name))
                                    .collect();
                                for (id, name) in booked_before.get_value() {
                                    if !shown.iter().any(|(s, _)| *s == id) {
                                        shown.push((id, name));
                                    }
                                }
                                shown.into_iter().map(|(id, name)| {
                                    let label = name.clone();
                                    view! {
                                        <label class="tc-checkbox">
                                            <input type="checkbox"
                                                prop:checked=move || booked.with(|b| b.iter().any(|(x, _)| *x == id))
                                                on:change=move |ev| {
                                                    let on = event_target_checked(&ev);
                                                    let name = name.clone();
                                                    booked.update(|v| {
                                                        v.retain(|(x, _)| *x != id);
                                                        if on { v.push((id, name)); }
                                                    });
                                                } />
                                            <span>{label}</span>
                                        </label>
                                    }
                                }).collect_view()
                            }}
                        </div>
                    </div>
                </Show>
                <label class="tc-field">
                    <span>{tr("calendar.outside_emails", "E-mail addresses of outside people (separated by commas)")}</span>
                    <input class="tc-input" type="text"
                        prop:value=move || emails.get()
                        on:input=move |ev| emails.set(event_target_value(&ev))
                        data-target="calendar-form-emails" />
                </label>
            </div>
            </fieldset>

            <div class="tc-inline-actions">
                <button type="button" class="tc-btn tc-btn-secondary" on:click=check_busy
                    data-target="calendar-form-check">
                    {tr("calendar.check_busy", "Check who is free")}
                </button>
                <span role="status" data-target="calendar-form-busy">{move || busy_note.get().unwrap_or_default()}</span>
                <Show when=move || !all_day.get()>
                    <button type="button" class="tc-btn tc-btn-secondary" on:click=find_time
                        data-target="calendar-form-find">
                        {tr("calendar.find_time", "Find a time")}
                    </button>
                </Show>
            </div>
            {move || found.get().map(|slots| if slots.is_empty() {
                view! {
                    <p role="status" data-target="calendar-form-found">
                        {tr("calendar.no_free_time", "No times found within working hours in the two weeks from the chosen day.")}
                    </p>
                }.into_any()
            } else {
                view! {
                    <div class="tc-inline-actions" role="group" data-target="calendar-form-found"
                        aria-label=tr("calendar.free_times", "Free times")>
                        {slots.into_iter().map(|(s, e)| {
                            let local = utc_to_local(s);
                            let label = format!("{} {}–{}", day_label(local.date()), time_label(local), time_label(utc_to_local(e)));
                            view! {
                                <button type="button" class="tc-btn tc-btn-secondary"
                                    on:click=move |_| take_time((s, e))>{label}</button>
                            }
                        }).collect_view()}
                    </div>
                }.into_any()
            })}

            <div class="tc-inline-actions">
                <button type="submit" class="tc-btn tc-btn-primary" disabled=move || saving.get()
                    data-target="calendar-form-save">
                    {if editing { tr("calendar.save", "Save") } else { tr("calendar.create", "Plan meeting") }}
                </button>
                <button type="button" class="tc-btn tc-btn-secondary" on:click=move |_| on_done.run(false)
                    data-target="calendar-form-cancel">
                    {tr("shell.cancel", "Cancel")}
                </button>
            </div>
        </form>
    }
}

/// Whether the typed e-mail addresses differ from those the meeting has.
fn mails_changed(ev: &CalendarEvent, now: &[AttendeeInput]) -> bool {
    let mut a: Vec<String> = ev
        .attendees
        .iter()
        .filter(|a| !a.is_organizer && a.user_id.is_none() && a.contact_id.is_none())
        .filter_map(|a| a.email.as_ref().map(|e| e.to_ascii_lowercase()))
        .collect();
    let mut b: Vec<String> = now
        .iter()
        .filter_map(|a| a.email.as_ref().map(|e| e.to_ascii_lowercase()))
        .collect();
    a.sort();
    b.sort();
    a != b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typed_addresses_are_split_deduplicated_and_checked() {
        let (good, bad) = split_emails("a@x.com, B@y.org;a@X.com\nnot-an-address  c@d");
        assert_eq!(good, vec!["a@x.com", "B@y.org"]);
        assert_eq!(bad, vec!["not-an-address", "c@d"]);
        assert_eq!(split_emails("   "), (vec![], vec![]));
    }

    #[test]
    fn local_input_round_trips() {
        let t = NaiveDate::from_ymd_opt(2027, 3, 1)
            .unwrap()
            .and_hms_opt(9, 5, 0)
            .unwrap();
        assert_eq!(local_input(t), "2027-03-01T09:05");
        assert_eq!(parse_local("2027-03-01T09:05"), Some(t));
        assert_eq!(parse_local("nonsense"), None);
    }

    #[test]
    fn a_stored_until_shows_as_the_devices_last_day() {
        // Without a browser the device is in UTC.
        let at = NaiveDate::from_ymd_opt(2027, 7, 1)
            .unwrap()
            .and_hms_opt(6, 59, 59)
            .unwrap();
        assert_eq!(until_day(Until::Utc(at)), at.date());
        let d = NaiveDate::from_ymd_opt(2027, 6, 30).unwrap();
        assert_eq!(until_day(Until::Date(d)), d);
        // Without a zone the chips are not moved.
        assert_eq!(zone_shift(at, None), 0);
        assert_eq!(zone_shift(at, Some("  ")), 0);
    }
}
