//! How well the stock in the system matches what is counted (ADR 0158), from the posted counts.

use axum::extract::{Query, State};
use axum::Json;
use chrono::{Months, NaiveDate};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use tradocraft_core::{AppError, AppResult, AppState, CurrentUser, Permission};
use utoipa::{IntoParams, ToSchema};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use uuid::Uuid;

type ErrorBody = tradocraft_core::error::ErrorBody;

/// The products with the largest differences that are listed.
const PRODUCTS: i64 = 20;

#[derive(Debug, Deserialize, IntoParams)]
pub struct CountAccuracyParams {
    /// One warehouse; without it all of them.
    pub warehouse_id: Option<Uuid>,
    /// First day the counts were posted; twelve months back when left out.
    #[serde(default, deserialize_with = "tradocraft_core::serde_util::opt_date")]
    pub from: Option<NaiveDate>,
    /// Last day; today when left out.
    #[serde(default, deserialize_with = "tradocraft_core::serde_util::opt_date")]
    pub to: Option<NaiveDate>,
}

/// Counted lines (a product, location and lot) and how many of them were right.
#[derive(Debug, Default, Serialize, FromRow, ToSchema)]
pub struct AccuracyFigures {
    pub counted: i64,
    /// Exactly what the system had.
    pub correct: i64,
    /// Counted a second time because the difference was too large.
    pub recounted: i64,
    /// Value of what was found more than the system had. Only with `inventory.cost`.
    #[schema(value_type = Option<String>)]
    pub surplus: Option<Decimal>,
    /// Value of what was missing. Only with `inventory.cost`.
    #[schema(value_type = Option<String>)]
    pub shortage: Option<Decimal>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct AccuracyGroup {
    /// A class (A, B or C) or a month (2027-03).
    pub name: String,
    pub figures: AccuracyFigures,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct AccuracyProduct {
    pub product_id: Uuid,
    pub product_code: String,
    pub product_name: String,
    pub figures: AccuracyFigures,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CountAccuracy {
    pub from: NaiveDate,
    pub to: NaiveDate,
    pub total: AccuracyFigures,
    /// By the class the products have now. Products of a warehouse without a count plan have none.
    pub classes: Vec<AccuracyGroup>,
    pub months: Vec<AccuracyGroup>,
    /// The products with the most value of differences, or without `inventory.cost` with the most
    /// wrong lines; at most 20.
    pub products: Vec<AccuracyProduct>,
}

/// The counted lines of the counts posted in the period. `$5`: whether the values may be read.
const LINES: &str = "WITH lines AS (
    SELECT cl.product_id, COALESCE(k.fixed_class, k.computed_class) AS class,
           to_char(c.closed_at AT TIME ZONE 'UTC', 'YYYY-MM') AS month,
           cl.counted_quantity - COALESCE(cl.stock_at_count, cl.quantity_at_post, cl.expected_quantity) AS diff,
           cl.round > 1 AS recount, CASE WHEN $5 THEN COALESCE(m.value, 0) END AS value
    FROM inventory.counts c
    JOIN inventory.count_lines cl ON cl.count_id = c.id AND cl.counted_quantity IS NOT NULL
    LEFT JOIN inventory.stock_moves m ON m.id = cl.adjustment_move_id
    LEFT JOIN inventory.count_classes k ON k.warehouse_id = c.warehouse_id AND k.product_id = cl.product_id
    WHERE c.company_id = $1 AND c.status = 'posted' AND ($2::uuid IS NULL OR c.warehouse_id = $2)
      AND c.closed_at >= $3::date::timestamp AT TIME ZONE 'UTC'
      AND c.closed_at < ($4::date + 1)::timestamp AT TIME ZONE 'UTC')";

const FIGURES: &str = "count(*) AS counted, count(*) FILTER (WHERE diff = 0) AS correct,
    count(*) FILTER (WHERE recount) AS recounted,
    CASE WHEN $5 THEN COALESCE(sum(abs(value)) FILTER (WHERE diff > 0), 0) END AS surplus,
    CASE WHEN $5 THEN COALESCE(sum(abs(value)) FILTER (WHERE diff < 0), 0) END AS shortage";

#[derive(FromRow)]
struct GroupRow {
    class: Option<String>,
    month: Option<String>,
    /// 3: the total, 1: a class, 2: a month.
    level: i32,
    #[sqlx(flatten)]
    figures: AccuracyFigures,
}

#[derive(FromRow)]
struct ProductRow {
    product_id: Uuid,
    product_code: String,
    product_name: String,
    #[sqlx(flatten)]
    figures: AccuracyFigures,
}

/// How accurate the stock was, by what the counts posted in a period found.
#[utoipa::path(get, path = "/inventory/count-accuracy", tag = "inventory", params(CountAccuracyParams),
    responses((status = 200, body = CountAccuracy), (status = 422, body = ErrorBody)))]
async fn count_accuracy(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(p): Query<CountAccuracyParams>,
) -> AppResult<Json<CountAccuracy>> {
    user.require(Permission::InventoryRead)?;
    let to = p.to.unwrap_or_else(tradocraft_core::today);
    let from = p
        .from
        .or_else(|| to.checked_sub_months(Months::new(12)))
        .unwrap_or(to);
    if from > to {
        return Err(AppError::Validation("from must not be after to".into()));
    }
    let costs = user.can(Permission::InventoryCost);
    let mut tx = state.db.begin().await?;
    // The totals and the products are of the same moment.
    sqlx::query("SET TRANSACTION ISOLATION LEVEL REPEATABLE READ, READ ONLY")
        .execute(&mut *tx)
        .await?;
    let rows: Vec<GroupRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{LINES} SELECT class, month, grouping(class, month) AS level, {FIGURES}
         FROM lines GROUP BY GROUPING SETS ((), (class), (month)) ORDER BY class, month"
    )))
    .bind(user.company_id)
    .bind(p.warehouse_id)
    .bind(from)
    .bind(to)
    .bind(costs)
    .fetch_all(&mut *tx)
    .await?;
    let products: Vec<ProductRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{LINES} SELECT l.product_id, p.code AS product_code, p.name AS product_name, {FIGURES}
         FROM lines l JOIN products.products p ON p.id = l.product_id
         GROUP BY l.product_id, p.code, p.name HAVING count(*) FILTER (WHERE diff <> 0) > 0
         ORDER BY sum(abs(value)) DESC NULLS LAST, count(*) FILTER (WHERE diff <> 0) DESC, p.code
         LIMIT {PRODUCTS}"
    )))
    .bind(user.company_id)
    .bind(p.warehouse_id)
    .bind(from)
    .bind(to)
    .bind(costs)
    .fetch_all(&mut *tx)
    .await?;
    let mut answer = CountAccuracy {
        from,
        to,
        total: AccuracyFigures::default(),
        classes: Vec::new(),
        months: Vec::new(),
        products: products
            .into_iter()
            .map(|r| AccuracyProduct {
                product_id: r.product_id,
                product_code: r.product_code,
                product_name: r.product_name,
                figures: r.figures,
            })
            .collect(),
    };
    for r in rows {
        match (r.level, r.class, r.month) {
            (3, _, _) => answer.total = r.figures,
            (1, Some(name), _) => answer.classes.push(AccuracyGroup {
                name,
                figures: r.figures,
            }),
            (2, _, Some(name)) => answer.months.push(AccuracyGroup {
                name,
                figures: r.figures,
            }),
            // Products without a class.
            _ => {}
        }
    }
    Ok(Json(answer))
}

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new().routes(routes!(count_accuracy))
}
