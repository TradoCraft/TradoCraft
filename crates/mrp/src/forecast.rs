//! Demand forecasts (ADR 0109): how many of a product the company expects to sell in a period.
//! Confirmed orders due in the period use the forecast up, shipped or not; the planning needs the
//! rest on the first day of the period.

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::Json;
use chrono::{NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgConnection};
use tradocraft_core::{audit, new_id, AppError, AppResult, AppState, CurrentUser, Permission};
use utoipa::{IntoParams, ToSchema};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use uuid::Uuid;

use crate::routes::check_readable;
use crate::schedule::zone;

type ErrorBody = tradocraft_core::error::ErrorBody;

/// How many periods one request can enter.
const MAX_PERIODS: usize = 60;
/// The longest period, in days.
const MAX_DAYS: i64 = 366;
const MAX_NOTES: usize = 500;

/// What customers ordered of the product of a forecast `f`, due in its period: the confirmed
/// revision, whether it has shipped or not, due on the day the planning uses (ADR 0107).
const SOLD: &str = "LEFT JOIN LATERAL (
        SELECT greatest(COALESCE(sum(l.quantity), 0), 0) AS quantity
        FROM sales.order_lines l
        JOIN sales.orders o
          ON o.id = l.order_id AND l.revision = COALESCE(o.confirmed_revision, o.current_revision)
        WHERE l.product_id = f.product_id AND o.company_id = f.company_id
          AND o.status NOT IN ('draft', 'sent', 'cancelled')
          AND COALESCE(l.delivery_date, o.promised_date, o.order_date)
              BETWEEN f.period_start AND f.period_end
    ) sold ON true";

/// What the company expects to sell of a product in a period.
#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct MrpForecast {
    pub id: Uuid,
    pub product_id: Uuid,
    pub product_code: String,
    pub product_name: String,
    pub period_start: NaiveDate,
    /// The last day, included.
    pub period_end: NaiveDate,
    #[schema(value_type = String)]
    pub quantity: Decimal,
    /// On confirmed orders due in the period, shipped or not.
    #[schema(value_type = String)]
    pub sold: Decimal,
    /// What is still expected: the quantity less what was sold, at least 0.
    #[schema(value_type = String)]
    pub remaining: Decimal,
    pub notes: String,
}

fn select() -> String {
    format!(
        "SELECT f.id, f.product_id, p.code AS product_code, p.name AS product_name, f.period_start,
                f.period_end, f.quantity, sold.quantity AS sold,
                greatest(f.quantity - sold.quantity, 0) AS remaining, f.notes
         FROM mrp.forecasts f JOIN products.products p ON p.id = f.product_id {SOLD}"
    )
}

/// The forecast part that is still a requirement.
#[derive(FromRow)]
pub(crate) struct OpenForecast {
    pub id: Uuid,
    pub product_id: Uuid,
    pub period_start: NaiveDate,
    pub period_end: NaiveDate,
    pub remaining: Decimal,
}

/// What the planning still has to count with: the forecasts of periods that are not over and that
/// start within the horizon, less what was sold.
pub(crate) async fn open(
    conn: &mut PgConnection,
    company: Uuid,
    today: NaiveDate,
    horizon_end: NaiveDate,
    scope: Option<&[Uuid]>,
) -> AppResult<Vec<OpenForecast>> {
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT f.id, f.product_id, f.period_start, f.period_end,
                f.quantity - sold.quantity AS remaining
         FROM mrp.forecasts f
         JOIN products.products p ON p.id = f.product_id AND p.active AND p.product_type <> 'service'
         {SOLD}
         WHERE f.company_id = $1 AND f.period_end >= $2 AND f.period_start <= $3
           AND f.quantity > sold.quantity AND ($4::uuid[] IS NULL OR f.product_id = ANY($4))"
    )))
    .bind(company)
    .bind(today)
    .bind(horizon_end)
    .bind(scope)
    .fetch_all(conn)
    .await?)
}

/// Whoever may act on the proposals, for buying or for building, may say what is expected.
fn check_writable(user: &CurrentUser) -> AppResult<()> {
    if user.can(Permission::PurchasingWrite) {
        return Ok(());
    }
    user.require(Permission::ProductionWrite)
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct ForecastParams {
    pub product_id: Option<Uuid>,
    /// Also the periods that are over; left out by default.
    pub past: Option<bool>,
    /// How many to return: 1 to 500, default 100.
    pub limit: Option<i64>,
    /// Continue after this forecast (the last of the previous page).
    pub after: Option<Uuid>,
}

/// The demand forecasts, by product code and period, a page at a time (`limit`, and `after` with the
/// id of the last one of the page before).
#[utoipa::path(get, path = "/mrp/forecasts", tag = "mrp", params(ForecastParams),
    responses((status = 200, body = Vec<MrpForecast>), (status = 403, body = ErrorBody), (status = 422, body = ErrorBody)))]
async fn list_forecasts(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(p): Query<ForecastParams>,
) -> AppResult<Json<Vec<MrpForecast>>> {
    check_readable(&user)?;
    let mut conn = state.db.acquire().await?;
    let from = match p.past {
        Some(true) => None,
        _ => Some(company_today(&mut conn, user.company_id).await?),
    };
    let after: Option<(String, NaiveDate)> = match p.after {
        None => None,
        Some(id) => Some(
            sqlx::query_as(
                "SELECT p.code, f.period_start
                 FROM mrp.forecasts f JOIN products.products p ON p.id = f.product_id
                 WHERE f.id = $1 AND f.company_id = $2",
            )
            .bind(id)
            .bind(user.company_id)
            .fetch_optional(&mut *conn)
            .await?
            .ok_or_else(|| {
                AppError::Validation("after is not a forecast of this company".into())
            })?,
        ),
    };
    let (code, start) = after.unzip();
    Ok(Json(
        sqlx::query_as(sqlx::AssertSqlSafe(format!(
            "{} WHERE f.company_id = $1 AND ($2::uuid IS NULL OR f.product_id = $2)
               AND ($3::date IS NULL OR f.period_end >= $3)
               AND ($4::text IS NULL OR (p.code, f.period_start, f.id) > ($4, $5::date, $6::uuid))
             ORDER BY p.code, f.period_start, f.id LIMIT $7",
            select()
        )))
        .bind(user.company_id)
        .bind(p.product_id)
        .bind(from)
        .bind(code)
        .bind(start)
        .bind(p.after)
        .bind(p.limit.unwrap_or(100).clamp(1, 500))
        .fetch_all(&mut *conn)
        .await?,
    ))
}

/// A period and what is expected to be sold in it.
#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct MrpForecastPeriod {
    #[serde(deserialize_with = "tradocraft_core::serde_util::date")]
    pub period_start: NaiveDate,
    /// The last day, included; at most a year after the first.
    #[serde(deserialize_with = "tradocraft_core::serde_util::date")]
    pub period_end: NaiveDate,
    /// More than 0, with at most four decimals.
    #[schema(value_type = String)]
    pub quantity: Decimal,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct MrpForecastInput {
    pub product_id: Uuid,
    /// 1 to 60 periods, which do not overlap each other or an earlier forecast of the product.
    pub periods: Vec<MrpForecastPeriod>,
    pub notes: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct MrpForecastUpdate {
    #[serde(deserialize_with = "tradocraft_core::serde_util::date")]
    pub period_start: NaiveDate,
    /// The last day, included; at most a year after the first.
    #[serde(deserialize_with = "tradocraft_core::serde_util::date")]
    pub period_end: NaiveDate,
    /// More than 0, with at most four decimals.
    #[schema(value_type = String)]
    pub quantity: Decimal,
    pub notes: Option<String>,
}

fn check_period(p: &MrpForecastPeriod) -> AppResult<()> {
    let days = p
        .period_end
        .signed_duration_since(p.period_start)
        .num_days()
        + 1;
    let error = if days < 1 {
        "a period cannot end before it starts"
    } else if days > MAX_DAYS {
        "a period cannot be longer than a year"
    } else if p.quantity <= Decimal::ZERO || p.quantity > Decimal::from(1_000_000_000) {
        "the quantity must be more than 0 and at most 1000000000"
    } else if p.quantity.normalize().scale() > 4 {
        "the quantity has more than four decimals"
    } else {
        return Ok(());
    };
    Err(AppError::Validation(error.into()))
}

fn check_notes(notes: Option<String>) -> AppResult<String> {
    let notes = notes.unwrap_or_default().trim().to_string();
    if notes.chars().count() > MAX_NOTES {
        return Err(AppError::Validation(format!(
            "the notes are longer than {MAX_NOTES} characters"
        )));
    }
    Ok(notes)
}

async fn company_today(conn: &mut PgConnection, company: Uuid) -> AppResult<NaiveDate> {
    Ok(Utc::now()
        .with_timezone(&zone(conn, company).await?)
        .date_naive())
}

/// One writer at a time for the forecasts of a product, so that two do not make periods overlap.
async fn lock_product(conn: &mut PgConnection, company: Uuid, product: Uuid) -> AppResult<()> {
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1, 0))")
        .bind(format!("mrp-forecast:{company}:{product}"))
        .execute(conn)
        .await?;
    Ok(())
}

/// The caller holds the lock of the product.
async fn check_free(
    conn: &mut PgConnection,
    company: Uuid,
    product: Uuid,
    p: &MrpForecastPeriod,
    except: Option<Uuid>,
) -> AppResult<()> {
    let taken: Option<(NaiveDate, NaiveDate)> = sqlx::query_as(
        "SELECT period_start, period_end FROM mrp.forecasts
         WHERE company_id = $1 AND product_id = $2 AND period_start <= $4 AND period_end >= $3
           AND id IS DISTINCT FROM $5
         ORDER BY period_start LIMIT 1",
    )
    .bind(company)
    .bind(product)
    .bind(p.period_start)
    .bind(p.period_end)
    .bind(except)
    .fetch_optional(conn)
    .await?;
    match taken {
        None => Ok(()),
        Some((from, to)) => Err(AppError::Conflict(format!(
            "the product already has a forecast from {from} to {to}"
        ))),
    }
}

fn data(product: Uuid, p: &MrpForecastPeriod) -> serde_json::Value {
    serde_json::json!({
        "product_id": product, "period_start": p.period_start, "period_end": p.period_end,
        "quantity": p.quantity,
    })
}

async fn load(conn: &mut PgConnection, company: Uuid, ids: &[Uuid]) -> AppResult<Vec<MrpForecast>> {
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{} WHERE f.company_id = $1 AND f.id = ANY($2) ORDER BY f.period_start",
        select()
    )))
    .bind(company)
    .bind(ids)
    .fetch_all(conn)
    .await?)
}

/// Enters what is expected to be sold of a product, for one or more periods; all or none. The next
/// planning run counts with it.
#[utoipa::path(post, path = "/mrp/forecasts", tag = "mrp", request_body = MrpForecastInput,
    responses((status = 201, body = Vec<MrpForecast>), (status = 403, body = ErrorBody),
        (status = 409, body = ErrorBody), (status = 422, body = ErrorBody)))]
async fn create_forecasts(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(input): Json<MrpForecastInput>,
) -> AppResult<(StatusCode, Json<Vec<MrpForecast>>)> {
    check_writable(&user)?;
    if input.periods.is_empty() || input.periods.len() > MAX_PERIODS {
        return Err(AppError::Validation(format!(
            "enter 1 to {MAX_PERIODS} periods"
        )));
    }
    let notes = check_notes(input.notes)?;
    let mut tx = state.db.begin().await?;
    let today = company_today(&mut tx, user.company_id).await?;
    for p in &input.periods {
        check_period(p)?;
        if p.period_end < today {
            return Err(AppError::Validation(format!(
                "the period from {} to {} is over",
                p.period_start, p.period_end
            )));
        }
    }
    let plannable: Option<bool> = sqlx::query_scalar(
        "SELECT active AND product_type <> 'service' FROM products.products WHERE id = $1",
    )
    .bind(input.product_id)
    .fetch_optional(&mut *tx)
    .await?;
    if plannable != Some(true) {
        return Err(AppError::Validation(
            "choose an active product that is not a service".into(),
        ));
    }
    lock_product(&mut tx, user.company_id, input.product_id).await?;
    let mut ids = Vec::with_capacity(input.periods.len());
    for p in &input.periods {
        check_free(&mut tx, user.company_id, input.product_id, p, None).await?;
        let id = new_id();
        sqlx::query(
            "INSERT INTO mrp.forecasts
                (id, company_id, product_id, period_start, period_end, quantity, notes, created_by)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
        )
        .bind(id)
        .bind(user.company_id)
        .bind(input.product_id)
        .bind(p.period_start)
        .bind(p.period_end)
        .bind(p.quantity)
        .bind(&notes)
        .bind(user.user_id)
        .execute(&mut *tx)
        .await?;
        audit::record(
            &mut tx,
            &user,
            "mrp_forecast",
            id,
            "created",
            data(input.product_id, p),
        )
        .await?;
        ids.push(id);
    }
    let out = load(&mut tx, user.company_id, &ids).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(out)))
}

/// The product of a forecast; the writers of its forecasts wait for each other from here.
async fn lock_forecast(conn: &mut PgConnection, company: Uuid, id: Uuid) -> AppResult<Uuid> {
    // The product of a forecast never changes.
    let product: Uuid = sqlx::query_scalar(
        "SELECT product_id FROM mrp.forecasts WHERE id = $1 AND company_id = $2",
    )
    .bind(id)
    .bind(company)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or(AppError::NotFound("forecast"))?;
    lock_product(conn, company, product).await?;
    Ok(product)
}

/// Changes the period, the quantity or the notes of a forecast.
#[utoipa::path(put, path = "/mrp/forecasts/{id}", tag = "mrp", params(("id" = Uuid, Path)),
    request_body = MrpForecastUpdate,
    responses((status = 200, body = MrpForecast), (status = 403, body = ErrorBody), (status = 404, body = ErrorBody),
        (status = 409, body = ErrorBody), (status = 422, body = ErrorBody)))]
async fn update_forecast(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<MrpForecastUpdate>,
) -> AppResult<Json<MrpForecast>> {
    check_writable(&user)?;
    let period = MrpForecastPeriod {
        period_start: input.period_start,
        period_end: input.period_end,
        quantity: input.quantity,
    };
    check_period(&period)?;
    let notes = check_notes(input.notes)?;
    let mut tx = state.db.begin().await?;
    let product = lock_forecast(&mut tx, user.company_id, id).await?;
    check_free(&mut tx, user.company_id, product, &period, Some(id)).await?;
    sqlx::query(
        "UPDATE mrp.forecasts SET period_start = $3, period_end = $4, quantity = $5, notes = $6,
                updated_at = now()
         WHERE id = $1 AND company_id = $2",
    )
    .bind(id)
    .bind(user.company_id)
    .bind(period.period_start)
    .bind(period.period_end)
    .bind(period.quantity)
    .bind(notes)
    .execute(&mut *tx)
    .await?;
    audit::record(
        &mut tx,
        &user,
        "mrp_forecast",
        id,
        "updated",
        data(product, &period),
    )
    .await?;
    // Deleted while this waited for the lock: then nothing was changed.
    let out = load(&mut tx, user.company_id, &[id])
        .await?
        .pop()
        .ok_or(AppError::NotFound("forecast"))?;
    tx.commit().await?;
    Ok(Json(out))
}

/// Removes a forecast: the next planning run no longer counts with it.
#[utoipa::path(delete, path = "/mrp/forecasts/{id}", tag = "mrp", params(("id" = Uuid, Path)),
    responses((status = 204), (status = 403, body = ErrorBody), (status = 404, body = ErrorBody)))]
async fn delete_forecast(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> AppResult<StatusCode> {
    check_writable(&user)?;
    let mut tx = state.db.begin().await?;
    let deleted: Option<(Uuid, NaiveDate, NaiveDate, Decimal)> = sqlx::query_as(
        "DELETE FROM mrp.forecasts WHERE id = $1 AND company_id = $2
         RETURNING product_id, period_start, period_end, quantity",
    )
    .bind(id)
    .bind(user.company_id)
    .fetch_optional(&mut *tx)
    .await?;
    let (product, period_start, period_end, quantity) =
        deleted.ok_or(AppError::NotFound("forecast"))?;
    let period = MrpForecastPeriod {
        period_start,
        period_end,
        quantity,
    };
    audit::record(
        &mut tx,
        &user,
        "mrp_forecast",
        id,
        "deleted",
        data(product, &period),
    )
    .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(list_forecasts, create_forecasts))
        .routes(routes!(update_forecast, delete_forecast))
}
