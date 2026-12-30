//! Standalone Portal feature pages (`/portal/repairs`, `/portal/help`, `/portal/profile`),
//! inline panels (order priority request, ticket attachments), and public unauthenticated pages
//! (`/csat/:token`, `/unsubscribe`).

use leptos::ev::SubmitEvent;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::hooks::{use_params_map, use_query_map};
use tradocraft_api_client::portal::{
    ListPublicKbEntriesParams, ReaderCategory, ReaderEntry, ReaderImage, ReaderSummary,
};
use tradocraft_api_client::portal_extras::{
    AnnounceRepair, CsatInfo, CsatInput, NewPriorityRequest, PortalRepair, PortalRepairDetail,
    ProfileInput, UnsubscribeInfo,
};
use tradocraft_api_client::FileInfo;
use uuid::Uuid;

use crate::components::async_ops::{set_alive, RequestGuard};
use crate::components::chatter::format_timestamp;
use crate::components::feedback::{Feedback, FeedbackView};
use crate::components::files::{begin_file_read, save_file};
use crate::components::portal_shell::{fragment_param, portal_api_client, PortalContext};
use crate::state::AppContext;

/// `/portal/repairs` — Announce repairs, inspect repair details, and upload photos.
#[component]
pub fn PortalRepairsPage() -> impl IntoView {
    let portal = expect_context::<PortalContext>();
    let fb = Feedback::new();
    let busy = RwSignal::new(0_u32);
    let nonce = RwSignal::new(0_u64);
    let repairs = RwSignal::new(Vec::<PortalRepair>::new());
    let selected = RwSignal::new(Option::<PortalRepairDetail>::None);

    let prod = RwSignal::new(String::new());
    let serial = RwSignal::new(String::new());
    let fault = RwSignal::new(String::new());
    let cust_ref = RwSignal::new(String::new());
    let caption = RwSignal::new(String::new());

    Effect::new(move |_| {
        nonce.get();
        let Some(tok) = portal.token.get() else {
            repairs.set(Vec::new());
            selected.set(None);
            return;
        };
        let client = portal_api_client(&portal.base_url.get_untracked(), Some(&tok));
        spawn_local(async move {
            match client.list_portal_repairs().await {
                Ok(v) => {
                    set_alive(repairs, v);
                }
                Err(e) => {
                    fb.fail(e.user_message());
                }
            }
        });
    });

    let open_repair_guard = RequestGuard::new();
    let open_repair = move |id: Uuid| {
        let token = open_repair_guard.bump();
        let client = portal.client();
        spawn_local(async move {
            let res = client.get_portal_repair(id).await;
            if !open_repair_guard.is_current(token) {
                return;
            }
            match res {
                Ok(d) => {
                    set_alive(selected, Some(d));
                }
                Err(e) => {
                    fb.fail(e.user_message());
                }
            }
        });
    };

    let on_announce = move |ev: SubmitEvent| {
        ev.prevent_default();
        let fault_description = fault.get_untracked().trim().to_string();
        if fault_description.is_empty() {
            fb.fail("Fault description is required.");
            return;
        }
        let req = AnnounceRepair {
            product_description: prod.get_untracked().trim().to_string(),
            serial_number: serial.get_untracked().trim().to_string(),
            fault_description,
            customer_reference: cust_ref.get_untracked().trim().to_string(),
        };
        let client = portal.client();
        busy.update(|b| *b += 1);
        spawn_local(async move {
            let res = client.announce_portal_repair(&req).await;
            busy.try_update(|b| *b = b.saturating_sub(1));
            match res {
                Ok(d) => {
                    fb.ok(format!("Announced repair {}.", d.repair.number));
                    for s in [prod, serial, fault, cust_ref] {
                        set_alive(s, String::new());
                    }
                    set_alive(selected, Some(d));
                    nonce.try_update(|n| *n = n.wrapping_add(1));
                }
                Err(e) => {
                    fb.fail(e.user_message());
                }
            }
        });
    };

    view! {
        <div data-target="portal-repairs-page" class="tc-stack-md">
            <h1 class="tc-page-title">"Repairs"</h1>
            <FeedbackView fb prefix="portal-repairs" />
            <Show
                when=move || portal.token.with(Option::is_some)
                fallback=|| view! { <p class="tc-muted">"Sign in on the Orders & Tickets tab first to view or announce repairs."</p> }
            >
                <div class="tc-card">
                    <table class="tc-table">
                        <thead><tr><th>"Number"</th><th>"Product"</th><th>"Serial"</th><th>"Status"</th><th>"Photos"</th></tr></thead>
                        <tbody>
                            {move || repairs.get().into_iter().map(|r| {
                                let id = r.id;
                                view! {
                                    <tr>
                                        <td><button type="button" class="tc-link tc-mono"
                                            on:click=move |_| open_repair(id)>{r.number}</button></td>
                                        <td>{r.product_description}</td>
                                        <td class="tc-mono">{r.serial_number}</td>
                                        <td><span class="tc-badge">{r.status}</span></td>
                                        <td>{r.photo_count}</td>
                                    </tr>
                                }
                            }).collect_view()}
                        </tbody>
                    </table>
                </div>

                {move || selected.get().map(|det| {
                    let rid = det.repair.id;
                    view! {
                        <div class="tc-card" data-target="portal-repair-detail">
                            <h2>{format!("{} · {}", det.repair.number, det.repair.product_description)}</h2>
                            <p>{det.repair.fault_description}</p>
                            <div class="tc-form-row">
                                <label class="tc-field"><span>"Photo caption"</span>
                                    <input class="tc-input" prop:value=move || caption.get()
                                        on:input=move |ev| caption.set(event_target_value(&ev)) /></label>
                                <label class="tc-field"><span>"Upload photo"</span>
                                    <input type="file" accept="image/*" data-target="portal-repair-photo-input"
                                        on:change=move |ev| {
                                            let cap = caption.get_untracked();
                                            let client = portal.client();
                                            begin_file_read(ev, 5 * 1024 * 1024, "Photo must be <= 5 MB.", move |res| match res {
                                                Ok(picked) => {
                                                    let ctype = if picked.name.ends_with(".png") { "image/png" } else { "image/jpeg" };
                                                    busy.update(|b| *b += 1);
                                                    spawn_local(async move {
                                                        let r = client.upload_portal_repair_photo(rid, &picked.name, &cap, ctype, picked.bytes).await;
                                                        busy.try_update(|b| *b = b.saturating_sub(1));
                                                        match r {
                                                            Ok(updated) => {
                                                                if selected.try_get_untracked().flatten().map(|r| r.repair.id) == Some(rid) {
                                                                    set_alive(selected, Some(updated));
                                                                    set_alive(caption, String::new());
                                                                }
                                                                fb.ok("Photo uploaded.");
                                                            }
                                                            Err(e) => { fb.fail(e.user_message()); }
                                                        }
                                                    });
                                                }
                                                Err(e) => { fb.fail(e); }
                                            });
                                        } /></label>
                            </div>
                            <ul>
                                {det.photos.into_iter().map(|p| view! {
                                    <li>{format!("{} — {} ({})", p.filename, p.caption, format_timestamp(p.created_at))}</li>
                                }).collect_view()}
                            </ul>
                        </div>
                    }
                })}

                <div class="tc-card">
                    <h2>"Announce a repair"</h2>
                    <form class="tc-form" on:submit=on_announce>
                        <div class="tc-form-row">
                            <label class="tc-field"><span>"Product"</span>
                                <input class="tc-input" data-target="portal-repair-product" prop:value=move || prod.get()
                                    on:input=move |ev| prod.set(event_target_value(&ev)) /></label>
                            <label class="tc-field"><span>"Serial number"</span>
                                <input class="tc-input" data-target="portal-repair-serial" prop:value=move || serial.get()
                                    on:input=move |ev| serial.set(event_target_value(&ev)) /></label>
                            <label class="tc-field"><span>"Your reference"</span>
                                <input class="tc-input" prop:value=move || cust_ref.get()
                                    on:input=move |ev| cust_ref.set(event_target_value(&ev)) /></label>
                        </div>
                        <label class="tc-field"><span>"Fault description *"</span>
                            <textarea class="tc-input" data-target="portal-repair-fault" prop:value=move || fault.get()
                                on:input=move |ev| fault.set(event_target_value(&ev)) /></label>
                        <div class="tc-form-actions">
                            <button type="submit" class="tc-btn tc-btn-primary" data-target="portal-repair-submit"
                                disabled={move || busy.get() > 0}>"Announce repair"</button>
                        </div>
                    </form>
                </div>
            </Show>
        </div>
    }
}

/// `/portal/help` — Portal Knowledge Base reader & helpfulness voting.
#[component]
pub fn PortalHelpPage() -> impl IntoView {
    let portal = expect_context::<PortalContext>();
    let fb = Feedback::new();
    let search = RwSignal::new(String::new());
    let cats = RwSignal::new(Vec::<ReaderCategory>::new());
    let entries = RwSignal::new(Vec::<ReaderSummary>::new());
    let active = RwSignal::new(Option::<ReaderEntry>::None);

    let search_guard = RequestGuard::new();
    let article_guard = RequestGuard::new();

    Effect::new(move |_| {
        let q = search.get();
        let Some(tok) = portal.token.get() else {
            search_guard.bump();
            article_guard.bump();
            entries.set(Vec::new());
            active.set(None);
            return;
        };
        let token = search_guard.bump();
        let client = portal_api_client(&portal.base_url.get_untracked(), Some(&tok));
        spawn_local(async move {
            if let Ok(c) = client.list_portal_kb_categories(None).await
                && search_guard.is_current(token)
            {
                set_alive(cats, c);
            }
            let params = ListPublicKbEntriesParams {
                q: (!q.trim().is_empty()).then_some(q),
                limit: Some(50),
                ..ListPublicKbEntriesParams::default()
            };
            let res = client.list_portal_kb_entries(&params).await;
            if !search_guard.is_current(token) {
                return;
            }
            match res {
                Ok(v) => {
                    set_alive(entries, v);
                }
                Err(e) => {
                    fb.fail(e.user_message());
                }
            }
        });
    });

    view! {
        <div data-target="portal-help-page" class="tc-stack-md">
            <h1 class="tc-page-title">"Help & Knowledge Base"</h1>
            <FeedbackView fb prefix="portal-help" />
            <Show
                when=move || portal.token.with(Option::is_some)
                fallback=|| view! { <p class="tc-muted">"Sign in on the Orders & Tickets tab first to browse portal help articles."</p> }
            >
                <div class="tc-card">
                    <div class="tc-toolbar">
                        <input class="tc-input" type="search" data-target="portal-kb-search" placeholder="Search help articles…"
                            prop:value=move || search.get()
                            on:input=move |ev| search.set(event_target_value(&ev)) />
                        <span class="tc-muted">{move || format!("{} categories", cats.with(Vec::len))}</span>
                    </div>
                    <table class="tc-table">
                        <thead><tr><th>"Number"</th><th>"Title"</th><th>"Snippet"</th></tr></thead>
                        <tbody>
                            {move || entries.get().into_iter().map(|e| {
                                let id = e.id;
                                view! {
                                    <tr>
                                        <td class="tc-mono">{e.number}</td>
                                        <td><button type="button" class="tc-link"
                                            on:click=move |_| {
                                                let token = article_guard.bump();
                                                let client = portal.client();
                                                spawn_local(async move {
                                                    let res = client.get_portal_kb_entry(id, None).await;
                                                    if !article_guard.is_current(token) {
                                                        return;
                                                    }
                                                    match res {
                                                        Ok(ent) => { set_alive(active, Some(ent)); }
                                                        Err(err) => { fb.fail(err.user_message()); }
                                                    }
                                                });
                                            }>{e.title}</button></td>
                                        <td>{e.snippet}</td>
                                    </tr>
                                }
                            }).collect_view()}
                        </tbody>
                    </table>
                </div>

                {move || active.get().map(|ent| {
                    let eid = ent.id;
                    view! {
                        <article class="tc-card" data-target="portal-kb-article">
                            <h2>{ent.title}</h2>
                            {render_kb_body(&ent.body, &ent.images)}
                            {(!ent.images.is_empty()).then(|| view! {
                                <div class="tc-chip-row tc-mt-xs">
                                    {ent.images.iter().map(|img| {
                                        let fid = img.id;
                                        let fname = img.filename.clone();
                                        view! {
                                            <button type="button" class="tc-btn tc-btn-sm tc-mono"
                                                data-target=format!("portal-kb-img-{fid}")
                                                on:click=move |_| {
                                                    let client = portal.client();
                                                    let name = fname.clone();
                                                    spawn_local(async move {
                                                        match client.download_portal_kb_image(eid, fid).await {
                                                            Ok(bytes) => {
                                                                let ctype = if name.ends_with(".png") {
                                                                    "image/png"
                                                                } else if name.ends_with(".webp") {
                                                                    "image/webp"
                                                                } else {
                                                                    "image/jpeg"
                                                                };
                                                                if let Err(e) = save_file(&name, ctype, &bytes) {
                                                                    fb.fail(e);
                                                                }
                                                            }
                                                            Err(e) => { fb.fail(e.user_message()); }
                                                        }
                                                    });
                                                }>{format!("Open image: {}", img.filename)}</button>
                                        }
                                    }).collect_view()}
                                </div>
                            })}
                            <div class="tc-toolbar tc-mt-sm">
                                <span>"Was this helpful?"</span>
                                <button type="button" class="tc-btn tc-btn-sm" data-target="portal-kb-vote-yes"
                                    on:click=move |_| {
                                        let client = portal.client();
                                        spawn_local(async move {
                                            match client.vote_portal_kb_entry(eid, true).await {
                                                Ok(()) => { fb.ok("Thank you for your feedback!"); }
                                                Err(e) => { fb.fail(e.user_message()); }
                                            }
                                        });
                                    }>"Yes"</button>
                                <button type="button" class="tc-btn tc-btn-sm" data-target="portal-kb-vote-no"
                                    on:click=move |_| {
                                        let client = portal.client();
                                        spawn_local(async move {
                                            match client.vote_portal_kb_entry(eid, false).await {
                                                Ok(()) => { fb.ok("Feedback recorded."); }
                                                Err(e) => { fb.fail(e.user_message()); }
                                            }
                                        });
                                    }>"No"</button>
                            </div>
                        </article>
                    }
                })}
            </Show>
        </div>
    }
}

/// `/portal/profile` — Edit portal contact preferences (`PUT /api/v1/portal/me`).
#[component]
pub fn PortalProfilePage() -> impl IntoView {
    let portal = expect_context::<PortalContext>();
    let fb = Feedback::new();
    let busy = RwSignal::new(false);
    let addr_form = RwSignal::new("formal".to_string());
    let title = RwSignal::new(String::new());
    let language = RwSignal::new(String::new());
    let effective_lang = RwSignal::new(String::new());

    Effect::new(move |_| {
        if let Some(p) = portal.profile.get() {
            set_alive(addr_form, p.address_form);
            set_alive(title, p.title);
            set_alive(language, p.language.unwrap_or_default());
            set_alive(effective_lang, p.effective_language);
        }
    });

    let on_save = move |ev: SubmitEvent| {
        ev.prevent_default();
        let req = ProfileInput {
            address_form: addr_form.get_untracked(),
            title: title.get_untracked().trim().to_string(),
            language: {
                let l = language.get_untracked().trim().to_string();
                (!l.is_empty()).then_some(l)
            },
        };
        let req_gen = portal.session_gen.get_untracked();
        let client = portal.client();
        busy.set(true);
        spawn_local(async move {
            let res = client.update_portal_profile(&req).await;
            set_alive(busy, false);
            if portal.session_gen.try_get_untracked() != Some(req_gen) {
                return;
            }
            match res {
                Ok(p) => {
                    portal.profile.set(Some(p));
                    fb.ok("Profile updated.");
                }
                Err(e) => {
                    fb.fail(e.user_message());
                }
            }
        });
    };

    view! {
        <div data-target="portal-profile-page" class="tc-stack-md">
            <h1 class="tc-page-title">"Portal Profile"</h1>
            <FeedbackView fb prefix="portal-profile" />
            <Show
                when=move || portal.token.with(Option::is_some)
                fallback=|| view! { <p class="tc-muted">"Sign in on the Orders & Tickets tab first to edit your profile."</p> }
            >
                <div class="tc-card">
                    <form class="tc-form" on:submit=on_save>
                        <div class="tc-form-row">
                            <label class="tc-field"><span>"Address form"</span>
                                <select class="tc-select" data-target="portal-prof-form"
                                    on:change=move |ev| addr_form.set(event_target_value(&ev))>
                                    <option value="formal" selected=move || addr_form.get() == "formal">"Formal"</option>
                                    <option value="informal" selected=move || addr_form.get() == "informal">"Informal"</option>
                                </select></label>
                            <label class="tc-field"><span>"Title"</span>
                                <input class="tc-input" data-target="portal-prof-title" prop:value=move || title.get()
                                    on:input=move |ev| title.set(event_target_value(&ev)) /></label>
                            <label class="tc-field"><span>{move || {
                                let eff = effective_lang.get();
                                if eff.is_empty() { "Language (blank = inherit)".to_string() } else { format!("Language (blank = inherit: {eff})") }
                            }}</span>
                                <input class="tc-input" data-target="portal-prof-lang" placeholder="Inherit" prop:value=move || language.get()
                                    on:input=move |ev| language.set(event_target_value(&ev)) /></label>
                        </div>
                        <div class="tc-form-actions">
                            <button type="submit" class="tc-btn tc-btn-primary" data-target="portal-prof-save"
                                disabled=move || busy.get()>"Save profile"</button>
                        </div>
                    </form>
                </div>
                <div class="tc-card tc-stack-sm">
                    <p class="tc-muted">"Signed in on a device you no longer use? This signs you out on every device and browser, this one included."</p>
                    <div class="tc-form-actions">
                        <button type="button" class="tc-btn" data-target="portal-prof-signout-everywhere"
                            disabled=move || busy.get()
                            on:click=move |_| {
                                let req_gen = portal.session_gen.get_untracked();
                                let client = portal.client();
                                busy.set(true);
                                spawn_local(async move {
                                    let res = client.delete_all_portal_sessions().await;
                                    set_alive(busy, false);
                                    if portal.session_gen.try_get_untracked() != Some(req_gen) {
                                        return;
                                    }
                                    match res {
                                        Ok(()) => portal.forget_session(),
                                        Err(e) => { fb.fail(e.user_message()); }
                                    }
                                });
                            }>"Sign out everywhere"</button>
                    </div>
                </div>
            </Show>
        </div>
    }
}

/// Inline panel for portal order priority change request (`POST /api/v1/portal/orders/{id}/priority-requests`).
#[component]
pub fn PortalOrderPriorityPanel(order_id: Uuid) -> impl IntoView {
    let portal = expect_context::<PortalContext>();
    let fb = Feedback::new();
    let priority = RwSignal::new("expedite".to_string());
    let message = RwSignal::new(String::new());
    let busy = RwSignal::new(false);

    view! {
        <div class="tc-card" style="padding: var(--space-sm);" data-target="portal-order-priority-panel">
            <FeedbackView fb prefix="portal-order-prio" />
            <div class="tc-form-row">
                <select class="tc-select" data-target="portal-order-prio-select"
                    on:change=move |ev| priority.set(event_target_value(&ev))>
                    <option value="low">"Low"</option>
                    <option value="expedite" selected=true>"Expedite"</option>
                </select>
                <input class="tc-input" data-target="portal-order-prio-msg" placeholder="Reason for priority request…"
                    prop:value=move || message.get()
                    on:input=move |ev| message.set(event_target_value(&ev)) />
                <button type="button" class="tc-btn tc-btn-sm" data-target="portal-order-prio-submit"
                    disabled=move || busy.get()
                    on:click=move |_| {
                        let msg = message.get_untracked().trim().to_string();
                        if msg.is_empty() {
                            fb.fail("Please explain why priority is needed.");
                            return;
                        }
                        let client = portal.client();
                        let req = NewPriorityRequest {
                            priority: priority.get_untracked(),
                            message: msg,
                        };
                        busy.set(true);
                        spawn_local(async move {
                            let res = client.request_portal_order_priority(order_id, &req).await;
                            set_alive(busy, false);
                            match res {
                                Ok(_) => { set_alive(message, String::new()); fb.ok("Priority request submitted."); }
                                Err(e) => { fb.fail(e.user_message()); }
                            }
                        });
                    }>"Request Priority"</button>
            </div>
        </div>
    }
}

/// Inline panel for portal ticket attachments upload/download.
#[component]
pub fn PortalTicketAttachmentsPanel(
    ticket_id: Uuid,
    on_uploaded: Callback<FileInfo>,
) -> impl IntoView {
    let portal = expect_context::<PortalContext>();
    let fb = Feedback::new();
    let busy = RwSignal::new(false);
    let alive = RwSignal::new(true);
    on_cleanup(move || {
        let _ = alive.try_set(false);
    });

    view! {
        <div class="tc-stack-xs" data-target="portal-ticket-attachments">
            <FeedbackView fb prefix="portal-ticket-att" />
            <label class="tc-field">
                <span>"Attach file"</span>
                <input
                    type="file"
                    data-target="portal-ticket-att-input"
                    disabled=move || busy.get()
                    on:change=move |ev| {
                        let client = portal.client();
                        begin_file_read(ev, 10 * 1024 * 1024, "Attachment must be <= 10 MB.", move |res| match res {
                            Ok(picked) => {
                                let ctype = if picked.name.ends_with(".pdf") {
                                    "application/pdf"
                                } else if picked.name.ends_with(".png") {
                                    "image/png"
                                } else {
                                    "application/octet-stream"
                                };
                                busy.set(true);
                                spawn_local(async move {
                                    let r = client.upload_portal_ticket_attachment(ticket_id, &picked.name, ctype, picked.bytes).await;
                                    set_alive(busy, false);
                                    match r {
                                        Ok(info) => {
                                            fb.ok(format!("Uploaded '{}'.", info.filename));
                                            if alive.try_get_untracked() == Some(true) {
                                                on_uploaded.run(info);
                                            }
                                        }
                                        Err(e) => { fb.fail(e.user_message()); }
                                    }
                                });
                            }
                            Err(e) => { fb.fail(e); }
                        });
                    }
                />
            </label>
        </div>
    }
}

/// Helper to download a portal ticket attachment.
pub fn download_portal_attachment(
    portal: PortalContext,
    fb: Feedback,
    ticket_id: Uuid,
    file_id: Uuid,
    filename: String,
) {
    let client = portal.client();
    spawn_local(async move {
        match client
            .download_portal_ticket_attachment(ticket_id, file_id)
            .await
        {
            Ok(bytes) => {
                if let Err(e) = save_file(&filename, "application/octet-stream", &bytes) {
                    fb.fail(e);
                }
            }
            Err(e) => {
                fb.fail(e.user_message());
            }
        }
    });
}

/// Unauthenticated `/csat` and `/csat/:token` page.
#[component]
pub fn PublicCsatPage() -> impl IntoView {
    let app_ctx = expect_context::<AppContext>();
    let params = use_params_map();
    let fb = Feedback::new();
    let info = RwSignal::new(Option::<CsatInfo>::None);
    let comment = RwSignal::new(String::new());
    let busy = RwSignal::new(false);
    let guard = RequestGuard::new();

    let token = Memo::new(move |_| {
        params
            .with(|p| p.get("token"))
            .filter(|t| !t.trim().is_empty())
            .or_else(|| fragment_param("token"))
            .unwrap_or_default()
    });

    Effect::new(move |_| {
        let tok = token.get();
        info.set(None);
        let req_tok = guard.bump();
        if tok.is_empty() {
            return;
        }
        let base = app_ctx.draft_connection.with_untracked(|c| match c {
            crate::api::ConnectionMode::Live(s) => s.base_url.clone(),
            crate::api::ConnectionMode::MockDemo => String::new(),
        });
        let client = portal_api_client(&base, None);
        spawn_local(async move {
            let res = client.get_csat(&tok).await;
            if !guard.is_current(req_tok) {
                return;
            }
            match res {
                Ok(i) => {
                    set_alive(info, Some(i));
                }
                Err(e) => {
                    fb.fail(e.user_message());
                }
            }
        });
    });

    let submit = move |rating: &'static str| {
        let tok = token.get_untracked();
        let base = app_ctx.draft_connection.with_untracked(|c| match c {
            crate::api::ConnectionMode::Live(s) => s.base_url.clone(),
            crate::api::ConnectionMode::MockDemo => String::new(),
        });
        let client = portal_api_client(&base, None);
        let req = CsatInput {
            rating: rating.to_string(),
            comment: comment.get_untracked(),
        };
        busy.set(true);
        spawn_local(async move {
            let res = client.submit_csat(&tok, &req).await;
            set_alive(busy, false);
            match res {
                Ok(i) => {
                    if token.try_get_untracked().as_deref() == Some(tok.as_str()) {
                        set_alive(info, Some(i));
                    }
                    fb.ok("Thank you for rating our support!");
                }
                Err(e) => {
                    fb.fail(e.user_message());
                }
            }
        });
    };

    view! {
        <div class="tc-card" data-target="public-csat-page">
            <h1 class="tc-page-title">"How did we do?"</h1>
            <FeedbackView fb prefix="public-csat" />
            {move || info.get().map(|i| {
                let is_open = i.state == "open";
                view! {
                    <div class="tc-stack-sm">
                        <p>{format!("{} — Ticket {} ({})", i.company_name, i.ticket_number, i.subject)}</p>
                        <p class="tc-muted">{format!("Status: {}", i.state)}</p>
                        <Show
                            when=move || is_open
                            fallback=move || view! {
                                <p class="tc-muted" data-target="csat-closed">"This survey is no longer open for rating."</p>
                            }
                        >
                            <label class="tc-field"><span>"Optional comment"</span>
                                <textarea class="tc-input" data-target="csat-comment" prop:value=move || comment.get()
                                    on:input=move |ev| comment.set(event_target_value(&ev)) /></label>
                            <div class="tc-toolbar">
                                <button type="button" class="tc-btn tc-btn-primary" data-target="csat-good"
                                    disabled=move || busy.get()
                                    on:click=move |_| submit("good")>"Good"</button>
                                <button type="button" class="tc-btn tc-btn-danger" data-target="csat-bad"
                                    disabled=move || busy.get()
                                    on:click=move |_| submit("bad")>"Needs improvement"</button>
                            </div>
                        </Show>
                    </div>
                }
            })}
        </div>
    }
}

/// Unauthenticated `/unsubscribe` page (`?token=...` or `#token=...`).
#[component]
pub fn PublicUnsubscribePage() -> impl IntoView {
    let app_ctx = expect_context::<AppContext>();
    let query = use_query_map();
    let fb = Feedback::new();
    let info = RwSignal::new(Option::<(String, UnsubscribeInfo)>::None);
    let busy = RwSignal::new(false);
    let guard = RequestGuard::new();

    let token = Memo::new(move |_| {
        query
            .with(|q| q.get("token"))
            .filter(|t| !t.trim().is_empty())
            .or_else(|| fragment_param("token"))
            .unwrap_or_default()
    });

    Effect::new(move |_| {
        let tok = token.get();
        info.set(None);
        let req_tok = guard.bump();
        if tok.is_empty() {
            return;
        }
        let base = app_ctx.draft_connection.with_untracked(|c| match c {
            crate::api::ConnectionMode::Live(s) => s.base_url.clone(),
            crate::api::ConnectionMode::MockDemo => String::new(),
        });
        let client = portal_api_client(&base, None);
        spawn_local(async move {
            let res = client.get_mailing_unsubscribe(&tok).await;
            if !guard.is_current(req_tok) {
                return;
            }
            match res {
                Ok(i) => {
                    set_alive(info, Some((tok, i)));
                }
                Err(e) => {
                    fb.fail(e.user_message());
                }
            }
        });
    });

    view! {
        <div class="tc-card" data-target="public-unsubscribe-page">
            <h1 class="tc-page-title">"Mailing preferences"</h1>
            <FeedbackView fb prefix="public-unsub" />
            {move || info.get().map(|(loaded_tok, i)| {
                let loaded_tok_sv = StoredValue::new(loaded_tok);
                view! {
                    <div class="tc-stack-sm">
                        <p>{format!("{} — Address: {}", i.company_name, i.email)}</p>
                        <Show
                            when=move || !i.unsubscribed
                            fallback=|| view! { <p data-target="unsub-done">"You are unsubscribed from future mailings."</p> }
                        >
                            <button type="button" class="tc-btn tc-btn-primary" data-target="unsub-confirm"
                                disabled=move || busy.get()
                                on:click=move |_| {
                                    let tok = loaded_tok_sv.get_value();
                                let base = app_ctx.draft_connection.with_untracked(|c| match c {
                                    crate::api::ConnectionMode::Live(s) => s.base_url.clone(),
                                    crate::api::ConnectionMode::MockDemo => String::new(),
                                });
                                let client = portal_api_client(&base, None);
                                busy.set(true);
                                spawn_local(async move {
                                    let res = client.confirm_mailing_unsubscribe(&tok).await;
                                    set_alive(busy, false);
                                    match res {
                                        Ok(()) => {
                                            info.update(|x| {
                                                if let Some((t, v)) = x.as_mut()
                                                    && t == &tok {
                                                        v.unsubscribed = true;
                                                    }
                                            });
                                            fb.ok("You have been unsubscribed.");
                                        }
                                        Err(e) => { fb.fail(e.user_message()); }
                                    }
                                });
                            }>"Confirm unsubscribe"</button>
                    </Show>
                </div>
                }
            })}
        </div>
    }
}

/// Renders KB Markdown lines safely without raw HTML, expanding `image:<id>` references using `images`.
fn render_kb_body(body: &str, images: &[ReaderImage]) -> impl IntoView + use<> {
    let lines: Vec<String> = body.lines().map(|l| expand_image_refs(l, images)).collect();
    view! {
        <div style="display: flex; flex-direction: column; gap: 6px; font-size: 13px; line-height: 1.55;">
            {lines.into_iter().map(|line| {
                let trimmed = line.trim();
                if let Some(h) = trimmed.strip_prefix("### ") {
                    view! { <h4 style="margin: 6px 0 0;">{h.to_string()}</h4> }.into_any()
                } else if let Some(h) = trimmed.strip_prefix("## ") {
                    view! { <h3 style="margin: 8px 0 0;">{h.to_string()}</h3> }.into_any()
                } else if let Some(h) = trimmed.strip_prefix("# ") {
                    view! { <h2 style="margin: 10px 0 0;">{h.to_string()}</h2> }.into_any()
                } else if let Some(b) = trimmed.strip_prefix("- ").or_else(|| trimmed.strip_prefix("* ")) {
                    view! { <div style="padding-left: 14px;">{format!("• {b}")}</div> }.into_any()
                } else if trimmed.is_empty() {
                    view! { <div style="height: 4px;" /> }.into_any()
                } else {
                    view! { <p style="margin: 0; white-space: pre-wrap;">{line}</p> }.into_any()
                }
            }).collect_view()}
        </div>
    }
}

fn expand_image_refs(line: &str, images: &[ReaderImage]) -> String {
    let mut out = line.to_string();
    for img in images {
        let needle = format!("image:{}", img.id);
        if out.contains(&needle) {
            out = out.replace(&needle, &format!("[Image: {}]", img.filename));
        }
    }
    out
}
