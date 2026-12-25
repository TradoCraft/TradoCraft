//! Purchasing: suppliers, price lists, purchase orders, and goods receipts (ADR 0031).

pub mod catalogue_import;
pub mod commitments;
pub mod ledger;
pub mod orders;
pub mod receipts;
pub mod routes;
pub mod supplier_prices;
pub mod supplier_products;
pub mod suppliers;
pub mod supply;
pub mod zone_markups;

use tradocraft_core::AppState;
use utoipa_axum::router::OpenApiRouter;

/// Builds the purchasing router (suppliers, price lists, purchase orders, goods receipts).
pub fn router() -> OpenApiRouter<AppState> {
    routes::router()
}
