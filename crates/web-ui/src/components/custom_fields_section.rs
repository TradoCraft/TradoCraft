//! The "Additional fields" section of a record screen (ADR 0118): the integrator-defined custom
//! fields of customers, contacts, suppliers and products. One component for the four screens; it
//! renders nothing when the company defines no field for the entity. Also holds the pure helpers
//! the administration and the import wizard share (labels in the interface language, the text a
//! field holds while it is edited, the changed keys of a save).

use std::collections::BTreeMap;

use leptos::ev::SubmitEvent;
use leptos::prelude::*;
use serde_json::{Map, Value};
use tradocraft_api_client::custom_fields::{
    CustomFieldDefinition, CustomFieldEntity, CustomFieldKind, CustomFieldValuesInput,
};
use uuid::Uuid;

use crate::components::async_ops::{set_alive, spawn_api, RequestGuard};
use crate::i18n::{tr, trs, I18n};
use crate::state::AppContext;

/// The text in `lang`, else English, else the first one by language code, else `fallback`. A
/// blank label counts as missing.
pub(crate) fn pick_label(labels: &BTreeMap<String, String>, lang: &str, fallback: &str) -> String {
    let get = |code: &str| {
        labels
            .get(code)
            .map(|l| l.trim())
            .filter(|l| !l.is_empty())
            .map(str::to_string)
    };
    get(lang)
        .or_else(|| get("en"))
        .or_else(|| {
            labels
                .values()
                .map(|l| l.trim())
                .find(|l| !l.is_empty())
                .map(str::to_string)
        })
        .unwrap_or_else(|| fallback.to_string())
}

/// The label of a definition for a person reading in `lang`; the key when it has none.
pub(crate) fn field_label(def: &CustomFieldDefinition, lang: &str) -> String {
    pick_label(&def.labels, lang, &def.key)
}

/// The interface language now chosen (`en` outside the app shell).
pub(crate) fn ui_language() -> String {
    I18n::current()
        .map(|i| i.language.get())
        .unwrap_or_else(|| "en".to_string())
}

/// The name of a kind for a person.
pub(crate) fn kind_label(kind: CustomFieldKind) -> String {
    match kind {
        CustomFieldKind::Text => tr("custom_fields.kind.text", "Text"),
        CustomFieldKind::Number => tr("custom_fields.kind.number", "Number"),
        CustomFieldKind::Boolean => tr("custom_fields.kind.boolean", "Yes/No"),
        CustomFieldKind::Date => tr("custom_fields.kind.date", "Date"),
        CustomFieldKind::Choice => tr("custom_fields.kind.choice", "Choice"),
    }
}

/// The permission that lets a person change the custom values of a record of `entity`.
pub(crate) fn write_permission(entity: CustomFieldEntity) -> &'static str {
    match entity {
        CustomFieldEntity::Customer => "customers.write",
        CustomFieldEntity::Contact => "contacts.write",
        CustomFieldEntity::Supplier => "purchasing.write",
        CustomFieldEntity::Product => "products.write",
    }
}

/// The text a field holds while it is edited: what is stored, as text (`true`/`false` for a
/// boolean); empty when there is no value.
pub(crate) fn draft_of(value: Option<&Value>) -> String {
    match value {
        None | Some(Value::Null) => String::new(),
        Some(Value::String(s)) => s.clone(),
        Some(Value::Bool(b)) => b.to_string(),
        Some(other) => other.to_string(),
    }
}

/// Whether `s` is a decimal number as the server reads one: digits with an optional sign and one
/// optional `.` or `,` separator.
pub(crate) fn is_decimal(s: &str) -> bool {
    let s = s.trim();
    let s = s.strip_prefix(['+', '-']).unwrap_or(s);
    let mut parts = s.splitn(2, ['.', ',']);
    let int = parts.next().unwrap_or("");
    let frac = parts.next();
    let digits = |p: &str| p.chars().all(|c| c.is_ascii_digit());
    digits(int) && frac.is_none_or(digits) && !(int.is_empty() && frac.is_none_or(str::is_empty))
}

/// The JSON the values endpoint takes for the text of a field: null clears, a boolean is a JSON
/// boolean, the rest is trimmed text. The error is shown beside the field.
pub(crate) fn value_of_draft(kind: CustomFieldKind, draft: &str) -> Result<Value, String> {
    let t = draft.trim();
    if t.is_empty() {
        return Ok(Value::Null);
    }
    match kind {
        CustomFieldKind::Boolean => match t {
            "true" => Ok(Value::Bool(true)),
            "false" => Ok(Value::Bool(false)),
            _ => Err(tr("custom_fields.err.boolean", "Choose yes or no.")),
        },
        CustomFieldKind::Number if !is_decimal(t) => Err(tr(
            "custom_fields.err.number",
            "Enter a number, for example 12.5.",
        )),
        _ => Ok(Value::String(t.to_string())),
    }
}

/// The keys to send: of the active definitions whose text differs from what was loaded. The
/// error holds the message per key of every field that cannot be sent.
pub(crate) fn changed_values(
    defs: &[CustomFieldDefinition],
    baseline: &BTreeMap<String, String>,
    drafts: &BTreeMap<String, String>,
) -> Result<Map<String, Value>, BTreeMap<String, String>> {
    let mut changes = Map::new();
    let mut errors = BTreeMap::new();
    for d in defs.iter().filter(|d| d.active) {
        let now = drafts.get(&d.key).map(|s| s.trim()).unwrap_or("");
        let was = baseline.get(&d.key).map(|s| s.trim()).unwrap_or("");
        if now == was {
            continue;
        }
        match value_of_draft(d.kind, now) {
            Ok(v) => {
                changes.insert(d.key.clone(), v);
            }
            Err(e) => {
                errors.insert(d.key.clone(), e);
            }
        }
    }
    if errors.is_empty() {
        Ok(changes)
    } else {
        Err(errors)
    }
}

/// A stored value as a person reads it: a choice by the label of its option, a boolean as
/// yes/no, an empty value as a dash.
pub(crate) fn display_value(def: &CustomFieldDefinition, draft: &str, lang: &str) -> String {
    if draft.trim().is_empty() {
        return "\u{2014}".to_string();
    }
    match def.kind {
        CustomFieldKind::Boolean => {
            if draft == "true" {
                tr("custom_fields.yes", "Yes")
            } else {
                tr("custom_fields.no", "No")
            }
        }
        CustomFieldKind::Choice => def
            .options
            .iter()
            .find(|o| o.value == draft)
            .map(|o| pick_label(&o.labels, lang, &o.value))
            .unwrap_or_else(|| draft.to_string()),
        _ => draft.to_string(),
    }
}

/// The values of a loaded record by key, as the text of each.
pub(crate) fn drafts_of(values: &Value) -> BTreeMap<String, String> {
    values
        .as_object()
        .map(|m| {
            m.iter()
                .map(|(k, v)| (k.clone(), draft_of(Some(v))))
                .collect()
        })
        .unwrap_or_default()
}

/// Whether anything is worth showing: an active definition, or a stored value of a retired one.
pub(crate) fn shows_anything(
    defs: &[CustomFieldDefinition],
    baseline: &BTreeMap<String, String>,
) -> bool {
    defs.iter()
        .any(|d| d.active || baseline.get(&d.key).is_some_and(|v| !v.is_empty()))
}

/// Whether a loaded snapshot belongs to the record now shown: only then may its version and
/// baseline be used to save.
pub(crate) fn snapshot_matches(loaded: Option<Uuid>, current: Option<Uuid>) -> bool {
    matches!((loaded, current), (Some(a), Some(b)) if a == b)
}

#[derive(Clone, PartialEq)]
struct Loaded {
    /// The record the snapshot was loaded for.
    record: Uuid,
    version: i64,
    baseline: BTreeMap<String, String>,
}

/// The "Additional fields" section of an existing record. `record_id` is `None` until the record
/// exists (the section then waits). Renders nothing without definitions for `entity`.
#[component]
pub fn CustomFieldsSection(
    entity: CustomFieldEntity,
    #[prop(into)] record_id: Signal<Option<Uuid>>,
    /// Names the record in the heading when the screen shows several (a contact of a list).
    #[prop(optional, into)]
    subject: Option<Signal<Option<String>>>,
) -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    // For texts set from a response handler, which has no context of its own.
    let ent = entity.as_str();
    // Only a real change of the record reloads the values, not every update of the caller's state.
    let record_id = Memo::new(move |_| record_id.get());
    let defs = RwSignal::new(Option::<Vec<CustomFieldDefinition>>::None);
    let loaded = RwSignal::new(Option::<Loaded>::None);
    let drafts = RwSignal::new(BTreeMap::<String, String>::new());
    let errors = RwSignal::new(BTreeMap::<String, String>::new());
    let error = RwSignal::new(Option::<String>::None);
    let notice = RwSignal::new(Option::<String>::None);
    let saving = RwSignal::new(false);
    let reload = RwSignal::new(0_u64);
    // The values of the record could not be loaded: the form stays hidden (no stale snapshot
    // comes back) and a Retry loads them again.
    let load_failed = RwSignal::new(false);
    // The definitions could not be read: the section stays, with the error and a Retry of its own.
    let defs_failed = RwSignal::new(false);
    let defs_reload = RwSignal::new(0_u64);
    let guard = RequestGuard::new();
    let can_write = Memo::new(move |_| {
        ctx.session.with(|s| {
            s.as_ref()
                .is_some_and(|a| a.me.has_permission(write_permission(entity)))
        })
    });

    // The definitions of the company, once, and again on Retry after a failure.
    let defs_guard = RequestGuard::new();
    Effect::new(move |_| {
        let _ = defs_reload.get();
        let generation = defs_guard.bump();
        spawn_api(
            ctx,
            move |c| async move { c.list_custom_field_definitions(Some(entity)).await },
            move |res| {
                if !defs_guard.is_current(generation) {
                    return;
                }
                match res {
                    Ok(list) => {
                        set_alive(defs_failed, false);
                        set_alive(defs, Some(list));
                    }
                    Err(err) => {
                        set_alive(error, Some(err.user_message()));
                        set_alive(defs, Some(Vec::new()));
                        set_alive(defs_failed, true);
                    }
                }
            },
        );
    });

    // The values of the record, again after a save, a conflict or another record.
    Effect::new(move |_| {
        let _ = reload.get();
        // A snapshot of another record is never kept while this one loads or fails to load.
        loaded.set(None);
        load_failed.set(false);
        let Some(id) = record_id.get() else {
            guard.bump();
            return;
        };
        let generation = guard.bump();
        spawn_api(
            ctx,
            move |c| async move { c.get_custom_field_values(entity, id).await },
            move |res| {
                if !guard.is_current(generation) {
                    return;
                }
                match res {
                    Ok(v) => {
                        let baseline = drafts_of(&v.values);
                        set_alive(drafts, baseline.clone());
                        set_alive(errors, BTreeMap::new());
                        set_alive(
                            loaded,
                            Some(Loaded {
                                record: id,
                                version: v.version,
                                baseline,
                            }),
                        );
                    }
                    Err(err) => {
                        set_alive(error, Some(err.user_message()));
                        set_alive(load_failed, true);
                    }
                }
            },
        );
    });

    let visible = Memo::new(move |_| {
        record_id.with(Option::is_some)
            && (defs_failed.get()
                || defs.with(|d| {
                    d.as_ref().is_some_and(|d| {
                        loaded.with(|l| match l {
                            Some(l) => shows_anything(d, &l.baseline),
                            None => d.iter().any(|x| x.active),
                        })
                    })
                }))
    });
    let dirty = Memo::new(move |_| {
        defs.with(|d| {
            loaded.with(|l| match (d, l) {
                (Some(d), Some(l)) => drafts.with(|dr| {
                    d.iter().filter(|x| x.active).any(|x| {
                        dr.get(&x.key).map(|s| s.trim()).unwrap_or("")
                            != l.baseline.get(&x.key).map(|s| s.trim()).unwrap_or("")
                    })
                }),
                _ => false,
            })
        })
    });

    let on_save = move |ev: SubmitEvent| {
        ev.prevent_default();
        let (Some(id), Some(l)) = (record_id.get_untracked(), loaded.get_untracked()) else {
            return;
        };
        if !snapshot_matches(Some(l.record), Some(id)) {
            return;
        }
        let changes = defs.with_untracked(|d| {
            let d = d.as_deref().unwrap_or(&[]);
            drafts.with_untracked(|dr| changed_values(d, &l.baseline, dr))
        });
        let changes = match changes {
            Ok(c) => c,
            Err(e) => {
                errors.set(e);
                error.set(Some(tr(
                    "custom_fields.err.fix",
                    "Correct the marked fields and save again.",
                )));
                notice.set(None);
                return;
            }
        };
        if changes.is_empty() {
            return;
        }
        errors.set(BTreeMap::new());
        error.set(None);
        notice.set(None);
        saving.set(true);
        let generation = guard.bump();
        let body = CustomFieldValuesInput {
            values: Value::Object(changes),
            expected_version: Some(l.version),
        };
        spawn_api(
            ctx,
            move |c| async move { c.put_custom_field_values(entity, id, &body).await },
            move |res| {
                if !set_alive(saving, false) || !guard.is_current(generation) {
                    return;
                }
                match res {
                    Ok(v) => {
                        let baseline = drafts_of(&v.values);
                        drafts.set(baseline.clone());
                        loaded.set(Some(Loaded {
                            record: id,
                            version: v.version,
                            baseline,
                        }));
                        notice.set(Some(tr("custom_fields.saved", "Additional fields saved.")));
                    }
                    Err(err) if err.code() == Some("record_changed") => {
                        reload.update(|n| *n += 1);
                        error.set(Some(tr(
                            "custom_fields.changed",
                            "These fields were changed by someone else. The latest values are shown; make your change again.",
                        )));
                    }
                    Err(err) => error.set(Some(err.user_message())),
                }
            },
        );
    };

    let heading_id = format!("cf-{ent}-title");
    let heading_ref = heading_id.clone();
    view! {
        <Show when=move || visible.get()>
            <section class="tc-card tc-mt-md" data-target=format!("custom-fields-{ent}") aria-labelledby=heading_ref.clone()>
                <h3 id=heading_id.clone() class="tc-mt-0">{move || {
                    let base = tr("custom_fields.section", "Additional fields");
                    match subject.and_then(|s| s.get()) {
                        Some(name) => format!("{base} \u{b7} {name}"),
                        None => base,
                    }
                }}</h3>
                {move || error.get().map(|msg| view! {
                    <div class="tc-alert-error tc-mb-sm" role="alert" data-target="custom-fields-error">{msg}</div>
                })}
                {move || notice.get().map(|msg| view! {
                    <div class="tc-alert-success tc-mb-sm" role="status" data-target="custom-fields-notice">{msg}</div>
                })}
                <Show
                    when=move || loaded.with(Option::is_some) && !defs_failed.get()
                    fallback=move || if defs_failed.get() {
                        view! {
                            <div class="tc-form-actions">
                                <button type="button" class="tc-btn tc-btn-secondary" data-target="custom-fields-defs-retry"
                                    on:click=move |_| {
                                        error.set(None);
                                        notice.set(None);
                                        defs_reload.update(|n| *n += 1);
                                    }>
                                    {trs("ui.retry", "Retry")}
                                </button>
                            </div>
                        }
                        .into_any()
                    } else if load_failed.get() {
                        view! {
                            <div class="tc-form-actions">
                                <button type="button" class="tc-btn tc-btn-secondary" data-target="custom-fields-retry"
                                    on:click=move |_| {
                                        error.set(None);
                                        notice.set(None);
                                        reload.update(|n| *n += 1);
                                    }>
                                    {trs("ui.retry", "Retry")}
                                </button>
                            </div>
                        }
                        .into_any()
                    } else {
                        view! { <p class="tc-label">{move || tr("custom_fields.loading", "Loading additional fields...")}</p> }
                            .into_any()
                    }
                >
                    <form on:submit=on_save class="tc-stack-md" data-target="custom-fields-form">
                        <fieldset style="border: none; padding: 0; margin: 0; min-width: 0;" disabled=move || saving.get()>
                            <div class="tc-form-grid">
                                {move || {
                                    let lang = ui_language();
                                    let editable = can_write.get();
                                    let list = defs.get().unwrap_or_default();
                                    let base = loaded.with(|l| l.as_ref().map(|l| l.baseline.clone()).unwrap_or_default());
                                    list.into_iter()
                                        .filter(move |d| d.active || base.get(&d.key).is_some_and(|v| !v.is_empty()))
                                        .map(move |d| field_view(ent, d, &lang, editable, drafts, errors))
                                        .collect_view()
                                }}
                            </div>
                        </fieldset>
                        <Show when=move || can_write.get()>
                            <div class="tc-form-actions">
                                <button type="submit" class="tc-btn tc-btn-primary" data-target="custom-fields-save"
                                    disabled=move || saving.get() || !dirty.get()>
                                    {move || if saving.get() { tr("custom_fields.saving", "Saving...") } else { tr("custom_fields.save", "Save additional fields") }}
                                </button>
                            </div>
                        </Show>
                    </form>
                </Show>
            </section>
        </Show>
    }
}

/// One field of the form: an input by kind, or the value as text when the person may not change
/// it or the definition is retired.
fn field_view(
    ent: &'static str,
    d: CustomFieldDefinition,
    lang: &str,
    editable: bool,
    drafts: RwSignal<BTreeMap<String, String>>,
    errors: RwSignal<BTreeMap<String, String>>,
) -> AnyView {
    let id = format!("cf-{ent}-{}", d.key);
    let err_id = format!("{id}-error");
    let key = d.key.clone();
    let label = field_label(&d, lang);
    let read_only = !editable || !d.active;
    let wide = d.kind == CustomFieldKind::Text;
    let class = if wide {
        "tc-field tc-form-span-2"
    } else {
        "tc-field"
    };

    if read_only {
        // Closures, so that these texts do not rebuild the inputs beside them.
        let active = d.active;
        let label = move || {
            if active {
                label.clone()
            } else {
                format!("{label} ({})", tr("custom_fields.inactive", "inactive"))
            }
        };
        let value = drafts.with_untracked(|dr| dr.get(&key).cloned().unwrap_or_default());
        let lang = lang.to_string();
        let shown = move || display_value(&d, &value, &lang);
        return view! {
            <div class=class data-target=format!("custom-field-{key}")>
                <span class="tc-label" id=format!("{id}-label")>{label}</span>
                <div aria-labelledby=format!("{id}-label")>{shown}</div>
            </div>
        }
        .into_any();
    }

    let get = {
        let key = key.clone();
        move || drafts.with(|dr| dr.get(&key).cloned().unwrap_or_default())
    };
    let set = {
        let key = key.clone();
        move |v: String| {
            drafts.update(|dr| {
                dr.insert(key.clone(), v);
            });
            errors.update(|e| {
                e.remove(&key);
            });
        }
    };
    let invalid = {
        let key = key.clone();
        move || errors.with(|e| e.contains_key(&key)).then_some("true")
    };
    let described = {
        let key = key.clone();
        let err_id = err_id.clone();
        move || {
            errors
                .with(|e| e.contains_key(&key))
                .then(|| err_id.clone())
        }
    };
    let target = format!("custom-field-input-{}", d.key);
    let input = match d.kind {
        CustomFieldKind::Text => view! {
            <input id=id.clone() data-target=target class="tc-input" type="text"
                aria-invalid=invalid aria-describedby=described
                prop:value=get on:input=move |ev| set(event_target_value(&ev)) />
        }
        .into_any(),
        CustomFieldKind::Number => view! {
            <input id=id.clone() data-target=target class="tc-input" type="text" inputmode="decimal"
                aria-invalid=invalid aria-describedby=described
                prop:value=get on:input=move |ev| set(event_target_value(&ev)) />
        }
        .into_any(),
        CustomFieldKind::Date => view! {
            <input id=id.clone() data-target=target class="tc-input" type="date"
                aria-invalid=invalid aria-describedby=described
                prop:value=get on:change=move |ev| set(event_target_value(&ev)) />
        }
        .into_any(),
        CustomFieldKind::Boolean => {
            let get2 = get.clone();
            view! {
                <select id=id.clone() data-target=target class="tc-select"
                    aria-invalid=invalid aria-describedby=described
                    prop:value=get on:change=move |ev| set(event_target_value(&ev))>
                    <option value="" selected=move || get2().is_empty()>{trs("custom_fields.unset", "Not set")}</option>
                    <option value="true">{trs("custom_fields.yes", "Yes")}</option>
                    <option value="false">{trs("custom_fields.no", "No")}</option>
                </select>
            }
            .into_any()
        }
        CustomFieldKind::Choice => {
            // Untracked: the grid around this field must not rebuild (and drop the focus of every
            // input) on each keystroke. A reload rebuilds it through `loaded`.
            let current = drafts.with_untracked(|dr| dr.get(&key).cloned().unwrap_or_default());
            let mut options: Vec<(String, String)> = d
                .options
                .iter()
                .map(|o| (o.value.clone(), pick_label(&o.labels, lang, &o.value)))
                .collect();
            // A stored value that is no longer an option stays visible instead of vanishing.
            if !current.is_empty() && !options.iter().any(|(v, _)| *v == current) {
                options.push((current.clone(), current));
            }
            view! {
                <select id=id.clone() data-target=target class="tc-select"
                    aria-invalid=invalid aria-describedby=described
                    prop:value=get on:change=move |ev| set(event_target_value(&ev))>
                    <option value="">{trs("custom_fields.unset", "Not set")}</option>
                    {options.into_iter().map(|(v, l)| view! { <option value=v>{l}</option> }).collect_view()}
                </select>
            }
            .into_any()
        }
    };
    let message = {
        let key = key.clone();
        move || errors.with(|e| e.get(&key).cloned())
    };
    view! {
        <div class=class data-target=format!("custom-field-{}", d.key)>
            <label class="tc-label" for=id>{label}</label>
            {input}
            {move || message().map(|m| view! {
                <span class="tc-field-error" id=err_id.clone() role="alert">{m}</span>
            })}
        </div>
    }
    .into_any()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use tradocraft_api_client::custom_fields::ChoiceOption;

    fn def(key: &str, kind: CustomFieldKind, active: bool) -> CustomFieldDefinition {
        CustomFieldDefinition {
            id: Uuid::nil(),
            entity: CustomFieldEntity::Customer,
            key: key.into(),
            labels: BTreeMap::from([("en".to_string(), key.to_uppercase())]),
            kind,
            options: Vec::new(),
            sort_order: 0,
            active,
        }
    }

    #[test]
    fn snapshot_belongs_to_one_record_only() {
        let a = Uuid::from_u128(1);
        let b = Uuid::from_u128(2);
        assert!(snapshot_matches(Some(a), Some(a)));
        assert!(!snapshot_matches(Some(a), Some(b)));
        assert!(!snapshot_matches(None, Some(a)));
        assert!(!snapshot_matches(Some(a), None));
    }

    #[test]
    fn labels_fall_back_sensibly() {
        let labels = BTreeMap::from([
            ("fr".to_string(), "Zone".to_string()),
            ("nl".to_string(), "  ".to_string()),
        ]);
        assert_eq!(pick_label(&labels, "fr", "k"), "Zone");
        // nl is blank, en is missing: the first label there is.
        assert_eq!(pick_label(&labels, "nl", "k"), "Zone");
        let en = BTreeMap::from([("en".to_string(), "Region".to_string())]);
        assert_eq!(pick_label(&en, "de", "k"), "Region");
        assert_eq!(pick_label(&BTreeMap::new(), "en", "k"), "k");
    }

    #[test]
    fn decimals_follow_the_server_reading() {
        for ok in ["12", "12.5", "12,5", "-3", "+0.5", ".5", "7.", " 4 "] {
            assert!(is_decimal(ok), "{ok}");
        }
        for bad in ["", ".", "-", "1.2.3", "1,2,3", "abc", "1e5", "12 5"] {
            assert!(!is_decimal(bad), "{bad}");
        }
    }

    #[test]
    fn drafts_become_typed_json() {
        use CustomFieldKind::*;
        assert_eq!(value_of_draft(Text, "  ").unwrap(), Value::Null);
        assert_eq!(value_of_draft(Text, " a ").unwrap(), json!("a"));
        assert_eq!(value_of_draft(Boolean, "true").unwrap(), json!(true));
        assert_eq!(value_of_draft(Boolean, "false").unwrap(), json!(false));
        assert!(value_of_draft(Boolean, "maybe").is_err());
        assert_eq!(value_of_draft(Number, "12,5").unwrap(), json!("12,5"));
        assert!(value_of_draft(Number, "x").is_err());
        assert_eq!(
            value_of_draft(Date, "2026-12-01").unwrap(),
            json!("2026-12-01")
        );
    }

    #[test]
    fn only_changed_active_keys_are_sent() {
        let defs = vec![
            def("a", CustomFieldKind::Text, true),
            def("b", CustomFieldKind::Boolean, true),
            def("c", CustomFieldKind::Text, true),
            def("old", CustomFieldKind::Text, false),
        ];
        let base = drafts_of(&json!({"a": "x", "b": true, "old": "keep"}));
        let mut now = base.clone();
        now.insert("a".into(), "x ".into());
        now.insert("b".into(), String::new());
        now.insert("old".into(), "edited".into());
        let sent = changed_values(&defs, &base, &now).unwrap();
        assert_eq!(Value::Object(sent), json!({"b": null}));
        now.insert("c".into(), "new".into());
        let sent = changed_values(&defs, &base, &now).unwrap();
        assert_eq!(Value::Object(sent), json!({"b": null, "c": "new"}));
    }

    #[test]
    fn invalid_drafts_are_reported_per_key() {
        let defs = vec![def("n", CustomFieldKind::Number, true)];
        let now = BTreeMap::from([("n".to_string(), "abc".to_string())]);
        let errs = changed_values(&defs, &BTreeMap::new(), &now).unwrap_err();
        assert!(errs.contains_key("n"));
    }

    #[test]
    fn nothing_shows_without_active_fields_or_stored_values() {
        let defs = vec![def("old", CustomFieldKind::Text, false)];
        assert!(!shows_anything(&defs, &BTreeMap::new()));
        assert!(shows_anything(&defs, &drafts_of(&json!({"old": "v"}))));
        assert!(shows_anything(
            &[def("a", CustomFieldKind::Text, true)],
            &BTreeMap::new()
        ));
        assert!(!shows_anything(&[], &BTreeMap::new()));
    }

    #[test]
    fn values_read_as_a_person_would() {
        let mut c = def("c", CustomFieldKind::Choice, true);
        c.options = vec![ChoiceOption {
            value: "north".into(),
            labels: BTreeMap::from([("en".to_string(), "North".to_string())]),
        }];
        assert_eq!(display_value(&c, "north", "en"), "North");
        assert_eq!(display_value(&c, "gone", "en"), "gone");
        assert_eq!(display_value(&c, "", "en"), "\u{2014}");
        let b = def("b", CustomFieldKind::Boolean, true);
        assert_eq!(display_value(&b, "true", "en"), "Yes");
        assert_eq!(display_value(&b, "false", "en"), "No");
    }

    #[test]
    fn entities_map_to_their_write_permission() {
        assert_eq!(
            write_permission(CustomFieldEntity::Contact),
            "contacts.write"
        );
        assert_eq!(
            write_permission(CustomFieldEntity::Supplier),
            "purchasing.write"
        );
    }
}
