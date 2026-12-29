//! Inventory: warehouses and locations (including service vans), units of measure, lots, the
//! immutable stock move ledger with its balance projection, reservations for sales orders and
//! stock counts. Design: [ADR 0019](../../docs/adr/0019-inventory-stock-ledger.md).
//!
//! Other modules post stock changes with [`ledger::post_move`] in their own transaction; they
//! never write the inventory tables themselves.

pub mod costing;
pub mod count_accuracy;
pub mod count_plans;
pub mod counts;
pub mod exchange_rates;
pub mod labels;
pub mod ledger;
pub mod lots;
pub mod moves;
pub mod opening_balances;
pub mod posting;
pub mod put_away;
pub mod recalls;
pub mod replenishment;
pub mod reservations;
pub mod scan;
pub mod serial_counts;
pub mod serial_opening_balances;
pub mod setup;
pub mod stock;
pub mod trace;
pub mod transfers;
mod valuation_file;

pub use ledger::{
    check_balances, post_move, rebuild_balances, reverse_move, virtual_location, NewMove, Posted,
    SerialEffect, StockMove,
};
pub use reservations::release_for_order;

use tradocraft_core::AppState;
use utoipa_axum::router::OpenApiRouter;

pub fn router() -> OpenApiRouter<AppState> {
    setup::router()
        .merge(moves::router())
        .merge(put_away::router())
        .merge(replenishment::router())
        .merge(transfers::router())
        .merge(stock::router())
        .merge(valuation_file::router())
        .merge(reservations::router())
        .merge(counts::router())
        .merge(count_plans::router())
        .merge(count_accuracy::router())
        .merge(lots::router())
        .merge(trace::router())
        .merge(recalls::router())
        .merge(serial_counts::router())
        .merge(exchange_rates::router())
        .merge(scan::router())
        .merge(labels::router())
}
