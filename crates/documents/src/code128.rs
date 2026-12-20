//! Code 128 and GS1-128 symbols for labels (ADR 0125).
//!
//! [`encode`] turns text into the symbol values (start code, data, check value, stop) and
//! [`pattern`] into the widths of its bars and spaces, which a template draws: one digit per
//! element, bar first (`211214…`). Code 128 is read by every kind of scanner: laser and imager
//! handhelds and phone cameras alike.
//!
//! Digits in runs of four or more are packed two to a symbol (code set C); everything else uses
//! code set B (printable ASCII). A GS1-128 symbol starts with FNC1, and every group separator
//! (ASCII 29) of its element string becomes an FNC1 as well.

/// The patterns of the 107 symbols: widths of bar, space, bar, space, bar, space (and a final
/// bar for the stop symbol), in modules.
const PATTERNS: [&str; 107] = [
    "212222", "222122", "222221", "121223", "121322", "131222", "122213", "122312", "132212",
    "221213", "221312", "231212", "112232", "122132", "122231", "113222", "123122", "123221",
    "223211", "221132", "221231", "213212", "223112", "312131", "311222", "321122", "321221",
    "312212", "322112", "322211", "212123", "212321", "232121", "111323", "131123", "131321",
    "112313", "132113", "132311", "211313", "231113", "231311", "112133", "112331", "132131",
    "113123", "113321", "133121", "313121", "211331", "231131", "213113", "213311", "213131",
    "311123", "311321", "331121", "312113", "312311", "332111", "314111", "221411", "431111",
    "111224", "111422", "121124", "121421", "141122", "141221", "112214", "112412", "122114",
    "122411", "142112", "142211", "241211", "221114", "413111", "241112", "134111", "111242",
    "121142", "121241", "114212", "124112", "124211", "411212", "421112", "421211", "212141",
    "214121", "412121", "111143", "111341", "131141", "114113", "114311", "411113", "411311",
    "113141", "114131", "311141", "411131", "211412", "211214", "211232", "2331112",
];

const CODE_C: u8 = 99;
const CODE_B: u8 = 100;
const FNC1: u8 = 102;
const START_B: u8 = 104;
const START_C: u8 = 105;
const STOP: u8 = 106;
const GS: char = '\u{1d}';

/// Why text cannot be put in a Code 128 symbol.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unencodable(pub String);

impl std::fmt::Display for Unencodable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Unencodable {}

/// The symbol values of `text`: start code, data, check value and stop. With `gs1`, the symbol
/// is GS1-128: FNC1 first and every group separator as FNC1. Without, `text` must be printable
/// ASCII.
pub fn encode(text: &str, gs1: bool) -> Result<Vec<u8>, Unencodable> {
    if text.is_empty() {
        return Err(Unencodable("nothing to encode".into()));
    }
    // FNC1 is written as None.
    let chars: Vec<Option<char>> = text
        .chars()
        .map(|c| if gs1 && c == GS { None } else { Some(c) })
        .collect();
    for c in chars.iter().flatten() {
        if !(' '..='~').contains(c) {
            return Err(Unencodable(format!(
                "{} cannot be put in a barcode (only printable ASCII)",
                c.escape_debug()
            )));
        }
    }
    let digit_run = |from: usize| {
        chars[from..]
            .iter()
            .take_while(|c| c.is_some_and(|c| c.is_ascii_digit()))
            .count()
    };
    let mut values = Vec::new();
    let mut i = 0;
    // Start in C when the text begins with at least four digits (or is two digits): after a
    // leading FNC1 for GS1.
    let first_run = digit_run(0);
    let mut in_c = first_run >= 4 || (first_run == chars.len() && first_run % 2 == 0);
    values.push(if in_c { START_C } else { START_B });
    if gs1 {
        values.push(FNC1);
    }
    while i < chars.len() {
        match chars[i] {
            None => {
                values.push(FNC1);
                i += 1;
            }
            Some(c) => {
                let run = digit_run(i);
                if in_c {
                    if run >= 2 {
                        let pair = &text_slice(&chars, i, 2);
                        values.push(pair.parse::<u8>().expect("two digits"));
                        i += 2;
                        continue;
                    }
                    values.push(CODE_B);
                    in_c = false;
                    continue;
                }
                // In B: switch to C for a run of four or more digits (an odd run keeps its first
                // digit in B). Two or three digits are as short in B.
                if run >= 4 {
                    if run % 2 == 1 {
                        values.push(c as u8 - 32);
                        i += 1;
                    }
                    values.push(CODE_C);
                    in_c = true;
                    continue;
                }
                values.push(c as u8 - 32);
                i += 1;
            }
        }
    }
    let check = values
        .iter()
        .enumerate()
        .map(|(pos, v)| pos.max(1) as u32 * u32::from(*v))
        .sum::<u32>()
        % 103;
    values.push(check as u8);
    values.push(STOP);
    Ok(values)
}

fn text_slice(chars: &[Option<char>], from: usize, len: usize) -> String {
    chars[from..from + len].iter().flatten().collect()
}

/// The widths of bars and spaces of the symbol values, bar first; the stop ends with a bar.
pub fn pattern(values: &[u8]) -> String {
    values.iter().map(|v| PATTERNS[usize::from(*v)]).collect()
}

/// The width of a pattern in modules (without quiet zones).
pub fn modules(pattern: &str) -> u32 {
    pattern.bytes().map(|b| u32::from(b - b'0')).sum()
}

/// Decodes a pattern back to the text, for tests: the reverse of [`encode`] and [`pattern`].
#[cfg(test)]
fn decode(pattern: &str) -> Option<(String, bool)> {
    let bytes = pattern.as_bytes();
    if bytes.len() < 6 + 6 + 7 || !(bytes.len() - 7).is_multiple_of(6) {
        return None;
    }
    let mut values = Vec::new();
    for chunk in bytes[..bytes.len() - 7].chunks(6) {
        let s = std::str::from_utf8(chunk).ok()?;
        values.push(PATTERNS.iter().position(|p| *p == s)? as u8);
    }
    if &pattern[pattern.len() - 7..] != PATTERNS[STOP as usize] {
        return None;
    }
    let (data, check) = values.split_at(values.len() - 1);
    let sum: u32 = data
        .iter()
        .enumerate()
        .map(|(pos, v)| pos.max(1) as u32 * u32::from(*v))
        .sum();
    if sum % 103 != u32::from(check[0]) {
        return None;
    }
    let mut out = String::new();
    let mut gs1 = false;
    let mut in_c = match data[0] {
        START_C => true,
        START_B => false,
        _ => return None,
    };
    for (pos, v) in data.iter().enumerate().skip(1) {
        match *v {
            FNC1 if pos == 1 => gs1 = true,
            FNC1 => out.push(GS),
            CODE_B if in_c => in_c = false,
            CODE_C if !in_c => in_c = true,
            v if in_c => out.push_str(&format!("{v:02}")),
            v => out.push((v + 32) as char),
        }
    }
    Some((out, gs1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_patterns_are_well_formed() {
        let mut seen = std::collections::HashSet::new();
        for (i, p) in PATTERNS.iter().enumerate() {
            let widths: Vec<u32> = p.bytes().map(|b| u32::from(b - b'0')).collect();
            let expected = if i == STOP as usize { 13 } else { 11 };
            assert_eq!(widths.iter().sum::<u32>(), expected, "symbol {i}");
            // The bars of every symbol add up to an even number of modules.
            let bars: u32 = widths.iter().step_by(2).sum();
            assert_eq!(bars % 2, 0, "symbol {i}");
            assert!(widths.iter().all(|w| (1..=4).contains(w)), "symbol {i}");
            assert!(seen.insert(*p), "symbol {i} is twice in the table");
        }
    }

    #[test]
    fn a_known_symbol() {
        // "PJJ123C" in code set B: check value (104 + 48 + 2 x 42 + 3 x 42 + 4 x 17 + 5 x 18
        // + 6 x 19 + 7 x 35) mod 103 = 55.
        let values = encode("PJJ123C", false).unwrap();
        assert_eq!(values, vec![104, 48, 42, 42, 17, 18, 19, 35, 55, 106]);
    }

    #[test]
    fn digits_are_packed_in_code_set_c() {
        let values = encode("12345678", false).unwrap();
        assert_eq!(&values[..5], &[105, 12, 34, 56, 78]);
        // An odd run after letters keeps its first digit in B.
        let values = encode("A12345", false).unwrap();
        assert_eq!(&values[..5], &[104, 33, 17, CODE_C, 23]);
        // Short runs stay in B.
        let values = encode("WH1-A-01", false).unwrap();
        assert_eq!(values[0], START_B);
        assert!(!values.contains(&CODE_C));
    }

    #[test]
    fn gs1_starts_with_fnc1_and_separators_become_fnc1() {
        let text = "0105412345678908172712311005LOT-7\u{1d}21SN1";
        let values = encode(text, true).unwrap();
        assert_eq!(&values[..3], &[START_C, FNC1, 1]);
        assert_eq!(decode(&pattern(&values)), Some((text.to_string(), true)));
    }

    #[test]
    fn every_text_decodes_to_itself() {
        for text in [
            "WH1-MAIN",
            "LOT 7/b",
            "0",
            "00",
            "123",
            "1234",
            "12345",
            "ABC123456789DEF",
            "x99999",
            "5412345678908",
            "~!\"#$%&'()*+,-./:;<=>?@[\\]^_`{|}",
        ] {
            let p = pattern(&encode(text, false).unwrap());
            assert_eq!(decode(&p), Some((text.to_string(), false)), "{text}");
        }
        for text in [
            "01054123456789081012",
            "00106141411234567897",
            "10A\u{1d}2112",
        ] {
            let p = pattern(&encode(text, true).unwrap());
            assert_eq!(decode(&p), Some((text.to_string(), true)), "{text}");
        }
    }

    #[test]
    fn what_cannot_be_encoded() {
        assert!(encode("", false).is_err());
        assert!(encode("é", false).is_err());
        assert!(encode("A\u{1d}B", false).is_err());
        assert!(encode("A\tB", true).is_err());
    }

    #[test]
    fn width_in_modules() {
        let p = pattern(&encode("PJJ123C", false).unwrap());
        // 9 symbols of 11 modules and the stop of 13.
        assert_eq!(modules(&p), 9 * 11 + 13);
    }
}
