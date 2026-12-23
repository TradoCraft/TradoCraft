//! SEPA credit transfer files, ISO 20022 `pain.001.001.03`, as the Belgian banks' implementation
//! guidelines (Febelfin, 2025 version 1.3) describe them: one payment information block in
//! euros, batch booking, service level SEPA, charges following the service level, and no postal
//! addresses. Texts are limited to the Latin character set the banks accept: accents are dropped
//! and other characters become spaces.

use chrono::{NaiveDate, NaiveDateTime};
use rust_decimal::Decimal;
use unicode_normalization::UnicodeNormalization;

/// One transfer to a creditor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transfer {
    /// Unique in the file, and given back on the statement: at most 35 characters.
    pub end_to_end_id: String,
    pub amount: Decimal,
    pub iban: String,
    /// Empty when unknown: SEPA transfers do not need it.
    pub bic: String,
    pub name: String,
    /// The reference: the 12 digits of a Belgian structured communication (`BBA`), an `RF`
    /// reference (`ISO`), or free text (empty scheme).
    pub remittance: String,
    pub scheme: &'static str,
}

/// A file paying `transfers` from the debtor's account.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreditTransfer {
    /// The message id, also used as the payment information id: what the statement gives back
    /// for the batch. At most 35 characters.
    pub message_id: String,
    pub created: NaiveDateTime,
    pub execution_date: NaiveDate,
    pub debtor_name: String,
    pub debtor_iban: String,
    pub debtor_bic: String,
    pub transfers: Vec<Transfer>,
}

/// Text in the character set of the guidelines: `a-z A-Z 0-9 / - ? : ( ) . , ' +` and space.
/// Accents are dropped, a few letters spelt out, other characters become a space; runs of
/// spaces are one, and the text is cut at `max` characters.
pub fn latin(text: &str, max: usize) -> String {
    let mut out = String::new();
    for c in text.nfd() {
        let mapped: &str = match c {
            'a'..='z' | 'A'..='Z' | '0'..='9' => {
                out.push(c);
                continue;
            }
            '/' | '-' | '?' | ':' | '(' | ')' | '.' | ',' | '\'' | '+' => {
                out.push(c);
                continue;
            }
            '&' => "+",
            'ß' => "ss",
            'æ' => "ae",
            'Æ' => "AE",
            'œ' => "oe",
            'Œ' => "OE",
            'ø' => "o",
            'Ø' => "O",
            'ł' => "l",
            'Ł' => "L",
            'đ' => "d",
            'Đ' => "D",
            c if unicode_normalization::char::is_combining_mark(c) => "",
            _ => " ",
        };
        out.push_str(mapped);
    }
    let words: Vec<&str> = out.split_whitespace().collect();
    words
        .join(" ")
        .chars()
        .take(max)
        .collect::<String>()
        .trim()
        .to_string()
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('\'', "&apos;")
}

fn amount(value: Decimal) -> String {
    let mut v = value;
    v.rescale(2);
    v.to_string()
}

fn agent(bic: &str) -> String {
    if bic.is_empty() {
        "<FinInstnId><Othr><Id>NOTPROVIDED</Id></Othr></FinInstnId>".into()
    } else {
        format!("<FinInstnId><BIC>{bic}</BIC></FinInstnId>")
    }
}

impl CreditTransfer {
    pub fn total(&self) -> Decimal {
        self.transfers.iter().map(|t| t.amount).sum()
    }

    /// The file. Refuses what the bank would: no transfers, an amount that is not positive, or
    /// a text that is empty once it is in the bank's character set.
    pub fn write(&self) -> Result<String, String> {
        if self.transfers.is_empty() {
            return Err("a payment file needs at least one transfer".into());
        }
        let debtor = latin(&self.debtor_name, 70);
        if debtor.is_empty() {
            return Err("the company needs a name for the payment file".into());
        }
        let id = escape(&self.message_id);
        let count = self.transfers.len();
        let total = amount(self.total());
        let mut x = String::new();
        x.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
        x.push_str(
            "<Document xmlns=\"urn:iso:std:iso:20022:tech:xsd:pain.001.001.03\" \
             xmlns:xsi=\"http://www.w3.org/2001/XMLSchema-instance\">\n",
        );
        x.push_str("<CstmrCdtTrfInitn>\n");
        x.push_str(&format!(
            "<GrpHdr><MsgId>{id}</MsgId><CreDtTm>{}</CreDtTm><NbOfTxs>{count}</NbOfTxs>\
             <CtrlSum>{total}</CtrlSum><InitgPty><Nm>{}</Nm></InitgPty></GrpHdr>\n",
            self.created.format("%Y-%m-%dT%H:%M:%S"),
            escape(&debtor)
        ));
        x.push_str(&format!(
            "<PmtInf><PmtInfId>{id}</PmtInfId><PmtMtd>TRF</PmtMtd><BtchBookg>true</BtchBookg>\
             <NbOfTxs>{count}</NbOfTxs><CtrlSum>{total}</CtrlSum>\
             <PmtTpInf><SvcLvl><Cd>SEPA</Cd></SvcLvl><CtgyPurp><Cd>SUPP</Cd></CtgyPurp></PmtTpInf>\
             <ReqdExctnDt>{}</ReqdExctnDt><Dbtr><Nm>{}</Nm></Dbtr>\
             <DbtrAcct><Id><IBAN>{}</IBAN></Id></DbtrAcct><DbtrAgt>{}</DbtrAgt>\
             <ChrgBr>SLEV</ChrgBr>\n",
            self.execution_date.format("%Y-%m-%d"),
            escape(&debtor),
            self.debtor_iban,
            agent(&self.debtor_bic)
        ));
        for t in &self.transfers {
            if t.amount <= Decimal::ZERO || t.amount.scale() > 2 {
                return Err(format!(
                    "transfer {}: the amount must be positive",
                    t.end_to_end_id
                ));
            }
            let name = latin(&t.name, 70);
            if name.is_empty() {
                return Err(format!(
                    "transfer {}: the creditor has no name",
                    t.end_to_end_id
                ));
            }
            let remittance = match t.scheme {
                "BBA" | "ISO" => format!(
                    "<Strd><CdtrRefInf><Tp><CdOrPrtry><Cd>SCOR</Cd></CdOrPrtry>\
                     <Issr>{}</Issr></Tp><Ref>{}</Ref></CdtrRefInf></Strd>",
                    t.scheme,
                    escape(&t.remittance)
                ),
                _ => {
                    let text = latin(&t.remittance, 140);
                    if text.is_empty() {
                        String::new()
                    } else {
                        format!("<Ustrd>{}</Ustrd>", escape(&text))
                    }
                }
            };
            let creditor_agent = if t.bic.is_empty() {
                String::new()
            } else {
                format!("<CdtrAgt>{}</CdtrAgt>", agent(&t.bic))
            };
            x.push_str(&format!(
                "<CdtTrfTxInf><PmtId><EndToEndId>{}</EndToEndId></PmtId>\
                 <Amt><InstdAmt Ccy=\"EUR\">{}</InstdAmt></Amt>{creditor_agent}\
                 <Cdtr><Nm>{}</Nm></Cdtr><CdtrAcct><Id><IBAN>{}</IBAN></Id></CdtrAcct>{}\
                 </CdtTrfTxInf>\n",
                escape(&t.end_to_end_id),
                amount(t.amount),
                escape(&name),
                t.iban,
                if remittance.is_empty() {
                    String::new()
                } else {
                    format!("<RmtInf>{remittance}</RmtInf>")
                }
            ));
        }
        x.push_str("</PmtInf>\n</CstmrCdtTrfInitn>\n</Document>\n");
        Ok(x)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    fn file() -> CreditTransfer {
        CreditTransfer {
            message_id: "PR2027-00001".into(),
            created: NaiveDate::from_ymd_opt(2027, 3, 1)
                .unwrap()
                .and_hms_opt(10, 0, 0)
                .unwrap(),
            execution_date: NaiveDate::from_ymd_opt(2027, 3, 2).unwrap(),
            debtor_name: "Vélos & Cie".into(),
            debtor_iban: "BE68539007547034".into(),
            debtor_bic: "GEBABEBB".into(),
            transfers: vec![
                Transfer {
                    end_to_end_id: "PR2027-00001/1".into(),
                    amount: dec!(535.25),
                    iban: "BE78310000000086".into(),
                    bic: "BBRUBEBB".into(),
                    name: "SocMetal".into(),
                    remittance: "010806817183".into(),
                    scheme: "BBA",
                },
                Transfer {
                    end_to_end_id: "PR2027-00001/2".into(),
                    amount: dec!(1400),
                    iban: "FR1420041010050500013M02606".into(),
                    bic: String::new(),
                    name: "Société <Télé> Straße".into(),
                    remittance: "Invoices F-12 & F-13".into(),
                    scheme: "",
                },
            ],
        }
    }

    #[test]
    fn a_file_follows_the_guidelines() {
        let xml = file().write().unwrap();
        assert!(xml.contains("xmlns=\"urn:iso:std:iso:20022:tech:xsd:pain.001.001.03\""));
        assert!(xml.contains(
            "<GrpHdr><MsgId>PR2027-00001</MsgId><CreDtTm>2027-03-01T10:00:00</CreDtTm>\
             <NbOfTxs>2</NbOfTxs><CtrlSum>1935.25</CtrlSum><InitgPty><Nm>Velos + Cie</Nm>"
        ));
        assert!(xml.contains("<PmtInfId>PR2027-00001</PmtInfId><PmtMtd>TRF</PmtMtd>"));
        assert!(xml.contains("<ReqdExctnDt>2027-03-02</ReqdExctnDt>"));
        assert!(xml.contains("<DbtrAgt><FinInstnId><BIC>GEBABEBB</BIC></FinInstnId></DbtrAgt>"));
        assert!(xml
            .contains("<Issr>BBA</Issr></Tp><Ref>010806817183</Ref></CdtrRefInf></Strd></RmtInf>"));
        assert!(xml.contains("<InstdAmt Ccy=\"EUR\">1400.00</InstdAmt>"));
        assert!(xml.contains("<Cdtr><Nm>Societe Tele Strasse</Nm></Cdtr>"));
        assert!(xml.contains("<Ustrd>Invoices F-12 + F-13</Ustrd>"));
        // No creditor agent without a BIC.
        assert_eq!(xml.matches("<CdtrAgt>").count(), 1);
        // Well-formed.
        let mut reader = quick_xml::Reader::from_str(&xml);
        loop {
            match reader.read_event() {
                Ok(quick_xml::events::Event::Eof) => break,
                Ok(_) => {}
                Err(e) => panic!("{e}"),
            }
        }
    }

    #[test]
    fn a_file_without_transfers_or_with_a_bad_amount_is_refused() {
        let mut f = file();
        f.transfers[1].amount = dec!(0);
        assert!(f.write().is_err());
        f.transfers.clear();
        assert!(f.write().is_err());
    }

    #[test]
    fn text_is_kept_to_the_latin_set() {
        assert_eq!(latin("  Łódź  — Ørsted & Søn ", 70), "Lodz Orsted + Son");
        assert_eq!(latin("abc def", 5), "abc d");
        assert_eq!(latin("€", 5), "");
    }
}
