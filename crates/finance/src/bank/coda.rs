//! The Belgian coded statement of account (CODA, version 2): 128-character records. A file holds
//! one or more statements, each a record 1 (old balance), its movements (records 2.1 to 2.3,
//! with information records 3 and free communication 4 that are skipped) and a record 8 (new
//! balance), between a header (0) and a trailer (9). Amounts have 15 digits with 3 decimals and
//! a sign code (0 credit, 1 debit); dates are DDMMYY. The detail records of a globalised movement
//! (detail number other than 0000) repeat what the global record books, so only movements with
//! detail number 0000 are lines.

use chrono::NaiveDate;
use rust_decimal::Decimal;

use super::{compact, Line, Statement};

/// One record, padded to 128 characters, addressed with the 1-based positions of the layout.
struct Record(Vec<char>);

impl Record {
    fn new(raw: &str) -> Self {
        let mut chars: Vec<char> = raw.chars().collect();
        chars.resize(128.max(chars.len()), ' ');
        Record(chars)
    }

    /// Positions `from` to `to`, inclusive, 1-based.
    fn get(&self, from: usize, to: usize) -> String {
        self.0[from - 1..to].iter().collect()
    }

    fn trimmed(&self, from: usize, to: usize) -> String {
        self.get(from, to).trim().to_string()
    }
}

fn amount(
    r: &Record,
    sign_at: usize,
    from: usize,
    n: usize,
    what: &str,
) -> Result<Decimal, String> {
    let digits = r.get(from, from + 14);
    let value: i64 = digits
        .parse()
        .map_err(|_| format!("CODA record {n}: {what} {digits:?} is not an amount"))?;
    let value = Decimal::new(value, 3).round_dp(2);
    match r.get(sign_at, sign_at).as_str() {
        "0" => Ok(value),
        "1" => Ok(-value),
        s => Err(format!("CODA record {n}: {what} sign {s:?}")),
    }
}

fn date(r: &Record, from: usize) -> Option<NaiveDate> {
    let raw = r.get(from, from + 5);
    if raw == "000000" {
        return None;
    }
    NaiveDate::parse_from_str(&format!("{}20{}", &raw[..4], &raw[4..]), "%d%m%Y").ok()
}

/// What is read of a statement until its record 8.
struct Open {
    reference: String,
    account: String,
    currency: String,
    opening: Decimal,
    lines: Vec<Line>,
    /// The parts of the communication of the movement being read: 2.1, 2.2, 2.3.
    communication: Vec<String>,
    skip_details: bool,
}

fn finish_line(open: &mut Open) {
    if let Some(line) = open.lines.last_mut()
        && !open.communication.is_empty()
    {
        line.communication = open
            .communication
            .drain(..)
            .collect::<String>()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
    }
    open.communication.clear();
}

pub(super) fn read(content: &str) -> Result<Vec<Statement>, String> {
    let mut out = Vec::new();
    let mut open: Option<Open> = None;
    let mut seen_header = false;
    for (i, raw) in content.lines().enumerate() {
        let n = i + 1;
        let raw = raw.trim_end_matches('\r');
        if raw.trim().is_empty() {
            continue;
        }
        if raw.chars().count() > 128 {
            return Err(format!("CODA record {n} is longer than 128 characters"));
        }
        let r = Record::new(raw);
        let kind = r.get(1, 1);
        match kind.as_str() {
            "0" => {
                if r.get(128, 128) != "2" {
                    return Err(format!(
                        "CODA record {n}: only version 2 files are read (version code {:?})",
                        r.get(128, 128)
                    ));
                }
                seen_header = true;
            }
            "1" => {
                if !seen_header {
                    return Err("the CODA file has no header record".into());
                }
                if open.is_some() {
                    return Err(format!(
                        "CODA record {n}: a new statement before the new balance"
                    ));
                }
                let (account, currency) = match r.get(2, 2).as_str() {
                    "0" => (r.trimmed(6, 17), r.trimmed(19, 21)),
                    "1" | "2" | "3" => (r.trimmed(6, 39), r.trimmed(40, 42)),
                    s => return Err(format!("CODA record {n}: account structure {s:?}")),
                };
                let opening = amount(&r, 43, 44, n, "the old balance")?;
                open = Some(Open {
                    reference: r.trimmed(3, 5),
                    account: compact(&account),
                    currency: currency.to_uppercase(),
                    opening,
                    lines: vec![],
                    communication: vec![],
                    skip_details: false,
                });
            }
            "2" => {
                let o = open
                    .as_mut()
                    .ok_or_else(|| format!("CODA record {n}: a movement outside a statement"))?;
                match r.get(2, 2).as_str() {
                    "1" => {
                        finish_line(o);
                        o.skip_details = r.get(7, 10) != "0000";
                        if o.skip_details {
                            continue;
                        }
                        let structured = r.get(62, 62) == "1";
                        let (reference, text) = if structured && r.get(63, 65) == "101" {
                            (r.trimmed(66, 77), String::new())
                        } else if structured {
                            (String::new(), r.get(66, 115))
                        } else {
                            (String::new(), r.get(63, 115))
                        };
                        o.communication.push(text);
                        o.lines.push(Line {
                            booking_date: date(&r, 116),
                            value_date: date(&r, 48),
                            amount: amount(&r, 32, 33, n, "the movement")?,
                            bank_reference: r.trimmed(11, 31),
                            structured_reference: reference
                                .chars()
                                .filter(char::is_ascii_alphanumeric)
                                .collect(),
                            ..Line::default()
                        });
                    }
                    "2" if !o.skip_details => o.communication.push(r.get(11, 63)),
                    "3" if !o.skip_details => {
                        if let Some(line) = o.lines.last_mut() {
                            line.counterparty_account = compact(&r.get(11, 44));
                            line.counterparty_name = r.trimmed(48, 82);
                        }
                        o.communication.push(r.get(83, 125));
                    }
                    "2" | "3" => {}
                    s => return Err(format!("CODA record {n}: movement part {s:?}")),
                }
            }
            "3" | "4" => {}
            "8" => {
                let mut o = open
                    .take()
                    .ok_or_else(|| format!("CODA record {n}: a new balance outside a statement"))?;
                finish_line(&mut o);
                let closing = amount(&r, 42, 43, n, "the new balance")?;
                let statement_date =
                    date(&r, 58).ok_or_else(|| format!("CODA record {n}: no new balance date"))?;
                out.push(Statement {
                    format: "coda",
                    reference: format!("{}-{}", statement_date.format("%Y"), o.reference),
                    account: o.account,
                    currency: o.currency,
                    date: statement_date,
                    opening_balance: o.opening,
                    closing_balance: closing,
                    lines: o.lines,
                });
            }
            "9" => {}
            s => return Err(format!("CODA record {n}: unknown record type {s:?}")),
        }
    }
    if open.is_some() {
        return Err("the CODA file ends inside a statement".into());
    }
    Ok(out)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    /// Puts each (position, text) of a record in place in 128 blanks.
    pub(crate) fn record(fields: &[(usize, &str)]) -> String {
        let mut chars = vec![' '; 128];
        for (at, text) in fields {
            for (i, c) in text.chars().enumerate() {
                chars[at - 1 + i] = c;
            }
        }
        chars.into_iter().collect()
    }

    /// A CODA file for account BE68 5390 0754 7034 in EUR: old balance 1000.00, a receipt of
    /// 121.00 with a structured reference, a payment of 37.50 grouped from two details, new
    /// balance 1083.50.
    pub(crate) fn sample() -> String {
        [
            record(&[
                (1, "00000"),
                (6, "010327"),
                (12, "539"),
                (15, "05"),
                (128, "2"),
            ]),
            record(&[
                (1, "12061"),
                (6, "BE68539007547034"),
                (40, "EUR"),
                (43, "0"),
                (44, "000000001000000"),
                (59, "280227"),
                (65, "TRADOCRAFT TEST"),
                (126, "061"),
            ]),
            record(&[
                (1, "21"),
                (3, "0001"),
                (7, "0000"),
                (11, "REF0001"),
                (32, "0"),
                (33, "000000000121000"),
                (48, "010327"),
                (54, "00150000"),
                (62, "1"),
                (63, "101"),
                (66, "123456789002"),
                (116, "010327"),
                (122, "061"),
                (126, "1"),
            ]),
            record(&[
                (1, "23"),
                (3, "0001"),
                (7, "0000"),
                (11, "BE71096123456769"),
                (45, "EUR"),
                (48, "BIKE SHOP NV"),
            ]),
            record(&[
                (1, "21"),
                (3, "0002"),
                (7, "0000"),
                (11, "REF0002"),
                (32, "1"),
                (33, "000000000037500"),
                (48, "010327"),
                (62, "0"),
                (63, "SUPPLIER INVOICE FS-77"),
                (116, "010327"),
                (125, "1"),
            ]),
            record(&[
                (1, "21"),
                (3, "0002"),
                (7, "0001"),
                (32, "1"),
                (33, "000000000030000"),
                (62, "0"),
                (63, "DETAIL ONE"),
                (116, "010327"),
            ]),
            record(&[
                (1, "21"),
                (3, "0002"),
                (7, "0002"),
                (32, "1"),
                (33, "000000000007500"),
                (62, "0"),
                (63, "DETAIL TWO"),
                (116, "010327"),
            ]),
            record(&[(1, "31"), (3, "0001"), (7, "0000"), (41, "INFORMATION")]),
            record(&[
                (1, "8061"),
                (5, "BE68539007547034"),
                (39, "EUR"),
                (42, "0"),
                (43, "000000001083500"),
                (58, "010327"),
            ]),
            record(&[
                (1, "9"),
                (17, "000007"),
                (23, "000000000037500"),
                (38, "000000000121000"),
                (128, "2"),
            ]),
        ]
        .join("\r\n")
    }

    #[test]
    fn reads_a_statement_and_leaves_out_the_details_of_a_globalised_movement() {
        let s = read(&sample()).unwrap();
        assert_eq!(s.len(), 1);
        let s = &s[0];
        assert_eq!(s.format, "coda");
        assert_eq!(s.reference, "2027-061");
        assert_eq!(s.account, "BE68539007547034");
        assert_eq!(s.currency, "EUR");
        assert_eq!(s.date, NaiveDate::from_ymd_opt(2027, 3, 1).unwrap());
        assert_eq!(
            (s.opening_balance, s.closing_balance),
            (dec!(1000.00), dec!(1083.50))
        );
        assert_eq!(s.lines.len(), 2);
        let l = &s.lines[0];
        assert_eq!(l.amount, dec!(121.00));
        assert_eq!(l.structured_reference, "123456789002");
        assert_eq!(l.counterparty_account, "BE71096123456769");
        assert_eq!(l.counterparty_name, "BIKE SHOP NV");
        assert_eq!(l.bank_reference, "REF0001");
        let l = &s.lines[1];
        assert_eq!(l.amount, dec!(-37.50));
        assert_eq!(l.communication, "SUPPLIER INVOICE FS-77");
        s.check().unwrap();
    }

    #[test]
    fn refuses_a_file_that_is_cut_or_of_another_version() {
        let file = sample();
        let cut: Vec<&str> = file.lines().take(4).collect();
        assert!(read(&cut.join("\n")).unwrap_err().contains("ends inside"));
        let v1 = file.replacen(
            &record(&[
                (1, "00000"),
                (6, "010327"),
                (12, "539"),
                (15, "05"),
                (128, "2"),
            ]),
            &record(&[(1, "00000"), (128, "1")]),
            1,
        );
        assert!(read(&v1).unwrap_err().contains("version 2"));
    }
}
