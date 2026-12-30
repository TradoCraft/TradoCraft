//! Planning board (`/planning`): resource grid, agenda, backlog, conflict detection, and suggestions.

pub mod settings;

use std::collections::BTreeMap;

use chrono::{Days, NaiveDate};
use leptos::ev::SubmitEvent;
use leptos::prelude::*;
use leptos_router::components::A;
use tradocraft_api_client::planning::{
    Board, BoardJob, BoardParams, Conflict, JobSkillsInput, ScheduleInput, ScheduleParams,
    Severity, Skill, SuggestParams, SuggestionOut,
};
use uuid::Uuid;

use crate::components::async_ops::{set_alive, spawn_api, RequestGuard};
use crate::components::chatter::format_timestamp;
use crate::components::feedback::{Feedback, FeedbackView};
use crate::components::modal::Modal;
use crate::components::resource_board::{ResourceBoard, ResourceRow};
use crate::components::shell::app_href;
use crate::pages::field::{format_datetime_local, parse_datetime_local};
use crate::state::AppContext;

#[cfg(target_arch = "wasm32")]
pub fn today_date() -> NaiveDate {
    let date = js_sys::Date::new_0();
    NaiveDate::from_ymd_opt(
        date.get_full_year() as i32,
        date.get_month() + 1,
        date.get_date(),
    )
    .expect("browser date is valid")
}

#[cfg(not(target_arch = "wasm32"))]
pub fn today_date() -> NaiveDate {
    let days = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
        / 86_400;
    NaiveDate::from_ymd_opt(1970, 1, 1).unwrap() + Days::new(days)
}

fn date_range(from: NaiveDate, to: NaiveDate) -> Vec<NaiveDate> {
    let mut days = Vec::new();
    let mut cur = from;
    while cur <= to && days.len() < 62 {
        days.push(cur);
        cur = cur + Days::new(1);
    }
    days
}

fn job_on_day(job: &BoardJob, day: NaiveDate) -> bool {
    let Some(start) = job.scheduled_start else {
        return false;
    };
    let start_day = start.date_naive();
    let end_day = job
        .scheduled_end
        .map(|e| e.date_naive())
        .unwrap_or(start_day);
    day >= start_day && day <= end_day
}

#[component]
pub fn PlanningPage() -> impl IntoView {
    let ctx = expect_context::<AppContext>();

    let from_date = RwSignal::new(today_date());
    let to_date = RwSignal::new(today_date() + Days::new(6));
    let view_mode = RwSignal::new("board".to_string());
    let skill_filter = RwSignal::new(String::new());

    let board = RwSignal::new(Option::<Board>::None);
    let loading = RwSignal::new(false);
    let fb = Feedback::new();

    // Scheduling modal state
    let modal_job = RwSignal::new(Option::<BoardJob>::None);
    let modal_tech_ids = RwSignal::new(Vec::<Uuid>::new());
    let modal_start = RwSignal::new(String::new());
    let modal_end = RwSignal::new(String::new());
    let modal_required_skills = RwSignal::new(Vec::<Uuid>::new());
    let modal_conflicts = RwSignal::new(Vec::<Conflict>::new());
    let modal_conflicts_for = RwSignal::new(Option::<(Uuid, String, String, Vec<Uuid>)>::None);
    let modal_suggestions = RwSignal::new(Vec::<SuggestionOut>::new());
    let modal_fb = Feedback::new();
    let modal_busy_count = RwSignal::new(0_u32);
    let modal_busy = Signal::derive(move || modal_busy_count.get() > 0);
    let modal_guard = RequestGuard::new();

    let guard = RequestGuard::new();

    let has_perm = move |perm: &'static str| {
        ctx.session
            .with(|s| s.as_ref().is_some_and(|sess| sess.me.has_permission(perm)))
    };
    let can_read = move || has_perm("planning.read");
    let can_write = move || has_perm("planning.write");

    let reload_board = Callback::new(move |_| {
        if !can_read() {
            return;
        }
        let from = from_date.get_untracked();
        let to = to_date.get_untracked();
        let seq = guard.bump();
        set_alive(loading, true);
        spawn_api(
            ctx,
            move |client| async move { client.get_planning_board(&BoardParams { from, to }).await },
            move |res| {
                set_alive(loading, false);
                if !guard.is_current(seq) {
                    return;
                }
                match res {
                    Ok(loaded) => {
                        set_alive(board, Some(loaded));
                    }
                    Err(err) => {
                        fb.fail(err.to_string());
                    }
                }
            },
        );
    });

    Effect::new(move |_| {
        let _ = ctx.session.get();
        let _ = from_date.get();
        let _ = to_date.get();
        reload_board.run(());
    });

    let open_schedule_modal = Callback::new(move |job: BoardJob| {
        modal_fb.clear();
        modal_conflicts.set(Vec::new());
        modal_conflicts_for.set(None);
        modal_suggestions.set(Vec::new());
        modal_tech_ids.set(job.technician_ids.clone());
        modal_required_skills.set(job.required_skill_ids.clone());
        if job.scheduled_start.is_some() {
            modal_start.set(format_datetime_local(job.scheduled_start));
            modal_end.set(format_datetime_local(job.scheduled_end));
        } else {
            let day = board
                .get_untracked()
                .map(|b| b.from)
                .unwrap_or_else(|| from_date.get_untracked());
            modal_start.set(format!("{day}T08:00"));
            modal_end.set(format!("{day}T10:00"));
        }
        let jid = job.id;
        let token = modal_guard.bump();
        modal_job.set(Some(job));

        modal_busy_count.update(|c| *c = c.saturating_add(1));
        spawn_api(
            ctx,
            move |client| async move { client.list_job_skills(jid).await },
            move |res| {
                modal_busy_count.update(|c| *c = c.saturating_sub(1));
                let is_active = modal_guard.is_current(token)
                    && modal_job.get_untracked().is_some_and(|j| j.id == jid);
                if !is_active {
                    return;
                }
                match res {
                    Ok(req_skills) => {
                        let ids: Vec<Uuid> = req_skills.into_iter().map(|s: Skill| s.id).collect();
                        set_alive(modal_required_skills, ids);
                    }
                    Err(err) => {
                        modal_fb.fail(err.to_string());
                    }
                }
            },
        );
    });

    let run_schedule = move |dry_run: bool, force: bool| {
        modal_fb.clear();
        let Some(job) = modal_job.get_untracked() else {
            return;
        };
        let raw_start = modal_start.get_untracked();
        let raw_end = modal_end.get_untracked();
        let start = match parse_datetime_local(&raw_start) {
            Ok(Some(dt)) => dt,
            Ok(None) => {
                modal_fb.fail("Scheduled start is required.");
                return;
            }
            Err(msg) => {
                modal_fb.fail(msg);
                return;
            }
        };
        let end = match parse_datetime_local(&raw_end) {
            Ok(Some(dt)) => dt,
            Ok(None) => {
                modal_fb.fail("Scheduled end is required.");
                return;
            }
            Err(msg) => {
                modal_fb.fail(msg);
                return;
            }
        };
        let techs = modal_tech_ids.get_untracked();
        let jid = job.id;
        let check_key = (jid, raw_start, raw_end, techs.clone());
        let input = ScheduleInput {
            scheduled_start: start,
            scheduled_end: end,
            technician_ids: techs,
        };
        let params = ScheduleParams { dry_run, force };
        let token = modal_guard.bump();
        modal_busy_count.update(|c| *c = c.saturating_add(1));
        spawn_api(
            ctx,
            move |client| async move { client.schedule_job(jid, &params, &input).await },
            move |res| {
                modal_busy_count.update(|c| *c = c.saturating_sub(1));
                let is_active = modal_guard.is_current(token)
                    && modal_job.get_untracked().is_some_and(|j| j.id == jid);
                match res {
                    Ok(result) => {
                        if result.applied {
                            reload_board.run(());
                            if is_active {
                                set_alive(modal_conflicts, result.conflicts);
                                set_alive(modal_conflicts_for, Some(check_key));
                                set_alive(modal_job, None);
                                fb.ok("Job scheduled.");
                            }
                            return;
                        }
                        if !is_active {
                            return;
                        }
                        set_alive(modal_conflicts, result.conflicts.clone());
                        set_alive(modal_conflicts_for, Some(check_key));
                        if result.conflicts.is_empty() {
                            modal_fb.ok("No conflicts detected.");
                        } else {
                            modal_fb.fail("Conflicts detected. Review below or force schedule.");
                        }
                    }
                    Err(err) => {
                        if is_active {
                            modal_fb.fail(err.to_string());
                        }
                    }
                }
            },
        );
    };

    let fetch_suggestions = move |_| {
        modal_fb.clear();
        let Some(job) = modal_job.get_untracked() else {
            return;
        };
        let jid = job.id;
        let (from, to) = board
            .get_untracked()
            .map(|b| (b.from, b.to))
            .unwrap_or_else(|| (from_date.get_untracked(), to_date.get_untracked()));
        let token = modal_guard.bump();
        modal_busy_count.update(|c| *c = c.saturating_add(1));
        spawn_api(
            ctx,
            move |client| async move {
                client
                    .get_planning_suggestions(
                        jid,
                        &SuggestParams {
                            from: Some(from),
                            to: Some(to),
                        },
                    )
                    .await
            },
            move |res| {
                modal_busy_count.update(|c| *c = c.saturating_sub(1));
                let is_active = modal_guard.is_current(token)
                    && modal_job.get_untracked().is_some_and(|j| j.id == jid);
                if !is_active {
                    return;
                }
                match res {
                    Ok(list) => {
                        if list.is_empty() {
                            modal_fb.ok("No open slots found in this date range.");
                        }
                        set_alive(modal_suggestions, list);
                    }
                    Err(err) => {
                        modal_fb.fail(err.to_string());
                    }
                }
            },
        );
    };

    let save_required_skills = move |_| {
        modal_fb.clear();
        let Some(job) = modal_job.get_untracked() else {
            return;
        };
        let jid = job.id;
        let skill_ids = modal_required_skills.get_untracked();
        let token = modal_guard.bump();
        modal_busy_count.update(|c| *c = c.saturating_add(1));
        spawn_api(
            ctx,
            move |client| async move {
                client
                    .set_job_skills(jid, &JobSkillsInput { skill_ids })
                    .await
            },
            move |res| {
                modal_busy_count.update(|c| *c = c.saturating_sub(1));
                let is_active = modal_guard.is_current(token)
                    && modal_job.get_untracked().is_some_and(|j| j.id == jid);
                match res {
                    Ok(saved) => {
                        reload_board.run(());
                        if is_active {
                            let ids: Vec<Uuid> = saved.into_iter().map(|s| s.id).collect();
                            set_alive(modal_required_skills, ids);
                            modal_fb.ok("Required skills updated.");
                        }
                    }
                    Err(err) => {
                        if is_active {
                            modal_fb.fail(err.to_string());
                        }
                    }
                }
            },
        );
    };

    view! {
        <section class="tc-page" data-target="planning-page">
            <div class="tc-page-header">
                <div>
                    <h1>"Planning Board"</h1>
                    <p class="tc-muted">"Assign technicians, resolve calendar conflicts, and schedule field jobs."</p>
                </div>
                <div class="tc-inline-actions">
                    <button
                        type="button"
                        class=move || if view_mode.get() == "board" { "tc-btn tc-btn-primary" } else { "tc-btn tc-btn-secondary" }
                        on:click=move |_| view_mode.set("board".to_string())
                        data-target="planning-view-board"
                    >
                        "Board"
                    </button>
                    <button
                        type="button"
                        class=move || if view_mode.get() == "agenda" { "tc-btn tc-btn-primary" } else { "tc-btn tc-btn-secondary" }
                        on:click=move |_| view_mode.set("agenda".to_string())
                        data-target="planning-view-agenda"
                    >
                        "Agenda"
                    </button>
                    <A
                        href=app_href("/planning/settings")
                        attr:class="tc-btn tc-btn-secondary"
                        attr:data-target="planning-settings-link"
                    >
                        "Settings"
                    </A>
                </div>
            </div>

            <Show
                when=can_read
                fallback=move || view! {
                    <div class="tc-card">
                        <p class="tc-muted">"You need planning.read permission to access the planning board."</p>
                    </div>
                }
            >
                <FeedbackView fb prefix="planning" dismissible=true />

                <div class="tc-card tc-toolbar">
                    <div class="tc-inline-actions">
                        <button
                            type="button"
                            class="tc-btn tc-btn-secondary"
                            on:click=move |_| {
                                from_date.update(|d| *d = *d - Days::new(7));
                                to_date.update(|d| *d = *d - Days::new(7));
                            }
                            data-target="planning-prev-week"
                        >
                            "Prev 7d"
                        </button>
                        <label class="tc-field">
                            <span>"From"</span>
                            <input
                                class="tc-input"
                                type="date"
                                prop:value=move || from_date.get().to_string()
                                on:change=move |ev| {
                                    if let Ok(d) = event_target_value(&ev).parse::<NaiveDate>() {
                                        from_date.set(d);
                                    }
                                }
                                data-target="planning-from"
                            />
                        </label>
                        <label class="tc-field">
                            <span>"To"</span>
                            <input
                                class="tc-input"
                                type="date"
                                prop:value=move || to_date.get().to_string()
                                on:change=move |ev| {
                                    if let Ok(d) = event_target_value(&ev).parse::<NaiveDate>() {
                                        to_date.set(d);
                                    }
                                }
                                data-target="planning-to"
                            />
                        </label>
                        <button
                            type="button"
                            class="tc-btn tc-btn-secondary"
                            on:click=move |_| {
                                from_date.update(|d| *d = *d + Days::new(7));
                                to_date.update(|d| *d = *d + Days::new(7));
                            }
                            data-target="planning-next-week"
                        >
                            "Next 7d"
                        </button>
                        <label class="tc-field">
                            <span>"Filter by skill"</span>
                            <select
                                class="tc-input"
                                prop:value=move || skill_filter.get()
                                on:change=move |ev| skill_filter.set(event_target_value(&ev))
                                data-target="planning-skill-filter"
                            >
                                <option value="">"All technicians"</option>
                                {move || board.get().map(|b| b.skills).unwrap_or_default().into_iter().map(|s| view! {
                                    <option value=s.id.to_string()>{format!("{} - {}", s.code, s.name)}</option>
                                }).collect_view()}
                            </select>
                        </label>
                    </div>
                </div>

                {move || {
                    let Some(b) = board.get() else {
                        return view! {
                            <div class="tc-card">
                                <p class="tc-muted">{if loading.get() { "Loading planning board..." } else { "No planning data." }}</p>
                            </div>
                        }.into_any();
                    };

                    let filter_skill = Uuid::parse_str(skill_filter.get().trim()).ok();
                    let board_stale = b.from != from_date.get() || b.to != to_date.get();
                    let days = date_range(b.from, b.to);
                    let columns: Vec<String> = days.iter().map(ToString::to_string).collect();
                    let visible_techs: Vec<_> = b
                        .technicians
                        .iter()
                        .filter(|t| {
                            filter_skill
                                .map(|sid| t.skills.iter().any(|s| s.skill_id == sid))
                                .unwrap_or(true)
                        })
                        .cloned()
                        .collect();

                    let mut cell_jobs: BTreeMap<(Uuid, NaiveDate), Vec<BoardJob>> = BTreeMap::new();
                    for job in &b.jobs {
                        for &day in &days {
                            if job_on_day(job, day) {
                                for &tid in &job.technician_ids {
                                    cell_jobs.entry((tid, day)).or_default().push(job.clone());
                                }
                            }
                        }
                    }

                    let main_panel = if view_mode.get() == "board" {
                        let rows: Vec<ResourceRow> = visible_techs
                            .iter()
                            .map(|tech| {
                                let cells: Vec<AnyView> = days
                                    .iter()
                                    .map(|day| {
                                        let day_absences: Vec<_> = tech
                                            .absences
                                            .iter()
                                            .filter(|a| *day >= a.from_date && *day <= a.to_date)
                                            .cloned()
                                            .collect();
                                        let day_jobs: Vec<BoardJob> = cell_jobs
                                            .get(&(tech.user_id, *day))
                                            .cloned()
                                            .unwrap_or_default();
                                        view! {
                                            <div class="tc-stack">
                                                {day_absences.into_iter().map(|a| view! {
                                                    <span class="tc-badge">{format!("Absent: {}", a.kind)}</span>
                                                }).collect_view()}
                                                {day_jobs.into_iter().map(|job| {
                                                    let j_resched = job.clone();
                                                    let href = app_href(&format!("/jobs/{}", job.id));
                                                    view! {
                                                        <div class="tc-card">
                                                            <div>
                                                                <A href=href>{format!("{} {}", job.number, job.title)}</A>
                                                            </div>
                                                            <div class="tc-muted">{job.customer_name}</div>
                                                            {can_write().then(move || view! {
                                                                <button
                                                                    type="button"
                                                                    class="tc-btn tc-btn-secondary"
                                                                    on:click=move |_| open_schedule_modal.run(j_resched.clone())
                                                                >
                                                                    "Reschedule"
                                                                </button>
                                                            })}
                                                        </div>
                                                    }
                                                }).collect_view()}
                                            </div>
                                        }
                                        .into_any()
                                    })
                                    .collect();
                                ResourceRow {
                                    label: tech.display_name.clone(),
                                    action: None,
                                    cells,
                                }
                            })
                            .collect();

                        if rows.is_empty() {
                            view! {
                                <div class="tc-card">
                                    <p class="tc-muted">"No technicians match the active filter (users need the technician role)."</p>
                                </div>
                            }.into_any()
                        } else {
                            view! {
                                <div class="tc-card" data-target="planning-board-grid">
                                    <ResourceBoard label="Technician Planning Board" columns=columns rows=rows />
                                </div>
                            }.into_any()
                        }
                    } else {
                        let mut by_day: BTreeMap<NaiveDate, Vec<BoardJob>> = BTreeMap::new();
                        for j in &b.jobs {
                            if let Some(s) = j.scheduled_start {
                                by_day.entry(s.date_naive()).or_default().push(j.clone());
                            }
                        }
                        let tech_names: BTreeMap<Uuid, String> = b
                            .technicians
                            .iter()
                            .map(|t| (t.user_id, t.display_name.clone()))
                            .collect();
                        let agenda_empty = by_day.is_empty();
                        view! {
                            <div class="tc-card" data-target="planning-agenda-view">
                                <h2>"Scheduled Agenda"</h2>
                                <Show
                                    when=move || !agenda_empty
                                    fallback=move || view! { <p class="tc-muted">"No scheduled jobs in this period."</p> }
                                >
                                    <table class="tc-table">
                                        <thead>
                                            <tr>
                                                <th>"Day"</th>
                                                <th>"Job"</th>
                                                <th>"Customer"</th>
                                                <th>"Window"</th>
                                                <th>"Technicians"</th>
                                                <th>"Actions"</th>
                                            </tr>
                                        </thead>
                                        <tbody>
                                            {by_day.clone().into_iter().flat_map(|(day, list)| {
                                                let tech_names = tech_names.clone();
                                                list.into_iter().map(move |job| {
                                                    let j_resched = job.clone();
                                                    let names: Vec<String> = job
                                                        .technician_ids
                                                        .iter()
                                                        .filter_map(|id| tech_names.get(id).cloned())
                                                        .collect();
                                                    let win = format!(
                                                        "{} -> {}",
                                                        job.scheduled_start.map(format_timestamp).unwrap_or_default(),
                                                        job.scheduled_end.map(format_timestamp).unwrap_or_default(),
                                                    );
                                                    view! {
                                                        <tr>
                                                            <td>{day.to_string()}</td>
                                                            <td>
                                                                <A href=app_href(&format!("/jobs/{}", job.id))>
                                                                    {format!("{} {}", job.number, job.title)}
                                                                </A>
                                                            </td>
                                                            <td>{job.customer_name}</td>
                                                            <td>{win}</td>
                                                            <td>{names.join(", ")}</td>
                                                            <td>
                                                                {can_write().then(move || view! {
                                                                    <button
                                                                        type="button"
                                                                        class="tc-btn tc-btn-secondary"
                                                                        on:click=move |_| open_schedule_modal.run(j_resched.clone())
                                                                    >
                                                                        "Reschedule"
                                                                    </button>
                                                                })}
                                                            </td>
                                                        </tr>
                                                    }
                                                })
                                            }).collect_view()}
                                        </tbody>
                                    </table>
                                </Show>
                            </div>
                        }.into_any()
                    };

                    let backlog_empty = b.backlog.is_empty();
                    let backlog_count = b.backlog.len();
                    view! {
                        <div class="tc-stack">
                            {board_stale.then(|| view! {
                                <div class="tc-card" data-target="planning-board-stale">
                                    <span class="tc-muted">{format!("Showing {} to {} (updating to selected range…)", b.from, b.to)}</span>
                                </div>
                            })}
                            {main_panel}
                            <div class="tc-card" data-target="planning-backlog">
                                <h2>{format!("Backlog ({backlog_count})")}</h2>
                                <Show
                                    when=move || !backlog_empty
                                    fallback=move || view! { <p class="tc-muted">"Backlog is clear."</p> }
                                >
                                    <table class="tc-table">
                                        <thead>
                                            <tr>
                                                <th>"Job"</th>
                                                <th>"Priority"</th>
                                                <th>"Customer"</th>
                                                <th>"City"</th>
                                                <th>"Due"</th>
                                                <th>"Actions"</th>
                                            </tr>
                                        </thead>
                                        <tbody>
                                            {b.backlog.clone().into_iter().map(|job| {
                                                let j_sched = job.clone();
                                                let due = job.due_date.map(|d| d.to_string()).unwrap_or_else(|| "-".into());
                                                let btn_target = format!("planning-schedule-btn-{}", job.number);
                                                view! {
                                                    <tr>
                                                        <td>
                                                            <A href=app_href(&format!("/jobs/{}", job.id))>
                                                                {format!("{} {}", job.number, job.title)}
                                                            </A>
                                                        </td>
                                                        <td><span class="tc-badge">{job.priority}</span></td>
                                                        <td>{job.customer_name}</td>
                                                        <td>{job.city}</td>
                                                        <td>{due}</td>
                                                        <td>
                                                            {can_write().then(move || view! {
                                                                <button
                                                                    type="button"
                                                                    class="tc-btn tc-btn-primary"
                                                                    on:click=move |_| open_schedule_modal.run(j_sched.clone())
                                                                    attr:data-target=btn_target
                                                                >
                                                                    "Schedule"
                                                                </button>
                                                            })}
                                                        </td>
                                                    </tr>
                                                }
                                            }).collect_view()}
                                        </tbody>
                                    </table>
                                </Show>
                            </div>
                        </div>
                    }.into_any()
                }}

                <Modal
                    open=Signal::derive(move || modal_job.get().is_some())
                    title=Signal::derive(move || {
                        modal_job
                            .get()
                            .map(|j| format!("Schedule {} - {}", j.number, j.title))
                            .unwrap_or_else(|| "Schedule Job".into())
                    })
                    on_close=Callback::new(move |_| modal_job.set(None))
                    target="planning-schedule-modal"
                >
                    <div class="tc-stack">
                        <FeedbackView fb=modal_fb prefix="planning-modal" dismissible=true />

                        <div class="tc-grid-2">
                            <label class="tc-field">
                                <span>"Start (UTC YYYY-MM-DDTHH:MM)"</span>
                                <input
                                    class="tc-input"
                                    type="text"
                                    prop:value=move || modal_start.get()
                                    on:input=move |ev| modal_start.set(event_target_value(&ev))
                                    data-target="planning-modal-start"
                                />
                            </label>
                            <label class="tc-field">
                                <span>"End (UTC YYYY-MM-DDTHH:MM)"</span>
                                <input
                                    class="tc-input"
                                    type="text"
                                    prop:value=move || modal_end.get()
                                    on:input=move |ev| modal_end.set(event_target_value(&ev))
                                    data-target="planning-modal-end"
                                />
                            </label>
                        </div>

                        <div>
                            <p class="tc-label">"Assign Technicians"</p>
                            <div class="tc-inline-actions">
                                {move || board.get().map(|b| b.technicians).unwrap_or_default().into_iter().map(|t| {
                                    let tid = t.user_id;
                                    view! {
                                        <label class="tc-checkbox">
                                            <input
                                                type="checkbox"
                                                prop:checked=move || modal_tech_ids.get().contains(&tid)
                                                on:change=move |ev| {
                                                    let checked = event_target_checked(&ev);
                                                    modal_tech_ids.update(|ids| {
                                                        if checked {
                                                            if !ids.contains(&tid) {
                                                                ids.push(tid);
                                                            }
                                                        } else {
                                                            ids.retain(|x| *x != tid);
                                                        }
                                                    });
                                                }
                                            />
                                            <span>{t.display_name}</span>
                                        </label>
                                    }
                                }).collect_view()}
                            </div>
                        </div>

                        <div>
                            <div class="tc-page-header">
                                <p class="tc-label">"Required Skills"</p>
                                <button
                                    type="button"
                                    class="tc-btn tc-btn-secondary"
                                    disabled=move || modal_busy.get()
                                    on:click=save_required_skills
                                >
                                    "Save Job Skills"
                                </button>
                            </div>
                            <div class="tc-inline-actions">
                                {move || board.get().map(|b| b.skills).unwrap_or_default().into_iter().map(|s| {
                                    let sid = s.id;
                                    view! {
                                        <label class="tc-checkbox">
                                            <input
                                                type="checkbox"
                                                prop:checked=move || modal_required_skills.get().contains(&sid)
                                                on:change=move |ev| {
                                                    let checked = event_target_checked(&ev);
                                                    modal_required_skills.update(|ids| {
                                                        if checked {
                                                            if !ids.contains(&sid) {
                                                                ids.push(sid);
                                                            }
                                                        } else {
                                                            ids.retain(|x| *x != sid);
                                                        }
                                                    });
                                                }
                                            />
                                            <span>{format!("{} ({})", s.name, s.code)}</span>
                                        </label>
                                    }
                                }).collect_view()}
                            </div>
                        </div>

                        <Show when=move || {
                            let cur = modal_job.get().map(|j| {
                                (
                                    j.id,
                                    modal_start.get(),
                                    modal_end.get(),
                                    modal_tech_ids.get(),
                                )
                            });
                            !modal_conflicts.get().is_empty()
                                && cur.is_some()
                                && modal_conflicts_for.get() == cur
                        }>
                            <div class="tc-stack" data-target="planning-modal-conflicts">
                                <p class="tc-label">"Conflicts"</p>
                                {move || modal_conflicts.get().into_iter().map(|c| {
                                    let label = format!(
                                        "{}: {}",
                                        if c.severity == Severity::Error { "ERROR" } else { "WARNING" },
                                        c.message_key
                                    );
                                    view! { <div class="tc-badge">{label}</div> }
                                }).collect_view()}
                            </div>
                        </Show>

                        <Show when=move || !modal_suggestions.get().is_empty()>
                            <div class="tc-stack" data-target="planning-modal-suggestions">
                                <p class="tc-label">"Suggested Slots"</p>
                                {move || modal_suggestions.get().into_iter().map(|s| {
                                    let start_str = format_datetime_local(Some(s.scheduled_start));
                                    let end_str = format_datetime_local(Some(s.scheduled_end));
                                    let tid = s.technician_id;
                                    let label = format!(
                                        "{}: {} -> {} ({}m slack)",
                                        s.technician_name, start_str, end_str, s.slack_minutes
                                    );
                                    view! {
                                        <button
                                            type="button"
                                            class="tc-btn tc-btn-secondary"
                                            on:click=move |_| {
                                                modal_tech_ids.set(vec![tid]);
                                                modal_start.set(start_str.clone());
                                                modal_end.set(end_str.clone());
                                            }
                                        >
                                            {label}
                                        </button>
                                    }
                                }).collect_view()}
                            </div>
                        </Show>

                        <form
                            class="tc-inline-actions"
                            on:submit=move |ev: SubmitEvent| {
                                ev.prevent_default();
                                run_schedule(false, false);
                            }
                        >
                            <button
                                type="button"
                                class="tc-btn tc-btn-secondary"
                                disabled=move || modal_busy.get()
                                on:click=fetch_suggestions
                                data-target="planning-modal-suggest"
                            >
                                "Suggest Slots"
                            </button>
                            <button
                                type="button"
                                class="tc-btn tc-btn-secondary"
                                disabled=move || modal_busy.get()
                                on:click=move |_| run_schedule(true, false)
                                data-target="planning-modal-check"
                            >
                                "Check Conflicts"
                            </button>
                            <button
                                type="submit"
                                class="tc-btn tc-btn-primary"
                                disabled=move || modal_busy.get()
                                data-target="planning-modal-save"
                            >
                                "Schedule"
                            </button>
                            <button
                                type="button"
                                class="tc-btn tc-btn-secondary"
                                disabled=move || modal_busy.get()
                                on:click=move |_| run_schedule(false, true)
                                data-target="planning-modal-force"
                            >
                                "Force Schedule"
                            </button>
                        </form>
                    </div>
                </Modal>
            </Show>
        </section>
    }
}
