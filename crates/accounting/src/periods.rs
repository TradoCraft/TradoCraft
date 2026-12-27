//! Fiscal years, their monthly periods and the ledger settings (ADR 0123). A period is `open`,
//! `closed` (an accountant can reopen it) or `locked` (final). Nothing is posted into a period
//! that is not open, nor on or before the company's lock date. Every change is audited.

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use chrono::{DateTime, Datelike, Months, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgConnection};
use tradocraft_core::{audit, new_id, AppError, AppResult, AppState, CurrentUser, Permission};
use utoipa::ToSchema;
use uuid::Uuid;

type ErrorBody = tradocraft_core::error::ErrorBody;

#[derive(Debug, Clone, Serialize, FromRow, ToSchema)]
pub struct FiscalPeriod {
    pub id: Uuid,
    pub fiscal_year_id: Uuid,
    pub number: i32,
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
    /// open | closed | locked
    pub status: String,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct FiscalYear {
    pub id: Uuid,
    pub name: String,
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
    /// When the year was closed; empty while it is not.
    pub closed_at: Option<DateTime<Utc>>,
    /// The entry that took the result to equity. A closed year without any income or expense has
    /// none.
    pub closing_entry_id: Option<Uuid>,
    pub closing_entry_number: Option<String>,
    /// The profit (positive) or loss of a closed year.
    #[schema(value_type = Option<String>)]
    pub result: Option<Decimal>,
    pub periods: Vec<FiscalPeriod>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct FiscalYearInput {
    /// Default: the year, or both years when it spans two (2027-2028).
    pub name: Option<String>,
    #[serde(deserialize_with = "tradocraft_core::serde_util::date")]
    pub start_date: NaiveDate,
    /// Default: one year after the start, less a day.
    #[serde(default, deserialize_with = "tradocraft_core::serde_util::opt_date")]
    pub end_date: Option<NaiveDate>,
}

/// The monthly periods from `start` to `end`: each starts on the same day of the month as the
/// year, the last ends with the year.
pub fn month_periods(start: NaiveDate, end: NaiveDate) -> Vec<(NaiveDate, NaiveDate)> {
    let mut out = Vec::new();
    let mut i = 0;
    while let Some(from) = start.checked_add_months(Months::new(i)) {
        if from > end {
            break;
        }
        let to = start
            .checked_add_months(Months::new(i + 1))
            .and_then(|d| d.pred_opt())
            .map_or(end, |d| d.min(end));
        out.push((from, to));
        i += 1;
    }
    out
}

#[derive(FromRow)]
struct YearRow {
    name: String,
    start_date: NaiveDate,
    end_date: NaiveDate,
    closed_at: Option<DateTime<Utc>>,
    closing_entry_id: Option<Uuid>,
    closing_entry_number: Option<String>,
    result: Option<Decimal>,
}

pub(crate) async fn load_year(
    conn: &mut PgConnection,
    company_id: Uuid,
    id: Uuid,
) -> AppResult<FiscalYear> {
    let row: YearRow = sqlx::query_as(
        "SELECT y.name, y.start_date, y.end_date, y.closed_at, y.closing_entry_id,
                e.number AS closing_entry_number, y.result
           FROM accounting.fiscal_years y
           LEFT JOIN accounting.journal_entries e
             ON e.company_id = y.company_id AND e.id = y.closing_entry_id
          WHERE y.company_id = $1 AND y.id = $2",
    )
    .bind(company_id)
    .bind(id)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or(AppError::NotFound("fiscal year"))?;
    let periods = sqlx::query_as(
        "SELECT id, fiscal_year_id, number, start_date, end_date, status FROM accounting.fiscal_periods
          WHERE company_id = $1 AND fiscal_year_id = $2 ORDER BY number",
    )
    .bind(company_id)
    .bind(id)
    .fetch_all(conn)
    .await?;
    Ok(FiscalYear {
        id,
        name: row.name,
        start_date: row.start_date,
        end_date: row.end_date,
        closed_at: row.closed_at,
        closing_entry_id: row.closing_entry_id,
        closing_entry_number: row.closing_entry_number,
        result: row.result,
        periods,
    })
}

/// The settings row of the company, created when missing and locked until the transaction ends.
/// Taking it serialises the changes to fiscal years and the lock date.
pub(crate) async fn lock_settings(
    conn: &mut PgConnection,
    company_id: Uuid,
) -> AppResult<AccountingSettings> {
    sqlx::query(
        "INSERT INTO accounting.settings (company_id) VALUES ($1) ON CONFLICT (company_id) DO NOTHING",
    )
    .bind(company_id)
    .execute(&mut *conn)
    .await?;
    Ok(sqlx::query_as(
        "SELECT mode, lock_date, automatic_posting, automatic_depreciation,
                (SELECT c.country_code::text FROM core.companies c WHERE c.id = $1) AS country_code FROM accounting.settings WHERE company_id = $1 FOR UPDATE",
    )
    .bind(company_id)
    .fetch_one(conn)
    .await?)
}

/// Creates a fiscal year with its monthly periods, all open. Used by the route and by the setup.
pub(crate) async fn insert_year(
    conn: &mut PgConnection,
    company_id: Uuid,
    input: &FiscalYearInput,
) -> AppResult<Uuid> {
    let start = input.start_date;
    let end = match input.end_date {
        Some(e) => e,
        None => start
            .checked_add_months(Months::new(12))
            .and_then(|d| d.pred_opt())
            .ok_or_else(|| AppError::Validation("the start date is out of range".into()))?,
    };
    if end < start {
        return Err(AppError::Validation(
            "the fiscal year ends before it starts".into(),
        ));
    }
    let periods = month_periods(start, end);
    if periods.len() > 24 {
        return Err(AppError::Validation(
            "a fiscal year lasts at most 24 months".into(),
        ));
    }
    let name = match input
        .name
        .as_deref()
        .map(str::trim)
        .filter(|n| !n.is_empty())
    {
        Some(n) if n.chars().count() > 50 => {
            return Err(AppError::Validation(
                "the name has at most 50 characters".into(),
            ))
        }
        Some(n) => n.to_string(),
        None if start.year() == end.year() => start.year().to_string(),
        None => format!("{}-{}", start.year(), end.year()),
    };
    lock_settings(&mut *conn, company_id).await?;
    let overlap: Option<String> = sqlx::query_scalar(
        "SELECT name FROM accounting.fiscal_years
          WHERE company_id = $1 AND start_date <= $3 AND end_date >= $2 LIMIT 1",
    )
    .bind(company_id)
    .bind(start)
    .bind(end)
    .fetch_optional(&mut *conn)
    .await?;
    if let Some(other) = overlap {
        return Err(AppError::Conflict(format!(
            "the fiscal year overlaps {other}"
        )));
    }
    crate::year_end::refuse_before_closed(&mut *conn, company_id, start).await?;
    let id = new_id();
    sqlx::query(
        "INSERT INTO accounting.fiscal_years (id, company_id, name, start_date, end_date)
         VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(id)
    .bind(company_id)
    .bind(&name)
    .bind(start)
    .bind(end)
    .execute(&mut *conn)
    .await
    .map_err(|e| match AppError::from(e) {
        AppError::Conflict(_) => AppError::Conflict(format!("a fiscal year named {name} exists")),
        other => other,
    })?;
    for (n, (from, to)) in periods.iter().enumerate() {
        sqlx::query(
            "INSERT INTO accounting.fiscal_periods (id, company_id, fiscal_year_id, number, start_date, end_date)
             VALUES ($1, $2, $3, $4, $5, $6)",
        )
        .bind(new_id())
        .bind(company_id)
        .bind(id)
        .bind(n as i32 + 1)
        .bind(from)
        .bind(to)
        .execute(&mut *conn)
        .await?;
    }
    Ok(id)
}

/// The fiscal years with their periods, newest first.
#[utoipa::path(get, path = "/accounting/fiscal-years", tag = "accounting",
    responses((status = 200, body = Vec<FiscalYear>), (status = 403, body = ErrorBody)))]
pub(crate) async fn list_years(
    State(state): State<AppState>,
    user: CurrentUser,
) -> AppResult<Json<Vec<FiscalYear>>> {
    user.require(Permission::AccountingRead)?;
    let mut conn = state.db.acquire().await?;
    let ids: Vec<Uuid> = sqlx::query_scalar(
        "SELECT id FROM accounting.fiscal_years WHERE company_id = $1 ORDER BY start_date DESC",
    )
    .bind(user.company_id)
    .fetch_all(&mut *conn)
    .await?;
    let mut out = Vec::with_capacity(ids.len());
    for id in ids {
        out.push(load_year(&mut conn, user.company_id, id).await?);
    }
    Ok(Json(out))
}

/// Opens a fiscal year with monthly periods (audited). Years cannot overlap.
#[utoipa::path(post, path = "/accounting/fiscal-years", tag = "accounting", request_body = FiscalYearInput,
    responses((status = 201, body = FiscalYear), (status = 403, body = ErrorBody),
              (status = 409, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub(crate) async fn create_year(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(input): Json<FiscalYearInput>,
) -> AppResult<(StatusCode, Json<FiscalYear>)> {
    user.require(Permission::AccountingAdmin)?;
    let mut tx = state.db.begin().await?;
    let id = insert_year(&mut tx, user.company_id, &input).await?;
    let year = load_year(&mut tx, user.company_id, id).await?;
    audit::record(
        &mut tx,
        &user,
        "fiscal_year",
        id,
        "created",
        serde_json::json!({ "name": year.name, "start_date": year.start_date, "end_date": year.end_date }),
    )
    .await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(year)))
}

/// Moves a period from one status to another (audited).
async fn set_status(
    state: &AppState,
    user: &CurrentUser,
    id: Uuid,
    from: &[&str],
    to: &str,
    action: &str,
) -> AppResult<FiscalPeriod> {
    user.require(Permission::AccountingAdmin)?;
    let mut tx = state.db.begin().await?;
    // In the order of a posting: the settings, then the period.
    lock_settings(&mut tx, user.company_id).await?;
    let period: FiscalPeriod = sqlx::query_as(
        "SELECT id, fiscal_year_id, number, start_date, end_date, status FROM accounting.fiscal_periods
          WHERE company_id = $1 AND id = $2 FOR UPDATE",
    )
    .bind(user.company_id)
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or(AppError::NotFound("fiscal period"))?;
    if period.status == to {
        return Ok(period);
    }
    if !from.contains(&period.status.as_str()) {
        return Err(AppError::Conflict(format!(
            "a {} period cannot be {action}",
            period.status
        )));
    }
    if to == "open" {
        let year = load_year(&mut tx, user.company_id, period.fiscal_year_id).await?;
        if year.closed_at.is_some() {
            return Err(AppError::Conflict(format!(
                "the fiscal year {} is closed: reopen the year first",
                year.name
            )));
        }
    }
    let updated: FiscalPeriod = sqlx::query_as(
        "UPDATE accounting.fiscal_periods SET status = $3, updated_at = now()
          WHERE company_id = $1 AND id = $2
         RETURNING id, fiscal_year_id, number, start_date, end_date, status",
    )
    .bind(user.company_id)
    .bind(id)
    .bind(to)
    .fetch_one(&mut *tx)
    .await?;
    audit::record(
        &mut tx,
        user,
        "fiscal_period",
        id,
        action,
        serde_json::json!({ "from": period.status, "to": to, "start_date": period.start_date, "end_date": period.end_date }),
    )
    .await?;
    tx.commit().await?;
    Ok(updated)
}

/// Closes an open period: nothing more can be posted into it until it is reopened.
#[utoipa::path(post, path = "/accounting/periods/{id}/close", tag = "accounting", params(("id" = Uuid, Path)),
    responses((status = 200, body = FiscalPeriod), (status = 403, body = ErrorBody),
              (status = 404, body = ErrorBody), (status = 409, body = ErrorBody)))]
pub(crate) async fn close_period(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<FiscalPeriod>> {
    Ok(Json(
        set_status(&state, &user, id, &["open"], "closed", "closed").await?,
    ))
}

/// Reopens a closed period (audited). A locked period stays locked, and so do the periods of a
/// closed year until the year is reopened.
#[utoipa::path(post, path = "/accounting/periods/{id}/reopen", tag = "accounting", params(("id" = Uuid, Path)),
    responses((status = 200, body = FiscalPeriod), (status = 403, body = ErrorBody),
              (status = 404, body = ErrorBody), (status = 409, body = ErrorBody)))]
pub(crate) async fn reopen_period(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<FiscalPeriod>> {
    Ok(Json(
        set_status(&state, &user, id, &["closed"], "open", "reopened").await?,
    ))
}

/// Locks a closed period for good.
#[utoipa::path(post, path = "/accounting/periods/{id}/lock", tag = "accounting", params(("id" = Uuid, Path)),
    responses((status = 200, body = FiscalPeriod), (status = 403, body = ErrorBody),
              (status = 404, body = ErrorBody), (status = 409, body = ErrorBody)))]
pub(crate) async fn lock_period(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<FiscalPeriod>> {
    Ok(Json(
        set_status(&state, &user, id, &["closed"], "locked", "locked").await?,
    ))
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, ToSchema)]
pub struct AccountingSettings {
    /// export: the ledger is kept and exported to the external accounting package;
    /// book_of_record: TradoCraft is the statutory ledger.
    pub mode: String,
    /// Nothing can be posted on or before this date.
    pub lock_date: Option<NaiveDate>,
    /// Whether documents post to the ledger when they are posted, approved or moved (L2). It can
    /// only be switched on when every posting role has an account for the company.
    pub automatic_posting: bool,
    /// Whether the worker posts the depreciation of each month that has ended, in the name of
    /// who switched this on.
    pub automatic_depreciation: bool,
    /// The company's country, which decides the statutory reports it has.
    pub country_code: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct AccountingSettingsInput {
    /// export | book_of_record. Left as it is when not given.
    pub mode: Option<String>,
    /// Left as it is when not given; `null` clears it.
    #[serde(default, deserialize_with = "present_date")]
    #[schema(value_type = Option<String>, format = Date)]
    pub lock_date: Option<Option<NaiveDate>>,
    /// Left as it is when not given.
    pub automatic_posting: Option<bool>,
    /// Left as it is when not given.
    pub automatic_depreciation: Option<bool>,
}

/// A field that was sent, possibly `null` (`Some(None)`); one left out stays `None` (by
/// `serde(default)`), so an update changes only what it names.
fn present_date<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Option<Option<NaiveDate>>, D::Error> {
    tradocraft_core::serde_util::opt_date(d).map(Some)
}

#[utoipa::path(get, path = "/accounting/settings", tag = "accounting",
    responses((status = 200, body = AccountingSettings), (status = 403, body = ErrorBody)))]
pub(crate) async fn get_settings(
    State(state): State<AppState>,
    user: CurrentUser,
) -> AppResult<Json<AccountingSettings>> {
    user.require(Permission::AccountingRead)?;
    let s: Option<AccountingSettings> = sqlx::query_as(
        "SELECT mode, lock_date, automatic_posting, automatic_depreciation,
                (SELECT c.country_code::text FROM core.companies c WHERE c.id = $1) AS country_code FROM accounting.settings WHERE company_id = $1",
    )
    .bind(user.company_id)
    .fetch_optional(&state.db)
    .await?;
    if let Some(s) = s {
        return Ok(Json(s));
    }
    let country_code: String =
        sqlx::query_scalar("SELECT country_code::text FROM core.companies WHERE id = $1")
            .bind(user.company_id)
            .fetch_one(&state.db)
            .await?;
    Ok(Json(AccountingSettings {
        mode: "export".into(),
        lock_date: None,
        automatic_posting: false,
        automatic_depreciation: false,
        country_code,
    }))
}

/// Changes the ledger mode, lock date or automatic posting (audited); what is left out is kept.
#[utoipa::path(put, path = "/accounting/settings", tag = "accounting", request_body = AccountingSettingsInput,
    responses((status = 200, body = AccountingSettings), (status = 403, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub(crate) async fn put_settings(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(input): Json<AccountingSettingsInput>,
) -> AppResult<Json<AccountingSettings>> {
    user.require(Permission::AccountingAdmin)?;
    if input
        .mode
        .as_deref()
        .is_some_and(|m| !matches!(m, "export" | "book_of_record"))
    {
        return Err(AppError::Validation(
            "the mode is export or book_of_record".into(),
        ));
    }
    let mut tx = state.db.begin().await?;
    let old = lock_settings(&mut tx, user.company_id).await?;
    let mode = input.mode.unwrap_or_else(|| old.mode.clone());
    let lock_date = input.lock_date.unwrap_or(old.lock_date);
    let automatic_posting = input.automatic_posting.unwrap_or(old.automatic_posting);
    let automatic_depreciation = input
        .automatic_depreciation
        .unwrap_or(old.automatic_depreciation);
    if automatic_depreciation && !old.automatic_depreciation {
        user.require(Permission::AccountingPost)?;
    }
    if automatic_posting && !old.automatic_posting {
        let missing = crate::mappings::missing_company_roles(&mut tx, user.company_id).await?;
        if !missing.is_empty() {
            return Err(AppError::Validation(format!(
                "automatic posting needs an account for every posting role; missing: {}",
                missing.join(", ")
            )));
        }
    }
    let saved: AccountingSettings = sqlx::query_as(
        "UPDATE accounting.settings SET mode = $2, lock_date = $3, automatic_posting = $4,
                automatic_depreciation = $5,
                depreciation_user_id = CASE WHEN NOT $5 THEN NULL
                                            WHEN automatic_depreciation THEN depreciation_user_id
                                            ELSE $6 END,
                depreciation_checked_on = CASE WHEN $5 AND automatic_depreciation
                                               THEN depreciation_checked_on END,
                depreciation_problem = CASE WHEN $5 THEN depreciation_problem ELSE '' END,
                updated_at = now()
          WHERE company_id = $1
      RETURNING mode, lock_date, automatic_posting, automatic_depreciation,
                (SELECT c.country_code::text FROM core.companies c WHERE c.id = $1) AS country_code",
    )
    .bind(user.company_id)
    .bind(&mode)
    .bind(lock_date)
    .bind(automatic_posting)
    .bind(automatic_depreciation)
    .bind(user.user_id)
    .fetch_one(&mut *tx)
    .await?;
    audit::record(
        &mut tx,
        &user,
        "accounting_settings",
        user.company_id,
        "updated",
        serde_json::json!({ "old": old, "new": saved }),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(saved))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }

    #[test]
    fn a_calendar_year_has_twelve_months() {
        let p = month_periods(d(2027, 1, 1), d(2027, 12, 31));
        assert_eq!(p.len(), 12);
        assert_eq!(p[1], (d(2027, 2, 1), d(2027, 2, 28)));
        assert_eq!(p[11], (d(2027, 12, 1), d(2027, 12, 31)));
    }

    #[test]
    fn a_short_or_long_first_year_ends_with_the_year() {
        let p = month_periods(d(2027, 4, 1), d(2028, 6, 30));
        assert_eq!(p.len(), 15);
        assert_eq!(p[14], (d(2028, 6, 1), d(2028, 6, 30)));
        let p = month_periods(d(2027, 3, 15), d(2027, 5, 1));
        assert_eq!(
            p,
            vec![
                (d(2027, 3, 15), d(2027, 4, 14)),
                (d(2027, 4, 15), d(2027, 5, 1))
            ]
        );
    }
}
