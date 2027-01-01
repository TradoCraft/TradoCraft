//! The journal entry routes (ADR 0123): list, read, write and delete drafts, post, reverse.

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::Json;
use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use tradocraft_core::{AppError, AppResult, AppState, CurrentUser, Permission};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::posting::{self, DraftHeader, JournalEntry, LineInput};

type ErrorBody = tradocraft_core::error::ErrorBody;

#[derive(Debug, Deserialize, ToSchema)]
pub struct JournalEntryInput {
    pub journal_id: Uuid,
    #[serde(deserialize_with = "tradocraft_core::serde_util::date")]
    pub entry_date: NaiveDate,
    #[serde(default)]
    pub reference: String,
    #[serde(default)]
    pub memo: String,
    pub lines: Vec<LineInput>,
    /// The version that was read, for `PUT`.
    pub version: Option<i64>,
}

#[derive(Debug, Default, Deserialize, ToSchema)]
pub struct PostInput {
    /// The version that was read: posting refuses a draft changed since.
    pub version: Option<i64>,
}

#[derive(Debug, Default, Deserialize, ToSchema)]
pub struct ReverseEntryInput {
    /// The date of the reversal (default: the date of the entry it reverses).
    #[serde(default, deserialize_with = "tradocraft_core::serde_util::opt_date")]
    pub date: Option<NaiveDate>,
    pub memo: Option<String>,
}

#[derive(Debug, Default, Deserialize, IntoParams)]
pub struct DeleteParams {
    pub version: Option<i64>,
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct EntryParams {
    /// One or more journal ids, comma separated.
    pub journal_id: Option<String>,
    /// draft | posted, or both comma separated.
    pub status: Option<String>,
    #[serde(default, deserialize_with = "tradocraft_core::serde_util::opt_date")]
    pub from: Option<NaiveDate>,
    #[serde(default, deserialize_with = "tradocraft_core::serde_util::opt_date")]
    pub to: Option<NaiveDate>,
    /// Only entries with a line on this account.
    pub account_id: Option<Uuid>,
    pub source_type: Option<String>,
    pub source_id: Option<Uuid>,
    /// Number, reference or memo contains this.
    pub q: Option<String>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct JournalEntrySummary {
    pub id: Uuid,
    pub journal_id: Uuid,
    pub journal_code: String,
    pub number: Option<String>,
    pub entry_date: NaiveDate,
    pub status: String,
    pub reference: String,
    pub memo: String,
    pub source_type: Option<String>,
    pub source_id: Option<Uuid>,
    pub reversed_of: Option<Uuid>,
    #[schema(value_type = String)]
    pub total_debit: Decimal,
    #[schema(value_type = String)]
    pub total_credit: Decimal,
    pub version: i64,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct EntryList {
    pub total: i64,
    pub items: Vec<JournalEntrySummary>,
}

/// Entries, newest first.
#[utoipa::path(get, path = "/accounting/entries", tag = "accounting", params(EntryParams),
    responses((status = 200, body = EntryList), (status = 403, body = ErrorBody)))]
pub(crate) async fn list_entries(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(p): Query<EntryParams>,
) -> AppResult<Json<EntryList>> {
    user.require(Permission::AccountingRead)?;
    let journals = match p.journal_id.as_deref() {
        None => None,
        Some(ids) => Some(
            csv(ids)
                .map(|id| {
                    id.parse::<Uuid>().map_err(|_| {
                        tradocraft_core::AppError::Validation(format!("invalid journal id {id:?}"))
                    })
                })
                .collect::<AppResult<Vec<_>>>()?,
        ),
    };
    let statuses = p
        .status
        .as_deref()
        .map(|s| csv(s).map(str::to_owned).collect::<Vec<_>>());
    let q =
        p.q.as_deref()
            .map(str::trim)
            .filter(|q| !q.is_empty())
            .map(|q| {
                format!(
                    "%{}%",
                    q.replace('\\', "\\\\")
                        .replace('%', "\\%")
                        .replace('_', "\\_")
                )
            });
    let filter = "e.company_id = $1
        AND ($2::uuid[] IS NULL OR e.journal_id = ANY($2))
        AND ($3::text[] IS NULL OR e.status = ANY($3))
        AND ($4::date IS NULL OR e.entry_date >= $4)
        AND ($5::date IS NULL OR e.entry_date <= $5)
        AND ($6::uuid IS NULL OR EXISTS (SELECT 1 FROM accounting.journal_lines f
                                          WHERE f.company_id = e.company_id AND f.entry_id = e.id
                                            AND f.account_id = $6))
        AND ($7::text IS NULL OR e.source_type = $7)
        AND ($8::uuid IS NULL OR e.source_id = $8)
        AND ($9::text IS NULL OR e.number ILIKE $9 OR e.reference ILIKE $9 OR e.memo ILIKE $9)";
    let mut conn = state.db.acquire().await?;
    let total: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "SELECT count(*) FROM accounting.journal_entries e WHERE {filter}"
    )))
    .bind(user.company_id)
    .bind(&journals)
    .bind(&statuses)
    .bind(p.from)
    .bind(p.to)
    .bind(p.account_id)
    .bind(&p.source_type)
    .bind(p.source_id)
    .bind(&q)
    .fetch_one(&mut *conn)
    .await?;
    let items = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT e.id, e.journal_id, j.code AS journal_code, e.number, e.entry_date, e.status,
                e.reference, e.memo, e.source_type, e.source_id, e.reversed_of,
                COALESCE(t.debit, 0) AS total_debit, COALESCE(t.credit, 0) AS total_credit, e.version
           FROM accounting.journal_entries e
           JOIN accounting.journals j ON j.company_id = e.company_id AND j.id = e.journal_id
           LEFT JOIN LATERAL (SELECT sum(l.debit) AS debit, sum(l.credit) AS credit
                                FROM accounting.journal_lines l
                               WHERE l.company_id = e.company_id AND l.entry_id = e.id) t ON true
          WHERE {filter}
          ORDER BY e.entry_date DESC, e.number DESC NULLS FIRST, e.created_at DESC
          LIMIT $10 OFFSET $11"
    )))
    .bind(user.company_id)
    .bind(&journals)
    .bind(&statuses)
    .bind(p.from)
    .bind(p.to)
    .bind(p.account_id)
    .bind(&p.source_type)
    .bind(p.source_id)
    .bind(&q)
    .bind(p.limit.unwrap_or(100).clamp(1, 1000))
    .bind(p.offset.unwrap_or(0).max(0))
    .fetch_all(&mut *conn)
    .await?;
    Ok(Json(EntryList { total, items }))
}

#[utoipa::path(get, path = "/accounting/entries/{id}", tag = "accounting", params(("id" = Uuid, Path)),
    responses((status = 200, body = JournalEntry), (status = 403, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub(crate) async fn get_entry(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<JournalEntry>> {
    user.require(Permission::AccountingRead)?;
    // The header, lines and analytics are read in one snapshot, so a draft saved meanwhile
    // cannot show the old header with the new lines.
    let mut tx = state.db.begin().await?;
    sqlx::query("SET TRANSACTION ISOLATION LEVEL REPEATABLE READ, READ ONLY")
        .execute(&mut *tx)
        .await?;
    let entry = posting::load_entry(&mut tx, user.company_id, id).await?;
    tx.commit().await?;
    Ok(Json(entry))
}

/// Writes a draft entry. It need not balance until it is posted.
#[utoipa::path(post, path = "/accounting/entries", tag = "accounting", request_body = JournalEntryInput,
    responses((status = 201, body = JournalEntry), (status = 403, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub(crate) async fn create_entry(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(input): Json<JournalEntryInput>,
) -> AppResult<(StatusCode, Json<JournalEntry>)> {
    user.require(Permission::AccountingWrite)?;
    let mut tx = state.db.begin().await?;
    let id = posting::create_draft(
        &mut tx,
        &user,
        DraftHeader {
            journal_id: input.journal_id,
            entry_date: input.entry_date,
            reference: &input.reference,
            memo: &input.memo,
        },
        &input.lines,
    )
    .await?;
    let entry = posting::load_entry(&mut tx, user.company_id, id).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(entry)))
}

/// Replaces a draft's header and lines.
#[utoipa::path(put, path = "/accounting/entries/{id}", tag = "accounting", params(("id" = Uuid, Path)),
    request_body = JournalEntryInput,
    responses((status = 200, body = JournalEntry), (status = 403, body = ErrorBody), (status = 404, body = ErrorBody),
              (status = 409, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub(crate) async fn update_entry(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<JournalEntryInput>,
) -> AppResult<Json<JournalEntry>> {
    user.require(Permission::AccountingWrite)?;
    let mut tx = state.db.begin().await?;
    posting::update_draft(
        &mut tx,
        &user,
        id,
        input.version,
        DraftHeader {
            journal_id: input.journal_id,
            entry_date: input.entry_date,
            reference: &input.reference,
            memo: &input.memo,
        },
        &input.lines,
    )
    .await?;
    let entry = posting::load_entry(&mut tx, user.company_id, id).await?;
    tx.commit().await?;
    Ok(Json(entry))
}

/// Deletes a draft. A posted entry cannot be deleted.
#[utoipa::path(delete, path = "/accounting/entries/{id}", tag = "accounting",
    params(("id" = Uuid, Path), DeleteParams),
    responses((status = 204), (status = 403, body = ErrorBody), (status = 404, body = ErrorBody), (status = 409, body = ErrorBody)))]
pub(crate) async fn delete_entry(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Query(p): Query<DeleteParams>,
) -> AppResult<StatusCode> {
    user.require(Permission::AccountingWrite)?;
    let mut tx = state.db.begin().await?;
    posting::delete_draft(&mut tx, &user, id, p.version).await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Posts a draft: it must balance, use active accounts, carry the required dimensions and fall
/// in an open period after the lock date. It is numbered and can no longer change.
#[utoipa::path(post, path = "/accounting/entries/{id}/post", tag = "accounting", params(("id" = Uuid, Path)),
    request_body = PostInput,
    responses((status = 200, body = JournalEntry), (status = 403, body = ErrorBody), (status = 404, body = ErrorBody),
              (status = 409, body = ErrorBody, description = "Already posted, changed since it was read, or a closed period (code period_closed or before_lock_date)"),
              (status = 422, body = ErrorBody)))]
pub(crate) async fn post_entry(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(body): Json<PostInput>,
) -> AppResult<Json<JournalEntry>> {
    user.require(Permission::AccountingPost)?;
    let version = body.version;
    let mut tx = state.db.begin().await?;
    posting::post_draft_version(&mut tx, &user, id, version).await?;
    let entry = posting::load_entry(&mut tx, user.company_id, id).await?;
    tx.commit().await?;
    Ok(Json(entry))
}

/// Refuses to reverse the entry of a payment run, or the reversal of one, by hand: the run would
/// stay executed while its invoices can be paid again.
async fn refuse_payment_run(
    conn: &mut sqlx::PgConnection,
    company_id: Uuid,
    entry_id: Uuid,
) -> AppResult<()> {
    let run: Option<String> = sqlx::query_scalar(
        "SELECT o.reference FROM accounting.journal_entries e
           JOIN accounting.journal_entries o
             ON o.company_id = e.company_id AND o.id = COALESCE(e.reversed_of, e.id)
          WHERE e.company_id = $1 AND e.id = $2 AND o.source_type = 'payment_run'",
    )
    .bind(company_id)
    .bind(entry_id)
    .fetch_optional(conn)
    .await?;
    match run {
        Some(number) => Err(AppError::Conflict(format!(
            "the entry books the payment run {number}: undo it in the run, or on its bank statement"
        ))),
        None => Ok(()),
    }
}

/// Reverses a posted entry with a new posted entry that swaps its debits and credits.
#[utoipa::path(post, path = "/accounting/entries/{id}/reverse", tag = "accounting", params(("id" = Uuid, Path)),
    request_body = ReverseEntryInput,
    responses((status = 201, body = JournalEntry, description = "The reversal"), (status = 403, body = ErrorBody),
              (status = 404, body = ErrorBody),
              (status = 409, body = ErrorBody, description = "A draft, already reversed (code already_reversed), or a closed period"),
              (status = 422, body = ErrorBody)))]
pub(crate) async fn reverse_entry(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<ReverseEntryInput>,
) -> AppResult<(StatusCode, Json<JournalEntry>)> {
    user.require(Permission::AccountingPost)?;
    let mut tx = state.db.begin().await?;
    crate::assets::refuse_reversal(&mut tx, user.company_id, id).await?;
    crate::year_end::refuse_reversal(&mut tx, user.company_id, id).await?;
    refuse_payment_run(&mut tx, user.company_id, id).await?;
    let reversal =
        posting::reverse_entry(&mut tx, &user, id, input.date, input.memo.as_deref()).await?;
    let entry = posting::load_entry(&mut tx, user.company_id, reversal).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(entry)))
}

/// The non-empty, trimmed parts of a comma-separated filter value.
fn csv(value: &str) -> impl Iterator<Item = &str> {
    value.split(',').map(str::trim).filter(|s| !s.is_empty())
}
