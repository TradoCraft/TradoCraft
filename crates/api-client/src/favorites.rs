//! Quotation favorites DTOs and endpoints (`/api/v1/favorites`).

use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::client::Client;
use crate::customer_details::encode_segment;
use crate::error::ApiError;
use crate::sales::PercentBase;

/// Summary row returned by `GET /api/v1/favorites` (OpenAPI schema `FavoriteSummary`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FavoriteSummary {
    pub id: Uuid,
    pub name: String,
    pub main_product_id: Uuid,
    pub main_product_code: String,
    pub main_product_name: String,
    pub main_product_active: bool,
    pub option_count: i64,
    pub languages: Vec<String>,
    pub updated_at: DateTime<Utc>,
}

/// Localized remark on a favorite item (OpenAPI schema `FavoriteRemark`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FavoriteRemark {
    pub language: String,
    pub text: String,
}

/// Item inside a [`Favorite`] (OpenAPI schema `FavoriteItem`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FavoriteItem {
    pub id: Uuid,
    pub position: i32,
    pub product_id: Uuid,
    pub product_code: String,
    pub product_name: String,
    pub unit: String,
    pub product_active: bool,
    pub quantity: Decimal,
    #[serde(default)]
    pub section: Option<String>,
    #[serde(default)]
    pub comment: Option<String>,
    #[serde(default)]
    pub parent_position: Option<i32>,
    #[serde(default)]
    pub percent_of_parent: Option<Decimal>,
    #[serde(default)]
    pub percent_base: Option<PercentBase>,
    pub production_remark: String,
    #[serde(default)]
    pub remarks: Vec<FavoriteRemark>,
}

/// Full favorite record (OpenAPI schema `Favorite`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Favorite {
    pub id: Uuid,
    pub name: String,
    pub created_by: Uuid,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub items: Vec<FavoriteItem>,
}

/// Item input inside [`FavoriteInput`] (OpenAPI schema `FavoriteItemInput`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FavoriteItemInput {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<Uuid>,
    pub product_id: Uuid,
    pub quantity: Decimal,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub section: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub comment: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent_position: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub percent_of_parent: Option<Decimal>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub percent_base: Option<PercentBase>,
    #[serde(default)]
    pub production_remark: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub remarks: Vec<FavoriteRemark>,
}

/// Create/update payload for favorites (OpenAPI schema `FavoriteInput`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FavoriteInput {
    pub name: String,
    pub items: Vec<FavoriteItemInput>,
}

/// Request payload for `PUT /api/v1/favorites/items/{item_id}/remarks/{language}`
/// (OpenAPI schema `FavoriteRemarkInput`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FavoriteRemarkInput {
    pub text: String,
    #[serde(default)]
    pub overwrite: bool,
}

/// Query parameters for `GET /api/v1/favorites`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct ListFavoritesParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub q: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<i64>,
}

impl Client {
    /// Lists saved favorites (`GET /api/v1/favorites`).
    pub async fn list_favorites(
        &self,
        params: &ListFavoritesParams,
    ) -> Result<Vec<FavoriteSummary>, ApiError> {
        self.get_json("/api/v1/favorites", params).await
    }

    /// Fetches a single favorite by ID (`GET /api/v1/favorites/{id}`).
    pub async fn get_favorite(&self, id: Uuid) -> Result<Favorite, ApiError> {
        self.get_json(&format!("/api/v1/favorites/{id}"), &()).await
    }

    /// Creates a new favorite (`POST /api/v1/favorites`).
    pub async fn create_favorite(&self, req: &FavoriteInput) -> Result<Favorite, ApiError> {
        self.post_json("/api/v1/favorites", req).await
    }

    /// Updates an existing favorite (`PUT /api/v1/favorites/{id}`).
    pub async fn update_favorite(
        &self,
        id: Uuid,
        req: &FavoriteInput,
    ) -> Result<Favorite, ApiError> {
        self.put_json(&format!("/api/v1/favorites/{id}"), req).await
    }

    /// Deletes a favorite (`DELETE /api/v1/favorites/{id}`).
    pub async fn delete_favorite(&self, id: Uuid) -> Result<(), ApiError> {
        self.delete_empty(&format!("/api/v1/favorites/{id}")).await
    }

    /// Updates a localized remark on a favorite item
    /// (`PUT /api/v1/favorites/items/{item_id}/remarks/{language}`).
    pub async fn update_favorite_item_remark(
        &self,
        item_id: Uuid,
        language: &str,
        req: &FavoriteRemarkInput,
    ) -> Result<Favorite, ApiError> {
        self.put_json(
            &format!(
                "/api/v1/favorites/items/{item_id}/remarks/{language}",
                language = encode_segment(language)
            ),
            req,
        )
        .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_favorite_input_and_remark() {
        let req = FavoriteInput {
            name: "Standard pump kit".to_string(),
            items: vec![FavoriteItemInput {
                id: None,
                product_id: Uuid::nil(),
                quantity: Decimal::from(2),
                section: None,
                comment: None,
                parent_position: None,
                percent_of_parent: None,
                percent_base: None,
                production_remark: "Check seals".to_string(),
                remarks: vec![FavoriteRemark {
                    language: "nl".to_string(),
                    text: "Standaard pompkit".to_string(),
                }],
            }],
        };
        let v = serde_json::to_value(&req).unwrap();
        assert_eq!(v["name"], "Standard pump kit");
        assert_eq!(v["items"][0]["quantity"], "2");
        assert!(v["items"][0].get("id").is_none());

        let rem = FavoriteRemarkInput {
            text: "Updated".to_string(),
            overwrite: true,
        };
        assert_eq!(serde_json::to_value(&rem).unwrap()["overwrite"], true);
    }
}
