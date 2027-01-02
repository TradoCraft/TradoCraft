//! Interface texts of the web UI (ADR 0101, 0165). The English texts stay in the code, next to
//! their key: [`trs`] in a view, [`tr`] where a plain text is needed, [`trf`] with `{names}` to fill
//! in and [`trn`] for a number of things. `scripts/web-texts` collects them in `i18n/en.json` and
//! checks the translations beside it, which the browser loads when it needs them. Texts that an
//! administrator uploaded (the `web` domain of `core.translations`) lie on top of those.

use std::cell::Cell;
use std::collections::HashMap;

use leptos::prelude::*;

use crate::components::async_ops::{set_alive, spawn_api};
use crate::state::AppContext;

/// The languages that come with the web UI, English included.
pub const SHIPPED: [&str; 5] = ["en", "nl", "fr", "de", "es"];

/// Texts whose key is put together at run time, so that no call names them: `(key, English)`.
pub const SOURCE: &[(&str, &str)] = &[
    ("customers.err.website_long", "Website is at most 200 characters."),
    ("customers.err.mobile_long", "Mobile is at most 50 characters."),
    ("customers.err.fax_long", "Fax is at most 50 characters."),
    ("customers.err.reason_long", "The reason is at most 500 characters."),
    ("customers.err.delivery_street_long", "Street is at most 200 characters."),
    ("customers.err.delivery_postal_long", "Postal code is at most 30 characters."),
    ("customers.err.delivery_city_long", "City is at most 100 characters."),
    ("customers.err.delivery_country_required", "A delivery country is required when a delivery address is given."),
    ("customers.err.delivery_country_code", "Delivery country must be a 2-letter ISO code (e.g. BE)."),
    ("imports.profile.export", "Export profile…"),
    ("imports.profile.import", "Import profile…"),
    ("imports.profile.export_title", "Export an import profile"),
    ("imports.profile.export_help", "A profile is one file with the saved mappings you choose (columns, changes to values, fixed values, conditions and rules) and the additional fields they use. It holds no imported records and no company details, but fixed values, conditions and translated values are copied as they are: check them before you share the file."),
    ("imports.profile.name", "Name of the profile"),
    ("imports.profile.choose_mappings", "Saved mappings to put in the profile"),
    ("imports.profile.no_mappings", "There are no saved mappings yet. Save a mapping in the Columns step first."),
    ("imports.profile.loading", "Loading saved mappings..."),
    ("imports.profile.too_many", "A profile takes at most 100 mappings."),
    ("imports.profile.export_save", "Export"),
    ("imports.profile.saved", "Profile saved."),
    ("ui.close", "Close"),
    ("imports.profile.warnings", "Worth knowing:"),
    ("imports.profile.import_title", "Import an import profile"),
    ("imports.profile.import_help", "Choose a profile file to see what importing it would do. Nothing is stored until you choose Import. Additional fields that are missing are created; fields and mappings that exist are never changed without your say."),
    ("imports.profile.choose_file", "Profile file (.json)"),
    ("imports.profile.working", "Working..."),
    ("imports.profile.not_json", "This file is not a JSON document."),
    ("imports.profile.not_object", "This file is not an import profile: it must hold one JSON object."),
    ("imports.profile.apply", "Import"),
    ("imports.profile.existing", "Saved mappings with the same name that differ"),
    ("imports.profile.existing_skip", "Keep the mappings of this company"),
    ("imports.profile.existing_replace", "Replace them with the mappings of the profile"),
    ("imports.profile.fields", "Additional fields"),
    ("imports.profile.mappings", "Saved mappings"),
    ("imports.profile.col_item", "Item"),
    ("imports.profile.col_result", "Result"),
    ("imports.profile.col_note", "Note"),
    ("imports.profile.action_created", "Created"),
    ("imports.profile.action_replaced", "Replaced"),
    ("imports.profile.action_skipped", "Kept (differs from the profile)"),
    ("imports.profile.action_unchanged", "Already the same"),
    ("imports.profile.action_exists", "Exists already, kept as it is"),
    ("imports.profile.action_conflict", "Problem"),
    ("imports.profile.action_would_create", "Will be created"),
    ("imports.profile.action_would_replace", "Will be replaced"),
    ("imports.profile.verdict_applied", "The profile was imported."),
    ("imports.profile.verdict_conflicts", "The profile has problems and cannot be imported. Nothing was stored."),
    ("imports.profile.verdict_ready", "The profile can be imported. Nothing is stored yet."),
    ("imports.profile.verdict_nothing", "Importing this profile with the options chosen changes nothing."),
    ("imports.errors.leave_row_help", "Adds a condition under Skip rows: every row where {column} is “{value}” is left out."),
    ("imports.errors.blank_value_help", "Changes the values of {column}: “{value}” is read as an empty cell. On an existing record the field is cleared, or keeps its value if it cannot be empty."),
    ("imports.new_field.key", "Key"),
    ("imports.new_field.label", "Label"),
    ("imports.new_field.kind", "Kind"),
    ("imports.new_field.options", "Options, one per line"),
    ("imports.new_field.kind_text", "Text"),
    ("imports.new_field.kind_number", "Number"),
    ("imports.new_field.kind_boolean", "Yes/No"),
    ("imports.new_field.kind_date", "Date"),
    ("imports.new_field.kind_choice", "Choice"),
    ("imports.new_field.key_invalid", "The key must be lowercase letters, digits and underscores, start with a letter and have at most 64 characters."),
    ("imports.new_field.key_taken", "Another additional field of this entity has this key."),
    ("imports.new_field.label_invalid", "Give a label of 1 to 200 characters."),
    ("imports.new_field.options_invalid", "A choice needs 1 to 200 options of at most 200 characters each."),
    ("imports.transform.none", "As is"),
    ("imports.transform.translate", "Translate"),
    ("imports.transform.date", "Date"),
    ("imports.transform.lookup", "Look up"),
    ("imports.transform.title", "Change values of"),
    ("imports.transform.remove", "Remove changes"),
    ("ui.save", "Save"),
    ("imports.transform.intro_a", "The values of the file column"),
    ("imports.transform.intro_b", "are changed while importing, before they are stored in"),
    ("imports.transform.intro_c", "The file itself is not changed. Changing the field of the column keeps these changes; ignoring the column removes them."),
    ("imports.transform.kind", "What to do with the values"),
    ("imports.transform.kind_none", "Nothing, use the values as they are"),
    ("imports.transform.kind_translate", "Translate values"),
    ("imports.transform.kind_date", "Read a date format"),
    ("imports.transform.kind_lookup", "Look up another record"),
    ("imports.transform.date_hint", "This field is a date: choose a date format if the file writes dates in another way than 2026-12-31."),
    ("imports.transform.translate_help", "Each value in the first column is replaced by the value next to it. Capitals and spaces around the value do not matter."),
    ("imports.transform.load", "Load values from file"),
    ("imports.transform.add", "Add a row"),
    ("imports.transform.loading", "Loading the values of the file..."),
    ("imports.transform.loaded_a", "Added"),
    ("imports.transform.loaded_b", "values from the file. They are not applied until you change them or choose Apply all as they are: until then they follow Other values."),
    ("imports.transform.draft", "Not applied: follows Other values"),
    ("imports.transform.lookup_failed", "Look up is not available: the kinds of record it can name could not be read. Close this dialog and open it again to retry."),
    ("imports.transform.apply_all", "Apply all as they are"),
    ("imports.transform.truncated", "The file has more different values than can be listed; add the others by hand."),
    ("imports.transform.left_out", "values were left out (too long, or over the limit of 500 values)."),
    ("imports.transform.from", "File value"),
    ("imports.transform.to", "Becomes"),
    ("imports.transform.to_for", "Becomes, for file value"),
    ("imports.transform.actions", "Action"),
    ("imports.transform.row", "row"),
    ("imports.transform.rows", "rows"),
    ("ui.remove", "Remove"),
    ("imports.transform.blank_hint", "A row with an empty file value gives a blank cell this value, for example a default."),
    ("imports.transform.otherwise", "Other values"),
    ("imports.transform.otherwise_keep", "Keep them as they are"),
    ("imports.transform.otherwise_empty", "Make them empty"),
    ("imports.transform.otherwise_error", "Report an error"),
    ("imports.transform.otherwise_help", "Applies to unlisted nonblank values. Blank cells stay blank unless you set a default."),
    ("imports.transform.date_help", "Choose how the file writes its dates. The dates are stored as year-month-day. A date that does not exist, such as 31/02, is reported as an error."),
    ("imports.transform.pattern", "Date format"),
    ("imports.transform.pattern_custom", "Another format..."),
    ("imports.transform.pattern_custom_label", "Your format (YYYY, YY, MM, M, DD, D and separators)"),
    ("imports.transform.time", "Drop times in text. Spreadsheet date-time cells keep their time."),
    ("imports.transform.preview", "Preview with values from the file:"),
    ("imports.transform.no_samples", "The file shows no values to try."),
    ("imports.transform.not_recognised", "not recognised"),
    ("imports.transform.lookup_help", "The file holds the id that another system gave to a customer, product or other record. It is replaced by the code of that record here; an id that is not known is reported as an error."),
    ("imports.transform.lookup_entity", "Kind of record"),
    ("imports.transform.lookup_source", "Name of the other system"),
    ("imports.transform.lookup_source_help", "The name you gave that system when its ids were imported, for example legacy."),
    ("imports.transform.sources_loading", "Looking up the names in use..."),
    ("imports.transform.sources_none", "No records of this kind have been imported with an id of another system yet. Import them first, with their external id and a name for the other system."),
    ("imports.transform.sources_in_use", "In use for this kind of record:"),
];

/// The chosen interface language and its loaded catalogue.
#[derive(Clone, Copy)]
pub struct I18n {
    /// ISO 639-1 code; `en` shows the texts of the code.
    pub language: RwSignal<String>,
    /// The texts in use: those that come with the web UI with the company's on top.
    pub catalogue: RwSignal<HashMap<String, String>>,
    /// The texts of the chosen language could not be loaded, all or the company's.
    pub failed: RwSignal<bool>,
}

thread_local! {
    /// The interface language of this page. An event or response handler has no reactive owner,
    /// so a context cannot be found there.
    static CURRENT: Cell<Option<I18n>> = const { Cell::new(None) };
}

impl I18n {
    pub fn new() -> Self {
        Self {
            language: RwSignal::new(stored_language().unwrap_or_else(|| "en".to_string())),
            catalogue: RwSignal::new(HashMap::new()),
            failed: RwSignal::new(false),
        }
    }

    /// Makes this the language of the page: every [`trs`] and [`tr`] answers in it.
    pub fn install(self) {
        CURRENT.set(Some(self));
    }

    pub fn current() -> Option<Self> {
        CURRENT.get()
    }
}

impl Default for I18n {
    fn default() -> Self {
        Self::new()
    }
}

/// The translation of `key`, when there is one. Follows the language when something is tracking.
fn lookup(key: &str) -> Option<String> {
    let catalogue = I18n::current()?.catalogue;
    let find = |c: &HashMap<String, String>| c.get(key).cloned();
    if leptos::reactive::graph::Observer::get().is_some() {
        catalogue.try_with(find).flatten()
    } else {
        catalogue.try_with_untracked(find).flatten()
    }
}

/// The text of `key` in the interface language, or `english` when there is none. Works anywhere,
/// also in event and response handlers; a view that must follow a change of language uses [`trs`].
pub fn tr(key: &str, english: &str) -> String {
    lookup(key).unwrap_or_else(|| english.to_string())
}

/// [`tr`] as a signal, for markup and attributes: `<button title=trs("x.save_help", "Save it")>`.
pub fn trs(key: &'static str, english: &'static str) -> Signal<String> {
    Signal::derive(move || tr(key, english))
}

/// Replaces every `{name}` of `text` by its value; a name without a value stays visible.
fn fill(text: &str, args: &[(&str, &str)]) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find('{') {
        out.push_str(&rest[..start]);
        rest = &rest[start..];
        let Some(end) = rest.find('}') else { break };
        match args.iter().find(|(name, _)| *name == &rest[1..end]) {
            Some((_, value)) => out.push_str(value),
            None => out.push_str(&rest[..=end]),
        }
        rest = &rest[end + 1..];
    }
    out.push_str(rest);
    out
}

/// [`tr`] with `{names}` filled in: `trf("x.sent_to", "Sent to {name}", &[("name", &name)])`.
pub fn trf(key: &str, english: &str, args: &[(&str, &str)]) -> String {
    fill(&tr(key, english), args)
}

/// A number of things, where `{n}` is the number: `trn("x.files", n, "{n} file", "{n} files")`.
/// The catalogue has the texts under `key.one` and `key.other`. French counts zero as one.
pub fn trn(key: &str, n: i64, one: &str, other: &str) -> String {
    let french =
        I18n::current().is_some_and(|i| i.language.try_get_untracked().as_deref() == Some("fr"));
    let text = if n == 1 || (french && n == 0) {
        // English has no singular for zero, so it is not the text to fall back on.
        let fallback = if n == 1 { one } else { other };
        tr(&format!("{key}.one"), fallback)
    } else {
        tr(&format!("{key}.other"), other)
    };
    fill(&text, &[("n", &n.to_string())])
}

/// Loads the texts of the chosen language: first those that come with the web UI, so that the
/// sign-in page has them too, then the company's own once somebody is signed in.
pub fn load_catalogue(ctx: AppContext, i18n: I18n) {
    let language = i18n.language.get_untracked();
    let epoch = ctx.session_epoch.get_untracked();
    // The demo has no server, so no texts of a company.
    let signed_in = ctx.session.with_untracked(|s| {
        s.as_ref()
            .is_some_and(|s| matches!(s.connection, crate::api::ConnectionMode::Live(_)))
    });
    set_page_language(&language);
    leptos::task::spawn_local(async move {
        let shipped = if language != "en" && SHIPPED.contains(&language.as_str()) {
            fetch_shipped(&language).await
        } else {
            Some(HashMap::new())
        };
        // The user may have picked another language, or signed in elsewhere, while this one loaded.
        let asked = language.clone();
        let current = move || {
            i18n.language.try_get_untracked().as_ref() == Some(&asked)
                && ctx.session_epoch.try_get_untracked() == Some(epoch)
        };
        if !current() {
            return;
        }
        let failed = shipped.is_none();
        if failed {
            set_page_language("en");
        }
        let shipped = shipped.unwrap_or_default();
        set_alive(i18n.failed, failed);
        set_alive(i18n.catalogue, shipped.clone());
        if !signed_in {
            return;
        }
        spawn_api(
            ctx,
            move |c| async move { c.get_catalogue("web", &language).await },
            move |res| {
                if !current() {
                    return;
                }
                match res {
                    Ok(own) => {
                        let mut texts = shipped;
                        texts.extend(own.entries);
                        set_alive(i18n.catalogue, texts);
                    }
                    Err(_) => {
                        set_alive(i18n.failed, true);
                    }
                }
            },
        );
    });
}

/// The texts in `i18n/<language>.json`, which the browser asks the server about each time: after
/// an update of the server an old copy would mix two versions.
#[cfg(target_arch = "wasm32")]
pub async fn fetch_shipped(language: &str) -> Option<HashMap<String, String>> {
    use wasm_bindgen::JsCast;
    let init = web_sys::RequestInit::new();
    init.set_cache(web_sys::RequestCache::NoCache);
    let request =
        web_sys::window()?.fetch_with_str_and_init(&format!("/app/i18n/{language}.json"), &init);
    let response: web_sys::Response = wasm_bindgen_futures::JsFuture::from(request)
        .await
        .ok()?
        .dyn_into()
        .ok()?;
    if !response.ok() {
        return None;
    }
    let text = wasm_bindgen_futures::JsFuture::from(response.text().ok()?)
        .await
        .ok()?
        .as_string()?;
    serde_json::from_str(&text).ok()
}

#[cfg(not(target_arch = "wasm32"))]
pub async fn fetch_shipped(_language: &str) -> Option<HashMap<String, String>> {
    None
}

/// Tells the browser and screen readers which language the page is in.
#[cfg(target_arch = "wasm32")]
fn set_page_language(language: &str) {
    if let Some(root) = web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.document_element())
    {
        let _ = root.set_attribute("lang", language);
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn set_page_language(_language: &str) {}

/// Chooses the interface language: one that comes with the web UI, or one an administrator added.
#[component]
pub fn InterfaceLanguagePicker() -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let Some(i18n) = I18n::current() else {
        return ().into_any();
    };
    let installed = RwSignal::new(Vec::<String>::new());
    Effect::new(move |_| {
        if ctx.session.with(Option::is_none) {
            return;
        }
        spawn_api(
            ctx,
            |c| async move { c.list_catalogues("web").await },
            move |res| {
                if let Ok(list) = res {
                    set_alive(
                        installed,
                        list.into_iter()
                            .filter(|c| c.company_entries > 0)
                            .map(|c| c.language)
                            .collect(),
                    );
                }
            },
        );
    });
    // The chosen language stays in the list while the company's are not known yet.
    let choices = move || {
        let mut all: Vec<String> = SHIPPED.map(String::from).to_vec();
        for code in installed.get().into_iter().chain([i18n.language.get()]) {
            if !all.contains(&code) {
                all.push(code);
            }
        }
        all
    };
    view! {
        <select
            class="tc-select tc-select-sm"
            data-target="interface-language"
            aria-label=trs("shell.interface_language", "Interface language")
            on:change=move |ev| {
                let code = event_target_value(&ev);
                store_language(&code);
                i18n.language.set(code);
            }
        >
            {move || choices().into_iter().map(|c| {
                let chosen = i18n.language.get() == c;
                view! { <option value=c.clone() selected=chosen>{language_name(&c)}</option> }
            }).collect_view()}
        </select>
        <Show when=move || i18n.failed.get()>
            <span role="alert" class="tc-text-error" data-target="interface-language-failed">
                {trs("shell.language_failed", "The texts of this language could not be loaded.")} " "
                <button type="button" class="tc-btn tc-btn-sm" on:click=move |_| load_catalogue(ctx, i18n)>
                    {trs("ui.retry", "Retry")}
                </button>
            </span>
        </Show>
    }
    .into_any()
}

#[path = "../../core/src/languages/names_table.rs"]
mod names;

/// The language's own name, or the code when unknown.
/// Every ISO 639-1 code with its name in that language.
pub fn language_choices() -> impl Iterator<Item = (&'static str, &'static str)> {
    names::LANGUAGE_NAMES
        .iter()
        .map(|(code, _, own)| (*code, *own))
}

pub fn language_name(code: &str) -> String {
    names::LANGUAGE_NAMES
        .binary_search_by(|(c, _, _)| (*c).cmp(code))
        .map(|i| names::LANGUAGE_NAMES[i].2.to_string())
        .unwrap_or_else(|_| code.to_string())
}

/// Whether `code` is an ISO 639-1 language code (the server's list).
pub fn is_language_code(code: &str) -> bool {
    names::LANGUAGE_NAMES
        .binary_search_by(|(c, _, _)| (*c).cmp(code))
        .is_ok()
}

/// The content languages a server from before ADR 0101 supports (it sends no list).
const LEGACY_LANGUAGES: [&str; 5] = ["nl", "fr", "en", "de", "es"];

/// The company's content languages in their order (ADR 0101); those of a server from before
/// ADR 0101 when it sent no list.
pub fn content_languages(ctx: &AppContext) -> Vec<String> {
    ctx.session
        .with_untracked(|s| s.as_ref().map(|a| a.me.company.languages.clone()))
        .filter(|l| !l.is_empty())
        .unwrap_or_else(|| LEGACY_LANGUAGES.map(String::from).to_vec())
}

/// The company's content languages in their order (ADR 0101), plus `current` when it is not one
/// of them, as `(code, "Name (code)")` for a select.
pub fn language_options(ctx: &AppContext, current: Option<&str>) -> Vec<(String, String)> {
    let mut codes = content_languages(ctx);
    if let Some(c) = current.filter(|c| !c.is_empty())
        && !codes.iter().any(|x| x == c)
    {
        codes.push(c.to_string());
    }
    codes
        .into_iter()
        .map(|c| {
            let label = format!("{} ({c})", language_name(&c));
            (c, label)
        })
        .collect()
}

#[cfg(target_arch = "wasm32")]
const STORAGE_KEY: &str = "tradocraft.web.language";

#[cfg(target_arch = "wasm32")]
fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok().flatten()
}

/// The interface language chosen earlier in this browser.
#[cfg(target_arch = "wasm32")]
pub fn stored_language() -> Option<String> {
    storage()?.get_item(STORAGE_KEY).ok().flatten()
}

#[cfg(not(target_arch = "wasm32"))]
pub fn stored_language() -> Option<String> {
    None
}

/// Remembers the interface language in this browser.
#[cfg(target_arch = "wasm32")]
pub fn store_language(code: &str) {
    if let Some(s) = storage() {
        let _ = s.set_item(STORAGE_KEY, code);
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn store_language(_code: &str) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_come_from_the_shared_table() {
        assert_eq!(language_name("pt"), "Português");
        assert_eq!(language_name("zz"), "zz");
        assert!(is_language_code("es"));
        assert!(!is_language_code("sp"));
        assert!(!is_language_code("xx"));
    }

    fn with_texts(language: &str, texts: &[(&str, &str)], check: impl FnOnce()) {
        let owner = Owner::new();
        owner.with(|| {
            let i18n = I18n::new();
            i18n.language.set(language.to_string());
            i18n.catalogue.set(
                texts
                    .iter()
                    .map(|(k, v)| (k.to_string(), v.to_string()))
                    .collect(),
            );
            i18n.install();
            check();
        });
        CURRENT.set(None);
    }

    #[test]
    fn falls_back_to_english() {
        assert_eq!(tr("x.save", "Save"), "Save");
        with_texts("nl", &[("x.save", "Opslaan")], || {
            assert_eq!(tr("x.save", "Save"), "Opslaan");
            assert_eq!(tr("x.other", "Other"), "Other");
            assert_eq!(trs("x.save", "Save").get_untracked(), "Opslaan");
        });
    }

    #[test]
    fn answers_outside_a_component() {
        with_texts("nl", &[("x.save", "Opslaan")], || {
            // What an event handler sees: no owner, so no context.
            let seen = Owner::new().with(|| tr("x.save", "Save"));
            assert_eq!(seen, "Opslaan");
        });
    }

    #[test]
    fn a_text_follows_the_language() {
        with_texts("nl", &[("x.save", "Opslaan")], || {
            let shown = trs("x.save", "Save");
            assert_eq!(shown.get_untracked(), "Opslaan");
            I18n::current().unwrap().catalogue.set(HashMap::new());
            assert_eq!(shown.get_untracked(), "Save");
        });
    }

    #[test]
    fn names_are_filled_in() {
        let args = [("name", "An {x}"), ("n", "3")];
        assert_eq!(
            trf("x.y", "{n} for {name}, {other}", &args),
            "3 for An {x}, {other}"
        );
        assert_eq!(trf("x.y", "100 {", &args), "100 {");
    }

    #[test]
    fn counts_things() {
        let files = |n| trn("x.files", n, "{n} file", "{n} files");
        assert_eq!(
            [files(0), files(1), files(2)],
            ["0 files", "1 file", "2 files"]
        );
        let french = [
            ("x.files.one", "{n} fichier"),
            ("x.files.other", "{n} fichiers"),
        ];
        with_texts("fr", &french, || {
            assert_eq!(
                [files(0), files(1), files(2)],
                ["0 fichier", "1 fichier", "2 fichiers"]
            );
        });
        with_texts("fr", &[], || assert_eq!(files(0), "0 files"));
    }

    #[test]
    fn the_english_file_has_the_texts_without_a_call() {
        let file: HashMap<String, String> =
            serde_json::from_str(include_str!("../i18n/en.json")).unwrap();
        let nav = crate::components::shell::nav_source_texts();
        let listed = SOURCE.iter().map(|(k, v)| (k.to_string(), v.to_string()));
        for (key, text) in listed.chain(nav) {
            assert_eq!(
                file.get(&key),
                Some(&text),
                "{key}: run scripts/web-texts --write"
            );
        }
    }
}
