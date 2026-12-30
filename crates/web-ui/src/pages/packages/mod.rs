//! Incoming packages (`/packages`) and repair intake (`/intake`).

pub mod intake;

use leptos::ev::SubmitEvent;
use leptos::prelude::*;
use leptos_router::components::A;
use tradocraft_api_client::customers::{Customer, ListCustomersParams};
use tradocraft_api_client::repairs::{
    ListPackagesParams, Package, PackageCloseInput, PackageDetail, PackageInput, PackageOpenInput,
    PhotoUploadParams,
};
use uuid::Uuid;

use crate::components::async_ops::{set_alive, spawn_api, RequestGuard};
use crate::components::chatter::format_timestamp;
use crate::components::feedback::{Feedback, FeedbackView};
use crate::components::files::{begin_file_read, download_api_file, format_file_size};
use crate::components::inputs::{api_picker_search, SearchPicker};
use crate::components::modal::Modal;
use crate::components::shell::app_href;
use crate::pages::{opt_trimmed, parse_i32};
use crate::state::AppContext;

const PAGE_LIMIT: i64 = 25;
const MAX_PHOTO_BYTES: usize = 10 * 1024 * 1024;

pub const PACKAGE_STATUSES: &[(&str, &str)] = &[
    ("registered", "Registered"),
    ("opened", "Opened"),
    ("linked", "Linked"),
    ("closed", "Closed"),
];

pub const PACKAGE_KINDS: &[(&str, &str)] = &[
    ("repair", "Repair"),
    ("other", "Other"),
    ("return_to_sender", "Return to sender"),
];

pub const PACKAGE_CONDITIONS: &[(&str, &str)] = &[
    ("intact", "Intact"),
    ("damaged", "Damaged"),
    ("opened", "Already opened"),
    ("wet", "Wet"),
];

pub fn package_status_label(status: &str) -> &str {
    match status {
        "registered" => "Registered",
        "opened" => "Opened",
        "linked" => "Linked",
        "closed" => "Closed",
        other => other,
    }
}

pub fn package_status_badge_class(status: &str) -> &'static str {
    match status {
        "registered" => "tc-badge",
        "opened" => "tc-badge tc-badge-primary",
        "linked" => "tc-badge tc-badge-success",
        "closed" => "tc-badge tc-badge-warning",
        _ => "tc-badge",
    }
}

pub fn package_condition_badge_class(cond: &str) -> &'static str {
    match cond {
        "intact" => "tc-badge tc-badge-success",
        "damaged" | "wet" => "tc-badge tc-badge-error",
        _ => "tc-badge tc-badge-warning",
    }
}

#[component]
pub fn PackagesPage() -> impl IntoView {
    let ctx = expect_context::<AppContext>();

    let items = RwSignal::new(Vec::<Package>::new());
    let total = RwSignal::new(0_i64);
    let q = RwSignal::new(String::new());
    let status_filter = RwSignal::new("open".to_string());
    let kind_filter = RwSignal::new(String::new());
    let customer_filter = RwSignal::new(Option::<Customer>::None);
    let offset = RwSignal::new(0_i64);

    let loading = RwSignal::new(false);
    let busy = RwSignal::new(false);
    let reload = RwSignal::new(0_u64);
    let fb = Feedback::new();
    let list_guard = RequestGuard::new();
    let detail_guard = RequestGuard::new();

    // Register/Edit package modal
    let form_open = RwSignal::new(false);
    let form_edit_id = RwSignal::new(Option::<Uuid>::None);
    let form_customer = RwSignal::new(Option::<Customer>::None);
    let form_sender = RwSignal::new(String::new());
    let form_carrier = RwSignal::new(String::new());
    let form_tracking = RwSignal::new(String::new());
    let form_count = RwSignal::new("1".to_string());
    let form_condition = RwSignal::new("intact".to_string());
    let form_cond_note = RwSignal::new(String::new());
    let form_ref = RwSignal::new(String::new());
    let form_notes = RwSignal::new(String::new());
    let form_fb = Feedback::new();

    // Detail modal
    let detail_open = RwSignal::new(false);
    let detail = RwSignal::new(Option::<PackageDetail>::None);
    let detail_fb = Feedback::new();
    let open_kind = RwSignal::new("repair".to_string());
    let open_customer = RwSignal::new(Option::<Customer>::None);
    let open_note = RwSignal::new(String::new());
    let close_note = RwSignal::new(String::new());
    let photo_caption = RwSignal::new(String::new());

    let is_signed_in = Memo::new(move |_| ctx.session.with(|s| s.is_some()));
    let can_read = Memo::new(move |_| {
        ctx.session.with(|s| {
            s.as_ref()
                .is_some_and(|a| a.me.has_permission("packages.read"))
        })
    });
    let can_write = Memo::new(move |_| {
        ctx.session.with(|s| {
            s.as_ref()
                .is_some_and(|a| a.me.has_permission("packages.write"))
        })
    });
    let can_open_pkg = Memo::new(move |_| {
        ctx.session.with(|s| {
            s.as_ref()
                .is_some_and(|a| a.me.has_permission("packages.open"))
        })
    });
    let can_intake = Memo::new(move |_| {
        ctx.session.with(|s| {
            s.as_ref()
                .is_some_and(|a| a.me.has_permission("repairs.intake"))
        })
    });

    Effect::new(move |_| {
        let _tick = reload.get();
        let search = opt_trimmed(&q.get());
        let st = opt_trimmed(&status_filter.get());
        let kind = opt_trimmed(&kind_filter.get());
        let cid = customer_filter.get().map(|c| c.id);
        let off = offset.get();
        if !can_read.get() {
            return;
        }
        let token = list_guard.bump();
        loading.set(true);
        let params = ListPackagesParams {
            q: search,
            status: st,
            kind,
            customer_id: cid,
            limit: Some(PAGE_LIMIT),
            offset: Some(off),
        };
        spawn_api(
            ctx,
            move |client| async move { client.list_packages(&params).await },
            move |res| {
                if !list_guard.is_current(token) {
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

    let open_form_modal = Callback::new(move |existing: Option<Package>| {
        form_fb.clear();
        match existing {
            Some(p) => {
                form_edit_id.set(Some(p.id));
                form_customer.set(None);
                form_sender.set(p.sender_name);
                form_carrier.set(p.carrier);
                form_tracking.set(p.tracking_number);
                form_count.set(p.parcel_count.to_string());
                form_condition.set(p.condition);
                form_cond_note.set(p.condition_note);
                form_ref.set(p.customer_reference);
                form_notes.set(p.notes);
            }
            None => {
                form_edit_id.set(None);
                form_customer.set(None);
                form_sender.set(String::new());
                form_carrier.set(String::new());
                form_tracking.set(String::new());
                form_count.set("1".to_string());
                form_condition.set("intact".to_string());
                form_cond_note.set(String::new());
                form_ref.set(String::new());
                form_notes.set(String::new());
            }
        }
        form_open.set(true);
    });

    let reset_detail_drafts = move || {
        detail_fb.clear();
        open_kind.set("repair".to_string());
        open_customer.set(None);
        open_note.set(String::new());
        close_note.set(String::new());
        photo_caption.set(String::new());
    };

    let load_detail = Callback::new(move |id: Uuid| {
        reset_detail_drafts();
        detail.set(None);
        detail_open.set(true);
        let token = detail_guard.bump();
        busy.set(true);
        spawn_api(
            ctx,
            move |client| async move { client.get_package(id).await },
            move |res| {
                if !detail_guard.is_current(token) {
                    return;
                }
                set_alive(busy, false);
                match res {
                    Ok(d) => detail.set(Some(d)),
                    Err(err) => {
                        detail_fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    let submit_form = move |ev: SubmitEvent| {
        ev.prevent_default();
        form_fb.clear();
        let count = match parse_i32("Parcel count", &form_count.get_untracked(), 1) {
            Ok(v) if v >= 1 => v,
            Ok(_) => {
                form_fb.fail("Parcel count must be at least 1.");
                return;
            }
            Err(msg) => {
                form_fb.fail(msg);
                return;
            }
        };
        let edit_id = form_edit_id.get_untracked();
        let existing_cust_id = if edit_id.is_some() {
            detail.get_untracked().and_then(|d| d.package.customer_id)
        } else {
            None
        };
        let body = PackageInput {
            client_id: (edit_id.is_none()).then(Uuid::new_v4),
            customer_id: form_customer
                .get_untracked()
                .map(|c| c.id)
                .or(existing_cust_id),
            sender_name: opt_trimmed(&form_sender.get_untracked()),
            carrier: opt_trimmed(&form_carrier.get_untracked()),
            tracking_number: opt_trimmed(&form_tracking.get_untracked()),
            parcel_count: Some(count),
            condition: Some(form_condition.get_untracked()),
            condition_note: opt_trimmed(&form_cond_note.get_untracked()),
            customer_reference: opt_trimmed(&form_ref.get_untracked()),
            notes: opt_trimmed(&form_notes.get_untracked()),
        };
        busy.set(true);
        spawn_api(
            ctx,
            move |client| async move {
                match edit_id {
                    Some(id) => client.update_package(id, &body).await,
                    None => client.create_package(&body).await,
                }
            },
            move |res| {
                set_alive(busy, false);
                match res {
                    Ok(saved) => {
                        form_open.set(false);
                        let _ = detail_guard.bump();
                        reset_detail_drafts();
                        detail.set(Some(saved.clone()));
                        detail_open.set(true);
                        fb.ok(format!("Saved package {}.", saved.package.number));
                        reload.update(|n| *n = n.wrapping_add(1));
                    }
                    Err(err) => {
                        form_fb.fail(err.user_message());
                    }
                }
            },
        );
    };

    let submit_open_pkg = move |ev: SubmitEvent| {
        ev.prevent_default();
        let Some(current) = detail.get_untracked() else {
            return;
        };
        let kind = open_kind.get_untracked();
        let note_val = opt_trimmed(&open_note.get_untracked());
        if kind != "repair" && note_val.is_none() {
            detail_fb.fail("Note is required when opening as other or return to sender.");
            return;
        }
        let body = PackageOpenInput {
            kind,
            customer_id: open_customer
                .get_untracked()
                .map(|c| c.id)
                .or(current.package.customer_id),
            note: note_val,
        };
        let pid = current.package.id;
        let token = detail_guard.bump();
        busy.set(true);
        detail_fb.clear();
        spawn_api(
            ctx,
            move |client| async move { client.open_package(pid, &body).await },
            move |res| {
                set_alive(busy, false);
                let is_active = detail_open.get_untracked()
                    && detail_guard.is_current(token)
                    && detail.get_untracked().is_some_and(|d| d.package.id == pid);
                match res {
                    Ok(updated) => {
                        reload.update(|n| *n = n.wrapping_add(1));
                        if is_active {
                            detail.set(Some(updated));
                            detail_fb.ok("Package opened.");
                        }
                    }
                    Err(err) => {
                        if is_active {
                            detail_fb.fail(err.user_message());
                        }
                    }
                }
            },
        );
    };

    let submit_close_pkg = move |ev: SubmitEvent| {
        ev.prevent_default();
        let Some(current) = detail.get_untracked() else {
            return;
        };
        let note = close_note.get_untracked().trim().to_string();
        if note.is_empty() {
            detail_fb.fail("Closure note is required.");
            return;
        }
        let pid = current.package.id;
        let body = PackageCloseInput { note };
        let token = detail_guard.bump();
        busy.set(true);
        detail_fb.clear();
        spawn_api(
            ctx,
            move |client| async move { client.close_package(pid, &body).await },
            move |res| {
                set_alive(busy, false);
                let is_active = detail_open.get_untracked()
                    && detail_guard.is_current(token)
                    && detail.get_untracked().is_some_and(|d| d.package.id == pid);
                match res {
                    Ok(updated) => {
                        reload.update(|n| *n = n.wrapping_add(1));
                        if is_active {
                            close_note.set(String::new());
                            detail.set(Some(updated));
                            detail_fb.ok("Package closed.");
                        }
                    }
                    Err(err) => {
                        if is_active {
                            detail_fb.fail(err.user_message());
                        }
                    }
                }
            },
        );
    };

    let unlink_repair = Callback::new(move |(pkg_id, repair_id): (Uuid, Uuid)| {
        let token = detail_guard.bump();
        busy.set(true);
        detail_fb.clear();
        spawn_api(
            ctx,
            move |client| async move { client.unlink_package_repair(pkg_id, repair_id).await },
            move |res| {
                set_alive(busy, false);
                let is_active = detail_open.get_untracked()
                    && detail_guard.is_current(token)
                    && detail
                        .get_untracked()
                        .is_some_and(|d| d.package.id == pkg_id);
                match res {
                    Ok(updated) => {
                        reload.update(|n| *n = n.wrapping_add(1));
                        if is_active {
                            detail.set(Some(updated));
                            detail_fb.ok("Unlinked repair from package.");
                        }
                    }
                    Err(err) => {
                        if is_active {
                            detail_fb.fail(err.user_message());
                        }
                    }
                }
            },
        );
    });

    let on_upload_photo = move |ev: leptos::ev::Event| {
        let Some(current) = detail.get_untracked() else {
            return;
        };
        let pid = current.package.id;
        let caption = opt_trimmed(&photo_caption.get_untracked());
        let token = detail_guard.bump();
        begin_file_read(
            ev,
            MAX_PHOTO_BYTES,
            "Photo must be 10 MB or smaller.",
            move |res| {
                let picked = match res {
                    Ok(f) => f,
                    Err(msg) => {
                        if !msg.is_empty() && detail_guard.is_current(token) {
                            detail_fb.fail(msg);
                        }
                        return;
                    }
                };
                if !detail_guard.is_current(token) {
                    return;
                }
                busy.set(true);
                let params = PhotoUploadParams {
                    caption,
                    filename: Some(picked.name),
                    client_id: Some(Uuid::new_v4()),
                };
                spawn_api(
                    ctx,
                    move |client| async move {
                        client
                            .upload_package_photo(pid, &params, picked.bytes)
                            .await
                    },
                    move |res| {
                        set_alive(busy, false);
                        let is_active = detail_open.get_untracked()
                            && detail_guard.is_current(token)
                            && detail.get_untracked().is_some_and(|d| d.package.id == pid);
                        match res {
                            Ok(updated) => {
                                reload.update(|n| *n = n.wrapping_add(1));
                                if is_active {
                                    photo_caption.set(String::new());
                                    detail.set(Some(updated));
                                    detail_fb.ok("Uploaded photo.");
                                }
                            }
                            Err(err) => {
                                if is_active {
                                    detail_fb.fail(err.user_message());
                                }
                            }
                        }
                    },
                );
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

    view! {
        <div data-target="packages-page" class="tc-stack-md">
            <div class="tc-page-header">
                <div>
                    <h1 class="tc-page-title">"Incoming Packages"</h1>
                    <p class="tc-page-subtitle">
                        "Register arriving parcels at the dock, inspect condition, open them, and hand off to repair intake."
                    </p>
                </div>
                <div class="tc-header-actions tc-wrap">
                    <Show when=move || can_intake.get()>
                        <A href=app_href("/intake") attr:class="tc-btn tc-btn-sm" attr:data-target="packages-intake-link">
                            "Repair intake"
                        </A>
                    </Show>
                    <Show when=move || can_write.get()>
                        <button
                            type="button"
                            class="tc-btn tc-btn-primary"
                            data-target="packages-new-btn"
                            on:click=move |_| open_form_modal.run(None)
                        >
                            "+ Register package"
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
                        <p class="tc-m-0 tc-mb-md">"Sign in to access Incoming Packages."</p>
                        <A href=app_href("/login") attr:class="tc-btn tc-btn-primary">"Go to sign in"</A>
                    </div>
                }
            >
                <Show
                    when=move || can_read.get()
                    fallback=|| view! {
                        <div class="tc-card" data-target="packages-no-permission">
                            <p class="tc-muted">"You do not have permission to view Packages."</p>
                        </div>
                    }
                >
                    <div class="tc-card">
                        <div class="tc-toolbar tc-wrap">
                            <input
                                type="search"
                                class="tc-input tc-minw-220"
                                placeholder="Search package #, tracking, sender…"
                                data-target="packages-search"
                                prop:value=move || q.get()
                                on:input=move |ev| {
                                    offset.set(0);
                                    q.set(event_target_value(&ev));
                                }
                            />
                            <select
                                class="tc-select tc-w-auto"
                                data-target="packages-status-filter"
                                prop:value=move || status_filter.get()
                                on:change=move |ev| {
                                    offset.set(0);
                                    status_filter.set(event_target_value(&ev));
                                }
                            >
                                <option value="open">"Open parcels"</option>
                                <option value="">"All statuses"</option>
                                {PACKAGE_STATUSES.iter().map(|(c, l)| view! { <option value=*c>{*l}</option> }).collect_view()}
                            </select>
                            <select
                                class="tc-select tc-w-auto"
                                data-target="packages-kind-filter"
                                prop:value=move || kind_filter.get()
                                on:change=move |ev| {
                                    offset.set(0);
                                    kind_filter.set(event_target_value(&ev));
                                }
                            >
                                <option value="">"All kinds"</option>
                                {PACKAGE_KINDS.iter().map(|(c, l)| view! { <option value=*c>{*l}</option> }).collect_view()}
                            </select>
                            <div style="min-width: 220px; flex: 1;">
                                <SearchPicker
                                    search=search_customers
                                    selected=customer_filter
                                    display=Callback::new(|c: Customer| format!("{} · {}", c.code, c.name))
                                    on_select=Callback::new(move |_| offset.set(0))
                                    placeholder="Filter by customer…"
                                    target="packages-customer-filter"
                                />
                            </div>
                        </div>

                        <FeedbackView fb prefix="packages" />

                        <Show
                            when=move || !loading.get()
                            fallback=|| view! { <p class="tc-muted">"Loading packages…"</p> }
                        >
                            <Show
                                when=move || items.with(|list| !list.is_empty())
                                fallback=|| view! { <p class="tc-muted" data-target="packages-empty">"No packages match the current filter."</p> }
                            >
                                <div class="tc-table-wrap">
                                    <table class="tc-table" data-target="packages-table">
                                        <thead>
                                            <tr>
                                                <th>"Package #"</th>
                                                <th>"Sender / Customer"</th>
                                                <th>"Carrier & Tracking"</th>
                                                <th>"Condition"</th>
                                                <th>"Kind"</th>
                                                <th>"Status"</th>
                                                <th class="tc-num">"Repairs"</th>
                                                <th>"Received"</th>
                                            </tr>
                                        </thead>
                                        <tbody>
                                            <For
                                                each=move || items.get()
                                                key=|p| p.id
                                                children=move |p| {
                                                    let pid = p.id;
                                                    let num = p.number.clone();
                                                    let st_cls = package_status_badge_class(&p.status);
                                                    let st_lbl = package_status_label(&p.status).to_string();
                                                    let cond_cls = package_condition_badge_class(&p.condition);
                                                    let sender_label = p.customer_name.clone().unwrap_or_else(|| {
                                                        if p.sender_name.is_empty() { "—".to_string() } else { p.sender_name.clone() }
                                                    });
                                                    let carrier_text = match (p.carrier.is_empty(), p.tracking_number.is_empty()) {
                                                        (false, false) => format!("{} · {}", p.carrier, p.tracking_number),
                                                        (false, true) => p.carrier,
                                                        (true, false) => p.tracking_number,
                                                        (true, true) => "—".to_string(),
                                                    };
                                                    view! {
                                                        <tr
                                                            class="tc-clickable-row"
                                                            data-target=format!("package-row-{num}")
                                                            on:click=move |_| load_detail.run(pid)
                                                        >
                                                            <td class="tc-mono">
                                                                <button
                                                                    type="button"
                                                                    class="tc-link tc-mono"
                                                                    style="font-weight: 600; background: none; border: 0; padding: 0; cursor: pointer;"
                                                                    on:click=move |ev: leptos::ev::MouseEvent| {
                                                                        ev.stop_propagation();
                                                                        load_detail.run(pid);
                                                                    }
                                                                >
                                                                    {p.number}
                                                                </button>
                                                            </td>
                                                            <td>{sender_label}</td>
                                                            <td>{carrier_text}</td>
                                                            <td><span class=cond_cls>{p.condition}</span></td>
                                                            <td>{p.kind.unwrap_or_else(|| "—".to_string())}</td>
                                                            <td><span class=st_cls>{st_lbl}</span></td>
                                                            <td class="tc-num">{p.repair_count}</td>
                                                            <td class="tc-mono">{format_timestamp(p.received_at)}</td>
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
                open=Signal::derive(move || form_open.get())
                title=Signal::derive(move || {
                    if form_edit_id.get().is_some() {
                        "Edit package".to_string()
                    } else {
                        "Register incoming package".to_string()
                    }
                })
                on_close=Callback::new(move |()| form_open.set(false))
                target="package-form-modal"
            >
                <FeedbackView fb=form_fb prefix="package-form" />
                <form class="tc-form" on:submit=submit_form>
                    <SearchPicker
                        search=search_customers
                        selected=form_customer
                        display=Callback::new(|c: Customer| format!("{} · {}", c.code, c.name))
                        label="Customer (optional if unknown at dock)"
                        placeholder="Search customer…"
                        target="pkg-form-customer"
                    />
                    <div class="tc-form-row">
                        <label class="tc-field">
                            <span>"Sender name on label"</span>
                            <input
                                class="tc-input"
                                type="text"
                                data-target="pkg-form-sender"
                                prop:value=move || form_sender.get()
                                on:input=move |ev| form_sender.set(event_target_value(&ev))
                            />
                        </label>
                        <label class="tc-field">
                            <span>"Carrier"</span>
                            <input
                                class="tc-input"
                                type="text"
                                data-target="pkg-form-carrier"
                                prop:value=move || form_carrier.get()
                                on:input=move |ev| form_carrier.set(event_target_value(&ev))
                            />
                        </label>
                        <label class="tc-field">
                            <span>"Tracking number"</span>
                            <input
                                class="tc-input"
                                type="text"
                                data-target="pkg-form-tracking"
                                prop:value=move || form_tracking.get()
                                on:input=move |ev| form_tracking.set(event_target_value(&ev))
                            />
                        </label>
                    </div>
                    <div class="tc-form-row">
                        <label class="tc-field">
                            <span>"Parcel count"</span>
                            <input
                                class="tc-input"
                                type="number"
                                min="1"
                                data-target="pkg-form-count"
                                prop:value=move || form_count.get()
                                on:input=move |ev| form_count.set(event_target_value(&ev))
                            />
                        </label>
                        <label class="tc-field">
                            <span>"Condition"</span>
                            <select
                                class="tc-select"
                                data-target="pkg-form-condition"
                                prop:value=move || form_condition.get()
                                on:change=move |ev| form_condition.set(event_target_value(&ev))
                            >
                                {PACKAGE_CONDITIONS.iter().map(|(c, l)| view! { <option value=*c>{*l}</option> }).collect_view()}
                            </select>
                        </label>
                        <label class="tc-field">
                            <span>"Customer reference / RMA"</span>
                            <input
                                class="tc-input"
                                type="text"
                                data-target="pkg-form-ref"
                                prop:value=move || form_ref.get()
                                on:input=move |ev| form_ref.set(event_target_value(&ev))
                            />
                        </label>
                    </div>
                    <label class="tc-field">
                        <span>"Condition note"</span>
                        <input
                            class="tc-input"
                            type="text"
                            data-target="pkg-form-cond-note"
                            prop:value=move || form_cond_note.get()
                            on:input=move |ev| form_cond_note.set(event_target_value(&ev))
                        />
                    </label>
                    <label class="tc-field">
                        <span>"Notes"</span>
                        <textarea
                            class="tc-input"
                            rows="2"
                            data-target="pkg-form-notes"
                            prop:value=move || form_notes.get()
                            on:input=move |ev| form_notes.set(event_target_value(&ev))
                        />
                    </label>
                    <div class="tc-form-actions">
                        <button type="button" class="tc-btn" on:click=move |_| form_open.set(false)>"Cancel"</button>
                        <button
                            type="submit"
                            class="tc-btn tc-btn-primary"
                            disabled=move || busy.get()
                            data-target="pkg-form-submit"
                        >
                            {move || if busy.get() { "Saving…" } else { "Save package" }}
                        </button>
                    </div>
                </form>
            </Modal>

            <Modal
                open=Signal::derive(move || detail_open.get())
                title=Signal::derive(move || {
                    detail
                        .get()
                        .map(|d| format!("Package {}", d.package.number))
                        .unwrap_or_else(|| "Package details".to_string())
                })
                on_close=Callback::new(move |()| detail_open.set(false))
                target="package-detail-modal"
            >
                <FeedbackView fb=detail_fb prefix="package-detail" />
                {move || detail.get().map(|d| {
                    let pkg = d.package.clone();
                    let pkg_id = pkg.id;
                    let is_registered = pkg.status == "registered";
                    let can_close = matches!(pkg.status.as_str(), "registered" | "opened");
                    let st_cls = package_status_badge_class(&pkg.status);
                    let st_lbl = package_status_label(&pkg.status).to_string();
                    let pkg_for_edit = StoredValue::new(pkg.clone());

                    view! {
                        <div class="tc-stack-md">
                            <div style="display: flex; justify-content: space-between; align-items: center; flex-wrap: wrap; gap: 8px;">
                                <div style="display: flex; gap: 8px; align-items: center;">
                                    <span class=st_cls data-target="pkg-detail-status">{st_lbl}</span>
                                    {pkg.kind.as_ref().map(|k| view! { <span class="tc-badge">{k.clone()}</span> })}
                                    <span class=package_condition_badge_class(&pkg.condition)>{pkg.condition.clone()}</span>
                                </div>
                                <Show when=move || can_write.get()>
                                    <button
                                        type="button"
                                        class="tc-btn tc-btn-sm"
                                        data-target="pkg-detail-edit"
                                        on:click=move |_| open_form_modal.run(Some(pkg_for_edit.get_value()))
                                    >
                                        "Edit"
                                    </button>
                                </Show>
                            </div>

                            <div class="tc-detail-grid">
                                <div><strong>"Customer: "</strong>{pkg.customer_name.unwrap_or_else(|| "—".to_string())}</div>
                                <div><strong>"Sender: "</strong>{if pkg.sender_name.is_empty() { "—".to_string() } else { pkg.sender_name }}</div>
                                <div><strong>"Carrier: "</strong>{if pkg.carrier.is_empty() { "—".to_string() } else { pkg.carrier }}</div>
                                <div><strong>"Tracking: "</strong><span class="tc-mono">{if pkg.tracking_number.is_empty() { "—".to_string() } else { pkg.tracking_number }}</span></div>
                                <div><strong>"Parcels: "</strong>{pkg.parcel_count}</div>
                                <div><strong>"Reference: "</strong>{if pkg.customer_reference.is_empty() { "—".to_string() } else { pkg.customer_reference }}</div>
                            </div>

                            <Show when=move || is_registered && can_open_pkg.get()>
                                <form class="tc-card tc-form" style="padding: var(--space-sm);" on:submit=submit_open_pkg>
                                    <strong>"Open parcel"</strong>
                                    <div class="tc-form-row">
                                        <label class="tc-field">
                                            <span>"Kind"</span>
                                            <select
                                                class="tc-select"
                                                data-target="pkg-open-kind"
                                                prop:value=move || open_kind.get()
                                                on:change=move |ev| open_kind.set(event_target_value(&ev))
                                            >
                                                {PACKAGE_KINDS.iter().map(|(c, l)| view! { <option value=*c>{*l}</option> }).collect_view()}
                                            </select>
                                        </label>
                                        <label class="tc-field">
                                            <span>"Note"</span>
                                            <input
                                                class="tc-input"
                                                type="text"
                                                placeholder="Optional for repair; required for other/return"
                                                data-target="pkg-open-note"
                                                prop:value=move || open_note.get()
                                                on:input=move |ev| open_note.set(event_target_value(&ev))
                                            />
                                        </label>
                                    </div>
                                    <SearchPicker
                                        search=search_customers
                                        selected=open_customer
                                        display=Callback::new(|c: Customer| format!("{} · {}", c.code, c.name))
                                        label="Assign / confirm customer (optional)"
                                        placeholder="Search customer…"
                                        target="pkg-open-customer"
                                    />
                                    <div class="tc-form-actions">
                                        <button
                                            type="submit"
                                            class="tc-btn tc-btn-primary tc-btn-sm"
                                            disabled=move || busy.get()
                                            data-target="pkg-open-submit"
                                        >
                                            "Open package"
                                        </button>
                                    </div>
                                </form>
                            </Show>

                            <Show when=move || can_close && can_write.get()>
                                <form class="tc-toolbar" on:submit=submit_close_pkg>
                                    <input
                                        class="tc-input tc-flex-1"
                                        type="text"
                                        placeholder="Closure reason (e.g. refused at dock)…"
                                        data-target="pkg-close-note"
                                        prop:value=move || close_note.get()
                                        on:input=move |ev| close_note.set(event_target_value(&ev))
                                    />
                                    <button
                                        type="submit"
                                        class="tc-btn tc-btn-sm"
                                        disabled=move || busy.get()
                                        data-target="pkg-close-submit"
                                    >
                                        "Close package"
                                    </button>
                                </form>
                            </Show>

                            <div>
                                <div style="display: flex; justify-content: space-between; align-items: center; margin-bottom: 4px;">
                                    <strong>"Linked repairs"</strong>
                                    <Show when=move || can_intake.get()>
                                        <A href=app_href("/intake") attr:class="tc-link" attr:style="font-size: 13px;">
                                            "Match / create in Intake →"
                                        </A>
                                    </Show>
                                </div>
                                {if d.repairs.is_empty() {
                                    view! { <p class="tc-muted tc-m-0">"No repairs linked yet."</p> }.into_any()
                                } else {
                                    view! {
                                        <div class="tc-stack-xs">
                                            {d.repairs.into_iter().map(|r| {
                                                let rid = r.id;
                                                view! {
                                                    <div class="tc-between">
                                                        <A href=app_href(&format!("/repairs/{rid}")) attr:class="tc-link tc-mono">
                                                            {format!("{} · {} ({})", r.number, r.product_description, r.status)}
                                                        </A>
                                                        <Show when=move || can_intake.get()>
                                                            <button
                                                                type="button"
                                                                class="tc-btn tc-btn-sm"
                                                                on:click=move |_| unlink_repair.run((pkg_id, rid))
                                                            >
                                                                "Unlink"
                                                            </button>
                                                        </Show>
                                                    </div>
                                                }
                                            }).collect_view()}
                                        </div>
                                    }.into_any()
                                }}
                            </div>

                            <div>
                                <div style="display: flex; justify-content: space-between; align-items: center; gap: 8px; flex-wrap: wrap;">
                                    <strong>"Photos"</strong>
                                    <Show when=move || can_write.get()>
                                        <div class="tc-header-actions">
                                            <input
                                                class="tc-input"
                                                type="text"
                                                placeholder="Caption"
                                                style="max-width: 150px;"
                                                prop:value=move || photo_caption.get()
                                                on:input=move |ev| photo_caption.set(event_target_value(&ev))
                                            />
                                            <label class="tc-btn tc-btn-sm" style="cursor: pointer;">
                                                "Upload"
                                                <input type="file" accept="image/*" style="display: none;" on:change=on_upload_photo />
                                            </label>
                                        </div>
                                    </Show>
                                </div>
                                {if d.photos.is_empty() {
                                    view! { <p class="tc-muted tc-m-0 tc-mt-xs">"No photos."</p> }.into_any()
                                } else {
                                    view! {
                                        <div style="display: flex; flex-direction: column; gap: 4px; margin-top: 4px;">
                                            {d.photos.into_iter().map(|ph| {
                                                let photo_id = ph.id;
                                                let fname = ph.filename.clone();
                                                let ctype: &'static str = if ph.content_type.contains("png") {
                                                    "image/png"
                                                } else {
                                                    "image/jpeg"
                                                };
                                                view! {
                                                    <div class="tc-between">
                                                        <span>{format!("{} ({})", ph.filename, format_file_size(i64::from(ph.size_bytes)))}</span>
                                                        <button
                                                            type="button"
                                                            class="tc-btn tc-btn-sm"
                                                            on:click=move |_| {
                                                                download_api_file(
                                                                    ctx,
                                                                    detail_fb,
                                                                    fname.clone(),
                                                                    ctype,
                                                                    move |client| async move { client.get_package_photo(pkg_id, photo_id).await },
                                                                );
                                                            }
                                                        >
                                                            "Download"
                                                        </button>
                                                    </div>
                                                }
                                            }).collect_view()}
                                        </div>
                                    }.into_any()
                                }}
                            </div>

                            <div>
                                <strong>"Timeline"</strong>
                                <div style="display: flex; flex-direction: column; gap: 4px; margin-top: 4px;">
                                    {d.events.into_iter().map(|ev| view! {
                                        <div class="tc-fs-13">
                                            <strong>{ev.kind}</strong>
                                            {ev.to_status.map(|s| format!(" → {s}"))}
                                            " · "
                                            <span class="tc-muted">{format!("{} · {}", ev.actor_name, format_timestamp(ev.created_at))}</span>
                                            {(!ev.note.is_empty()).then(|| format!(" — {}", ev.note))}
                                        </div>
                                    }).collect_view()}
                                </div>
                            </div>
                        </div>
                    }
                })}
            </Modal>
        </div>
    }
}
