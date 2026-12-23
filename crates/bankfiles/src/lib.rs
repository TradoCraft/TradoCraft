//! Reads bank statement files without I/O or a database: CODA (the coded statement of account of
//! Belgian banks) and CAMT.053 (ISO 20022). Both give the same [`Statement`]s. A file that is
//! damaged, or whose balances do not follow from its movements, is refused as a whole. [`pain`]
//! writes the payments the other way.

mod camt;
mod coda;
pub mod pain;
pub mod reference;

use chrono::NaiveDate;
use rust_decimal::Decimal;

/// A larger file is refused.
pub const MAX_BYTES: usize = 10 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Coda,
    Camt053,
}

impl Format {
    pub fn as_str(self) -> &'static str {
        match self {
            Format::Coda => "coda",
            Format::Camt053 => "camt053",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Statement {
    pub format: Format,
    /// The account as the bank writes it, without spaces; an IBAN but for old foreign accounts.
    pub account: String,
    pub currency: String,
    /// The bank's own number of the statement; empty when it gives none.
    pub number: String,
    pub opening: Balance,
    pub closing: Balance,
    pub lines: Vec<Line>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Balance {
    pub date: NaiveDate,
    /// Positive when the bank owes the company.
    pub amount: Decimal,
}

/// A movement that changes the balance.
#[derive(Debug, Clone, PartialEq)]
pub struct Line {
    pub booking_date: NaiveDate,
    pub value_date: Option<NaiveDate>,
    /// Positive for money received, negative for money paid.
    pub amount: Decimal,
    pub bank_reference: String,
    /// The id the payer gave a batch it sent, as the bank gives it back: the payment information
    /// id, or else the message id, of a `pain.001` file. Empty when the file has none.
    pub batch: String,
    pub info: Info,
    /// The movements a batch consists of; they are not in the balance a second time.
    pub details: Vec<Detail>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Detail {
    /// Zero when the file does not say it in the currency of the account.
    /// Signed as [`Line::amount`].
    pub amount: Decimal,
    pub info: Info,
}

/// Who paid or was paid, and why.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Info {
    pub name: String,
    pub account: String,
    /// A structured payment reference, in capitals without separators: the twelve digits of a
    /// Belgian structured communication, or an `RF` reference.
    pub reference: String,
    /// What was written in words.
    pub communication: String,
}

#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum Error {
    #[error("the file is not a CODA or CAMT.053 bank statement")]
    UnknownFormat,
    #[error("the file is larger than {} MB", MAX_BYTES / 1024 / 1024)]
    TooLarge,
    #[error("the file is a {0} message; only the bank statement camt.053 can be imported")]
    OtherMessage(String),
    #[error("line {line}: {problem}")]
    Coda { line: usize, problem: String },
    #[error("the XML is damaged: {0}")]
    Xml(String),
    #[error("statement {statement}: {problem}")]
    Statement { statement: usize, problem: String },
    #[error(
        "statement {statement} of {account}: the opening balance {opening} and the movements \
         {movements} do not give the closing balance {closing}"
    )]
    Balance {
        statement: usize,
        account: String,
        opening: Decimal,
        movements: Decimal,
        closing: Decimal,
    },
}

/// Reads every statement of a file.
///
/// # Errors
///
/// When the format is not known, the file is damaged, or a statement does not add up.
pub fn read(bytes: &[u8]) -> Result<Vec<Statement>, Error> {
    if bytes.len() > MAX_BYTES {
        return Err(Error::TooLarge);
    }
    let body = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes);
    let start = body.trim_ascii_start();
    let statements = if start.starts_with(b"<") {
        camt::read(start)?
    } else if body.starts_with(b"0000") {
        coda::read(body)?
    } else {
        return Err(Error::UnknownFormat);
    };
    for (i, s) in statements.iter().enumerate() {
        let movements: Decimal = s.lines.iter().map(|l| l.amount).sum();
        if s.opening.amount + movements != s.closing.amount {
            return Err(Error::Balance {
                statement: i + 1,
                account: s.account.clone(),
                opening: s.opening.amount,
                movements,
                closing: s.closing.amount,
            });
        }
    }
    Ok(statements)
}

/// Text without white space, in capitals.
fn compact(text: &str) -> String {
    text.chars()
        .filter(|c| !c.is_whitespace())
        .flat_map(char::to_uppercase)
        .collect()
}

/// Text with every run of white space as one space.
fn tidy(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn other_files_are_refused() {
        for bytes in [&b""[..], b"Date;Amount\n", b"%PDF-1.7", b"\xff\xfe\0"] {
            assert_eq!(read(bytes), Err(Error::UnknownFormat));
        }
        assert_eq!(read(&vec![b'0'; MAX_BYTES + 1]), Err(Error::TooLarge));
    }
}
