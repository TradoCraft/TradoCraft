//! Customer sub-resources: contacts, closures, rebates, counts, groups, VAT check,
//! mail-merge, and CSV/spreadsheet export (`/api/v1/customers/...`, `/api/v1/customer-rebates/...`).

use std::collections::BTreeMap;

use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::client::Client;
use crate::delivery::Closure;
use crate::error::ApiError;
use crate::suppliers::{VatCheck, VatCheckParams};

/// Email address on a [`Contact`] (OpenAPI schema `ContactEmail`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContactEmail {
    pub email: String,
    pub is_primary: bool,
}

/// Phone number on a [`Contact`] (OpenAPI schema `ContactPhone`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContactPhone {
    pub label: String,
    pub number: String,
    pub normalized: String,
}

/// Phone input (OpenAPI schema `PhoneInput`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PhoneInput {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    pub number: String,
}

/// Customer contact (OpenAPI schema `Contact`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Contact {
    pub id: Uuid,
    pub customer_id: Uuid,
    pub customer_code: String,
    pub customer_name: String,
    pub first_name: String,
    pub last_name: String,
    pub full_name: String,
    pub job_title: String,
    pub title: String,
    pub address_form: String,
    pub customer_language: String,
    #[serde(default)]
    pub language: Option<String>,
    pub effective_language: String,
    pub greeting: String,
    pub roles: Vec<String>,
    pub notes: String,
    pub active: bool,
    pub portal_access: bool,
    pub portal_scope: String,
    pub emails: Vec<ContactEmail>,
    pub phones: Vec<ContactPhone>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    #[serde(default)]
    pub version: i64,
}

/// Request payload for `POST /api/v1/customers/{id}/contacts` (schema `ContactInput`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContactInput {
    pub last_name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub first_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub job_title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub address_form: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub portal_access: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub portal_scope: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub roles: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub emails: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub phones: Vec<PhoneInput>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected_version: Option<i64>,
}

/// Query parameters for `GET /api/v1/customers/{id}/contacts`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct ListContactsParams {
    pub include_inactive: bool,
}

/// Request payload for closure create/update (schema `ClosureInput`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClosureInput {
    pub starts_on: NaiveDate,
    #[serde(default)]
    pub ends_on: Option<NaiveDate>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
}

/// Query parameters for `GET /api/v1/customers/{id}/closures`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct ListClosuresParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<NaiveDate>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<NaiveDate>,
}

/// Result of `GET /api/v1/customers/{id}/closures/check` (schema `DeliveryCheck`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeliveryCheck {
    pub date: NaiveDate,
    pub closed: bool,
    #[serde(default)]
    pub closure: Option<Closure>,
    pub next_open_day: NaiveDate,
}

/// Related-record counts (OpenAPI schema `CustomerCounts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CustomerCounts {
    pub contacts: i64,
    pub closures: i64,
    pub product_rebates: i64,
    #[serde(default)]
    pub equipment: Option<i64>,
}

/// Product/family rebate on a customer (OpenAPI schema `CustomerRebate`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CustomerRebate {
    pub id: Uuid,
    pub customer_id: Uuid,
    /// `product` or `family`.
    pub scope: String,
    #[serde(default)]
    pub product_id: Option<Uuid>,
    #[serde(default)]
    pub product_code: Option<String>,
    #[serde(default)]
    pub family_id: Option<Uuid>,
    #[serde(default)]
    pub family_code: Option<String>,
    pub percent: Decimal,
    #[serde(default)]
    pub valid_from: Option<NaiveDate>,
    #[serde(default)]
    pub valid_to: Option<NaiveDate>,
    pub notes: String,
    pub created_at: DateTime<Utc>,
}

/// Request payload for customer rebate create/update (schema `RebateInput`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RebateInput {
    pub scope: String,
    pub percent: Decimal,
    #[serde(default)]
    pub product_id: Option<Uuid>,
    #[serde(default)]
    pub family_id: Option<Uuid>,
    #[serde(default)]
    pub valid_from: Option<NaiveDate>,
    #[serde(default)]
    pub valid_to: Option<NaiveDate>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
}

/// One group bucket (schema `GroupCount`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GroupCount {
    pub value: String,
    pub count: i64,
}

/// Response of `GET /api/v1/customers/groups` (schema `GroupPage`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GroupPage {
    pub group_by: String,
    pub groups: Vec<GroupCount>,
}

/// Query parameters for `GET /api/v1/customers/groups`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct CustomerGroupsParams {
    pub group_by: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub q: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active: Option<bool>,
    /// Only blocked (`true`) or not blocked (`false`) customers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub blocked: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_code: Option<String>,
}

/// Mail-merge audience entry (schema `MailMergeRecipient`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MailMergeRecipient {
    pub customer_id: Uuid,
    pub customer_name: String,
    pub contacts: Vec<serde_json::Value>,
    pub language: String,
    pub issues: Vec<String>,
    #[serde(default)]
    pub contact_id: Option<Uuid>,
    #[serde(default)]
    pub email: Option<String>,
    #[serde(default)]
    pub subject: Option<String>,
    #[serde(default)]
    pub body: Option<String>,
    #[serde(default)]
    pub footer: Option<String>,
    #[serde(default)]
    pub pdf: Option<String>,
}

/// Mail-merge draft (schema `MailMergeDraft`). `messages` / `recipients` are free-form maps.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MailMergeDraft {
    #[serde(default)]
    pub document_id: Option<Uuid>,
    #[serde(default)]
    pub revision: Option<i32>,
    pub messages: BTreeMap<String, serde_json::Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recipients: Option<BTreeMap<String, serde_json::Value>>,
}

/// Response of `GET/PUT /api/v1/customers/mail-merge` (schema `MailMergePreview`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MailMergePreview {
    pub audience: Vec<MailMergeRecipient>,
    #[serde(default)]
    pub approval_id: Option<Uuid>,
    #[serde(default)]
    pub draft: Option<MailMergeDraft>,
}

/// Delivered mailing row (schema `MailingDelivery`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MailingDelivery {
    pub mailing_id: Uuid,
    #[serde(default)]
    pub document_id: Option<Uuid>,
    #[serde(default)]
    pub document_title: Option<String>,
    #[serde(default)]
    pub revision: Option<i32>,
    pub confirmed_at: DateTime<Utc>,
    pub customer_name: String,
    pub language: String,
    pub email: String,
    pub subject: String,
    pub pdf: String,
    pub delivery: String,
    #[serde(default)]
    pub delivery_error: Option<String>,
}

/// Mailing opt-out (schema `MailingOptOut`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MailingOptOut {
    pub email: String,
    pub opted_out_at: DateTime<Utc>,
    pub source: String,
    #[serde(default)]
    pub recorded_by: Option<Uuid>,
    #[serde(default)]
    pub recorded_by_name: Option<String>,
}

/// Request payload for `POST .../mail-merge/opt-outs` (schema `MailingOptOutInput`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MailingOptOutInput {
    pub email: String,
}

/// Query parameters for `GET /api/v1/customers/export`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct CustomerExportParams {
    /// `csv` (default), `xlsx`, or `ods`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<String>,
}

/// Percent-encodes a single URL path segment.
pub(crate) fn encode_segment(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for b in raw.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// A customer found through its main phone number or e-mail address (OpenAPI schema
/// `CustomerMatch`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CustomerMatch {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub language: String,
    /// `phone` or `email`.
    pub matched_on: String,
}

/// Result of `GET /api/v1/contacts/lookup` (OpenAPI schema `LookupResult`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LookupResult {
    pub contacts: Vec<Contact>,
    #[serde(default)]
    pub customers: Vec<CustomerMatch>,
}

/// Query parameters for `GET /api/v1/contacts/lookup`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct LookupContactsParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone: Option<String>,
}

impl Client {
    /// Finds contacts (and customers) by caller phone number (`GET /api/v1/contacts/lookup`).
    ///
    /// A number that cannot be normalised is rejected by the server with a validation error.
    pub async fn lookup_contacts_by_phone(&self, phone: &str) -> Result<LookupResult, ApiError> {
        let params = LookupContactsParams {
            phone: Some(phone.to_string()),
        };
        self.get_json("/api/v1/contacts/lookup", &params).await
    }

    /// Lists customer contacts (`GET /api/v1/customers/{id}/contacts`).
    pub async fn list_customer_contacts(
        &self,
        customer_id: Uuid,
        params: &ListContactsParams,
    ) -> Result<Vec<Contact>, ApiError> {
        self.get_json(&format!("/api/v1/customers/{customer_id}/contacts"), params)
            .await
    }

    /// Creates a customer contact (`POST /api/v1/customers/{id}/contacts`).
    pub async fn create_customer_contact(
        &self,
        customer_id: Uuid,
        req: &ContactInput,
    ) -> Result<Contact, ApiError> {
        self.post_json(&format!("/api/v1/customers/{customer_id}/contacts"), req)
            .await
    }

    /// Lists customer closures (`GET /api/v1/customers/{id}/closures`).
    pub async fn list_customer_closures(
        &self,
        customer_id: Uuid,
        params: &ListClosuresParams,
    ) -> Result<Vec<Closure>, ApiError> {
        self.get_json(&format!("/api/v1/customers/{customer_id}/closures"), params)
            .await
    }

    /// Creates a closure (`POST /api/v1/customers/{id}/closures`).
    pub async fn create_customer_closure(
        &self,
        customer_id: Uuid,
        req: &ClosureInput,
    ) -> Result<Closure, ApiError> {
        self.post_json(&format!("/api/v1/customers/{customer_id}/closures"), req)
            .await
    }

    /// Updates a closure (`PUT /api/v1/customers/{id}/closures/{closure_id}`).
    pub async fn update_customer_closure(
        &self,
        customer_id: Uuid,
        closure_id: Uuid,
        req: &ClosureInput,
    ) -> Result<Closure, ApiError> {
        self.put_json(
            &format!("/api/v1/customers/{customer_id}/closures/{closure_id}"),
            req,
        )
        .await
    }

    /// Deletes a closure (`DELETE /api/v1/customers/{id}/closures/{closure_id}`).
    pub async fn delete_customer_closure(
        &self,
        customer_id: Uuid,
        closure_id: Uuid,
    ) -> Result<(), ApiError> {
        self.delete_empty(&format!(
            "/api/v1/customers/{customer_id}/closures/{closure_id}"
        ))
        .await
    }

    /// Checks whether a delivery date falls in a closure
    /// (`GET /api/v1/customers/{id}/closures/check?date=`).
    pub async fn check_customer_closure(
        &self,
        customer_id: Uuid,
        date: NaiveDate,
    ) -> Result<DeliveryCheck, ApiError> {
        self.get_json(
            &format!("/api/v1/customers/{customer_id}/closures/check"),
            &[("date", date.to_string())],
        )
        .await
    }

    /// Fetches related-record counts (`GET /api/v1/customers/{id}/counts`).
    pub async fn get_customer_counts(&self, customer_id: Uuid) -> Result<CustomerCounts, ApiError> {
        self.get_json(&format!("/api/v1/customers/{customer_id}/counts"), &())
            .await
    }

    /// Lists customer product/family rebates (`GET /api/v1/customers/{id}/rebates`).
    pub async fn list_customer_rebates(
        &self,
        customer_id: Uuid,
    ) -> Result<Vec<CustomerRebate>, ApiError> {
        self.get_json(&format!("/api/v1/customers/{customer_id}/rebates"), &())
            .await
    }

    /// Creates a rebate (`POST /api/v1/customers/{id}/rebates`).
    pub async fn create_customer_rebate(
        &self,
        customer_id: Uuid,
        req: &RebateInput,
    ) -> Result<CustomerRebate, ApiError> {
        self.post_json(&format!("/api/v1/customers/{customer_id}/rebates"), req)
            .await
    }

    /// Updates a rebate (`PUT /api/v1/customers/{id}/rebates/{rebate_id}`).
    pub async fn update_customer_rebate(
        &self,
        customer_id: Uuid,
        rebate_id: Uuid,
        req: &RebateInput,
    ) -> Result<CustomerRebate, ApiError> {
        self.put_json(
            &format!("/api/v1/customers/{customer_id}/rebates/{rebate_id}"),
            req,
        )
        .await
    }

    /// Deletes a rebate (`DELETE /api/v1/customers/{id}/rebates/{rebate_id}`).
    pub async fn delete_customer_rebate(
        &self,
        customer_id: Uuid,
        rebate_id: Uuid,
    ) -> Result<(), ApiError> {
        self.delete_empty(&format!(
            "/api/v1/customers/{customer_id}/rebates/{rebate_id}"
        ))
        .await
    }

    /// Groups customers by a column (`GET /api/v1/customers/groups`).
    pub async fn customer_groups(
        &self,
        params: &CustomerGroupsParams,
    ) -> Result<GroupPage, ApiError> {
        self.get_json("/api/v1/customers/groups", params).await
    }

    /// Checks a customer VAT number, optionally via VIES (`GET /api/v1/customers/vat-check`).
    pub async fn check_customer_vat(&self, params: &VatCheckParams) -> Result<VatCheck, ApiError> {
        self.get_json("/api/v1/customers/vat-check", params).await
    }

    /// Downloads the customer export (`GET /api/v1/customers/export`).
    pub async fn export_customers(
        &self,
        params: &CustomerExportParams,
    ) -> Result<Vec<u8>, ApiError> {
        self.get_bytes_with_query("/api/v1/customers/export", params)
            .await
    }

    /// Fetches the mail-merge preview (`GET /api/v1/customers/mail-merge`).
    pub async fn get_mail_merge(&self) -> Result<MailMergePreview, ApiError> {
        self.get_json("/api/v1/customers/mail-merge", &()).await
    }

    /// Saves the mail-merge draft (`PUT /api/v1/customers/mail-merge`).
    pub async fn put_mail_merge(&self, req: &MailMergeDraft) -> Result<MailMergePreview, ApiError> {
        self.put_json("/api/v1/customers/mail-merge", req).await
    }

    /// Lists delivered mailings (`GET /api/v1/customers/mail-merge/history`).
    pub async fn list_mail_merge_history(&self) -> Result<Vec<MailingDelivery>, ApiError> {
        self.get_json("/api/v1/customers/mail-merge/history", &())
            .await
    }

    /// Confirms a prepared mailing (`POST /api/v1/customers/mail-merge/{approval_id}/confirm`).
    pub async fn confirm_mail_merge(&self, approval_id: Uuid) -> Result<(), ApiError> {
        self.post_empty(&format!(
            "/api/v1/customers/mail-merge/{approval_id}/confirm"
        ))
        .await
    }

    /// The mail to the customers of a recall: the draft of the user and who would get it
    /// (`GET /api/v1/customers/mail-merge`).
    pub async fn get_recall_mail(&self, recall: Uuid) -> Result<MailMergePreview, ApiError> {
        self.get_json("/api/v1/customers/mail-merge", &[("recall_id", recall)])
            .await
    }

    /// Saves the mail to the customers of a recall (`PUT /api/v1/customers/mail-merge`).
    pub async fn put_recall_mail(
        &self,
        recall: Uuid,
        req: &MailMergeDraft,
    ) -> Result<MailMergePreview, ApiError> {
        let path = format!("/api/v1/customers/mail-merge?recall_id={recall}");
        self.put_json(&path, req).await
    }

    /// Mail about a recall, also that of colleagues (`GET /api/v1/customers/mail-merge/history`).
    pub async fn list_recall_mail_history(
        &self,
        recall: Uuid,
    ) -> Result<Vec<MailingDelivery>, ApiError> {
        let query = [("recall_id", recall)];
        self.get_json("/api/v1/customers/mail-merge/history", &query)
            .await
    }

    /// Sends the saved mail to the customers of a recall
    /// (`POST /api/v1/customers/mail-merge/{approval_id}/confirm`).
    pub async fn confirm_recall_mail(
        &self,
        recall: Uuid,
        approval_id: Uuid,
    ) -> Result<(), ApiError> {
        self.post_empty(&format!(
            "/api/v1/customers/mail-merge/{approval_id}/confirm?recall_id={recall}"
        ))
        .await
    }

    /// Lists mailing opt-outs (`GET /api/v1/customers/mail-merge/opt-outs`).
    pub async fn list_mail_opt_outs(&self) -> Result<Vec<MailingOptOut>, ApiError> {
        self.get_json("/api/v1/customers/mail-merge/opt-outs", &())
            .await
    }

    /// Records a mailing opt-out (`POST /api/v1/customers/mail-merge/opt-outs`).
    pub async fn add_mail_opt_out(&self, req: &MailingOptOutInput) -> Result<(), ApiError> {
        self.post_json_empty("/api/v1/customers/mail-merge/opt-outs", req)
            .await
    }

    /// Removes a mailing opt-out (`DELETE /api/v1/customers/mail-merge/opt-outs/{email}`).
    pub async fn remove_mail_opt_out(&self, email: &str) -> Result<(), ApiError> {
        self.delete_empty(&format!(
            "/api/v1/customers/mail-merge/opt-outs/{}",
            encode_segment(email)
        ))
        .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_email_path_segment() {
        assert_eq!(encode_segment("a+b@x.be"), "a%2Bb%40x.be");
    }

    #[test]
    fn contact_input_omits_empty_optionals() {
        let v = serde_json::to_value(ContactInput {
            last_name: "Peeters".into(),
            ..ContactInput::default()
        })
        .unwrap();
        assert_eq!(v, serde_json::json!({"last_name": "Peeters"}));
    }

    #[test]
    fn closure_input_serializes_null_end() {
        let v = serde_json::to_value(ClosureInput {
            starts_on: NaiveDate::from_ymd_opt(2026, 8, 1).unwrap(),
            ends_on: None,
            kind: None,
            notes: None,
        })
        .unwrap();
        assert_eq!(v["starts_on"], "2026-08-01");
        assert_eq!(v.get("ends_on"), Some(&serde_json::Value::Null));
    }

    #[test]
    fn decodes_counts() {
        let c: CustomerCounts =
            serde_json::from_str(r#"{"contacts":2,"closures":1,"product_rebates":0}"#).unwrap();
        assert_eq!(c.equipment, None);
    }

    #[test]
    fn mail_merge_draft_round_trips() {
        let json = r#"{"document_id":"00000000-0000-0000-0000-000000000002","revision":3,"messages":{"nl":{"subject":"Hallo"}}}"#;
        let d: MailMergeDraft = serde_json::from_str(json).unwrap();
        assert_eq!(d.revision, Some(3));
        let back = serde_json::to_value(&d).unwrap();
        assert!(back.get("recipients").is_none());
    }
}
