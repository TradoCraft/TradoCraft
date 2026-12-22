//! Customer billing (invoices, credit notes, legacy invoices, PDFs) and
//! annual customer rebates (`/api/v1/customer-invoices`, `/api/v1/customer-rebates`).

use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::client::Client;
use crate::error::ApiError;

/// Summary row for a customer billing document (OpenAPI schema `BillingSummary`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BillingSummary {
    pub id: Uuid,
    /// `invoice | credit`
    pub kind: String,
    /// `draft | posted`
    pub status: String,
    #[serde(default)]
    pub number: Option<String>,
    pub is_legacy: bool,
    pub customer_id: Uuid,
    pub customer_name: String,
    #[serde(default)]
    pub delivery_note_id: Option<Uuid>,
    #[serde(default)]
    pub source_invoice_id: Option<Uuid>,
    #[serde(default)]
    pub source_invoice_number: Option<String>,
    pub document_date: NaiveDate,
    #[serde(default)]
    pub due_date: Option<NaiveDate>,
    #[serde(default)]
    pub posted_at: Option<DateTime<Utc>>,
    pub currency: String,
    pub reason: String,
    #[serde(default)]
    pub evidence_reference: Option<String>,
    pub net_total: Decimal,
    pub vat_total: Decimal,
    pub gross_total: Decimal,
    /// Where its electronic invoice stands. Only in the list.
    #[serde(default)]
    pub einvoice_status: Option<String>,
    /// Somebody has to look at the electronic invoice. Only in the list.
    #[serde(default)]
    pub einvoice_attention: bool,
    /// Still to be paid (or refunded), from the ledger; `None` while not in the ledger.
    #[serde(default)]
    pub amount_due: Option<Decimal>,
    /// `not_paid | partial | paid`, from the ledger.
    #[serde(default)]
    pub payment_state: Option<String>,
}

/// Seller or customer party snapshot on a billing document (OpenAPI schema `BillingParty`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BillingParty {
    pub name: String,
    pub street: String,
    pub postal_code: String,
    pub city: String,
    pub country_code: String,
    #[serde(default)]
    pub vat_number: Option<String>,
}

/// A line on a customer invoice or credit note (OpenAPI schema `BillingLine`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BillingLine {
    pub id: Uuid,
    pub position: i32,
    #[serde(default)]
    pub delivery_line_id: Option<Uuid>,
    #[serde(default)]
    pub source_invoice_line_id: Option<Uuid>,
    pub product_code: String,
    pub description: String,
    pub unit: String,
    pub quantity: Decimal,
    pub net_unit_price: Decimal,
    pub vat_rate: Decimal,
    pub net_total: Decimal,
    pub vat_total: Decimal,
    pub gross_total: Decimal,
    #[serde(default)]
    pub included_in_turnover: Option<bool>,
    #[serde(default)]
    pub creditable_quantity: Option<Decimal>,
    #[serde(default)]
    pub creditable_net_total: Option<Decimal>,
}

/// Annual rebate progress snippet shown on a customer invoice (OpenAPI schema `RebateProgress`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RebateProgress {
    pub rate_year: i32,
    pub eligible_sales: Decimal,
    pub currency: String,
    #[serde(default)]
    pub next_threshold: Option<Decimal>,
    #[serde(default)]
    pub next_rate: Option<Decimal>,
    #[serde(default)]
    pub amount_to_next_tier: Option<Decimal>,
    pub message: String,
}

/// Full customer billing document with parties, lines, and optional rebate progress
/// (OpenAPI schema `BillingDocument`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BillingDocument {
    pub document: BillingSummary,
    pub seller: BillingParty,
    pub customer: BillingParty,
    pub lines: Vec<BillingLine>,
    pub vat_regime: String,
    pub language: String,
    #[serde(default)]
    pub rebate_progress: Option<RebateProgress>,
    /// What the customer mentions when paying.
    #[serde(default)]
    pub payment_reference: Option<String>,
    /// The account to pay an invoice to.
    #[serde(default)]
    pub payment_iban: Option<String>,
}

/// Line quantity selection when creating a customer invoice draft from a delivery note
/// (OpenAPI schema `InvoiceDraftLineInput`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InvoiceDraftLineInput {
    pub delivery_line_id: Uuid,
    pub quantity: Decimal,
}

/// Payload to create a customer invoice draft from a shipped delivery note
/// (OpenAPI schema `InvoiceDraftInput`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InvoiceDraftInput {
    pub delivery_note_id: Uuid,
    pub document_date: NaiveDate,
    pub lines: Vec<InvoiceDraftLineInput>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_id: Option<Uuid>,
}

/// Line selection when creating a credit note draft against a posted invoice
/// (OpenAPI schema `CreditDraftLineInput`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreditDraftLineInput {
    pub invoice_line_id: Uuid,
    pub quantity: Decimal,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub net_total: Option<Decimal>,
}

/// Payload to create a customer credit note draft (OpenAPI schema `CreditDraftInput`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreditDraftInput {
    pub invoice_id: Uuid,
    pub document_date: NaiveDate,
    pub reason: String,
    pub lines: Vec<CreditDraftLineInput>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_id: Option<Uuid>,
}

/// Single line of a legacy pre-cutover invoice (OpenAPI schema `LegacyInvoiceLineInput`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LegacyInvoiceLineInput {
    pub product_code: String,
    pub description: String,
    pub unit: String,
    pub quantity: Decimal,
    pub vat_rate: Decimal,
    pub net_total: Decimal,
    pub vat_total: Decimal,
    pub included_in_turnover: bool,
}

/// Payload to register an already-posted legacy customer invoice
/// (OpenAPI schema `LegacyInvoiceInput`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LegacyInvoiceInput {
    pub customer_id: Uuid,
    pub number: String,
    pub document_date: NaiveDate,
    pub currency: String,
    pub vat_regime: String,
    pub evidence_reference: String,
    pub lines: Vec<LegacyInvoiceLineInput>,
}

/// A threshold and rate pair on an annual rebate schedule (OpenAPI schema `RebateTier`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RebateTier {
    pub threshold: Decimal,
    pub rate: Decimal,
}

/// Named annual rebate schedule (OpenAPI schema `RebateSchedule`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RebateSchedule {
    pub id: Uuid,
    pub name: String,
    pub effective_year: i32,
    pub tiers: Vec<RebateTier>,
}

/// Payload to create or update an annual rebate schedule (OpenAPI schema `RebateScheduleInput`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RebateScheduleInput {
    pub name: String,
    pub effective_year: i32,
    pub tiers: Vec<RebateTier>,
}

/// Rebate schedule assignment for a customer (OpenAPI schema `RebateAssignment`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RebateAssignment {
    pub customer_id: Uuid,
    #[serde(default)]
    pub schedule_name: Option<String>,
}

/// Payload to assign or clear a customer's rebate schedule (OpenAPI schema `RebateAssignmentInput`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RebateAssignmentInput {
    #[serde(default)]
    pub schedule_name: Option<String>,
}

/// Pre-system historical turnover total for a customer/year (OpenAPI schema `RebateHistoricalTotal`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RebateHistoricalTotal {
    pub customer_id: Uuid,
    pub year: i32,
    pub eligible_sales: Decimal,
    pub cutoff: NaiveDate,
}

/// Payload to record historical eligible sales for a customer/year
/// (OpenAPI schema `RebateHistoricalInput`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RebateHistoricalInput {
    pub year: i32,
    pub eligible_sales: Decimal,
    pub cutoff: NaiveDate,
}

/// Proposed vs approved rebate rate for a customer and year (OpenAPI schema `RebateRateReview`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RebateRateReview {
    pub customer_id: Uuid,
    pub rate_year: i32,
    #[serde(default)]
    pub eligible_sales: Option<Decimal>,
    #[serde(default)]
    pub proposed_rate: Option<Decimal>,
    #[serde(default)]
    pub approved_rate: Option<Decimal>,
}

/// Payload to approve an annual rebate rate for a customer (OpenAPI schema `RebateRateApprovalInput`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RebateRateApprovalInput {
    pub rate_year: i32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub eligible_sales: Option<Decimal>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proposed_rate: Option<Decimal>,
}

/// Localized invoice rebate footer templates for a language (OpenAPI schema `RebateWording`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RebateWording {
    pub language: String,
    pub active: String,
    pub highest: String,
}

/// Global rebate visibility and per-language templates (OpenAPI schema `RebateSettings`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RebateSettings {
    pub show_on_invoices: bool,
    pub wording: Vec<RebateWording>,
}

/// Query parameters for `GET /api/v1/customer-invoices`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct ListCustomerInvoicesParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<i64>,
}

impl Client {
    /// List customer invoices and credit notes (`GET /api/v1/customer-invoices`).
    pub async fn list_customer_invoices(
        &self,
        params: &ListCustomerInvoicesParams,
    ) -> Result<Vec<BillingSummary>, ApiError> {
        self.get_json("/api/v1/customer-invoices", &Some(params))
            .await
    }

    /// Create a draft customer invoice from a shipped delivery note (`POST /api/v1/customer-invoices`).
    pub async fn create_customer_invoice(
        &self,
        body: &InvoiceDraftInput,
    ) -> Result<BillingDocument, ApiError> {
        self.post_json("/api/v1/customer-invoices", body).await
    }

    /// Create a draft customer credit note against a posted invoice
    /// (`POST /api/v1/customer-invoices/credits`).
    pub async fn create_customer_credit(
        &self,
        body: &CreditDraftInput,
    ) -> Result<BillingDocument, ApiError> {
        self.post_json("/api/v1/customer-invoices/credits", body)
            .await
    }

    /// Register a posted legacy customer invoice (`POST /api/v1/customer-invoices/legacy`).
    pub async fn create_legacy_customer_invoice(
        &self,
        body: &LegacyInvoiceInput,
    ) -> Result<BillingDocument, ApiError> {
        self.post_json("/api/v1/customer-invoices/legacy", body)
            .await
    }

    /// Fetch a customer invoice or credit note with full lines and parties
    /// (`GET /api/v1/customer-invoices/{id}`).
    pub async fn get_customer_invoice(&self, id: Uuid) -> Result<BillingDocument, ApiError> {
        self.get_json(&format!("/api/v1/customer-invoices/{id}"), &None::<&()>)
            .await
    }

    /// Delete a draft customer invoice or credit note (`DELETE /api/v1/customer-invoices/{id}`).
    pub async fn delete_customer_invoice(&self, id: Uuid) -> Result<(), ApiError> {
        self.delete_empty(&format!("/api/v1/customer-invoices/{id}"))
            .await
    }

    /// Download raw PDF bytes for a posted customer invoice or credit note
    /// (`GET /api/v1/customer-invoices/{id}/pdf`).
    pub async fn get_customer_invoice_pdf(&self, id: Uuid) -> Result<Vec<u8>, ApiError> {
        self.get_bytes(&format!("/api/v1/customer-invoices/{id}/pdf"))
            .await
    }

    /// Post a draft customer invoice or credit note (`POST /api/v1/customer-invoices/{id}/post`).
    pub async fn post_customer_invoice(&self, id: Uuid) -> Result<BillingDocument, ApiError> {
        self.post_empty_json(&format!("/api/v1/customer-invoices/{id}/post"))
            .await
    }

    /// Fetch a customer's assigned rebate schedule
    /// (`GET /api/v1/customer-rebates/customers/{customer}/assignment`).
    pub async fn get_customer_rebate_assignment(
        &self,
        customer: Uuid,
    ) -> Result<RebateAssignment, ApiError> {
        self.get_json(
            &format!("/api/v1/customer-rebates/customers/{customer}/assignment"),
            &None::<&()>,
        )
        .await
    }

    /// Assign or clear a customer's rebate schedule
    /// (`PUT /api/v1/customer-rebates/customers/{customer}/assignment`).
    pub async fn set_customer_rebate_assignment(
        &self,
        customer: Uuid,
        body: &RebateAssignmentInput,
    ) -> Result<RebateAssignment, ApiError> {
        self.put_json(
            &format!("/api/v1/customer-rebates/customers/{customer}/assignment"),
            body,
        )
        .await
    }

    /// List pre-system historical rebate turnover entries for a customer
    /// (`GET /api/v1/customer-rebates/customers/{customer}/history`).
    pub async fn list_customer_rebate_history(
        &self,
        customer: Uuid,
    ) -> Result<Vec<RebateHistoricalTotal>, ApiError> {
        self.get_json(
            &format!("/api/v1/customer-rebates/customers/{customer}/history"),
            &None::<&()>,
        )
        .await
    }

    /// Upsert historical rebate turnover for a customer/year
    /// (`PUT /api/v1/customer-rebates/customers/{customer}/history`).
    pub async fn upsert_customer_rebate_history(
        &self,
        customer: Uuid,
        body: &RebateHistoricalInput,
    ) -> Result<RebateHistoricalTotal, ApiError> {
        self.put_json(
            &format!("/api/v1/customer-rebates/customers/{customer}/history"),
            body,
        )
        .await
    }

    /// Fetch calculated vs approved rebate rates for a customer and year
    /// (`GET /api/v1/customer-rebates/customers/{customer}/rates/{year}`).
    pub async fn get_customer_rebate_rates(
        &self,
        customer: Uuid,
        year: i32,
    ) -> Result<RebateRateReview, ApiError> {
        self.get_json(
            &format!("/api/v1/customer-rebates/customers/{customer}/rates/{year}"),
            &None::<&()>,
        )
        .await
    }

    /// Approve the annual rebate rate for a customer
    /// (`POST /api/v1/customer-rebates/customers/{customer}/rates`).
    pub async fn approve_customer_rebate_rate(
        &self,
        customer: Uuid,
        body: &RebateRateApprovalInput,
    ) -> Result<RebateRateReview, ApiError> {
        self.post_json(
            &format!("/api/v1/customer-rebates/customers/{customer}/rates"),
            body,
        )
        .await
    }

    /// List all annual rebate schedules (`GET /api/v1/customer-rebates/schedules`).
    pub async fn list_rebate_schedules(&self) -> Result<Vec<RebateSchedule>, ApiError> {
        self.get_json("/api/v1/customer-rebates/schedules", &None::<&()>)
            .await
    }

    /// Create an annual rebate schedule (`POST /api/v1/customer-rebates/schedules`).
    pub async fn create_rebate_schedule(
        &self,
        body: &RebateScheduleInput,
    ) -> Result<RebateSchedule, ApiError> {
        self.post_json("/api/v1/customer-rebates/schedules", body)
            .await
    }

    /// Update an annual rebate schedule (`PUT /api/v1/customer-rebates/schedules/{schedule}`).
    pub async fn update_rebate_schedule(
        &self,
        schedule: Uuid,
        body: &RebateScheduleInput,
    ) -> Result<RebateSchedule, ApiError> {
        self.put_json(
            &format!("/api/v1/customer-rebates/schedules/{schedule}"),
            body,
        )
        .await
    }

    /// Get global customer rebate settings (`GET /api/v1/customer-rebates/settings`).
    pub async fn get_rebate_settings(&self) -> Result<RebateSettings, ApiError> {
        self.get_json("/api/v1/customer-rebates/settings", &None::<&()>)
            .await
    }

    /// Update global customer rebate settings (`PUT /api/v1/customer-rebates/settings`).
    pub async fn update_rebate_settings(
        &self,
        body: &RebateSettings,
    ) -> Result<RebateSettings, ApiError> {
        self.put_json("/api/v1/customer-rebates/settings", body)
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn billing_and_rebate_dtos_round_trip() {
        let doc_json = r#"{
            "document": {
                "id": "00000000-0000-0000-0000-000000000001",
                "kind": "invoice",
                "status": "posted",
                "number": "INV-2026-0001",
                "is_legacy": false,
                "customer_id": "00000000-0000-0000-0000-000000000002",
                "customer_name": "North Build BV",
                "delivery_note_id": "00000000-0000-0000-0000-000000000003",
                "source_invoice_id": null,
                "source_invoice_number": null,
                "document_date": "2026-11-10",
                "due_date": "2026-12-10",
                "posted_at": "2026-11-10T12:00:00Z",
                "currency": "EUR",
                "reason": "",
                "evidence_reference": null,
                "net_total": "1000.00",
                "vat_total": "210.00",
                "gross_total": "1210.00"
            },
            "seller": {
                "name": "TradoCraft BV",
                "street": "Main 1",
                "postal_code": "1000",
                "city": "Brussels",
                "country_code": "BE",
                "vat_number": "BE0123456789"
            },
            "customer": {
                "name": "North Build BV",
                "street": "Dock 4",
                "postal_code": "2000",
                "city": "Antwerp",
                "country_code": "BE",
                "vat_number": "BE0987654321"
            },
            "lines": [
                {
                    "id": "00000000-0000-0000-0000-000000000004",
                    "position": 1,
                    "delivery_line_id": "00000000-0000-0000-0000-000000000005",
                    "source_invoice_line_id": null,
                    "product_code": "VALVE-1",
                    "description": "Brass Valve",
                    "unit": "pcs",
                    "quantity": "10",
                    "net_unit_price": "100.00",
                    "vat_rate": "21",
                    "net_total": "1000.00",
                    "vat_total": "210.00",
                    "gross_total": "1210.00",
                    "included_in_turnover": true,
                    "creditable_quantity": "10",
                    "creditable_net_total": "1000.00"
                }
            ],
            "vat_regime": "domestic",
            "language": "en",
            "rebate_progress": {
                "rate_year": 2026,
                "eligible_sales": "1000.00",
                "currency": "EUR",
                "next_threshold": "5000.00",
                "next_rate": "2.0",
                "amount_to_next_tier": "4000.00",
                "message": "Reach 5000 for 2%"
            }
        }"#;
        let doc: BillingDocument = serde_json::from_str(doc_json).unwrap();
        assert_eq!(doc.document.number.as_deref(), Some("INV-2026-0001"));
        assert_eq!(doc.lines.len(), 1);
        assert!(doc.rebate_progress.is_some());

        let schedule: RebateSchedule = serde_json::from_str(
            r#"{
                "id": "00000000-0000-0000-0000-000000000010",
                "name": "Gold 2026",
                "effective_year": 2026,
                "tiers": [{"threshold": "10000", "rate": "2.5"}]
            }"#,
        )
        .unwrap();
        assert_eq!(schedule.tiers[0].rate.to_string(), "2.5");
    }
}
