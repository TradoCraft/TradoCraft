//! The pick lists (`/delivery/pick-lists`) and the planner that makes them (`/delivery/pick-lists/new`),
//! ADR 0144.

use std::collections::HashSet;

use chrono::NaiveDate;
use leptos::prelude::*;
use leptos_router::components::A;
use tradocraft_api_client::picking::{
    CreatePickListsInput, ListPickListsParams, PickCandidate, PickCandidatesParams, PickListSummary,
};
use uuid::Uuid;

use crate::components::shell::app_href;
use crate::pages::desk::options;
use crate::pages::phase2::{self as ui, DialogPanel, Mutation, Status};
use crate::pages::{last_page, opt_trimmed};

const LIMIT: i64 = 25;
const STATUSES: &[(&str, &str)] = &[
    ("open", "Open"),
    ("completed", "Completed"),
    ("cancelled", "Cancelled"),
    ("", "All statuses"),
];

#[component]
pub fn PickListsPage() -> impl IntoView {
    let status = RwSignal::new("open".to_owned());
    let mine = RwSignal::new(false);
    let q = RwSignal::new(String::new());
    let offset = RwSignal::new(0_i64);
    let data = ui::load(RwSignal::new(0), move |client| {
        let params = ListPickListsParams {
            status: opt_trimmed(&status.get()),
            mine: mine.get().then_some(true),
            q: opt_trimmed(&q.get()),
            limit: Some(LIMIT),
            offset: Some(offset.get()),
            warehouse_id: None,
        };
        async move { client.list_pick_lists(&params).await }
    });
    Effect::new(move |_| {
        if let Some(Ok(page)) = data.get()
            && let Some(last) = last_page(offset.get_untracked(), LIMIT, page.total)
        {
            offset.set(last);
        }
    });
    view! {
        <div class="tc-stack-md" data-target="pick-lists-page">
            <div class="tc-page-header">
                <div>
                    {ui::link("← Deliveries", "/delivery")}
                    <h1 class="tc-page-title">"Pick lists"</h1>
                </div>
                <Show when=move || ui::can("delivery.write")>
                    <A href=app_href("/delivery/pick-lists/new") attr:class="tc-btn tc-btn-primary" attr:data-target="pick-plan">"Plan picking"</A>
                </Show>
            </div>
            <div class="tc-toolbar tc-wrap">
                <input type="search" class="tc-input tc-maxw-240" placeholder="Search pick lists..." aria-label="Search pick lists"
                    prop:value=move || q.get()
                    on:input=move |ev| { offset.set(0); q.set(event_target_value(&ev)); } />
                <select class="tc-input tc-maxw-240" aria-label="Status"
                    on:change=move |ev| { offset.set(0); status.set(event_target_value(&ev)); }>
                    {options(STATUSES, status)}
                </select>
                <label class="tc-checkbox-row">
                    <input type="checkbox" prop:checked=move || mine.get()
                        on:change=move |ev| { offset.set(0); mine.set(event_target_checked(&ev)); } />
                    <span>"Assigned to me"</span>
                </label>
            </div>
            {ui::loaded(data, move |page| {
                let rows = page.items.into_iter().map(list_row).collect();
                view! {
                    {ui::table(&["Number", "Wave", "Warehouse", "Deliveries", "Progress", "Picked by", "Made on", "Status"], rows, "No pick lists.")}
                    {ui::pager(offset, LIMIT, page.total)}
                }.into_any()
            })}
        </div>
    }
}

fn list_row(p: PickListSummary) -> Vec<AnyView> {
    let place = if p.zone.is_empty() {
        p.warehouse_code
    } else {
        format!("{} · {}", p.warehouse_code, p.zone)
    };
    vec![
        ui::link(p.number, &format!("/delivery/pick-lists/{}", p.id)),
        ui::text(p.wave_number.unwrap_or_default()),
        ui::text(place),
        ui::text(p.note_count),
        ui::text(format!(
            "{} / {}",
            p.line_count - p.open_count,
            p.line_count
        )),
        ui::text(p.assigned_to_name.unwrap_or_else(|| "Anybody".into())),
        ui::text(p.created_at.date_naive()),
        ui::text(p.status),
    ]
}

fn found(note: &PickCandidate, needle: &str) -> bool {
    let needle = needle.trim().to_lowercase();
    format!(
        "{} {} {}",
        note.delivery_note_number, note.order_number, note.customer_name
    )
    .to_lowercase()
    .contains(&needle)
}

/// Choosing the planned delivery notes that are picked together, and making their pick lists.
#[component]
pub fn PlanPickingPage() -> impl IntoView {
    let revision = RwSignal::new(0);
    let mutation = Mutation::new(revision);
    let warehouse = RwSignal::new(None::<Uuid>);
    let zone = RwSignal::new(String::new());
    let carrier = RwSignal::new(String::new());
    let from = RwSignal::new(None::<NaiveDate>);
    let to = RwSignal::new(None::<NaiveDate>);
    let q = RwSignal::new(String::new());
    let chosen = RwSignal::new(HashSet::<Uuid>::new());
    let planning = RwSignal::new(false);
    let made = RwSignal::new(Vec::<PickListSummary>::new());

    let warehouses = ui::load(RwSignal::new(0), |client| async move {
        client.list_warehouses().await
    });
    let active = Memo::new(move |_| {
        let mut all = warehouses.get().and_then(Result::ok).unwrap_or_default();
        all.retain(|w| w.active);
        all
    });
    let zones = Memo::new(move |_| {
        let mut zones: Vec<String> = active.with(|all| {
            all.iter()
                .filter(|w| warehouse.get().is_none_or(|id| id == w.id))
                .flat_map(|w| w.locations.iter().map(|l| l.zone.clone()))
                .filter(|z| !z.is_empty())
                .collect()
        });
        zones.sort();
        zones.dedup();
        zones
    });
    let data = ui::load(revision, move |client| {
        let params = PickCandidatesParams {
            warehouse_id: warehouse.get(),
            zone: opt_trimmed(&zone.get()),
            carrier: opt_trimmed(&carrier.get()),
            planned_from: from.get(),
            planned_to: to.get(),
        };
        async move { client.pick_candidates(&params).await }
    });
    let shown = Memo::new(move |_| {
        let needle = q.get();
        let mut notes = data.get().and_then(Result::ok).unwrap_or_default();
        notes.retain(|n| found(n, &needle));
        notes
    });
    // Only what is on the screen counts as chosen.
    let selected = Memo::new(move |_| {
        chosen.with(|chosen| {
            shown.with(|shown| {
                shown
                    .iter()
                    .filter(|n| chosen.contains(&n.delivery_note_id))
                    .map(|n| (n.delivery_note_id, n.delivery_note_number.clone()))
                    .collect::<Vec<_>>()
            })
        })
    });
    let all = Memo::new(move |_| {
        shown.with(|shown| !shown.is_empty() && shown.len() == selected.with(Vec::len))
    });
    let choose = move |id: Uuid, on: bool| {
        chosen.update(|chosen| {
            if on {
                chosen.insert(id);
            } else {
                chosen.remove(&id);
            }
        });
    };
    let date_field = move |label: &'static str, value: RwSignal<Option<NaiveDate>>| {
        view! {
            <label class="tc-phase-field"><span>{label}</span>
                <input class="tc-input" type="date"
                    prop:value=move || value.get().map(|d| d.to_string()).unwrap_or_default()
                    on:change=move |ev| value.set(event_target_value(&ev).parse().ok()) />
            </label>
        }
    };

    view! {
        <div class="tc-stack-md" data-target="plan-picking-page">
            <div class="tc-page-header">
                <div>
                    {ui::link("← Pick lists", "/delivery/pick-lists")}
                    <h1 class="tc-page-title">"Plan picking"</h1>
                    <p class="tc-page-subtitle">
                        "Choose the delivery notes to pick in one walk. Only planned notes with lines that are not on a pick list yet are shown."
                    </p>
                </div>
                <Show when=move || ui::can("delivery.write")>
                    <button type="button" class="tc-btn tc-btn-primary" data-target="wave-make"
                        disabled=move || selected.with(Vec::is_empty) || mutation.pending.get()
                        on:click=move |_| { mutation.message.set(None); planning.set(true); }>
                        {move || match selected.with(Vec::len) {
                            0 => "Make pick lists".to_owned(),
                            n => format!("Make pick lists ({n})"),
                        }}
                    </button>
                </Show>
            </div>
            <Show when=move || !planning.get()><Status mutation=mutation /></Show>
            <Show when=move || !made.with(Vec::is_empty)>
                <p class="tc-alert-success" role="status" data-target="wave-made">
                    "Made: "
                    {move || made.get().into_iter().map(|p| view! {
                        {ui::link(p.number, &format!("/delivery/pick-lists/{}", p.id))}" "
                    }).collect_view()}
                </p>
            </Show>
            <div class="tc-phase-form">
                <label class="tc-phase-field"><span>"Search"</span>
                    <input class="tc-input" type="search" prop:value=move || q.get() on:input=move |ev| q.set(event_target_value(&ev)) />
                </label>
                <label class="tc-phase-field"><span>"Warehouse"</span>
                    <select class="tc-input" on:change=move |ev| {
                        zone.set(String::new());
                        warehouse.set(event_target_value(&ev).parse().ok());
                    }>
                        <option value="">"All warehouses"</option>
                        {move || active.get().into_iter().map(|w| view! {
                            <option value=w.id.to_string() selected=move || warehouse.get() == Some(w.id)>{format!("{} · {}", w.code, w.name)}</option>
                        }).collect_view()}
                    </select>
                </label>
                <Show when=move || !zones.with(Vec::is_empty)>
                    <label class="tc-phase-field"><span>"Zone"</span>
                        <select class="tc-input" on:change=move |ev| zone.set(event_target_value(&ev))>
                            <option value="">"All zones"</option>
                            {move || zones.get().into_iter().map(|z| {
                                let (value, shown) = (z.clone(), z.clone());
                                view! { <option value=z selected=move || zone.with(|c| *c == value)>{shown}</option> }
                            }).collect_view()}
                        </select>
                    </label>
                </Show>
                <label class="tc-phase-field"><span>"Carrier"</span>
                    <input class="tc-input" type="text" prop:value=move || carrier.get() on:change=move |ev| carrier.set(event_target_value(&ev)) />
                </label>
                {date_field("Planned from", from)}
                {date_field("Planned up to", to)}
            </div>
            {ui::loaded(data, move |_| view! {
                <Show when=move || !shown.with(Vec::is_empty) fallback=|| view! { <p>"Nothing to pick."</p> }>
                    <div class="tc-table-wrap">
                        <table class="tc-table">
                            <thead><tr>
                                <th scope="col">
                                    <input type="checkbox" aria-label="Select all" prop:checked=move || all.get()
                                        on:change=move |ev| {
                                            let on = event_target_checked(&ev);
                                            shown.with_untracked(|shown| for n in shown { choose(n.delivery_note_id, on); });
                                        } />
                                </th>
                                <th scope="col">"Number"</th>
                                <th scope="col">"Order"</th>
                                <th scope="col">"Customer"</th>
                                <th scope="col">"Planned"</th>
                                <th scope="col">"Carrier"</th>
                                <th scope="col">"Warehouse"</th>
                                <th scope="col">"Zone"</th>
                                <th scope="col" class="tc-num">"To pick"</th>
                            </tr></thead>
                            <tbody>
                                <For each=move || shown.get() key=Clone::clone children=move |n| candidate(n, chosen, choose) />
                            </tbody>
                        </table>
                    </div>
                </Show>
            }.into_any())}
            {move || planning.get().then(|| view! {
                <MakeLists mutation notes=selected.get_untracked() warehouse_id=warehouse.get_untracked()
                    zone=opt_trimmed(&zone.get_untracked()) open=planning
                    on_made=Callback::new(move |lists| { chosen.update(HashSet::clear); made.set(lists); }) />
            })}
        </div>
    }
}

fn candidate(
    n: PickCandidate,
    chosen: RwSignal<HashSet<Uuid>>,
    choose: impl Fn(Uuid, bool) + Send + Copy + 'static,
) -> impl IntoView {
    let id = n.delivery_note_id;
    let zones: Vec<_> = n.zones.into_iter().filter(|z| !z.is_empty()).collect();
    view! {
        <tr>
            <td>
                <input type="checkbox" aria-label=format!("Select {}", n.delivery_note_number)
                    prop:checked=move || chosen.with(|c| c.contains(&id))
                    on:change=move |ev| choose(id, event_target_checked(&ev)) />
            </td>
            <td>{ui::link(n.delivery_note_number, &format!("/delivery/{id}"))}</td>
            <td>{n.order_number}</td>
            <td>{n.customer_name}</td>
            <td>{n.planned_date.map_or_else(|| "No date".to_owned(), |d| d.to_string())}</td>
            <td>{n.carrier}</td>
            <td>{n.warehouses.join(", ")}</td>
            <td>{zones.join(", ")}</td>
            <td class="tc-num">{n.line_count}</td>
        </tr>
    }
}

/// How the lists are made: one per zone or not, who picks them, and a remark.
#[component]
fn MakeLists(
    mutation: Mutation,
    notes: Vec<(Uuid, String)>,
    warehouse_id: Option<Uuid>,
    zone: Option<String>,
    open: RwSignal<bool>,
    on_made: Callback<Vec<PickListSummary>>,
) -> impl IntoView {
    let split = RwSignal::new(false);
    let user = RwSignal::new(None::<Uuid>);
    let remark = RwSignal::new(String::new());
    let users = ui::load(RwSignal::new(0), |client| async move {
        client.list_company_users().await
    });
    let (ids, numbers): (Vec<_>, Vec<_>) = notes.into_iter().unzip();
    let one_zone = zone.is_some();
    let make = move |_| {
        let body = CreatePickListsInput {
            delivery_note_ids: ids.clone(),
            warehouse_id,
            zone: zone.clone(),
            split_by_zone: split.get_untracked(),
            assigned_to: user.get_untracked(),
            notes: remark.get_untracked().trim().to_owned(),
        };
        mutation.run(
            move |client| async move {
                ui::or_reload(mutation, client.create_pick_lists(&body).await)
            },
            move |lists| {
                let _ = open.try_set(false);
                on_made.run(lists);
                mutation.revision.update(|n| *n = n.wrapping_add(1));
                Ok(())
            },
        );
    };
    let close = move || {
        if !mutation.pending.get_untracked() {
            open.set(false);
        }
    };
    view! {
        <DialogPanel title="Make pick lists" on_close=Callback::new(move |()| close())>
            <h2>"Make pick lists"</h2>
            <p>{numbers.join(", ")}</p>
            <Status mutation=mutation />
            {(!one_zone).then(|| view! {
                <label class="tc-checkbox-row">
                    <input type="checkbox" prop:checked=move || split.get() on:change=move |ev| split.set(event_target_checked(&ev)) />
                    <span>"One list per zone, so several people can pick at the same time"</span>
                </label>
            })}
            <label class="tc-phase-field"><span>"Picked by"</span>
                <select class="tc-input" on:change=move |ev| user.set(event_target_value(&ev).parse().ok())>
                    <option value="">"Anybody"</option>
                    {move || users.get().and_then(Result::ok).unwrap_or_default().into_iter().map(|u| view! {
                        <option value=u.id.to_string()>{u.display_name}</option>
                    }).collect_view()}
                </select>
            </label>
            <label class="tc-phase-field"><span>"Notes"</span>
                <input class="tc-input" type="text" prop:value=move || remark.get() on:input=move |ev| remark.set(event_target_value(&ev)) />
            </label>
            <div class="tc-phase-actions">
                <button type="button" class="tc-btn tc-btn-primary" data-target="wave-create"
                    disabled=move || mutation.pending.get() on:click=make>"Make pick lists"</button>
                <button type="button" class="tc-btn" disabled=move || mutation.pending.get() on:click=move |_| close()>"Cancel"</button>
            </div>
        </DialogPanel>
    }
}
