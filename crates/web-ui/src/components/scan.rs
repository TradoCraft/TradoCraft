//! The field that takes scans (ADR 0125): from a scanner that types what it reads, or typed by hand.

use leptos::prelude::*;

/// The group separator of GS1 codes (FNC1 in the symbol).
const GS1_SEPARATOR: char = '\u{1d}';

/// What the last scan or change did, or why it was refused.
pub type ScanMessage = Option<Result<String, String>>;

/// Scans of one screen. The field stays usable while a scan is handled, so a fast scanner loses
/// nothing. What is scanned while no field has the focus lands here too.
#[component]
pub fn ScanField(
    /// What to scan next.
    #[prop(into)]
    label: Signal<String>,
    message: RwSignal<ScanMessage>,
    on_scan: Callback<String>,
) -> impl IntoView {
    let field = NodeRef::<leptos::html::Input>::new();
    let submit = move || {
        let Some(input) = field.get_untracked() else {
            return;
        };
        let code = input.value().trim().to_owned();
        input.set_value("");
        if !code.is_empty() {
            on_scan.run(code);
        }
    };
    focus_when_scanned(field);
    view! {
        <div class="tc-scan" data-target="scan">
            <label class="tc-phase-field">
                <span class="tc-scan-prompt">{move || label.get()}</span>
                <input node_ref=field class="tc-input" type="text" data-target="scan-field"
                    autocomplete="off" autocapitalize="off" spellcheck="false" enterkeyhint="done"
                    on:keydown=move |ev: leptos::ev::KeyboardEvent| {
                        let filled = field.get_untracked().is_some_and(|f| !f.value().is_empty());
                        match ev.key().as_str() {
                            "Enter" => {
                                ev.prevent_default();
                                submit();
                            }
                            // Some scanners end with a Tab; it would leave the field.
                            "Tab" if filled && !ev.shift_key() => {
                                ev.prevent_default();
                                submit();
                            }
                            // How a keyboard scanner types the separator.
                            "]" if ev.ctrl_key() && !ev.alt_key() => {
                                ev.prevent_default();
                                if let Some(input) = field.get_untracked() {
                                    input.set_value(&format!("{}{GS1_SEPARATOR}", input.value()));
                                }
                            }
                            _ => {}
                        }
                    } />
            </label>
            {move || message.get().map(|message| match message {
                Ok(text) => view! { <p class="tc-alert-success" role="status" data-target="scan-ok">{text}</p> }.into_any(),
                Err(text) => view! { <p class="tc-alert-error" role="alert" data-target="scan-error">{text}</p> }.into_any(),
            })}
        </div>
    }
}

/// Gives the field the focus at the first character that is typed while nothing that can be typed
/// in has it, and no dialog is open. The browser then puts that character in the field.
#[cfg(target_arch = "wasm32")]
fn focus_when_scanned(field: NodeRef<leptos::html::Input>) {
    let listener = window_event_listener(leptos::ev::keydown, move |ev| {
        let key = ev.key();
        let types = key.chars().count() == 1 && key != " " && !ev.ctrl_key();
        let separator = key == "]" && ev.ctrl_key();
        if !(types || separator) || ev.alt_key() || ev.meta_key() || ev.default_prevented() {
            return;
        }
        let document = document();
        let busy = document.active_element().is_some_and(|e| {
            e.matches("input, textarea, select, [contenteditable]")
                .unwrap_or(false)
        }) || document
            .query_selector("dialog[open]")
            .ok()
            .flatten()
            .is_some();
        if let (false, Some(field)) = (busy, field.try_get_untracked().flatten()) {
            let _ = field.focus();
            // The browser types no separator; a GS1 code can start with one.
            if separator {
                ev.prevent_default();
                field.set_value(&format!("{}{GS1_SEPARATOR}", field.value()));
            }
        }
    });
    on_cleanup(move || listener.remove());
}

#[cfg(not(target_arch = "wasm32"))]
fn focus_when_scanned(_field: NodeRef<leptos::html::Input>) {}
