//! Saved reports, catalog-driven builder and scheduled delivery.

mod schedules;
pub use schedules::ReportSchedules;

use leptos::prelude::*;
use leptos_router::hooks::use_navigate;
use serde_json::{json, Value};
use tradocraft_api_client::reports::*;
use uuid::Uuid;

use super::phase2::{self as ui, Field, FieldType};
use crate::components::async_ops::{set_alive, spawn_api};
use crate::components::files::save_file;
use crate::i18n::I18n;
use crate::state::AppContext;

const PAGE_SIZE: i64 = 100;
const SUMMARIES: [(&str, &str); 5] = [
    ("count", "Count"),
    ("sum", "Sum"),
    ("avg", "Average"),
    ("min", "Minimum"),
    ("max", "Maximum"),
];
const BUCKETS: [(&str, &str); 3] = [("day", "Day"), ("month", "Month"), ("year", "Year")];

fn report_path(id: Uuid) -> String {
    format!("/reports/{id}")
}

#[component]
pub fn ReportsPage() -> impl IntoView {
    let data = ui::load(
        RwSignal::new(0),
        |api| async move { api.list_reports().await },
    );
    view! {
        <h1 class="tc-page-title">"Reports"</h1>
        <div class="tc-phase-actions">
            <Show when=|| ui::can("reports.write")>{ui::link("New report", "/reports/new")}</Show>
            <Show when=|| ui::can("reports.schedule")>{ui::link("Schedules", "/reports/schedules")}</Show>
        </div>
        {ui::loaded(data, |rows| ui::table(&["Report", "Object", "Owner", "Access"],
            rows.into_iter().map(|row| vec![ui::link(row.name, &report_path(row.id)), ui::text(row.object),
                ui::text(row.owner_name), ui::text(if row.shared { "Shared" } else { "Private" }),
            ]).collect(), "No saved reports."))}
    }
}

#[component]
pub fn ReportDetail() -> impl IntoView {
    let id = ui::record_id();
    view! {
        {ui::link("Reports", "/reports")}
        <For each=move || id.get().into_iter() key=|id| *id children=|id| view! { <ReportLoader id /> } />
        <Show when=move || id.get().is_none()><p role="alert">"Invalid report ID."</p></Show>
    }
}

#[component]
fn ReportLoader(id: Uuid) -> impl IntoView {
    let data = ui::load(RwSignal::new(0), move |api| async move {
        api.get_report(id).await
    });
    ui::loaded(data, |report| view! { <ReportResult report /> }.into_any())
}

fn may_edit(report: &SavedReport) -> bool {
    let ctx = expect_context::<AppContext>();
    ui::can("reports.write")
        && (report.mine
            || ctx.session.with(|session| {
                session
                    .as_ref()
                    .is_some_and(|session| session.me.roles.iter().any(|role| role == "admin"))
            }))
}

/// The language of the names and headings: that of the interface, also when it is changed here.
fn interface_language() -> Signal<String> {
    match use_context::<I18n>() {
        Some(i18n) => i18n.language.into(),
        None => Signal::stored("en".into()),
    }
}

#[component]
fn ReportResult(report: SavedReport) -> impl IntoView {
    let id = report.id;
    let may_edit = may_edit(&report);
    let offset = RwSignal::new(0);
    let reload = RwSignal::new(0);
    let as_of = StoredValue::new(None::<String>);
    let language = interface_language();
    let mutation = ui::Mutation::new(RwSignal::new(0));
    let data = ui::load(reload, move |api| {
        let params = RunReportParams {
            limit: Some(PAGE_SIZE),
            offset: Some(offset.get()),
            as_of: as_of.get_value(),
            language: Some(language.get()),
        };
        async move { api.run_report(id, &params).await }
    });
    Effect::new(move |_| {
        if let Some(Ok(result)) = data.get() {
            as_of.set_value(Some(result.as_of.to_string()));
        }
    });
    let navigate = StoredValue::new_local(use_navigate());
    let delete_open = RwSignal::new(false);
    view! {
        <h1 class="tc-page-title">{report.name}</h1><p>{report.description}</p>
        <ui::Status mutation=mutation />
        <div class="tc-phase-actions">
            <button type="button" class="tc-btn" on:click=move |_| {
                as_of.set_value(None); offset.set(0); reload.update(|value| *value += 1);
            }>"Run report"</button>
            {may_edit.then(|| ui::link("Edit report", &format!("/reports/{id}/edit")))}
            {may_edit.then(|| view! {
                <button type="button" class="tc-btn" disabled=move || mutation.pending.get()
                    on:click=move |_| delete_open.set(true)>"Delete report"</button>
            })}
            {[
                ("csv", "CSV", "text/csv"),
                ("pdf", "PDF", "application/pdf"),
                ("ods", "ODS", "application/vnd.oasis.opendocument.spreadsheet"),
            ].map(|(format, label, mime)| view! {
                <button type="button" class="tc-btn" disabled=move || mutation.pending.get() || !data.with(|data| matches!(data, Some(Ok(_))))
                    on:click=move |_| {
                        let params = ExportReportParams { format: Some(format.into()), as_of: as_of.get_value(), language: Some(language.get_untracked()) };
                        mutation.run(move |api| async move { api.export_report(id, &params).await },
                            move |bytes| {
                                save_file(&format!("report.{format}"), mime, &bytes)?;
                                mutation.saved("Report downloaded.");
                                Ok(())
                            });
                    }>{format!("Export {label}")}</button>
            }).into_iter().collect_view()}
        </div>
        {ui::loaded(data, move |result| view! {
            {result_table(&result)}
            {ui::pager(offset, PAGE_SIZE, result.total)}
        }.into_any())}
        {may_edit.then(|| view! {
            <ui::DialogPanel title="Delete report" open=Signal::derive(move || delete_open.get())
                on_close=Callback::new(move |()| { if !mutation.pending.get_untracked() { delete_open.set(false); } })>
                <h2>"Delete report?"</h2><ui::Status mutation=mutation />
                <button type="button" class="tc-btn" disabled=move || mutation.pending.get()
                    on:click=move |_| mutation.run(move |api| async move { api.delete_report(id).await },
                        move |()| {
                            navigate.with_value(|go| go("/reports", Default::default()));
                            Ok(())
                        })>"Delete"</button>
                <button type="button" class="tc-btn" disabled=move || mutation.pending.get()
                    on:click=move |_| delete_open.set(false)>"Cancel"</button>
            </ui::DialogPanel>
        })}
    }
}

fn value_text(value: &Value) -> String {
    match value {
        Value::Null => String::new(),
        Value::String(value) => value.clone(),
        other => other.to_string(),
    }
}

fn result_table(result: &ReportRunResult) -> AnyView {
    let labels: Vec<_> = result
        .columns
        .iter()
        .map(|column| column.label.as_str())
        .collect();
    let rows = result
        .rows
        .iter()
        .map(|row| row.iter().map(|cell| ui::text(value_text(cell))).collect())
        .collect();
    let totals = result.totals.as_ref().map(|totals| {
        let summaries = totals
            .iter()
            .zip(&result.columns)
            .filter(|(value, _)| !value.is_null())
            .map(|(value, column)| {
                view! { <dt>{column.label.clone()}</dt><dd>{value_text(value)}</dd> }
            })
            .collect_view();
        view! { <section><h3>"Totals"</h3><dl>{summaries}</dl></section> }
    });
    view! { {ui::table(&labels, rows, "No matching rows.")}{totals} }.into_any()
}

#[component]
pub fn NewReport() -> impl IntoView {
    view! { <ReportEditorLoader id=None /> }
}

#[component]
pub fn EditReport() -> impl IntoView {
    let id = ui::record_id();
    view! {
        <For each=move || id.get().into_iter() key=|id| *id children=|id| view! { <ReportEditorLoader id=Some(id) /> } />
        <Show when=move || id.get().is_none()><p role="alert">"Invalid report ID."</p></Show>
    }
}

#[component]
fn ReportEditorLoader(id: Option<Uuid>) -> impl IntoView {
    let language = interface_language();
    let data = ui::load(RwSignal::new(0), move |api| {
        // Not tracked: the editor renews the names itself, and keeps what was filled in.
        let language = language.get_untracked();
        async move {
            let catalog = api.report_catalog(&language).await?;
            let report = match id {
                Some(id) => Some(api.get_report(id).await?),
                None => None,
            };
            Ok((language, catalog, report))
        }
    });
    view! {
        {ui::link("Reports", "/reports")}
        <h1 class="tc-page-title">{if id.is_some() { "Edit report" } else { "New report" }}</h1>
        {ui::loaded(data, |(catalog_language, catalog, report)| view! { <ReportEditor catalog_language catalog report /> }.into_any())}
    }
}

#[component]
fn ReportEditor(
    /// The language the names in `catalog` are in.
    catalog_language: String,
    catalog: ReportCatalog,
    report: Option<SavedReport>,
) -> impl IntoView {
    if !ui::can("reports.write") || report.as_ref().is_some_and(|report| !may_edit(report)) {
        return view! { <p role="alert">"You do not have permission to edit this report."</p> }
            .into_any();
    }
    let id = report.as_ref().map(|report| report.id);
    let fallback_object = catalog
        .objects
        .first()
        .map(|object| object.name.clone())
        .unwrap_or_default();
    let draft = RwSignal::new(report_draft(report, &fallback_object));
    let catalog = RwSignal::new(catalog);
    let language = interface_language();
    let preview = RwSignal::new(None::<ReportRunResult>);
    let ctx = expect_context::<AppContext>();
    let names_in = StoredValue::new(catalog_language);
    Effect::new(move |_| {
        let wanted = language.get();
        if names_in.get_value() == wanted {
            return;
        }
        names_in.set_value(wanted.clone());
        // Its headings are in the language it was run in.
        preview.set(None);
        let asked = wanted.clone();
        spawn_api(
            ctx,
            move |api| async move { api.report_catalog(&asked).await },
            move |names| {
                // Another language may have been chosen meanwhile.
                if names_in.try_get_value().as_ref() != Some(&wanted) {
                    return;
                }
                if let Ok(names) = names {
                    set_alive(catalog, names);
                }
            },
        );
    });
    let available_objects = Memo::new(move |_| {
        draft.with(|draft| {
            let object = draft["object"].as_str().unwrap_or_default();
            catalog.with(|catalog| report_objects(catalog, object, &draft["join_rows"]))
        })
    });
    let choices = Memo::new(move |_| {
        catalog.with(|catalog| {
            catalog
                .objects
                .iter()
                .filter(|object| available_objects.with(|names| names.contains(&object.name)))
                .flat_map(|object| {
                    object.fields.iter().map(|field| {
                        (
                            field.name.clone(),
                            format!("{} · {}", object.label, field.label),
                        )
                    })
                })
                .collect::<Vec<_>>()
        })
    });
    let output_choices =
        Memo::new(move |_| choices.with(|fields| draft.with(|draft| sort_choices(draft, fields))));
    let object_choices = Memo::new(move |_| {
        catalog.with(|catalog| {
            catalog
                .objects
                .iter()
                .map(|object| (object.name.clone(), object.label.clone()))
                .collect::<Vec<_>>()
        })
    });
    let object = |label| {
        Field::new(
            "object",
            label,
            FieldType::SelectLive(Signal::derive(move || object_choices.get())),
        )
        .required()
    };
    let field = move || {
        Field::new(
            "field",
            "Field",
            FieldType::SelectLive(Signal::derive(move || choices.get())),
        )
        .required()
    };
    let rows = |key, label, columns| Field::new(key, label, FieldType::Rows(columns));
    let form = vec![
        Field::text("name", "Name"),
        Field::new("description", "Description", FieldType::Multiline),
        Field::new("shared", "Share with company", FieldType::Toggle),
        object("Object"),
        rows(
            "join_rows",
            "Related objects",
            vec![object("Related object")],
        ),
        rows(
            "columns",
            "Columns",
            vec![
                field(),
                Field::text("label", "Heading"),
                Field::select("summary", "Summary", SUMMARIES),
            ],
        ),
        Field::select(
            "filter_logic",
            "Match filters",
            [("and", "All"), ("or", "Any")],
        ),
        rows(
            "filters",
            "Filters",
            vec![
                field(),
                Field::select(
                    "op",
                    "Operator",
                    [
                        ("eq", "Equals"),
                        ("ne", "Does not equal"),
                        ("gt", "Greater than"),
                        ("gte", "At least"),
                        ("lt", "Less than"),
                        ("lte", "At most"),
                        ("contains", "Contains"),
                        ("starts_with", "Starts with"),
                        ("in", "In list (JSON array)"),
                        ("is_null", "Is empty"),
                        ("not_null", "Is present"),
                    ],
                )
                .required(),
                Field::text("value", "Filter value"),
            ],
        ),
        rows(
            "group_by",
            "Grouping",
            vec![field(), Field::select("bucket", "Date bucket", BUCKETS)],
        ),
        rows(
            "sort",
            "Sorting",
            vec![
                Field::new(
                    "column",
                    "Sort column",
                    FieldType::SelectLive(Signal::derive(move || output_choices.get())),
                )
                .required(),
                Field::select(
                    "dir",
                    "Direction",
                    [("asc", "Ascending"), ("desc", "Descending")],
                ),
            ],
        ),
    ];
    let navigate = StoredValue::new_local(use_navigate());
    let mutation = ui::Mutation::new(RwSignal::new(0));
    let preview_offset = RwSignal::new(0);
    let preview_query = StoredValue::new(None::<ReportDefinition>);
    let preview_run = move |definition: ReportDefinition, offset, as_of| {
        let input = ReportRunRequest {
            definition,
            limit: Some(PAGE_SIZE),
            offset: Some(offset),
            as_of,
            language: Some(language.get_untracked()),
        };
        let asked = input.language.clone();
        let definition = input.definition.clone();
        mutation.run(
            move |api| async move { api.run_report_definition(&input).await },
            move |result| {
                if asked != Some(language.get_untracked()) {
                    return Ok(());
                }
                preview_query.set_value(Some(definition));
                preview_offset.set(offset);
                preview.set(Some(result));
                Ok(())
            },
        );
    };
    let read = move || {
        catalog.with_untracked(|catalog| draft.with_untracked(|draft| report_input(draft, catalog)))
    };
    view! {
        <ui::Status mutation=mutation />
        <form on:submit=move |ev| {
            ev.prevent_default();
            let input = match read() {
                Ok(input) if !input.name.trim().is_empty() => input,
                Ok(_) => { mutation.message.set(Some(Err("Enter a report name.".into()))); return; }
                Err(error) => { mutation.message.set(Some(Err(error))); return; }
            };
            mutation.run(move |api| async move {
                match id { Some(id) => api.update_report(id, &input).await, None => api.create_report(&input).await }
            }, move |report| {
                navigate.with_value(|go| go(&report_path(report.id), Default::default()));
                Ok(())
            });
        }>
            <div class="tc-phase-form">{ui::form_fields(form, draft)}</div>
            <div class="tc-phase-actions">
                <button type="button" class="tc-btn" disabled=move || mutation.pending.get()
                    on:click=move |_| match read() {
                        Ok(input) => preview_run(input.definition, 0, None),
                        Err(error) => mutation.message.set(Some(Err(error))),
                    }>"Run preview"</button>
                <button type="submit" class="tc-btn tc-btn-primary" disabled=move || mutation.pending.get()>"Save report"</button>
            </div>
        </form>
        {move || preview.with(|result| result.as_ref().map(|result| {
            let total = result.total;
            let as_of = result.as_of;
            let page = move |offset| {
                if let Some(definition) = preview_query.get_value() {
                    preview_run(definition, offset, Some(as_of.to_string()));
                }
            };
            view! {
                <section class="tc-card"><h2>"Preview"</h2>{result_table(result)}
                    <div class="tc-phase-actions" aria-label="Preview pagination">
                        <button type="button" class="tc-btn" disabled=move || mutation.pending.get() || preview_offset.get() == 0
                            on:click=move |_| page((preview_offset.get_untracked() - PAGE_SIZE).max(0))>"Previous"</button>
                        <span>{format!("{total} rows")}</span>
                        <button type="button" class="tc-btn" disabled={move || mutation.pending.get() || preview_offset.get() + PAGE_SIZE >= total}
                            on:click=move |_| page(preview_offset.get_untracked() + PAGE_SIZE)>"Next"</button>
                    </div>
                </section>
            }
        }))}
    }.into_any()
}

fn report_draft(report: Option<SavedReport>, fallback_object: &str) -> Value {
    let Some(report) = report else {
        return json!({ "object": fallback_object, "filter_logic": "and", "shared": false });
    };
    let mut draft = json!(report.definition);
    draft["name"] = json!(report.name);
    draft["description"] = json!(report.description);
    draft["shared"] = json!(report.shared);
    draft["join_rows"] = json!(report
        .definition
        .joins
        .unwrap_or_default()
        .iter()
        .map(|object| json!({"object": object}))
        .collect::<Vec<_>>());
    draft
}

fn report_objects(catalog: &ReportCatalog, root: &str, joins: &Value) -> Vec<String> {
    let mut connected = vec![root.to_owned()];
    for next in joins
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|row| row["object"].as_str())
    {
        if !connected.iter().any(|object| object == next)
            && catalog.links.iter().any(|link| {
                (link.a == next && connected.contains(&link.b))
                    || (link.b == next && connected.contains(&link.a))
            })
        {
            connected.push(next.into());
        }
    }
    connected
}

/// The outputs to sort by; `fields` has the names of the fields.
fn sort_choices(draft: &Value, fields: &[(String, String)]) -> Vec<(String, String)> {
    [("group_by", "bucket"), ("columns", "summary")]
        .into_iter()
        .flat_map(|(key, suffix)| {
            draft[key]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(move |row| {
                    let field = row["field"].as_str()?;
                    let how = row[suffix].as_str().filter(|how| !how.is_empty());
                    let key = how.map_or_else(|| field.to_owned(), |how| format!("{field}:{how}"));
                    if let Some(label) = row["label"].as_str().filter(|label| !label.is_empty()) {
                        return Some((key, label.to_owned()));
                    }
                    let name = fields
                        .iter()
                        .find(|(name, _)| name == field)
                        .map_or(field, |(_, label)| label);
                    let word = SUMMARIES
                        .iter()
                        .chain(&BUCKETS)
                        .find(|(code, _)| Some(*code) == how);
                    let label = word
                        .map_or_else(|| name.to_owned(), |(_, word)| format!("{name} ({word})"));
                    Some((key, label))
                })
        })
        .collect()
}

fn report_input(draft: &Value, catalog: &ReportCatalog) -> Result<SavedReportInput, String> {
    let root = draft["object"].as_str().ok_or("Select a report object.")?;
    let objects = report_objects(catalog, root, &draft["join_rows"]);
    if draft["join_rows"].as_array().map_or(0, Vec::len) != objects.len() - 1 {
        return Err("Each related object must be distinct and linked to an earlier object.".into());
    }
    let mut definition = draft.clone();
    definition["joins"] = json!(&objects[1..]);
    if !definition["columns"].is_array()
        || definition["columns"].as_array().is_some_and(Vec::is_empty)
    {
        return Err("Add at least one column.".into());
    }
    if let Some(sort) = draft["sort"].as_array() {
        let choices = sort_choices(draft, &[]);
        for row in sort {
            let key = row["column"]
                .as_str()
                .ok_or("Select a sort column in every sorting row.")?;
            if !choices.iter().any(|(option, _)| option == key) {
                return Err(format!(
                    "The sort column {key} is no longer in the report output. Select another column or remove the sorting row."
                ));
            }
        }
    }
    let fields = catalog
        .objects
        .iter()
        .filter(|object| objects.contains(&object.name))
        .flat_map(|object| object.fields.iter())
        .collect::<Vec<_>>();
    for key in ["columns", "group_by", "filters"] {
        if let Some(rows) = definition.get_mut(key).and_then(Value::as_array_mut) {
            for row in rows {
                let name = row["field"]
                    .as_str()
                    .ok_or("Select a field in every row.")?;
                let field = fields
                    .iter()
                    .find(|field| field.name == name)
                    .ok_or_else(|| format!("{name} does not belong to a selected object."))?;
                if key == "filters" {
                    row["value"] = filter_value(row, field.kind)?;
                }
            }
        }
    }
    let definition = serde_json::from_value(definition)
        .map_err(|err| format!("Check the report fields. {err}"))?;
    Ok(SavedReportInput {
        name: draft["name"].as_str().unwrap_or_default().into(),
        description: draft["description"].as_str().map(str::to_owned),
        shared: Some(draft["shared"].as_bool().unwrap_or_default()),
        definition,
    })
}

fn filter_value(row: &Value, kind: ReportFieldType) -> Result<Value, String> {
    let op = row["op"].as_str().ok_or("Select a filter operator.")?;
    if matches!(op, "is_null" | "not_null") {
        return Ok(Value::Null);
    }
    let value = &row["value"];
    let text = value_text(value);
    let input = text.trim();
    if op == "in" {
        let items = serde_json::from_str::<Vec<Value>>(input)
            .map_err(|_| "Enter a JSON array for the In list filter.".to_owned())?;
        return Ok(json!(items));
    }
    match kind {
        ReportFieldType::Bool => input
            .parse::<bool>()
            .map(Value::Bool)
            .map_err(|_| "Enter true or false for a boolean filter.".into()),
        ReportFieldType::Date | ReportFieldType::Datetime if input.starts_with('{') => {
            serde_json::from_str(input).map_err(|_| "Enter a valid relative date object.".into())
        }
        ReportFieldType::Number if value.is_number() => Ok(value.clone()),
        _ => Ok(Value::String(text)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn report_input_rejects_a_sort_key_after_the_output_changes() {
        let catalog = ReportCatalog {
            links: vec![],
            objects: vec![ReportCatalogObject {
                name: "customer".into(),
                label: "Customer".into(),
                fields: vec![ReportCatalogField {
                    name: "customer.name".into(),
                    label: "Name".into(),
                    kind: ReportFieldType::Text,
                    count_only: false,
                }],
            }],
        };
        let mut draft = json!({
            "object": "customer",
            "columns": [{"field": "customer.name"}],
            "sort": [{"column": "customer.name", "dir": "asc"}],
        });
        assert!(report_input(&draft, &catalog).is_ok());

        draft["columns"][0]["summary"] = json!("count");
        assert!(report_input(&draft, &catalog)
            .unwrap_err()
            .contains("no longer in the report output"));

        draft["sort"][0]["column"] = json!("customer.name:count");
        assert!(report_input(&draft, &catalog).is_ok());
    }

    #[test]
    fn sort_choices_are_named_as_the_fields() {
        let fields = [
            ("order.total".to_owned(), "Orders · Totaal".to_owned()),
            ("order.date".to_owned(), "Orders · Datum".to_owned()),
        ];
        let draft = json!({
            "group_by": [{"field": "order.date", "bucket": "month"}],
            "columns": [
                {"field": "order.total", "summary": "sum"},
                {"field": "order.total", "label": ""},
                {"field": "order.total", "summary": "max", "label": "Largest"},
            ],
        });
        let choices = sort_choices(&draft, &fields);
        let choices: Vec<_> = choices.iter().map(|(k, l)| (&**k, &**l)).collect();
        assert_eq!(
            choices,
            [
                ("order.date:month", "Orders · Datum (Month)"),
                ("order.total:sum", "Orders · Totaal (Sum)"),
                ("order.total", "Orders · Totaal"),
                ("order.total:max", "Largest"),
            ]
        );
    }

    #[test]
    fn unedited_filters_keep_their_whitespace_and_json_types() {
        for (kind, op, value) in [
            (ReportFieldType::Text, "eq", json!("  ACME  ")),
            (ReportFieldType::Number, "eq", json!(1.25)),
            (ReportFieldType::Bool, "eq", json!(true)),
            (ReportFieldType::Date, "eq", json!({"relative": "today"})),
            (ReportFieldType::Text, "in", json!([" ACME ", "Beta"])),
        ] {
            let row = json!({"op": op, "value": value});
            assert_eq!(filter_value(&row, kind).unwrap(), value);
        }
    }
}
