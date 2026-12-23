//! Writes `pain.001`, the ISO 20022 file with which a bank is asked to pay: SEPA credit transfers
//! in euros from one account, booked as one amount. No addresses are written.

use chrono::{NaiveDate, NaiveDateTime};
use rust_decimal::Decimal;
use unicode_normalization::UnicodeNormalization;

use crate::reference;

/// The versions of the message that banks ask for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Version {
    /// `pain.001.001.03`, of 2009.
    V03,
    /// `pain.001.001.09`, of 2019.
    V09,
}

impl Version {
    pub const ALL: [Version; 2] = [Version::V03, Version::V09];

    pub fn as_str(self) -> &'static str {
        match self {
            Version::V03 => "pain.001.001.03",
            Version::V09 => "pain.001.001.09",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|v| v.as_str() == text)
    }
}

/// An account and whose it is.
#[derive(Debug, Clone, PartialEq)]
pub struct Party {
    pub name: String,
    /// Without spaces.
    pub iban: String,
    /// Empty when it is not known: within SEPA the bank finds it.
    pub bic: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Order {
    /// Unique for this file; the bank recognises a file that is uploaded twice by it. It is on the
    /// statement too, when the bank gives it.
    pub message_id: String,
    pub created: NaiveDateTime,
    pub execution_date: NaiveDate,
    pub debtor: Party,
    /// The category purpose, an ISO 20022 code such as `SUPP` (a supplier payment): some banks
    /// book or check a batch by it.
    pub category: Option<String>,
    pub payments: Vec<Payment>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Payment {
    /// Goes to the payee and comes back on the statement.
    pub end_to_end_id: String,
    pub amount: Decimal,
    pub creditor: Party,
    /// A structured reference (see [`reference::is_valid`]), or a text of at most 140 characters.
    pub reference: String,
    /// Whether the reference is a structured one the payee gave; otherwise it goes as text.
    pub structured: bool,
}

#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum Error {
    #[error("there is nothing to pay")]
    Empty,
    #[error("{0:?} cannot be the id of a payment: 1 to 35 letters, digits and hyphens")]
    Id(String),
    #[error("the id {0} is used twice")]
    SameId(String),
    #[error("{0} is not an amount a bank can transfer")]
    Amount(Decimal),
    #[error("the name {0:?} has no letters a bank can read: write it in Latin letters")]
    Name(String),
    #[error("{0} is not in the euro payment area (SEPA)")]
    NotSepa(String),
    #[error("{0:?} is not a category purpose: 1 to 4 capital letters")]
    Category(String),
    #[error("{0:?} is not a BIC: 8 or 11 capital letters and digits")]
    Bic(String),
}

/// The countries of the SEPA schemes, by the code their IBANs start with.
const SEPA: [&str; 41] = [
    "AD", "AL", "AT", "BE", "BG", "CH", "CY", "CZ", "DE", "DK", "EE", "ES", "FI", "FR", "GB", "GI",
    "GR", "HR", "HU", "IE", "IS", "IT", "LI", "LT", "LU", "LV", "MC", "MD", "ME", "MK", "MT", "NL",
    "NO", "PL", "PT", "RO", "RS", "SE", "SI", "SK", "SM",
];

/// Whether an account can be paid with a SEPA transfer.
pub fn in_sepa(iban: &str) -> bool {
    iban.get(..2)
        .is_some_and(|country| SEPA.contains(&country) || country == "VA")
}

/// The text in the characters every SEPA bank takes, at most `most` of them: accents go, and what
/// has no Latin letter becomes a space.
pub fn latin(text: &str, most: usize) -> String {
    let mut out = String::new();
    for c in text.nfd() {
        match c {
            'a'..='z' | 'A'..='Z' | '0'..='9' => out.push(c),
            '/' | '-' | '?' | ':' | '(' | ')' | '.' | ',' | '\'' | '+' => out.push(c),
            '\u{300}'..='\u{36f}' => {}
            'ß' => out.push_str("ss"),
            'æ' => out.push_str("ae"),
            'Æ' => out.push_str("AE"),
            'œ' => out.push_str("oe"),
            'Œ' => out.push_str("OE"),
            'ø' => out.push('o'),
            'Ø' => out.push('O'),
            'ł' => out.push('l'),
            'Ł' => out.push('L'),
            'đ' | 'ð' => out.push('d'),
            'Đ' | 'Ð' => out.push('D'),
            'þ' => out.push_str("th"),
            'Þ' => out.push_str("Th"),
            'ı' => out.push('i'),
            '&' => out.push('+'),
            '_' | '–' | '—' => out.push('-'),
            '’' | '‘' | '`' | '´' => out.push('\''),
            _ => out.push(' '),
        }
    }
    let tidy = crate::tidy(&out);
    let cut: String = tidy.chars().take(most).collect();
    cut.trim_end().to_owned()
}

/// Whether a BIC has the form both versions of the file take: a bank code of 4 letters, a
/// country of 2, a location of 2 (not 0 or 1 first, not O second) and maybe a branch of 3.
pub fn valid_bic(bic: &str) -> bool {
    let b = bic.as_bytes();
    (b.len() == 8 || b.len() == 11)
        && b[..6].iter().all(u8::is_ascii_uppercase)
        && matches!(b[6], b'A'..=b'Z' | b'2'..=b'9')
        && matches!(b[7], b'A'..=b'N' | b'P'..=b'Z' | b'0'..=b'9')
        && b[8..]
            .iter()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
}

fn check_bic(bic: &str) -> Result<(), Error> {
    if bic.is_empty() || valid_bic(bic) {
        Ok(())
    } else {
        Err(Error::Bic(bic.to_owned()))
    }
}

fn check_id(id: &str) -> Result<(), Error> {
    let fits = (1..=35).contains(&id.len())
        && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
        && !id.starts_with('-');
    fits.then_some(()).ok_or_else(|| Error::Id(id.to_owned()))
}

/// The name of a party as a bank takes it.
///
/// # Errors
///
/// When no letter or digit of it is left.
pub fn name(text: &str) -> Result<String, Error> {
    let name = latin(text, 70);
    if name.chars().any(|c| c.is_ascii_alphanumeric()) {
        Ok(name)
    } else {
        Err(Error::Name(text.to_owned()))
    }
}

/// Writes XML with the indentation people expect. Texts are escaped.
struct Xml {
    text: String,
    open: Vec<&'static str>,
}

impl Xml {
    fn start(&mut self, name: &'static str) {
        self.line(&format!("<{name}>"));
        self.open.push(name);
    }

    fn end(&mut self) {
        if let Some(name) = self.open.pop() {
            self.line(&format!("</{name}>"));
        }
    }

    fn leaf(&mut self, name: &str, value: &str) {
        self.line(&format!(
            "<{name}>{}</{name}>",
            quick_xml::escape::escape(value)
        ));
    }

    /// One value inside some elements that hold nothing else.
    fn nested(&mut self, path: &[&'static str], name: &str, value: &str) {
        for element in path {
            self.start(element);
        }
        self.leaf(name, value);
        for _ in path {
            self.end();
        }
    }

    fn line(&mut self, text: &str) {
        self.text.push_str(&"  ".repeat(self.open.len() + 1));
        self.text.push_str(text);
        self.text.push('\n');
    }
}

fn money(value: Decimal) -> String {
    format!("{value:.2}")
}

/// The file, in UTF-8. The same order gives the same bytes.
///
/// # Errors
///
/// When there is nothing to pay, or an id, amount, name or account cannot be in the file.
pub fn write(order: &Order, version: Version) -> Result<String, Error> {
    if order.payments.is_empty() {
        return Err(Error::Empty);
    }
    check_id(&order.message_id)?;
    if let Some(c) = &order.category
        && !((1..=4).contains(&c.len()) && c.bytes().all(|b| b.is_ascii_uppercase()))
    {
        return Err(Error::Category(c.clone()));
    }
    check_bic(&order.debtor.bic)?;
    let mut ids = std::collections::HashSet::new();
    for p in &order.payments {
        check_id(&p.end_to_end_id)?;
        if !ids.insert(&p.end_to_end_id) {
            return Err(Error::SameId(p.end_to_end_id.clone()));
        }
        let most = Decimal::from(1_000_000_000);
        if p.amount <= Decimal::ZERO || p.amount >= most || p.amount.normalize().scale() > 2 {
            return Err(Error::Amount(p.amount));
        }
        if !in_sepa(&p.creditor.iban) {
            return Err(Error::NotSepa(p.creditor.iban.clone()));
        }
        check_bic(&p.creditor.bic)?;
    }
    let count = order.payments.len().to_string();
    let total = money(order.payments.iter().map(|p| p.amount).sum());
    let debtor = name(&order.debtor.name)?;
    let bic = match version {
        Version::V03 => "BIC",
        Version::V09 => "BICFI",
    };

    let mut x = Xml {
        text: format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
             <Document xmlns=\"urn:iso:std:iso:20022:tech:xsd:{}\">\n",
            version.as_str()
        ),
        open: Vec::new(),
    };
    x.start("CstmrCdtTrfInitn");
    x.start("GrpHdr");
    x.leaf("MsgId", &order.message_id);
    x.leaf(
        "CreDtTm",
        &order.created.format("%Y-%m-%dT%H:%M:%S").to_string(),
    );
    x.leaf("NbOfTxs", &count);
    x.leaf("CtrlSum", &total);
    x.nested(&["InitgPty"], "Nm", &debtor);
    x.end();
    x.start("PmtInf");
    // One batch in the file, so the batch has the id of the file.
    x.leaf("PmtInfId", &order.message_id);
    x.leaf("PmtMtd", "TRF");
    x.leaf("BtchBookg", "true");
    x.leaf("NbOfTxs", &count);
    x.leaf("CtrlSum", &total);
    x.start("PmtTpInf");
    x.nested(&["SvcLvl"], "Cd", "SEPA");
    if let Some(category) = &order.category {
        x.nested(&["CtgyPurp"], "Cd", category);
    }
    x.end();
    let day = order.execution_date.to_string();
    match version {
        Version::V03 => x.leaf("ReqdExctnDt", &day),
        Version::V09 => x.nested(&["ReqdExctnDt"], "Dt", &day),
    }
    x.nested(&["Dbtr"], "Nm", &debtor);
    x.start("DbtrAcct");
    x.nested(&["Id"], "IBAN", &order.debtor.iban);
    x.leaf("Ccy", "EUR");
    x.end();
    if order.debtor.bic.is_empty() {
        x.nested(&["DbtrAgt", "FinInstnId", "Othr"], "Id", "NOTPROVIDED");
    } else {
        x.nested(&["DbtrAgt", "FinInstnId"], bic, &order.debtor.bic);
    }
    x.leaf("ChrgBr", "SLEV");
    for p in &order.payments {
        x.start("CdtTrfTxInf");
        x.nested(&["PmtId"], "EndToEndId", &p.end_to_end_id);
        x.start("Amt");
        x.line(&format!(
            "<InstdAmt Ccy=\"EUR\">{}</InstdAmt>",
            money(p.amount)
        ));
        x.end();
        if !p.creditor.bic.is_empty() {
            x.nested(&["CdtrAgt", "FinInstnId"], bic, &p.creditor.bic);
        }
        x.nested(&["Cdtr"], "Nm", &name(&p.creditor.name)?);
        x.nested(&["CdtrAcct", "Id"], "IBAN", &p.creditor.iban);
        remittance(&mut x, &p.reference, p.structured);
        x.end();
    }
    x.end();
    x.end();
    x.text.push_str("</Document>\n");
    Ok(x.text)
}

/// The reference for the payee: a structured one in its own place, with who made the rules for it;
/// any other text as it is.
fn remittance(x: &mut Xml, text: &str, is_structured: bool) {
    let structured = reference::normalize(text);
    if is_structured && reference::is_valid(&structured) {
        x.start("RmtInf");
        x.start("Strd");
        x.start("CdtrRefInf");
        x.start("Tp");
        x.nested(&["CdOrPrtry"], "Cd", "SCOR");
        let issuer = if structured.starts_with("RF") {
            "ISO"
        } else {
            "BBA"
        };
        x.leaf("Issr", issuer);
        x.end();
        x.leaf("Ref", &structured);
        x.end();
        x.end();
        x.end();
        return;
    }
    let words = latin(text, 140);
    if !words.is_empty() {
        x.nested(&["RmtInf"], "Ustrd", &words);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    fn order() -> Order {
        let day = NaiveDate::from_ymd_opt(2027, 4, 1).unwrap();
        Order {
            message_id: "PR2027-00001".into(),
            created: day.and_hms_opt(9, 0, 0).unwrap(),
            execution_date: day,
            category: None,
            debtor: Party {
                name: "Us".into(),
                iban: "BE68539007547034".into(),
                bic: String::new(),
            },
            payments: vec![Payment {
                end_to_end_id: "PR2027-00001-1".into(),
                amount: dec!(12.5),
                creditor: Party {
                    name: "Them".into(),
                    iban: "NL91ABNA0417164300".into(),
                    bic: String::new(),
                },
                reference: "INV <7>".into(),
                structured: false,
            }],
        }
    }

    fn with(change: impl FnOnce(&mut Payment)) -> Result<String, Error> {
        let mut o = order();
        change(&mut o.payments[0]);
        write(&o, Version::V09)
    }

    #[test]
    fn names_get_letters_a_bank_can_read() {
        assert_eq!(latin("Müller & Søn, Łódź", 70), "Muller + Son, Lodz");
        assert_eq!(latin("Straße_1\n\u{2019}s", 70), "Strasse-1 's");
        assert_eq!(latin("abc def", 4), "abc");
        assert_eq!(name("Θεός"), Err(Error::Name("Θεός".into())));
    }

    #[test]
    fn what_a_bank_would_refuse_is_not_written() {
        assert!(with(|_| {}).unwrap().contains("<Ustrd>INV 7</Ustrd>"));
        assert_eq!(with(|p| p.amount = dec!(0)), Err(Error::Amount(dec!(0))));
        assert_eq!(
            with(|p| p.amount = dec!(1.001)),
            Err(Error::Amount(dec!(1.001)))
        );
        assert_eq!(
            with(|p| p.amount = dec!(1000000000)),
            Err(Error::Amount(dec!(1000000000)))
        );
        assert_eq!(
            with(|p| p.creditor.iban = "TR330006100519786457841326".into()),
            Err(Error::NotSepa("TR330006100519786457841326".into()))
        );
        assert_eq!(
            with(|p| p.end_to_end_id = "a/b".into()),
            Err(Error::Id("a/b".into()))
        );
        let mut twice = order();
        twice.payments.push(twice.payments[0].clone());
        assert_eq!(
            write(&twice, Version::V03),
            Err(Error::SameId("PR2027-00001-1".into()))
        );
        let nothing = Order {
            payments: vec![],
            ..order()
        };
        assert_eq!(write(&nothing, Version::V03), Err(Error::Empty));
        let odd = Order {
            category: Some("supp".into()),
            ..order()
        };
        assert_eq!(
            write(&odd, Version::V03),
            Err(Error::Category("supp".into()))
        );
    }

    #[test]
    fn a_bic_must_have_its_form() {
        assert!(valid_bic("GKCCBEBB") && valid_bic("GEBABEBB36A") && valid_bic("DEUTDEFF500"));
        for wrong in [
            "12345678",
            "GKCCBEB",
            "gkccbebb",
            "GKCCBE1B",
            "GKCCBEBO",
            "GKCCBEBB3",
        ] {
            assert!(!valid_bic(wrong), "{wrong}");
        }
        let bad = |p: &mut Payment| p.creditor.bic = "12345678".into();
        assert_eq!(with(bad), Err(Error::Bic("12345678".into())));
        let mut o = order();
        o.debtor.bic = "BANK".into();
        assert_eq!(write(&o, Version::V03), Err(Error::Bic("BANK".into())));
    }

    #[test]
    fn only_a_reference_the_payee_gave_is_structured() {
        let text = with(|p| p.reference = "090933755493".into()).unwrap();
        assert!(text.contains("<Ustrd>090933755493</Ustrd>"), "{text}");
        let given = with(|p| {
            p.reference = "+++090/9337/55493+++".into();
            p.structured = true;
        })
        .unwrap();
        assert!(given.contains("<Ref>090933755493</Ref>"), "{given}");
        assert!(given.contains("<Issr>BBA</Issr>"), "{given}");
    }
}
