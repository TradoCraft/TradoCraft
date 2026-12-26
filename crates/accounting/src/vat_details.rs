//! The VAT figures of the entries of invoices and credit notes (ADR 0151): base and VAT per regime,
//! rate and kind of supply. VAT returns and listings are made from them.

use rust_decimal::{Decimal, RoundingStrategy};
use sqlx::PgConnection;
use tradocraft_core::{new_id, AppResult};
use uuid::Uuid;

/// What is bought or sold, as a VAT return tells it apart: goods to sell or use in production,
/// other goods, services, investment goods. Sales have only goods and services.
pub const NATURES: [&str; 4] = ["goods", "other_goods", "services", "investment"];

/// One row of an entry, in the company currency. Also a credit note has positive amounts.
#[derive(Debug, Clone, PartialEq)]
pub struct VatDetail {
    pub vat_regime: String,
    /// The rate charged; for a purchase without VAT, that of the VAT the company owes itself.
    pub vat_rate: Decimal,
    pub nature: String,
    pub base: Decimal,
    pub vat: Decimal,
}

/// Splits an amount in proportion to the shares. The last share takes what rounding leaves.
pub fn split(amount: Decimal, shares: &[Decimal]) -> Vec<Decimal> {
    let total: Decimal = shares.iter().sum();
    let mut left = amount;
    let mut out: Vec<Decimal> = shares
        .iter()
        .map(|s| {
            let part = if total.is_zero() {
                Decimal::ZERO
            } else {
                (amount * s / total)
                    .round_dp_with_strategy(2, RoundingStrategy::MidpointAwayFromZero)
            };
            left -= part;
            part
        })
        .collect();
    if let Some(last) = out.last_mut() {
        *last += left;
    }
    out
}

/// Keeps the figures of an entry that was just posted for a document. Zero ones too: they tell a
/// document that is worth nothing from an entry whose figures are missing.
#[allow(clippy::too_many_arguments)]
pub async fn record_vat(
    conn: &mut PgConnection,
    company_id: Uuid,
    entry_id: Uuid,
    direction: &str,
    credit_note: bool,
    partner_id: Uuid,
    details: &[VatDetail],
) -> AppResult<()> {
    // Posting a document again gives the entry it already has.
    let known: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM accounting.vat_details
                         WHERE company_id = $1 AND entry_id = $2)",
    )
    .bind(company_id)
    .bind(entry_id)
    .fetch_one(&mut *conn)
    .await?;
    if known {
        return Ok(());
    }
    for d in details {
        sqlx::query(
            "INSERT INTO accounting.vat_details
                 (id, company_id, entry_id, direction, credit_note, vat_regime, vat_rate, nature,
                  partner_id, base, vat)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)",
        )
        .bind(new_id())
        .bind(company_id)
        .bind(entry_id)
        .bind(direction)
        .bind(credit_note)
        .bind(&d.vat_regime)
        .bind(d.vat_rate)
        .bind(&d.nature)
        .bind(partner_id)
        .bind(d.base)
        .bind(d.vat)
        .execute(&mut *conn)
        .await?;
    }
    Ok(())
}

/// Gives an entry that takes another one back its figures with the opposite sign.
pub async fn take_vat_back(
    conn: &mut PgConnection,
    company_id: Uuid,
    entry_id: Uuid,
    original: Uuid,
) -> AppResult<()> {
    sqlx::query(
        "INSERT INTO accounting.vat_details
             (id, company_id, entry_id, direction, credit_note, vat_regime, vat_rate, nature,
              partner_id, base, vat)
         SELECT gen_random_uuid(), company_id, $2, direction, credit_note, vat_regime, vat_rate,
                nature, partner_id, -base, -vat
           FROM accounting.vat_details WHERE company_id = $1 AND entry_id = $3
            AND NOT EXISTS (SELECT 1 FROM accounting.vat_details
                             WHERE company_id = $1 AND entry_id = $2)",
    )
    .bind(company_id)
    .bind(entry_id)
    .bind(original)
    .execute(conn)
    .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    #[test]
    fn a_split_adds_up() {
        assert_eq!(
            split(dec!(10), &[dec!(1), dec!(1), dec!(1)]),
            [dec!(3.33), dec!(3.33), dec!(3.34)]
        );
        assert_eq!(split(dec!(5), &[dec!(0)]), [dec!(5)]);
        assert!(split(dec!(0), &[]).is_empty());
    }
}
