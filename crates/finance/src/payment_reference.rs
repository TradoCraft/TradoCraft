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

#[cfg(test)]
mod tests {
    use super::*;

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
