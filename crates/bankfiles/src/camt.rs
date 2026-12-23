//! CAMT.053, the ISO 20022 bank statement. The versions differ in where a few names are; those are
//! looked for in each place. Element names are read without their namespace.

use chrono::NaiveDate;
use quick_xml::events::{BytesStart, Event};
use quick_xml::{Reader, XmlVersion};
use rust_decimal::Decimal;

use crate::{compact, reference, tidy, Balance, Detail, Error, Format, Info, Line, Statement};

/// No statement is nested deeper, or has more elements for its size.
const MAX_DEPTH: usize = 64;
const MAX_ELEMENTS: usize = 1_000_000;

#[derive(Debug, Default)]
struct Node {
    name: String,
    /// Without their namespace.
    attributes: Vec<(String, String)>,
    text: String,
    children: Vec<Node>,
}

impl Node {
    fn all<'a, 'n>(&'a self, name: &'n str) -> impl Iterator<Item = &'a Node> + use<'a, 'n> {
        self.children.iter().filter(move |c| c.name == name)
    }

    /// The first element at a path of names.
    fn get(&self, path: &str) -> Option<&Node> {
        path.split('/')
            .try_fold(self, |node, name| node.all(name).next())
    }

    fn text(&self, path: &str) -> &str {
        self.get(path).map_or("", |n| n.text.trim())
    }

    /// The first of some paths that has text.
    fn first(&self, paths: &[&str]) -> &str {
        paths
            .iter()
            .map(|p| self.text(p))
            .find(|t| !t.is_empty())
            .unwrap_or("")
    }

    fn attribute(&self, name: &str) -> &str {
        self.attributes
            .iter()
            .find(|(n, _)| n == name)
            .map_or("", |(_, value)| value)
    }
}

fn xml(e: impl std::fmt::Display) -> Error {
    Error::Xml(e.to_string())
}

fn node(element: &BytesStart<'_>) -> Result<Node, Error> {
    let mut attributes = Vec::new();
    for attribute in element.attributes() {
        let attribute = attribute.map_err(xml)?;
        attributes.push((
            attribute.key.local_name().as_ref().to_owned(),
            attribute
                .normalized_value(XmlVersion::default())
                .map_err(xml)?
                .into_owned(),
        ));
    }
    Ok(Node {
        name: element.local_name().as_ref().to_owned(),
        attributes,
        ..Node::default()
    })
}

/// Reads the document as a tree. Entities other than those of XML itself are refused, so a document
/// cannot grow while it is read.
fn parse(text: &str) -> Result<Node, Error> {
    let mut reader = Reader::from_str(text);
    let mut open = vec![Node::default()];
    let mut elements = 0;
    loop {
        let event = reader.read_event().map_err(xml)?;
        let read = match &event {
            Event::Start(e) | Event::Empty(e) => {
                elements += 1;
                if open.len() > MAX_DEPTH || elements > MAX_ELEMENTS {
                    return Err(xml("it has too many elements"));
                }
                open.push(node(e)?);
                matches!(event, Event::Empty(_))
            }
            Event::End(_) => true,
            Event::Text(t) => {
                add_text(&mut open, t.as_ref());
                false
            }
            Event::CData(t) => {
                add_text(&mut open, t.as_ref());
                false
            }
            Event::GeneralRef(r) => {
                let character = r.resolve_char_ref().map_err(xml)?.map(String::from);
                let known = quick_xml::escape::resolve_predefined_entity(r.as_ref());
                let value = character
                    .as_deref()
                    .or(known)
                    .ok_or_else(|| xml("it uses an entity"))?;
                add_text(&mut open, value);
                false
            }
            Event::DocType(_) => return Err(xml("it has a document type")),
            Event::Eof => break,
            _ => false,
        };
        if read {
            let done = open.pop().ok_or_else(|| xml("it is cut off"))?;
            match open.last_mut() {
                Some(parent) => parent.children.push(done),
                None => return Err(xml("it is cut off")),
            }
        }
    }
    let root = open.pop().filter(|_| open.is_empty());
    root.ok_or_else(|| xml("it is cut off"))
}

fn add_text(open: &mut [Node], text: &str) {
    if let Some(node) = open.last_mut() {
        // A character reference can stand for one that cannot be stored.
        node.text
            .extend(text.chars().map(|c| if c.is_control() { ' ' } else { c }));
    }
}

pub(crate) fn read(bytes: &[u8]) -> Result<Vec<Statement>, Error> {
    let text = match std::str::from_utf8(bytes) {
        Ok(text) => text.to_owned(),
        Err(_) => {
            let declaration = String::from_utf8_lossy(&bytes[..bytes.len().min(100)]);
            if !declaration.to_ascii_lowercase().contains("iso-8859-1") {
                return Err(xml("it is not UTF-8"));
            }
            bytes.iter().map(|b| char::from(*b)).collect()
        }
    };
    let root = parse(&text)?;
    let document = root.get("Document").ok_or(Error::UnknownFormat)?;
    if root.children.len() > 1 || document.children.len() > 1 {
        return Err(xml(
            "it has more than one document: import each of them as a file of its own",
        ));
    }
    let Some(message) = document.get("BkToCstmrStmt") else {
        // The other messages of the same family, and payment files.
        let name = document.children.first().map_or("", |c| c.name.as_str());
        return Err(match name {
            "BkToCstmrAcctRpt" => Error::OtherMessage("camt.052".into()),
            "BkToCstmrDbtCdtNtfctn" => Error::OtherMessage("camt.054".into()),
            "" => Error::UnknownFormat,
            other => Error::OtherMessage(other.to_owned()),
        });
    };
    let statements: Vec<Statement> = message
        .all("Stmt")
        .enumerate()
        .map(|(i, s)| {
            statement(s).map_err(|problem| Error::Statement {
                statement: i + 1,
                problem,
            })
        })
        .collect::<Result<_, _>>()?;
    if statements.is_empty() {
        return Err(xml("it has no statement"));
    }
    Ok(statements)
}

fn statement(s: &Node) -> Result<Statement, String> {
    let account = compact(s.first(&["Acct/Id/IBAN", "Acct/Id/Othr/Id"]));
    if account.is_empty() {
        return Err("the account is missing".into());
    }
    let balance = |codes: &[&str]| {
        codes
            .iter()
            .find_map(|code| s.all("Bal").find(|b| b.text("Tp/CdOrPrtry/Cd") == *code))
    };
    // The closing balance of the day before is the opening balance.
    let opening = balance(&["OPBD", "PRCD"]);
    let closing = balance(&["CLBD"]);
    let (Some(opening), Some(closing)) = (opening, closing) else {
        return Err(
            "it has no opening and closing balance: it is a part of a statement or a provisional \
             one"
            .into(),
        );
    };
    let currency = match s.text("Acct/Ccy") {
        "" => closing.get("Amt").map_or("", |a| a.attribute("Ccy")),
        currency => currency,
    }
    .to_owned();
    if currency.len() != 3 {
        return Err("the currency is missing".into());
    }
    let read = |b: &Node| -> Result<Balance, String> {
        Ok(Balance {
            date: date(b, "Dt")?.ok_or("the date of a balance is missing")?,
            amount: signed(b, &currency)?,
        })
    };
    let (opening, closing) = (read(opening)?, read(closing)?);
    let mut lines = Vec::new();
    for entry in s.all("Ntry") {
        // Expected and informative entries are not in the balance.
        if matches!(entry.first(&["Sts/Cd", "Sts"]), "BOOK" | "") {
            lines.push(line(entry, &currency, closing.date)?);
        }
    }
    Ok(Statement {
        format: Format::Camt053,
        account,
        number: s.first(&["ElctrncSeqNb", "LglSeqNb", "Id"]).to_owned(),
        currency,
        opening,
        closing,
        lines,
    })
}

fn line(entry: &Node, currency: &str, statement_date: NaiveDate) -> Result<Line, String> {
    let amount = signed(entry, currency)?;
    let reversed = entry.text("RvslInd") == "true" || entry.text("RvslInd") == "1";
    let transactions: Vec<&Node> = entry
        .all("NtryDtls")
        .flat_map(|d| d.all("TxDtls"))
        .collect();
    let mut details = Vec::new();
    let mut information = Info::default();
    if let [transaction] = transactions[..] {
        information = info(transaction, amount, reversed);
    } else {
        for transaction in transactions {
            // One without an amount in this currency is kept too, or the batch would look complete.
            let own = part(transaction, amount, currency)?;
            details.push(Detail {
                amount: own.unwrap_or_default(),
                info: info(transaction, own.unwrap_or(amount), reversed),
            });
        }
    }
    if information.communication.is_empty() {
        information.communication = tidy(entry.text("AddtlNtryInf"));
    }
    Ok(Line {
        booking_date: date(entry, "BookgDt")?.unwrap_or(statement_date),
        value_date: date(entry, "ValDt")?,
        amount,
        bank_reference: tidy(entry.first(&["AcctSvcrRef", "NtryRef"])),
        batch: batch(entry),
        info: information,
        details,
    })
}

/// The id of the batch an entry books: each block of details names its batch in its batch block,
/// or else in the references of its transactions; the entry has a batch only when all name the
/// same one.
fn batch(entry: &Node) -> String {
    let mut named: Option<String> = None;
    for block in entry.all("NtryDtls") {
        let own = tidy(block.first(&["Btch/PmtInfId", "Btch/MsgId"]));
        let ids: Vec<String> = if own.is_empty() {
            block
                .all("TxDtls")
                .map(|t| tidy(t.first(&["Refs/PmtInfId", "Refs/MsgId"])))
                .collect()
        } else {
            vec![own]
        };
        for id in ids {
            match &named {
                None => named = Some(id),
                Some(first) if *first != id => return String::new(),
                Some(_) => {}
            }
        }
    }
    named.unwrap_or_default()
}

/// The amount of one transaction of a batch in the currency of the account, when it has one.
fn part(transaction: &Node, entry: Decimal, currency: &str) -> Result<Option<Decimal>, String> {
    let found = ["Amt", "AmtDtls/TxAmt/Amt", "AmtDtls/InstdAmt/Amt"]
        .iter()
        .filter_map(|path| transaction.get(path))
        .find(|a| a.attribute("Ccy") == currency);
    let Some(found) = found else {
        return Ok(None);
    };
    let value = amount(found.text.trim())?;
    let negative = match transaction.text("CdtDbtInd") {
        "DBIT" => true,
        "CRDT" => false,
        _ => entry < Decimal::ZERO,
    };
    Ok(Some(if negative { -value } else { value }))
}

fn info(transaction: &Node, amount: Decimal, reversed: bool) -> Info {
    // Of money received the other party is the debtor; a returned payment keeps its own roles.
    let received = (amount > Decimal::ZERO) != reversed;
    let (name, account) = if received {
        (
            ["RltdPties/Dbtr/Nm", "RltdPties/Dbtr/Pty/Nm"],
            [
                "RltdPties/DbtrAcct/Id/IBAN",
                "RltdPties/DbtrAcct/Id/Othr/Id",
            ],
        )
    } else {
        (
            ["RltdPties/Cdtr/Nm", "RltdPties/Cdtr/Pty/Nm"],
            [
                "RltdPties/CdtrAcct/Id/IBAN",
                "RltdPties/CdtrAcct/Id/Othr/Id",
            ],
        )
    };
    let mut reference = String::new();
    let mut words = Vec::new();
    for remittance in transaction.all("RmtInf") {
        words.extend(remittance.all("Ustrd").map(|u| tidy(&u.text)));
        for structured in remittance.all("Strd") {
            let found = reference::normalize(structured.text("CdtrRefInf/Ref"));
            if reference.is_empty() {
                reference = found;
            } else if !found.is_empty() {
                // One reference is kept as such; the others can still be found in the words.
                words.push(found);
            }
            words.extend(structured.all("AddtlRmtInf").map(|u| tidy(&u.text)));
        }
    }
    if words.iter().all(String::is_empty) {
        words.push(tidy(transaction.text("AddtlTxInf")));
    }
    words.retain(|w| !w.is_empty());
    Info {
        name: tidy(transaction.first(&name)),
        account: compact(transaction.first(&account)),
        reference,
        communication: words.join(" "),
    }
}

fn amount(text: &str) -> Result<Decimal, String> {
    let plain = !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit() || b == b'.');
    let value: Decimal = plain
        .then(|| text.parse().ok())
        .flatten()
        .ok_or_else(|| format!("{text:?} is not an amount"))?;
    if value.normalize().scale() > 2 || value >= Decimal::from(1_000_000_000_000_i64) {
        return Err(format!("the amount {text} does not fit two decimals"));
    }
    Ok(value)
}

/// `Amt` in the currency of the account, negative for a debit.
fn signed(node: &Node, currency: &str) -> Result<Decimal, String> {
    let found = node.get("Amt").ok_or("an amount is missing")?;
    if found.attribute("Ccy") != currency {
        return Err(format!(
            "an amount is in {:?} on an account in {currency}",
            found.attribute("Ccy")
        ));
    }
    let value = amount(found.text.trim())?;
    match node.text("CdtDbtInd") {
        "CRDT" => Ok(value),
        "DBIT" => Ok(-value),
        other => Err(format!("{other:?} is not a credit or a debit")),
    }
}

/// A date, or the date of a time.
fn date(node: &Node, name: &str) -> Result<Option<NaiveDate>, String> {
    let Some(found) = node.get(name) else {
        return Ok(None);
    };
    let text = found.first(&["Dt", "DtTm"]);
    text.get(..10)
        .and_then(|day| day.parse().ok())
        .map(Some)
        .ok_or_else(|| format!("{text:?} is not a date"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    fn balance(code: &str, value: &str, date: &str) -> String {
        format!(
            "<Bal><Tp><CdOrPrtry><Cd>{code}</Cd></CdOrPrtry></Tp><Amt Ccy=\"EUR\">{value}</Amt>\
             <CdtDbtInd>CRDT</CdtDbtInd><Dt><Dt>{date}</Dt></Dt></Bal>"
        )
    }

    fn file(entries: &str, closing: &str) -> String {
        format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
             <Document xmlns=\"urn:iso:std:iso:20022:tech:xsd:camt.053.001.08\"><BkToCstmrStmt>\
             <GrpHdr><MsgId>M1</MsgId></GrpHdr><Stmt><Id>S-12</Id><ElctrncSeqNb>12</ElctrncSeqNb>\
             <Acct><Id><IBAN>BE68539007547034</IBAN></Id><Ccy>EUR</Ccy></Acct>{}{}{entries}\
             </Stmt></BkToCstmrStmt></Document>",
            balance("OPBD", "1000.00", "2027-04-02"),
            balance("CLBD", closing, "2027-04-03"),
        )
    }

    fn entry(value: &str, side: &str, status: &str, details: &str) -> String {
        format!(
            "<Ntry><Amt Ccy=\"EUR\">{value}</Amt><CdtDbtInd>{side}</CdtDbtInd>{status}\
             <BookgDt><DtTm>2027-04-03T10:00:00+02:00</DtTm></BookgDt>\
             <AcctSvcrRef>REF1</AcctSvcrRef><NtryDtls>{details}</NtryDtls></Ntry>"
        )
    }

    const OLD: &str = "<Sts>BOOK</Sts>";
    const NEW: &str = "<Sts><Cd>BOOK</Cd></Sts>";

    #[test]
    fn the_names_of_every_version_are_read() {
        let received = "<TxDtls><RltdPties><Dbtr><Pty><Nm>Alpha &amp; Zn. NV</Nm></Pty></Dbtr>\
             <DbtrAcct><Id><IBAN>BE12 2017 0262 5236</IBAN></Id></DbtrAcct>\
             <Cdtr><Pty><Nm>ACME</Nm></Pty></Cdtr></RltdPties><RmtInf><Strd><CdtrRefInf>\
             <Tp><CdOrPrtry><Cd>SCOR</Cd></CdOrPrtry><Issr>BBA</Issr></Tp>\
             <Ref>090933755493</Ref></CdtrRefInf></Strd></RmtInf></TxDtls>";
        let paid = "<TxDtls><RltdPties><Dbtr><Nm>ACME</Nm></Dbtr><Cdtr><Nm>Beta</Nm></Cdtr>\
             </RltdPties><RmtInf><Ustrd>Invoice\n  F&#233;55</Ustrd><Ustrd>April</Ustrd></RmtInf></TxDtls>";
        let entries = [
            entry("121.00", "CRDT", NEW, received),
            entry("50.5", "DBIT", OLD, paid),
            entry("999.00", "CRDT", "<Sts><Cd>PDNG</Cd></Sts>", ""),
        ]
        .concat();
        let s = crate::read(file(&entries, "1070.50").as_bytes())
            .unwrap()
            .remove(0);
        assert_eq!(
            (s.account.as_str(), s.number.as_str()),
            ("BE68539007547034", "12")
        );
        let [received, paid] = &s.lines[..] else {
            panic!("{:?}", s.lines)
        };
        assert_eq!(received.amount, dec!(121));
        assert_eq!(received.info.name, "Alpha & Zn. NV");
        assert_eq!(received.info.account, "BE12201702625236");
        assert_eq!(received.info.reference, "090933755493");
        assert_eq!(
            received.booking_date,
            NaiveDate::from_ymd_opt(2027, 4, 3).unwrap()
        );
        assert_eq!(paid.amount, dec!(-50.5));
        assert_eq!(paid.info.name, "Beta");
        assert_eq!(paid.info.communication, "Invoice F\u{e9}55 April");
    }

    #[test]
    fn the_id_of_a_batch_we_sent_is_kept() {
        let tx = |id: &str| {
            format!("<TxDtls><Refs><PmtInfId>{id}</PmtInfId><EndToEndId>{id}-1</EndToEndId></Refs></TxDtls>")
        };
        let entries = [
            entry(
                "100.00",
                "DBIT",
                NEW,
                "<Btch><PmtInfId>PAY2027-00001</PmtInfId></Btch>",
            ),
            entry(
                "100.00",
                "DBIT",
                NEW,
                &[tx("PAY2027-00002"), tx("PAY2027-00002")].concat(),
            ),
            entry(
                "100.00",
                "DBIT",
                NEW,
                &[tx("PAY2027-00003"), tx("OTHER")].concat(),
            ),
            entry(
                "100.00",
                "DBIT",
                NEW,
                "<Btch><PmtInfId>PAY2027-00004</PmtInfId></Btch></NtryDtls>\
                 <NtryDtls><Btch><PmtInfId>PAY2027-00005</PmtInfId></Btch>",
            ),
            entry(
                "100.00",
                "DBIT",
                NEW,
                "</NtryDtls><NtryDtls><Btch><MsgId>PAY2027-00006</MsgId></Btch>",
            ),
            // A block naming its batch only in its transactions disagrees with a later batch block.
            entry(
                "100.00",
                "DBIT",
                NEW,
                &[
                    tx("PAY2027-00007"),
                    "</NtryDtls><NtryDtls><Btch><PmtInfId>PAY2027-00008</PmtInfId></Btch>".into(),
                ]
                .concat(),
            ),
        ]
        .concat();
        let s = crate::read(file(&entries, "400.00").as_bytes())
            .unwrap()
            .remove(0);
        let batches: Vec<&str> = s.lines.iter().map(|l| l.batch.as_str()).collect();
        assert_eq!(
            batches,
            [
                "PAY2027-00001",
                "PAY2027-00002",
                "",
                "",
                "PAY2027-00006",
                ""
            ]
        );
    }

    #[test]
    fn a_batch_keeps_its_transactions() {
        let one = |value: &str, text: &str| {
            format!(
                "<TxDtls><AmtDtls><TxAmt><Amt Ccy=\"EUR\">{value}</Amt></TxAmt></AmtDtls>\
                 <RmtInf><Ustrd>{text}</Ustrd></RmtInf></TxDtls>"
            )
        };
        let details = one("100.00", "INV-1") + &one("200.00", "INV-2");
        let text = file(&entry("300.00", "CRDT", NEW, &details), "1300.00");
        let s = crate::read(text.as_bytes()).unwrap().remove(0);
        assert_eq!(s.lines.len(), 1);
        let parts: Vec<_> = s.lines[0]
            .details
            .iter()
            .map(|d| (d.amount, d.info.communication.as_str()))
            .collect();
        assert_eq!(parts, [(dec!(100), "INV-1"), (dec!(200), "INV-2")]);
    }

    #[test]
    fn a_transaction_in_another_currency_stays_in_the_batch() {
        let one = |currency: &str, side: &str| {
            format!(
                "<TxDtls><Amt Ccy=\"{currency}\">100.00</Amt><CdtDbtInd>{side}</CdtDbtInd></TxDtls>"
            )
        };
        let details = one("EUR", "CRDT") + &one("USD", "CRDT") + &one("USD", "DBIT");
        let text = file(&entry("100.00", "CRDT", NEW, &details), "1100.00");
        let s = crate::read(text.as_bytes()).unwrap().remove(0);
        let amounts: Vec<_> = s.lines[0].details.iter().map(|d| d.amount).collect();
        assert_eq!(amounts, [dec!(100), dec!(0), dec!(0)]);
    }

    #[test]
    fn a_returned_payment_names_the_party_that_was_paid() {
        let details = "<TxDtls><RltdPties><Dbtr><Nm>ACME</Nm></Dbtr><Cdtr><Nm>Beta</Nm></Cdtr>\
             </RltdPties></TxDtls>";
        let returned = entry(
            "20.00",
            "CRDT",
            &format!("<RvslInd>true</RvslInd>{NEW}"),
            details,
        );
        let s = crate::read(file(&returned, "1020.00").as_bytes())
            .unwrap()
            .remove(0);
        assert_eq!(s.lines[0].info.name, "Beta");
    }

    #[test]
    fn a_damaged_or_other_message_is_refused() {
        let good = file(&entry("121.00", "CRDT", NEW, ""), "1121.00");
        assert!(crate::read(good.as_bytes()).is_ok());
        let refused = |text: &str| crate::read(text.as_bytes()).unwrap_err().to_string();
        assert!(refused(&good.replace("1121.00", "1120.00")).contains("closing balance 1120"));
        assert!(refused(&good[..good.len() - 40]).contains("damaged"));
        assert!(refused(&good.replace("BkToCstmrStmt", "BkToCstmrAcctRpt")).contains("camt.052"));
        assert!(refused(&good.replace(">CLBD<", ">ITBD<")).contains("part of a statement"));
        assert!(
            refused(&good.replace("121.00</Amt><CdtDbtInd>CRDT", "121.00</Amt><CdtDbtInd>X"))
                .contains("credit or a debit")
        );
        assert!(refused(&good.replace(">121.00", ">1.2e2")).contains("not an amount"));
        assert!(refused(&good.replace("Ccy=\"EUR\">121", "Ccy=\"USD\">121")).contains("USD"));
        let second = good.split_once('\n').unwrap().1;
        for text in [good.clone() + &good, good.clone() + second] {
            assert!(refused(&text).contains("more than one document"));
        }
        let entity = good.replace("<Document", "<!DOCTYPE x [<!ENTITY a \"aaaa\">]><Document");
        assert!(refused(&entity).contains("document type"));
        assert!(refused("<html></html>").contains("not a CODA or CAMT.053"));
        assert!(refused(&"<a>".repeat(100)).contains("too many elements"));
    }
}
