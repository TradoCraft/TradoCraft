use axum::extract::{Path, State};
use axum::http::header;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Deserialize;
use tradocraft_core::error::ErrorBody;
use tradocraft_core::{AppResult, AppState, CurrentUser, Permission};
use tradocraft_inventory::setup::{self, Uom};
use utoipa::ToSchema;
use utoipa_axum::{router::OpenApiRouter, routes};
use uuid::Uuid;

use crate::einvoice::{self, EinvoiceSettings, EinvoiceState, UpdateEinvoiceSettingsInput};

/// Whether a customer document gets an electronic invoice, and everything that is wrong with it.
/// Works on a draft, so that it can be fixed before posting.
#[utoipa::path(
    get, path = "/customer-invoices/{id}/einvoice", tag = "einvoicing",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = EinvoiceState), (status = 403, body = ErrorBody), (status = 404, body = ErrorBody))
)]
async fn get_einvoice(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<EinvoiceState>> {
    user.require(Permission::CustomerBillingRead)?;
    Ok(Json(einvoice::state(&state.db, &user, id).await?))
}

/// The electronic invoice of a posted document (Peppol BIS Billing 3.0, UBL). A 422 names every
/// problem when it cannot be made.
#[utoipa::path(
    get, path = "/customer-invoices/{id}/einvoice/xml", tag = "einvoicing",
    params(("id" = Uuid, Path)),
    responses((status = 200, content_type = "application/xml", body = inline(tradocraft_core::import::BinaryFile)),
              (status = 403, body = ErrorBody), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody))
)]
async fn download_einvoice(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> AppResult<Response> {
    user.require(Permission::CustomerBillingRead)?;
    let (number, xml) = einvoice::xml(&state.db, &user, id).await?;
    Ok((
        [
            (header::CONTENT_TYPE, "application/xml".to_string()),
            (header::CACHE_CONTROL, "private, no-store".to_string()),
            (
                header::CONTENT_DISPOSITION,
                format!("attachment; filename=\"{number}.xml\""),
            ),
        ],
        xml,
    )
        .into_response())
}

#[utoipa::path(
    get, path = "/finance/einvoice-settings", tag = "einvoicing",
    responses((status = 200, body = EinvoiceSettings), (status = 403, body = ErrorBody))
)]
async fn get_einvoice_settings(
    State(state): State<AppState>,
    user: CurrentUser,
) -> AppResult<Json<EinvoiceSettings>> {
    user.require(Permission::EinvoicingAdmin)?;
    let mut conn = state.db.acquire().await?;
    Ok(Json(
        einvoice::load_settings(&mut conn, user.company_id).await?,
    ))
}

#[utoipa::path(
    put, path = "/finance/einvoice-settings", tag = "einvoicing",
    request_body = UpdateEinvoiceSettingsInput,
    responses((status = 200, body = EinvoiceSettings), (status = 403, body = ErrorBody), (status = 422, body = ErrorBody))
)]
async fn update_einvoice_settings(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(input): Json<UpdateEinvoiceSettingsInput>,
) -> AppResult<Json<EinvoiceSettings>> {
    user.require(Permission::EinvoicingAdmin)?;
    let mut tx = state.db.begin().await?;
    let saved = einvoice::update_settings(&mut tx, &user, input).await?;
    tx.commit().await?;
    Ok(Json(saved))
}

/// The units of measure with their UN/ECE codes. They are shared by all companies.
#[utoipa::path(
    get, path = "/finance/einvoice-settings/units", tag = "einvoicing",
    responses((status = 200, body = Vec<Uom>), (status = 403, body = ErrorBody))
)]
async fn list_einvoice_units(
    State(state): State<AppState>,
    user: CurrentUser,
) -> AppResult<Json<Vec<Uom>>> {
    user.require(Permission::EinvoicingAdmin)?;
    Ok(Json(setup::uoms(&state.db).await?))
}

#[derive(Debug, Deserialize, ToSchema)]
struct EinvoiceUnitInput {
    /// The unit's own code.
    code: String,
    /// The UN/ECE code (`H87` is a piece). Null or empty clears it.
    unece_code: Option<String>,
}

#[utoipa::path(
    put, path = "/finance/einvoice-settings/units", tag = "einvoicing",
    request_body = EinvoiceUnitInput,
    responses((status = 200, body = Uom), (status = 403, body = ErrorBody), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody))
)]
async fn set_einvoice_unit(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(input): Json<EinvoiceUnitInput>,
) -> AppResult<Json<Uom>> {
    user.require(Permission::EinvoicingAdmin)?;
    let mut tx = state.db.begin().await?;
    let unit =
        setup::set_unece_code(&mut tx, &user, &input.code, input.unece_code.as_deref()).await?;
    tx.commit().await?;
    Ok(Json(unit))
}

pub(super) fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(get_einvoice))
        .routes(routes!(download_einvoice))
        .routes(routes!(get_einvoice_settings, update_einvoice_settings))
        .routes(routes!(list_einvoice_units, set_einvoice_unit))
}
