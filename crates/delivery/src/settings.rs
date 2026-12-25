//! Delivery settings per company: what happens when a delivery is planned on a day the customer is
//! closed, and the GS1 company prefix of the SSCCs on packages. No row means the defaults (`warn`,
//! no prefix).

use axum::extract::State;
use axum::Json;
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgConnection};
use tradocraft_core::{audit, AppError, AppResult, AppState, CurrentUser, Permission};
use utoipa::ToSchema;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use uuid::Uuid;

type ErrorBody = tradocraft_core::error::ErrorBody;

/// The closure policies, as stored.
pub const POLICIES: [&str; 3] = ["warn", "override", "block"];

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, ToSchema)]
pub struct DeliverySettings {
    /// warn: the date is saved and the closure is shown as a warning (default) |
    /// override: needs `delivery.override_closure` and a reason | block: always refused
    pub closure_policy: String,
    /// The GS1 company prefix (4 to 12 digits) that the SSCCs generated for packages start with;
    /// none when the company has no prefix. When saving: omitted keeps it, blank clears it.
    #[serde(default)]
    #[schema(example = "541234567")]
    pub gs1_company_prefix: Option<String>,
}

impl Default for DeliverySettings {
    fn default() -> Self {
        DeliverySettings {
            closure_policy: "warn".into(),
            gs1_company_prefix: None,
        }
    }
}

/// The settings of a company; the defaults while none are saved.
pub async fn load_settings(
    conn: &mut PgConnection,
    company_id: Uuid,
) -> AppResult<DeliverySettings> {
    Ok(sqlx::query_as(
        "SELECT closure_policy, gs1_company_prefix FROM delivery.settings WHERE company_id = $1",
    )
    .bind(company_id)
    .fetch_optional(conn)
    .await?
    .unwrap_or_default())
}

/// The delivery settings of the company.
#[utoipa::path(get, path = "/delivery/settings", tag = "delivery",
    responses((status = 200, body = DeliverySettings)))]
async fn get_settings(
    State(state): State<AppState>,
    user: CurrentUser,
) -> AppResult<Json<DeliverySettings>> {
    user.require(Permission::DeliveryRead)?;
    let mut conn = state.db.acquire().await?;
    Ok(Json(load_settings(&mut conn, user.company_id).await?))
}

/// Changes the delivery settings. Audited.
#[utoipa::path(put, path = "/delivery/settings", tag = "delivery", request_body = DeliverySettings,
    responses((status = 200, body = DeliverySettings), (status = 422, body = ErrorBody)))]
async fn put_settings(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(input): Json<DeliverySettings>,
) -> AppResult<Json<DeliverySettings>> {
    user.require(Permission::DeliveryAdmin)?;
    if !POLICIES.contains(&input.closure_policy.as_str()) {
        return Err(AppError::Validation(format!(
            "closure_policy must be one of {}",
            POLICIES.join(", ")
        )));
    }
    let prefix = input.gs1_company_prefix.as_deref().map(str::trim);
    if let Some(p) = prefix.filter(|p| !p.is_empty())
        && (!(4..=12).contains(&p.len()) || !p.bytes().all(|b| b.is_ascii_digit()))
    {
        return Err(AppError::Validation(
            "gs1_company_prefix must be 4 to 12 digits".into(),
        ));
    }
    let mut tx = state.db.begin().await?;
    // One update at a time per company, also while no row exists yet, so `before` is never stale.
    sqlx::query(
        "SELECT pg_advisory_xact_lock(hashtextextended('delivery.settings:' || $1::text, 0))",
    )
    .bind(user.company_id)
    .execute(&mut *tx)
    .await?;
    let before = load_settings(&mut tx, user.company_id).await?;
    let after = DeliverySettings {
        closure_policy: input.closure_policy.clone(),
        gs1_company_prefix: match prefix {
            None => before.gs1_company_prefix.clone(),
            Some("") => None,
            Some(p) => Some(p.to_string()),
        },
    };
    sqlx::query(
        "INSERT INTO delivery.settings (company_id, closure_policy, gs1_company_prefix) VALUES ($1, $2, $3)
         ON CONFLICT (company_id) DO UPDATE SET closure_policy = EXCLUDED.closure_policy,
             gs1_company_prefix = EXCLUDED.gs1_company_prefix, updated_at = now()",
    )
    .bind(user.company_id)
    .bind(&after.closure_policy)
    .bind(&after.gs1_company_prefix)
    .execute(&mut *tx)
    .await?;
    audit::record(
        &mut tx,
        &user,
        "delivery_settings",
        user.company_id,
        "settings_updated",
        serde_json::json!({
            "closure_policy": { "from": before.closure_policy, "to": after.closure_policy },
            "gs1_company_prefix": { "from": before.gs1_company_prefix, "to": after.gs1_company_prefix },
        }),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(after))
}

/// The settings routes.
pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new().routes(routes!(get_settings, put_settings))
}
