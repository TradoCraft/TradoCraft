//! Supplier invoices, 3-way matching, and finance tolerance settings
//! (`/api/v1/finance/settings`, `/api/v1/supplier-invoices`).

use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::client::Client;
use crate::error::ApiError;
use crate::suppliers::AnalyticTag;

/// Company-wide 3-way match tolerances (OpenAPI schema `FinanceSettings`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FinanceSettings {
    pub price_tolerance_pct: Decimal,
    pub quantity_tolerance_pct: Decimal,
    /// One person may both change and confirm a supplier bank account, and create and
    /// approve a payment run.
    #[serde(default)]
    pub payments_one_person: bool,
    #[serde(default)]
    pub updated_at: Option<DateTime<Utc>>,
}

/// Payload to update 3-way match tolerances (OpenAPI schema `UpdateFinanceSettingsInput`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateFinanceSettingsInput {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub price_tolerance_pct: Option<Decimal>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quantity_tolerance_pct: Option<Decimal>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub payments_one_person: Option<bool>,
}

/// Summary row for a supplier invoice (OpenAPI schema `InvoiceSummary`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InvoiceSummary {
    pub id: Uuid,
    pub company_id: Uuid,
    pub number: String,
    /// `invoice | credit_note`
    #[serde(default = "invoice_kind")]
    pub kind: String,
    /// The invoice a credit note credits.
    #[serde(default)]
    pub credited_invoice_id: Option<Uuid>,
    #[serde(default)]
    pub credited_invoice_number: Option<String>,
    pub supplier_id: Uuid,
    pub supplier_name: String,
    #[serde(default)]
    pub purchase_order_id: Option<Uuid>,
    #[serde(default)]
    pub purchase_order_number: Option<String>,
    pub invoice_number: String,
    pub invoice_date: NaiveDate,
    pub due_date: NaiveDate,
    pub currency: String,
    /// `draft | matched | approved | disputed`
    pub status: String,
    /// `domestic | domestic_reverse_charge | intra_eu | outside_eu`
    #[serde(default)]
    pub vat_regime: String,
    pub net_total: Decimal,
    pub vat_total: Decimal,
    pub gross_total: Decimal,
    /// The reference the supplier asks to be paid with.
    #[serde(default)]
    pub remittance_reference: String,
    pub dispute_reason: String,
    pub override_reason: String,
    #[serde(default)]
    pub approved_by_user_id: Option<Uuid>,
    #[serde(default)]
    pub approved_at: Option<DateTime<Utc>>,
    /// Still to be paid, from the ledger; `None` while the approval is not in the ledger.
    #[serde(default)]
    pub amount_due: Option<Decimal>,
    /// `not_paid | partial | paid`, from the ledger, or `in_payment` while in a payment run.
    #[serde(default)]
    pub payment_state: Option<String>,
    pub notes: String,
    pub created_by_user_id: Uuid,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

fn invoice_kind() -> String {
    "invoice".into()
}

/// Paginated response from `GET /api/v1/supplier-invoices` (OpenAPI schema `InvoicePage`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InvoicePage {
    pub items: Vec<InvoiceSummary>,
    pub total: i64,
}

/// A single line on a supplier invoice (OpenAPI schema `InvoiceLine`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InvoiceLine {
    pub id: Uuid,
    pub invoice_id: Uuid,
    pub line_number: i32,
    #[serde(default)]
    pub purchase_order_line_id: Option<Uuid>,
    /// The invoice line a credit note line credits.
    #[serde(default)]
    pub credited_line_id: Option<Uuid>,
    #[serde(default)]
    pub product_id: Option<Uuid>,
    pub description: String,
    pub quantity: Decimal,
    pub unit_price: Decimal,
    pub vat_rate: Decimal,
    /// The rate at which the company owes the VAT itself.
    #[serde(default)]
    pub reverse_charge_rate: Decimal,
    /// goods | other_goods | services | investment
    #[serde(default)]
    pub nature: String,
    pub line_net: Decimal,
    pub line_vat: Decimal,
    pub line_gross: Decimal,
    #[serde(default)]
    pub analytics: Vec<AnalyticTag>,
}

/// 3-way match issue classification for a line (OpenAPI schema `LineStatus`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LineStatus {
    Ok,
    NotReceived,
    OverInvoiced,
    PriceVariance,
    NoPoLine,
    OverCredited,
}

impl LineStatus {
    /// Wire enum value used by the API.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Ok => "ok",
            Self::NotReceived => "not_received",
            Self::OverInvoiced => "over_invoiced",
            Self::PriceVariance => "price_variance",
            Self::NoPoLine => "no_po_line",
            Self::OverCredited => "over_credited",
        }
    }

    /// Human-readable short status label.
    pub fn label(&self) -> &'static str {
        match self {
            Self::Ok => "Matched",
            Self::NotReceived => "Not received",
            Self::OverInvoiced => "Over-invoiced",
            Self::PriceVariance => "Price variance",
            Self::NoPoLine => "No PO line",
            Self::OverCredited => "Over-credited",
        }
    }
}

/// Per-line 3-way match comparison against PO and goods receipts (OpenAPI schema `LineMatch`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LineMatch {
    pub invoice_line_id: Uuid,
    #[serde(default)]
    pub ordered_quantity: Option<Decimal>,
    #[serde(default)]
    pub received_quantity: Option<Decimal>,
    #[serde(default)]
    pub invoiced_quantity: Option<Decimal>,
    pub line_quantity: Decimal,
    #[serde(default)]
    pub po_unit_price: Option<Decimal>,
    pub invoice_unit_price: Decimal,
    #[serde(default)]
    pub price_variance_pct: Option<Decimal>,
    pub status: LineStatus,
    pub issues: Vec<LineStatus>,
}

/// Full 3-way match result attached to a supplier invoice detail (OpenAPI schema `MatchReport`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MatchReport {
    pub matched: bool,
    pub price_tolerance_pct: Decimal,
    pub quantity_tolerance_pct: Decimal,
    pub lines: Vec<LineMatch>,
}

/// Full supplier invoice with lines and 3-way match report (OpenAPI schema `InvoiceDetail`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InvoiceDetail {
    pub id: Uuid,
    pub company_id: Uuid,
    pub number: String,
    /// `invoice | credit_note`
    #[serde(default = "invoice_kind")]
    pub kind: String,
    /// The invoice a credit note credits.
    #[serde(default)]
    pub credited_invoice_id: Option<Uuid>,
    #[serde(default)]
    pub credited_invoice_number: Option<String>,
    pub supplier_id: Uuid,
    pub supplier_name: String,
    #[serde(default)]
    pub purchase_order_id: Option<Uuid>,
    #[serde(default)]
    pub purchase_order_number: Option<String>,
    pub invoice_number: String,
    pub invoice_date: NaiveDate,
    pub due_date: NaiveDate,
    pub currency: String,
    pub status: String,
    /// `domestic | domestic_reverse_charge | intra_eu | outside_eu`
    #[serde(default)]
    pub vat_regime: String,
    pub net_total: Decimal,
    pub vat_total: Decimal,
    pub gross_total: Decimal,
    /// The VAT the company owes itself; not part of the totals.
    #[serde(default)]
    pub reverse_charge_vat: Decimal,
    /// The reference the supplier asks to be paid with.
    #[serde(default)]
    pub remittance_reference: String,
    pub dispute_reason: String,
    pub override_reason: String,
    #[serde(default)]
    pub approved_by_user_id: Option<Uuid>,
    #[serde(default)]
    pub approved_at: Option<DateTime<Utc>>,
    /// Still to be paid, from the ledger; `None` while the approval is not in the ledger.
    #[serde(default)]
    pub amount_due: Option<Decimal>,
    /// `not_paid | partial | paid`, from the ledger.
    #[serde(default)]
    pub payment_state: Option<String>,
    pub notes: String,
    pub created_by_user_id: Uuid,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub lines: Vec<InvoiceLine>,
    pub match_report: MatchReport,
}

/// Editable line payload for creating or updating a draft supplier invoice
/// (OpenAPI schema `InvoiceLineInput`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InvoiceLineInput {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub purchase_order_line_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub product_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub quantity: Decimal,
    pub unit_price: Decimal,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vat_rate: Option<Decimal>,
    /// The rate at which the company owes the VAT itself; left out keeps it or takes the default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reverse_charge_rate: Option<Decimal>,
    /// goods | other_goods | services | investment; left out keeps it or takes the default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nature: Option<String>,
    /// Left out takes those of the purchase order.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub analytics: Option<Vec<Uuid>>,
}

/// Payload to create a draft supplier invoice (OpenAPI schema `NewInvoiceInput`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewInvoiceInput {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub supplier_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub purchase_order_id: Option<Uuid>,
    pub invoice_number: String,
    pub invoice_date: NaiveDate,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub due_date: Option<NaiveDate>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    /// Left out: by the lines and the country of the supplier, or as it is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vat_regime: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remittance_reference: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lines: Option<Vec<InvoiceLineInput>>,
}

/// Payload to update a draft supplier invoice (OpenAPI schema `UpdateInvoiceInput`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateInvoiceInput {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub invoice_number: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub invoice_date: Option<NaiveDate>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub due_date: Option<NaiveDate>,
    /// Left out: by the lines and the country of the supplier, or as it is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vat_regime: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remittance_reference: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lines: Option<Vec<InvoiceLineInput>>,
}

/// Payload to approve a supplier invoice, optionally overriding a match discrepancy
/// (OpenAPI schema `ApproveInvoiceInput`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApproveInvoiceInput {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub override_reason: Option<String>,
}

/// Payload to mark a supplier invoice as disputed (OpenAPI schema `DisputeInvoiceInput`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DisputeInvoiceInput {
    pub reason: String,
}

/// Query parameters for `GET /api/v1/supplier-invoices`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct ListSupplierInvoicesParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub supplier_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub purchase_order_id: Option<Uuid>,
    /// `not_paid | partial | paid`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_state: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub q: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<i64>,
}

impl Client {
    /// Get company-wide finance settings (`GET /api/v1/finance/settings`).
    pub async fn get_finance_settings(&self) -> Result<FinanceSettings, ApiError> {
        self.get_json("/api/v1/finance/settings", &None::<&()>)
            .await
    }

    /// Update company-wide finance tolerances (`PUT /api/v1/finance/settings`).
    pub async fn update_finance_settings(
        &self,
        body: &UpdateFinanceSettingsInput,
    ) -> Result<FinanceSettings, ApiError> {
        self.put_json("/api/v1/finance/settings", body).await
    }

    /// List supplier invoices (`GET /api/v1/supplier-invoices`).
    pub async fn list_supplier_invoices(
        &self,
        params: &ListSupplierInvoicesParams,
    ) -> Result<InvoicePage, ApiError> {
        self.get_json("/api/v1/supplier-invoices", &Some(params))
            .await
    }

    /// Create a draft supplier invoice (`POST /api/v1/supplier-invoices`).
    pub async fn create_supplier_invoice(
        &self,
        body: &NewInvoiceInput,
    ) -> Result<InvoiceDetail, ApiError> {
        self.post_json("/api/v1/supplier-invoices", body).await
    }

    /// Fetch a supplier invoice with lines and 3-way match report (`GET /api/v1/supplier-invoices/{id}`).
    pub async fn get_supplier_invoice(&self, id: Uuid) -> Result<InvoiceDetail, ApiError> {
        self.get_json(&format!("/api/v1/supplier-invoices/{id}"), &None::<&()>)
            .await
    }

    /// Update a draft supplier invoice (`PUT /api/v1/supplier-invoices/{id}`).
    pub async fn update_supplier_invoice(
        &self,
        id: Uuid,
        body: &UpdateInvoiceInput,
    ) -> Result<InvoiceDetail, ApiError> {
        self.put_json(&format!("/api/v1/supplier-invoices/{id}"), body)
            .await
    }

    /// Delete a draft supplier invoice (`DELETE /api/v1/supplier-invoices/{id}`).
    pub async fn delete_supplier_invoice(&self, id: Uuid) -> Result<(), ApiError> {
        self.delete_empty(&format!("/api/v1/supplier-invoices/{id}"))
            .await
    }

    /// Approve a supplier invoice, optionally supplying an override reason
    /// (`POST /api/v1/supplier-invoices/{id}/approve`).
    pub async fn approve_supplier_invoice(
        &self,
        id: Uuid,
        body: &ApproveInvoiceInput,
    ) -> Result<InvoiceDetail, ApiError> {
        self.post_json(&format!("/api/v1/supplier-invoices/{id}/approve"), body)
            .await
    }

    /// Dispute a supplier invoice (`POST /api/v1/supplier-invoices/{id}/dispute`).
    pub async fn dispute_supplier_invoice(
        &self,
        id: Uuid,
        body: &DisputeInvoiceInput,
    ) -> Result<InvoiceDetail, ApiError> {
        self.post_json(&format!("/api/v1/supplier-invoices/{id}/dispute"), body)
            .await
    }

    /// Reopen a matched or disputed supplier invoice back to draft
    /// (`POST /api/v1/supplier-invoices/{id}/reopen`).
    pub async fn reopen_supplier_invoice(&self, id: Uuid) -> Result<InvoiceDetail, ApiError> {
        self.post_empty_json(&format!("/api/v1/supplier-invoices/{id}/reopen"))
            .await
    }

    /// Run 3-way matching on a draft supplier invoice (`POST /api/v1/supplier-invoices/{id}/submit-match`).
    pub async fn submit_supplier_invoice_match(&self, id: Uuid) -> Result<InvoiceDetail, ApiError> {
        self.post_empty_json(&format!("/api/v1/supplier-invoices/{id}/submit-match"))
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finance_dtos_round_trip() {
        let json = r#"{
            "id": "00000000-0000-0000-0000-000000000001",
            "company_id": "00000000-0000-0000-0000-000000000002",
            "number": "SINV-2026-0001",
            "supplier_id": "00000000-0000-0000-0000-000000000003",
            "supplier_name": "Acme Supply",
            "purchase_order_id": "00000000-0000-0000-0000-000000000004",
            "purchase_order_number": "PO-2026-0001",
            "invoice_number": "INV-889",
            "invoice_date": "2026-11-01",
            "due_date": "2026-12-01",
            "currency": "EUR",
            "status": "matched",
            "net_total": "100.00",
            "vat_total": "21.00",
            "gross_total": "121.00",
            "dispute_reason": "",
            "override_reason": "",
            "approved_by_user_id": null,
            "approved_at": null,
            "notes": "",
            "created_by_user_id": "00000000-0000-0000-0000-000000000005",
            "created_at": "2026-11-01T10:00:00Z",
            "updated_at": "2026-11-01T10:00:00Z",
            "lines": [
                {
                    "id": "00000000-0000-0000-0000-000000000006",
                    "invoice_id": "00000000-0000-0000-0000-000000000001",
                    "line_number": 1,
                    "purchase_order_line_id": "00000000-0000-0000-0000-000000000007",
                    "product_id": "00000000-0000-0000-0000-000000000008",
                    "description": "Valve",
                    "quantity": "10",
                    "unit_price": "10.00",
                    "vat_rate": "21",
                    "line_net": "100.00",
                    "line_vat": "21.00",
                    "line_gross": "121.00"
                }
            ],
            "match_report": {
                "matched": false,
                "price_tolerance_pct": "1.0",
                "quantity_tolerance_pct": "0.0",
                "lines": [
                    {
                        "invoice_line_id": "00000000-0000-0000-0000-000000000006",
                        "ordered_quantity": "10",
                        "received_quantity": "10",
                        "invoiced_quantity": "10",
                        "line_quantity": "10",
                        "po_unit_price": "9.50",
                        "invoice_unit_price": "10.00",
                        "price_variance_pct": "5.26",
                        "status": "price_variance",
                        "issues": ["price_variance"]
                    }
                ]
            }
        }"#;
        let detail: InvoiceDetail = serde_json::from_str(json).unwrap();
        assert_eq!(detail.number, "SINV-2026-0001");
        assert!(!detail.match_report.matched);
        assert_eq!(
            detail.match_report.lines[0].status,
            LineStatus::PriceVariance
        );

        let settings: FinanceSettings = serde_json::from_str(
            r#"{"price_tolerance_pct": "2.5", "quantity_tolerance_pct": "1.0", "updated_at": null}"#,
        )
        .unwrap();
        assert_eq!(settings.price_tolerance_pct.to_string(), "2.5");
    }
}
