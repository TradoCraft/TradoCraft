//! Value transforms of a mapped file column (ADR 0119): translating codes, reading dates written
//! in another format, and looking up the id another system gave to a record.
//!
//! ```text
//! raw cell --translate | date_format--> cell --(lookup, needs the database)--> cell --typed parsing
//! ```
//!
//! Everything here is pure; [`bind_with_transforms`](super::bind_with_transforms) applies it to
//! the cells while binding. Lookups are only recorded there and resolved by the caller in bulk.

use std::collections::{HashMap, HashSet};

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::import::CellValue;

/// Most entries of one translation.
pub const MAX_TRANSLATE_ENTRIES: usize = 500;
/// Longest `from` of an entry, in characters.
pub const MAX_TRANSLATE_FROM: usize = 200;
/// Longest `to` of an entry, in characters.
pub const MAX_TRANSLATE_TO: usize = 1000;
/// Longest date pattern, in characters.
pub const MAX_DATE_FORMAT: usize = 40;
/// Longest name of the entity or source of a lookup, in characters.
pub const MAX_LOOKUP_NAME: usize = 64;
/// The pattern token that allows (and drops) a time of day after the date.
pub const TIME_TOKEN: &str = "[time]";

/// What happens to a non-empty cell that no entry of a translation matches.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum Otherwise {
    /// The cell stays as it is.
    #[default]
    Keep,
    /// The cell becomes empty.
    Empty,
    /// The row gets an error naming the column and the value.
    Error,
}

/// One entry of a translation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct TranslateEntry {
    /// The cell to match, compared trimmed and without regard to case; empty matches an empty
    /// cell.
    pub from: String,
    /// What the cell becomes, exactly as written (empty makes the cell empty).
    pub to: String,
}

/// Replaces the value of a cell by another one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct Translate {
    pub values: Vec<TranslateEntry>,
    /// What happens to a non-empty cell that matches no entry; `keep` when absent.
    #[serde(default)]
    pub otherwise: Otherwise,
}

/// The cell holds the id another system gave to a record; it becomes that record's key.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct Lookup {
    /// The import entity of the record, e.g. `customers`; it must keep external references.
    pub entity: String,
    /// The label of the other system the ids belong to (`external_source` of the references).
    pub source: String,
}

/// What a mapped column does to its cells.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Transform {
    Translate(Translate),
    /// A date pattern (see [`DatePattern`]).
    Date(String),
    Lookup(Lookup),
}

/// A transform of the mapped file column `column` (compared trimmed and case-insensitively).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ColumnTransform {
    pub column: String,
    pub transform: Transform,
}

/// Checks a translation and returns it with every `from` trimmed: 1 to [`MAX_TRANSLATE_ENTRIES`]
/// entries, bounded lengths, and no `from` twice (trimmed, case-insensitive).
pub fn clean_translate(t: &Translate) -> Result<Translate, String> {
    if t.values.is_empty() {
        return Err("a translation needs at least one entry".into());
    }
    if t.values.len() > MAX_TRANSLATE_ENTRIES {
        return Err(format!(
            "a translation has at most {MAX_TRANSLATE_ENTRIES} entries"
        ));
    }
    let mut seen = HashSet::new();
    let mut values = Vec::with_capacity(t.values.len());
    for e in &t.values {
        let from = e.from.trim();
        if from.chars().count() > MAX_TRANSLATE_FROM {
            return Err(format!(
                "a value to translate is longer than {MAX_TRANSLATE_FROM} characters"
            ));
        }
        if e.to.chars().count() > MAX_TRANSLATE_TO {
            return Err(format!(
                "a translated value is longer than {MAX_TRANSLATE_TO} characters"
            ));
        }
        if !seen.insert(unicase::UniCase::new(from).to_folded_case()) {
            return Err(format!("the value {from:?} is translated twice"));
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

/// Checks a lookup and returns it trimmed: neither name blank or longer than
/// [`MAX_LOOKUP_NAME`] characters. Whether the entity exists and keeps external references is for
/// the caller, who knows the entities.
pub fn clean_lookup(l: &Lookup) -> Result<Lookup, String> {
    let (entity, source) = (l.entity.trim(), l.source.trim());
    if entity.is_empty() || source.is_empty() {
        return Err("a lookup needs an entity and a source".into());
    }
    if entity.chars().count() > MAX_LOOKUP_NAME || source.chars().count() > MAX_LOOKUP_NAME {
        return Err(format!(
            "the entity and source of a lookup are at most {MAX_LOOKUP_NAME} characters"
        ));
    }
    Ok(Lookup {
        entity: entity.to_string(),
        source: source.to_string(),
    })
}

/// Checks a date pattern and returns it trimmed (see [`DatePattern::parse`]).
pub fn clean_date_format(pattern: &str) -> Result<String, String> {
    let pattern = pattern.trim();
    DatePattern::parse(pattern)?;
    Ok(pattern.to_string())
}

/// What a transform did to one cell.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Applied {
    /// The cell stays as it is.
    Keep,
    /// The cell becomes this text (the empty text: an empty cell).
    Set(String),
    /// The row gets this error on the column.
    Error(String),
}

/// A translation ready to apply.
#[derive(Debug, Clone)]
pub struct CompiledTranslate {
    map: HashMap<String, String>,
    otherwise: Otherwise,
}

impl CompiledTranslate {
    /// Compiles a translation after checking it ([`clean_translate`]).
    pub fn new(t: &Translate) -> Result<Self, String> {
        let t = clean_translate(t)?;
        Ok(CompiledTranslate {
            map: t
                .values
                .into_iter()
                .map(|e| (unicase::UniCase::new(e.from).to_folded_case(), e.to))
                .collect(),
            otherwise: t.otherwise,
        })
    }

    /// Translates the text of a cell (None for an empty cell). The text is compared trimmed and
    /// without regard to case. An empty cell is replaced only by an entry with an empty `from`;
    /// `otherwise` applies to non-empty cells only.
    pub fn apply(&self, cell: Option<&str>) -> Applied {
        let text = cell.map(str::trim).unwrap_or("");
        match self.map.get(&unicase::UniCase::new(text).to_folded_case()) {
            Some(to) => Applied::Set(to.clone()),
            None if text.is_empty() => Applied::Keep,
            None => match self.otherwise {
                Otherwise::Keep => Applied::Keep,
                Otherwise::Empty => Applied::Set(String::new()),
                Otherwise::Error => {
                    Applied::Error(format!("the value {text:?} has no translation"))
                }
            },
        }
    }
}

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
/// Grammar: a sequence of tokens and literal characters.
/// * Year, exactly once: `YYYY` (4 digits) or `YY` (2 digits: 00-69 is 2000-2069, 70-99 is
///   1970-1999).
/// * Month, exactly once: `MM` (2 digits) or `M` (1 or 2 digits).
/// * Day, exactly once: `DD` (2 digits) or `D` (1 or 2 digits).
/// * A literal is any other character that is not an ASCII letter, a digit, `[` or `]`
///   (`-`, `/`, `.`, space, ...); it must appear in the text as written.
/// * `[time]`, at the end only: the text may continue with a space or `T` and a time of day
///   `HH:MM`, `HH:MM:SS` or `HH:MM:SS.fraction`; it is checked and dropped.
///
/// A variable-width token (`M`, `D`) must not touch another numeric token (`DMYYYY` is refused;
/// `DD/M/YYYY` and `YYYYMMDD` are fine). The text is read trimmed and must match the pattern
/// entirely; the day must exist in the month (31/02 is an error, leap years count).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DatePattern {
    parts: Vec<Part>,
    time: bool,
}

impl DatePattern {
    /// Parses a pattern; the message says what is wrong with it.
    pub fn parse(pattern: &str) -> Result<Self, String> {
        if pattern.is_empty() {
            return Err("a date pattern must not be empty".into());
        }
        if pattern.chars().count() > MAX_DATE_FORMAT {
            return Err(format!(
                "a date pattern is at most {MAX_DATE_FORMAT} characters"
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
                        "unknown token {c:?} in the date pattern; use YYYY, YY, MM, M, DD, D, \
                         separators and optionally {TIME_TOKEN} at the end"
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
                    "a date pattern needs the {name} exactly once, found {n}"
                ));
            }
        }
        for w in parts.windows(2) {
            if w[0].numeric() && w[1].numeric() && !(w[0].fixed_width() && w[1].fixed_width()) {
                return Err("M and D must be separated from the next number by a separator".into());
            }
        }
        Ok(DatePattern { parts, time })
    }

    /// Reads `text` (trimmed) with the pattern.
    pub fn read(&self, text: &str) -> Result<NaiveDate, String> {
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
        NaiveDate::from_ymd_opt(year, month, day).ok_or_else(|| {
            format!(
                "{:?} is not a date: day {day} of month {month} of {year} does not exist",
                text.trim()
            )
        })
    }

    /// The text of a cell as ISO `YYYY-MM-DD`.
    pub fn apply(&self, text: &str) -> Applied {
        match self.read(text) {
            Ok(d) => Applied::Set(d.format("%Y-%m-%d").to_string()),
            Err(m) => Applied::Error(m),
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

/// A transform ready to apply to the cells of a column, other than a lookup.
#[derive(Debug, Clone)]
pub enum Compiled {
    Translate(CompiledTranslate),
    Date(DatePattern),
}

impl Compiled {
    /// What happens to `cell`. A date cell of a spreadsheet is a date already and is left alone.
    pub fn apply(&self, cell: &CellValue) -> Applied {
        let text = cell.render();
        match self {
            Compiled::Translate(t) => t.apply(text.as_deref()),
            Compiled::Date(p) => match cell {
                CellValue::Date(_) | CellValue::DateTime(_) => Applied::Keep,
                _ => match text.as_deref().map(str::trim).filter(|t| !t.is_empty()) {
                    None => Applied::Keep,
                    Some(t) => p.apply(t),
                },
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tr(pairs: &[(&str, &str)], otherwise: Otherwise) -> Translate {
        Translate {
            values: pairs
                .iter()
                .map(|(f, t)| TranslateEntry {
                    from: f.to_string(),
                    to: t.to_string(),
                })
                .collect(),
            otherwise,
        }
    }

    fn date(pattern: &str, text: &str) -> Result<String, String> {
        match DatePattern::parse(pattern)?.apply(text) {
            Applied::Set(s) => Ok(s),
            Applied::Error(e) => Err(e),
            Applied::Keep => unreachable!(),
        }
    }

    #[test]
    fn a_translation_matches_trimmed_and_without_case_and_gives_the_exact_text() {
        let t =
            CompiledTranslate::new(&tr(&[(" Net30 ", "30"), ("NET60", " 60")], Otherwise::Keep))
                .unwrap();
        assert_eq!(t.apply(Some("net30")), Applied::Set("30".into()));
        assert_eq!(t.apply(Some("  NET30  ")), Applied::Set("30".into()));
        assert_eq!(t.apply(Some("net60")), Applied::Set(" 60".into()));
        assert_eq!(t.apply(Some("net90")), Applied::Keep);
        assert_eq!(t.apply(None), Applied::Keep);
    }

    #[test]
    fn otherwise_decides_about_a_non_matching_non_empty_cell() {
        let entries = [("a", "1")];
        let empty = CompiledTranslate::new(&tr(&entries, Otherwise::Empty)).unwrap();
        assert_eq!(empty.apply(Some("b")), Applied::Set(String::new()));
        let error = CompiledTranslate::new(&tr(&entries, Otherwise::Error)).unwrap();
        match error.apply(Some(" b ")) {
            Applied::Error(m) => assert!(m.contains("\"b\"")),
            other => panic!("{other:?}"),
        }
        // An empty cell is never an error nor cleared: it only matches an empty `from`.
        assert_eq!(error.apply(None), Applied::Keep);
        assert_eq!(error.apply(Some("   ")), Applied::Keep);
        assert_eq!(empty.apply(Some("")), Applied::Keep);
    }

    #[test]
    fn an_empty_from_gives_a_blank_cell_a_default() {
        let t = CompiledTranslate::new(&tr(&[("", "30"), ("x", "5")], Otherwise::Error)).unwrap();
        assert_eq!(t.apply(None), Applied::Set("30".into()));
        assert_eq!(t.apply(Some("  ")), Applied::Set("30".into()));
        assert_eq!(t.apply(Some("x")), Applied::Set("5".into()));
    }

    #[test]
    fn a_translation_is_bounded_and_has_no_duplicates() {
        assert!(clean_translate(&tr(&[], Otherwise::Keep)).is_err());
        let dup = clean_translate(&tr(&[("A", "1"), (" a ", "2")], Otherwise::Keep));
        assert!(dup.unwrap_err().contains("twice"));
        let two_empty = clean_translate(&tr(&[("", "1"), ("  ", "2")], Otherwise::Keep));
        assert!(two_empty.is_err());
        let many: Vec<(String, String)> = (0..=MAX_TRANSLATE_ENTRIES)
            .map(|i| (i.to_string(), "x".into()))
            .collect();
        let many: Vec<(&str, &str)> = many.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
        assert!(clean_translate(&tr(&many, Otherwise::Keep)).is_err());
        assert!(clean_translate(&tr(&many[..MAX_TRANSLATE_ENTRIES], Otherwise::Keep)).is_ok());
        let long = "x".repeat(MAX_TRANSLATE_FROM + 1);
        assert!(clean_translate(&tr(&[(&long, "1")], Otherwise::Keep)).is_err());
        let long = "x".repeat(MAX_TRANSLATE_TO + 1);
        assert!(clean_translate(&tr(&[("a", &long)], Otherwise::Keep)).is_err());
        let ok = clean_translate(&tr(&[(" a ", "")], Otherwise::Keep)).unwrap();
        assert_eq!(ok.values[0].from, "a");
        assert_eq!(ok.values[0].to, "");
    }

    #[test]
    fn dates_are_rewritten_as_iso() {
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
    fn translation_keys_use_unicode_case_folding() {
        let t = CompiledTranslate::new(&tr(&[("σ", "yes")], Otherwise::Error)).unwrap();
        assert_eq!(t.apply(Some("ς")), Applied::Set("yes".into()));
        assert!(clean_translate(&tr(&[("σ", "yes"), ("ς", "no")], Otherwise::Keep)).is_err());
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
        assert!(date("DD/MM/YYYY", "31/13/2026").is_err());
        assert!(date("DD/MM/YYYY", "00/01/2026").is_err());
        assert!(date("DD/MM/YYYY", "1/1/2026").is_err());
        assert!(date("DD/MM/YYYY", "31-12-2026").is_err());
        assert!(date("DD/MM/YYYY", "31/12/26").is_err());
        assert!(date("DD/MM/YYYY", "31/12/2026 10:30").is_err());
        assert!(date("DD/MM/YYYY", "31/12/20261").is_err());
        assert!(date("DD/MM/YYYY", "").is_err());
        assert!(date("D/M/YYYY", "111/1/2026").is_err());
    }

    #[test]
    fn a_time_part_is_dropped_only_when_the_pattern_says_so() {
        let p = "DD/MM/YYYY[time]";
        assert_eq!(date(p, "31/12/2026").unwrap(), "2026-12-31");
        assert_eq!(date(p, "31/12/2026 10:30").unwrap(), "2026-12-31");
        assert_eq!(date(p, "31/12/2026 23:59:59").unwrap(), "2026-12-31");
        assert_eq!(date(p, "31/12/2026T10:30:05.250").unwrap(), "2026-12-31");
        assert!(date(p, "31/12/2026 24:00").is_err());
        assert!(date(p, "31/12/2026 10:60").is_err());
        assert!(date(p, "31/12/2026 10").is_err());
        assert!(date(p, "31/12/2026 10:30.5").is_err());
        assert!(date(p, "31/12/2026 10:30 PM").is_err());
        assert!(date(p, "31/12/2026x").is_err());
    }

    #[test]
    fn patterns_are_checked() {
        for bad in [
            "",
            "DD/MM",
            "DD/MM/YYYY/DD",
            "DD/MM/YYYYYY",
            "YYYY-MM-DD HH:mm",
            "dd/mm/yyyy",
            "DMYYYY",
            "D/MYY",
            "[time]",
            "DD/MM/YYYY[time] ",
            "[time]DD/MM/YYYY",
            "DD[/MM/YYYY",
            &"-".repeat(MAX_DATE_FORMAT + 1),
        ] {
            assert!(DatePattern::parse(bad).is_err(), "{bad:?}");
        }
        assert!(DatePattern::parse("YYYYMMDD").is_ok());
        assert!(DatePattern::parse("D MMM").is_err());
        assert_eq!(clean_date_format(" DD/MM/YYYY ").unwrap(), "DD/MM/YYYY");
    }

    #[test]
    fn a_lookup_is_trimmed_and_bounded() {
        let l = clean_lookup(&Lookup {
            entity: " customers ".into(),
            source: " legacy ".into(),
        })
        .unwrap();
        assert_eq!(
            (l.entity.as_str(), l.source.as_str()),
            ("customers", "legacy")
        );
        for (e, s) in [("", "x"), ("customers", "  ")] {
            assert!(clean_lookup(&Lookup {
                entity: e.into(),
                source: s.into()
            })
            .is_err());
        }
        assert!(clean_lookup(&Lookup {
            entity: "customers".into(),
            source: "s".repeat(MAX_LOOKUP_NAME + 1)
        })
        .is_err());
    }

    #[test]
    fn spreadsheet_dates_pass_and_other_cells_are_read_as_text() {
        let c = Compiled::Date(DatePattern::parse("DD/MM/YYYY").unwrap());
        let d = NaiveDate::from_ymd_opt(2026, 12, 31).unwrap();
        assert_eq!(c.apply(&CellValue::Date(d)), Applied::Keep);
        assert_eq!(c.apply(&CellValue::Empty), Applied::Keep);
        assert_eq!(c.apply(&CellValue::text("  ")), Applied::Keep);
        assert_eq!(
            c.apply(&CellValue::text("31/12/2026")),
            Applied::Set("2026-12-31".into())
        );
        assert!(matches!(c.apply(&CellValue::int(5)), Applied::Error(_)));
        let compact = Compiled::Date(DatePattern::parse("YYYYMMDD").unwrap());
        assert_eq!(
            compact.apply(&CellValue::int(20261231)),
            Applied::Set("2026-12-31".into())
        );
    }

    #[test]
    fn wire_shapes() {
        let t: Translate = serde_json::from_value(serde_json::json!({
            "values": [{"from": "a", "to": "b"}]
        }))
        .unwrap();
        assert_eq!(t.otherwise, Otherwise::Keep);
        assert!(serde_json::from_value::<Translate>(serde_json::json!({
            "values": [], "otherwise": "explode"
        }))
        .is_err());
        assert!(serde_json::from_value::<Lookup>(serde_json::json!({
            "entity": "customers", "source": "s", "extra": 1
        }))
        .is_err());
    }
}
