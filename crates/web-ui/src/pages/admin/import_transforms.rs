//! Changing values while importing (ADR 0119): the per-column transform of a mapping (translate
//! values, read a date format, look up another record) as the wizard holds it, the checks the
//! server makes (mirrored here so a mistake shows before a check is run), a port of the server's
//! date pattern grammar for the live preview, and the dialog that edits one column's transform.
//!
//! `tradocraft-core` is not a dependency of the web crate, so the date grammar of
//! `crates/core/src/import/transform.rs` is ported here and tested against the same cases.

use std::collections::HashSet;

use leptos::prelude::*;
use tradocraft_api_client::imports::{
    ColumnPair, ExternalSource, Lookup, Otherwise, Translate, TranslateEntry,
};
use uuid::Uuid;

use super::spawn_api;
use crate::components::modal::Modal;
use crate::i18n::{tr, trs, SOURCE};
use crate::state::AppContext;

pub(crate) const MAX_TRANSLATE_ENTRIES: usize = 500;
pub(crate) const MAX_TRANSLATE_FROM: usize = 200;
pub(crate) const MAX_TRANSLATE_TO: usize = 1000;
pub(crate) const MAX_LOOKUP_NAME: usize = 64;
pub(crate) const MAX_DATE_FORMAT: usize = 40;
const TIME_TOKEN: &str = "[time]";

/// The date patterns offered in the dialog; anything else is typed.
pub(crate) const COMMON_PATTERNS: [&str; 8] = [
    "DD/MM/YYYY",
    "DD-MM-YYYY",
    "DD.MM.YYYY",
    "MM/DD/YYYY",
    "YYYY/MM/DD",
    "YYYYMMDD",
    "D/M/YYYY",
    "DD/MM/YY",
];

/// The text of an interface key: the catalogue's, else the English of [`SOURCE`].
fn t(key: &str) -> String {
    let english = SOURCE
        .iter()
        .find(|(k, _)| *k == key)
        .map_or(key, |(_, english)| *english);
    tr(key, english)
}

// ---------------------------------------------------------------------------------------------
// The transform of one file column.

/// The one transform a column may carry (a pair has at most one of the three).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ColumnTransform {
    Translate(Translate),
    /// The pattern, `[time]` included when the cells may carry a time of day.
    Date(String),
    Lookup(Lookup),
}

impl ColumnTransform {
    /// The transform a pair carries (the first, were a hand-made mapping to carry several).
    pub(crate) fn from_pair(pair: &ColumnPair) -> Option<Self> {
        pair.translate
            .clone()
            .map(Self::Translate)
            .or_else(|| pair.date_format.clone().map(Self::Date))
            .or_else(|| pair.lookup.clone().map(Self::Lookup))
    }

    /// Writes the transform on `pair` (and nothing else).
    pub(crate) fn put_on(&self, pair: &mut ColumnPair) {
        pair.translate = None;
        pair.date_format = None;
        pair.lookup = None;
        match self {
            Self::Translate(t) => pair.translate = Some(t.clone()),
            Self::Date(p) => pair.date_format = Some(p.clone()),
            Self::Lookup(l) => pair.lookup = Some(l.clone()),
        }
    }

    /// The pair that feeds `field` from the file column `column` and carries this transform.
    pub(crate) fn pair(
        transform: Option<&Self>,
        column: impl Into<String>,
        field: impl Into<String>,
    ) -> ColumnPair {
        let mut pair = ColumnPair::column(column, field);
        if let Some(transform) = transform {
            transform.put_on(&mut pair);
        }
        pair
    }

    /// What the button of the column says.
    pub(crate) fn summary(
        transform: Option<&Self>,
        entity_label: &dyn Fn(&str) -> String,
    ) -> String {
        match transform {
            None => t("imports.transform.none"),
            Some(Self::Translate(tr)) => {
                format!("{} ({})", t("imports.transform.translate"), tr.values.len())
            }
            Some(Self::Date(pattern)) => format!("{} {pattern}", t("imports.transform.date")),
            Some(Self::Lookup(l)) => {
                format!(
                    "{} {}",
                    t("imports.transform.lookup"),
                    entity_label(&l.entity)
                )
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Validation (mirrors `clean_translate`, `clean_lookup`, `clean_date_format`).

/// Checks a translation and returns it with every `from` trimmed.
pub(crate) fn clean_translate(t: &Translate) -> Result<Translate, String> {
    if t.values.is_empty() {
        return Err("A translation needs at least one value.".into());
    }
    if t.values.len() > MAX_TRANSLATE_ENTRIES {
        return Err(format!(
            "A translation has at most {MAX_TRANSLATE_ENTRIES} values."
        ));
    }
    let mut seen = HashSet::new();
    let mut values = Vec::with_capacity(t.values.len());
    for e in &t.values {
        let from = e.from.trim();
        if from.chars().count() > MAX_TRANSLATE_FROM {
            return Err(format!(
                "A value to translate is longer than {MAX_TRANSLATE_FROM} characters."
            ));
        }
        if e.to.chars().count() > MAX_TRANSLATE_TO {
            return Err(format!(
                "A translated value is longer than {MAX_TRANSLATE_TO} characters."
            ));
        }
        if !seen.insert(unicase::UniCase::new(from).to_folded_case()) {
            return Err(format!(
                "The value {from:?} is listed twice (capitals do not count)."
            ));
        }
        values.push(TranslateEntry {
            from: from.to_string(),
            to: e.to.clone(),
        });
    }
    Ok(Translate {
        values,
        otherwise: t.otherwise,
    })
}

/// Checks a lookup and returns it trimmed.
pub(crate) fn clean_lookup(l: &Lookup) -> Result<Lookup, String> {
    let (entity, source) = (l.entity.trim(), l.source.trim());
    if entity.is_empty() || source.is_empty() {
        return Err("A lookup needs a kind of record and the name of the other system.".into());
    }
    if entity.chars().count() > MAX_LOOKUP_NAME || source.chars().count() > MAX_LOOKUP_NAME {
        return Err(format!(
            "The name of the other system is at most {MAX_LOOKUP_NAME} characters."
        ));
    }
    Ok(Lookup {
        entity: entity.to_string(),
        source: source.to_string(),
    })
}

/// Checks a date pattern and returns it trimmed.
pub(crate) fn clean_date_format(pattern: &str) -> Result<String, String> {
    let pattern = pattern.trim();
    DatePattern::parse(pattern)?;
    Ok(pattern.to_string())
}

/// Checks a transform as the server does and returns it cleaned.
pub(crate) fn clean(transform: &ColumnTransform) -> Result<ColumnTransform, String> {
    Ok(match transform {
        ColumnTransform::Translate(t) => ColumnTransform::Translate(clean_translate(t)?),
        ColumnTransform::Date(p) => ColumnTransform::Date(clean_date_format(p)?),
        ColumnTransform::Lookup(l) => ColumnTransform::Lookup(clean_lookup(l)?),
    })
}

// ---------------------------------------------------------------------------------------------
// The date pattern grammar (port of `DatePattern` of the server).

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Part {
    Year4,
    Year2,
    Month2,
    Month1,
    Day2,
    Day1,
    Literal(char),
}

impl Part {
    fn numeric(self) -> bool {
        !matches!(self, Part::Literal(_))
    }

    fn fixed_width(self) -> bool {
        matches!(self, Part::Year4 | Part::Year2 | Part::Month2 | Part::Day2)
    }
}

/// A date pattern: how a text cell writes a date.
///
/// Tokens `YYYY`/`YY`, `MM`/`M`, `DD`/`D` once each, any separator that is not an ASCII letter,
/// digit, `[` or `]`, and `[time]` at the end only. `M` and `D` must not touch another number.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct DatePattern {
    parts: Vec<Part>,
    time: bool,
}

impl DatePattern {
    pub(crate) fn parse(pattern: &str) -> Result<Self, String> {
        if pattern.is_empty() {
            return Err("A date pattern must not be empty.".into());
        }
        if pattern.chars().count() > MAX_DATE_FORMAT {
            return Err(format!(
                "A date pattern is at most {MAX_DATE_FORMAT} characters."
            ));
        }
        let (body, time) = match pattern.strip_suffix(TIME_TOKEN) {
            Some(body) => (body, true),
            None => (pattern, false),
        };
        let mut parts = Vec::new();
        let mut rest = body;
        while !rest.is_empty() {
            let (part, len) = if rest.starts_with("YYYY") {
                (Part::Year4, 4)
            } else if rest.starts_with("YY") {
                (Part::Year2, 2)
            } else if rest.starts_with("MM") {
                (Part::Month2, 2)
            } else if rest.starts_with('M') {
                (Part::Month1, 1)
            } else if rest.starts_with("DD") {
                (Part::Day2, 2)
            } else if rest.starts_with('D') {
                (Part::Day1, 1)
            } else {
                let c = rest.chars().next().unwrap_or(' ');
                if c.is_ascii_alphanumeric() || c == '[' || c == ']' {
                    return Err(format!(
                        "Unknown {c:?} in the date pattern; use YYYY, YY, MM, M, DD, D, \
                         separators and optionally {TIME_TOKEN} at the end."
                    ));
                }
                (Part::Literal(c), c.len_utf8())
            };
            parts.push(part);
            rest = &rest[len..];
        }
        let count = |a: Part, b: Part| parts.iter().filter(|p| **p == a || **p == b).count();
        for (name, n) in [
            ("year", count(Part::Year4, Part::Year2)),
            ("month", count(Part::Month2, Part::Month1)),
            ("day", count(Part::Day2, Part::Day1)),
        ] {
            if n != 1 {
                return Err(format!(
                    "A date pattern needs the {name} exactly once, found {n}."
                ));
            }
        }
        for w in parts.windows(2) {
            if w[0].numeric() && w[1].numeric() && !(w[0].fixed_width() && w[1].fixed_width()) {
                return Err(
                    "M and D must be separated from the next number by a separator.".into(),
                );
            }
        }
        Ok(DatePattern { parts, time })
    }

    /// Reads `text` (trimmed) with the pattern: `(year, month, day)`.
    fn read(&self, text: &str) -> Result<(i32, u32, u32), String> {
        let bad = || {
            format!(
                "{:?} is not a date written as the pattern says",
                text.trim()
            )
        };
        let mut rest = text.trim();
        let (mut year, mut month, mut day) = (0i32, 0u32, 0u32);
        for part in &self.parts {
            match *part {
                Part::Literal(c) => rest = rest.strip_prefix(c).ok_or_else(bad)?,
                numeric => {
                    let (min, max) = match numeric {
                        Part::Year4 => (4, 4),
                        Part::Year2 | Part::Month2 | Part::Day2 => (2, 2),
                        _ => (1, 2),
                    };
                    let digits = rest.chars().take_while(char::is_ascii_digit).count();
                    let n = digits.min(max);
                    if n < min {
                        return Err(bad());
                    }
                    let value: u32 = rest[..n].parse().map_err(|_| bad())?;
                    rest = &rest[n..];
                    match numeric {
                        Part::Year4 => year = value as i32,
                        Part::Year2 => year = (if value < 70 { 2000 } else { 1900 }) + value as i32,
                        Part::Month2 | Part::Month1 => month = value,
                        _ => day = value,
                    }
                }
            }
        }
        if !rest.is_empty() && !(self.time && time_suffix(rest)) {
            return Err(bad());
        }
        if !(1..=12).contains(&month) || day < 1 || day > days_in_month(year, month) {
            return Err(format!(
                "{:?} is not a date: day {day} of month {month} of {year} does not exist",
                text.trim()
            ));
        }
        Ok((year, month, day))
    }

    /// The text of a cell as ISO `YYYY-MM-DD`.
    pub(crate) fn iso(&self, text: &str) -> Result<String, String> {
        let (y, m, d) = self.read(text)?;
        Ok(format!("{y:04}-{m:02}-{d:02}"))
    }
}

fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        _ => {
            let leap = (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
            if leap {
                29
            } else {
                28
            }
        }
    }
}

/// `" 10:30"`, `"T10:30:05"`, `" 10:30:05.250"`: a space or `T`, then `HH:MM[:SS[.fraction]]`.
fn time_suffix(s: &str) -> bool {
    let Some(t) = s.strip_prefix([' ', 'T']) else {
        return false;
    };
    let (clock, fraction) = match t.split_once('.') {
        Some((clock, f)) => (clock, Some(f)),
        None => (t, None),
    };
    let parts: Vec<&str> = clock.split(':').take(4).collect();
    if !(2..=3).contains(&parts.len()) || (fraction.is_some() && parts.len() != 3) {
        return false;
    }
    let two = |s: &str, max: u32| {
        s.len() == 2
            && s.bytes().all(|b| b.is_ascii_digit())
            && s.parse::<u32>().is_ok_and(|n| n < max)
    };
    two(parts[0], 24)
        && two(parts[1], 60)
        && parts.get(2).is_none_or(|s| two(s, 60))
        && fraction.is_none_or(|f| !f.is_empty() && f.bytes().all(|b| b.is_ascii_digit()))
}

/// What a pattern makes of a sample cell, for the preview: the ISO date, or None when the cell
/// is not recognised (an empty cell is left alone by the server and is not a sample).
pub(crate) fn preview_date(pattern: &str, sample: &str) -> Option<String> {
    DatePattern::parse(pattern.trim()).ok()?.iso(sample).ok()
}

/// Splits `DD/MM/YYYY[time]` into the pattern and whether it allows a time.
pub(crate) fn split_time(pattern: &str) -> (&str, bool) {
    match pattern.strip_suffix(TIME_TOKEN) {
        Some(body) => (body, true),
        None => (pattern, false),
    }
}

// ---------------------------------------------------------------------------------------------
// The dialog's draft: what the form holds, and how it becomes a transform.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    None,
    Translate,
    Date,
    Lookup,
}

impl Kind {
    fn key(self) -> &'static str {
        match self {
            Kind::None => "none",
            Kind::Translate => "translate",
            Kind::Date => "date",
            Kind::Lookup => "lookup",
        }
    }

    fn from_key(key: &str) -> Self {
        match key {
            "translate" => Kind::Translate,
            "date" => Kind::Date,
            "lookup" => Kind::Lookup,
            _ => Kind::None,
        }
    }
}

/// The form of the dialog as plain values.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Draft {
    pub kind: Kind,
    pub rows: Vec<(String, String)>,
    pub otherwise: Otherwise,
    /// The pattern without `[time]`.
    pub pattern: String,
    pub time: bool,
    pub entity: String,
    pub source: String,
}

impl Draft {
    /// The form for a column that has `current` (or nothing yet). A date field suggests the date
    /// kind when the column has no transform.
    pub(crate) fn new(current: Option<&ColumnTransform>, date_field: bool) -> Self {
        let mut draft = Draft {
            kind: if date_field { Kind::Date } else { Kind::None },
            rows: Vec::new(),
            otherwise: Otherwise::Keep,
            pattern: COMMON_PATTERNS[0].into(),
            time: false,
            entity: String::new(),
            source: String::new(),
        };
        match current {
            None => {}
            Some(ColumnTransform::Translate(t)) => {
                draft.kind = Kind::Translate;
                draft.rows = t
                    .values
                    .iter()
                    .map(|e| (e.from.clone(), e.to.clone()))
                    .collect();
                draft.otherwise = t.otherwise;
            }
            Some(ColumnTransform::Date(p)) => {
                draft.kind = Kind::Date;
                let (body, time) = split_time(p);
                draft.pattern = body.into();
                draft.time = time;
            }
            Some(ColumnTransform::Lookup(l)) => {
                draft.kind = Kind::Lookup;
                draft.entity = l.entity.clone();
                draft.source = l.source.clone();
            }
        }
        draft
    }

    /// The pattern as sent.
    pub(crate) fn full_pattern(&self) -> String {
        let body = if self.time {
            self.pattern.trim_start()
        } else {
            self.pattern.trim()
        };
        if self.time {
            format!("{body}{TIME_TOKEN}")
        } else {
            body.to_string()
        }
    }

    /// The transform the form describes, checked as the server checks it; `Ok(None)` for "as is".
    pub(crate) fn build(&self) -> Result<Option<ColumnTransform>, String> {
        match self.kind {
            Kind::None => Ok(None),
            Kind::Translate => {
                // Empty editor placeholders were filtered out before building the draft.
                let values = self
                    .rows
                    .iter()
                    .map(|(from, to)| TranslateEntry {
                        from: from.clone(),
                        to: to.clone(),
                    })
                    .collect();
                clean(&ColumnTransform::Translate(Translate {
                    values,
                    otherwise: self.otherwise,
                }))
                .map(Some)
            }
            Kind::Date => clean(&ColumnTransform::Date(self.full_pattern())).map(Some),
            Kind::Lookup => clean(&ColumnTransform::Lookup(Lookup {
                entity: self.entity.clone(),
                source: self.source.clone(),
            }))
            .map(Some),
        }
    }
}

/// Adds the `values` of the file as `from` entries that are not in `rows` yet (compared trimmed,
/// without regard to case), each translated to itself until changed; at most
/// [`MAX_TRANSLATE_ENTRIES`] rows. Returns the rows and how many were added and left out.
pub(crate) fn merge_loaded_values(
    rows: &[(String, String)],
    values: &[String],
) -> (Vec<(String, String)>, usize, usize) {
    let mut out = rows.to_vec();
    let mut seen: HashSet<String> = rows
        .iter()
        .map(|(f, _)| unicase::UniCase::new(f.trim()).to_folded_case())
        .collect();
    let (mut added, mut left_out) = (0, 0);
    for v in values {
        let from = v.trim();
        if from.is_empty() || from.chars().count() > MAX_TRANSLATE_FROM {
            left_out += usize::from(!from.is_empty());
            continue;
        }
        if !seen.insert(unicase::UniCase::new(from).to_folded_case()) {
            continue;
        }
        if out.len() >= MAX_TRANSLATE_ENTRIES {
            left_out += 1;
            continue;
        }
        out.push((from.to_string(), from.to_string()));
        added += 1;
    }
    (out, added, left_out)
}

/// What the source of a lookup becomes when the sources in use for the chosen kind of record
/// arrive: `Some(text)` when the field changes. Only a field that is empty, or that still holds
/// the earlier suggestion (`suggested`), changes: it takes the one source in use, and is emptied
/// when there is none or more than one to choose from. What the user typed stays.
pub(crate) fn suggest_source(
    current: &str,
    suggested: Option<&str>,
    sources: &[ExternalSource],
) -> Option<String> {
    if !(current.trim().is_empty() || suggested == Some(current)) {
        return None;
    }
    let next = match sources {
        [only] => only.source.clone(),
        _ => String::new(),
    };
    (next != current).then_some(next)
}

/// The sources in use with the number of records of each: `legacy (3), webshop (1)`.
pub(crate) fn sources_summary(sources: &[ExternalSource]) -> String {
    sources
        .iter()
        .map(|s| format!("{} ({})", s.source, s.count))
        .collect::<Vec<_>>()
        .join(", ")
}

// ---------------------------------------------------------------------------------------------
// The dialog.

#[derive(Clone, PartialEq, Eq)]
struct Row {
    id: u32,
    from: String,
    to: String,
    /// Rows of the file with this value, when loaded from the file.
    active: bool,
    count: Option<usize>,
}

/// A File value as the translation matches it: trimmed, capitals ignored.
fn fold_value(value: &str) -> String {
    unicase::UniCase::new(value.trim()).to_folded_case()
}

fn otherwise_key(o: Otherwise) -> &'static str {
    match o {
        Otherwise::Keep => "keep",
        Otherwise::Empty => "empty",
        Otherwise::Error => "error",
    }
}

fn otherwise_from_key(key: &str) -> Otherwise {
    match key {
        "empty" => Otherwise::Empty,
        "error" => Otherwise::Error,
        _ => Otherwise::Keep,
    }
}

/// Gives the focus to the element with `id` once the view has caught up with a change of rows.
fn focus_by_id(id: String) {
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

const ADD_ROW_ID: &str = "admin-import-transform-add";

fn from_input_id(row: u32) -> String {
    format!("admin-import-transform-from-{row}")
}

/// The note of a row that is not applied yet (a value loaded from the file and not changed).
fn draft_note_id(row: u32) -> String {
    format!("admin-import-transform-draft-{row}")
}

fn remove_button_id(row: u32) -> String {
    format!("admin-import-transform-row-remove-{row}")
}

/// Where the focus goes when the row `removed` leaves `rows` (their ids, in order): the remove
/// button of the row that takes its place, else of the row before it, else the "Add a row"
/// button.
pub(crate) fn focus_after_removal(rows: &[u32], removed: u32) -> String {
    let at = rows.iter().position(|id| *id == removed);
    let next = at.and_then(|at| {
        rows.get(at + 1)
            .or_else(|| at.checked_sub(1).and_then(|i| rows.get(i)))
    });
    next.map_or_else(|| ADD_ROW_ID.to_string(), |id| remove_button_id(*id))
}

/// Edits the transform of one file column. `on_save` gets the new transform (None for "as is");
/// `on_close` is called after it and for Cancel.
#[component]
pub(crate) fn TransformDialog(
    ctx: AppContext,
    /// The file column.
    column: String,
    /// The field the column feeds.
    field: String,
    /// The field takes dates: the date format is suggested.
    date_field: bool,
    current: Option<ColumnTransform>,
    /// Cells of the column seen in the preview, for the date preview.
    samples: Vec<(String, bool)>,
    /// `(key, label)` of the entities a lookup can name. They can arrive while the dialog is
    /// open (a read asked again after it failed).
    #[prop(into)]
    lookup_entities: Signal<Vec<(String, String)>>,
    /// Why they could not be read, when they could not.
    #[prop(into)]
    lookup_error: Signal<Option<String>>,
    file_id: Uuid,
    sheet: Option<String>,
    on_save: Callback<Option<ColumnTransform>>,
    on_close: Callback<()>,
) -> impl IntoView {
    let draft = Draft::new(current.as_ref(), date_field);
    let has_current = current.is_some();
    let kind = RwSignal::new(draft.kind);
    let next_id = StoredValue::new(0u32);
    let new_row = move |from: String, to: String, count: Option<usize>| {
        let id = next_id.get_value();
        next_id.set_value(id + 1);
        Row {
            id,
            from,
            to,
            active: true,
            count,
        }
    };
    let rows = RwSignal::new(
        draft
            .rows
            .iter()
            .map(|(f, t)| new_row(f.clone(), t.clone(), None))
            .collect::<Vec<_>>(),
    );
    let otherwise = RwSignal::new(draft.otherwise);
    let preset = COMMON_PATTERNS.contains(&draft.pattern.as_str());
    let choice = RwSignal::new(if preset {
        draft.pattern.clone()
    } else {
        "custom".to_string()
    });
    let custom = RwSignal::new(if preset {
        String::new()
    } else {
        draft.pattern.clone()
    });
    let time = RwSignal::new(draft.time);
    let entity = RwSignal::new(draft.entity.clone());
    // Without a stored choice the first entity is taken, also when the list arrives later.
    Effect::new(move |_| {
        let first = lookup_entities.with(|l| l.first().map(|(k, _)| k.clone()));
        if let Some(first) = first
            && entity.with_untracked(String::is_empty)
        {
            entity.set(first);
        }
    });
    let source = RwSignal::new(draft.source.clone());
    // The sources in use for the chosen kind of record: None while they are loaded.
    let sources = RwSignal::new(Option::<Result<Vec<ExternalSource>, String>>::None);
    let suggested = StoredValue::new(Option::<String>::None);
    let sources_seq = StoredValue::new(0u64);
    let error = RwSignal::new(Option::<String>::None);
    let loading = RwSignal::new(false);
    let load_note = RwSignal::new(Option::<String>::None);
    let load_seq = StoredValue::new(0u64);
    // Rows of the file per value (folded), once loaded: a row's count follows its File value.
    let file_counts = StoredValue::new(std::collections::HashMap::<String, usize>::new());

    let pattern = move || {
        if choice.get() == "custom" {
            custom.get()
        } else {
            choice.get()
        }
    };
    let current_draft = move || Draft {
        kind: kind.get_untracked(),
        rows: rows.with_untracked(|r| {
            r.iter()
                .filter(|r| r.active)
                .map(|r| (r.from.clone(), r.to.clone()))
                .collect()
        }),
        otherwise: otherwise.get_untracked(),
        pattern: if choice.get_untracked() == "custom" {
            custom.get_untracked()
        } else {
            choice.get_untracked()
        },
        time: time.get_untracked(),
        entity: entity.get_untracked(),
        source: source.get_untracked(),
    };

    let save = move |_| match current_draft().build() {
        Ok(transform) => on_save.run(transform),
        Err(message) => error.set(Some(message)),
    };

    let load_values = {
        let column = column.clone();
        Callback::new(move |()| {
            let request = super::bump(load_seq);
            loading.set(true);
            load_note.set(None);
            let (sheet, column) = (sheet.clone(), column.clone());
            spawn_api(
                ctx,
                move |client| async move {
                    client
                        .import_file_column_values(file_id, sheet.as_deref(), &column, None, false)
                        .await
                },
                move |result| {
                    if !super::is_current(load_seq, request) {
                        return;
                    }
                    let _ = loading.try_set(false);
                    match result {
                        Ok(values) => {
                            let counts: std::collections::HashMap<String, usize> = values
                                .values
                                .iter()
                                .map(|v| (fold_value(&v.value), v.rows))
                                .fold(std::collections::HashMap::new(), |mut m, (k, n)| {
                                    *m.entry(k).or_default() += n;
                                    m
                                });
                            file_counts.set_value(counts.clone());
                            let texts: Vec<String> =
                                values.values.iter().map(|v| v.value.clone()).collect();
                            let existing: Vec<(String, String)> = rows
                                .try_with_untracked(|r| {
                                    r.iter().map(|r| (r.from.clone(), r.to.clone())).collect()
                                })
                                .unwrap_or_default();
                            let (merged, added, left_out) = merge_loaded_values(&existing, &texts);
                            let _ = rows.try_update(|r| {
                                let old = std::mem::take(r);
                                for (index, (from, to)) in merged.into_iter().enumerate() {
                                    let count = counts.get(&fold_value(&from)).copied();
                                    match old.get(index) {
                                        Some(row) => r.push(Row {
                                            count: count.or(row.count),
                                            ..row.clone()
                                        }),
                                        None => {
                                            let id = next_id.get_value();
                                            next_id.set_value(id + 1);
                                            r.push(Row {
                                                id,
                                                active: false,
                                                from,
                                                to,
                                                count,
                                            });
                                        }
                                    }
                                }
                            });
                            let mut note = format!(
                                "{} {added} {}",
                                t("imports.transform.loaded_a"),
                                t("imports.transform.loaded_b")
                            );
                            if values.truncated {
                                note.push(' ');
                                note.push_str(&t("imports.transform.truncated"));
                            }
                            if left_out > 0 {
                                note.push_str(&format!(
                                    " {left_out} {}",
                                    t("imports.transform.left_out")
                                ));
                            }
                            let _ = load_note.try_set(Some(note));
                        }
                        Err(err) => {
                            let _ = load_note.try_set(Some(err.user_message()));
                        }
                    }
                },
            );
        })
    };

    // The sources are asked for only once the lookup is chosen, and again for another kind of
    // record: reading them needs that record's read permission.
    Effect::new(move |_| {
        if kind.get() != Kind::Lookup {
            return;
        }
        let key = entity.get();
        let request = super::bump(sources_seq);
        sources.set(None);
        if key.is_empty() {
            return;
        }
        spawn_api(
            ctx,
            move |client| async move { client.list_external_ref_sources(&key).await },
            move |result| {
                if !super::is_current(sources_seq, request) {
                    return;
                }
                if let Ok(list) = &result {
                    let current = source.try_get_untracked().unwrap_or_default();
                    let earlier = suggested.try_get_value().flatten();
                    if let Some(next) = suggest_source(&current, earlier.as_deref(), list) {
                        let _ = suggested.try_set_value((!next.is_empty()).then(|| next.clone()));
                        let _ = source.try_set(next);
                    }
                }
                let _ = sources.try_set(Some(result.map_err(|err| err.user_message())));
            },
        );
    });

    let samples: Vec<(String, bool)> = {
        let mut seen = HashSet::new();
        samples
            .into_iter()
            .filter(|s| !s.0.trim().is_empty() && seen.insert(s.clone()))
            .take(5)
            .collect()
    };
    let samples = StoredValue::new(samples);
    let no_lookup = move || lookup_entities.with(Vec::is_empty);
    let title = Signal::derive({
        let column = column.clone();
        move || format!("{} {column}", t("imports.transform.title"))
    });
    let footer = {
        let remove_visible = has_current;
        ViewFn::from(move || {
            view! {
                {remove_visible.then(|| view! {
                    <button type="button" class="tc-btn" data-target="admin-import-transform-remove"
                        on:click=move |_| on_save.run(None)>
                        {move || t("imports.transform.remove")}
                    </button>
                })}
                <button type="button" class="tc-btn" data-target="admin-import-transform-cancel"
                    on:click=move |_| on_close.run(())>
                    {trs("ui.cancel", "Cancel")}
                </button>
                <button type="button" class="tc-btn tc-btn-primary" data-target="admin-import-transform-save"
                    on:click=save>
                    {move || t("ui.save")}
                </button>
            }
        })
    };
    let field_note = Signal::derive(move || {
        format!(
            "{} {column} {} {field}. {}",
            t("imports.transform.intro_a"),
            t("imports.transform.intro_b"),
            t("imports.transform.intro_c")
        )
    });

    view! {
        <Modal open=Signal::derive(|| true) title=title on_close=on_close
            target="admin-import-transform" footer=footer>
            <div class="tc-transform">
            <p class="tc-label">{field_note}</p>
            <label class="tc-field">
                <span class="tc-label">{move || t("imports.transform.kind")}</span>
                <select class="tc-select" data-target="admin-import-transform-kind" autofocus=true
                    prop:value=move || kind.get().key()
                    on:change=move |ev| {
                        kind.set(Kind::from_key(&event_target_value(&ev)));
                        error.set(None);
                    }>
                    <option value="none">{move || t("imports.transform.kind_none")}</option>
                    <option value="translate">{move || t("imports.transform.kind_translate")}</option>
                    <option value="date">{move || t("imports.transform.kind_date")}</option>
                    <option value="lookup" disabled=no_lookup>{move || t("imports.transform.kind_lookup")}</option>
                </select>
            </label>
            {move || lookup_error.get().map(|msg| view! {
                <p class="tc-text-error" role="alert" data-target="admin-import-transform-lookup-error">
                    {format!("{} {msg}", t("imports.transform.lookup_failed"))}
                </p>
            })}
            {date_field.then(|| view! {
                <p class="tc-label" data-target="admin-import-transform-date-hint">
                    {move || t("imports.transform.date_hint")}
                </p>
            })}
            <Show when=move || kind.get() == Kind::Translate>
                <p class="tc-label">{move || t("imports.transform.translate_help")}</p>
                <div class="tc-toolbar">
                    <button type="button" class="tc-btn" data-target="admin-import-transform-load"
                        disabled=move || loading.get()
                        on:click=move |_| load_values.run(())>
                        {move || t("imports.transform.load")}
                    </button>
                    <Show when=move || rows.with(|r| r.iter().any(|r| !r.active && !r.from.trim().is_empty()))>
                        <button type="button" class="tc-btn" data-target="admin-import-transform-apply-all"
                            on:click=move |_| {
                                // Keeps every listed value as it is (a list of allowed values).
                                rows.update(|r| {
                                    for row in r.iter_mut().filter(|r| !r.from.trim().is_empty()) {
                                        row.active = true;
                                    }
                                });
                                error.set(None);
                            }>
                            {move || t("imports.transform.apply_all")}
                        </button>
                    </Show>
                    <button type="button" class="tc-btn" data-target="admin-import-transform-add"
                        id=ADD_ROW_ID
                        on:click=move |_| {
                            let mut row = new_row(String::new(), String::new(), None); row.active = false;
                            let id = row.id;
                            rows.update(|r| r.push(row));
                            error.set(None);
                            // Typing can go on in the new row.
                            focus_by_id(from_input_id(id));
                        }>
                        {move || t("imports.transform.add")}
                    </button>
                </div>
                <div class="tc-label" role="status" aria-live="polite" data-target="admin-import-transform-note">
                    {move || loading.get().then(|| t("imports.transform.loading"))}
                    {move || load_note.get()}
                </div>
                <table class="tc-table tc-transform-rows" data-target="admin-import-transform-rows">
                    <thead>
                        <tr>
                            <th scope="col">{move || t("imports.transform.from")}</th>
                            <th scope="col">{move || t("imports.transform.to")}</th>
                            <th scope="col">{move || t("imports.transform.actions")}</th>
                        </tr>
                    </thead>
                    <tbody>
                        <For each=move || rows.get() key=|r| r.id children=move |row| {
                            {
                                let id = row.id;
                                let value = move |pick: fn(&Row) -> String| {
                                    rows.with(|r| r.iter().find(|r| r.id == id).map(pick).unwrap_or_default())
                                };
                                let edit = move |apply: Box<dyn FnOnce(&mut Row)>| {
                                    error.set(None);
                                    rows.update(|r| {
                                        if let Some(r) = r.iter_mut().find(|r| r.id == id) {
                                            apply(r);
                                        }
                                    });
                                };
                                // A row not applied yet: a loaded value nobody changed follows Other values.
                                let draft = move || {
                                    rows.with(|r| r.iter().find(|r| r.id == id).is_some_and(|r| !r.active && !r.from.trim().is_empty()))
                                        .then_some(())
                                };
                                // Each control names its row, so thirty rows do not read alike.
                                let named = move |key: &'static str| {
                                    move || format!("{} {}", t(key), value(|r| r.from.clone()))
                                };
                                view! {
                                    <tr data-target="admin-import-transform-row">
                                        <td>
                                            <input class="tc-input" data-target="admin-import-transform-from"
                                                id=from_input_id(id)
                                                aria-label=named("imports.transform.from")
                                                prop:value=move || value(|r| r.from.clone())
                                                on:input=move |ev| {
                                                    let v = event_target_value(&ev);
                                                    let n = file_counts.with_value(|m| m.get(&fold_value(&v)).copied());
                                                    edit(Box::new(move |r| { r.active=true; r.from = v; r.count = n; }));
                                                } />
                                            {move || rows.with(|r| r.iter().find(|r| r.id == id).and_then(|r| r.count)).map(|n| view! {
                                                <span class="tc-label tc-block">{format!("{n} {}", t(if n == 1 { "imports.transform.row" } else { "imports.transform.rows" }))}</span>
                                            })}
                                        </td>
                                        <td>
                                            <input class="tc-input" data-target="admin-import-transform-to"
                                                class:tc-muted=move || draft().is_some()
                                                aria-label=named("imports.transform.to_for")
                                                aria-describedby=move || draft().map(|()| draft_note_id(id))
                                                prop:value=move || value(|r| r.to.clone())
                                                on:input=move |ev| {
                                                    let v = event_target_value(&ev);
                                                    edit(Box::new(move |r| { r.active=true; r.to = v; }));
                                                } />
                                            {move || draft().map(|()| view! {
                                                <span class="tc-label tc-block tc-muted" id=draft_note_id(id)
                                                    data-target="admin-import-transform-draft">
                                                    {move || t("imports.transform.draft")}
                                                </span>
                                            })}
                                        </td>
                                        <td>
                                            <button type="button" class="tc-btn tc-btn-sm"
                                                data-target="admin-import-transform-row-remove"
                                                id=remove_button_id(id)
                                                aria-label=named("ui.remove")
                                                on:click=move |_| {
                                                    // The focus stays in the list instead of being lost.
                                                    let ids: Vec<u32> = rows.with_untracked(|r| r.iter().map(|r| r.id).collect());
                                                    rows.update(|r| r.retain(|r| r.id != id));
                                                    error.set(None);
                                                    focus_by_id(focus_after_removal(&ids, id));
                                                }>
                                                {move || t("ui.remove")}
                                            </button>
                                        </td>
                                    </tr>
                                }
                            }
                        } />
                    </tbody>
                </table>
                <p class="tc-label">{move || t("imports.transform.blank_hint")}</p>
                <label class="tc-field">
                    <span class="tc-label">{move || t("imports.transform.otherwise")}</span>
                    <select class="tc-select" data-target="admin-import-transform-otherwise"
                        prop:value=move || otherwise_key(otherwise.get())
                        on:change=move |ev| otherwise.set(otherwise_from_key(&event_target_value(&ev)))>
                        <option value="keep">{move || t("imports.transform.otherwise_keep")}</option>
                        <option value="empty">{move || t("imports.transform.otherwise_empty")}</option>
                        <option value="error">{move || t("imports.transform.otherwise_error")}</option>
                    </select>
                </label>
                <p class="tc-label">{move || t("imports.transform.otherwise_help")}</p>
            </Show>
            <Show when=move || kind.get() == Kind::Date>
                <p class="tc-label">{move || t("imports.transform.date_help")}</p>
                <label class="tc-field">
                    <span class="tc-label">{move || t("imports.transform.pattern")}</span>
                    <select class="tc-select" data-target="admin-import-transform-pattern"
                        prop:value=move || choice.get()
                        on:change=move |ev| {
                            choice.set(event_target_value(&ev));
                            error.set(None);
                        }>
                        {COMMON_PATTERNS.into_iter().map(|p| view! { <option value=p>{p}</option> }).collect_view()}
                        <option value="custom">{move || t("imports.transform.pattern_custom")}</option>
                    </select>
                </label>
                <Show when=move || choice.get() == "custom">
                    <label class="tc-field">
                        <span class="tc-label">{move || t("imports.transform.pattern_custom_label")}</span>
                        <input class="tc-input" data-target="admin-import-transform-custom"
                            prop:value=move || custom.get()
                            on:input=move |ev| {
                                custom.set(event_target_value(&ev));
                                error.set(None);
                            } />
                    </label>
                </Show>
                <label class="tc-checkbox">
                    <input type="checkbox" data-target="admin-import-transform-time"
                        prop:checked=move || time.get()
                        on:change=move |ev| time.set(event_target_checked(&ev)) />
                    {move || t("imports.transform.time")}
                </label>
                {
                    move || {
                        let full = Draft { pattern: pattern(), time: time.get(), ..Draft::new(None, false) }
                            .full_pattern();
                        match clean_date_format(&full) {
                            Err(message) => view! {
                                <p class="tc-text-error" role="alert" data-target="admin-import-transform-pattern-error">{message}</p>
                            }.into_any(),
                            Ok(full) => view! {
                                <div data-target="admin-import-transform-preview">
                                    <p class="tc-label">{move || t("imports.transform.preview")}</p>
                                    {samples.with_value(|s| s.is_empty()).then(|| view! {
                                        <p class="tc-label">{move || t("imports.transform.no_samples")}</p>
                                    })}
                                    <ul>
                                        {samples.get_value().iter().map(|(s,typed)| {
                                            let result = if *typed { s.clone() } else { preview_date(&full, s)
                                                .unwrap_or_else(|| t("imports.transform.not_recognised")) };
                                            view! { <li>{format!("{s} \u{2192} {result}")}</li> }
                                        }).collect_view()}
                                    </ul>
                                </div>
                            }.into_any(),
                        }
                    }
                }
            </Show>
            <Show when=move || kind.get() == Kind::Lookup>
                <p class="tc-label">{move || t("imports.transform.lookup_help")}</p>
                <label class="tc-field">
                    <span class="tc-label">{move || t("imports.transform.lookup_entity")}</span>
                    <select class="tc-select" data-target="admin-import-transform-entity"
                        prop:value=move || entity.get()
                        on:change=move |ev| {
                            if suggested.get_value().is_some() { source.set(String::new()); }
                            suggested.set_value(None);
                            entity.set(event_target_value(&ev));
                            error.set(None);
                        }>
                        {move || lookup_entities.get().into_iter().map(|(key, label)| view! {
                            <option value=key>{label}</option>
                        }).collect_view()}
                    </select>
                </label>
                <label class="tc-field">
                    <span class="tc-label">{move || t("imports.transform.lookup_source")}</span>
                    <input class="tc-input" data-target="admin-import-transform-source"
                        list="admin-import-transform-sources" autocomplete="off"
                        aria-describedby="admin-import-transform-source-help"
                        prop:value=move || source.get()
                        on:input=move |ev| {
                            suggested.set_value(None);
                            source.set(event_target_value(&ev));
                            error.set(None);
                        } />
                </label>
                <datalist id="admin-import-transform-sources">
                    {move || sources.get().and_then(Result::ok).unwrap_or_default().into_iter().map(|s| view! {
                        <option value=s.source></option>
                    }).collect_view()}
                </datalist>
                <div id="admin-import-transform-source-help">
                    <p class="tc-label">{move || t("imports.transform.lookup_source_help")}</p>
                    <div role="status" aria-live="polite" data-target="admin-import-transform-sources-note">
                        {move || match sources.get() {
                            None => view! { <p class="tc-label">{move || t("imports.transform.sources_loading")}</p> }.into_any(),
                            Some(Err(message)) => view! { <p class="tc-label">{message}</p> }.into_any(),
                            Some(Ok(list)) if list.is_empty() => view! {
                                <p class="tc-label" data-target="admin-import-transform-no-sources">
                                    {move || t("imports.transform.sources_none")}
                                </p>
                            }.into_any(),
                            Some(Ok(list)) => view! {
                                <p class="tc-label" data-target="admin-import-transform-sources-in-use">
                                    {format!("{} {}", t("imports.transform.sources_in_use"), sources_summary(&list))}
                                </p>
                            }.into_any(),
                        }}
                    </div>
                </div>
            </Show>
            {move || error.get().map(|message| view! {
                <p class="tc-alert-error" role="alert" data-target="admin-import-transform-error">{message}</p>
            })}
            </div>
        </Modal>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tr_of(pairs: &[(&str, &str)], otherwise: Otherwise) -> Translate {
        Translate {
            values: pairs
                .iter()
                .map(|(f, t)| TranslateEntry {
                    from: (*f).into(),
                    to: (*t).into(),
                })
                .collect(),
            otherwise,
        }
    }

    fn date(pattern: &str, text: &str) -> Result<String, String> {
        DatePattern::parse(pattern)?.iso(text)
    }

    #[test]
    fn dates_are_rewritten_as_iso_like_the_server_does() {
        assert_eq!(date("DD/MM/YYYY", "31/12/2026").unwrap(), "2026-12-31");
        assert_eq!(date("DD/MM/YYYY", " 05/01/2027 ").unwrap(), "2027-01-05");
        assert_eq!(date("D/M/YYYY", "5/1/2027").unwrap(), "2027-01-05");
        assert_eq!(date("D/M/YYYY", "15/11/2027").unwrap(), "2027-11-15");
        assert_eq!(date("MM-DD-YYYY", "12-31-2026").unwrap(), "2026-12-31");
        assert_eq!(date("DD.MM.YYYY", "01.02.2027").unwrap(), "2027-02-01");
        assert_eq!(date("YYYYMMDD", "20261231").unwrap(), "2026-12-31");
        assert_eq!(date("YYYY-MM-DD", "2026-12-31").unwrap(), "2026-12-31");
        assert_eq!(date("DD MM YYYY", "31 12 2026").unwrap(), "2026-12-31");
    }

    #[test]
    fn two_digit_years_split_at_70() {
        assert_eq!(date("DD/MM/YY", "01/01/00").unwrap(), "2000-01-01");
        assert_eq!(date("DD/MM/YY", "01/01/69").unwrap(), "2069-01-01");
        assert_eq!(date("DD/MM/YY", "01/01/70").unwrap(), "1970-01-01");
        assert_eq!(date("DD/MM/YY", "31/12/99").unwrap(), "1999-12-31");
    }

    #[test]
    fn invalid_dates_and_mismatches_are_errors() {
        assert!(date("DD/MM/YYYY", "31/02/2027")
            .unwrap_err()
            .contains("does not exist"));
        assert!(date("DD/MM/YYYY", "29/02/2027").is_err());
        assert_eq!(date("DD/MM/YYYY", "29/02/2028").unwrap(), "2028-02-29");
        assert!(date("DD/MM/YYYY", "29/02/1900").is_err());
        assert_eq!(date("DD/MM/YYYY", "29/02/2000").unwrap(), "2000-02-29");
        for bad in [
            "31/13/2026",
            "00/01/2026",
            "1/1/2026",
            "31-12-2026",
            "31/12/26",
            "31/12/2026 10:30",
            "31/12/20261",
            "",
        ] {
            assert!(date("DD/MM/YYYY", bad).is_err(), "{bad:?}");
        }
        assert!(date("D/M/YYYY", "111/1/2026").is_err());
    }

    #[test]
    fn a_time_part_is_dropped_only_when_the_pattern_says_so() {
        let p = "DD/MM/YYYY[time]";
        assert_eq!(date(p, "31/12/2026").unwrap(), "2026-12-31");
        assert_eq!(date(p, "31/12/2026 10:30").unwrap(), "2026-12-31");
        assert_eq!(date(p, "31/12/2026 23:59:59").unwrap(), "2026-12-31");
        assert_eq!(date(p, "31/12/2026T10:30:05.250").unwrap(), "2026-12-31");
        for bad in [
            "31/12/2026 24:00",
            "31/12/2026 10:60",
            "31/12/2026 10",
            "31/12/2026 10:30.5",
            "31/12/2026 10:30 PM",
            "31/12/2026x",
        ] {
            assert!(date(p, bad).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn patterns_are_checked() {
        for bad in [
            "",
            "YYYY-MM",
            "YYYY-MM-DD-DD",
            "DMYYYY",
            "YYYYMD",
            "DD/MM/YYYY[time]x",
            "[time]DD/MM/YYYY",
            "DD/MM/YYYY HH",
            "D MMM",
            "DD/MM/YYYY[",
        ] {
            assert!(DatePattern::parse(bad).is_err(), "{bad:?}");
        }
        assert!(DatePattern::parse("YYYYMMDD").is_ok());
        assert!(DatePattern::parse(&"D/".repeat(30)).is_err());
        assert_eq!(clean_date_format(" DD/MM/YYYY ").unwrap(), "DD/MM/YYYY");
        for p in COMMON_PATTERNS {
            assert!(DatePattern::parse(p).is_ok(), "{p}");
        }
    }

    #[test]
    fn the_preview_gives_the_iso_date_or_nothing() {
        assert_eq!(
            preview_date("DD/MM/YYYY", "31/12/2026").as_deref(),
            Some("2026-12-31")
        );
        assert_eq!(preview_date("DD/MM/YYYY", "2026-12-31"), None);
        assert_eq!(preview_date("nonsense", "31/12/2026"), None);
    }

    #[test]
    fn a_translation_is_bounded_and_has_no_duplicates() {
        assert!(clean_translate(&tr_of(&[], Otherwise::Keep)).is_err());
        let dup = clean_translate(&tr_of(&[("A", "1"), (" a ", "2")], Otherwise::Keep));
        assert!(dup.unwrap_err().contains("twice"));
        assert!(clean_translate(&tr_of(&[("", "1"), ("  ", "2")], Otherwise::Keep)).is_err());
        let many: Vec<(String, String)> = (0..=MAX_TRANSLATE_ENTRIES)
            .map(|i| (format!("v{i}"), "x".to_string()))
            .collect();
        let many: Vec<(&str, &str)> = many.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
        assert!(clean_translate(&tr_of(&many, Otherwise::Keep)).is_err());
        assert!(clean_translate(&tr_of(&many[..MAX_TRANSLATE_ENTRIES], Otherwise::Keep)).is_ok());
        let long = "x".repeat(MAX_TRANSLATE_FROM + 1);
        assert!(clean_translate(&tr_of(&[(&long, "1")], Otherwise::Keep)).is_err());
        let long = "x".repeat(MAX_TRANSLATE_TO + 1);
        assert!(clean_translate(&tr_of(&[("a", &long)], Otherwise::Keep)).is_err());
        let ok = clean_translate(&tr_of(&[(" a ", "")], Otherwise::Error)).unwrap();
        assert_eq!(ok.values[0].from, "a");
        assert_eq!(ok.values[0].to, "");
        assert_eq!(ok.otherwise, Otherwise::Error);
    }

    #[test]
    fn a_lookup_is_trimmed_and_bounded() {
        let l = |e: &str, s: &str| Lookup {
            entity: e.into(),
            source: s.into(),
        };
        let ok = clean_lookup(&l(" customers ", " legacy ")).unwrap();
        assert_eq!(
            (ok.entity.as_str(), ok.source.as_str()),
            ("customers", "legacy")
        );
        assert!(clean_lookup(&l("", "legacy")).is_err());
        assert!(clean_lookup(&l("customers", "  ")).is_err());
        assert!(clean_lookup(&l("customers", &"x".repeat(MAX_LOOKUP_NAME + 1))).is_err());
    }

    #[test]
    fn a_pair_carries_its_transform_and_gives_it_back() {
        let translate = ColumnTransform::Translate(tr_of(&[("NET30", "30")], Otherwise::Empty));
        let date = ColumnTransform::Date("DD/MM/YYYY[time]".into());
        let lookup = ColumnTransform::Lookup(Lookup {
            entity: "customers".into(),
            source: "legacy".into(),
        });
        for t in [translate, date, lookup] {
            let pair = ColumnTransform::pair(Some(&t), "Terms", "payment_days");
            assert_eq!(ColumnTransform::from_pair(&pair).as_ref(), Some(&t));
            // Only one of the three is set.
            let set = [
                pair.translate.is_some(),
                pair.date_format.is_some(),
                pair.lookup.is_some(),
            ];
            assert_eq!(set.iter().filter(|s| **s).count(), 1);
        }
        let plain = ColumnTransform::pair(None, "Terms", "payment_days");
        assert_eq!(plain, ColumnPair::column("Terms", "payment_days"));
        assert_eq!(ColumnTransform::from_pair(&plain), None);
    }

    #[test]
    fn the_draft_round_trips_each_kind() {
        let translate =
            ColumnTransform::Translate(tr_of(&[("NET30", "30"), ("", "0")], Otherwise::Error));
        let date = ColumnTransform::Date("D/M/YYYY[time]".into());
        let custom = ColumnTransform::Date("YYYY.MM.DD".into());
        let lookup = ColumnTransform::Lookup(Lookup {
            entity: "products".into(),
            source: "legacy".into(),
        });
        for t in [
            translate,
            date,
            custom,
            lookup,
            ColumnTransform::Date("DD/MM/YYYY [time]".into()),
        ] {
            assert_eq!(Draft::new(Some(&t), false).build().unwrap(), Some(t));
        }
        assert_eq!(Draft::new(None, false).build().unwrap(), None);
    }

    #[test]
    fn a_date_field_suggests_the_date_kind_and_the_form_is_checked() {
        let draft = Draft::new(None, true);
        assert_eq!(draft.kind, Kind::Date);
        assert_eq!(
            draft.build().unwrap(),
            Some(ColumnTransform::Date("DD/MM/YYYY".into()))
        );
        let bad = Draft {
            pattern: "DD/MM".into(),
            ..draft
        };
        assert!(bad.build().is_err());
        let empty_translation = Draft {
            kind: Kind::Translate,
            rows: vec![(String::new(), String::new())],
            ..Draft::new(None, false)
        };
        assert!(empty_translation.build().is_ok());
        let blank_default = Draft {
            kind: Kind::Translate,
            rows: vec![(String::new(), "0".into()), (" x ".into(), "1".into())],
            ..Draft::new(None, false)
        };
        let built = blank_default.build().unwrap();
        let Some(ColumnTransform::Translate(t)) = built else {
            panic!("a translation")
        };
        assert_eq!(t.values[1].from, "x");
        assert_eq!(t.values[0].from, "");
    }

    #[test]
    fn loaded_values_join_the_rows_once() {
        let rows = vec![("net30".to_string(), "30".to_string())];
        let values: Vec<String> = ["NET30", "NET60", " net60 ", "", "  ", "COD"]
            .into_iter()
            .map(String::from)
            .collect();
        let (merged, added, left_out) = merge_loaded_values(&rows, &values);
        assert_eq!(added, 2);
        assert_eq!(left_out, 0);
        assert_eq!(
            merged,
            vec![
                ("net30".to_string(), "30".to_string()),
                ("NET60".to_string(), "NET60".to_string()),
                ("COD".to_string(), "COD".to_string()),
            ]
        );
        // The list is bounded.
        let many: Vec<String> = (0..MAX_TRANSLATE_ENTRIES + 3)
            .map(|i| format!("v{i}"))
            .collect();
        let (merged, added, left_out) = merge_loaded_values(&[], &many);
        assert_eq!(merged.len(), MAX_TRANSLATE_ENTRIES);
        assert_eq!(added, MAX_TRANSLATE_ENTRIES);
        assert_eq!(left_out, 3);
    }

    #[test]
    fn the_button_says_what_the_column_does() {
        let label = |k: &str| k.to_uppercase();
        assert_eq!(ColumnTransform::summary(None, &label), "As is");
        let translate =
            ColumnTransform::Translate(tr_of(&[("a", "1"), ("b", "2")], Otherwise::Keep));
        assert_eq!(
            ColumnTransform::summary(Some(&translate), &label),
            "Translate (2)"
        );
        assert_eq!(
            ColumnTransform::summary(Some(&ColumnTransform::Date("DD/MM/YYYY".into())), &label),
            "Date DD/MM/YYYY"
        );
        let lookup = ColumnTransform::Lookup(Lookup {
            entity: "customers".into(),
            source: "legacy".into(),
        });
        assert_eq!(
            ColumnTransform::summary(Some(&lookup), &label),
            "Look up CUSTOMERS"
        );
    }

    #[test]
    fn the_one_source_in_use_is_suggested_and_typed_text_stays() {
        let src = |name: &str, count: i64| ExternalSource {
            source: name.into(),
            count,
        };
        let one = [src("legacy", 3)];
        let two = [src("legacy", 3), src("webshop", 1)];
        // An empty field takes the only source; several or none suggest nothing.
        assert_eq!(suggest_source("", None, &one), Some("legacy".into()));
        assert_eq!(suggest_source("  ", None, &one), Some("legacy".into()));
        assert_eq!(suggest_source("", None, &two), None);
        assert_eq!(suggest_source("", None, &[]), None);
        // What the user typed (or a saved lookup holds) is never replaced.
        assert_eq!(suggest_source("other", None, &one), None);
        assert_eq!(suggest_source("other", Some("legacy"), &[]), None);
        // An earlier suggestion follows the kind of record: replaced, or emptied.
        let erp = [src("erp", 1)];
        assert_eq!(
            suggest_source("legacy", Some("legacy"), &erp),
            Some("erp".into())
        );
        assert_eq!(
            suggest_source("legacy", Some("legacy"), &two),
            Some(String::new())
        );
        assert_eq!(
            suggest_source("legacy", Some("legacy"), &[]),
            Some(String::new())
        );
        assert_eq!(suggest_source("legacy", Some("legacy"), &one), None);

        assert_eq!(sources_summary(&two), "legacy (3), webshop (1)");
        assert_eq!(sources_summary(&[]), "");
    }

    #[test]
    fn the_focus_stays_in_the_list_when_a_row_is_removed() {
        // The row that takes its place, else the one before, else the button that adds a row.
        assert_eq!(focus_after_removal(&[4, 7, 9], 7), remove_button_id(9));
        assert_eq!(focus_after_removal(&[4, 7, 9], 9), remove_button_id(7));
        assert_eq!(focus_after_removal(&[4, 7, 9], 4), remove_button_id(7));
        assert_eq!(focus_after_removal(&[4], 4), ADD_ROW_ID);
        assert_eq!(focus_after_removal(&[], 4), ADD_ROW_ID);
    }

    #[test]
    fn every_text_key_the_dialog_uses_is_in_the_source_catalogue() {
        let code = include_str!("import_transforms.rs");
        let mut checked = 0;
        for part in code.split("t(\"").skip(1) {
            let Some(key) = part.split('"').next() else {
                continue;
            };
            if !key.contains('.') || key.contains(' ') {
                continue;
            }
            assert!(
                SOURCE.iter().any(|(k, _)| *k == key),
                "{key} is missing in the i18n SOURCE"
            );
            checked += 1;
        }
        assert!(checked > 20);
    }
}
