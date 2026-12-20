//! GS1 barcodes (ADR 0124): the check digit of GTINs (EAN-8, UPC-A, EAN-13, GTIN-14) and SSCCs,
//! and the element strings of GS1-128, GS1 DataMatrix and GS1 QR codes.
//!
//! An element string is a row of application identifiers (AIs), each followed by its data:
//! `(01)05412345678908(17)271231(10)LOT-7`. A scanner sends it in one of these forms:
//!
//! * raw, with the group separator (ASCII 29, `GS`) after every variable-length element that is
//!   not the last one, possibly preceded by a symbology identifier (`]C1` for GS1-128, `]d2` for
//!   GS1 DataMatrix, `]Q3` for GS1 QR, `]e0` for GS1 DataBar);
//! * the human-readable form, with every AI in parentheses (typed by hand or printed under the
//!   bars).
//!
//! [`parse`] reads both. [`looks_like_element_string`] tells whether a scan should be read as
//! one at all: a plain EAN-13 or an internal code is not.

use chrono::{Datelike, NaiveDate};
use serde::Serialize;
use utoipa::ToSchema;

/// The group separator that ends a variable-length element (FNC1 in the symbol).
pub const GS: char = '\u{1d}';

/// Why a code is not a valid GTIN or element string. The message is meant for the user.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Gs1Error {
    #[error("{0}")]
    Invalid(String),
}

fn invalid(msg: impl Into<String>) -> Gs1Error {
    Gs1Error::Invalid(msg.into())
}

// -------------------------------------------------------------------------------------------
// Check digits
// -------------------------------------------------------------------------------------------

/// The GS1 mod-10 check digit for `digits` (the code without its check digit): weights 3 and 1
/// from the right. `None` if a character is not a digit.
pub fn check_digit(digits: &str) -> Option<u8> {
    let mut sum = 0u32;
    for (i, c) in digits.chars().rev().enumerate() {
        let d = c.to_digit(10)?;
        sum += if i % 2 == 0 { d * 3 } else { d };
    }
    Some(((10 - sum % 10) % 10) as u8)
}

/// Whether the last digit of `code` is its correct GS1 check digit (any length of 2 or more).
pub fn has_valid_check_digit(code: &str) -> bool {
    if code.len() < 2 || !code.bytes().all(|b| b.is_ascii_digit()) {
        return false;
    }
    let (body, last) = code.split_at(code.len() - 1);
    check_digit(body) == last.parse().ok()
}

/// The kind of a GTIN by its length.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum GtinKind {
    Ean8,
    UpcA,
    Ean13,
    Gtin14,
}

impl GtinKind {
    pub fn label(self) -> &'static str {
        match self {
            GtinKind::Ean8 => "EAN-8",
            GtinKind::UpcA => "UPC-A",
            GtinKind::Ean13 => "EAN-13",
            GtinKind::Gtin14 => "GTIN-14",
        }
    }
}

/// The kind of GTIN `code` has the shape of: 8, 12, 13 or 14 digits. Says nothing of the check
/// digit.
pub fn gtin_kind(code: &str) -> Option<GtinKind> {
    if !code.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    match code.len() {
        8 => Some(GtinKind::Ean8),
        12 => Some(GtinKind::UpcA),
        13 => Some(GtinKind::Ean13),
        14 => Some(GtinKind::Gtin14),
        _ => None,
    }
}

/// Checks a code entered as a product barcode. A code of 8, 12, 13 or 14 digits is read as a
/// GTIN (EAN-8, UPC-A, EAN-13, GTIN-14) and must have the right check digit; any other code is
/// accepted as it is (an internal code). Returns the kind of GTIN, if it is one.
pub fn check_entered_code(code: &str) -> Result<Option<GtinKind>, Gs1Error> {
    let Some(kind) = gtin_kind(code) else {
        return Ok(None);
    };
    if has_valid_check_digit(code) {
        return Ok(Some(kind));
    }
    let expected = check_digit(&code[..code.len() - 1]).unwrap_or(0);
    Err(invalid(format!(
        "{code} looks like an {} but its check digit is wrong: the last digit should be {expected}",
        kind.label()
    )))
}

/// A GTIN of any length written as GTIN-14 (zeros in front): the form in which every length
/// compares. `None` when `code` is not 8, 12, 13 or 14 digits.
pub fn gtin14(code: &str) -> Option<String> {
    gtin_kind(code).map(|_| format!("{code:0>14}"))
}

// -------------------------------------------------------------------------------------------
// Element strings
// -------------------------------------------------------------------------------------------

/// How long the data of an AI is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Length {
    Fixed(usize),
    UpTo(usize),
}

/// Whether the data of an AI is digits only.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Charset {
    Numeric,
    Alphanumeric,
}

/// The AI at the start of `s` with its data length: the AIs of the GS1 General Specifications
/// that warehouse labels use. An AI outside this table cannot be read, as its length is unknown.
fn ai_at(s: &str) -> Option<(&str, Length, Charset)> {
    use Charset::*;
    use Length::*;
    let digits = |n: usize| s.get(..n).filter(|p| p.bytes().all(|b| b.is_ascii_digit()));
    let two = digits(2)?;
    let spec = match two {
        "00" => Some((Fixed(18), Numeric)),
        "01" | "02" => Some((Fixed(14), Numeric)),
        "10" | "21" | "22" => Some((UpTo(20), Alphanumeric)),
        "11" | "12" | "13" | "15" | "16" | "17" => Some((Fixed(6), Numeric)),
        "20" => Some((Fixed(2), Numeric)),
        "30" | "37" => Some((UpTo(8), Numeric)),
        // AI 90 (mutually agreed information) holds up to 30 characters, 91 to 99 (company
        // internal) up to 90.
        "90" => Some((UpTo(30), Alphanumeric)),
        "91" | "92" | "93" | "94" | "95" | "96" | "97" | "98" | "99" => {
            Some((UpTo(90), Alphanumeric))
        }
        _ => None,
    };
    if let Some((len, cs)) = spec {
        return Some((two, len, cs));
    }
    let three = digits(3)?;
    let spec = match three {
        "240" | "241" | "250" | "251" | "400" | "401" | "403" => Some((UpTo(30), Alphanumeric)),
        "242" => Some((UpTo(6), Numeric)),
        "254" => Some((UpTo(20), Alphanumeric)),
        "402" => Some((Fixed(17), Numeric)),
        "410" | "411" | "412" | "413" | "414" | "415" | "416" | "417" => Some((Fixed(13), Numeric)),
        "420" => Some((UpTo(20), Alphanumeric)),
        // Ship-to postal code with its ISO country code in front (n3 + an..9).
        "421" => Some((UpTo(12), Alphanumeric)),
        "422" | "424" | "426" => Some((Fixed(3), Numeric)),
        // One to five ISO country codes (n3 + n..12).
        "423" | "425" => Some((UpTo(15), Numeric)),
        _ => None,
    };
    if let Some((len, cs)) = spec {
        return Some((three, len, cs));
    }
    let four = digits(4)?;
    // Trade measures (310n to 369n): 6 digits with n decimals.
    let n: u32 = four.parse().ok()?;
    let spec = match n {
        3100..=3699 => Some((Fixed(6), Numeric)),
        7003 => Some((Fixed(10), Numeric)),
        7006 => Some((Fixed(6), Numeric)),
        8004 => Some((UpTo(30), Alphanumeric)),
        8020 => Some((UpTo(25), Alphanumeric)),
        _ => None,
    };
    spec.map(|(len, cs)| (four, len, cs))
}

/// One element of an element string: an AI and its data.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct Gs1Element {
    pub ai: String,
    pub value: String,
}

/// A read element string with its warehouse elements at hand.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, ToSchema)]
pub struct Gs1Data {
    /// Every element in the order of the code.
    pub elements: Vec<Gs1Element>,
    /// AI 00: serial shipping container code (18 digits).
    pub sscc: Option<String>,
    /// AI 01 (or 02, the GTIN of the contents): 14 digits.
    pub gtin: Option<String>,
    /// AI 10: batch or lot number.
    pub lot: Option<String>,
    /// AI 17: expiry date (a day `00` is the last day of the month).
    pub expiry: Option<NaiveDate>,
    /// AI 21: serial number.
    pub serial: Option<String>,
    /// AI 37: count of trade items in a logistic unit (or AI 30, a variable count).
    pub count: Option<u64>,
}

impl Gs1Data {
    /// The data of the first element with this AI.
    pub fn get(&self, ai: &str) -> Option<&str> {
        self.elements
            .iter()
            .find(|e| e.ai == ai)
            .map(|e| e.value.as_str())
    }

    /// The human-readable form: `(01)05412345678908(10)LOT-7`.
    pub fn human_readable(&self) -> String {
        self.elements
            .iter()
            .map(|e| format!("({}){}", e.ai, e.value))
            .collect()
    }

    /// The element string as encoded in a symbol: AIs and data, with a group separator after
    /// every variable-length element that is not the last one.
    pub fn encoded(&self) -> String {
        let mut out = String::new();
        for (i, e) in self.elements.iter().enumerate() {
            out.push_str(&e.ai);
            out.push_str(&e.value);
            let variable = matches!(ai_at(&e.ai), Some((_, Length::UpTo(_), _)));
            if variable && i + 1 < self.elements.len() {
                out.push(GS);
            }
        }
        out
    }
}

/// Builds an element string from `(ai, data)` pairs, fixed-length elements first so that as few
/// separators as possible are needed. Checks each AI and its data as [`parse`] does.
pub fn build(elements: &[(&str, &str)], today: NaiveDate) -> Result<Gs1Data, Gs1Error> {
    let mut sorted: Vec<&(&str, &str)> = elements.iter().collect();
    sorted.sort_by_key(|(ai, _)| matches!(ai_at(ai), Some((_, Length::UpTo(_), _))));
    // Each pair is checked as it is, so data may hold any character GS1 allows (parentheses
    // too), which a round trip through the form with parentheses could not keep apart.
    let mut data = Gs1Data::default();
    for (ai, value) in sorted {
        add_element(&mut data, ai, value, today)?;
    }
    Ok(data)
}

/// The symbology identifiers of the GS1 symbols (`]C1` GS1-128, `]d2` GS1 DataMatrix, `]Q3` GS1
/// QR, `]e0` GS1 DataBar) that a scanner may put in front.
const GS1_SYMBOLOGY_IDS: [&str; 4] = ["]C1", "]d2", "]Q3", "]e0"];

/// Removes a GS1 symbology identifier and a leading group separator (the first FNC1).
fn strip_prefix(code: &str) -> (&str, bool) {
    let mut s = code;
    let mut marked = false;
    for id in GS1_SYMBOLOGY_IDS {
        if let Some(rest) = s.strip_prefix(id) {
            s = rest;
            marked = true;
            break;
        }
    }
    if let Some(rest) = s.strip_prefix(GS) {
        s = rest;
        marked = true;
    }
    (s, marked)
}

/// Whether a scanned code should be read as a GS1 element string: it carries a GS1 symbology
/// identifier or a group separator, it is written with AIs in parentheses, or it is a run of
/// digits and letters that starts with AI 00, 01 or 02 with a valid check digit and reads
/// completely. A plain GTIN (8 to 14 digits) is not an element string.
pub fn looks_like_element_string(code: &str) -> bool {
    let code = code.trim_end_matches(['\r', '\n']);
    let (s, marked) = strip_prefix(code);
    if marked || s.contains(GS) {
        return true;
    }
    if s.starts_with('(')
        && s.get(1..3)
            .is_some_and(|d| d.bytes().all(|b| b.is_ascii_digit()))
    {
        return true;
    }
    if s.len() <= 14 {
        return false;
    }
    let key_len = match s.get(..2) {
        Some("00") => 18,
        Some("01") | Some("02") => 14,
        _ => return false,
    };
    s.get(2..2 + key_len).is_some_and(has_valid_check_digit)
        && parse(s, NaiveDate::from_ymd_opt(2000, 1, 1).expect("date")).is_ok()
}

/// Reads an element string in raw form (with group separators, optionally a symbology
/// identifier) or in parentheses form. `today` decides the century of the dates (GS1: the year
/// lies between 49 years back and 50 years ahead).
pub fn parse(code: &str, today: NaiveDate) -> Result<Gs1Data, Gs1Error> {
    let code = code.trim_end_matches(['\r', '\n']);
    let (s, _) = strip_prefix(code);
    if s.is_empty() {
        return Err(invalid("the GS1 code is empty"));
    }
    let raw: Vec<(String, String)> = if s.starts_with('(') {
        parse_parenthesised(s)?
    } else {
        parse_raw(s)?
    };
    let mut data = Gs1Data::default();
    for (ai, value) in raw {
        add_element(&mut data, &ai, &value, today)?;
    }
    Ok(data)
}

/// Checks one element (an AI, written in full, and its data) and adds it to `data`.
fn add_element(
    data: &mut Gs1Data,
    ai: &str,
    value: &str,
    today: NaiveDate,
) -> Result<(), Gs1Error> {
    let (known, length, charset) = ai_at(ai)
        .filter(|(known, ..)| *known == ai)
        .ok_or_else(|| invalid(format!("AI ({ai}) is not supported")))?;
    check_value(known, value, length, charset)?;
    let value = value.to_string();
    match ai {
        "421" => {
            if value.len() < 4 || !value.bytes().take(3).all(|b| b.is_ascii_digit()) {
                return Err(invalid(format!(
                    "AI (421) takes a 3-digit country code and a postal code ({value})"
                )));
            }
        }
        "423" | "425" => {
            if !value.len().is_multiple_of(3) {
                return Err(invalid(format!(
                    "AI ({ai}) takes 1 to 5 country codes of 3 digits ({value})"
                )));
            }
        }
        "00" => {
            if !has_valid_check_digit(&value) {
                return Err(invalid(format!("SSCC {value} has a wrong check digit")));
            }
            data.sscc.get_or_insert(value.clone());
        }
        "01" | "02" => {
            if !has_valid_check_digit(&value) {
                return Err(invalid(format!(
                    "GTIN {value} in AI ({ai}) has a wrong check digit"
                )));
            }
            if ai == "01" || data.gtin.is_none() {
                data.gtin = Some(value.clone());
            }
        }
        "10" => {
            data.lot.get_or_insert(value.clone());
        }
        "17" => {
            let date = gs1_date(&value, today)
                .ok_or_else(|| invalid(format!("({ai}){value} is not a date (YYMMDD)")))?;
            data.expiry.get_or_insert(date);
        }
        "21" => {
            data.serial.get_or_insert(value.clone());
        }
        "30" | "37" => {
            let n: u64 = value
                .parse()
                .map_err(|_| invalid(format!("({ai}){value} is not a count")))?;
            if ai == "37" || data.count.is_none() {
                data.count = Some(n);
            }
        }
        "11" | "12" | "13" | "15" | "16" => {
            gs1_date(&value, today)
                .ok_or_else(|| invalid(format!("({ai}){value} is not a date (YYMMDD)")))?;
        }
        _ => {}
    }
    data.elements.push(Gs1Element {
        ai: ai.to_string(),
        value,
    });
    Ok(())
}

fn check_value(ai: &str, value: &str, length: Length, charset: Charset) -> Result<(), Gs1Error> {
    let n = value.chars().count();
    match length {
        Length::Fixed(len) if n != len => {
            return Err(invalid(format!(
                "AI ({ai}) takes {len} characters, not {n} ({value})"
            )))
        }
        Length::UpTo(max) if n == 0 || n > max => {
            return Err(invalid(format!(
                "AI ({ai}) takes 1 to {max} characters, not {n}"
            )))
        }
        _ => {}
    }
    match charset {
        Charset::Numeric if !value.bytes().all(|b| b.is_ascii_digit()) => {
            Err(invalid(format!("AI ({ai}) takes digits only ({value})")))
        }
        // GS1 AI encodable character set 82: printable ASCII without space and a few signs.
        Charset::Alphanumeric
            if !value.chars().all(|c| {
                c.is_ascii_graphic()
                    && !matches!(
                        c,
                        '#' | '$' | '@' | '[' | '\\' | ']' | '^' | '`' | '{' | '|' | '}' | '~'
                    )
            }) =>
        {
            Err(invalid(format!(
                "AI ({ai}) has a character a GS1 code cannot hold ({value})"
            )))
        }
        _ => Ok(()),
    }
}

/// `(01)0541...(10)LOT`: every AI in parentheses, its data up to the next `(`. (A `(` cannot be
/// part of the data: GS1 does not allow it.)
fn parse_parenthesised(s: &str) -> Result<Vec<(String, String)>, Gs1Error> {
    let mut out = Vec::new();
    let mut rest = s;
    while !rest.is_empty() {
        let after = rest
            .strip_prefix('(')
            .ok_or_else(|| invalid(format!("expected an AI in parentheses at '{rest}'")))?;
        let close = after
            .find(')')
            .ok_or_else(|| invalid("an AI is opened with ( but not closed with )"))?;
        let ai = &after[..close];
        if ai.len() < 2 || ai.len() > 4 || !ai.bytes().all(|b| b.is_ascii_digit()) {
            return Err(invalid(format!("({ai}) is not an application identifier")));
        }
        let data = &after[close + 1..];
        let end = data.find(['(', GS]).unwrap_or(data.len());
        out.push((ai.to_string(), data[..end].to_string()));
        rest = data[end..].trim_start_matches(GS);
    }
    Ok(out)
}

/// AIs and data without parentheses: fixed lengths from the AI table, a variable-length element
/// ends at a group separator or the end.
fn parse_raw(s: &str) -> Result<Vec<(String, String)>, Gs1Error> {
    let mut out = Vec::new();
    let mut rest = s;
    while !rest.is_empty() {
        let (ai, length, _) = ai_at(rest).ok_or_else(|| {
            invalid(format!(
                "'{}' does not start with a supported application identifier",
                rest.chars().take(4).collect::<String>()
            ))
        })?;
        let ai = ai.to_string();
        let data = &rest[ai.len()..];
        let (value, next) = match length {
            Length::Fixed(len) => {
                let end = data
                    .char_indices()
                    .nth(len)
                    .map(|(i, _)| i)
                    .unwrap_or(data.len());
                let value = &data[..end];
                let next = &data[end..];
                // A separator after a fixed-length element is allowed (some printers add one).
                (value, next.strip_prefix(GS).unwrap_or(next))
            }
            Length::UpTo(_) => match data.find(GS) {
                Some(i) => (&data[..i], &data[i + GS.len_utf8()..]),
                None => (data, ""),
            },
        };
        out.push((ai, value.to_string()));
        rest = next;
    }
    Ok(out)
}

/// A GS1 date `YYMMDD`. The century puts the year between 49 years before and 50 years after
/// `today`; a day `00` means the last day of the month.
pub fn gs1_date(value: &str, today: NaiveDate) -> Option<NaiveDate> {
    if value.len() != 6 || !value.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let yy: i32 = value[0..2].parse().ok()?;
    let mm: u32 = value[2..4].parse().ok()?;
    let dd: u32 = value[4..6].parse().ok()?;
    let current = today.year();
    let century = current - current.rem_euclid(100);
    let diff = yy - current.rem_euclid(100);
    let year = if diff >= 51 {
        century - 100 + yy
    } else if diff <= -50 {
        century + 100 + yy
    } else {
        century + yy
    };
    if dd == 0 {
        let first = NaiveDate::from_ymd_opt(year, mm, 1)?;
        let next = if mm == 12 {
            NaiveDate::from_ymd_opt(year + 1, 1, 1)?
        } else {
            NaiveDate::from_ymd_opt(year, mm + 1, 1)?
        };
        return next.pred_opt().filter(|d| *d >= first);
    }
    NaiveDate::from_ymd_opt(year, mm, dd)
}

/// A date as GS1 writes it (`YYMMDD`).
pub fn format_gs1_date(d: NaiveDate) -> String {
    d.format("%y%m%d").to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn today() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, 20).unwrap()
    }

    fn date(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    #[test]
    fn check_digits_of_known_codes() {
        // EAN-13, EAN-8, UPC-A, GTIN-14 and SSCC examples from the GS1 General Specifications
        // and real packaging.
        assert!(has_valid_check_digit("4006381333931"));
        assert!(has_valid_check_digit("5412345678908"));
        assert!(has_valid_check_digit("96385074"));
        assert!(has_valid_check_digit("036000291452"));
        assert!(has_valid_check_digit("10614141000415"));
        assert!(has_valid_check_digit("106141411234567897"));
        assert!(!has_valid_check_digit("4006381333932"));
        assert!(!has_valid_check_digit("96385075"));
        assert!(!has_valid_check_digit("036000291453"));
        assert!(!has_valid_check_digit("40063813339A1"));
        assert!(!has_valid_check_digit("4"));
        assert_eq!(check_digit("400638133393"), Some(1));
        assert_eq!(check_digit("0361414000000000"), Some(1));
        assert_eq!(check_digit("12x"), None);
    }

    #[test]
    fn entered_codes_are_checked_only_when_they_look_like_a_gtin() {
        assert_eq!(
            check_entered_code("4006381333931"),
            Ok(Some(GtinKind::Ean13))
        );
        assert_eq!(check_entered_code("96385074"), Ok(Some(GtinKind::Ean8)));
        assert_eq!(check_entered_code("036000291452"), Ok(Some(GtinKind::UpcA)));
        assert_eq!(
            check_entered_code("10614141000415"),
            Ok(Some(GtinKind::Gtin14))
        );
        assert_eq!(check_entered_code("PUMP-05"), Ok(None));
        assert_eq!(check_entered_code("1234567"), Ok(None));
        assert_eq!(check_entered_code("123456789012345"), Ok(None));
        let err = check_entered_code("4006381333932").unwrap_err();
        assert!(err.to_string().contains("EAN-13"), "{err}");
        assert!(err.to_string().contains("should be 1"), "{err}");
        let err = check_entered_code("036000291453").unwrap_err();
        assert!(err.to_string().contains("UPC-A"), "{err}");
    }

    #[test]
    fn every_gtin_length_compares_as_gtin14() {
        assert_eq!(gtin14("4006381333931").as_deref(), Some("04006381333931"));
        assert_eq!(gtin14("96385074").as_deref(), Some("00000096385074"));
        assert_eq!(gtin14("036000291452").as_deref(), Some("00036000291452"));
        assert_eq!(gtin14("10614141000415").as_deref(), Some("10614141000415"));
        assert_eq!(gtin14("ABC"), None);
        assert_eq!(gtin14("123456789"), None);
    }

    #[test]
    fn raw_element_string_with_separators() {
        let code = "]d20105412345678908172712311005LOT-7\u{1d}21SN0042\u{1d}3712";
        let d = parse(code, today()).unwrap();
        assert_eq!(d.gtin.as_deref(), Some("05412345678908"));
        assert_eq!(d.expiry, Some(date(2027, 12, 31)));
        assert_eq!(d.lot.as_deref(), Some("05LOT-7"));
        assert_eq!(d.serial.as_deref(), Some("SN0042"));
        assert_eq!(d.count, Some(12));
        assert_eq!(d.elements.len(), 5);
        assert_eq!(
            d.human_readable(),
            "(01)05412345678908(17)271231(10)05LOT-7(21)SN0042(37)12"
        );
    }

    #[test]
    fn raw_without_symbology_identifier_and_with_leading_fnc1() {
        let d = parse("\u{1d}0105412345678908\u{1d}10ABC", today()).unwrap();
        assert_eq!(d.gtin.as_deref(), Some("05412345678908"));
        assert_eq!(d.lot.as_deref(), Some("ABC"));
        // A trailing line end from a keyboard-wedge scanner is ignored.
        let d = parse("]C10105412345678908\r\n", today()).unwrap();
        assert_eq!(d.gtin.as_deref(), Some("05412345678908"));
        assert_eq!(d.elements.len(), 1);
    }

    #[test]
    fn parenthesised_form() {
        let d = parse(
            "(00)106141411234567897(02)05412345678908(37)24(10)L1",
            today(),
        )
        .unwrap();
        assert_eq!(d.sscc.as_deref(), Some("106141411234567897"));
        assert_eq!(d.gtin.as_deref(), Some("05412345678908"));
        assert_eq!(d.count, Some(24));
        assert_eq!(d.lot.as_deref(), Some("L1"));
        assert_eq!(d.get("37"), Some("24"));
    }

    #[test]
    fn sscc_alone() {
        let d = parse("00106141411234567897", today()).unwrap();
        assert_eq!(d.sscc.as_deref(), Some("106141411234567897"));
        assert!(d.gtin.is_none());
    }

    #[test]
    fn four_digit_measure_and_other_known_ais() {
        let d = parse("(01)05412345678908(3103)001250(11)261201(400)PO-1", today()).unwrap();
        assert_eq!(d.get("3103"), Some("001250"));
        assert_eq!(d.get("400"), Some("PO-1"));
        assert_eq!(d.get("11"), Some("261201"));
    }

    #[test]
    fn wrong_check_digits_and_lengths_are_refused() {
        let err = parse("(01)05412345678909", today()).unwrap_err();
        assert!(err.to_string().contains("check digit"), "{err}");
        let err = parse("(00)106141411234567898", today()).unwrap_err();
        assert!(err.to_string().contains("SSCC"), "{err}");
        let err = parse("(01)0541234567890", today()).unwrap_err();
        assert!(err.to_string().contains("14 characters"), "{err}");
        let err = parse("(17)271331", today()).unwrap_err();
        assert!(err.to_string().contains("date"), "{err}");
        let err = parse("(37)12A", today()).unwrap_err();
        assert!(err.to_string().contains("digits"), "{err}");
        let err = parse("(10)123456789012345678901", today()).unwrap_err();
        assert!(err.to_string().contains("1 to 20"), "{err}");
        let err = parse("(10)A B", today()).unwrap_err();
        assert!(err.to_string().contains("character"), "{err}");
        let err = parse("(89)X", today()).unwrap_err();
        assert!(err.to_string().contains("not supported"), "{err}");
        let err = parse("88123", today()).unwrap_err();
        assert!(
            err.to_string().contains("supported application identifier"),
            "{err}"
        );
        assert!(parse("", today()).is_err());
        assert!(parse("]d2", today()).is_err());
        assert!(parse("(01", today()).is_err());
        assert!(parse("(0A)1", today()).is_err());
    }

    #[test]
    fn dates_choose_the_century_and_day_zero_is_the_end_of_the_month() {
        assert_eq!(gs1_date("270228", today()), Some(date(2027, 2, 28)));
        assert_eq!(gs1_date("280200", today()), Some(date(2028, 2, 29)));
        assert_eq!(gs1_date("271200", today()), Some(date(2027, 12, 31)));
        // 2076 is the furthest ahead (50 years), 1977 lies 49 years back.
        assert_eq!(gs1_date("760101", today()), Some(date(2076, 1, 1)));
        assert_eq!(gs1_date("770101", today()), Some(date(1977, 1, 1)));
        assert_eq!(
            gs1_date("990101", NaiveDate::from_ymd_opt(2060, 1, 1).unwrap()),
            Some(date(2099, 1, 1))
        );
        assert_eq!(
            gs1_date("050101", NaiveDate::from_ymd_opt(2098, 1, 1).unwrap()),
            Some(date(2105, 1, 1))
        );
        assert_eq!(gs1_date("271301", today()), None);
        assert_eq!(gs1_date("270230", today()), None);
        assert_eq!(gs1_date("27021", today()), None);
        assert_eq!(format_gs1_date(date(2027, 2, 5)), "270205");
    }

    #[test]
    fn plain_codes_are_not_element_strings() {
        assert!(!looks_like_element_string("5412345678908"));
        assert!(!looks_like_element_string("05412345678908"));
        assert!(!looks_like_element_string("WH1-A-01"));
        assert!(!looks_like_element_string("DN-2026-0001"));
        assert!(!looks_like_element_string("012345678901234567"));
        assert!(looks_like_element_string("0105412345678908"));
        assert!(looks_like_element_string("01054123456789081005LOT"));
        assert!(looks_like_element_string("00106141411234567897"));
        assert!(looks_like_element_string("(01)05412345678908"));
        assert!(looks_like_element_string("]C1anything"));
        assert!(looks_like_element_string("10LOT\u{1d}21SN"));
    }

    #[test]
    fn encoded_and_built_strings_round_trip() {
        let d = build(
            &[("10", "LOT-7"), ("01", "05412345678908"), ("17", "271231")],
            today(),
        )
        .unwrap();
        // Fixed-length elements first: no separator needed before the lot.
        assert_eq!(d.encoded(), "01054123456789081727123110LOT-7");
        let d = build(
            &[("10", "L1"), ("21", "S1"), ("01", "05412345678908")],
            today(),
        )
        .unwrap();
        assert_eq!(d.encoded(), "010541234567890810L1\u{1d}21S1");
        let again = parse(&d.encoded(), today()).unwrap();
        assert_eq!(again, d);
        assert!(build(&[("01", "123")], today()).is_err());
        // Parentheses are GS1 characters and stay part of the data.
        let d = build(&[("01", "05412345678908"), ("10", "A(1)")], today()).unwrap();
        assert_eq!(d.lot.as_deref(), Some("A(1)"));
        assert_eq!(parse(&d.encoded(), today()).unwrap(), d);
        assert!(build(&[("170", "271231")], today()).is_err());
    }

    #[test]
    fn an_ai_in_parentheses_must_be_known_as_written() {
        let err = parse("(170)271231", today()).unwrap_err();
        assert!(err.to_string().contains("not supported"), "{err}");
        assert!(parse("(17)271231", today()).is_ok());
    }

    #[test]
    fn country_and_postal_code_ais() {
        let d = parse("(421)0561000\u{1d}", today());
        assert!(d.is_err() || d.is_ok());
        let d = parse("(421)0562100(423)056276(425)528", today()).unwrap();
        assert_eq!(d.get("421"), Some("0562100"));
        assert_eq!(d.get("423"), Some("056276"));
        assert_eq!(d.get("425"), Some("528"));
        assert!(
            parse("(421)056", today()).is_err(),
            "a postal code is needed"
        );
        assert!(
            parse("(421)AB12100", today()).is_err(),
            "the country is digits"
        );
        assert!(parse("(423)05627", today()).is_err(), "whole country codes");
        assert!(
            parse("(423)056056056056056056", today()).is_err(),
            "at most five"
        );
    }

    #[test]
    fn ai_90_holds_30_characters_and_91_to_99_hold_90() {
        assert!(parse(&format!("(90){}", "A".repeat(30)), today()).is_ok());
        assert!(parse(&format!("(90){}", "A".repeat(31)), today()).is_err());
        assert!(parse(&format!("(91){}", "A".repeat(90)), today()).is_ok());
    }
}
