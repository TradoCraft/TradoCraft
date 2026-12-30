//! Repairs hub (`/repairs`), workshop departments, and repair detail views.

pub mod departments;
pub mod detail;

use leptos::ev::SubmitEvent;
use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::use_navigate;
use leptos_router::NavigateOptions;
use tradocraft_api_client::customers::{Customer, ListCustomersParams};
use tradocraft_api_client::helpdesk::{ListTicketsParams, TicketSummary};
use tradocraft_api_client::products::{ListProductsParams, Product};
use tradocraft_api_client::repairs::{Department, ListRepairsParams, NewRepairInput, Repair};

use crate::components::async_ops::{set_alive, spawn_api, RequestGuard};
use crate::components::chatter::format_timestamp;
use crate::components::feedback::{Feedback, FeedbackView};
use crate::components::inputs::{api_picker_search, SearchPicker};
use crate::components::modal::Modal;
use crate::components::shell::app_href;
use crate::pages::opt_trimmed;
use crate::state::AppContext;

const PAGE_LIMIT: i64 = 25;

pub const REPAIR_STATUSES: &[(&str, &str)] = &[
    ("announced", "Announced"),
    ("received", "Received"),
    ("routed", "Routed"),
    ("in_progress", "In progress"),
    ("waiting_customer", "Waiting customer"),
    ("waiting_parts", "Waiting parts"),
    ("completed", "Completed"),
    ("shipped", "Shipped"),
    ("cancelled", "Cancelled"),
];

pub const REPAIR_PRIORITIES: &[(&str, &str)] = &[
    ("low", "Low"),
    ("normal", "Normal"),
    ("high", "High"),
    ("urgent", "Urgent"),
];

pub const WARRANTY_OPTIONS: &[(&str, &str)] = &[
    ("unknown", "Unknown"),
    ("in_warranty", "In warranty"),
    ("out_of_warranty", "Out of warranty"),
];

pub fn repair_status_label(status: &str) -> &str {
    match status {
        "announced" => "Announced",
        "received" => "Received",
        "routed" => "Routed",
        "in_progress" => "In progress",
        "waiting_customer" => "Waiting customer",
        "waiting_parts" => "Waiting parts",
        "completed" => "Completed",
        "shipped" => "Shipped",
        "cancelled" => "Cancelled",
        other => other,
    }
}

pub fn repair_status_badge_class(status: &str) -> &'static str {
    match status {
        "announced" => "tc-badge",
        "received" | "routed" => "tc-badge tc-badge-primary",
        "in_progress" => "tc-badge tc-badge-primary",
        "waiting_customer" | "waiting_parts" => "tc-badge tc-badge-warning",
        "completed" | "shipped" => "tc-badge tc-badge-success",
        "cancelled" => "tc-badge tc-badge-error",
        _ => "tc-badge",
    }
}

pub fn warranty_label(w: &str) -> &str {
    match w {
        "in_warranty" => "In warranty",
        "out_of_warranty" => "Out of warranty",
        "void" => "Void",
        "unknown" => "Unknown",
        other => other,
    }
}

pub fn warranty_badge_class(w: &str) -> &'static str {
    match w {
        "in_warranty" => "tc-badge tc-badge-success",
        "out_of_warranty" => "tc-badge tc-badge-warning",
        "void" => "tc-badge tc-badge-error",
        _ => "tc-badge",
    }
}

pub fn repair_priority_badge_class(priority: &str) -> &'static str {
    match priority {
        "urgent" => "tc-badge tc-badge-error",
        "high" => "tc-badge tc-badge-warning",
        "normal" => "tc-badge tc-badge-primary",
        _ => "tc-badge",
    }
}

#[component]
pub fn RepairsPage() -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let navigate = use_navigate();

    let items = RwSignal::new(Vec::<Repair>::new());
    let total = RwSignal::new(0_i64);
    let departments = RwSignal::new(Vec::<Department>::new());

    let q = RwSignal::new(String::new());
    let status_filter = RwSignal::new("open".to_string());
    let dept_filter = RwSignal::new(String::new());
    let assigned_me = RwSignal::new(false);
    let customer_filter = RwSignal::new(Option::<Customer>::None);
    let offset = RwSignal::new(0_i64);

    let loading = RwSignal::new(false);
    let busy = RwSignal::new(false);
    let reload = RwSignal::new(0_u64);
    let fb = Feedback::new();
    let guard = RequestGuard::new();

    // New repair modal
    let new_open = RwSignal::new(false);
    let new_customer = RwSignal::new(Option::<Customer>::None);
    let new_ticket = RwSignal::new(Option::<TicketSummary>::None);
    let new_product = RwSignal::new(Option::<Product>::None);
    let new_product_desc = RwSignal::new(String::new());
    let new_serial = RwSignal::new(String::new());
    let new_fault = RwSignal::new(String::new());
    let new_ref = RwSignal::new(String::new());
    let new_priority = RwSignal::new("normal".to_string());
    let new_warranty = RwSignal::new("unknown".to_string());
    let new_announced = RwSignal::new(false);
    let modal_fb = Feedback::new();

    let is_signed_in = Memo::new(move |_| ctx.session.with(|s| s.is_some()));
    let can_read = Memo::new(move |_| {
        ctx.session.with(|s| {
            s.as_ref()
                .is_some_and(|a| a.me.has_permission("repairs.read"))
        })
    });
    let can_write = Memo::new(move |_| {
        ctx.session.with(|s| {
            s.as_ref()
                .is_some_and(|a| a.me.has_permission("repairs.write"))
        })
    });
    let can_intake = Memo::new(move |_| {
        ctx.session.with(|s| {
            s.as_ref()
                .is_some_and(|a| a.me.has_permission("repairs.intake"))
        })
    });

    Effect::new(move |_| {
        if !can_read.get() {
            return;
        }
        spawn_api(
            ctx,
            |client| async move { client.list_departments().await },
            move |res| {
                if let Ok(list) = res {
                    departments.set(list);
                }
            },
        );
    });

    Effect::new(move |_| {
        let _tick = reload.get();
        let search = opt_trimmed(&q.get());
        let st = opt_trimmed(&status_filter.get());
        let dept = opt_trimmed(&dept_filter.get());
        let assigned = assigned_me.get().then(|| "me".to_string());
        let cid = customer_filter.get().map(|c| c.id);
        let off = offset.get();
        if !can_read.get() {
            return;
        }
        let token = guard.bump();
        loading.set(true);
        let params = ListRepairsParams {
            q: search,
            status: st,
            department: dept,
            assigned,
            customer_id: cid,
            limit: Some(PAGE_LIMIT),
            offset: Some(off),
        };
        spawn_api(
            ctx,
            move |client| async move { client.list_repairs(&params).await },
            move |res| {
                if !guard.is_current(token) {
                    return;
                }
                set_alive(loading, false);
                match res {
                    Ok(page) => {
                        if let Some(last) = crate::pages::last_page(off, PAGE_LIMIT, page.total) {
                            offset.set(last);
                        }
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

    let open_new_modal = Callback::new(move |()| {
        modal_fb.clear();
        new_customer.set(None);
        new_ticket.set(None);
        new_product.set(None);
        new_product_desc.set(String::new());
        new_serial.set(String::new());
        new_fault.set(String::new());
        new_ref.set(String::new());
        new_priority.set("normal".to_string());
        new_warranty.set("unknown".to_string());
        new_announced.set(false);
        new_open.set(true);
    });

    let submit_new = {
        let nav_sv = StoredValue::new(navigate.clone());
        Callback::new(move |ev: SubmitEvent| {
            ev.prevent_default();
            modal_fb.clear();
            let cust_id = new_customer.get_untracked().map(|c| c.id);
            let ticket_id = new_ticket.get_untracked().map(|t| t.id);
            if cust_id.is_none() && ticket_id.is_none() {
                modal_fb.fail("Select a customer or link a helpdesk ticket.");
                return;
            }
            let product = new_product.get_untracked();
            let desc = opt_trimmed(&new_product_desc.get_untracked())
                .or_else(|| product.as_ref().map(|p| format!("{} · {}", p.code, p.name)));
            let body = NewRepairInput {
                customer_id: cust_id,
                contact_id: None,
                ticket_id,
                product_id: product.map(|p| p.id),
                product_description: desc,
                serial_number: opt_trimmed(&new_serial.get_untracked()),
                fault_description: opt_trimmed(&new_fault.get_untracked()),
                customer_reference: opt_trimmed(&new_ref.get_untracked()),
                warranty: Some(new_warranty.get_untracked()),
                priority: Some(new_priority.get_untracked()),
                announced: Some(new_announced.get_untracked()),
            };
            busy.set(true);
            spawn_api(
                ctx,
                move |client| async move { client.create_repair(&body).await },
                move |res| {
                    set_alive(busy, false);
                    match res {
                        Ok(detail) => {
                            new_open.set(false);
                            nav_sv.with_value(|nav| {
                                nav(
                                    &format!("/repairs/{}", detail.repair.id),
                                    NavigateOptions::default(),
                                );
                            });
                        }
                        Err(err) => {
                            modal_fb.fail(err.user_message());
                        }
                    }
                },
            );
        })
    };

    let search_customers = api_picker_search(ctx, |client, query| async move {
        let params = if query.trim().is_empty() {
            ListCustomersParams::default().limit(20)
        } else {
            ListCustomersParams::default().q(query).limit(20)
        };
        client.list_customers(&params).await.map(|p| p.items)
    });

    let search_tickets = api_picker_search(ctx, |client, query| async move {
        let mut params = ListTicketsParams {
            limit: Some(20),
            ..Default::default()
        };
        if !query.trim().is_empty() {
            params.q = Some(query);
        }
        client.list_tickets(&params).await.map(|p| p.items)
    });

    let search_products = api_picker_search(ctx, |client, query| async move {
        let mut params = ListProductsParams::new().active(true).limit(20);
        if !query.trim().is_empty() {
            params = params.q(query);
        }
        client.list_products(&params).await.map(|p| p.items)
    });

    view! {
        <div data-target="repairs-page" class="tc-stack-md">
            <div class="tc-page-header">
                <div>
                    <h1 class="tc-page-title">"Repairs"</h1>
                    <p class="tc-page-subtitle">
                        "Track workshop repairs from announcement and intake through routing, diagnosis, and return shipment."
                    </p>
                </div>
                <div class="tc-header-actions tc-wrap">
                    <A href=app_href("/repairs/departments") attr:class="tc-btn tc-btn-sm" attr:data-target="repairs-departments-link">
                        "Departments"
                    </A>
                    <Show when=move || can_intake.get()>
                        <A href=app_href("/intake") attr:class="tc-btn tc-btn-sm" attr:data-target="repairs-intake-link">
                            "Repair intake"
                        </A>
                    </Show>
                    <Show when=move || can_write.get()>
                        <button
                            type="button"
                            class="tc-btn tc-btn-primary"
                            data-target="repairs-new-btn"
                            on:click=move |_| open_new_modal.run(())
                        >
                            "+ New repair"
                        </button>
                    </Show>
                    <button
                        type="button"
                        class="tc-btn tc-btn-sm"
                        disabled=move || loading.get()
                        on:click=move |_| reload.update(|n| *n = n.wrapping_add(1))
                    >
                        "Refresh"
                    </button>
                </div>
            </div>

            <Show
                when=move || is_signed_in.get()
                fallback=|| view! {
                    <div class="tc-card">
                        <p class="tc-m-0 tc-mb-md">"Sign in to access Repairs."</p>
                        <A href=app_href("/login") attr:class="tc-btn tc-btn-primary">"Go to sign in"</A>
                    </div>
                }
            >
                <Show
                    when=move || can_read.get()
                    fallback=|| view! {
                        <div class="tc-card" data-target="repairs-no-permission">
                            <p class="tc-muted">"You do not have permission to view Repairs."</p>
                        </div>
                    }
                >
                    <div class="tc-card">
                        <div class="tc-toolbar tc-wrap">
                            <input
                                type="search"
                                class="tc-input tc-minw-220"
                                placeholder="Search repair #, customer, serial…"
                                data-target="repairs-search"
                                prop:value=move || q.get()
                                on:input=move |ev| {
                                    offset.set(0);
                                    q.set(event_target_value(&ev));
                                }
                            />
                            <select
                                class="tc-select tc-w-auto"
                                data-target="repairs-status-filter"
                                prop:value=move || status_filter.get()
                                on:change=move |ev| {
                                    offset.set(0);
                                    status_filter.set(event_target_value(&ev));
                                }
                            >
                                <option value="open">"Open repairs"</option>
                                <option value="">"All statuses"</option>
                                {REPAIR_STATUSES.iter().map(|(code, lbl)| view! {
                                    <option value=*code>{*lbl}</option>
                                }).collect_view()}
                            </select>
                            <select
                                class="tc-select tc-w-auto"
                                data-target="repairs-dept-filter"
                                prop:value=move || dept_filter.get()
                                on:change=move |ev| {
                                    offset.set(0);
                                    dept_filter.set(event_target_value(&ev));
                                }
                            >
                                <option value="">"All departments"</option>
                                <option value="none">"Unrouted"</option>
                                {move || departments.get().into_iter().map(|d| {
                                    let id = d.id.to_string();
                                    view! { <option value=id>{format!("{} · {}", d.code, d.name)}</option> }
                                }).collect_view()}
                            </select>
                            <div class="tc-minw-220">
                                <SearchPicker
                                    search=search_customers
                                    selected=customer_filter
                                    display=Callback::new(|c: Customer| format!("{} · {}", c.code, c.name))
                                    on_select=Callback::new(move |_| offset.set(0))
                                    placeholder="Filter by customer…"
                                    target="repairs-customer-filter"
                                />
                            </div>
                            <label class="tc-checkbox-row tc-m-0">
                                <input
                                    type="checkbox"
                                    data-target="repairs-assigned-me"
                                    prop:checked=move || assigned_me.get()
                                    on:change=move |ev| {
                                        offset.set(0);
                                        assigned_me.set(event_target_checked(&ev));
                                    }
                                />
                                <span>"Assigned to me"</span>
                            </label>
                        </div>

                        <FeedbackView fb prefix="repairs" />

                        <Show
                            when=move || !loading.get()
                            fallback=|| view! { <p class="tc-muted">"Loading repairs…"</p> }
                        >
                            <Show
                                when=move || items.with(|list| !list.is_empty())
                                fallback=|| view! { <p class="tc-muted" data-target="repairs-empty">"No repairs match the current filter."</p> }
                            >
                                <div class="tc-table-wrap">
                                    <table class="tc-table" data-target="repairs-table">
                                        <thead>
                                            <tr>
                                                <th>"Repair #"</th>
                                                <th>"Customer"</th>
                                                <th>"Product / Serial"</th>
                                                <th>"Priority"</th>
                                                <th>"Department"</th>
                                                <th>"Warranty"</th>
                                                <th>"Status"</th>
                                                <th>"Updated"</th>
                                            </tr>
                                        </thead>
                                        <tbody>
                                            <For
                                                each=move || items.get()
                                                key=|r| r.id
                                                children=move |r| {
                                                    let id = r.id;
                                                    let num = r.number.clone();
                                                    let status_cls = repair_status_badge_class(&r.status);
                                                    let status_lbl = repair_status_label(&r.status).to_string();
                                                    let prio_cls = repair_priority_badge_class(&r.priority);
                                                    let w_cls = warranty_badge_class(&r.warranty);
                                                    let w_lbl = warranty_label(&r.warranty).to_string();
                                                    let prod_label = if r.product_description.trim().is_empty() {
                                                        r.product_code.clone().unwrap_or_else(|| "—".to_string())
                                                    } else {
                                                        r.product_description.clone()
                                                    };
                                                    let dept_text = match (r.department_name, r.assigned_name) {
                                                        (Some(d), Some(u)) => format!("{d} · {u}"),
                                                        (Some(d), None) => d,
                                                        (None, Some(u)) => u,
                                                        (None, None) => "—".to_string(),
                                                    };
                                                    view! {
                                                        <tr data-target=format!("repair-row-{num}")>
                                                            <td>
                                                                <A href=app_href(&format!("/repairs/{id}")) attr:class="tc-link tc-mono">
                                                                    <strong>{r.number}</strong>
                                                                </A>
                                                            </td>
                                                            <td>{r.customer_name}</td>
                                                            <td>
                                                                <div>{prod_label}</div>
                                                                {(!r.serial_number.trim().is_empty()).then(|| view! {
                                                                    <div class="tc-muted tc-mono tc-fs-12">{r.serial_number}</div>
                                                                })}
                                                            </td>
                                                            <td><span class=prio_cls>{r.priority}</span></td>
                                                            <td>{dept_text}</td>
                                                            <td><span class=w_cls>{w_lbl}</span></td>
                                                            <td><span class=status_cls>{status_lbl}</span></td>
                                                            <td class="tc-mono">{format_timestamp(r.updated_at)}</td>
                                                        </tr>
                                                    }
                                                }
                                            />
                                        </tbody>
                                    </table>
                                </div>
                                <div class="tc-toolbar" style="justify-content: space-between; margin-top: var(--space-sm);">
                                    <span class="tc-muted tc-fs-13">
                                        {move || format!("Total matching: {}", total.get())}
                                    </span>
                                    <div class="tc-header-actions">
                                        <button
                                            type="button"
                                            class="tc-btn tc-btn-sm"
                                            disabled=move || offset.get() <= 0 || loading.get()
                                            on:click=move |_| offset.update(|o| *o = (*o - PAGE_LIMIT).max(0))
                                        >
                                            "Previous"
                                        </button>
                                        <button
                                            type="button"
                                            class="tc-btn tc-btn-sm"
                                            disabled={move || offset.get() + PAGE_LIMIT >= total.get() || loading.get()}
                                            on:click=move |_| offset.update(|o| *o += PAGE_LIMIT)
                                        >
                                            "Next"
                                        </button>
                                    </div>
                                </div>
                            </Show>
                        </Show>
                    </div>
                </Show>
            </Show>

            <Modal
                open=Signal::derive(move || new_open.get())
                title=Signal::derive(|| "New repair".to_string())
                on_close=Callback::new(move |()| new_open.set(false))
                target="new-repair-modal"
            >
                <FeedbackView fb=modal_fb prefix="new-repair" />
                <form class="tc-form" on:submit=move |ev| submit_new.run(ev)>
                    <SearchPicker
                        search=search_customers
                        selected=new_customer
                        display=Callback::new(|c: Customer| format!("{} · {}", c.code, c.name))
                        label="Customer (or pick a ticket below)"
                        placeholder="Search customer…"
                        target="new-repair-customer"
                    />
                    <SearchPicker
                        search=search_tickets
                        selected=new_ticket
                        display=Callback::new(|t: TicketSummary| format!("{} · {}", t.number, t.subject))
                        label="Helpdesk ticket (optional)"
                        placeholder="Search ticket…"
                        target="new-repair-ticket"
                    />
                    <SearchPicker
                        search=search_products
                        selected=new_product
                        display=Callback::new(|p: Product| format!("{} · {}", p.code, p.name))
                        label="Product (optional)"
                        placeholder="Search product…"
                        target="new-repair-product"
                    />
                    <div class="tc-form-row">
                        <label class="tc-field">
                            <span>"Product description"</span>
                            <input
                                class="tc-input"
                                type="text"
                                data-target="new-repair-product-desc"
                                prop:value=move || new_product_desc.get()
                                on:input=move |ev| new_product_desc.set(event_target_value(&ev))
                            />
                        </label>
                        <label class="tc-field">
                            <span>"Serial number"</span>
                            <input
                                class="tc-input"
                                type="text"
                                data-target="new-repair-serial"
                                prop:value=move || new_serial.get()
                                on:input=move |ev| new_serial.set(event_target_value(&ev))
                            />
                        </label>
                    </div>
                    <label class="tc-field">
                        <span>"Fault description"</span>
                        <textarea
                            class="tc-input"
                            rows="3"
                            data-target="new-repair-fault"
                            prop:value=move || new_fault.get()
                            on:input=move |ev| new_fault.set(event_target_value(&ev))
                        />
                    </label>
                    <div class="tc-form-row">
                        <label class="tc-field">
                            <span>"Customer reference / RMA"</span>
                            <input
                                class="tc-input"
                                type="text"
                                data-target="new-repair-ref"
                                prop:value=move || new_ref.get()
                                on:input=move |ev| new_ref.set(event_target_value(&ev))
                            />
                        </label>
                        <label class="tc-field">
                            <span>"Priority"</span>
                            <select
                                class="tc-select"
                                data-target="new-repair-priority"
                                prop:value=move || new_priority.get()
                                on:change=move |ev| new_priority.set(event_target_value(&ev))
                            >
                                {REPAIR_PRIORITIES.iter().map(|(c, l)| view! { <option value=*c>{*l}</option> }).collect_view()}
                            </select>
                        </label>
                        <label class="tc-field">
                            <span>"Warranty"</span>
                            <select
                                class="tc-select"
                                data-target="new-repair-warranty"
                                prop:value=move || new_warranty.get()
                                on:change=move |ev| new_warranty.set(event_target_value(&ev))
                            >
                                {WARRANTY_OPTIONS.iter().map(|(c, l)| view! { <option value=*c>{*l}</option> }).collect_view()}
                            </select>
                        </label>
                    </div>
                    <label class="tc-checkbox-row">
                        <input
                            type="checkbox"
                            data-target="new-repair-announced"
                            prop:checked=move || new_announced.get()
                            on:change=move |ev| new_announced.set(event_target_checked(&ev))
                        />
                        <span>"Announced only (product has not arrived yet)"</span>
                    </label>
                    <div class="tc-form-actions">
                        <button
                            type="button"
                            class="tc-btn"
                            on:click=move |_| new_open.set(false)
                        >
                            "Cancel"
                        </button>
                        <button
                            type="submit"
                            class="tc-btn tc-btn-primary"
                            disabled=move || busy.get()
                            data-target="new-repair-submit"
                        >
                            {move || if busy.get() { "Creating…" } else { "Create repair" }}
                        </button>
                    </div>
                </form>
            </Modal>
        </div>
    }
}
