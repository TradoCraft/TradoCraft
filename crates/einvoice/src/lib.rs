//! Electronic invoices.
//!
//! Turns a customer invoice or credit note into a UBL 2.1 document that follows Peppol BIS Billing
//! 3.0 (the European standard EN 16931 with the Peppol rules on top). Like the pricing engine this
//! crate has no I/O: it does not read the database, look anybody up or send anything.
//!
//! * [`check`] lists everything that is missing or wrong, so a user can fix it all at once, before
//!   the document is posted and can no longer change.
//! * [`to_ubl`] writes the XML, and refuses a document that has problems.
//!
//! The amounts are the document's own: nothing is recalculated here, only compared. The rule names
//! in the comments (`BR-CO-17`, `PEPPOL-EN16931-R120`) are those of the official validation files.
//! `scripts/validate-einvoices` runs these files over `samples/`, which the tests keep in step with
//! the code.

mod check;
mod model;
mod ubl;

pub use check::{check, is_iban, is_unit_code, Problem};
pub use model::{
    Address, CreditTransfer, Delivery, Document, Exemption, Identifier, Kind, Line, Party,
    PrecedingInvoice, TaxCurrency, VatCategory,
};
pub use ubl::{compact, to_ubl, CUSTOMIZATION_ID, PROFILE_ID};
