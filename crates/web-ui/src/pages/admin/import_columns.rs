//! Pure helpers of the column step of an import (mirrors `mapping_logic.dart` and
//! `new_field_logic.dart` of the app): the members of a per-language family that a file column
//! names anywhere in its header, the fields a header suggests by its parts, and what an
//! additional field (ADR 0118) created from a column without a field is proposed to be.

use tradocraft_api_client::custom_fields::{
    ChoiceOption, CustomFieldDefinition, CustomFieldDefinitionInput, CustomFieldEntity,
    CustomFieldKind,
};
use tradocraft_api_client::imports::{ColumnValue, ImportColumn, ImportDescription};

use super::import_transforms::{DatePattern, COMMON_PATTERNS};
use super::imports::{
    add_external_fields, family_field, keyed_members, normalize_name, CUSTOM_PREFIX,
};
use crate::i18n::is_language_code;

// ---------------------------------------------------------------------------------------------
// Fields named or suggested by a header.

/// The parts of a name: lowercased, split on every character that is not a letter or a digit,
/// empty parts dropped (`ITEM_NAME_EN__x` gives `item`, `name`, `en`, `x`).
pub(crate) fn name_parts(name: &str) -> Vec<String> {
    normalize_name(name)
        .split(|c: char| !c.is_alphanumeric())
        .filter(|p| !p.is_empty())
        .map(str::to_owned)
        .collect()
}

/// Whether `run` occurs as consecutive parts of `parts`.
fn contains_run(parts: &[String], run: &[String]) -> bool {
    !run.is_empty() && parts.windows(run.len()).any(|w| w == run)
}

/// The language codes among `parts`, in order and once each (a part of the prefix is not one).
fn header_languages(parts: &[String], prefix: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for p in parts {
        if p.len() == 2 && is_language_code(p) && !prefix.contains(p) && !out.contains(p) {
            out.push(p.clone());
        }
    }
    out
}

/// The members of the per-language family `column` that the file column `header` names:
/// - the member it is named exactly (`name_fr`);
/// - else, when one of its parts is the family prefix (`name`) or its last part is a language,
///   the member of every language among its parts (`item_name_en__x` names `name_en`, `title_fr`
///   names `name_fr`). Two languages name two members; neither is paired on its own.
pub(crate) fn family_members_named(column: &ImportColumn, header: &str) -> Vec<String> {
    if !column.per_language {
        return Vec::new();
    }
    if let Some(exact) = family_field(column, header) {
        return vec![exact];
    }
    let parts = name_parts(header);
    let prefix = name_parts(&column.name);
    let codes = header_languages(&parts, &prefix);
    let named = contains_run(&parts, &prefix)
        || parts
            .last()
            .is_some_and(|p| p.len() == 2 && is_language_code(p));
    if codes.is_empty() || !named {
        return Vec::new();
    }
    codes
        .into_iter()
        .map(|c| format!("{}_{c}", column.name))
        .collect()
}

/// The members of the per-language family `column` that the file column `header` claims for a
/// proposal by name: the member it is named exactly, or the member of every language part when a
/// run of its parts is the family prefix. A header that claims two members pairs with neither, but
/// its claims still compete with every other header's.
pub(crate) fn family_prefix_members(column: &ImportColumn, header: &str) -> Vec<String> {
    if !column.per_language {
        return Vec::new();
    }
    if let Some(exact) = family_field(column, header) {
        return vec![exact];
    }
    let parts = name_parts(header);
    let prefix = name_parts(&column.name);
    if !contains_run(&parts, &prefix) {
        return Vec::new();
    }
    header_languages(&parts, &prefix)
        .into_iter()
        .map(|c| format!("{}_{c}", column.name))
        .collect()
}

/// The member of a per-language family that a proposal by name may pair the file column `header`
/// with: the member it is named exactly, or the one member it names by a part equal to the family
/// prefix and exactly one language part. None when it names none or is ambiguous.
#[cfg(test)]
pub(crate) fn family_auto_member(column: &ImportColumn, header: &str) -> Option<String> {
    match family_prefix_members(column, header).as_slice() {
        [only] => Some(only.clone()),
        _ => None,
    }
}

/// The fields offered for the file column `header`: every column; a keyed family as all its
/// members; a per-language family as the members the header names followed by the member of each
/// of `languages` (the company's content languages); then the reserved fields.
pub(crate) fn field_options(
    entity: &ImportDescription,
    header: &str,
    languages: &[String],
) -> Vec<ImportColumn> {
    let mut options: Vec<ImportColumn> = Vec::new();
    for c in &entity.columns {
        if c.per_key {
            options.extend(
                keyed_members(entity, c)
                    .into_iter()
                    .map(|(name, _)| ImportColumn { name, ..c.clone() }),
            );
        } else if !c.per_language {
            options.push(c.clone());
        } else {
            let mut names = family_members_named(c, header);
            for code in languages {
                let name = format!("{}_{code}", c.name);
                if !names.contains(&name) {
                    names.push(name);
                }
            }
            options.extend(
                names
                    .into_iter()
                    .map(|name| ImportColumn { name, ..c.clone() }),
            );
        }
    }
    add_external_fields(&mut options, entity.external_refs);
    options
}

/// The fields suggested for the file column `header`, best first: the members of per-language
/// families it names, and every other field (columns, keyed members, reserved fields, additional
/// fields by their key) whose parts occur as consecutive parts of the header
/// (`ITEM_PRODUCT_TYPE_OLD` suggests `product_type`). The longest match comes first. A suggestion
/// is never paired on its own: a header can contain a field's name and mean another.
pub(crate) fn field_suggestions(entity: &ImportDescription, header: &str) -> Vec<String> {
    let parts = name_parts(header);
    if parts.is_empty() {
        return Vec::new();
    }
    let mut scored: Vec<(String, usize)> = Vec::new();
    let consider = |field: String, field_parts: Vec<String>, scored: &mut Vec<_>| {
        if contains_run(&parts, &field_parts) {
            scored.push((field, field_parts.len()));
        }
    };
    let mut fields: Vec<ImportColumn> = Vec::new();
    for c in &entity.columns {
        if c.per_language {
            let prefix = name_parts(&c.name);
            let score = if contains_run(&parts, &prefix) {
                prefix.len() + 1
            } else {
                1
            };
            for m in family_members_named(c, header) {
                scored.push((m, score));
            }
        } else if c.per_key {
            for (name, _) in keyed_members(entity, c) {
                fields.push(ImportColumn { name, ..c.clone() });
            }
        } else {
            fields.push(c.clone());
        }
    }
    add_external_fields(&mut fields, entity.external_refs);
    for f in fields {
        // An additional field is suggested by its key.
        let field_parts = name_parts(f.name.strip_prefix(CUSTOM_PREFIX).unwrap_or(&f.name));
        consider(f.name, field_parts, &mut scored);
    }
    let mut unique: Vec<(String, usize)> = Vec::new();
    for s in scored {
        if !unique.iter().any(|(f, _)| *f == s.0) {
            unique.push(s);
        }
    }
    // Stable: equal matches keep the order of the fields.
    unique.sort_by(|a, b| b.1.cmp(&a.1).then(b.0.len().cmp(&a.0.len())));
    unique.into_iter().map(|(f, _)| f).collect()
}

// ---------------------------------------------------------------------------------------------
// A new additional field from a file column.

/// The longest key the server takes.
pub(crate) const MAX_KEY: usize = 64;
/// The longest label and option the server takes.
pub(crate) const MAX_LABEL: usize = 200;
/// The most options of a choice the server takes.
pub(crate) const MAX_OPTIONS: usize = 200;
/// A choice is proposed for at most this many distinct values.
pub(crate) const MAX_PROPOSED_CHOICES: usize = 20;

/// Whether the server takes `key` as the key of a definition: a lowercase letter, then lowercase
/// letters, digits and `_`, at most [`MAX_KEY`] characters.
pub(crate) fn key_ok(key: &str) -> bool {
    let mut chars = key.chars();
    chars.next().is_some_and(|c| c.is_ascii_lowercase())
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
        && key.len() <= MAX_KEY
}

/// `s` cut to `max` bytes (it is ASCII) without a `_` at the end.
fn cut(s: &str, max: usize) -> String {
    s[..s.len().min(max)].trim_end_matches('_').to_string()
}

/// `header` as a name to propose from: without surrounding space and without what Salesforce
/// appends to the names of its custom fields and relations (`Colour__c`).
fn name_of(header: &str) -> &str {
    let text = header.trim();
    ["__c", "__pc", "__r", "__pr"]
        .iter()
        .find_map(|suffix| {
            let at = text.len().checked_sub(suffix.len())?;
            let end = text.get(at..)?;
            (at > 0 && end.eq_ignore_ascii_case(suffix)).then(|| &text[..at])
        })
        .unwrap_or(text)
}

/// The key proposed for the file column `header`: lowercase, every run of other characters than
/// `a-z` and `0-9` made one `_`, `_` trimmed, `f_` in front when it does not start with a letter,
/// at most [`MAX_KEY`] characters; then made unique against `taken` (the keys of the entity's
/// definitions, inactive ones included) by appending `_2`, `_3`, ...
pub(crate) fn propose_key<'a>(header: &str, taken: impl IntoIterator<Item = &'a String>) -> String {
    let taken: Vec<&String> = taken.into_iter().collect();
    let mut base = String::new();
    for c in name_of(header).to_lowercase().chars() {
        if c.is_ascii_lowercase() || c.is_ascii_digit() {
            base.push(c);
        } else if !base.ends_with('_') {
            base.push('_');
        }
    }
    let mut base = base.trim_matches('_').to_string();
    if base.is_empty() {
        base = "field".into();
    }
    if !base.starts_with(|c: char| c.is_ascii_lowercase()) {
        base = format!("f_{base}");
    }
    let base = cut(&base, MAX_KEY);
    if !taken.iter().any(|k| **k == base) {
        return base;
    }
    (2..)
        .map(|n| {
            let suffix = format!("_{n}");
            format!("{}{suffix}", cut(&base, MAX_KEY - suffix.len()))
        })
        .find(|k| !taken.contains(&k))
        .unwrap_or(base)
}

/// The label proposed for the file column `header`: its words separated by spaces (`_`, `-`, `.`
/// and spaces separate them), a header in capitals in lowercase, and the first letter a capital.
/// Other parts stay as they are (`item_title_de__x` gives `Item title de x`).
pub(crate) fn propose_label(header: &str) -> String {
    let words: Vec<&str> = name_of(header)
        .split(|c: char| c.is_whitespace() || matches!(c, '_' | '.' | '-'))
        .filter(|w| !w.is_empty())
        .collect();
    let mut text = if words.is_empty() {
        header.trim().to_string()
    } else {
        words.join(" ")
    };
    if text.to_uppercase() == text && text.to_lowercase() != text {
        text = text.to_lowercase();
    }
    let mut chars = text.chars();
    let text = match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect::<String>(),
        None => String::new(),
    };
    text.chars()
        .take(MAX_LABEL)
        .collect::<String>()
        .trim_end()
        .to_string()
}

/// What the values of a column suggest an additional field to be.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ProposedKind {
    pub kind: CustomFieldKind,
    /// The values of a choice, in the order they first appear.
    pub options: Vec<String>,
    /// The date pattern (ADR 0119) the column's dates are written in, when they are not
    /// `YYYY-MM-DD`: set as the column's change so the import reads them.
    pub date_format: Option<String>,
}

impl ProposedKind {
    fn of(kind: CustomFieldKind) -> Self {
        Self {
            kind,
            options: Vec::new(),
            date_format: None,
        }
    }
}

/// A `YYYY-MM-DD` date that exists.
fn iso_date(s: &str) -> bool {
    DatePattern::parse("YYYY-MM-DD")
        .and_then(|p| p.iso(s))
        .is_ok_and(|iso| iso == s)
}

/// A number as the server reads it: digits with at most one `.` or `,` as decimal mark, an
/// optional sign, no thousands separator.
fn number(s: &str) -> bool {
    let s = s.strip_prefix(['+', '-']).unwrap_or(s);
    let (int, frac) = match s.find(['.', ',']) {
        Some(at) => (&s[..at], Some(&s[at + 1..])),
        None => (s, None),
    };
    let digits = |t: &str| t.chars().all(|c| c.is_ascii_digit());
    match frac {
        None => !int.is_empty() && digits(int),
        Some(f) => !f.is_empty() && digits(f) && digits(int),
    }
}

/// The kind proposed for a column with the distinct non-empty `values` (with the rows of each);
/// `truncated` when there were more than the list holds. In this order:
/// - every value is yes/no-like (`true`, `false`, `yes`, `no`, `1`, `0`, any case): boolean;
/// - every value is a `YYYY-MM-DD` date: date;
/// - every value is a number: number;
/// - every value is a date of one of the common patterns: date, with that pattern;
/// - at most [`MAX_PROPOSED_CHOICES`] distinct values, fewer than the rows (values repeat), none
///   of several lines: choice;
/// - else text (also for a column without values).
pub(crate) fn propose_kind(values: &[ColumnValue], truncated: bool) -> ProposedKind {
    let texts: Vec<&str> = values
        .iter()
        .map(|v| v.value.trim())
        .filter(|v| !v.is_empty())
        .collect();
    if texts.is_empty() {
        return ProposedKind::of(CustomFieldKind::Text);
    }
    if texts.iter().all(|t| {
        matches!(
            t.to_lowercase().as_str(),
            "true" | "false" | "yes" | "no" | "1" | "0"
        )
    }) {
        return ProposedKind::of(CustomFieldKind::Boolean);
    }
    if texts.iter().all(|t| iso_date(t)) {
        return ProposedKind::of(CustomFieldKind::Date);
    }
    if texts.iter().all(|t| number(t)) {
        return ProposedKind::of(CustomFieldKind::Number);
    }
    for p in COMMON_PATTERNS {
        if let Ok(pattern) = DatePattern::parse(p)
            && texts.iter().all(|t| pattern.iso(t).is_ok())
        {
            return ProposedKind {
                date_format: Some(p.to_string()),
                ..ProposedKind::of(CustomFieldKind::Date)
            };
        }
    }
    let mut distinct: Vec<String> = Vec::new();
    for t in &texts {
        if !distinct.iter().any(|d| d == t) {
            distinct.push((*t).to_string());
        }
    }
    let rows: usize = values.iter().map(|v| v.rows).sum();
    if !truncated
        && distinct.len() <= MAX_PROPOSED_CHOICES
        && distinct.len() < rows
        && distinct.iter().all(|d| d.chars().count() <= MAX_LABEL)
        // Options are typed one per line: a value of several lines would be split.
        && !distinct.iter().any(|d| d.contains(['\n', '\r']))
    {
        return ProposedKind {
            options: distinct,
            ..ProposedKind::of(CustomFieldKind::Choice)
        };
    }
    ProposedKind::of(CustomFieldKind::Text)
}

/// The options of a choice as typed: one per line, trimmed, empty lines and repeats left out.
pub(crate) fn options_from_text(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for line in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
        if !out.iter().any(|o| o == line) {
            out.push(line.to_string());
        }
    }
    out
}

/// What is wrong with a proposed definition before it is sent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum NewFieldIssue {
    Key,
    KeyTaken,
    Label,
    Options,
}

impl NewFieldIssue {
    /// What a person is told.
    pub(crate) fn text(self) -> String {
        let (key, english) = match self {
            Self::Key => (
                "imports.new_field.key_invalid",
                "The key must be lowercase letters, digits and underscores, start with a letter and have at most 64 characters.",
            ),
            Self::KeyTaken => (
                "imports.new_field.key_taken",
                "Another additional field of this entity has this key.",
            ),
            Self::Label => (
                "imports.new_field.label_invalid",
                "Give a label of 1 to 200 characters.",
            ),
            Self::Options => (
                "imports.new_field.options_invalid",
                "A choice needs 1 to 200 options of at most 200 characters each.",
            ),
        };
        crate::i18n::tr(key, english)
    }
}

/// What is wrong with the definition, or None.
pub(crate) fn new_field_issue(
    key: &str,
    label: &str,
    kind: CustomFieldKind,
    options: &[String],
    taken: &[String],
) -> Option<NewFieldIssue> {
    if !key_ok(key) {
        return Some(NewFieldIssue::Key);
    }
    if taken.iter().any(|t| t == key) {
        return Some(NewFieldIssue::KeyTaken);
    }
    let label = label.trim();
    if label.is_empty() || label.chars().count() > MAX_LABEL {
        return Some(NewFieldIssue::Label);
    }
    if kind == CustomFieldKind::Choice
        && (options.is_empty()
            || options.len() > MAX_OPTIONS
            || options.iter().any(|o| o.chars().count() > MAX_LABEL))
    {
        return Some(NewFieldIssue::Options);
    }
    None
}

/// The body that creates the definition, its label given in the language `lang`.
pub(crate) fn new_field_input(
    entity: CustomFieldEntity,
    key: &str,
    label: &str,
    lang: &str,
    kind: CustomFieldKind,
    options: &[String],
) -> CustomFieldDefinitionInput {
    CustomFieldDefinitionInput {
        entity,
        key: key.to_string(),
        labels: [(lang.to_string(), label.trim().to_string())]
            .into_iter()
            .collect(),
        kind,
        options: if kind == CustomFieldKind::Choice {
            options
                .iter()
                .map(|o| ChoiceOption {
                    value: o.clone(),
                    labels: Default::default(),
                })
                .collect()
        } else {
            Vec::new()
        },
        ..CustomFieldDefinitionInput::default()
    }
}

/// After a create was refused because the key is taken (409): the definition among `list` (read
/// again) with the key and kind of `input`, taken as made by an earlier attempt whose answer was
/// lost (it made an active one). None when there is none, or it is inactive or of another entity or
/// kind: then the conflict stands.
pub(crate) fn existing_definition(
    list: &[CustomFieldDefinition],
    input: &CustomFieldDefinitionInput,
) -> Option<CustomFieldDefinition> {
    list.iter()
        .find(|d| {
            d.active && d.entity == input.entity && d.key == input.key && d.kind == input.kind
        })
        .cloned()
}

#[cfg(test)]
mod tests {
    use tradocraft_api_client::imports::ColumnKind;

    use super::*;

    fn column(name: &str, per_language: bool) -> ImportColumn {
        ImportColumn {
            name: name.into(),
            kind: ColumnKind::Text,
            required: false,
            per_language,
            per_key: false,
        }
    }

    fn products() -> ImportDescription {
        ImportDescription {
            key: "products".into(),
            audit_entity: "product".into(),
            key_column: "code".into(),
            key_columns: vec!["code".into()],
            file_stem: "products".into(),
            required_any: Vec::new(),
            external_refs: true,
            key_optional_with_external_id: false,
            families: Vec::new(),
            custom_fields: Some("product".into()),
            columns: vec![
                column("code", false),
                column("product_type", false),
                column("name", true),
                column("description", true),
                column("cf_legacy_colour", false),
            ],
        }
    }

    fn cv(value: &str, rows: usize) -> ColumnValue {
        ColumnValue {
            value: value.into(),
            label: None,
            rows,
        }
    }

    #[test]
    fn a_header_is_split_on_everything_but_letters_and_digits() {
        assert_eq!(name_parts(" ITEM_NAME_EN__x "), ["item", "name", "en", "x"]);
        assert_eq!(
            name_parts("Legacy Colour (old)"),
            ["legacy", "colour", "old"]
        );
        assert!(name_parts("__").is_empty());
    }

    #[test]
    fn a_language_part_anywhere_names_the_member() {
        let name = column("name", true);
        let description = column("description", true);
        assert_eq!(family_members_named(&name, "item_name_en__x"), ["name_en"]);
        assert_eq!(family_members_named(&name, "ITEM_NAME_EN_OLD"), ["name_en"]);
        assert_eq!(family_members_named(&name, "Name_FR"), ["name_fr"]);
        assert_eq!(family_members_named(&name, "title_fr"), ["name_fr"]);
        assert_eq!(
            family_members_named(&description, "title_fr"),
            ["description_fr"]
        );
        assert!(family_members_named(&name, "item_title_de__x").is_empty());
        assert!(family_members_named(&name, "ITEM_NAME_XX_OLD").is_empty());
        assert_eq!(
            family_members_named(&name, "item_name_en_de"),
            ["name_en", "name_de"]
        );
        assert_eq!(
            family_auto_member(&name, "ITEM_NAME_EN_OLD").as_deref(),
            Some("name_en")
        );
        assert_eq!(family_auto_member(&description, "ITEM_NAME_EN_OLD"), None);
        assert_eq!(family_auto_member(&name, "item_name_en_de"), None);
        assert_eq!(family_auto_member(&name, "title_fr"), None);
    }

    #[test]
    fn every_company_language_is_offered_the_named_member_first() {
        let names = |header: &str| -> Vec<String> {
            field_options(&products(), header, &["nl".into(), "es".into()])
                .into_iter()
                .map(|c| c.name)
                .collect()
        };
        assert_eq!(
            names("ITEM_NAME_SP_OLD"),
            [
                "code",
                "product_type",
                "name_nl",
                "name_es",
                "description_nl",
                "description_es",
                "cf_legacy_colour",
                "external_id",
                "external_source",
            ]
        );
        assert_eq!(
            names("ITEM_NAME_EN_OLD")[2..5],
            ["name_en", "name_nl", "name_es"]
        );
    }

    #[test]
    fn fields_whose_parts_occur_in_the_header_are_suggested_longest_first() {
        let e = products();
        assert_eq!(
            field_suggestions(&e, "ITEM_PRODUCT_TYPE_OLD"),
            ["product_type"]
        );
        assert_eq!(field_suggestions(&e, "ITEM_NAME_EN_OLD"), ["name_en"]);
        assert_eq!(
            field_suggestions(&e, "OLD_EXTERNAL_ID_CODE"),
            ["external_id", "code"]
        );
        assert_eq!(
            field_suggestions(&e, "ITEM_LEGACY_COLOUR"),
            ["cf_legacy_colour"]
        );
        assert!(field_suggestions(&e, "LEGACY_SINCE").is_empty());
    }

    #[test]
    fn the_key_comes_from_the_header_and_is_unique() {
        let none: Vec<String> = Vec::new();
        assert_eq!(propose_key("LEGACY_COLOUR", &none), "legacy_colour");
        assert_eq!(
            propose_key(" item title (de) __x ", &none),
            "item_title_de_x"
        );
        assert_eq!(propose_key("2nd Price", &none), "f_2nd_price");
        assert_eq!(propose_key("***", &none), "field");
        let taken = vec!["legacy_colour".to_string(), "legacy_colour_2".to_string()];
        assert_eq!(propose_key("LEGACY_COLOUR", &taken), "legacy_colour_3");
        let long = propose_key(&"a".repeat(80), &vec!["a".repeat(64)]);
        assert_eq!(long, format!("{}_2", "a".repeat(62)));
        assert!(key_ok(&long));
    }

    #[test]
    fn the_label_is_the_header_made_readable() {
        assert_eq!(propose_label("LEGACY_COLOUR"), "Legacy colour");
        assert_eq!(propose_label("item_title_de__x"), "Item title de x");
        assert_eq!(propose_label("Legacy.Colour-Old"), "Legacy Colour Old");
        assert_eq!(propose_label("Legacy_Colour__c"), "Legacy Colour");
        assert_eq!(propose_key("Account__PR", &[]), "account");
    }

    #[test]
    fn the_kind_comes_from_the_values() {
        let kind = |values: &[ColumnValue]| propose_kind(values, false);
        assert_eq!(
            kind(&[cv("Yes", 3), cv("no", 2)]).kind,
            CustomFieldKind::Boolean
        );
        assert_eq!(
            kind(&[cv("1", 1), cv("0", 1)]).kind,
            CustomFieldKind::Boolean
        );
        assert_eq!(
            kind(&[cv("12.5", 1), cv("3", 1), cv("-4,25", 1)]).kind,
            CustomFieldKind::Number
        );
        assert_eq!(
            kind(&[cv("2026-01-31", 1), cv("2025-12-01", 1)]),
            ProposedKind::of(CustomFieldKind::Date)
        );
        assert_eq!(
            kind(&[cv("31/01/2026", 1), cv("01/12/2025", 1)])
                .date_format
                .as_deref(),
            Some("DD/MM/YYYY")
        );
        let choice = kind(&[cv("red", 4), cv("blue", 2)]);
        assert_eq!(choice.kind, CustomFieldKind::Choice);
        assert_eq!(choice.options, ["red", "blue"]);
        assert_eq!(
            kind(&[cv("red", 1), cv("blue", 1)]).kind,
            CustomFieldKind::Text
        );
        let many: Vec<ColumnValue> = (0..21).map(|i| cv(&format!("v{i}"), 2)).collect();
        assert_eq!(kind(&many).kind, CustomFieldKind::Text);
        assert_eq!(
            propose_kind(&[cv("red", 4)], true).kind,
            CustomFieldKind::Text
        );
        assert_eq!(kind(&[]).kind, CustomFieldKind::Text);
        // A value of several lines would be split into options: text instead.
        assert_eq!(
            kind(&[cv("red\nblue", 3), cv("green", 2)]).kind,
            CustomFieldKind::Text
        );
        assert!(!number("1.2.3") && !number("1,000.5") && !number("") && !number("."));
    }

    #[test]
    fn every_text_key_of_the_column_helpers_is_in_the_source_catalogue() {
        let code = [
            include_str!("import_columns.rs"),
            include_str!("import_new_fields.rs"),
            include_str!("imports.rs"),
        ]
        .concat();
        let mut checked = 0;
        for group in ["new_field", "columns"] {
            // Written in two parts, so that this test does not find its own needle.
            let prefix = format!("imports.{group}.");
            for part in code.split(&format!("\"{prefix}")).skip(1) {
                let Some(rest) = part.split('"').next() else {
                    continue;
                };
                if rest.is_empty() || rest.contains(' ') {
                    continue;
                }
                let key = format!("{prefix}{rest}");
                assert!(
                    crate::i18n::SOURCE.iter().any(|(k, _)| *k == key),
                    "{key} is missing in the i18n SOURCE"
                );
                checked += 1;
            }
        }
        assert!(checked > 20, "{checked}");
    }

    #[test]
    fn a_taken_key_of_the_same_kind_is_the_definition_already_made() {
        let input = new_field_input(
            CustomFieldEntity::Product,
            "legacy_colour",
            "Legacy colour",
            "en",
            CustomFieldKind::Text,
            &[],
        );
        let def = |key: &str, kind: CustomFieldKind| CustomFieldDefinition {
            id: uuid::Uuid::nil(),
            entity: CustomFieldEntity::Product,
            key: key.to_string(),
            labels: Default::default(),
            kind,
            options: Vec::new(),
            sort_order: 0,
            active: true,
        };
        let list = [
            def("other", CustomFieldKind::Text),
            def("legacy_colour", CustomFieldKind::Text),
        ];
        assert_eq!(
            existing_definition(&list, &input).map(|d| d.key),
            Some("legacy_colour".to_string())
        );
        // Another kind: the conflict stands.
        assert!(
            existing_definition(&[def("legacy_colour", CustomFieldKind::Number)], &input).is_none()
        );
        assert!(existing_definition(&list[..1], &input).is_none());
        let inactive = CustomFieldDefinition {
            active: false,
            ..def("legacy_colour", CustomFieldKind::Text)
        };
        assert!(existing_definition(&[inactive], &input).is_none());
    }

    #[test]
    fn the_body_and_its_checks() {
        let body = new_field_input(
            CustomFieldEntity::Product,
            "legacy_colour",
            " Legacy colour ",
            "en",
            CustomFieldKind::Choice,
            &options_from_text("red\n\n blue \nred"),
        );
        assert_eq!(
            body.labels.get("en").map(String::as_str),
            Some("Legacy colour")
        );
        assert_eq!(
            body.options
                .iter()
                .map(|o| o.value.as_str())
                .collect::<Vec<_>>(),
            ["red", "blue"]
        );
        assert!(body.active);
        let taken = vec!["legacy_colour".to_string()];
        assert_eq!(
            new_field_issue("legacy_colour", "x", CustomFieldKind::Text, &[], &taken),
            Some(NewFieldIssue::KeyTaken)
        );
        assert_eq!(
            new_field_issue("Bad", "x", CustomFieldKind::Text, &[], &[]),
            Some(NewFieldIssue::Key)
        );
        assert_eq!(
            new_field_issue("ok", " ", CustomFieldKind::Text, &[], &[]),
            Some(NewFieldIssue::Label)
        );
        assert_eq!(
            new_field_issue("ok", "x", CustomFieldKind::Choice, &[], &[]),
            Some(NewFieldIssue::Options)
        );
        assert_eq!(
            new_field_issue("ok", "x", CustomFieldKind::Text, &[], &[]),
            None
        );
    }
}
