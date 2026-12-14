//! Product configurator runner and revision builder.

mod builder;
pub use builder::{ConfiguratorBuilder, ConfiguratorModel, ConfiguratorRevision};

use leptos::prelude::*;
use leptos_router::hooks::use_navigate;
use serde_json::{json, Value};
use tradocraft_api_client::configurator::*;
use uuid::Uuid;

use super::phase2 as ui;
use crate::components::async_ops::{spawn_api, RequestGuard};
use crate::state::AppContext;

fn values(value: &Value) -> &[Value] {
    value.as_array().map_or(&[], Vec::as_slice)
}

fn label(value: &Value) -> String {
    value["label"]
        .as_str()
        .filter(|s| !s.is_empty())
        .or_else(|| value["name"].as_str())
        .unwrap_or_default()
        .into()
}

fn display(value: &Value) -> String {
    match value {
        Value::Null => String::new(),
        Value::String(value) => value.clone(),
        other => other.to_string(),
    }
}

#[component]
pub fn ConfiguratorPage() -> impl IntoView {
    view! {
        <h1 class="tc-page-title">"Configurator"</h1>
        <Show when=|| ui::can("configurator.design")>
            {ui::link("Configurator builder", "/configurator/builder")}
        </Show>
        <Show when=|| ui::can("configurator.use")><RunnerList /></Show>
    }
}

#[component]
fn RunnerList() -> impl IntoView {
    let reload = RwSignal::new(0);
    let models = ui::load(
        reload,
        |api| async move { api.list_configurator_models().await },
    );
    let saved = ui::load(reload, |api| async move {
        api.list_configurations(&Default::default()).await
    });
    let selected = RwSignal::new(None::<Uuid>);
    view! {
        <section class="tc-card">
            <h2>"Start a configuration"</h2>
            {ui::loaded(models, move |models| view! {
                <label class="tc-phase-field">"Model"
                    <select on:change=move |ev| selected.set(event_target_value(&ev).parse().ok())>
                        <option value="">"Select a model"</option>
                        {models.into_iter().filter_map(|model| {
                            let id = model.active_revision_id.filter(|_| model.active)?;
                            Some(view! { <option value=id.to_string()>{model.name}</option> })
                        }).collect_view()}
                    </select>
                </label>
            }.into_any())}
            <For each=move || selected.get().into_iter() key=|id| *id
                children=move |id| view! { <RunnerLoader revision_id=Some(id) configuration_id=None /> } />
        </section>
        <section class="tc-card">
            <h2>"Saved configurations"</h2>
            {ui::loaded(saved, |rows| ui::table(&["Name", "Model", "Customer", "Quotation"],
                rows.into_iter().map(|row| vec![
                    ui::link(row.name, &format!("/configurator/configurations/{}", row.id)),
                    ui::text(row.model_name), ui::text(row.customer_name.unwrap_or_default()),
                    ui::text(row.quotation_number.unwrap_or_default()),
                ]).collect(), "No saved configurations."))}
        </section>
    }
}

#[component]
pub fn SavedConfiguration() -> impl IntoView {
    let id = ui::record_id();
    view! {
        {ui::link("Configurator", "/configurator")}
        <For each=move || id.get().into_iter() key=|id| *id
            children=move |id| view! { <RunnerLoader revision_id=None configuration_id=Some(id) /> } />
        <Show when=move || id.get().is_none()><p role="alert">"Invalid configuration ID."</p></Show>
    }
}

#[component]
fn RunnerLoader(revision_id: Option<Uuid>, configuration_id: Option<Uuid>) -> impl IntoView {
    let data = ui::load(RwSignal::new(0), move |api| async move {
        let saved = match configuration_id {
            Some(id) => Some(api.get_configuration(id).await?),
            None => None,
        };
        let id = saved
            .as_ref()
            .map(|row| row.revision_id)
            .or(revision_id)
            .ok_or_else(|| {
                tradocraft_api_client::ApiError::InvalidConfig("Select a model.".into())
            })?;
        Ok((api.get_configurator_revision(id).await?, saved))
    });
    ui::loaded(data, |(revision, saved)| {
        view! { <Runner revision saved /> }.into_any()
    })
}

#[component]
fn Runner(revision: Revision, saved: Option<Configuration>) -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let navigate = StoredValue::new_local(use_navigate());
    let id = saved.as_ref().map(|row| row.id);
    let revision_id = revision.id;
    let saved_inputs = saved
        .as_ref()
        .map(|row| row.inputs.clone())
        .unwrap_or_default();
    let original = RwSignal::new(saved_inputs.clone());
    let inputs = RwSignal::new(saved_inputs);
    let name = RwSignal::new(
        saved
            .as_ref()
            .map(|row| row.name.clone())
            .unwrap_or_else(|| revision.model_name.clone()),
    );
    let customer = RwSignal::new(json!({
        "customer_id": saved.as_ref().and_then(|row| row.customer_id),
    }));
    let customer_name = saved
        .as_ref()
        .and_then(|row| row.customer_id.zip(row.customer_name.clone()));
    let read_customer = move || {
        customer.with(|value| {
            value["customer_id"]
                .as_str()
                .and_then(|id| id.parse::<Uuid>().ok())
        })
    };
    let saved_metadata = RwSignal::new((name.get_untracked(), untrack(read_customer)));
    let is_clean = move || {
        inputs.with(|input| original.with(|before| input == before))
            && saved_metadata.with(|(before, previous)| {
                name.with(|name| name == before) && read_customer() == *previous
            })
    };
    let quote = RwSignal::new(saved.and_then(|row| row.quotation_id.zip(row.quotation_number)));
    let definition = revision.definition;
    let editors = RunnerFields::new(inputs);
    let evaluation_error = RwSignal::new(None::<String>);
    let evaluating = RwSignal::new(true);
    let requests = RequestGuard::new();
    Effect::new(move |_| {
        let input = inputs.get();
        ctx.session.track();
        let token = requests.bump();
        evaluation_error.set(None);
        evaluating.set(true);
        let run = move || {
            if !requests.is_current(token) || inputs.with_untracked(|current| *current != input) {
                return;
            }
            let evaluated_inputs = input.clone();
            spawn_api(
                ctx,
                move |api| async move {
                    api.evaluate_configuration(revision_id, &Default::default(), &input)
                        .await
                },
                move |response| {
                    if !requests.is_current(token)
                        || inputs.with_untracked(|current| *current != evaluated_inputs)
                    {
                        return;
                    }
                    evaluating.set(false);
                    match response {
                        Ok(result) => {
                            evaluation_error.set(None);
                            editors.evaluated.set(Some((evaluated_inputs, result)));
                        }
                        Err(error) => evaluation_error.set(Some(error.to_string())),
                    }
                },
            );
        };
        #[cfg(target_arch = "wasm32")]
        leptos::leptos_dom::helpers::set_timeout(run, std::time::Duration::from_millis(250));
        #[cfg(not(target_arch = "wasm32"))]
        run();
    });
    let mutation = ui::Mutation::new(RwSignal::new(0));
    let can_quote = move || {
        is_clean()
            && read_customer().is_some()
            && !mutation.pending.get()
            && !evaluating.get()
            && evaluation_error.with(Option::is_none)
            && editors.with_evaluation(|result| {
                result.is_some_and(|evaluation| {
                    !evaluation.lines.is_empty()
                        && !evaluation
                            .issues
                            .iter()
                            .any(|issue| issue.severity == IssueSeverity::Error)
                })
            })
    };
    let project = render_fields(
        values(&definition["project"]["fields"]),
        Scope::Project,
        editors,
    );
    let group_fields = StoredValue::new(values(&definition["group"]["fields"]).to_vec());
    let tables = values(&definition["item_tables"])
        .iter()
        .cloned()
        .map(|table| {
            view! { <ItemTable table editors /> }
        })
        .collect_view();
    let quote_open = RwSignal::new(false);
    let quote_values = RwSignal::new(json!({"purpose":"installation"}));
    let title = revision.model_name;
    view! {
        <h2>{title}" · Revision "{revision.revision}</h2>
        <Status mutation=mutation />
        <form on:submit=move |ev| {
            ev.prevent_default();
            let input = ConfigurationInput {
                name: Some(name.get_untracked()), customer_id: read_customer(),
                inputs: Some(inputs.get_untracked()), revision_id: id.is_none().then_some(revision_id),
                ..Default::default()
            };
            mutation.run(move |api| async move {
                match id { Some(id) => api.update_configuration(id, &input).await, None => api.create_configuration(&input).await }
            }, move |saved| {
                original.set(saved.inputs);
                saved_metadata.set((saved.name, saved.customer_id));
                if id.is_none() {
                    navigate.with_value(|go| go(&format!("/configurator/configurations/{}", saved.id), Default::default()));
                } else {
                    mutation.saved("Configuration saved.");
                }
                Ok(())
            });
        }>
            <fieldset class="tc-configurator-inputs" disabled=move || id.is_none() && mutation.pending.get()>
                <div class="tc-phase-form">
                    <label class="tc-phase-field">"Configuration name"
                        <input required prop:value=move || name.get() on:input=move |ev| name.set(event_target_value(&ev)) />
                    </label>
                    {ui::form_fields(vec![ui::Field::lookup("customer_id", "Customer", ui::Lookup::Customer,
                        customer_name.into_iter().collect())], customer)}
                </div>
                <fieldset><legend>"Project"</legend>
                    <div class="tc-phase-form">{project}</div>
                    <ComputedValues editors scope=Scope::Project />
                </fieldset>
                {tables}
                <For each=move || editors.group_names()
                    key=Clone::clone
                    children=move |name: String| {
                        let scope = Scope::Group(name.clone());
                        let fields = group_fields.with_value(|fields| render_fields(fields, scope.clone(), editors));
                        view! { <fieldset><legend>{name}</legend><div class="tc-phase-form">{fields}</div>
                            <ComputedValues editors scope />
                        </fieldset> }
                    } />
            </fieldset>
            <div class="tc-phase-actions">
                <button type="submit" class="tc-btn tc-btn-primary" disabled=move || mutation.pending.get()>"Save configuration"</button>
                {id.filter(|_| ui::can("quotations.write")).map(|_| view! { <button type="button" class="tc-btn"
                    disabled=move || !can_quote()
                    on:click=move |_| quote_open.set(true)>"Convert to quotation"</button> })}
                {move || quote.get().map(|(id, number)| ui::link(number, &format!("/quotations/{id}")))}
            </div>
        </form>
        {id.map(|id| view! {
            <ui::DialogPanel title="Convert to quotation" open=Signal::derive(move || quote_open.get())
                on_close=Callback::new(move |()| { if !mutation.pending.get_untracked() { quote_open.set(false); } })>
                <h2>"Convert to quotation"</h2>
                <Status mutation=mutation />
                <form on:submit=move |ev| {
                    ev.prevent_default();
                    let input = quote_values.get_untracked();
                    mutation.run(move |api| async move {
                        api.quote_configuration(id, &ui::decode(input)?).await
                    }, move |result| {
                        quote.set(Some((result.quotation.id, result.quotation.number)));
                        quote_open.set(false);
                        mutation.saved("Quotation saved.");
                        Ok(())
                    });
                }>
                    <div class="tc-phase-form">{ui::form_fields(vec![
                        ui::Field::select("purpose", "Purpose", [("installation", "Installation"), ("stock", "Stock")]),
                        ui::Field::new("valid_days", "Valid days", ui::FieldType::Integer),
                        ui::Field::new("notes", "Notes", ui::FieldType::Multiline),
                    ], quote_values)}</div>
                    <button type="submit" class="tc-btn tc-btn-primary" disabled=move || mutation.pending.get()>"Create quotation"</button>
                    <button type="button" class="tc-btn" disabled=move || mutation.pending.get() on:click=move |_| quote_open.set(false)>"Cancel"</button>
                </form>
            </ui::DialogPanel>
        })}
        <section class="tc-card">
            <h3>"Evaluation"</h3>
            <Show when=move || evaluating.get()><p role="status">"Evaluating…"</p></Show>
            {move || evaluation_error.get().map(|error| view! { <p role="alert" class="tc-alert-error">{error}</p> })}
            {move || editors.with_evaluation(|result| result.cloned()).map(|result| view! {
                {(!result.solutions.is_empty()).then(|| view! {
                    <div class="tc-toolbar" data-target="configurator-solutions" role="group" aria-label="Solutions">
                        {result.solutions.iter().map(|solution| {
                            let id = solution.id.clone();
                            let text = solution_text(solution);
                            view! {
                                <button type="button"
                                    class=if solution.selected { "tc-btn tc-btn-primary tc-btn-sm" } else { "tc-btn tc-btn-sm" }
                                    aria-pressed=solution.selected.to_string()
                                    disabled=!solution.applicable && !solution.selected
                                    on:click=move |_| inputs.update(|input| input.solution = Some(id.clone()))>
                                    {text}
                                </button>
                            }
                        }).collect_view()}
                    </div>
                })}
                <ul>{result.issues.into_iter().map(|issue| view! {
                    <li>{issue.scope}" — "{issue.message}</li>
                }).collect_view()}</ul>
                {ui::table(&["Product", "Quantity", "Comment"], output_rows(result.lines, 0), "No products yet.")}
            })}
        </section>
    }
}

use ui::Status;

/// A solution as its button names it: label, score, whether it is recommended or does not fit.
fn solution_text(solution: &SolutionResult) -> String {
    let mut text = solution.label.clone();
    if let Some(score) = &solution.score {
        text.push_str(&format!(" ({score})"));
    }
    if solution.recommended {
        text.push_str(" · recommended");
    }
    if !solution.applicable {
        text.push_str(" · does not fit");
    } else if solution.errors > 0 {
        text.push_str(&format!(" · {} error(s)", solution.errors));
    }
    text
}

fn output_rows(lines: Vec<Line>, depth: usize) -> Vec<Vec<AnyView>> {
    let mut rows = Vec::new();
    for line in lines {
        let name = line
            .product_name
            .map_or(line.code.clone(), |name| format!("{} · {name}", line.code));
        rows.push(vec![
            ui::text(format!("{}{name}", "↳ ".repeat(depth))),
            ui::text(line.quantity),
            ui::text(line.comment.or(line.description).unwrap_or_default()),
        ]);
        rows.extend(output_rows(line.children, depth + 1));
    }
    rows
}

#[derive(Clone)]
enum Scope {
    Project,
    Group(String),
    Item(String, usize),
}

impl Scope {
    fn input<'a>(&self, inputs: &'a Inputs) -> Option<&'a FieldValues> {
        match self {
            Self::Project => Some(&inputs.project),
            Self::Group(name) => inputs.groups.get(name),
            Self::Item(table, row) => inputs.items.get(table)?.get(*row),
        }
    }

    fn set(&self, inputs: &mut Inputs, key: &str, value: Value) {
        let values = match self {
            Self::Project => &mut inputs.project,
            Self::Group(name) => inputs.groups.entry(name.clone()).or_default(),
            Self::Item(table, row) => {
                let Some(values) = inputs
                    .items
                    .get_mut(table)
                    .and_then(|items| items.get_mut(*row))
                else {
                    return;
                };
                values
            }
        };
        if value.is_null() {
            values.remove(key);
        } else {
            values.insert(key.into(), value);
        }
    }

    fn results<'a>(&self, result: &'a Evaluation) -> Option<&'a [ValueResult]> {
        Some(match self {
            Self::Project => &result.project,
            Self::Group(name) => {
                &result
                    .groups
                    .iter()
                    .find(|group| group.name == *name)?
                    .values
            }
            Self::Item(table, row) => {
                &result
                    .items
                    .iter()
                    .find(|item| item.table == *table)?
                    .rows
                    .get(*row)?
                    .values
            }
        })
    }
}

#[derive(Clone, Copy)]
struct RunnerFields {
    inputs: RwSignal<Inputs>,
    evaluated: RwSignal<Option<(Inputs, Evaluation)>>,
    evaluation_is_current: Memo<bool>,
}

impl RunnerFields {
    fn new(inputs: RwSignal<Inputs>) -> Self {
        let evaluated = RwSignal::new(None::<(Inputs, Evaluation)>);
        let evaluation_is_current = Memo::new(move |_| {
            evaluated.with(|snapshot| {
                inputs.with(|current| {
                    snapshot
                        .as_ref()
                        .is_some_and(|(evaluated, _)| evaluated == current)
                })
            })
        });
        Self {
            inputs,
            evaluated,
            evaluation_is_current,
        }
    }

    /// Membership depends on item rows. Keep groups mounted while editing their own fields.
    fn group_names(self) -> Vec<String> {
        self.evaluated.with(|snapshot| {
            let groups = snapshot
                .as_ref()
                .filter(|(evaluated, _)| {
                    self.inputs.with(|current| current.items == evaluated.items)
                })
                .map(|(_, evaluation)| &evaluation.groups);
            groups
                .into_iter()
                .flatten()
                .map(|group| group.name.clone())
                .collect()
        })
    }

    fn with_evaluation<T>(self, read: impl FnOnce(Option<&Evaluation>) -> T) -> T {
        if self.evaluation_is_current.get() {
            self.evaluated
                .with(|evaluated| read(evaluated.as_ref().map(|(_, result)| result)))
        } else {
            read(None)
        }
    }
}

#[component]
fn ComputedValues(editors: RunnerFields, scope: Scope) -> impl IntoView {
    move || {
        editors.with_evaluation(|result| {
            result
                .and_then(|result| scope.results(result))
                .unwrap_or_default()
                .iter()
                .filter(|value| value.kind == "computed" && value.visible)
                .map(|value| {
                    view! {
                        <p><strong>{value.name.clone()}</strong>" "{display(&value.value)}</p>
                    }
                })
                .collect_view()
        })
    }
}

fn render_fields(fields: &[Value], scope: Scope, editors: RunnerFields) -> AnyView {
    let mut fields = fields.to_vec();
    fields.sort_by_key(|field| field["layout"]["order"].as_i64().unwrap_or_default());
    fields
        .into_iter()
        .map(|field| view! { <DynamicField field scope=scope.clone() editors /> })
        .collect_view()
        .into_any()
}

#[component]
fn DynamicField(field: Value, scope: Scope, editors: RunnerFields) -> impl IntoView {
    let name = field["name"].as_str().unwrap_or_default().to_owned();
    let title = label(&field);
    let kind = field["type"].as_str().unwrap_or_default();
    let step = if kind == "integer" { "1" } else { "any" };
    let scope = StoredValue::new(scope);
    let name = StoredValue::new(name);
    let definition = StoredValue::new(field.clone());
    let result = Memo::new(move |_| {
        editors
            .with_evaluation(|evaluation| {
                scope.with_value(|scope| {
                    name.with_value(|name| {
                        scope
                            .results(evaluation?)?
                            .iter()
                            .find(|value| value.name == *name)
                            .cloned()
                    })
                })
            })
            .map(|report| (report.value, report.options, report.visible, report.enabled))
    });
    let current = move || {
        editors
            .inputs
            .with(|inputs| {
                scope.with_value(|scope| {
                    name.with_value(|name| {
                        scope
                            .input(inputs)
                            .and_then(|values| values.get(name))
                            .cloned()
                    })
                })
            })
            .or_else(|| result.with(|result| result.as_ref().map(|(value, ..)| value.clone())))
            .unwrap_or_else(|| definition.with_value(|field| field["default"].clone()))
    };
    let set = move |value| {
        editors.inputs.update(|inputs| {
            scope.with_value(|scope| name.with_value(|name| scope.set(inputs, name, value)))
        })
    };
    let disabled =
        move || result.with(|result| result.as_ref().is_some_and(|(_, _, _, enabled)| !enabled));
    let control = match kind {
        "boolean" => view! { <input type="checkbox" disabled=disabled
        prop:checked=move || current().as_bool().unwrap_or_default()
        on:change=move |ev| set(Value::Bool(event_target_checked(&ev))) /> }
        .into_any(),
        "choice" | "product" => {
            let options = Memo::new(move |_| {
                let allowed = result
                    .with(|result| result.as_ref().and_then(|(_, options, ..)| options.clone()));
                definition.with_value(|field| {
                    let declared = values(&field["options"]);
                    allowed
                        .unwrap_or_else(|| {
                            declared
                                .iter()
                                .map(|option| option["value"].clone())
                                .collect()
                        })
                        .into_iter()
                        .map(|value| {
                            let label = declared
                                .iter()
                                .find(|option| option["value"] == value)
                                .map(label)
                                .filter(|label| !label.is_empty())
                                .unwrap_or_else(|| display(&value));
                            (value, label)
                        })
                        .collect::<Vec<_>>()
                })
            });
            view! { <select disabled=disabled prop:value=move || {
                    let value = current();
                    if value.is_null() { String::new() } else { value.to_string() }
                }
                on:change=move |ev| set(serde_json::from_str(&event_target_value(&ev)).unwrap_or(Value::Null))>
                <option value="">"Select…"</option>
                {move || options.get().into_iter().map(|(value, label)| {
                    let key = value.to_string();
                    view! { <option value=key prop:selected=move || current() == value>{label}</option> }
                }).collect_view()}
            </select> }.into_any()
        }
        _ => {
            view! { <input type=if matches!(kind, "number" | "integer") { "number" } else { "text" }
            step=step disabled=disabled prop:value=move || display(&current())
            on:input=move |ev| {
                let value = event_target_value(&ev);
                set(if value.is_empty() { Value::Null } else { Value::String(value) });
            } /> }
            .into_any()
        }
    };
    let suffix = field["unit"].as_str().map(|unit| format!(" ({unit})"));
    let help = field["help"]
        .as_str()
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    view! {
        <label class="tc-phase-field"
            style:display=move || result.with(|value| value.as_ref().and_then(|(_, _, visible, _)| (!visible).then_some("none")))>
            <span>{title}{suffix}</span>{control}{help.map(|help| view! { <small>{help}</small> })}
        </label>
    }
}

#[component]
fn ItemTable(table: Value, editors: RunnerFields) -> impl IntoView {
    let key = StoredValue::new(table["name"].as_str().unwrap_or_default().to_owned());
    let minimum = table["min_rows"].as_u64().unwrap_or_default() as usize;
    let maximum = table["max_rows"].as_u64().unwrap_or(1000) as usize;
    let title = label(&table);
    let fields = StoredValue::new(values(&table["fields"]).to_vec());
    let count = move || {
        editors
            .inputs
            .with(|inputs| key.with_value(|key| inputs.items.get(key).map_or(0, Vec::len)))
    };
    if untrack(count) < minimum {
        editors.inputs.update(|inputs| {
            inputs
                .items
                .entry(key.get_value())
                .or_default()
                .resize_with(minimum, Default::default)
        });
    }
    view! {
        <fieldset><legend>{title}</legend>
            <For each={move || (0..count()).collect::<Vec<_>>()} key=|row| *row
                children=move |row| {
                    let scope = Scope::Item(key.get_value(), row);
                    let controls = fields.with_value(|fields| render_fields(fields, scope.clone(), editors));
                    view! {
                        <fieldset><legend>{format!("Row {}", row + 1)}</legend>
                            <div class="tc-phase-form">{controls}</div>
                            <ComputedValues editors scope />
                            <button type="button" class="tc-btn" disabled={move || count() <= minimum}
                                on:click=move |_| editors.inputs.update(|inputs| {
                                    let table = key.get_value();
                                    if let Some(rows) = inputs.items.get_mut(&table)
                                        && row < rows.len() { rows.remove(row); }
                                    inputs.pins.retain_mut(|pin| {
                                        if pin.table.as_deref() != Some(&table) { return true; }
                                        match pin.row {
                                            Some(index) if index == row => false,
                                            Some(index) if index > row => { pin.row = Some(index - 1); true },
                                            _ => true,
                                        }
                                    });
                                })>"Remove row"</button>
                        </fieldset>
                    }
                } />
            <button type="button" class="tc-btn" disabled={move || count() >= maximum}
                on:click=move |_| editors.inputs.update(|inputs| inputs.items.entry(key.get_value()).or_default().push(Default::default()))>
                "Add row"
            </button>
        </fieldset>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evaluation_and_group_membership_invalidate_after_input_changes() {
        Owner::new().with(|| {
            let mut evaluated_inputs = Inputs::default();
            evaluated_inputs
                .items
                .insert("table".into(), vec![FieldValues::default()]);
            let inputs = RwSignal::new(evaluated_inputs.clone());
            let editors = RunnerFields::new(inputs);
            editors.evaluated.set(Some((
                evaluated_inputs,
                Evaluation {
                    groups: vec![GroupResult {
                        name: "group".into(),
                        values: vec![],
                    }],
                    issues: vec![],
                    items: vec![],
                    lines: vec![],
                    project: vec![],
                    steps: 0,
                    solution: None,
                    solutions: vec![],
                },
            )));
            assert!(editors.with_evaluation(|evaluation| evaluation.is_some()));
            assert_eq!(editors.group_names(), ["group"]);

            inputs.update(|input| {
                Scope::Group("group".into()).set(input, "label", json!("edited"));
            });
            assert!(editors.with_evaluation(|evaluation| evaluation.is_none()));
            assert_eq!(editors.group_names(), ["group"]);

            inputs.update(|input| input.items.clear());
            assert!(editors.group_names().is_empty());
        });
    }

    #[test]
    fn a_solution_button_names_score_and_state() {
        let solution = |applicable, recommended, errors, score: Option<&str>| SolutionResult {
            id: "a".into(),
            label: "Light".into(),
            applicable,
            score: score.map(str::to_string),
            recommended,
            selected: false,
            errors,
            lines: vec![],
            issues: vec![],
        };
        assert_eq!(
            solution_text(&solution(true, true, 0, Some("600"))),
            "Light (600) · recommended"
        );
        assert_eq!(
            solution_text(&solution(false, false, 2, None)),
            "Light · does not fit"
        );
        assert_eq!(
            solution_text(&solution(true, false, 2, None)),
            "Light · 2 error(s)"
        );
    }
}
