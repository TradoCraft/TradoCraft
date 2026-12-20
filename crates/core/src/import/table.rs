//! Binding a read file to an entity's columns, and typed access to the cells of a row. The same
//! code serves every format; the rules are those of ADR 0029 and ADR 0067 section 2.

use std::collections::{HashMap, HashSet};

use rust_decimal::prelude::ToPrimitive;
use rust_decimal::Decimal;

use crate::csv_io::{format_error, parse_bool, parse_decimal, RowError, MAX_REPORTED_ERRORS};
use crate::import::transform::{
    Applied, ColumnTransform, Compiled, CompiledTranslate, DatePattern,
};
use crate::import::{clean_lookup, is_known_field, CellValue, RawTable, Transform};

/// An import file bound to an entity: known columns in any order, one [`Row`] per usable data
/// row.
#[derive(Debug)]
pub struct Table {
    /// The line or sheet row of the header, where a problem with a column is reported.
    pub header_row: usize,
    /// The entity's field names present in the file.
    pub columns: Vec<String>,
    pub rows: Vec<Row>,
    /// Rows left out of `rows`: their width does not match the header, or (spreadsheets) a cell
    /// holds an error. The importers check the other rows anyway and report these together with
    /// their own errors.
    pub width_errors: Vec<RowError>,
    /// How many rows `width_errors` stands for (a row with several error cells is one row).
    pub failed_rows: usize,
    /// The reader stopped listing errors; there are more than `width_errors` holds.
    pub errors_truncated: bool,
    /// Columns whose cells are ids of another system, to be replaced by keys (ADR 0119) once the
    /// caller has resolved them ([`Table::lookup_ids`], [`Table::apply_lookup`]).
    lookups: Vec<PendingLookup>,
    remaining_bytes: usize,
}

/// A mapped column whose cells are ids of another system.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingLookup {
    /// The field the column feeds.
    pub field: String,
    /// The file column, as the mapping names it (where an unknown id is reported).
    pub column: String,
    /// The import entity the ids belong to.
    pub entity: String,
    /// The label of the other system.
    pub source: String,
}

impl Table {
    /// The lookups the caller still has to resolve, in column order.
    pub fn lookups(&self) -> &[PendingLookup] {
        &self.lookups
    }

    /// The distinct ids (trimmed, not empty) of the cells of lookup `n`, in order of appearance.
    pub fn lookup_ids(&self, n: usize) -> Vec<String> {
        let Some(l) = self.lookups.get(n) else {
            return Vec::new();
        };
        let mut seen = HashSet::new();
        self.rows
            .iter()
            .filter_map(|r| r.get_trimmed(&l.field))
            .filter(|id| seen.insert(*id))
            .map(str::to_string)
            .collect()
    }

    /// Replaces the ids of lookup `n` by the keys in `found` (id to key; ids compared exactly,
    /// trimmed). A row whose id is not in `found` is left out and reported as an error of the
    /// column, like any row the binding could not use; an empty cell stays empty. Returns how
    /// many rows were left out.
    pub fn apply_lookup(&mut self, n: usize, found: &HashMap<String, String>) -> usize {
        let Some(l) = self.lookups.get(n).cloned() else {
            return 0;
        };
        let mut errors = Vec::new();
        let mut left_out = 0;
        self.rows.retain_mut(|row| {
            let Some(id) = row.get_trimmed(&l.field).map(str::to_string) else {
                return true;
            };
            match found.get(&id) {
                Some(key) if key.len() > self.remaining_bytes => {
                    left_out += 1;
                    if errors.len() < MAX_REPORTED_ERRORS {
                        errors.push(crate::csv_io::limit_error(
                            row.line,
                            "transformed cells exceed 128 MiB",
                        ));
                    } else {
                        self.errors_truncated = true;
                    }
                    false
                }
                Some(key) => {
                    self.remaining_bytes -= key.len();
                    row.set_text(&l.field, key);
                    true
                }
                None => {
                    left_out += 1;
                    if errors.len() >= MAX_REPORTED_ERRORS {
                        self.errors_truncated = true;
                        return false;
                    }
                    errors.push(RowError {
                        row: row.line,
                        column: Some(l.column.clone()),
                        message: format!("unknown {} id {id:?} of source {:?}", l.entity, l.source),
                        limit: false,
                        names_file_column: true,
                    });
                    false
                }
            }
        });
        self.failed_rows += left_out;
        self.width_errors.extend(errors);
        cap_errors(&mut self.width_errors, &mut self.errors_truncated);
        left_out
    }
}

impl Table {
    /// Whether the file has this column.
    pub fn has(&self, column: &str) -> bool {
        self.columns.iter().any(|c| c == column)
    }
}

/// One data row (see [`Cells`] for typed access).
#[derive(Debug)]
pub struct Row {
    /// Line (CSV) or sheet row (XLSX, ODS) where the row is.
    pub line: usize,
    cells: HashMap<String, CellValue>,
    /// Text form of the cells that are not text (numbers, booleans, dates).
    rendered: HashMap<String, String>,
}

impl Row {
    /// The cell as text (surrounding spaces kept; a number without trailing zeros), if the file
    /// has the column. An empty cell is `""`.
    pub fn get(&self, column: &str) -> Option<&str> {
        match self.cells.get(column)? {
            CellValue::Empty => Some(""),
            CellValue::Text(s) => Some(s),
            _ => self.rendered.get(column).map(String::as_str),
        }
    }

    /// The cell as text without surrounding spaces; None when the file lacks the column or the
    /// cell is empty or only spaces.
    pub fn get_trimmed(&self, column: &str) -> Option<&str> {
        self.get(column).map(str::trim).filter(|v| !v.is_empty())
    }

    /// The typed value of the cell, if the file has the column.
    pub fn value(&self, column: &str) -> Option<&CellValue> {
        self.cells.get(column)
    }

    /// Replaces the cell by a text cell (the empty text: an empty cell); the rendered form follows.
    fn set_text(&mut self, column: &str, text: &str) {
        self.rendered.remove(column);
        self.cells.insert(column.to_string(), CellValue::text(text));
    }
}

/// Binds a read file to the columns of an entity.
///
/// Without a `mapping` the header must name the entity's columns (`known`), compared trimmed and
/// case-insensitively; an unknown or duplicate column and a missing `required` one are header
/// errors, all reported together.
///
/// With a `mapping` (`file column -> field`, both compared trimmed and case-insensitively) only
/// the mapped file columns are used and the others are ignored. Header errors: a field that is not
/// known, a mapped file column that is not in the header (or is there twice), two file columns
/// mapped to one field, one file column mapped to two fields, a missing `required` field.
///
/// A data row with fewer cells than the header, or non-empty cells beyond it, is a row error in
/// `width_errors` and is left out; the other rows are kept. Cell values are not trimmed (see
/// [`Cells`]).
pub fn bind(
    raw: RawTable,
    known: &[&str],
    required: &[&str],
    mapping: Option<&[(String, String)]>,
) -> Result<Table, Vec<RowError>> {
    bind_with_values(raw, known, required, mapping, &[])
}

/// Like [`bind`], with `fixed` fields: `(field, value)` pairs whose value fills the field in every
/// row as if the file had a column of that text (ADR 0100). The value is read by the same rules
/// as a text cell of the file. Header errors besides those of [`bind`]: an unknown field, a field
/// given twice, and a field that is both a file column and fixed. A fixed field counts as present
/// for the `required` ones.
pub fn bind_with_values(
    raw: RawTable,
    known: &[&str],
    required: &[&str],
    mapping: Option<&[(String, String)]>,
    fixed: &[(String, String)],
) -> Result<Table, Vec<RowError>> {
    bind_with_transforms(raw, known, required, mapping, fixed, &[])
}

/// Like [`bind_with_values`], with value `transforms` of mapped file columns (ADR 0119). Each
/// cell of a column is translated or read as a date while the row is bound, so everything after
/// binding sees the new value. A cell a transform refuses leaves its row out and is reported
/// in `width_errors` like a row of the wrong width, naming the file column. A lookup is only
/// recorded ([`Table::lookups`]). Header errors besides those of [`bind_with_values`]: an invalid
/// transform, a transform of a column that is not mapped, two transforms of one column.
pub fn bind_with_transforms(
    raw: RawTable,
    known: &[&str],
    required: &[&str],
    mapping: Option<&[(String, String)]>,
    fixed: &[(String, String)],
    transforms: &[ColumnTransform],
) -> Result<Table, Vec<RowError>> {
    let header_row = raw.header_row;
    let file_columns: Vec<String> = raw.header.iter().map(|h| h.trim().to_lowercase()).collect();
    let fixed: Vec<(String, &str)> = fixed
        .iter()
        .map(|(f, v)| (f.trim().to_lowercase(), v.as_str()))
        .collect();
    // A fixed field is present, so it satisfies a required one.
    let still_required: Vec<&str> = required
        .iter()
        .copied()
        .filter(|r| !fixed.iter().any(|(f, _)| f == r))
        .collect();
    let (fields, mut errors) = match mapping {
        None => bind_by_name(&file_columns, known, &still_required, header_row),
        Some(m) => bind_by_mapping(&file_columns, known, &still_required, m, header_row),
    };
    let mut seen_fixed: HashSet<&str> = HashSet::new();
    for (field, _) in &fixed {
        if !is_known_field(known, field) {
            errors.push(header_error(
                header_row,
                field,
                format!("unknown field; known fields are {}", known.join(", ")),
            ));
        } else if !seen_fixed.insert(field) {
            errors.push(header_error(
                header_row,
                field,
                "field has two fixed values",
            ));
        } else if fields.iter().flatten().any(|f| f == field) {
            errors.push(header_error(
                header_row,
                field,
                "field is both a file column and a fixed value",
            ));
        }
    }
    let (compiled, lookups) =
        compile_transforms(&file_columns, &fields, transforms, header_row, &mut errors);
    if !errors.is_empty() {
        return Err(errors);
    }

    let width = file_columns.len();
    let mut columns: Vec<String> = fields.iter().flatten().cloned().collect();
    columns.extend(fixed.iter().map(|(f, _)| f.clone()));
    let mut rows = Vec::with_capacity(raw.rows.len());
    // Keep at most one report per phase until merged in file order. Even a small
    // file can generate millions of errors when several columns reject every row.
    // Bound the expanded payload independently of the size of the source file.
    let mut remaining_bytes = 128usize * 1024 * 1024;
    let mut width_errors = Vec::new();
    let mut truncated = raw.errors_truncated;
    let mut failed_rows = raw.failed_rows;
    for r in raw.rows {
        let wrong_width = r.cells.len() < width || r.cells[width..].iter().any(|c| !c.is_blank());
        if wrong_width {
            if width_errors.len() >= MAX_REPORTED_ERRORS {
                truncated = true;
                failed_rows += 1;
                continue;
            }
            width_errors.push(format_error(
                r.row,
                format!(
                    "{} values but the header has {} columns",
                    r.cells.len(),
                    width
                ),
            ));
            failed_rows += 1;
            continue;
        }
        let mut cells = HashMap::new();
        let mut rendered = HashMap::new();
        let mut row_errors = Vec::new();
        for (i, (field, mut value)) in fields.iter().zip(r.cells).enumerate() {
            let Some(field) = field else { continue };
            if let Some((column, transform)) = &compiled[i] {
                match transform.apply(&value) {
                    Applied::Keep => {}
                    Applied::Set(text) => {
                        remaining_bytes =
                            remaining_bytes.checked_sub(text.len()).ok_or_else(|| {
                                vec![crate::csv_io::limit_error(
                                    r.row,
                                    "transformed cells exceed 128 MiB",
                                )]
                            })?;
                        value = CellValue::text(text);
                    }
                    Applied::Error(message) => {
                        row_errors.push(RowError {
                            row: r.row,
                            column: Some(column.clone()),
                            message,
                            limit: false,
                            names_file_column: true,
                        });
                        continue;
                    }
                }
            }
            if !matches!(value, CellValue::Empty | CellValue::Text(_))
                && let Some(text) = value.render()
            {
                rendered.insert(field.clone(), text);
            }
            cells.insert(field.clone(), value);
        }
        if !row_errors.is_empty() {
            let remaining = MAX_REPORTED_ERRORS - width_errors.len();
            truncated |= row_errors.len() > remaining;
            width_errors.extend(row_errors.into_iter().take(remaining));
            failed_rows += 1;
            continue;
        }
        for (field, value) in &fixed {
            cells.insert(field.clone(), CellValue::text(*value));
        }
        rows.push(Row {
            line: r.row,
            cells,
            rendered,
        });
    }
    width_errors.extend(raw.errors);
    cap_errors(&mut width_errors, &mut truncated);
    Ok(Table {
        header_row,
        columns,
        rows,
        width_errors,
        failed_rows,
        errors_truncated: truncated,
        lookups,
        remaining_bytes,
    })
}

fn cap_errors(errors: &mut Vec<RowError>, truncated: &mut bool) {
    errors.sort_by_key(|e| e.row);
    *truncated |= errors.len() > MAX_REPORTED_ERRORS;
    errors.truncate(MAX_REPORTED_ERRORS);
}

/// The transforms of the pure kind per file column (aligned with `fields`, with the column name
/// as the mapping gives it) and the lookups; problems go to `errors`.
fn compile_transforms(
    file_columns: &[String],
    fields: &Fields,
    transforms: &[ColumnTransform],
    header_row: usize,
    errors: &mut Vec<RowError>,
) -> (Vec<Option<(String, Compiled)>>, Vec<PendingLookup>) {
    let mut compiled: Vec<Option<(String, Compiled)>> = vec![None; file_columns.len()];
    let mut lookups: Vec<(usize, PendingLookup)> = Vec::new();
    let mut seen = HashSet::new();
    for t in transforms {
        let wanted = t.column.trim().to_lowercase();
        let at = file_columns
            .iter()
            .position(|c| *c == wanted)
            .filter(|i| fields[*i].is_some());
        let Some(i) = at else {
            errors.push(header_error(
                header_row,
                t.column.trim(),
                "a value transform needs a mapped file column",
            ));
            continue;
        };
        if !seen.insert(i) {
            errors.push(header_error(
                header_row,
                t.column.trim(),
                "column has two value transforms",
            ));
            continue;
        }
        let column = t.column.trim().to_string();
        let result = match &t.transform {
            Transform::Translate(tr) => CompiledTranslate::new(tr)
                .map(|c| compiled[i] = Some((column.clone(), Compiled::Translate(c)))),
            Transform::Date(p) => DatePattern::parse(p.trim())
                .map(|c| compiled[i] = Some((column.clone(), Compiled::Date(c)))),
            Transform::Lookup(l) => clean_lookup(l).map(|l| {
                lookups.push((
                    i,
                    PendingLookup {
                        field: fields[i].clone().unwrap_or_default(),
                        column: column.clone(),
                        entity: l.entity,
                        source: l.source,
                    },
                ))
            }),
        };
        if let Err(message) = result {
            errors.push(header_error(header_row, &column, message));
        }
    }
    lookups.sort_by_key(|(i, _)| *i);
    (compiled, lookups.into_iter().map(|(_, l)| l).collect())
}

type Fields = Vec<Option<String>>;

fn header_error(row: usize, column: &str, message: impl Into<String>) -> RowError {
    RowError {
        row,
        column: Some(column.to_string()),
        message: message.into(),
        limit: false,
        names_file_column: false,
    }
}

/// The ADR 0029 rules: the header names the known columns.
fn bind_by_name(
    columns: &[String],
    known: &[&str],
    required: &[&str],
    row: usize,
) -> (Fields, Vec<RowError>) {
    let mut errors = Vec::new();
    let mut seen = HashSet::new();
    for c in columns {
        if !is_known_field(known, c) {
            errors.push(header_error(
                row,
                c,
                format!("unknown column; known columns are {}", known.join(", ")),
            ));
        } else if !seen.insert(c.as_str()) {
            errors.push(header_error(row, c, "column appears twice"));
        }
    }
    for r in required {
        if !columns.iter().any(|c| c == r) {
            errors.push(header_error(row, r, "required column is missing"));
        }
    }
    (columns.iter().cloned().map(Some).collect(), errors)
}

/// The mapping rules: `file column -> field`, unmapped file columns are ignored.
fn bind_by_mapping(
    columns: &[String],
    known: &[&str],
    required: &[&str],
    mapping: &[(String, String)],
    row: usize,
) -> (Fields, Vec<RowError>) {
    let mut errors = Vec::new();
    let mut fields: Fields = vec![None; columns.len()];
    // field -> the file columns mapped to it; file column -> its field.
    let mut by_field: Vec<(String, Vec<String>)> = Vec::new();
    let mut by_column: HashMap<String, String> = HashMap::new();
    for (file, field) in mapping {
        let (file, field) = (file.trim().to_lowercase(), field.trim().to_lowercase());
        if by_column.get(&file) == Some(&field) {
            continue; // the same pair twice
        }
        if !is_known_field(known, &field) {
            errors.push(header_error(
                row,
                &field,
                format!("unknown field; known fields are {}", known.join(", ")),
            ));
            continue;
        }
        let occurrences = columns.iter().filter(|c| **c == file).count();
        if occurrences == 0 {
            errors.push(header_error(row, &file, "mapped column is not in the file"));
            continue;
        }
        if occurrences > 1 {
            errors.push(header_error(row, &file, "column appears twice"));
            continue;
        }
        if let Some(other) = by_column.get(&file) {
            errors.push(header_error(
                row,
                &file,
                format!("column is mapped to both {other} and {field}"),
            ));
            continue;
        }
        by_column.insert(file.clone(), field.clone());
        match by_field.iter_mut().find(|(f, _)| *f == field) {
            Some((_, files)) => files.push(file),
            None => by_field.push((field, vec![file])),
        }
    }
    for (field, files) in &by_field {
        if files.len() > 1 {
            errors.push(header_error(
                row,
                field,
                format!(
                    "field is mapped from more than one column: {}",
                    files.join(", ")
                ),
            ));
        }
    }
    for (i, c) in columns.iter().enumerate() {
        fields[i] = by_column.get(c).cloned();
    }
    for r in required {
        if !by_field.iter().any(|(f, _)| f == r) {
            errors.push(header_error(row, r, "required field is not mapped"));
        }
    }
    (fields, errors)
}

/// The language of a locale code: `nl_BE` and `en-US` give `nl` and `en`. `None` when `code` is
/// not an ISO 639-1 language followed by `_` or `-` and more.
fn locale_language(code: &str) -> Option<String> {
    let (language, rest) = code.split_once(['_', '-'])?;
    let language = language.to_ascii_lowercase();
    (crate::language::is_iso_639_1(&language)
        && !rest.is_empty()
        && rest
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-'))
    .then_some(language)
}

/// What a cell holds: the column is not in the file, the cell is empty, or it has a value.
#[derive(Debug, Clone, PartialEq)]
pub enum Cell<T> {
    Absent,
    Blank,
    Value(T),
}

impl<T> Cell<T> {
    /// Sets a required field: only a value changes it (blank and absent keep the current one).
    pub fn apply(self, target: &mut T) {
        if let Cell::Value(v) = self {
            *target = v;
        }
    }

    /// Sets an optional field: a value sets it, a blank cell clears it, an absent column keeps it.
    pub fn apply_opt(self, target: &mut Option<T>) {
        match self {
            Cell::Value(v) => *target = Some(v),
            Cell::Blank => *target = None,
            Cell::Absent => {}
        }
    }

    /// The value, if the cell has one.
    pub fn value(self) -> Option<T> {
        match self {
            Cell::Value(v) => Some(v),
            _ => None,
        }
    }
}

/// Typed access to the cells of one row; parse problems are recorded as row errors.
///
/// Text cells ([`Cells::text`]) keep their surrounding spaces, so an exported value comes back
/// exactly as it was; an empty cell is blank, a cell of only spaces is a value (it must not clear
/// or change a stored value of that kind). Numbers, booleans and codes/keywords
/// ([`Cells::trimmed`], [`Cells::decimal`], ...) are read without surrounding spaces, and there a
/// cell of only spaces is blank.
///
/// A spreadsheet cell keeps its type: a number cell is a number for [`Cells::decimal`] and
/// [`Cells::int`] and is the text `1000` (not `1000.0`) for [`Cells::text`]; a date cell is the
/// text `2024-01-31`; a boolean cell is a boolean for [`Cells::boolean`] (the numbers 1 and 0
/// too) and `true`/`false` as text. A text cell is read under the CSV rules everywhere.
pub struct Cells<'a> {
    row: &'a Row,
    errors: &'a mut Vec<RowError>,
    skip_unmatched_products: bool,
    skipped_unmatched_product: bool,
}

impl<'a> Cells<'a> {
    /// Typed access to `row`; problems are pushed onto `errors`.
    pub fn new(row: &'a Row, errors: &'a mut Vec<RowError>) -> Self {
        Cells {
            row,
            errors,
            skip_unmatched_products: false,
            skipped_unmatched_product: false,
        }
    }

    pub(super) fn skip_unmatched_products(mut self, enabled: bool) -> Self {
        self.skip_unmatched_products = enabled;
        self
    }

    pub(super) fn skipped_unmatched_product(&self) -> bool {
        self.skipped_unmatched_product
    }

    /// Reports an unmatched product, or marks the row to be skipped if the job allows it.
    /// Other validation should still run so malformed cells are reported.
    pub fn unmatched_product(&mut self, column: &str, product: &str) {
        if self.skip_unmatched_products {
            self.skipped_unmatched_product = true;
        } else {
            self.error(Some(column), format!("unknown product {product:?}"));
        }
    }

    /// How many errors have been recorded so far (in the whole import).
    pub fn error_count(&self) -> usize {
        self.errors.len()
    }

    /// Records a problem with the row (`column` None = the row as a whole).
    pub fn error(&mut self, column: Option<&str>, message: impl Into<String>) {
        self.errors.push(RowError {
            row: self.row.line,
            column: column.map(str::to_string),
            message: message.into(),
            limit: false,
            names_file_column: false,
        });
    }

    /// Whether an error for `column` was recorded since the count was `since`
    /// (see [`Cells::error_count`]).
    pub fn failed_since(&self, since: usize, column: &str) -> bool {
        self.errors[since..]
            .iter()
            .any(|e| e.column.as_deref() == Some(column))
    }

    /// Records one error per validation message, on the first of `columns` the message starts
    /// with (the row as a whole when none). The rules of the API name their field first.
    pub fn problems(&mut self, messages: impl IntoIterator<Item = String>, columns: &[&str]) {
        for m in messages {
            let column = columns.iter().find(|c| m.starts_with(**c)).copied();
            self.error(column, m);
        }
    }

    fn raw(&self, column: &str) -> Cell<&'a CellValue> {
        match self.row.cells.get(column) {
            None => Cell::Absent,
            Some(CellValue::Empty) => Cell::Blank,
            Some(v) => Cell::Value(v),
        }
    }

    /// The cell as text, spaces kept.
    fn raw_text(&self, column: &str) -> Cell<&'a str> {
        match self.raw(column) {
            Cell::Absent => Cell::Absent,
            Cell::Blank => Cell::Blank,
            Cell::Value(CellValue::Text(s)) => Cell::Value(s),
            Cell::Value(_) => match self.row.rendered.get(column) {
                Some(s) => Cell::Value(s),
                None => Cell::Blank,
            },
        }
    }

    fn trimmed_raw(&self, column: &str) -> Cell<&'a str> {
        match self.raw_text(column) {
            Cell::Value(v) if v.trim().is_empty() => Cell::Blank,
            Cell::Value(v) => Cell::Value(v.trim()),
            other => other,
        }
    }

    /// A free text cell, exactly as written.
    pub fn text(&self, column: &str) -> Cell<String> {
        match self.raw_text(column) {
            Cell::Absent => Cell::Absent,
            Cell::Blank => Cell::Blank,
            Cell::Value(v) => Cell::Value(v.to_string()),
        }
    }

    /// A code or keyword cell: surrounding spaces removed, only spaces = blank.
    pub fn trimmed(&self, column: &str) -> Cell<String> {
        match self.trimmed_raw(column) {
            Cell::Absent => Cell::Absent,
            Cell::Blank => Cell::Blank,
            Cell::Value(v) => Cell::Value(v.to_string()),
        }
    }

    /// A language cell. A locale code is read as its language (`nl_BE` gives `nl`); anything else
    /// is returned as written, for the caller to check.
    pub fn language(&self, column: &str) -> Cell<String> {
        match self.trimmed(column) {
            Cell::Value(v) => Cell::Value(locale_language(&v).unwrap_or(v)),
            other => other,
        }
    }

    /// Reads a typed cell: `typed` handles the cell types other than text, `parse` the text.
    fn parsed<T>(
        &mut self,
        column: &str,
        typed: impl Fn(&CellValue, &str) -> Result<T, String>,
        parse: impl Fn(&str) -> Result<T, String>,
    ) -> Cell<T> {
        let result = match self.raw(column) {
            Cell::Absent => return Cell::Absent,
            Cell::Blank => return Cell::Blank,
            Cell::Value(CellValue::Text(_)) => match self.trimmed_raw(column) {
                Cell::Value(v) => parse(v),
                _ => return Cell::Blank,
            },
            Cell::Value(v) => {
                let shown = self.row.rendered.get(column).map(String::as_str);
                typed(v, shown.unwrap_or(""))
            }
        };
        match result {
            Ok(t) => Cell::Value(t),
            Err(m) => {
                self.error(Some(column), m);
                Cell::Absent
            }
        }
    }

    /// A decimal cell: a number cell, or text under the rules of [`parse_decimal`].
    pub fn decimal(&mut self, column: &str) -> Cell<Decimal> {
        self.parsed(
            column,
            |v, shown| match v {
                CellValue::Number(d) => Ok(*d),
                _ => Err(format!("{shown:?} is not a number")),
            },
            parse_decimal,
        )
    }

    /// A whole number cell: a number cell without a fraction, or text.
    pub fn int(&mut self, column: &str) -> Cell<i32> {
        self.parsed(
            column,
            |v, shown| match v {
                CellValue::Number(d) if d.fract().is_zero() => d
                    .to_i32()
                    .ok_or_else(|| format!("{shown:?} is out of range")),
                _ => Err(format!("{shown:?} is not a whole number")),
            },
            |v| {
                v.parse()
                    .map_err(|_| format!("{v:?} is not a whole number"))
            },
        )
    }

    /// A boolean cell: a boolean cell, the numbers 1 and 0, or text under the rules of
    /// [`parse_bool`].
    pub fn boolean(&mut self, column: &str) -> Cell<bool> {
        self.parsed(
            column,
            |v, shown| match v {
                CellValue::Bool(b) => Ok(*b),
                CellValue::Number(d) if *d == Decimal::ONE => Ok(true),
                CellValue::Number(d) if d.is_zero() => Ok(false),
                _ => Err(format!("{shown:?} is not true or false")),
            },
            parse_bool,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::import::{Lookup, Otherwise, RawRow, Translate, TranslateEntry};
    use chrono::NaiveDate;
    use rust_decimal_macros::dec;

    fn raw(header: &[&str], rows: Vec<(usize, Vec<CellValue>)>) -> RawTable {
        RawTable {
            sheets: vec![],
            header_row: 1,
            header: header.iter().map(|h| h.to_string()).collect(),
            rows: rows
                .into_iter()
                .map(|(row, cells)| RawRow { row, cells })
                .collect(),
            ..Default::default()
        }
    }

    fn map(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
        pairs
            .iter()
            .map(|(a, b)| (a.to_string(), b.to_string()))
            .collect()
    }

    fn messages(e: &[RowError]) -> Vec<String> {
        e.iter()
            .map(|e| format!("{}: {}", e.column.as_deref().unwrap_or("-"), e.message))
            .collect()
    }

    const KNOWN: [&str; 3] = ["code", "name", "price"];

    #[test]
    fn without_a_mapping_the_header_rules_apply() {
        let e = bind(
            raw(&["Code", "bogus", "code"], vec![]),
            &KNOWN,
            &["code", "name"],
            None,
        )
        .unwrap_err();
        let m = messages(&e);
        assert!(m.iter().any(|m| m.starts_with("bogus: unknown column")));
        assert!(m.contains(&"code: column appears twice".to_string()));
        assert!(m.contains(&"name: required column is missing".to_string()));
        assert!(e.iter().all(|e| e.row == 1));
    }

    #[test]
    fn a_mapping_picks_columns_and_ignores_the_rest() {
        let t = bind(
            raw(
                &[" Item No ", "Description", "Remark"],
                vec![(
                    4,
                    vec![
                        CellValue::text("A1"),
                        CellValue::text("Widget"),
                        CellValue::text("x"),
                    ],
                )],
            ),
            &KNOWN,
            &["code"],
            Some(&map(&[("item no", "code"), (" DESCRIPTION", "Name")])),
        )
        .unwrap();
        assert_eq!(t.columns, ["code", "name"]);
        assert_eq!(t.rows[0].line, 4);
        assert_eq!(t.rows[0].get("code"), Some("A1"));
        assert_eq!(t.rows[0].get("name"), Some("Widget"));
        assert_eq!(t.rows[0].get("remark"), None);
        assert!(!t.has("price"));
    }

    #[test]
    fn mapping_errors_are_all_reported() {
        let header = ["a", "b", "c", "d"];
        let e = bind(
            raw(&header, vec![]),
            &KNOWN,
            &["code", "name"],
            Some(&map(&[
                ("a", "code"),
                ("b", "code"),
                ("c", "bogus"),
                ("zzz", "price"),
                ("d", "price"),
                ("d", "name"),
            ])),
        )
        .unwrap_err();
        let m = messages(&e);
        assert!(m
            .iter()
            .any(|m| m.starts_with("code: field is mapped from more than one column")));
        assert!(m.iter().any(|m| m.starts_with("bogus: unknown field")));
        assert!(m.contains(&"zzz: mapped column is not in the file".to_string()));
        assert!(m
            .iter()
            .any(|m| m.starts_with("d: column is mapped to both price and name")));
        assert!(m.contains(&"name: required field is not mapped".to_string()));
    }

    #[test]
    fn a_missing_required_field_and_duplicate_file_columns_are_errors() {
        let e = bind(
            raw(&["a", "A"], vec![]),
            &KNOWN,
            &["name"],
            Some(&map(&[("a", "code")])),
        )
        .unwrap_err();
        let m = messages(&e);
        assert!(m.contains(&"a: column appears twice".to_string()));
        assert!(m.contains(&"name: required field is not mapped".to_string()));
    }

    #[test]
    fn rows_of_the_wrong_width_are_errors_in_every_format() {
        let n = CellValue::text;
        let t = bind(
            raw(
                &["code", "name"],
                vec![
                    (2, vec![n("a"), n("b")]),
                    (3, vec![n("a")]),
                    (4, vec![n("a"), n("b"), n("extra")]),
                    (5, vec![n("a"), n("b"), CellValue::Text("  ".into())]),
                    (6, vec![n("a"), n("b"), CellValue::Number(dec!(1))]),
                ],
            ),
            &KNOWN,
            &[],
            None,
        )
        .unwrap();
        let lines: Vec<_> = t.rows.iter().map(|r| r.line).collect();
        assert_eq!(lines, [2, 5]);
        let bad: Vec<_> = t.width_errors.iter().map(|e| e.row).collect();
        assert_eq!(bad, [3, 4, 6]);
    }

    fn one(header: &str, value: CellValue) -> Table {
        bind(
            raw(&[header], vec![(2, vec![value])]),
            &["v"],
            &[],
            Some(&map(&[(header, "v")])),
        )
        .unwrap()
    }

    #[test]
    fn text_fields_accept_every_cell_type() {
        let d = NaiveDate::from_ymd_opt(2024, 1, 31).unwrap();
        for (value, expected) in [
            (CellValue::Number(dec!(1000)), "1000"),
            (CellValue::Number(dec!(12.50)), "12.5"),
            (CellValue::Number(dec!(-3)), "-3"),
            (CellValue::Bool(true), "true"),
            (CellValue::Bool(false), "false"),
            (CellValue::Date(d), "2024-01-31"),
            (
                CellValue::DateTime(d.and_hms_opt(8, 5, 0).unwrap()),
                "2024-01-31T08:05:00",
            ),
            (CellValue::Text("  a b ".into()), "  a b "),
            (CellValue::Text("  ".into()), "  "),
        ] {
            let t = one("v", value);
            let mut errors = vec![];
            let cells = Cells::new(&t.rows[0], &mut errors);
            assert_eq!(cells.text("v"), Cell::Value(expected.to_string()));
            match cells.trimmed("v") {
                Cell::Value(v) => assert_eq!(v, expected.trim()),
                other => {
                    assert!(expected.trim().is_empty(), "{other:?}");
                    assert_eq!(other, Cell::Blank);
                }
            }
            assert!(errors.is_empty());
        }
        let t = one("v", CellValue::Empty);
        let mut errors = vec![];
        let cells = Cells::new(&t.rows[0], &mut errors);
        assert_eq!(cells.text("v"), Cell::Blank);
        assert_eq!(cells.text("other"), Cell::Absent);
    }

    #[test]
    fn number_and_int_fields() {
        let mut errors = vec![];
        for (value, dec, int) in [
            (CellValue::Number(dec!(7.5)), Some(dec!(7.5)), None),
            (CellValue::Number(dec!(12)), Some(dec!(12)), Some(12)),
            (CellValue::Text(" 12,5 ".into()), Some(dec!(12.5)), None),
            (CellValue::Text("12".into()), Some(dec!(12)), Some(12)),
            (CellValue::Text("abc".into()), None, None),
            (CellValue::Bool(true), None, None),
            (
                CellValue::Number(dec!(5000000000)),
                Some(dec!(5000000000)),
                None,
            ),
        ] {
            let t = one("v", value.clone());
            let mut e1 = vec![];
            let mut cells = Cells::new(&t.rows[0], &mut e1);
            assert_eq!(cells.decimal("v").value(), dec, "{value:?}");
            let mut e2 = vec![];
            let mut cells = Cells::new(&t.rows[0], &mut e2);
            assert_eq!(cells.int("v").value(), int, "{value:?}");
            errors.extend(e1);
        }
        assert_eq!(errors.len(), 2); // "abc" and true are not numbers
        let t = one("v", CellValue::Text("   ".into()));
        let mut e = vec![];
        assert_eq!(Cells::new(&t.rows[0], &mut e).decimal("v"), Cell::Blank);
        assert!(e.is_empty());
    }

    #[test]
    fn a_number_with_a_fraction_is_not_a_whole_number() {
        let t = one("v", CellValue::Number(dec!(1.5)));
        let mut e = vec![];
        assert_eq!(Cells::new(&t.rows[0], &mut e).int("v"), Cell::Absent);
        assert_eq!(e[0].column.as_deref(), Some("v"));
        assert!(e[0].message.contains("not a whole number"));
        assert_eq!(e[0].row, 2);
    }

    #[test]
    fn boolean_fields() {
        for (value, expected) in [
            (CellValue::Bool(true), Some(true)),
            (CellValue::Bool(false), Some(false)),
            (CellValue::Number(dec!(1)), Some(true)),
            (CellValue::Number(dec!(0)), Some(false)),
            (CellValue::Number(dec!(2)), None),
            (CellValue::Text("Yes".into()), Some(true)),
            (CellValue::Text(" n ".into()), Some(false)),
            (CellValue::Text("maybe".into()), None),
            (
                CellValue::Date(NaiveDate::from_ymd_opt(2024, 1, 1).unwrap()),
                None,
            ),
        ] {
            let t = one("v", value.clone());
            let mut e = vec![];
            assert_eq!(
                Cells::new(&t.rows[0], &mut e).boolean("v").value(),
                expected,
                "{value:?}"
            );
            assert_eq!(e.is_empty(), expected.is_some(), "{value:?}");
        }
    }

    fn fixed(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
        map(pairs)
    }

    #[test]
    fn a_fixed_value_fills_its_field_in_every_row() {
        let n = CellValue::text;
        let t = bind_with_values(
            raw(&["Article"], vec![(2, vec![n("A1")]), (3, vec![n("A2")])]),
            &KNOWN,
            &["code", "price"],
            Some(&map(&[("article", "code")])),
            &fixed(&[(" Price ", "12,50"), ("name", "  Kept as written ")]),
        )
        .unwrap();
        assert_eq!(t.columns, ["code", "price", "name"]);
        for row in &t.rows {
            let mut errors = vec![];
            let mut cells = Cells::new(row, &mut errors);
            // Parsed as a text cell of the file would be: decimal comma, spaces kept for text.
            assert_eq!(cells.decimal("price"), Cell::Value(dec!(12.5)));
            assert_eq!(cells.text("name"), Cell::Value("  Kept as written ".into()));
            assert!(errors.is_empty());
        }
        assert_eq!(t.rows[1].get("code"), Some("A2"));
        // An empty value is an empty cell.
        let t = bind_with_values(
            raw(&["code"], vec![(2, vec![n("A1")])]),
            &KNOWN,
            &[],
            None,
            &fixed(&[("price", "")]),
        )
        .unwrap();
        assert_eq!(t.rows[0].value("price"), Some(&CellValue::Empty));
    }

    #[test]
    fn fixed_value_errors_are_header_errors() {
        let e = bind_with_values(
            raw(&["a"], vec![]),
            &KNOWN,
            &["code", "name"],
            Some(&map(&[("a", "code")])),
            &fixed(&[
                ("code", "x"),
                ("bogus", "1"),
                ("price", "1"),
                ("PRICE", "2"),
            ]),
        )
        .unwrap_err();
        let m = messages(&e);
        assert!(m.contains(&"code: field is both a file column and a fixed value".to_string()));
        assert!(m.iter().any(|m| m.starts_with("bogus: unknown field")));
        assert!(m.contains(&"price: field has two fixed values".to_string()));
        assert!(m.contains(&"name: required field is not mapped".to_string()));
    }

    #[test]
    fn reader_errors_are_kept_with_the_width_errors() {
        let mut r = raw(&["code"], vec![(3, vec![CellValue::text("a")])]);
        r.errors.push(RowError {
            row: 2,
            column: Some("code".into()),
            message: "the cell holds the spreadsheet error #N/A".into(),
            limit: false,
            names_file_column: false,
        });
        let t = bind(r, &KNOWN, &[], None).unwrap();
        assert_eq!(t.rows.len(), 1);
        assert_eq!(t.width_errors[0].row, 2);
    }

    fn transform(column: &str, t: Transform) -> ColumnTransform {
        ColumnTransform {
            column: column.into(),
            transform: t,
        }
    }

    fn translate(pairs: &[(&str, &str)], otherwise: Otherwise) -> Transform {
        Transform::Translate(Translate {
            values: pairs
                .iter()
                .map(|(f, t)| TranslateEntry {
                    from: f.to_string(),
                    to: t.to_string(),
                })
                .collect(),
            otherwise,
        })
    }

    fn bound(rows: Vec<Vec<CellValue>>, transforms: &[ColumnTransform]) -> Table {
        let rows = rows
            .into_iter()
            .enumerate()
            .map(|(i, c)| (i + 2, c))
            .collect();
        bind_with_transforms(
            raw(&["Code", "Terms", "Since"], rows),
            &["code", "terms", "since"],
            &["code"],
            Some(&map(&[
                ("Code", "code"),
                ("Terms", "terms"),
                ("Since", "since"),
            ])),
            &[],
            transforms,
        )
        .unwrap()
    }

    #[test]
    fn lookup_rejects_expansion_past_remaining_budget() {
        let mut table = bound(
            vec![vec![
                CellValue::text("a"),
                CellValue::text("id"),
                CellValue::Empty,
            ]],
            &[transform(
                "Terms",
                Transform::Lookup(Lookup {
                    entity: "customers".into(),
                    source: "legacy".into(),
                }),
            )],
        );
        table.remaining_bytes = 2;
        assert_eq!(
            table.apply_lookup(0, &HashMap::from([("id".into(), "long".into())])),
            1
        );
        assert!(table.width_errors[0].limit);
        assert!(table.rows.is_empty());
    }

    #[test]
    fn transform_errors_are_bounded_and_keep_earlier_lookup_errors() {
        let mut rows = vec![vec![
            CellValue::text("a"),
            CellValue::text("missing"),
            CellValue::Empty,
        ]];
        rows.extend((0..MAX_REPORTED_ERRORS + 1).map(|_| {
            vec![
                CellValue::text("b"),
                CellValue::Empty,
                CellValue::text("bad"),
            ]
        }));
        let mut t = bound(
            rows,
            &[
                transform(
                    "Terms",
                    Transform::Lookup(Lookup {
                        entity: "customers".into(),
                        source: "legacy".into(),
                    }),
                ),
                transform("Since", Transform::Date("DD/MM/YYYY".into())),
            ],
        );
        assert_eq!(t.width_errors.len(), MAX_REPORTED_ERRORS);
        assert!(t.errors_truncated);
        assert_eq!(t.apply_lookup(0, &HashMap::new()), 1);
        assert_eq!(t.failed_rows, MAX_REPORTED_ERRORS + 2);
        assert_eq!(t.width_errors.len(), MAX_REPORTED_ERRORS);
        assert_eq!(t.width_errors[0].row, 2);
    }

    #[test]
    fn transforms_change_the_cells_the_rows_hold() {
        let t = bound(
            vec![
                vec![
                    CellValue::text("a"),
                    CellValue::text(" net30 "),
                    CellValue::text("31/12/2026"),
                ],
                vec![
                    CellValue::text("b"),
                    CellValue::Empty,
                    CellValue::Date(NaiveDate::from_ymd_opt(2027, 1, 2).unwrap()),
                ],
                vec![
                    CellValue::text("c"),
                    CellValue::text("other"),
                    CellValue::Empty,
                ],
            ],
            &[
                transform(
                    "terms",
                    translate(&[("NET30", "30"), ("", "0")], Otherwise::Keep),
                ),
                transform("Since", Transform::Date("DD/MM/YYYY".into())),
            ],
        );
        assert!(t.width_errors.is_empty());
        assert_eq!(t.rows[0].get("terms"), Some("30"));
        assert_eq!(t.rows[0].get("since"), Some("2026-12-31"));
        assert_eq!(t.rows[1].get("terms"), Some("0"));
        // A spreadsheet date passes untouched, rendered as before.
        assert_eq!(t.rows[1].get("since"), Some("2027-01-02"));
        assert!(matches!(t.rows[1].value("since"), Some(CellValue::Date(_))));
        assert_eq!(t.rows[2].get("terms"), Some("other"));
        assert_eq!(t.rows[2].get("since"), Some(""));
    }

    #[test]
    fn a_refused_cell_leaves_its_row_out_and_names_the_file_column() {
        let t = bound(
            vec![
                vec![
                    CellValue::text("a"),
                    CellValue::text("zz"),
                    CellValue::text("31/02/2027"),
                ],
                vec![
                    CellValue::text("b"),
                    CellValue::text("x"),
                    CellValue::text("01/02/2027"),
                ],
            ],
            &[
                transform("TERMS", translate(&[("x", "1")], Otherwise::Error)),
                transform("Since", Transform::Date("DD/MM/YYYY".into())),
            ],
        );
        assert_eq!(t.rows.len(), 1);
        assert_eq!(t.rows[0].line, 3);
        assert_eq!(t.failed_rows, 1);
        let m = messages(&t.width_errors);
        assert_eq!(m.len(), 2);
        assert!(m[0].starts_with("TERMS: the value \"zz\" has no translation"));
        assert!(m[1].starts_with("Since:"));
        assert!(t.width_errors.iter().all(|e| e.row == 2));
    }

    #[test]
    fn invalid_or_unmapped_transforms_are_header_errors() {
        let one = |transforms: &[ColumnTransform]| {
            bind_with_transforms(
                raw(&["Code", "Terms"], vec![]),
                &["code", "terms"],
                &[],
                Some(&map(&[("Code", "code")])),
                &[],
                transforms,
            )
            .unwrap_err()
        };
        let e = one(&[transform("Terms", Transform::Date("DD/MM/YYYY".into()))]);
        assert!(messages(&e)[0].contains("needs a mapped file column"));
        let e = one(&[transform("Code", Transform::Date("nonsense".into()))]);
        assert!(messages(&e)[0].starts_with("Code:"));
        let e = one(&[
            transform("Code", Transform::Date("DD/MM/YYYY".into())),
            transform("code", Transform::Date("DD/MM/YYYY".into())),
        ]);
        assert!(messages(&e)[0].contains("two value transforms"));
    }

    #[test]
    fn a_lookup_is_resolved_in_bulk_and_an_unknown_id_leaves_the_row_out() {
        let lookup = Transform::Lookup(Lookup {
            entity: "customers".into(),
            source: "legacy".into(),
        });
        let mut t = bound(
            vec![
                vec![
                    CellValue::text("a"),
                    CellValue::text(" 17 "),
                    CellValue::Empty,
                ],
                vec![CellValue::text("b"), CellValue::int(18), CellValue::Empty],
                vec![
                    CellValue::text("c"),
                    CellValue::text("99"),
                    CellValue::Empty,
                ],
                vec![CellValue::text("d"), CellValue::Empty, CellValue::Empty],
                vec![
                    CellValue::text("e"),
                    CellValue::text("17"),
                    CellValue::Empty,
                ],
            ],
            &[transform("Terms", lookup)],
        );
        assert_eq!(t.lookups().len(), 1);
        assert_eq!(t.lookups()[0].column, "Terms");
        assert_eq!(t.lookup_ids(0), ["17", "18", "99"]);
        let found: HashMap<String, String> = [
            ("17".to_string(), "C-17".to_string()),
            ("18".to_string(), "C-18".to_string()),
        ]
        .into();
        let budget = t.remaining_bytes;
        assert_eq!(t.apply_lookup(0, &found), 1);
        assert_eq!(t.remaining_bytes, budget - 12);
        let terms: Vec<_> = t.rows.iter().map(|r| r.get("terms").unwrap()).collect();
        assert_eq!(terms, ["C-17", "C-18", "", "C-17"]);
        assert_eq!(t.failed_rows, 1);
        assert_eq!(t.width_errors.len(), 1);
        assert_eq!(t.width_errors[0].row, 4);
        assert_eq!(t.width_errors[0].column.as_deref(), Some("Terms"));
        assert!(t.width_errors[0].message.contains("\"99\""));
    }
}

#[cfg(test)]
mod locale_tests {
    use super::locale_language;

    #[test]
    fn a_locale_code_gives_its_language() {
        for (code, language) in [("nl_BE", "nl"), ("en-US", "en"), ("ZH_Hant_TW", "zh")] {
            assert_eq!(locale_language(code).as_deref(), Some(language), "{code}");
        }
        for code in ["nl", "nl_", "xx_BE", "english", "nl BE", "nl_B E"] {
            assert_eq!(locale_language(code), None, "{code}");
        }
    }
}
