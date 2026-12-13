//! Sales prices from supplier catalogues (ADR 0110, section 6).
//!
//! Per price zone an administrator sets the percentage added to a supplier's net price: one
//! markup for every supplier and, where needed, another for a single supplier. From these the
//! zone prices of the products are proposed and, once confirmed, stored as ordinary dated zone
//! prices. Nothing is derived on its own: a new supplier catalogue changes no sales price until
//! somebody applies the proposal.
//!
//! The base of a product is the net price of its preferred supplier at the minimum order
//! quantity on the start date: the list price less the supplier's discount.

use std::collections::HashMap;

use chrono::NaiveDate;
use rust_decimal::{Decimal, RoundingStrategy};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgConnection};
use tradocraft_core::{audit, new_id, AppError, AppResult, CurrentUser};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::supplier_prices::{list_price, net_price, PriceRow};

/// The markup of one supplier in a zone.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, FromRow, ToSchema)]
pub struct SupplierMarkup {
    pub supplier_id: Uuid,
    /// The percentage added to the supplier's net price.
    #[schema(value_type = String, example = "35")]
    pub markup_percent: Decimal,
}

/// The markups of a price zone on supplier prices.
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct ZoneMarkups {
    /// The percentage added to the net price of every supplier without a markup of its own.
    /// None: only the suppliers listed are used.
    #[schema(value_type = Option<String>, example = "40")]
    pub default_percent: Option<Decimal>,
    pub suppliers: Vec<SupplierMarkup>,
}

/// Replaces the markups of a zone.
#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct ZoneMarkupsInput {
    #[serde(default)]
    #[schema(value_type = Option<String>, example = "40")]
    pub default_percent: Option<Decimal>,
    #[serde(default)]
    pub suppliers: Vec<SupplierMarkup>,
}

/// What happens to the zone price of one product.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ProposalStatus {
    /// The product has no zone price on the start date yet.
    New,
    /// The proposed price differs from the zone price in effect on the start date.
    Change,
    /// The proposed price is the zone price in effect on the start date.
    Unchanged,
    /// The zone already has a different price starting on the start date that is in effect and
    /// can no longer be edited.
    Fixed,
    /// The supplier prices the product on request.
    PriceOnRequest,
    /// The supplier has no list price for the product on the start date.
    NoPrice,
    /// The supplier's price is in another currency than the company's.
    Currency,
}

impl ProposalStatus {
    /// Whether applying the proposal writes a zone price.
    pub fn writes(self) -> bool {
        matches!(self, ProposalStatus::New | ProposalStatus::Change)
    }
}

/// The proposed zone price of one product.
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct PriceProposal {
    pub product_id: Uuid,
    pub product_code: String,
    pub product_name: String,
    /// The preferred supplier of the product.
    pub supplier_id: Uuid,
    pub supplier_name: String,
    /// The supplier's price after its discount; none when the status says why.
    #[schema(value_type = Option<String>)]
    pub net_price: Option<Decimal>,
    /// The supplier's list price is a guide only.
    pub price_is_indicative: bool,
    #[schema(value_type = String)]
    pub markup_percent: Decimal,
    #[schema(value_type = Option<String>)]
    pub proposed_price: Option<Decimal>,
    /// The zone price in effect on the start date.
    #[schema(value_type = Option<String>)]
    pub current_price: Option<Decimal>,
    pub status: ProposalStatus,
}

/// The proposal for a zone and a start date.
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct ZonePriceProposal {
    pub valid_from: NaiveDate,
    /// The rounding step used: the zone's, or 0.01.
    #[schema(value_type = String)]
    pub rounding: Decimal,
    pub lines: Vec<PriceProposal>,
}

/// Which proposed prices to store.
#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct ApplyProposalInput {
    /// Default: today. Not before today.
    #[serde(default)]
    pub valid_from: Option<NaiveDate>,
    /// Only these products; none: every product of the proposal.
    #[serde(default)]
    pub product_ids: Option<Vec<Uuid>>,
    /// Also store prices derived from indicative supplier prices. Default: false.
    #[serde(default)]
    pub include_indicative: bool,
}

/// What applying a proposal did.
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct AppliedProposal {
    pub valid_from: NaiveDate,
    /// Zone prices added or, for a price that had not started yet, corrected.
    pub written: i64,
    /// Products of the proposal that kept their price.
    pub skipped: i64,
}

fn check_percent(p: Decimal) -> AppResult<Decimal> {
    if p <= Decimal::from(-100) || p > Decimal::from(10_000) || p.round_dp(2) != p {
        return Err(AppError::Validation(
            "a markup is a percentage above -100 and at most 10000, with two decimals".into(),
        ));
    }
    Ok(p)
}

/// The net price plus the markup, rounded to the nearest multiple of `step`, half away from zero.
pub fn marked_up(net: Decimal, markup_percent: Decimal, step: Decimal) -> Decimal {
    let raw = net * (Decimal::ONE_HUNDRED + markup_percent) / Decimal::ONE_HUNDRED;
    ((raw / step).round_dp_with_strategy(0, RoundingStrategy::MidpointAwayFromZero) * step)
        .round_dp(4)
        .normalize()
}

/// The zone's rounding step, or 0.01. Errors when the zone is not the company's.
async fn zone_step(conn: &mut PgConnection, company_id: Uuid, zone_id: Uuid) -> AppResult<Decimal> {
    let rounding: Option<Option<String>> = sqlx::query_scalar(
        "SELECT default_rounding FROM pricing.price_zones WHERE id = $1 AND company_id = $2",
    )
    .bind(zone_id)
    .bind(company_id)
    .fetch_optional(&mut *conn)
    .await?;
    let rounding = rounding.ok_or(AppError::NotFound("price zone"))?;
    Ok(rounding
        .and_then(|r| r.parse::<Decimal>().ok())
        .filter(|s| *s > Decimal::ZERO)
        .unwrap_or(Decimal::new(1, 2)))
}

/// The markups of a zone.
pub async fn get(
    conn: &mut PgConnection,
    company_id: Uuid,
    zone_id: Uuid,
) -> AppResult<ZoneMarkups> {
    zone_step(conn, company_id, zone_id).await?;
    let rows: Vec<(Option<Uuid>, Decimal)> = sqlx::query_as(
        "SELECT m.supplier_id, m.markup_percent
         FROM pricing.zone_supplier_markups m
         LEFT JOIN purchasing.suppliers s ON s.id = m.supplier_id
         WHERE m.company_id = $1 AND m.zone_id = $2
         ORDER BY lower(s.name), m.supplier_id",
    )
    .bind(company_id)
    .bind(zone_id)
    .fetch_all(&mut *conn)
    .await?;
    let mut out = ZoneMarkups {
        default_percent: None,
        suppliers: Vec::new(),
    };
    for (supplier_id, percent) in rows {
        match supplier_id {
            None => out.default_percent = Some(percent.normalize()),
            Some(supplier_id) => out.suppliers.push(SupplierMarkup {
                supplier_id,
                markup_percent: percent.normalize(),
            }),
        }
    }
    Ok(out)
}

/// Replaces the markups of a zone.
pub async fn put(
    conn: &mut PgConnection,
    user: &CurrentUser,
    zone_id: Uuid,
    input: ZoneMarkupsInput,
) -> AppResult<ZoneMarkups> {
    let before = get(conn, user.company_id, zone_id).await?;
    let default_percent = input.default_percent.map(check_percent).transpose()?;
    let mut seen = std::collections::HashSet::new();
    for m in &input.suppliers {
        check_percent(m.markup_percent)?;
        if !seen.insert(m.supplier_id) {
            return Err(AppError::Validation(
                "a supplier has one markup per zone".into(),
            ));
        }
    }
    let ids: Vec<Uuid> = input.suppliers.iter().map(|m| m.supplier_id).collect();
    let known: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM purchasing.suppliers WHERE company_id = $1 AND id = ANY($2)",
    )
    .bind(user.company_id)
    .bind(&ids)
    .fetch_one(&mut *conn)
    .await?;
    if known != ids.len() as i64 {
        return Err(AppError::Validation(
            "a supplier does not belong to the active company".into(),
        ));
    }
    sqlx::query("DELETE FROM pricing.zone_supplier_markups WHERE company_id = $1 AND zone_id = $2")
        .bind(user.company_id)
        .bind(zone_id)
        .execute(&mut *conn)
        .await?;
    let rows = default_percent.map(|p| (None, p)).into_iter().chain(
        input
            .suppliers
            .iter()
            .map(|m| (Some(m.supplier_id), m.markup_percent)),
    );
    for (supplier_id, percent) in rows {
        sqlx::query(
            "INSERT INTO pricing.zone_supplier_markups
                (id, company_id, zone_id, supplier_id, markup_percent, updated_by)
             VALUES ($1, $2, $3, $4, $5, $6)",
        )
        .bind(new_id())
        .bind(user.company_id)
        .bind(zone_id)
        .bind(supplier_id)
        .bind(percent)
        .bind(user.user_id)
        .execute(&mut *conn)
        .await?;
    }
    let after = get(conn, user.company_id, zone_id).await?;
    if after != before {
        audit::record(
            conn,
            user,
            "price_zone",
            zone_id,
            "supplier_markups_changed",
            serde_json::json!({ "before": before, "after": after }),
        )
        .await?;
    }
    Ok(after)
}

#[derive(FromRow)]
struct Candidate {
    supplier_product_id: Uuid,
    product_id: Uuid,
    product_code: String,
    product_name: String,
    supplier_id: Uuid,
    supplier_name: String,
    discount_percent: Decimal,
    moq: Decimal,
    non_discountable: bool,
    price_on_request: bool,
    price_is_indicative: bool,
    same_currency: bool,
}

#[derive(FromRow)]
struct ZoneRow {
    product_id: Uuid,
    unit_price: Decimal,
    valid_from: NaiveDate,
}

fn check_start(valid_from: Option<NaiveDate>) -> AppResult<NaiveDate> {
    let today = tradocraft_core::today();
    let valid_from = valid_from.unwrap_or(today);
    if valid_from < today {
        return Err(AppError::Validation(
            "prices cannot be derived for a date in the past".into(),
        ));
    }
    Ok(valid_from)
}

/// The zone prices the markups give from `valid_from` (default: today), one line per active
/// product whose preferred supplier has a markup in the zone, by product code.
pub async fn propose(
    conn: &mut PgConnection,
    company_id: Uuid,
    zone_id: Uuid,
    valid_from: Option<NaiveDate>,
) -> AppResult<ZonePriceProposal> {
    let valid_from = check_start(valid_from)?;
    let today = tradocraft_core::today();
    let step = zone_step(conn, company_id, zone_id).await?;
    let markups = get(conn, company_id, zone_id).await?;
    let by_supplier: HashMap<Uuid, Decimal> = markups
        .suppliers
        .iter()
        .map(|m| (m.supplier_id, m.markup_percent))
        .collect();

    let candidates: Vec<Candidate> = sqlx::query_as(
        "SELECT sp.id AS supplier_product_id, sp.product_id, p.code AS product_code,
                p.name AS product_name, sp.supplier_id, s.name AS supplier_name,
                s.discount_percent, sp.moq, sp.non_discountable, sp.price_on_request,
                sp.price_is_indicative, sp.currency = c.currency AS same_currency
         FROM purchasing.supplier_products sp
         JOIN purchasing.suppliers s ON s.id = sp.supplier_id
         JOIN products.products p ON p.id = sp.product_id
         JOIN core.companies c ON c.id = sp.company_id
         WHERE sp.company_id = $1 AND sp.is_preferred AND p.active
         ORDER BY p.code, sp.id",
    )
    .bind(company_id)
    .fetch_all(&mut *conn)
    .await?;
    let candidates: Vec<(Candidate, Decimal)> = candidates
        .into_iter()
        .filter_map(|c| {
            let markup = by_supplier
                .get(&c.supplier_id)
                .copied()
                .or(markups.default_percent)?;
            Some((c, markup))
        })
        .collect();

    let ids: Vec<Uuid> = candidates
        .iter()
        .map(|(c, _)| c.supplier_product_id)
        .collect();
    let price_rows: Vec<(Uuid, NaiveDate, Decimal, Decimal)> = sqlx::query_as(
        "SELECT supplier_product_id, valid_from, min_quantity, unit_price
         FROM purchasing.supplier_prices
         WHERE company_id = $1 AND supplier_product_id = ANY($2) AND valid_from <= $3",
    )
    .bind(company_id)
    .bind(&ids)
    .bind(valid_from)
    .fetch_all(&mut *conn)
    .await?;
    let mut prices: HashMap<Uuid, Vec<PriceRow>> = HashMap::new();
    for (id, from, min_quantity, unit_price) in price_rows {
        prices.entry(id).or_default().push(PriceRow {
            valid_from: from,
            min_quantity,
            unit_price,
        });
    }

    let zone_rows: Vec<ZoneRow> = sqlx::query_as(
        "SELECT DISTINCT ON (product_id) product_id, unit_price, valid_from
         FROM pricing.zone_prices
         WHERE company_id = $1 AND zone_id = $2 AND valid_from <= $3
         ORDER BY product_id, valid_from DESC",
    )
    .bind(company_id)
    .bind(zone_id)
    .bind(valid_from)
    .fetch_all(&mut *conn)
    .await?;
    let current: HashMap<Uuid, ZoneRow> =
        zone_rows.into_iter().map(|r| (r.product_id, r)).collect();

    let lines = candidates
        .into_iter()
        .map(|(c, markup)| {
            let now = current.get(&c.product_id);
            let net = if c.price_on_request || !c.same_currency {
                None
            } else {
                prices
                    .get(&c.supplier_product_id)
                    .and_then(|rows| list_price(rows, c.moq, valid_from))
                    .map(|r| net_price(r.unit_price, c.discount_percent, c.non_discountable))
            };
            let proposed = net.map(|n| marked_up(n, markup, step));
            let status = match (proposed, now) {
                _ if c.price_on_request => ProposalStatus::PriceOnRequest,
                _ if !c.same_currency => ProposalStatus::Currency,
                (None, _) => ProposalStatus::NoPrice,
                (Some(_), None) => ProposalStatus::New,
                (Some(p), Some(z)) if p == z.unit_price => ProposalStatus::Unchanged,
                // a price that started today or earlier is never edited; with a later start
                // date it is superseded, on the same date nothing can be done
                (Some(_), Some(z)) if z.valid_from == valid_from && valid_from <= today => {
                    ProposalStatus::Fixed
                }
                (Some(_), Some(_)) => ProposalStatus::Change,
            };
            PriceProposal {
                product_id: c.product_id,
                product_code: c.product_code,
                product_name: c.product_name,
                supplier_id: c.supplier_id,
                supplier_name: c.supplier_name,
                net_price: net.map(|n| n.normalize()),
                price_is_indicative: c.price_is_indicative,
                markup_percent: markup.normalize(),
                proposed_price: proposed,
                current_price: now.map(|z| z.unit_price.normalize()),
                status,
            }
        })
        .collect();
    Ok(ZonePriceProposal {
        valid_from,
        rounding: step.normalize(),
        lines,
    })
}

/// Stores the proposed prices as zone prices starting on the start date. The proposal is worked
/// out again, so the prices stored are those of the supplier prices as they are now.
pub async fn apply(
    conn: &mut PgConnection,
    user: &CurrentUser,
    zone_id: Uuid,
    input: ApplyProposalInput,
) -> AppResult<AppliedProposal> {
    // one derivation per zone at a time
    sqlx::query("SELECT 1 FROM pricing.price_zones WHERE id = $1 AND company_id = $2 FOR UPDATE")
        .bind(zone_id)
        .bind(user.company_id)
        .execute(&mut *conn)
        .await?;
    let proposal = propose(conn, user.company_id, zone_id, input.valid_from).await?;
    let chosen: Option<std::collections::HashSet<Uuid>> =
        input.product_ids.map(|ids| ids.into_iter().collect());
    let mut written = 0;
    let mut skipped = 0;
    for line in &proposal.lines {
        if chosen
            .as_ref()
            .is_some_and(|ids| !ids.contains(&line.product_id))
        {
            continue;
        }
        let price = match line.proposed_price {
            Some(p)
                if line.status.writes()
                    && (input.include_indicative || !line.price_is_indicative) =>
            {
                p
            }
            _ => {
                skipped += 1;
                continue;
            }
        };
        // a price planned for the same date is corrected (ADR 0012)
        sqlx::query(
            "INSERT INTO pricing.zone_prices
                (id, company_id, zone_id, product_id, unit_price, valid_from, created_by)
             VALUES ($1, $2, $3, $4, $5, $6, $7)
             ON CONFLICT (zone_id, product_id, valid_from)
             DO UPDATE SET unit_price = EXCLUDED.unit_price, created_by = EXCLUDED.created_by
             WHERE pricing.zone_prices.company_id = EXCLUDED.company_id",
        )
        .bind(new_id())
        .bind(user.company_id)
        .bind(zone_id)
        .bind(line.product_id)
        .bind(price)
        .bind(proposal.valid_from)
        .bind(user.user_id)
        .execute(&mut *conn)
        .await?;
        audit::record(
            conn,
            user,
            "product",
            line.product_id,
            "price_added",
            serde_json::json!({
                "zone_id": zone_id,
                "unit_price": price,
                "valid_from": proposal.valid_from,
                "from_supplier": line.supplier_id,
                "net_price": line.net_price,
                "markup_percent": line.markup_percent,
            }),
        )
        .await?;
        written += 1;
    }
    Ok(AppliedProposal {
        valid_from: proposal.valid_from,
        written,
        skipped,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dec(s: &str) -> Decimal {
        s.parse().unwrap()
    }

    #[test]
    fn the_markup_is_added_and_rounded_to_the_step() {
        assert_eq!(marked_up(dec("10"), dec("35"), dec("0.01")), dec("13.5"));
        assert_eq!(marked_up(dec("9.99"), dec("35"), dec("0.01")), dec("13.49"));
        assert_eq!(marked_up(dec("9.99"), dec("35"), dec("0.05")), dec("13.5"));
        assert_eq!(marked_up(dec("123.4"), dec("40"), dec("5.00")), dec("175"));
        assert_eq!(marked_up(dec("10"), dec("-10"), dec("0.01")), dec("9"));
        assert_eq!(marked_up(dec("0.125"), dec("0"), dec("0.01")), dec("0.13"));
    }

    #[test]
    fn a_markup_is_bounded_and_has_two_decimals() {
        assert!(check_percent(dec("35.5")).is_ok());
        assert!(check_percent(dec("-99.99")).is_ok());
        assert!(check_percent(dec("-100")).is_err());
        assert!(check_percent(dec("10000.01")).is_err());
        assert!(check_percent(dec("1.234")).is_err());
    }
}
