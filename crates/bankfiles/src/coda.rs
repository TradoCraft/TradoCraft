//! CODA, version 2: records of 128 characters in fixed positions. A statement is a header (0), the
//! old balance (1), movements (2.1 to 2.3) with information (3.1 to 3.3), the new balance (8),
//! free text (4) and a trailer (9) with the number of records and the totals.
//!
//! The first digit of a transaction code says what a movement is: 0 to 3 change the balance, 5 to 9
//! are the details of the movement with the same sequence number.

use chrono::NaiveDate;
use rust_decimal::Decimal;

use crate::{compact, reference, tidy, Balance, Detail, Error, Format, Info, Line, Statement};

const LENGTH: usize = 128;

/// One record: its line in the file and its characters.
struct Record {
    line: usize,
    text: Vec<char>,
}

impl Record {
    /// The characters from position `from` to `to`, counted from 1 as the standard does.
    fn at(&self, from: usize, to: usize) -> String {
        self.text[from - 1..to].iter().collect()
    }

    fn error(&self, problem: impl Into<String>) -> Error {
        Error::Coda {
            line: self.line,
            problem: problem.into(),
        }
    }

    /// An amount with three decimals, of which the last must be zero.
    fn amount(&self, from: usize) -> Result<Decimal, Error> {
        let text = self.at(from, from + 14);
        let digits = text.bytes().all(|b| b.is_ascii_digit());
        let value: i64 = digits
            .then(|| text.parse().ok())
            .flatten()
            .ok_or_else(|| self.error(format!("{text:?} is not an amount")))?;
        if value % 10 != 0 {
            return Err(self.error("the amount has more than two decimals"));
        }
        Ok(Decimal::new(value / 10, 2))
    }

    /// The amount after a sign: 0 is in favour of the account holder, 1 is not.
    fn signed(&self, sign: usize) -> Result<Decimal, Error> {
        let amount = self.amount(sign + 1)?;
        match self.text[sign - 1] {
            '0' => Ok(amount),
            '1' => Ok(-amount),
            other => Err(self.error(format!("{other:?} is not a sign"))),
        }
    }

    /// A date as DDMMYY; none when it is not filled in.
    fn date(&self, from: usize) -> Result<Option<NaiveDate>, Error> {
        let text = self.at(from, from + 5);
        if text.trim().is_empty() || text == "000000" {
            return Ok(None);
        }
        let number = |range: std::ops::Range<usize>| text.get(range)?.parse::<u32>().ok();
        let date = || {
            let year = 2000 + i32::try_from(number(4..6)?).ok()?;
            NaiveDate::from_ymd_opt(year, number(2..4)?, number(0..2)?)
        };
        date()
            .map(Some)
            .ok_or_else(|| self.error(format!("{text:?} is not a date")))
    }

    fn required_date(&self, from: usize) -> Result<NaiveDate, Error> {
        self.date(from)?
            .ok_or_else(|| self.error("a date is missing"))
    }
}

/// A movement while its records are read. The text of a communication goes on in later records and
/// is cut in fixed positions, so it is joined as it is.
struct Movement {
    line: usize,
    sequence: String,
    number: String,
    kind: char,
    amount: Decimal,
    booking_date: NaiveDate,
    value_date: Option<NaiveDate>,
    bank_reference: String,
    communication: Communication,
    name: String,
    account: String,
    information: Vec<Communication>,
}

struct Communication {
    structured: bool,
    text: String,
}

impl Communication {
    fn read(record: &Record, kind: usize, to: usize) -> Self {
        Communication {
            structured: record.text[kind - 1] == '1',
            text: record.at(kind + 1, to),
        }
    }

    /// The type of a structured communication and its text.
    fn parts(&self) -> Option<(String, String)> {
        self.structured.then(|| {
            (
                self.text.chars().take(3).collect(),
                self.text.chars().skip(3).collect(),
            )
        })
    }
}

/// What some movements paid and received.
fn total<'a>(movements: impl Iterator<Item = &'a Movement>) -> (Decimal, Decimal) {
    movements.fold((Decimal::ZERO, Decimal::ZERO), |(debit, credit), m| {
        if m.amount.is_sign_negative() {
            (debit - m.amount, credit)
        } else {
            (debit, credit + m.amount)
        }
    })
}

impl Movement {
    /// Whether it is a movement, by its type, and not a detail of one.
    fn counts(&self) -> bool {
        matches!(self.kind, '0'..='3')
    }

    fn info(&self) -> Info {
        let mut info = Info {
            name: self.name.clone(),
            account: self.account.clone(),
            ..Info::default()
        };
        let mut words = Vec::new();
        match self.communication.parts() {
            None => words.push(tidy(&self.communication.text)),
            Some((kind, text)) => match kind.as_str() {
                // A creditor reference; a Belgian communication, also one the bank restored.
                "100" => info.reference = reference::normalize(&text),
                "101" | "102" => {
                    info.reference =
                        reference::normalize(&text.chars().take(12).collect::<String>());
                }
                // A direct debit: the words are after the creditor and the mandate.
                "127" => words.push(tidy(&text.chars().skip(79).take(62).collect::<String>())),
                _ => words.push(tidy(&text)),
            },
        }
        for information in &self.information {
            match information.parts() {
                None => words.push(tidy(&information.text)),
                // The name and address of the other party.
                Some((kind, text)) if kind == "001" && info.name.is_empty() => {
                    info.name = tidy(&text.chars().take(70).collect::<String>());
                }
                Some(_) => {}
            }
        }
        words.retain(|w| !w.is_empty());
        info.communication = words.join(" ");
        info
    }
}

/// The records one by one: a record takes far more room than a short line of the file, so they are
/// not kept before the file is known to be right so far.
fn records(text: &str) -> impl Iterator<Item = Result<Record, Error>> + '_ {
    text.lines().enumerate().filter_map(|(i, line)| {
        let line = line.trim_end_matches(['\r', '\u{1a}']);
        if line.is_empty() {
            return None;
        }
        let mut characters: Vec<char> = line
            .chars()
            .take(LENGTH + 1)
            .map(|c| if c.is_control() { ' ' } else { c })
            .collect();
        let long = characters.len() > LENGTH;
        // Spaces at the end get lost on the way.
        characters.resize(LENGTH, ' ');
        let record = Record {
            line: i + 1,
            text: characters,
        };
        Some(if long {
            let length = line.chars().count();
            Err(record.error(format!("{length} characters where CODA has {LENGTH}")))
        } else {
            Ok(record)
        })
    })
}

pub(crate) fn read(bytes: &[u8]) -> Result<Vec<Statement>, Error> {
    // Every byte is a character in ISO 8859-1, so the positions stay right if it is not UTF-8.
    let text = match std::str::from_utf8(bytes) {
        Ok(text) => text.to_owned(),
        Err(_) => bytes.iter().map(|b| char::from(*b)).collect(),
    };
    let mut statements = Vec::new();
    let mut open: Option<Reader> = None;
    // The trailer of the last statement, when it says that another one follows.
    let mut more: Option<usize> = None;
    for record in records(&text) {
        let record = record?;
        match (record.text[0], open.as_mut()) {
            ('0', None) => open = Some(Reader::new(&record)?),
            ('0', Some(_)) => {
                return Err(record.error("a new statement starts before the end of the last one"))
            }
            ('9', Some(_)) => {
                if let Some(reader) = open.take() {
                    statements.push(reader.finish(&record)?);
                    more = (record.text[127] == '1').then_some(record.line);
                }
            }
            (_, Some(reader)) => reader.take(&record)?,
            (_, None) => return Err(record.error("this record is outside a statement")),
        }
    }
    if let Some(reader) = open {
        return Err(Error::Coda {
            line: reader.last_line,
            problem: "the file stops before the end of the statement".into(),
        });
    }
    if let Some(line) = more {
        return Err(Error::Coda {
            line,
            problem: "the bank wrote another statement after this one: the file is not complete"
                .into(),
        });
    }
    Ok(statements)
}

struct Reader {
    created: NaiveDate,
    opening: Option<Opening>,
    closing: Option<Balance>,
    movements: Vec<Movement>,
    /// The records the trailer counts: 1, 2, 3 and 8.
    counted: usize,
    last_line: usize,
}

struct Opening {
    account: String,
    currency: String,
    number: String,
    /// The date is not always filled in.
    date: Option<NaiveDate>,
    amount: Decimal,
}

impl Reader {
    fn new(record: &Record) -> Result<Self, Error> {
        if record.text[127] != '2' {
            return Err(record.error("this is not version 2 of CODA; ask the bank for version 2"));
        }
        Ok(Reader {
            created: record.required_date(6)?,
            opening: None,
            closing: None,
            movements: Vec::new(),
            counted: 0,
            last_line: record.line,
        })
    }

    fn take(&mut self, record: &Record) -> Result<(), Error> {
        self.last_line = record.line;
        let kind = (record.text[0], record.text[1]);
        if kind.0 == '4' {
            return Ok(());
        }
        self.counted += 1;
        if self.opening.is_some() == (kind.0 == '1') || self.closing.is_some() {
            return Err(record.error("this record is in the wrong place"));
        }
        match kind {
            ('1', structure) => {
                let (account, currency) = account(record, structure)?;
                self.opening = Some(Opening {
                    account,
                    currency,
                    number: record.at(126, 128).trim().to_owned(),
                    date: record.date(59)?,
                    amount: record.signed(43)?,
                });
            }
            ('8', _) => {
                self.closing = Some(Balance {
                    date: record.required_date(58)?,
                    amount: record.signed(42)?,
                });
            }
            ('2', '1') => self.movements.push(Movement {
                line: record.line,
                sequence: record.at(3, 6),
                number: record.at(3, 10),
                kind: record.text[53],
                amount: record.signed(32)?,
                booking_date: record.required_date(116)?,
                value_date: record.date(48)?,
                bank_reference: tidy(&record.at(11, 31)),
                communication: Communication::read(record, 62, 115),
                name: String::new(),
                account: String::new(),
                information: Vec::new(),
            }),
            ('2', '2' | '3') => {
                let movement = self.movement(record, 10)?;
                if kind.1 == '2' {
                    movement.communication.text.push_str(&record.at(11, 63));
                } else {
                    movement.account = counterparty(record);
                    movement.name = tidy(&record.at(48, 82));
                    movement.communication.text.push_str(&record.at(83, 125));
                }
            }
            // Information has its own detail number, so only the sequence number is the same.
            ('3', '1') => {
                let information = Communication::read(record, 40, 113);
                self.movement(record, 6)?.information.push(information);
            }
            ('3', '2' | '3') => {
                let to = if kind.1 == '2' { 115 } else { 100 };
                let more = record.at(11, to);
                let information = &mut self.movement(record, 6)?.information;
                match information.last_mut() {
                    Some(i) => i.text.push_str(&more),
                    None => return Err(record.error("this record is in the wrong place")),
                }
            }
            _ => return Err(record.error("CODA has no such record")),
        }
        Ok(())
    }

    /// The movement a following record belongs to: the last one, with the same number up to `to`.
    fn movement(&mut self, record: &Record, to: usize) -> Result<&mut Movement, Error> {
        let number = record.at(3, to);
        self.movements
            .last_mut()
            .filter(|m| m.number.starts_with(&number))
            .ok_or_else(|| record.error("this record belongs to no movement before it"))
    }

    fn finish(self, trailer: &Record) -> Result<Statement, Error> {
        let opening = self
            .opening
            .ok_or_else(|| trailer.error("the statement has no opening balance"))?;
        let count = trailer.at(17, 22);
        if count.trim().parse() != Ok(self.counted) {
            return Err(trailer.error(format!(
                "the statement has {} records and should have {}: the file is not complete",
                self.counted,
                count.trim()
            )));
        }
        // A day without movements has no new balance.
        let closing = match self.closing {
            Some(closing) => closing,
            None if self.movements.is_empty() => Balance {
                date: self.created,
                amount: opening.amount,
            },
            None => return Err(trailer.error("the statement has no closing balance")),
        };
        // The totals are of the movements with detail number 0000. Some banks give a movement
        // another detail number, and not all of those leave it out of their totals. Whether it is a
        // movement of its own or a detail of the one before follows from the balance.
        let main = |m: &&Movement| m.counts() && m.number.ends_with("0000");
        let every = |m: &&Movement| m.counts();
        let totals = (trailer.amount(23)?, trailer.amount(38)?);
        let (of_main, of_all) = (
            total(self.movements.iter().filter(main)),
            total(self.movements.iter().filter(every)),
        );
        if totals != of_main && totals != of_all {
            return Err(trailer.error(format!(
                "the movements add up to {} paid and {} received, not to the totals of the bank",
                of_main.0, of_main.1
            )));
        }
        let only_main = totals != of_all
            && opening.amount + of_main.1 - of_main.0 == closing.amount
            && of_main != of_all;
        let mut lines: Vec<Line> = Vec::new();
        let mut sequence = String::new();
        for m in &self.movements {
            if m.counts() && (!only_main || main(&m)) {
                sequence.clone_from(&m.sequence);
                lines.push(Line {
                    booking_date: m.booking_date,
                    value_date: m.value_date,
                    amount: m.amount,
                    bank_reference: m.bank_reference.clone(),
                    batch: String::new(),
                    info: m.info(),
                    details: Vec::new(),
                });
                continue;
            }
            let line = lines
                .last_mut()
                .filter(|_| matches!(m.kind, '0'..='3' | '5'..='9') && m.sequence == sequence)
                .ok_or_else(|| Error::Coda {
                    line: m.line,
                    problem: "this detail belongs to no movement before it".into(),
                })?;
            // 9 is a detail of the detail before it, which has the amount already.
            if m.kind != '9' {
                line.details.push(Detail {
                    amount: m.amount,
                    info: m.info(),
                });
            }
        }
        Ok(Statement {
            format: Format::Coda,
            account: opening.account,
            currency: opening.currency,
            number: opening.number,
            opening: Balance {
                date: opening.date.unwrap_or(closing.date),
                amount: opening.amount,
            },
            closing,
            lines,
        })
    }
}

/// The account of the statement and its currency.
fn account(record: &Record, structure: char) -> Result<(String, String), Error> {
    let (account, currency) = match structure {
        '0' => (belgian_iban(&compact(&record.at(6, 17))), record.at(19, 21)),
        '1' | '3' => (compact(&record.at(6, 39)), record.at(40, 42)),
        '2' => (compact(&record.at(6, 36)), record.at(40, 42)),
        other => return Err(record.error(format!("{other:?} is not an account structure"))),
    };
    if account.is_empty() {
        return Err(record.error("the account is missing"));
    }
    if currency.len() != 3 || !currency.bytes().all(|b| b.is_ascii_uppercase()) {
        return Err(record.error(format!("{currency:?} is not a currency")));
    }
    Ok((account, currency))
}

/// The IBAN of a Belgian account number of twelve digits; anything else stays as it is.
fn belgian_iban(number: &str) -> String {
    match number.parse::<u128>() {
        // The country and two zeros go to the end, with B as 11 and E as 14.
        Ok(value) if number.len() == 12 => {
            format!("BE{:02}{number}", 98 - (value * 1_000_000 + 111_400) % 97)
        }
        _ => number.to_owned(),
    }
}

/// The account of the other party: a Belgian number of twelve digits, or up to 34 characters. The
/// currency behind it is left out.
fn counterparty(record: &Record) -> String {
    let short = record.at(11, 22);
    let account = if short.bytes().all(|b| b.is_ascii_digit()) && record.text[22] == ' ' {
        belgian_iban(&short)
    } else {
        compact(&record.at(11, 44))
    };
    if account.chars().all(|c| c == '0') || short == "000000000000" {
        return String::new();
    }
    account
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    /// Writes `fields` at their positions in a record.
    fn record(fields: &[(usize, &str)]) -> String {
        let mut text = vec![' '; LENGTH];
        for (at, value) in fields {
            for (i, c) in value.chars().enumerate() {
                text[at - 1 + i] = c;
            }
        }
        text.into_iter().collect()
    }

    const IBAN: &str = "BE68539007547034";

    fn head() -> Vec<String> {
        vec![
            record(&[(1, "0000003041726005"), (128, "2")]),
            record(&[
                (1, "12"),
                (6, IBAN),
                (40, "EUR"),
                (43, "0000000001000000"),
                (59, "020427"),
                (65, "ACME"),
                (126, "012"),
            ]),
        ]
    }

    fn movement(number: &str, signed: &str, kind: &str, communication: &str) -> String {
        record(&[
            (1, "21"),
            (3, number),
            (11, "REF1"),
            (32, signed),
            (48, "020427"),
            (54, kind),
            (62, communication),
            (116, "030427"),
        ])
    }

    fn tail(records: usize, debit: &str, credit: &str, closing: &str) -> Vec<String> {
        vec![
            record(&[
                (1, "8012"),
                (5, IBAN),
                (39, "EUR"),
                (42, closing),
                (58, "030427"),
            ]),
            record(&[(1, "4"), (33, "NEW OPENING HOURS")]),
            record(&[
                (1, "9"),
                (17, &format!("{records:06}")),
                (23, debit),
                (38, credit),
                (128, "2"),
            ]),
        ]
    }

    fn file(movements: &[String], debit: &str, credit: &str, closing: &str) -> String {
        let mut all = head();
        // Without the header, and with the new balance.
        let counted = 1 + movements.len() + 1;
        all.extend_from_slice(movements);
        all.extend(tail(counted, debit, credit, closing));
        all.join("\r\n")
    }

    #[test]
    fn a_transfer_with_a_structured_communication() {
        let text = file(
            &[
                movement(
                    "00010000",
                    "0000000000121000",
                    "00150000",
                    "1101090933755493",
                ),
                record(&[(1, "2200010000"), (64, "NOTPROVIDED"), (99, "GEBABEBB")]),
                record(&[
                    (1, "2300010000"),
                    (11, "BE12201702625236"),
                    (48, "Alpha NV"),
                ]),
                record(&[(1, "310001000100"), (40, "1001Alpha NV and more")]),
                movement(
                    "00020000",
                    "1000000000050500",
                    "00101000",
                    "0Invoice 2027-55 of A",
                ),
                record(&[(1, "220002000"), (10, "0pril")]),
                record(&[(1, "230002000"), (10, "0201702625236"), (48, "Beta")]),
            ],
            "000000000050500",
            "000000000121000",
            "0000000001070500",
        );
        let statements = crate::read(text.as_bytes()).unwrap();
        assert_eq!(statements.len(), 1);
        let s = &statements[0];
        assert_eq!((s.account.as_str(), s.currency.as_str()), (IBAN, "EUR"));
        assert_eq!(s.number, "012");
        assert_eq!(
            (s.opening.amount, s.closing.amount),
            (dec!(1000), dec!(1070.50))
        );
        assert_eq!(s.closing.date, NaiveDate::from_ymd_opt(2027, 4, 3).unwrap());
        let [received, paid] = &s.lines[..] else {
            panic!("{:?}", s.lines)
        };
        assert_eq!(received.amount, dec!(121));
        assert_eq!(received.info.reference, "090933755493");
        assert_eq!(received.info.name, "Alpha NV");
        assert_eq!(received.info.account, "BE12201702625236");
        assert_eq!(received.value_date, NaiveDate::from_ymd_opt(2027, 4, 2));
        assert_eq!(paid.amount, dec!(-50.50));
        assert!(paid.info.communication.starts_with("Invoice 2027-55 of A"));
        // The old account number became an IBAN.
        assert_eq!(paid.info.account, "BE67201702625236");
        assert_eq!(belgian_iban("539007547034"), "BE68539007547034");
    }

    #[test]
    fn the_details_of_a_batch_do_not_count_twice() {
        let text = file(
            &[
                movement("00010000", "0000000000300000", "10150000", "0"),
                movement(
                    "00010001",
                    "0000000000100000",
                    "50150000",
                    "1101090933755493",
                ),
                movement("00010002", "0000000000200000", "50150000", "0INV-2"),
                // Two movements a foreign bank gave one sequence number.
                movement("00020000", "1000000000037000", "00101000", "0COST"),
                movement("00020002", "1000000000007400", "00337000", "0VAT"),
            ],
            "000000000044400",
            "000000000300000",
            "0000000001255600",
        );
        let s = crate::read(text.as_bytes()).unwrap().remove(0);
        assert_eq!(s.lines.len(), 3);
        let amounts: Vec<Decimal> = s.lines[0].details.iter().map(|d| d.amount).collect();
        assert_eq!(amounts, [dec!(100), dec!(200)]);
        assert_eq!(s.lines[0].details[0].info.reference, "090933755493");
        assert_eq!(s.lines[2].amount, dec!(-7.40));
    }

    #[test]
    fn the_totals_are_of_the_main_movements() {
        let read = |total: &str, closing: &str| {
            let text = file(
                &[
                    movement("00010000", "1000000000037000", "00101000", "0COST"),
                    movement("00010001", "1000000000007400", "00337000", "0VAT"),
                ],
                total,
                "000000000000000",
                closing,
            );
            crate::read(text.as_bytes()).map(|mut s| s.remove(0))
        };
        // The second one is in the balance and not in the totals: a movement.
        let s = read("000000000037000", "0000000000955600").unwrap();
        let amounts: Vec<Decimal> = s.lines.iter().map(|l| l.amount).collect();
        assert_eq!(amounts, [dec!(-37), dec!(-7.40)]);
        // In neither: a detail of the first.
        let s = read("000000000037000", "0000000000963000").unwrap();
        assert_eq!((s.lines.len(), s.lines[0].details.len()), (1, 1));
        assert!(read("000000000007400", "0000000000955600").is_err());
    }

    #[test]
    fn a_file_that_says_more_follows_is_not_complete() {
        let one = file(
            &[movement("00010000", "0000000000121000", "00150000", "0x")],
            "000000000000000",
            "000000000121000",
            "0000000001121000",
        );
        let mut more = one.clone();
        more.replace_range(more.len() - 1.., "1");
        let problem = crate::read(more.as_bytes()).unwrap_err().to_string();
        assert!(problem.contains("not complete"), "{problem}");
        let both = format!("{more}\r\n{one}");
        assert_eq!(crate::read(both.as_bytes()).unwrap().len(), 2);
    }

    #[test]
    fn a_file_of_short_lines_is_refused_at_the_first() {
        // Ten megabytes; each line would take half a kilobyte as a record.
        let text = "x\n".repeat(5_000_000);
        assert!(records(&text).next().unwrap().is_ok());
        let problem = read(text.as_bytes()).unwrap_err().to_string();
        assert!(problem.contains("line 1"), "{problem}");
    }

    #[test]
    fn a_damaged_file_is_refused() {
        let good = file(
            &[movement("00010000", "0000000000121000", "00150000", "0x")],
            "000000000000000",
            "000000000121000",
            "0000000001121000",
        );
        assert!(crate::read(good.as_bytes()).is_ok());
        let problem = |text: &str| crate::read(text.as_bytes()).unwrap_err().to_string();
        let lines: Vec<&str> = good.lines().collect();

        // A record less than the bank wrote; no end; another version.
        let without = [&lines[..2], &lines[3..]].concat().join("\n");
        assert!(
            problem(&without).contains("not complete"),
            "{}",
            problem(&without)
        );
        let cut = lines[..4].join("\n");
        assert!(problem(&cut).contains("stops before"), "{}", problem(&cut));
        let version = good.replacen("2\r\n", "1\r\n", 1);
        assert!(problem(&version).contains("version 2"));
        // A closing balance that does not follow, a wrong total, a broken amount and date.
        let balance = good.replace("0000000001121000", "0000000001120000");
        assert!(matches!(
            crate::read(balance.as_bytes()),
            Err(Error::Balance { statement: 1, .. })
        ));
        let total = good.replace(
            "000000000000000000000000121000",
            "000000000000000000000000122000",
        );
        assert!(problem(&total).contains("totals"), "{}", problem(&total));
        let amount = good.replace("0000000000121000020427", "00000000001X1000020427");
        assert!(problem(&amount).contains("line 3"), "{}", problem(&amount));
        let decimals = good.replace("0000000000121000020427", "0000000000121005020427");
        assert!(problem(&decimals).contains("two decimals"));
        let date = good.replace("0000000001121000030427", "0000000001121000310227");
        assert!(problem(&date).contains("not a date"), "{}", problem(&date));
    }

    #[test]
    fn a_day_without_movements_keeps_the_balance() {
        let mut all = head();
        all.push(record(&[
            (1, "9"),
            (17, "000001"),
            (23, "000000000000000000000000000000"),
            (128, "2"),
        ]));
        let s = crate::read(all.join("\n").as_bytes()).unwrap().remove(0);
        assert!(s.lines.is_empty());
        assert_eq!(s.closing.amount, dec!(1000));
    }

    #[test]
    fn accents_of_an_old_bank_system_keep_their_place() {
        let text = file(
            &[
                movement("00010000", "0000000000121000", "00150000", "0Caf\u{e9}"),
                record(&[
                    (1, "230001000"),
                    (10, "0BE12201702625236"),
                    (48, "Caf\u{e9} NV"),
                ]),
            ],
            "000000000000000",
            "000000000121000",
            "0000000001121000",
        );
        let latin: Vec<u8> = text.chars().map(|c| c as u8).collect();
        for bytes in [latin.as_slice(), text.as_bytes()] {
            let s = crate::read(bytes).unwrap().remove(0);
            assert_eq!(s.lines[0].info.name, "Caf\u{e9} NV");
        }
    }
}
