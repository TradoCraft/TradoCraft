//! Knowledge Base admin extensions: category updates/delete, Document Library,
//! entry image upload/delete, version history + restore, and tags.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::client::Client;
use crate::customer_details::encode_segment;
use crate::error::ApiError;
use crate::kb::{KbCategory, KbCategoryName, KbEntry, KbEntryText};
use crate::portal::FileInfo;

/// Update payload for `PUT /api/v1/kb/categories/{id}` (OpenAPI schema `CategoryInput`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct KbCategoryInput {
    pub names: Vec<KbCategoryName>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent_id: Option<Uuid>,
    #[serde(default)]
    pub sort_order: i32,
    #[serde(default)]
    pub active: bool,
}

/// Library document metadata (OpenAPI schema `Document`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KbDocument {
    pub id: Uuid,
    pub title: String,
    pub kind: String,
    pub keywords: Vec<String>,
    pub product_codes: Vec<String>,
}

/// Create payload for `POST /api/v1/kb/documents` (OpenAPI schema `DocumentInput`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KbDocumentInput {
    pub title: String,
    pub kind: String,
    #[serde(default)]
    pub keywords: Vec<String>,
    #[serde(default)]
    pub product_codes: Vec<String>,
}

/// PDF variant inside [`KbDocumentDetail`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KbDocumentPdf {
    pub language: String,
    pub revision: i32,
    #[serde(default)]
    pub published: bool,
    #[serde(default)]
    pub customer_shareable: bool,
    #[serde(default)]
    pub published_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub filename: Option<String>,
    #[serde(default)]
    pub is_draft: Option<bool>,
}

/// Full document detail (OpenAPI schema `DocumentDetail`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KbDocumentDetail {
    pub document: KbDocument,
    pub pdfs: Vec<KbDocumentPdf>,
}

/// Entry version snapshot (OpenAPI schema `EntryVersion`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KbEntryVersion {
    pub version: i32,
    pub edited_at: DateTime<Utc>,
    #[serde(default)]
    pub editor_id: Option<Uuid>,
    #[serde(default)]
    pub editor_name: Option<String>,
    #[serde(default)]
    pub restored_from: Option<i32>,
    pub texts: Vec<KbEntryText>,
}

impl Client {
    pub async fn create_kb_category(&self, req: &KbCategoryInput) -> Result<KbCategory, ApiError> {
        self.post_json("/api/v1/kb/categories", req).await
    }

    pub async fn update_kb_category(
        &self,
        id: Uuid,
        req: &KbCategoryInput,
    ) -> Result<KbCategory, ApiError> {
        self.put_json(&format!("/api/v1/kb/categories/{id}"), req)
            .await
    }

    pub async fn delete_kb_category(&self, id: Uuid) -> Result<(), ApiError> {
        self.delete_empty(&format!("/api/v1/kb/categories/{id}"))
            .await
    }

    pub async fn list_kb_tags(&self) -> Result<Vec<String>, ApiError> {
        self.get_json("/api/v1/kb/tags", &()).await
    }

    pub async fn list_kb_documents(&self, q: Option<&str>) -> Result<Vec<KbDocument>, ApiError> {
        let params: Vec<(&str, String)> = q.map(|s| vec![("q", s.to_string())]).unwrap_or_default();
        self.get_json("/api/v1/kb/documents", &params).await
    }

    /// Documents with a published PDF that may go to customers.
    pub async fn list_customer_kb_documents(&self) -> Result<Vec<KbDocument>, ApiError> {
        self.get_json("/api/v1/kb/documents", &[("customer_shareable", true)])
            .await
    }

    pub async fn create_kb_document(&self, req: &KbDocumentInput) -> Result<KbDocument, ApiError> {
        self.post_json("/api/v1/kb/documents", req).await
    }

    pub async fn get_kb_document(&self, id: Uuid) -> Result<KbDocumentDetail, ApiError> {
        self.get_json(&format!("/api/v1/kb/documents/{id}"), &())
            .await
    }

    pub async fn upload_kb_document_draft(
        &self,
        id: Uuid,
        language: &str,
        filename: &str,
        bytes: Vec<u8>,
    ) -> Result<(), ApiError> {
        self.put_bytes_with_query_empty(
            &format!(
                "/api/v1/kb/documents/{id}/draft/{language}",
                language = encode_segment(language)
            ),
            &[("filename", filename)],
            "application/pdf",
            bytes,
        )
        .await
    }

    pub async fn publish_kb_document(&self, id: Uuid) -> Result<(), ApiError> {
        self.post_empty(&format!("/api/v1/kb/documents/{id}/publish"))
            .await
    }

    pub async fn set_kb_document_customer_sharing(
        &self,
        id: Uuid,
        revision: i32,
        customer_shareable: bool,
    ) -> Result<(), ApiError> {
        self.put_json_empty(
            &format!("/api/v1/kb/documents/{id}/revisions/{revision}/customer-sharing"),
            &serde_json::json!({ "customer_shareable": customer_shareable }),
        )
        .await
    }

    pub async fn download_kb_document_revision_pdf(
        &self,
        id: Uuid,
        revision: i32,
        language: &str,
    ) -> Result<Vec<u8>, ApiError> {
        self.get_bytes(&format!(
            "/api/v1/kb/documents/{id}/revisions/{revision}/{language}",
            language = encode_segment(language)
        ))
        .await
    }

    pub async fn upload_kb_entry_image(
        &self,
        entry_id: Uuid,
        filename: &str,
        content_type: &str,
        bytes: Vec<u8>,
    ) -> Result<FileInfo, ApiError> {
        self.post_bytes_with_content_type(
            &format!("/api/v1/kb/entries/{entry_id}/images"),
            &[("filename", filename)],
            content_type,
            bytes,
        )
        .await
    }

    pub async fn delete_kb_entry_image(
        &self,
        entry_id: Uuid,
        file_id: Uuid,
    ) -> Result<(), ApiError> {
        self.delete_empty(&format!("/api/v1/kb/entries/{entry_id}/images/{file_id}"))
            .await
    }

    pub async fn list_kb_entry_versions(
        &self,
        entry_id: Uuid,
    ) -> Result<Vec<KbEntryVersion>, ApiError> {
        self.get_json(&format!("/api/v1/kb/entries/{entry_id}/versions"), &())
            .await
    }

    pub async fn restore_kb_entry_version(
        &self,
        entry_id: Uuid,
        version: i32,
    ) -> Result<KbEntry, ApiError> {
        self.post_json(
            &format!("/api/v1/kb/entries/{entry_id}/versions/{version}/restore"),
            &(),
        )
        .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_document_input() {
        let doc = KbDocumentInput {
            title: "Manual X".into(),
            kind: "manual".into(),
            keywords: vec!["pump".into()],
            product_codes: vec!["P-100".into()],
        };
        let v = serde_json::to_value(&doc).unwrap();
        assert_eq!(v["title"], "Manual X");
        assert_eq!(v["kind"], "manual");
    }
}
