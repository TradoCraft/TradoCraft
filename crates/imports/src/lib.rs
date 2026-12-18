//! Data import (ADR 0067): the registry of importable entities, the admin screen's endpoints and
//! the job runner that the API (inline) and the worker (queued jobs) share.

pub mod document_templates;
mod external_refs;
pub mod mapping;
pub mod packs;
mod pending;
pub mod profiles;
mod registry;
mod routes;
pub mod run;
mod scripts;

pub use mapping::ColumnPair;
pub use pending::{
    reclaim_stale, remove_old_files, run_pending, PassReport, FILE_KEEP_DAYS, MAX_ATTEMPTS,
    MAX_JOBS_PER_PASS, STALE_AFTER,
};
pub use registry::{entities, entity};
pub use run::{
    cap_errors, claim_next, fail_job, fits_one_request, run_claimed, run_job, ClaimedJob,
    StoredError, MAX_STORED_ERRORS,
};

/// The endpoints of the import admin screen and of the external references of records.
pub fn router() -> utoipa_axum::router::OpenApiRouter<tradocraft_core::AppState> {
    routes::router()
        .merge(external_refs::router())
        .merge(packs::router())
        .merge(profiles::router())
        .merge(document_templates::router())
}
