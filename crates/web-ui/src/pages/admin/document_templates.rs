//! Administration, section "Document templates" (ADR 0116): see which templates the company has
//! of its own, edit the Typst source of one, store it, or return to the shipped template.
//! Mirrors `document_templates_page.dart`.

use leptos::prelude::*;
use tradocraft_api_client::{DocumentTemplate, DocumentTemplateInfo, DocumentTemplateInput};

use super::packs::day;
use super::{begin_file_read, bump, is_current, save_file, spawn_api, Feedback, FeedbackView};
use crate::components::files::save_pdf;
use crate::pages::set_alive;
use crate::state::AppContext;

/// The largest source the server takes.
const MAX_SOURCE_BYTES: usize = 256 * 1024;

/// What the document of a template is called. A name this screen does not know yet is shown
/// as it is.
pub(crate) fn template_title(name: &str) -> &str {
    match name {
        "customer_invoice" => "Customer invoice and credit note",
        "customer_statement" => "Customer statement",
        "financial_report" => "Financial report",
        "delivery_note" => "Delivery note",
        "order_confirmation" => "Order confirmation",
        "package_labels" => "Package labels",
        "packing_slip" => "Packing slip",
        "price_list" => "Price list",
        "production_order" => "Production order",
        "quotation" => "Quotation",
        "report" => "Report",
        "service_report" => "Field service report",
        "labels" => "Labels for locations, lots, serial units and products",
        other => other,
    }
}

/// Whether a source can be stored, with the sentence for the user when it cannot. The server
/// checks the same.
pub(crate) fn check_source(source: &str) -> Result<(), String> {
    if source.trim().is_empty() {
        Err("The template is empty.".to_string())
    } else if source.len() > MAX_SOURCE_BYTES {
        Err("The template is too large: it can be up to 256 KiB.".to_string())
    } else {
        Ok(())
    }
}

/// The text of a chosen file: a template is plain text in UTF-8.
pub(crate) fn file_text(bytes: &[u8]) -> Result<String, String> {
    String::from_utf8(bytes.to_vec())
        .map_err(|_| "This file is not plain text (UTF-8), so it is not a Typst template.".into())
}

/// Which template the company's documents of this kind are made with.
pub(crate) fn origin(info: &DocumentTemplateInfo) -> String {
    match (info.custom, info.updated_at) {
        (true, Some(at)) => format!("Own template, changed {}", day(at)),
        (true, None) => "Own template".to_string(),
        (false, _) => "Shipped template".to_string(),
    }
}

/// Text of a template that was changed and not stored when the section closed, so it is there
/// again when the user comes back: the sign-in it belongs to (the session epoch), the template,
/// and the text. Another sign-in starts without it.
#[derive(Clone, Debug, PartialEq)]
struct Draft {
    epoch: u64,
    name: String,
    source: String,
}

thread_local! {
    static DRAFT: std::cell::RefCell<Option<Draft>> = const { std::cell::RefCell::new(None) };
}

/// The draft kept for the sign-in `epoch`. It stays in the store until the section has an
/// opened template to replace it with, so a failed or interrupted restore loses nothing.
fn kept_draft(epoch: u64) -> Option<Draft> {
    DRAFT
        .with(|d| d.borrow().clone())
        .filter(|d| d.epoch == epoch)
}

fn keep_draft(draft: Option<Draft>) {
    DRAFT.with(|d| *d.borrow_mut() = draft);
}

#[component]
pub fn DocumentTemplatesSection() -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let fb = Feedback::new();

    let list = RwSignal::new(Option::<Vec<DocumentTemplateInfo>>::None);
    let reload = RwSignal::new(0_u64);
    let list_error = RwSignal::new(Option::<String>::None);

    // The template in the editor as the server has it, the text as the user has it, and what
    // went wrong.
    let open = RwSignal::new(Option::<DocumentTemplate>::None);
    let text = RwSignal::new(String::new());
    let error = RwSignal::new(Option::<String>::None);
    let busy = RwSignal::new(false);
    let confirm_reset = RwSignal::new(false);
    // The template asked for while the editor holds changes that are not stored.
    let pending = RwSignal::new(Option::<String>::None);

    let dirty = move || open.with(|o| o.as_ref().is_some_and(|o| text.with(|t| *t != o.source)));

    let list_seq = StoredValue::new(0_u64);
    Effect::new(move |_| {
        let _ = reload.get();
        list_error.set(None);
        let generation = bump(list_seq);
        spawn_api(
            ctx,
            |c| async move { c.list_document_templates().await },
            move |res| {
                if !is_current(list_seq, generation) {
                    return;
                }
                match res {
                    Ok(l) => {
                        set_alive(list, Some(l));
                    }
                    Err(err) => {
                        set_alive(list_error, Some(err.user_message()));
                    }
                }
            },
        );
    });

    let show = move |t: DocumentTemplate| {
        text.set(t.source.clone());
        open.set(Some(t));
    };

    let open_seq = StoredValue::new(0_u64);
    // Opens the template `name`; with `restore`, that text is put in the editor in place of the
    // stored one.
    let epoch = ctx.session_epoch.get_untracked();
    let open_with = move |name: String, restore: Option<String>| {
        // A draft kept for this template is what the user left it with.
        let restore = restore.or_else(|| {
            kept_draft(epoch)
                .filter(|d| d.name == name)
                .map(|d| d.source)
        });
        let generation = bump(open_seq);
        pending.set(None);
        confirm_reset.set(false);
        error.set(None);
        busy.set(true);
        spawn_api(
            ctx,
            move |c| async move { c.get_document_template(&name).await },
            move |res| {
                if !is_current(open_seq, generation) || !set_alive(busy, false) {
                    return;
                }
                match res {
                    Ok(t) => {
                        show(t);
                        if let Some(source) = restore {
                            text.set(source);
                        }
                    }
                    Err(err) => error.set(Some(err.user_message())),
                }
            },
        );
    };
    let open_template = move |name: String| open_with(name, None);

    // Changes not stored survive leaving the section: kept on the way out, brought back here.
    if let Some(draft) = kept_draft(epoch) {
        open_with(draft.name, Some(draft.source));
    }
    // The store follows the editor: what is not stored is kept, saved or undone text is not. With
    // no template opened (none chosen, or a restore that failed or has not arrived), whatever
    // draft is kept stays as it is.
    Effect::new(move |_| {
        let Some(o) = open.get() else {
            return;
        };
        let source = text.get();
        keep_draft((source != o.source).then_some(Draft {
            epoch,
            name: o.name,
            source,
        }));
    });

    let select = move |name: String| {
        if busy.get_untracked() {
            return;
        }
        fb.clear();
        // Changes in the editor, or kept from an earlier visit for another template, are not
        // given up without asking.
        if dirty() || kept_draft(epoch).is_some_and(|d| d.name != name) {
            pending.set(Some(name));
        } else {
            open_template(name);
        }
    };

    let on_save = move |_| {
        let Some(name) = open.with_untracked(|o| o.as_ref().map(|o| o.name.clone())) else {
            return;
        };
        let source = text.get_untracked();
        if let Err(msg) = check_source(&source) {
            error.set(Some(msg));
            return;
        }
        pending.set(None);
        fb.clear();
        error.set(None);
        busy.set(true);
        spawn_api(
            ctx,
            move |c| async move {
                c.put_document_template(&name, &DocumentTemplateInput { source })
                    .await
            },
            move |res| {
                if !set_alive(busy, false) {
                    return;
                }
                match res {
                    Ok(t) => {
                        fb.ok(format!(
                            "Saved. The next {} is made with this template: make one to check it.",
                            template_title(&t.name).to_lowercase()
                        ));
                        show(t);
                        reload.update(|n| *n += 1);
                    }
                    Err(err) => error.set(Some(err.user_message())),
                }
            },
        );
    };

    let on_reset = move |_| {
        let Some(name) = open.with_untracked(|o| o.as_ref().map(|o| o.name.clone())) else {
            return;
        };
        confirm_reset.set(false);
        pending.set(None);
        fb.clear();
        error.set(None);
        busy.set(true);
        spawn_api(
            ctx,
            {
                let name = name.clone();
                move |c| async move { c.delete_document_template(&name).await }
            },
            move |res| {
                if !set_alive(busy, false) {
                    return;
                }
                match res {
                    Ok(()) => {
                        fb.ok("The shipped template is in use again.");
                        reload.update(|n| *n += 1);
                        open_template(name);
                    }
                    Err(err) => error.set(Some(err.user_message())),
                }
            },
        );
    };

    // A PDF of the sample document with the text as it stands; nothing is stored.
    let on_preview = move |_| {
        let Some(name) = open.with_untracked(|o| o.as_ref().map(|o| o.name.clone())) else {
            return;
        };
        let source = text.get_untracked();
        if let Err(msg) = check_source(&source) {
            error.set(Some(msg));
            return;
        }
        pending.set(None);
        fb.clear();
        error.set(None);
        busy.set(true);
        let filename = format!("{name}-preview.pdf");
        spawn_api(
            ctx,
            move |c| async move {
                c.preview_document_template(&name, &DocumentTemplateInput { source }, None)
                    .await
            },
            move |res| {
                if !set_alive(busy, false) {
                    return;
                }
                match res
                    .map_err(|e| e.user_message())
                    .and_then(|bytes| save_pdf(&filename, &bytes))
                {
                    Ok(()) => {
                        fb.ok("Preview saved: a PDF made with sample data. Nothing was stored.");
                    }
                    Err(msg) => error.set(Some(msg)),
                }
            },
        );
    };

    let on_file = move |ev: leptos::ev::Event| {
        // The editor is locked from the choice on, so nothing typed or saved meanwhile is
        // overwritten when the file arrives.
        pending.set(None);
        fb.clear();
        error.set(None);
        busy.set(true);
        begin_file_read(
            ev,
            MAX_SOURCE_BYTES,
            "The file is too large: a template can be up to 256 KiB.",
            move |res| {
                if !set_alive(busy, false) {
                    return;
                }
                match res.and_then(|p| file_text(&p.bytes)) {
                    Ok(source) => text.set(source),
                    Err(msg) if !msg.is_empty() => error.set(Some(msg)),
                    Err(_) => {}
                }
            },
        );
    };

    let on_download = move |_| {
        let Some(name) = open.with_untracked(|o| o.as_ref().map(|o| o.name.clone())) else {
            return;
        };
        let filename = format!("{name}.typ");
        match save_file(&filename, "text/plain", text.get_untracked().as_bytes()) {
            Ok(()) => {
                fb.ok(format!("Saved as {filename}"));
            }
            Err(msg) => error.set(Some(msg)),
        }
    };

    let open_name = move || open.with(|o| o.as_ref().map(|o| o.name.clone()));
    let open_custom = move || open.with(|o| o.as_ref().is_some_and(|o| o.custom));

    view! {
        <section data-target="admin-templates" aria-labelledby="admin-templates-title">
            <div class="tc-page-header tc-mb-sm">
                <h2 id="admin-templates-title" class="tc-page-title tc-fs-18">"Document templates"</h2>
            </div>
            <p class="tc-label tc-mb-md">
                "Documents are laid out by templates in the Typst language. This company can have its own template \
                 for each document; the others are made with the template that comes with TradoCraft. A template \
                 is not checked when you save it. Preview makes a PDF of what is in the editor with sample data, \
                 before anything is saved. A real document can hold data the sample lacks, so make one after \
                 saving too. If it fails, correct the template or return to the shipped one."
            </p>
            <FeedbackView fb prefix="admin-templates" />

            {move || list_error.get().map(|msg| view! {
                <div class="tc-alert-error tc-mb-md" role="alert" data-target="admin-templates-list-error">
                    {msg}
                    " "
                    <button type="button" class="tc-btn tc-btn-sm" on:click=move |_| reload.update(|n| *n += 1)>"Retry"</button>
                </div>
            })}
            <Show
                when=move || list.with(Option::is_some)
                fallback=move || view! {
                    <Show when=move || list_error.with(Option::is_none)>
                        <p class="tc-label">"Loading templates..."</p>
                    </Show>
                }
            >
                <div class="tc-table-wrap tc-mb-md">
                    <table class="tc-table" data-target="admin-templates-list">
                        <thead>
                            <tr>
                                <th scope="col">"Document"</th>
                                <th scope="col">"In use"</th>
                                <th scope="col">"Action"</th>
                            </tr>
                        </thead>
                        <tbody>
                            <For
                                each=move || list.get().unwrap_or_default()
                                key=|i| format!("{i:?}")
                                children=move |i| {
                                    let name = i.name.clone();
                                    let current = {
                                        let name = name.clone();
                                        move || open_name().as_deref() == Some(name.as_str())
                                    };
                                    view! {
                                        <tr data-target=format!("admin-templates-row-{}", i.name)
                                            data-custom=i.custom.to_string()
                                            aria-current=move || current().then_some("true")>
                                            <th scope="row">{template_title(&i.name).to_string()}</th>
                                            <td>{origin(&i)}</td>
                                            <td>
                                                <button type="button" class="tc-btn tc-btn-sm"
                                                    data-target=format!("admin-templates-open-{}", i.name)
                                                    disabled=move || busy.get()
                                                    aria-label=format!("Edit the template of {}", template_title(&i.name))
                                                    on:click=move |_| select(name.clone())>
                                                    "Edit"
                                                </button>
                                            </td>
                                        </tr>
                                    }
                                }
                            />
                        </tbody>
                    </table>
                </div>
            </Show>

            {move || pending.get().map(|name| {
                let title = template_title(&name).to_string();
                view! {
                    <div class="tc-toolbar tc-mb-md" role="alert" data-target="admin-templates-discard-row">
                        <span>{format!("Your changes are not saved. Discard them and open {title}?")}</span>
                        <button type="button" class="tc-btn tc-btn-primary tc-btn-sm" data-target="admin-templates-discard"
                            disabled=move || busy.get()
                            on:click=move |_| {
                                keep_draft(None);
                                open_template(name.clone());
                            }>
                            "Discard changes"
                        </button>
                        <button type="button" class="tc-btn tc-btn-sm" on:click=move |_| pending.set(None)>"Keep editing"</button>
                    </div>
                }
            })}

            <Show when=move || busy.get()>
                <p role="status" data-target="admin-templates-busy">"Working..."</p>
            </Show>
            {move || error.get().map(|msg| view! {
                <div class="tc-alert-error tc-mb-md" role="alert" data-target="admin-templates-error"
                    style="white-space: pre-wrap;">{msg}</div>
            })}

            <Show when=move || open.with(Option::is_some)>
                <div class="tc-card" data-target="admin-templates-editor">
                    <h3 id="admin-templates-editor-title" class="tc-mt-0">
                        {move || open_name().map(|n| template_title(&n).to_string()).unwrap_or_default()}
                    </h3>
                    <p class="tc-label" data-target="admin-templates-origin">
                        {move || match (open_custom(), dirty()) {
                            (true, false) => "This is the company's own template.",
                            (true, true) => "The company's own template, with changes that are not saved.",
                            (false, false) => "This is the shipped template. Change it and save to give the company its own.",
                            (false, true) => "The shipped template, with changes that are not saved.",
                        }}
                    </p>
                    <div class="tc-field">
                        <label class="tc-label" for="admin-templates-source">"Typst source"</label>
                        <textarea id="admin-templates-source" data-target="admin-templates-source" class="tc-input"
                            rows="24" spellcheck="false" autocapitalize="off" wrap="off"
                            style="font-family: monospace; tab-size: 2; resize: vertical;"
                            disabled=move || busy.get()
                            prop:value=move || text.get()
                            on:input=move |ev| {
                                error.set(None);
                                text.set(event_target_value(&ev));
                            }></textarea>
                    </div>
                    <div class="tc-field">
                        <label class="tc-label" for="admin-templates-file">"Or take the source from a file (.typ)"</label>
                        <input id="admin-templates-file" data-target="admin-templates-file" type="file" class="tc-input"
                            accept=".typ,text/plain"
                            disabled=move || busy.get()
                            on:change=on_file />
                    </div>
                    <div class="tc-toolbar tc-mt-sm">
                        <button type="button" class="tc-btn tc-btn-primary" data-target="admin-templates-save"
                            disabled=move || busy.get() || !dirty()
                            on:click=on_save>
                            "Save as the company's template"
                        </button>
                        <button type="button" class="tc-btn" data-target="admin-templates-preview"
                            disabled=move || busy.get()
                            on:click=on_preview>
                            "Preview"
                        </button>
                        <button type="button" class="tc-btn" data-target="admin-templates-download"
                            disabled=move || busy.get()
                            on:click=on_download>
                            "Download"
                        </button>
                        <Show when=move || dirty()>
                            <button type="button" class="tc-btn" data-target="admin-templates-revert"
                                disabled=move || busy.get()
                                on:click=move |_| {
                                    error.set(None);
                                    if let Some(source) = open.with_untracked(|o| o.as_ref().map(|o| o.source.clone())) {
                                        text.set(source);
                                    }
                                }>
                                "Undo changes"
                            </button>
                        </Show>
                        <Show when=open_custom>
                            <button type="button" class="tc-btn" data-target="admin-templates-reset"
                                disabled=move || busy.get()
                                on:click=move |_| confirm_reset.set(true)>
                                "Use the shipped template again"
                            </button>
                        </Show>
                    </div>
                    <Show when=move || confirm_reset.get()>
                        <div class="tc-toolbar tc-mt-sm" role="alert" data-target="admin-templates-reset-confirm-row">
                            <span>"The company's own template is removed and cannot be brought back from here. If you may need it \
                                   again, download it first. Download takes the text in the editor: to keep the saved \
                                   template, undo your changes before downloading, which discards them."</span>
                            <button type="button" class="tc-btn tc-btn-primary tc-btn-sm" data-target="admin-templates-reset-confirm"
                                disabled=move || busy.get()
                                on:click=on_reset>
                                "Remove own template"
                            </button>
                            <button type="button" class="tc-btn tc-btn-sm" on:click=move |_| confirm_reset.set(false)>"Cancel"</button>
                        </div>
                    </Show>
                </div>
            </Show>
        </section>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    #[test]
    fn a_kept_draft_stays_until_replaced_and_only_for_its_sign_in() {
        let draft = Draft {
            epoch: 3,
            name: "quotation".into(),
            source: "// changed".into(),
        };
        keep_draft(Some(draft.clone()));
        assert_eq!(kept_draft(3), Some(draft.clone()));
        assert_eq!(
            kept_draft(3),
            Some(draft),
            "a restore that fails can try again"
        );
        assert_eq!(kept_draft(4), None, "another sign-in");
        keep_draft(None);
        assert_eq!(kept_draft(3), None, "saved or undone");
    }

    #[test]
    fn a_template_is_called_after_its_document() {
        assert_eq!(template_title("quotation"), "Quotation");
        assert_eq!(template_title("service_report"), "Field service report");
        assert_eq!(template_title("something_new"), "something_new");
    }

    #[test]
    fn an_empty_or_oversized_source_is_not_sent() {
        assert!(check_source("#set page(paper: \"a4\")").is_ok());
        assert_eq!(check_source(" \n").unwrap_err(), "The template is empty.");
        assert!(check_source(&"a".repeat(MAX_SOURCE_BYTES)).is_ok());
        assert!(check_source(&"a".repeat(MAX_SOURCE_BYTES + 1))
            .unwrap_err()
            .contains("256 KiB"));
    }

    #[test]
    fn only_plain_text_becomes_a_source() {
        assert_eq!(
            file_text("#let d = 1 // é".as_bytes()).unwrap(),
            "#let d = 1 // é"
        );
        assert!(file_text(&[0xff, 0xfe, 0x00])
            .unwrap_err()
            .contains("plain text"));
    }

    #[test]
    fn the_list_says_whose_template_is_in_use() {
        let mut info = DocumentTemplateInfo {
            name: "quotation".into(),
            custom: false,
            updated_at: None,
            updated_by: None,
        };
        assert_eq!(origin(&info), "Shipped template");
        info.custom = true;
        info.updated_at = Some(chrono::Utc.with_ymd_and_hms(2027, 3, 9, 10, 0, 0).unwrap());
        assert_eq!(origin(&info), "Own template, changed 09/03/2027");
    }
}
