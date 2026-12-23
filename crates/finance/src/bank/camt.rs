//! ISO 20022 bank-to-customer statements (`camt.053`, any version): `BkToCstmrStmt/Stmt`, with
//! its account, its opening (`OPBD`, or `PRCD`) and closing (`CLBD`) booked balances, and its
//! booked entries. An entry is one line, whatever number of transactions it groups; its
//! counterparty and remittance come from its transaction details when it has exactly one.

use chrono::NaiveDate;
use quick_xml::events::Event;
use quick_xml::Reader;
use rust_decimal::Decimal;

use super::{compact, Line, Statement};

/// An element: its local name, text and children.
#[derive(Debug, Default)]
struct Node {
    name: String,
    attrs: Vec<(String, String)>,
    text: String,
    children: Vec<Node>,
}

impl Node {
    fn child(&self, name: &str) -> Option<&Node> {
        self.children.iter().find(|c| c.name == name)
    }

    fn all<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a Node> + 'a {
        self.children.iter().filter(move |c| c.name == name)
    }

    /// The node at a path of child names.
    fn at(&self, path: &[&str]) -> Option<&Node> {
        path.iter().try_fold(self, |n, p| n.child(p))
    }

    /// The trimmed text at a path, empty when missing.
    fn text_at(&self, path: &[&str]) -> String {
        self.at(path)
            .map(|n| n.text.trim().to_string())
            .unwrap_or_default()
    }

    fn attr(&self, name: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.as_str())
    }
}

fn local(name: &str) -> String {
    name.rsplit(':').next().unwrap_or_default().to_string()
}

fn parse_tree(xml: &str) -> Result<Node, String> {
    let mut reader = Reader::from_str(xml);
    let mut stack = vec![Node::default()];
    let bad = |e: &dyn std::fmt::Display| format!("the CAMT.053 file is not valid XML: {e}");
    loop {
        match reader.read_event().map_err(|e| bad(&e))? {
            Event::Start(e) => {
                let mut node = Node {
                    name: local(e.name().as_ref()),
                    ..Node::default()
                };
                for a in e.attributes().flatten() {
                    let value = quick_xml::escape::unescape(&a.value)
                        .map_err(|e| bad(&e))?
                        .to_string();
                    node.attrs.push((local(a.key.as_ref()), value));
                }
                stack.push(node);
            }
            Event::Empty(e) => {
                let node = Node {
                    name: local(e.name().as_ref()),
                    ..Node::default()
                };
                stack.last_mut().expect("root").children.push(node);
            }
            Event::Text(t) => {
                let text = quick_xml::escape::unescape(&t).map_err(|e| bad(&e))?;
                stack.last_mut().expect("root").text.push_str(&text);
            }
            Event::CData(t) => {
                let text = t.into_inner().to_string();
                stack.last_mut().expect("root").text.push_str(&text);
            }
            Event::GeneralRef(r) => {
                let text = match r.resolve_char_ref().map_err(|e| bad(&e))? {
                    Some(c) => c.to_string(),
                    None => {
                        let name = r.into_inner();
                        quick_xml::escape::unescape(&format!("&{name};"))
                            .map_err(|e| bad(&e))?
                            .to_string()
                    }
                };
                stack.last_mut().expect("root").text.push_str(&text);
            }
            Event::End(_) => {
                let node = stack.pop().expect("open element");
                stack
                    .last_mut()
                    .ok_or_else(|| bad(&"unbalanced elements"))?
                    .children
                    .push(node);
            }
            Event::Eof => break,
            _ => {}
        }
    }
    if stack.len() != 1 {
        return Err(bad(&"unclosed elements"));
    }
    Ok(stack.pop().expect("root"))
}

fn amount(node: &Node, what: &str) -> Result<Decimal, String> {
    let raw = node.text_at(&["Amt"]);
    let value: Decimal = raw
        .parse()
        .map_err(|_| format!("{what}: the amount {raw:?} is not a number"))?;
    match node.text_at(&["CdtDbtInd"]).as_str() {
        "CRDT" => Ok(value),
        "DBIT" => Ok(-value),
        other => Err(format!("{what}: credit or debit indicator {other:?}")),
    }
}

fn date(node: Option<&Node>) -> Option<NaiveDate> {
    let n = node?;
    let raw = n.text_at(&["Dt"]);
    let raw = if raw.is_empty() {
        n.text_at(&["DtTm"])
    } else {
        raw
    };
    NaiveDate::parse_from_str(raw.get(..10)?, "%Y-%m-%d").ok()
}

/// The name and account of a party in transaction details, for versions that put the name
/// directly under the party (`Dbtr/Nm`) and those that nest it (`Dbtr/Pty/Nm`).
fn party(parties: &Node, who: &str) -> (String, String) {
    let name = parties
        .at(&[who, "Nm"])
        .or_else(|| parties.at(&[who, "Pty", "Nm"]))
        .map(|n| n.text.trim().to_string())
        .unwrap_or_default();
    let account = format!("{who}Acct");
    let acct = parties
        .at(&[&account, "Id", "IBAN"])
        .or_else(|| parties.at(&[&account, "Id", "Othr", "Id"]))
        .map(|n| compact(&n.text))
        .unwrap_or_default();
    (name, acct)
}

fn line(entry: &Node, n: usize) -> Result<Line, String> {
    let what = format!("entry {n}");
    let amount = amount(entry, &what)?;
    let mut line = Line {
        booking_date: date(entry.child("BookgDt")),
        value_date: date(entry.child("ValDt")),
        amount,
        bank_reference: entry.text_at(&["AcctSvcrRef"]),
        communication: entry.text_at(&["AddtlNtryInf"]),
        ..Line::default()
    };
    if let Some(batch) = entry.all("NtryDtls").find_map(|d| d.child("Btch")) {
        line.batch_reference = batch.text_at(&["PmtInfId"]);
        if line.batch_reference.is_empty() {
            line.batch_reference = batch.text_at(&["MsgId"]);
        }
    }
    let details: Vec<&Node> = entry
        .all("NtryDtls")
        .flat_map(|d| d.all("TxDtls"))
        .collect();
    if let [tx] = details.as_slice() {
        // Money in comes from the debtor, money out goes to the creditor.
        let who = if amount >= Decimal::ZERO {
            "Dbtr"
        } else {
            "Cdtr"
        };
        if let Some(parties) = tx.child("RltdPties") {
            let (name, account) = party(parties, who);
            line.counterparty_name = name;
            line.counterparty_account = account;
        }
        if let Some(remittance) = tx.child("RmtInf") {
            let free: Vec<String> = remittance
                .all("Ustrd")
                .map(|u| u.text.trim().to_string())
                .filter(|u| !u.is_empty())
                .collect();
            if !free.is_empty() {
                line.communication = free.join(" ");
            }
            if let Some(reference) = remittance
                .all("Strd")
                .find_map(|s| s.at(&["CdtrRefInf", "Ref"]))
            {
                line.structured_reference = reference
                    .text
                    .chars()
                    .filter(char::is_ascii_alphanumeric)
                    .collect();
            }
        }
        if line.bank_reference.is_empty() {
            line.bank_reference = tx.text_at(&["Refs", "AcctSvcrRef"]);
        }
    }
    Ok(line)
}

fn statement(stmt: &Node) -> Result<Statement, String> {
    let reference = stmt.text_at(&["Id"]);
    let what = format!("statement {reference}");
    let account = stmt
        .at(&["Acct", "Id", "IBAN"])
        .or_else(|| stmt.at(&["Acct", "Id", "Othr", "Id"]))
        .map(|n| compact(&n.text))
        .ok_or_else(|| format!("{what}: no account"))?;
    let mut currency = stmt.text_at(&["Acct", "Ccy"]);
    let (mut opening, mut closing) = (None, None);
    for bal in stmt.all("Bal") {
        let code = bal.text_at(&["Tp", "CdOrPrtry", "Cd"]);
        let value = amount(bal, &what)?;
        if currency.is_empty() {
            currency = bal
                .at(&["Amt"])
                .and_then(|a| a.attr("Ccy"))
                .unwrap_or_default()
                .to_string();
        }
        match code.as_str() {
            "OPBD" => opening = Some((value, date(bal.child("Dt")))),
            "PRCD" if opening.is_none() => opening = Some((value, date(bal.child("Dt")))),
            "CLBD" => closing = Some((value, date(bal.child("Dt")))),
            _ => {}
        }
    }
    let (opening, _) = opening.ok_or_else(|| format!("{what}: no opening booked balance"))?;
    let (closing, closing_date) =
        closing.ok_or_else(|| format!("{what}: no closing booked balance"))?;
    let statement_date = closing_date
        .or_else(|| {
            stmt.text_at(&["CreDtTm"])
                .get(..10)
                .and_then(|d| NaiveDate::parse_from_str(d, "%Y-%m-%d").ok())
        })
        .ok_or_else(|| format!("{what}: no date"))?;
    let mut lines = Vec::new();
    for (i, entry) in stmt.all("Ntry").enumerate() {
        // Only booked entries move the booked balance.
        let status = entry.text_at(&["Sts"]);
        let status = if status.is_empty() {
            entry.text_at(&["Sts", "Cd"])
        } else {
            status
        };
        if !status.is_empty() && status != "BOOK" {
            continue;
        }
        lines.push(line(entry, i + 1)?);
    }
    Ok(Statement {
        format: "camt053",
        reference: if reference.is_empty() {
            stmt.text_at(&["ElctrncSeqNb"])
        } else {
            reference
        },
        account,
        currency: currency.trim().to_uppercase(),
        date: statement_date,
        opening_balance: opening,
        closing_balance: closing,
        lines,
    })
}

pub(super) fn read(xml: &str) -> Result<Vec<Statement>, String> {
    let root = parse_tree(xml)?;
    let report = root
        .at(&["Document", "BkToCstmrStmt"])
        .ok_or("the XML is not a CAMT.053 bank-to-customer statement")?;
    report.all("Stmt").map(statement).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    pub(crate) const SAMPLE: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<Document xmlns="urn:iso:std:iso:20022:tech:xsd:camt.053.001.02">
  <BkToCstmrStmt>
    <GrpHdr><MsgId>MSG-1</MsgId><CreDtTm>2027-03-02T06:00:00</CreDtTm></GrpHdr>
    <Stmt>
      <Id>2027-061</Id>
      <ElctrncSeqNb>61</ElctrncSeqNb>
      <CreDtTm>2027-03-02T06:00:00</CreDtTm>
      <Acct><Id><IBAN>BE68 5390 0754 7034</IBAN></Id><Ccy>EUR</Ccy></Acct>
      <Bal><Tp><CdOrPrtry><Cd>OPBD</Cd></CdOrPrtry></Tp>
        <Amt Ccy="EUR">1000.00</Amt><CdtDbtInd>CRDT</CdtDbtInd><Dt><Dt>2027-03-01</Dt></Dt></Bal>
      <Bal><Tp><CdOrPrtry><Cd>CLBD</Cd></CdOrPrtry></Tp>
        <Amt Ccy="EUR">1081.50</Amt><CdtDbtInd>CRDT</CdtDbtInd><Dt><Dt>2027-03-01</Dt></Dt></Bal>
      <Ntry>
        <Amt Ccy="EUR">121.00</Amt><CdtDbtInd>CRDT</CdtDbtInd><Sts>BOOK</Sts>
        <BookgDt><Dt>2027-03-01</Dt></BookgDt><ValDt><Dt>2027-03-01</Dt></ValDt>
        <AcctSvcrRef>BANKREF-1</AcctSvcrRef>
        <NtryDtls><TxDtls>
          <RltdPties><Dbtr><Nm>Bike Shop &amp; Co</Nm></Dbtr>
            <DbtrAcct><Id><IBAN>BE71096123456769</IBAN></Id></DbtrAcct></RltdPties>
          <RmtInf><Ustrd>INV2027-00001</Ustrd></RmtInf>
        </TxDtls></NtryDtls>
      </Ntry>
      <Ntry>
        <Amt Ccy="EUR">37.50</Amt><CdtDbtInd>DBIT</CdtDbtInd><Sts><Cd>BOOK</Cd></Sts>
        <BookgDt><Dt>2027-03-01</Dt></BookgDt>
        <NtryDtls><TxDtls>
          <RltdPties><Cdtr><Pty><Nm>Frame Supplier</Nm></Pty></Cdtr>
            <CdtrAcct><Id><IBAN>NL91ABNA0417164300</IBAN></Id></CdtrAcct></RltdPties>
          <RmtInf><Strd><CdtrRefInf><Ref>RF18 5390 0754 7034</Ref></CdtrRefInf></Strd></RmtInf>
        </TxDtls></NtryDtls>
      </Ntry>
      <Ntry>
        <Amt Ccy="EUR">2.00</Amt><CdtDbtInd>DBIT</CdtDbtInd><Sts>BOOK</Sts>
        <BookgDt><Dt>2027-03-01</Dt></BookgDt>
        <AddtlNtryInf>Account fee</AddtlNtryInf>
      </Ntry>
      <Ntry>
        <Amt Ccy="EUR">500.00</Amt><CdtDbtInd>CRDT</CdtDbtInd><Sts>PDNG</Sts>
      </Ntry>
    </Stmt>
  </BkToCstmrStmt>
</Document>"#;

    #[test]
    fn reads_a_statement_with_its_booked_entries() {
        let s = read(SAMPLE).unwrap();
        assert_eq!(s.len(), 1);
        let s = &s[0];
        assert_eq!(s.reference, "2027-061");
        assert_eq!(s.account, "BE68539007547034");
        assert_eq!(s.currency, "EUR");
        assert_eq!(s.date, NaiveDate::from_ymd_opt(2027, 3, 1).unwrap());
        assert_eq!(
            (s.opening_balance, s.closing_balance),
            (dec!(1000.00), dec!(1081.50))
        );
        assert_eq!(s.lines.len(), 3, "the pending entry is left out");
        let l = &s.lines[0];
        assert_eq!(l.amount, dec!(121.00));
        assert_eq!(l.counterparty_name, "Bike Shop & Co");
        assert_eq!(l.counterparty_account, "BE71096123456769");
        assert_eq!(l.communication, "INV2027-00001");
        assert_eq!(l.bank_reference, "BANKREF-1");
        let l = &s.lines[1];
        assert_eq!(l.amount, dec!(-37.50));
        assert_eq!(l.counterparty_name, "Frame Supplier");
        assert_eq!(l.structured_reference, "RF18539007547034");
        assert_eq!(s.lines[2].communication, "Account fee");
        s.check().unwrap();
    }

    #[test]
    fn refuses_what_is_not_a_statement() {
        assert!(read("<Document><Other/></Document>").is_err());
        assert!(read("<Document").is_err());
        let no_closing = SAMPLE.replace("CLBD", "XXXX");
        assert!(read(&no_closing).unwrap_err().contains("closing"));
    }
}

#[cfg(test)]
mod batch_tests {
    use super::*;
    use rust_decimal_macros::dec;

    #[test]
    fn a_batch_keeps_its_payment_information_id() {
        let xml = SAMPLE_BATCH;
        let s = read(xml).unwrap();
        let l = &s[0].lines[0];
        assert_eq!(l.amount, dec!(-850.00));
        assert_eq!(l.batch_reference, "PR2027-00001");
        assert_eq!(
            l.counterparty_name, "",
            "several transfers name no one counterparty"
        );
        s[0].check().unwrap();
    }

    const SAMPLE_BATCH: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<Document xmlns="urn:iso:std:iso:20022:tech:xsd:camt.053.001.02">
  <BkToCstmrStmt>
    <GrpHdr><MsgId>MSG-2</MsgId><CreDtTm>2027-03-03T06:00:00</CreDtTm></GrpHdr>
    <Stmt>
      <Id>2027-062</Id>
      <Acct><Id><IBAN>BE68539007547034</IBAN></Id><Ccy>EUR</Ccy></Acct>
      <Bal><Tp><CdOrPrtry><Cd>OPBD</Cd></CdOrPrtry></Tp>
        <Amt Ccy="EUR">1000.00</Amt><CdtDbtInd>CRDT</CdtDbtInd><Dt><Dt>2027-03-02</Dt></Dt></Bal>
      <Bal><Tp><CdOrPrtry><Cd>CLBD</Cd></CdOrPrtry></Tp>
        <Amt Ccy="EUR">150.00</Amt><CdtDbtInd>CRDT</CdtDbtInd><Dt><Dt>2027-03-02</Dt></Dt></Bal>
      <Ntry>
        <Amt Ccy="EUR">850.00</Amt><CdtDbtInd>DBIT</CdtDbtInd><Sts>BOOK</Sts>
        <BookgDt><Dt>2027-03-02</Dt></BookgDt>
        <NtryDtls>
          <Btch><PmtInfId>PR2027-00001</PmtInfId><NbOfTxs>2</NbOfTxs></Btch>
          <TxDtls><Refs><EndToEndId>PR2027-00001/1</EndToEndId></Refs></TxDtls>
          <TxDtls><Refs><EndToEndId>PR2027-00001/2</EndToEndId></Refs></TxDtls>
        </NtryDtls>
      </Ntry>
    </Stmt>
  </BkToCstmrStmt>
</Document>"#;
}
