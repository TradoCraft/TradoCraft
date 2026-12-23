//! Shared calendar and meetings (ADR 0124): meetings with attendees (colleagues, customer
//! contacts, free e-mail addresses) that may repeat, the agenda that merges meetings with field
//! jobs, open activities and absences, free/busy, and the reminder pass of the worker.
//!
//! The crate owns the `calendar` schema. The other modules' items are read through their public
//! functions and never copied.

mod agenda;
mod events;
mod feed;
pub mod google;
pub mod ical;
mod invites;
mod link;
pub mod microsoft;
mod model;
mod notify;
mod people;
mod readback;
mod recur;
mod reminders;
mod replies;
mod resources;
mod settings;
mod tz;

use tradocraft_core::AppState;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

pub use link::MeetingRecordKind;
pub use model::RecurrenceScope;
pub use reminders::send_due_reminders;
pub use replies::install_reply_handler;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(events::list_events, events::create_event))
        .routes(routes!(
            events::get_event,
            events::patch_event,
            events::cancel_event
        ))
        .routes(routes!(events::respond))
        .routes(routes!(agenda::agenda))
        .routes(routes!(agenda::free_busy))
        .routes(routes!(agenda::suggestions))
        .routes(routes!(settings::get_settings, settings::put_settings))
        .routes(routes!(settings::put_company_zone))
        .routes(routes!(settings::directory))
        .routes(routes!(
            resources::list_resources,
            resources::create_resource
        ))
        .routes(routes!(resources::patch_resource))
        .routes(routes!(
            feed::get_token,
            feed::create_token,
            feed::revoke_token
        ))
        .routes(routes!(feed::feed))
        .routes(routes!(
            microsoft::get_connection,
            microsoft::put_connection,
            microsoft::delete_connection
        ))
        .routes(routes!(
            google::get_connection,
            google::put_connection,
            google::delete_connection
        ))
}
