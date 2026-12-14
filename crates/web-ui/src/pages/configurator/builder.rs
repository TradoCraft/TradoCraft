use leptos::prelude::*;
use leptos_router::hooks::use_navigate;
use serde_json::{json, Value};
use tradocraft_api_client::configurator::*;
use uuid::Uuid;

use super::{display, ui, values};
use crate::components::async_ops::RequestGuard;
use crate::components::files::{begin_file_read, save_file};

fn model_link(id: Uuid) -> String {
    format!("/configurator/builder/models/{id}")
}

fn revision_link(id: Uuid) -> String {
    format!("/configurator/builder/revisions/{id}")
}

#[component]
pub fn ConfiguratorBuilder() -> impl IntoView {
    let reload = RwSignal::new(0);
    let mutation = ui::Mutation::new(reload);
    let navigate = StoredValue::new_local(use_navigate());
    let import_requests = RequestGuard::new();
    let models = ui::load(
        reload,
        |api| async move { api.list_configurator_models().await },
    );
    let create = ui::editor(
        "New model",
        vec![
            ui::Field::text("code", "Code").required(),
            ui::Field::text("name", "Name").required(),
            ui::Field::new("description", "Description", ui::FieldType::Multiline),
            ui::Field::lookup("product_id", "Product", ui::Lookup::Product, vec![]),
        ],
        json!({}),
        mutation,
        move |body, _| {
            mutation.run(
                move |api| async move { api.create_configurator_model(&ui::decode(body)?).await },
                move |model| {
                    navigate.with_value(|go| go(&model_link(model.id), Default::default()));
                    Ok(())
                },
            );
        },
    );
    view! {
        {ui::link("Configurator", "/configurator")}
        <h1 class="tc-page-title">"Configurator builder"</h1>
        <div class="tc-phase-actions">
            {create}
            <label>"Import model JSON"
                <input type="file" accept=".json,application/json" disabled=move || mutation.pending.get()
                    on:change=move |ev| {
                        let request = import_requests.bump();
                        begin_file_read(ev, 5_000_000, "Select a JSON file smaller than 5 MB.", move |file| {
                            if !import_requests.is_current(request) {
                                return;
                            }
                            let result = file.and_then(|file| serde_json::from_slice::<ModelExport>(&file.bytes).map_err(|err| err.to_string()));
                            match result {
                                Ok(input) => mutation.run(move |api| async move { api.import_configurator_model(&input).await },
                                    move |revision| {
                                        navigate.with_value(|go| go(&revision_link(revision.id), Default::default()));
                                        Ok(())
                                    }),
                                Err(error) if !error.is_empty() => mutation.message.set(Some(Err(error))),
                                Err(_) => {}
                            }
                        });
                    } />
            </label>
        </div>
        <ui::Status mutation=mutation />
        {ui::loaded(models, |models| ui::table(&["Model", "Code", "Active revision", "Draft"],
            models.into_iter().map(|model| vec![
                ui::link(model.name, &model_link(model.id)), ui::text(model.code),
                model.active_revision_id.zip(model.active_revision).map_or_else(|| ui::text("—"), |(id, n)| ui::link(n.to_string(), &revision_link(id))),
                model.draft_revision_id.zip(model.draft_revision).map_or_else(|| ui::text("—"), |(id, n)| ui::link(n.to_string(), &revision_link(id))),
            ]).collect(), "No configurator models."))}
    }
}

#[component]
pub fn ConfiguratorModel() -> impl IntoView {
    let id = ui::record_id();
    view! {
        {ui::link("Configurator builder", "/configurator/builder")}
        <For each=move || id.get().into_iter() key=|id| *id children=|id| view! { <ModelDetails id /> } />
        <Show when=move || id.get().is_none()><p role="alert">"Invalid model ID."</p></Show>
    }
}

#[component]
fn ModelDetails(id: Uuid) -> impl IntoView {
    let reload = RwSignal::new(0);
    let mutation = ui::Mutation::new(reload);
    let data = ui::load(reload, move |api| async move {
        api.get_configurator_model(id).await
    });
    let navigate = StoredValue::new_local(use_navigate());
    view! {
        <ui::Status mutation=mutation />
        {ui::loaded(data, move |model| {
            let translations = model.translations;
            let edit = ui::editor("Edit model", vec![
                ui::Field::text("name", "Name").required(),
                ui::Field::new("description", "Description", ui::FieldType::Multiline),
                ui::Field::lookup("product_id", "Product", ui::Lookup::Product, vec![]),
                ui::Field::new("active", "Available to users", ui::FieldType::Toggle),
            ], json!({"name":model.name, "description":model.description,"product_id":model.product_id,"active":model.active}),
                mutation, move |mut input, open| {
                    input["translations"] = translations.clone();
                    mutation.run(move |api| async move { api.update_configurator_model(id, &ui::decode(input)?).await },
                        move |_| { open.set(false); mutation.saved("Model saved."); Ok(()) });
                });
            let draft = model.revisions.iter().any(|r| r.status == "draft");
            let create = (!draft).then(|| ui::editor("New revision", vec![
                ui::Field::select("copy_from", "Copy from revision", model.revisions.iter().map(|r| (r.id.to_string(), format!("{} · {}", r.revision, r.status)))),
                ui::Field::new("notes", "Notes", ui::FieldType::Multiline),
            ], json!({}), mutation, move |input, _| {
                mutation.run(move |api| async move { api.create_configurator_revision(id, &ui::decode(input)?).await },
                    move |revision| {
                        navigate.with_value(|go| go(&revision_link(revision.id), Default::default()));
                        Ok(())
                    });
            }));
            view! {
                <h1 class="tc-page-title">{model.name}</h1><p>{model.code}</p>
                <div class="tc-phase-actions">{edit}{create}</div>
                <h2>"Revisions"</h2>
                {ui::table(&["Revision", "Status", "Notes", "Created"], model.revisions.into_iter().map(|row| vec![
                    ui::link(row.revision.to_string(), &revision_link(row.id)), ui::text(row.status), ui::text(row.notes),
                    ui::text(row.created_at.date_naive()),
                ]).collect(), "No revisions.")}
            }.into_any()
        })}
    }
}

#[component]
pub fn ConfiguratorRevision() -> impl IntoView {
    let id = ui::record_id();
    view! {
        <For each=move || id.get().into_iter() key=|id| *id children=|id| view! { <RevisionLoader id /> } />
        <Show when=move || id.get().is_none()><p role="alert">"Invalid revision ID."</p></Show>
    }
}

#[component]
fn RevisionLoader(id: Uuid) -> impl IntoView {
    let data = ui::load(RwSignal::new(0), move |api| async move {
        api.get_configurator_revision(id).await
    });
    ui::loaded(data, |revision| {
        view! { <RevisionEditor revision /> }.into_any()
    })
}

#[component]
fn RevisionEditor(revision: Revision) -> impl IntoView {
    let id = revision.id;
    let model_id = revision.model_id;
    let code = revision.model_code;
    let number = revision.revision;
    let title = revision.model_name;
    let original = RwSignal::new((revision.definition.clone(), revision.notes.clone()));
    let document = RwSignal::new(revision.definition);
    let notes = RwSignal::new(revision.notes);
    let status = RwSignal::new(revision.status);
    let errors = RwSignal::new(revision.errors);
    let dirty = move || {
        original.with(|(definition, old_notes)| {
            document.with(|doc| doc != definition) || notes.with(|notes| notes != old_notes)
        })
    };
    let mutation = ui::Mutation::new(RwSignal::new(0));
    let editable =
        Signal::derive(move || !mutation.pending.get() && status.with(|value| value == "draft"));
    let tab = RwSignal::new("General");
    let formulas_active = Signal::derive(move || tab.get() == "Formulas");
    let save_result = move |updated: Revision| {
        original.set((updated.definition.clone(), updated.notes.clone()));
        document.set(updated.definition);
        notes.set(updated.notes);
        status.set(updated.status);
        errors.set(updated.errors);
    };
    let editor = DocumentEditor { document, editable };
    let general = view! {
        <div class="tc-phase-form">
            {editor.text("Name", "name", false)}
            {editor.text("Description", "description", true)}
            <label class="tc-phase-field">"Revision notes"
                <textarea disabled=move || !editable.get() prop:value=move || notes.get()
                    on:input=move |ev| notes.set(event_target_value(&ev)) />
            </label>
        </div>
        <label class="tc-checkbox-row">
            <input type="checkbox" disabled=move || !editable.get()
                prop:checked=move || document.with(reads_purchase_prices)
                on:change=move |ev| document.update(|doc| set_purchase_prices(doc, event_target_checked(&ev))) />
            " Read purchase prices"
        </label>
        <Show when=move || document.with(reads_purchase_prices)>
            <p class="tc-muted tc-fs-13">
                "Formulas of this revision can read list_price, net_price and currency of a product's supply record. Everyone who uses the configurator sees values computed from purchase prices; saving and activating needs the right to read purchasing."
            </p>
        </Show>
        {editor.json("Translations", "translations", json!({}))}
        {editor.json("Layout sections", "sections", json!([]))}
        {editor.json("Alternative solutions", "solutions", json!([]))}
    };
    view! {
        {ui::link("Model", &model_link(model_id))}
        <h1 class="tc-page-title">{title}" · Revision "{number}</h1><p>{move || status.get()}</p>
        <div class="tc-phase-actions">
            <button type="button" class="tc-btn tc-btn-primary"
                disabled=move || !editable.get() || !dirty()
                on:click=move |_| {
                    let input = RevisionUpdate { definition: document.get_untracked(), notes: Some(notes.get_untracked()) };
                    mutation.run(move |api| async move { api.update_configurator_revision(id, &input).await },
                        move |updated| { save_result(updated); mutation.saved("Revision saved."); Ok(()) });
                }>"Save revision"</button>
            <button type="button" class="tc-btn" disabled=move || !editable.get() || dirty() || errors.with(|e| !e.is_empty())
                on:click=move |_| mutation.run(move |api| async move { api.activate_configurator_revision(id).await },
                    move |updated| { save_result(updated); mutation.saved("Revision activated."); Ok(()) })>"Activate revision"</button>
            <button type="button" class="tc-btn" disabled=move || mutation.pending.get() || dirty()
                on:click=move |_| {
                    let filename = format!("{code}-r{number}.json");
                    mutation.run(move |api| async move { api.export_configurator_revision(id).await },
                        move |export| {
                            let bytes = serde_json::to_vec_pretty(&export).map_err(|err| err.to_string())?;
                            save_file(&filename, "application/json", &bytes)?;
                            mutation.saved("Revision exported.");
                            Ok(())
                        });
                }>"Export JSON"</button>
        </div>
        <ui::Status mutation=mutation />
        {move || errors.with(|errors| (!errors.is_empty()).then(|| view! {
            <section class="tc-card" aria-label="Validation problems">
                <h2>"Validation problems"</h2>
                <ul>{errors.iter().map(|error| view! { <li><code>{error.path.clone()}</code>" "{error.message.clone()}</li> }).collect_view()}</ul>
            </section>
        }))}
        <nav class="tc-inline-tabs" aria-label="Revision sections">
            {["General", "Fields", "Lookup tables", "Formulas", "Outputs", "Validation"].into_iter().map(|name| view! {
                <button type="button" class="tc-inline-tab-btn" class:tc-inline-tab-active=move || tab.get() == name
                    aria-pressed=move || tab.get() == name on:click=move |_| tab.set(name)>{name}</button>
            }).collect_view()}
        </nav>
        <section class="tc-card">
            <fieldset class="tc-configurator-inputs" disabled=move || mutation.pending.get()>
                <div hidden=move || tab.get() != "General">{general}</div>
                <div hidden=move || tab.get() != "Fields"><FieldsEditor editor /></div>
                <div hidden=move || tab.get() != "Lookup tables"><LookupEditor editor /></div>
                <div hidden=move || !formulas_active.get()><FormulaEditor editor active=formulas_active /></div>
                <div hidden=move || tab.get() != "Outputs">{editor.json("Output rules", "outputs", json!([]))}</div>
                <div hidden=move || tab.get() != "Validation">{editor.json("Validation rules", "validations", json!([]))}</div>
            </fieldset>
        </section>
    }
}

#[derive(Clone, Copy)]
struct DocumentEditor {
    document: RwSignal<Value>,
    editable: Signal<bool>,
}

/// Whether the definition reads purchase prices (`catalog.purchase_prices`, ADR 0111).
fn reads_purchase_prices(doc: &Value) -> bool {
    doc["catalog"]["purchase_prices"] == Value::Bool(true)
}

/// Sets or clears `catalog.purchase_prices`, leaving an untouched document as it was.
fn set_purchase_prices(doc: &mut Value, on: bool) {
    let Some(map) = doc.as_object_mut() else {
        return;
    };
    if on {
        map.insert("catalog".into(), json!({ "purchase_prices": true }));
    } else {
        map.remove("catalog");
    }
}

impl DocumentEditor {
    fn text(self, title: &'static str, key: &'static str, multiline: bool) -> AnyView {
        let read = move || self.document.with(|doc| display(&doc[key]));
        let write = move |ev| {
            self.document
                .update(|doc| doc[key] = Value::String(event_target_value(&ev)))
        };
        let field = if multiline {
            view! { <textarea disabled=move || !self.editable.get() prop:value=read on:input=write /> }.into_any()
        } else {
            view! { <input disabled=move || !self.editable.get() prop:value=read on:input=write /> }
                .into_any()
        };
        view! { <label class="tc-phase-field">{title}{field}</label> }.into_any()
    }

    fn json(self, title: &'static str, key: &'static str, empty: Value) -> AnyView {
        let read = move |doc: Value| doc.get(key).cloned().unwrap_or_else(|| empty.clone());
        view! {
            <JsonEditor title editor=self read=Callback::new(read)
                write=Callback::new(move |value| self.document.update(|doc| doc[key] = value)) />
        }
        .into_any()
    }
}

#[component]
fn JsonEditor(
    title: &'static str,
    editor: DocumentEditor,
    read: Callback<Value, Value>,
    write: Callback<Value>,
) -> impl IntoView {
    // Store the JSON text locally until it has parsed and the user applies it.
    let value = Memo::new(move |_| read.run(editor.document.get()));
    let draft = RwSignal::new(String::new());
    let error = RwSignal::new(None::<String>);
    Effect::new(move |_| {
        draft.set(value.with(|value| serde_json::to_string_pretty(value).unwrap_or_default()));
        error.set(None);
    });
    view! {
        <label class="tc-phase-field">{title}
            <textarea rows="8" disabled=move || !editor.editable.get() prop:value=move || draft.get()
                on:input=move |ev| draft.set(event_target_value(&ev)) />
        </label>
        {move || error.get().map(|error| view! { <p class="tc-alert-error" role="alert">{error}</p> })}
        <button type="button" class="tc-btn" disabled=move || !editor.editable.get()
            on:click=move |_| { match serde_json::from_str::<Value>(&draft.get_untracked()) {
                Ok(parsed) if value.with_untracked(|value| same_kind(value, &parsed)) => {
                    write.run(parsed);
                    error.set(None);
                }
                Ok(_) => error.set(Some("Use the same JSON structure as the original value.".into())),
                Err(err) => error.set(Some(err.to_string())),
            }}>{format!("Apply {title}")}</button>
    }
}

fn same_kind(original: &Value, updated: &Value) -> bool {
    std::mem::discriminant(original) == std::mem::discriminant(updated)
}

#[component]
fn FieldsEditor(editor: DocumentEditor) -> impl IntoView {
    let scope = RwSignal::new("project".to_owned());
    let current = move || scope.get();
    let read = move |doc: Value| {
        scope_document(&doc, &current())
            .and_then(|part| part.get("fields"))
            .cloned()
            .unwrap_or_else(|| json!([]))
    };
    let write = move |fields| {
        editor
            .document
            .try_update(|doc| {
                let part = scope_document_mut(doc, &scope.get_untracked())
                    .ok_or("The selected scope is unavailable.")?;
                part["fields"] = fields;
                Ok(())
            })
            .unwrap_or(Err("The selected scope is unavailable."))
    };
    view! {
        {scope_picker(editor, scope)}
        <CollectionEditor title="Field" editor scope read=Callback::new(read) write=Callback::new(write) initial=json!({"name":"","type":"text"})
            fields=vec![ui::Field::text("name","Name").required(), ui::Field::text("label","Label"),
                ui::Field::select("type", "Type", ["text","integer","number","boolean","choice","product"].map(|kind| (kind,kind))),
                ui::Field::new("help", "Help", ui::FieldType::Multiline), ui::Field::new("required", "Required", ui::FieldType::Toggle)] />
        {editor.json("Item table definitions", "item_tables", json!([]))}
        {editor.json("Group definition", "group", json!({}))}
    }
}

#[component]
fn LookupEditor(editor: DocumentEditor) -> impl IntoView {
    view! {
        <CollectionEditor title="Lookup table" editor
            read=Callback::new(|doc: Value| doc.get("tables").cloned().unwrap_or_else(|| json!([])))
            write=Callback::new(move |tables| {
                editor.document.update(|doc| doc["tables"] = tables);
                Ok(())
            })
            initial=json!({"name":"","kind":"exact","columns":[],"rows":[]})
            fields=vec![ui::Field::text("name","Name").required(), ui::Field::text("label","Label"),
                ui::Field::select("kind", "Kind", [("exact","Exact"),("range","Range")]),
                ui::Field::new("keys","Key columns",ui::FieldType::List)] />
    }
}

#[component]
fn CollectionEditor(
    title: &'static str,
    editor: DocumentEditor,
    #[prop(optional)] scope: Option<RwSignal<String>>,
    read: Callback<Value, Value>,
    write: Callback<Value, Result<(), &'static str>>,
    initial: Value,
    fields: Vec<ui::Field>,
) -> impl IntoView {
    let editing = RwSignal::new(None::<(Option<usize>, Value)>);
    let collection = Memo::new(move |_| {
        (
            scope.map(|scope| scope.get()),
            read.run(editor.document.get()),
        )
    });
    let initial = StoredValue::new(initial);
    let fields = StoredValue::new(fields);
    Effect::new(move |_| {
        collection.track();
        editing.set(None);
    });
    view! {
        <h3>{format!("{title}s")}</h3>
        {move || collection.with(|(_, list)| ui::table(&["Name", "Edit", "Remove"],
            values(list).iter().cloned().enumerate().map(|(index, entry)| {
                let name = display(&entry["name"]);
                let remove = view! {
                    <button type="button" class="tc-btn" disabled=move || !editor.editable.get() || editing.with(Option::is_some)
                        on:click=move |_| {
                            let (_, mut list) = collection.get_untracked();
                            if let Some(entries) = list.as_array_mut().filter(|entries| index < entries.len()) {
                                entries.remove(index);
                                let _ = write.run(list);
                            }
                        }>{format!("Remove {name}")}</button>
                }.into_any();
                let label = format!("Edit {name}");
                let edit = view! {
                    <button type="button" class="tc-btn" disabled=move || !editor.editable.get()
                        on:click=move |_| editing.set(Some((Some(index), entry.clone())))>{label}</button>
                }.into_any();
                vec![ui::text(name), edit, remove]
            }).collect(), "No entries."))}
        <button type="button" class="tc-btn" disabled=move || !editor.editable.get()
            on:click=move |_| editing.set(Some((None, initial.get_value())))>{format!("Add {}", title.to_lowercase())}</button>
        {move || editing.get().map(|(index, entry)| {
            let original = collection.get_untracked();
            let draft = RwSignal::new(ui::form_value(&fields.get_value(), &entry));
            let json_text = RwSignal::new(serde_json::to_string_pretty(&entry).unwrap_or_default());
            let error = RwSignal::new(None::<String>);
            view! {
                <ui::DialogPanel title=title on_close=Callback::new(move |()| editing.set(None))>
                    <h3>{title}</h3>
                    <form on:submit=move |ev| {
                        ev.prevent_default();
                        if !editor.editable.get_untracked() {
                            return;
                        }
                        let document = json_text.get_untracked();
                        let mut parsed = match serde_json::from_str::<serde_json::Map<String, Value>>(&document) {
                            Ok(obj) => obj,
                            Err(err) => { error.set(Some(err.to_string())); return; }
                        };
                        let before = ui::form_value(&fields.get_value(), &entry);
                        let after = draft.get_untracked();
                        for key in before.as_object().into_iter().flatten().map(|(key, _)| key)
                            .chain(after.as_object().into_iter().flatten().map(|(key, _)| key)) {
                            if before.get(key) != after.get(key) {
                                if let Some(value) = after.get(key) {
                                    parsed.insert(key.clone(), value.clone());
                                } else {
                                    parsed.remove(key);
                                }
                            }
                        }
                        if parsed.get("name").and_then(Value::as_str).is_none_or(|name| name.trim().is_empty()) {
                            error.set(Some("Enter a name.".into()));
                            return;
                        }
                        let current = collection.get_untracked();
                        if current != original {
                            error.set(Some("The collection has changed. Reopen the editor to continue.".into()));
                            return;
                        }
                        let (_, mut list) = current;
                        let Some(entries) = list.as_array_mut() else {
                            error.set(Some(format!("The {title} collection must be a JSON array.")));
                            return;
                        };
                        let parsed = Value::Object(parsed);
                        match index {
                            Some(index) => {
                                let Some(entry) = entries.get_mut(index) else {
                                    error.set(Some("The selected entry is unavailable.".into()));
                                    return;
                                };
                                *entry = parsed;
                            }
                            None => entries.push(parsed),
                        }
                        match write.run(list) {
                            Ok(()) => editing.set(None),
                            Err(message) => error.set(Some(message.into())),
                        }
                    }>
                        <fieldset class="tc-configurator-inputs" disabled=move || !editor.editable.get()>
                            <div class="tc-phase-form">{ui::form_fields(fields.get_value(), draft)}</div>
                            <details><summary>"Advanced properties (JSON)"</summary>
                                <label class="tc-phase-field">"JSON properties"
                                    <textarea rows="10" prop:value=move || json_text.get()
                                        on:input=move |ev| json_text.set(event_target_value(&ev)) />
                                </label>
                            </details>
                            {move || error.get().map(|error| view! { <p role="alert">{error}</p> })}
                            <button type="submit" class="tc-btn tc-btn-primary">"Apply"</button>
                        </fieldset>
                        <button type="button" class="tc-btn" on:click=move |_| editing.set(None)>"Cancel"</button>
                    </form>
                </ui::DialogPanel>
            }
        })}
    }
}

fn scope_picker(editor: DocumentEditor, scope: RwSignal<String>) -> AnyView {
    Effect::new(move |_| {
        let selected = scope.get();
        if !editor
            .document
            .with(|doc| !selected.starts_with("item:") || scope_document(doc, &selected).is_some())
        {
            scope.set("project".to_owned());
        }
    });
    view! {
        <label class="tc-phase-field">"Scope"
            <select prop:value=move || scope.get() on:change=move |ev| scope.set(event_target_value(&ev))>
                <option value="project">"Project"</option><option value="group">"Group"</option>
                {move || editor.document.with(|doc| values(&doc["item_tables"]).iter().filter_map(|table| {
                    let name = table["name"].as_str()?;
                    Some(view! { <option value=format!("item:{name}")>{format!("Item · {name}")}</option> })
                }).collect_view())}
            </select>
        </label>
    }.into_any()
}

fn scope_document<'a>(doc: &'a Value, scope: &str) -> Option<&'a Value> {
    match scope.strip_prefix("item:") {
        Some(name) => values(&doc["item_tables"])
            .iter()
            .find(|item| item["name"] == name),
        None => doc.get(scope),
    }
}

fn scope_document_mut<'a>(doc: &'a mut Value, scope: &str) -> Option<&'a mut Value> {
    match scope.strip_prefix("item:") {
        Some(name) => doc
            .get_mut("item_tables")?
            .as_array_mut()?
            .iter_mut()
            .find(|item| item["name"] == name),
        None => {
            let part = doc
                .as_object_mut()?
                .entry(scope)
                .or_insert_with(|| json!({}));
            if part.is_null() {
                *part = json!({});
            }
            part.is_object().then_some(part)
        }
    }
}

#[component]
fn FormulaEditor(editor: DocumentEditor, active: Signal<bool>) -> impl IntoView {
    let scope = RwSignal::new("project".to_owned());
    let source = RwSignal::new(String::new());
    let name = RwSignal::new(String::new());
    let template = RwSignal::new(false);
    let locals = RwSignal::new(String::new());
    let result = RwSignal::new(None::<ExpressionCheckResult>);
    let checked = RwSignal::new(None::<(String, Value, String, bool, String)>);
    let snapshot = move || {
        (
            scope.get(),
            editor.document.get(),
            source.get(),
            template.get(),
            locals.get(),
        )
    };
    let validated = move || {
        checked.with(|check| check.as_ref().is_some_and(|check| *check == snapshot()))
            && result.with(|value| value.as_ref().is_some_and(|value| value.ok))
    };
    let mutation = ui::Mutation::new(RwSignal::new(0));
    view! {
        {scope_picker(editor, scope)}
        <ul>{move || editor.document.with(|doc| scope_document(doc, &scope.get())
            .map(|part| values(&part["computed"])).unwrap_or_default().iter().map(|entry| {
                let field = display(&entry["name"]);
                let expr = display(&entry["expr"]);
                view! { <li><button type="button" class="tc-btn" on:click=move |_| {
                    name.set(field.clone()); source.set(expr.clone()); template.set(false);
                }>{display(&entry["name"])}</button></li> }
            }).collect_view())}</ul>
        <div class="tc-phase-form">
            <label class="tc-phase-field">"Computed value name"
                <input prop:value=move || name.get() on:input=move |ev| name.set(event_target_value(&ev)) />
            </label>
            <label class="tc-phase-field">"Formula"
                <textarea prop:value=move || source.get() on:input=move |ev| source.set(event_target_value(&ev)) />
            </label>
            <label class="tc-phase-field">"Extra names (comma separated)"
                <input prop:value=move || locals.get() on:input=move |ev| locals.set(event_target_value(&ev)) />
            </label>
            <label><input type="checkbox" prop:checked=move || template.get()
                on:change=move |ev| template.set(event_target_checked(&ev)) />"Check as template"</label>
        </div>
        <div class="tc-phase-actions">
            <button type="button" class="tc-btn" disabled=move || mutation.pending.get() || source.with(|s| s.trim().is_empty())
                on:click=move |_| {
                    let snapshot = snapshot();
                    let (scope, definition, source, template, locals) = snapshot.clone();
                    let table = scope.strip_prefix("item:").map(str::to_owned);
                    let input = ExpressionCheckInput {
                        scope: Some(if table.is_some() { RuleScope::Item } else if scope == "group" { RuleScope::Group } else { RuleScope::Project }),
                        definition: Some(definition), source, template: Some(template), table,
                        locals: Some(locals.split(',').map(str::trim).filter(|name| !name.is_empty()).map(str::to_owned).collect()),
                    };
                    mutation.run(move |api| async move { api.check_configurator_expression(&input).await },
                        move |response| { checked.set(Some(snapshot)); result.set(Some(response)); Ok(()) });
                }>"Check formula"</button>
            <button type="button" class="tc-btn" disabled=move || !editor.editable.get() || !validated()
                || template.get() || locals.with(|locals| !locals.trim().is_empty()) || name.with(|name| name.trim().is_empty())
                on:click=move |_| editor.document.update(|doc| {
                    if let Some(part) = scope_document_mut(doc, &scope.get_untracked()) {
                        let key = name.get_untracked().trim().to_owned();
                        let expr = source.get_untracked();
                        let mut computed = values(&part["computed"]).to_vec();
                        if let Some(entry) = computed.iter_mut().find(|entry| entry["name"] == key) {
                            entry["expr"] = Value::String(expr);
                        } else {
                            computed.push(json!({"name":key,"expr":expr}));
                        }
                        part["computed"] = Value::Array(computed);
                    }
                })>"Apply formula"</button>
        </div>
        <ui::Status mutation=mutation />
        {move || checked.with(|check| check.as_ref().is_some_and(|check| *check == snapshot()))
            .then(|| result.get()).flatten().map(|result| if result.ok {
                view! { <p role="status">{format!("Valid formula · {}", result.kind)}</p> }.into_any()
            } else {
                view! { <ul aria-label="Formula errors">{result.errors.into_iter().map(|error| view! {
                    <li>{format!("{}–{}: {}", error.start, error.end, error.message)}</li>
                }).collect_view()}</ul> }.into_any()
            })}
        <Show when=move || active.get()><FunctionReference /></Show>
    }
}

#[component]
fn FunctionReference() -> impl IntoView {
    let functions = ui::load(RwSignal::new(0), |api| async move {
        api.list_configurator_functions().await
    });
    view! {
        <details><summary>"Function reference"</summary>
            {ui::loaded(functions, |functions| ui::table(&["Function", "Description"],
                functions.into_iter().map(|function| vec![ui::text(function.usage), ui::text(function.description)]).collect(),
                "No functions."))}
        </details>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_purchase_price_option_is_set_and_cleared_in_the_document() {
        let mut doc = json!({ "name": "x" });
        assert!(!reads_purchase_prices(&doc));
        set_purchase_prices(&mut doc, true);
        assert_eq!(doc["catalog"], json!({ "purchase_prices": true }));
        assert!(reads_purchase_prices(&doc));
        set_purchase_prices(&mut doc, false);
        assert_eq!(doc, json!({ "name": "x" }));
    }
}
