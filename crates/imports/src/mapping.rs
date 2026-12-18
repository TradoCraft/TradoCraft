//! Column mappings: which file column feeds which field of the entity. The rules live here once;
//! saving a mapping and starting a job both validate through [`validate`].

use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use tradocraft_core::import::{
    clean_date_format, clean_filters, clean_lookup, clean_translate, is_known_field,
    ColumnTransform, ImportEntity, Lookup, MatchOn, RowFilter, Transform, Translate, EXTERNAL_ID,
    EXTERNAL_SOURCE,
};
use tradocraft_core::AppError;
use utoipa::ToSchema;

/// Longest name of a saved mapping, in characters.
pub const MAX_NAME: usize = 100;
/// Longest file column name accepted in a mapping, in characters.
pub const MAX_COLUMN: usize = 200;

/// Longest fixed value accepted in a mapping, in characters.
pub const MAX_VALUE: usize = 1000;

/// One field of a mapping, fed by a file column (`column`) or by a fixed value that every row
/// gets (`value`, read like a text cell of the file): exactly one of the two. File columns are
/// compared trimmed and case-insensitively. The old shape `{column, field}` is a pair with a
/// column.
///
/// A pair with a `column` may change the cells before the entity reads them (ADR 0119): at most
/// one of `translate`, `date_format` and `lookup`. A pair with a fixed `value` takes none.
/// Older editors can omit transforms when saving. Upgrade before editing these mappings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct ColumnPair {
    /// The column as the file names it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub column: Option<String>,
    /// A fixed value for the field in every row, e.g. a date or the code of a list.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
    /// The entity's field it feeds.
    pub field: String,
    /// Replaces the cells of `column` that match an entry (e.g. a code by a number of days).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub translate: Option<Translate>,
    /// How `column` writes dates, e.g. `DD/MM/YYYY`; the cells are rewritten as `YYYY-MM-DD`.
    /// Tokens: `YYYY`, `YY` (00-69 is 20xx, 70-99 is 19xx), `MM`, `M`, `DD`, `D`, separators, and
    /// `[time]` at the end to allow and drop a time of day.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub date_format: Option<String>,
    /// The cells of `column` are ids another system gave to records of `entity`; they become the
    /// keys of those records.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lookup: Option<Lookup>,
}

impl ColumnPair {
    /// A pair that feeds `field` from the file column `column`.
    pub fn column(column: impl Into<String>, field: impl Into<String>) -> Self {
        ColumnPair {
            column: Some(column.into()),
            value: None,
            field: field.into(),
            translate: None,
            date_format: None,
            lookup: None,
        }
    }

    /// A pair that gives `field` the fixed `value`.
    pub fn value(value: impl Into<String>, field: impl Into<String>) -> Self {
        ColumnPair {
            column: None,
            value: Some(value.into()),
            field: field.into(),
            translate: None,
            date_format: None,
            lookup: None,
        }
    }
}

/// Checks a mapping against the entity and returns it with the file column names trimmed: at least
/// one pair, every field a column of the entity (or, for an entity with external references, one
/// of the reserved fields `external_id` and `external_source`, which go together), no field twice,
/// no file column twice (trimmed, case-insensitive), no blank or overlong file column, and each
/// pair either a column or a value that is not blank and not overlong.
pub fn validate(
    entity: &ImportEntity,
    columns: &[ColumnPair],
) -> Result<Vec<ColumnPair>, AppError> {
    if columns.is_empty() {
        return Err(AppError::Validation(
            "a mapping needs at least one column".into(),
        ));
    }
    let known = entity.fields();
    let known: Vec<&str> = known.iter().map(String::as_str).collect();
    let mut fields = HashSet::new();
    let mut files = HashSet::new();
    let mut clean = Vec::with_capacity(columns.len());
    for pair in columns {
        if !is_known_field(&known, &pair.field) {
            return Err(AppError::Validation(format!(
                "'{}' is not a field of {}",
                pair.field,
                entity.describe().key
            )));
        }
        if !fields.insert(pair.field.as_str()) {
            return Err(AppError::Validation(format!(
                "the field '{}' is mapped twice",
                pair.field
            )));
        }
        match (&pair.column, &pair.value) {
            (Some(column), None) => {
                let column = column.trim();
                if column.is_empty() {
                    return Err(AppError::Validation(
                        "a file column name must not be blank".into(),
                    ));
                }
                if column.chars().count() > MAX_COLUMN {
                    return Err(AppError::Validation(format!(
                        "a file column name is longer than {MAX_COLUMN} characters"
                    )));
                }
                if !files.insert(column.to_lowercase()) {
                    return Err(AppError::Validation(format!(
                        "the file column '{column}' is mapped twice"
                    )));
                }
                let mut cleaned = ColumnPair::column(column, pair.field.clone());
                clean_transform(pair, &mut cleaned)?;
                clean.push(cleaned);
            }
            (None, Some(value)) => {
                if pair.translate.is_some() || pair.date_format.is_some() || pair.lookup.is_some() {
                    return Err(AppError::Validation(format!(
                        "the fixed value of '{}' cannot be transformed; transforms belong to file columns",
                        pair.field
                    )));
                }
                if value.trim().is_empty() {
                    return Err(AppError::Validation(format!(
                        "the fixed value of '{}' must not be blank",
                        pair.field
                    )));
                }
                if value.chars().count() > MAX_VALUE {
                    return Err(AppError::Validation(format!(
                        "the fixed value of '{}' is longer than {MAX_VALUE} characters",
                        pair.field
                    )));
                }
                clean.push(ColumnPair::value(value.clone(), pair.field.clone()));
            }
            _ => {
                return Err(AppError::Validation(format!(
                    "the field '{}' needs either a file column or a fixed value",
                    pair.field
                )))
            }
        }
    }
    match (
        fields.contains(EXTERNAL_ID),
        fields.contains(EXTERNAL_SOURCE),
    ) {
        (true, false) => Err(AppError::Validation(format!(
            "'{EXTERNAL_ID}' needs '{EXTERNAL_SOURCE}' (a file column or a fixed value)"
        ))),
        (false, true) => Err(AppError::Validation(format!(
            "'{EXTERNAL_SOURCE}' is only used together with '{EXTERNAL_ID}'"
        ))),
        _ => Ok(clean),
    }
}

/// Checks the transform of a pair and copies the cleaned one to `into`: at most one of
/// `translate`/`lookup`, `date_format` alone, a valid translation, pattern or lookup, and a lookup
/// into an entity that keeps external references.
fn clean_transform(pair: &ColumnPair, into: &mut ColumnPair) -> Result<(), AppError> {
    let field = &pair.field;
    let invalid = |what: &str, message: String| {
        AppError::Validation(format!("the {what} of '{field}': {message}"))
    };
    let count = [
        pair.translate.is_some(),
        pair.date_format.is_some(),
        pair.lookup.is_some(),
    ]
    .iter()
    .filter(|b| **b)
    .count();
    if count > 1 {
        return Err(AppError::Validation(format!(
            "the field '{field}' has more than one of translate, date_format and lookup; use one"
        )));
    }
    if let Some(t) = &pair.translate {
        into.translate = Some(clean_translate(t).map_err(|m| invalid("translation", m))?);
    }
    if let Some(p) = &pair.date_format {
        into.date_format = Some(clean_date_format(p).map_err(|m| invalid("date format", m))?);
    }
    if let Some(l) = &pair.lookup {
        let l = clean_lookup(l).map_err(|m| invalid("lookup", m))?;
        match crate::registry::entity(&l.entity) {
            None => {
                return Err(invalid(
                    "lookup",
                    format!("'{}' is not an importable entity", l.entity),
                ))
            }
            Some(target) if !target.external_refs() => {
                return Err(invalid(
                    "lookup",
                    format!("{} does not keep external references", l.entity),
                ))
            }
            Some(_) => {}
        }
        into.lookup = Some(l);
    }
    Ok(())
}

/// The value transforms of a validated mapping, for [`tradocraft_core::import::bind_with_transforms`].
pub fn to_transforms(columns: &[ColumnPair]) -> Vec<ColumnTransform> {
    columns
        .iter()
        .filter_map(|c| {
            let column = c.column.clone()?;
            let transform = match (&c.translate, &c.date_format, &c.lookup) {
                (Some(t), _, _) => Transform::Translate(t.clone()),
                (_, Some(p), _) => Transform::Date(p.clone()),
                (_, _, Some(l)) => Transform::Lookup(l.clone()),
                _ => return None,
            };
            Some(ColumnTransform { column, transform })
        })
        .collect()
}

/// Checks how a run or a saved mapping matches rows (ADR 0103): matching on external ids needs an
/// entity with external references and, when a mapping is given, `external_id` in it.
pub fn validate_match_on(
    entity: &ImportEntity,
    columns: Option<&[ColumnPair]>,
    match_on: MatchOn,
) -> Result<(), AppError> {
    if match_on == MatchOn::Key {
        return Ok(());
    }
    if !entity.external_refs() {
        return Err(AppError::Validation(format!(
            "{} cannot be matched on {EXTERNAL_ID}",
            entity.describe().key
        )));
    }
    match columns {
        Some(columns) if !columns.iter().any(|c| c.field == EXTERNAL_ID) => {
            Err(AppError::Validation(format!(
                "matching on {EXTERNAL_ID} needs the field '{EXTERNAL_ID}' in the mapping"
            )))
        }
        _ => Ok(()),
    }
}

/// Checks the conditions that skip rows ([`clean_filters`]) and returns them with the file column
/// names trimmed. Whether the file has the columns is checked when the job reads it.
pub fn validate_filters(filters: &[RowFilter]) -> Result<Vec<RowFilter>, AppError> {
    clean_filters(filters).map_err(AppError::Validation)
}

/// The name of a saved mapping, trimmed; blank or overlong names are refused.
pub fn clean_name(name: &str) -> Result<String, AppError> {
    let name = name.trim();
    if name.is_empty() {
        return Err(AppError::Validation("the mapping needs a name".into()));
    }
    if name.chars().any(char::is_control) {
        return Err(AppError::Validation(
            "the name contains a control character".into(),
        ));
    }
    if name.chars().count() > MAX_NAME {
        return Err(AppError::Validation(format!(
            "the name is longer than {MAX_NAME} characters"
        )));
    }
    Ok(name.to_string())
}

/// `(a, b)` string pairs as the format layer takes them.
pub type Pairs = Vec<(String, String)>;

/// The pairs as the format layer binds them: `(file column, field)` tuples and `(field, value)`
/// fixed values.
pub fn to_pairs(columns: &[ColumnPair]) -> (Pairs, Pairs) {
    let mut pairs = Vec::new();
    let mut fixed = Vec::new();
    for c in columns {
        match (&c.column, &c.value) {
            (Some(column), _) => pairs.push((column.clone(), c.field.clone())),
            (None, Some(value)) => fixed.push((c.field.clone(), value.clone())),
            (None, None) => {}
        }
    }
    (pairs, fixed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registry::entity;

    fn pair(column: &str, field: &str) -> ColumnPair {
        ColumnPair::column(column, field)
    }

    fn message(r: Result<Vec<ColumnPair>, AppError>) -> String {
        r.unwrap_err().to_string()
    }

    #[test]
    fn a_mapping_is_checked_against_the_entity() {
        let customers = entity("customers").unwrap();
        let ok = validate(
            &customers,
            &[pair("  Klantnr ", "code"), pair("Naam", "name")],
        )
        .unwrap();
        assert_eq!(ok[0], pair("Klantnr", "code"));
        assert!(message(validate(&customers, &[])).contains("at least one"));
        assert!(message(validate(&customers, &[pair("A", "nope")])).contains("not a field"));
        assert!(message(validate(&customers, &[pair("  ", "code")])).contains("blank"));
        assert!(message(validate(
            &customers,
            &[pair("A", "code"), pair("B", "code")]
        ))
        .contains("mapped twice"));
        assert!(message(validate(
            &customers,
            &[pair("Name ", "code"), pair(" name", "name")]
        ))
        .contains("file column 'name' is mapped twice"));
        assert!(
            message(validate(&customers, &[pair(&"x".repeat(201), "code")])).contains("longer")
        );
    }

    #[test]
    fn a_field_takes_a_column_or_a_fixed_value() {
        let prices = entity("zone_prices").unwrap();
        let ok = validate(
            &prices,
            &[
                pair("Article", "product_code"),
                ColumnPair::value("Z1", "zone"),
                ColumnPair::value(" 2027-01-01", "valid_from"),
            ],
        )
        .unwrap();
        // A value is kept as written: it is read like a text cell.
        assert_eq!(ok[2], ColumnPair::value(" 2027-01-01", "valid_from"));
        let (pairs, fixed) = to_pairs(&ok);
        assert_eq!(pairs, [("Article".to_string(), "product_code".to_string())]);
        assert_eq!(fixed.len(), 2);
        let neither = ColumnPair {
            column: None,
            value: None,
            field: "zone".into(),
            ..pair("", "zone")
        };
        assert!(message(validate(&prices, &[neither])).contains("either"));
        let both = ColumnPair {
            column: Some("Zone".into()),
            value: Some("Z1".into()),
            field: "zone".into(),
            ..pair("", "zone")
        };
        assert!(message(validate(&prices, &[both])).contains("either"));
        assert!(message(validate(&prices, &[ColumnPair::value("  ", "zone")])).contains("blank"));
        assert!(message(validate(
            &prices,
            &[ColumnPair::value("x".repeat(MAX_VALUE + 1), "zone")]
        ))
        .contains("longer"));
        assert!(message(validate(
            &prices,
            &[pair("Zone", "zone"), ColumnPair::value("Z1", "zone")]
        ))
        .contains("mapped twice"));
    }

    #[test]
    fn the_old_shape_still_reads_and_a_pair_writes_only_what_it_has() {
        let old: ColumnPair =
            serde_json::from_value(serde_json::json!({"column": "Naam", "field": "name"})).unwrap();
        assert_eq!(old, pair("Naam", "name"));
        assert_eq!(
            serde_json::to_value(ColumnPair::value("Z1", "zone")).unwrap(),
            serde_json::json!({"value": "Z1", "field": "zone"})
        );
        assert_eq!(
            serde_json::to_value(pair("A", "code")).unwrap(),
            serde_json::json!({"column": "A", "field": "code"})
        );
    }

    #[test]
    fn per_language_fields_are_known() {
        let products = entity("products").unwrap();
        assert!(validate(&products, &[pair("Naam FR", "name_fr")]).is_ok());
        assert!(message(validate(&products, &[pair("X", "name_xx")])).contains("not a field"));
    }

    #[test]
    fn external_references_are_fields_of_the_entities_that_keep_them() {
        let products = entity("products").unwrap();
        let ok = validate(
            &products,
            &[
                pair("Article", "code"),
                pair("Old id", EXTERNAL_ID),
                ColumnPair::value("legacy", EXTERNAL_SOURCE),
            ],
        )
        .unwrap();
        assert_eq!(ok.len(), 3);
        // Both or neither.
        assert!(
            message(validate(&products, &[pair("Old id", EXTERNAL_ID)])).contains(EXTERNAL_SOURCE)
        );
        assert!(message(validate(
            &products,
            &[ColumnPair::value("legacy", EXTERNAL_SOURCE)]
        ))
        .contains("only used together"));
        // An entity without references does not know the fields.
        let prices = entity("zone_prices").unwrap();
        assert!(message(validate(
            &prices,
            &[
                pair("Old id", EXTERNAL_ID),
                ColumnPair::value("legacy", EXTERNAL_SOURCE)
            ]
        ))
        .contains("not a field"));
    }

    #[test]
    fn matching_on_external_ids_needs_the_field_and_an_entity_that_keeps_them() {
        let products = entity("products").unwrap();
        let with = [
            pair("Old id", EXTERNAL_ID),
            ColumnPair::value("legacy", EXTERNAL_SOURCE),
        ];
        let without = [pair("Article", "code")];
        assert!(validate_match_on(&products, Some(&with), MatchOn::ExternalId).is_ok());
        assert!(validate_match_on(&products, None, MatchOn::ExternalId).is_ok());
        assert!(
            validate_match_on(&products, Some(&without), MatchOn::ExternalId)
                .unwrap_err()
                .to_string()
                .contains("needs the field")
        );
        assert!(validate_match_on(&products, Some(&without), MatchOn::Key).is_ok());
        let prices = entity("zone_prices").unwrap();
        assert!(validate_match_on(&prices, None, MatchOn::ExternalId).is_err());
        assert!(validate_match_on(&prices, None, MatchOn::Key).is_ok());
    }

    #[test]
    fn names_are_trimmed_and_bounded() {
        assert_eq!(clean_name("  Old ERP ").unwrap(), "Old ERP");
        assert!(clean_name("   ").is_err());
        assert!(clean_name(&"n".repeat(MAX_NAME + 1)).is_err());
        assert!(clean_name(&"n".repeat(MAX_NAME)).is_ok());
    }

    fn with(mut p: ColumnPair, f: impl FnOnce(&mut ColumnPair)) -> ColumnPair {
        f(&mut p);
        p
    }

    fn translation() -> Translate {
        Translate {
            values: vec![tradocraft_core::import::TranslateEntry {
                from: " A ".into(),
                to: "30".into(),
            }],
            otherwise: Default::default(),
        }
    }

    fn lookup(entity: &str) -> Lookup {
        Lookup {
            entity: entity.into(),
            source: " legacy ".into(),
        }
    }

    #[test]
    fn transforms_are_checked_and_cleaned() {
        let customers = entity("customers").unwrap();
        let ok = validate(
            &customers,
            &[
                with(pair("Terms", "payment_terms_days"), |p| {
                    p.translate = Some(translation())
                }),
                with(pair("Since", "vat_number"), |p| {
                    p.date_format = Some(" DD/MM/YYYY ".into())
                }),
                with(pair("Parent", "city"), |p| {
                    p.lookup = Some(lookup(" customers "))
                }),
            ],
        )
        .unwrap();
        assert_eq!(ok[0].translate.as_ref().unwrap().values[0].from, "A");
        assert_eq!(ok[1].date_format.as_deref(), Some("DD/MM/YYYY"));
        let l = ok[2].lookup.as_ref().unwrap();
        assert_eq!(
            (l.entity.as_str(), l.source.as_str()),
            ("customers", "legacy")
        );
        assert_eq!(to_transforms(&ok).len(), 3);
        // Pairs without a transform write the old shape.
        assert_eq!(
            serde_json::to_value(pair("A", "code")).unwrap(),
            serde_json::json!({"column": "A", "field": "code"})
        );
    }

    #[test]
    fn transforms_are_refused_where_they_make_no_sense() {
        let contacts = entity("contacts").unwrap();
        let two = with(pair("A", "customer_code"), |p| {
            p.translate = Some(translation());
            p.lookup = Some(lookup("customers"));
        });
        assert!(message(validate(&contacts, &[two])).contains("more than one"));
        let two = with(pair("A", "customer_code"), |p| {
            p.translate = Some(translation());
            p.date_format = Some("DD/MM/YYYY".into());
        });
        assert!(message(validate(&contacts, &[two])).contains("more than one"));
        let bad = with(pair("A", "customer_code"), |p| {
            p.date_format = Some("dd/mm".into())
        });
        assert!(message(validate(&contacts, &[bad])).contains("date format"));
        let fixed = with(ColumnPair::value("x", "customer_code"), |p| {
            p.translate = Some(translation())
        });
        assert!(message(validate(&contacts, &[fixed])).contains("cannot be transformed"));
        let no_refs = with(pair("A", "customer_code"), |p| {
            p.lookup = Some(lookup("zone_prices"))
        });
        assert!(message(validate(&contacts, &[no_refs])).contains("external references"));
        let unknown = with(pair("A", "customer_code"), |p| {
            p.lookup = Some(lookup("nope"))
        });
        assert!(message(validate(&contacts, &[unknown])).contains("not an importable entity"));
        let empty = with(pair("A", "customer_code"), |p| {
            p.translate = Some(Translate {
                values: vec![],
                otherwise: Default::default(),
            })
        });
        assert!(message(validate(&contacts, &[empty])).contains("at least one entry"));
    }

    #[test]
    fn unknown_keys_of_a_pair_are_refused() {
        let r = serde_json::from_value::<ColumnPair>(
            serde_json::json!({"column": "A", "field": "code", "translte": {}}),
        );
        assert!(r.is_err());
        let ok: ColumnPair = serde_json::from_value(serde_json::json!({
            "column": "A", "field": "code",
            "translate": {"values": [{"from": "a", "to": "b"}], "otherwise": "error"},
        }))
        .unwrap();
        assert!(ok.translate.is_some());
    }
}
