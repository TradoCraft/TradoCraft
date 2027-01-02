//! Import profiles (ADR 0122) in the import wizard: export chosen saved mappings, with the
//! additional fields they use, as one file, and import such a file after a check that stores
//! nothing. Mirrors `app/lib/features/admin/imports/profile_dialogs.dart`.

use std::collections::BTreeSet;

use leptos::prelude::*;
use tradocraft_api_client::imports::{
    ImportMapping, OnExistingMapping, ProfileExportRequest, ProfileFieldAction,
    ProfileImportReport, ProfileImportRequest, ProfileMappingAction,
};
use uuid::Uuid;

use super::imports::entity_label;
use super::{begin_file_read, bump, is_current, save_file, spawn_api, Feedback};
use crate::components::modal::Modal;
use crate::i18n::{tr, SOURCE};
use crate::pages::set_alive;
use crate::state::AppContext;

/// The largest profile the server takes (ADR 0122).
const MAX_FILE_BYTES: usize = 8 * 1024 * 1024;
/// Most mappings in one profile.
const MAX_MAPPINGS: usize = 100;

/// The text of an interface key: the catalogue's, else the English of [`SOURCE`].
fn t(key: &str) -> String {
    let english = SOURCE
        .iter()
        .find(|(k, _)| *k == key)
        .map_or(key, |(_, english)| *english);
    tr(key, english)
}

/// The document in a chosen file. Only "is it a JSON object" is decided here; what a profile may
/// hold is the server's answer, so the screen never disagrees with the endpoint. The error is an
/// interface key.
pub(crate) fn parse_profile(bytes: &[u8]) -> Result<serde_json::Value, &'static str> {
    let value: serde_json::Value =
        serde_json::from_slice(bytes).map_err(|_| "imports.profile.not_json")?;
    if value.is_object() {
        Ok(value)
    } else {
        Err("imports.profile.not_object")
    }
}

/// The name of an exported file: `<name>.import-profile.json`. Whatever could not be part of a
/// file name becomes `-`.
pub(crate) fn export_filename(name: &str) -> String {
    let stem: String = name
        .trim()
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-') {
                c
            } else {
                '-'
            }
        })
        .collect();
    let stem = stem.trim_matches(|c| c == '-' || c == '.');
    let stem = if stem.is_empty() { "profile" } else { stem };
    format!("{stem}.import-profile.json")
}

/// What the export noticed, from the profile it wrote.
pub(crate) fn export_warnings(bytes: &[u8]) -> Vec<String> {
    serde_json::from_slice::<serde_json::Value>(bytes)
        .ok()
        .and_then(|v| v.get("warnings").and_then(|w| w.as_array()).cloned())
        .unwrap_or_default()
        .iter()
        .filter_map(|w| w.as_str().map(str::to_string))
        .collect()
}

/// The saved mappings in the order of the checklist: by entity as the wizard names it, then by
/// name.
pub(crate) fn ordered(mut list: Vec<ImportMapping>) -> Vec<ImportMapping> {
    list.sort_by_key(|m| {
        (
            entity_label(&m.entity).to_lowercase(),
            m.name.to_lowercase(),
        )
    });
    list
}

pub(crate) fn field_action_key(action: ProfileFieldAction) -> &'static str {
    match action {
        ProfileFieldAction::Created => "imports.profile.action_created",
        ProfileFieldAction::Unchanged => "imports.profile.action_exists",
        ProfileFieldAction::Conflict => "imports.profile.action_conflict",
        ProfileFieldAction::WouldCreate => "imports.profile.action_would_create",
    }
}

pub(crate) fn mapping_action_key(action: ProfileMappingAction) -> &'static str {
    match action {
        ProfileMappingAction::Created => "imports.profile.action_created",
        ProfileMappingAction::Replaced => "imports.profile.action_replaced",
        ProfileMappingAction::Skipped => "imports.profile.action_skipped",
        ProfileMappingAction::Unchanged => "imports.profile.action_unchanged",
        ProfileMappingAction::Conflict => "imports.profile.action_conflict",
        ProfileMappingAction::WouldCreate => "imports.profile.action_would_create",
        ProfileMappingAction::WouldReplace => "imports.profile.action_would_replace",
    }
}

/// What the report means for the person, in one sentence (an interface key).
pub(crate) fn verdict_key(r: &ProfileImportReport) -> &'static str {
    let changes = r
        .custom_fields
        .iter()
        .any(|f| f.action == ProfileFieldAction::WouldCreate)
        || r.mappings.iter().any(|m| {
            matches!(
                m.action,
                ProfileMappingAction::WouldCreate | ProfileMappingAction::WouldReplace
            )
        });
    if r.applied {
        "imports.profile.verdict_applied"
    } else if r.conflicts > 0 {
        "imports.profile.verdict_conflicts"
    } else if changes {
        "imports.profile.verdict_ready"
    } else {
        "imports.profile.verdict_nothing"
    }
}

/// Whether the person has something to choose: a stored mapping differs from the profile's.
pub(crate) fn has_existing_choice(r: &ProfileImportReport) -> bool {
    r.mappings
        .iter()
        .any(|m| m.exists && m.action != ProfileMappingAction::Unchanged)
}

pub(crate) fn choice_key(choice: OnExistingMapping) -> &'static str {
    match choice {
        OnExistingMapping::Replace => "replace",
        OnExistingMapping::Skip => "skip",
        OnExistingMapping::Error => "error",
    }
}

pub(crate) fn choice_from_key(key: &str) -> OnExistingMapping {
    match key {
        "replace" => OnExistingMapping::Replace,
        _ => OnExistingMapping::Skip,
    }
}

/// The two actions next to the saved mappings, with their dialogs. `on_imported` runs after a
/// profile was stored, so the list of saved mappings can be read again.
#[component]
pub(crate) fn ProfileActions(
    ctx: AppContext,
    fb: Feedback,
    on_imported: Callback<()>,
) -> impl IntoView {
    let export_open = RwSignal::new(false);
    let import_open = RwSignal::new(false);
    view! {
        <button type="button" class="tc-btn" data-target="admin-import-profile-export-open"
            on:click=move |_| export_open.set(true)>
            {move || t("imports.profile.export")}
        </button>
        <button type="button" class="tc-btn" data-target="admin-import-profile-import-open"
            on:click=move |_| import_open.set(true)>
            {move || t("imports.profile.import")}
        </button>
        <Show when=move || export_open.get()>
            <ExportDialog ctx fb on_close=Callback::new(move |()| export_open.set(false)) />
        </Show>
        <Show when=move || import_open.get()>
            <ImportDialog ctx fb on_imported on_close=Callback::new(move |()| import_open.set(false)) />
        </Show>
    }
}

#[component]
fn ExportDialog(ctx: AppContext, fb: Feedback, on_close: Callback<()>) -> impl IntoView {
    let mappings = RwSignal::new(Option::<Result<Vec<ImportMapping>, String>>::None);
    let selected = RwSignal::new(BTreeSet::<Uuid>::new());
    let name = RwSignal::new(String::new());
    let busy = RwSignal::new(false);
    let error = RwSignal::new(Option::<String>::None);
    // What the last export noticed, with the message that it was saved.
    let saved = RwSignal::new(Option::<(String, Vec<String>)>::None);

    spawn_api(
        ctx,
        |c| async move { c.list_all_import_mappings().await },
        move |res| {
            set_alive(
                mappings,
                Some(res.map(ordered).map_err(|e| e.user_message())),
            );
        },
    );

    let on_export = move |_| {
        let ids: Vec<Uuid> = selected.get_untracked().into_iter().collect();
        if ids.is_empty() || busy.get_untracked() {
            return;
        }
        if ids.len() > MAX_MAPPINGS {
            error.set(Some(t("imports.profile.too_many")));
            return;
        }
        let typed = name.get_untracked().trim().to_string();
        let filename = export_filename(&typed);
        let req = ProfileExportRequest {
            mapping_ids: ids,
            name: (!typed.is_empty()).then_some(typed),
        };
        busy.set(true);
        error.set(None);
        saved.set(None);
        spawn_api(
            ctx,
            move |c| async move { c.export_import_profile(&req).await },
            move |res| {
                if !set_alive(busy, false) {
                    return;
                }
                let done = res.map_err(|e| e.user_message()).and_then(|bytes| {
                    save_file(&filename, "application/json", &bytes)
                        .map(|()| export_warnings(&bytes))
                });
                match done {
                    Ok(warnings) => {
                        // The browser may store the file under another name, so none is named here.
                        let message = t("imports.profile.saved");
                        if warnings.is_empty() {
                            fb.ok(message);
                            on_close.run(());
                        } else {
                            saved.set(Some((message, warnings)));
                        }
                    }
                    Err(msg) => error.set(Some(msg)),
                }
            },
        );
    };

    let footer = ViewFn::from(move || {
        view! {
            <button type="button" class="tc-btn" data-target="admin-import-profile-export-cancel"
                on:click=move |_| on_close.run(())>
                {move || t("ui.close")}
            </button>
            <button type="button" class="tc-btn tc-btn-primary" data-target="admin-import-profile-export-save"
                disabled=move || busy.get() || selected.with(BTreeSet::is_empty)
                on:click=on_export>
                {move || t("imports.profile.export_save")}
            </button>
        }
    });

    view! {
        <Modal open=Signal::derive(|| true) title=Signal::derive(|| t("imports.profile.export_title"))
            on_close=on_close target="admin-import-profile-export" footer=footer>
            <p class="tc-label">{move || t("imports.profile.export_help")}</p>
            <label class="tc-field">
                <span class="tc-label">{move || t("imports.profile.name")}</span>
                <input class="tc-input" type="text" maxlength="100" data-target="admin-import-profile-export-name"
                    prop:value=move || name.get()
                    on:input=move |ev| name.set(event_target_value(&ev)) />
            </label>
            {move || match mappings.get() {
                None => view! { <p role="status">{move || t("imports.profile.loading")}</p> }.into_any(),
                Some(Err(msg)) => view! { <div class="tc-alert-error" role="alert">{msg}</div> }.into_any(),
                Some(Ok(list)) if list.is_empty() => view! {
                    <p data-target="admin-import-profile-export-none">{move || t("imports.profile.no_mappings")}</p>
                }.into_any(),
                Some(Ok(list)) => view! {
                    <fieldset class="tc-field" data-target="admin-import-profile-export-list">
                        <legend class="tc-label">{move || t("imports.profile.choose_mappings")}</legend>
                        <ul class="tc-unstyled-list">
                            {list.into_iter().map(|m| {
                                let id = m.id;
                                let label = format!("{} \u{b7} {}", entity_label(&m.entity), m.name);
                                view! {
                                    <li>
                                        <label>
                                            <input type="checkbox"
                                                data-target=format!("admin-import-profile-export-{}-{}", m.entity, m.name)
                                                prop:checked=move || selected.with(|s| s.contains(&id))
                                                on:change=move |ev| {
                                                    let on = event_target_checked(&ev);
                                                    selected.update(|s| {
                                                        if on { s.insert(id); } else { s.remove(&id); }
                                                    });
                                                } />
                                            " "
                                            {label}
                                        </label>
                                    </li>
                                }
                            }).collect_view()}
                        </ul>
                    </fieldset>
                }.into_any(),
            }}
            {move || error.get().map(|msg| view! {
                <div class="tc-alert-error tc-mt-sm" role="alert" data-target="admin-import-profile-export-error">{msg}</div>
            })}
            {move || saved.get().map(|(message, warnings)| view! {
                <div class="tc-mt-sm" role="status" data-target="admin-import-profile-export-warnings">
                    <p>{message}</p>
                    <p class="tc-label">{move || t("imports.profile.warnings")}</p>
                    <ul>{warnings.into_iter().map(|w| view! { <li>{w}</li> }).collect_view()}</ul>
                </div>
            })}
        </Modal>
    }
}

#[component]
fn ImportDialog(
    ctx: AppContext,
    fb: Feedback,
    on_imported: Callback<()>,
    on_close: Callback<()>,
) -> impl IntoView {
    // The chosen file with its document, the report of its check or import, what went wrong.
    let chosen = RwSignal::new(Option::<(String, serde_json::Value)>::None);
    let choice = RwSignal::new(OnExistingMapping::Skip);
    let report = RwSignal::new(Option::<ProfileImportReport>::None);
    let error = RwSignal::new(Option::<String>::None);
    let busy = RwSignal::new(false);

    // A check stores nothing; an import does, and then the saved mappings are read again.
    let run_seq = StoredValue::new(0_u64);
    let run = move |dry_run: bool| {
        let Some((_, profile)) = chosen.get_untracked() else {
            return;
        };
        let req = ProfileImportRequest {
            profile,
            dry_run,
            on_existing_mapping: choice.get_untracked(),
        };
        let generation = bump(run_seq);
        busy.set(true);
        error.set(None);
        spawn_api(
            ctx,
            move |c| async move { c.import_import_profile(&req).await },
            move |res| {
                // The wizard outlives the dialog: it hears of a stored profile even when the
                // dialog was closed before the answer.
                if res.as_ref().is_ok_and(|r| r.applied) {
                    fb.ok(t("imports.profile.verdict_applied"));
                    on_imported.run(());
                }
                if !is_current(run_seq, generation) || !set_alive(busy, false) {
                    return;
                }
                match res {
                    Ok(r) => report.set(Some(r)),
                    Err(err) => {
                        report.set(None);
                        error.set(Some(err.user_message()));
                    }
                }
            },
        );
    };

    let on_choose = move |ev: leptos::ev::Event| {
        if busy.get_untracked() {
            return;
        }
        busy.set(true);
        begin_file_read(
            ev,
            MAX_FILE_BYTES,
            "The file is too large: a profile can be up to 8 MiB.",
            move |res| {
                let picked = match res {
                    Ok(p) => p,
                    Err(msg) => {
                        if set_alive(busy, false) && !msg.is_empty() {
                            error.set(Some(msg));
                        }
                        return;
                    }
                };
                if !set_alive(report, None) {
                    return;
                }
                match parse_profile(&picked.bytes) {
                    Ok(document) => {
                        chosen.set(Some((picked.name, document)));
                        run(true);
                    }
                    Err(key) => {
                        busy.set(false);
                        chosen.set(None);
                        error.set(Some(format!("{}: {}", picked.name, t(key))));
                    }
                }
            },
        );
    };

    let can_apply = move || {
        !busy.get() && report.with(|r| r.as_ref().is_some_and(|r| !r.applied && r.conflicts == 0))
    };

    let footer = ViewFn::from(move || {
        view! {
            <button type="button" class="tc-btn" data-target="admin-import-profile-import-cancel"
                on:click=move |_| on_close.run(())>
                {move || t("ui.close")}
            </button>
            <Show when=move || report.with(|r| r.as_ref().is_some_and(|r| !r.applied))>
                <button type="button" class="tc-btn tc-btn-primary" data-target="admin-import-profile-apply"
                    disabled=move || !can_apply()
                    on:click=move |_| run(false)>
                    {move || t("imports.profile.apply")}
                </button>
            </Show>
        }
    });

    view! {
        <Modal open=Signal::derive(|| true) title=Signal::derive(|| t("imports.profile.import_title"))
            on_close=on_close target="admin-import-profile-import" footer=footer>
            <p class="tc-label">{move || t("imports.profile.import_help")}</p>
            <div class="tc-field">
                <label class="tc-label" for="admin-import-profile-file">{move || t("imports.profile.choose_file")}</label>
                <input id="admin-import-profile-file" data-target="admin-import-profile-file" type="file"
                    class="tc-input" accept=".json,application/json"
                    disabled=move || busy.get()
                    on:change=on_choose />
            </div>
            <Show when=move || busy.get()>
                <p role="status" data-target="admin-import-profile-busy">{move || t("imports.profile.working")}</p>
            </Show>
            {move || error.get().map(|msg| view! {
                <div class="tc-alert-error tc-mt-sm" role="alert" data-target="admin-import-profile-error">{msg}</div>
            })}
            {move || report.get().map(|r| {
                let file = chosen.with(|c| c.as_ref().map(|(name, _)| name.clone()).unwrap_or_default());
                let offer_choice = has_existing_choice(&r) && !r.applied;
                let verdict = verdict_key(&r);
                let no_fields = r.custom_fields.is_empty();
                let no_mappings = r.mappings.is_empty();
                view! {
                    <div class="tc-mt-sm" data-target="admin-import-profile-report">
                        <p class="tc-m-0">
                            <strong data-target="admin-import-profile-name">{r.name.clone()}</strong>
                            <span class="tc-label tc-block">{file}</span>
                        </p>
                        <p role="status" class="tc-mt-sm" data-target="admin-import-profile-verdict">{move || t(verdict)}</p>
                        {offer_choice.then(|| view! {
                            <label class="tc-field">
                                <span class="tc-label">{move || t("imports.profile.existing")}</span>
                                <select class="tc-select" data-target="admin-import-profile-existing"
                                    disabled=move || busy.get()
                                    prop:value=move || choice_key(choice.get())
                                    on:change=move |ev| {
                                        choice.set(choice_from_key(&event_target_value(&ev)));
                                        run(true);
                                    }>
                                    <option value="skip">{move || t("imports.profile.existing_skip")}</option>
                                    <option value="replace">{move || t("imports.profile.existing_replace")}</option>
                                </select>
                            </label>
                        })}
                        {(!no_fields).then(|| view! {
                            <div class="tc-table-wrap">
                                <table class="tc-table" data-target="admin-import-profile-fields">
                                    <caption class="tc-label">{move || t("imports.profile.fields")}</caption>
                                    <thead>
                                        <tr>
                                            <th scope="col">{move || t("imports.profile.col_item")}</th>
                                            <th scope="col">{move || t("imports.profile.col_result")}</th>
                                            <th scope="col">{move || t("imports.profile.col_note")}</th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        {r.custom_fields.iter().map(|f| view! {
                                            <tr data-action=field_action_key(f.action)>
                                                <td>{format!("{} \u{b7} {}", f.entity.as_str(), f.key)}</td>
                                                <td>{let key = field_action_key(f.action); move || t(key)}</td>
                                                <td>{f.detail.clone().unwrap_or_default()}</td>
                                            </tr>
                                        }).collect_view()}
                                    </tbody>
                                </table>
                            </div>
                        })}
                        {(!no_mappings).then(|| view! {
                            <div class="tc-table-wrap">
                                <table class="tc-table" data-target="admin-import-profile-mappings">
                                    <caption class="tc-label">{move || t("imports.profile.mappings")}</caption>
                                    <thead>
                                        <tr>
                                            <th scope="col">{move || t("imports.profile.col_item")}</th>
                                            <th scope="col">{move || t("imports.profile.col_result")}</th>
                                            <th scope="col">{move || t("imports.profile.col_note")}</th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        {r.mappings.iter().map(|m| view! {
                                            <tr data-action=mapping_action_key(m.action)>
                                                <td>{format!("{} \u{b7} {}", entity_label(&m.entity), m.name)}</td>
                                                <td>{let key = mapping_action_key(m.action); move || t(key)}</td>
                                                <td>{m.problems.join(" ")}</td>
                                            </tr>
                                        }).collect_view()}
                                    </tbody>
                                </table>
                            </div>
                        })}
                        {(!r.warnings.is_empty()).then(|| view! {
                            <div data-target="admin-import-profile-warnings">
                                <p class="tc-label">{move || t("imports.profile.warnings")}</p>
                                <ul>{r.warnings.iter().map(|w| view! { <li>{w.clone()}</li> }).collect_view()}</ul>
                            </div>
                        })}
                    </div>
                }
            })}
        </Modal>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{DateTime, Utc};
    use tradocraft_api_client::custom_fields::CustomFieldEntity;
    use tradocraft_api_client::imports::{
        MatchOn, OnDuplicate, ProfileFieldReport, ProfileMappingReport,
    };

    fn mapping(entity: &str, name: &str) -> ImportMapping {
        ImportMapping {
            id: Uuid::now_v7(),
            entity: entity.into(),
            name: name.into(),
            columns: Vec::new(),
            filters: Vec::new(),
            on_duplicate: OnDuplicate::Error,
            created_at: DateTime::<Utc>::default(),
            updated_at: DateTime::<Utc>::default(),
            match_on: MatchOn::Key,
        }
    }

    fn report(
        fields: &[ProfileFieldAction],
        mappings: &[(ProfileMappingAction, bool)],
        applied: bool,
    ) -> ProfileImportReport {
        let conflicts = fields
            .iter()
            .filter(|a| **a == ProfileFieldAction::Conflict)
            .count()
            + mappings
                .iter()
                .filter(|(a, _)| *a == ProfileMappingAction::Conflict)
                .count();
        ProfileImportReport {
            name: "Legacy".into(),
            dry_run: !applied,
            applied,
            conflicts: conflicts as u32,
            custom_fields: fields
                .iter()
                .map(|a| ProfileFieldReport {
                    entity: CustomFieldEntity::Customer,
                    key: "service_region".into(),
                    action: *a,
                    detail: None,
                })
                .collect(),
            mappings: mappings
                .iter()
                .map(|(a, exists)| ProfileMappingReport {
                    entity: "customers".into(),
                    name: "Legacy customers".into(),
                    action: *a,
                    exists: *exists,
                    problems: Vec::new(),
                })
                .collect(),
            warnings: Vec::new(),
        }
    }

    #[test]
    fn an_exported_file_is_named_after_the_profile() {
        assert_eq!(
            export_filename(" Legacy 2027 "),
            "Legacy-2027.import-profile.json"
        );
        assert_eq!(export_filename("a/b"), "a-b.import-profile.json");
        assert_eq!(export_filename(""), "profile.import-profile.json");
        assert_eq!(export_filename("../"), "profile.import-profile.json");
    }

    #[test]
    fn only_a_json_object_goes_to_the_server() {
        assert!(parse_profile(br#"{"format":"tradocraft-import-profile"}"#).is_ok());
        assert_eq!(
            parse_profile(b"code;name").unwrap_err(),
            "imports.profile.not_json"
        );
        assert_eq!(
            parse_profile(b"[1, 2]").unwrap_err(),
            "imports.profile.not_object"
        );
    }

    #[test]
    fn the_warnings_of_an_export_are_read_from_the_file() {
        assert_eq!(
            export_warnings(br#"{"name":"x","warnings":["first","second"]}"#),
            ["first", "second"]
        );
        assert!(export_warnings(br#"{"name":"x"}"#).is_empty());
        assert!(export_warnings(b"not json").is_empty());
    }

    #[test]
    fn the_checklist_is_ordered_by_entity_and_name() {
        let list = ordered(vec![
            mapping("products", "b"),
            mapping("customers", "Zed"),
            mapping("products", "A"),
            mapping("customers", "alpha"),
        ]);
        let names: Vec<String> = list
            .iter()
            .map(|m| format!("{}/{}", m.entity, m.name))
            .collect();
        assert_eq!(
            names,
            [
                "customers/alpha",
                "customers/Zed",
                "products/A",
                "products/b"
            ]
        );
    }

    #[test]
    fn the_verdict_says_whether_anything_was_or_would_be_stored() {
        use ProfileFieldAction as F;
        use ProfileMappingAction as M;
        let key = |r: ProfileImportReport| verdict_key(&r);
        assert_eq!(
            key(report(&[F::Created], &[(M::Created, false)], true)),
            "imports.profile.verdict_applied"
        );
        assert_eq!(
            key(report(&[F::WouldCreate], &[(M::Conflict, true)], false)),
            "imports.profile.verdict_conflicts"
        );
        assert_eq!(
            key(report(&[F::Unchanged], &[(M::WouldReplace, true)], false)),
            "imports.profile.verdict_ready"
        );
        assert_eq!(
            key(report(&[F::WouldCreate], &[], false)),
            "imports.profile.verdict_ready"
        );
        assert_eq!(
            key(report(
                &[F::Unchanged],
                &[(M::Unchanged, true), (M::Skipped, true)],
                false
            )),
            "imports.profile.verdict_nothing"
        );
    }

    #[test]
    fn the_choice_is_offered_only_when_a_stored_mapping_differs() {
        use ProfileMappingAction as M;
        assert!(!has_existing_choice(&report(
            &[],
            &[(M::WouldCreate, false), (M::Unchanged, true)],
            false
        )));
        for action in [M::WouldReplace, M::Skipped, M::Conflict] {
            assert!(has_existing_choice(&report(&[], &[(action, true)], false)));
        }
        // A mapping that does not fit this installation and is not stored: nothing to choose.
        assert!(!has_existing_choice(&report(
            &[],
            &[(M::Conflict, false)],
            false
        )));
        assert_eq!(
            choice_from_key(choice_key(OnExistingMapping::Replace)),
            OnExistingMapping::Replace
        );
        assert_eq!(
            choice_from_key(choice_key(OnExistingMapping::Skip)),
            OnExistingMapping::Skip
        );
        // The dialog never sends "refuse": an unknown key keeps what is stored.
        assert_eq!(choice_from_key("error"), OnExistingMapping::Skip);
    }

    #[test]
    fn every_action_has_its_own_words() {
        use ProfileMappingAction as M;
        let all = [
            M::Created,
            M::Replaced,
            M::Skipped,
            M::Unchanged,
            M::Conflict,
            M::WouldCreate,
            M::WouldReplace,
        ];
        let keys: BTreeSet<&str> = all.iter().map(|a| mapping_action_key(*a)).collect();
        assert_eq!(keys.len(), all.len());
        for key in keys {
            assert!(SOURCE.iter().any(|(k, _)| *k == key), "{key}");
        }
        for action in [
            ProfileFieldAction::Created,
            ProfileFieldAction::Unchanged,
            ProfileFieldAction::Conflict,
            ProfileFieldAction::WouldCreate,
        ] {
            let key = field_action_key(action);
            assert!(SOURCE.iter().any(|(k, _)| *k == key), "{key}");
        }
    }

    #[test]
    fn every_text_key_the_dialogs_use_is_in_the_source_catalogue() {
        let code = include_str!("import_profiles.rs");
        let mut checked = 0;
        // Written in two parts, so that this test does not find its own needle.
        let prefix = format!("imports.{}.", "profile");
        for part in code.split(&format!("\"{prefix}")).skip(1) {
            let Some(rest) = part.split('"').next() else {
                continue;
            };
            if rest.is_empty() || rest.contains(' ') {
                continue;
            }
            let key = format!("{prefix}{rest}");
            assert!(
                SOURCE.iter().any(|(k, _)| *k == key),
                "{key} is missing in the i18n SOURCE"
            );
            checked += 1;
        }
        assert!(checked > 30);
    }
}
