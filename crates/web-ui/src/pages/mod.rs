pub mod admin;
pub mod answers;
pub mod calendar;
pub mod configurator;
pub mod customer_details;
pub mod customers;
pub mod delivery;
mod desk;
pub mod favorites;
pub mod field;
pub mod finance;
pub mod helpdesk;
pub mod helpdesk_admin;
pub mod helpdesk_extras;
pub mod home;
pub mod incoming_call;
pub mod inventory;
pub mod kb;
pub mod kb_extras;
pub mod kb_staff;
pub mod login;
pub mod mail_merge;
pub mod order_extras;
pub mod orders;
pub mod packages;
pub mod placeholder;
pub mod planning;
pub mod portal;
pub mod portal_extras;
pub mod price_lists;
pub mod products;
pub mod purchasing;
pub mod quotation_extras;
pub mod quotations;
pub mod record_detail;
pub mod repairs;
pub mod reports;
pub mod setup;
pub mod shipping;
pub mod supplier_price_sets;
pub mod suppliers;
pub mod todo;

use std::str::FromStr;

use rust_decimal::Decimal;
use uuid::Uuid;

pub(crate) use crate::components::async_ops::set_alive;

pub(crate) fn opt_trimmed(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_string())
}

pub(crate) fn parse_opt_decimal(label: &str, raw: &str) -> Result<Option<Decimal>, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    Decimal::from_str(trimmed)
        .map(Some)
        .map_err(|_| format!("{label} must be a valid decimal number."))
}

/// Where the last page starts when the page at `offset` has become empty because the list got
/// shorter; `None` when `offset` is still in the list.
pub(crate) fn last_page(offset: i64, limit: i64, total: i64) -> Option<i64> {
    (offset > 0 && offset >= total).then(|| (total - 1).max(0) / limit * limit)
}

pub(crate) fn parse_decimal(label: &str, raw: &str, default: Decimal) -> Result<Decimal, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(default);
    }
    Decimal::from_str(trimmed).map_err(|_| format!("{label} must be a valid decimal number."))
}

pub(crate) fn parse_opt_i32(label: &str, raw: &str) -> Result<Option<i32>, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    trimmed
        .parse::<i32>()
        .map(Some)
        .map_err(|_| format!("{label} must be a whole integer."))
}

pub(crate) fn parse_i32(label: &str, raw: &str, default: i32) -> Result<i32, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(default);
    }
    trimmed
        .parse::<i32>()
        .map_err(|_| format!("{label} must be a whole integer."))
}

pub(crate) fn parse_uuid(label: &str, raw: &str) -> Result<Uuid, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(format!("{label} is required."));
    }
    Uuid::parse_str(trimmed).map_err(|_| format!("{label} must be a valid UUID."))
}

pub(crate) fn fmt_opt_display<T: ToString>(value: Option<T>) -> String {
    value.map(|v| v.to_string()).unwrap_or_default()
}

mod phase2;

pub mod opportunities;

mod product_engineering;
mod product_media;
mod product_tabs;

pub mod mrp;
pub mod mrp_forecasts;
pub mod production;
pub mod production_board;
pub mod production_detail;
mod production_queue;

#[cfg(test)]
mod last_page_tests {
    use super::last_page;

    #[test]
    fn an_empty_page_goes_back_to_the_last_one() {
        assert_eq!(last_page(25, 25, 25), Some(0));
        assert_eq!(last_page(75, 25, 30), Some(25));
        assert_eq!(last_page(50, 25, 0), Some(0));
        assert_eq!(last_page(25, 25, 26), None);
        assert_eq!(last_page(0, 25, 0), None);
    }
}
