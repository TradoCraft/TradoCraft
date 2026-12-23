//! Bank statement files (ADR 0136): the ISO 20022 CAMT.053 statement and the Belgian CODA
//! statement, read into one model. The readers are pure; storing and reconciling the statements
//! is [`crate::bank_statements`].

mod camt;
mod coda;
pub mod pain;

use chrono::NaiveDate;
use rust_decimal::Decimal;

/// A statement read from a file, as the bank sent it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Statement {
    /// camt053 | coda
    pub format: &'static str,
    /// The bank's identification of the statement (its id or sequence number).
    pub reference: String,
    /// The account, as an IBAN when the file gives one; spaces removed, upper case.
    pub account: String,
    pub currency: String,
    pub date: NaiveDate,
    pub opening_balance: Decimal,
    pub closing_balance: Decimal,
    pub lines: Vec<Line>,
}

/// A movement on the account: positive is money in.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Line {
    pub booking_date: Option<NaiveDate>,
    pub value_date: Option<NaiveDate>,
    pub amount: Decimal,
    pub counterparty_name: String,
    pub counterparty_account: String,
    /// A structured creditor reference (ISO 11649 or the Belgian 12 digits), digits and letters
    /// only.
    pub structured_reference: String,
    /// The free remittance text.
    pub communication: String,
    /// The bank's reference of the movement.
    pub bank_reference: String,
    /// The payment information id (or else the message id) of a batch the bank booked as one
    /// amount: what a payment file sent as `PmtInfId`.
    pub batch_reference: String,
}

impl Statement {
    /// The opening balance and the lines must give the closing balance.
    pub fn check(&self) -> Result<(), String> {
        let moved: Decimal = self.lines.iter().map(|l| l.amount).sum();
        if self.opening_balance + moved != self.closing_balance {
            return Err(format!(
                "statement {}: the opening balance {} and the movements {} do not give the closing balance {}",
                self.reference, self.opening_balance, moved, self.closing_balance
            ));
        }
        Ok(())
    }
}

/// Reads the statements of a CAMT.053 or CODA file, recognised by its content.
pub fn read(content: &str) -> Result<Vec<Statement>, String> {
    let trimmed = content.trim_start_matches('\u{feff}').trim_start();
    let statements = if trimmed.starts_with('<') {
        camt::read(trimmed)?
    } else if trimmed.starts_with('0') {
        coda::read(trimmed)?
    } else {
        return Err("the file is neither a CAMT.053 nor a CODA statement".into());
    };
    if statements.is_empty() {
        return Err("the file holds no statement".into());
    }
    for s in &statements {
        s.check()?;
    }
    Ok(statements)
}

/// Spaces removed, upper case.
pub(crate) fn compact(s: &str) -> String {
    s.chars()
        .filter(|c| !c.is_whitespace())
        .flat_map(char::to_uppercase)
        .collect()
}
