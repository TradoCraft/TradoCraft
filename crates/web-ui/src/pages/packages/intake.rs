//! Repair intake (`/intake`): match opened repair parcels against announced repairs or create
//! and link new received repairs.

use leptos::ev::SubmitEvent;
use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::use_query_map;
use tradocraft_api_client::customers::{Customer, ListCustomersParams};
use tradocraft_api_client::products::{ListProductsParams, Product};
use tradocraft_api_client::repairs::{
    ListPackagesParams, Package, PackageCloseInput, PackageDetail, PackageNewRepairInput,
    PackageOpenInput, PackageRepairLinkInput, PackageRepairSuggestions, RepairSuggestionsParams,
};
use uuid::Uuid;

use crate::components::async_ops::{set_alive, spawn_api, RequestGuard};
use crate::components::feedback::{Feedback, FeedbackView};
use crate::components::inputs::{api_picker_search, SearchPicker};
use crate::components::modal::Modal;
use crate::components::shell::app_href;
use crate::pages::opt_trimmed;
use crate::pages::packages::{package_status_badge_class, package_status_label};
use crate::state::AppContext;

#[component]
pub fn RepairIntakePage() -> impl IntoView {
    let ctx = expect_context::<AppContext>();

    let query_map = use_query_map();
    let initial_pkg = query_map
        .get_untracked()
        .get("package")
        .and_then(|v| Uuid::parse_str(v.trim()).ok());

    let queue = RwSignal::new(Vec::<Package>::new());
    let queue_q = RwSignal::new(String::new());
    let queue_offset = RwSignal::new(0_i64);
    let queue_total = RwSignal::new(0_i64);
    const QUEUE_LIMIT: i64 = 50;

    let selected_id = RwSignal::new(initial_pkg);
    let selected_detail = RwSignal::new(Option::<PackageDetail>::None);
    let detail_error = RwSignal::new(Option::<String>::None);
    let suggestions = RwSignal::new(Option::<PackageRepairSuggestions>::None);
    let suggestions_for = RwSignal::new(Option::<(Uuid, String, String, String)>::None);

    let hint_serial = RwSignal::new(String::new());
    let hint_ticket = RwSignal::new(String::new());
    let hint_product = RwSignal::new(String::new());
    let close_note = RwSignal::new(String::new());

    let loading_queue = RwSignal::new(false);
    let loading_detail = RwSignal::new(false);
    let loading_suggestions = RwSignal::new(false);
    let busy = RwSignal::new(false);
    let reload_queue = RwSignal::new(0_u64);
    let reload_detail = RwSignal::new(0_u64);
    let fb = Feedback::new();
    let queue_guard = RequestGuard::new();
    let detail_guard = RequestGuard::new();
    let suggestions_guard = RequestGuard::new();

    // New repair from package modal
    let new_modal_open = RwSignal::new(false);
    let new_customer = RwSignal::new(Option::<Customer>::None);
    let new_product = RwSignal::new(Option::<Product>::None);
    let new_product_desc = RwSignal::new(String::new());
    let new_serial = RwSignal::new(String::new());
    let new_fault = RwSignal::new(String::new());
    let new_ref = RwSignal::new(String::new());
    let new_fb = Feedback::new();

    let is_signed_in = Memo::new(move |_| ctx.session.with(|s| s.is_some()));
    let can_intake = Memo::new(move |_| {
        ctx.session.with(|s| {
            s.as_ref()
                .is_some_and(|a| a.me.has_permission("repairs.intake"))
        })
    });
    let can_open_pkg = Memo::new(move |_| {
        ctx.session.with(|s| {
            s.as_ref()
                .is_some_and(|a| a.me.has_permission("packages.open"))
        })
    });

    let select_package = Callback::new(move |id: Uuid| {
        if selected_id.get_untracked() != Some(id) {
            selected_detail.set(None);
            detail_error.set(None);
            suggestions.set(None);
            suggestions_for.set(None);
            hint_serial.set(String::new());
            hint_ticket.set(String::new());
            hint_product.set(String::new());
            close_note.set(String::new());
            selected_id.set(Some(id));
        }
    });

    Effect::new(move |_| {
        let _tick = reload_queue.get();
        let search = opt_trimmed(&queue_q.get());
        let off = queue_offset.get();
        if !can_intake.get() {
            return;
        }
        let token = queue_guard.bump();
        loading_queue.set(true);
        let params = ListPackagesParams {
            q: search,
            status: Some("open".to_string()),
            limit: Some(QUEUE_LIMIT),
            offset: Some(off),
            ..Default::default()
        };
        spawn_api(
            ctx,
            move |client| async move { client.list_packages(&params).await },
            move |res| {
                if !queue_guard.is_current(token) {
                    return;
                }
                set_alive(loading_queue, false);
                match res {
                    Ok(page) => {
                        if let Some(last) = crate::pages::last_page(off, QUEUE_LIMIT, page.total) {
                            queue_offset.set(last);
                        }
                        let first_id = page.items.first().map(|p| p.id);
                        let cur = selected_id.get_untracked();
                        queue_total.set(page.total);
                        queue.set(page.items);
                        if cur.is_none()
                            && let Some(id) = first_id
                        {
                            select_package.run(id);
                        }
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    Effect::new(move |_| {
        let _tick = reload_detail.get();
        let Some(id) = selected_id.get() else {
            selected_detail.set(None);
            detail_error.set(None);
            suggestions.set(None);
            suggestions_for.set(None);
            return;
        };
        if !can_intake.get() {
            return;
        }
        let token = detail_guard.bump();
        detail_error.set(None);
        loading_detail.set(true);
        spawn_api(
            ctx,
            move |client| async move { client.get_package(id).await },
            move |res| {
                if !detail_guard.is_current(token) || selected_id.get_untracked() != Some(id) {
                    return;
                }
                set_alive(loading_detail, false);
                match res {
                    Ok(d) => {
                        detail_error.set(None);
                        selected_detail.set(Some(d));
                    }
                    Err(err) => {
                        let msg = err.user_message();
                        selected_detail.set(None);
                        detail_error.set(Some(msg.clone()));
                        fb.fail(msg);
                    }
                }
            },
        );
    });

    Effect::new(move |_| {
        let serial_raw = hint_serial.get();
        let ticket_raw = hint_ticket.get();
        let product_raw = hint_product.get();
        let detail_opt = selected_detail.get();
        let Some(d) = detail_opt else {
            suggestions.set(None);
            suggestions_for.set(None);
            return;
        };
        if Some(d.package.id) != selected_id.get_untracked() {
            return;
        }
        let id = d.package.id;
        let can_suggest = matches!(d.package.status.as_str(), "opened" | "linked")
            && d.package.kind.as_deref() == Some("repair");
        if !can_suggest {
            suggestions.set(None);
            suggestions_for.set(None);
            return;
        }
        let token = suggestions_guard.bump();
        loading_suggestions.set(true);
        let key_serial = serial_raw.trim().to_string();
        let key_ticket = ticket_raw.trim().to_string();
        let key_product = product_raw.trim().to_string();
        let params = RepairSuggestionsParams {
            serial: opt_trimmed(&serial_raw),
            ticket: opt_trimmed(&ticket_raw),
            product: opt_trimmed(&product_raw),
        };
        spawn_api(
            ctx,
            move |client| async move { client.get_package_repair_suggestions(id, &params).await },
            move |res| {
                if !suggestions_guard.is_current(token) || selected_id.get_untracked() != Some(id) {
                    return;
                }
                set_alive(loading_suggestions, false);
                match res {
                    Ok(sug) => {
                        suggestions.set(Some(sug));
                        suggestions_for.set(Some((id, key_serial, key_ticket, key_product)));
                    }
                    Err(_) => {
                        suggestions.set(None);
                        suggestions_for.set(None);
                    }
                }
            },
        );
    });

    let open_as_repair = Callback::new(move |pkg_id: Uuid| {
        busy.set(true);
        fb.clear();
        let req = PackageOpenInput {
            kind: "repair".to_string(),
            customer_id: None,
            note: None,
        };
        spawn_api(
            ctx,
            move |client| async move { client.open_package(pkg_id, &req).await },
            move |res| {
                set_alive(busy, false);
                match res {
                    Ok(d) => {
                        selected_detail.set(Some(d));
                        fb.ok("Opened parcel for repair intake.");
                        reload_queue.update(|n| *n = n.wrapping_add(1));
                        reload_detail.update(|n| *n = n.wrapping_add(1));
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    let link_existing = Callback::new(
        move |(pkg_id, repair_id, expected_status, mismatch): (Uuid, Uuid, String, bool)| {
            busy.set(true);
            fb.clear();
            let req = PackageRepairLinkInput {
                repair_id: Some(repair_id),
                new_repair: None,
                client_id: None,
                expected_status: Some(expected_status),
                confirm_customer_mismatch: mismatch.then_some(true),
            };
            spawn_api(
                ctx,
                move |client| async move { client.link_package_repair(pkg_id, &req).await },
                move |res| {
                    set_alive(busy, false);
                    match res {
                        Ok(linked) => {
                            fb.ok(format!("Linked repair {}.", linked.repair.number));
                            reload_queue.update(|n| *n = n.wrapping_add(1));
                            reload_detail.update(|n| *n = n.wrapping_add(1));
                        }
                        Err(err) => {
                            fb.fail(err.user_message());
                        }
                    }
                },
            );
        },
    );

    let unlink_existing = Callback::new(move |(pkg_id, repair_id): (Uuid, Uuid)| {
        busy.set(true);
        fb.clear();
        spawn_api(
            ctx,
            move |client| async move { client.unlink_package_repair(pkg_id, repair_id).await },
            move |res| {
                set_alive(busy, false);
                match res {
                    Ok(d) => {
                        selected_detail.set(Some(d));
                        fb.ok("Unlinked repair.");
                        reload_queue.update(|n| *n = n.wrapping_add(1));
                        reload_detail.update(|n| *n = n.wrapping_add(1));
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    let open_new_repair_modal = Callback::new(move |()| {
        new_fb.clear();
        new_customer.set(None);
        new_product.set(None);
        new_product_desc.set(hint_product.get_untracked());
        new_serial.set(hint_serial.get_untracked());
        new_fault.set(String::new());
        new_ref.set(
            selected_detail
                .get_untracked()
                .map(|d| d.package.customer_reference)
                .unwrap_or_default(),
        );
        new_modal_open.set(true);
    });

    let submit_new_repair = move |ev: SubmitEvent| {
        ev.prevent_default();
        new_fb.clear();
        let Some(pkg) = selected_detail.get_untracked() else {
            return;
        };
        let cust_id = new_customer
            .get_untracked()
            .map(|c| c.id)
            .or(pkg.package.customer_id);
        if cust_id.is_none() {
            new_fb.fail("Select a customer (the parcel does not have one assigned yet).");
            return;
        }
        let prod = new_product.get_untracked();
        let desc = opt_trimmed(&new_product_desc.get_untracked())
            .or_else(|| prod.as_ref().map(|p| format!("{} · {}", p.code, p.name)));
        let req = PackageRepairLinkInput {
            repair_id: None,
            new_repair: Some(PackageNewRepairInput {
                customer_id: cust_id,
                contact_id: None,
                ticket_id: None,
                product_id: prod.map(|p| p.id),
                product_description: desc,
                serial_number: opt_trimmed(&new_serial.get_untracked()),
                fault_description: opt_trimmed(&new_fault.get_untracked()),
                customer_reference: opt_trimmed(&new_ref.get_untracked()),
            }),
            client_id: Some(Uuid::new_v4()),
            expected_status: None,
            confirm_customer_mismatch: None,
        };
        let pkg_id = pkg.package.id;
        busy.set(true);
        spawn_api(
            ctx,
            move |client| async move { client.link_package_repair(pkg_id, &req).await },
            move |res| {
                set_alive(busy, false);
                match res {
                    Ok(created) => {
                        new_modal_open.set(false);
                        fb.ok(format!(
                            "Created & linked repair {}.",
                            created.repair.number
                        ));
                        reload_queue.update(|n| *n = n.wrapping_add(1));
                        reload_detail.update(|n| *n = n.wrapping_add(1));
                    }
                    Err(err) => {
                        new_fb.fail(err.user_message());
                    }
                }
            },
        );
    };

    let submit_close_pkg = move |ev: SubmitEvent| {
        ev.prevent_default();
        let Some(pkg) = selected_detail.get_untracked() else {
            return;
        };
        let note = close_note.get_untracked().trim().to_string();
        if note.is_empty() {
            fb.fail("Closure note is required.");
            return;
        }
        let pid = pkg.package.id;
        let body = PackageCloseInput { note };
        busy.set(true);
        fb.clear();
        spawn_api(
            ctx,
            move |client| async move { client.close_package(pid, &body).await },
            move |res| {
                set_alive(busy, false);
                match res {
                    Ok(_) => {
                        close_note.set(String::new());
                        fb.ok("Closed package.");
                        reload_queue.update(|n| *n = n.wrapping_add(1));
                        reload_detail.update(|n| *n = n.wrapping_add(1));
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    };

    let search_customers = api_picker_search(ctx, |client, query| async move {
        let params = if query.trim().is_empty() {
            ListCustomersParams::default().limit(20)
        } else {
            ListCustomersParams::default().q(query).limit(20)
        };
        client.list_customers(&params).await.map(|p| p.items)
    });

    let search_products = api_picker_search(ctx, |client, query| async move {
        let mut params = ListProductsParams::new().active(true).limit(20);
        if !query.trim().is_empty() {
            params = params.q(query);
        }
        client.list_products(&params).await.map(|p| p.items)
    });

    view! {
        <div data-target="intake-page" class="tc-stack-md">
            <div class="tc-page-header">
                <div>
                    <h1 class="tc-page-title">"Repair Intake"</h1>
                    <p class="tc-page-subtitle">
                        "Match opened incoming parcels to announced repairs or create new received repairs."
                    </p>
                </div>
                <div class="tc-header-actions">
                    <A href=app_href("/packages") attr:class="tc-btn tc-btn-sm" attr:data-target="intake-packages-link">
                        "Packages"
                    </A>
                    <A href=app_href("/repairs") attr:class="tc-btn tc-btn-sm" attr:data-target="intake-repairs-link">
                        "Repairs"
                    </A>
                    <button
                        type="button"
                        class="tc-btn tc-btn-sm"
                        disabled=move || loading_queue.get()
                        on:click=move |_| {
                            reload_queue.update(|n| *n = n.wrapping_add(1));
                            reload_detail.update(|n| *n = n.wrapping_add(1));
                        }
                    >
                        "Refresh"
                    </button>
                </div>
            </div>

            <FeedbackView fb prefix="intake" dismissible=true />

            <Show
                when=move || is_signed_in.get()
                fallback=|| view! {
                    <div class="tc-card">
                        <p class="tc-m-0 tc-mb-md">"Sign in to access Repair Intake."</p>
                        <A href=app_href("/login") attr:class="tc-btn tc-btn-primary">"Go to sign in"</A>
                    </div>
                }
            >
                <Show
                    when=move || can_intake.get()
                    fallback=|| view! {
                        <div class="tc-card" data-target="intake-no-permission">
                            <p class="tc-muted">"You do not have permission (repairs.intake) to process repair intake."</p>
                        </div>
                    }
                >
                    <div style="display: grid; grid-template-columns: minmax(260px, 340px) 1fr; gap: var(--space-md); align-items: start;">
                        <div class="tc-card" data-target="intake-queue">
                            <h2 class="tc-page-title tc-fs-16 tc-m-0 tc-mb-sm">"Open Parcels"</h2>
                            <input
                                class="tc-input tc-mb-sm"
                                type="search"
                                placeholder="Search parcel, tracking, customer…"
                                data-target="intake-queue-search"
                                prop:value=move || queue_q.get()
                                on:input=move |ev| {
                                    queue_q.set(event_target_value(&ev));
                                    queue_offset.set(0);
                                }
                            />
                            <Show
                                when=move || !loading_queue.get()
                                fallback=|| view! { <p class="tc-muted">"Loading parcels…"</p> }
                            >
                                <Show
                                    when=move || queue.with(|q| !q.is_empty())
                                    fallback=|| view! { <p class="tc-muted" data-target="intake-queue-empty">"No open packages awaiting intake."</p> }
                                >
                                    <div style="display: flex; flex-direction: column; gap: 6px;">
                                        <For
                                            each=move || queue.get()
                                            key=|p| p.id
                                            children=move |p| {
                                                let pid = p.id;
                                                let num = p.number.clone();
                                                let st_cls = package_status_badge_class(&p.status);
                                                let st_lbl = package_status_label(&p.status).to_string();
                                                let who = p.customer_name.unwrap_or(p.sender_name);
                                                view! {
                                                    <button
                                                        type="button"
                                                        class=move || if selected_id.get() == Some(pid) { "tc-btn tc-btn-primary" } else { "tc-btn" }
                                                        style="justify-content: space-between; text-align: left;"
                                                        data-target=format!("intake-queue-row-{num}")
                                                        on:click=move |_| select_package.run(pid)
                                                    >
                                                        <span>
                                                            <strong class="tc-mono">{p.number}</strong>
                                                            <div style="font-size: 12px; opacity: 0.85;">{if who.is_empty() { "Unknown sender".to_string() } else { who }}</div>
                                                        </span>
                                                        <span class=st_cls>{st_lbl}</span>
                                                    </button>
                                                }
                                            }
                                        />
                                    </div>
                                    <div class="tc-toolbar" style="justify-content: space-between; margin-top: var(--space-sm);">
                                        <button
                                            type="button"
                                            class="tc-btn tc-btn-sm"
                                            disabled=move || queue_offset.get() <= 0
                                            data-target="intake-queue-prev"
                                            on:click=move |_| queue_offset.update(|o| *o = (*o - QUEUE_LIMIT).max(0))
                                        >
                                            "Prev"
                                        </button>
                                        <span class="tc-muted tc-fs-12">
                                            {move || format!("{} total", queue_total.get())}
                                        </span>
                                        <button
                                            type="button"
                                            class="tc-btn tc-btn-sm"
                                            disabled={move || queue_offset.get() + QUEUE_LIMIT >= queue_total.get()}
                                            data-target="intake-queue-next"
                                            on:click=move |_| queue_offset.update(|o| *o += QUEUE_LIMIT)
                                        >
                                            "Next"
                                        </button>
                                    </div>
                                </Show>
                            </Show>
                        </div>

                        <div class="tc-stack-md">
                            <Show
                                when=move || !loading_detail.get()
                                fallback=|| view! { <div class="tc-card"><p class="tc-muted">"Loading package…"</p></div> }
                            >
                                {move || match selected_detail.get().filter(|d| Some(d.package.id) == selected_id.get()) {
                                    None => {
                                        if let Some(err) = detail_error.get() {
                                            view! {
                                                <div class="tc-card" data-target="intake-detail-error">
                                                    <p class="tc-muted">{err}</p>
                                                    <button
                                                        type="button"
                                                        class="tc-btn tc-btn-sm"
                                                        data-target="intake-detail-retry"
                                                        on:click=move |_| reload_detail.update(|n| *n = n.wrapping_add(1))
                                                    >
                                                        "Retry"
                                                    </button>
                                                </div>
                                            }.into_any()
                                        } else {
                                            view! {
                                                <div class="tc-card" data-target="intake-none-selected">
                                                    <p class="tc-muted">"Select an incoming parcel from the queue."</p>
                                                </div>
                                            }.into_any()
                                        }
                                    }
                                    Some(d) => {
                                        let pkg = d.package.clone();
                                        let pkg_id = pkg.id;
                                        let is_registered = pkg.status == "registered";
                                        let can_link = matches!(pkg.status.as_str(), "opened" | "linked")
                                            && pkg.kind.as_deref() == Some("repair");
                                        let can_close = matches!(pkg.status.as_str(), "registered" | "opened");
                                        let st_cls = package_status_badge_class(&pkg.status);
                                        let st_lbl = package_status_label(&pkg.status).to_string();
                                        let pkg_cust = pkg.customer_id;

                                        view! {
                                            <>
                                                <div class="tc-card" data-target="intake-package-card">
                                                    <div class="tc-card-header tc-wrap">
                                                        <div>
                                                            <div style="display: flex; gap: 8px; align-items: center;">
                                                                <h2 class="tc-page-title tc-mono" style="font-size: 18px; margin: 0;">{pkg.number}</h2>
                                                                <span class=st_cls>{st_lbl}</span>
                                                                {pkg.kind.map(|k| view! { <span class="tc-badge">{k}</span> })}
                                                            </div>
                                                            <p class="tc-muted tc-m-0 tc-mt-xs">
                                                                {format!(
                                                                    "Customer: {} · Sender: {} · Ref: {}",
                                                                    pkg.customer_name.unwrap_or_else(|| "Unresolved".to_string()),
                                                                    if pkg.sender_name.is_empty() { "—" } else { &pkg.sender_name },
                                                                    if pkg.customer_reference.is_empty() { "—" } else { &pkg.customer_reference }
                                                                )}
                                                            </p>
                                                        </div>
                                                        <div class="tc-header-actions">
                                                            <Show when=move || is_registered && can_open_pkg.get()>
                                                                <button
                                                                    type="button"
                                                                    class="tc-btn tc-btn-primary tc-btn-sm"
                                                                    disabled=move || busy.get()
                                                                    data-target="intake-open-repair-btn"
                                                                    on:click=move |_| open_as_repair.run(pkg_id)
                                                                >
                                                                    "Open as repair parcel"
                                                                </button>
                                                            </Show>
                                                            <Show when=move || can_link>
                                                                <button
                                                                    type="button"
                                                                    class="tc-btn tc-btn-primary"
                                                                    disabled=move || busy.get()
                                                                    data-target="intake-new-repair-btn"
                                                                    on:click=move |_| open_new_repair_modal.run(())
                                                                >
                                                                    "+ Create & link repair"
                                                                </button>
                                                            </Show>
                                                        </div>
                                                    </div>
                                                    <Show when=move || can_close>
                                                        <form class="tc-toolbar tc-mt-sm" on:submit=submit_close_pkg>
                                                            <input
                                                                class="tc-input tc-flex-1"
                                                                type="text"
                                                                placeholder="Close without repair (reason)…"
                                                                prop:value=move || close_note.get()
                                                                on:input=move |ev| close_note.set(event_target_value(&ev))
                                                            />
                                                            <button type="submit" class="tc-btn tc-btn-sm" disabled=move || busy.get()>"Close parcel"</button>
                                                        </form>
                                                    </Show>
                                                </div>

                                                <Show when=move || can_link>
                                                    <div class="tc-card" data-target="intake-suggestions-card">
                                                        <h3 class="tc-page-title tc-fs-16 tc-m-0 tc-mb-sm">"Repair Suggestions"</h3>
                                                        <div class="tc-toolbar" style="flex-wrap: wrap; margin-bottom: var(--space-sm);">
                                                            <input
                                                                class="tc-input"
                                                                type="text"
                                                                placeholder="Serial # hint"
                                                                data-target="intake-hint-serial"
                                                                prop:value=move || hint_serial.get()
                                                                on:input=move |ev| hint_serial.set(event_target_value(&ev))
                                                            />
                                                            <input
                                                                class="tc-input"
                                                                type="text"
                                                                placeholder="Ticket # hint"
                                                                data-target="intake-hint-ticket"
                                                                prop:value=move || hint_ticket.get()
                                                                on:input=move |ev| hint_ticket.set(event_target_value(&ev))
                                                            />
                                                            <input
                                                                class="tc-input"
                                                                type="text"
                                                                placeholder="Product hint"
                                                                data-target="intake-hint-product"
                                                                prop:value=move || hint_product.get()
                                                                on:input=move |ev| hint_product.set(event_target_value(&ev))
                                                            />
                                                        </div>
                                                        {move || {
                                                            if loading_suggestions.get() {
                                                                return view! { <p class="tc-muted">"Loading repair suggestions…"</p> }.into_any();
                                                            }
                                                            let cur_key = (
                                                                pkg_id,
                                                                hint_serial.get().trim().to_string(),
                                                                hint_ticket.get().trim().to_string(),
                                                                hint_product.get().trim().to_string(),
                                                            );
                                                            let matches_current = suggestions_for
                                                                .get()
                                                                .is_some_and(|key| key == cur_key);
                                                            match suggestions.get() {
                                                            None => view! { <p class="tc-muted">"No suggestions loaded."</p> }.into_any(),
                                                            Some(sug) if sug.suggestions.is_empty() => view! {
                                                                <p class="tc-muted">"No announced repairs match yet. Use '+ Create & link repair' above."</p>
                                                            }.into_any(),
                                                            Some(sug) => view! {
                                                                <div style="display: flex; flex-direction: column; gap: 8px;">
                                                                    {sug.proposed_customer_name.map(|cname| view! {
                                                                        <div class="tc-notice">{format!("Proposed customer from top match: {cname}")}</div>
                                                                    })}
                                                                    {sug.suggestions.into_iter().map(|item| {
                                                                        let rep = item.repair;
                                                                        let rid = rep.id;
                                                                        let rnum = rep.number.clone();
                                                                        let rst = rep.status.clone();
                                                                        let mismatch = pkg_cust.is_some_and(|cid| cid != rep.customer_id);
                                                                        view! {
                                                                            <div
                                                                                class="tc-card"
                                                                                style="padding: var(--space-sm); display: flex; justify-content: space-between; align-items: center; gap: 12px;"
                                                                                data-target=format!("intake-suggestion-{rnum}")
                                                                            >
                                                                                <div>
                                                                                    <div>
                                                                                        <strong class="tc-mono">{rep.number}</strong>
                                                                                        " · "
                                                                                        {rep.customer_name}
                                                                                        " · "
                                                                                        {rep.product_description}
                                                                                    </div>
                                                                                    <div class="tc-muted tc-fs-12">
                                                                                        {format!("Score {} · Reasons: {} · Serial: {}", item.score, item.reasons.join(", "), rep.serial_number)}
                                                                                    </div>
                                                                                </div>
                                                                                <button
                                                                                    type="button"
                                                                                    class="tc-btn tc-btn-primary tc-btn-sm"
                                                                                    disabled=move || busy.get() || !matches_current
                                                                                    data-target=format!("intake-link-{rnum}")
                                                                                    on:click=move |_| link_existing.run((pkg_id, rid, rst.clone(), mismatch))
                                                                                >
                                                                                    {if mismatch { "Link (confirm customer)" } else { "Link repair" }}
                                                                                </button>
                                                                            </div>
                                                                        }
                                                                    }).collect_view()}
                                                                </div>
                                                            }.into_any(),
                                                        }}}
                                                    </div>
                                                </Show>

                                                <div class="tc-card" data-target="intake-linked-repairs">
                                                    <h3 class="tc-page-title tc-fs-16 tc-m-0 tc-mb-sm">"Linked Repairs"</h3>
                                                    {if d.repairs.is_empty() {
                                                        view! { <p class="tc-muted">"No repairs linked to this package yet."</p> }.into_any()
                                                    } else {
                                                        view! {
                                                            <div style="display: flex; flex-direction: column; gap: 6px;">
                                                                {d.repairs.into_iter().map(|r| {
                                                                    let rid = r.id;
                                                                    view! {
                                                                        <div class="tc-between">
                                                                            <A href=app_href(&format!("/repairs/{rid}")) attr:class="tc-link tc-mono">
                                                                                {format!("{} · {} ({})", r.number, r.product_description, r.status)}
                                                                            </A>
                                                                            <button
                                                                                type="button"
                                                                                class="tc-btn tc-btn-sm"
                                                                                disabled=move || busy.get()
                                                                                on:click=move |_| unlink_existing.run((pkg_id, rid))
                                                                            >
                                                                                "Unlink"
                                                                            </button>
                                                                        </div>
                                                                    }
                                                                }).collect_view()}
                                                            </div>
                                                        }.into_any()
                                                    }}
                                                </div>
                                            </>
                                        }.into_any()
                                    }
                                }}
                            </Show>
                        </div>
                    </div>
                </Show>
            </Show>

            <Modal
                open=Signal::derive(move || new_modal_open.get())
                title=Signal::derive(|| "Create & link repair from package".to_string())
                on_close=Callback::new(move |()| new_modal_open.set(false))
                target="intake-new-repair-modal"
            >
                <FeedbackView fb=new_fb prefix="intake-new-repair" />
                <form class="tc-form" on:submit=submit_new_repair>
                    <SearchPicker
                        search=search_customers
                        selected=new_customer
                        display=Callback::new(|c: Customer| format!("{} · {}", c.code, c.name))
                        label="Customer (defaults to package customer)"
                        placeholder="Search customer…"
                        target="intake-new-customer"
                    />
                    <SearchPicker
                        search=search_products
                        selected=new_product
                        display=Callback::new(|p: Product| format!("{} · {}", p.code, p.name))
                        label="Product (optional)"
                        placeholder="Search product…"
                        target="intake-new-product"
                    />
                    <div class="tc-form-row">
                        <label class="tc-field">
                            <span>"Product description"</span>
                            <input
                                class="tc-input"
                                type="text"
                                data-target="intake-new-product-desc"
                                prop:value=move || new_product_desc.get()
                                on:input=move |ev| new_product_desc.set(event_target_value(&ev))
                            />
                        </label>
                        <label class="tc-field">
                            <span>"Serial number"</span>
                            <input
                                class="tc-input"
                                type="text"
                                data-target="intake-new-serial"
                                prop:value=move || new_serial.get()
                                on:input=move |ev| new_serial.set(event_target_value(&ev))
                            />
                        </label>
                    </div>
                    <label class="tc-field">
                        <span>"Fault description"</span>
                        <textarea
                            class="tc-input"
                            rows="2"
                            placeholder="Optional — defaults to 'To be determined at intake'"
                            data-target="intake-new-fault"
                            prop:value=move || new_fault.get()
                            on:input=move |ev| new_fault.set(event_target_value(&ev))
                        />
                    </label>
                    <label class="tc-field">
                        <span>"Customer reference"</span>
                        <input
                            class="tc-input"
                            type="text"
                            data-target="intake-new-ref"
                            prop:value=move || new_ref.get()
                            on:input=move |ev| new_ref.set(event_target_value(&ev))
                        />
                    </label>
                    <div class="tc-form-actions">
                        <button type="button" class="tc-btn" on:click=move |_| new_modal_open.set(false)>"Cancel"</button>
                        <button
                            type="submit"
                            class="tc-btn tc-btn-primary"
                            disabled=move || busy.get()
                            data-target="intake-new-submit"
                        >
                            "Create & link"
                        </button>
                    </div>
                </form>
            </Modal>
        </div>
    }
}
