//! Delivery: delivery notes for sales orders (ADR 0035).
//!
//! A delivery note plans what leaves for a customer and when: lines picked from the stock that is
//! reserved for the order, a planned date, a carrier. Shipping it takes the stock out through the
//! inventory ledger (consuming the reservations) and moves the order to `partially_shipped` or
//! `shipped`. Planning a date on a day the customer is closed follows the company's closure
//! policy (see [`settings`]).
//!
//! In between, the notes can be picked together from pick lists ([`picking`]) and packed in
//! packages ([`packing`]), both confirmed by scanning (ADR 0143).

pub mod notes;
pub mod packing;
pub mod packing_docs;
pub mod pdf;
pub mod picking;
pub mod settings;

use tradocraft_core::AppState;
use utoipa_axum::router::OpenApiRouter;

/// Builds the delivery router (settings, delivery notes, pick lists and packages).
pub fn router() -> OpenApiRouter<AppState> {
    settings::router()
        .merge(notes::router())
        .merge(pdf::router())
        .merge(picking::router())
        .merge(packing::router())
        .merge(packing_docs::router())
}
