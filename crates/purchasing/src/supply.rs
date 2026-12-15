//! The supply terms of products for the configurator catalogue (ADR 0112, section 4): who
//! supplies each product and on which terms, with the purchase price only when asked for.

use std::collections::HashMap;

use chrono::NaiveDate;
use rust_decimal::Decimal;
use sqlx::{FromRow, PgConnection};
use uuid::Uuid;

use tradocraft_core::error::AppResult;

use crate::supplier_prices::{list_price, net_price, PriceRow};

/// What a supplier's price list says about one product.
#[derive(Debug, Clone, PartialEq)]
pub struct SupplyTerms {
    /// The supplier's code, or its name when it has no code.
    pub supplier: String,
    /// The supplier's code for the product.
    pub supplier_code: String,
    pub lead_time_days: i32,
    pub moq: Decimal,
    pub order_multiple: Option<Decimal>,
    pub price_on_request: bool,
    pub price_is_indicative: bool,
    pub non_discountable: bool,
    /// The purchase price; None unless prices were asked for.
    pub price: Option<SupplyPrice>,
}

/// The purchase price of the minimum order quantity on a date.
#[derive(Debug, Clone, PartialEq)]
pub struct SupplyPrice {
    pub currency: String,
    /// None for a product priced on request or without a price on the date.
    pub list: Option<Decimal>,
    /// The list price less the supplier's discount.
    pub net: Option<Decimal>,
}

#[derive(FromRow)]
struct Row {
    id: Uuid,
    product_id: Uuid,
    supplier: String,
    supplier_product_code: String,
    lead_time_days: i32,
    moq: Decimal,
    order_multiple: Option<Decimal>,
    price_on_request: bool,
    price_is_indicative: bool,
    non_discountable: bool,
    currency: String,
    discount_percent: Decimal,
}

#[derive(FromRow)]
struct Price {
    supplier_product_id: Uuid,
    valid_from: NaiveDate,
    min_quantity: Decimal,
    unit_price: Decimal,
}

/// The supply terms of every product of the company that somebody supplies: per product id, the
/// preferred supplier product first, then by supplier code. With `prices_on`, each carries the
/// price of its minimum order quantity on that date.
pub async fn by_product(
    conn: &mut PgConnection,
    company_id: Uuid,
    prices_on: Option<NaiveDate>,
) -> AppResult<HashMap<Uuid, Vec<SupplyTerms>>> {
    let rows: Vec<Row> = sqlx::query_as(
        "SELECT sp.id, sp.product_id,
                CASE WHEN s.code <> '' THEN s.code ELSE s.name END AS supplier,
                sp.supplier_product_code, sp.lead_time_days, sp.moq, sp.order_multiple,
                sp.price_on_request, sp.price_is_indicative, sp.non_discountable, sp.currency,
                s.discount_percent
         FROM purchasing.supplier_products sp
         JOIN purchasing.suppliers s ON s.id = sp.supplier_id
         WHERE sp.company_id = $1
         ORDER BY sp.is_preferred DESC, s.code, s.name, sp.id",
    )
    .bind(company_id)
    .fetch_all(&mut *conn)
    .await?;

    let mut prices: HashMap<Uuid, Vec<PriceRow>> = HashMap::new();
    if let Some(date) = prices_on {
        let found: Vec<Price> = sqlx::query_as(
            "SELECT supplier_product_id, valid_from, min_quantity, unit_price
             FROM purchasing.supplier_prices WHERE company_id = $1 AND valid_from <= $2",
        )
        .bind(company_id)
        .bind(date)
        .fetch_all(&mut *conn)
        .await?;
        for p in found {
            prices
                .entry(p.supplier_product_id)
                .or_default()
                .push(PriceRow {
                    valid_from: p.valid_from,
                    min_quantity: p.min_quantity,
                    unit_price: p.unit_price,
                });
        }
    }

    let mut out: HashMap<Uuid, Vec<SupplyTerms>> = HashMap::new();
    for r in rows {
        let price = prices_on.map(|date| {
            let list = (!r.price_on_request)
                .then(|| prices.get(&r.id))
                .flatten()
                .and_then(|set| list_price(set, r.moq, date))
                .map(|p| p.unit_price);
            SupplyPrice {
                currency: r.currency.clone(),
                list: list.map(|l| l.normalize()),
                net: list.map(|l| net_price(l, r.discount_percent, r.non_discountable).normalize()),
            }
        });
        out.entry(r.product_id).or_default().push(SupplyTerms {
            supplier: r.supplier,
            supplier_code: r.supplier_product_code,
            lead_time_days: r.lead_time_days,
            moq: r.moq.normalize(),
            order_multiple: r.order_multiple.map(|m| m.normalize()),
            price_on_request: r.price_on_request,
            price_is_indicative: r.price_is_indicative,
            non_discountable: r.non_discountable,
            price,
        });
    }
    Ok(out)
}
