//! Administration DTOs and endpoints: company members, roles, modules, the company logo and
//! company-wide settings (`/api/v1/admin/...`, `/api/v1/roles`).

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::auth::Company;
use crate::client::Client;
use crate::error::ApiError;

/// A member of the active company, including deactivated ones (OpenAPI schema `AdminUser`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AdminUser {
    pub user_id: Uuid,
    pub email: String,
    pub display_name: String,
    pub roles: Vec<String>,
    /// Modules switched off for this user (on top of the company's).
    pub disabled_modules: Vec<String>,
    /// False when the membership in this company is deactivated.
    pub active: bool,
    /// Whether the person has signed in with the identity provider yet.
    pub has_signed_in: bool,
}

/// Request payload for `POST /api/v1/admin/users` (OpenAPI schema `AdminUserCreate`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AdminUserCreate {
    pub email: String,
    pub display_name: String,
    pub roles: Vec<String>,
    #[serde(default)]
    pub disabled_modules: Vec<String>,
}

/// Request payload for `PUT /api/v1/admin/users/{id}` (OpenAPI schema `AdminUserUpdate`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AdminUserUpdate {
    pub display_name: String,
    pub roles: Vec<String>,
    pub disabled_modules: Vec<String>,
    pub active: bool,
}

/// A role and the permissions it grants (OpenAPI schema `RoleInfo`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoleInfo {
    pub role: String,
    pub permissions: Vec<String>,
}

/// An access key of a service account, without the key itself (OpenAPI schema `AccessKeyInfo`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccessKeyInfo {
    pub id: Uuid,
    pub label: String,
    /// The last characters of the key.
    pub hint: String,
    pub created_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    /// Set when the key was revoked; it no longer signs in.
    #[serde(default)]
    pub revoked_at: Option<DateTime<Utc>>,
    /// When the key last signed in (to the minute); none if never.
    #[serde(default)]
    pub last_used_at: Option<DateTime<Utc>>,
}

/// A sign-in for an external tool, with its access keys (OpenAPI schema `ServiceAccount`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServiceAccount {
    pub id: Uuid,
    pub name: String,
    pub roles: Vec<String>,
    /// A deactivated account keeps its keys, but none of them signs in.
    pub active: bool,
    pub created_at: DateTime<Utc>,
    /// Newest first, revoked and expired ones included.
    pub keys: Vec<AccessKeyInfo>,
}

/// Create/update body of a service account (OpenAPI schema `ServiceAccountInput`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServiceAccountInput {
    pub name: String,
    pub roles: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active: Option<bool>,
}

/// Request for a new access key (OpenAPI schema `AccessKeyInput`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccessKeyInput {
    /// What the key is for.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// 1 to 366; 90 when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires_in_days: Option<i32>,
}

/// A new access key; `key` is shown this once (OpenAPI schema `AccessKeyCreated`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccessKeyCreated {
    pub key: String,
    pub info: AccessKeyInfo,
}

/// A module of the catalogue and whether the company has it on (OpenAPI schema `ModuleInfo`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModuleInfo {
    pub code: String,
    /// Modules that must stay on for this one.
    pub requires: Vec<String>,
    /// The permissions this module owns.
    pub permissions: Vec<String>,
    pub enabled: bool,
}

/// Request payload for `PUT /api/v1/admin/modules` (OpenAPI schema `ModulesInput`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModulesInput {
    /// The modules to switch off for the whole company; all others are on.
    pub disabled_modules: Vec<String>,
}

/// The identity a user signs in with (OpenAPI schema `OidcSubjectInput`); no subject clears it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct OidcSubjectInput {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub issuer: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
}

/// The stored company logo without the image (OpenAPI schema `CompanyLogoInfo`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompanyLogoInfo {
    /// `image/png`, `image/jpeg` or `image/svg+xml`.
    pub content_type: String,
    pub size_bytes: i64,
    pub updated_at: DateTime<Utc>,
}

/// Company-wide presentation settings (OpenAPI schema `CompanySettingsInput`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompanySettingsInput {
    pub quotation_single_line_items: bool,
    /// Draft autosave interval in minutes (0 = disabled, 1..=120).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub autosave_minutes: Option<i32>,
}

/// The company's content languages (OpenAPI schema `CompanyLanguagesInput`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompanyLanguagesInput {
    /// ISO 639-1 codes in display order.
    pub languages: Vec<String>,
    /// One of `languages`.
    pub default_language: String,
}

/// An ISO 639-1 language with its names (OpenAPI schema `LanguageInfo`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LanguageInfo {
    pub code: String,
    pub english_name: String,
    /// The language's own name.
    pub name: String,
}

/// Whether the background worker is running, as far as its heartbeat tells (OpenAPI schema `WorkerState`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkerState {
    Running,
    Down,
    NeverSeen,
}

/// A period without any worker heartbeat (OpenAPI schema `Outage`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Outage {
    pub down_from: DateTime<Utc>,
    pub down_until: DateTime<Utc>,
}

/// The worker's heartbeat as administrators see it (OpenAPI schema `WorkerStatus`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkerStatus {
    pub state: WorkerState,
    #[serde(default)]
    pub last_beat_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub age_seconds: Option<i64>,
    #[serde(default)]
    pub started_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub interval_seconds: Option<i32>,
    #[serde(default)]
    pub late_after_seconds: Option<i64>,
    #[serde(default)]
    pub version: Option<String>,
    #[serde(default)]
    pub host: Option<String>,
    #[serde(default)]
    pub last_outage: Option<Outage>,
}

impl Client {
    /// Lists every member of the active company (`GET /api/v1/admin/users`).
    pub async fn list_admin_users(&self) -> Result<Vec<AdminUser>, ApiError> {
        self.get_json("/api/v1/admin/users", &()).await
    }

    /// Adds a member (`POST /api/v1/admin/users`); the server sends the invitation.
    pub async fn create_admin_user(&self, req: &AdminUserCreate) -> Result<AdminUser, ApiError> {
        self.post_json("/api/v1/admin/users", req).await
    }

    /// Changes a member's name, roles, module switches and status (`PUT /api/v1/admin/users/{id}`).
    pub async fn update_admin_user(
        &self,
        id: Uuid,
        req: &AdminUserUpdate,
    ) -> Result<AdminUser, ApiError> {
        self.put_json(&format!("/api/v1/admin/users/{id}"), req)
            .await
    }

    /// Sends the invitation again (`POST /api/v1/admin/users/{id}/invite`).
    pub async fn invite_admin_user(&self, id: Uuid) -> Result<(), ApiError> {
        self.post_empty(&format!("/api/v1/admin/users/{id}/invite"))
            .await
    }

    /// Sets or clears the identity a user signs in with (`PUT /api/v1/admin/users/{id}/oidc-subject`).
    pub async fn set_oidc_subject(&self, id: Uuid, req: &OidcSubjectInput) -> Result<(), ApiError> {
        self.put_json_empty(&format!("/api/v1/admin/users/{id}/oidc-subject"), req)
            .await
    }

    /// The service accounts of the company with their access keys
    /// (`GET /api/v1/admin/service-accounts`).
    pub async fn list_service_accounts(&self) -> Result<Vec<ServiceAccount>, ApiError> {
        self.get_json("/api/v1/admin/service-accounts", &()).await
    }

    /// Creates a service account (`POST /api/v1/admin/service-accounts`).
    pub async fn create_service_account(
        &self,
        req: &ServiceAccountInput,
    ) -> Result<ServiceAccount, ApiError> {
        self.post_json("/api/v1/admin/service-accounts", req).await
    }

    /// Changes the name, roles and state of a service account
    /// (`PUT /api/v1/admin/service-accounts/{id}`).
    pub async fn update_service_account(
        &self,
        id: Uuid,
        req: &ServiceAccountInput,
    ) -> Result<ServiceAccount, ApiError> {
        self.put_json(&format!("/api/v1/admin/service-accounts/{id}"), req)
            .await
    }

    /// Creates an access key; the answer is the only time it is shown
    /// (`POST /api/v1/admin/service-accounts/{id}/keys`).
    pub async fn create_access_key(
        &self,
        id: Uuid,
        req: &AccessKeyInput,
    ) -> Result<AccessKeyCreated, ApiError> {
        self.post_json(&format!("/api/v1/admin/service-accounts/{id}/keys"), req)
            .await
    }

    /// Revokes an access key (`DELETE /api/v1/admin/service-accounts/{id}/keys/{key_id}`).
    pub async fn revoke_access_key(&self, id: Uuid, key_id: Uuid) -> Result<(), ApiError> {
        self.delete_empty(&format!(
            "/api/v1/admin/service-accounts/{id}/keys/{key_id}"
        ))
        .await
    }

    /// The role catalogue with the permissions of each role (`GET /api/v1/roles`).
    pub async fn list_roles(&self) -> Result<Vec<RoleInfo>, ApiError> {
        self.get_json("/api/v1/roles", &()).await
    }

    /// The module catalogue with the company's switches (`GET /api/v1/admin/modules`).
    pub async fn list_modules(&self) -> Result<Vec<ModuleInfo>, ApiError> {
        self.get_json("/api/v1/admin/modules", &()).await
    }

    /// Sets the company's module switches (`PUT /api/v1/admin/modules`); the server checks the
    /// dependencies and answers 422 with a message.
    pub async fn set_modules(&self, req: &ModulesInput) -> Result<Vec<ModuleInfo>, ApiError> {
        self.put_json("/api/v1/admin/modules", req).await
    }

    /// The company logo image (`GET /api/v1/admin/company/logo`); `None` when there is none (404).
    pub async fn company_logo(&self) -> Result<Option<Vec<u8>>, ApiError> {
        match self.get_bytes("/api/v1/admin/company/logo").await {
            Ok(bytes) => Ok(Some(bytes)),
            Err(err) if err.status() == Some(404) => Ok(None),
            Err(err) => Err(err),
        }
    }

    /// Uploads the company logo (`PUT /api/v1/admin/company/logo`, the body is the image).
    pub async fn upload_company_logo(&self, bytes: Vec<u8>) -> Result<CompanyLogoInfo, ApiError> {
        self.put_bytes("/api/v1/admin/company/logo", bytes).await
    }

    /// Removes the company logo (`DELETE /api/v1/admin/company/logo`).
    pub async fn delete_company_logo(&self) -> Result<(), ApiError> {
        self.delete_empty("/api/v1/admin/company/logo").await
    }

    /// Saves the company-wide settings (`PUT /api/v1/admin/company/settings`).
    pub async fn update_company_settings(
        &self,
        req: &CompanySettingsInput,
    ) -> Result<Company, ApiError> {
        self.put_json("/api/v1/admin/company/settings", req).await
    }

    /// Every ISO 639-1 language with its names (`GET /api/v1/languages`).
    pub async fn list_languages(&self) -> Result<Vec<LanguageInfo>, ApiError> {
        self.get_json("/api/v1/languages", &()).await
    }

    /// Replaces the company's content languages (`PUT /api/v1/admin/company/languages`).
    pub async fn set_company_languages(
        &self,
        req: &CompanyLanguagesInput,
    ) -> Result<Company, ApiError> {
        self.put_json("/api/v1/admin/company/languages", req).await
    }

    /// Fetches the background worker heartbeat status (`GET /api/v1/admin/worker`).
    pub async fn get_worker(&self) -> Result<WorkerStatus, ApiError> {
        self.get_json("/api/v1/admin/worker", &()).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_admin_user_and_encodes_subject_input() {
        let user: AdminUser = serde_json::from_str(
            r#"{"user_id":"00000000-0000-0000-0000-000000000001","email":"a@example.com",
            "display_name":"A","roles":["admin"],"disabled_modules":["kb"],"active":true,
            "has_signed_in":false}"#,
        )
        .unwrap();
        assert_eq!(user.disabled_modules, vec!["kb"]);
        assert_eq!(
            serde_json::to_string(&OidcSubjectInput::default()).unwrap(),
            "{}"
        );
        let settings = CompanySettingsInput {
            quotation_single_line_items: true,
            autosave_minutes: Some(5),
        };
        assert_eq!(
            serde_json::to_string(&settings).unwrap(),
            r#"{"quotation_single_line_items":true,"autosave_minutes":5}"#
        );
    }

    #[test]
    fn decodes_worker_status_variants() {
        let running: WorkerStatus = serde_json::from_str(
            r#"{
                "state": "running",
                "last_beat_at": "2026-11-28T06:00:00Z",
                "age_seconds": 10,
                "started_at": "2026-11-28T05:00:00Z",
                "interval_seconds": 30,
                "late_after_seconds": 150,
                "version": "0.4.0",
                "host": "worker-1",
                "last_outage": null
            }"#,
        )
        .unwrap();
        assert_eq!(running.state, WorkerState::Running);
        assert_eq!(running.host.as_deref(), Some("worker-1"));
        assert!(running.last_outage.is_none());

        let down: WorkerStatus = serde_json::from_str(
            r#"{
                "state": "down",
                "last_beat_at": "2026-11-28T05:50:00Z",
                "age_seconds": 600,
                "last_outage": {
                    "down_from": "2026-11-28T04:00:00Z",
                    "down_until": "2026-11-28T04:10:00Z"
                }
            }"#,
        )
        .unwrap();
        assert_eq!(down.state, WorkerState::Down);
        assert!(down.last_beat_at.is_some());
        assert!(down.last_outage.is_some());

        let never_seen: WorkerStatus = serde_json::from_str(r#"{"state":"never_seen"}"#).unwrap();
        assert_eq!(never_seen.state, WorkerState::NeverSeen);
        assert!(never_seen.last_beat_at.is_none());
    }
}
