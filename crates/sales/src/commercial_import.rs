//! Shared cell validation and totals for cutover sales imports.
use std::collections::HashMap;

use chrono::{Datelike, NaiveDate};
use rust_decimal::{Decimal, RoundingStrategy};
use tradocraft_core::import::{CellValue, Cells, Row};
use tradocraft_pricing::PricedLine;

pub(crate) const MONEY_LIMIT: i64 = 10_000_000_000_000_000;
pub(crate) const UNIT_LIMIT: i64 = 100_000_000_000_000;

#[derive(Default)]
pub(crate) struct RunningTotals {
    pub(crate) subtotal: Decimal,
    pub(crate) vat_total: Decimal,
    bases: HashMap<Decimal, Decimal>,
}
impl RunningTotals {
    pub(crate) fn add_line(&mut self, line: &PricedLine) {
        let base = self.bases.entry(line.vat_rate).or_default();
        let vat = |base: Decimal| {
            (base * line.vat_rate / Decimal::ONE_HUNDRED)
                .round_dp_with_strategy(2, RoundingStrategy::MidpointAwayFromZero)
        };
        let old_vat = vat(*base);
        *base += line.line_total;
        self.vat_total += vat(*base) - old_vat;
        self.subtotal += line.line_total;
    }
}

pub(crate) fn positive_position(key: &str) -> Option<i32> {
    key.parse::<i32>().ok().filter(|n| *n > 0)
}

pub(crate) fn required_text(cells: &mut Cells<'_>, name: &str) -> String {
    cells.trimmed(name).value().unwrap_or_else(|| {
        cells.error(Some(name), "A value is required.");
        String::new()
    })
}

pub(crate) fn amount(cells: &mut Cells<'_>, name: &str, scale: u32, limit: Decimal) -> Decimal {
    let count = cells.error_count();
    match cells.decimal(name).value() {
        Some(value) if value.normalize().scale() <= scale && value.abs() < limit => value,
        Some(_) => {
            cells.error(
                Some(name),
                format!("Use a number within range with at most {scale} decimal places."),
            );
            Decimal::ZERO
        }
        None => {
            if !cells.failed_since(count, name) {
                cells.error(Some(name), "A value is required.");
            }
            Decimal::ZERO
        }
    }
}

pub(crate) fn date_cell(row: &Row, cells: &mut Cells<'_>, column: &str) -> NaiveDate {
    match row.value(column) {
        Some(CellValue::Date(date)) => Some(*date),
        // A time without a date is read as one in 1899.
        Some(CellValue::DateTime(date)) if date.year() >= 1900 => Some(date.date()),
        _ => cells
            .trimmed(column)
            .value()
            .and_then(|date| NaiveDate::parse_from_str(&date, "%Y-%m-%d").ok()),
    }
    .unwrap_or_else(|| {
        cells.error(Some(column), "Use a date in YYYY-MM-DD format.");
        tradocraft_core::today()
    })
}

pub(crate) fn currency_cell(cells: &mut Cells<'_>) -> String {
    let currency = required_text(cells, "currency").to_ascii_uppercase();
    if currency.len() != 3 || !currency.bytes().all(|c| c.is_ascii_uppercase()) {
        cells.error(Some("currency"), "Use a three-letter currency code.");
    }
    currency
}

pub(crate) fn vat_regime_cell(cells: &mut Cells<'_>) -> String {
    let vat_regime = cells
        .trimmed("vat_regime")
        .value()
        .unwrap_or_else(|| "domestic".into());
    if ![
        "domestic",
        "domestic_reverse_charge",
        "intra_eu",
        "outside_eu",
    ]
    .contains(&vat_regime.as_str())
    {
        cells.error(Some("vat_regime"), "Use a supported VAT regime.");
    }
    vat_regime
}

pub(crate) fn vat_rate_cell(cells: &mut Cells<'_>, vat_regime: &str) -> Decimal {
    let vat_rate = amount(cells, "vat_rate", 2, Decimal::from(1000));
    if !(Decimal::ZERO..=Decimal::ONE_HUNDRED).contains(&vat_rate)
        || (vat_regime != "domestic" && vat_rate != Decimal::ZERO)
    {
        cells.error(
            Some("vat_rate"),
            "Use a rate between 0 and 100, or 0 for a non-domestic VAT regime.",
        );
    }
    vat_rate
}
