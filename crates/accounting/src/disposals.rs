//! The sale and disposal of fixed assets (ADR 0145). An asset is depreciated up to the day it
//! left; then one entry takes its value and depreciation out of the books against what it brought
//! in, and the difference is the profit or loss.

use axum::extract::{Path, Query, State};
use axum::Json;
use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgConnection};
use tradocraft_core::{
    audit, concurrency, new_id, today, AppError, AppResult, AppState, CurrentUser, Permission,
};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::assets::{self, Asset, AssetDetail, UndoAssetInput};
use crate::depreciation::PlannedDepreciation;
use crate::posting::{self, LineInput, Source};
use crate::statements::snapshot;

type ErrorBody = tradocraft_core::error::ErrorBody;

/// How an asset left the company.
#[derive(Debug, Clone, Serialize, FromRow, ToSchema)]
pub struct AssetDisposal {
    pub id: Uuid,
    #[schema(value_type = String, format = Date)]
    pub disposed_on: NaiveDate,
    /// What it brought in, without VAT; 0 when it was thrown away.
    #[schema(value_type = String)]
    pub proceeds: Decimal,
    /// The book value on that day.
    #[schema(value_type = String)]
    pub book_value: Decimal,
    /// The proceeds less the book value: a profit, or a loss when it is negative.
    #[schema(value_type = String)]
    pub result: Decimal,
    pub entry_id: Uuid,
    pub entry_number: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct DisposeAssetInput {
    pub version: Option<i64>,
    /// The day it was sold or thrown away, today at the latest.
    #[serde(deserialize_with = "tradocraft_core::serde_util::date")]
    #[schema(value_type = String, format = Date)]
    pub disposed_on: NaiveDate,
    /// The price without VAT, in the company currency; nothing when it was thrown away.
    #[serde(default)]
    #[schema(value_type = String, example = "500.00")]
    pub proceeds: Decimal,
    /// The account the sale was booked on, such as the revenue account of its invoice; needed with
    /// `proceeds`.
    pub proceeds_account_id: Option<Uuid>,
    /// The date of the entry when the day itself is in a closed period.
    #[serde(default, deserialize_with = "tradocraft_core::serde_util::opt_date")]
    #[schema(value_type = Option<String>, format = Date)]
    pub entry_date: Option<NaiveDate>,
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct DisposalParams {
    #[serde(deserialize_with = "tradocraft_core::serde_util::date")]
    pub disposed_on: NaiveDate,
    #[param(value_type = Option<String>)]
    pub proceeds: Option<Decimal>,
}

/// What a disposal would book.
#[derive(Debug, Serialize, ToSchema)]
pub struct DisposalPreview {
    /// The depreciation that is posted first, up to the day.
    #[schema(value_type = String)]
    pub depreciation: Decimal,
    /// The book value after that.
    #[schema(value_type = String)]
    pub book_value: Decimal,
    /// The proceeds less the book value.
    #[schema(value_type = String)]
    pub result: Decimal,
}

/// The disposal of an asset that is not undone.
pub(crate) async fn live(
    conn: &mut PgConnection,
    company_id: Uuid,
    asset_id: Uuid,
) -> AppResult<Option<AssetDisposal>> {
    Ok(sqlx::query_as(
        "SELECT d.id, d.disposed_on, d.proceeds, d.value - d.depreciated AS book_value,
                d.proceeds - d.value + d.depreciated AS result, d.entry_id, e.number AS entry_number
           FROM accounting.asset_disposals d
           JOIN accounting.journal_entries e ON e.company_id = d.company_id AND e.id = d.entry_id
          WHERE d.company_id = $1 AND d.asset_id = $2 AND d.undone_at IS NULL",
    )
    .bind(company_id)
    .bind(asset_id)
    .fetch_optional(conn)
    .await?)
}

/// The months that still have to be posted when an asset leaves on a day. Refuses what cannot be
/// disposed of on it.
async fn months(
    conn: &mut PgConnection,
    company_id: Uuid,
    a: &Asset,
    day: NaiveDate,
    proceeds: Decimal,
) -> AppResult<Vec<PlannedDepreciation>> {
    if a.status != "active" {
        return Err(AppError::Conflict(format!(
            "{} is not active: only an active asset is sold or disposed of",
            a.number
        )));
    }
    assets::check_money("proceeds", proceeds)?;
    if day > today() {
        return Err(AppError::Validation(
            "the day of the disposal cannot be in the future".into(),
        ));
    }
    if day < a.start_date {
        return Err(AppError::Validation(format!(
            "{} is in use from {}: it cannot leave before that",
            a.number, a.start_date
        )));
    }
    let posted = assets::posted(&mut *conn, company_id, a.id).await?;
    if posted.iter().any(|p| p.month_end > day) {
        return Err(AppError::Conflict(format!(
            "{} is depreciated after {day} already: undo those months first",
            a.number
        )));
    }
    if a.prior_until.is_some_and(|until| until > day) {
        return Err(AppError::Validation(format!(
            "the earlier depreciation of {} goes beyond {day}",
            a.number
        )));
    }
    let start = assets::year_start_month(&mut *conn, company_id).await?;
    Ok(assets::terms(a, start).plan_until(&assets::amounts(&posted), day))
}

/// What selling or disposing of an asset would book. Books nothing.
#[utoipa::path(get, path = "/accounting/assets/{id}/disposal", tag = "accounting",
    params(("id" = Uuid, Path), DisposalParams),
    responses((status = 200, body = DisposalPreview), (status = 403, body = ErrorBody),
              (status = 404, body = ErrorBody),
              (status = 409, body = ErrorBody, description = "Not active, or depreciated beyond the day"),
              (status = 422, body = ErrorBody)))]
pub(crate) async fn preview_asset_disposal(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Query(p): Query<DisposalParams>,
) -> AppResult<Json<DisposalPreview>> {
    user.require(Permission::AccountingRead)?;
    // The asset and its months as they are at one moment.
    let mut conn = snapshot(&state.db).await?;
    let a = assets::load(&mut conn, user.company_id, id).await?;
    let proceeds = p.proceeds.unwrap_or_default();
    let plan = months(&mut conn, user.company_id, &a, p.disposed_on, proceeds).await?;
    let depreciation: Decimal = plan.iter().map(|m| m.amount).sum();
    let book_value = a.book_value - depreciation;
    Ok(Json(DisposalPreview {
        depreciation,
        book_value,
        result: proceeds - book_value,
    }))
}

/// Sells or disposes of an active asset (audited): posts its depreciation up to the day, then takes
/// it out of the books with the profit or loss.
#[utoipa::path(post, path = "/accounting/assets/{id}/disposal", tag = "accounting",
    params(("id" = Uuid, Path)), request_body = DisposeAssetInput,
    responses((status = 200, body = AssetDetail), (status = 403, body = ErrorBody),
              (status = 404, body = ErrorBody),
              (status = 409, body = ErrorBody, description = "Not active, changed meanwhile, depreciated beyond the day, or a closed period"),
              (status = 422, body = ErrorBody)))]
pub(crate) async fn dispose_asset(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<DisposeAssetInput>,
) -> AppResult<Json<AssetDetail>> {
    user.require(Permission::AccountingPost)?;
    let company_id = user.company_id;
    let mut tx = state.db.begin().await?;
    let a = assets::lock(&mut tx, company_id, id).await?;
    concurrency::check_version(input.version, a.version, "the asset")?;
    let day = input.disposed_on;
    let entry_date = input.entry_date.unwrap_or(day);
    if entry_date < day {
        return Err(AppError::Validation(
            "the date of the entry cannot be before the day of the disposal".into(),
        ));
    }
    let plan = months(&mut tx, company_id, &a, day, input.proceeds).await?;
    if input.proceeds.is_zero() == input.proceeds_account_id.is_some() {
        return Err(AppError::Validation(
            "give both the proceeds and the account they were booked on, or neither".into(),
        ));
    }
    if input
        .proceeds_account_id
        .is_some_and(|id| id == a.asset_account_id || id == a.depreciation_account_id)
    {
        return Err(AppError::Validation(
            "the sale cannot be on an account of the asset itself: choose the account of the \
             sales invoice"
                .into(),
        ));
    }
    let disposal_id = new_id();
    let made = assets::post_months(
        &mut tx,
        &user,
        &a,
        plan,
        day,
        Some((entry_date, disposal_id)),
    )
    .await?;
    let depreciated = a.depreciated + made.iter().sum::<Decimal>();
    let result = input.proceeds - (a.value - depreciated);
    let category = assets::load_category(&mut tx, company_id, a.category_id).await?;
    let result_account = if result > Decimal::ZERO {
        category.gain_account_id
    } else {
        category.loss_account_id
    };
    let tags = assets::analytic_ids(&mut tx, company_id, id).await?;
    let mut lines = Vec::new();
    // Nothing is booked for a zero.
    let mut line = |account_id: Uuid, amount: Decimal, analytics: &[Uuid]| {
        if !amount.is_zero() {
            lines.push(LineInput {
                account_id,
                label: a.name.clone(),
                debit: amount.max(Decimal::ZERO),
                credit: (-amount).max(Decimal::ZERO),
                analytics: analytics.to_vec(),
                ..Default::default()
            });
        }
    };
    line(a.depreciation_account_id, depreciated, &tags);
    if let Some(account) = input.proceeds_account_id {
        line(account, input.proceeds, &[]);
    }
    if !result.is_zero() {
        let account = result_account.ok_or_else(|| {
            AppError::Validation(format!(
                "the category {} has no account for a {} on a disposal: fill it in first",
                category.name,
                if result > Decimal::ZERO {
                    "profit"
                } else {
                    "loss"
                }
            ))
        })?;
        line(account, -result, &tags);
    }
    line(a.asset_account_id, -a.value, &tags);
    let entry_id = assets::post(
        &mut tx,
        &user,
        &a,
        Source {
            kind: assets::ASSET_SOURCE.into(),
            id,
            purpose: format!("disposal {disposal_id}"),
        },
        entry_date,
        format!("Disposal {} {}", a.number, a.name),
        lines,
    )
    .await?;
    sqlx::query(
        "INSERT INTO accounting.asset_disposals
                (id, company_id, asset_id, disposed_on, value, depreciated, proceeds,
                 proceeds_account_id, entry_id, created_by, asset_account_id,
                 depreciation_account_id)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)",
    )
    .bind(disposal_id)
    .bind(company_id)
    .bind(id)
    .bind(day)
    .bind(a.value)
    .bind(depreciated)
    .bind(input.proceeds)
    .bind(input.proceeds_account_id)
    .bind(entry_id)
    .bind(user.user_id)
    .bind(a.asset_account_id)
    .bind(a.depreciation_account_id)
    .execute(&mut *tx)
    .await?;
    assets::set_status(&mut tx, company_id, id, "disposed").await?;
    audit::record(
        &mut tx,
        &user,
        "asset",
        id,
        "disposed",
        serde_json::json!({ "number": a.number, "disposed_on": day, "entry_id": entry_id,
                            "proceeds": input.proceeds.to_string(), "result": result.to_string() }),
    )
    .await?;
    let made = assets::detail(&mut tx, company_id, id).await?;
    tx.commit().await?;
    Ok(Json(made))
}

/// Takes the disposal of an asset back (audited), with the depreciation it posted. The asset is
/// active again.
#[utoipa::path(post, path = "/accounting/assets/{id}/undo-disposal", tag = "accounting",
    params(("id" = Uuid, Path)), request_body = UndoAssetInput,
    responses((status = 200, body = AssetDetail), (status = 403, body = ErrorBody),
              (status = 404, body = ErrorBody),
              (status = 409, body = ErrorBody, description = "Not disposed of, or a closed period")))]
pub(crate) async fn undo_asset_disposal(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<UndoAssetInput>,
) -> AppResult<Json<AssetDetail>> {
    user.require(Permission::AccountingPost)?;
    let company_id = user.company_id;
    let mut tx = state.db.begin().await?;
    let a = assets::lock(&mut tx, company_id, id).await?;
    let Some(disposal) = live(&mut tx, company_id, id).await? else {
        return Err(AppError::Conflict(format!(
            "{} is not sold or disposed of",
            a.number
        )));
    };
    let reversal =
        posting::reverse_entry(&mut tx, &user, disposal.entry_id, input.date, None).await?;
    sqlx::query(
        "UPDATE accounting.asset_disposals
            SET undone_entry_id = $3, undone_by = $4, undone_at = now()
          WHERE company_id = $1 AND id = $2",
    )
    .bind(company_id)
    .bind(disposal.id)
    .bind(reversal)
    .bind(user.user_id)
    .execute(&mut *tx)
    .await?;
    let months: Vec<(Uuid, Uuid)> = sqlx::query_as(
        "SELECT id, entry_id FROM accounting.asset_depreciations
          WHERE company_id = $1 AND disposal_id = $2 AND undone_at IS NULL ORDER BY month_end DESC",
    )
    .bind(company_id)
    .bind(disposal.id)
    .fetch_all(&mut *tx)
    .await?;
    for (month, entry) in months {
        assets::undo_month(&mut tx, &user, month, entry, input.date).await?;
    }
    assets::set_status(&mut tx, company_id, id, "active").await?;
    audit::record(
        &mut tx,
        &user,
        "asset",
        id,
        "disposal_undone",
        serde_json::json!({ "number": a.number, "disposed_on": disposal.disposed_on,
                            "reversal_id": reversal }),
    )
    .await?;
    let made = assets::detail(&mut tx, company_id, id).await?;
    tx.commit().await?;
    Ok(Json(made))
}

/// What the disposals booked in a range of days, for the cash flow statement: they are no
/// depreciation, and their profit is no cash of the operating activities.
#[derive(Debug, Default)]
pub(crate) struct Totals {
    pub proceeds: Decimal,
    pub result: Decimal,
    /// Debit less credit on the accounts of the assets.
    pub accounts: std::collections::HashMap<Uuid, Decimal>,
}

/// The disposals by the date of their entries; one that was undone counts back on the date of its
/// reversal.
pub(crate) async fn totals(
    conn: &mut PgConnection,
    company_id: Uuid,
    from: NaiveDate,
    to: NaiveDate,
) -> AppResult<Totals> {
    type Row = (Uuid, Uuid, Decimal, Decimal, Decimal);
    let rows: Vec<Row> = sqlx::query_as(
        "SELECT d.asset_account_id, d.depreciation_account_id,
                sum(m.sign * d.value), sum(m.sign * d.depreciated), sum(m.sign * d.proceeds)
           FROM accounting.asset_disposals d
           CROSS JOIN LATERAL (VALUES (d.entry_id, 1), (d.undone_entry_id, -1)) m (entry_id, sign)
           JOIN accounting.journal_entries e ON e.company_id = d.company_id AND e.id = m.entry_id
          WHERE d.company_id = $1 AND e.entry_date BETWEEN $2 AND $3
          GROUP BY d.asset_account_id, d.depreciation_account_id",
    )
    .bind(company_id)
    .bind(from)
    .bind(to)
    .fetch_all(conn)
    .await?;
    let mut out = Totals::default();
    for (asset, depreciation, value, depreciated, proceeds) in rows {
        out.proceeds += proceeds;
        out.result += proceeds - value + depreciated;
        *out.accounts.entry(asset).or_default() -= value;
        *out.accounts.entry(depreciation).or_default() += depreciated;
    }
    Ok(out)
}
