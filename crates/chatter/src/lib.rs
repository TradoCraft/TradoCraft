//! Chatter on records (ADR 0086): notes, curated change messages, followers and scheduled
//! activities, addressed by `(record_kind, record_id)` without a foreign key to the record.

mod agenda;
mod cleanup;
mod kind;
mod notify;
mod routes;
mod track;

pub use agenda::{
    claim_activities_to_remind, open_activities, OpenActivity, OPEN_ACTIVITIES_LIMIT,
};
pub use cleanup::remove_orphans;
pub use kind::RecordKind;
pub use routes::router;
pub use track::{log, track};
