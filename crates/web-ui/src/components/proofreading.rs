use crate::i18n::{tr, trs};
use leptos::ev::{KeyboardEvent, MouseEvent};
use leptos::prelude::*;
use tradocraft_api_client::helpdesk::{ProofreadingMatch, WritingSettings};

use crate::components::async_ops::{set_alive, spawn_api, RequestGuard};
use crate::state::AppContext;

fn byte_index(text: &str, utf16_offset: usize) -> Option<usize> {
    let mut offset = 0;
    for (index, character) in text.char_indices() {
        if offset == utf16_offset {
            return Some(index);
        }
        offset += character.len_utf16();
    }
    (offset == utf16_offset).then_some(text.len())
}

fn marked_ranges(text: &str, issues: &[ProofreadingMatch]) -> Vec<(usize, usize)> {
    let mut ranges: Vec<_> = issues
        .iter()
        .filter_map(|issue| {
            let start = byte_index(text, issue.offset)?;
            let end = byte_index(text, issue.offset.checked_add(issue.length)?)?;
            (start < end).then_some((start, end))
        })
        .collect();
    ranges.sort_unstable();
    let mut merged: Vec<(usize, usize)> = Vec::new();
    for (start, end) in ranges {
        if let Some(last) = merged.last_mut().filter(|last| start <= last.1) {
            last.1 = last.1.max(end);
        } else {
            merged.push((start, end));
        }
    }
    merged
}

#[cfg(target_arch = "wasm32")]
fn selection(input: NodeRef<leptos::html::Textarea>) -> Option<String> {
    let input = input.get_untracked()?;
    let text = input.value();
    let start = byte_index(&text, input.selection_start().ok()?? as usize)?;
    let end = byte_index(&text, input.selection_end().ok()?? as usize)?;
    (start < end).then(|| text[start..end].to_string())
}

#[cfg(not(target_arch = "wasm32"))]
fn selection(_: NodeRef<leptos::html::Textarea>) -> Option<String> {
    None
}

#[component]
pub fn ProofreadingEditor(
    id: &'static str,
    placeholder: &'static str,
    value: Signal<String>,
    language: Signal<String>,
    settings: RwSignal<Option<WritingSettings>>,
    on_input: Callback<String>,
) -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let input = NodeRef::<leptos::html::Textarea>::new();
    let selected = RwSignal::new(None::<String>);
    let status = RwSignal::new(String::new());
    let busy = RwSignal::new(false);
    let result = RwSignal::new(None::<(String, Vec<ProofreadingMatch>)>);
    let override_language = RwSignal::new(String::new());

    let open_tools = move || {
        if !settings
            .with_untracked(|settings| settings.as_ref().is_some_and(|s| !s.tools.is_empty()))
        {
            return false;
        }
        if let Some(text) = selection(input) {
            selected.set(Some(text));
            status.set(String::new());
            true
        } else {
            false
        }
    };

    let effective_language = Memo::new(move |_| {
        let selected = override_language.get();
        if selected.is_empty() {
            language.get()
        } else {
            selected
        }
    });
    let enabled = Memo::new(move |_| {
        let language = effective_language.get();
        settings.with(|settings| {
            settings.as_ref().is_some_and(|settings| {
                settings.proofreading
                    && settings
                        .proofreading_language
                        .as_ref()
                        .is_none_or(|supported| {
                            language
                                .split('-')
                                .next()
                                .is_some_and(|code| code.eq_ignore_ascii_case(supported))
                        })
            })
        })
    });
    let live = RwSignal::new(true);
    let focused = RwSignal::new(false);
    let composing = RwSignal::new(false);
    let scroll = RwSignal::new((0_f64, 0_f64));
    let guard = RequestGuard::new();

    let check = move |manual: bool| {
        let text = value.get_untracked();
        if !enabled.get_untracked()
            || busy.get_untracked()
            || text.trim().is_empty()
            || text.len() > 32_000
        {
            return;
        }
        let lang = effective_language.get_untracked();
        let submitted = text.clone();
        let submitted_language = lang.clone();
        let generation = guard.bump();
        busy.set(true);
        status.set(String::new());
        spawn_api(
            ctx,
            move |client| async move { client.proofread(&text, &lang).await },
            move |response| {
                if !guard.is_current(generation) || !set_alive(busy, false) {
                    return;
                }
                if value.get_untracked() != submitted
                    || effective_language.get_untracked() != submitted_language
                {
                    return;
                }
                match response {
                    Ok(response) => {
                        if manual && response.matches.is_empty() {
                            status.set(tr(
                                "proofreading.no_spelling_or_grammar_suggestions",
                                "No spelling or grammar suggestions.",
                            ));
                        }
                        result.set(Some((submitted, response.matches)));
                    }
                    Err(err) if manual => status.set(err.user_message()),
                    Err(_) => {}
                }
            },
        );
    };
    let revision = Memo::new(move |_| (value.get(), effective_language.get(), enabled.get()));
    Effect::new(move |_| {
        revision.track();
        guard.bump();
        busy.set(false);
        result.set(None);
        status.set(String::new());
    });
    #[cfg(target_arch = "wasm32")]
    Effect::new(move |_| {
        let (text, _, available) = revision.get();
        if available
            && live.get()
            && focused.get()
            && !composing.get()
            && !text.trim().is_empty()
            && text.len() <= 32_000
        {
            if let Ok(timer) =
                set_timeout_with_handle(move || check(false), std::time::Duration::from_millis(750))
            {
                on_cleanup(move || timer.clear());
            }
        }
    });

    view! {
        <div class="tc-proofreading-editor">
        <div class="tc-proofreading-mirror" aria-hidden="true">
            <div class="tc-proofreading-copy" style:transform=move || {
                let (x, y) = scroll.get();
                format!("translate({}px, {}px)", -x, -y)
            }>
                {move || result.get().and_then(|(text, issues)| {
                    if text != value.get() {
                        return None;
                    }
                    let mut previous = 0;
                    let marked = marked_ranges(&text, &issues).into_iter().map(|(start, end)| {
                        let plain = text[previous..start].to_string();
                        let underline = text[start..end].to_string();
                        previous = end;
                        view! { {plain}<span>{underline}</span> }
                    }).collect_view();
                    let remainder = text[previous..].to_string();
                    Some(view! { {marked}{remainder} })
                })}
            </div>
        </div>
        <textarea id=id data-target=id node_ref=input class="tc-input"
            spellcheck=move || enabled.get().then_some("false")
            lang=move || effective_language.get()
            on:focus=move |_| focused.set(true)
            on:blur=move |_| focused.set(false)
            on:compositionstart=move |_| composing.set(true)
            on:compositionend=move |_| composing.set(false)
            on:scroll=move |_| {
                #[cfg(target_arch = "wasm32")]
                if let Some(el) = input.get_untracked() {
                    // web-sys returns i32 scroll offsets by default but f64 under
                    // `web_sys_unstable_apis`; the conversion keeps both builds compiling.
                    #[allow(clippy::useless_conversion)]
                    let offsets = (f64::from(el.scroll_left()), f64::from(el.scroll_top()));
                    scroll.set(offsets);
                }
            }
            placeholder=placeholder prop:value=move || value.get()
            on:input=move |ev| {
                result.set(None);
                selected.set(None);
                on_input.run(event_target_value(&ev));
            }
            on:contextmenu=move |ev: MouseEvent| {
                if open_tools() { ev.prevent_default(); }
            }
            on:keydown=move |ev: KeyboardEvent| {
                if (ev.ctrl_key() || ev.meta_key()) && ev.shift_key()
                    && ev.key().eq_ignore_ascii_case("y") && open_tools()
                {
                    ev.prevent_default();
                }
            }
        />
        </div>
        <div class="tc-header-actions tc-wrap">
            <Show when=move || settings.with(|s| s.as_ref().is_some_and(|s| s.proofreading))>
                <select class="tc-select" aria-label=trs("proofreading.proofreading_language", "Proofreading language") disabled=move || busy.get()
                    on:change=move |ev| {
                        override_language.set(event_target_value(&ev));
                        result.set(None);
                    }>
                    <option value="">{trs("proofreading.editor_language", "Editor language")}</option>
                    {crate::i18n::language_options(&ctx, None).into_iter().map(|(code, label)| view! {
                        <option value=code>{label}</option>
                    }).collect_view()}
                </select>
                <button type="button" class="tc-btn tc-btn-sm"
                    disabled=move || !enabled.get() || busy.get() || value.with(|text| text.trim().is_empty())
                    on:click=move |_| check(true)>{trs("proofreading.check_spelling_and_grammar", "Check spelling and grammar")}</button>
                <label>
                    <input type="checkbox" prop:checked=move || live.get() disabled=move || !enabled.get()
                        on:change=move |ev| {
                            live.set(event_target_checked(&ev));
                            guard.bump();
                            busy.set(false);
                            result.set(None);
                        } />
                    " " {trs("proofreading.live", "Live suggestions")}
                </label>
            </Show>
            <Show when=move || settings.with(|s| s.as_ref().is_some_and(|s| !s.tools.is_empty()))>
                <button type="button" class="tc-btn tc-btn-sm"
                    title=trs("proofreading.ctrl_cmd_shift_y", "Ctrl/Cmd+Shift+Y")
                    on:mousedown=|ev| ev.prevent_default()
                    on:click=move |_| {
                        if !open_tools() {
                            status.set(tr("proofreading.select_text_to_open_it_in", "Select text to open it in a writing tool."));
                        }
                    }>{trs("proofreading.writing_tools", "Writing tools")}</button>
            </Show>
        </div>
        <Show when=move || selected.with(Option::is_some)>
            <div class="tc-card">
                <p>{trs("proofreading.copies_the_selected_text_paste_it", "Copies the selected text. Paste it yourself if you want to share it with the external site.")}</p>
                <div class="tc-header-actions tc-wrap">
                    {move || settings.get().into_iter().flat_map(|s| s.tools).map(|tool| view! {
                        <a class="tc-btn tc-btn-sm" href=tool.url target="_blank" rel="noopener noreferrer"
                            on:click=move |ev| {
                                #[cfg(target_arch = "wasm32")]
                                if let (Some(window), Some(text)) = (web_sys::window(), selected.get_untracked()) {
                                    let _ = ev;
                                    let promise = window.navigator().clipboard().write_text(&text);
                                    leptos::task::spawn_local(async move {
                                        if wasm_bindgen_futures::JsFuture::from(promise).await.is_err() {
                                            set_alive(status, tr("proofreading.could_not_copy_copy_the_selection", "Could not copy. Copy the selection manually."));
                                        }
                                    });
                                }
                                #[cfg(not(target_arch = "wasm32"))]
                                let _ = ev;
                            }>{tool.label}</a>
                    }).collect_view()}
                    <button type="button" class="tc-btn tc-btn-sm" on:click=move |_| selected.set(None)>{trs("ui.close", "Close")}</button>
                </div>
            </div>
        </Show>
        <p role="status">{move || status.get()}</p>
        {move || result.get().filter(|(_, matches)| !matches.is_empty()).map(|(original, matches)| {
            let original = StoredValue::new(original);
            view! {
                <ul class="tc-proofreading-suggestions">
                    {matches.into_iter().map(|issue| {
                        let offset = issue.offset;
                        let end_offset = offset.saturating_add(issue.length);
                        view! {
                            <li>
                                <span>{issue.message}</span>
                                {issue.replacements.into_iter().map(|replacement| {
                                    let replacement = replacement.value;
                                    let label = if replacement.is_empty() { tr("ui.remove", "Remove") } else { replacement.clone() };
                                    view! {
                                        <button type="button" class="tc-btn tc-btn-sm"
                                            on:click=move |_| {
                                                let mut text = original.get_value();
                                                if text != value.get_untracked() {
                                                    status.set(tr("proofreading.text_changed_run_the_check_again", "Text changed. Run the check again."));
                                                    result.set(None);
                                                    return;
                                                }
                                                if let (Some(start), Some(end)) = (byte_index(&text, offset), byte_index(&text, end_offset)) {
                                                    text.replace_range(start..end, &replacement);
                                                    on_input.run(text);
                                                    result.set(None);
                                                }
                                            }>{label}</button>
                                    }
                                }).collect_view()}
                            </li>
                        }
                    }).collect_view()}
                </ul>
            }
        })}
    }
}

#[cfg(test)]
mod tests {
    use super::byte_index;

    #[test]
    fn maps_utf16_offsets_without_splitting_characters() {
        let text = "é🛠a";
        assert_eq!(byte_index(text, 0), Some(0));
        assert_eq!(byte_index(text, 1), Some(2));
        assert_eq!(byte_index(text, 2), None);
        assert_eq!(byte_index(text, 3), Some(6));
        assert_eq!(byte_index(text, 4), Some(text.len()));
        assert_eq!(byte_index(text, 5), None);
    }
}
