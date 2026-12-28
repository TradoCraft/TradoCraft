//! Planned cycle counts (ADR 0157): products get a class A, B or C per warehouse by the value of
//! what was used of them, each class is counted once in so many days, and every working day the
//! worker makes one count with a fair share of the places that are due.

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::Json;
use chrono::{DateTime, Datelike, Days, NaiveDate, Utc, Weekday};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::{Connection, FromRow, PgConnection, PgPool};
use tradocraft_core::{audit, AppError, AppResult, AppState, CurrentUser, Permission};
use tradocraft_products::get_product;
use utoipa::{IntoParams, ToSchema};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use uuid::Uuid;

use crate::costing::company_currency;
use crate::counts::{detail, insert_count, CountDetail, NewCount};
use crate::put_away::require_warehouse;

type ErrorBody = tradocraft_core::error::ErrorBody;

const CLASSES: [&str; 3] = ["A", "B", "C"];

/// After a stop (holidays, a count that stayed open) at most this many days are caught up at once.
const MAX_CATCH_UP: u32 = 5;

// ---------------------------------------------------------------------------------------------
// The plan of a warehouse
// ---------------------------------------------------------------------------------------------

#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct CountPlanInput {
    /// Whether the worker makes counts.
    pub active: bool,
    /// How many months back the use of the products is looked at (1 to 36).
    pub period_months: i32,
    /// The products that together make up this percentage of the value are class A.
    #[schema(value_type = String, example = "80")]
    pub a_share: Decimal,
    /// The products after those, up to this percentage, are class B; the rest is class C.
    #[schema(value_type = String, example = "95")]
    pub b_share: Decimal,
    /// Class A is counted once in this many days (1 to 1095).
    pub a_days: i32,
    pub b_days: i32,
    pub c_days: i32,
    /// A difference above this percentage of the stock is counted a second time; null: not looked at.
    #[schema(value_type = Option<String>, example = "5")]
    pub tolerance_percent: Option<Decimal>,
    /// The same for the value of the difference, in the company currency.
    #[schema(value_type = Option<String>, example = "100")]
    pub tolerance_value: Option<Decimal>,
}

impl CountPlanInput {
    fn validate(&self) -> AppResult<()> {
        if !(1..=36).contains(&self.period_months) {
            return Err(AppError::Validation("period_months must be 1 to 36".into()));
        }
        let hundred = Decimal::ONE_HUNDRED;
        if self.a_share <= Decimal::ZERO
            || self.a_share >= self.b_share
            || self.b_share > hundred
            || self.a_share.round_dp(2) != self.a_share
            || self.b_share.round_dp(2) != self.b_share
        {
            return Err(AppError::Validation(
                "a_share must be above 0 and below b_share, b_share at most 100, with at most 2 decimals"
                    .into(),
            ));
        }
        let limit = |v: Option<Decimal>, max: i64| {
            v.is_none_or(|v| v >= Decimal::ZERO && v <= Decimal::from(max) && v.round_dp(2) == v)
        };
        if !limit(self.tolerance_percent, 100) || !limit(self.tolerance_value, 1_000_000_000) {
            return Err(AppError::Validation(
                "tolerance_percent must be 0 to 100 and tolerance_value 0 or more, with at most 2 decimals"
                    .into(),
            ));
        }
        if [self.a_days, self.b_days, self.c_days]
            .iter()
            .any(|d| !(1..=1095).contains(d))
        {
            return Err(AppError::Validation(
                "a_days, b_days and c_days must be 1 to 1095".into(),
            ));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, FromRow)]
struct Plan {
    warehouse_id: Uuid,
    company_id: Uuid,
    active: bool,
    period_months: i32,
    a_share: Decimal,
    b_share: Decimal,
    a_days: i32,
    b_days: i32,
    c_days: i32,
    tolerance_percent: Option<Decimal>,
    tolerance_value: Option<Decimal>,
    classified_on: NaiveDate,
    updated_by: Uuid,
    updated_at: DateTime<Utc>,
}

impl Plan {
    fn days(&self, class: &str) -> i32 {
        match class {
            "A" => self.a_days,
            "B" => self.b_days,
            _ => self.c_days,
        }
    }
}

/// What a class holds and how far its counting is.
#[derive(Debug, Serialize, ToSchema)]
pub struct CountPlanClass {
    /// A | B | C
    pub class: String,
    pub products: i64,
    /// Products at a location with stock, as far as they are counted.
    pub places: i64,
    /// Of those, never counted or too long ago, and not in an open count.
    pub due: i64,
    /// How many are put in a count each working day.
    pub per_day: i64,
    /// Value of what was used, in the company currency. Only with `inventory.cost`.
    #[schema(value_type = Option<String>)]
    pub value: Option<Decimal>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CountPlan {
    pub warehouse_id: Uuid,
    /// False when nothing was set up yet: the settings are then the usual ones.
    pub configured: bool,
    pub active: bool,
    pub period_months: i32,
    #[schema(value_type = String)]
    pub a_share: Decimal,
    #[schema(value_type = String)]
    pub b_share: Decimal,
    pub a_days: i32,
    pub b_days: i32,
    pub c_days: i32,
    #[schema(value_type = Option<String>)]
    pub tolerance_percent: Option<Decimal>,
    #[schema(value_type = Option<String>)]
    pub tolerance_value: Option<Decimal>,
    /// The classes are worked out again every month and when the plan is saved.
    pub classified_on: Option<NaiveDate>,
    pub updated_at: Option<DateTime<Utc>>,
    pub classes: Vec<CountPlanClass>,
    /// Percentage of the value from before average costing, at the standard cost of that time.
    #[schema(value_type = String)]
    pub older_share: Decimal,
    /// Products with use that has no known cost, and no class set by hand.
    pub unknown_products: i64,
    /// The planned count that is open; no other is made until it is posted or cancelled.
    pub open_count_id: Option<Uuid>,
    pub open_count_number: Option<String>,
}

const SELECT_PLAN: &str =
    "SELECT warehouse_id, company_id, active, period_months, a_share, b_share, a_days, b_days,
        c_days, tolerance_percent, tolerance_value, classified_on, updated_by, updated_at FROM inventory.count_plans";

async fn load_plan(
    conn: &mut PgConnection,
    company_id: Uuid,
    warehouse_id: Uuid,
    lock: bool,
) -> AppResult<Option<Plan>> {
    let lock = if lock { "FOR UPDATE" } else { "" };
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{SELECT_PLAN} WHERE warehouse_id = $1 AND company_id = $2 {lock}"
    )))
    .bind(warehouse_id)
    .bind(company_id)
    .fetch_optional(conn)
    .await?)
}

async fn plan_view(
    conn: &mut PgConnection,
    user: &CurrentUser,
    warehouse_id: Uuid,
) -> AppResult<CountPlan> {
    let Some(plan) = load_plan(&mut *conn, user.company_id, warehouse_id, false).await? else {
        return Ok(CountPlan {
            warehouse_id,
            configured: false,
            active: false,
            period_months: 12,
            a_share: Decimal::from(80),
            b_share: Decimal::from(95),
            a_days: 30,
            b_days: 90,
            c_days: 365,
            tolerance_percent: Some(Decimal::from(5)),
            tolerance_value: Some(Decimal::from(100)),
            classified_on: None,
            updated_at: None,
            classes: Vec::new(),
            older_share: Decimal::ZERO,
            unknown_products: 0,
            open_count_id: None,
            open_count_number: None,
        });
    };
    let today = tradocraft_core::today();
    let places = places(&mut *conn, &plan).await?;
    let totals: Vec<(String, i64, Decimal, Decimal, i64)> = sqlx::query_as(
        "SELECT COALESCE(fixed_class, computed_class), count(*), sum(value), sum(older_value),
                count(*) FILTER (WHERE unknown_quantity > 0 AND fixed_class IS NULL)
         FROM inventory.count_classes WHERE warehouse_id = $1 AND company_id = $2 GROUP BY 1",
    )
    .bind(warehouse_id)
    .bind(user.company_id)
    .fetch_all(&mut *conn)
    .await?;
    let classes = CLASSES
        .iter()
        .map(|&class| {
            let here = || places.iter().filter(|p| p.class == class);
            let total = totals.iter().find(|t| t.0 == class);
            let count = here().count();
            CountPlanClass {
                class: class.into(),
                products: total.map_or(0, |t| t.1),
                places: count as i64,
                due: here()
                    .filter(|p| !p.open && is_due(p.last_counted, plan.days(class), today))
                    .count() as i64,
                per_day: per_day(count, plan.days(class)).min(count) as i64,
                value: user
                    .can(Permission::InventoryCost)
                    .then(|| total.map_or(Decimal::ZERO, |t| t.2)),
            }
        })
        .collect();
    let value: Decimal = totals.iter().map(|t| t.2).sum();
    let older: Decimal = totals.iter().map(|t| t.3).sum();
    let open: Option<(Uuid, String)> = open_count(&mut *conn, &plan).await?;
    Ok(CountPlan {
        warehouse_id,
        configured: true,
        active: plan.active,
        period_months: plan.period_months,
        a_share: plan.a_share,
        b_share: plan.b_share,
        a_days: plan.a_days,
        b_days: plan.b_days,
        c_days: plan.c_days,
        tolerance_percent: plan.tolerance_percent,
        tolerance_value: plan.tolerance_value,
        classified_on: Some(plan.classified_on),
        updated_at: Some(plan.updated_at),
        classes,
        older_share: if value.is_zero() {
            Decimal::ZERO
        } else {
            (older / value * Decimal::ONE_HUNDRED).round_dp(1)
        },
        unknown_products: totals.iter().map(|t| t.4).sum(),
        open_count_id: open.as_ref().map(|o| o.0),
        open_count_number: open.map(|o| o.1),
    })
}

/// The plan of a warehouse for its cycle counts, with how far each class is.
#[utoipa::path(get, path = "/inventory/count-plans/{warehouse_id}", tag = "inventory",
    params(("warehouse_id" = Uuid, Path)),
    responses((status = 200, body = CountPlan), (status = 404, body = ErrorBody)))]
async fn get_count_plan(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(warehouse_id): Path<Uuid>,
) -> AppResult<Json<CountPlan>> {
    user.require(Permission::InventoryRead)?;
    let mut conn = state.db.acquire().await?;
    require_warehouse(&mut conn, user.company_id, warehouse_id).await?;
    Ok(Json(plan_view(&mut conn, &user, warehouse_id).await?))
}

/// Sets the plan of a warehouse and works out the classes of its products.
#[utoipa::path(put, path = "/inventory/count-plans/{warehouse_id}", tag = "inventory",
    params(("warehouse_id" = Uuid, Path)), request_body = CountPlanInput,
    responses((status = 200, body = CountPlan), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
async fn set_count_plan(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(warehouse_id): Path<Uuid>,
    Json(input): Json<CountPlanInput>,
) -> AppResult<Json<CountPlan>> {
    user.require(Permission::InventoryAdmin)?;
    input.validate()?;
    let mut tx = state.db.begin().await?;
    require_warehouse(&mut tx, user.company_id, warehouse_id).await?;
    let today = tradocraft_core::today();
    sqlx::query(
        "INSERT INTO inventory.count_plans (warehouse_id, company_id, active, period_months, a_share, b_share,
                                            a_days, b_days, c_days, classified_on, updated_by,
                                            tolerance_percent, tolerance_value)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13)
         ON CONFLICT (warehouse_id) DO UPDATE SET active = EXCLUDED.active, period_months = EXCLUDED.period_months,
             a_share = EXCLUDED.a_share, b_share = EXCLUDED.b_share, a_days = EXCLUDED.a_days,
             b_days = EXCLUDED.b_days, c_days = EXCLUDED.c_days,
             tolerance_percent = EXCLUDED.tolerance_percent, tolerance_value = EXCLUDED.tolerance_value, updated_by = EXCLUDED.updated_by, updated_at = now()",
    )
    .bind(warehouse_id)
    .bind(user.company_id)
    .bind(input.active)
    .bind(input.period_months)
    .bind(input.a_share)
    .bind(input.b_share)
    .bind(input.a_days)
    .bind(input.b_days)
    .bind(input.c_days)
    .bind(today)
    .bind(user.user_id)
    .bind(input.tolerance_percent)
    .bind(input.tolerance_value)
    .execute(&mut *tx)
    .await?;
    let plan = load_plan(&mut tx, user.company_id, warehouse_id, true)
        .await?
        .ok_or(AppError::NotFound("count plan"))?;
    classify(&mut tx, &plan, today).await?;
    audit::record(
        &mut tx,
        &user,
        "warehouse",
        warehouse_id,
        "count_plan_set",
        serde_json::json!({
            "active": input.active, "period_months": input.period_months, "a_share": input.a_share,
            "b_share": input.b_share, "a_days": input.a_days, "b_days": input.b_days, "c_days": input.c_days,
            "tolerance_percent": input.tolerance_percent, "tolerance_value": input.tolerance_value,
        }),
    )
    .await?;
    let view = plan_view(&mut tx, &user, warehouse_id).await?;
    tx.commit().await?;
    Ok(Json(view))
}

// ---------------------------------------------------------------------------------------------
// Classes
// ---------------------------------------------------------------------------------------------

/// The class of each value, in the order given. The products of the highest value that together
/// make up `a_share` percent are A (the one that crosses the line included), then up to `b_share`
/// B, and the rest C, like everything without value.
fn classes(values: &[Decimal], a_share: Decimal, b_share: Decimal) -> Vec<&'static str> {
    let total: Decimal = values.iter().sum();
    let mut order: Vec<usize> = (0..values.len()).collect();
    order.sort_by(|&a, &b| values[b].cmp(&values[a]));
    let mut result = vec!["C"; values.len()];
    let mut before = Decimal::ZERO;
    for i in order {
        if values[i] <= Decimal::ZERO {
            break;
        }
        // Compared as amounts, not as rounded percentages.
        result[i] = if before * Decimal::ONE_HUNDRED < total * a_share {
            "A"
        } else if before * Decimal::ONE_HUNDRED < total * b_share {
            "B"
        } else {
            "C"
        };
        before += values[i];
    }
    result
}

/// Works out the classes of the products a warehouse holds or used in the period: by what each
/// issue was booked at. Issues that were reversed do not count, nor does what was scrapped.
async fn classify(conn: &mut PgConnection, plan: &Plan, today: NaiveDate) -> AppResult<()> {
    let currency = company_currency(&mut *conn, plan.company_id).await?;
    let used: Vec<(Uuid, Decimal, Decimal, Decimal)> = sqlx::query_as(
        "WITH issued AS (
             SELECT m.product_id, m.quantity, m.value IS NULL AS older,
                    COALESCE(m.value, m.quantity * m.unit_cost *
                        CASE WHEN m.currency::text = $4 THEN 1 ELSE
                            (SELECT r.rate FROM core.exchange_rates r
                             WHERE r.company_id = $1 AND r.currency = m.currency AND r.rate_date <= m.occurred_at::date
                             ORDER BY r.rate_date DESC LIMIT 1) END) AS value
             FROM inventory.stock_moves m
             JOIN inventory.locations f ON f.id = m.from_location_id AND f.warehouse_id = $2
             JOIN inventory.locations t ON t.id = m.to_location_id AND t.kind NOT IN ('internal', 'scrap')
             WHERE m.company_id = $1 AND m.kind = 'issue' AND m.reversed_of IS NULL
               AND m.occurred_at >= ($3::date - make_interval(months => $5))
               AND NOT EXISTS (SELECT 1 FROM inventory.stock_moves x WHERE x.reversed_of = m.id)
         ), used AS (
             SELECT product_id, COALESCE(sum(round(value, 8)), 0) AS value,
                    COALESCE(sum(round(value, 8)) FILTER (WHERE older), 0) AS older_value,
                    COALESCE(sum(quantity) FILTER (WHERE COALESCE(value, 0) = 0), 0) AS unknown_quantity
             FROM issued GROUP BY product_id
         ), here AS (
             SELECT product_id FROM used
             UNION SELECT b.product_id FROM inventory.stock_balances b
                   JOIN inventory.locations l ON l.id = b.location_id AND l.warehouse_id = $2
                   WHERE b.company_id = $1 AND b.quantity > 0
             UNION SELECT product_id FROM inventory.count_classes
                   WHERE warehouse_id = $2 AND company_id = $1 AND fixed_class IS NOT NULL
         )
         SELECT h.product_id, COALESCE(u.value, 0), COALESCE(u.older_value, 0), COALESCE(u.unknown_quantity, 0)
         FROM here h LEFT JOIN used u USING (product_id) ORDER BY h.product_id",
    )
    .bind(plan.company_id)
    .bind(plan.warehouse_id)
    .bind(today)
    .bind(&currency)
    .bind(plan.period_months)
    .fetch_all(&mut *conn)
    .await?;
    let values: Vec<Decimal> = used.iter().map(|u| u.1).collect();
    let classes: Vec<String> = classes(&values, plan.a_share, plan.b_share)
        .into_iter()
        .map(String::from)
        .collect();
    let products: Vec<Uuid> = used.iter().map(|u| u.0).collect();
    let older: Vec<Decimal> = used.iter().map(|u| u.2).collect();
    let unknown: Vec<Decimal> = used.iter().map(|u| u.3).collect();
    sqlx::query(
        "DELETE FROM inventory.count_classes
         WHERE warehouse_id = $1 AND company_id = $2 AND NOT (product_id = ANY($3))",
    )
    .bind(plan.warehouse_id)
    .bind(plan.company_id)
    .bind(&products)
    .execute(&mut *conn)
    .await?;
    sqlx::query(
        "INSERT INTO inventory.count_classes (warehouse_id, company_id, product_id, computed_class, value, older_value,
                                              unknown_quantity)
         SELECT $1, $2, x.* FROM unnest($3::uuid[], $4::text[], $5::numeric[], $6::numeric[], $7::numeric[]) x
         ON CONFLICT (warehouse_id, product_id) DO UPDATE SET computed_class = EXCLUDED.computed_class,
             value = EXCLUDED.value, older_value = EXCLUDED.older_value, unknown_quantity = EXCLUDED.unknown_quantity",
    )
    .bind(plan.warehouse_id)
    .bind(plan.company_id)
    .bind(&products)
    .bind(&classes)
    .bind(&values)
    .bind(&older)
    .bind(&unknown)
    .execute(&mut *conn)
    .await?;
    sqlx::query(
        "UPDATE inventory.count_plans SET classified_on = $3 WHERE warehouse_id = $1 AND company_id = $2",
    )
    .bind(plan.warehouse_id)
    .bind(plan.company_id)
    .bind(today)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct CountClassParams {
    /// A | B | C
    pub class: Option<String>,
    /// Only products with use that has no known cost, and no class set by hand.
    #[serde(default)]
    pub unknown_cost: bool,
    /// Part of the product code or name.
    pub q: Option<String>,
    /// Page size (default 50, at most 200).
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct CountClass {
    pub product_id: Uuid,
    pub product_code: String,
    pub product_name: String,
    pub unit: String,
    /// The class that is used: the one set by hand, else the computed one.
    pub class: String,
    pub computed_class: String,
    pub fixed_class: Option<String>,
    /// Value of what was used, in the company currency. Only with `inventory.cost`.
    #[schema(value_type = Option<String>)]
    pub value: Option<Decimal>,
    /// The part of `value` from before average costing. Only with `inventory.cost`.
    #[schema(value_type = Option<String>)]
    pub older_value: Option<Decimal>,
    /// Used without a known cost; not in `value`.
    #[schema(value_type = String)]
    pub unknown_quantity: Decimal,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CountClassPage {
    pub items: Vec<CountClass>,
    pub total: i64,
}

/// The products of a warehouse with their class: by class, then those with the highest value first.
#[utoipa::path(get, path = "/inventory/count-plans/{warehouse_id}/products", tag = "inventory",
    params(("warehouse_id" = Uuid, Path), CountClassParams),
    responses((status = 200, body = CountClassPage), (status = 404, body = ErrorBody)))]
async fn list_count_classes(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(warehouse_id): Path<Uuid>,
    Query(p): Query<CountClassParams>,
) -> AppResult<Json<CountClassPage>> {
    user.require(Permission::InventoryRead)?;
    let mut conn = state.db.acquire().await?;
    require_warehouse(&mut conn, user.company_id, warehouse_id).await?;
    let filter = "FROM inventory.count_classes c JOIN products.products p ON p.id = c.product_id
         WHERE c.warehouse_id = $1 AND c.company_id = $2
           AND ($3::text IS NULL OR COALESCE(c.fixed_class, c.computed_class) = $3)
           AND (NOT $4 OR (c.unknown_quantity > 0 AND c.fixed_class IS NULL))
           AND ($5::text IS NULL OR strpos(lower(p.code), lower($5)) > 0 OR strpos(lower(p.name), lower($5)) > 0)";
    let needle = p.q.as_deref().map(str::trim).filter(|q| !q.is_empty());
    let mut items: Vec<CountClass> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT c.product_id, p.code AS product_code, p.name AS product_name, p.unit,
                COALESCE(c.fixed_class, c.computed_class) AS class, c.computed_class, c.fixed_class,
                c.value, c.older_value, c.unknown_quantity
         {filter} ORDER BY COALESCE(c.fixed_class, c.computed_class), c.value DESC, p.code, c.product_id
         LIMIT $6 OFFSET $7"
    )))
    .bind(warehouse_id)
    .bind(user.company_id)
    .bind(&p.class)
    .bind(p.unknown_cost)
    .bind(needle)
    .bind(p.limit.unwrap_or(50).clamp(1, 200))
    .bind(p.offset.unwrap_or(0).max(0))
    .fetch_all(&mut *conn)
    .await?;
    if !user.can(Permission::InventoryCost) {
        for i in &mut items {
            i.value = None;
            i.older_value = None;
        }
    }
    let total = sqlx::query_scalar(sqlx::AssertSqlSafe(format!("SELECT count(*) {filter}")))
        .bind(warehouse_id)
        .bind(user.company_id)
        .bind(&p.class)
        .bind(p.unknown_cost)
        .bind(needle)
        .fetch_one(&mut *conn)
        .await?;
    Ok(Json(CountClassPage { items, total }))
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CountClassInput {
    /// A | B | C; null goes back to the computed class.
    pub class: Option<String>,
}

/// Sets the class of a product in a warehouse by hand, or gives it back its computed class.
#[utoipa::path(put, path = "/inventory/count-plans/{warehouse_id}/products/{product_id}", tag = "inventory",
    params(("warehouse_id" = Uuid, Path), ("product_id" = Uuid, Path)), request_body = CountClassInput,
    responses((status = 204), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
async fn set_count_class(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((warehouse_id, product_id)): Path<(Uuid, Uuid)>,
    Json(input): Json<CountClassInput>,
) -> AppResult<StatusCode> {
    user.require(Permission::InventoryAdmin)?;
    if input
        .class
        .as_deref()
        .is_some_and(|c| !CLASSES.contains(&c))
    {
        return Err(AppError::Validation("class must be A, B or C".into()));
    }
    let mut tx = state.db.begin().await?;
    load_plan(&mut tx, user.company_id, warehouse_id, true)
        .await?
        .ok_or(AppError::NotFound("count plan"))?;
    let product = get_product(&mut *tx, product_id).await?;
    if product.product_type == "service" {
        return Err(AppError::Validation(format!(
            "{} cannot be counted",
            product.code
        )));
    }
    sqlx::query(
        "INSERT INTO inventory.count_classes (warehouse_id, company_id, product_id, computed_class, fixed_class)
         VALUES ($1, $2, $3, 'C', $4)
         ON CONFLICT (warehouse_id, product_id) DO UPDATE SET fixed_class = EXCLUDED.fixed_class",
    )
    .bind(warehouse_id)
    .bind(user.company_id)
    .bind(product_id)
    .bind(&input.class)
    .execute(&mut *tx)
    .await?;
    audit::record(
        &mut tx,
        &user,
        "warehouse",
        warehouse_id,
        "count_class_set",
        serde_json::json!({ "product": product.code, "class": input.class }),
    )
    .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

// ---------------------------------------------------------------------------------------------
// Planning
// ---------------------------------------------------------------------------------------------

/// A product at a location with stock.
#[derive(Debug, Clone, FromRow)]
struct CountPlace {
    product_id: Uuid,
    location_id: Uuid,
    class: String,
    last_counted: Option<NaiveDate>,
    /// It is in a count that is not posted yet.
    open: bool,
}

/// What can be planned in a warehouse, in the order one walks: storage, picking and quarantine.
/// In receiving and shipping goods only pass, and serial numbers are not counted this way.
async fn places(conn: &mut PgConnection, plan: &Plan) -> AppResult<Vec<CountPlace>> {
    Ok(sqlx::query_as(
        "SELECT b.product_id, b.location_id, COALESCE(k.fixed_class, k.computed_class, 'C') AS class,
                (SELECT max(c.closed_at)::date FROM inventory.count_lines x JOIN inventory.counts c ON c.id = x.count_id
                 WHERE x.company_id = $1 AND x.product_id = b.product_id AND x.location_id = b.location_id
                   AND x.counted_quantity IS NOT NULL AND c.status = 'posted'
                   -- a place is counted when every lot of it in that count was
                   AND NOT EXISTS (SELECT 1 FROM inventory.count_lines y
                                   WHERE y.company_id = $1 AND y.count_id = x.count_id AND y.product_id = x.product_id
                                     AND y.location_id = x.location_id AND y.counted_quantity IS NULL)) AS last_counted,
                EXISTS (SELECT 1 FROM inventory.count_lines x JOIN inventory.counts c ON c.id = x.count_id
                        WHERE x.company_id = $1 AND x.product_id = b.product_id AND x.location_id = b.location_id
                          AND c.status = 'counting') AS open
         FROM (SELECT DISTINCT product_id, location_id FROM inventory.stock_balances
               WHERE company_id = $1 AND quantity > 0) b
         JOIN inventory.locations l ON l.id = b.location_id AND l.warehouse_id = $2 AND l.kind = 'internal'
              AND l.active AND l.purpose IN ('storage', 'picking', 'quarantine')
         JOIN products.products p ON p.id = b.product_id AND p.tracking <> 'serial'
         LEFT JOIN inventory.count_classes k ON k.warehouse_id = $2 AND k.company_id = $1 AND k.product_id = b.product_id
         ORDER BY l.pick_sequence, l.code, p.code, b.product_id",
    )
    .bind(plan.company_id)
    .bind(plan.warehouse_id)
    .fetch_all(conn)
    .await?)
}

fn is_due(last_counted: Option<NaiveDate>, days: i32, today: NaiveDate) -> bool {
    last_counted.is_none_or(|d| (today - d).num_days() >= i64::from(days))
}

/// How many places a class needs a working day (five a week) to get round in `days` days.
fn per_day(places: usize, days: i32) -> usize {
    (places * 7).div_ceil(days.max(1) as usize * 5)
}

fn is_working_day(day: NaiveDate) -> bool {
    !matches!(day.weekday(), Weekday::Sat | Weekday::Sun)
}

/// The working days after `from` up to and including `today`: at least 1, at most
/// [`MAX_CATCH_UP`].
fn working_days_since(from: Option<NaiveDate>, today: NaiveDate) -> u32 {
    let Some(from) = from else { return 1 };
    let days = (0..)
        .map_while(|n| today.checked_sub_days(Days::new(n)))
        .take_while(|d| *d > from)
        .take(14)
        .filter(|d| is_working_day(*d))
        .count() as u32;
    days.clamp(1, MAX_CATCH_UP)
}

/// The places to count now, in walking order: of each class its share of a day, times the days to
/// catch up; those never counted first, then the longest ago. Every class gets its own share, so
/// that a first round of all C products does not hold up the A products.
fn choose(places: &[CountPlace], plan: &Plan, today: NaiveDate, days: u32) -> Vec<(Uuid, Uuid)> {
    let mut chosen: Vec<usize> = Vec::new();
    for class in CLASSES {
        let all = places.iter().filter(|p| p.class == class).count();
        let mut due: Vec<usize> = (0..places.len())
            .filter(|&i| {
                let p = &places[i];
                p.class == class && !p.open && is_due(p.last_counted, plan.days(class), today)
            })
            .collect();
        // Stable: those of the same day stay in walking order. `None` sorts first.
        due.sort_by_key(|&i| places[i].last_counted);
        due.truncate(per_day(all, plan.days(class)) * days as usize);
        chosen.extend(due);
    }
    chosen.sort_unstable();
    chosen
        .into_iter()
        .map(|i| (places[i].product_id, places[i].location_id))
        .collect()
}

async fn open_count(conn: &mut PgConnection, plan: &Plan) -> AppResult<Option<(Uuid, String)>> {
    Ok(sqlx::query_as(
        "SELECT id, number FROM inventory.counts
         WHERE company_id = $1 AND warehouse_id = $2 AND planned AND status = 'counting'",
    )
    .bind(plan.company_id)
    .bind(plan.warehouse_id)
    .fetch_optional(conn)
    .await?)
}

/// Makes the next planned count of a warehouse, when something is due. The caller holds the lock on
/// the plan and has checked that no planned count is open.
async fn plan_count(
    conn: &mut PgConnection,
    plan: &Plan,
    created_by: Uuid,
    today: NaiveDate,
) -> AppResult<Option<Uuid>> {
    if (plan.classified_on.year(), plan.classified_on.month()) != (today.year(), today.month()) {
        classify(&mut *conn, plan, today).await?;
    }
    let last: Option<NaiveDate> = sqlx::query_scalar(
        "SELECT max(created_at)::date FROM inventory.counts
         WHERE company_id = $1 AND warehouse_id = $2 AND planned",
    )
    .bind(plan.company_id)
    .bind(plan.warehouse_id)
    .fetch_one(&mut *conn)
    .await?;
    let places = places(&mut *conn, plan).await?;
    let chosen = choose(&places, plan, today, working_days_since(last, today));
    if chosen.is_empty() {
        return Ok(None);
    }
    let count = NewCount {
        company_id: plan.company_id,
        created_by,
        warehouse_id: plan.warehouse_id,
        location_id: None,
        product_id: None,
        note: "",
        places: Some(&chosen),
    };
    let mut tx = conn.begin().await?;
    let (id, number, lines) = insert_count(&mut tx, &count).await?;
    if lines == 0 {
        // The stock left the chosen places meanwhile. An empty count would only hold up the next.
        tx.rollback().await?;
        return Ok(None);
    }
    audit::record_system(
        &mut tx,
        plan.company_id,
        "stock_count",
        id,
        "planned",
        serde_json::json!({ "number": number, "places": chosen.len() }),
    )
    .await?;
    tx.commit().await?;
    Ok(Some(id))
}

/// Makes the next planned count now, without waiting for the worker.
#[utoipa::path(post, path = "/inventory/count-plans/{warehouse_id}/counts", tag = "inventory",
    params(("warehouse_id" = Uuid, Path)),
    responses((status = 201, body = CountDetail), (status = 404, body = ErrorBody), (status = 409, body = ErrorBody)))]
async fn plan_count_now(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(warehouse_id): Path<Uuid>,
) -> AppResult<(StatusCode, Json<CountDetail>)> {
    user.require(Permission::InventoryWrite)?;
    let mut tx = state.db.begin().await?;
    require_warehouse(&mut tx, user.company_id, warehouse_id).await?;
    let plan = load_plan(&mut tx, user.company_id, warehouse_id, true)
        .await?
        .ok_or(AppError::NotFound("count plan"))?;
    let in_use: bool = sqlx::query_scalar(
        "SELECT active FROM inventory.warehouses WHERE id = $1 AND company_id = $2",
    )
    .bind(warehouse_id)
    .bind(user.company_id)
    .fetch_one(&mut *tx)
    .await?;
    if !in_use {
        return Err(AppError::Conflict(
            "the warehouse is not in use any more".into(),
        ));
    }
    if let Some((_, number)) = open_count(&mut tx, &plan).await? {
        return Err(AppError::Conflict(format!(
            "planned count {number} is still open; post or cancel it first"
        )));
    }
    let id = plan_count(&mut tx, &plan, user.user_id, tradocraft_core::today())
        .await?
        .ok_or_else(|| AppError::Conflict("nothing has to be counted now".into()))?;
    let d = detail(&mut tx, &user, id).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(d)))
}

/// Makes the planned counts of the day, one per warehouse with an active plan, on working days.
/// Called by the worker at every pass; each plan is looked at once a day. Returns how many counts
/// were made.
pub async fn run_due(db: &PgPool, today: NaiveDate) -> AppResult<i32> {
    if !is_working_day(today) {
        return Ok(0);
    }
    // Claimed by the update, so that two workers do not both take a plan and a problem is tried
    // again the next day.
    let due: Vec<(Uuid, Uuid)> = sqlx::query_as(
        "UPDATE inventory.count_plans p SET checked_on = $1
           FROM core.companies c, inventory.warehouses w
          WHERE c.id = p.company_id AND w.id = p.warehouse_id AND p.active AND w.active
            AND NOT ('inventory' = ANY (c.disabled_modules))
            AND (p.checked_on IS NULL OR p.checked_on < $1)
        RETURNING p.company_id, p.warehouse_id",
    )
    .bind(today)
    .fetch_all(db)
    .await?;
    let mut made = 0;
    for (company_id, warehouse_id) in due {
        match run_plan(db, company_id, warehouse_id, today).await {
            Ok(true) => made += 1,
            Ok(false) => {}
            Err(e) => {
                tracing::error!(%company_id, %warehouse_id, error = ?e, "planning a stock count failed");
            }
        }
    }
    Ok(made)
}

async fn run_plan(
    db: &PgPool,
    company_id: Uuid,
    warehouse_id: Uuid,
    today: NaiveDate,
) -> AppResult<bool> {
    let mut tx = db.begin().await?;
    let Some(plan) = load_plan(&mut tx, company_id, warehouse_id, true).await? else {
        return Ok(false);
    };
    if !plan.active || open_count(&mut tx, &plan).await?.is_some() {
        return Ok(false);
    }
    let made = plan_count(&mut tx, &plan, plan.updated_by, today).await?;
    tx.commit().await?;
    Ok(made.is_some())
}

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(get_count_plan, set_count_plan))
        .routes(routes!(list_count_classes))
        .routes(routes!(set_count_class))
        .routes(routes!(plan_count_now))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    fn day(m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2027, m, d).unwrap()
    }

    fn plan() -> Plan {
        Plan {
            warehouse_id: Uuid::nil(),
            company_id: Uuid::nil(),
            active: true,
            period_months: 12,
            a_share: dec!(80),
            b_share: dec!(95),
            a_days: 7,
            b_days: 14,
            c_days: 28,
            tolerance_percent: None,
            tolerance_value: None,
            classified_on: day(3, 1),
            updated_by: Uuid::nil(),
            updated_at: Utc::now(),
        }
    }

    fn place(n: u128, class: &str, last_counted: Option<NaiveDate>) -> CountPlace {
        CountPlace {
            product_id: Uuid::from_u128(n),
            location_id: Uuid::nil(),
            class: class.into(),
            last_counted,
            open: false,
        }
    }

    fn numbers(chosen: Vec<(Uuid, Uuid)>) -> Vec<u128> {
        chosen.into_iter().map(|c| c.0.as_u128()).collect()
    }

    #[test]
    fn classes_follow_the_share_of_the_value() {
        let c = |v: &[Decimal]| classes(v, dec!(80), dec!(95));
        // 70, then 15 crosses 80 %, 10 goes to 95 %, 5 is the rest.
        assert_eq!(
            c(&[dec!(5), dec!(70), dec!(0), dec!(10), dec!(15)]),
            ["C", "A", "C", "B", "A"]
        );
        // One product with all the value is A, however large.
        assert_eq!(c(&[dec!(900), dec!(0)]), ["A", "C"]);
        assert_eq!(c(&[dec!(0), dec!(0)]), ["C", "C"]);
        assert!(c(&[]).is_empty());
    }

    #[test]
    fn a_class_gets_round_in_its_days() {
        assert_eq!(per_day(0, 30), 0);
        assert_eq!(per_day(1, 365), 1);
        assert_eq!(per_day(100, 7), 20);
        assert_eq!(per_day(100, 1), 140, "more than there are, so all of them");
        // Enough working days times that number for all places.
        for (places, days) in [(1000, 365), (77, 30), (13, 90)] {
            assert!(per_day(places, days) * days as usize * 5 / 7 >= places);
        }
    }

    #[test]
    fn days_that_were_missed_are_caught_up_to_a_week() {
        // 2027-03-01 is a Monday.
        assert_eq!(working_days_since(None, day(3, 1)), 1);
        assert_eq!(working_days_since(Some(day(3, 1)), day(3, 1)), 1);
        assert_eq!(
            working_days_since(Some(day(2, 26)), day(3, 1)),
            1,
            "weekend"
        );
        assert_eq!(working_days_since(Some(day(3, 1)), day(3, 4)), 3);
        assert_eq!(working_days_since(Some(day(1, 1)), day(3, 1)), 5);
        assert!(!is_working_day(day(3, 6)) && !is_working_day(day(3, 7)));
    }

    #[test]
    fn each_class_gets_its_own_share_and_the_oldest_go_first() {
        let today = day(3, 29);
        // Five A places in 7 days: 1 a day; five C places in 28 days: 1 a day.
        let mut places: Vec<CountPlace> = (1..=5)
            .map(|n| place(n, "C", None))
            .chain((6..=10).map(|n| place(n, "A", Some(day(3, n as u32)))))
            .collect();
        assert_eq!(numbers(choose(&places, &plan(), today, 1)), [1, 6]);
        assert_eq!(numbers(choose(&places, &plan(), today, 2)), [1, 2, 6, 7]);
        // Never counted goes before long ago; what is in an open count is left out.
        places[8].last_counted = None;
        places[0].open = true;
        assert_eq!(numbers(choose(&places, &plan(), today, 1)), [2, 9]);
        // Counted within its days: nothing to do.
        let recent = [place(1, "A", Some(day(3, 23)))];
        assert!(choose(&recent, &plan(), today, 5).is_empty());
        let due = [place(1, "A", Some(day(3, 22)))];
        assert_eq!(numbers(choose(&due, &plan(), today, 5)), [1]);
    }
}
