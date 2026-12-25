//! Fixed assets (ADR 0143): their categories, the register, and the monthly depreciation. A draft
//! can still be changed and deleted. Activating an asset fixes what it cost and, when it was
//! bought on another account, moves its value to the asset account. After that, a run posts one
//! entry per asset and month.

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::Json;
use chrono::{Datelike, NaiveDate};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgConnection, PgPool};
use tradocraft_core::{
    audit, concurrency, modules, new_id, numbering, today, AppError, AppResult, AppState,
    CurrentUser, Permission,
};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::depreciation::{month_end, DepreciationMethod, PlannedDepreciation, Proration, Terms};
use crate::disposals::{self, AssetDisposal};
use crate::posting::{self, journal_of_kind, LineInput, NewEntry, Source};
use crate::tags;

type ErrorBody = tradocraft_core::error::ErrorBody;

/// The source kind of the entries that bring an asset into the books and take it out.
pub const ASSET_SOURCE: &str = "asset";
/// The source kind of a depreciation entry.
pub const DEPRECIATION_SOURCE: &str = "asset_depreciation";

/// Entries one request posts at most, so that it ends well before its time limit.
const RUN_LIMIT: usize = 200;

// ---------------------------------------------------------------------------------------------
// Categories
// ---------------------------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, FromRow, ToSchema)]
pub struct AssetCategory {
    pub id: Uuid,
    pub name: String,
    pub asset_account_id: Uuid,
    pub depreciation_account_id: Uuid,
    pub expense_account_id: Uuid,
    /// Where the profit on a sale goes.
    pub gain_account_id: Option<Uuid>,
    /// Where the loss on a sale or disposal goes.
    pub loss_account_id: Option<Uuid>,
    pub method: DepreciationMethod,
    pub life_months: i32,
    /// Percent per year of the book value; without it, twice the straight-line rate.
    #[schema(value_type = Option<String>)]
    pub declining_rate: Option<Decimal>,
    pub proration: Proration,
    pub active: bool,
    pub version: i64,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct AssetCategoryInput {
    pub name: String,
    /// Holds what the assets cost.
    pub asset_account_id: Uuid,
    /// Holds what was depreciated so far.
    pub depreciation_account_id: Uuid,
    pub expense_account_id: Uuid,
    /// Where the profit on a sale goes; needed once there is one.
    pub gain_account_id: Option<Uuid>,
    /// Where the loss on a sale or disposal goes; needed once there is one.
    pub loss_account_id: Option<Uuid>,
    pub method: DepreciationMethod,
    pub life_months: i32,
    #[schema(value_type = Option<String>, example = "40")]
    pub declining_rate: Option<Decimal>,
    pub proration: Proration,
    #[serde(default = "yes")]
    pub active: bool,
    pub version: Option<i64>,
}

fn yes() -> bool {
    true
}

fn check_method(
    method: DepreciationMethod,
    life_months: i32,
    declining_rate: Option<Decimal>,
) -> AppResult<()> {
    let v = |m: &str| Err(AppError::Validation(m.into()));
    if !(1..=1200).contains(&life_months) {
        return v("the useful life is 1 to 1200 months");
    }
    if let Some(rate) = declining_rate {
        if method != DepreciationMethod::DecliningBalance {
            return v("only the declining balance has a rate");
        }
        if rate <= Decimal::ZERO || rate > Decimal::ONE_HUNDRED || rate.normalize().scale() > 2 {
            return v("the rate is more than 0 and at most 100 percent, with at most 2 decimals");
        }
    }
    Ok(())
}

async fn check_category(
    conn: &mut PgConnection,
    company_id: Uuid,
    i: &AssetCategoryInput,
) -> AppResult<()> {
    if i.name.trim().is_empty() || i.name.chars().count() > 200 {
        return Err(AppError::Validation(
            "the name has 1 to 200 characters".into(),
        ));
    }
    check_method(i.method, i.life_months, i.declining_rate)?;
    for (id, kind, what) in [
        (Some(i.asset_account_id), "asset", "asset account"),
        (
            Some(i.depreciation_account_id),
            "asset",
            "depreciation account",
        ),
        (Some(i.expense_account_id), "expense", "expense account"),
        (i.gain_account_id, "income", "account for profits"),
        (i.loss_account_id, "expense", "account for losses"),
    ] {
        let Some(id) = id else { continue };
        // Shared until the save commits, so the kind of the account cannot change meanwhile.
        let found: Option<(String, bool)> = sqlx::query_as(
            "SELECT kind, active FROM accounting.accounts
              WHERE company_id = $1 AND id = $2 FOR SHARE",
        )
        .bind(company_id)
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
        match found {
            Some((k, true)) if k == kind => {}
            Some((_, false)) => {
                return Err(AppError::Validation(format!("the {what} is not active")))
            }
            Some(_) => {
                return Err(AppError::Validation(format!(
                    "the {what} must be an account of the kind {kind}"
                )))
            }
            None => return Err(AppError::Validation(format!("unknown {what}"))),
        }
    }
    Ok(())
}

const CATEGORY: &str = "SELECT id, name, asset_account_id, depreciation_account_id,
        expense_account_id, gain_account_id, loss_account_id, method, life_months, declining_rate,
        proration, active, version
   FROM accounting.asset_categories WHERE company_id = $1";

/// A category of the company.
pub async fn load_category(
    conn: &mut PgConnection,
    company_id: Uuid,
    id: Uuid,
) -> AppResult<AssetCategory> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!("{CATEGORY} AND id = $2")))
        .bind(company_id)
        .bind(id)
        .fetch_optional(conn)
        .await?
        .ok_or(AppError::NotFound("asset category"))
}

/// The asset categories, by name.
#[utoipa::path(get, path = "/accounting/asset-categories", tag = "accounting",
    responses((status = 200, body = Vec<AssetCategory>), (status = 403, body = ErrorBody)))]
pub(crate) async fn list_asset_categories(
    State(state): State<AppState>,
    user: CurrentUser,
) -> AppResult<Json<Vec<AssetCategory>>> {
    user.require(Permission::AccountingRead)?;
    Ok(Json(
        sqlx::query_as(sqlx::AssertSqlSafe(format!("{CATEGORY} ORDER BY name")))
            .bind(user.company_id)
            .fetch_all(&state.db)
            .await?,
    ))
}

/// Adds an asset category (audited).
#[utoipa::path(post, path = "/accounting/asset-categories", tag = "accounting",
    request_body = AssetCategoryInput,
    responses((status = 201, body = AssetCategory), (status = 403, body = ErrorBody),
              (status = 409, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub(crate) async fn create_asset_category(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(input): Json<AssetCategoryInput>,
) -> AppResult<(StatusCode, Json<AssetCategory>)> {
    user.require(Permission::AccountingAdmin)?;
    let mut tx = state.db.begin().await?;
    check_category(&mut tx, user.company_id, &input).await?;
    let id = new_id();
    sqlx::query(
        "INSERT INTO accounting.asset_categories
                (id, company_id, name, asset_account_id, depreciation_account_id,
                 expense_account_id, method, life_months, declining_rate, proration, active,
                 gain_account_id, loss_account_id)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13)",
    )
    .bind(id)
    .bind(user.company_id)
    .bind(input.name.trim())
    .bind(input.asset_account_id)
    .bind(input.depreciation_account_id)
    .bind(input.expense_account_id)
    .bind(input.method)
    .bind(input.life_months)
    .bind(input.declining_rate)
    .bind(input.proration)
    .bind(input.active)
    .bind(input.gain_account_id)
    .bind(input.loss_account_id)
    .execute(&mut *tx)
    .await?;
    let made = load_category(&mut tx, user.company_id, id).await?;
    audit::record(
        &mut tx,
        &user,
        "asset_category",
        id,
        "created",
        serde_json::to_value(&made).unwrap_or_default(),
    )
    .await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(made)))
}

/// Changes an asset category (audited). Assets that are active keep their accounts and terms.
#[utoipa::path(put, path = "/accounting/asset-categories/{id}", tag = "accounting",
    params(("id" = Uuid, Path)), request_body = AssetCategoryInput,
    responses((status = 200, body = AssetCategory), (status = 403, body = ErrorBody),
              (status = 404, body = ErrorBody), (status = 409, body = ErrorBody),
              (status = 422, body = ErrorBody)))]
pub(crate) async fn update_asset_category(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<AssetCategoryInput>,
) -> AppResult<Json<AssetCategory>> {
    user.require(Permission::AccountingAdmin)?;
    let mut tx = state.db.begin().await?;
    sqlx::query(
        "SELECT 1 FROM accounting.asset_categories WHERE company_id = $1 AND id = $2 FOR UPDATE",
    )
    .bind(user.company_id)
    .bind(id)
    .execute(&mut *tx)
    .await?;
    let old = load_category(&mut tx, user.company_id, id).await?;
    concurrency::check_version(input.version, old.version, "the asset category")?;
    check_category(&mut tx, user.company_id, &input).await?;
    sqlx::query(
        "UPDATE accounting.asset_categories
            SET name = $3, asset_account_id = $4, depreciation_account_id = $5,
                expense_account_id = $6, method = $7, life_months = $8, declining_rate = $9,
                proration = $10, active = $11, gain_account_id = $12, loss_account_id = $13,
                updated_at = now()
          WHERE company_id = $1 AND id = $2",
    )
    .bind(user.company_id)
    .bind(id)
    .bind(input.name.trim())
    .bind(input.asset_account_id)
    .bind(input.depreciation_account_id)
    .bind(input.expense_account_id)
    .bind(input.method)
    .bind(input.life_months)
    .bind(input.declining_rate)
    .bind(input.proration)
    .bind(input.active)
    .bind(input.gain_account_id)
    .bind(input.loss_account_id)
    .execute(&mut *tx)
    .await?;
    let new = load_category(&mut tx, user.company_id, id).await?;
    audit::record(
        &mut tx,
        &user,
        "asset_category",
        id,
        "updated",
        serde_json::json!({ "old": old, "new": new }),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(new))
}

/// Deletes an asset category that no asset has (audited).
#[utoipa::path(delete, path = "/accounting/asset-categories/{id}", tag = "accounting",
    params(("id" = Uuid, Path)),
    responses((status = 204), (status = 403, body = ErrorBody), (status = 404, body = ErrorBody),
              (status = 409, body = ErrorBody, description = "Assets have this category")))]
pub(crate) async fn delete_asset_category(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> AppResult<StatusCode> {
    user.require(Permission::AccountingAdmin)?;
    let mut tx = state.db.begin().await?;
    // The lock keeps out an asset that is being added: its foreign key waits for it.
    sqlx::query(
        "SELECT 1 FROM accounting.asset_categories WHERE company_id = $1 AND id = $2 FOR UPDATE",
    )
    .bind(user.company_id)
    .bind(id)
    .execute(&mut *tx)
    .await?;
    let old = load_category(&mut tx, user.company_id, id).await?;
    let used: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM accounting.assets WHERE company_id = $1 AND category_id = $2)",
    )
    .bind(user.company_id)
    .bind(id)
    .fetch_one(&mut *tx)
    .await?;
    if used {
        return Err(AppError::Conflict(format!(
            "there are assets of the category {}: make it inactive instead",
            old.name
        )));
    }
    sqlx::query("DELETE FROM accounting.asset_categories WHERE company_id = $1 AND id = $2")
        .bind(user.company_id)
        .bind(id)
        .execute(&mut *tx)
        .await?;
    audit::record(
        &mut tx,
        &user,
        "asset_category",
        id,
        "deleted",
        serde_json::to_value(&old).unwrap_or_default(),
    )
    .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

// ---------------------------------------------------------------------------------------------
// Assets
// ---------------------------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, FromRow, ToSchema)]
pub struct Asset {
    pub id: Uuid,
    /// FA2026-00001.
    pub number: String,
    pub name: String,
    pub notes: String,
    pub category_id: Uuid,
    pub category_name: String,
    /// draft | active | disposed
    pub status: String,
    /// What it cost, in the company currency as every amount here.
    #[schema(value_type = String)]
    pub value: Decimal,
    /// What it is still worth at the end of its life.
    #[schema(value_type = String)]
    pub salvage_value: Decimal,
    #[schema(value_type = String, format = Date)]
    pub start_date: NaiveDate,
    pub method: DepreciationMethod,
    pub life_months: i32,
    #[schema(value_type = Option<String>)]
    pub declining_rate: Option<Decimal>,
    pub proration: Proration,
    /// What was depreciated in another program, and until when.
    #[schema(value_type = String)]
    pub prior_depreciation: Decimal,
    #[schema(value_type = Option<String>, format = Date)]
    pub prior_until: Option<NaiveDate>,
    /// The document it was bought with, such as `supplier_invoice`.
    pub source_type: Option<String>,
    pub source_id: Option<Uuid>,
    pub source_line_id: Option<Uuid>,
    /// The account its value is moved from when it is activated.
    pub from_account_id: Option<Uuid>,
    /// The entry that moved it.
    pub acquisition_entry_id: Option<Uuid>,
    /// Depreciated so far, with what another program did.
    #[schema(value_type = String)]
    pub depreciated: Decimal,
    #[schema(value_type = String)]
    pub book_value: Decimal,
    /// The last month that is posted.
    #[schema(value_type = Option<String>, format = Date)]
    pub depreciated_until: Option<NaiveDate>,
    pub version: i64,
    pub asset_account_id: Uuid,
    pub depreciation_account_id: Uuid,
    pub expense_account_id: Uuid,
    #[serde(skip)]
    pub(crate) activations: i32,
}

#[derive(Debug, Clone, Serialize, FromRow, ToSchema)]
pub struct AssetAnalytic {
    pub dimension_id: Uuid,
    pub analytic_account_id: Uuid,
    pub code: String,
    pub name: String,
}

/// A month of depreciation that is posted.
#[derive(Debug, Clone, Serialize, FromRow, ToSchema)]
pub struct PostedDepreciation {
    pub id: Uuid,
    /// The last day of the month it is for.
    #[schema(value_type = String, format = Date)]
    pub month_end: NaiveDate,
    #[schema(value_type = String)]
    pub amount: Decimal,
    pub entry_id: Uuid,
    pub entry_number: Option<String>,
    /// Later than the month when that was closed.
    #[schema(value_type = String, format = Date)]
    pub entry_date: NaiveDate,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct AssetDetail {
    #[serde(flatten)]
    pub asset: Asset,
    pub analytics: Vec<AssetAnalytic>,
    pub posted: Vec<PostedDepreciation>,
    /// The months still to come, as the asset is now.
    pub planned: Vec<PlannedDepreciation>,
    /// How it left the company.
    pub disposal: Option<AssetDisposal>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct AssetList {
    pub total: i64,
    pub items: Vec<Asset>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct AssetInput {
    pub name: String,
    #[serde(default)]
    pub notes: String,
    pub category_id: Uuid,
    #[schema(value_type = String, example = "12000.00")]
    pub value: Decimal,
    #[serde(default)]
    #[schema(value_type = String, example = "0")]
    pub salvage_value: Decimal,
    /// When it was taken into use: depreciation starts in this month.
    #[serde(deserialize_with = "tradocraft_core::serde_util::date")]
    #[schema(value_type = String, format = Date)]
    pub start_date: NaiveDate,
    pub method: DepreciationMethod,
    pub life_months: i32,
    #[schema(value_type = Option<String>)]
    pub declining_rate: Option<Decimal>,
    pub proration: Proration,
    #[serde(default)]
    #[schema(value_type = String)]
    pub prior_depreciation: Decimal,
    /// The last day of a month; needed with `prior_depreciation`.
    #[serde(default, deserialize_with = "tradocraft_core::serde_util::opt_date")]
    #[schema(value_type = Option<String>, format = Date)]
    pub prior_until: Option<NaiveDate>,
    /// The account the purchase was booked on, when the value is not on the asset account yet.
    pub from_account_id: Option<Uuid>,
    /// Analytic accounts, at most one per dimension.
    #[serde(default)]
    pub analytics: Vec<Uuid>,
    pub version: Option<i64>,
}

/// The document an asset was bought with.
#[derive(Debug, Clone, Copy)]
pub struct AssetSource<'a> {
    pub kind: &'a str,
    pub id: Uuid,
    pub line_id: Uuid,
    /// The analytic accounts that line is booked on.
    pub analytics: &'a [Uuid],
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct AssetParams {
    /// One or more of draft, active and disposed, comma separated.
    pub status: Option<String>,
    /// One or more category ids, comma separated.
    pub category_id: Option<String>,
    pub source_type: Option<String>,
    pub source_id: Option<Uuid>,
    /// Number or name contains this.
    pub q: Option<String>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

#[derive(Debug, Default, Deserialize, ToSchema)]
pub struct ActivateAssetInput {
    pub version: Option<i64>,
    /// The date of the entry that moves the value to the asset account. Default: the start date.
    #[serde(default, deserialize_with = "tradocraft_core::serde_util::opt_date")]
    #[schema(value_type = Option<String>, format = Date)]
    pub entry_date: Option<NaiveDate>,
}

#[derive(Debug, Default, Deserialize, ToSchema)]
pub struct UndoAssetInput {
    /// The date of the reversal. Default: the date of the entry it takes back.
    #[serde(default, deserialize_with = "tradocraft_core::serde_util::opt_date")]
    #[schema(value_type = Option<String>, format = Date)]
    pub date: Option<NaiveDate>,
}

const ASSET_COLUMNS: &str = "a.id, a.number, a.name, a.notes, a.category_id,
        c.name AS category_name, a.status, a.value, a.salvage_value, a.start_date, a.method,
        a.life_months, a.declining_rate, a.proration, a.prior_depreciation, a.prior_until,
        a.source_type, a.source_id, a.source_line_id, a.from_account_id, a.acquisition_entry_id,
        a.prior_depreciation + d.amount AS depreciated,
        CASE WHEN a.status = 'disposed' THEN 0
             ELSE a.value - a.prior_depreciation - d.amount END AS book_value,
        COALESCE(d.last, a.prior_until) AS depreciated_until, a.version,
        a.asset_account_id, a.depreciation_account_id, a.expense_account_id, a.activations";
const ASSET_FROM: &str = "accounting.assets a
   JOIN accounting.asset_categories c ON c.company_id = a.company_id AND c.id = a.category_id
   CROSS JOIN LATERAL (SELECT COALESCE(sum(x.amount), 0) AS amount, max(x.month_end) AS last
                         FROM accounting.asset_depreciations x
                        WHERE x.company_id = a.company_id AND x.asset_id = a.id
                          AND x.undone_at IS NULL) d";

pub(crate) async fn load(conn: &mut PgConnection, company_id: Uuid, id: Uuid) -> AppResult<Asset> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT {ASSET_COLUMNS} FROM {ASSET_FROM} WHERE a.company_id = $1 AND a.id = $2"
    )))
    .bind(company_id)
    .bind(id)
    .fetch_optional(conn)
    .await?
    .ok_or(AppError::NotFound("asset"))
}

/// Locks an asset for the rest of the transaction, then reads it with what is posted.
pub(crate) async fn lock(conn: &mut PgConnection, company_id: Uuid, id: Uuid) -> AppResult<Asset> {
    sqlx::query("SELECT 1 FROM accounting.assets WHERE company_id = $1 AND id = $2 FOR UPDATE")
        .bind(company_id)
        .bind(id)
        .execute(&mut *conn)
        .await?;
    load(conn, company_id, id).await
}

pub(crate) async fn posted(
    conn: &mut PgConnection,
    company_id: Uuid,
    asset_id: Uuid,
) -> AppResult<Vec<PostedDepreciation>> {
    Ok(sqlx::query_as(
        "SELECT x.id, x.month_end, x.amount, x.entry_id, e.number AS entry_number, e.entry_date
           FROM accounting.asset_depreciations x
           JOIN accounting.journal_entries e ON e.company_id = x.company_id AND e.id = x.entry_id
          WHERE x.company_id = $1 AND x.asset_id = $2 AND x.undone_at IS NULL
          ORDER BY x.month_end",
    )
    .bind(company_id)
    .bind(asset_id)
    .fetch_all(conn)
    .await?)
}

async fn analytics(
    conn: &mut PgConnection,
    company_id: Uuid,
    asset_id: Uuid,
) -> AppResult<Vec<AssetAnalytic>> {
    Ok(sqlx::query_as(
        "SELECT x.dimension_id, x.analytic_account_id, aa.code, aa.name
           FROM accounting.asset_analytics x
           JOIN accounting.analytic_dimensions d ON d.company_id = x.company_id AND d.id = x.dimension_id
           JOIN accounting.analytic_accounts aa ON aa.company_id = x.company_id AND aa.id = x.analytic_account_id
          WHERE x.company_id = $1 AND x.asset_id = $2 ORDER BY d.code",
    )
    .bind(company_id)
    .bind(asset_id)
    .fetch_all(conn)
    .await?)
}

/// The analytic accounts of an asset, for the lines of its entries.
pub(crate) async fn analytic_ids(
    conn: &mut PgConnection,
    company_id: Uuid,
    asset_id: Uuid,
) -> AppResult<Vec<Uuid>> {
    Ok(analytics(conn, company_id, asset_id)
        .await?
        .iter()
        .map(|t| t.analytic_account_id)
        .collect())
}

pub(crate) async fn set_status(
    conn: &mut PgConnection,
    company_id: Uuid,
    id: Uuid,
    status: &str,
) -> AppResult<()> {
    sqlx::query(
        "UPDATE accounting.assets SET status = $3, updated_at = now()
          WHERE company_id = $1 AND id = $2",
    )
    .bind(company_id)
    .bind(id)
    .bind(status)
    .execute(conn)
    .await?;
    Ok(())
}

/// The first month of the company's fiscal years: the one after its last year ends. January when
/// it has none.
pub(crate) async fn year_start_month(conn: &mut PgConnection, company_id: Uuid) -> AppResult<u32> {
    let end: Option<NaiveDate> = sqlx::query_scalar(
        "SELECT max(end_date) FROM accounting.fiscal_years WHERE company_id = $1",
    )
    .bind(company_id)
    .fetch_one(conn)
    .await?;
    Ok(end.and_then(|d| d.succ_opt()).map_or(1, |d| d.month()))
}

pub(crate) fn terms(a: &Asset, year_start_month: u32) -> Terms {
    Terms {
        value: a.value,
        salvage_value: a.salvage_value,
        start_date: a.start_date,
        method: a.method,
        life_months: a.life_months.max(1) as u32,
        declining_rate: a.declining_rate,
        proration: a.proration,
        prior_depreciation: a.prior_depreciation,
        prior_until: a.prior_until,
        year_start_month,
    }
}

pub(crate) fn amounts(posted: &[PostedDepreciation]) -> Vec<(NaiveDate, Decimal)> {
    posted.iter().map(|p| (p.month_end, p.amount)).collect()
}

/// The asset with its analytic accounts, what is posted and what is still to come.
pub async fn detail(conn: &mut PgConnection, company_id: Uuid, id: Uuid) -> AppResult<AssetDetail> {
    let asset = load(&mut *conn, company_id, id).await?;
    let posted = posted(&mut *conn, company_id, id).await?;
    let start = year_start_month(&mut *conn, company_id).await?;
    let planned = if asset.status == "disposed" {
        vec![]
    } else {
        terms(&asset, start).plan(&amounts(&posted))
    };
    Ok(AssetDetail {
        disposal: disposals::live(&mut *conn, company_id, id).await?,
        analytics: analytics(conn, company_id, id).await?,
        asset,
        posted,
        planned,
    })
}

pub(crate) fn check_money(what: &str, v: Decimal) -> AppResult<()> {
    if v < Decimal::ZERO || v.normalize().scale() > 2 || v > Decimal::new(999_999_999_999, 2) {
        return Err(AppError::Validation(format!(
            "the {what} is 0 to 9999999999.99, with at most 2 decimals"
        )));
    }
    Ok(())
}

fn check_input(i: &AssetInput) -> AppResult<()> {
    let v = |m: &str| Err(AppError::Validation(m.into()));
    if i.name.trim().is_empty() || i.name.chars().count() > 200 {
        return v("the name has 1 to 200 characters");
    }
    if i.notes.chars().count() > 4000 {
        return v("the notes have at most 4000 characters");
    }
    if !(1900..=2200).contains(&i.start_date.year()) {
        return v("the start date is out of range");
    }
    check_money("value", i.value)?;
    check_money("salvage value", i.salvage_value)?;
    check_money("earlier depreciation", i.prior_depreciation)?;
    if i.value.is_zero() {
        return v("the value must be more than 0");
    }
    if i.salvage_value >= i.value {
        return v("the salvage value must be less than the value");
    }
    if i.prior_depreciation > i.value - i.salvage_value {
        return v("the earlier depreciation is more than there is to depreciate");
    }
    match (i.prior_depreciation.is_zero(), i.prior_until) {
        (true, None) => {}
        (false, Some(until)) => {
            if until != month_end(until) {
                return v("the earlier depreciation ends on the last day of a month");
            }
            if until < i.start_date {
                return v("the earlier depreciation cannot end before the start date");
            }
        }
        _ => return v("give both the earlier depreciation and until when it goes"),
    }
    check_method(i.method, i.life_months, i.declining_rate)
}

/// Replaces the analytic accounts of an asset.
async fn save_analytics(
    conn: &mut PgConnection,
    company_id: Uuid,
    asset_id: Uuid,
    ids: &[Uuid],
) -> AppResult<()> {
    sqlx::query("DELETE FROM accounting.asset_analytics WHERE company_id = $1 AND asset_id = $2")
        .bind(company_id)
        .bind(asset_id)
        .execute(&mut *conn)
        .await?;
    let found: Vec<(Uuid, Uuid)> = sqlx::query_as(
        "SELECT id, dimension_id FROM accounting.analytic_accounts
          WHERE company_id = $1 AND id = ANY($2)",
    )
    .bind(company_id)
    .bind(ids)
    .fetch_all(&mut *conn)
    .await?;
    let mut dimensions = Vec::new();
    for id in ids {
        let Some((_, dimension)) = found.iter().find(|f| f.0 == *id) else {
            return Err(AppError::Validation("unknown analytic account".into()));
        };
        if dimensions.contains(dimension) {
            return Err(AppError::Validation(
                "at most one analytic account per dimension".into(),
            ));
        }
        dimensions.push(*dimension);
        sqlx::query(
            "INSERT INTO accounting.asset_analytics
                    (company_id, asset_id, dimension_id, analytic_account_id)
             VALUES ($1, $2, $3, $4)",
        )
        .bind(company_id)
        .bind(asset_id)
        .bind(dimension)
        .bind(id)
        .execute(&mut *conn)
        .await?;
    }
    Ok(())
}

async fn check_from_account(
    conn: &mut PgConnection,
    company_id: Uuid,
    id: Option<Uuid>,
    category: &AssetCategory,
) -> AppResult<()> {
    let Some(id) = id else { return Ok(()) };
    if id == category.asset_account_id {
        return Err(AppError::Validation(
            "the value is on the asset account already: leave out the account it comes from".into(),
        ));
    }
    let known: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM accounting.accounts WHERE company_id = $1 AND id = $2)",
    )
    .bind(company_id)
    .bind(id)
    .fetch_one(conn)
    .await?;
    if !known {
        return Err(AppError::Validation("unknown account".into()));
    }
    Ok(())
}

/// Adds a draft asset (audited), by hand or from a document. Returns its id.
pub async fn create(
    conn: &mut PgConnection,
    user: &CurrentUser,
    input: &AssetInput,
    source: Option<AssetSource<'_>>,
) -> AppResult<Uuid> {
    check_input(input)?;
    let category = load_category(&mut *conn, user.company_id, input.category_id).await?;
    if !category.active {
        return Err(AppError::Validation(format!(
            "the category {} is not active",
            category.name
        )));
    }
    check_from_account(
        &mut *conn,
        user.company_id,
        input.from_account_id,
        &category,
    )
    .await?;
    let year = today().year();
    let seq = numbering::next_number(&mut *conn, user.company_id, "fixed_asset", year).await?;
    let number = format!("FA{year}-{seq:05}");
    let id = new_id();
    sqlx::query(
        "INSERT INTO accounting.assets
                (id, company_id, number, name, notes, category_id, asset_account_id,
                 depreciation_account_id, expense_account_id, value, salvage_value, start_date,
                 method, life_months, declining_rate, proration, prior_depreciation, prior_until,
                 from_account_id, source_type, source_id, source_line_id, created_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, $18,
                 $19, $20, $21, $22, $23)",
    )
    .bind(id)
    .bind(user.company_id)
    .bind(&number)
    .bind(input.name.trim())
    .bind(input.notes.trim())
    .bind(input.category_id)
    .bind(category.asset_account_id)
    .bind(category.depreciation_account_id)
    .bind(category.expense_account_id)
    .bind(input.value)
    .bind(input.salvage_value)
    .bind(input.start_date)
    .bind(input.method)
    .bind(input.life_months)
    .bind(input.declining_rate)
    .bind(input.proration)
    .bind(input.prior_depreciation)
    .bind(input.prior_until)
    .bind(input.from_account_id)
    .bind(source.map(|s| s.kind))
    .bind(source.map(|s| s.id))
    .bind(source.map(|s| s.line_id))
    .bind(user.user_id)
    .execute(&mut *conn)
    .await?;
    save_analytics(&mut *conn, user.company_id, id, &input.analytics).await?;
    sqlx::query(
        "INSERT INTO accounting.asset_source_analytics
                (company_id, asset_id, dimension_id, analytic_account_id)
         SELECT company_id, $2, dimension_id, id FROM accounting.analytic_accounts
          WHERE company_id = $1 AND id = ANY($3)",
    )
    .bind(user.company_id)
    .bind(id)
    .bind(source.map_or(&[][..], |s| s.analytics))
    .execute(&mut *conn)
    .await?;
    let made = load(&mut *conn, user.company_id, id).await?;
    audit::record(
        conn,
        user,
        "asset",
        id,
        "created",
        serde_json::to_value(&made).unwrap_or_default(),
    )
    .await?;
    Ok(id)
}

/// The numbers of the assets that were bought with a document, for the module that owns it.
pub async fn of_source(
    conn: &mut PgConnection,
    company_id: Uuid,
    kind: &str,
    id: Uuid,
    line_id: Option<Uuid>,
) -> AppResult<Vec<String>> {
    Ok(sqlx::query_scalar(
        "SELECT number FROM accounting.assets
          WHERE company_id = $1 AND source_type = $2 AND source_id = $3
            AND ($4::uuid IS NULL OR source_line_id = $4) ORDER BY number",
    )
    .bind(company_id)
    .bind(kind)
    .bind(id)
    .bind(line_id)
    .fetch_all(conn)
    .await?)
}

/// Refuses a change of what is fixed once an asset is active.
fn check_fixed(old: &Asset, new: &AssetInput) -> AppResult<()> {
    let changed = [
        (old.category_id != new.category_id, "category"),
        (old.value != new.value, "value"),
        (old.start_date != new.start_date, "start date"),
        (old.proration != new.proration, "first month"),
        (
            (old.prior_depreciation, old.prior_until) != (new.prior_depreciation, new.prior_until),
            "earlier depreciation",
        ),
        (
            old.from_account_id != new.from_account_id,
            "account it comes from",
        ),
    ];
    match changed.iter().find(|c| c.0) {
        Some((_, what)) => Err(AppError::Conflict(format!(
            "{} is active: its {what} is fixed. Take it back to draft to change that",
            old.number
        ))),
        None => Ok(()),
    }
}

/// The assets, newest first.
#[utoipa::path(get, path = "/accounting/assets", tag = "accounting", params(AssetParams),
    responses((status = 200, body = AssetList), (status = 403, body = ErrorBody),
              (status = 422, body = ErrorBody)))]
pub(crate) async fn list_assets(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(p): Query<AssetParams>,
) -> AppResult<Json<AssetList>> {
    user.require(Permission::AccountingRead)?;
    let split = |s: &str| -> Vec<String> {
        s.split(',')
            .map(str::trim)
            .filter(|v| !v.is_empty())
            .map(str::to_owned)
            .collect()
    };
    let statuses = p.status.as_deref().map(split);
    let categories = p
        .category_id
        .as_deref()
        .map(|ids| {
            split(ids)
                .iter()
                .map(|id| {
                    id.parse::<Uuid>()
                        .map_err(|_| AppError::Validation(format!("invalid category id {id:?}")))
                })
                .collect::<AppResult<Vec<_>>>()
        })
        .transpose()?;
    let q = p.q.as_deref().map(str::trim).filter(|q| !q.is_empty());
    let filter = "a.company_id = $1
        AND ($2::text[] IS NULL OR a.status = ANY($2))
        AND ($3::uuid[] IS NULL OR a.category_id = ANY($3))
        AND ($4::text IS NULL OR a.source_type = $4)
        AND ($5::uuid IS NULL OR a.source_id = $5)
        AND ($6::text IS NULL OR strpos(lower(a.number || ' ' || a.name), lower($6)) > 0)";
    let mut conn = state.db.acquire().await?;
    let total: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "SELECT count(*) FROM accounting.assets a WHERE {filter}"
    )))
    .bind(user.company_id)
    .bind(&statuses)
    .bind(&categories)
    .bind(&p.source_type)
    .bind(p.source_id)
    .bind(q)
    .fetch_one(&mut *conn)
    .await?;
    let items = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT {ASSET_COLUMNS} FROM {ASSET_FROM} WHERE {filter}
          ORDER BY a.number DESC LIMIT $7 OFFSET $8"
    )))
    .bind(user.company_id)
    .bind(&statuses)
    .bind(&categories)
    .bind(&p.source_type)
    .bind(p.source_id)
    .bind(q)
    .bind(p.limit.unwrap_or(100).clamp(1, 1000))
    .bind(p.offset.unwrap_or(0).max(0))
    .fetch_all(&mut *conn)
    .await?;
    Ok(Json(AssetList { total, items }))
}

/// An asset with its depreciation, posted and still to come.
#[utoipa::path(get, path = "/accounting/assets/{id}", tag = "accounting", params(("id" = Uuid, Path)),
    responses((status = 200, body = AssetDetail), (status = 403, body = ErrorBody),
              (status = 404, body = ErrorBody)))]
pub(crate) async fn get_asset(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<AssetDetail>> {
    user.require(Permission::AccountingRead)?;
    let mut tx = state.db.begin().await?;
    sqlx::query("SET TRANSACTION ISOLATION LEVEL REPEATABLE READ, READ ONLY")
        .execute(&mut *tx)
        .await?;
    let found = detail(&mut tx, user.company_id, id).await?;
    tx.commit().await?;
    Ok(Json(found))
}

/// Adds a draft asset.
#[utoipa::path(post, path = "/accounting/assets", tag = "accounting", request_body = AssetInput,
    responses((status = 201, body = AssetDetail), (status = 403, body = ErrorBody),
              (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub(crate) async fn create_asset(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(input): Json<AssetInput>,
) -> AppResult<(StatusCode, Json<AssetDetail>)> {
    user.require(Permission::AccountingWrite)?;
    let mut tx = state.db.begin().await?;
    let id = create(&mut tx, &user, &input, None).await?;
    let made = detail(&mut tx, user.company_id, id).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(made)))
}

/// Changes an asset (audited). Once it is active, what it cost and when it started are fixed; a
/// change of its life, method, rate or salvage value counts for the months not posted yet.
#[utoipa::path(put, path = "/accounting/assets/{id}", tag = "accounting", params(("id" = Uuid, Path)),
    request_body = AssetInput,
    responses((status = 200, body = AssetDetail), (status = 403, body = ErrorBody),
              (status = 404, body = ErrorBody), (status = 409, body = ErrorBody),
              (status = 422, body = ErrorBody)))]
pub(crate) async fn update_asset(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<AssetInput>,
) -> AppResult<Json<AssetDetail>> {
    user.require(Permission::AccountingWrite)?;
    let mut tx = state.db.begin().await?;
    let old = lock(&mut tx, user.company_id, id).await?;
    concurrency::check_version(input.version, old.version, "the asset")?;
    check_input(&input)?;
    if old.status == "disposed" {
        return Err(AppError::Conflict(format!(
            "{} is sold or disposed of: undo that to change it",
            old.number
        )));
    }
    if old.status == "active" {
        // It changes what the coming entries post.
        user.require(Permission::AccountingPost)?;
        check_fixed(&old, &input)?;
        if input.salvage_value > old.book_value {
            return Err(AppError::Validation(format!(
                "the salvage value cannot be more than the book value of {}",
                old.book_value
            )));
        }
        sqlx::query(
            "UPDATE accounting.assets
                SET name = $3, notes = $4, salvage_value = $5, method = $6, life_months = $7,
                    declining_rate = $8, updated_at = now()
              WHERE company_id = $1 AND id = $2",
        )
        .bind(user.company_id)
        .bind(id)
        .bind(input.name.trim())
        .bind(input.notes.trim())
        .bind(input.salvage_value)
        .bind(input.method)
        .bind(input.life_months)
        .bind(input.declining_rate)
        .execute(&mut *tx)
        .await?;
    } else {
        let category = load_category(&mut tx, user.company_id, input.category_id).await?;
        if !category.active && category.id != old.category_id {
            return Err(AppError::Validation(format!(
                "the category {} is not active",
                category.name
            )));
        }
        check_from_account(&mut tx, user.company_id, input.from_account_id, &category).await?;
        sqlx::query(
            "UPDATE accounting.assets
                SET name = $3, notes = $4, category_id = $5, value = $6, salvage_value = $7,
                    start_date = $8, method = $9, life_months = $10, declining_rate = $11,
                    proration = $12, prior_depreciation = $13, prior_until = $14,
                    from_account_id = $15, updated_at = now()
              WHERE company_id = $1 AND id = $2",
        )
        .bind(user.company_id)
        .bind(id)
        .bind(input.name.trim())
        .bind(input.notes.trim())
        .bind(input.category_id)
        .bind(input.value)
        .bind(input.salvage_value)
        .bind(input.start_date)
        .bind(input.method)
        .bind(input.life_months)
        .bind(input.declining_rate)
        .bind(input.proration)
        .bind(input.prior_depreciation)
        .bind(input.prior_until)
        .bind(input.from_account_id)
        .execute(&mut *tx)
        .await?;
    }
    save_analytics(&mut tx, user.company_id, id, &input.analytics).await?;
    let new = detail(&mut tx, user.company_id, id).await?;
    audit::record(
        &mut tx,
        &user,
        "asset",
        id,
        "updated",
        serde_json::json!({ "old": old, "new": new.asset }),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(new))
}

/// Deletes a draft asset (audited). Entries that were undone stay in the ledger.
#[utoipa::path(delete, path = "/accounting/assets/{id}", tag = "accounting", params(("id" = Uuid, Path)),
    responses((status = 204), (status = 403, body = ErrorBody), (status = 404, body = ErrorBody),
              (status = 409, body = ErrorBody, description = "Not a draft")))]
pub(crate) async fn delete_asset(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> AppResult<StatusCode> {
    user.require(Permission::AccountingWrite)?;
    let mut tx = state.db.begin().await?;
    let old = lock(&mut tx, user.company_id, id).await?;
    if old.status != "draft" {
        return Err(AppError::Conflict(format!(
            "{} is not a draft: take it back to draft first",
            old.number
        )));
    }
    // Those of a draft were all undone; the entries and their reversals stay in the ledger.
    for sql in [
        "DELETE FROM accounting.asset_depreciations WHERE company_id = $1 AND asset_id = $2",
        "UPDATE accounting.asset_disposals SET asset_id = NULL
          WHERE company_id = $1 AND asset_id = $2",
    ] {
        sqlx::query(sql)
            .bind(user.company_id)
            .bind(id)
            .execute(&mut *tx)
            .await?;
    }
    sqlx::query("DELETE FROM accounting.assets WHERE company_id = $1 AND id = $2")
        .bind(user.company_id)
        .bind(id)
        .execute(&mut *tx)
        .await?;
    audit::record(
        &mut tx,
        &user,
        "asset",
        id,
        "deleted",
        serde_json::to_value(&old).unwrap_or_default(),
    )
    .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Activates a draft: its depreciation can be posted from now on. When it comes from another
/// account, an entry moves its value to the asset account.
#[utoipa::path(post, path = "/accounting/assets/{id}/activate", tag = "accounting",
    params(("id" = Uuid, Path)), request_body = ActivateAssetInput,
    responses((status = 200, body = AssetDetail), (status = 403, body = ErrorBody),
              (status = 404, body = ErrorBody),
              (status = 409, body = ErrorBody, description = "Not a draft, changed meanwhile, or a closed period"),
              (status = 422, body = ErrorBody)))]
pub(crate) async fn activate_asset(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<ActivateAssetInput>,
) -> AppResult<Json<AssetDetail>> {
    user.require(Permission::AccountingPost)?;
    let mut tx = state.db.begin().await?;
    let a = lock(&mut tx, user.company_id, id).await?;
    concurrency::check_version(input.version, a.version, "the asset")?;
    if a.status != "draft" {
        return Err(AppError::Conflict(format!("{} is not a draft", a.number)));
    }
    let next = terms(&a, 1).next_month(None);
    let first: Option<NaiveDate> = sqlx::query_scalar(
        "SELECT min(start_date) FROM accounting.fiscal_years WHERE company_id = $1",
    )
    .bind(user.company_id)
    .fetch_one(&mut *tx)
    .await?;
    if let Some(first) = first.filter(|f| month_end(next) < *f) {
        return Err(AppError::Validation(format!(
            "{} started before the first fiscal year ({first}): fill in what was depreciated before that",
            a.number
        )));
    }
    let category = load_category(&mut tx, user.company_id, a.category_id).await?;
    check_from_account(&mut tx, user.company_id, a.from_account_id, &category).await?;
    let entry_id = match a.from_account_id {
        None => None,
        Some(from) => {
            let tags = analytic_ids(&mut tx, user.company_id, id).await?;
            let source_tags: Vec<Uuid> = sqlx::query_scalar(
                "SELECT analytic_account_id FROM accounting.asset_source_analytics
                  WHERE company_id = $1 AND asset_id = $2",
            )
            .bind(user.company_id)
            .bind(id)
            .fetch_all(&mut *tx)
            .await?;
            // Those of the invoice line may be closed by now; others chosen for the asset may not.
            tags::check_tags(&mut tx, user.company_id, &tags, &source_tags).await?;
            let journal_id = journal_of_kind(&mut tx, user.company_id, "general").await?;
            let line = |account_id, debit, credit| LineInput {
                account_id,
                label: a.name.clone(),
                debit,
                credit,
                ..Default::default()
            };
            let entry = NewEntry {
                journal_id,
                entry_date: input.entry_date.unwrap_or(a.start_date),
                reference: a.number.clone(),
                memo: format!("Asset {} {}", a.number, a.name),
                source: Some(Source {
                    kind: ASSET_SOURCE.into(),
                    id,
                    purpose: format!("acquisition {}", a.activations + 1),
                }),
                lines: vec![
                    LineInput {
                        analytics: tags,
                        ..line(category.asset_account_id, a.value, Decimal::ZERO)
                    },
                    LineInput {
                        analytics: source_tags,
                        ..line(from, Decimal::ZERO, a.value)
                    },
                ],
            };
            Some(
                posting::post_document_entry(&mut tx, &user, entry)
                    .await?
                    .id,
            )
        }
    };
    sqlx::query(
        "UPDATE accounting.assets
            SET status = 'active', asset_account_id = $3, depreciation_account_id = $4,
                expense_account_id = $5, acquisition_entry_id = $6, activations = activations + 1,
                updated_at = now()
          WHERE company_id = $1 AND id = $2",
    )
    .bind(user.company_id)
    .bind(id)
    .bind(category.asset_account_id)
    .bind(category.depreciation_account_id)
    .bind(category.expense_account_id)
    .bind(entry_id)
    .execute(&mut *tx)
    .await?;
    audit::record(
        &mut tx,
        &user,
        "asset",
        id,
        "activated",
        serde_json::json!({ "number": a.number, "entry_id": entry_id }),
    )
    .await?;
    let made = detail(&mut tx, user.company_id, id).await?;
    tx.commit().await?;
    Ok(Json(made))
}

/// Takes an active asset without depreciation back to draft, and reverses the entry that moved
/// its value.
#[utoipa::path(post, path = "/accounting/assets/{id}/draft", tag = "accounting",
    params(("id" = Uuid, Path)), request_body = UndoAssetInput,
    responses((status = 200, body = AssetDetail), (status = 403, body = ErrorBody),
              (status = 404, body = ErrorBody),
              (status = 409, body = ErrorBody, description = "It has depreciation, is a draft, or a closed period")))]
pub(crate) async fn asset_to_draft(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<UndoAssetInput>,
) -> AppResult<Json<AssetDetail>> {
    user.require(Permission::AccountingPost)?;
    let mut tx = state.db.begin().await?;
    let a = lock(&mut tx, user.company_id, id).await?;
    if a.status != "active" {
        return Err(AppError::Conflict(format!("{} is not active", a.number)));
    }
    if !posted(&mut tx, user.company_id, id).await?.is_empty() {
        return Err(AppError::Conflict(format!(
            "{} has depreciation: undo that first",
            a.number
        )));
    }
    let reversal = match a.acquisition_entry_id {
        Some(entry) => Some(posting::reverse_entry(&mut tx, &user, entry, input.date, None).await?),
        None => None,
    };
    sqlx::query(
        "UPDATE accounting.assets
            SET status = 'draft', acquisition_entry_id = NULL, updated_at = now()
          WHERE company_id = $1 AND id = $2",
    )
    .bind(user.company_id)
    .bind(id)
    .execute(&mut *tx)
    .await?;
    audit::record(
        &mut tx,
        &user,
        "asset",
        id,
        "to_draft",
        serde_json::json!({ "number": a.number, "reversal_id": reversal }),
    )
    .await?;
    let made = detail(&mut tx, user.company_id, id).await?;
    tx.commit().await?;
    Ok(Json(made))
}

/// Reverses the entry of a month of depreciation; returns the reversal.
pub(crate) async fn undo_month(
    conn: &mut PgConnection,
    user: &CurrentUser,
    id: Uuid,
    entry_id: Uuid,
    date: Option<NaiveDate>,
) -> AppResult<Uuid> {
    let reversal = posting::reverse_entry(&mut *conn, user, entry_id, date, None).await?;
    sqlx::query(
        "UPDATE accounting.asset_depreciations
            SET undone_entry_id = $3, undone_by = $4, undone_at = now()
          WHERE company_id = $1 AND id = $2",
    )
    .bind(user.company_id)
    .bind(id)
    .bind(reversal)
    .bind(user.user_id)
    .execute(conn)
    .await?;
    Ok(reversal)
}

/// Undoes the last month of depreciation of an asset with a reversal.
#[utoipa::path(post, path = "/accounting/assets/{id}/undo-depreciation", tag = "accounting",
    params(("id" = Uuid, Path)), request_body = UndoAssetInput,
    responses((status = 200, body = AssetDetail), (status = 403, body = ErrorBody),
              (status = 404, body = ErrorBody),
              (status = 409, body = ErrorBody, description = "Nothing is posted, or a closed period")))]
pub(crate) async fn undo_asset_depreciation(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<UndoAssetInput>,
) -> AppResult<Json<AssetDetail>> {
    user.require(Permission::AccountingPost)?;
    let mut tx = state.db.begin().await?;
    let a = lock(&mut tx, user.company_id, id).await?;
    if a.status == "disposed" {
        return Err(AppError::Conflict(format!(
            "{} is sold or disposed of: undo that first",
            a.number
        )));
    }
    let Some(last) = posted(&mut tx, user.company_id, id).await?.pop() else {
        return Err(AppError::Conflict(format!(
            "{} has no depreciation to undo",
            a.number
        )));
    };
    let reversal = undo_month(&mut tx, &user, last.id, last.entry_id, input.date).await?;
    audit::record(
        &mut tx,
        &user,
        "asset",
        id,
        "depreciation_undone",
        serde_json::json!({ "number": a.number, "month_end": last.month_end,
                            "amount": last.amount.to_string(), "reversal_id": reversal }),
    )
    .await?;
    let made = detail(&mut tx, user.company_id, id).await?;
    tx.commit().await?;
    Ok(Json(made))
}

/// Refuses to reverse an entry of an asset by hand, or the entry that undid one: the register would
/// not know about it.
pub(crate) async fn refuse_reversal(
    conn: &mut PgConnection,
    company_id: Uuid,
    entry_id: Uuid,
) -> AppResult<()> {
    // The number is empty when the asset is deleted.
    let of_asset: Option<Option<String>> = sqlx::query_scalar(
        "SELECT a.number
           FROM accounting.journal_entries e
           JOIN accounting.journal_entries o
             ON o.company_id = e.company_id AND o.id = COALESCE(e.reversed_of, e.id)
           LEFT JOIN accounting.asset_depreciations x
             ON x.company_id = o.company_id AND x.id = o.source_id AND o.source_type = $4
           LEFT JOIN accounting.assets a
             ON a.company_id = o.company_id AND a.id = COALESCE(x.asset_id, o.source_id)
          WHERE e.company_id = $1 AND e.id = $2 AND o.source_type IN ($3, $4)",
    )
    .bind(company_id)
    .bind(entry_id)
    .bind(ASSET_SOURCE)
    .bind(DEPRECIATION_SOURCE)
    .fetch_optional(conn)
    .await?;
    match of_asset {
        Some(Some(n)) => Err(AppError::Conflict(format!(
            "the entry belongs to the asset {n}: undo it there"
        ))),
        Some(None) => Err(AppError::Conflict(
            "the entry belongs to an asset that is deleted".into(),
        )),
        None => Ok(()),
    }
}

// ---------------------------------------------------------------------------------------------
// The depreciation run
// ---------------------------------------------------------------------------------------------

#[derive(Debug, Deserialize, IntoParams)]
pub struct DepreciationParams {
    /// Months that end on or before this day, at most the end of the current month.
    #[serde(deserialize_with = "tradocraft_core::serde_util::date")]
    pub through: NaiveDate,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct DepreciationInput {
    /// Months that end on or before this day, at most the end of the current month.
    #[serde(deserialize_with = "tradocraft_core::serde_util::date")]
    #[schema(value_type = String, format = Date)]
    pub through: NaiveDate,
}

/// What is due of one asset.
#[derive(Debug, Serialize, ToSchema)]
pub struct DueDepreciation {
    pub asset_id: Uuid,
    pub number: String,
    pub name: String,
    /// How many months are due, the last of them, and what they add up to.
    pub months: i32,
    #[schema(value_type = String, format = Date)]
    pub until: NaiveDate,
    #[schema(value_type = String)]
    pub amount: Decimal,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct DepreciationPreview {
    #[schema(value_type = String, format = Date)]
    pub through: NaiveDate,
    pub due: Vec<DueDepreciation>,
    #[schema(value_type = String)]
    pub amount: Decimal,
    /// Whether the worker posts each month when it has ended.
    pub automatic: bool,
    /// What the last automatic run could not do; empty when it did everything.
    pub automatic_problem: String,
}

/// An asset that a run could not depreciate.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct DepreciationProblem {
    pub asset_id: Uuid,
    pub number: String,
    pub message: String,
}

#[derive(Debug, Default, Serialize, ToSchema)]
pub struct DepreciationRun {
    /// Entries posted, one per asset and month.
    pub posted: i32,
    #[schema(value_type = String)]
    pub amount: Decimal,
    pub problems: Vec<DepreciationProblem>,
    /// Whether it stopped before the end; the same request goes on with the rest.
    pub more: bool,
}

fn check_through(through: NaiveDate) -> AppResult<()> {
    let latest = month_end(today());
    if through > latest {
        return Err(AppError::Validation(format!(
            "depreciation is posted up to {latest} at the latest"
        )));
    }
    Ok(())
}

/// The active assets that have something left to depreciate.
async fn depreciable(conn: &mut PgConnection, company_id: Uuid) -> AppResult<Vec<Asset>> {
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT {ASSET_COLUMNS} FROM {ASSET_FROM}
          WHERE a.company_id = $1 AND a.status = 'active'
            AND a.value - a.salvage_value > a.prior_depreciation + d.amount
          ORDER BY a.number"
    )))
    .bind(company_id)
    .fetch_all(conn)
    .await?)
}

/// What is due of an asset up to a day.
async fn due(
    conn: &mut PgConnection,
    company_id: Uuid,
    asset: &Asset,
    year_start: u32,
    through: NaiveDate,
) -> AppResult<Vec<PlannedDepreciation>> {
    let posted = posted(conn, company_id, asset.id).await?;
    let mut plan = terms(asset, year_start).plan(&amounts(&posted));
    plan.retain(|p| p.month_end <= through);
    Ok(plan)
}

/// The day a month is booked on: its last day, or the end of the first month after it that is
/// open when it is closed itself. None when no month up to `through` is.
async fn booking_day(
    conn: &mut PgConnection,
    company_id: Uuid,
    month: NaiveDate,
    through: NaiveDate,
) -> AppResult<Option<NaiveDate>> {
    Ok(sqlx::query_scalar(
        "SELECT min(m.day)
           FROM (SELECT (g + interval '1 month' - interval '1 day')::date AS day
                   FROM generate_series(date_trunc('month', $2::date::timestamp),
                                        $3::date::timestamp, interval '1 month') g) m
           JOIN accounting.fiscal_periods p
             ON p.company_id = $1 AND p.status = 'open' AND m.day BETWEEN p.start_date AND p.end_date
           LEFT JOIN accounting.settings s ON s.company_id = p.company_id
          WHERE m.day <= $3 AND (s.lock_date IS NULL OR m.day > s.lock_date)",
    )
    .bind(company_id)
    .bind(month)
    .bind(through)
    .fetch_one(conn)
    .await?)
}

/// Posts an entry of an asset in the general journal; returns its id.
pub(crate) async fn post(
    conn: &mut PgConnection,
    user: &CurrentUser,
    asset: &Asset,
    source: Source,
    entry_date: NaiveDate,
    memo: String,
    lines: Vec<LineInput>,
) -> AppResult<Uuid> {
    let journal_id = journal_of_kind(&mut *conn, user.company_id, "general").await?;
    let entry = posting::post_entry(
        conn,
        user,
        NewEntry {
            journal_id,
            entry_date,
            reference: asset.number.clone(),
            memo,
            source: Some(source),
            lines,
        },
    )
    .await?;
    Ok(entry.id)
}

/// Posts at most `limit` months of one asset, in the caller's transaction. Returns what it
/// posted, and whether there is more.
async fn depreciate(
    conn: &mut PgConnection,
    user: &CurrentUser,
    asset_id: Uuid,
    through: NaiveDate,
    limit: usize,
) -> AppResult<(Vec<Decimal>, bool)> {
    let a = lock(&mut *conn, user.company_id, asset_id).await?;
    if a.status != "active" {
        return Ok((vec![], false));
    }
    let year_start = year_start_month(&mut *conn, user.company_id).await?;
    let plan = due(&mut *conn, user.company_id, &a, year_start, through).await?;
    if plan.is_empty() {
        return Ok((vec![], false));
    }
    let more = plan.len() > limit;
    let plan = plan.into_iter().take(limit).collect();
    let made = post_months(&mut *conn, user, &a, plan, through, None).await?;
    Ok((made, more))
}

/// Posts months of an asset, one entry each; returns the amounts. A disposal gives the date of its
/// own entry, for a month that has no open day up to `through`, and its id.
pub(crate) async fn post_months(
    conn: &mut PgConnection,
    user: &CurrentUser,
    a: &Asset,
    plan: Vec<PlannedDepreciation>,
    through: NaiveDate,
    disposal: Option<(NaiveDate, Uuid)>,
) -> AppResult<Vec<Decimal>> {
    let tags = analytic_ids(&mut *conn, user.company_id, a.id).await?;
    let mut made = Vec::new();
    for month in plan {
        let id = new_id();
        // Without an open day, posting refuses the last day of the month.
        let day = booking_day(&mut *conn, user.company_id, month.month_end, through)
            .await?
            .unwrap_or(disposal.map_or(month.month_end, |d| d.0));
        let label = format!("Depreciation {}", month.month_end.format("%Y-%m"));
        let line = |account_id, debit, credit| LineInput {
            account_id,
            label: label.clone(),
            debit,
            credit,
            analytics: tags.clone(),
            ..Default::default()
        };
        let entry = post(
            &mut *conn,
            user,
            a,
            Source {
                kind: DEPRECIATION_SOURCE.into(),
                id,
                purpose: String::new(),
            },
            day,
            format!("{label} {} {}", a.number, a.name),
            vec![
                line(a.expense_account_id, month.amount, Decimal::ZERO),
                line(a.depreciation_account_id, Decimal::ZERO, month.amount),
            ],
        )
        .await?;
        sqlx::query(
            "INSERT INTO accounting.asset_depreciations
                    (id, company_id, asset_id, month_end, amount, entry_id, created_by, disposal_id)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
        )
        .bind(id)
        .bind(user.company_id)
        .bind(a.id)
        .bind(month.month_end)
        .bind(month.amount)
        .bind(entry)
        .bind(user.user_id)
        .bind(disposal.map(|d| d.1))
        .execute(&mut *conn)
        .await?;
        made.push(month.amount);
    }
    Ok(made)
}

/// Posts what is due up to a day, each asset in a transaction of its own: one that cannot be
/// posted is reported and does not hold up the others.
pub async fn run(
    db: &PgPool,
    user: &CurrentUser,
    through: NaiveDate,
    limit: usize,
) -> AppResult<DepreciationRun> {
    let assets = depreciable(&mut *db.acquire().await?, user.company_id).await?;
    let mut out = DepreciationRun::default();
    for a in assets {
        let left = limit.saturating_sub(out.posted as usize);
        if left == 0 {
            // Only when something is due: the assets that are up to date need no other request.
            let mut conn = db.acquire().await?;
            let year_start = year_start_month(&mut conn, user.company_id).await?;
            if !due(&mut conn, user.company_id, &a, year_start, through)
                .await?
                .is_empty()
            {
                out.more = true;
                break;
            }
            continue;
        }
        let mut tx = db.begin().await?;
        match depreciate(&mut tx, user, a.id, through, left).await {
            Ok((made, more)) => {
                tx.commit().await?;
                out.posted += made.len() as i32;
                out.amount += made.iter().sum::<Decimal>();
                out.more |= more;
            }
            Err(AppError::Internal(e)) => return Err(AppError::Internal(e)),
            Err(e) => out.problems.push(DepreciationProblem {
                asset_id: a.id,
                number: a.number,
                message: e.to_string(),
            }),
        }
        if out.more {
            break;
        }
    }
    Ok(out)
}

/// The depreciation that is due up to a day. Books nothing.
#[utoipa::path(get, path = "/accounting/depreciation", tag = "accounting", params(DepreciationParams),
    responses((status = 200, body = DepreciationPreview), (status = 403, body = ErrorBody),
              (status = 422, body = ErrorBody)))]
pub(crate) async fn preview_depreciation(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(p): Query<DepreciationParams>,
) -> AppResult<Json<DepreciationPreview>> {
    user.require(Permission::AccountingRead)?;
    check_through(p.through)?;
    let mut conn = state.db.acquire().await?;
    let year_start = year_start_month(&mut conn, user.company_id).await?;
    let assets = depreciable(&mut conn, user.company_id).await?;
    let ids: Vec<Uuid> = assets.iter().map(|a| a.id).collect();
    // In one query: a register can hold thousands of assets.
    let rows: Vec<(Uuid, NaiveDate, Decimal)> = sqlx::query_as(
        "SELECT asset_id, month_end, amount FROM accounting.asset_depreciations
          WHERE company_id = $1 AND asset_id = ANY($2) AND undone_at IS NULL",
    )
    .bind(user.company_id)
    .bind(&ids)
    .fetch_all(&mut *conn)
    .await?;
    let mut done: std::collections::HashMap<Uuid, Vec<(NaiveDate, Decimal)>> = Default::default();
    for (id, month, amount) in rows {
        done.entry(id).or_default().push((month, amount));
    }
    let mut list = Vec::new();
    for a in assets {
        let mut plan =
            terms(&a, year_start).plan(done.get(&a.id).map(Vec::as_slice).unwrap_or_default());
        plan.retain(|m| m.month_end <= p.through);
        if let Some(last) = plan.last() {
            list.push(DueDepreciation {
                asset_id: a.id,
                number: a.number,
                name: a.name,
                months: plan.len() as i32,
                until: last.month_end,
                amount: plan.iter().map(|m| m.amount).sum(),
            });
        }
    }
    let (automatic, automatic_problem): (bool, String) = sqlx::query_as(
        "SELECT automatic_depreciation, depreciation_problem FROM accounting.settings
          WHERE company_id = $1",
    )
    .bind(user.company_id)
    .fetch_optional(&mut *conn)
    .await?
    .unwrap_or_default();
    Ok(Json(DepreciationPreview {
        through: p.through,
        amount: list.iter().map(|d| d.amount).sum(),
        due: list,
        automatic,
        automatic_problem,
    }))
}

/// Posts the depreciation that is due up to a day: one entry per asset and month.
#[utoipa::path(post, path = "/accounting/depreciation", tag = "accounting", request_body = DepreciationInput,
    responses((status = 200, body = DepreciationRun), (status = 403, body = ErrorBody),
              (status = 422, body = ErrorBody)))]
pub(crate) async fn post_depreciation(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(input): Json<DepreciationInput>,
) -> AppResult<Json<DepreciationRun>> {
    user.require(Permission::AccountingPost)?;
    check_through(input.through)?;
    Ok(Json(run(&state.db, &user, input.through, RUN_LIMIT).await?))
}

/// The user in whose name the worker posts, as the permission checks see them. `None` when they
/// left the company or were deactivated.
async fn acting_user(
    conn: &mut PgConnection,
    company_id: Uuid,
    user_id: Uuid,
) -> AppResult<Option<CurrentUser>> {
    type Row = (String, String, Vec<String>, Vec<String>, Vec<String>);
    let row: Option<Row> = sqlx::query_as(
        "SELECT u.email, u.display_name, uc.roles, c.disabled_modules, uc.disabled_modules
           FROM core.users u
           JOIN core.user_companies uc ON uc.user_id = u.id AND uc.company_id = $2 AND uc.active
           JOIN core.companies c ON c.id = uc.company_id
          WHERE u.id = $1 AND u.active",
    )
    .bind(user_id)
    .bind(company_id)
    .fetch_optional(conn)
    .await?;
    Ok(
        row.map(|(email, display_name, roles, company, own)| CurrentUser {
            user_id,
            email,
            display_name,
            company_id,
            roles,
            disabled_modules: modules::effective_disabled(&company, &own),
            machine: false,
        }),
    )
}

/// The automatic run of one company, for the months that ended before `day`. Returns how many
/// entries it posted and what went wrong.
async fn run_company(
    db: &PgPool,
    company_id: Uuid,
    user_id: Uuid,
    day: NaiveDate,
) -> AppResult<(i32, String)> {
    let user = acting_user(&mut *db.acquire().await?, company_id, user_id).await?;
    let Some(user) = user.filter(|u| u.require(Permission::AccountingPost).is_ok()) else {
        return Ok((
            0,
            "who switched automatic depreciation on may no longer post: switch it off and on again"
                .into(),
        ));
    };
    let through = day.with_day(1).and_then(|d| d.pred_opt()).unwrap_or(day);
    let done = run(db, &user, through, usize::MAX).await?;
    let mut problem: Vec<String> = done
        .problems
        .iter()
        .take(10)
        .map(|p| format!("{}: {}", p.number, p.message))
        .collect();
    if done.problems.len() > problem.len() {
        problem.push(format!("and {} more", done.problems.len() - problem.len()));
    }
    Ok((done.posted, problem.join("\n")))
}

/// Posts the depreciation of the months that have ended, for the companies that have it
/// automatic: once a day each, so a problem is tried again the next day. Called by the worker.
pub async fn run_due(db: &PgPool, day: NaiveDate) -> AppResult<i32> {
    // Claimed by the update, so that two workers do not both take a company.
    let due: Vec<(Uuid, Uuid)> = sqlx::query_as(
        "UPDATE accounting.settings s SET depreciation_checked_on = $1
           FROM core.companies c
          WHERE c.id = s.company_id AND s.automatic_depreciation
            AND s.depreciation_user_id IS NOT NULL
            AND NOT ('accounting' = ANY (c.disabled_modules))
            AND (s.depreciation_checked_on IS NULL OR s.depreciation_checked_on < $1)
        RETURNING s.company_id, s.depreciation_user_id",
    )
    .bind(day)
    .fetch_all(db)
    .await?;
    let mut posted = 0;
    for (company_id, user_id) in due {
        let problem = match run_company(db, company_id, user_id, day).await {
            Ok((n, problem)) => {
                posted += n;
                problem
            }
            Err(e) => {
                tracing::error!(%company_id, error = ?e, "automatic depreciation failed");
                "it stopped on an unexpected error; it is tried again tomorrow".into()
            }
        };
        sqlx::query(
            "UPDATE accounting.settings SET depreciation_problem = $2 WHERE company_id = $1",
        )
        .bind(company_id)
        .bind(problem)
        .execute(db)
        .await?;
    }
    Ok(posted)
}
