//! Finds what would make a receiver refuse the document.

use std::collections::BTreeMap;
use std::sync::LazyLock;

use rust_decimal::{Decimal, RoundingStrategy};

use crate::model::{Address, Document, Identifier, Kind, Party, VatCategory};

/// Something to fix before the document can be sent. Lines count from 1.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Problem {
    #[error("the document has no number")]
    NumberMissing,
    #[error("the document has no lines")]
    NoLines,
    #[error("{0:?} is not a currency code")]
    CurrencyInvalid(String),
    #[error("a customer reference, purchase order or order number is needed")]
    ReferenceMissing,
    #[error("the credit note does not name the invoice it corrects")]
    PrecedingInvoiceMissing,

    #[error("the seller has no name")]
    SellerNameMissing,
    #[error("the seller has no valid country")]
    SellerCountryInvalid,
    #[error("the seller has no VAT number")]
    SellerVatNumberMissing,
    #[error("the seller's VAT number {0:?} does not start with a country code")]
    SellerVatNumberInvalid(String),
    #[error("the seller has no Peppol address")]
    SellerEndpointMissing,
    #[error("the seller's Peppol address {0} is not valid")]
    SellerEndpointInvalid(String),
    #[error("the seller's company number {0} is not valid")]
    SellerLegalIdInvalid(String),

    #[error("the customer has no name")]
    BuyerNameMissing,
    #[error("the customer has no valid country")]
    BuyerCountryInvalid,
    #[error("the document has no VAT number of the customer, and needs one")]
    BuyerVatNumberMissing,
    #[error("the customer's VAT number {0:?} does not start with a country code")]
    BuyerVatNumberInvalid(String),
    #[error("the customer has no Peppol address")]
    BuyerEndpointMissing,
    #[error("the customer's Peppol address {0} is not valid")]
    BuyerEndpointInvalid(String),
    #[error("the customer's company number {0} is not valid")]
    BuyerLegalIdInvalid(String),

    #[error("a delivery to another EU country needs a delivery date and address")]
    DeliveryMissing,
    #[error("the delivery address has no valid country")]
    DeliveryCountryInvalid,
    #[error("{0:?} is not an IBAN")]
    IbanInvalid(String),
    #[error("the reason for the VAT exemption is missing")]
    ExemptionReasonMissing,
    #[error("the VAT currency must be a currency other than that of the document")]
    TaxCurrencyInvalid,

    #[error("line {line}: the description is empty")]
    LineDescriptionMissing { line: usize },
    #[error("line {line}: {code:?} is not a UN/ECE unit code")]
    LineUnitInvalid { line: usize, code: String },
    #[error("line {line}: the quantity must be more than zero")]
    LineQuantityInvalid { line: usize },
    #[error("line {line}: amounts cannot be negative or have more than two decimals")]
    LineAmountInvalid { line: usize },
    #[error("line {line}: the VAT rate must be more than 0 and at most 100 percent")]
    LineVatRateInvalid { line: usize },
    #[error("line {line}: VAT is charged on a line without VAT")]
    LineVatNotAllowed { line: usize },

    #[error("the VAT at {rate} % is {actual}, but {expected} is due on that amount")]
    VatMismatch {
        rate: Decimal,
        expected: Decimal,
        actual: Decimal,
    },
    #[error("the totals do not add up to the lines")]
    TotalsMismatch,
}

impl Problem {
    /// A name that does not change, for a program that has to tell problems apart.
    pub fn code(&self) -> &'static str {
        match self {
            Self::NumberMissing => "number_missing",
            Self::NoLines => "no_lines",
            Self::CurrencyInvalid(_) => "currency_invalid",
            Self::ReferenceMissing => "reference_missing",
            Self::PrecedingInvoiceMissing => "preceding_invoice_missing",
            Self::SellerNameMissing => "seller_name_missing",
            Self::SellerCountryInvalid => "seller_country_invalid",
            Self::SellerVatNumberMissing => "seller_vat_number_missing",
            Self::SellerVatNumberInvalid(_) => "seller_vat_number_invalid",
            Self::SellerEndpointMissing => "seller_endpoint_missing",
            Self::SellerEndpointInvalid(_) => "seller_endpoint_invalid",
            Self::SellerLegalIdInvalid(_) => "seller_legal_id_invalid",
            Self::BuyerNameMissing => "buyer_name_missing",
            Self::BuyerCountryInvalid => "buyer_country_invalid",
            Self::BuyerVatNumberMissing => "buyer_vat_number_missing",
            Self::BuyerVatNumberInvalid(_) => "buyer_vat_number_invalid",
            Self::BuyerEndpointMissing => "buyer_endpoint_missing",
            Self::BuyerEndpointInvalid(_) => "buyer_endpoint_invalid",
            Self::BuyerLegalIdInvalid(_) => "buyer_legal_id_invalid",
            Self::DeliveryMissing => "delivery_missing",
            Self::DeliveryCountryInvalid => "delivery_country_invalid",
            Self::IbanInvalid(_) => "iban_invalid",
            Self::ExemptionReasonMissing => "exemption_reason_missing",
            Self::TaxCurrencyInvalid => "tax_currency_invalid",
            Self::LineDescriptionMissing { .. } => "line_description_missing",
            Self::LineUnitInvalid { .. } => "line_unit_invalid",
            Self::LineQuantityInvalid { .. } => "line_quantity_invalid",
            Self::LineAmountInvalid { .. } => "line_amount_invalid",
            Self::LineVatRateInvalid { .. } => "line_vat_rate_invalid",
            Self::LineVatNotAllowed { .. } => "line_vat_not_allowed",
            Self::VatMismatch { .. } => "vat_mismatch",
            Self::TotalsMismatch => "totals_mismatch",
        }
    }

    /// The line it is about, counted from 1.
    pub fn line(&self) -> Option<usize> {
        match self {
            Self::LineDescriptionMissing { line }
            | Self::LineUnitInvalid { line, .. }
            | Self::LineQuantityInvalid { line }
            | Self::LineAmountInvalid { line }
            | Self::LineVatRateInvalid { line }
            | Self::LineVatNotAllowed { line } => Some(*line),
            _ => None,
        }
    }
}

/// The net amount and the VAT of each VAT category, in a fixed order.
pub(crate) fn vat_groups(document: &Document) -> BTreeMap<VatCategory, (Decimal, Decimal)> {
    let mut groups = BTreeMap::new();
    for line in &document.lines {
        let (net, vat) = groups
            .entry(line.vat)
            .or_insert((Decimal::ZERO, Decimal::ZERO));
        *net += line.net_total;
        *vat += line.vat_total;
    }
    groups
}

/// Lists every problem of the document; empty when it can be sent.
///
/// It cannot know whether the customer is really on Peppol, nor whether a well-formed currency,
/// country or scheme code is in the official code lists. The extra rules some countries have for their own sellers (Germany,
/// Italy, the Netherlands and the Nordic countries among them) are not checked either.
pub fn check(document: &Document) -> Vec<Problem> {
    let mut problems = Vec::new();
    let d = document;
    if blank(&d.number) {
        problems.push(Problem::NumberMissing);
    }
    if !is_currency(&d.currency) {
        problems.push(Problem::CurrencyInvalid(d.currency.clone()));
    }
    // PEPPOL-EN16931-R003. The seller's order number counts: UBL then writes `NA` for the purchase
    // order, which is what the specification prescribes.
    if [&d.buyer_reference, &d.purchase_order, &d.sales_order]
        .into_iter()
        .all(|r| r.as_deref().is_none_or(blank))
    {
        problems.push(Problem::ReferenceMissing);
    }
    if d.kind == Kind::CreditNote
        && d.preceding_invoice
            .as_ref()
            .is_none_or(|p| blank(&p.number))
    {
        problems.push(Problem::PrecedingInvoiceMissing);
    }
    check_seller(&d.seller, &mut problems);
    check_buyer(d, &mut problems);

    match &d.delivery {
        // BR-IC-11 and BR-IC-12.
        None if d.lines.iter().any(|l| l.vat == VatCategory::IntraCommunity) => {
            problems.push(Problem::DeliveryMissing);
        }
        Some(delivery) if !has_country(&delivery.address) => {
            problems.push(Problem::DeliveryCountryInvalid);
        }
        _ => {}
    }
    if let Some(payment) = &d.payment
        && !is_iban(&payment.iban)
    {
        problems.push(Problem::IbanInvalid(payment.iban.clone()));
    }
    // BR-E-10.
    if d.lines.iter().any(|l| l.vat == VatCategory::Exempt)
        && d.exemption.as_ref().is_none_or(|e| {
            e.code.as_deref().is_none_or(blank) && e.text.as_deref().is_none_or(blank)
        })
    {
        problems.push(Problem::ExemptionReasonMissing);
    }
    if let Some(tax) = &d.tax_currency
        && (!is_currency(&tax.currency) || tax.currency == d.currency || !is_money(tax.vat_total))
    {
        problems.push(Problem::TaxCurrencyInvalid);
    }
    check_lines(d, &mut problems);
    problems
}

fn check_seller(seller: &Party, problems: &mut Vec<Problem>) {
    if blank(&seller.name) {
        problems.push(Problem::SellerNameMissing);
    }
    if !has_country(&seller.address) {
        problems.push(Problem::SellerCountryInvalid);
    }
    // Every VAT category asks for it (BR-S-02, BR-AE-02, BR-IC-02 and so on).
    match present(&seller.vat_number) {
        None => problems.push(Problem::SellerVatNumberMissing),
        Some(vat) if !has_vat_prefix(vat) => {
            problems.push(Problem::SellerVatNumberInvalid(vat.to_string()));
        }
        Some(_) => {}
    }
    match &seller.endpoint {
        None => problems.push(Problem::SellerEndpointMissing),
        Some(id) if !is_identifier(id) => {
            problems.push(Problem::SellerEndpointInvalid(id.to_string()));
        }
        Some(_) => {}
    }
    if let Some(id) = seller.legal_id.as_ref().filter(|id| !is_identifier(id)) {
        problems.push(Problem::SellerLegalIdInvalid(id.to_string()));
    }
}

fn check_buyer(document: &Document, problems: &mut Vec<Problem>) {
    let buyer = &document.buyer;
    if blank(&buyer.name) {
        problems.push(Problem::BuyerNameMissing);
    }
    if !has_country(&buyer.address) {
        problems.push(Problem::BuyerCountryInvalid);
    }
    match present(&buyer.vat_number) {
        // BR-IC-02. BR-AE-02 is content with a company number, but only a customer with a VAT number
        // can account for the VAT.
        None if document.lines.iter().any(|l| {
            matches!(
                l.vat,
                VatCategory::IntraCommunity | VatCategory::ReverseCharge
            )
        }) =>
        {
            problems.push(Problem::BuyerVatNumberMissing);
        }
        Some(vat) if !has_vat_prefix(vat) => {
            problems.push(Problem::BuyerVatNumberInvalid(vat.to_string()));
        }
        _ => {}
    }
    match &buyer.endpoint {
        None => problems.push(Problem::BuyerEndpointMissing),
        Some(id) if !is_identifier(id) => {
            problems.push(Problem::BuyerEndpointInvalid(id.to_string()))
        }
        Some(_) => {}
    }
    if let Some(id) = buyer.legal_id.as_ref().filter(|id| !is_identifier(id)) {
        problems.push(Problem::BuyerLegalIdInvalid(id.to_string()));
    }
}

fn check_lines(document: &Document, problems: &mut Vec<Problem>) {
    if document.lines.is_empty() {
        problems.push(Problem::NoLines);
        return;
    }
    for (index, l) in document.lines.iter().enumerate() {
        let line = index + 1;
        if blank(&l.description) {
            problems.push(Problem::LineDescriptionMissing { line });
        }
        if !is_unit_code(&l.unit_code) {
            problems.push(Problem::LineUnitInvalid {
                line,
                code: l.unit_code.clone(),
            });
        }
        if l.quantity <= Decimal::ZERO {
            problems.push(Problem::LineQuantityInvalid { line });
        }
        if !is_money(l.net_total) || !is_money(l.vat_total) || l.net_unit_price < Decimal::ZERO {
            problems.push(Problem::LineAmountInvalid { line });
        }
        match l.vat {
            VatCategory::Standard(rate) if rate <= Decimal::ZERO || rate > Decimal::ONE_HUNDRED => {
                problems.push(Problem::LineVatRateInvalid { line });
            }
            VatCategory::Standard(_) => {}
            _ if !l.vat_total.is_zero() => problems.push(Problem::LineVatNotAllowed { line }),
            _ => {}
        }
    }
    let groups = vat_groups(document);
    for (category, (net, vat)) in &groups {
        let VatCategory::Standard(rate) = *category else {
            continue;
        };
        // Reported per line above; the product could overflow.
        if rate <= Decimal::ZERO || rate > Decimal::ONE_HUNDRED {
            continue;
        }
        let expected = (net * rate / Decimal::ONE_HUNDRED)
            .round_dp_with_strategy(2, RoundingStrategy::MidpointAwayFromZero);
        // BR-CO-17 and BR-S-09 accept less than one unit of currency. An invoice is exact, but a
        // partial credit takes its share of the VAT of each line and may be some cents off.
        if (vat - expected).abs() >= Decimal::ONE {
            problems.push(Problem::VatMismatch {
                rate,
                expected,
                actual: *vat,
            });
        }
    }
    let net: Decimal = groups.values().map(|(net, _)| net).sum();
    let vat: Decimal = groups.values().map(|(_, vat)| vat).sum();
    if document.net_total != net || document.vat_total != vat || document.gross_total != net + vat {
        problems.push(Problem::TotalsMismatch);
    }
}

fn blank(text: &str) -> bool {
    crate::ubl::clean(text).is_empty()
}

pub(crate) fn present(text: &Option<String>) -> Option<&str> {
    text.as_deref().filter(|t| !blank(t))
}

fn is_currency(code: &str) -> bool {
    code.len() == 3 && code.bytes().all(|b| b.is_ascii_uppercase())
}

fn has_country(address: &Address) -> bool {
    let code = &address.country_code;
    code.len() == 2 && code.bytes().all(|b| b.is_ascii_uppercase())
}

/// Not negative and in whole cents.
fn is_money(amount: Decimal) -> bool {
    amount >= Decimal::ZERO && amount.normalize().scale() <= 2
}

/// BR-CL-23: UN/ECE Recommendation 20, and 21 with an `X` in front. These are the codes that both
/// supported releases of the official rules accept, in alphabetical order.
static UNIT_CODES: LazyLock<Vec<&str>> =
    LazyLock::new(|| include_str!("unit_codes.txt").split_whitespace().collect());

/// Whether a receiver knows the unit code.
pub fn is_unit_code(code: &str) -> bool {
    UNIT_CODES.binary_search(&code).is_ok()
}

/// BR-CO-09: two letters for the country first.
fn has_vat_prefix(vat: &str) -> bool {
    let vat = crate::ubl::compact(vat);
    vat.is_ascii() && vat.len() > 2 && vat.bytes().take(2).all(|b| b.is_ascii_uppercase())
}

pub(crate) fn is_identifier(id: &Identifier) -> bool {
    let scheme_ok = id.scheme.len() == 4 && id.scheme.bytes().all(|b| b.is_ascii_digit());
    let value_ok = match id.scheme.as_str() {
        "0208" => is_belgian_enterprise_number(&id.value),
        "0088" => is_gln(&id.value),
        _ => !id.value.is_empty() && id.value.bytes().all(|b| b.is_ascii_graphic()),
    };
    scheme_ok && value_ok
}

/// PEPPOL-COMMON-R043: ten digits that start with 0 or 1; the last two are 97 less the rest of the
/// first eight divided by 97.
pub(crate) fn is_belgian_enterprise_number(value: &str) -> bool {
    if value.len() != 10
        || !value.bytes().all(|b| b.is_ascii_digit())
        || !value.starts_with(['0', '1'])
    {
        return false;
    }
    let (Ok(number), Ok(check)) = (value[..8].parse::<u32>(), value[8..].parse::<u32>()) else {
        return false;
    };
    97 - number % 97 == check
}

/// PEPPOL-COMMON-R040: thirteen digits with the GS1 check digit.
fn is_gln(value: &str) -> bool {
    value.len() == 13
        && value.bytes().all(|b| b.is_ascii_digit())
        && value
            .bytes()
            .enumerate()
            .map(|(i, b)| u32::from(b - b'0') * if i % 2 == 0 { 1 } else { 3 })
            .sum::<u32>()
            .is_multiple_of(10)
}

/// How long an IBAN of each country is. The check digits do not notice a zero typed twice right after
/// them, the length does. A country that is not in the list is judged by its check digits only.
#[rustfmt::skip]
const IBAN_LENGTHS: [(&str, usize); 76] = [
    ("AD", 24), ("AE", 23), ("AL", 28), ("AT", 20), ("AZ", 28), ("BA", 20), ("BE", 16), ("BG", 22),
    ("BH", 22), ("BR", 29), ("BY", 28), ("CH", 21), ("CR", 22), ("CY", 28), ("CZ", 24), ("DE", 22),
    ("DK", 18), ("DO", 28), ("EE", 20), ("EG", 29), ("ES", 24), ("FI", 18), ("FO", 18), ("FR", 27),
    ("GB", 22), ("GE", 22), ("GI", 23), ("GL", 18), ("GR", 27), ("GT", 28), ("HR", 21), ("HU", 28),
    ("IE", 22), ("IL", 23), ("IQ", 23), ("IS", 26), ("IT", 27), ("JO", 30), ("KW", 30), ("KZ", 20),
    ("LB", 28), ("LC", 32), ("LI", 21), ("LT", 20), ("LU", 20), ("LV", 21), ("MC", 27), ("MD", 24),
    ("ME", 22), ("MK", 19), ("MR", 27), ("MT", 31), ("MU", 30), ("NL", 18), ("NO", 15), ("PK", 24),
    ("PL", 28), ("PS", 29), ("PT", 25), ("QA", 29), ("RO", 24), ("RS", 22), ("SA", 24), ("SC", 31),
    ("SE", 24), ("SI", 19), ("SK", 24), ("SM", 27), ("ST", 25), ("SV", 28), ("TN", 24), ("TR", 26),
    ("UA", 29), ("VA", 22), ("VG", 24), ("XK", 20),
];

/// ISO 13616: moved four places and with letters as numbers, the remainder by 97 is 1.
pub fn is_iban(iban: &str) -> bool {
    let iban = crate::ubl::compact(iban);
    if !(15..=34).contains(&iban.len()) || !iban.bytes().all(|b| b.is_ascii_alphanumeric()) {
        return false;
    }
    let (head, tail) = iban.split_at(4);
    if !head.bytes().take(2).all(|b| b.is_ascii_uppercase())
        || !head.bytes().skip(2).all(|b| b.is_ascii_digit())
    {
        return false;
    }
    if IBAN_LENGTHS
        .iter()
        .any(|(country, length)| *country == &head[..2] && *length != iban.len())
    {
        return false;
    }
    let remainder = tail.chars().chain(head.chars()).fold(0, |rest, c| {
        let value = c.to_digit(36).unwrap_or(0);
        (rest * if value > 9 { 100 } else { 10 } + value) % 97
    });
    remainder == 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn belgian_enterprise_numbers() {
        assert!(is_belgian_enterprise_number("0403170701"));
        assert!(!is_belgian_enterprise_number("0403170702"));
        assert!(!is_belgian_enterprise_number("403170701"));
        assert!(!is_belgian_enterprise_number("2403170701"));
        assert!(!is_belgian_enterprise_number("04031707é"));
        assert_eq!(
            Identifier::from_belgian_vat("BE 0403.170.701"),
            Some(Identifier::new("0208", "0403170701"))
        );
        assert_eq!(
            Identifier::from_belgian_vat("be403170701"),
            Some(Identifier::new("0208", "0403170701"))
        );
        assert_eq!(Identifier::from_belgian_vat("BE0403170702"), None);
        assert_eq!(Identifier::from_belgian_vat("NL123456782B90"), None);
    }

    #[test]
    fn unit_codes() {
        assert!(UNIT_CODES.is_sorted(), "the search needs them in order");
        assert!(UNIT_CODES.len() > 2000);
        for code in ["H87", "C62", "KGM", "MTK", "XBX"] {
            assert!(is_unit_code(code), "{code}");
        }
        for code in ["", "PCS", "kgm", "BOX", "H87 "] {
            assert!(!is_unit_code(code), "{code}");
        }
    }

    #[test]
    fn peppol_addresses() {
        let id = Identifier::parse(" 0208:0403170701 ").unwrap();
        assert_eq!(id, Identifier::new("0208", "0403170701"));
        assert_eq!(id.to_string(), "0208:0403170701");
        assert!(Identifier::parse("9944:NL123456782B90").is_some());
        for wrong in [
            "",
            "0403170701",
            "0208:0403170702",
            "208:0403170701",
            "9944:",
            "9944:a b",
        ] {
            assert_eq!(Identifier::parse(wrong), None, "{wrong}");
        }
    }

    #[test]
    fn global_location_numbers() {
        assert!(is_gln("5412345000013"));
        assert!(!is_gln("5412345000014"));
        assert!(!is_gln("541234500001"));
    }

    #[test]
    fn ibans() {
        assert!(is_iban("BE68 5390 0754 7034"));
        assert!(is_iban("GB82WEST12345698765432"));
        assert!(!is_iban("BE68539007547035"));
        assert!(!is_iban("BE68"));
        // One zero too many: the check digits are still right.
        assert!(!is_iban("BE680539007547034"));
        // Examples of the IBAN registry, short and long.
        let examples = [
            "NO9386011117947",
            "NL91ABNA0417164300",
            "FR1420041010050500013M02606",
            "DE89370400440532013000",
            "LU280019400644750000",
            "MT84MALT011000012345MTLCAST001S",
        ];
        assert_eq!(examples.map(is_iban), [true; 6]);
        assert!(!is_iban("é868539007547034"));
    }
}
