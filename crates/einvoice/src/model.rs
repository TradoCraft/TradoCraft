//! What an electronic invoice says, apart from how UBL writes it.

use chrono::NaiveDate;
use rust_decimal::Decimal;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Invoice,
    /// Amounts and quantities are positive, as on the invoice it corrects.
    CreditNote,
}

/// An invoice or a credit note, ready to be checked and written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Document {
    pub kind: Kind,
    pub number: String,
    pub issue_date: NaiveDate,
    /// Not written on a credit note, where nothing is due.
    pub due_date: Option<NaiveDate>,
    /// ISO 4217.
    pub currency: String,
    pub note: Option<String>,
    /// What the customer asked to see on the invoice (a department, a contact, a cost centre).
    pub buyer_reference: Option<String>,
    /// The customer's own purchase order number.
    pub purchase_order: Option<String>,
    /// The seller's order number.
    pub sales_order: Option<String>,
    /// The invoice a credit note corrects.
    pub preceding_invoice: Option<PrecedingInvoice>,
    pub seller: Party,
    pub buyer: Party,
    pub delivery: Option<Delivery>,
    pub payment: Option<CreditTransfer>,
    /// Why the [`VatCategory::Exempt`] lines are exempt. A document has one reason at most, because
    /// the standard allows one exempt group per document.
    pub exemption: Option<Exemption>,
    /// The VAT in the seller's own currency, for a document in another one.
    pub tax_currency: Option<TaxCurrency>,
    pub lines: Vec<Line>,
    pub net_total: Decimal,
    pub vat_total: Decimal,
    pub gross_total: Decimal,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrecedingInvoice {
    pub number: String,
    pub issue_date: Option<NaiveDate>,
}

/// A number in a registry: the ISO 6523 or EAS scheme (`0208` is the Belgian enterprise number) and
/// the value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Identifier {
    pub scheme: String,
    pub value: String,
}

impl Identifier {
    pub fn new(scheme: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            scheme: scheme.into(),
            value: value.into(),
        }
    }

    /// Reads a Peppol address the way it is usually written, `0208:0403170701`. `None` when it does
    /// not have that form, or when the check digits of a Belgian enterprise number (`0208`) or a
    /// global location number (`0088`) are wrong.
    pub fn parse(text: &str) -> Option<Self> {
        let (scheme, value) = text.trim().split_once(':')?;
        let id = Self::new(scheme, value);
        crate::check::is_identifier(&id).then_some(id)
    }

    /// The Belgian enterprise number inside a Belgian VAT number (`BE 0403.170.701`), which is also
    /// the company's Peppol address. `None` when it is not a Belgian VAT number or its check digits
    /// are wrong.
    pub fn from_belgian_vat(vat_number: &str) -> Option<Self> {
        let compact: String = vat_number
            .chars()
            .filter(char::is_ascii_alphanumeric)
            .map(|c| c.to_ascii_uppercase())
            .collect();
        let digits = compact.strip_prefix("BE")?;
        // Numbers from before 2005 are still written with nine digits here and there.
        let value = match digits.len() {
            9 => format!("0{digits}"),
            _ => digits.to_string(),
        };
        crate::check::is_belgian_enterprise_number(&value).then(|| Self::new("0208", value))
    }
}

impl std::fmt::Display for Identifier {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}:{}", self.scheme, self.value)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Party {
    pub name: String,
    pub address: Address,
    /// With its country prefix.
    pub vat_number: Option<String>,
    /// The number in the company register.
    pub legal_id: Option<Identifier>,
    /// The address on the Peppol network.
    pub endpoint: Option<Identifier>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Address {
    pub street: String,
    pub postal_code: String,
    pub city: String,
    /// ISO 3166-1 alpha-2.
    pub country_code: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Delivery {
    pub date: NaiveDate,
    pub name: Option<String>,
    pub address: Address,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreditTransfer {
    pub iban: String,
    /// What the customer has to mention with the payment.
    pub reference: Option<String>,
}

/// Why no VAT is charged on exempt lines: a VATEX code, a text, or both.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Exemption {
    pub code: Option<String>,
    pub text: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaxCurrency {
    /// ISO 4217.
    pub currency: String,
    pub vat_total: Decimal,
}

/// How a line is taxed. Only the standard category has a rate; for all others it is zero.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum VatCategory {
    /// VAT is charged at this percentage, which is more than zero.
    Standard(Decimal),
    /// Taxed at a rate of zero.
    ZeroRated,
    /// Not taxed, for the reason in [`Document::exemption`].
    Exempt,
    /// The customer pays the VAT.
    ReverseCharge,
    /// Goods to a business in another EU country.
    IntraCommunity,
    /// Goods that leave the EU.
    Export,
}

impl VatCategory {
    pub fn rate(self) -> Decimal {
        match self {
            Self::Standard(rate) => rate,
            _ => Decimal::ZERO,
        }
    }

    /// The UNCL 5305 code.
    pub(crate) fn code(self) -> &'static str {
        match self {
            Self::Standard(_) => "S",
            Self::ZeroRated => "Z",
            Self::Exempt => "E",
            Self::ReverseCharge => "AE",
            Self::IntraCommunity => "K",
            Self::Export => "G",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    /// The seller's product code.
    pub product_code: Option<String>,
    /// The first line becomes the item name, all of it the description.
    pub description: String,
    pub quantity: Decimal,
    /// UN/ECE Recommendation 20 or 21 (`C62` is a piece, `KGM` a kilogram).
    pub unit_code: String,
    /// The price as printed. It may be rounded: see [`Line::price`].
    pub net_unit_price: Decimal,
    pub net_total: Decimal,
    pub vat_total: Decimal,
    pub vat: VatCategory,
}

/// A price for a number of units.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Price {
    pub amount: Decimal,
    /// `None` is one unit.
    pub base_quantity: Option<Decimal>,
}

impl Line {
    /// The price to write. The receiver recalculates the line and accepts a difference of two cents
    /// (`PEPPOL-EN16931-R120`), but `net_total` was rounded from the exact price and the printed one
    /// has four decimals, so on a large quantity they drift apart. The price is then given for the
    /// whole quantity at once, which is always exact.
    pub(crate) fn price(&self) -> Price {
        let drift = self
            .quantity
            .checked_mul(self.net_unit_price)
            .map(|amount| (amount - self.net_total).abs());
        // Half of what is allowed, so that no rounding on the other side can matter.
        match drift {
            Some(drift) if drift <= Decimal::new(1, 2) => Price {
                amount: self.net_unit_price,
                base_quantity: None,
            },
            _ => Price {
                amount: self.net_total,
                base_quantity: Some(self.quantity),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use rust_decimal::RoundingStrategy;
    use rust_decimal_macros::dec;

    use super::*;

    fn line(quantity: Decimal, net_unit_price: Decimal, net_total: Decimal) -> Line {
        Line {
            product_code: None,
            description: "Part".into(),
            quantity,
            unit_code: "C62".into(),
            net_unit_price,
            net_total,
            vat_total: Decimal::ZERO,
            vat: VatCategory::ZeroRated,
        }
    }

    #[test]
    fn the_printed_price_is_kept_while_it_explains_the_line_total() {
        let price = line(dec!(3), dec!(0.3333), dec!(1.00)).price();
        assert_eq!((price.amount, price.base_quantity), (dec!(0.3333), None));
    }

    #[test]
    fn a_price_that_drifts_from_the_line_total_is_given_for_the_whole_quantity() {
        // 0.333333 x 10 000 is 3333.33, the printed price gives 3333.00.
        let price = line(dec!(10000), dec!(0.3333), dec!(3333.33)).price();
        assert_eq!(
            (price.amount, price.base_quantity),
            (dec!(3333.33), Some(dec!(10000)))
        );
    }

    /// What the receiver does (PEPPOL-EN16931-R120), over many made-up lines with a price that was
    /// rounded for print. The generator is fixed, so a failure repeats.
    #[test]
    fn every_line_can_be_recalculated_by_the_receiver() {
        let mut seed: u64 = 0x9e37_79b9_7f4a_7c15;
        let mut next = |below: u64| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed % below
        };
        let mut whole_quantity = 0;
        for _ in 0..20_000 {
            let quantity = Decimal::new(next(10_u64.pow(9)) as i64 + 1, next(9) as u32);
            let exact = Decimal::new(next(10_u64.pow(9)) as i64, 6);
            let round =
                |d: Decimal, n| d.round_dp_with_strategy(n, RoundingStrategy::MidpointAwayFromZero);
            let line = line(quantity, round(exact, 4), round(exact * quantity, 2));
            let price = line.price();
            let base = price.base_quantity.unwrap_or(Decimal::ONE);
            whole_quantity += usize::from(price.base_quantity.is_some());
            let recalculated = quantity * (price.amount / base);
            assert!(
                (recalculated - line.net_total).abs() <= dec!(0.02),
                "{line:?} gives {recalculated}"
            );
        }
        assert!((1..20_000).contains(&whole_quantity), "both cases are met");
    }
}
