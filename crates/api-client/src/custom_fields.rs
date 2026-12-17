//! Integrator-defined custom fields (`/api/v1/custom-field-definitions`,
//! `/api/v1/custom-fields/{entity}/{record_id}`, ADR 0118): the definitions an administrator
//! makes per company for customers, contacts, suppliers and products, and the values of a record.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::client::Client;
use crate::error::ApiError;

/// The records custom fields exist for (OpenAPI schema `CustomFieldEntity`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CustomFieldEntity {
    #[default]
    Customer,
    Contact,
    Supplier,
    Product,
}

impl CustomFieldEntity {
    pub const ALL: [CustomFieldEntity; 4] =
        [Self::Customer, Self::Contact, Self::Supplier, Self::Product];

    /// The wire name (`customer`, `contact`, ...).
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Customer => "customer",
            Self::Contact => "contact",
            Self::Supplier => "supplier",
            Self::Product => "product",
        }
    }
}

/// The kind of value a custom field holds (OpenAPI schema `CustomFieldKind`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CustomFieldKind {
    #[default]
    Text,
    Number,
    Boolean,
    Date,
    Choice,
}

impl CustomFieldKind {
    pub const ALL: [CustomFieldKind; 5] = [
        Self::Text,
        Self::Number,
        Self::Boolean,
        Self::Date,
        Self::Choice,
    ];

    /// The wire name (`text`, `number`, ...).
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Text => "text",
            Self::Number => "number",
            Self::Boolean => "boolean",
            Self::Date => "date",
            Self::Choice => "choice",
        }
    }
}

/// One option of a `choice` field (OpenAPI schema `ChoiceOption`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChoiceOption {
    /// What is stored.
    pub value: String,
    /// What a person sees, by ISO 639-1 language code; may be empty (the value is shown).
    #[serde(default)]
    pub labels: BTreeMap<String, String>,
}

/// A custom field definition (OpenAPI schema `CustomFieldDefinition`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CustomFieldDefinition {
    pub id: Uuid,
    pub entity: CustomFieldEntity,
    pub key: String,
    /// By ISO 639-1 language code; at least one.
    pub labels: BTreeMap<String, String>,
    pub kind: CustomFieldKind,
    pub options: Vec<ChoiceOption>,
    pub sort_order: i32,
    pub active: bool,
}

/// Create/replace body of a definition (OpenAPI schema `CustomFieldDefinitionInput`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CustomFieldDefinitionInput {
    pub entity: CustomFieldEntity,
    pub key: String,
    pub labels: BTreeMap<String, String>,
    pub kind: CustomFieldKind,
    /// At least one for `choice`, none for the other kinds.
    #[serde(default)]
    pub options: Vec<ChoiceOption>,
    #[serde(default)]
    pub sort_order: i32,
    #[serde(default = "default_true")]
    pub active: bool,
}

fn default_true() -> bool {
    true
}

/// The custom values of a record (OpenAPI schema `CustomFieldValues`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CustomFieldValues {
    pub entity: CustomFieldEntity,
    pub record_id: Uuid,
    /// `{key: value}`: text, date and choice as strings, number as a decimal string, boolean as
    /// a boolean.
    pub values: serde_json::Value,
    /// 0 while the record has no values; send it back as `expected_version`.
    pub version: i64,
}

/// Body of a change of custom values (OpenAPI schema `CustomFieldValuesInput`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CustomFieldValuesInput {
    /// The keys to change; null or an empty string clears a key.
    pub values: serde_json::Value,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected_version: Option<i64>,
}

#[derive(Serialize)]
struct EntityQuery {
    #[serde(skip_serializing_if = "Option::is_none")]
    entity: Option<CustomFieldEntity>,
}

impl Client {
    /// The definitions of the company (`GET /api/v1/custom-field-definitions`), of one entity or,
    /// without, of every entity the caller may read; retired ones included.
    pub async fn list_custom_field_definitions(
        &self,
        entity: Option<CustomFieldEntity>,
    ) -> Result<Vec<CustomFieldDefinition>, ApiError> {
        self.get_json("/api/v1/custom-field-definitions", &EntityQuery { entity })
            .await
    }

    /// Adds a definition (`POST /api/v1/custom-field-definitions`, `custom_fields.admin`).
    pub async fn create_custom_field_definition(
        &self,
        req: &CustomFieldDefinitionInput,
    ) -> Result<CustomFieldDefinition, ApiError> {
        self.post_json("/api/v1/custom-field-definitions", req)
            .await
    }

    /// Replaces a definition (`PUT /api/v1/custom-field-definitions/{id}`); 409 when the entity,
    /// key or kind of one in use would change.
    pub async fn update_custom_field_definition(
        &self,
        id: Uuid,
        req: &CustomFieldDefinitionInput,
    ) -> Result<CustomFieldDefinition, ApiError> {
        self.put_json(&format!("/api/v1/custom-field-definitions/{id}"), req)
            .await
    }

    /// Deletes a definition (`DELETE /api/v1/custom-field-definitions/{id}`); 409 while in use.
    pub async fn delete_custom_field_definition(&self, id: Uuid) -> Result<(), ApiError> {
        self.delete_empty(&format!("/api/v1/custom-field-definitions/{id}"))
            .await
    }

    /// The custom values of a record (`GET /api/v1/custom-fields/{entity}/{record_id}`).
    pub async fn get_custom_field_values(
        &self,
        entity: CustomFieldEntity,
        record_id: Uuid,
    ) -> Result<CustomFieldValues, ApiError> {
        self.get_json(
            &format!("/api/v1/custom-fields/{}/{record_id}", entity.as_str()),
            &(),
        )
        .await
    }

    /// Sets and clears custom values (`PUT /api/v1/custom-fields/{entity}/{record_id}`); 409
    /// `record_changed` when `expected_version` is old.
    pub async fn put_custom_field_values(
        &self,
        entity: CustomFieldEntity,
        record_id: Uuid,
        req: &CustomFieldValuesInput,
    ) -> Result<CustomFieldValues, ApiError> {
        self.put_json(
            &format!("/api/v1/custom-fields/{}/{record_id}", entity.as_str()),
            req,
        )
        .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_round_trip() {
        for e in CustomFieldEntity::ALL {
            assert_eq!(serde_json::to_value(e).unwrap(), e.as_str());
        }
        for k in CustomFieldKind::ALL {
            assert_eq!(serde_json::to_value(k).unwrap(), k.as_str());
        }
    }

    #[test]
    fn an_input_defaults_to_active_and_the_values_body_skips_the_version() {
        let i: CustomFieldDefinitionInput = serde_json::from_str(
            r#"{"entity":"product","key":"max_weight","labels":{"en":"Max"},"kind":"number"}"#,
        )
        .unwrap();
        assert!(i.active && i.options.is_empty());
        let body = CustomFieldValuesInput {
            values: serde_json::json!({"max_weight": "12.5"}),
            expected_version: None,
        };
        assert_eq!(
            serde_json::to_string(&body).unwrap(),
            r#"{"values":{"max_weight":"12.5"}}"#
        );
    }
}
