//! Calling goods back (ADR 0162): a recall of a lot or serial unit keeps the customers who have
//! the goods, what they received, and whether each of them was dealt with. The mail merge
//! (ADR 0098) writes to those who were not.

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::Json;
use chrono::{DateTime, Datelike, Utc};
use serde::{Deserialize, Serialize};
use sqlx::types::Json as Jsonb;
use sqlx::{FromRow, PgConnection};
use tradocraft_core::numbering::next_number;
use tradocraft_core::{audit, new_id, AppError, AppResult, AppState, CurrentUser, Permission};
use utoipa::{IntoParams, ToSchema};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use uuid::Uuid;

use crate::trace::{full_trace, may_see, FullTrace, ReceivedGoods};

type ErrorBody = tradocraft_core::error::ErrorBody;

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct Recall {
    pub id: Uuid,
    pub number: String,
    pub lot_id: Option<Uuid>,
    pub serial_unit_id: Option<Uuid>,
    pub product_id: Uuid,
    pub product_code: String,
    pub product_name: String,
    /// The lot or serial number.
    pub item_number: String,
    /// The quality of the lot (available | quarantine | blocked), or the status of the unit.
    pub item_status: String,
    pub reason: String,
    /// open | closed
    pub status: String,
    pub created_by_name: String,
    pub created_at: DateTime<Utc>,
    pub closed_by_name: Option<String>,
    pub closed_at: Option<DateTime<Utc>>,
    pub customer_count: i64,
    /// Customers who were dealt with.
    pub handled_count: i64,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct RecallPage {
    pub items: Vec<Recall>,
    pub total: i64,
}

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct RecallCustomer {
    pub customer_id: Uuid,
    pub customer_name: String,
    /// Found by the trace; otherwise added by hand.
    pub from_trace: bool,
    #[schema(value_type = Vec<ReceivedGoods>)]
    pub goods: Jsonb<Vec<ReceivedGoods>>,
    pub note: String,
    pub handled_by_name: Option<String>,
    pub handled_at: Option<DateTime<Utc>>,
    /// The last mail about this recall: queued | sent | failed. Empty when there was none.
    pub mail: Option<String>,
    pub mail_error: Option<String>,
    pub mailed_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct RecallDetail {
    pub recall: Recall,
    pub customers: Vec<RecallCustomer>,
    /// Customers the trace finds now who are not on the list: `refresh` adds them.
    pub new_customers: i64,
    /// Goods went into products without lots or serial numbers, so somebody may be missing.
    pub open_ends: bool,
    /// How often the goods went out without a customer being named.
    pub issues_without_customer: i64,
    /// There were more lots and units than can be followed.
    pub truncated: bool,
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct RecallParams {
    /// open | closed
    pub status: Option<String>,
    /// Part of the recall, lot or serial number, or of the product code or name.
    pub q: Option<String>,
    /// Page size (default 50, at most 200).
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct RecallInput {
    /// The lot, or else the serial unit.
    pub lot_id: Option<Uuid>,
    pub serial_unit_id: Option<Uuid>,
    pub reason: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct RecallCustomerInput {
    pub customer_id: Uuid,
    #[serde(default)]
    pub note: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct RecallCustomerUpdate {
    /// Dealt with: gets no more mail about this recall.
    pub handled: bool,
    #[serde(default)]
    pub note: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum RecallStatus {
    Open,
    Closed,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct RecallStatusInput {
    pub status: RecallStatus,
}

const SELECT_RECALL: &str =
    "SELECT r.id, r.number, r.lot_id, r.serial_unit_id, p.id AS product_id, p.code AS product_code,
        p.name AS product_name, COALESCE(l.lot_number, s.serial_number) AS item_number,
        COALESCE(l.status, s.status) AS item_status, r.reason, r.status,
        cu.display_name AS created_by_name, r.created_at, xu.display_name AS closed_by_name, r.closed_at,
        (SELECT count(*) FROM inventory.recall_customers c
         WHERE c.company_id = r.company_id AND c.recall_id = r.id) AS customer_count,
        (SELECT count(*) FROM inventory.recall_customers c
         WHERE c.company_id = r.company_id AND c.recall_id = r.id AND c.handled_at IS NOT NULL) AS handled_count
     FROM inventory.recalls r
     LEFT JOIN inventory.lots l ON l.id = r.lot_id
     LEFT JOIN engineering.serial_units s ON s.id = r.serial_unit_id
     JOIN products.products p ON p.id = COALESCE(l.product_id, s.product_id)
     JOIN core.users cu ON cu.id = r.created_by
     LEFT JOIN core.users xu ON xu.id = r.closed_by
     WHERE r.company_id = $1";

fn may_read(user: &CurrentUser) -> AppResult<()> {
    user.require(Permission::InventoryRead)?;
    user.require(Permission::CustomersRead)
}

fn may_write(user: &CurrentUser) -> AppResult<()> {
    user.require(Permission::InventoryWrite)?;
    user.require(Permission::CustomersRead)
}

async fn load(conn: &mut PgConnection, company_id: Uuid, id: Uuid) -> AppResult<Recall> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{SELECT_RECALL} AND r.id = $2"
    )))
    .bind(company_id)
    .bind(id)
    .fetch_optional(conn)
    .await?
    .ok_or(AppError::NotFound("recall"))
}

async fn trace_of(
    conn: &mut PgConnection,
    company_id: Uuid,
    lot: Option<Uuid>,
    unit: Option<Uuid>,
) -> AppResult<FullTrace> {
    match (lot, unit) {
        (Some(id), None) => full_trace(conn, company_id, id, "lot").await,
        (None, Some(id)) => full_trace(conn, company_id, id, "serial").await,
        _ => Err(AppError::Validation(
            "a recall is of one lot or of one serial unit".into(),
        )),
    }
}

/// The recall as `user` may see it: all customers, but no numbers of documents they may not read.
async fn detail(conn: &mut PgConnection, user: &CurrentUser, id: Uuid) -> AppResult<RecallDetail> {
    let company_id = user.company_id;
    let recall = load(&mut *conn, company_id, id).await?;
    let mut customers: Vec<RecallCustomer> = sqlx::query_as(
        "SELECT c.customer_id, k.name AS customer_name, c.from_trace, c.goods, c.note,
                u.display_name AS handled_by_name, c.handled_at,
                mail.delivery AS mail, mail.delivery_error AS mail_error, mail.confirmed_at AS mailed_at
         FROM inventory.recall_customers c
         JOIN crm.customers k ON k.id = c.customer_id
         LEFT JOIN core.users u ON u.id = c.handled_by
         LEFT JOIN LATERAL (
             SELECT o.delivery, o.delivery_error, m.confirmed_at
             FROM crm.mailings m JOIN crm.mailing_deliveries d ON d.mailing_id = m.id
             JOIN core.mail_outbox o ON o.id = d.outbox_id
             WHERE m.company_id = c.company_id AND m.recall_id = c.recall_id AND d.customer_id = c.customer_id
             ORDER BY m.confirmed_at DESC, m.id DESC LIMIT 1) mail ON true
         WHERE c.company_id = $1 AND c.recall_id = $2
         ORDER BY c.handled_at IS NOT NULL, lower(k.name), k.id",
    )
    .bind(company_id)
    .bind(id)
    .fetch_all(&mut *conn)
    .await?;
    for g in customers.iter_mut().flat_map(|c| c.goods.0.iter_mut()) {
        if !may_see(user, g.document_type.as_deref()) {
            g.document_number = None;
        }
    }
    let found = trace_of(conn, company_id, recall.lot_id, recall.serial_unit_id).await?;
    let new_customers = found
        .goods
        .keys()
        .filter(|id| !customers.iter().any(|c| c.customer_id == **id))
        .count() as i64;
    Ok(RecallDetail {
        recall,
        customers,
        new_customers,
        open_ends: found.trace.uses.iter().any(|i| i.kind == "untracked"),
        issues_without_customer: found.trace.issues_without_customer,
        truncated: found.trace.truncated,
    })
}

/// Holds the recall until the change commits: the mail merge waits for it, and it for the mail
/// merge. Returns the lot or unit.
async fn lock_open(
    conn: &mut PgConnection,
    company_id: Uuid,
    id: Uuid,
) -> AppResult<(Option<Uuid>, Option<Uuid>)> {
    let (lot, unit, status): (Option<Uuid>, Option<Uuid>, String) = sqlx::query_as(
        "SELECT lot_id, serial_unit_id, status FROM inventory.recalls
         WHERE id = $1 AND company_id = $2 FOR UPDATE",
    )
    .bind(id)
    .bind(company_id)
    .fetch_optional(conn)
    .await?
    .ok_or(AppError::NotFound("recall"))?;
    if status != "open" {
        return Err(AppError::Conflict(
            "the recall is closed; open it again first".into(),
        ));
    }
    Ok((lot, unit))
}

/// Puts the customers of the trace on the list. Nobody is taken off: who gave the goods back since
/// may still need an answer. Returns how many were added.
async fn add_found(
    conn: &mut PgConnection,
    company_id: Uuid,
    id: Uuid,
    found: &FullTrace,
) -> AppResult<i64> {
    let mut added = 0;
    for (customer, goods) in &found.goods {
        let new: bool = sqlx::query_scalar(
            "INSERT INTO inventory.recall_customers (recall_id, customer_id, company_id, from_trace, goods)
             VALUES ($1, $2, $3, true, $4)
             ON CONFLICT (recall_id, customer_id) DO UPDATE SET goods = excluded.goods, from_trace = true
             RETURNING xmax = 0",
        )
        .bind(id)
        .bind(customer)
        .bind(company_id)
        .bind(Jsonb(goods))
        .fetch_one(&mut *conn)
        .await?;
        added += i64::from(new);
    }
    Ok(added)
}

/// Recalls, the newest first.
#[utoipa::path(get, path = "/inventory/recalls", tag = "inventory", params(RecallParams),
    responses((status = 200, body = RecallPage)))]
async fn list_recalls(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(p): Query<RecallParams>,
) -> AppResult<Json<RecallPage>> {
    may_read(&user)?;
    let filter = format!(
        "AND ($2::text IS NULL OR r.status = $2)
           AND ($3::text IS NULL OR {} OR {} OR {} OR {} OR {})",
        tradocraft_core::search::matches("r.number", "$3"),
        tradocraft_core::search::matches("l.lot_number", "$3"),
        tradocraft_core::search::matches("s.serial_number", "$3"),
        tradocraft_core::search::matches("p.code", "$3"),
        tradocraft_core::search::matches("p.name", "$3"),
    );
    let pattern = tradocraft_core::search::pattern(p.q.as_deref());
    let items = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{SELECT_RECALL} {filter} ORDER BY r.created_at DESC, r.id DESC LIMIT $4 OFFSET $5"
    )))
    .bind(user.company_id)
    .bind(&p.status)
    .bind(&pattern)
    .bind(p.limit.unwrap_or(50).clamp(1, 200))
    .bind(p.offset.unwrap_or(0).max(0))
    .fetch_all(&state.db)
    .await?;
    let total = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "SELECT count(*) FROM ({SELECT_RECALL} {filter}) found"
    )))
    .bind(user.company_id)
    .bind(&p.status)
    .bind(&pattern)
    .fetch_one(&state.db)
    .await?;
    Ok(Json(RecallPage { items, total }))
}

#[utoipa::path(get, path = "/inventory/recalls/{id}", tag = "inventory", params(("id" = Uuid, Path)),
    responses((status = 200, body = RecallDetail), (status = 404, body = ErrorBody)))]
async fn get_recall(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<RecallDetail>> {
    may_read(&user)?;
    let mut conn = state.db.acquire().await?;
    Ok(Json(detail(&mut conn, &user, id).await?))
}

/// Starts a recall of a lot or serial unit with the customers its trace finds. The lot itself is
/// not blocked by this.
#[utoipa::path(post, path = "/inventory/recalls", tag = "inventory", request_body = RecallInput,
    responses((status = 201, body = RecallDetail), (status = 404, body = ErrorBody),
              (status = 409, body = ErrorBody), (status = 422, body = ErrorBody)))]
async fn create_recall(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(input): Json<RecallInput>,
) -> AppResult<(StatusCode, Json<RecallDetail>)> {
    may_write(&user)?;
    let reason = input.reason.trim();
    if reason.is_empty() {
        return Err(AppError::Validation("give a reason".into()));
    }
    let mut tx = state.db.begin().await?;
    let found = trace_of(&mut tx, user.company_id, input.lot_id, input.serial_unit_id).await?;
    let year = tradocraft_core::today().year();
    let n = next_number(&mut tx, user.company_id, "RCL", year).await?;
    let number = format!("RCL-{year}-{n:05}");
    let id = new_id();
    let created = sqlx::query(
        "INSERT INTO inventory.recalls (id, company_id, number, lot_id, serial_unit_id, reason, created_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7) ON CONFLICT DO NOTHING",
    )
    .bind(id)
    .bind(user.company_id)
    .bind(&number)
    .bind(input.lot_id)
    .bind(input.serial_unit_id)
    .bind(reason)
    .bind(user.user_id)
    .execute(&mut *tx)
    .await?;
    if created.rows_affected() == 0 {
        return Err(AppError::Conflict(
            "there is an open recall of this already".into(),
        ));
    }
    let customers = add_found(&mut tx, user.company_id, id, &found).await?;
    audit::record(
        &mut tx,
        &user,
        "recall",
        id,
        "created",
        serde_json::json!({ "number": number, "reason": reason, "customers": customers }),
    )
    .await?;
    let d = detail(&mut tx, &user, id).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(d)))
}

/// Follows the goods again and adds the customers who received some since.
#[utoipa::path(post, path = "/inventory/recalls/{id}/refresh", tag = "inventory", params(("id" = Uuid, Path)),
    responses((status = 200, body = RecallDetail), (status = 404, body = ErrorBody), (status = 409, body = ErrorBody)))]
async fn refresh_recall(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<RecallDetail>> {
    may_write(&user)?;
    let mut tx = state.db.begin().await?;
    let (lot, unit) = lock_open(&mut tx, user.company_id, id).await?;
    let found = trace_of(&mut tx, user.company_id, lot, unit).await?;
    let added = add_found(&mut tx, user.company_id, id, &found).await?;
    if added > 0 {
        audit::record(
            &mut tx,
            &user,
            "recall",
            id,
            "customers_added",
            serde_json::json!({ "customers": added }),
        )
        .await?;
    }
    let d = detail(&mut tx, &user, id).await?;
    tx.commit().await?;
    Ok(Json(d))
}

/// Adds a customer the trace could not find.
#[utoipa::path(post, path = "/inventory/recalls/{id}/customers", tag = "inventory", params(("id" = Uuid, Path)),
    request_body = RecallCustomerInput,
    responses((status = 200, body = RecallDetail), (status = 404, body = ErrorBody), (status = 409, body = ErrorBody)))]
async fn add_recall_customer(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<RecallCustomerInput>,
) -> AppResult<Json<RecallDetail>> {
    may_write(&user)?;
    let mut tx = state.db.begin().await?;
    lock_open(&mut tx, user.company_id, id).await?;
    let known: bool =
        sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM crm.customers WHERE id = $1)")
            .bind(input.customer_id)
            .fetch_one(&mut *tx)
            .await?;
    if !known {
        return Err(AppError::NotFound("customer"));
    }
    let added = sqlx::query(
        "INSERT INTO inventory.recall_customers (recall_id, customer_id, company_id, from_trace, note)
         VALUES ($1, $2, $3, false, $4) ON CONFLICT DO NOTHING",
    )
    .bind(id)
    .bind(input.customer_id)
    .bind(user.company_id)
    .bind(input.note.trim())
    .execute(&mut *tx)
    .await?;
    if added.rows_affected() == 0 {
        return Err(AppError::Conflict(
            "this customer is on the list already".into(),
        ));
    }
    audit::record(
        &mut tx,
        &user,
        "recall",
        id,
        "customer_added",
        serde_json::json!({ "customer_id": input.customer_id }),
    )
    .await?;
    let d = detail(&mut tx, &user, id).await?;
    tx.commit().await?;
    Ok(Json(d))
}

/// Stops mail about the recall to a customer that the worker has not picked up yet. It stays in the
/// history as failed, with the reason; what is being sent right now (row locked) is skipped.
async fn cancel_mail(
    conn: &mut PgConnection,
    company_id: Uuid,
    recall: Uuid,
    customer: Uuid,
) -> AppResult<()> {
    sqlx::query(
        "UPDATE core.mail_outbox SET delivery = 'failed',
                delivery_error = 'not sent: the customer was dealt with'
         WHERE id IN (
            SELECT o.id FROM core.mail_outbox o
            JOIN crm.mailing_deliveries d ON d.outbox_id = o.id
            JOIN crm.mailings m ON m.id = d.mailing_id AND m.company_id = o.company_id
            WHERE o.company_id = $1 AND o.delivery = 'queued' AND m.recall_id = $2 AND d.customer_id = $3
            FOR UPDATE OF o SKIP LOCKED)",
    )
    .bind(company_id)
    .bind(recall)
    .bind(customer)
    .execute(conn)
    .await?;
    Ok(())
}

/// Notes what was agreed with a customer, and whether that settles it.
#[utoipa::path(put, path = "/inventory/recalls/{id}/customers/{customer_id}", tag = "inventory",
    params(("id" = Uuid, Path), ("customer_id" = Uuid, Path)), request_body = RecallCustomerUpdate,
    responses((status = 200, body = RecallDetail), (status = 404, body = ErrorBody), (status = 409, body = ErrorBody)))]
async fn update_recall_customer(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, customer_id)): Path<(Uuid, Uuid)>,
    Json(input): Json<RecallCustomerUpdate>,
) -> AppResult<Json<RecallDetail>> {
    may_write(&user)?;
    let mut tx = state.db.begin().await?;
    lock_open(&mut tx, user.company_id, id).await?;
    // Who settled it, and when, stays when only the note changes.
    let changed = sqlx::query(
        "UPDATE inventory.recall_customers
         SET note = $4,
             handled_at = CASE WHEN $5 THEN COALESCE(handled_at, now()) END,
             handled_by = CASE WHEN $5 THEN COALESCE(handled_by, $6) END
         WHERE recall_id = $1 AND customer_id = $2 AND company_id = $3",
    )
    .bind(id)
    .bind(customer_id)
    .bind(user.company_id)
    .bind(input.note.trim())
    .bind(input.handled)
    .bind(user.user_id)
    .execute(&mut *tx)
    .await?;
    if changed.rows_affected() == 0 {
        return Err(AppError::NotFound("customer of the recall"));
    }
    if input.handled {
        cancel_mail(&mut tx, user.company_id, id, customer_id).await?;
    }
    audit::record(
        &mut tx,
        &user,
        "recall",
        id,
        "customer_updated",
        serde_json::json!({ "customer_id": customer_id, "handled": input.handled, "note": input.note.trim() }),
    )
    .await?;
    let d = detail(&mut tx, &user, id).await?;
    tx.commit().await?;
    Ok(Json(d))
}

/// Closes a recall, once every customer on it was dealt with, or opens it again.
#[utoipa::path(put, path = "/inventory/recalls/{id}/status", tag = "inventory", params(("id" = Uuid, Path)),
    request_body = RecallStatusInput,
    responses((status = 200, body = RecallDetail), (status = 404, body = ErrorBody), (status = 409, body = ErrorBody)))]
async fn set_recall_status(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<RecallStatusInput>,
) -> AppResult<Json<RecallDetail>> {
    may_write(&user)?;
    let mut tx = state.db.begin().await?;
    let action = if input.status == RecallStatus::Closed {
        lock_open(&mut tx, user.company_id, id).await?;
        let now = detail(&mut tx, &user, id).await?;
        let waiting = now.recall.customer_count - now.recall.handled_count;
        if waiting > 0 || now.new_customers > 0 {
            return Err(AppError::Conflict(format!(
                "{} customer(s) of this recall were not dealt with yet",
                waiting + now.new_customers
            )));
        }
        sqlx::query(
            "UPDATE inventory.recalls SET status = 'closed', closed_at = now(), closed_by = $3
             WHERE id = $1 AND company_id = $2",
        )
        .bind(id)
        .bind(user.company_id)
        .bind(user.user_id)
        .execute(&mut *tx)
        .await?;
        "closed"
    } else {
        let recall = load(&mut tx, user.company_id, id).await?;
        if recall.status == "open" {
            return Ok(Json(detail(&mut tx, &user, id).await?));
        }
        // Two recalls of the same goods would each keep half of what was agreed.
        let other: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM inventory.recalls
             WHERE company_id = $1 AND status = 'open' AND id <> $2
               AND (lot_id = $3 OR serial_unit_id = $4))",
        )
        .bind(user.company_id)
        .bind(id)
        .bind(recall.lot_id)
        .bind(recall.serial_unit_id)
        .fetch_one(&mut *tx)
        .await?;
        if other {
            return Err(AppError::Conflict(
                "there is another open recall of this already".into(),
            ));
        }
        sqlx::query(
            "UPDATE inventory.recalls SET status = 'open', closed_at = NULL, closed_by = NULL
             WHERE id = $1 AND company_id = $2",
        )
        .bind(id)
        .bind(user.company_id)
        .execute(&mut *tx)
        .await?;
        "reopened"
    };
    audit::record(&mut tx, &user, "recall", id, action, serde_json::json!({})).await?;
    let d = detail(&mut tx, &user, id).await?;
    tx.commit().await?;
    Ok(Json(d))
}

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(list_recalls, create_recall))
        .routes(routes!(get_recall))
        .routes(routes!(refresh_recall))
        .routes(routes!(add_recall_customer))
        .routes(routes!(update_recall_customer))
        .routes(routes!(set_recall_status))
}
