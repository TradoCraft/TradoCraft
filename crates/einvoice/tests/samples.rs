//! Writes one document of each kind and compares it with `samples/`. The official Peppol rules are
//! run over those files by `scripts/validate-einvoices`, so they must be what the code writes.
//!
//! After an intended change: `UPDATE_SAMPLES=1 cargo test -p tradocraft-einvoice`, then run the
//! script. All companies, numbers and accounts are made up.

use std::path::Path;

use chrono::NaiveDate;
use rust_decimal::{Decimal, RoundingStrategy};
use rust_decimal_macros::dec;
use tradocraft_einvoice::{
    check, to_ubl, Address, CreditTransfer, Delivery, Document, Exemption, Identifier, Kind, Line,
    Party, PrecedingInvoice, Problem, TaxCurrency, VatCategory,
};

fn date(month: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, month, day).unwrap()
}

fn address(street: &str, postal_code: &str, city: &str, country_code: &str) -> Address {
    Address {
        street: street.into(),
        postal_code: postal_code.into(),
        city: city.into(),
        country_code: country_code.into(),
    }
}

fn belgian(name: &str, vat_number: &str, address: Address) -> Party {
    let id = Identifier::from_belgian_vat(vat_number);
    assert!(id.is_some(), "{vat_number} has wrong check digits");
    Party {
        name: name.into(),
        address,
        vat_number: Some(vat_number.into()),
        legal_id: id.clone(),
        endpoint: id,
    }
}

fn foreign(name: &str, vat_number: Option<&str>, endpoint: Identifier, address: Address) -> Party {
    Party {
        name: name.into(),
        address,
        vat_number: vat_number.map(Into::into),
        legal_id: None,
        endpoint: Some(endpoint),
    }
}

fn line(code: &str, text: &str, quantity: Decimal, unit: &str, price: Decimal) -> Line {
    Line {
        product_code: Some(code.into()),
        description: text.into(),
        quantity,
        unit_code: unit.into(),
        net_unit_price: price,
        net_total: money(quantity * price),
        vat_total: Decimal::ZERO,
        vat: VatCategory::Standard(dec!(21)),
    }
}

fn money(amount: Decimal) -> Decimal {
    amount.round_dp_with_strategy(2, RoundingStrategy::MidpointAwayFromZero)
}

fn conveyor() -> Line {
    line(
        "CB-1200",
        "Conveyor belt 1200 mm",
        dec!(2),
        "C62",
        dec!(1249.95),
    )
}

/// An ordinary Belgian invoice; the other samples change what matters to them.
fn invoice(lines: Vec<Line>) -> Document {
    let mut document = Document {
        kind: Kind::Invoice,
        number: "INV-2026-000042".into(),
        issue_date: date(12, 21),
        due_date: Some(date(12, 21) + chrono::Days::new(30)),
        currency: "EUR".into(),
        note: None,
        buyer_reference: None,
        purchase_order: Some("PO-7781".into()),
        sales_order: Some("SO-2026-0107".into()),
        preceding_invoice: None,
        seller: belgian(
            "TradoCraft Demo NV",
            "BE0123456749",
            address("Voorbeeldstraat 1", "9000", "Gent", "BE"),
        ),
        buyer: belgian(
            "Alpha Machines BV",
            "BE 0987.654.394",
            address("Teststraat 10", "2000", "Antwerpen", "BE"),
        ),
        delivery: Some(Delivery {
            date: date(12, 18),
            name: Some("Alpha Machines, magazijn".into()),
            address: address("Kaai 5", "2030", "Antwerpen", "BE"),
        }),
        payment: Some(CreditTransfer {
            iban: "BE68 5390 0754 7034".into(),
            reference: Some("INV-2026-000042".into()),
        }),
        exemption: None,
        tax_currency: None,
        lines,
        net_total: Decimal::ZERO,
        vat_total: Decimal::ZERO,
        gross_total: Decimal::ZERO,
    };
    add_up(&mut document);
    document
}

/// VAT per rate, spread over the lines, as `tradocraft_finance::billing` does it.
fn add_up(document: &mut Document) {
    let mut bases: Vec<(VatCategory, Decimal)> = Vec::new();
    for line in &mut document.lines {
        let index = match bases.iter().position(|(vat, _)| *vat == line.vat) {
            Some(index) => index,
            None => {
                bases.push((line.vat, Decimal::ZERO));
                bases.len() - 1
            }
        };
        let base = &mut bases[index].1;
        let tax = |net: Decimal| money(net * line.vat.rate() / Decimal::ONE_HUNDRED);
        let before = tax(*base);
        *base += line.net_total;
        line.vat_total = tax(*base) - before;
    }
    totals(document);
}

fn totals(document: &mut Document) {
    document.net_total = document.lines.iter().map(|l| l.net_total).sum();
    document.vat_total = document.lines.iter().map(|l| l.vat_total).sum();
    document.gross_total = document.net_total + document.vat_total;
}

fn taxed_as(vat: VatCategory) -> Document {
    let mut line = conveyor();
    line.vat = vat;
    invoice(vec![line])
}

fn credit_note(lines: Vec<Line>) -> Document {
    Document {
        kind: Kind::CreditNote,
        number: "CN-2026-000003".into(),
        due_date: None,
        note: Some("Damaged in transport".into()),
        preceding_invoice: Some(PrecedingInvoice {
            number: "INV-2026-000042".into(),
            issue_date: Some(date(12, 21)),
        }),
        payment: None,
        ..invoice(lines)
    }
}

fn samples() -> Vec<(&'static str, Document)> {
    let dutch = foreign(
        "Beta Techniek B.V.",
        Some("NL123456782B90"),
        Identifier::new("9944", "NL123456782B90"),
        address("Voorbeeldlaan 3", "3011 AA", "Rotterdam", "NL"),
    );

    let mixed_rates = invoice(vec![
        conveyor(),
        Line {
            vat: VatCategory::Standard(dec!(6)),
            ..line("BK-01", "Manual, printed", dec!(3), "C62", dec!(19.99))
        },
        Line {
            vat: VatCategory::ZeroRated,
            ..line("MG-01", "Trade journal", dec!(1), "C62", dec!(8.50))
        },
        line("CA-RS485", "Cable RS-485", dec!(12.5), "MTR", dec!(1.3333)),
    ]);

    let mut special_characters = invoice(vec![Line {
        product_code: Some("A&B<1>".into()),
        ..line(
            "",
            "Sensor \"IR\" <5 mm & 4-20 mA, Ø 12\u{7}\r\nIncl. bevestiging für Schiene — 日本",
            dec!(4),
            "C62",
            dec!(37.25),
        )
    }]);
    special_characters.buyer.name = "Müller & Zonen <Gent>".into();
    special_characters.note = Some("  Levering \u{0}via poort 2\r\nBel vooraf  ".into());
    special_characters.purchase_order = None;

    // One line of 10 000 pieces at 0.333333, of which 7 500 were delivered.
    let partial_delivery = invoice(vec![Line {
        net_total: dec!(2500.00),
        ..line("WS-M8", "Washer M8", dec!(7500), "C62", dec!(0.3333))
    }]);

    let mut intra_eu = taxed_as(VatCategory::IntraCommunity);
    intra_eu.buyer = dutch.clone();
    intra_eu.delivery = Some(Delivery {
        date: date(12, 18),
        name: None,
        address: address("Voorbeeldlaan 3", "3011 AA", "Rotterdam", "NL"),
    });

    let mut greek = intra_eu.clone();
    greek.buyer = foreign(
        "Gamma A.E.",
        Some("EL123456783"),
        Identifier::new("9933", "EL123456783"),
        address("Odos 1", "105 57", "Athina", "GR"),
    );
    if let Some(delivery) = &mut greek.delivery {
        delivery.address = greek.buyer.address.clone();
    }

    let mut export = taxed_as(VatCategory::Export);
    export.buyer = foreign(
        "Delta Ltd",
        None,
        Identifier::new("0088", "5412345000013"),
        address("Example Road 7", "LS1 1AA", "Leeds", "GB"),
    );
    export.delivery = None;

    let mut exempt = taxed_as(VatCategory::Exempt);
    exempt.exemption = Some(Exemption {
        code: Some("VATEX-EU-132".into()),
        text: Some("Exempt under article 132 of Directive 2006/112/EC".into()),
    });

    let mut foreign_currency = invoice(vec![conveyor()]);
    foreign_currency.currency = "USD".into();
    foreign_currency.tax_currency = Some(TaxCurrency {
        currency: "EUR".into(),
        vat_total: dec!(448.70),
    });

    // Half of the first line for a typed amount, and a share of the VAT per line that is one cent
    // away from the VAT on the sum.
    let mut partial_credit = credit_note(vec![
        Line {
            net_unit_price: dec!(33.3333),
            net_total: dec!(100.00),
            vat_total: dec!(21.00),
            ..line("CB-1200", "Conveyor belt 1200 mm", dec!(3), "C62", dec!(1))
        },
        Line {
            net_total: dec!(0.07),
            vat_total: dec!(0.02),
            ..line("WS-M8", "Washer M8", dec!(0.21), "C62", dec!(0.3333))
        },
    ]);
    partial_credit.lines[1].vat_total = dec!(0.02);
    totals(&mut partial_credit);

    vec![
        ("invoice-domestic", invoice(vec![conveyor()])),
        ("invoice-mixed-rates", mixed_rates),
        ("invoice-special-characters", special_characters),
        ("invoice-partial-delivery", partial_delivery),
        (
            "invoice-reverse-charge",
            taxed_as(VatCategory::ReverseCharge),
        ),
        ("invoice-intra-eu", intra_eu),
        ("invoice-intra-eu-greece", greek),
        ("invoice-export", export),
        ("invoice-exempt", exempt),
        ("invoice-foreign-currency", foreign_currency),
        ("credit-note-full", credit_note(vec![conveyor()])),
        ("credit-note-partial", partial_credit),
    ]
}

#[test]
fn samples_are_what_the_code_writes() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("samples");
    let update = std::env::var_os("UPDATE_SAMPLES").is_some();
    let mut names = Vec::new();
    for (name, document) in samples() {
        let xml = to_ubl(&document).unwrap_or_else(|problems| panic!("{name}: {problems:?}"));
        let path = dir.join(format!("{name}.xml"));
        if update {
            std::fs::write(&path, format!("{xml}\n")).unwrap();
        }
        // Git may have checked the file out with Windows line ends.
        let stored = std::fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
            .replace("\r\n", "\n");
        assert_eq!(stored.trim_end(), xml, "{name}: run with UPDATE_SAMPLES=1");
        names.push(format!("{name}.xml"));
    }
    let mut files: Vec<String> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    files.sort();
    names.sort();
    assert_eq!(files, names, "samples/ holds exactly the samples");
}

#[test]
fn text_is_escaped_and_control_characters_are_left_out() {
    let (_, document) = samples()
        .into_iter()
        .find(|(name, _)| *name == "invoice-special-characters")
        .unwrap();
    let xml = to_ubl(&document).unwrap();
    assert!(xml.contains("Müller &amp; Zonen &lt;Gent&gt;"));
    assert!(xml.contains("Levering via poort 2\nBel vooraf</cbc:Note>"));
    assert!(xml.contains("<cbc:ID>NA</cbc:ID>"));
    assert!(!xml.contains(['\0', '\u{7}', '\r']));
}

#[test]
fn a_credit_note_has_no_due_date() {
    let mut document = credit_note(vec![conveyor()]);
    document.due_date = Some(date(12, 31));
    let xml = to_ubl(&document).unwrap();
    assert!(xml.contains("<CreditNote "));
    assert!(!xml.contains("DueDate"));
}

/// Checks that breaking the ordinary invoice in one way gives exactly these problems.
fn breaks(change: impl FnOnce(&mut Document), expected: &[Problem]) {
    let mut document = invoice(vec![conveyor()]);
    change(&mut document);
    assert_eq!(check(&document), expected);
    assert_eq!(to_ubl(&document).is_err(), !expected.is_empty());
}

#[test]
fn an_ordinary_invoice_has_no_problems() {
    breaks(|_| {}, &[]);
}

#[test]
fn missing_document_fields() {
    breaks(|d| d.number = " ".into(), &[Problem::NumberMissing]);
    breaks(
        |d| d.currency = "eur".into(),
        &[Problem::CurrencyInvalid("eur".into())],
    );
    breaks(
        |d| (d.purchase_order, d.sales_order) = (Some("  ".into()), None),
        &[Problem::ReferenceMissing],
    );
    breaks(
        |d| (d.purchase_order, d.sales_order, d.buyer_reference) = (None, None, Some("x".into())),
        &[],
    );
    breaks(
        |d| d.kind = Kind::CreditNote,
        &[Problem::PrecedingInvoiceMissing],
    );
    breaks(|d| d.lines.clear(), &[Problem::NoLines]);
}

#[test]
fn incomplete_parties() {
    breaks(|d| d.seller.name.clear(), &[Problem::SellerNameMissing]);
    breaks(
        |d| d.seller.vat_number = None,
        &[Problem::SellerVatNumberMissing],
    );
    breaks(
        |d| d.seller.endpoint = None,
        &[Problem::SellerEndpointMissing],
    );
    breaks(
        |d| d.buyer.address.country_code = "Belgium".into(),
        &[Problem::BuyerCountryInvalid],
    );
    breaks(
        |d| d.buyer.vat_number = Some("0987654394".into()),
        &[Problem::BuyerVatNumberInvalid("0987654394".into())],
    );
    breaks(
        |d| d.buyer.endpoint = Some(Identifier::new("0208", "0987654395")),
        &[Problem::BuyerEndpointInvalid("0208:0987654395".into())],
    );
    // A private customer or an association without a VAT number can get an ordinary invoice.
    breaks(|d| d.buyer.vat_number = None, &[]);
    breaks(
        |d| {
            d.buyer.vat_number = None;
            d.lines[0].vat = VatCategory::ReverseCharge;
            add_up(d);
        },
        &[Problem::BuyerVatNumberMissing],
    );
}

#[test]
fn details_the_vat_treatment_needs() {
    breaks(
        |d| {
            d.delivery = None;
            d.lines[0].vat = VatCategory::IntraCommunity;
            add_up(d);
        },
        &[Problem::DeliveryMissing],
    );
    breaks(
        |d| {
            d.lines[0].vat = VatCategory::Exempt;
            d.exemption = Some(Exemption::default());
            add_up(d);
        },
        &[Problem::ExemptionReasonMissing],
    );
    breaks(
        |d| {
            d.tax_currency = Some(TaxCurrency {
                currency: "EUR".into(),
                vat_total: dec!(1),
            });
        },
        &[Problem::TaxCurrencyInvalid],
    );
    breaks(
        |d| d.payment.as_mut().unwrap().iban = "BE00".into(),
        &[Problem::IbanInvalid("BE00".into())],
    );
}

#[test]
fn wrong_lines_are_named_by_their_number() {
    breaks(
        |d| {
            d.lines.push(line("X", " ", dec!(1), "pcs", dec!(1)));
            add_up(d);
        },
        &[
            Problem::LineDescriptionMissing { line: 2 },
            Problem::LineUnitInvalid {
                line: 2,
                code: "pcs".into(),
            },
        ],
    );
    breaks(
        |d| d.lines[0].quantity = Decimal::ZERO,
        &[Problem::LineQuantityInvalid { line: 1 }],
    );
    breaks(
        |d| {
            d.lines[0].net_total = dec!(10.005);
            add_up(d);
        },
        &[Problem::LineAmountInvalid { line: 1 }],
    );
    breaks(
        |d| {
            d.lines[0].vat = VatCategory::Standard(Decimal::ZERO);
            add_up(d);
        },
        &[Problem::LineVatRateInvalid { line: 1 }],
    );
    // Too large to calculate with.
    breaks(
        |d| d.lines[0].vat = VatCategory::Standard(Decimal::MAX),
        &[Problem::LineVatRateInvalid { line: 1 }],
    );
    breaks(
        |d| d.lines[0].vat = VatCategory::ReverseCharge,
        &[Problem::LineVatNotAllowed { line: 1 }],
    );
}

#[test]
fn amounts_that_do_not_add_up() {
    breaks(|d| d.gross_total += dec!(0.01), &[Problem::TotalsMismatch]);
    breaks(
        |d| {
            d.lines[0].vat_total += dec!(1);
            totals(d);
        },
        &[Problem::VatMismatch {
            rate: dec!(21),
            expected: dec!(524.98),
            actual: dec!(525.98),
        }],
    );
    // Within what the rules allow for the rounding of partial credits.
    breaks(
        |d| {
            d.lines[0].vat_total += dec!(0.99);
            totals(d);
        },
        &[],
    );
}
