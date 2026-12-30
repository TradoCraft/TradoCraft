//! The API of the material requirements planning (ADR 0091): run the planning, read the proposals
//! and turn one into a purchase order or a production order, or dismiss it.
//!
//! No permission of its own: running and dismissing are for those who may write production (and
//! purchasing, for a purchase proposal); reading is for those who may read either.

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::Json;
use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgConnection};
use tradocraft_core::{audit, AppError, AppResult, AppState, CurrentUser, Permission};
use utoipa::{IntoParams, ToSchema};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use uuid::Uuid;

use crate::run::{lock_company, run_locked, RunMode, DEFAULT_HORIZON_DAYS};

type ErrorBody = tradocraft_core::error::ErrorBody;

/// A planning run.
#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct MrpRun {
    pub id: Uuid,
    pub number: String,
    /// The day the plan started from.
    pub planned_on: NaiveDate,
    pub horizon_days: i32,
    /// How many proposals it made.
    pub proposals: i32,
    /// The worker made it by the schedule; nobody pressed the button.
    pub automatic: bool,
    pub created_at: DateTime<Utc>,
}

/// What a proposed quantity is for.
#[derive(Debug, Serialize, ToSchema)]
pub struct MrpPeg {
    /// `sales_order`, `production_order`, `purchase_order`, `forecast` or `planned` (a component of a
    /// proposed build).
    pub kind: String,
    /// The order or the forecast, when the requirement is one.
    pub id: Option<Uuid>,
    /// The number of the order; the first and last day of a forecast (`2027-01-01/2027-01-31`).
    pub number: String,
    /// The quantity of that requirement.
    #[schema(value_type = String)]
    pub quantity: Decimal,
}

/// A proposal to buy or build.
#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct MrpProposal {
    pub id: Uuid,
    pub run_id: Uuid,
    pub run_number: String,
    pub product_id: Uuid,
    pub product_code: String,
    pub product_name: String,
    /// `purchase` or `production`.
    pub kind: String,
    #[schema(value_type = String)]
    pub quantity: Decimal,
    /// When the stock is needed.
    pub need_date: NaiveDate,
    /// When to order, or to start the build.
    pub order_date: NaiveDate,
    /// The lead time reaches past the need date: the goods will be late.
    pub late: bool,
    pub supplier_id: Option<Uuid>,
    pub supplier_name: Option<String>,
    /// `demand` (a requirement is not covered) or `safety_stock`.
    pub reason: String,
    /// What the quantity is for.
    #[schema(value_type = Vec<MrpPeg>)]
    pub pegging: serde_json::Value,
    /// `open`, `converted`, `dismissed` or `superseded` (a later run replaced it).
    pub status: String,
    /// The purchase order or production order made from it (or rescheduled).
    pub converted_to: Option<Uuid>,
    pub converted_at: Option<DateTime<Utc>>,
    #[schema(required = false)]
    pub target_kind: Option<String>,
    #[schema(required = false)]
    pub target_order_id: Option<Uuid>,
    #[schema(required = false)]
    pub target_order_number: Option<String>,
    #[schema(required = false)]
    pub target_order_status: Option<String>,
    #[sqlx(rename = "current_due_date")]
    #[schema(required = false)]
    pub current_date: Option<NaiveDate>,
}

const SELECT_PROPOSAL: &str = "SELECT p.id, p.run_id, r.number AS run_number, p.product_id,
        pr.code AS product_code, pr.name AS product_name, p.kind, p.quantity, p.need_date,
        p.order_date, p.late, p.supplier_id, s.name AS supplier_name, p.reason, p.pegging,
        p.status, p.converted_to, p.converted_at, p.target_kind, p.target_order_id,
        p.target_order_number, p.target_order_status, p.current_due_date
    FROM mrp.proposals p
    JOIN mrp.runs r ON r.id = p.run_id
    JOIN products.products pr ON pr.id = p.product_id
    LEFT JOIN purchasing.suppliers s ON s.id = p.supplier_id";

/// Ensures the caller may read at least one of purchasing or production proposals.
pub(crate) fn check_readable(user: &CurrentUser) -> AppResult<(bool, bool)> {
    let can_buy = user.can(Permission::PurchasingRead);
    let can_build = user.can(Permission::ProductionRead);
    if !can_buy && !can_build {
        user.require(Permission::ProductionRead)?;
    }
    Ok((can_buy, can_build))
}

#[derive(Debug, Default, Deserialize, ToSchema)]
pub struct MrpRunInput {
    /// How many days ahead to plan; default 90, at most 730.
    pub horizon_days: Option<i32>,
    /// A full regeneration by default. Net change replans affected products when a baseline matches.
    pub mode: Option<RunMode>,
}

/// Plans the requirements of the company: what customers wait for and what production uses, against
/// stock and what is on order, and proposes what to buy or build. The open proposals of earlier runs
/// are replaced within the scope of the run. Nothing is ordered until a proposal is converted.
#[utoipa::path(post, path = "/mrp/runs", tag = "mrp", request_body = MrpRunInput,
    responses((status = 201, body = MrpRun), (status = 403, body = ErrorBody), (status = 422, body = ErrorBody)))]
async fn start_run(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(input): Json<MrpRunInput>,
) -> AppResult<(StatusCode, Json<MrpRun>)> {
    user.require(Permission::ProductionWrite)?;
    let outcome = run_locked(
        &state.db,
        &user,
        input.horizon_days.unwrap_or(DEFAULT_HORIZON_DAYS),
        input.mode.unwrap_or_default(),
    )
    .await?;
    let mut conn = state.db.acquire().await?;
    let out = load_run(&mut conn, user.company_id, outcome.id).await?;
    Ok((StatusCode::CREATED, Json(out)))
}

async fn load_run(conn: &mut PgConnection, company: Uuid, id: Uuid) -> AppResult<MrpRun> {
    sqlx::query_as(
        "SELECT id, number, planned_on, horizon_days, proposals, run_by IS NULL AS automatic, created_at
         FROM mrp.runs WHERE id = $1 AND company_id = $2",
    )
    .bind(id)
    .bind(company)
    .fetch_optional(conn)
    .await?
    .ok_or(AppError::NotFound("run"))
}

/// The latest runs, newest first (at most 20).
#[utoipa::path(get, path = "/mrp/runs", tag = "mrp",
    responses((status = 200, body = Vec<MrpRun>), (status = 403, body = ErrorBody)))]
async fn list_runs(
    State(state): State<AppState>,
    user: CurrentUser,
) -> AppResult<Json<Vec<MrpRun>>> {
    check_readable(&user)?;
    Ok(Json(
        sqlx::query_as(
            "SELECT id, number, planned_on, horizon_days, proposals, run_by IS NULL AS automatic, created_at
             FROM mrp.runs WHERE company_id = $1 ORDER BY created_at DESC LIMIT 20",
        )
        .bind(user.company_id)
        .fetch_all(&state.db)
        .await?,
    ))
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct ProposalParams {
    /// `open` (default), `converted`, `dismissed`, `superseded` or `all`.
    pub status: Option<String>,
    /// `purchase` or `production`.
    pub kind: Option<String>,
    pub product_id: Option<Uuid>,
    pub run_id: Option<Uuid>,
    /// How many to return: 1 to 500, default 100.
    pub limit: Option<i64>,
    /// Continue after this proposal (the last of the previous page): the list is ordered by the day
    /// to order, the need date, the product code and the id, so the next page starts right after it.
    pub after: Option<Uuid>,
}

/// The proposals, by the day to order, a page at a time (`limit`, and `after` with the id of the
/// last one of the page before). What the user may not read (production or purchasing) is left out.
#[utoipa::path(get, path = "/mrp/proposals", tag = "mrp", params(ProposalParams),
    responses((status = 200, body = Vec<MrpProposal>), (status = 403, body = ErrorBody), (status = 422, body = ErrorBody)))]
async fn list_proposals(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(p): Query<ProposalParams>,
) -> AppResult<Json<Vec<MrpProposal>>> {
    let (can_buy, can_build) = check_readable(&user)?;
    let status = match p.status.as_deref().unwrap_or("open") {
        "all" => None,
        s @ ("open" | "converted" | "dismissed" | "superseded") => Some(s.to_string()),
        other => {
            return Err(AppError::Validation(format!("unknown status {other}")));
        }
    };
    if let Some(k) = p.kind.as_deref()
        && !matches!(
            k,
            "purchase" | "production" | "reschedule_in" | "reschedule_out"
        )
    {
        return Err(AppError::Validation(format!("unknown kind {k}")));
    }
    if let Some(after) = p.after {
        let known: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM mrp.proposals WHERE id = $1 AND company_id = $2)",
        )
        .bind(after)
        .bind(user.company_id)
        .fetch_one(&state.db)
        .await?;
        if !known {
            return Err(AppError::Validation(
                "after is not a proposal of this company".into(),
            ));
        }
    }
    Ok(Json(
        sqlx::query_as(sqlx::AssertSqlSafe(format!(
            "{SELECT_PROPOSAL}
             WHERE p.company_id = $1 AND ($2::text IS NULL OR p.status = $2)
               AND ($3::text IS NULL OR p.kind = $3) AND ($4::uuid IS NULL OR p.product_id = $4)
               AND ($5::uuid IS NULL OR p.run_id = $5)
               AND (
                    ($6 AND (p.kind = 'purchase' OR (p.kind IN ('reschedule_in', 'reschedule_out') AND p.target_kind = 'purchase_order')))
                    OR ($7 AND (p.kind = 'production' OR (p.kind IN ('reschedule_in', 'reschedule_out') AND p.target_kind = 'production_order')))
               )
               AND ($8::uuid IS NULL OR (p.order_date, p.need_date, pr.code, p.id) > (
                    SELECT a.order_date, a.need_date, ap.code, a.id
                    FROM mrp.proposals a JOIN products.products ap ON ap.id = a.product_id
                    WHERE a.id = $8 AND a.company_id = $1))
             ORDER BY p.order_date, p.need_date, pr.code, p.id LIMIT $9"
        )))
        .bind(user.company_id)
        .bind(status)
        .bind(p.kind)
        .bind(p.product_id)
        .bind(p.run_id)
        .bind(can_buy)
        .bind(can_build)
        .bind(p.after)
        .bind(p.limit.unwrap_or(100).clamp(1, 500))
        .fetch_all(&state.db)
        .await?,
    ))
}

async fn load_proposal(conn: &mut PgConnection, company: Uuid, id: Uuid) -> AppResult<MrpProposal> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{SELECT_PROPOSAL} WHERE p.id = $1 AND p.company_id = $2"
    )))
    .bind(id)
    .bind(company)
    .fetch_optional(conn)
    .await?
    .ok_or(AppError::NotFound("proposal"))
}

#[derive(FromRow)]
struct Locked {
    kind: String,
    product_id: Uuid,
    quantity: Decimal,
    need_date: NaiveDate,
    order_date: NaiveDate,
    supplier_id: Option<Uuid>,
    status: String,
    run_number: String,
    target_kind: Option<String>,
    target_order_id: Option<Uuid>,
    target_order_status: Option<String>,
    current_due_date: Option<NaiveDate>,
}

/// Locks an open proposal and checks who may act on it: a purchase proposal (or PO reschedule)
/// needs purchasing rights, a production proposal (or MO reschedule) production rights.
async fn lock_open(conn: &mut PgConnection, user: &CurrentUser, id: Uuid) -> AppResult<Locked> {
    // Which of the two rights it takes depends on the proposal; without either, nothing is read.
    user.require_any(&[Permission::PurchasingWrite, Permission::ProductionWrite])?;
    // After a run in progress, which may have replaced the proposal; and before the next run.
    lock_company(conn, user.company_id).await?;
    let p: Locked = sqlx::query_as(
        "SELECT p.kind, p.product_id, p.quantity, p.need_date, p.order_date, p.supplier_id,
                p.status, r.number AS run_number, p.target_kind, p.target_order_id,
                p.target_order_status, p.current_due_date
         FROM mrp.proposals p JOIN mrp.runs r ON r.id = p.run_id
         WHERE p.id = $1 AND p.company_id = $2 FOR UPDATE OF p",
    )
    .bind(id)
    .bind(user.company_id)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or(AppError::NotFound("proposal"))?;
    let is_purchasing = p.kind == "purchase" || p.target_kind.as_deref() == Some("purchase_order");
    user.require(if is_purchasing {
        Permission::PurchasingWrite
    } else {
        Permission::ProductionWrite
    })?;
    if p.status != "open" {
        return Err(AppError::Conflict(format!(
            "the proposal is {}; only an open proposal can be acted on",
            p.status
        )));
    }
    Ok(p)
}

#[derive(Debug, Default, Deserialize, ToSchema)]
pub struct MrpConvertInput {
    /// For a purchase: the supplier, when the proposal has none (the product has no preferred one).
    pub supplier_id: Option<Uuid>,
    /// For a production order: the division that builds it; defaults to the one that normally does.
    pub division_id: Option<Uuid>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct MrpConversion {
    pub proposal: MrpProposal,
    /// The purchase order (draft) or the production order made.
    pub converted_to: Uuid,
    /// Its number.
    pub number: String,
}

/// Turns an open proposal into a draft purchase order (for the supplier of the proposal, at the
/// price of its supplier product, or the standard cost) or a released production order (for stock,
/// ready on the need date). Nothing is approved or sent.
#[utoipa::path(post, path = "/mrp/proposals/{id}/convert", tag = "mrp", params(("id" = Uuid, Path)),
    request_body = MrpConvertInput,
    responses((status = 200, body = MrpConversion), (status = 403, body = ErrorBody), (status = 404, body = ErrorBody),
        (status = 409, body = ErrorBody), (status = 422, body = ErrorBody)))]
async fn convert_proposal(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<MrpConvertInput>,
) -> AppResult<Json<MrpConversion>> {
    let mut tx = state.db.begin().await?;
    let p = lock_open(&mut tx, &user, id).await?;
    let note = format!("From the planning run {}", p.run_number);
    let (to, number) = if p.kind == "reschedule_in" || p.kind == "reschedule_out" {
        apply_reschedule(&mut tx, &user, &p).await?
    } else if p.kind == "purchase" {
        let supplier = input.supplier_id.or(p.supplier_id).ok_or_else(|| {
            AppError::Validation("the product has no preferred supplier: choose one".into())
        })?;
        let terms: Option<(String, String)> = sqlx::query_as(
            "SELECT supplier_product_code, currency FROM purchasing.supplier_products
             WHERE company_id = $1 AND supplier_id = $2 AND product_id = $3",
        )
        .bind(user.company_id)
        .bind(supplier)
        .bind(p.product_id)
        .fetch_optional(&mut *tx)
        .await?;
        // The supplier's price for this quantity today, after its discount (ADR 0112); without
        // one, the standard cost. The order is in the currency the price is in: the supplier
        // product's own currency, or the company's for the standard cost. The supplier's
        // default currency only applies to orders typed in by a buyer.
        let quote = tradocraft_purchasing::supplier_prices::quote(
            &mut tx,
            user.company_id,
            supplier,
            p.product_id,
            Some(p.quantity),
            tradocraft_core::today(),
        )
        .await?;
        let (unit_price, currency) = match (quote, &terms) {
            (Some(quote), Some((_, currency))) => (quote.net, currency.clone()),
            _ => (
                sqlx::query_scalar::<_, Option<Decimal>>(
                    "SELECT standard_cost FROM products.products WHERE id = $1",
                )
                .bind(p.product_id)
                .fetch_one(&mut *tx)
                .await?
                .unwrap_or(Decimal::ZERO),
                sqlx::query_scalar::<_, String>(
                    "SELECT currency::text FROM core.companies WHERE id = $1",
                )
                .bind(user.company_id)
                .fetch_one(&mut *tx)
                .await?,
            ),
        };
        let po = tradocraft_purchasing::orders::create(
            &mut tx,
            &user,
            tradocraft_purchasing::orders::NewPurchaseOrderInput {
                supplier_id: supplier,
                order_date: Some(tradocraft_core::today()),
                expected_delivery_date: Some(p.need_date),
                currency: Some(currency),
                notes: Some(note),
                lines: vec![tradocraft_purchasing::orders::NewPoLineInput {
                    product_id: p.product_id,
                    supplier_product_code: terms.map(|(c, _)| c).filter(|c| !c.is_empty()),
                    description: None,
                    quantity: p.quantity,
                    unit_price,
                    vat_rate: None,
                }],
                analytics: vec![],
            },
        )
        .await?;
        (po.summary.id, po.summary.number)
    } else {
        tradocraft_production::orders::release_for_stock(
            &mut tx,
            &user,
            p.product_id,
            p.quantity,
            input.division_id,
            Some(p.need_date),
            Some(p.order_date),
            note,
        )
        .await?
    };
    sqlx::query(
        "UPDATE mrp.proposals SET status = 'converted', converted_to = $2, converted_at = now(),
                converted_by = $3 WHERE id = $1",
    )
    .bind(id)
    .bind(to)
    .bind(user.user_id)
    .execute(&mut *tx)
    .await?;
    audit::record(
        &mut tx,
        &user,
        "mrp_proposal",
        id,
        "converted",
        serde_json::json!({ "kind": p.kind, "to": to, "number": number }),
    )
    .await?;
    let proposal = load_proposal(&mut tx, user.company_id, id).await?;
    tx.commit().await?;
    Ok(Json(MrpConversion {
        proposal,
        converted_to: to,
        number,
    }))
}

/// Applies a `reschedule_in` or `reschedule_out` proposal after verifying at write time that the
/// target order still has the recorded `status` and due date (ADR 0106).
async fn apply_reschedule(
    conn: &mut PgConnection,
    user: &CurrentUser,
    p: &Locked,
) -> AppResult<(Uuid, String)> {
    let target_id = p.target_order_id.ok_or(AppError::Validation(
        "reschedule proposal has no target order".into(),
    ))?;
    let expected_status = p
        .target_order_status
        .as_deref()
        .ok_or(AppError::Validation(
            "reschedule proposal has no recorded status".into(),
        ))?;
    match p.target_kind.as_deref() {
        Some("purchase_order") => {
            let (number, status, current_due): (String, String, Option<NaiveDate>) =
                sqlx::query_as(
                    "SELECT number, status, expected_delivery_date
                 FROM purchasing.purchase_orders
                 WHERE id = $1 AND company_id = $2 FOR UPDATE",
                )
                .bind(target_id)
                .bind(user.company_id)
                .fetch_optional(&mut *conn)
                .await?
                .ok_or(AppError::NotFound("purchase order"))?;
            if status != expected_status || current_due != p.current_due_date {
                return Err(AppError::Conflict(
                    "the purchase order changed since the planning run; run MRP again".into(),
                ));
            }
            sqlx::query(
                "UPDATE purchasing.purchase_orders
                 SET expected_delivery_date = $3, updated_at = now()
                 WHERE id = $1 AND company_id = $2",
            )
            .bind(target_id)
            .bind(user.company_id)
            .bind(p.need_date)
            .execute(&mut *conn)
            .await?;
            audit::record(
                conn,
                user,
                "purchase_order",
                target_id,
                "rescheduled",
                serde_json::json!({
                    "number": number,
                    "from": current_due,
                    "to": p.need_date,
                    "run": p.run_number,
                }),
            )
            .await?;
            Ok((target_id, number))
        }
        Some("production_order") => {
            let (number, status, current_due, planned_start, order_id): (
                String,
                String,
                Option<NaiveDate>,
                Option<NaiveDate>,
                Option<Uuid>,
            ) = sqlx::query_as(
                "SELECT number, status, planned_ready_date, planned_start_date, order_id
                 FROM production.production_orders
                 WHERE id = $1 AND company_id = $2 FOR UPDATE",
            )
            .bind(target_id)
            .bind(user.company_id)
            .fetch_optional(&mut *conn)
            .await?
            .ok_or(AppError::NotFound("production order"))?;
            if status != expected_status || current_due != p.current_due_date {
                return Err(AppError::Conflict(
                    "the production order changed since the planning run; run MRP again".into(),
                ));
            }
            if let Some(start) = planned_start
                && p.need_date < start
            {
                return Err(AppError::Conflict(format!(
                    "cannot reschedule production order {number} ready date ({}) before its planned start date ({start})",
                    p.need_date
                )));
            }
            sqlx::query(
                "UPDATE production.production_orders
                 SET planned_ready_date = $3, updated_at = now()
                 WHERE id = $1 AND company_id = $2",
            )
            .bind(target_id)
            .bind(user.company_id)
            .bind(p.need_date)
            .execute(&mut *conn)
            .await?;
            if let Some(sales_order_id) = order_id {
                tradocraft_production::orders::sync_order_status(conn, user, sales_order_id)
                    .await?;
            }
            audit::record(
                conn,
                user,
                "production_order",
                target_id,
                "rescheduled",
                serde_json::json!({
                    "number": number,
                    "from": current_due,
                    "to": p.need_date,
                    "run": p.run_number,
                }),
            )
            .await?;
            Ok((target_id, number))
        }
        _ => Err(AppError::Validation(
            "reschedule proposal has an unknown target kind".into(),
        )),
    }
}

/// Dismisses an open proposal: it stays in the list of dismissed ones and is not proposed again
/// by itself (a later run looks at the requirements afresh).
#[utoipa::path(post, path = "/mrp/proposals/{id}/dismiss", tag = "mrp", params(("id" = Uuid, Path)),
    responses((status = 200, body = MrpProposal), (status = 403, body = ErrorBody), (status = 404, body = ErrorBody),
        (status = 409, body = ErrorBody)))]
async fn dismiss_proposal(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<MrpProposal>> {
    let mut tx = state.db.begin().await?;
    let p = lock_open(&mut tx, &user, id).await?;
    sqlx::query("UPDATE mrp.proposals SET status = 'dismissed' WHERE id = $1")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    audit::record(
        &mut tx,
        &user,
        "mrp_proposal",
        id,
        "dismissed",
        serde_json::json!({ "kind": p.kind, "product_id": p.product_id }),
    )
    .await?;
    let out = load_proposal(&mut tx, user.company_id, id).await?;
    tx.commit().await?;
    Ok(Json(out))
}

/// The routes of the planning.
pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(start_run, list_runs))
        .routes(routes!(list_proposals))
        .routes(routes!(convert_proposal))
        .routes(routes!(dismiss_proposal))
        .merge(crate::schedule::router())
        .merge(crate::forecast::router())
}
