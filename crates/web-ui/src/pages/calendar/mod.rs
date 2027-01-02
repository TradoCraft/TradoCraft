//! Calendar (`/calendar`): a week of meetings, jobs, activities and absences for yourself,
//! colleagues or teams, the meeting form, and answering invitations (ADR 0124).

mod form;
pub mod layout;
pub mod zone;

use chrono::{DateTime, Datelike, Days, NaiveDate, NaiveDateTime, Timelike, Utc, Weekday};
use leptos::ev::DragEvent;
use leptos::leptos_dom::helpers::set_timeout;
use leptos::prelude::*;
use leptos_router::hooks::use_navigate;
use leptos_router::NavigateOptions;
use tradocraft_api_client::{
    Agenda, AgendaItem, AgendaKind, AgendaParams, AttendeeResponse, CalendarDirectory,
    CalendarEvent, CalendarResource, CalendarSettingsInput, CompanyTimeZoneInput, EventStatus,
    FeedTokenStatus, GoogleConnection, GoogleConnectionInput, MicrosoftConnection,
    MicrosoftConnectionInput, RecurrenceScope, ResourceInput, ResourceKind, ResourcePatch,
    ScopeParams,
};
use uuid::Uuid;

use crate::api::{resolve_base_url, ConnectionMode};
use crate::components::async_ops::{set_alive, spawn_api, RequestGuard};
use crate::components::feedback::{Feedback, FeedbackView};
use crate::components::modal::Modal;
use crate::i18n::{tr, trs};
use crate::state::AppContext;
use form::{FormSeed, MeetingForm};
use layout::{place_day, week_start};
pub use zone::{local_to_utc, utc_to_local, zone_date};
use zone::{zone_ok, ZoneInput};

/// Pixels of height of one hour in the day columns.
const HOUR_PX: i64 = 40;

/// A dropped meeting snaps to this many minutes.
const MOVE_SNAP_MINUTES: i64 = 15;
/// How many times a failed directory request is made again.
const DIRECTORY_RETRIES: u32 = 3;

/// The new start of a meeting dropped on `day`, its own start `top_px` below the column's top
/// (above it, for a meeting picked up by its part after midnight): snapped, and kept within
/// the day, or for such a part no earlier than `before` minutes ahead of the day. `from` is
/// the start it had; let go within half a step of it, it stays as it was.
fn dropped_start(day: NaiveDate, top_px: f64, before: i64, from: NaiveDateTime) -> NaiveDateTime {
    let midnight = day.and_hms_opt(0, 0, 0).unwrap_or_default();
    let raw = top_px * 60.0 / HOUR_PX as f64;
    let was = (from - midnight).num_minutes() as f64;
    if (raw - was).abs() < MOVE_SNAP_MINUTES as f64 / 2.0 {
        return from;
    }
    let minutes = (raw / MOVE_SNAP_MINUTES as f64).round() as i64 * MOVE_SNAP_MINUTES;
    midnight + chrono::Duration::minutes(minutes.clamp(-before.max(0), 24 * 60 - MOVE_SNAP_MINUTES))
}

/// The instant a meeting dropped at the wall time `start` begins at, or `None` when it did not
/// move. A meeting let go at its own wall time stays put, even at the second of two equal
/// clock times when the clocks go back, which a conversion would read as the first.
fn moved_start(e: &Entry, start: NaiveDateTime) -> Option<DateTime<Utc>> {
    if start == e.start {
        return None;
    }
    let at = local_to_utc(start);
    (at != e.item.starts_at).then_some(at)
}

/// How many minutes a meeting began before the midnight of `day` (0 if it began on it).
fn began_before(day: NaiveDate, start: NaiveDateTime) -> i64 {
    (day.and_hms_opt(0, 0, 0).unwrap_or_default() - start)
        .num_minutes()
        .max(0)
}

/// A meeting the organizer dragged to a new time, waiting for the scope of a series.
#[derive(Clone)]
struct PendingMove {
    id: Uuid,
    occurrence: Option<DateTime<Utc>>,
    starts_at: DateTime<Utc>,
    ends_at: DateTime<Utc>,
}

/// How far below the top of the element that handles `ev` the pointer is, in pixels.
#[cfg(target_arch = "wasm32")]
fn pointer_below_top(ev: &DragEvent) -> f64 {
    use leptos::wasm_bindgen::JsCast;
    let top = ev
        .current_target()
        .and_then(|t| t.dyn_into::<leptos::web_sys::Element>().ok())
        .map_or(0.0, |el| el.get_bounding_client_rect().top());
    f64::from(ev.client_y()) - top
}

#[cfg(not(target_arch = "wasm32"))]
fn pointer_below_top(_: &DragEvent) -> f64 {
    0.0
}

/// Marks the drag as a move of the block with `key`; some browsers start none without data.
#[cfg(target_arch = "wasm32")]
fn start_drag(ev: &DragEvent, key: &str) {
    if let Some(dt) = ev.data_transfer() {
        let _ = dt.set_data("text/plain", key);
        dt.set_effect_allowed("move");
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn start_drag(_: &DragEvent, _: &str) {}

/// Where in a block it was picked up.
fn grab_offset(ev: &DragEvent) -> f64 {
    pointer_below_top(ev)
}

/// Where in a day column the pointer let go.
fn drop_top(ev: &DragEvent) -> f64 {
    pointer_below_top(ev)
}

fn scope_of(value: &str) -> RecurrenceScope {
    match value {
        "following" => RecurrenceScope::Following,
        "all" => RecurrenceScope::All,
        _ => RecurrenceScope::This,
    }
}

/// The times of a timed meeting in the zone it was planned in, when the screens show another:
/// `Europe/Brussels: 16:00 - 17:00`.
fn own_zone_times(e: &CalendarEvent) -> Option<String> {
    let shown = zone::view_zone()?;
    let own = zone::parse_zone(&e.time_zone)?;
    if e.all_day || own == shown {
        return None;
    }
    Some(format!(
        "{}: {} - {}",
        own.name(),
        time_label(zone::zone_clock(own, e.starts_at)),
        time_label(zone::zone_clock(own, e.ends_at))
    ))
}

/// Whether the caller may drag the entry: their own timed meeting.
fn movable(e: &Entry) -> bool {
    e.item.kind == AgendaKind::Meeting
        && e.item.event_id.is_some()
        && !e.item.all_day
        && e.item.can_edit
}

/// An agenda item in local time.
#[derive(Clone)]
struct Entry {
    item: AgendaItem,
    start: NaiveDateTime,
    end: NaiveDateTime,
}

fn entries_of(agenda: &Agenda) -> Vec<Entry> {
    let mut seen = std::collections::HashSet::new();
    let mut out = Vec::new();
    for item in &agenda.items {
        if item.kind == AgendaKind::Meeting
            && let Some(id) = item.event_id
            && !seen.insert((id, item.recurrence_id))
        {
            continue;
        }
        let (start, end) = match (item.all_day, item.start_date) {
            (true, Some(s)) => {
                let e = item.end_date.unwrap_or(s) + Days::new(1);
                (
                    s.and_hms_opt(0, 0, 0).unwrap_or_default(),
                    e.and_hms_opt(0, 0, 0).unwrap_or_default(),
                )
            }
            _ => (utc_to_local(item.starts_at), utc_to_local(item.ends_at)),
        };
        out.push(Entry {
            item: item.clone(),
            start,
            end,
        });
    }
    out
}

fn kind_class(kind: AgendaKind) -> &'static str {
    match kind {
        AgendaKind::Meeting => "tc-cal-meeting",
        AgendaKind::Busy => "tc-cal-busy",
        AgendaKind::FieldJob => "tc-cal-job",
        AgendaKind::Activity => "tc-cal-activity",
        AgendaKind::Absence => "tc-cal-absence",
    }
}

fn kind_label(kind: AgendaKind) -> String {
    match kind {
        AgendaKind::Meeting => tr("calendar.kind_meeting", "Meeting"),
        AgendaKind::Busy => tr("calendar.busy", "Busy"),
        AgendaKind::FieldJob => tr("calendar.kind_job", "Field job"),
        AgendaKind::Activity => tr("calendar.kind_activity", "Activity"),
        AgendaKind::Absence => tr("calendar.kind_absence", "Absence"),
    }
}

fn weekday_label(d: Weekday) -> String {
    match d {
        Weekday::Mon => tr("calendar.weekday.mon", "Mon"),
        Weekday::Tue => tr("calendar.weekday.tue", "Tue"),
        Weekday::Wed => tr("calendar.weekday.wed", "Wed"),
        Weekday::Thu => tr("calendar.weekday.thu", "Thu"),
        Weekday::Fri => tr("calendar.weekday.fri", "Fri"),
        Weekday::Sat => tr("calendar.weekday.sat", "Sat"),
        Weekday::Sun => tr("calendar.weekday.sun", "Sun"),
    }
}

fn day_label(d: NaiveDate) -> String {
    format!(
        "{} {:02}/{:02}",
        weekday_label(d.weekday()),
        d.day(),
        d.month()
    )
}

fn time_label(t: NaiveDateTime) -> String {
    format!("{:02}:{:02}", t.hour(), t.minute())
}

fn csv(ids: &[Uuid]) -> Option<String> {
    (!ids.is_empty()).then(|| {
        ids.iter()
            .map(Uuid::to_string)
            .collect::<Vec<_>>()
            .join(",")
    })
}

fn response_text(r: AttendeeResponse) -> String {
    match r {
        AttendeeResponse::NeedsAction => tr("calendar.resp_needs_action", "No answer yet"),
        AttendeeResponse::Accepted => tr("calendar.resp_accepted", "Accepted"),
        AttendeeResponse::Declined => tr("calendar.resp_declined", "Declined"),
        AttendeeResponse::Tentative => tr("calendar.resp_tentative", "Maybe"),
    }
}

/// Whether "Me" is ticked: chosen, or implied because nobody is (the server then shows the
/// caller's own agenda).
fn shows_me(people: &[Uuid], teams: &[Uuid], me: Uuid) -> bool {
    people.contains(&me) || (people.is_empty() && teams.is_empty())
}

/// Before the first colleague or team is added, makes the implied "Me" explicit so that the
/// caller's own agenda stays in the selection.
fn keep_me(people: RwSignal<Vec<Uuid>>, teams: RwSignal<Vec<Uuid>>, me: Option<Uuid>) {
    if let Some(me) = me
        && people.with_untracked(Vec::is_empty)
        && teams.with_untracked(Vec::is_empty)
    {
        people.set(vec![me]);
    }
}

/// The meeting of a block that was clicked, to open.
type Opened = (Uuid, Option<DateTime<Utc>>);

#[component]
pub fn CalendarPage() -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let has_perm = move |perm: &'static str| {
        ctx.session
            .with(|s| s.as_ref().is_some_and(|sess| sess.me.has_permission(perm)))
    };
    let can_read = move || has_perm("calendar.read");
    let can_write = move || has_perm("calendar.write");
    let me = move || ctx.session.with(|s| s.as_ref().map(|sess| sess.me.user_id));

    let week = RwSignal::new(week_start(zone::view_today()));
    // The zone the times are shown in, from the settings; nothing is loaded before it is known.
    let zone_name = RwSignal::new(Option::<String>::None);
    let zone_ready = RwSignal::new(false);
    let zone_asked = StoredValue::new(false);
    let zone_guard = RequestGuard::new();
    // A zone answer is awaited: a form opened now would take its clock fields in one zone and
    // be saved in the other, so none opens until it is in.
    let zone_loading = RwSignal::new(false);
    // A settings save is under way (perhaps with its dialog already closed): it may change the
    // zone, so no form opens until it and the zone refresh after it are done.
    let settings_saving = RwSignal::new(false);
    // The meeting being dragged, and how far below its top it was picked up (pixels).
    // The dragged meeting, how far below its own start it was picked up (in pixels), and how
    // many minutes before the picked day it began.
    let dragging = StoredValue::new(Option::<(Entry, f64, i64)>::None);
    let pending_move = RwSignal::new(Option::<PendingMove>::None);
    let move_scope = RwSignal::new("this".to_string());
    let agenda = RwSignal::new(Option::<Agenda>::None);
    let directory = RwSignal::new(Option::<CalendarDirectory>::None);
    let people = RwSignal::new(Vec::<Uuid>::new());
    let teams = RwSignal::new(Vec::<Uuid>::new());
    let loading = RwSignal::new(false);
    let fb = Feedback::new();
    let guard = RequestGuard::new();
    let opened = RwSignal::new(Option::<Opened>::None);
    // Set by the meeting detail when an answer or cancellation went through, so that every way
    // of closing it (its own button, the modal's close button, Escape, the backdrop) reloads.
    let detail_changed = RwSignal::new(false);
    let form_seed = RwSignal::new(Option::<FormSeed>::None);
    let settings_open = RwSignal::new(false);
    let picker_open = RwSignal::new(false);

    let reload = Callback::new(move |_| {
        if !can_read() || !zone_ready.get_untracked() {
            return;
        }
        let from = week.get_untracked();
        let to = from + Days::new(7);
        let users = csv(&people.get_untracked());
        let team_ids = csv(&teams.get_untracked());
        let seq = guard.bump();
        set_alive(loading, true);
        spawn_api(
            ctx,
            move |client| async move {
                client
                    .calendar_agenda(&AgendaParams {
                        from: local_to_utc(from.and_hms_opt(0, 0, 0).unwrap_or_default()),
                        to: local_to_utc(to.and_hms_opt(0, 0, 0).unwrap_or_default()),
                        users,
                        teams: team_ids,
                    })
                    .await
            },
            move |res| {
                // An older answer leaves `loading` alone: the newer request is still under way.
                if !guard.is_current(seq) {
                    return;
                }
                set_alive(loading, false);
                match res {
                    Ok(loaded) => {
                        set_alive(agenda, Some(loaded));
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    let load_zone = move || {
        let seq = zone_guard.bump();
        zone_loading.set(true);
        spawn_api(
            ctx,
            move |client| async move { client.calendar_settings().await },
            move |res| {
                // Only the latest answer, and only while this page is shown, sets the zone the
                // conversions use: an older one could put the times in another zone than the
                // one the toolbar names.
                if !zone_guard.is_current(seq) {
                    return;
                }
                set_alive(zone_loading, false);
                // Without the settings the browser's zone stands in.
                let zone = zone::set_view_zone(res.ok().map(|s| s.effective_time_zone).as_deref());
                if !zone_ready.get_untracked() {
                    set_alive(week, week_start(zone::view_today()));
                }
                set_alive(zone_name, zone.map(|z| z.name().to_string()));
                set_alive(zone_ready, true);
            },
        );
    };
    Effect::new(move |_| {
        if ctx.session.get().is_some() && can_read() && !zone_asked.get_value() {
            zone_asked.set_value(true);
            load_zone();
        }
    });

    Effect::new(move |_| {
        let _ = ctx.session.get();
        let _ = week.get();
        let _ = people.get();
        let _ = teams.get();
        let _ = zone_ready.get();
        let _ = zone_name.get();
        reload.run(());
    });

    let send_move = move |m: PendingMove, scope: Option<RecurrenceScope>| {
        spawn_api(
            ctx,
            move |client| async move {
                client
                    .update_calendar_event(
                        m.id,
                        &ScopeParams {
                            scope,
                            occurrence: m.occurrence,
                        },
                        &tradocraft_api_client::EventPatch {
                            starts_at: Some(m.starts_at),
                            ends_at: Some(m.ends_at),
                            ..Default::default()
                        },
                    )
                    .await
            },
            move |res| {
                match res {
                    Ok(_) => {
                        fb.ok(format!(
                            "{} {}",
                            tr("calendar.moved_to", "Meeting moved to"),
                            time_label(utc_to_local(m.starts_at))
                        ));
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
                reload.run(());
            },
        );
    };
    // A meeting dropped at `start` (a clock time of the shown zone) keeps its length; a series
    // first asks which meetings move.
    let move_to = move |e: Entry, start: NaiveDateTime| {
        let Some(id) = e.item.event_id else {
            return;
        };
        let Some(starts_at) = moved_start(&e, start) else {
            return;
        };
        let m = PendingMove {
            id,
            occurrence: e.item.recurrence_id,
            starts_at,
            ends_at: starts_at + (e.item.ends_at - e.item.starts_at),
        };
        if m.occurrence.is_some() {
            move_scope.set("this".into());
            pending_move.set(Some(m));
        } else {
            send_move(m, None);
        }
    };

    let close_detail = Callback::new(move |_: ()| {
        opened.set(None);
        if detail_changed.get_untracked() {
            detail_changed.set(false);
            reload.run(());
        }
    });

    // The colleagues with their zones; read again after the settings change, since the form
    // counts weekdays in the caller's own zone.
    // Only the newest answer counts: an older one may still hold a zone from before a later save.
    let directory_guard = RequestGuard::new();
    // The newest request failing leaves no directory (the answers before it were set aside), so
    // it is asked again a few times, a little later each time.
    let directory_retry = RwSignal::new(0u32);
    let directory_failures = StoredValue::new(0u32);
    let load_directory = move || {
        let seq = directory_guard.bump();
        spawn_api(
            ctx,
            move |client| async move { client.calendar_directory().await },
            move |res| {
                if !directory_guard.is_current(seq) {
                    return;
                }
                match res {
                    Ok(d) => {
                        directory_failures.try_set_value(0);
                        set_alive(directory, Some(d));
                    }
                    Err(_) => {
                        let failed = directory_failures
                            .try_update_value(|n| {
                                *n += 1;
                                *n
                            })
                            .unwrap_or(u32::MAX);
                        if failed <= DIRECTORY_RETRIES {
                            set_timeout(
                                // Not when a newer request was started meanwhile: asking again
                                // would set that one's answer aside.
                                move || {
                                    if directory_guard.is_current(seq) {
                                        directory_retry.try_update(|n| *n += 1);
                                    }
                                },
                                std::time::Duration::from_secs(2 * u64::from(failed)),
                            );
                        }
                    }
                }
            },
        );
    };
    Effect::new(move |_| {
        if directory_retry.get() > 0 {
            load_directory();
        }
    });
    Effect::new(move |_| {
        if ctx.session.get().is_some() && can_read() && directory.get_untracked().is_none() {
            load_directory();
        }
    });

    let navigate = use_navigate();
    let nav_sv = StoredValue::new(navigate);
    let open_item = move |entry: &Entry| {
        let item = &entry.item;
        if item.kind == AgendaKind::Meeting
            && let Some(id) = item.event_id
        {
            opened.set(Some((id, item.recurrence_id)));
        } else if let Some(location) = &item.link_location {
            // The link is a path of the app; the same path exists here where the record has a page.
            nav_sv.with_value(|nav| nav(location, NavigateOptions::default()));
        }
    };

    // Made here, not in the settings dialog: a save still under way when the dialog is closed
    // ends after the dialog is gone, and must still refresh the zone.
    let settings_saved = Callback::new(move |_: ()| {
        settings_open.set(false);
        load_directory();
        // The zone of the screens may have changed.
        load_zone();
    });
    let settings_failed = Callback::new(move |_: ()| {
        // The company zone may be saved even when the rest was not: the zones of the people
        // without their own change with it.
        load_directory();
        load_zone();
    });

    view! {
        <section class="tc-page" data-target="calendar-page">
            <div class="tc-page-header">
                <div>
                    <h1>{move || tr("calendar.title", "Calendar")}</h1>
                    <p class="tc-muted">
                        {move || tr("calendar.subtitle", "Meetings, field jobs, activities and absences of you and your colleagues.")}
                    </p>
                </div>
                <div class="tc-inline-actions">
                    <Show when=can_write>
                        <button
                            type="button"
                            class="tc-btn tc-btn-primary"
                            data-target="calendar-new"
                            // The new meeting starts on today of the zone, known once it is loaded.
                            disabled=move || {
                                !zone_ready.get() || zone_loading.get() || settings_saving.get()
                            }
                            on:click=move |_| form_seed.set(Some(FormSeed::new_at(None)))
                        >
                            {move || tr("calendar.new_meeting", "New meeting")}
                        </button>
                    </Show>
                    <button
                        type="button"
                        class="tc-btn tc-btn-secondary"
                        data-target="calendar-settings"
                        // A save still under way closes the dialog when it is done: no second one
                        // opens before then, so it cannot close that one and lose its edits.
                        disabled=move || settings_saving.get()
                        on:click=move |_| settings_open.set(true)
                    >
                        {move || tr("calendar.settings", "Settings")}
                    </button>
                </div>
            </div>

            <Show
                when=can_read
                fallback=move || view! {
                    <div class="tc-card">
                        <p class="tc-muted">
                            {move || tr("calendar.no_access", "You need the calendar.read permission to see the calendar.")}
                        </p>
                    </div>
                }
            >
                <FeedbackView fb prefix="calendar" dismissible=true />

                <div class="tc-card tc-toolbar">
                    <div class="tc-inline-actions">
                        <button
                            type="button"
                            class="tc-btn tc-btn-secondary"
                            data-target="calendar-prev"
                            on:click=move |_| week.update(|d| *d = *d - Days::new(7))
                        >
                            {move || tr("calendar.previous", "Previous week")}
                        </button>
                        <button
                            type="button"
                            class="tc-btn tc-btn-secondary"
                            data-target="calendar-today"
                            on:click=move |_| week.set(week_start(zone::view_today()))
                        >
                            {move || tr("calendar.today", "Today")}
                        </button>
                        <button
                            type="button"
                            class="tc-btn tc-btn-secondary"
                            data-target="calendar-next"
                            on:click=move |_| week.update(|d| *d = *d + Days::new(7))
                        >
                            {move || tr("calendar.next", "Next week")}
                        </button>
                        <strong data-target="calendar-range">
                            {move || {
                                let w = week.get();
                                format!("{} - {}", day_label(w), day_label(w + Days::new(6)))
                            }}
                        </strong>
                        {move || zone_name.get().map(|z| view! {
                            <button
                                type="button"
                                class="tc-btn tc-btn-secondary"
                                data-target="calendar-zone"
                                title=trs("calendar.zone_hint", "The calendar shows times in this zone. Change it in the calendar settings.")
                                disabled=move || settings_saving.get()
                                on:click=move |_| settings_open.set(true)
                            >
                                {format!("{} {z}", tr("calendar.times_in", "Times in"))}
                            </button>
                        })}
                        <button
                            type="button"
                            class="tc-btn tc-btn-secondary"
                            data-target="calendar-people"
                            on:click=move |_| picker_open.update(|o| *o = !*o)
                        >
                            {move || {
                                let only_me = me().is_some_and(|m| people.get() == vec![m]);
                                let n = people.get().len() + teams.get().len();
                                if n == 0 || (only_me && teams.get().is_empty()) {
                                    tr("calendar.only_me", "Only me")
                                } else {
                                    format!("{} {}", n, tr("calendar.selected", "selected"))
                                }
                            }}
                        </button>
                    </div>
                    <Show when=move || picker_open.get()>
                        <div class="tc-card" data-target="calendar-people-panel">
                            <p class="tc-label">{move || tr("calendar.teams", "Teams")}</p>
                            <div class="tc-inline-actions">
                                {move || directory.get().map(|d| d.teams).unwrap_or_default().into_iter().map(|t| {
                                    let id = t.id;
                                    view! {
                                        <label class="tc-checkbox">
                                            <input
                                                type="checkbox"
                                                prop:checked=move || teams.get().contains(&id)
                                                on:change=move |ev| {
                                                    let on = event_target_checked(&ev);
                                                    keep_me(people, teams, me());
                                                    teams.update(|v| {
                                                        v.retain(|x| *x != id);
                                                        if on { v.push(id); }
                                                    });
                                                }
                                            />
                                            <span>{t.name}</span>
                                        </label>
                                    }
                                }).collect_view()}
                            </div>
                            <p class="tc-label">{move || tr("calendar.colleagues", "Colleagues")}</p>
                            <div class="tc-inline-actions">
                                {move || me().map(|my_id| view! {
                                    <label class="tc-checkbox">
                                        <input
                                            type="checkbox"
                                            data-target="calendar-people-me"
                                            prop:checked=move || shows_me(&people.get(), &teams.get(), my_id)
                                            on:change=move |ev| {
                                                let on = event_target_checked(&ev);
                                                people.update(|v| {
                                                    v.retain(|x| *x != my_id);
                                                    if on { v.push(my_id); }
                                                });
                                            }
                                        />
                                        <span>{trs("calendar.me", "Me")}</span>
                                    </label>
                                })}
                                {move || directory.get().map(|d| d.users).unwrap_or_default().into_iter()
                                    .filter(|u| Some(u.id) != me())
                                    .map(|u| {
                                        let id = u.id;
                                        view! {
                                            <label class="tc-checkbox">
                                                <input
                                                    type="checkbox"
                                                    prop:checked=move || people.get().contains(&id)
                                                    on:change=move |ev| {
                                                        let on = event_target_checked(&ev);
                                                        keep_me(people, teams, me());
                                                        people.update(|v| {
                                                            v.retain(|x| *x != id);
                                                            if on { v.push(id); }
                                                        });
                                                    }
                                                />
                                                <span>{u.display_name}</span>
                                            </label>
                                        }
                                    }).collect_view()}
                            </div>
                        </div>
                    </Show>
                </div>

                <Show when=move || agenda.get().is_some_and(|a| a.truncated)>
                    <div class="tc-alert-error" role="status">
                        {move || tr("calendar.truncated", "Not everything is shown. Pick fewer people.")}
                    </div>
                </Show>

                {move || {
                    let entries = agenda.get().map(|a| entries_of(&a)).unwrap_or_default();
                    let start = week.get();
                    let days: Vec<NaiveDate> = (0..7).map(|i| start + Days::new(i)).collect();
                    let _ = zone_name.get();
                    let today = zone::view_today();
                    let may_move = can_write();
                    let show_all_day = entries.iter().any(|e| e.item.all_day);
                    let open_for_grid = open_item;
                    let heads = days.iter().map(|d| {
                        let d = *d;
                        view! {
                            <div class=if d == today { "tc-cal-head tc-cal-today" } else { "tc-cal-head" }>
                                {day_label(d)}
                            </div>
                        }
                    }).collect_view();
                    let all_day_row = show_all_day.then(|| {
                        let cells = days.iter().map(|d| {
                            let d = *d;
                            let next = d + Days::new(1);
                            let items: Vec<Entry> = entries.iter()
                                .filter(|e| e.item.all_day
                                    && e.start.date() < next && e.end.date() > d)
                                .cloned().collect();
                            view! {
                                <div class="tc-cal-allday-cell">
                                    {items.into_iter().map(|e| {
                                        let label = format!("{}, {}: {}", day_label(d), kind_label(e.item.kind), e.item.title);
                                        let class = format!("tc-cal-chip {}", kind_class(e.item.kind));
                                        let title = e.item.title.clone();
                                        view! {
                                            <button type="button" class=class aria-label=label
                                                on:click=move |_| open_for_grid(&e)>
                                                {title}
                                            </button>
                                        }
                                    }).collect_view()}
                                </div>
                            }
                        }).collect_view();
                        view! { <div class="tc-cal-allday" data-target="calendar-allday"><div class="tc-cal-gutter"></div>{cells}</div> }
                    });
                    let timed: Vec<&Entry> = entries.iter().filter(|e| !e.item.all_day).collect();
                    let spans: Vec<(NaiveDateTime, NaiveDateTime)> =
                        timed.iter().map(|e| (e.start, e.end)).collect();
                    let columns = days.iter().map(|d| {
                        let d = *d;
                        let blocks = place_day(d, &spans).into_iter().map(|p| {
                            let e = (*timed[p.index]).clone();
                            let top = p.start * HOUR_PX / 60;
                            let height = ((p.end - p.start) * HOUR_PX / 60).max(18);
                            let left = 100.0 * p.column as f64 / p.columns as f64;
                            let width = 100.0 / p.columns as f64;
                            let style = format!(
                                "top:{top}px;height:{height}px;left:{left:.2}%;width:{width:.2}%"
                            );
                            let label = format!(
                                "{}, {}: {}, {} - {}",
                                day_label(d),
                                kind_label(e.item.kind),
                                e.item.title,
                                time_label(e.start),
                                time_label(e.end)
                            );
                            let drag = may_move && movable(&e);
                            let class = format!(
                                "tc-cal-block {}{}",
                                kind_class(e.item.kind),
                                if drag { " tc-cal-movable" } else { "" }
                            );
                            let title = e.item.title.clone();
                            let when = format!("{} {}", time_label(e.start), e.item.location.clone().unwrap_or_default());
                            let picked = e.clone();
                            view! {
                                <button type="button" class=class style=style aria-label=label
                                    data-target=format!("calendar-block-{}", e.item.key)
                                    draggable=if drag { "true" } else { "false" }
                                    on:dragstart=move |ev: DragEvent| {
                                        if !drag {
                                            return;
                                        }
                                        start_drag(&ev, &picked.item.key);
                                        // A block that began the day before is drawn from midnight:
                                        // measure from the meeting's own start.
                                        let before = began_before(d, picked.start);
                                        let grab = grab_offset(&ev) + (before * HOUR_PX) as f64 / 60.0;
                                        dragging.set_value(Some((picked.clone(), grab, before)));
                                    }
                                    on:dragend=move |_| dragging.set_value(None)
                                    on:click=move |_| open_for_grid(&e)>
                                    <span class="tc-cal-block-title">{title}</span>
                                    <span class="tc-cal-block-when">{when}</span>
                                </button>
                            }
                        }).collect_view();
                        view! {
                            <div class="tc-cal-col" style=format!("height:{}px", 24 * HOUR_PX)
                                data-target=format!("calendar-col-{d}")
                                on:dragover=move |ev: DragEvent| {
                                    if dragging.with_value(Option::is_some) {
                                        ev.prevent_default();
                                    }
                                }
                                on:drop=move |ev: DragEvent| {
                                    let Some((e, grab, before)) = dragging.get_value() else {
                                        return;
                                    };
                                    ev.prevent_default();
                                    dragging.set_value(None);
                                    let start = dropped_start(d, drop_top(&ev) - grab, before, e.start);
                                    move_to(e, start);
                                }>
                                {blocks}
                            </div>
                        }
                    }).collect_view();
                    let hours = (1..24).map(|h| view! {
                        <div class="tc-cal-hour" style=format!("top:{}px", h * HOUR_PX - 8)>
                            {format!("{h:02}:00")}
                        </div>
                    }).collect_view();

                    // The same items as a list per day: for small screens and screen readers.
                    let list = days.iter().map(|d| {
                        let d = *d;
                        let next = d + Days::new(1);
                        let mut day_items: Vec<Entry> = entries.iter()
                            .filter(|e| e.start.date() < next && e.end.date() > d
                                || (e.start.date() == d))
                            .cloned().collect();
                        day_items.sort_by_key(|e| (!e.item.all_day, e.start));
                        view! {
                            <li>
                                <h3 class="tc-cal-list-day">{day_label(d)}</h3>
                                {if day_items.is_empty() {
                                    view! { <p class="tc-muted">{trs("calendar.empty_day", "Nothing planned")}</p> }.into_any()
                                } else {
                                    view! {
                                        <ul class="tc-cal-list-items">
                                            {day_items.into_iter().map(|e| {
                                                let when = if e.item.all_day {
                                                    tr("calendar.all_day", "All day")
                                                } else {
                                                    format!("{} - {}", time_label(e.start), time_label(e.end))
                                                };
                                                let class = format!("tc-cal-chip {}", kind_class(e.item.kind));
                                                let title = e.item.title.clone();
                                                view! {
                                                    <li>
                                                        <button type="button" class=class on:click=move |_| open_for_grid(&e)>
                                                            {format!("{when} {title}")}
                                                        </button>
                                                    </li>
                                                }
                                            }).collect_view()}
                                        </ul>
                                    }.into_any()
                                }}
                            </li>
                        }
                    }).collect_view();

                    view! {
                        <div class="tc-card tc-cal" data-target="calendar-week" aria-busy=move || loading.get().to_string()>
                            <div class="tc-cal-sticky">
                                <div class="tc-cal-head-row"><div class="tc-cal-gutter"></div>{heads}</div>
                                {all_day_row}
                            </div>
                            <div class="tc-cal-body">
                                <div class="tc-cal-gutter tc-cal-hours" aria-hidden="true"
                                    style=format!("height:{}px", 24 * HOUR_PX)>{hours}</div>
                                {columns}
                            </div>
                        </div>
                        <ul class="tc-cal-list" data-target="calendar-list" aria-label=trs("calendar.agenda_list", "Agenda")>
                            {list}
                        </ul>
                    }
                }}
                <div class="tc-chip-row tc-cal-legend">
                    {[AgendaKind::Meeting, AgendaKind::FieldJob, AgendaKind::Activity, AgendaKind::Absence, AgendaKind::Busy]
                        .into_iter()
                        .map(|k| view! { <span class=format!("tc-cal-chip {}", kind_class(k))>{move || kind_label(k)}</span> })
                        .collect_view()}
                    <Show when=can_write>
                        <span class="tc-muted" data-target="calendar-move-hint">
                            {move || tr("calendar.move_hint", "Drag one of your meetings to move it.")}
                        </span>
                    </Show>
                </div>
            </Show>

            <Modal
                open=Signal::derive(move || opened.get().is_some())
                title=Signal::derive(move || tr("calendar.kind_meeting", "Meeting"))
                on_close=Callback::new(move |_| close_detail.run(()))
                target="calendar-detail"
            >
                {move || opened.get().map(|(id, occurrence)| view! {
                    <MeetingDetail
                        id
                        occurrence
                        can_write=Signal::derive(can_write)
                        changed=detail_changed
                        on_close=Callback::new(move |_| close_detail.run(()))
                        on_edit=Callback::new(move |(event, scope): (CalendarEvent, Option<RecurrenceScope>)| {
                            if zone_loading.get_untracked() || settings_saving.get_untracked() {
                                return;
                            }
                            opened.set(None);
                            form_seed.set(Some(FormSeed::edit(event, scope)));
                        })
                    />
                })}
            </Modal>

            <Modal
                open=Signal::derive(move || form_seed.get().is_some())
                title=Signal::derive(move || {
                    if form_seed.get().is_some_and(|s| s.existing.is_some()) {
                        tr("calendar.change_meeting", "Change meeting")
                    } else {
                        tr("calendar.new_meeting", "New meeting")
                    }
                })
                on_close=Callback::new(move |_| form_seed.set(None))
                close_on_backdrop=false
                target="calendar-form"
            >
                {move || form_seed.get().map(|seed| view! {
                    <MeetingForm
                        seed
                        directory=directory
                        on_done=Callback::new(move |saved: bool| {
                            form_seed.set(None);
                            if saved { reload.run(()); }
                        })
                    />
                })}
            </Modal>

            <Modal
                open=Signal::derive(move || pending_move.get().is_some())
                title=Signal::derive(move || tr("calendar.move_title", "Move meeting"))
                on_close=Callback::new(move |_| pending_move.set(None))
                target="calendar-move"
            >
                <label class="tc-field">
                    <span>{move || tr("calendar.move_which", "This meeting repeats. Which meetings move?")}</span>
                    <select class="tc-select" data-target="calendar-move-scope"
                        prop:value=move || move_scope.get()
                        on:change=move |ev| move_scope.set(event_target_value(&ev))>
                        <option value="this">{trs("calendar.scope_this", "This meeting only")}</option>
                        <option value="following">{trs("calendar.scope_following", "This and the following")}</option>
                        <option value="all">{trs("calendar.scope_all", "All meetings")}</option>
                    </select>
                </label>
                <div class="tc-inline-actions">
                    <button type="button" class="tc-btn tc-btn-primary" data-target="calendar-move-confirm"
                        on:click=move |_| {
                            if let Some(m) = pending_move.get_untracked() {
                                pending_move.set(None);
                                send_move(m, Some(scope_of(&move_scope.get_untracked())));
                            }
                        }>
                        {move || tr("calendar.move", "Move")}
                    </button>
                    <button type="button" class="tc-btn tc-btn-secondary"
                        on:click=move |_| pending_move.set(None)>
                        {move || tr("ui.cancel", "Cancel")}
                    </button>
                </div>
            </Modal>

            <Modal
                open=Signal::derive(move || settings_open.get())
                title=Signal::derive(move || tr("calendar.settings_title", "Calendar settings"))
                on_close=Callback::new(move |_| settings_open.set(false))
                target="calendar-settings-modal"
            >
                {move || settings_open.get().then(|| view! {
                    <SettingsForm on_done=settings_saved on_failed=settings_failed saving=settings_saving />
                })}
            </Modal>
        </section>
    }
}

/// One meeting with the answers of the invited people, and the buttons that apply.
#[component]
fn MeetingDetail(
    id: Uuid,
    occurrence: Option<DateTime<Utc>>,
    can_write: Signal<bool>,
    /// Set once an answer or a cancellation went through; the page reloads when the detail closes.
    changed: RwSignal<bool>,
    on_close: Callback<()>,
    on_edit: Callback<(CalendarEvent, Option<RecurrenceScope>)>,
) -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let event = RwSignal::new(Option::<CalendarEvent>::None);
    let fb = Feedback::new();
    let scope = RwSignal::new("this".to_string());
    let busy = RwSignal::new(false);

    spawn_api(
        ctx,
        move |client| async move { client.get_calendar_event(id, occurrence).await },
        move |res| match res {
            Ok(e) => {
                set_alive(event, Some(e));
            }
            Err(err) => {
                fb.fail(err.user_message());
            }
        },
    );

    let scope_value = move || scope_of(&scope.get());

    let respond = move |response: AttendeeResponse| {
        busy.set(true);
        spawn_api(
            ctx,
            move |client| async move { client.respond_calendar_event(id, response).await },
            move |res| {
                set_alive(busy, false);
                match res {
                    Ok(answered) => {
                        // The answer comes back as the series; keep the occurrence on screen and
                        // take only the answers from it.
                        let _ = event.try_update(|shown| {
                            if let Some(shown) = shown {
                                shown.my_response = answered.my_response;
                                shown.attendees = answered.attendees;
                            }
                        });
                        set_alive(changed, true);
                        fb.ok(tr("calendar.answered", "Answer sent"));
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    };

    let cancel = move |_| {
        let Some(ev) = event.get_untracked() else {
            return;
        };
        let scope = ev.rrule.as_ref().map(|_| scope_value());
        let occurrence = ev
            .recurrence_id
            .or(Some(ev.starts_at))
            .filter(|_| scope.is_some());
        busy.set(true);
        spawn_api(
            ctx,
            move |client| async move {
                client
                    .cancel_calendar_event(ev.id, &ScopeParams { scope, occurrence })
                    .await
            },
            move |res| {
                set_alive(busy, false);
                match res {
                    Ok(()) => {
                        set_alive(changed, true);
                        on_close.run(());
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    };

    view! {
        <div class="tc-stack" data-target="calendar-detail-body">
            <FeedbackView fb prefix="calendar-detail" dismissible=true />
            {move || event.get().map(|e| {
                // The texts are closures of their own: a change of language must not rebuild the
                // choice of meetings below, which would then show another scope than is set.
                let (all_day, starts_at, ends_at) = (e.all_day, e.starts_at, e.ends_at);
                let (start_date, end_date) = (e.start_date, e.end_date);
                let when = move || if all_day {
                    let s = start_date.unwrap_or_else(|| utc_to_local(starts_at).date());
                    let en = end_date.unwrap_or(s);
                    if s == en { format!("{s} ({})", tr("calendar.all_day", "All day")) } else { format!("{s} - {en}") }
                } else {
                    let s = utc_to_local(starts_at);
                    let en = utc_to_local(ends_at);
                    format!("{} {} - {}", s.date(), time_label(s), time_label(en))
                };
                let resources = e.resources.iter().map(|r| r.name.as_str()).collect::<Vec<_>>().join(", ");
                let organizer = e.organizer_name.clone();
                let own_zone = own_zone_times(&e);
                let repeating = e.rrule.is_some();
                let editable = e.can_edit && can_write.get() && e.status == EventStatus::Confirmed;
                let can_answer = e.my_response.is_some() && !e.can_edit && can_write.get();
                let my = e.my_response;
                let for_edit = e.clone();
                view! {
                    <h3>{e.title.clone()}</h3>
                    <p data-target="calendar-detail-when">{when}</p>
                    {own_zone.map(|t| view! { <p class="tc-muted" data-target="calendar-detail-own-zone">{t}</p> })}
                    {repeating.then(|| view! { <p class="tc-muted">{trs("calendar.repeating", "Repeating meeting")}</p> })}
                    {(!e.location.is_empty()).then(|| view! { <p>{e.location.clone()}</p> })}
                    {(!e.resources.is_empty()).then(|| view! {
                        <p data-target="calendar-detail-resources">
                            {move || format!("{}: {resources}", tr("calendar.resources", "Rooms and resources"))}
                        </p>
                    })}
                    {(!e.online_url.is_empty()).then(|| view! {
                        <p><a href=e.online_url.clone() target="_blank" rel="noopener noreferrer">{trs("calendar.join", "Join online")}</a></p>
                    })}
                    <p class="tc-muted">{move || format!("{}: {organizer}", tr("calendar.organizer", "Organizer"))}</p>
                    {(!e.description.is_empty()).then(|| view! { <p>{e.description.clone()}</p> })}
                    {e.record_label.clone().zip(e.record_location.clone()).map(|(label, loc)| view! {
                        <p>
                            <a href=crate::components::shell::app_href(&loc)>
                                {move || format!("{} {label}", tr("calendar.open_record", "Open"))}
                            </a>
                        </p>
                    })}
                    <p class="tc-label">{trs("calendar.attendees", "Invited")}</p>
                    <ul data-target="calendar-detail-attendees">
                        {e.attendees.into_iter().map(|a| view! {
                            <li>{move || format!("{}{} - {}{}",
                                a.display_name,
                                if a.is_organizer { format!(" ({})", tr("calendar.organizer", "Organizer")) } else { String::new() },
                                response_text(a.response),
                                if a.role == tradocraft_api_client::AttendeeRole::Optional { format!(", {}", tr("calendar.optional", "optional")) } else { String::new() })}
                            </li>
                        }).collect_view()}
                    </ul>
                    {can_answer.then(|| view! {
                        <div class="tc-inline-actions" role="group" aria-label=trs("calendar.your_answer", "Your answer")>
                            {[
                                (AttendeeResponse::Accepted, trs("calendar.accept", "Accept"), "calendar-accept"),
                                (AttendeeResponse::Tentative, trs("calendar.resp_tentative", "Maybe"), "calendar-tentative"),
                                (AttendeeResponse::Declined, trs("calendar.decline", "Decline"), "calendar-decline"),
                            ].into_iter().map(|(r, text, target)| view! {
                                <button type="button"
                                    class=if my == Some(r) { "tc-btn tc-btn-primary" } else { "tc-btn tc-btn-secondary" }
                                    aria-pressed=(my == Some(r)).to_string()
                                    disabled=move || busy.get()
                                    data-target=target
                                    on:click=move |_| respond(r)>
                                    {text}
                                </button>
                            }).collect_view()}
                        </div>
                    })}
                    {(editable && repeating).then(|| view! {
                        <label class="tc-field">
                            <span>{trs("calendar.applies_to", "Applies to")}</span>
                            <select class="tc-select" data-target="calendar-scope"
                                on:change=move |ev| scope.set(event_target_value(&ev))>
                                <option value="this" selected=true>{trs("calendar.scope_this", "This meeting only")}</option>
                                <option value="following">{trs("calendar.scope_following", "This and the following")}</option>
                                <option value="all">{trs("calendar.scope_all", "All meetings")}</option>
                            </select>
                        </label>
                    })}
                    <div class="tc-inline-actions">
                        {editable.then(|| view! {
                            <button type="button" class="tc-btn tc-btn-primary" data-target="calendar-edit"
                                disabled=move || busy.get()
                                on:click=move |_| on_edit.run((for_edit.clone(), repeating.then(scope_value)))>
                                {trs("calendar.edit", "Change")}
                            </button>
                            <button type="button" class="tc-btn tc-btn-secondary" data-target="calendar-cancel"
                                disabled=move || busy.get()
                                on:click=cancel>
                                {trs("calendar.cancel_meeting", "Cancel meeting")}
                            </button>
                        })}
                        <button type="button" class="tc-btn tc-btn-secondary" data-target="calendar-close"
                            on:click=move |_| on_close.run(())>
                            {trs("ui.close", "Close")}
                        </button>
                    </div>
                }
            })}
        </div>
    }
}

/// The caller's calendar settings and, for an administrator, the company's time zone.
#[component]
fn SettingsForm(
    on_done: Callback<()>,
    on_failed: Callback<()>,
    /// Owned by the page: set while a save is under way, even after this form is gone.
    saving: RwSignal<bool>,
) -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let fb = Feedback::new();
    let loaded = RwSignal::new(false);
    let zone = RwSignal::new(String::new());
    let company_zone = RwSignal::new(String::new());
    let original_company = RwSignal::new(String::new());
    let reminder = RwSignal::new("15".to_string());
    let mail = RwSignal::new(true);
    let activities = RwSignal::new(true);
    let invites = RwSignal::new(false);
    let microsoft = RwSignal::new(false);
    let microsoft_available = RwSignal::new(false);
    // The switch was changed in the dialog: a later look at the connection keeps that choice.
    let microsoft_touched = RwSignal::new(false);
    let google = RwSignal::new(false);
    let google_available = RwSignal::new(false);
    let google_touched = RwSignal::new(false);
    // Whether the switch is on offer is being asked again: saving waits for the answer.
    let checking = RwSignal::new(false);
    // Counts those questions: only the answer to the last one is taken over.
    let check_round = RwSignal::new(0u32);
    let is_admin = move || {
        ctx.session.with(|s| {
            s.as_ref()
                .is_some_and(|x| x.me.has_permission("users.admin"))
        })
    };

    spawn_api(
        ctx,
        move |client| async move { client.calendar_settings().await },
        move |res| match res {
            Ok(s) => {
                set_alive(zone, s.time_zone.clone().unwrap_or_default());
                set_alive(company_zone, s.company_time_zone.clone());
                set_alive(original_company, s.company_time_zone);
                set_alive(
                    reminder,
                    s.reminder_minutes
                        .map(|m| m.to_string())
                        .unwrap_or_default(),
                );
                set_alive(mail, s.email_notifications);
                set_alive(activities, s.activity_reminders);
                set_alive(invites, s.invite_mails);
                set_alive(microsoft, s.microsoft_sync);
                set_alive(microsoft_available, s.microsoft_available);
                set_alive(google, s.google_sync);
                set_alive(google_available, s.google_available);
                set_alive(loaded, true);
            }
            Err(err) => {
                fb.fail(err.user_message());
            }
        },
    );

    let save = move |_| {
        // One save at a time: each clears the shared flag when done.
        if checking.get_untracked() || saving.get_untracked() {
            return;
        }
        if !zone_ok(&zone.get_untracked()) || !zone_ok(&company_zone.get_untracked()) {
            fb.fail(tr(
                "calendar.zone_unknown",
                "Choose a time zone from the list.",
            ));
            return;
        }
        let input = CalendarSettingsInput {
            time_zone: Some(zone.get_untracked().trim().to_string()).filter(|z| !z.is_empty()),
            reminder_minutes: reminder.get_untracked().trim().parse::<i32>().ok(),
            email_notifications: mail.get_untracked(),
            activity_reminders: activities.get_untracked(),
            invite_mails: Some(invites.get_untracked()),
            // Only offered while the company is connected; otherwise the choice is kept, unless
            // the other calendar is switched on: meetings go to one calendar.
            microsoft_sync: if microsoft_available.get_untracked() {
                Some(microsoft.get_untracked())
            } else {
                (google_available.get_untracked() && google.get_untracked()).then_some(false)
            },
            google_sync: if google_available.get_untracked() {
                Some(google.get_untracked())
            } else {
                (microsoft_available.get_untracked() && microsoft.get_untracked()).then_some(false)
            },
        };
        let new_company = company_zone.get_untracked().trim().to_string();
        let change_company = is_admin()
            && !new_company.is_empty()
            && new_company != original_company.get_untracked();
        saving.set(true);
        spawn_api(
            ctx,
            move |client| async move {
                if change_company {
                    client
                        .save_company_time_zone(&CompanyTimeZoneInput {
                            time_zone: new_company,
                        })
                        .await?;
                }
                client.save_calendar_settings(&input).await
            },
            move |res| {
                // Cleared first: a zone refresh the callbacks start holds forms back from here.
                set_alive(saving, false);
                match res {
                    Ok(_) => on_done.run(()),
                    Err(err) => {
                        fb.fail(err.user_message());
                        if change_company {
                            on_failed.run(());
                        }
                    }
                }
            },
        );
    };

    let refresh = Callback::new(move |()| {
        // Whether the personal sync is on offer may have changed; only that is
        // taken over, what was edited in the dialog stays. Saving waits for it.
        checking.set(true);
        let round = check_round.get_untracked().wrapping_add(1);
        check_round.set(round);
        spawn_api(
            ctx,
            move |client| async move { client.calendar_settings().await },
            move |res| {
                if check_round.try_get_untracked() != Some(round) {
                    // A later question was asked: its answer counts.
                    return;
                }
                match res {
                    Ok(s) => {
                        if !microsoft_touched.get_untracked() {
                            set_alive(microsoft, s.microsoft_sync);
                        }
                        set_alive(microsoft_available, s.microsoft_available);
                        if !google_touched.get_untracked() {
                            set_alive(google, s.google_sync);
                        }
                        set_alive(google_available, s.google_available);
                    }
                    Err(err) => {
                        // Not known: the save leaves the choice as stored.
                        set_alive(microsoft_available, false);
                        set_alive(google_available, false);
                        fb.fail(err.user_message());
                    }
                }
                set_alive(checking, false);
            },
        );
    });

    view! {
        <div class="tc-stack" data-target="calendar-settings-body">
            <FeedbackView fb prefix="calendar-settings" dismissible=true />
            <Show when=move || loaded.get()>
                <label class="tc-field">
                    <span>{trs("calendar.my_zone", "My time zone (empty: the company zone)")}</span>
                    <ZoneInput value=zone target="calendar-settings-zone"
                        placeholder=company_zone.get_untracked() />
                </label>
                <label class="tc-field">
                    <span>{trs("calendar.reminder", "Reminder before a meeting (minutes, empty: none)")}</span>
                    <input class="tc-input" type="number" min="0"
                        prop:value=move || reminder.get()
                        on:input=move |ev| reminder.set(event_target_value(&ev))
                        data-target="calendar-settings-reminder" />
                </label>
                <label class="tc-checkbox">
                    <input type="checkbox" prop:checked=move || mail.get()
                        on:change=move |ev| mail.set(event_target_checked(&ev)) />
                    <span>{trs("calendar.mail_me", "Mail me about invitations and changes")}</span>
                </label>
                <label class="tc-checkbox">
                    <input type="checkbox" prop:checked=move || activities.get()
                        on:change=move |ev| activities.set(event_target_checked(&ev)) />
                    <span>{trs("calendar.mail_activities", "Mail me my due activities")}</span>
                </label>
                <label class="tc-checkbox">
                    <input type="checkbox" prop:checked=move || invites.get()
                        prop:disabled=move || !mail.get()
                        on:change=move |ev| invites.set(event_target_checked(&ev))
                        data-target="calendar-settings-invites" />
                    <span>{trs("calendar.invite_mails", "Invitations as calendar files")}</span>
                </label>
                <p class="tc-label">{trs(
                    "calendar.invite_mails_hint",
                    "Get a real invitation that your calendar program adds and answers, instead of a plain mail",
                )}</p>
                <Show when=move || microsoft_available.get()>
                    <label class="tc-checkbox">
                        <input type="checkbox" prop:checked=move || microsoft.get()
                            on:change=move |ev| {
                                let on = event_target_checked(&ev);
                                microsoft.set(on);
                                microsoft_touched.set(true);
                                // Even when already off: a later look keeps it off.
                                if on {
                                    google.set(false);
                                    google_touched.set(true);
                                }
                            }
                            data-target="calendar-settings-microsoft" />
                        <span>{trs("calendar.microsoft_sync", "Put my meetings in my Microsoft 365 calendar")}</span>
                    </label>
                    <p class="tc-label">{trs(
                        "calendar.microsoft_sync_hint",
                        "Meetings you organize from now on go to the Outlook calendar of your e-mail address in TradoCraft, and Outlook sends the invitations and collects the answers. A meeting that repeats in a way Outlook cannot (for example on the 31st) keeps its invitations by e-mail.",
                    )}</p>
                </Show>
                <Show when=move || google_available.get()>
                    <label class="tc-checkbox">
                        <input type="checkbox" prop:checked=move || google.get()
                            on:change=move |ev| {
                                let on = event_target_checked(&ev);
                                google.set(on);
                                google_touched.set(true);
                                if on {
                                    microsoft.set(false);
                                    microsoft_touched.set(true);
                                }
                            }
                            data-target="calendar-settings-google" />
                        <span>{trs("calendar.google_sync", "Put my meetings in my Google calendar")}</span>
                    </label>
                    <p class="tc-label">{trs(
                        "calendar.google_sync_hint",
                        "Meetings you organize from now on go to the Google calendar of your e-mail address in TradoCraft, and Google sends the invitations and collects the answers. Your meetings go to one calendar: Microsoft 365 or Google.",
                    )}</p>
                </Show>
                <Show when=is_admin>
                    <label class="tc-field">
                        <span>{trs("calendar.company_zone", "Company time zone")}</span>
                        <ZoneInput value=company_zone target="calendar-settings-company-zone" />
                    </label>
                </Show>
                <div class="tc-inline-actions">
                    <button type="button" class="tc-btn tc-btn-primary" data-target="calendar-settings-save"
                        prop:disabled=move || checking.get() || saving.get()
                        on:click=save>{trs("ui.save", "Save")}</button>
                </div>
                <FeedSection />
                <Show when=is_admin>
                    <ResourcesSection />
                    <MicrosoftSection on_changed=refresh />
                    <GoogleSection on_changed=refresh />
                </Show>
            </Show>
        </div>
    }
}

fn resource_kind_label(k: ResourceKind) -> String {
    match k {
        ResourceKind::Room => tr("calendar.resource_room", "Room"),
        ResourceKind::Vehicle => tr("calendar.resource_vehicle", "Vehicle"),
        ResourceKind::Equipment => tr("calendar.resource_equipment", "Equipment"),
    }
}

/// The rooms and other resources meetings can book (ADR 0137), for an administrator: add one,
/// and take one out of use (it keeps its bookings) or back.
#[component]
fn ResourcesSection() -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let fb = Feedback::new();
    let list = RwSignal::new(Vec::<CalendarResource>::new());
    let name = RwSignal::new(String::new());
    let kind = RwSignal::new(ResourceKind::Room);
    let capacity = RwSignal::new(String::new());
    let busy = RwSignal::new(false);
    // Only the latest list is shown: a slower, older answer does not overwrite a newer one.
    let guard = RequestGuard::new();
    let reload = move || {
        let seq = guard.bump();
        spawn_api(
            ctx,
            move |client| async move { client.calendar_resources(true).await },
            move |res| match res {
                _ if !guard.is_current(seq) => {}
                Ok(v) => {
                    set_alive(list, v);
                }
                Err(err) => {
                    fb.fail(err.user_message());
                }
            },
        );
    };
    reload();
    // A saved resource is shown at once; the refresh after it replaces the list only when it
    // succeeds, so a failed refresh does not hide what was saved.
    let keep = move |saved: CalendarResource| {
        list.update(|v| match v.iter_mut().find(|r| r.id == saved.id) {
            Some(r) => *r = saved,
            None => v.push(saved),
        });
    };

    let add = move |_| {
        let seats = capacity.get_untracked().trim().to_string();
        let capacity_value = if seats.is_empty() {
            None
        } else {
            match seats.parse::<i32>() {
                Ok(n) if n >= 1 => Some(n),
                _ => {
                    fb.fail(tr(
                        "calendar.err_seats",
                        "Enter the number of seats as a whole number of 1 or more.",
                    ));
                    return;
                }
            }
        };
        let input = ResourceInput {
            name: name.get_untracked().trim().to_string(),
            kind: Some(kind.get_untracked()),
            capacity: capacity_value,
            description: String::new(),
        };
        if input.name.is_empty() {
            return;
        }
        fb.clear();
        busy.set(true);
        spawn_api(
            ctx,
            move |client| async move { client.create_calendar_resource(&input).await },
            move |res| {
                set_alive(busy, false);
                match res {
                    Ok(saved) => {
                        set_alive(name, String::new());
                        set_alive(capacity, String::new());
                        keep(saved);
                        reload();
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    };

    let set_active = move |id: Uuid, active: bool| {
        fb.clear();
        busy.set(true);
        let patch = ResourcePatch {
            active: Some(active),
            ..Default::default()
        };
        spawn_api(
            ctx,
            move |client| async move { client.update_calendar_resource(id, &patch).await },
            move |res| {
                set_alive(busy, false);
                match res {
                    Ok(saved) => {
                        keep(saved);
                        reload();
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                        // The checkbox was flipped by the click: show the resource as it is.
                        reload();
                    }
                }
            },
        );
    };

    view! {
        <section class="tc-stack" data-target="calendar-resources">
            <h3 class="tc-fs-16">{trs("calendar.resources", "Rooms and resources")}</h3>
            <p class="tc-label">{trs(
                "calendar.resources_hint",
                "Rooms, vehicles and equipment that can be booked with a meeting. Each is booked by one meeting at a time; switch one off to stop new bookings.",
            )}</p>
            <FeedbackView fb prefix="calendar-resources" dismissible=true />
            <div class="tc-checkbox-grid">
                {move || list.get().into_iter().map(|r| {
                    let id = r.id;
                    let active = r.active;
                    let text = move || {
                        let detail = match r.capacity {
                            Some(c) => format!("{} · {c} {}", resource_kind_label(r.kind), tr("calendar.resource_seats", "seats")),
                            None => resource_kind_label(r.kind),
                        };
                        format!("{} ({detail})", r.name)
                    };
                    view! {
                        <label class="tc-checkbox">
                            <input type="checkbox" prop:checked=active
                                prop:disabled=move || busy.get()
                                on:change=move |ev| set_active(id, event_target_checked(&ev))
                                data-target=format!("calendar-resource-{id}") />
                            <span>{text}</span>
                        </label>
                    }
                }).collect_view()}
            </div>
            <div class="tc-inline-actions">
                <input class="tc-input" type="text"
                    placeholder=trs("calendar.resource_name", "Name")
                    prop:value=move || name.get()
                    prop:disabled=move || busy.get()
                    on:input=move |ev| name.set(event_target_value(&ev))
                    data-target="calendar-resource-name" />
                <select class="tc-select" data-target="calendar-resource-kind"
                    prop:disabled=move || busy.get()
                    on:change=move |ev| kind.set(match event_target_value(&ev).as_str() {
                        "vehicle" => ResourceKind::Vehicle,
                        "equipment" => ResourceKind::Equipment,
                        _ => ResourceKind::Room,
                    })>
                    <option value="room" selected=move || kind.get() == ResourceKind::Room>{move || resource_kind_label(ResourceKind::Room)}</option>
                    <option value="vehicle" selected=move || kind.get() == ResourceKind::Vehicle>{move || resource_kind_label(ResourceKind::Vehicle)}</option>
                    <option value="equipment" selected=move || kind.get() == ResourceKind::Equipment>{move || resource_kind_label(ResourceKind::Equipment)}</option>
                </select>
                <input class="tc-input" type="number" min="1"
                    placeholder=trs("calendar.resource_capacity", "Seats")
                    prop:value=move || capacity.get()
                    prop:disabled=move || busy.get()
                    on:input=move |ev| capacity.set(event_target_value(&ev))
                    data-target="calendar-resource-capacity" />
                <button type="button" class="tc-btn" data-target="calendar-resource-add"
                    prop:disabled=move || busy.get() || name.with(|n| n.trim().is_empty())
                    on:click=add>{trs("ui.add", "Add")}</button>
            </div>
        </section>
    }
}

/// The status line of a Microsoft 365 connection.
fn microsoft_status(c: &MicrosoftConnection) -> String {
    sync_status(c.last_error.as_deref(), c.last_ok_at)
}

/// The status line of a calendar connection: what went wrong, else when it last synced.
fn sync_status(last_error: Option<&str>, last_ok_at: Option<DateTime<Utc>>) -> String {
    match (last_error, last_ok_at) {
        (Some(e), _) => format!(
            "{} {e}",
            tr("calendar.microsoft_error", "Last attempt failed:")
        ),
        (None, Some(at)) => format!(
            "{} {:04}-{:02}-{:02} {:02}:{:02} UTC",
            tr("calendar.microsoft_ok", "Last synced:"),
            at.year(),
            at.month(),
            at.day(),
            at.hour(),
            at.minute()
        ),
        (None, None) => tr("calendar.microsoft_waiting", "Not synced yet."),
    }
}

/// The company's Microsoft 365 connection for the calendar sync (ADR 0128), for an
/// administrator. `on_changed` runs after the connection was saved or removed.
#[component]
fn MicrosoftSection(on_changed: Callback<()>) -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let fb = Feedback::new();
    let current = RwSignal::new(None::<MicrosoftConnection>);
    let tenant = RwSignal::new(String::new());
    let client_id = RwSignal::new(String::new());
    let secret_ref = RwSignal::new(String::new());
    let active = RwSignal::new(true);
    let busy = RwSignal::new(false);
    // The fields are read-only until the connection is loaded, and while it is saved, so an answer
    // cannot overwrite what is being typed.
    let loaded = RwSignal::new(false);
    let locked = move || !loaded.get() || busy.get();

    let show = move |c: Option<MicrosoftConnection>| {
        if let Some(c) = &c {
            set_alive(tenant, c.tenant_id.clone());
            set_alive(client_id, c.client_id.clone());
            set_alive(secret_ref, c.secret_ref.clone());
            set_alive(active, c.active);
        }
        set_alive(current, c);
    };

    spawn_api(
        ctx,
        move |client| async move { client.calendar_microsoft_connection().await },
        move |res| match res {
            Ok(v) => {
                show(v.connection);
                set_alive(loaded, true);
            }
            Err(err) => {
                fb.fail(err.user_message());
            }
        },
    );

    let save = move |_| {
        let input = MicrosoftConnectionInput {
            tenant_id: tenant.get_untracked().trim().to_string(),
            client_id: client_id.get_untracked().trim().to_string(),
            secret_ref: secret_ref.get_untracked().trim().to_string(),
            active: active.get_untracked(),
        };
        busy.set(true);
        spawn_api(
            ctx,
            move |client| async move { client.save_calendar_microsoft_connection(&input).await },
            move |res| {
                set_alive(busy, false);
                match res {
                    Ok(v) => {
                        show(v.connection);
                        fb.ok(tr("calendar.microsoft_saved", "Saved."));
                        // Not when the settings closed meanwhile.
                        let _ = on_changed.try_run(());
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    };

    let remove = move |_| {
        busy.set(true);
        spawn_api(
            ctx,
            move |client| async move { client.delete_calendar_microsoft_connection().await },
            move |res| {
                set_alive(busy, false);
                match res {
                    Ok(()) => {
                        set_alive(current, None);
                        set_alive(tenant, String::new());
                        set_alive(client_id, String::new());
                        set_alive(secret_ref, String::new());
                        set_alive(active, true);
                        // Not when the settings closed meanwhile.
                        let _ = on_changed.try_run(());
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    };

    view! {
        <section class="tc-stack" data-target="calendar-microsoft">
            <h3 class="tc-fs-16">{trs("calendar.microsoft_title", "Microsoft 365 calendars")}</h3>
            <p class="tc-label">{trs(
                "calendar.microsoft_hint",
                "The company's Entra application (application permission Calendars.ReadWrite). The worker reads its secret from MAILBOX_SECRET_<name>, allowed by MAILBOX_BIND_<name>, as for a helpdesk mailbox.",
            )}</p>
            <FeedbackView fb prefix="calendar-microsoft" dismissible=true />
            <label class="tc-field">
                <span>{trs("calendar.microsoft_tenant", "Tenant (directory id or domain)")}</span>
                <input class="tc-input" type="text"
                    prop:value=move || tenant.get()
                    prop:disabled=locked
                    on:input=move |ev| tenant.set(event_target_value(&ev))
                    data-target="calendar-microsoft-tenant" />
            </label>
            <label class="tc-field">
                <span>{trs("calendar.microsoft_client", "Application (client) id")}</span>
                <input class="tc-input" type="text"
                    prop:value=move || client_id.get()
                    prop:disabled=locked
                    on:input=move |ev| client_id.set(event_target_value(&ev))
                    data-target="calendar-microsoft-client" />
            </label>
            <label class="tc-field">
                <span>{trs("calendar.microsoft_secret_ref", "Secret name")}</span>
                <input class="tc-input" type="text" placeholder="CALENDAR"
                    prop:value=move || secret_ref.get()
                    prop:disabled=locked
                    on:input=move |ev| secret_ref.set(event_target_value(&ev))
                    data-target="calendar-microsoft-secret-ref" />
            </label>
            <label class="tc-checkbox">
                <input type="checkbox" prop:checked=move || active.get()
                    prop:disabled=locked
                    on:change=move |ev| active.set(event_target_checked(&ev))
                    data-target="calendar-microsoft-active" />
                <span>{trs("calendar.microsoft_active", "Sync switched on")}</span>
            </label>
            {move || current.with(|c| c.as_ref().map(|c| view! {
                <p class="tc-label" data-target="calendar-microsoft-status">{microsoft_status(c)}</p>
            }))}
            <div class="tc-inline-actions">
                <button type="button" class="tc-btn" data-target="calendar-microsoft-save"
                    prop:disabled=locked
                    on:click=save>{trs("calendar.microsoft_save", "Save connection")}</button>
                <Show when=move || current.with(Option::is_some)>
                    <button type="button" class="tc-btn" data-target="calendar-microsoft-remove"
                        prop:disabled=locked
                        on:click=remove>{trs("calendar.microsoft_remove", "Remove connection")}</button>
                </Show>
            </div>
        </section>
    }
}

/// The company's Google Workspace service account for the calendar sync (ADR 0130), for an
/// administrator. `on_changed` runs after the connection was saved or removed.
#[component]
fn GoogleSection(on_changed: Callback<()>) -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let fb = Feedback::new();
    let current = RwSignal::new(None::<GoogleConnection>);
    let account = RwSignal::new(String::new());
    let secret_ref = RwSignal::new(String::new());
    let active = RwSignal::new(true);
    let busy = RwSignal::new(false);
    // Read-only until loaded and while saving, as in the Microsoft 365 section.
    let loaded = RwSignal::new(false);
    let locked = move || !loaded.get() || busy.get();

    let show = move |c: Option<GoogleConnection>| {
        if let Some(c) = &c {
            set_alive(account, c.client_email.clone());
            set_alive(secret_ref, c.secret_ref.clone());
            set_alive(active, c.active);
        }
        set_alive(current, c);
    };

    spawn_api(
        ctx,
        move |client| async move { client.calendar_google_connection().await },
        move |res| match res {
            Ok(v) => {
                show(v.connection);
                set_alive(loaded, true);
            }
            Err(err) => {
                fb.fail(err.user_message());
            }
        },
    );

    let save = move |_| {
        let input = GoogleConnectionInput {
            client_email: account.get_untracked().trim().to_string(),
            secret_ref: secret_ref.get_untracked().trim().to_string(),
            active: active.get_untracked(),
        };
        busy.set(true);
        spawn_api(
            ctx,
            move |client| async move { client.save_calendar_google_connection(&input).await },
            move |res| {
                set_alive(busy, false);
                match res {
                    Ok(v) => {
                        show(v.connection);
                        fb.ok(tr("calendar.microsoft_saved", "Saved."));
                        // Not when the settings closed meanwhile.
                        let _ = on_changed.try_run(());
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    };

    let remove = move |_| {
        busy.set(true);
        spawn_api(
            ctx,
            move |client| async move { client.delete_calendar_google_connection().await },
            move |res| {
                set_alive(busy, false);
                match res {
                    Ok(()) => {
                        set_alive(current, None);
                        set_alive(account, String::new());
                        set_alive(secret_ref, String::new());
                        set_alive(active, true);
                        // Not when the settings closed meanwhile.
                        let _ = on_changed.try_run(());
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    };

    view! {
        <section class="tc-stack" data-target="calendar-google">
            <h3 class="tc-fs-16">{trs("calendar.google_title", "Google calendars")}</h3>
            <p class="tc-label">{trs(
                "calendar.google_hint",
                "The company's Google Workspace service account, with domain-wide delegation for the scope https://www.googleapis.com/auth/calendar.events. The worker finds its key (the JSON key file) in MAILBOX_SECRET_<name>, allowed by MAILBOX_BIND_<name>.",
            )}</p>
            <FeedbackView fb prefix="calendar-google" dismissible=true />
            <label class="tc-field">
                <span>{trs("calendar.google_account", "Service account (address)")}</span>
                <input class="tc-input" type="email"
                    prop:value=move || account.get()
                    prop:disabled=locked
                    on:input=move |ev| account.set(event_target_value(&ev))
                    data-target="calendar-google-account" />
            </label>
            <label class="tc-field">
                <span>{trs("calendar.microsoft_secret_ref", "Secret name")}</span>
                <input class="tc-input" type="text" placeholder="GOOGLE_CALENDAR"
                    prop:value=move || secret_ref.get()
                    prop:disabled=locked
                    on:input=move |ev| secret_ref.set(event_target_value(&ev))
                    data-target="calendar-google-secret-ref" />
            </label>
            <label class="tc-checkbox">
                <input type="checkbox" prop:checked=move || active.get()
                    prop:disabled=locked
                    on:change=move |ev| active.set(event_target_checked(&ev))
                    data-target="calendar-google-active" />
                <span>{trs("calendar.microsoft_active", "Sync switched on")}</span>
            </label>
            {move || current.with(|c| c.as_ref().map(|c| view! {
                <p class="tc-label" data-target="calendar-google-status">
                    {sync_status(c.last_error.as_deref(), c.last_ok_at)}
                </p>
            }))}
            <div class="tc-inline-actions">
                <button type="button" class="tc-btn" data-target="calendar-google-save"
                    prop:disabled=locked
                    on:click=save>{trs("calendar.microsoft_save", "Save connection")}</button>
                <Show when=move || current.with(Option::is_some)>
                    <button type="button" class="tc-btn" data-target="calendar-google-remove"
                        prop:disabled=locked
                        on:click=remove>{trs("calendar.microsoft_remove", "Remove connection")}</button>
                </Show>
            </div>
        </section>
    }
}

/// The full address of a feed link: the API's address in front of the `path` the server returns.
fn feed_url(base_url: &str, path: &str) -> String {
    format!("{}{path}", resolve_base_url(base_url))
}

/// Whether `link` is still the feed link on screen (false once the section is gone).
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
fn still_shown(url: RwSignal<Option<String>>, link: &str) -> bool {
    url.try_with_untracked(|u| u.as_deref() == Some(link))
        .unwrap_or(false)
}

thread_local! {
    /// A new feed link whose section closed before it arrived, with the sign-in it belongs to
    /// (the session epoch): the server already replaced the old link, so it is shown when the
    /// section opens again. Another sign-in, or another company, starts without it.
    static WAITING_FEED_LINK: std::cell::RefCell<Option<(u64, String)>> =
        const { std::cell::RefCell::new(None) };
}

/// Keeps `link` for the sign-in `epoch` (or drops the kept one, with `None`).
fn keep_feed_link(link: Option<(u64, String)>) {
    WAITING_FEED_LINK.with(|w| *w.borrow_mut() = link);
}

/// Takes the link kept for the sign-in `epoch`: shown once, then it is gone.
fn take_feed_link(epoch: u64) -> Option<String> {
    WAITING_FEED_LINK
        .with(|w| w.borrow_mut().take())
        .and_then(|(e, link)| (e == epoch).then_some(link))
}

/// "Subscribe in your calendar app" (ADR 0126): make, renew or revoke the private link of the
/// caller's calendar feed. A new link is shown once.
#[component]
fn FeedSection() -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let fb = Feedback::new();
    let status = RwSignal::new(None::<FeedTokenStatus>);
    let url = RwSignal::new(take_feed_link(ctx.session_epoch.get_untracked()));
    let copied = RwSignal::new(false);
    let busy = RwSignal::new(false);

    spawn_api(
        ctx,
        move |client| async move { client.calendar_feed_token().await },
        move |res| match res {
            Ok(s) => {
                set_alive(status, Some(s));
            }
            Err(err) => {
                fb.fail(err.user_message());
            }
        },
    );

    let base_url = move || match ctx.session.get_untracked().map(|s| s.connection) {
        Some(ConnectionMode::Live(s)) => s.base_url,
        _ => String::new(),
    };

    let create = move |_| {
        busy.set(true);
        let epoch = ctx.session_epoch.get_untracked();
        let base = base_url();
        spawn_api(
            ctx,
            move |client| async move { client.create_calendar_feed_token().await },
            move |res| {
                set_alive(busy, false);
                match res {
                    Ok(made) => {
                        let link = feed_url(&base, &made.path);
                        if !set_alive(url, Some(link.clone())) {
                            // The section closed meanwhile: shown when it opens again.
                            keep_feed_link(Some((epoch, link)));
                            return;
                        }
                        set_alive(copied, false);
                        set_alive(
                            status,
                            Some(FeedTokenStatus {
                                active: true,
                                created_at: Some(made.created_at),
                                used_at: None,
                            }),
                        );
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    };

    let revoke = move |_| {
        busy.set(true);
        spawn_api(
            ctx,
            move |client| async move { client.revoke_calendar_feed_token().await },
            move |res| {
                set_alive(busy, false);
                match res {
                    Ok(()) => {
                        keep_feed_link(None);
                        set_alive(url, None);
                        set_alive(
                            status,
                            Some(FeedTokenStatus {
                                active: false,
                                created_at: None,
                                used_at: None,
                            }),
                        );
                        fb.ok(tr("calendar.feed_revoked", "The link no longer works."));
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    };

    let on_copy = move |_| {
        #[cfg(target_arch = "wasm32")]
        if let (Some(window), Some(link)) = (web_sys::window(), url.get_untracked()) {
            let promise = window.navigator().clipboard().write_text(&link);
            leptos::task::spawn_local(async move {
                // "Copied" is about the link on screen: not when a new one replaced it meanwhile.
                if wasm_bindgen_futures::JsFuture::from(promise).await.is_ok()
                    && still_shown(url, &link)
                {
                    set_alive(copied, true);
                }
            });
        }
    };

    let active = move || status.with(|s| s.as_ref().is_some_and(|s| s.active));

    view! {
        <section class="tc-stack" data-target="calendar-feed">
            <h3 class="tc-fs-16">{trs("calendar.feed_title", "Subscribe in your calendar app")}</h3>
            <p class="tc-label">{trs(
                "calendar.feed_hint",
                "A private link to your meetings, from 30 days ago to a year ahead. Anyone who has the link can read them.",
            )}</p>
            <FeedbackView fb prefix="calendar-feed" dismissible=true />
            {move || match url.get() {
                Some(link) => view! {
                    <div class="tc-stack">
                        <p>{trs("calendar.feed_shown_once", "Copy the link now and add it to your calendar app as a subscription: it is shown only once. A new link stops the old one.")}</p>
                        <code data-target="calendar-feed-url">{link}</code>
                        <div class="tc-inline-actions">
                            <button type="button" class="tc-btn" data-target="calendar-feed-copy"
                                on:click=on_copy>
                                {move || if copied.get() {
                                    tr("calendar.feed_copied", "Copied")
                                } else {
                                    tr("calendar.feed_copy", "Copy link")
                                }}
                            </button>
                        </div>
                    </div>
                }
                .into_any(),
                None => {
                    let line = status.with(|s| match s {
                        Some(FeedTokenStatus { active: true, created_at: Some(at), .. }) => format!(
                            "{} {}",
                            tr("calendar.feed_active", "Link made on"),
                            {
                                let d = at.date_naive();
                                format!("{:04}-{:02}-{:02}", d.year(), d.month(), d.day())
                            },
                        ),
                        Some(_) => tr("calendar.feed_none", "You have no link yet."),
                        None => String::new(),
                    });
                    view! { <p data-target="calendar-feed-status">{line}</p> }.into_any()
                }
            }}
            <div class="tc-inline-actions">
                <button type="button" class="tc-btn" data-target="calendar-feed-create"
                    prop:disabled=move || busy.get() || status.with(|s| s.is_none())
                    on:click=create>
                    {move || if active() {
                        tr("calendar.feed_rotate", "New link")
                    } else {
                        tr("calendar.feed_create", "Create link")
                    }}
                </button>
                <Show when=active>
                    <button type="button" class="tc-btn" data-target="calendar-feed-revoke"
                        prop:disabled=move || busy.get()
                        on:click=revoke>
                        {trs("calendar.feed_revoke", "Revoke link")}
                    </button>
                </Show>
            </div>
        </section>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(kind: &str, can_edit: bool, all_day: bool) -> AgendaItem {
        serde_json::from_value(serde_json::json!({
            "key": "k1", "kind": kind, "user_id": Uuid::nil(), "title": "Kick-off",
            "starts_at": "2027-03-02T14:00:00Z", "ends_at": "2027-03-02T15:00:00Z",
            "all_day": all_day, "event_id": Uuid::nil(), "can_edit": can_edit,
        }))
        .unwrap()
    }

    fn entry(item: AgendaItem) -> Entry {
        Entry {
            start: item.starts_at.naive_utc(),
            end: item.ends_at.naive_utc(),
            item,
        }
    }

    #[test]
    fn a_dropped_meeting_snaps_to_a_quarter_and_stays_in_its_day() {
        let day = NaiveDate::from_ymd_opt(2027, 3, 2).unwrap();
        let at = |h, m| day.and_hms_opt(h, m, 0).unwrap();
        let from = at(14, 5);
        // 40 px an hour: 9 h 05 snaps to 9:00, 9 h 10 to 9:15.
        assert_eq!(dropped_start(day, 9.0 * 40.0 + 3.3, 0, from), at(9, 0));
        assert_eq!(dropped_start(day, 9.0 * 40.0 + 6.7, 0, from), at(9, 15));
        // Above the column or past its end it stays on the day.
        assert_eq!(dropped_start(day, -30.0, 0, from), at(0, 0));
        assert_eq!(dropped_start(day, 24.0 * 40.0 + 50.0, 0, from), at(23, 45));
        // Let go where it was (or nearly), it keeps its odd minutes.
        assert_eq!(dropped_start(day, 14.0 * 40.0 + 5.0, 0, from), from);
    }

    #[test]
    fn a_meeting_let_go_in_place_on_the_night_the_clocks_go_back_stays_put() {
        zone::set_view_zone(Some("Europe/Brussels"));
        // 31 October 2027: 02:30 comes twice in Brussels. This one is the second (01:30 UTC).
        let mut i = item("meeting", true, false);
        i.starts_at = DateTime::parse_from_rfc3339("2027-10-31T01:30:00Z")
            .unwrap()
            .with_timezone(&Utc);
        i.ends_at = i.starts_at + chrono::Duration::hours(1);
        let day = NaiveDate::from_ymd_opt(2027, 10, 31).unwrap();
        let e = Entry {
            start: day.and_hms_opt(2, 30, 0).unwrap(),
            end: day.and_hms_opt(3, 30, 0).unwrap(),
            item: i,
        };
        assert_eq!(moved_start(&e, e.start), None);
        // Moved, it takes the usual reading of the new time.
        assert_eq!(
            moved_start(&e, day.and_hms_opt(10, 0, 0).unwrap()),
            Some(
                DateTime::parse_from_rfc3339("2027-10-31T09:00:00Z")
                    .unwrap()
                    .with_timezone(&Utc)
            )
        );
        zone::set_view_zone(None);
    }

    #[test]
    fn the_part_after_midnight_moves_the_meeting_from_its_own_start() {
        let monday = NaiveDate::from_ymd_opt(2027, 3, 1).unwrap();
        let tuesday = monday.succ_opt().unwrap();
        let from = monday.and_hms_opt(23, 0, 0).unwrap();
        let before = began_before(tuesday, from);
        assert_eq!(before, 60);
        assert_eq!(began_before(monday, from), 0);
        // Picked on Tuesday at the block's top and let go there: nothing moves.
        assert_eq!(dropped_start(tuesday, -40.0, before, from), from);
        // An hour lower: it starts at midnight on Tuesday.
        assert_eq!(
            dropped_start(tuesday, 0.0, before, from),
            tuesday.and_hms_opt(0, 0, 0).unwrap()
        );
        // Far above: no earlier than where it began.
        assert_eq!(dropped_start(tuesday, -400.0, before, from), from);
    }

    #[test]
    fn only_own_timed_meetings_can_be_dragged() {
        assert!(movable(&entry(item("meeting", true, false))));
        assert!(!movable(&entry(item("meeting", false, false))));
        assert!(!movable(&entry(item("meeting", true, true))));
        assert!(!movable(&entry(item("field_job", true, false))));
        // An agenda from an older server, without the field, moves nothing.
        let mut v = serde_json::to_value(item("meeting", true, false)).unwrap();
        v.as_object_mut().unwrap().remove("can_edit");
        assert!(!movable(&entry(serde_json::from_value(v).unwrap())));
    }

    #[test]
    fn a_meeting_planned_elsewhere_shows_its_own_times_too() {
        zone::set_view_zone(Some("America/New_York"));
        let mut e: CalendarEvent = serde_json::from_value(serde_json::json!({
            "id": Uuid::nil(), "uid": "u@x", "sequence": 0, "title": "Kick-off",
            "description": "", "location": "", "online_url": "",
            "starts_at": "2027-03-03T15:00:00Z", "ends_at": "2027-03-03T16:00:00Z",
            "all_day": false, "time_zone": "Europe/Brussels", "organizer_id": Uuid::nil(),
            "organizer_name": "A", "visibility": "public", "status": "confirmed",
            "attendees": [], "can_edit": true,
            "created_at": "2027-02-01T08:00:00Z", "updated_at": "2027-02-01T08:00:00Z",
        }))
        .unwrap();
        assert_eq!(
            own_zone_times(&e).as_deref(),
            Some("Europe/Brussels: 16:00 - 17:00")
        );
        e.time_zone = "America/New_York".into();
        assert_eq!(own_zone_times(&e), None);
        // Shown in the browser's zone: nothing to compare with.
        zone::set_view_zone(None);
        e.time_zone = "Europe/Brussels".into();
        assert_eq!(own_zone_times(&e), None);
    }

    #[test]
    fn a_feed_link_made_after_the_section_closed_is_shown_once_to_the_same_sign_in() {
        keep_feed_link(Some((3, "https://x/new.ics".into())));
        assert_eq!(take_feed_link(3).as_deref(), Some("https://x/new.ics"));
        assert_eq!(take_feed_link(3), None);
        // Another sign-in (or company) does not get it, and it is gone afterwards.
        keep_feed_link(Some((3, "https://x/new.ics".into())));
        assert_eq!(take_feed_link(4), None);
        assert_eq!(take_feed_link(3), None);
        // A revoked link is not shown again.
        keep_feed_link(Some((5, "https://x/new.ics".into())));
        keep_feed_link(None);
        assert_eq!(take_feed_link(5), None);
    }

    #[test]
    fn a_feed_link_puts_the_api_address_in_front_of_the_path() {
        assert_eq!(
            feed_url(
                "https://erp.example.com/",
                "/api/v1/calendar/feed/tcf_ab.ics"
            ),
            "https://erp.example.com/api/v1/calendar/feed/tcf_ab.ics"
        );
    }

    #[test]
    fn the_microsoft_status_says_what_went_wrong_else_when_it_last_synced() {
        let mut c = MicrosoftConnection {
            tenant_id: "contoso.onmicrosoft.com".into(),
            client_id: "11111111-2222-3333-4444-555555555555".into(),
            secret_ref: "CALENDAR".into(),
            active: true,
            last_ok_at: None,
            last_error: None,
            updated_at: "2027-04-01T00:00:00Z".parse().unwrap(),
        };
        assert_eq!(microsoft_status(&c), "Not synced yet.");
        c.last_ok_at = "2027-04-06T08:05:00Z".parse().ok();
        assert_eq!(microsoft_status(&c), "Last synced: 2027-04-06 08:05 UTC");
        c.last_error = Some("HTTP 401".into());
        assert_eq!(microsoft_status(&c), "Last attempt failed: HTTP 401");
    }

    #[test]
    fn copied_is_only_said_of_the_link_on_screen() {
        let owner = Owner::new();
        owner.set();
        let url = RwSignal::new(Some("https://x/new.ics".to_string()));
        assert!(still_shown(url, "https://x/new.ics"));
        assert!(!still_shown(url, "https://x/old.ics"));
        url.set(None);
        assert!(!still_shown(url, "https://x/new.ics"));
    }

    #[test]
    fn me_is_ticked_when_chosen_or_when_nobody_is() {
        let me = Uuid::from_u128(1);
        let other = Uuid::from_u128(2);
        assert!(shows_me(&[], &[], me));
        assert!(shows_me(&[other, me], &[], me));
        assert!(!shows_me(&[other], &[], me));
        assert!(!shows_me(&[], &[other], me));
    }
}
