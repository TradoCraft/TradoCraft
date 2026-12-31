//! Delivery notes hub (`/delivery`): filterable list with planned closure badges and settings shortcut.

mod desk;
pub mod detail;
pub mod order_deliveries_panel;
pub mod pack;
pub mod pick;
pub mod pick_lists;
mod pick_walk;
pub mod settings;

use chrono::NaiveDate;
use leptos::prelude::*;
use leptos_router::components::A;
use tradocraft_api_client::delivery::{DeliverySummary, ListDeliveriesParams};

use crate::components::async_ops::{set_alive, spawn_api, RequestGuard};
use crate::components::feedback::{Feedback, FeedbackView};
use crate::components::shell::app_href;
use crate::pages::delivery::order_deliveries_panel::delivery_status_badge_class;
use crate::pages::opt_trimmed;
use crate::state::AppContext;

#[component]
pub fn DeliveriesPage() -> impl IntoView {
    let ctx = expect_context::<AppContext>();

    let items = RwSignal::new(Vec::<DeliverySummary>::new());
    let total = RwSignal::new(0_i64);
    let status = RwSignal::new("planned".to_string());
    let q = RwSignal::new(String::new());
    let planned_from = RwSignal::new(String::new());
    let planned_to = RwSignal::new(String::new());
    let loading = RwSignal::new(false);
    let fb = Feedback::new();
    let guard = RequestGuard::new();

    let is_signed_in = Memo::new(move |_| ctx.session.with(|s| s.is_some()));
    let can_read = Memo::new(move |_| {
        ctx.session.with(|s| {
            s.as_ref()
                .is_some_and(|a| a.me.has_permission("delivery.read"))
        })
    });
    let can_admin = Memo::new(move |_| {
        ctx.session.with(|s| {
            s.as_ref()
                .is_some_and(|a| a.me.has_permission("delivery.admin"))
        })
    });

    Effect::new(move |_| {
        let st = opt_trimmed(&status.get());
        let search = opt_trimmed(&q.get());
        let from_raw = opt_trimmed(&planned_from.get());
        let to_raw = opt_trimmed(&planned_to.get());
        if !can_read.get() {
            return;
        }
        let from_date = match from_raw {
            Some(ref r) => match NaiveDate::parse_from_str(r, "%Y-%m-%d") {
                Ok(d) => Some(d),
                Err(_) => return,
            },
            None => None,
        };
        let to_date = match to_raw {
            Some(ref r) => match NaiveDate::parse_from_str(r, "%Y-%m-%d") {
                Ok(d) => Some(d),
                Err(_) => return,
            },
            None => None,
        };
        let token = guard.bump();
        loading.set(true);
        spawn_api(
            ctx,
            move |client| async move {
                client
                    .list_deliveries(&ListDeliveriesParams {
                        status: st,
                        q: search,
                        planned_from: from_date,
                        planned_to: to_date,
                        limit: Some(100),
                        offset: Some(0),
                        ..Default::default()
                    })
                    .await
            },
            move |res| {
                if !guard.is_current(token) {
                    return;
                }
                set_alive(loading, false);
                match res {
                    Ok(page) => {
                        items.set(page.items);
                        total.set(page.total);
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    view! {
        <div data-target="deliveries-page" class="tc-stack-md">
            <div class="tc-page-header">
                <div>
                    <h1 class="tc-page-title">"Delivery Notes"</h1>
                    <p class="tc-page-subtitle">{move || format!("{} deliveries", total.get())}</p>
                </div>
                <div class="tc-header-actions tc-wrap">
                    <Show when=move || can_read.get()>
                        <A href=app_href("/delivery/pick-lists") attr:class="tc-btn tc-btn-sm" attr:data-target="pick-lists-link">
                            "Pick lists"
                        </A>
                    </Show>
                    <Show when=move || can_admin.get()>
                        <A href=app_href("/delivery/settings") attr:class="tc-btn tc-btn-sm" attr:data-target="delivery-settings-link">
                            "Settings"
                        </A>
                    </Show>
                </div>
            </div>

            <FeedbackView fb=fb prefix="deliveries" dismissible=true />

            <Show
                when=move || is_signed_in.get() && can_read.get()
                fallback=move || view! {
                    <div class="tc-card">
                        <p class="tc-m-0 tc-muted">
                            "Sign in with delivery.read permission to view delivery notes."
                        </p>
                    </div>
                }
            >
                <div class="tc-toolbar tc-wrap">
                    <input
                        type="search"
                        class="tc-input tc-maxw-240"
                        placeholder="Search number, order, customer..."
                        data-target="deliveries-search"
                        prop:value=move || q.get()
                        on:input=move |ev| q.set(event_target_value(&ev))
                    />
                    <select
                        class="tc-select"
                        style="max-width: 170px;"
                        data-target="deliveries-status-filter"
                        prop:value=move || status.get()
                        on:change=move |ev| status.set(event_target_value(&ev))
                    >
                        <option value="">"All statuses"</option>
                        <option value="planned">"Planned"</option>
                        <option value="shipped">"Shipped"</option>
                        <option value="cancelled">"Cancelled"</option>
                    </select>
                    <input
                        type="text"
                        class="tc-input"
                        style="max-width: 150px;"
                        placeholder="From YYYY-MM-DD"
                        data-target="deliveries-from"
                        prop:value=move || planned_from.get()
                        on:input=move |ev| planned_from.set(event_target_value(&ev))
                    />
                    <input
                        type="text"
                        class="tc-input"
                        style="max-width: 150px;"
                        placeholder="To YYYY-MM-DD"
                        data-target="deliveries-to"
                        prop:value=move || planned_to.get()
                        on:input=move |ev| planned_to.set(event_target_value(&ev))
                    />
                </div>

                <div class="tc-card">
                    <div class="tc-table-wrap">
                        <table class="tc-table">
                            <thead>
                                <tr>
                                    <th>"Number"</th>
                                    <th>"Order"</th>
                                    <th>"Customer"</th>
                                    <th>"Planned"</th>
                                    <th>"Status"</th>
                                    <th>"Carrier / Tracking"</th>
                                    <th class="tc-num">"Lines"</th>
                                </tr>
                            </thead>
                            <tbody>
                                {move || {
                                    let list = items.get();
                                    if list.is_empty() {
                                        return view! {
                                            <tr><td colspan="7" class="tc-muted">
                                                {if loading.get() { "Loading delivery notes..." } else { "No delivery notes match." }}
                                            </td></tr>
                                        }.into_any();
                                    }
                                    list.into_iter().map(|d| {
                                        let id = d.id;
                                        let oid = d.order_id;
                                        let badge = delivery_status_badge_class(&d.status);
                                        let carrier_tracking = match (d.carrier.is_empty(), d.tracking_number.is_empty()) {
                                            (true, true) => "—".to_string(),
                                            (false, true) => d.carrier,
                                            (true, false) => d.tracking_number,
                                            (false, false) => format!("{} · {}", d.carrier, d.tracking_number),
                                        };
                                        view! {
                                            <tr data-target=format!("delivery-row-{id}")>
                                                <td>
                                                    <A href=app_href(&format!("/delivery/{id}")) attr:class="tc-mono" attr:data-target=format!("delivery-open-{id}")>
                                                        {d.number}
                                                    </A>
                                                </td>
                                                <td>
                                                    <A href=app_href(&format!("/orders/{oid}")) attr:class="tc-mono">
                                                        {d.order_number}
                                                    </A>
                                                </td>
                                                <td>{d.customer_name}</td>
                                                <td class="tc-mono">
                                                    {d.planned_date.map(|p| p.to_string()).unwrap_or_else(|| "Unscheduled".to_string())}
                                                    {d.planned_on_closure.then(|| view! {
                                                        <span class="tc-badge tc-badge-warning" style="margin-left: 4px;">"Closure"</span>
                                                    })}
                                                </td>
                                                <td><span class=badge>{d.status}</span></td>
                                                <td>{carrier_tracking}</td>
                                                <td class="tc-num">{d.line_count}</td>
                                            </tr>
                                        }
                                    }).collect_view().into_any()
                                }}
                            </tbody>
                        </table>
                    </div>
                </div>
            </Show>
        </div>
    }
}
