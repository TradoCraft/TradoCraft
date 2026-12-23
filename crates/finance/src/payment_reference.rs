//! The reference a customer mentions when paying an invoice, so that the payment can be recognised
//! on the bank statement. Both kinds carry check digits, so a typing mistake is noticed.

/// The remainder by 97 of the text read as a number, with A = 10 to Z = 35.
pub(crate) fn mod97(text: &str) -> u32 {
    text.chars()
        .filter_map(|c| c.to_digit(36))
        .fold(0, |rest, v| (rest * if v > 9 { 100 } else { 10 } + v) % 97)
}

/// The reference of invoice `number`, which is the `seq`-th of `year`.
///
/// Between a Belgian seller and a Belgian customer it is the structured communication of Belgian
/// banks, `+++202/7000/00122+++`: year and sequence number, and two check digits. Banks elsewhere do
/// not know that form, so other customers get the international one (ISO 11649), `RF` with two check
/// digits and the invoice number.
pub(crate) fn for_invoice(
    seller_country: &str,
    customer_country: &str,
    number: &str,
    year: i32,
    seq: i64,
) -> String {
    let base = format!("{year:04}{seq:06}");
    if seller_country == "BE" && customer_country == "BE" && base.len() == 10 {
        return belgian(&base);
    }
    creditor_reference(number)
}

fn belgian(base: &str) -> String {
    let check = match mod97(base) {
        0 => 97,
        rest => rest,
    };
    format!(
        "+++{}/{}/{}{check:02}+++",
        &base[..3],
        &base[3..7],
        &base[7..]
    )
}

fn creditor_reference(number: &str) -> String {
    let text: String = number
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|c| c.to_ascii_uppercase())
        .collect();
    let check = 98 - mod97(&format!("{text}RF00"));
    format!("RF{check:02}{text}")
}

/// An IBAN or `RF` reference in groups of four, as it is printed. Other text stays as it is.
pub(crate) fn printed(value: &str) -> String {
    if !value.chars().all(|c| c.is_ascii_alphanumeric()) {
        return value.to_owned();
    }
    let characters: Vec<char> = value.chars().collect();
    characters
        .chunks(4)
        .map(|group| group.iter().collect::<String>())
        .collect::<Vec<_>>()
        .join(" ")
}

/// The reference a supplier asks to be paid with, as checked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Remittance {
    /// As it is kept: `+++123/4567/89012+++`, `RF18539007547034` or the free text.
    pub stored: String,
    /// `BBA` (the Belgian structured communication), `ISO` (ISO 11649) or empty for free text.
    pub scheme: &'static str,
    /// What a payment file carries: the 12 digits, the compact `RF` reference or the text.
    pub reference: String,
}

/// Checks a supplier's payment reference. A Belgian structured communication (12 digits, with or
/// without `+++` and slashes) and an `RF` reference must have the right check digits; anything
/// else is free text of at most 140 characters.
pub(crate) fn remittance(text: &str) -> Result<Remittance, String> {
    let text = text.trim();
    let compact: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    let upper = compact.to_ascii_uppercase();
    let digits: String = compact.chars().filter(char::is_ascii_digit).collect();
    let belgian_form = !compact.is_empty()
        && compact
            .chars()
            .all(|c| c.is_ascii_digit() || matches!(c, '+' | '*' | '/'))
        && (compact.starts_with("+++")
            || compact.starts_with("***")
            || compact.chars().all(|c| c.is_ascii_digit() || c == '/'));
    if belgian_form && digits.len() == 12 {
        let check = match mod97(&digits[..10]) {
            0 => 97,
            rest => rest,
        };
        if digits[10..] != format!("{check:02}") {
            return Err(format!(
                "the structured communication {text} has wrong check digits"
            ));
        }
        return Ok(Remittance {
            stored: format!("+++{}/{}/{}+++", &digits[..3], &digits[3..7], &digits[7..]),
            scheme: "BBA",
            reference: digits,
        });
    }
    if upper.starts_with("RF")
        && upper.len() > 4
        && upper.chars().all(|c| c.is_ascii_alphanumeric())
        && upper[2..4].chars().all(|c| c.is_ascii_digit())
    {
        if upper.len() > 25 || mod97(&format!("{}{}", &upper[4..], &upper[..4])) != 1 {
            return Err(format!(
                "the creditor reference {text} is not valid (ISO 11649)"
            ));
        }
        return Ok(Remittance {
            stored: upper.clone(),
            scheme: "ISO",
            reference: upper,
        });
    }
    if text.chars().count() > 140 {
        return Err("the payment reference has at most 140 characters".into());
    }
    Ok(Remittance {
        stored: text.to_owned(),
        scheme: "",
        reference: text.to_owned(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_supplier_reference_is_checked() {
        let r = remittance("+++090/9337/55493+++").unwrap();
        assert_eq!((r.scheme, r.reference.as_str()), ("BBA", "090933755493"));
        assert_eq!(
            remittance("090933755493").unwrap().stored,
            "+++090/9337/55493+++"
        );
        assert!(remittance("+++090/9337/55494+++").is_err());
        // Written with slashes only, it is the same.
        assert_eq!(remittance("090/9337/55493").unwrap().scheme, "BBA");
        assert!(remittance("090/9337/55494").is_err());
        let r = remittance("rf18 5390 0754 7034").unwrap();
        assert_eq!((r.scheme, r.stored.as_str()), ("ISO", "RF18539007547034"));
        assert!(remittance("RF19539007547034").is_err());
        let r = remittance(" Invoice 2027-14 ").unwrap();
        assert_eq!((r.scheme, r.stored.as_str()), ("", "Invoice 2027-14"));
        assert!(remittance(&"x".repeat(141)).is_err());
    }

    #[test]
    fn a_belgian_customer_of_a_belgian_company_gets_a_structured_communication() {
        // The example of the Belgian banks: 0909337554 leaves 93.
        assert_eq!(belgian("0909337554"), "+++090/9337/55493+++");
        let number = |seq| for_invoice("BE", "BE", "INV-2027-000001", 2027, seq);
        assert_eq!(
            number(1),
            format!("+++202/7000/001{:02}+++", 2_027_000_001 % 97)
        );
        // A remainder of 0 is written as 97.
        let zero = (1..98).find(|s| (2_027_000_000 + s) % 97 == 0).unwrap();
        assert!(number(zero).ends_with("97+++"), "{}", number(zero));
    }

    #[test]
    fn everybody_else_gets_an_international_reference() {
        // The example of ISO 11649.
        assert_eq!(creditor_reference("539007547034"), "RF18539007547034");
        for (seller, customer) in [("BE", "NL"), ("NL", "BE"), ("FR", "FR")] {
            let reference = for_invoice(seller, customer, "INV-2027-000001", 2027, 1);
            assert!(reference.ends_with("INV2027000001"), "{reference}");
            // Valid when, with the first four characters moved to the end, 1 is left.
            assert_eq!(mod97(&format!("{}{}", &reference[4..], &reference[..4])), 1);
        }
        // More invoices than the Belgian form has room for.
        let many = for_invoice("BE", "BE", "INV-2027-1000000", 2027, 1_000_000);
        assert!(many.starts_with("RF"), "{many}");
    }

    #[test]
    fn references_are_printed_in_groups() {
        assert_eq!(printed("BE68539007547034"), "BE68 5390 0754 7034");
        assert_eq!(printed("RF18539007547034"), "RF18 5390 0754 7034");
        assert_eq!(printed("+++090/9337/55493+++"), "+++090/9337/55493+++");
    }
}
