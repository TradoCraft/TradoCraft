//! Knowledge Base deep-parity pages and editor extras:
//! - `/kb/documents`: Document Library (list, create, draft PDF upload, publish, revision PDF download)
//! - `/kb/categories`: Category management (create, update, delete)
//! - `KbEntryExtras`: Entry image upload/delete and version history + restore

use leptos::ev::SubmitEvent;
use leptos::prelude::*;
use leptos_router::components::A;
use tradocraft_api_client::kb::{KbCategory, KbCategoryName, KbEntry};
use tradocraft_api_client::kb_admin::{
    KbCategoryInput, KbDocument, KbDocumentDetail, KbDocumentInput, KbEntryVersion,
};
use uuid::Uuid;

use crate::components::async_ops::{set_alive, spawn_api, RequestGuard};
use crate::components::chatter::format_timestamp;
use crate::components::feedback::{Feedback, FeedbackView};
use crate::components::files::{begin_file_read, download_api_pdf};
use crate::components::shell::app_href;
use crate::state::AppContext;

/// `/kb/documents`
#[component]
pub fn KbDocumentsPage() -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let fb = Feedback::new();
    let busy = RwSignal::new(0_u32);
    let nonce = RwSignal::new(0_u64);
    let guard = RequestGuard::new();
    let can_share = Memo::new(move |_| {
        ctx.session.with(|session| {
            session
                .as_ref()
                .is_some_and(|s| s.me.has_permission("kb.admin"))
        })
    });

    let search = RwSignal::new(String::new());
    let docs = RwSignal::new(Vec::<KbDocument>::new());
    let selected = RwSignal::new(Option::<KbDocumentDetail>::None);

    let new_title = RwSignal::new(String::new());
    let new_kind = RwSignal::new("manual".to_string());
    let draft_lang = RwSignal::new("en".to_string());

    Effect::new(move |_| {
        nonce.get();
        let q = search.get();
        let q_opt = (!q.trim().is_empty()).then_some(q);
        let token = guard.bump();
        spawn_api(
            ctx,
            move |c| async move { c.list_kb_documents(q_opt.as_deref()).await },
            move |res| {
                if !guard.is_current(token) {
                    return;
                }
                match res {
                    Ok(v) => {
                        set_alive(docs, v);
                    }
                    Err(e) => {
                        fb.fail(e.user_message());
                    }
                }
            },
        );
    });

    let doc_guard = RequestGuard::new();
    let requested_doc_id = RwSignal::new(Option::<Uuid>::None);
    let open_doc = move |id: Uuid| {
        requested_doc_id.set(Some(id));
        let token = doc_guard.bump();
        spawn_api(
            ctx,
            move |c| async move { c.get_kb_document(id).await },
            move |res| {
                if !doc_guard.is_current(token) {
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
            },
        );
    };

    let on_create = move |ev: SubmitEvent| {
        ev.prevent_default();
        let title = new_title.get_untracked().trim().to_string();
        if title.is_empty() {
            fb.fail("Document title is required.");
            return;
        }
        let req = KbDocumentInput {
            title,
            kind: new_kind.get_untracked(),
            keywords: Vec::new(),
            product_codes: Vec::new(),
        };
        busy.update(|b| *b += 1);
        spawn_api(
            ctx,
            move |c| async move { c.create_kb_document(&req).await },
            move |res| {
                busy.try_update(|b| *b = b.saturating_sub(1));
                match res {
                    Ok(d) => {
                        fb.ok(format!("Created document '{}'.", d.title));
                        set_alive(new_title, String::new());
                        nonce.try_update(|n| *n = n.wrapping_add(1));
                        open_doc(d.id);
                    }
                    Err(e) => {
                        fb.fail(e.user_message());
                    }
                }
            },
        );
    };

    let _set_customer_sharing = move |id: Uuid, revision: i32, shareable: bool| {
        busy.update(|b| *b += 1);
        spawn_api(
            ctx,
            move |c| async move {
                c.set_kb_document_customer_sharing(id, revision, shareable)
                    .await
            },
            move |res| {
                busy.try_update(|b| *b = b.saturating_sub(1));
                match res {
                    Ok(()) => {
                        if requested_doc_id.try_get_untracked().flatten() == Some(id) {
                            open_doc(id);
                        }
                    }
                    Err(e) => {
                        fb.fail(e.user_message());
                    }
                }
            },
        );
    };

    view! {
        <div data-target="kb-documents-page" class="tc-stack-md">
            <div class="tc-page-header">
                <div>
                    <div style="margin-bottom: var(--space-xs); display: flex; gap: var(--space-xs);">
                        <A href=app_href("/kb") attr:class="tc-btn tc-btn-ghost tc-btn-sm">"← Knowledge Base"</A>
                        <A href=app_href("/kb/categories") attr:class="tc-btn tc-btn-sm">"Categories"</A>
                    </div>
                    <h1 class="tc-page-title">"Document Library"</h1>
                    <p class="tc-page-subtitle">"Multilingual PDF manuals, datasheets, and published revisions."</p>
                </div>
            </div>
            <FeedbackView fb prefix="kb-documents" />

            <div class="tc-card">
                <div class="tc-toolbar">
                    <input class="tc-input" type="search" data-target="kb-docs-search" placeholder="Search documents…"
                        prop:value=move || search.get()
                        on:input=move |ev| search.set(event_target_value(&ev)) />
                </div>
                <table class="tc-table" data-target="kb-docs-table">
                    <thead><tr><th>"Title"</th><th>"Kind"</th><th>"Product codes"</th></tr></thead>
                    <tbody>
                        {move || docs.get().into_iter().map(|d| {
                            let id = d.id;
                            view! {
                                <tr>
                                    <td><button type="button" class="tc-link" data-target=format!("kb-doc-open-{id}")
                                        on:click=move |_| open_doc(id)>{d.title}</button></td>
                                    <td>{d.kind}</td>
                                    <td class="tc-mono">{d.product_codes.join(", ")}</td>
                                </tr>
                            }
                        }).collect_view()}
                    </tbody>
                </table>
            </div>

            {move || selected.get().map(|det| {
                let doc_id = det.document.id;
                let doc_title = det.document.title.clone();
                let published_revisions = det.pdfs.iter()
                    .filter(|pdf| pdf.published)
                    .map(|pdf| (pdf.revision, pdf.customer_shareable))
                    .collect::<std::collections::BTreeMap<_, _>>();
                view! {
                    <div class="tc-card" data-target="kb-doc-detail">
                        <h2>{doc_title.clone()}</h2>
                        <div class="tc-form-row">
                            <label class="tc-field"><span>"Draft PDF language"</span>
                                <input class="tc-input" data-target="kb-doc-draft-lang" prop:value=move || draft_lang.get()
                                    on:input=move |ev| draft_lang.set(event_target_value(&ev)) /></label>
                            <label class="tc-field"><span>"Upload draft PDF"</span>
                                <input type="file" accept="application/pdf" data-target="kb-doc-draft-file"
                                    on:change=move |ev| {
                                        let lang = draft_lang.get_untracked().trim().to_string();
                                        begin_file_read(
                                            ev,
                                            10 * 1024 * 1024,
                                            "PDF must be at most 10 MB.",
                                            move |res| match res {
                                                Ok(picked) => {
                                                    let name = picked.name;
                                                    let bytes = picked.bytes;
                                                    busy.update(|b| *b += 1);
                                                    spawn_api(ctx, move |c| async move { c.upload_kb_document_draft(doc_id, &lang, &name, bytes).await }, move |r| {
                                                        busy.try_update(|b| *b = b.saturating_sub(1));
                                                        match r {
                                                            Ok(()) => {
                                                                fb.ok("Draft PDF uploaded.");
                                                                if requested_doc_id.try_get_untracked().flatten() == Some(doc_id) {
                                                                    open_doc(doc_id);
                                                                }
                                                            }
                                                            Err(e) => { fb.fail(e.user_message()); }
                                                        }
                                                    });
                                                }
                                                Err(e) => { fb.fail(e); }
                                            },
                                        );
                                    } /></label>
                            <div class="tc-form-actions tc-self-end">
                                <button type="button" class="tc-btn tc-btn-primary" data-target="kb-doc-publish"
                                    disabled={move || busy.get() > 0}
                                    on:click=move |_| {
                                        busy.update(|b| *b += 1);
                                        spawn_api(ctx, move |c| async move { c.publish_kb_document(doc_id).await }, move |res| {
                                            busy.try_update(|b| *b = b.saturating_sub(1));
                                            match res {
                                                Ok(()) => {
                                                    fb.ok("Document published.");
                                                    if requested_doc_id.try_get_untracked().flatten() == Some(doc_id) {
                                                        open_doc(doc_id);
                                                    }
                                                }
                                                Err(e) => { fb.fail(e.user_message()); }
                                            }
                                        });
                                    }>"Publish"</button>
                            </div>
                        </div>
                        {published_revisions.into_iter().rev().map(|(revision, shareable)| view! {
                            <Show when=move || can_share.get()>
                                <button type="button" class="tc-btn tc-btn-sm"
                                    disabled={move || busy.get() > 0}
                                    on:click=move |_| _set_customer_sharing(doc_id, revision, !shareable)>
                                    {if shareable {
                                        format!("Remove revision {revision} from customer replies")
                                    } else {
                                        format!("Allow revision {revision} in customer replies")
                                    }}
                                </button>
                            </Show>
                        }).collect_view()}
                        <table class="tc-table">
                            <thead><tr><th>"Language"</th><th>"Revision"</th><th>"Filename"</th><th>"Status"</th><th>"Download"</th></tr></thead>
                            <tbody>
                                {det.pdfs.into_iter().map(|p| {
                                    let lang = p.language.clone();
                                    let rev = p.revision;
                                    let fname = p.filename.clone().unwrap_or_else(|| format!("{doc_title}-{lang}-r{rev}.pdf"));
                                    view! {
                                        <tr>
                                            <td>{lang.clone()}</td>
                                            <td>{rev}</td>
                                            <td>{p.filename.unwrap_or_default()}</td>
                                            <td>{if p.published { "Published" } else { "Draft" }}</td>
                                            <td>
                                                <button type="button" class="tc-btn tc-btn-sm"
                                                    on:click=move |_| {
                                                        let lang = lang.clone();
                                                        download_api_pdf(ctx, fb, fname.clone(), move |c| async move {
                                                            c.download_kb_document_revision_pdf(doc_id, rev, &lang).await
                                                        });
                                                    }>"PDF"</button>
                                            </td>
                                        </tr>
                                    }
                                }).collect_view()}
                            </tbody>
                        </table>
                    </div>
                }
            })}

            <div class="tc-card">
                <h2>"New document"</h2>
                <form class="tc-form" on:submit=on_create>
                    <div class="tc-form-row">
                        <label class="tc-field"><span>"Title *"</span>
                            <input class="tc-input" data-target="kb-doc-new-title" prop:value=move || new_title.get()
                                on:input=move |ev| new_title.set(event_target_value(&ev)) /></label>
                        <label class="tc-field"><span>"Kind"</span>
                            <input class="tc-input" data-target="kb-doc-new-kind" prop:value=move || new_kind.get()
                                on:input=move |ev| new_kind.set(event_target_value(&ev)) /></label>
                    </div>
                    <div class="tc-form-actions">
                        <button type="submit" class="tc-btn tc-btn-primary" data-target="kb-doc-create-btn"
                            disabled={move || busy.get() > 0}>"Create document"</button>
                    </div>
                </form>
            </div>
        </div>
    }
}

/// `/kb/categories`
#[component]
pub fn KbCategoriesPage() -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let fb = Feedback::new();
    let busy = RwSignal::new(0_u32);
    let nonce = RwSignal::new(0_u64);
    let guard = RequestGuard::new();
    let cats = RwSignal::new(Vec::<KbCategory>::new());
    let new_en = RwSignal::new(String::new());
    let new_nl = RwSignal::new(String::new());

    Effect::new(move |_| {
        nonce.get();
        let token = guard.bump();
        spawn_api(
            ctx,
            move |c| async move { c.list_kb_categories().await },
            move |res| {
                if !guard.is_current(token) {
                    return;
                }
                match res {
                    Ok(v) => {
                        set_alive(cats, v);
                    }
                    Err(e) => {
                        fb.fail(e.user_message());
                    }
                }
            },
        );
    });

    let on_create = move |ev: SubmitEvent| {
        ev.prevent_default();
        let en = new_en.get_untracked().trim().to_string();
        if en.is_empty() {
            fb.fail("English category name is required.");
            return;
        }
        let mut names = vec![KbCategoryName {
            language: "en".into(),
            name: en,
        }];
        let nl = new_nl.get_untracked().trim().to_string();
        if !nl.is_empty() {
            names.push(KbCategoryName {
                language: "nl".into(),
                name: nl,
            });
        }
        let req = KbCategoryInput {
            names,
            parent_id: None,
            sort_order: 0,
            active: true,
        };
        busy.update(|b| *b += 1);
        spawn_api(
            ctx,
            move |c| async move { c.create_kb_category(&req).await },
            move |res| {
                busy.try_update(|b| *b = b.saturating_sub(1));
                match res {
                    Ok(_) => {
                        fb.ok("Category created.");
                        set_alive(new_en, String::new());
                        set_alive(new_nl, String::new());
                        nonce.try_update(|n| *n = n.wrapping_add(1));
                    }
                    Err(e) => {
                        fb.fail(e.user_message());
                    }
                }
            },
        );
    };

    view! {
        <div data-target="kb-categories-page" class="tc-stack-md">
            <div class="tc-page-header">
                <div>
                    <div class="tc-mb-xs">
                        <A href=app_href("/kb") attr:class="tc-btn tc-btn-ghost tc-btn-sm">"← Knowledge Base"</A>
                    </div>
                    <h1 class="tc-page-title">"KB Categories"</h1>
                </div>
            </div>
            <FeedbackView fb prefix="kb-categories" />

            <div class="tc-card">
                <table class="tc-table">
                    <thead><tr><th>"Names"</th><th>"Entries"</th><th>"Active"</th><th>"Actions"</th></tr></thead>
                    <tbody>
                        {move || cats.get().into_iter().map(|cat| {
                            let id = cat.id;
                            let toggle_req = KbCategoryInput {
                                names: cat.names.clone(),
                                parent_id: cat.parent_id,
                                sort_order: cat.sort_order,
                                active: !cat.active,
                            };
                            view! {
                                <tr>
                                    <td>{cat.names.iter().map(|n| format!("{}: {}", n.language, n.name)).collect::<Vec<_>>().join(" · ")}</td>
                                    <td class="tc-num">{cat.entry_count}</td>
                                    <td>{if cat.active { "Yes" } else { "No" }}</td>
                                    <td class="tc-flex-gap-xs">
                                        <button type="button" class="tc-btn tc-btn-sm"
                                            on:click=move |_| {
                                                let r = toggle_req.clone();
                                                busy.update(|b| *b += 1);
                                                spawn_api(ctx, move |c| async move { c.update_kb_category(id, &r).await }, move |res| {
                                                    busy.try_update(|b| *b = b.saturating_sub(1));
                                                    match res {
                                                        Ok(_) => { fb.ok("Category updated."); nonce.try_update(|n| *n = n.wrapping_add(1)); }
                                                        Err(e) => { fb.fail(e.user_message()); }
                                                    }
                                                });
                                            }>{if cat.active { "Deactivate" } else { "Activate" }}</button>
                                        <button type="button" class="tc-btn tc-btn-sm tc-btn-danger"
                                            on:click=move |_| {
                                                busy.update(|b| *b += 1);
                                                spawn_api(ctx, move |c| async move { c.delete_kb_category(id).await }, move |res| {
                                                    busy.try_update(|b| *b = b.saturating_sub(1));
                                                    match res {
                                                        Ok(()) => { fb.ok("Category deleted."); nonce.try_update(|n| *n = n.wrapping_add(1)); }
                                                        Err(e) => { fb.fail(e.user_message()); }
                                                    }
                                                });
                                            }>"Delete"</button>
                                    </td>
                                </tr>
                            }
                        }).collect_view()}
                    </tbody>
                </table>

                <form class="tc-form" on:submit=on_create>
                    <div class="tc-form-row">
                        <label class="tc-field"><span>"English name *"</span>
                            <input class="tc-input" data-target="kb-cat-en" prop:value=move || new_en.get()
                                on:input=move |ev| new_en.set(event_target_value(&ev)) /></label>
                        <label class="tc-field"><span>"Dutch name"</span>
                            <input class="tc-input" data-target="kb-cat-nl" prop:value=move || new_nl.get()
                                on:input=move |ev| new_nl.set(event_target_value(&ev)) /></label>
                    </div>
                    <div class="tc-form-actions">
                        <button type="submit" class="tc-btn tc-btn-primary" data-target="kb-cat-create"
                            disabled={move || busy.get() > 0}>"Add category"</button>
                    </div>
                </form>
            </div>
        </div>
    }
}

/// Entry images + version history/restore panel for the staff KB detail view.
#[component]
pub fn KbEntryExtras(active: RwSignal<Option<KbEntry>>, reload: RwSignal<u64>) -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let fb = Feedback::new();
    let busy = RwSignal::new(0_u32);
    let versions = RwSignal::new(Vec::<KbEntryVersion>::new());
    let nonce = RwSignal::new(0_u64);
    let guard = RequestGuard::new();

    Effect::new(move |_| {
        nonce.get();
        let Some(eid) = active.get().map(|e| e.id) else {
            versions.set(Vec::new());
            return;
        };
        let token = guard.bump();
        spawn_api(
            ctx,
            move |c| async move { c.list_kb_entry_versions(eid).await },
            move |res| {
                if !guard.is_current(token) {
                    return;
                }
                if let Ok(v) = res {
                    set_alive(versions, v);
                }
            },
        );
    });

    view! {
        <div class="tc-card" style="padding: var(--space-sm); display: flex; flex-direction: column; gap: var(--space-sm);" data-target="kb-entry-extras">
            <FeedbackView fb prefix="kb-entry-extras" />
            <label class="tc-field">
                <span>"Upload image to entry"</span>
                <input
                    type="file"
                    accept="image/*"
                    data-target="kb-entry-image-upload"
                    on:change=move |ev| {
                        let Some(eid) = active.get_untracked().map(|e| e.id) else {
                            return;
                        };
                        begin_file_read(
                            ev,
                            5 * 1024 * 1024,
                            "Image must be at most 5 MB.",
                            move |res| match res {
                                Ok(picked) => {
                                    let name = picked.name;
                                    let ctype = if name.ends_with(".png") {
                                        "image/png"
                                    } else if name.ends_with(".webp") {
                                        "image/webp"
                                    } else {
                                        "image/jpeg"
                                    };
                                    let bytes = picked.bytes;
                                    busy.update(|b| *b += 1);
                                    spawn_api(
                                        ctx,
                                        move |c| async move { c.upload_kb_entry_image(eid, &name, ctype, bytes).await },
                                        move |r| {
                                            busy.try_update(|b| *b = b.saturating_sub(1));
                                            match r {
                                                Ok(info) => {
                                                    fb.ok(format!("Uploaded image '{}' (id {}).", info.filename, info.id));
                                                    active.try_update(|cur| {
                                                        if let Some(entry) = cur.as_mut().filter(|e| e.id == eid) {
                                                            entry.images.push(info);
                                                        }
                                                    });
                                                }
                                                Err(e) => { fb.fail(e.user_message()); }
                                            }
                                        },
                                    );
                                }
                                Err(e) => { fb.fail(e); }
                            },
                        );
                    }
                />
            </label>

            {move || active.get().filter(|e| !e.images.is_empty()).map(|entry| {
                let eid = entry.id;
                view! {
                    <div data-target="kb-entry-images">
                        <div class="tc-label">"Images"</div>
                        <div style="display: flex; flex-wrap: wrap; gap: 6px;">
                            {entry.images.into_iter().map(|img| {
                                let fid = img.id;
                                let fname = img.filename.clone();
                                view! {
                                    <span class="tc-badge" style="display: inline-flex; align-items: center; gap: 4px;">
                                        <span>{format!("{fname} (image:{fid})")}</span>
                                        <button type="button" class="tc-btn tc-btn-sm tc-btn-danger"
                                            aria-label=format!("Remove image {fname}")
                                            data-target=format!("kb-delete-image-{fid}")
                                            disabled=move || { busy.try_get().unwrap_or(0) > 0 }
                                            on:click=move |_| {
                                                busy.update(|b| *b += 1);
                                                spawn_api(
                                                    ctx,
                                                    move |c| async move { c.delete_kb_entry_image(eid, fid).await },
                                                    move |res| {
                                                        busy.try_update(|b| *b = b.saturating_sub(1));
                                                        match res {
                                                            Ok(()) => {
                                                                fb.ok("Image removed.");
                                                                active.try_update(|cur| {
                                                                    if let Some(e) = cur.as_mut().filter(|e| e.id == eid) {
                                                                        e.images.retain(|i| i.id != fid);
                                                                    }
                                                                });
                                                            }
                                                            Err(e) => { fb.fail(e.user_message()); }
                                                        }
                                                    },
                                                );
                                            }>"×"</button>
                                    </span>
                                }
                            }).collect_view()}
                        </div>
                    </div>
                }
            })}

            <div>
                <div class="tc-label">"Version history"</div>
                <table class="tc-table">
                    <thead><tr><th>"Version"</th><th>"Edited"</th><th>"Editor"</th><th>"Actions"</th></tr></thead>
                    <tbody>
                        {move || versions.try_get().unwrap_or_default().into_iter().map(|v| {
                            let ver = v.version;
                            view! {
                                <tr>
                                    <td>{format!("v{ver}")}</td>
                                    <td>{format_timestamp(v.edited_at)}</td>
                                    <td>{v.editor_name.unwrap_or_default()}</td>
                                    <td>
                                        <button type="button" class="tc-btn tc-btn-sm"
                                            data-target=format!("kb-restore-v{ver}")
                                            disabled=move || { busy.try_get().unwrap_or(0) > 0 }
                                            on:click=move |_| {
                                                if let Some(eid) = active.get_untracked().map(|e| e.id) {
                                                    busy.update(|b| *b += 1);
                                                    spawn_api(
                                                        ctx,
                                                        move |c| async move { c.restore_kb_entry_version(eid, ver).await },
                                                        move |res| {
                                                            busy.try_update(|b| *b = b.saturating_sub(1));
                                                            match res {
                                                                Ok(e) => {
                                                                    fb.ok(format!("Restored version v{ver}."));
                                                                    nonce.try_update(|n| *n = n.wrapping_add(1));
                                                                    if active.try_get_untracked().flatten().map(|cur| cur.id) == Some(eid) {
                                                                        set_alive(active, Some(e));
                                                                    }
                                                                    reload.try_update(|n| *n = n.wrapping_add(1));
                                                                }
                                                                Err(e) => { fb.fail(e.user_message()); }
                                                            }
                                                        },
                                                    );
                                                }
                                            }>"Restore"</button>
                                    </td>
                                </tr>
                            }
                        }).collect_view()}
                    </tbody>
                </table>
            </div>
        </div>
    }
}
