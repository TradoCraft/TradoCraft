//! Closing a fiscal year (ADR 0149): one entry in a closing journal, on the last day of the year,
//! takes the balance of every income and expense account to the equity account of the role
//! `retained_earnings`, and the periods of the year are closed. The balances of the other accounts
//! run on into the next year by themselves, so there is no opening entry.
//!
//! Years close in order and reopen in the opposite order. A year can be reopened, which reverses
//! its closing entry, until it is locked.

use axum::extract::{Path, State};
use axum::Json;
use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::PgConnection;
use tradocraft_core::{
    audit, exchange_rates, today, AppError, AppResult, AppState, CurrentUser, Permission,
};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::periods::{self, FiscalYear};
use crate::posting::{self, LineInput, NewEntry, Source};
use crate::{balances, statements};

type ErrorBody = tradocraft_core::error::ErrorBody;

/// The source kind of a closing entry.
pub const YEAR_SOURCE: &str = "fiscal_year";

#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct YearCloseLine {
    pub account_id: Uuid,
    pub code: String,
    pub name: String,
    /// income | expense
    pub kind: String,
    /// The balance that is moved, positive for a debit.
    #[schema(value_type = String)]
    pub balance: Decimal,
}

/// Something to look at before the year is closed.
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct YearCloseIssue {
    /// Blocking: export_mode, not_ended, earlier_year_open, drafts, ledger_differs, account or
    /// journal. Not blocking: depreciation_due, posting_off or no_next_year.
    pub code: String,
    pub message: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct YearClosePreview {
    pub fiscal_year_id: Uuid,
    pub currency: String,
    #[schema(value_type = String)]
    pub income: Decimal,
    #[schema(value_type = String)]
    pub expenses: Decimal,
    /// The profit (positive) or loss that goes to equity.
    #[schema(value_type = String)]
    pub result: Decimal,
    /// The equity account it goes to.
    pub account_id: Option<Uuid>,
    pub account_code: Option<String>,
    pub account_name: Option<String>,
    /// The accounts with a balance to move, by code.
    pub lines: Vec<YearCloseLine>,
    /// What keeps the year from being closed.
    pub problems: Vec<YearCloseIssue>,
    /// What does not, but can no longer be booked in the year afterwards.
    pub warnings: Vec<YearCloseIssue>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct YearCloseInput {
    /// The result of the preview that was seen: when it changed since, nothing is closed (409).
    #[schema(value_type = String, example = "1250.00")]
    pub result: Decimal,
}

fn issue(code: &str, message: impl Into<String>) -> YearCloseIssue {
    YearCloseIssue {
        code: code.into(),
        message: message.into(),
    }
}

/// What can be fixed in the settings becomes a problem of the preview; anything else is an error.
fn found(r: AppResult<Uuid>, code: &str, to: &mut Vec<YearCloseIssue>) -> AppResult<Option<Uuid>> {
    match r {
        Ok(id) => Ok(Some(id)),
        Err(AppError::Validation(m)) => {
            to.push(issue(code, m));
            Ok(None)
        }
        Err(e) => Err(e),
    }
}

async fn look(
    conn: &mut PgConnection,
    company_id: Uuid,
    year: &FiscalYear,
) -> AppResult<YearClosePreview> {
    let mut problems = Vec::new();
    let mut warnings = Vec::new();
    let settings: Option<(String, bool)> = sqlx::query_as(
        "SELECT mode, automatic_posting FROM accounting.settings WHERE company_id = $1",
    )
    .bind(company_id)
    .fetch_optional(&mut *conn)
    .await?;
    let (mode, automatic_posting) = settings.unwrap_or(("export".into(), false));
    if mode != "book_of_record" {
        problems.push(issue(
            "export_mode",
            "the year is closed in the accounting package the entries are exported to: \
             TradoCraft closes a year only when it is the book of record",
        ));
    }
    if today() <= year.end_date {
        problems.push(issue(
            "not_ended",
            format!("the year ends on {}: close it after that", year.end_date),
        ));
    }
    let earlier: Option<String> = sqlx::query_scalar(
        "SELECT name FROM accounting.fiscal_years
          WHERE company_id = $1 AND end_date < $2 AND closed_at IS NULL
          ORDER BY start_date LIMIT 1",
    )
    .bind(company_id)
    .bind(year.start_date)
    .fetch_optional(&mut *conn)
    .await?;
    if let Some(name) = earlier {
        problems.push(issue(
            "earlier_year_open",
            format!("close the fiscal year {name} first"),
        ));
    }
    let drafts: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM accounting.journal_entries
          WHERE company_id = $1 AND status = 'draft' AND entry_date BETWEEN $2 AND $3",
    )
    .bind(company_id)
    .bind(year.start_date)
    .bind(year.end_date)
    .fetch_one(&mut *conn)
    .await?;
    if drafts > 0 {
        problems.push(issue(
            "drafts",
            format!("{drafts} draft entries are dated in the year: post or delete them first"),
        ));
    }
    if !balances::check(&mut *conn, company_id).await?.ok {
        problems.push(issue(
            "ledger_differs",
            "the balances differ from the posted entries: rebuild them first",
        ));
    }

    let accounts: Vec<(Uuid, String, String, String)> = sqlx::query_as(
        "SELECT id, code, name, kind FROM accounting.accounts
          WHERE company_id = $1 AND kind IN ('income', 'expense') ORDER BY code",
    )
    .bind(company_id)
    .fetch_all(&mut *conn)
    .await?;
    // From the first year on: every earlier year is closed, so this is the year's own.
    let sums =
        statements::movements(&mut *conn, company_id, None, year.end_date, None, &[]).await?;
    let lines: Vec<YearCloseLine> = accounts
        .into_iter()
        .filter_map(|(account_id, code, name, kind)| {
            let balance = *sums.get(&account_id)?;
            (!balance.is_zero()).then_some(YearCloseLine {
                account_id,
                code,
                name,
                kind,
                balance,
            })
        })
        .collect();
    let of = |kind: &str| -> Decimal {
        let of_kind = lines.iter().filter(|l| l.kind == kind);
        of_kind.map(|l| l.balance).sum()
    };
    let (income, expenses) = (-of("income"), of("expense"));

    let mapped = crate::account_for(&mut *conn, company_id, "retained_earnings", None).await;
    let mut account: Option<(Uuid, String, String)> = None;
    if let Some(id) = found(mapped, "account", &mut problems)? {
        let (code, name, kind): (String, String, String) = sqlx::query_as(
            "SELECT code, name, kind FROM accounting.accounts WHERE company_id = $1 AND id = $2",
        )
        .bind(company_id)
        .bind(id)
        .fetch_one(&mut *conn)
        .await?;
        if kind != "equity" {
            problems.push(issue(
                "account",
                format!("the account {code} mapped for retained_earnings is not an equity account"),
            ));
        }
        account = Some((id, code, name));
    }
    let journal = posting::journal_of_kind(&mut *conn, company_id, "closing").await;
    found(journal, "journal", &mut problems)?;

    let due = crate::assets::due_through(&mut *conn, company_id, year.end_date).await?;
    if !due.is_empty() {
        warnings.push(issue(
            "depreciation_due",
            format!(
                "{} assets still have depreciation to post up to {}",
                due.len(),
                year.end_date
            ),
        ));
    }
    if !automatic_posting {
        warnings.push(issue(
            "posting_off",
            "automatic posting is off: invoices and stock moves of the year may be missing",
        ));
    }
    let next: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM accounting.fiscal_years
                         WHERE company_id = $1 AND start_date > $2)",
    )
    .bind(company_id)
    .bind(year.end_date)
    .fetch_one(&mut *conn)
    .await?;
    if !next {
        warnings.push(issue(
            "no_next_year",
            "there is no next fiscal year yet: nothing can be posted after this one",
        ));
    }
    let (account_id, account_code, account_name) = match account {
        Some((id, code, name)) => (Some(id), Some(code), Some(name)),
        None => (None, None, None),
    };
    Ok(YearClosePreview {
        fiscal_year_id: year.id,
        currency: exchange_rates::company_currency(&mut *conn, company_id).await?,
        income,
        expenses,
        result: income - expenses,
        account_id,
        account_code,
        account_name,
        lines,
        problems,
        warnings,
    })
}

fn refuse_closed(year: &FiscalYear) -> AppResult<()> {
    match year.closed_at {
        Some(_) => Err(AppError::Conflict(format!(
            "the fiscal year {} is already closed",
            year.name
        ))),
        None => Ok(()),
    }
}

/// The entry of a preview: every balance the other way round, and the result to equity.
fn entry_lines(p: &YearClosePreview, account: Uuid) -> Vec<LineInput> {
    let line = |account_id, amount: Decimal| LineInput {
        account_id,
        debit: amount.max(Decimal::ZERO),
        credit: (-amount).max(Decimal::ZERO),
        ..Default::default()
    };
    let mut out: Vec<LineInput> = p
        .lines
        .iter()
        .map(|l| line(l.account_id, -l.balance))
        .collect();
    // A year that breaks even has nothing for equity.
    if !p.result.is_zero() {
        out.push(line(account, -p.result));
    }
    out
}

/// Keeps the equity account as it is until the closing commits: the kind of an account without
/// posted lines can still change.
async fn hold_account(conn: &mut PgConnection, company_id: Uuid, id: Uuid) -> AppResult<()> {
    let kind: String = sqlx::query_scalar(
        "SELECT kind FROM accounting.accounts WHERE company_id = $1 AND id = $2 FOR SHARE",
    )
    .bind(company_id)
    .bind(id)
    .fetch_one(conn)
    .await?;
    if kind != "equity" {
        return Err(AppError::Conflict(
            "the account for the result is no longer an equity account; look at it again".into(),
        ));
    }
    Ok(())
}

/// The same for the journal, whose entries the reports leave out by its kind.
async fn hold_journal(conn: &mut PgConnection, company_id: Uuid, id: Uuid) -> AppResult<()> {
    let kind: String = sqlx::query_scalar(
        "SELECT kind FROM accounting.journals WHERE company_id = $1 AND id = $2 FOR SHARE",
    )
    .bind(company_id)
    .bind(id)
    .fetch_one(conn)
    .await?;
    if kind != "closing" {
        return Err(AppError::Conflict(
            "the closing journal is no longer one; look at it again".into(),
        ));
    }
    Ok(())
}

/// Closes a year in the caller's transaction (audited).
pub async fn close(
    conn: &mut PgConnection,
    user: &CurrentUser,
    id: Uuid,
    seen: Decimal,
) -> AppResult<FiscalYear> {
    let company_id = user.company_id;
    // Postings share this row, so none can slip in between the balances and the closing.
    periods::lock_settings(&mut *conn, company_id).await?;
    let year = periods::load_year(&mut *conn, company_id, id).await?;
    refuse_closed(&year)?;
    let p = look(&mut *conn, company_id, &year).await?;
    if let Some(first) = p.problems.first() {
        return Err(AppError::Conflict(first.message.clone()));
    }
    if p.result != seen {
        return Err(AppError::Conflict(format!(
            "the result changed: it is now {}; look at it again",
            p.result
        )));
    }
    let account = p
        .account_id
        .ok_or_else(|| AppError::Conflict("no account is mapped for retained_earnings".into()))?;
    if !p.lines.is_empty() {
        hold_account(&mut *conn, company_id, account).await?;
    }
    let closings: i32 = sqlx::query_scalar(
        "UPDATE accounting.fiscal_years SET closings = closings + 1
          WHERE company_id = $1 AND id = $2 RETURNING closings",
    )
    .bind(company_id)
    .bind(id)
    .fetch_one(&mut *conn)
    .await?;
    let entry = if p.lines.is_empty() {
        None
    } else {
        let journal_id = posting::journal_of_kind(&mut *conn, company_id, "closing").await?;
        hold_journal(&mut *conn, company_id, journal_id).await?;
        let entry = NewEntry {
            journal_id,
            entry_date: year.end_date,
            reference: year.name.clone(),
            memo: format!("Closing of fiscal year {}", year.name),
            source: Some(Source {
                kind: YEAR_SOURCE.into(),
                id,
                purpose: format!("close {closings}"),
            }),
            lines: entry_lines(&p, account),
        };
        Some(
            posting::post_closing_entry(&mut *conn, user, entry)
                .await?
                .id,
        )
    };
    sqlx::query(
        "UPDATE accounting.fiscal_periods SET status = 'closed', updated_at = now()
          WHERE company_id = $1 AND fiscal_year_id = $2 AND status = 'open'",
    )
    .bind(company_id)
    .bind(id)
    .execute(&mut *conn)
    .await?;
    sqlx::query(
        "UPDATE accounting.fiscal_years
            SET closed_at = now(), closed_by = $3, closing_entry_id = $4, result = $5
          WHERE company_id = $1 AND id = $2",
    )
    .bind(company_id)
    .bind(id)
    .bind(user.user_id)
    .bind(entry)
    .bind(p.result)
    .execute(&mut *conn)
    .await?;
    audit::record(
        &mut *conn,
        user,
        YEAR_SOURCE,
        id,
        "closed",
        serde_json::json!({ "name": year.name, "result": p.result.to_string(), "entry_id": entry }),
    )
    .await?;
    periods::load_year(conn, company_id, id).await
}

/// Reopens a closed year in the caller's transaction (audited): reverses its closing entry on the
/// same day. Its periods stay closed, to be reopened one by one.
pub async fn reopen(
    conn: &mut PgConnection,
    user: &CurrentUser,
    id: Uuid,
) -> AppResult<FiscalYear> {
    let company_id = user.company_id;
    periods::lock_settings(&mut *conn, company_id).await?;
    let year = periods::load_year(&mut *conn, company_id, id).await?;
    if year.closed_at.is_none() {
        return Err(AppError::Conflict(format!(
            "the fiscal year {} is not closed",
            year.name
        )));
    }
    if year.periods.last().is_some_and(|p| p.status == "locked") {
        return Err(AppError::Conflict(format!(
            "the last period of the fiscal year {} is locked: the year stays closed",
            year.name
        )));
    }
    let later: Option<String> = sqlx::query_scalar(
        "SELECT name FROM accounting.fiscal_years
          WHERE company_id = $1 AND start_date > $2 AND closed_at IS NOT NULL
          ORDER BY start_date DESC LIMIT 1",
    )
    .bind(company_id)
    .bind(year.end_date)
    .fetch_optional(&mut *conn)
    .await?;
    if let Some(name) = later {
        return Err(AppError::Conflict(format!(
            "the fiscal year {name} is closed as well: reopen that one first"
        )));
    }
    sqlx::query(
        "UPDATE accounting.fiscal_years
            SET closed_at = NULL, closed_by = NULL, closing_entry_id = NULL, result = NULL
          WHERE company_id = $1 AND id = $2",
    )
    .bind(company_id)
    .bind(id)
    .execute(&mut *conn)
    .await?;
    let reversal = match year.closing_entry_id {
        Some(entry) => Some(posting::reverse_closing_entry(&mut *conn, user, entry).await?),
        None => None,
    };
    audit::record(
        &mut *conn,
        user,
        YEAR_SOURCE,
        id,
        "reopened",
        serde_json::json!({ "name": year.name, "entry_id": year.closing_entry_id, "reversal": reversal }),
    )
    .await?;
    periods::load_year(conn, company_id, id).await
}

/// Refuses to reverse the closing entry of a year, or the reversal of one, by hand: that would
/// leave the year closed with its result still on the accounts.
pub(crate) async fn refuse_reversal(
    conn: &mut PgConnection,
    company_id: Uuid,
    entry_id: Uuid,
) -> AppResult<()> {
    let of_year: bool = sqlx::query_scalar(
        "SELECT EXISTS (
            SELECT 1 FROM accounting.journal_entries e
              JOIN accounting.journal_entries o
                ON o.company_id = e.company_id AND o.id = COALESCE(e.reversed_of, e.id)
             WHERE e.company_id = $1 AND e.id = $2 AND o.source_type = $3)",
    )
    .bind(company_id)
    .bind(entry_id)
    .bind(YEAR_SOURCE)
    .fetch_one(conn)
    .await?;
    if of_year {
        return Err(AppError::Conflict(
            "the entry closes a fiscal year: reopen the year instead".into(),
        ));
    }
    Ok(())
}

/// What closing a fiscal year would book, and what stands in its way.
#[utoipa::path(get, path = "/accounting/fiscal-years/{id}/close-preview", tag = "accounting", params(("id" = Uuid, Path)),
    responses((status = 200, body = YearClosePreview), (status = 403, body = ErrorBody),
              (status = 404, body = ErrorBody), (status = 409, body = ErrorBody)))]
pub(crate) async fn preview_year_close(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<YearClosePreview>> {
    user.require(Permission::AccountingRead)?;
    let mut tx = statements::snapshot(&state.db).await?;
    let year = periods::load_year(&mut tx, user.company_id, id).await?;
    refuse_closed(&year)?;
    Ok(Json(look(&mut tx, user.company_id, &year).await?))
}

/// Closes a fiscal year (audited): books its result to equity and closes its periods.
///
/// Needs `accounting.admin` and `accounting.post`. The closing entry is posted whether the last
/// period is still open or not, and whatever the lock date.
#[utoipa::path(post, path = "/accounting/fiscal-years/{id}/close", tag = "accounting", params(("id" = Uuid, Path)),
    request_body = YearCloseInput,
    responses((status = 200, body = FiscalYear), (status = 403, body = ErrorBody),
              (status = 404, body = ErrorBody),
              (status = 409, body = ErrorBody, description = "A problem of the preview, or the result changed")))]
pub(crate) async fn close_year(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<YearCloseInput>,
) -> AppResult<Json<FiscalYear>> {
    user.require(Permission::AccountingAdmin)?;
    user.require(Permission::AccountingPost)?;
    let mut tx = state.db.begin().await?;
    let year = close(&mut tx, &user, id, input.result).await?;
    tx.commit().await?;
    Ok(Json(year))
}

/// Reopens a closed fiscal year (audited): reverses its closing entry. Its periods stay closed.
///
/// Needs `accounting.admin` and `accounting.post`. Refused when a later year is closed, or when
/// the last period of the year is locked.
#[utoipa::path(post, path = "/accounting/fiscal-years/{id}/reopen", tag = "accounting", params(("id" = Uuid, Path)),
    responses((status = 200, body = FiscalYear), (status = 403, body = ErrorBody),
              (status = 404, body = ErrorBody), (status = 409, body = ErrorBody)))]
pub(crate) async fn reopen_year(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<FiscalYear>> {
    user.require(Permission::AccountingAdmin)?;
    user.require(Permission::AccountingPost)?;
    let mut tx = state.db.begin().await?;
    let year = reopen(&mut tx, &user, id).await?;
    tx.commit().await?;
    Ok(Json(year))
}

/// Locks a closed fiscal year for good (audited): it can never be reopened.
#[utoipa::path(post, path = "/accounting/fiscal-years/{id}/lock", tag = "accounting", params(("id" = Uuid, Path)),
    responses((status = 200, body = FiscalYear), (status = 403, body = ErrorBody),
              (status = 404, body = ErrorBody), (status = 409, body = ErrorBody)))]
pub(crate) async fn lock_year(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<FiscalYear>> {
    user.require(Permission::AccountingAdmin)?;
    let mut tx = state.db.begin().await?;
    periods::lock_settings(&mut tx, user.company_id).await?;
    let year = periods::load_year(&mut tx, user.company_id, id).await?;
    if year.closed_at.is_none() {
        return Err(AppError::Conflict(format!(
            "close the fiscal year {} before you lock it",
            year.name
        )));
    }
    let locked = sqlx::query(
        "UPDATE accounting.fiscal_periods SET status = 'locked', updated_at = now()
          WHERE company_id = $1 AND fiscal_year_id = $2 AND status <> 'locked'",
    )
    .bind(user.company_id)
    .bind(id)
    .execute(&mut *tx)
    .await?
    .rows_affected();
    if locked > 0 {
        audit::record(
            &mut tx,
            &user,
            YEAR_SOURCE,
            id,
            "locked",
            serde_json::json!({ "name": year.name }),
        )
        .await?;
    }
    let year = periods::load_year(&mut tx, user.company_id, id).await?;
    tx.commit().await?;
    Ok(Json(year))
}

/// Refuses a fiscal year that starts before one that is closed: its result would be left out.
pub(crate) async fn refuse_before_closed(
    conn: &mut PgConnection,
    company_id: Uuid,
    start: NaiveDate,
) -> AppResult<()> {
    let closed: Option<String> = sqlx::query_scalar(
        "SELECT name FROM accounting.fiscal_years
          WHERE company_id = $1 AND start_date > $2 AND closed_at IS NOT NULL
          ORDER BY start_date LIMIT 1",
    )
    .bind(company_id)
    .bind(start)
    .fetch_optional(conn)
    .await?;
    match closed {
        Some(name) => Err(AppError::Conflict(format!(
            "the later fiscal year {name} is closed: no year can be added before it"
        ))),
        None => Ok(()),
    }
}
