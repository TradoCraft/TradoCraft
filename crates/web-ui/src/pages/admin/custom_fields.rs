//! Administration, section "Additional fields" (ADR 0118): the integrator-defined custom fields of
//! customers, contacts, suppliers and products. List per entity, create, edit, deactivate and
//! delete; the server refuses to delete a field that is in use (409) and says to deactivate it.
//! Key, type and entity are fixed once a field exists, as the server only allows changing them
//! while no record has a value.

use std::collections::BTreeMap;

use leptos::ev::SubmitEvent;
use leptos::prelude::*;
use tradocraft_api_client::custom_fields::{
    ChoiceOption, CustomFieldDefinition, CustomFieldDefinitionInput, CustomFieldEntity,
    CustomFieldKind,
};
use uuid::Uuid;

use super::attributes::valid_key;
use super::{bump, is_current, spawn_api, Feedback, FeedbackView};
use crate::components::custom_fields_section::{field_label, kind_label, ui_language};
use crate::i18n::{language_name, language_options, tr, tr_in, I18n};
use crate::pages::set_alive;
use crate::state::AppContext;

/// Most options of a choice the server accepts.
const MAX_OPTIONS: usize = 200;

pub(crate) fn entity_label(e: CustomFieldEntity) -> String {
    match e {
        CustomFieldEntity::Customer => tr("custom_fields.entity.customer", "Customers"),
        CustomFieldEntity::Contact => tr("custom_fields.entity.contact", "Contacts"),
        CustomFieldEntity::Supplier => tr("custom_fields.entity.supplier", "Suppliers"),
        CustomFieldEntity::Product => tr("custom_fields.entity.product", "Products"),
    }
}

/// One option row: the stored value and a label per language.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct OptionDraft {
    pub value: String,
    pub labels: BTreeMap<String, String>,
}

/// The form of a definition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct FieldDraft {
    pub key: String,
    pub kind: CustomFieldKind,
    pub labels: BTreeMap<String, String>,
    pub options: Vec<OptionDraft>,
    pub sort: String,
    pub active: bool,
}

impl Default for FieldDraft {
    fn default() -> Self {
        Self {
            key: String::new(),
            kind: CustomFieldKind::Text,
            labels: BTreeMap::new(),
            options: Vec::new(),
            sort: "0".into(),
            active: true,
        }
    }
}

/// Keeps the labels that say something, trimmed.
fn clean_labels(labels: &BTreeMap<String, String>) -> BTreeMap<String, String> {
    labels
        .iter()
        .map(|(k, v)| (k.clone(), v.trim().to_string()))
        .filter(|(_, v)| !v.is_empty())
        .collect()
}

impl FieldDraft {
    pub(crate) fn from_definition(d: &CustomFieldDefinition) -> Self {
        Self {
            key: d.key.clone(),
            kind: d.kind,
            labels: d.labels.clone(),
            options: d
                .options
                .iter()
                .map(|o| OptionDraft {
                    value: o.value.clone(),
                    labels: o.labels.clone(),
                })
                .collect(),
            sort: d.sort_order.to_string(),
            active: d.active,
        }
    }

    /// Mirrors the server rules and builds the request; the server stays the authority.
    pub(crate) fn to_input(
        &self,
        entity: CustomFieldEntity,
    ) -> Result<CustomFieldDefinitionInput, String> {
        let key = self.key.trim();
        if !valid_key(key) {
            return Err(tr(
                "custom_fields.err.key",
                "The key must be lowercase letters, digits and underscores, start with a letter and have at most 64 characters.",
            ));
        }
        let labels = clean_labels(&self.labels);
        if labels.is_empty() {
            return Err(tr(
                "custom_fields.err.label",
                "Give the field a label in at least one language.",
            ));
        }
        let sort_order = self.sort.trim().parse::<i32>().map_err(|_| {
            tr(
                "custom_fields.err.sort",
                "Sort order must be a whole number.",
            )
        })?;
        let options = if self.kind == CustomFieldKind::Choice {
            if self.options.is_empty() || self.options.len() > MAX_OPTIONS {
                return Err(tr(
                    "custom_fields.err.options",
                    "A choice needs between 1 and 200 options.",
                ));
            }
            let mut seen = Vec::new();
            let mut out = Vec::new();
            for o in &self.options {
                let value = o.value.trim();
                if value.is_empty() {
                    return Err(tr(
                        "custom_fields.err.option_value",
                        "Every option needs a value.",
                    ));
                }
                if seen.contains(&value) {
                    return Err(tr(
                        "custom_fields.err.option_unique",
                        "Option values must be unique.",
                    ));
                }
                seen.push(value);
                out.push(ChoiceOption {
                    value: value.to_string(),
                    labels: clean_labels(&o.labels),
                });
            }
            out
        } else {
            Vec::new()
        };
        Ok(CustomFieldDefinitionInput {
            entity,
            key: key.to_string(),
            labels,
            kind: self.kind,
            options,
            sort_order,
            active: self.active,
        })
    }
}

/// `key · Number · inactive` under the label in the list.
pub(crate) fn definition_subtitle(d: &CustomFieldDefinition) -> String {
    let mut parts = vec![d.key.clone(), kind_label(d.kind)];
    if !d.active {
        parts.push(tr("custom_fields.inactive", "inactive"));
    }
    parts.join(" \u{b7} ")
}

/// The language codes the label inputs offer: the company's content languages, then any language
/// a stored label has that the company no longer lists (so it can be seen and removed).
pub(crate) fn label_languages(company: &[String], draft: &FieldDraft) -> Vec<String> {
    let mut codes: Vec<String> = company.to_vec();
    let extra = draft
        .labels
        .keys()
        .chain(draft.options.iter().flat_map(|o| o.labels.keys()));
    for c in extra {
        if !codes.contains(c) {
            codes.push(c.clone());
        }
    }
    codes
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Editor {
    New,
    Edit(Uuid),
}

#[component]
pub fn CustomFieldsAdminSection() -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    // For texts set from a response handler, which has no context of its own.
    let i18n = use_context::<I18n>();
    let fb = Feedback::new();
    let entity = RwSignal::new(CustomFieldEntity::Customer);
    let defs = RwSignal::new(Option::<Vec<CustomFieldDefinition>>::None);
    let reload = RwSignal::new(0_u64);
    let load_error = RwSignal::new(Option::<String>::None);
    let editor = RwSignal::new(Option::<Editor>::None);
    let editor_gen = RwSignal::new(0_u64);
    let draft = RwSignal::new(FieldDraft::default());
    let editor_error = RwSignal::new(Option::<String>::None);
    let saving = RwSignal::new(false);
    let confirm_delete = RwSignal::new(Option::<Uuid>::None);
    // The company's content languages, once; the label inputs follow them.
    let company_langs: Vec<String> = language_options(&ctx, None)
        .into_iter()
        .map(|(c, _)| c)
        .collect();
    let company_langs = StoredValue::new(company_langs);
    // Memos, so typing in one input does not rebuild the inputs around it and lose the focus.
    let langs = Memo::new(move |_| draft.with(|d| label_languages(&company_langs.get_value(), d)));
    let option_count = Memo::new(move |_| draft.with(|d| d.options.len()));

    // Only the newest list request may fill the list.
    let list_seq = StoredValue::new(0_u64);
    Effect::new(move |_| {
        let _ = reload.get();
        let e = entity.get();
        load_error.set(None);
        let generation = bump(list_seq);
        spawn_api(
            ctx,
            move |c| async move { c.list_custom_field_definitions(Some(e)).await },
            move |res| {
                if !is_current(list_seq, generation) {
                    return;
                }
                match res {
                    Ok(list) => {
                        set_alive(defs, Some(list));
                    }
                    Err(err) => {
                        set_alive(load_error, Some(err.user_message()));
                    }
                }
            },
        );
    });

    let open = move |target: Editor, d: FieldDraft| {
        draft.set(d);
        editor_error.set(None);
        editor_gen.update(|g| *g = g.wrapping_add(1));
        editor.set(Some(target));
    };
    let editing = Memo::new(move |_| matches!(editor.get(), Some(Editor::Edit(_))));

    let on_save = move |ev: SubmitEvent| {
        ev.prevent_default();
        let Some(target) = editor.get_untracked() else {
            return;
        };
        let e = entity.get_untracked();
        let input = match draft.with_untracked(|d| d.to_input(e)) {
            Ok(i) => i,
            Err(msg) => {
                editor_error.set(Some(msg));
                return;
            }
        };
        saving.set(true);
        let generation = editor_gen.get_untracked();
        spawn_api(
            ctx,
            move |c| async move {
                match target {
                    Editor::New => c.create_custom_field_definition(&input).await,
                    Editor::Edit(id) => c.update_custom_field_definition(id, &input).await,
                }
            },
            move |res| {
                if !set_alive(saving, false) {
                    return;
                }
                let still_open = editor_gen.get_untracked() == generation;
                match res {
                    Ok(_) => {
                        if still_open {
                            editor.set(None);
                        }
                        fb.ok(tr_in(i18n, "custom_fields.admin.saved", "Saved"));
                        reload.update(|n| *n += 1);
                    }
                    Err(err) => {
                        if still_open {
                            editor_error.set(Some(err.user_message()));
                        } else {
                            fb.fail(err.user_message());
                        }
                    }
                }
            },
        );
    };

    let on_delete = move |id: Uuid| {
        confirm_delete.set(None);
        spawn_api(
            ctx,
            move |c| async move { c.delete_custom_field_definition(id).await },
            move |res| match res {
                Ok(()) => {
                    if fb.ok(tr_in(i18n, "custom_fields.admin.deleted", "Field deleted.")) {
                        reload.update(|n| *n += 1);
                    }
                }
                // A 409 (in use) is the server's message: "... deactivate it instead".
                Err(err) => {
                    fb.fail(err.user_message());
                }
            },
        );
    };

    view! {
        <section data-target="admin-custom-fields" aria-labelledby="admin-custom-fields-title">
            <div class="tc-page-header tc-mb-sm">
                <h2 id="admin-custom-fields-title" class="tc-page-title tc-fs-18">
                    {move || tr("custom_fields.admin.title", "Additional fields")}
                </h2>
                <button type="button" data-target="admin-cf-new" class="tc-btn tc-btn-primary"
                    on:click=move |_| open(Editor::New, FieldDraft::default())>
                    {move || tr("custom_fields.admin.new", "New field")}
                </button>
            </div>
            <p class="tc-label tc-mb-sm">
                {move || tr(
                    "custom_fields.admin.help",
                    "Fields that belong to your company only. They show in an Additional fields section on the record and can be imported as cf_<key>.",
                )}
            </p>
            <div class="tc-field tc-mb-sm" style="max-width: 280px;">
                <label class="tc-label" for="admin-cf-entity">{move || tr("custom_fields.admin.entity", "Fields of")}</label>
                <select id="admin-cf-entity" data-target="admin-cf-entity" class="tc-select"
                    on:change=move |ev| {
                        let v = event_target_value(&ev);
                        if let Some(e) = CustomFieldEntity::ALL.into_iter().find(|e| e.as_str() == v) {
                            editor.set(None);
                            confirm_delete.set(None);
                            defs.set(None);
                            entity.set(e);
                        }
                    }>
                    {CustomFieldEntity::ALL.into_iter().map(|e| view! {
                        <option value=e.as_str() selected=move || entity.get() == e>{move || entity_label(e)}</option>
                    }).collect_view()}
                </select>
            </div>
            <FeedbackView fb prefix="admin-custom-fields" />

            <Show when=move || editor.with(Option::is_some)>
                <form class="tc-card tc-mb-md" data-target="admin-cf-editor" on:submit=on_save aria-labelledby="admin-cf-editor-title">
                    <h3 id="admin-cf-editor-title" class="tc-mt-0">
                        {move || if editing.get() {
                            tr("custom_fields.admin.edit", "Edit field")
                        } else {
                            tr("custom_fields.admin.new", "New field")
                        }}
                    </h3>
                    // Disabled while saving, so no edit is made after the request was sent and then lost.
                    <fieldset style="border: none; padding: 0; margin: 0; min-width: 0;" disabled=move || saving.get()>
                        <div class="tc-form-grid">
                            <div class="tc-field">
                                <label class="tc-label" for="admin-cf-key">{move || tr("custom_fields.admin.key", "Key")}</label>
                                <input id="admin-cf-key" data-target="admin-cf-key" class="tc-input" type="text"
                                    aria-describedby="admin-cf-key-help"
                                    disabled=move || editing.get()
                                    prop:value=move || draft.with(|d| d.key.clone())
                                    on:input=move |ev| draft.update(|d| d.key = event_target_value(&ev)) />
                                <span id="admin-cf-key-help" class="tc-label">
                                    {move || tr("custom_fields.admin.key_help", "Used in the API, in import files and in exports, for example service_region. It cannot be changed later.")}
                                </span>
                            </div>
                            <div class="tc-field">
                                <label class="tc-label" for="admin-cf-kind">{move || tr("custom_fields.admin.kind", "Type")}</label>
                                <select id="admin-cf-kind" data-target="admin-cf-kind" class="tc-select"
                                    disabled=move || editing.get()
                                    on:change=move |ev| {
                                        let v = event_target_value(&ev);
                                        if let Some(k) = CustomFieldKind::ALL.into_iter().find(|k| k.as_str() == v) {
                                            draft.update(|d| d.kind = k);
                                        }
                                    }>
                                    {CustomFieldKind::ALL.into_iter().map(|k| view! {
                                        <option value=k.as_str() selected=move || draft.with(|d| d.kind == k)>{move || kind_label(k)}</option>
                                    }).collect_view()}
                                </select>
                            </div>
                            <div class="tc-field">
                                <label class="tc-label" for="admin-cf-sort">{move || tr("custom_fields.admin.sort", "Sort order")}</label>
                                <input id="admin-cf-sort" data-target="admin-cf-sort" class="tc-input" type="text" inputmode="numeric"
                                    prop:value=move || draft.with(|d| d.sort.clone())
                                    on:input=move |ev| draft.update(|d| d.sort = event_target_value(&ev)) />
                            </div>
                        </div>
                        <fieldset style="border: none; padding: 0; margin: var(--space-md) 0 0;" data-target="admin-cf-labels">
                            <legend class="tc-label">{move || tr("custom_fields.admin.labels", "Label per language")}</legend>
                            <div class="tc-form-grid">
                                {move || {
                                    langs.get().into_iter().map(|code| {
                                        let c_get = code.clone();
                                        let c_set = code.clone();
                                        let id = format!("admin-cf-label-{code}");
                                        let text = format!("{} ({code})", language_name(&code));
                                        view! {
                                            <div class="tc-field">
                                                <label class="tc-label" for=id.clone()>{text}</label>
                                                <input id=id data-target=format!("admin-cf-label-{code}") class="tc-input" type="text"
                                                    prop:value=move || draft.with(|d| d.labels.get(&c_get).cloned().unwrap_or_default())
                                                    on:input=move |ev| {
                                                        let v = event_target_value(&ev);
                                                        draft.update(|d| { d.labels.insert(c_set.clone(), v); });
                                                    } />
                                            </div>
                                        }
                                    }).collect_view()
                                }}
                            </div>
                        </fieldset>
                        <label class="tc-checkbox-row tc-mt-sm">
                            <input type="checkbox" data-target="admin-cf-active"
                                prop:checked=move || draft.with(|d| d.active)
                                on:change=move |ev| {
                                    let on = event_target_checked(&ev);
                                    draft.update(|d| d.active = on);
                                } />
                            {move || tr("custom_fields.admin.active", "Active")}
                        </label>
                        <Show when=move || draft.with(|d| d.kind == CustomFieldKind::Choice)>
                            <fieldset style="border: none; padding: 0; margin: var(--space-md) 0 0;" data-target="admin-cf-options">
                                <legend class="tc-label">{move || tr("custom_fields.admin.options", "Options")}</legend>
                                {move || (0..option_count.get()).map(|i| {
                                    let langs = langs.get();
                                    view! {
                                        <div class="tc-toolbar tc-wrap" role="group" aria-label=format!("{} {}", tr("custom_fields.admin.option", "Option"), i + 1)>
                                            <input class="tc-input" type="text" data-target=format!("admin-cf-option-value-{i}")
                                                aria-label=format!("{} {}", tr("custom_fields.admin.option_value", "Value of option"), i + 1)
                                                placeholder=tr("custom_fields.admin.value", "Value")
                                                prop:value=move || draft.with(|d| d.options.get(i).map(|o| o.value.clone()).unwrap_or_default())
                                                on:input=move |ev| draft.update(|d| if let Some(o) = d.options.get_mut(i) { o.value = event_target_value(&ev); }) />
                                            {langs.into_iter().map(|code| {
                                                let c_get = code.clone();
                                                let c_set = code.clone();
                                                let aria = format!("{} {} ({code})", tr("custom_fields.admin.option_label", "Label of option"), i + 1);
                                                view! {
                                                    <input class="tc-input" type="text" data-target=format!("admin-cf-option-label-{i}-{code}")
                                                        aria-label=aria
                                                        placeholder=format!("{} ({code})", tr("custom_fields.admin.label", "Label"))
                                                        prop:value=move || draft.with(|d| d.options.get(i).and_then(|o| o.labels.get(&c_get).cloned()).unwrap_or_default())
                                                        on:input=move |ev| {
                                                            let v = event_target_value(&ev);
                                                            draft.update(|d| if let Some(o) = d.options.get_mut(i) { o.labels.insert(c_set.clone(), v); });
                                                        } />
                                                }
                                            }).collect_view()}
                                            <button type="button" class="tc-btn tc-btn-sm" data-target=format!("admin-cf-option-remove-{i}")
                                                aria-label=format!("{} {}", tr("custom_fields.admin.remove_option", "Remove option"), i + 1)
                                                on:click=move |_| draft.update(|d| { if i < d.options.len() { d.options.remove(i); } })>
                                                {tr("custom_fields.admin.remove", "Remove")}
                                            </button>
                                        </div>
                                    }
                                }).collect_view()}
                                <button type="button" class="tc-btn tc-btn-sm" data-target="admin-cf-option-add"
                                    on:click=move |_| draft.update(|d| d.options.push(OptionDraft::default()))>
                                    {move || tr("custom_fields.admin.add_option", "Add option")}
                                </button>
                            </fieldset>
                        </Show>
                    </fieldset>
                    {move || editor_error.get().map(|msg| view! {
                        <div class="tc-alert-error tc-mt-md" role="alert" data-target="admin-cf-editor-error">{msg}</div>
                    })}
                    <div class="tc-toolbar tc-mt-md">
                        <button type="submit" data-target="admin-cf-save" class="tc-btn tc-btn-primary" disabled=move || saving.get()>
                            {move || if saving.get() { tr("custom_fields.saving", "Saving...") } else { tr("custom_fields.admin.save", "Save") }}
                        </button>
                        <button type="button" class="tc-btn" disabled=move || saving.get() on:click=move |_| editor.set(None)>
                            {move || tr("shell.cancel", "Cancel")}
                        </button>
                    </div>
                </form>
            </Show>

            {move || load_error.get().map(|msg| view! {
                <div class="tc-alert-error tc-mb-md" role="alert" data-target="admin-cf-load-error">
                    {msg}
                    " "
                    <button type="button" class="tc-btn tc-btn-sm" data-target="admin-cf-retry" on:click=move |_| reload.update(|n| *n += 1)>
                        {tr("custom_fields.admin.retry", "Retry")}
                    </button>
                </div>
            })}

            {move || match defs.get() {
                None if load_error.with(Option::is_some) => ().into_any(),
                None => view! { <p class="tc-label">{tr("custom_fields.admin.loading", "Loading fields...")}</p> }.into_any(),
                Some(list) if list.is_empty() => view! { <p data-target="admin-cf-empty">{tr("custom_fields.admin.empty", "No additional fields defined yet.")}</p> }.into_any(),
                Some(list) => {
                    let lang = ui_language();
                    view! {
                        <ul data-target="admin-cf-list" class="tc-unstyled-list">
                            {list.into_iter().map(|d| {
                                let id = d.id;
                                let key = d.key.clone();
                                let row_target = format!("admin-cf-{key}");
                                let label = field_label(&d, &lang);
                                let subtitle = definition_subtitle(&d);
                                let draft_of = FieldDraft::from_definition(&d);
                                let question = format!(
                                    "{} {}? {}",
                                    tr("custom_fields.admin.delete_q", "Delete field"),
                                    d.key,
                                    tr("custom_fields.admin.delete_hint", "If it is in use, deactivate it instead.")
                                );
                                view! {
                                    <li class="tc-card tc-mb-sm" data-target=row_target>
                                        <div class="tc-row">
                                            <div style="flex: 1; min-width: 200px;">
                                                <strong>{label}</strong>
                                                <div class="tc-label">{subtitle}</div>
                                            </div>
                                            <button type="button" class="tc-btn tc-btn-sm" data-target=format!("admin-cf-edit-{key}")
                                                aria-label=format!("{} {key}", tr("custom_fields.admin.edit_field", "Edit field"))
                                                on:click=move |_| open(Editor::Edit(id), draft_of.clone())>
                                                {tr("custom_fields.admin.edit_btn", "Edit")}
                                            </button>
                                            <button type="button" class="tc-btn tc-btn-sm" data-target=format!("admin-cf-delete-{key}")
                                                aria-label=format!("{} {key}", tr("custom_fields.admin.delete_field", "Delete field"))
                                                on:click=move |_| confirm_delete.set(Some(id))>
                                                {tr("custom_fields.admin.delete_btn", "Delete")}
                                            </button>
                                        </div>
                                        <Show when=move || confirm_delete.get() == Some(id)>
                                            <div class="tc-toolbar tc-mt-sm" role="alert">
                                                <span>{question.clone()}</span>
                                                <button type="button" class="tc-btn tc-btn-primary tc-btn-sm" data-target="admin-cf-delete-confirm"
                                                    on:click=move |_| on_delete(id)>{tr("custom_fields.admin.delete_btn", "Delete")}</button>
                                                <button type="button" class="tc-btn tc-btn-sm" on:click=move |_| confirm_delete.set(None)>{tr("shell.cancel", "Cancel")}</button>
                                            </div>
                                        </Show>
                                    </li>
                                }
                            }).collect_view()}
                        </ul>
                    }.into_any()
                }
            }}
        </section>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn draft(kind: CustomFieldKind) -> FieldDraft {
        FieldDraft {
            key: "service_region".into(),
            kind,
            labels: BTreeMap::from([("en".to_string(), "Service region".to_string())]),
            ..FieldDraft::default()
        }
    }

    #[test]
    fn a_text_field_needs_a_key_and_a_label() {
        let input = draft(CustomFieldKind::Text)
            .to_input(CustomFieldEntity::Customer)
            .unwrap();
        assert_eq!(input.key, "service_region");
        assert!(input.options.is_empty() && input.active);

        let mut d = draft(CustomFieldKind::Text);
        d.key = "Region".into();
        assert!(d.to_input(CustomFieldEntity::Customer).is_err());
        let mut d = draft(CustomFieldKind::Text);
        d.labels.insert("en".into(), "  ".into());
        assert!(d.to_input(CustomFieldEntity::Customer).is_err());
        let mut d = draft(CustomFieldKind::Text);
        d.sort = "x".into();
        assert!(d.to_input(CustomFieldEntity::Customer).is_err());
    }

    #[test]
    fn blank_labels_are_dropped_and_others_trimmed() {
        let mut d = draft(CustomFieldKind::Number);
        d.labels.insert("nl".into(), " ".into());
        d.labels.insert("fr".into(), " Zone ".into());
        let input = d.to_input(CustomFieldEntity::Product).unwrap();
        assert_eq!(input.entity, CustomFieldEntity::Product);
        assert_eq!(input.labels.len(), 2);
        assert_eq!(input.labels["fr"], "Zone");
    }

    #[test]
    fn a_choice_needs_unique_options_and_others_carry_none() {
        let mut d = draft(CustomFieldKind::Choice);
        assert!(d.to_input(CustomFieldEntity::Customer).is_err());
        d.options = vec![OptionDraft::default()];
        assert!(d.to_input(CustomFieldEntity::Customer).is_err());
        d.options = vec![
            OptionDraft {
                value: "north".into(),
                labels: BTreeMap::from([("en".to_string(), " North ".to_string())]),
            },
            OptionDraft {
                value: " north ".into(),
                labels: BTreeMap::new(),
            },
        ];
        assert!(d.to_input(CustomFieldEntity::Customer).is_err());
        d.options.pop();
        let input = d.to_input(CustomFieldEntity::Customer).unwrap();
        assert_eq!(input.options[0].labels["en"], "North");
        // Switching the kind away from a choice drops what was typed.
        d.kind = CustomFieldKind::Text;
        assert!(d
            .to_input(CustomFieldEntity::Customer)
            .unwrap()
            .options
            .is_empty());
    }

    #[test]
    fn label_inputs_cover_the_company_and_stored_languages() {
        let mut d = draft(CustomFieldKind::Choice);
        d.labels.insert("de".into(), "Region".into());
        d.options = vec![OptionDraft {
            value: "a".into(),
            labels: BTreeMap::from([("it".to_string(), "A".to_string())]),
        }];
        let langs = label_languages(&["en".into(), "nl".into()], &d);
        assert_eq!(langs, vec!["en", "nl", "de", "it"]);
    }

    #[test]
    fn the_subtitle_names_key_type_and_state() {
        let d = CustomFieldDefinition {
            id: Uuid::nil(),
            entity: CustomFieldEntity::Customer,
            key: "max_weight".into(),
            labels: BTreeMap::new(),
            kind: CustomFieldKind::Number,
            options: Vec::new(),
            sort_order: 0,
            active: false,
        };
        assert_eq!(
            definition_subtitle(&d),
            "max_weight \u{b7} Number \u{b7} inactive"
        );
    }
}
