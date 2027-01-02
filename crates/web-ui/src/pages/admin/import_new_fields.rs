//! Creating additional fields (ADR 0118) from the file columns of an import that have no field:
//! one column at a time, or several at once. The key, label and kind are proposed from the
//! header and the values of the column (see [`super::import_columns`]) and can be changed; a
//! created definition is handed back so the wizard adds it and pairs the column with it. A dialog
//! cannot be closed while a definition is being created, so none is created without being handed
//! back; and the wizard says whether it could pair the column.
//! Mirrors `app/lib/features/admin/imports/new_field_dialogs.dart`.

use std::collections::HashMap;

use leptos::prelude::*;
use tradocraft_api_client::custom_fields::{
    CustomFieldDefinition, CustomFieldDefinitionInput, CustomFieldEntity, CustomFieldKind,
};
use tradocraft_api_client::{ApiError, Client};
use uuid::Uuid;

use super::import_columns::{
    existing_definition, new_field_input, new_field_issue, options_from_text, propose_key,
    propose_kind, propose_label, NewFieldIssue,
};
use super::spawn_api;
use crate::components::modal::Modal;
use crate::i18n::{tr, trs};
use crate::state::AppContext;

/// A definition created from a file column, and the date pattern its column is read with (when
/// its dates are not `YYYY-MM-DD`).
#[derive(Debug, Clone)]
pub(crate) struct NewFieldResult {
    /// The file column, by index and header.
    pub index: usize,
    pub column: String,
    pub definition: CustomFieldDefinition,
    pub date_format: Option<String>,
    /// The key was taken (409) by a definition of the same kind, taken as made by an earlier
    /// attempt whose answer was lost.
    pub existed: bool,
}

/// Creates the definition; when the key is taken (409), the definitions are read again and one of
/// that key and kind is taken as made by an earlier attempt (`true`). Else the error stands.
async fn create_or_find(
    c: Client,
    input: CustomFieldDefinitionInput,
) -> Result<(CustomFieldDefinition, bool), ApiError> {
    match c.create_custom_field_definition(&input).await {
        Ok(d) => Ok((d, false)),
        Err(err) if err.status() == Some(409) => {
            match c.list_custom_field_definitions(Some(input.entity)).await {
                Ok(list) => existing_definition(&list, &input)
                    .map(|d| (d, true))
                    .ok_or(err),
                Err(_) => Err(err),
            }
        }
        Err(err) => Err(err),
    }
}

/// Gives the focus to the element with `id` once the view has caught up.
pub(crate) fn focus_by_id(id: String) {
    set_timeout(
        move || {
            #[cfg(target_arch = "wasm32")]
            {
                use leptos::wasm_bindgen::JsCast;
                if let Some(el) = document()
                    .get_element_by_id(&id)
                    .and_then(|el| el.dyn_into::<leptos::web_sys::HtmlElement>().ok())
                {
                    let _ = el.focus();
                }
            }
            #[cfg(not(target_arch = "wasm32"))]
            let _ = id;
        },
        std::time::Duration::from_millis(0),
    );
}

const KINDS: [(CustomFieldKind, &str, &str); 5] = [
    (CustomFieldKind::Text, "imports.new_field.kind_text", "Text"),
    (
        CustomFieldKind::Number,
        "imports.new_field.kind_number",
        "Number",
    ),
    (
        CustomFieldKind::Boolean,
        "imports.new_field.kind_boolean",
        "Yes/No",
    ),
    (CustomFieldKind::Date, "imports.new_field.kind_date", "Date"),
    (
        CustomFieldKind::Choice,
        "imports.new_field.kind_choice",
        "Choice",
    ),
];

fn kind_from(value: &str) -> CustomFieldKind {
    CustomFieldKind::ALL
        .into_iter()
        .find(|k| k.as_str() == value)
        .unwrap_or_default()
}

/// What is proposed and edited for one file column; every field is `Copy`.
#[derive(Clone, Copy)]
struct Draft {
    index: usize,
    column: StoredValue<String>,
    key: RwSignal<String>,
    label: RwSignal<String>,
    kind: RwSignal<CustomFieldKind>,
    /// The options of a choice, one per line.
    options: RwSignal<String>,
    /// The pattern the dates of the column are written in, as read from its values.
    date_format: RwSignal<Option<String>>,
    /// The person chose the kind or typed options: the values no longer change them.
    kind_edited: StoredValue<bool>,
    reading: RwSignal<bool>,
    read: StoredValue<bool>,
    read_error: RwSignal<Option<String>>,
}

impl Draft {
    fn new(index: usize, column: String, key: String) -> Self {
        Self {
            index,
            label: RwSignal::new(propose_label(&column)),
            column: StoredValue::new(column),
            key: RwSignal::new(key),
            kind: RwSignal::new(CustomFieldKind::Text),
            options: RwSignal::new(String::new()),
            date_format: RwSignal::new(None),
            kind_edited: StoredValue::new(false),
            reading: RwSignal::new(false),
            read: StoredValue::new(false),
            read_error: RwSignal::new(None),
        }
    }

    /// Reads the distinct values of the column and proposes its kind from them.
    fn read_values(self, ctx: AppContext, file_id: Uuid, sheet: Option<String>) {
        if self.read.get_value() || self.reading.get_untracked() {
            return;
        }
        self.reading.set(true);
        let column = self.column.get_value();
        spawn_api(
            ctx,
            move |c| async move {
                c.import_file_column_values(file_id, sheet.as_deref(), &column, None, false)
                    .await
            },
            move |res| {
                if self.read.try_get_value().is_none() {
                    return; // the dialog is gone
                }
                self.read.set_value(true);
                self.reading.set(false);
                match res {
                    Ok(values) => {
                        if !self.kind_edited.get_value() {
                            let p = propose_kind(&values.values, values.truncated);
                            self.kind.set(p.kind);
                            self.options.set(p.options.join("\n"));
                            self.date_format.set(p.date_format);
                        }
                    }
                    Err(err) => self.read_error.set(Some(err.user_message())),
                }
            },
        );
    }

    /// The date pattern to set on the column: only while the field stays a date.
    fn sent_date_format(self) -> Option<String> {
        (self.kind.get_untracked() == CustomFieldKind::Date)
            .then(|| self.date_format.get_untracked())
            .flatten()
    }

    fn issue(self, taken: &[String]) -> Option<NewFieldIssue> {
        new_field_issue(
            self.key.get().trim(),
            &self.label.get(),
            self.kind.get(),
            &options_from_text(&self.options.get()),
            taken,
        )
    }

    fn input(
        self,
        entity: CustomFieldEntity,
        lang: &str,
    ) -> tradocraft_api_client::custom_fields::CustomFieldDefinitionInput {
        new_field_input(
            entity,
            self.key.get_untracked().trim(),
            &self.label.get_untracked(),
            lang,
            self.kind.get_untracked(),
            &options_from_text(&self.options.get_untracked()),
        )
    }
}

/// The key, label, kind and options of one draft. `prefix` makes the ids; `context` (the column)
/// is added to the accessible names when several drafts are on the screen.
#[component]
fn DraftFields(
    draft: Draft,
    prefix: String,
    #[prop(into)] issue: Signal<Option<NewFieldIssue>>,
    #[prop(into)] disabled: Signal<bool>,
    #[prop(default = false)] autofocus: bool,
    #[prop(optional)] context: Option<String>,
) -> impl IntoView {
    let d = draft;
    let context = StoredValue::new(context);
    let name = move |key: &'static str, english: &'static str| {
        Signal::derive(move || match context.get_value() {
            Some(c) => format!("{} ({c})", tr(key, english)),
            None => tr(key, english),
        })
    };
    let key_name = name("imports.new_field.key", "Key");
    let label_name = name("imports.new_field.label", "Label");
    let kind_name = name("imports.new_field.kind", "Kind");
    let options_name = name("imports.new_field.options", "Options, one per line");
    let key_id = format!("{prefix}-key");
    let label_id = format!("{prefix}-label");
    let kind_id = format!("{prefix}-kind");
    let options_id = format!("{prefix}-options");
    let key_error_id = format!("{prefix}-key-error");
    let date_id = format!("{prefix}-date-format");
    let key_issue = move || {
        issue
            .get()
            .filter(|i| matches!(i, NewFieldIssue::Key | NewFieldIssue::KeyTaken))
    };
    let label_issue = move || issue.get().filter(|i| *i == NewFieldIssue::Label);
    let options_issue = move || issue.get().filter(|i| *i == NewFieldIssue::Options);
    view! {
        <div class="tc-form-grid" style="align-items: start;">
            <div class="tc-field">
                <label class="tc-label" for=key_id.clone()>{key_name}</label>
                <input id=key_id.clone() data-target=key_id class="tc-input" type="text" autofocus=autofocus
                    maxlength="64" disabled=move || disabled.get()
                    aria-invalid=move || key_issue().is_some().to_string()
                    aria-describedby=key_error_id.clone()
                    prop:value=move || d.key.get()
                    on:input=move |ev| d.key.set(event_target_value(&ev)) />
                <span id=key_error_id class="tc-label tc-text-error">{move || key_issue().map(NewFieldIssue::text)}</span>
            </div>
            <div class="tc-field">
                <label class="tc-label" for=label_id.clone()>{label_name}</label>
                <input id=label_id.clone() data-target=label_id class="tc-input" type="text"
                    disabled=move || disabled.get()
                    aria-invalid=move || label_issue().is_some().to_string()
                    prop:value=move || d.label.get()
                    on:input=move |ev| d.label.set(event_target_value(&ev)) />
                <span class="tc-label tc-text-error">{move || label_issue().map(NewFieldIssue::text)}</span>
            </div>
            <div class="tc-field">
                <label class="tc-label" for=kind_id.clone()>{kind_name}</label>
                <select id=kind_id.clone() data-target=kind_id class="tc-select"
                    disabled=move || disabled.get()
                    prop:value=move || d.kind.get().as_str()
                    on:change=move |ev| {
                        d.kind.set(kind_from(&event_target_value(&ev)));
                        d.kind_edited.set_value(true);
                    }>
                    {KINDS.into_iter().map(|(k, key, english)| view! {
                        <option value=k.as_str() selected=move || d.kind.get() == k>{move || tr(key, english)}</option>
                    }).collect_view()}
                </select>
                <span class="tc-label" role="status">
                    {move || d.reading.get().then(|| tr("imports.new_field.reading", "Reading the values of the column…"))}
                    {move || d.read_error.get().map(|e| format!(
                        "{} {e}",
                        tr("imports.new_field.values_failed", "The values of the column could not be read, so the kind is not proposed:"),
                    ))}
                </span>
            </div>
        </div>
        <Show when=move || d.kind.get() == CustomFieldKind::Choice>
            {
                let options_id = options_id.clone();
                view! {
                    <div class="tc-field">
                        <label class="tc-label" for=options_id.clone()>{options_name}</label>
                        <textarea id=options_id.clone() data-target=options_id class="tc-input" rows="4"
                            disabled=move || disabled.get()
                            aria-invalid=move || options_issue().is_some().to_string()
                            prop:value=move || d.options.get()
                            on:input=move |ev| {
                                d.options.set(event_target_value(&ev));
                                d.kind_edited.set_value(true);
                            }></textarea>
                        <span class="tc-label tc-text-error">{move || options_issue().map(NewFieldIssue::text)}</span>
                    </div>
                }
            }
        </Show>
        {move || {
            let pattern = (d.kind.get() == CustomFieldKind::Date).then(|| d.date_format.get()).flatten()?;
            Some(view! {
                <p class="tc-label" data-target=date_id.clone()>
                    {format!(
                        "{} {pattern}",
                        tr("imports.new_field.date_format", "The dates are written as this pattern, so the column will be read with it:"),
                    )}
                </p>
            })
        }}
    }
}

/// Creates an additional field for one file column that has no field. `on_created` gets the
/// definition (and says whether the column was paired with it); `on_close` is called for Cancel
/// and every other way to close, but not while the definition is being created.
#[component]
pub(crate) fn NewFieldDialog(
    ctx: AppContext,
    index: usize,
    column: String,
    file_id: Uuid,
    sheet: Option<String>,
    entity: CustomFieldEntity,
    /// The keys of the entity's definitions.
    taken: Vec<String>,
    /// The language the label is given in.
    lang: String,
    on_created: Callback<NewFieldResult, bool>,
    on_close: Callback<()>,
) -> impl IntoView {
    let draft = Draft::new(index, column.clone(), propose_key(&column, &taken));
    draft.read_values(ctx, file_id, sheet);
    let taken = StoredValue::new(taken);
    let lang = StoredValue::new(lang);
    let busy = RwSignal::new(false);
    let tried = RwSignal::new(false);
    let error = RwSignal::new(Option::<String>::None);
    let issue = Signal::derive(move || {
        if tried.get() {
            taken.with_value(|t| draft.issue(t))
        } else {
            None
        }
    });
    let create = move |_| {
        tried.set(true);
        if taken.with_value(|t| draft.issue(t)).is_some() || busy.get_untracked() {
            return;
        }
        busy.set(true);
        error.set(None);
        let input = lang.with_value(|l| draft.input(entity, l));
        spawn_api(
            ctx,
            move |c| create_or_find(c, input),
            move |res| {
                // Only when the whole page is gone: the dialog cannot be closed while busy.
                if busy.try_get_untracked().is_none() {
                    return;
                }
                match res {
                    Ok((definition, existed)) => {
                        on_created.run(NewFieldResult {
                            index: draft.index,
                            column: draft.column.get_value(),
                            definition,
                            date_format: draft.sent_date_format(),
                            existed,
                        });
                    }
                    Err(err) => {
                        busy.set(false);
                        error.set(Some(err.user_message()));
                    }
                }
            },
        );
    };
    let footer = ViewFn::from(move || {
        view! {
            <button type="button" class="tc-btn" data-target="admin-import-new-field-cancel"
                disabled=move || busy.get()
                on:click=move |_| on_close.run(())>
                {trs("ui.cancel", "Cancel")}
            </button>
            <button type="button" class="tc-btn tc-btn-primary" data-target="admin-import-new-field-create"
                disabled=move || busy.get() || draft.reading.get()
                on:click=create>
                {trs("imports.new_field.create", "Create")}
            </button>
        }
    });
    let title = Signal::derive(move || {
        format!(
            "{} {column}",
            tr("imports.new_field.for", "New additional field for")
        )
    });
    // The header button, the backdrop and Escape: not while the definition is being created.
    let dismiss = Callback::new(move |()| {
        if !busy.get_untracked() {
            on_close.run(());
        }
    });
    view! {
        <Modal open=Signal::derive(|| true) title=title on_close=dismiss
            target="admin-import-new-field" footer=footer>
            <DraftFields draft prefix="admin-import-new-field".to_string() issue
                disabled=Signal::derive(move || busy.get()) autofocus=true />
            {move || error.get().map(|e| view! {
                <p class="tc-text-error" role="alert" data-target="admin-import-new-field-error">{e}</p>
            })}
        </Modal>
    }
}

/// The state a run of creations of the bulk dialog works on; every field is `Copy`.
#[derive(Clone, Copy)]
struct Batch {
    ctx: AppContext,
    drafts: StoredValue<Vec<Draft>>,
    entity: CustomFieldEntity,
    lang: StoredValue<String>,
    taken: RwSignal<Vec<String>>,
    /// Per row: Ok (created) or why it failed.
    outcome: RwSignal<HashMap<usize, Result<RowDone, String>>>,
    busy: RwSignal<bool>,
    on_created: Callback<NewFieldResult, bool>,
    /// The fields created by this dialog, by row: id and key.
    created: RwSignal<HashMap<usize, (Uuid, String)>>,
}

/// A row whose definition is there: it was created, or (`existed`) made by an earlier attempt;
/// `paired` when the wizard chose it for the column.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct RowDone {
    existed: bool,
    paired: bool,
}

impl RowDone {
    fn text(self) -> String {
        match self {
            RowDone { paired: false, .. } => tr(
                "imports.new_field.row_not_paired",
                "The field is there, but it was not chosen for the column: choose it in its list.",
            ),
            RowDone { existed: true, .. } => tr(
                "imports.new_field.row_existed",
                "The field already existed and was chosen for the column.",
            ),
            _ => tr("imports.new_field.row_created", "Created"),
        }
    }
}

impl Batch {
    /// Creates the definition of row `rows[at]`, then of the next one; one at a time.
    fn create_next(self, rows: Vec<usize>, at: usize) {
        let Some(&row) = rows.get(at) else {
            self.busy.set(false);
            return;
        };
        let Some(d) = self.drafts.try_with_value(|d| d[row]) else {
            return;
        };
        let Some(input) = self.lang.try_with_value(|l| d.input(self.entity, l)) else {
            return;
        };
        spawn_api(
            self.ctx,
            move |c| create_or_find(c, input),
            move |res| {
                // Only when the whole page is gone: the dialog cannot be closed while busy.
                if self.busy.try_get_untracked().is_none() {
                    return;
                }
                match res {
                    Ok((definition, existed)) => {
                        self.taken.update(|t| t.push(definition.key.clone()));
                        // A field that was there before is not ours to delete.
                        if !existed {
                            self.created.update(|c| {
                                c.insert(row, (definition.id, definition.key.clone()));
                            });
                        }
                        let paired = self.on_created.run(NewFieldResult {
                            index: d.index,
                            column: d.column.get_value(),
                            definition,
                            date_format: d.sent_date_format(),
                            existed,
                        });
                        self.outcome.update(|o| {
                            o.insert(row, Ok(RowDone { existed, paired }));
                        });
                    }
                    Err(err) => self.outcome.update(|o| {
                        o.insert(row, Err(err.user_message()));
                    }),
                }
                self.create_next(rows, at + 1);
            },
        );
    }
}

/// Creates additional fields for several file columns that have no field: every such column is
/// listed with its proposal and a checkbox (unchecked). The checked ones are created one after
/// another; each one created is handed to `on_created` at once, and every row says how it went.
#[component]
pub(crate) fn NewFieldsDialog(
    ctx: AppContext,
    /// The file columns without a field: `(index, header)`.
    columns: Vec<(usize, String)>,
    file_id: Uuid,
    sheet: Option<String>,
    entity: CustomFieldEntity,
    taken: Vec<String>,
    lang: String,
    on_created: Callback<NewFieldResult, bool>,
    /// Told when a field created here is deleted again: its id and key.
    on_removed: Callback<String>,
    on_close: Callback<()>,
) -> impl IntoView {
    // The keys are unique among the rows too.
    let mut proposed = taken.clone();
    let drafts: Vec<Draft> = columns
        .into_iter()
        .map(|(i, h)| {
            let key = propose_key(&h, &proposed);
            proposed.push(key.clone());
            Draft::new(i, h, key)
        })
        .collect();
    let drafts = StoredValue::new(drafts);
    let taken = RwSignal::new(taken);
    let lang = StoredValue::new(lang);
    let sheet = StoredValue::new(sheet);
    let checked = RwSignal::new(Vec::<usize>::new());
    // Per row: Ok (created) or why it failed.
    let outcome = RwSignal::new(HashMap::<usize, Result<RowDone, String>>::new());
    let busy = RwSignal::new(false);
    let tried = RwSignal::new(false);
    let undo_error = RwSignal::new(Option::<String>::None);
    // The fields created here, by row: these can be undone.
    let created = RwSignal::new(HashMap::<usize, (Uuid, String)>::new());
    // Deletes the field just created for a row, so it can be named otherwise or left out.
    let undo = move |r: usize| {
        let Some((id, key)) = created.with_untracked(|c| c.get(&r).cloned()) else {
            return;
        };
        busy.set(true);
        undo_error.set(None);
        spawn_api(
            ctx,
            move |c| async move { c.delete_custom_field_definition(id).await },
            move |res| {
                if busy.try_get_untracked().is_none() {
                    return;
                }
                busy.set(false);
                match res {
                    Ok(()) => {
                        on_removed.run(key.clone());
                        taken.update(|t| t.retain(|k| *k != key));
                        checked.update(|c| c.retain(|x| *x != r));
                        created.update(|c| {
                            c.remove(&r);
                        });
                        outcome.update(|o| {
                            o.remove(&r);
                        });
                    }
                    Err(err) => undo_error.set(Some(err.user_message())),
                }
            },
        );
    };
    let done = move |r: usize| outcome.with(|o| matches!(o.get(&r), Some(Ok(_))));
    let pending = move || {
        let mut rows: Vec<usize> = checked.get().into_iter().filter(|r| !done(*r)).collect();
        rows.sort_unstable();
        rows
    };
    // The keys a checked row must not take: those of the entity and of the other checked rows.
    let taken_for = move |row: usize| -> Vec<String> {
        let mut t = taken.get();
        for r in checked.get() {
            if r != row && !done(r) {
                t.push(drafts.with_value(|d| d[r].key.get().trim().to_string()));
            }
        }
        t
    };
    let toggle = move |row: usize, on: bool| {
        checked.update(|c| {
            c.retain(|r| *r != row);
            if on {
                c.push(row);
            }
        });
        if on {
            let d = drafts.with_value(|d| d[row]);
            d.read_values(ctx, file_id, sheet.get_value());
        }
    };

    let create = move |_| {
        tried.set(true);
        let rows = pending();
        if busy.get_untracked()
            || rows.is_empty()
            || rows
                .iter()
                .any(|r| drafts.with_value(|d| d[*r].issue(&taken_for(*r))).is_some())
        {
            return;
        }
        busy.set(true);
        let batch = Batch {
            ctx,
            drafts,
            entity,
            lang,
            taken,
            outcome,
            busy,
            on_created,
            created,
        };
        batch.create_next(rows, 0);
    };
    let reading = move || {
        pending()
            .iter()
            .any(|r| drafts.with_value(|d| d[*r].reading.get()))
    };
    let footer = ViewFn::from(move || {
        view! {
            <button type="button" class="tc-btn" data-target="admin-import-new-fields-close"
                disabled=move || busy.get()
                on:click=move |_| on_close.run(())>
                {trs("ui.close", "Close")}
            </button>
            <button type="button" class="tc-btn tc-btn-primary" data-target="admin-import-new-fields-create"
                disabled=move || busy.get() || reading() || pending().is_empty()
                on:click=create>
                {trs("imports.new_field.bulk_create", "Create checked fields")}
            </button>
        }
    });
    let empty = drafts.with_value(Vec::is_empty);
    // The header button, the backdrop and Escape: not while the fields are being created.
    let dismiss = Callback::new(move |()| {
        if !busy.get_untracked() {
            on_close.run(());
        }
    });
    view! {
        <Modal open=Signal::derive(|| true)
            title=trs("imports.new_field.bulk_title", "New additional fields for unpaired columns")
            on_close=dismiss target="admin-import-new-fields" footer=footer>
            {if empty {
                view! { <p>{trs("imports.new_field.bulk_none", "Every column has a field.")}</p> }.into_any()
            } else {
                view! {
                    <p class="tc-label">{trs(
                        "imports.new_field.bulk_help",
                        "Check the columns to create an additional field for. Each field is created in turn and chosen for its column.",
                    )}</p>
                    <ul class="tc-unstyled-list" data-target="admin-import-new-fields-rows">
                        {drafts.get_value().into_iter().enumerate().map(|(r, d)| {
                            let column = d.column.get_value();
                            let check_id = format!("admin-import-new-fields-check-{r}");
                            view! {
                                <li class="tc-card" style="margin-bottom: var(--space-sm);"
                                    data-target=format!("admin-import-new-fields-row-{r}")>
                                    <label class="tc-toolbar" for=check_id.clone()>
                                        // Labelled with the column it is for.
                                        <input type="checkbox" id=check_id.clone() data-target=check_id.clone()
                                            disabled=move || busy.get() || done(r)
                                            prop:checked=move || checked.with(|c| c.contains(&r))
                                            on:change=move |ev| toggle(r, event_target_checked(&ev)) />
                                        <strong>{column.clone()}</strong>
                                    </label>
                                    <span role="status" data-target=format!("admin-import-new-fields-outcome-{r}")>
                                        {move || outcome.with(|o| match o.get(&r) {
                                            None => String::new(),
                                            Some(Ok(done)) => done.text(),
                                            Some(Err(e)) => format!("{} {e}", tr("imports.new_field.row_failed", "Failed:")),
                                        })}
                                    </span>
                                    <Show when=move || created.with(|c| c.contains_key(&r))>
                                        <button type="button" class="tc-btn tc-btn-sm"
                                            data-target=format!("admin-import-new-fields-undo-{r}")
                                            disabled=move || busy.get()
                                            on:click=move |_| undo(r)>
                                            {trs("imports.new_field.undo", "Undo (delete this field)")}
                                        </button>
                                    </Show>
                                    <DraftFields draft=d prefix=format!("admin-import-new-fields-{r}")
                                        issue=Signal::derive(move || {
                                            (tried.get() && checked.with(|c| c.contains(&r)) && !done(r))
                                                .then(|| d.issue(&taken_for(r)))
                                                .flatten()
                                        })
                                        disabled=Signal::derive(move || busy.get() || done(r))
                                        context=column />
                                </li>
                            }
                        }).collect_view()}
                    </ul>
                    {move || undo_error.get().map(|e| view! {
                        <p class="tc-text-error" role="alert">{e}</p>
                    })}
                    <p role="status" data-target="admin-import-new-fields-done">
                        {move || outcome.with(|o| {
                            if o.is_empty() {
                                return String::new();
                            }
                            let created = o.values().filter(|v| v.is_ok()).count();
                            format!(
                                "{created} {}, {} {}.",
                                tr("imports.new_field.count_created", "created"),
                                o.len() - created,
                                tr("imports.new_field.count_failed", "failed"),
                            )
                        })}
                    </p>
                }.into_any()
            }}
        </Modal>
    }
}
