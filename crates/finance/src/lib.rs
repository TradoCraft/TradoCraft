//! Finance: customer invoices and credit notes (ADR 0097), and supplier invoices as an
//! accounts-payable register with a three-way match of purchase order, goods receipt and invoice
//! (ADR 0046). The general ledger is the accounting crate: documents post to it through
//! [`ledger`] once automatic posting is on (ADR 0123).

/// Customer documents as electronic invoices: checks, settings and the XML.
pub mod access_point;
/// Aged receivables and payables as of a day.
pub mod aged;
/// Customer invoice and credit note lifecycle.
pub mod backfill;
/// Bank accounts and imported bank statements.
pub mod bank;
/// Which open items a bank movement pays, as a pure function.
mod bank_duplicates;
mod bank_match;
/// The yearly client listing and the intra-EU listing of a Belgian company.
pub mod belgian_listings;
pub mod billing;
mod billing_routes;
/// Annual customer turnover and rebates.
pub mod customer_rebates;
pub mod einvoice;
mod einvoice_routes;
pub mod einvoice_sending;
mod rebate_routes;

mod invoice_assets;
/// Supplier invoices: registration, match, approval, dispute.
pub mod invoices;
/// Freight, duties and other costs spread over goods receipts.
mod landed_costs;
/// Posting documents to the general ledger.
mod ledger;
mod ledger_export;
/// The three-way match as a pure function.
pub mod matching;
/// What a customer mentions when paying an invoice.
mod payment_reference;
/// Payment runs: supplier invoices paid with a SEPA credit transfer file.
pub mod payment_runs;
pub mod payments;
/// HTTP routes and OpenAPI declarations.
pub mod routes;
/// Per-company match tolerances.
pub mod settings;
/// The payment state of documents, from reconciliation.
pub mod settlement;
/// What a customer owes, as PDF and by mail.
pub mod statements;
/// The bank accounts suppliers are paid on, confirmed by a second person.
pub mod supplier_bank_accounts;

use tradocraft_core::AppState;
use utoipa_axum::router::OpenApiRouter;

/// Builds the finance router (supplier invoices, match, approval, payments, settings).
pub fn router() -> OpenApiRouter<AppState> {
    routes::router()
        .merge(billing_routes::router())
        .merge(einvoice_routes::router())
        .merge(rebate_routes::router())
        .merge(backfill::router())
        .merge(ledger_export::router())
        .merge(payments::router())
        .merge(aged::router())
        .merge(belgian_listings::router())
        .merge(statements::router())
        .merge(bank::router())
        .merge(supplier_bank_accounts::router())
        .merge(payment_runs::router())
        .merge(landed_costs::router())
}
