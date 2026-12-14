//! Product attributes as columns of the products import (ADR 0111, section 3): the keyed family
//! `attr_<key>`, one column per attribute definition of scope `product`.
//!
//! The definition gives the kind and the unit and checks the value as the attribute editor does.
//! A blank cell removes the attribute; attributes the file has no column for are untouched.

use std::collections::{BTreeMap, HashMap};

use rust_decimal::Decimal;
use sqlx::PgConnection;
use tradocraft_core::csv_io::parse_decimal;
use tradocraft_core::import::{self, Cell, CellValue, Cells, ColumnFamily, FamilyMember};
use tradocraft_core::{AppError, AppResult};
use uuid::Uuid;

use crate::attribute_definitions::{active_for_scope, AttributeDefinition, DefinitionKind};
use crate::attributes::AttributeValue;

/// The prefix of the attribute columns.
pub const ATTR: &str = "attr";
/// Most attributes per product, as in the attribute editor.
const MAX_ATTRIBUTES: usize = 200;
/// Longest text value, as in the attribute editor.
const MAX_TEXT: usize = 1000;

/// The column of an attribute key.
pub fn column(key: &str) -> String {
    format!("{ATTR}_{key}")
}

/// The stored attributes of a product by key.
pub type Stored = BTreeMap<String, AttributeValue>;

/// What a row does to the attributes of its product: a value sets the key, None removes it.
pub type Changes = BTreeMap<String, Option<AttributeValue>>;

/// The attribute columns of a file with their definitions, by key.
#[derive(Debug, Default)]
pub struct FileAttributes {
    definitions: BTreeMap<String, AttributeDefinition>,
}

impl FileAttributes {
    /// The definitions of the attribute columns among `columns`. A column whose key has no
    /// active product definition stops the import: nothing says how to read it.
    pub async fn of(
        conn: &mut PgConnection,
        company_id: Uuid,
        columns: &[String],
    ) -> AppResult<Self> {
        let keys = import::family_keys(columns, ATTR);
        if keys.is_empty() {
            return Ok(Self::default());
        }
        let mut all: HashMap<String, AttributeDefinition> =
            active_for_scope(conn, company_id, "product")
                .await?
                .into_iter()
                .map(|d| (d.key.clone(), d))
                .collect();
        let mut definitions = BTreeMap::new();
        let mut unknown = Vec::new();
        for key in keys {
            match all.remove(&key) {
                Some(d) => {
                    definitions.insert(key, d);
                }
                None => unknown.push(column(&key)),
            }
        }
        if !unknown.is_empty() {
            return Err(AppError::Validation(format!(
                "no active product attribute is defined for {}; define the attribute first \
                 (Admin, Attributes) or leave the column out",
                unknown.join(", ")
            )));
        }
        Ok(Self { definitions })
    }

    pub fn is_empty(&self) -> bool {
        self.definitions.is_empty()
    }

    /// Reads the attribute cells of one row. Problems are recorded on `cells`. `stored` are the
    /// attributes the product has now.
    pub fn plan(&self, cells: &mut Cells<'_>, stored: Option<&Stored>) -> Changes {
        let mut changes = Changes::new();
        for (key, definition) in &self.definitions {
            let name = column(key);
            let now = stored.and_then(|s| s.get(key));
            match read(cells, &name, definition, now) {
                Cell::Absent => {}
                // An import deletes no records, but an attribute is a field of the product.
                Cell::Blank => {
                    if now.is_some() {
                        changes.insert(key.clone(), None);
                    }
                }
                Cell::Value(v) => {
                    if now != Some(&v) {
                        changes.insert(key.clone(), Some(v));
                    }
                }
            }
        }
        let after = stored.map_or(0, BTreeMap::len)
            + changes
                .iter()
                .filter(|(k, v)| v.is_some() && !stored.is_some_and(|s| s.contains_key(*k)))
                .count()
            - changes.values().filter(|v| v.is_none()).count();
        if after > MAX_ATTRIBUTES {
            cells.error(
                None,
                format!("a product has at most {MAX_ATTRIBUTES} attributes"),
            );
        }
        changes
    }

    /// Writes the changes of one product; the unit is the definition's.
    pub async fn write(
        &self,
        conn: &mut PgConnection,
        product_id: Uuid,
        changes: &Changes,
    ) -> AppResult<()> {
        for (key, change) in changes {
            let Some(value) = change else {
                sqlx::query(
                    "DELETE FROM products.product_attributes WHERE product_id = $1 AND key = $2",
                )
                .bind(product_id)
                .bind(key)
                .execute(&mut *conn)
                .await?;
                continue;
            };
            let (kind, number, text, boolean, min, max) = match value {
                AttributeValue::Number(d) => ("number", Some(*d), None, None, None, None),
                AttributeValue::Text(t) => ("text", None, Some(t.as_str()), None, None, None),
                AttributeValue::Boolean(b) => ("boolean", None, None, Some(*b), None, None),
                AttributeValue::Range { min, max } => {
                    ("range", None, None, None, Some(*min), Some(*max))
                }
            };
            let unit = self.definitions.get(key).and_then(|d| d.unit.clone());
            sqlx::query(
                "INSERT INTO products.product_attributes
                     (product_id, key, kind, value_number, value_text, value_bool, value_min,
                      value_max, unit)
                 VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
                 ON CONFLICT (product_id, key) DO UPDATE
                    SET kind = EXCLUDED.kind, value_number = EXCLUDED.value_number,
                        value_text = EXCLUDED.value_text, value_bool = EXCLUDED.value_bool,
                        value_min = EXCLUDED.value_min, value_max = EXCLUDED.value_max,
                        unit = EXCLUDED.unit, updated_at = now()",
            )
            .bind(product_id)
            .bind(key)
            .bind(kind)
            .bind(number)
            .bind(text)
            .bind(boolean)
            .bind(min)
            .bind(max)
            .bind(unit)
            .execute(&mut *conn)
            .await?;
        }
        Ok(())
    }
}

/// `min..max` as a range.
pub fn parse_range(text: &str) -> Result<AttributeValue, String> {
    let (lo, hi) = text
        .split_once("..")
        .ok_or_else(|| format!("{text:?} is not a range; write min..max, e.g. 300..600"))?;
    let (min, max) = (parse_decimal(lo.trim())?, parse_decimal(hi.trim())?);
    if min > max {
        return Err("the lower bound of a range must not exceed the upper bound".into());
    }
    Ok(AttributeValue::Range { min, max })
}

/// One attribute cell, read as its definition says.
fn read(
    cells: &mut Cells<'_>,
    name: &str,
    definition: &AttributeDefinition,
    stored: Option<&AttributeValue>,
) -> Cell<AttributeValue> {
    let checked = |cells: &mut Cells<'_>, result: Result<AttributeValue, String>| match result {
        Ok(v) => Cell::Value(v),
        Err(m) => {
            cells.error(Some(name), m);
            Cell::Absent
        }
    };
    match definition.kind {
        DefinitionKind::Number => match cells.decimal(name) {
            Cell::Value(d) => Cell::Value(AttributeValue::Number(d)),
            Cell::Blank => Cell::Blank,
            Cell::Absent => Cell::Absent,
        },
        DefinitionKind::Boolean => match cells.boolean(name) {
            Cell::Value(b) => Cell::Value(AttributeValue::Boolean(b)),
            Cell::Blank => Cell::Blank,
            Cell::Absent => Cell::Absent,
        },
        DefinitionKind::Range => match cells.trimmed(name) {
            Cell::Value(t) => checked(cells, parse_range(&t)),
            Cell::Blank => Cell::Blank,
            Cell::Absent => Cell::Absent,
        },
        DefinitionKind::Text => match cells.trimmed(name) {
            Cell::Value(t) if t.chars().count() > MAX_TEXT => {
                checked(cells, Err(format!("at most {MAX_TEXT} characters")))
            }
            Cell::Value(t) => Cell::Value(AttributeValue::Text(t)),
            Cell::Blank => Cell::Blank,
            Cell::Absent => Cell::Absent,
        },
        DefinitionKind::Select => match cells.trimmed(name) {
            Cell::Value(t) => {
                // A value removed from the options afterwards stays while it is unchanged.
                let kept = matches!(stored, Some(AttributeValue::Text(s)) if *s == t);
                if kept || definition.options.iter().any(|o| o.value == t) {
                    Cell::Value(AttributeValue::Text(t))
                } else {
                    let options: Vec<&str> = definition
                        .options
                        .iter()
                        .map(|o| o.value.as_str())
                        .collect();
                    checked(
                        cells,
                        Err(format!(
                            "{t:?} is not one of the options ({})",
                            options.join(", ")
                        )),
                    )
                }
            }
            Cell::Blank => Cell::Blank,
            Cell::Absent => Cell::Absent,
        },
    }
}

/// An attribute as an export cell; a range is written `min..max`.
pub fn export_cell(value: Option<&AttributeValue>) -> CellValue {
    match value {
        None => CellValue::Empty,
        Some(AttributeValue::Number(d)) => CellValue::Number(d.normalize()),
        Some(AttributeValue::Boolean(b)) => CellValue::Bool(*b),
        Some(AttributeValue::Text(t)) => CellValue::text(t),
        Some(AttributeValue::Range { min, max }) => {
            CellValue::text(format!("{}..{}", min.normalize(), max.normalize()))
        }
    }
}

/// The attributes of `ids`, per product.
pub async fn load(conn: &mut PgConnection, ids: &[Uuid]) -> AppResult<HashMap<Uuid, Stored>> {
    #[allow(clippy::type_complexity)]
    let rows: Vec<(
        Uuid,
        String,
        String,
        Option<Decimal>,
        Option<String>,
        Option<bool>,
        Option<Decimal>,
        Option<Decimal>,
    )> = sqlx::query_as(
        "SELECT product_id, key, kind, value_number, value_text, value_bool, value_min, value_max
         FROM products.product_attributes WHERE product_id = ANY($1)",
    )
    .bind(ids)
    .fetch_all(conn)
    .await?;
    let mut out: HashMap<Uuid, Stored> = HashMap::new();
    for (id, key, kind, number, text, boolean, min, max) in rows {
        let value = match kind.as_str() {
            "number" => AttributeValue::Number(number.unwrap_or_default()),
            "boolean" => AttributeValue::Boolean(boolean.unwrap_or_default()),
            "range" => AttributeValue::Range {
                min: min.unwrap_or_default(),
                max: max.unwrap_or_default(),
            },
            _ => AttributeValue::Text(text.unwrap_or_default()),
        };
        out.entry(id).or_default().insert(key, value);
    }
    Ok(out)
}

/// How a cell of a definition is written, for the mapping screen.
fn hint(definition: &AttributeDefinition) -> String {
    let unit = definition
        .unit
        .as_deref()
        .filter(|u| !u.is_empty())
        .map(|u| format!(" ({u})"))
        .unwrap_or_default();
    match definition.kind {
        DefinitionKind::Number => format!("number{unit}"),
        DefinitionKind::Range => format!("min..max{unit}"),
        DefinitionKind::Boolean => "true/false".into(),
        DefinitionKind::Text => "text".into(),
        DefinitionKind::Select => definition
            .options
            .iter()
            .map(|o| o.value.as_str())
            .collect::<Vec<_>>()
            .join(" | "),
    }
}

/// The attribute columns a file of the company may have.
pub async fn family(conn: &mut PgConnection, company_id: Uuid) -> AppResult<ColumnFamily> {
    let definitions = active_for_scope(conn, company_id, "product").await?;
    Ok(ColumnFamily {
        prefix: ATTR.to_string(),
        members: definitions
            .iter()
            // Only keys a column name can carry (definitions are snake_case already).
            .filter(|d| import::family_key(&column(&d.key), ATTR).is_some())
            .map(|d| FamilyMember {
                key: d.key.clone(),
                label: d.label.clone(),
                hint: hint(d),
            })
            .collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dec(s: &str) -> Decimal {
        s.parse().unwrap()
    }

    #[test]
    fn a_range_is_written_min_dots_max() {
        assert_eq!(
            parse_range("300..600"),
            Ok(AttributeValue::Range {
                min: dec("300"),
                max: dec("600")
            })
        );
        assert_eq!(
            parse_range(" 0,5 .. 1,5 "),
            Ok(AttributeValue::Range {
                min: dec("0.5"),
                max: dec("1.5")
            })
        );
        assert!(parse_range("300").is_err());
        assert!(parse_range("600..300").is_err());
        assert!(parse_range("a..b").is_err());
    }

    #[test]
    fn export_cells_are_typed_and_a_range_reads_back() {
        let range = AttributeValue::Range {
            min: dec("300.00"),
            max: dec("600"),
        };
        let CellValue::Text(shown) = export_cell(Some(&range)) else {
            panic!("a range is a text cell");
        };
        assert_eq!(shown, "300..600");
        assert_eq!(parse_range(&shown).unwrap(), range);
        assert_eq!(
            export_cell(Some(&AttributeValue::Number(dec("0.5500")))),
            CellValue::Number(dec("0.55"))
        );
        assert_eq!(export_cell(None), CellValue::Empty);
    }
}
