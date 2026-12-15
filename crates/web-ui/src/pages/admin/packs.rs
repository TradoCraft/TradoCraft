//! Administration, section "Packs" (ADR 0114): choose an integrator's pack file, see what a load
//! would do, load it, and see which packs the company holds. Mirrors `packs_page.dart`.

use chrono::{DateTime, Utc};
use leptos::prelude::*;
use tradocraft_api_client::{LoadedPack, PackItem, PackItemKind, PackOutcome, PackReport};

use super::{begin_file_read, bump, is_current, save_file, spawn_api, Feedback, FeedbackView};
use crate::pages::set_alive;
use crate::state::AppContext;

/// The largest pack the server takes (ADR 0114).
const MAX_FILE_BYTES: usize = 50 * 1024 * 1024;

/// The document in a chosen file. Only "is it a JSON object" is decided here; what a pack may
/// hold is the server's answer, so the screen never disagrees with the endpoint.
pub(crate) fn parse_pack(bytes: &[u8]) -> Result<serde_json::Value, String> {
    let value: serde_json::Value = serde_json::from_slice(bytes)
        .map_err(|_| "This file is not a JSON document.".to_string())?;
    if value.is_object() {
        Ok(value)
    } else {
        Err("This file is not a pack: it must hold one JSON object.".to_string())
    }
}

pub(crate) fn kind_name(kind: PackItemKind) -> &'static str {
    match kind {
        PackItemKind::ProductFamily => "Product family",
        PackItemKind::PriceZone => "Price zone",
        PackItemKind::BaselineItemType => "Site baseline type",
        PackItemKind::AttributeDefinition => "Attribute",
        PackItemKind::MatchRule => "Match rule",
        PackItemKind::ZoneMarkups => "Markups of price zone",
        PackItemKind::ImportMapping => "Import mapping",
        PackItemKind::Configurator => "Configurator",
        PackItemKind::DocumentTemplate => "Document template",
    }
}

/// The same words before and after the load: "New" is created, or would be.
pub(crate) fn outcome_name(outcome: PackOutcome) -> &'static str {
    match outcome {
        PackOutcome::Created => "New",
        PackOutcome::Updated => "Changed",
        PackOutcome::Unchanged => "Unchanged",
        PackOutcome::Error => "Problem",
    }
}

/// `New: 2 · Changed: 1 · Unchanged: 14 · Problems: 0`.
pub(crate) fn counts(r: &PackReport) -> String {
    format!(
        "New: {} \u{b7} Changed: {} \u{b7} Unchanged: {} \u{b7} Problems: {}",
        r.created, r.updated, r.unchanged, r.errors
    )
}

/// The items worth reading: the problems first, then what is new or changed, each group in the
/// order of the pack. Unchanged items are only counted.
pub(crate) fn listed(r: &PackReport) -> Vec<PackItem> {
    let of = |wanted: bool| {
        r.items
            .iter()
            .filter(move |i| {
                i.outcome != PackOutcome::Unchanged && (i.outcome == PackOutcome::Error) == wanted
            })
            .cloned()
    };
    of(true).chain(of(false)).collect()
}

/// What the report means for the person, in one sentence.
pub(crate) fn verdict(r: &PackReport) -> &'static str {
    if r.applied {
        "The pack was loaded."
    } else if r.errors > 0 {
        "The pack has problems and cannot be loaded. Nothing was stored."
    } else if r.created + r.updated == 0 {
        "Everything in this pack is already in place. Loading it changes nothing."
    } else {
        "The pack can be loaded. Nothing is stored yet."
    }
}

/// The name of an exported file: `site-7.json`, or `site.json` without a version. Whatever
/// could not be part of a file name becomes `-`.
pub(crate) fn export_filename(code: &str, version: &str) -> String {
    let safe = |text: &str| -> String {
        text.trim()
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-') {
                    c
                } else {
                    '-'
                }
            })
            .collect()
    };
    match (safe(code), safe(version)) {
        (code, version) if version.is_empty() => format!("{code}.json"),
        (code, version) => format!("{code}-{version}.json"),
    }
}

pub(crate) fn day(d: DateTime<Utc>) -> String {
    use chrono::Datelike;
    let d = d.date_naive();
    format!("{:02}/{:02}/{:04}", d.day(), d.month(), d.year())
}

#[component]
pub fn PacksSection() -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let fb = Feedback::new();

    let loaded = RwSignal::new(Option::<Vec<LoadedPack>>::None);
    let reload = RwSignal::new(0_u64);
    let load_error = RwSignal::new(Option::<String>::None);

    // The chosen file with its document, the report of its check or load, and what went wrong.
    let chosen = RwSignal::new(Option::<(String, serde_json::Value)>::None);
    let report = RwSignal::new(Option::<PackReport>::None);
    let error = RwSignal::new(Option::<String>::None);
    let busy = RwSignal::new(false);

    let list_seq = StoredValue::new(0_u64);
    Effect::new(move |_| {
        let _ = reload.get();
        load_error.set(None);
        let generation = bump(list_seq);
        spawn_api(
            ctx,
            |c| async move { c.list_packs().await },
            move |res| {
                if !is_current(list_seq, generation) {
                    return;
                }
                match res {
                    Ok(list) => {
                        set_alive(loaded, Some(list));
                    }
                    Err(err) => {
                        set_alive(load_error, Some(err.user_message()));
                    }
                }
            },
        );
    });

    // A check stores nothing; a load does, and then the list of packs is read again.
    let run_seq = StoredValue::new(0_u64);
    let run = move |dry_run: bool| {
        let Some((_, document)) = chosen.get_untracked() else {
            return;
        };
        let generation = bump(run_seq);
        busy.set(true);
        error.set(None);
        spawn_api(
            ctx,
            move |c| async move { c.load_pack(&document, dry_run).await },
            move |res| {
                if !is_current(run_seq, generation) || !set_alive(busy, false) {
                    return;
                }
                match res {
                    Ok(r) => {
                        if r.applied {
                            fb.ok("The pack was loaded.");
                            reload.update(|n| *n += 1);
                        }
                        report.set(Some(r));
                    }
                    Err(err) => {
                        // The report of the check no longer holds: the server's sentence
                        // takes its place.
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
        // Busy from the choice on: a load of the previous file must not overlap the read and the
        // check of this one.
        busy.set(true);
        begin_file_read(
            ev,
            MAX_FILE_BYTES,
            "The file is too large: a pack can be up to 50 MiB.",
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
                match parse_pack(&picked.bytes) {
                    Ok(document) => {
                        chosen.set(Some((picked.name, document)));
                        run(true);
                    }
                    Err(msg) => {
                        busy.set(false);
                        chosen.set(None);
                        error.set(Some(format!("{}: {msg}", picked.name)));
                    }
                }
            },
        );
    };

    // Export: the header of the pack to write, and what went wrong.
    let export_code = RwSignal::new(String::new());
    let export_name = RwSignal::new(String::new());
    let export_version = RwSignal::new(String::new());
    let export_error = RwSignal::new(Option::<String>::None);
    let exporting = RwSignal::new(false);
    let on_export = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let code = export_code.get_untracked().trim().to_string();
        if code.is_empty() {
            export_error.set(Some("Give the pack a code.".into()));
            return;
        }
        let name = export_name.get_untracked().trim().to_string();
        let version = export_version.get_untracked().trim().to_string();
        let filename = export_filename(&code, &version);
        exporting.set(true);
        export_error.set(None);
        spawn_api(
            ctx,
            move |c| async move {
                let name = (!name.is_empty()).then_some(name.as_str());
                let version = (!version.is_empty()).then_some(version.as_str());
                c.export_pack(&code, name, version).await
            },
            move |res| {
                if !set_alive(exporting, false) {
                    return;
                }
                match res
                    .map_err(|e| e.user_message())
                    .and_then(|bytes| save_file(&filename, "application/json", &bytes))
                {
                    Ok(()) => {
                        fb.ok(format!("Saved as {filename}"));
                    }
                    Err(msg) => export_error.set(Some(msg)),
                }
            },
        );
    };

    let can_load = move || {
        !busy.get() && report.with(|r| r.as_ref().is_some_and(|r| !r.applied && r.errors == 0))
    };

    view! {
        <section data-target="admin-packs" aria-labelledby="admin-packs-title">
            <div class="tc-page-header tc-mb-sm">
                <h2 id="admin-packs-title" class="tc-page-title tc-fs-18">"Packs"</h2>
            </div>
            <p class="tc-label tc-mb-md">
                "A pack is one file from your integrator with product families, price zones and their markups, site baseline \
                 types, attributes, match rules, import mappings, configurators and document templates. Choose the file \
                 to see what loading it would do; nothing is stored until you load it. A load creates what is missing \
                 and updates what differs. Items that are not in the pack are kept, with one exception: for each \
                 price zone listed under markups in the pack, its markups are replaced, so markups the pack \
                 does not list for that zone are removed. Loading markups does not change any prices. Loading \
                 the same pack again changes nothing."
            </p>
            <FeedbackView fb prefix="admin-packs" />

            <div class="tc-card tc-mb-md">
                <div class="tc-field">
                    <label class="tc-label" for="admin-packs-file">
                        {move || if chosen.with(Option::is_some) { "Choose another pack file" } else { "Choose pack file" }}
                    </label>
                    <input id="admin-packs-file" data-target="admin-packs-file" type="file" class="tc-input"
                        accept=".json,application/json"
                        disabled=move || busy.get()
                        on:change=on_choose />
                </div>
                <Show when=move || busy.get()>
                    <p role="status" data-target="admin-packs-busy">"Working..."</p>
                </Show>
                {move || error.get().map(|msg| view! {
                    <div class="tc-alert-error tc-mt-sm" role="alert" data-target="admin-packs-error">{msg}</div>
                })}
                {move || report.get().map(|r| {
                    let file = chosen.with(|c| c.as_ref().map(|(name, _)| name.clone()).unwrap_or_default());
                    let items = listed(&r);
                    let nothing_listed = items.is_empty();
                    let hidden = r.unchanged;
                    view! {
                        <div class="tc-mt-sm" data-target="admin-packs-report">
                            <p class="tc-m-0">
                                <strong data-target="admin-packs-name">{r.pack.name.clone()}</strong>
                                <span class="tc-label tc-block">
                                    {format!("{} \u{b7} version {} \u{b7} {file}", r.pack.code, r.pack.version)}
                                </span>
                            </p>
                            <p role="status" class="tc-mt-sm" data-target="admin-packs-verdict">{verdict(&r)}</p>
                            <p class="tc-label" data-target="admin-packs-counts">{counts(&r)}</p>
                            <Show when=move || !nothing_listed>
                                <div class="tc-table-wrap">
                                    <table class="tc-table" data-target="admin-packs-items">
                                        <thead>
                                            <tr>
                                                <th scope="col">"Kind"</th>
                                                <th scope="col">"Item"</th>
                                                <th scope="col">"Result"</th>
                                                <th scope="col">"Problem"</th>
                                            </tr>
                                        </thead>
                                        <tbody>
                                            {items.iter().map(|i| view! {
                                                <tr data-outcome=outcome_name(i.outcome)>
                                                    <td>{kind_name(i.kind)}</td>
                                                    <td>{i.key.clone()}</td>
                                                    <td>{outcome_name(i.outcome)}</td>
                                                    <td>{i.message.clone().unwrap_or_default()}</td>
                                                </tr>
                                            }).collect_view()}
                                        </tbody>
                                    </table>
                                </div>
                            </Show>
                            <Show when=move || { hidden > 0 && !nothing_listed }>
                                <p class="tc-label tc-mt-sm">{format!("Unchanged items are not listed ({hidden}).")}</p>
                            </Show>
                        </div>
                    }
                })}
                <Show when=move || report.with(|r| r.as_ref().is_some_and(|r| !r.applied))>
                    <div class="tc-toolbar tc-mt-sm">
                        <button type="button" data-target="admin-packs-load" class="tc-btn tc-btn-primary"
                            disabled=move || !can_load()
                            on:click=move |_| run(false)>
                            "Load pack"
                        </button>
                    </div>
                </Show>
            </div>

            <h3 id="admin-packs-loaded-title">"Loaded packs"</h3>
            {move || load_error.get().map(|msg| view! {
                <div class="tc-alert-error tc-mb-md" role="alert" data-target="admin-packs-load-error">
                    {msg}
                    " "
                    <button type="button" class="tc-btn tc-btn-sm" on:click=move |_| reload.update(|n| *n += 1)>"Retry"</button>
                </div>
            })}
            <Show
                when=move || loaded.with(Option::is_some)
                fallback=|| view! { <p class="tc-label">"Loading packs..."</p> }
            >
                <Show when=move || loaded.with(|l| l.as_ref().is_some_and(Vec::is_empty))>
                    <p class="tc-label" data-target="admin-packs-none">"No pack has been loaded yet."</p>
                </Show>
                <ul data-target="admin-packs-list" class="tc-unstyled-list" aria-labelledby="admin-packs-loaded-title">
                    <For
                        each=move || loaded.get().unwrap_or_default()
                        key=|p| format!("{p:?}")
                        children=move |p| view! {
                            <li class="tc-card tc-mb-sm" data-target=format!("admin-packs-loaded-{}", p.code)>
                                <strong>{p.name.clone()}</strong>
                                <span class="tc-label tc-block">
                                    {format!("{} \u{b7} version {} \u{b7} loaded {}", p.code, p.version, day(p.loaded_at))}
                                </span>
                                <span class="tc-label tc-block">
                                    {format!("Last load: {} new, {} changed, {} unchanged", p.created, p.updated, p.unchanged)}
                                </span>
                            </li>
                        }
                    />
                </ul>
            </Show>

            <h3 id="admin-packs-export-title">"Export as a pack"</h3>
            <form class="tc-card" data-target="admin-packs-export" on:submit=on_export aria-labelledby="admin-packs-export-title">
                <p class="tc-label tc-mt-0">
                    "Writes the configuration of this company to a pack file: every product family, price zone with its \
                     markups, site baseline type, attribute, match rule and saved import mapping, the active revision \
                     of every configurator in use, and the company's own document templates. Keep the file in a repository or load it into another \
                     installation. Loading it back here changes nothing, unless a configurator in the file has \
                     a draft revision: then the load is refused, so the draft is not overwritten."
                </p>
                <fieldset style="border: none; padding: 0; margin: 0; min-width: 0;" disabled=move || exporting.get()>
                    <div class="tc-form-grid">
                        <div class="tc-field">
                            <label class="tc-label" for="admin-packs-export-code">"Code (lowercase letters, digits, . _ -)"</label>
                            <input id="admin-packs-export-code" data-target="admin-packs-export-code" class="tc-input" type="text" maxlength="60" required
                                prop:value=move || export_code.get()
                                on:input=move |ev| export_code.set(event_target_value(&ev)) />
                        </div>
                        <div class="tc-field">
                            <label class="tc-label" for="admin-packs-export-name">"Name (the code when empty)"</label>
                            <input id="admin-packs-export-name" data-target="admin-packs-export-name" class="tc-input" type="text" maxlength="200"
                                prop:value=move || export_name.get()
                                on:input=move |ev| export_name.set(event_target_value(&ev)) />
                        </div>
                        <div class="tc-field">
                            <label class="tc-label" for="admin-packs-export-version">"Version (today's date when empty)"</label>
                            <input id="admin-packs-export-version" data-target="admin-packs-export-version" class="tc-input" type="text" maxlength="40"
                                prop:value=move || export_version.get()
                                on:input=move |ev| export_version.set(event_target_value(&ev)) />
                        </div>
                    </div>
                    {move || export_error.get().map(|msg| view! {
                        <div class="tc-alert-error tc-mt-sm" role="alert" data-target="admin-packs-export-error">{msg}</div>
                    })}
                    <div class="tc-toolbar tc-mt-sm">
                        <button type="submit" data-target="admin-packs-export-save" class="tc-btn tc-btn-primary">
                            "Export"
                        </button>
                    </div>
                </fieldset>
            </form>
        </section>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tradocraft_api_client::PackInfo;

    fn item(kind: PackItemKind, key: &str, outcome: PackOutcome) -> PackItem {
        PackItem {
            kind,
            key: key.into(),
            outcome,
            message: (outcome == PackOutcome::Error).then(|| "refused".to_string()),
        }
    }

    fn report(items: Vec<PackItem>, applied: bool) -> PackReport {
        let count = |o: PackOutcome| items.iter().filter(|i| i.outcome == o).count() as u32;
        PackReport {
            pack: PackInfo {
                code: "acme".into(),
                name: "Acme".into(),
                version: "1".into(),
            },
            dry_run: !applied,
            applied,
            created: count(PackOutcome::Created),
            updated: count(PackOutcome::Updated),
            unchanged: count(PackOutcome::Unchanged),
            errors: count(PackOutcome::Error),
            items,
        }
    }

    #[test]
    fn an_exported_file_is_named_after_the_pack() {
        assert_eq!(export_filename("site", "7"), "site-7.json");
        assert_eq!(export_filename(" site ", ""), "site.json");
        assert_eq!(export_filename("site", "2027/03 a"), "site-2027-03-a.json");
    }

    #[test]
    fn only_a_json_object_goes_to_the_server() {
        assert!(parse_pack(br#"{"format":"tradocraft.pack"}"#).is_ok());
        assert_eq!(
            parse_pack(b"code;name").unwrap_err(),
            "This file is not a JSON document."
        );
        assert!(parse_pack(b"[1, 2]")
            .unwrap_err()
            .contains("one JSON object"));
    }

    #[test]
    fn problems_come_first_and_unchanged_items_are_only_counted() {
        let r = report(
            vec![
                item(PackItemKind::ProductFamily, "FAM", PackOutcome::Unchanged),
                item(
                    PackItemKind::AttributeDefinition,
                    "shaft",
                    PackOutcome::Created,
                ),
                item(
                    PackItemKind::ImportMapping,
                    "products/Acme",
                    PackOutcome::Error,
                ),
                item(PackItemKind::Configurator, "FRAME", PackOutcome::Updated),
            ],
            false,
        );
        let keys: Vec<String> = listed(&r).into_iter().map(|i| i.key).collect();
        assert_eq!(keys, ["products/Acme", "shaft", "FRAME"]);
        assert_eq!(
            counts(&r),
            "New: 1 \u{b7} Changed: 1 \u{b7} Unchanged: 1 \u{b7} Problems: 1"
        );
    }

    #[test]
    fn the_verdict_says_whether_anything_was_or_would_be_stored() {
        let created = || {
            vec![item(
                PackItemKind::Configurator,
                "FRAME",
                PackOutcome::Created,
            )]
        };
        assert_eq!(verdict(&report(created(), true)), "The pack was loaded.");
        assert!(verdict(&report(created(), false)).starts_with("The pack can be loaded."));
        let same = vec![item(
            PackItemKind::Configurator,
            "FRAME",
            PackOutcome::Unchanged,
        )];
        assert!(verdict(&report(same, false)).contains("already in place"));
        let bad = vec![item(
            PackItemKind::Configurator,
            "FRAME",
            PackOutcome::Error,
        )];
        assert!(verdict(&report(bad, false)).contains("cannot be loaded"));
    }
}
