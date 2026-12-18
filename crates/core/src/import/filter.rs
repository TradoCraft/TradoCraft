//! Rows left out of an import before it is checked (ADR 0102): conditions on file columns that skip
//! a row, and the rule for rows that share a key.
//!
//! ```text
//! RawTable --skip_filtered--> RawTable (fewer rows) --bind--> Table --keep_one_per_key--> Table
//! ```

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::csv_io::{format_error, RowError};
use crate::import::{composite_key, CellValue, RawTable, Table, EXTERNAL_ID, EXTERNAL_SOURCE};

/// Most conditions one import takes.
pub const MAX_FILTERS: usize = 50;
/// Longest file column name of a condition, in characters.
pub const MAX_FILTER_COLUMN: usize = 200;
/// Longest value of a condition, in characters.
pub const MAX_FILTER_VALUE: usize = 1000;

/// How a condition compares the cell of its column.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum FilterOp {
    /// The cell is the value.
    Equals,
    /// The cell is not the value (an empty cell is not the value either).
    NotEquals,
    /// The cell is absent or blank.
    Empty,
    /// The cell holds something other than spaces.
    NotEmpty,
}

impl FilterOp {
    /// Whether the condition compares with a value.
    pub fn takes_value(self) -> bool {
        matches!(self, FilterOp::Equals | FilterOp::NotEquals)
    }
}

/// A condition on a file column: a row for which it holds is skipped. Cells are compared as text,
/// trimmed and case-insensitively; when both sides read as a boolean (`true`/`1`/`yes`,
/// `false`/`0`/`no`) they are compared as booleans.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct RowFilter {
    /// The column as the file names it (compared trimmed and case-insensitively).
    pub column: String,
    pub op: FilterOp,
    /// The value to compare with: required for `equals` and `not_equals`, absent otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
}

/// What an import does with rows that have the same key.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum OnDuplicate {
    /// Every repeated key is an error of its row (nothing is written).
    #[default]
    Error,
    /// The first row with the key is used; the later ones are skipped.
    First,
    /// The last row with the key is used; the earlier ones are skipped.
    Last,
}

impl OnDuplicate {
    pub fn as_str(self) -> &'static str {
        match self {
            OnDuplicate::Error => "error",
            OnDuplicate::First => "first",
            OnDuplicate::Last => "last",
        }
    }
}

impl TryFrom<String> for OnDuplicate {
    type Error = String;

    fn try_from(s: String) -> Result<Self, String> {
        match s.as_str() {
            "error" => Ok(OnDuplicate::Error),
            "first" => Ok(OnDuplicate::First),
            "last" => Ok(OnDuplicate::Last),
            other => Err(format!("unknown duplicate rule {other:?}")),
        }
    }
}

/// `true`/`1`/`yes` and `false`/`0`/`no`, any case; None for anything else.
fn as_bool(text: &str) -> Option<bool> {
    match text.to_lowercase().as_str() {
        "true" | "1" | "yes" => Some(true),
        "false" | "0" | "no" => Some(false),
        _ => None,
    }
}

/// Whether the trimmed `cell` text is the trimmed `value`: as booleans when both read as one,
/// otherwise as text without regard to case.
fn same(cell: &str, value: &str) -> bool {
    let (cell, value) = (cell.trim(), value.trim());
    match (as_bool(cell), as_bool(value)) {
        (Some(a), Some(b)) => a == b,
        _ => cell.to_lowercase() == value.to_lowercase(),
    }
}

impl RowFilter {
    /// Whether the condition holds for `cell` (None: the row has no cell in the column).
    pub fn matches(&self, cell: Option<&CellValue>) -> bool {
        let text = cell
            .and_then(CellValue::render)
            .map(|t| t.trim().to_string())
            .filter(|t| !t.is_empty());
        let value = self.value.as_deref().unwrap_or("");
        match self.op {
            FilterOp::Empty => text.is_none(),
            FilterOp::NotEmpty => text.is_some(),
            FilterOp::Equals => text.is_some_and(|t| same(&t, value)),
            FilterOp::NotEquals => !text.is_some_and(|t| same(&t, value)),
        }
    }
}

/// Checks conditions and returns them with the column names trimmed: at most [`MAX_FILTERS`], a
/// column that is not blank or overlong, a value (not blank, not overlong) exactly for the
/// operations that compare with one.
pub fn clean_filters(filters: &[RowFilter]) -> Result<Vec<RowFilter>, String> {
    if filters.len() > MAX_FILTERS {
        return Err(format!("at most {MAX_FILTERS} conditions to skip rows"));
    }
    filters
        .iter()
        .map(|f| {
            let column = f.column.trim();
            if column.is_empty() {
                return Err("a condition needs a file column".to_string());
            }
            if column.chars().count() > MAX_FILTER_COLUMN {
                return Err(format!(
                    "the file column of a condition is longer than {MAX_FILTER_COLUMN} characters"
                ));
            }
            let value = match (f.op.takes_value(), &f.value) {
                (true, Some(v)) if !v.trim().is_empty() => {
                    if v.chars().count() > MAX_FILTER_VALUE {
                        return Err(format!(
                            "the value of the condition on '{column}' is longer than {MAX_FILTER_VALUE} characters"
                        ));
                    }
                    Some(v.clone())
                }
                (true, _) => {
                    return Err(format!(
                        "the condition on '{column}' needs a value to compare with"
                    ))
                }
                (false, None) => None,
                (false, Some(_)) => {
                    return Err(format!(
                        "the condition on '{column}' checks for an empty cell and takes no value"
                    ))
                }
            };
            Ok(RowFilter {
                column: column.to_string(),
                op: f.op,
                value,
            })
        })
        .collect()
}

/// Leaves out of `raw` every row for which any of `filters` holds and returns how many were left
/// out. A condition on a column the header does not have is an error of the header.
pub fn skip_filtered(raw: &mut RawTable, filters: &[RowFilter]) -> Result<usize, Vec<RowError>> {
    if filters.is_empty() {
        return Ok(0);
    }
    let header: Vec<String> = raw.header.iter().map(|h| h.trim().to_lowercase()).collect();
    let mut errors = Vec::new();
    let mut at = Vec::with_capacity(filters.len());
    for f in filters {
        let wanted = f.column.trim().to_lowercase();
        match header.iter().position(|h| *h == wanted) {
            Some(i) => at.push((i, f)),
            None => errors.push(RowError {
                column: Some(f.column.trim().to_string()),
                ..format_error(
                    raw.header_row,
                    format!(
                        "the file has no column {:?} to skip rows by",
                        f.column.trim()
                    ),
                )
            }),
        }
    }
    if !errors.is_empty() {
        return Err(errors);
    }
    let before = raw.rows.len();
    raw.rows
        .retain(|r| !at.iter().any(|(i, f)| f.matches(r.cells.get(*i))));
    Ok(before - raw.rows.len())
}

/// Applies `rule` to rows of `table` with the same key (the trimmed values of `key_columns`, as
/// the import compares them) and returns how many rows were left out: with `first` or `last` only
/// that row of each key stays. `error` leaves the rows for the import to report. Rows without a
/// complete key are kept; the import reports them.
pub fn keep_one_per_key(table: &mut Table, key_columns: &[&str], rule: OnDuplicate) -> usize {
    keep_one_per_normalized_key(table, key_columns, rule, std::convert::identity)
}

/// Applies the duplicate rule with the same key normalization as the importer.
pub fn keep_one_per_normalized_key(
    table: &mut Table,
    key_columns: &[&str],
    rule: OnDuplicate,
    normalize: impl Fn(String) -> String,
) -> usize {
    if rule == OnDuplicate::Error || key_columns.is_empty() {
        return 0;
    }
    let keys: Vec<Option<String>> = table
        .rows
        .iter()
        .map(|row| {
            let parts: Option<Vec<&str>> = key_columns.iter().map(|c| row.get_trimmed(c)).collect();
            parts.map(|p| normalize(composite_key(&p)))
        })
        .collect();
    // The position of the row that stays for each key.
    let mut chosen: HashMap<&str, usize> = HashMap::new();
    for (n, key) in keys.iter().enumerate() {
        let Some(key) = key else { continue };
        match rule {
            OnDuplicate::First => {
                chosen.entry(key.as_str()).or_insert(n);
            }
            _ => {
                chosen.insert(key.as_str(), n);
            }
        }
    }
    let keep: Vec<bool> = keys
        .iter()
        .enumerate()
        .map(|(n, key)| key.as_deref().is_none_or(|k| chosen.get(k) == Some(&n)))
        .collect();
    let before = table.rows.len();
    let mut n = 0;
    table.rows.retain(|_| {
        n += 1;
        keep[n - 1]
    });
    before - table.rows.len()
}

/// The duplicate rule for rows that have no key value but an external id (ADR 0121): such a row
/// is the record its external reference names, so two rows are the same record when they have
/// the same source and id. Applies `rule` to them like [`keep_one_per_key`] and returns how many
/// rows were left out. Rows with a key value are left alone (see
/// [`keep_one_per_normalized_key`]); two rows without a key and without an external id are
/// different records and are kept (the import reports them).
pub fn keep_one_keyless_per_reference(
    table: &mut Table,
    key_columns: &[&str],
    rule: OnDuplicate,
) -> usize {
    if rule == OnDuplicate::Error {
        return 0;
    }
    let refs: Vec<Option<(&str, &str)>> = table
        .rows
        .iter()
        .map(|row| {
            let keyless = key_columns.iter().all(|c| row.get_trimmed(c).is_none());
            let id = row.get_trimmed(EXTERNAL_ID)?;
            keyless.then(|| (row.get_trimmed(EXTERNAL_SOURCE).unwrap_or_default(), id))
        })
        .collect();
    let mut chosen: HashMap<(&str, &str), usize> = HashMap::new();
    for (n, key) in refs.iter().enumerate() {
        let Some(key) = key else { continue };
        match rule {
            OnDuplicate::First => {
                chosen.entry(*key).or_insert(n);
            }
            _ => {
                chosen.insert(*key, n);
            }
        }
    }
    let keep: Vec<bool> = refs
        .iter()
        .enumerate()
        .map(|(n, key)| key.is_none_or(|k| chosen.get(&k) == Some(&n)))
        .collect();
    let before = table.rows.len();
    let mut n = 0;
    table.rows.retain(|_| {
        n += 1;
        keep[n - 1]
    });
    before - table.rows.len()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::import::{bind, RawRow};

    fn filter(column: &str, op: FilterOp, value: Option<&str>) -> RowFilter {
        RowFilter {
            column: column.into(),
            op,
            value: value.map(str::to_string),
        }
    }

    fn text(s: &str) -> CellValue {
        CellValue::text(s)
    }

    #[test]
    fn equals_is_trimmed_and_ignores_case() {
        let f = filter("status", FilterOp::Equals, Some(" Archived "));
        assert!(f.matches(Some(&text("archived"))));
        assert!(f.matches(Some(&text("  ARCHIVED"))));
        assert!(!f.matches(Some(&text("active"))));
        assert!(!f.matches(Some(&CellValue::Empty)));
        assert!(!f.matches(None));
        let n = filter("status", FilterOp::NotEquals, Some("archived"));
        assert!(!n.matches(Some(&text("Archived"))));
        assert!(n.matches(Some(&text("active"))));
        // An empty cell is not the value.
        assert!(n.matches(Some(&CellValue::Empty)));
        assert!(n.matches(None));
    }

    #[test]
    fn booleans_compare_as_booleans_when_both_sides_are() {
        let yes = filter("archived", FilterOp::Equals, Some("true"));
        assert!(yes.matches(Some(&CellValue::Bool(true))));
        assert!(yes.matches(Some(&text("1"))));
        assert!(yes.matches(Some(&text("Yes"))));
        assert!(yes.matches(Some(&CellValue::int(1))));
        assert!(!yes.matches(Some(&CellValue::Bool(false))));
        assert!(!yes.matches(Some(&text("0"))));
        let no = filter("archived", FilterOp::Equals, Some("No"));
        assert!(no.matches(Some(&text("false"))));
        assert!(no.matches(Some(&CellValue::int(0))));
        // Not a boolean on both sides: plain text.
        assert!(!yes.matches(Some(&text("y"))));
        assert!(!yes.matches(Some(&text("waar"))));
        let one = filter("count", FilterOp::Equals, Some("1"));
        assert!(!one.matches(Some(&text("10"))));
    }

    #[test]
    fn numbers_and_dates_compare_as_their_text() {
        let f = filter("price", FilterOp::Equals, Some("7.5"));
        assert!(f.matches(Some(&CellValue::Number("7.50".parse().unwrap()))));
        let d = filter("since", FilterOp::Equals, Some("2027-01-01"));
        assert!(d.matches(Some(&CellValue::Date(
            chrono::NaiveDate::from_ymd_opt(2027, 1, 1).unwrap()
        ))));
    }

    #[test]
    fn empty_means_absent_or_blank() {
        let e = filter("note", FilterOp::Empty, None);
        assert!(e.matches(None));
        assert!(e.matches(Some(&CellValue::Empty)));
        assert!(e.matches(Some(&text("   "))));
        assert!(!e.matches(Some(&text("x"))));
        assert!(!e.matches(Some(&CellValue::Bool(false))));
        let ne = filter("note", FilterOp::NotEmpty, None);
        assert!(ne.matches(Some(&text("x"))));
        assert!(!ne.matches(Some(&text(" "))));
        assert!(!ne.matches(None));
    }

    #[test]
    fn conditions_are_checked() {
        let ok = clean_filters(&[
            filter(" Status ", FilterOp::Equals, Some("archived")),
            filter("note", FilterOp::Empty, None),
        ])
        .unwrap();
        assert_eq!(ok[0].column, "Status");
        assert!(clean_filters(&[filter("  ", FilterOp::Empty, None)])
            .unwrap_err()
            .contains("file column"));
        assert!(clean_filters(&[filter("a", FilterOp::Equals, None)])
            .unwrap_err()
            .contains("needs a value"));
        assert!(
            clean_filters(&[filter("a", FilterOp::NotEquals, Some(" "))])
                .unwrap_err()
                .contains("needs a value")
        );
        assert!(clean_filters(&[filter("a", FilterOp::Empty, Some("x"))])
            .unwrap_err()
            .contains("takes no value"));
        let long = "x".repeat(MAX_FILTER_VALUE + 1);
        assert!(clean_filters(&[filter("a", FilterOp::Equals, Some(&long))])
            .unwrap_err()
            .contains("longer"));
        let many = vec![filter("a", FilterOp::Empty, None); MAX_FILTERS + 1];
        assert!(clean_filters(&many).is_err());
        assert!(clean_filters(&[]).unwrap().is_empty());
    }

    #[test]
    fn json_shape_is_snake_case() {
        let f: RowFilter =
            serde_json::from_value(serde_json::json!({"column": "status", "op": "not_empty"}))
                .unwrap();
        assert_eq!(f, filter("status", FilterOp::NotEmpty, None));
        assert_eq!(
            serde_json::to_value(filter("a", FilterOp::NotEquals, Some("x"))).unwrap(),
            serde_json::json!({"column": "a", "op": "not_equals", "value": "x"})
        );
        assert_eq!(
            serde_json::to_value(OnDuplicate::Last).unwrap(),
            serde_json::json!("last")
        );
        for rule in [OnDuplicate::Error, OnDuplicate::First, OnDuplicate::Last] {
            assert_eq!(OnDuplicate::try_from(rule.as_str().to_string()), Ok(rule));
        }
        assert!(OnDuplicate::try_from("x".to_string()).is_err());
    }

    fn raw(rows: &[&[&str]]) -> RawTable {
        RawTable {
            header_row: 1,
            header: vec!["Code".into(), " Status ".into(), "Name".into()],
            rows: rows
                .iter()
                .enumerate()
                .map(|(n, cells)| RawRow {
                    row: n + 2,
                    cells: cells.iter().map(|c| CellValue::text(*c)).collect(),
                })
                .collect(),
            ..Default::default()
        }
    }

    #[test]
    fn a_row_is_skipped_when_any_condition_holds() {
        let mut t = raw(&[
            &["A", "active", "One"],
            &["B", "Archived", "Two"],
            &["C", "active", ""],
            &["D", "", "Four"],
        ]);
        let skipped = skip_filtered(
            &mut t,
            &[
                filter("status", FilterOp::Equals, Some("archived")),
                filter("NAME", FilterOp::Empty, None),
            ],
        )
        .unwrap();
        assert_eq!(skipped, 2);
        let rows: Vec<usize> = t.rows.iter().map(|r| r.row).collect();
        assert_eq!(rows, [2, 5]);
        assert_eq!(skip_filtered(&mut t, &[]), Ok(0));
    }

    #[test]
    fn a_condition_on_an_unknown_column_is_a_header_error() {
        let mut t = raw(&[&["A", "active", "One"]]);
        let errors =
            skip_filtered(&mut t, &[filter(" Deleted ", FilterOp::NotEmpty, None)]).unwrap_err();
        assert_eq!(errors.len(), 1);
        assert_eq!(errors[0].row, 1);
        assert_eq!(errors[0].column.as_deref(), Some("Deleted"));
        assert!(errors[0].message.contains("\"Deleted\""));
        assert_eq!(t.rows.len(), 1);
    }

    fn bound(rows: &[&[&str]]) -> Table {
        bind(raw(rows), &["code", "status", "name"], &["code"], None).unwrap()
    }

    fn names(t: &Table) -> Vec<&str> {
        t.rows.iter().map(|r| r.get("name").unwrap()).collect()
    }

    #[test]
    fn the_first_or_last_row_of_a_key_is_kept() {
        let rows: &[&[&str]] = &[
            &["A", "x", "a1"],
            &["B", "x", "b1"],
            &[" A ", "x", "a2"],
            &["", "x", "none"],
            &["A", "x", "a3"],
        ];
        let mut t = bound(rows);
        assert_eq!(keep_one_per_key(&mut t, &["code"], OnDuplicate::Error), 0);
        assert_eq!(t.rows.len(), 5);
        assert_eq!(keep_one_per_key(&mut t, &["code"], OnDuplicate::First), 2);
        assert_eq!(names(&t), ["a1", "b1", "none"]);
        let mut t = bound(rows);
        assert_eq!(keep_one_per_key(&mut t, &["code"], OnDuplicate::Last), 2);
        assert_eq!(names(&t), ["b1", "none", "a3"]);
    }

    #[test]
    fn a_key_of_several_columns_is_compared_whole() {
        let rows: &[&[&str]] = &[&["A", "x", "1"], &["A", "y", "2"], &["A", "x", "3"]];
        let mut t = bound(rows);
        assert_eq!(
            keep_one_per_key(&mut t, &["code", "status"], OnDuplicate::Last),
            1
        );
        assert_eq!(names(&t), ["2", "3"]);
    }

    fn by_reference(rows: &[&[&str]]) -> Table {
        let mut table = raw(rows);
        table.header = ["code", "external_id", "external_source", "name"]
            .map(String::from)
            .to_vec();
        bind(
            table,
            &["code", "external_id", "external_source", "name"],
            &[],
            None,
        )
        .unwrap()
    }

    fn row_names(t: &Table) -> Vec<&str> {
        t.rows.iter().map(|r| r.get("name").unwrap()).collect()
    }

    #[test]
    fn rows_without_a_key_are_deduplicated_on_their_reference() {
        let rows: &[&[&str]] = &[
            &["", "7", "legacy", "a"],
            &["", "7", "legacy", "b"],
            &["", "7", "other", "c"],
            &["", "8", "legacy", "d"],
            // Two rows with neither a key nor a reference are two records.
            &["", "", "legacy", "e"],
            &["", "", "legacy", "f"],
            // A row with a key is the business of the key rule.
            &["K1", "7", "legacy", "g"],
        ];
        let mut t = by_reference(rows);
        assert_eq!(
            keep_one_keyless_per_reference(&mut t, &["code"], OnDuplicate::Error),
            0
        );
        assert_eq!(t.rows.len(), 7);
        assert_eq!(
            keep_one_keyless_per_reference(&mut t, &["code"], OnDuplicate::First),
            1
        );
        assert_eq!(row_names(&t), ["a", "c", "d", "e", "f", "g"]);
        let mut t = by_reference(rows);
        assert_eq!(
            keep_one_keyless_per_reference(&mut t, &["code"], OnDuplicate::Last),
            1
        );
        assert_eq!(row_names(&t), ["b", "c", "d", "e", "f", "g"]);
    }
}
