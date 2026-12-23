//! Writes one payment file per version and compares it with `samples/`. The ISO 20022 schemas are
//! run over those files by `scripts/validate-payment-files`, so they must be what the code writes.
//!
//! After an intended change: `UPDATE_SAMPLES=1 cargo test -p tradocraft-bankfiles`, then run the
//! script. All companies and accounts are made up.

use std::path::Path;

use chrono::NaiveDate;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use tradocraft_bankfiles::pain::{write, Order, Party, Payment, Version};

fn party(name: &str, iban: &str, bic: &str) -> Party {
    Party {
        name: name.into(),
        iban: iban.into(),
        bic: bic.into(),
    }
}

fn payment(n: u32, amount: Decimal, creditor: Party, reference: &str) -> Payment {
    Payment {
        end_to_end_id: format!("PR2027-00012-1A2B3C4D-{n}"),
        amount,
        creditor,
        reference: reference.into(),
        structured: tradocraft_bankfiles::reference::is_valid(
            &tradocraft_bankfiles::reference::normalize(reference),
        ),
    }
}

fn order(bic: &str) -> Order {
    Order {
        message_id: "PR2027-00012-1A2B3C4D".into(),
        created: NaiveDate::from_ymd_opt(2027, 4, 21)
            .unwrap()
            .and_hms_opt(14, 5, 9)
            .unwrap(),
        execution_date: NaiveDate::from_ymd_opt(2027, 4, 23).unwrap(),
        category: Some("SUPP".into()),
        debtor: party("Voorbeeld & Zonen BV", "BE68539007547034", bic),
        payments: vec![
            // A Belgian structured communication, as it is printed.
            payment(
                1,
                dec!(1210),
                party("Leverancier NV", "BE71096123456769", "GKCCBEBB"),
                "+++090/9337/55493+++",
            ),
            // An international creditor reference, to a bank whose BIC is not known.
            payment(
                2,
                dec!(99.9),
                party("Müller Fahrräder GmbH", "DE89370400440532013000", ""),
                "RF18 5390 0754 7034",
            ),
            // Words.
            payment(
                3,
                dec!(0.01),
                party("L'Atelier <Été>", "FR1420041010050500013M02606", ""),
                "Facture 2027/77 & 78",
            ),
            payment(
                4,
                dec!(5),
                party("Zonder mededeling", "NL91ABNA0417164300", ""),
                "",
            ),
        ],
    }
}

#[test]
fn the_samples_are_what_is_written() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("samples");
    for version in Version::ALL {
        for (name, bic) in [("with-bic", "GKCCBEBB"), ("without-bic", "")] {
            let xml = write(&order(bic), version).unwrap();
            let path = folder.join(format!("{}-{name}.xml", version.as_str()));
            if std::env::var_os("UPDATE_SAMPLES").is_some() {
                std::fs::create_dir_all(&folder).unwrap();
                std::fs::write(&path, &xml).unwrap();
            }
            let sample = std::fs::read_to_string(&path).unwrap_or_default();
            assert_eq!(xml, sample, "{}", path.display());
        }
    }
}
