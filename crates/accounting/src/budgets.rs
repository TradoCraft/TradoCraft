//! Budgets (ADR 0146): what a company plans per fiscal year on its income and expense accounts, per
//! period and optionally per analytic value. A year can have several, for example a first one and a
//! revision. An approved budget does not change until it goes back to draft.

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::Json;
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgConnection};
use tradocraft_core::concurrency::check_version;
use tradocraft_core::{audit, new_id, AppError, AppResult, AppState, CurrentUser, Permission};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::periods::FiscalPeriod;
use crate::statements::snapshot;

type ErrorBody = tradocraft_core::error::ErrorBody;

#[derive(Debug, Clone, Serialize, FromRow, ToSchema)]
pub struct Budget {
    pub id: Uuid,
    pub fiscal_year_id: Uuid,
    pub fiscal_year_name: String,
    pub name: String,
    pub notes: String,
    /// draft | approved
    pub status: String,
    pub approved_at: Option<DateTime<Utc>>,
    /// The planned revenue of the whole year.
    #[schema(value_type = String)]
    pub income: Decimal,
    /// The planned costs of the whole year.
    #[schema(value_type = String)]
    pub expense: Decimal,
    pub version: i64,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct BudgetAnalytic {
    pub dimension_id: Uuid,
    pub dimension_name: String,
    pub analytic_account_id: Uuid,
    pub code: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, FromRow, ToSchema)]
pub struct BudgetLine {
    pub id: Uuid,
    pub account_id: Uuid,
    pub account_code: String,
    pub account_name: String,
    /// income | expense
    pub account_kind: String,
    /// At most one per dimension.
    #[sqlx(json)]
    pub analytics: Vec<BudgetAnalytic>,
    pub notes: String,
    /// One per period of the year, in order: positive for a revenue on an income account and for
    /// a cost on an expense account.
    #[schema(value_type = Vec<String>)]
    pub amounts: Vec<Decimal>,
    #[schema(value_type = String)]
    pub total: Decimal,
    pub version: i64,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct BudgetDetail {
    pub budget: Budget,
    pub periods: Vec<FiscalPeriod>,
    /// Income before expenses, by account code.
    pub lines: Vec<BudgetLine>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct NewBudgetInput {
    pub fiscal_year_id: Uuid,
    pub name: String,
    #[serde(default)]
    pub notes: String,
    /// Starts with the lines of this budget, also one of another year.
    pub copy_from_id: Option<Uuid>,
    /// Raises (or lowers, negative) the copied amounts by this percentage.
    #[schema(value_type = Option<String>)]
    pub percentage: Option<Decimal>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct BudgetInput {
    pub name: String,
    #[serde(default)]
    pub notes: String,
    /// The version that was read.
    pub version: Option<i64>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct BudgetStatusInput {
    /// The version that was read; a change of the lines moves it on as well.
    pub version: Option<i64>,
}

/// Give either `year_amount` or `amounts`.
#[derive(Debug, Deserialize, ToSchema)]
pub struct BudgetLineInput {
    /// An income or expense account.
    pub account_id: Uuid,
    /// Analytic accounts, at most one per dimension.
    #[serde(default)]
    pub analytics: Vec<Uuid>,
    #[serde(default)]
    pub notes: String,
    /// Spread evenly over the periods of the year.
    #[schema(value_type = Option<String>)]
    pub year_amount: Option<Decimal>,
    /// One per period of the year, in order.
    #[schema(value_type = Option<Vec<String>>)]
    pub amounts: Option<Vec<Decimal>>,
    /// The version that was read, for `PUT`.
    pub version: Option<i64>,
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct BudgetParams {
    pub fiscal_year_id: Option<Uuid>,
}

/// Parts of a year amount that differ at most a cent and add up to it.
pub(crate) fn spread(amount: Decimal, parts: usize) -> Vec<Decimal> {
    let until = |i: usize| (amount * Decimal::from(i) / Decimal::from(parts)).round_dp(2);
    (1..=parts).map(|i| until(i) - until(i - 1)).collect()
}

/// Refuses an amount that is not in cents or is too large.
pub(crate) fn check_amount(amount: Decimal) -> Result<(), &'static str> {
    if amount.normalize().scale() > 2 {
        Err("an amount has at most 2 decimals")
    } else if amount.abs() >= Decimal::from(1_000_000_000_000_i64) {
        Err("an amount is less than 1000000000000")
    } else {
        Ok(())
    }
}

/// The order of the ids that makes a combination of analytic accounts one key.
pub(crate) fn analytic_key(ids: &[Uuid]) -> String {
    let mut ids: Vec<String> = ids.iter().map(Uuid::to_string).collect();
    ids.sort();
    ids.join(",")
}

const SELECT_BUDGET: &str =
    "SELECT b.id, b.fiscal_year_id, y.name AS fiscal_year_name, b.name, b.notes,
        b.status, b.approved_at, COALESCE(t.income, 0) AS income, COALESCE(t.expense, 0) AS expense,
        b.version, b.updated_at
   FROM accounting.budgets b
   JOIN accounting.fiscal_years y ON y.company_id = b.company_id AND y.id = b.fiscal_year_id
   LEFT JOIN LATERAL (
        SELECT sum(m.amount) FILTER (WHERE a.kind = 'income') AS income,
               sum(m.amount) FILTER (WHERE a.kind = 'expense') AS expense
          FROM accounting.budget_lines l
          JOIN accounting.budget_amounts m ON m.company_id = l.company_id AND m.line_id = l.id
          JOIN accounting.accounts a ON a.company_id = l.company_id AND a.id = l.account_id
         WHERE l.company_id = b.company_id AND l.budget_id = b.id) t ON true
  WHERE b.company_id = $1";

async fn load(conn: &mut PgConnection, company_id: Uuid, id: Uuid) -> AppResult<Budget> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{SELECT_BUDGET} AND b.id = $2"
    )))
    .bind(company_id)
    .bind(id)
    .fetch_optional(conn)
    .await?
    .ok_or(AppError::NotFound("budget"))
}

/// Locks the budget until the transaction ends, so that its status holds, and reads it.
async fn lock(conn: &mut PgConnection, company_id: Uuid, id: Uuid) -> AppResult<Budget> {
    sqlx::query("SELECT 1 FROM accounting.budgets WHERE company_id = $1 AND id = $2 FOR UPDATE")
        .bind(company_id)
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    load(conn, company_id, id).await
}

async fn lock_draft(conn: &mut PgConnection, company_id: Uuid, id: Uuid) -> AppResult<Budget> {
    let budget = lock(conn, company_id, id).await?;
    if budget.status != "draft" {
        return Err(AppError::Conflict(format!(
            "budget {} is approved: take it back to draft first, or copy it",
            budget.name
        )));
    }
    Ok(budget)
}

pub(crate) async fn periods_of(
    conn: &mut PgConnection,
    company_id: Uuid,
    fiscal_year_id: Uuid,
) -> AppResult<Vec<FiscalPeriod>> {
    Ok(sqlx::query_as(
        "SELECT id, fiscal_year_id, number, start_date, end_date, status
           FROM accounting.fiscal_periods WHERE company_id = $1 AND fiscal_year_id = $2
          ORDER BY number",
    )
    .bind(company_id)
    .bind(fiscal_year_id)
    .fetch_all(conn)
    .await?)
}

/// The lines of a budget, or only `line`.
pub(crate) async fn lines_of(
    conn: &mut PgConnection,
    company_id: Uuid,
    budget_id: Uuid,
    line: Option<Uuid>,
) -> AppResult<Vec<BudgetLine>> {
    Ok(sqlx::query_as(
        "SELECT l.id, l.account_id, a.code AS account_code, a.name AS account_name,
                a.kind AS account_kind, l.notes, l.version, x.analytics, m.amounts, m.total
           FROM accounting.budget_lines l
           JOIN accounting.budgets b ON b.company_id = l.company_id AND b.id = l.budget_id
           JOIN accounting.accounts a ON a.company_id = l.company_id AND a.id = l.account_id
          CROSS JOIN LATERAL (
                SELECT COALESCE(jsonb_agg(jsonb_build_object(
                           'dimension_id', d.id, 'dimension_name', d.name,
                           'analytic_account_id', v.id, 'code', v.code, 'name', v.name)
                       ORDER BY d.code), '[]') AS analytics,
                       string_agg(v.code, ' ' ORDER BY d.code) AS codes
                  FROM accounting.budget_line_analytics la
                  JOIN accounting.analytic_accounts v ON v.company_id = la.company_id AND v.id = la.analytic_account_id
                  JOIN accounting.analytic_dimensions d ON d.company_id = la.company_id AND d.id = la.dimension_id
                 WHERE la.company_id = l.company_id AND la.line_id = l.id) x
          CROSS JOIN LATERAL (
                SELECT array_agg(COALESCE(m.amount, 0) ORDER BY p.number) AS amounts,
                       COALESCE(sum(m.amount), 0) AS total
                  FROM accounting.fiscal_periods p
                  LEFT JOIN accounting.budget_amounts m
                    ON m.company_id = p.company_id AND m.period_id = p.id AND m.line_id = l.id
                 WHERE p.company_id = l.company_id AND p.fiscal_year_id = b.fiscal_year_id) m
          WHERE l.company_id = $1 AND l.budget_id = $2 AND ($3::uuid IS NULL OR l.id = $3)
          ORDER BY a.kind DESC, a.code, x.codes NULLS FIRST",
    )
    .bind(company_id)
    .bind(budget_id)
    .bind(line)
    .fetch_all(conn)
    .await?)
}

async fn load_line(
    conn: &mut PgConnection,
    company_id: Uuid,
    budget_id: Uuid,
    id: Uuid,
) -> AppResult<BudgetLine> {
    lines_of(conn, company_id, budget_id, Some(id))
        .await?
        .pop()
        .ok_or(AppError::NotFound("budget line"))
}

/// What a line is about: the account and the analytic accounts, in their dimensions.
pub(crate) struct LineKey {
    pub account_id: Uuid,
    /// (dimension, analytic account)
    pub analytics: Vec<(Uuid, Uuid)>,
}

impl LineKey {
    fn analytic_key(&self) -> String {
        let ids: Vec<Uuid> = self.analytics.iter().map(|a| a.1).collect();
        analytic_key(&ids)
    }
}

/// Checks the account and the analytic accounts of a line. Those of `old` may be inactive.
async fn check_key(
    conn: &mut PgConnection,
    company_id: Uuid,
    input: &BudgetLineInput,
    old: Option<&BudgetLine>,
) -> AppResult<LineKey> {
    let bad = |m: String| Err(AppError::Validation(m));
    // The row lock keeps the kind and the active flag as they are until the commit.
    let account: Option<(String, String, bool)> = sqlx::query_as(
        "SELECT code, kind, active FROM accounting.accounts
          WHERE company_id = $1 AND id = $2 FOR SHARE",
    )
    .bind(company_id)
    .bind(input.account_id)
    .fetch_optional(&mut *conn)
    .await?;
    let Some((code, kind, active)) = account else {
        return bad("unknown account".into());
    };
    if kind != "income" && kind != "expense" {
        return bad(format!(
            "account {code} is no income or expense account: a budget is for those"
        ));
    }
    if !active && old.is_none_or(|o| o.account_id != input.account_id) {
        return bad(format!("account {code} is not active"));
    }
    let found: Vec<(Uuid, Uuid, String, bool)> = sqlx::query_as(
        "SELECT v.id, v.dimension_id, v.code, v.active AND d.active
           FROM accounting.analytic_accounts v
           JOIN accounting.analytic_dimensions d ON d.company_id = v.company_id AND d.id = v.dimension_id
          WHERE v.company_id = $1 AND v.id = ANY($2)",
    )
    .bind(company_id)
    .bind(&input.analytics)
    .fetch_all(conn)
    .await?;
    let mut analytics: Vec<(Uuid, Uuid)> = Vec::new();
    for id in &input.analytics {
        let Some((_, dimension, code, active)) = found.iter().find(|f| f.0 == *id) else {
            return bad("unknown analytic account".into());
        };
        let kept = old.is_some_and(|o| o.analytics.iter().any(|a| a.analytic_account_id == *id));
        if !active && !kept {
            return bad(format!("analytic account {code} is not active"));
        }
        if analytics.iter().any(|a| a.0 == *dimension) {
            return bad("at most one analytic account per dimension".into());
        }
        analytics.push((*dimension, *id));
    }
    Ok(LineKey {
        account_id: input.account_id,
        analytics,
    })
}

/// The amounts of an input, one per period.
fn amounts_of(input: &BudgetLineInput, periods: usize) -> AppResult<Vec<Decimal>> {
    let amounts = match (input.year_amount, &input.amounts) {
        (Some(year), None) => {
            check_amount(year).map_err(|m| AppError::Validation(m.into()))?;
            spread(year, periods)
        }
        (None, Some(amounts)) if amounts.len() == periods => amounts.clone(),
        (None, Some(_)) => {
            return Err(AppError::Validation(format!(
                "give {periods} amounts: one per period of the fiscal year"
            )))
        }
        _ => {
            return Err(AppError::Validation(
                "give either the amount of the year or the amounts per period".into(),
            ))
        }
    };
    for a in &amounts {
        check_amount(*a).map_err(|m| AppError::Validation(m.into()))?;
    }
    Ok(amounts)
}

/// Moves the version of a budget on (its trigger does) after a change of its lines, so that an
/// approval of what was read before is refused. Once per transaction is enough.
pub(crate) async fn lines_changed(
    conn: &mut PgConnection,
    company_id: Uuid,
    budget_id: Uuid,
) -> AppResult<()> {
    sqlx::query(
        "UPDATE accounting.budgets SET updated_at = now()
          WHERE company_id = $1 AND id = $2 AND updated_at <> now()",
    )
    .bind(company_id)
    .bind(budget_id)
    .execute(conn)
    .await?;
    Ok(())
}

/// Writes the amounts of a line, one per period; a zero is not kept.
pub(crate) async fn save_amounts(
    conn: &mut PgConnection,
    company_id: Uuid,
    line_id: Uuid,
    periods: &[FiscalPeriod],
    amounts: &[Decimal],
) -> AppResult<()> {
    sqlx::query("DELETE FROM accounting.budget_amounts WHERE company_id = $1 AND line_id = $2")
        .bind(company_id)
        .bind(line_id)
        .execute(&mut *conn)
        .await?;
    let ids: Vec<Uuid> = periods.iter().map(|p| p.id).collect();
    sqlx::query(
        "INSERT INTO accounting.budget_amounts (company_id, line_id, period_id, amount)
         SELECT $1, $2, x.period_id, x.amount
           FROM unnest($3::uuid[], $4::numeric[]) AS x (period_id, amount) WHERE x.amount <> 0",
    )
    .bind(company_id)
    .bind(line_id)
    .bind(&ids)
    .bind(amounts)
    .execute(conn)
    .await?;
    Ok(())
}

/// Writes the analytic accounts of a line.
async fn save_analytics(
    conn: &mut PgConnection,
    company_id: Uuid,
    line_id: Uuid,
    key: &LineKey,
) -> AppResult<()> {
    sqlx::query(
        "DELETE FROM accounting.budget_line_analytics WHERE company_id = $1 AND line_id = $2",
    )
    .bind(company_id)
    .bind(line_id)
    .execute(&mut *conn)
    .await?;
    let (dimensions, values): (Vec<Uuid>, Vec<Uuid>) = key.analytics.iter().copied().unzip();
    sqlx::query(
        "INSERT INTO accounting.budget_line_analytics
                (company_id, line_id, dimension_id, analytic_account_id)
         SELECT $1, $2, x.dimension_id, x.id
           FROM unnest($3::uuid[], $4::uuid[]) AS x (dimension_id, id)",
    )
    .bind(company_id)
    .bind(line_id)
    .bind(&dimensions)
    .bind(&values)
    .execute(conn)
    .await?;
    Ok(())
}

fn double_line(e: sqlx::Error) -> AppError {
    match AppError::from(e) {
        AppError::Conflict(_) => AppError::Conflict(
            "the budget already has a line for this account and these analytic accounts".into(),
        ),
        other => other,
    }
}

pub(crate) async fn insert_line(
    conn: &mut PgConnection,
    company_id: Uuid,
    budget_id: Uuid,
    id: Uuid,
    key: &LineKey,
    notes: &str,
) -> AppResult<()> {
    sqlx::query(
        "INSERT INTO accounting.budget_lines (id, company_id, budget_id, account_id, analytic_key, notes)
         VALUES ($1, $2, $3, $4, $5, $6)",
    )
    .bind(id)
    .bind(company_id)
    .bind(budget_id)
    .bind(key.account_id)
    .bind(key.analytic_key())
    .bind(notes)
    .execute(&mut *conn)
    .await
    .map_err(double_line)?;
    save_analytics(conn, company_id, id, key).await
}

fn check_texts(name: &str, notes: &str) -> AppResult<()> {
    if name.trim().is_empty() || name.trim().chars().count() > 100 {
        return Err(AppError::Validation(
            "the name has 1 to 100 characters".into(),
        ));
    }
    check_notes(notes)
}

fn check_notes(notes: &str) -> AppResult<()> {
    if notes.chars().count() > 2000 {
        return Err(AppError::Validation(
            "the notes have at most 2000 characters".into(),
        ));
    }
    Ok(())
}

fn double_name(name: &str) -> impl Fn(sqlx::Error) -> AppError + '_ {
    move |e| match AppError::from(e) {
        AppError::Conflict(_) => AppError::Conflict(format!(
            "the fiscal year already has a budget {}",
            name.trim()
        )),
        other => other,
    }
}

/// The budgets, of the latest fiscal year first.
#[utoipa::path(get, path = "/accounting/budgets", tag = "accounting", params(BudgetParams),
    responses((status = 200, body = Vec<Budget>), (status = 403, body = ErrorBody)))]
pub(crate) async fn list_budgets(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(p): Query<BudgetParams>,
) -> AppResult<Json<Vec<Budget>>> {
    user.require(Permission::AccountingRead)?;
    Ok(Json(
        sqlx::query_as(sqlx::AssertSqlSafe(format!(
            "{SELECT_BUDGET} AND ($2::uuid IS NULL OR b.fiscal_year_id = $2)
              ORDER BY y.start_date DESC, b.name"
        )))
        .bind(user.company_id)
        .bind(p.fiscal_year_id)
        .fetch_all(&state.db)
        .await?,
    ))
}

async fn detail(conn: &mut PgConnection, company_id: Uuid, id: Uuid) -> AppResult<BudgetDetail> {
    let budget = load(&mut *conn, company_id, id).await?;
    Ok(BudgetDetail {
        periods: periods_of(&mut *conn, company_id, budget.fiscal_year_id).await?,
        lines: lines_of(conn, company_id, id, None).await?,
        budget,
    })
}

/// A budget with its lines.
#[utoipa::path(get, path = "/accounting/budgets/{id}", tag = "accounting", params(("id" = Uuid, Path)),
    responses((status = 200, body = BudgetDetail), (status = 403, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub(crate) async fn get_budget(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<BudgetDetail>> {
    user.require(Permission::AccountingRead)?;
    let mut tx = snapshot(&state.db).await?;
    Ok(Json(detail(&mut tx, user.company_id, id).await?))
}

/// The amounts of a copied line: the same period numbers, or spread again when the year has
/// another number of periods.
fn copied(amounts: &[Decimal], percentage: Decimal, periods: usize) -> Vec<Decimal> {
    let raised = |a: Decimal| (a + a * percentage / Decimal::ONE_HUNDRED).round_dp(2);
    if amounts.len() == periods {
        amounts.iter().map(|a| raised(*a)).collect()
    } else {
        spread(raised(amounts.iter().sum()), periods)
    }
}

/// Adds a budget as a draft, empty or with the lines of another one (audited).
#[utoipa::path(post, path = "/accounting/budgets", tag = "accounting", request_body = NewBudgetInput,
    responses((status = 201, body = BudgetDetail), (status = 403, body = ErrorBody), (status = 404, body = ErrorBody),
              (status = 409, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub(crate) async fn create_budget(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(input): Json<NewBudgetInput>,
) -> AppResult<(StatusCode, Json<BudgetDetail>)> {
    user.require(Permission::AccountingWrite)?;
    check_texts(&input.name, &input.notes)?;
    let percentage = input.percentage.unwrap_or_default();
    if percentage < -Decimal::ONE_HUNDRED || percentage > Decimal::ONE_THOUSAND {
        return Err(AppError::Validation(
            "the percentage is from -100 to 1000".into(),
        ));
    }
    if input.copy_from_id.is_none() && !percentage.is_zero() {
        return Err(AppError::Validation(
            "a percentage is for the amounts of a budget that is copied".into(),
        ));
    }
    let mut tx = state.db.begin().await?;
    let periods = periods_of(&mut tx, user.company_id, input.fiscal_year_id).await?;
    if periods.is_empty() {
        return Err(AppError::NotFound("fiscal year"));
    }
    let id = new_id();
    sqlx::query(
        "INSERT INTO accounting.budgets (id, company_id, fiscal_year_id, name, notes, created_by)
         VALUES ($1, $2, $3, $4, $5, $6)",
    )
    .bind(id)
    .bind(user.company_id)
    .bind(input.fiscal_year_id)
    .bind(input.name.trim())
    .bind(input.notes.trim())
    .bind(user.user_id)
    .execute(&mut *tx)
    .await
    .map_err(double_name(&input.name))?;
    if let Some(from) = input.copy_from_id {
        // Locked, so that all its lines are of one moment.
        lock(&mut tx, user.company_id, from).await?;
        for line in lines_of(&mut tx, user.company_id, from, None).await? {
            let amounts = copied(&line.amounts, percentage, periods.len());
            for a in &amounts {
                check_amount(*a).map_err(|m| AppError::Validation(m.into()))?;
            }
            let key = LineKey {
                account_id: line.account_id,
                analytics: line
                    .analytics
                    .iter()
                    .map(|a| (a.dimension_id, a.analytic_account_id))
                    .collect(),
            };
            let line_id = new_id();
            insert_line(&mut tx, user.company_id, id, line_id, &key, &line.notes).await?;
            save_amounts(&mut tx, user.company_id, line_id, &periods, &amounts).await?;
        }
    }
    let made = detail(&mut tx, user.company_id, id).await?;
    audit::record(
        &mut tx,
        &user,
        "budget",
        id,
        "created",
        serde_json::json!({ "budget": made.budget, "copy_from_id": input.copy_from_id,
                            "percentage": input.percentage }),
    )
    .await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(made)))
}

/// Changes the name and notes of a draft budget (audited).
#[utoipa::path(put, path = "/accounting/budgets/{id}", tag = "accounting", params(("id" = Uuid, Path)),
    request_body = BudgetInput,
    responses((status = 200, body = Budget), (status = 403, body = ErrorBody), (status = 404, body = ErrorBody),
              (status = 409, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub(crate) async fn update_budget(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<BudgetInput>,
) -> AppResult<Json<Budget>> {
    user.require(Permission::AccountingWrite)?;
    check_texts(&input.name, &input.notes)?;
    let mut tx = state.db.begin().await?;
    let old = lock_draft(&mut tx, user.company_id, id).await?;
    check_version(input.version, old.version, "the budget")?;
    sqlx::query(
        "UPDATE accounting.budgets SET name = $3, notes = $4, updated_at = now()
          WHERE company_id = $1 AND id = $2",
    )
    .bind(user.company_id)
    .bind(id)
    .bind(input.name.trim())
    .bind(input.notes.trim())
    .execute(&mut *tx)
    .await
    .map_err(double_name(&input.name))?;
    let new = load(&mut tx, user.company_id, id).await?;
    audit::record(
        &mut tx,
        &user,
        "budget",
        id,
        "updated",
        serde_json::json!({ "old": old, "new": new }),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(new))
}

/// Deletes a draft budget with its lines (audited).
#[utoipa::path(delete, path = "/accounting/budgets/{id}", tag = "accounting", params(("id" = Uuid, Path)),
    responses((status = 204), (status = 403, body = ErrorBody), (status = 404, body = ErrorBody),
              (status = 409, body = ErrorBody, description = "Approved")))]
pub(crate) async fn delete_budget(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> AppResult<StatusCode> {
    user.require(Permission::AccountingWrite)?;
    let mut tx = state.db.begin().await?;
    let old = lock_draft(&mut tx, user.company_id, id).await?;
    let lines = lines_of(&mut tx, user.company_id, id, None).await?;
    sqlx::query("DELETE FROM accounting.budgets WHERE company_id = $1 AND id = $2")
        .bind(user.company_id)
        .bind(id)
        .execute(&mut *tx)
        .await?;
    audit::record(
        &mut tx,
        &user,
        "budget",
        id,
        "deleted",
        serde_json::json!({ "budget": old, "lines": lines }),
    )
    .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn set_status(
    state: &AppState,
    user: &CurrentUser,
    id: Uuid,
    input: &BudgetStatusInput,
    approve: bool,
) -> AppResult<Json<Budget>> {
    user.require(Permission::AccountingAdmin)?;
    let mut tx = state.db.begin().await?;
    let old = lock(&mut tx, user.company_id, id).await?;
    check_version(input.version, old.version, "the budget")?;
    if (old.status == "approved") == approve {
        return Err(AppError::Conflict(format!(
            "budget {} is already {}",
            old.name,
            if approve { "approved" } else { "a draft" }
        )));
    }
    sqlx::query(
        "UPDATE accounting.budgets
            SET status = CASE WHEN $3 THEN 'approved' ELSE 'draft' END,
                approved_by = CASE WHEN $3 THEN $4::uuid END,
                approved_at = CASE WHEN $3 THEN now() END, updated_at = now()
          WHERE company_id = $1 AND id = $2",
    )
    .bind(user.company_id)
    .bind(id)
    .bind(approve)
    .bind(user.user_id)
    .execute(&mut *tx)
    .await?;
    let new = load(&mut tx, user.company_id, id).await?;
    audit::record(
        &mut tx,
        user,
        "budget",
        id,
        if approve { "approved" } else { "reopened" },
        serde_json::to_value(&new).unwrap_or_default(),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(new))
}

/// Approves a budget: it no longer changes, and the reports of its year use the one approved
/// last (audited).
#[utoipa::path(post, path = "/accounting/budgets/{id}/approve", tag = "accounting", params(("id" = Uuid, Path)),
    request_body = BudgetStatusInput,
    responses((status = 200, body = Budget), (status = 403, body = ErrorBody), (status = 404, body = ErrorBody),
              (status = 409, body = ErrorBody)))]
pub(crate) async fn approve_budget(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<BudgetStatusInput>,
) -> AppResult<Json<Budget>> {
    set_status(&state, &user, id, &input, true).await
}

/// Takes an approved budget back to draft (audited).
#[utoipa::path(post, path = "/accounting/budgets/{id}/draft", tag = "accounting", params(("id" = Uuid, Path)),
    request_body = BudgetStatusInput,
    responses((status = 200, body = Budget), (status = 403, body = ErrorBody), (status = 404, body = ErrorBody),
              (status = 409, body = ErrorBody)))]
pub(crate) async fn budget_to_draft(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<BudgetStatusInput>,
) -> AppResult<Json<Budget>> {
    set_status(&state, &user, id, &input, false).await
}

/// Adds a line to a draft budget (audited).
#[utoipa::path(post, path = "/accounting/budgets/{id}/lines", tag = "accounting", params(("id" = Uuid, Path)),
    request_body = BudgetLineInput,
    responses((status = 201, body = BudgetLine), (status = 403, body = ErrorBody), (status = 404, body = ErrorBody),
              (status = 409, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub(crate) async fn create_budget_line(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<BudgetLineInput>,
) -> AppResult<(StatusCode, Json<BudgetLine>)> {
    user.require(Permission::AccountingWrite)?;
    check_notes(&input.notes)?;
    let mut tx = state.db.begin().await?;
    let budget = lock_draft(&mut tx, user.company_id, id).await?;
    let periods = periods_of(&mut tx, user.company_id, budget.fiscal_year_id).await?;
    let amounts = amounts_of(&input, periods.len())?;
    let key = check_key(&mut tx, user.company_id, &input, None).await?;
    let line_id = new_id();
    insert_line(
        &mut tx,
        user.company_id,
        id,
        line_id,
        &key,
        input.notes.trim(),
    )
    .await?;
    save_amounts(&mut tx, user.company_id, line_id, &periods, &amounts).await?;
    let line = load_line(&mut tx, user.company_id, id, line_id).await?;
    lines_changed(&mut tx, user.company_id, id).await?;
    audit::record(
        &mut tx,
        &user,
        "budget",
        id,
        "line_added",
        serde_json::to_value(&line).unwrap_or_default(),
    )
    .await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(line)))
}

/// Changes a line of a draft budget (audited).
#[utoipa::path(put, path = "/accounting/budgets/{id}/lines/{line_id}", tag = "accounting",
    params(("id" = Uuid, Path), ("line_id" = Uuid, Path)), request_body = BudgetLineInput,
    responses((status = 200, body = BudgetLine), (status = 403, body = ErrorBody), (status = 404, body = ErrorBody),
              (status = 409, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub(crate) async fn update_budget_line(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, line_id)): Path<(Uuid, Uuid)>,
    Json(input): Json<BudgetLineInput>,
) -> AppResult<Json<BudgetLine>> {
    user.require(Permission::AccountingWrite)?;
    check_notes(&input.notes)?;
    let mut tx = state.db.begin().await?;
    let budget = lock_draft(&mut tx, user.company_id, id).await?;
    let old = load_line(&mut tx, user.company_id, id, line_id).await?;
    check_version(input.version, old.version, "the budget line")?;
    let periods = periods_of(&mut tx, user.company_id, budget.fiscal_year_id).await?;
    let amounts = amounts_of(&input, periods.len())?;
    let key = check_key(&mut tx, user.company_id, &input, Some(&old)).await?;
    sqlx::query(
        "UPDATE accounting.budget_lines
            SET account_id = $3, analytic_key = $4, notes = $5, updated_at = now()
          WHERE company_id = $1 AND id = $2",
    )
    .bind(user.company_id)
    .bind(line_id)
    .bind(key.account_id)
    .bind(key.analytic_key())
    .bind(input.notes.trim())
    .execute(&mut *tx)
    .await
    .map_err(double_line)?;
    save_analytics(&mut tx, user.company_id, line_id, &key).await?;
    save_amounts(&mut tx, user.company_id, line_id, &periods, &amounts).await?;
    let new = load_line(&mut tx, user.company_id, id, line_id).await?;
    lines_changed(&mut tx, user.company_id, id).await?;
    audit::record(
        &mut tx,
        &user,
        "budget",
        id,
        "line_changed",
        serde_json::json!({ "old": old, "new": new }),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(new))
}

/// Deletes a line of a draft budget (audited).
#[utoipa::path(delete, path = "/accounting/budgets/{id}/lines/{line_id}", tag = "accounting",
    params(("id" = Uuid, Path), ("line_id" = Uuid, Path)),
    responses((status = 204), (status = 403, body = ErrorBody), (status = 404, body = ErrorBody),
              (status = 409, body = ErrorBody)))]
pub(crate) async fn delete_budget_line(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, line_id)): Path<(Uuid, Uuid)>,
) -> AppResult<StatusCode> {
    user.require(Permission::AccountingWrite)?;
    let mut tx = state.db.begin().await?;
    lock_draft(&mut tx, user.company_id, id).await?;
    let old = load_line(&mut tx, user.company_id, id, line_id).await?;
    sqlx::query("DELETE FROM accounting.budget_lines WHERE company_id = $1 AND id = $2")
        .bind(user.company_id)
        .bind(line_id)
        .execute(&mut *tx)
        .await?;
    lines_changed(&mut tx, user.company_id, id).await?;
    audit::record(
        &mut tx,
        &user,
        "budget",
        id,
        "line_deleted",
        serde_json::to_value(&old).unwrap_or_default(),
    )
    .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
mod tests {
    use rust_decimal_macros::dec;

    use super::*;

    #[test]
    fn a_year_amount_is_spread_to_the_cent() {
        assert_eq!(spread(dec!(1200), 12), vec![dec!(100); 12]);
        for (amount, parts) in [(dec!(100), 12), (dec!(-1000), 7), (dec!(0.05), 12)] {
            let s = spread(amount, parts);
            assert_eq!(s.len(), parts);
            assert_eq!(s.iter().sum::<Decimal>(), amount);
            let (min, max) = (s.iter().min().unwrap(), s.iter().max().unwrap());
            assert!(max - min <= dec!(0.01), "{s:?}");
        }
    }

    #[test]
    fn a_copy_keeps_the_periods_or_spreads_again() {
        let year = [dec!(100), dec!(200), dec!(0)];
        assert_eq!(copied(&year, dec!(3), 3), [dec!(103), dec!(206), dec!(0)]);
        assert_eq!(copied(&year, dec!(-100), 3), [dec!(0); 3]);
        assert_eq!(copied(&year, dec!(0), 2), [dec!(150), dec!(150)]);
    }

    #[test]
    fn the_order_of_the_analytic_accounts_does_not_matter() {
        let (a, b) = (Uuid::from_u128(1), Uuid::from_u128(2));
        assert_eq!(analytic_key(&[a, b]), analytic_key(&[b, a]));
        assert_eq!(analytic_key(&[]), "");
    }
}
