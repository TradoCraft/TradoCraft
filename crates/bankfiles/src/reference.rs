//! Payment references: the Belgian structured communication (twelve digits, of which the last two
//! are the first ten modulo 97) and the international creditor reference (ISO 11649, `RF`).

fn mod97(text: &str) -> u32 {
    text.chars()
        .filter_map(|c| c.to_digit(36))
        .fold(0, |rest, v| (rest * if v > 9 { 100 } else { 10 } + v) % 97)
}

/// Letters and digits only, in capitals: `+++090/9337/55493+++` is `090933755493`.
pub fn normalize(text: &str) -> String {
    text.chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|c| c.to_ascii_uppercase())
        .collect()
}

/// Whether a normalized text is one of the two kinds, with the right check digits.
pub fn is_valid(text: &str) -> bool {
    is_belgian(text) || is_creditor_reference(text)
}

fn is_belgian(text: &str) -> bool {
    if text.len() != 12 || !text.bytes().all(|b| b.is_ascii_digit()) {
        return false;
    }
    let check = match mod97(&text[..10]) {
        0 => 97,
        rest => rest,
    };
    text[10..].parse() == Ok(check)
}

fn is_creditor_reference(text: &str) -> bool {
    (5..=25).contains(&text.len())
        && text.is_ascii()
        && text.starts_with("RF")
        && text.bytes().skip(2).take(2).all(|b| b.is_ascii_digit())
        && text
            .bytes()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
        && mod97(&format!("{}{}", &text[4..], &text[..4])) == 1
}

/// The references a payer typed in a free text. Only those with the right check digits count, so
/// a phone number or an order number is hardly ever taken for one.
pub fn find(text: &str) -> Vec<String> {
    let characters: Vec<char> = text.chars().collect();
    let mut found = Vec::new();
    let boundary = |i: usize| i == 0 || !characters[i - 1].is_ascii_alphanumeric();
    for start in (0..characters.len()).filter(|i| boundary(*i)) {
        if let Some(reference) = belgian_at(&characters[start..])
            .or_else(|| creditor_reference_at(&characters[start..]))
            .filter(|r| !found.contains(r))
        {
            found.push(reference);
        }
    }
    found
}

/// Twelve digits in a row, or in the printed groups of three, four and five.
fn belgian_at(text: &[char]) -> Option<String> {
    let mut digits = String::new();
    let mut separators = Vec::new();
    for c in text {
        if digits.len() == 12 {
            if c.is_ascii_alphanumeric() {
                return None;
            }
            break;
        }
        match c {
            '0'..='9' => digits.push(*c),
            '/' | ' ' | '-' | '.' if separators.last() != Some(&digits.len()) => {
                separators.push(digits.len());
            }
            _ => return None,
        }
    }
    let grouped = separators.iter().all(|at| *at == 3 || *at == 7);
    (grouped && is_belgian(&digits)).then_some(digits)
}

/// `RF` and what follows it, also in the printed groups of four. The text may go on after it, so
/// the longest valid reading that ends at a word is taken.
fn creditor_reference_at(text: &[char]) -> Option<String> {
    let mut reference = String::new();
    let mut best = None;
    for (i, c) in text.iter().enumerate() {
        if c.is_ascii_alphanumeric() {
            reference.push(c.to_ascii_uppercase());
        } else if *c != ' ' {
            break;
        }
        if reference.len() > 25 || (reference.len() == 2 && reference != "RF") {
            break;
        }
        let ends = text.get(i + 1).is_none_or(|n| !n.is_ascii_alphanumeric());
        if ends && is_creditor_reference(&reference) {
            best = Some(reference.clone());
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn references_are_found_in_what_a_payer_types() {
        let belgian = vec!["090933755493".to_string()];
        for text in [
            "+++090/9337/55493+++",
            "***090/9337/55493***",
            "Factuur 090/9337/55493, dank u",
            "090933755493",
            "090 9337 55493",
        ] {
            assert_eq!(find(text), belgian, "{text}");
        }
        for text in ["RF18539007547034", "payment rf18 5390 0754 7034 for June"] {
            assert_eq!(find(text), vec!["RF18539007547034"], "{text}");
        }
    }

    #[test]
    fn other_numbers_are_not_references() {
        for text in [
            "",
            "+++090/9337/55494+++", // wrong check digits
            "1090933755493",        // part of a longer number
            "0909337554931",
            "09 09 33 75 54 93", // other groups
            "RF19539007547034",
            "XRF18539007547034",
            "é",
        ] {
            assert!(find(text).is_empty(), "{text}");
        }
        assert!(!is_valid("RFé8539007547034"));
    }

    #[test]
    fn a_remainder_of_zero_is_written_as_97() {
        assert!(is_valid("000000009797"));
        assert!(!is_valid("000000009700"));
    }
}
