//! Portal deep-parity extensions (repairs, KB, ticket attachments, priority requests,
//! profile updates, session sign-out) and unauthenticated CSAT / unsubscribe endpoints.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::client::Client;
use crate::customer_details::encode_segment;
use crate::error::ApiError;
use crate::portal::{
    FileInfo, KbLanguageParams, ListPublicKbEntriesParams, PortalProfile, ReaderCategory,
    ReaderEntry, ReaderSummary,
};
use crate::sales::PriorityRequest;

/// Profile update payload (`PUT /api/v1/portal/me`, OpenAPI schema `ProfileInput`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProfileInput {
    pub address_form: String,
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
}

/// Priority request payload (`POST /api/v1/portal/orders/{id}/priority-requests`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewPriorityRequest {
    pub priority: String,
    pub message: String,
}

/// Portal repair summary (`GET /api/v1/portal/repairs`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PortalRepair {
    pub id: Uuid,
    pub number: String,
    pub status: String,
    pub product_description: String,
    pub serial_number: String,
    pub fault_description: String,
    pub customer_reference: String,
    pub contact_name: String,
    pub photo_count: i64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Photo on a portal repair (`PortalPhoto`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PortalPhoto {
    pub id: Uuid,
    pub caption: String,
    pub filename: String,
    pub uploader_name: String,
    pub created_at: DateTime<Utc>,
}

/// Portal repair detail (`GET /api/v1/portal/repairs/{id}`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PortalRepairDetail {
    pub repair: PortalRepair,
    pub photos: Vec<PortalPhoto>,
}

/// Announce a repair (`POST /api/v1/portal/repairs`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnnounceRepair {
    #[serde(default)]
    pub product_description: String,
    #[serde(default)]
    pub serial_number: String,
    pub fault_description: String,
    #[serde(default)]
    pub customer_reference: String,
}

/// KB helpfulness vote (`PUT /api/v1/portal/kb/entries/{id}/vote`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KbVote {
    pub helpful: bool,
}

/// Public CSAT state (`GET /api/v1/csat/{token}`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CsatInfo {
    pub ticket_number: String,
    pub subject: String,
    pub company_name: String,
    pub language: String,
    pub state: String,
    #[serde(default)]
    pub rating: Option<String>,
}

/// CSAT submission (`POST /api/v1/csat/{token}`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CsatInput {
    pub rating: String,
    #[serde(default)]
    pub comment: String,
}

/// Public mailing unsubscribe info (`GET /api/v1/mailing-unsubscribe/{token}`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UnsubscribeInfo {
    pub company_name: String,
    pub email: String,
    pub language: String,
    pub unsubscribed: bool,
}

impl Client {
    pub async fn update_portal_profile(
        &self,
        req: &ProfileInput,
    ) -> Result<PortalProfile, ApiError> {
        self.put_json("/api/v1/portal/me", req).await
    }

    pub async fn delete_portal_session(&self) -> Result<(), ApiError> {
        self.delete_empty("/api/v1/portal/session").await
    }

    /// Ends every open session of the signed-in contact, this one included
    /// (`DELETE /api/v1/portal/sessions`).
    pub async fn delete_all_portal_sessions(&self) -> Result<(), ApiError> {
        self.delete_empty("/api/v1/portal/sessions").await
    }

    pub async fn request_portal_order_priority(
        &self,
        order_id: Uuid,
        req: &NewPriorityRequest,
    ) -> Result<PriorityRequest, ApiError> {
        self.post_json(
            &format!("/api/v1/portal/orders/{order_id}/priority-requests"),
            req,
        )
        .await
    }

    pub async fn list_portal_repairs(&self) -> Result<Vec<PortalRepair>, ApiError> {
        self.get_json("/api/v1/portal/repairs", &()).await
    }

    pub async fn announce_portal_repair(
        &self,
        req: &AnnounceRepair,
    ) -> Result<PortalRepairDetail, ApiError> {
        self.post_json("/api/v1/portal/repairs", req).await
    }

    pub async fn get_portal_repair(&self, id: Uuid) -> Result<PortalRepairDetail, ApiError> {
        self.get_json(&format!("/api/v1/portal/repairs/{id}"), &())
            .await
    }

    pub async fn upload_portal_repair_photo(
        &self,
        id: Uuid,
        filename: &str,
        caption: &str,
        content_type: &str,
        bytes: Vec<u8>,
    ) -> Result<PortalRepairDetail, ApiError> {
        self.post_bytes_with_content_type(
            &format!("/api/v1/portal/repairs/{id}/photos"),
            &[("filename", filename), ("caption", caption)],
            content_type,
            bytes,
        )
        .await
    }

    pub async fn upload_portal_ticket_attachment(
        &self,
        ticket_id: Uuid,
        filename: &str,
        content_type: &str,
        bytes: Vec<u8>,
    ) -> Result<FileInfo, ApiError> {
        self.post_bytes_with_content_type(
            &format!("/api/v1/portal/tickets/{ticket_id}/attachments"),
            &[("filename", filename)],
            content_type,
            bytes,
        )
        .await
    }

    pub async fn download_portal_ticket_attachment(
        &self,
        ticket_id: Uuid,
        file_id: Uuid,
    ) -> Result<Vec<u8>, ApiError> {
        self.get_bytes(&format!(
            "/api/v1/portal/tickets/{ticket_id}/attachments/{file_id}"
        ))
        .await
    }

    pub async fn list_portal_kb_categories(
        &self,
        language: Option<&str>,
    ) -> Result<Vec<ReaderCategory>, ApiError> {
        self.get_json(
            "/api/v1/portal/kb/categories",
            &KbLanguageParams {
                language: language.map(str::to_string),
            },
        )
        .await
    }

    pub async fn list_portal_kb_entries(
        &self,
        params: &ListPublicKbEntriesParams,
    ) -> Result<Vec<ReaderSummary>, ApiError> {
        self.get_json("/api/v1/portal/kb/entries", params).await
    }

    pub async fn get_portal_kb_entry(
        &self,
        id: Uuid,
        language: Option<&str>,
    ) -> Result<ReaderEntry, ApiError> {
        self.get_json(
            &format!("/api/v1/portal/kb/entries/{id}"),
            &KbLanguageParams {
                language: language.map(str::to_string),
            },
        )
        .await
    }

    pub async fn vote_portal_kb_entry(&self, id: Uuid, helpful: bool) -> Result<(), ApiError> {
        self.put_json_empty(
            &format!("/api/v1/portal/kb/entries/{id}/vote"),
            &KbVote { helpful },
        )
        .await
    }

    pub async fn download_portal_kb_image(
        &self,
        entry_id: Uuid,
        file_id: Uuid,
    ) -> Result<Vec<u8>, ApiError> {
        self.get_bytes(&format!(
            "/api/v1/portal/kb/entries/{entry_id}/images/{file_id}"
        ))
        .await
    }

    pub async fn suggest_portal_kb(
        &self,
        q: &str,
        language: Option<&str>,
    ) -> Result<Vec<ReaderSummary>, ApiError> {
        let mut params = vec![("q", q.to_string())];
        if let Some(l) = language {
            params.push(("language", l.to_string()));
        }
        self.get_json("/api/v1/portal/kb/suggestions", &params)
            .await
    }

    pub async fn get_csat(&self, token: &str) -> Result<CsatInfo, ApiError> {
        self.get_json_unauthenticated(
            &format!("/api/v1/csat/{token}", token = encode_segment(token)),
            &(),
        )
        .await
    }

    pub async fn submit_csat(&self, token: &str, req: &CsatInput) -> Result<CsatInfo, ApiError> {
        self.post_json_unauthenticated(
            &format!("/api/v1/csat/{token}", token = encode_segment(token)),
            req,
        )
        .await
    }

    pub async fn get_mailing_unsubscribe(&self, token: &str) -> Result<UnsubscribeInfo, ApiError> {
        self.get_json_unauthenticated(
            &format!(
                "/api/v1/mailing-unsubscribe/{token}",
                token = encode_segment(token)
            ),
            &(),
        )
        .await
    }

    pub async fn confirm_mailing_unsubscribe(&self, token: &str) -> Result<(), ApiError> {
        self.post_json_unauthenticated_empty(
            &format!(
                "/api/v1/mailing-unsubscribe/{token}",
                token = encode_segment(token)
            ),
            &(),
        )
        .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_portal_and_csat_inputs() {
        let p = ProfileInput {
            address_form: "formal".into(),
            title: "Dr.".into(),
            language: Some("nl".into()),
        };
        assert_eq!(serde_json::to_value(&p).unwrap()["title"], "Dr.");
        let c = CsatInput {
            rating: "good".into(),
            comment: "Fast help".into(),
        };
        assert_eq!(serde_json::to_value(&c).unwrap()["rating"], "good");
    }
}
