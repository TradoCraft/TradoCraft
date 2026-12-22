//! Reconciliation (ADR 0135): matching lines of one reconcilable account and one partner, such as
//! an invoice with its payment, in full or in part. Each reconciliation records what it took of
//! each line, in the company currency and in the line's currency; what a line has not given yet
//! is its residual. Lines in one foreign currency are matched by their foreign amounts, and an
//! exchange difference entry takes what the rates left in the company currency.

use std::collections::BTreeSet;

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::Json;
use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::{Decimal, RoundingStrategy};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgConnection};
use tradocraft_core::{audit, AppError, AppResult, AppState, CurrentUser, Permission};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::mappings::account_for;
use crate::posting::{self, journal_of_kind, LineInput, NewEntry, Source};

type ErrorBody = tradocraft_core::error::ErrorBody;

/// The source kind of an exchange difference entry.
pub const EXCHANGE_SOURCE: &str = "reconciliation";

#[derive(Debug, Deserialize, ToSchema)]
pub struct ReconcileInput {
    /// Lines of one reconcilable account and one partner, at least one debit and one credit.
    pub line_ids: Vec<Uuid>,
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct ReconciliationParams {
    /// The reconciliations that took this line.
    pub line_id: Uuid,
}

#[derive(Debug, Clone, Serialize, FromRow, ToSchema)]
pub struct ReconciledLine {
    pub line_id: Uuid,
    pub entry_id: Uuid,
    pub entry_number: Option<String>,
    #[schema(value_type = String, format = Date)]
    pub entry_date: NaiveDate,
    pub label: String,
    /// What the reconciliation took of the line, positive for a debit, in the company currency.
    #[schema(value_type = String)]
    pub amount: Decimal,
    /// The same in the line's currency (none for a line in the company currency).
    #[schema(value_type = Option<String>)]
    pub amount_currency: Option<Decimal>,
    pub currency: Option<String>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct Reconciliation {
    pub id: Uuid,
    /// The exchange difference entry, when the lines were booked at different rates.
    pub exchange_entry_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub lines: Vec<ReconciledLine>,
}

/// A line as it stands before a reconciliation.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Open {
    pub id: Uuid,
    /// Signed, positive for a debit, in the company currency.
    pub residual: Decimal,
    /// Signed, in the line's currency.
    pub residual_currency: Option<Decimal>,
}

/// What a reconciliation takes of one line.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Take {
    pub id: Uuid,
    pub amount: Decimal,
    pub amount_currency: Option<Decimal>,
}

fn money(value: Decimal) -> Decimal {
    value.round_dp_with_strategy(2, RoundingStrategy::MidpointAwayFromZero)
}

/// Matches the debits with the credits, in the order of `lines`, up to the smaller side: by the
/// foreign amounts when `foreign`, else by the company amounts. A line taken in full gives its
/// whole residual in both currencies; one taken in part gives its share of the other amount.
pub(crate) fn allocate(lines: &[Open], foreign: bool) -> Vec<Take> {
    let key = |l: &Open| {
        if foreign {
            l.residual_currency.unwrap_or_default()
        } else {
            l.residual
        }
    };
    let debits: Decimal = lines.iter().map(key).filter(|k| *k > Decimal::ZERO).sum();
    let credits: Decimal = -lines
        .iter()
        .map(key)
        .filter(|k| *k < Decimal::ZERO)
        .sum::<Decimal>();
    let matched = debits.min(credits);
    let (mut left_debit, mut left_credit) = (matched, matched);
    let mut takes = Vec::new();
    for l in lines {
        let k = key(l);
        let left = if k > Decimal::ZERO {
            &mut left_debit
        } else {
            &mut left_credit
        };
        let take = k.abs().min(*left);
        if take.is_zero() {
            continue;
        }
        *left -= take;
        let sign = if k < Decimal::ZERO {
            -Decimal::ONE
        } else {
            Decimal::ONE
        };
        let (amount, amount_currency) = if take == k.abs() {
            (l.residual, l.residual_currency)
        } else if foreign {
            (money(l.residual * take / k.abs()), Some(sign * take))
        } else {
            (
                sign * take,
                l.residual_currency
                    .map(|c| money(c * take / l.residual.abs())),
            )
        };
        takes.push(Take {
            id: l.id,
            amount,
            amount_currency,
        });
    }
    takes
}

#[derive(FromRow)]
struct LineRow {
    id: Uuid,
    account_id: Uuid,
    reconcilable: bool,
    status: String,
    entry_date: NaiveDate,
    partner_type: Option<String>,
    partner_id: Option<Uuid>,
    currency: Option<String>,
    residual: Decimal,
    residual_currency: Option<Decimal>,
}

/// Reconciles lines of one reconcilable account and one partner, in the caller's transaction:
/// the oldest due first, up to what the smaller side (the debits or the credits) leaves open.
pub async fn reconcile(
    conn: &mut PgConnection,
    user: &CurrentUser,
    line_ids: &[Uuid],
) -> AppResult<Reconciliation> {
    let ids: BTreeSet<Uuid> = line_ids.iter().copied().collect();
    if ids.len() < 2 {
        return Err(AppError::Validation(
            "a reconciliation needs at least two lines".into(),
        ));
    }
    let ids: Vec<Uuid> = ids.into_iter().collect();
    // Lock the lines in a fixed order, so two reconciliations of the same lines wait for each
    // other and the second reads what the first took.
    sqlx::query(
        "SELECT 1 FROM accounting.journal_lines
          WHERE company_id = $1 AND id = ANY($2) ORDER BY id FOR UPDATE",
    )
    .bind(user.company_id)
    .bind(&ids)
    .execute(&mut *conn)
    .await?;
    let rows: Vec<LineRow> = sqlx::query_as(
        "SELECT l.id, l.account_id, a.reconcilable, e.status, e.entry_date,
                l.partner_type, l.partner_id, l.currency::text AS currency,
                l.debit - l.credit - COALESCE(r.amount, 0) AS residual,
                l.amount_currency - COALESCE(r.amount_currency, 0) AS residual_currency
           FROM accounting.journal_lines l
           JOIN accounting.journal_entries e ON e.company_id = l.company_id AND e.id = l.entry_id
           JOIN accounting.accounts a ON a.company_id = l.company_id AND a.id = l.account_id
           LEFT JOIN (SELECT line_id, sum(amount) AS amount, sum(amount_currency) AS amount_currency
                        FROM accounting.reconciliation_lines
                       WHERE company_id = $1 AND line_id = ANY($2) GROUP BY line_id) r
                  ON r.line_id = l.id
          WHERE l.company_id = $1 AND l.id = ANY($2)
          ORDER BY COALESCE(l.due_date, e.entry_date), e.entry_date, e.number, l.line_no",
    )
    .bind(user.company_id)
    .bind(&ids)
    .fetch_all(&mut *conn)
    .await?;
    if rows.len() != ids.len() {
        return Err(AppError::NotFound("journal line"));
    }
    let first = &rows[0];
    if !first.reconcilable {
        return Err(AppError::Validation(
            "only lines of a reconcilable account can be reconciled".into(),
        ));
    }
    for r in &rows {
        if r.status != "posted" {
            return Err(AppError::Validation(
                "only lines of posted entries can be reconciled".into(),
            ));
        }
        if r.account_id != first.account_id {
            return Err(AppError::Validation(
                "the lines of a reconciliation are on one account".into(),
            ));
        }
        if (&r.partner_type, r.partner_id) != (&first.partner_type, first.partner_id) {
            return Err(AppError::Validation(
                "the lines of a reconciliation are of one partner".into(),
            ));
        }
        let open = !r.residual.is_zero() || r.residual_currency.is_some_and(|c| !c.is_zero());
        if !open {
            return Err(AppError::Validation(
                "a line is already reconciled in full".into(),
            ));
        }
    }
    let foreign = first.currency.is_some()
        && rows
            .iter()
            .all(|r| r.currency == first.currency && r.residual_currency.is_some());
    let open: Vec<Open> = rows
        .iter()
        .map(|r| Open {
            id: r.id,
            residual: r.residual,
            residual_currency: r.residual_currency,
        })
        .collect();
    let takes = allocate(&open, foreign);
    let debit = takes.iter().any(|t| t.amount > Decimal::ZERO);
    let credit = takes.iter().any(|t| t.amount < Decimal::ZERO);
    if !(debit || credit) || takes.len() < 2 {
        return Err(AppError::Validation(
            "nothing to reconcile: the lines need open debits and credits".into(),
        ));
    }
    let id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO accounting.reconciliations (id, company_id, created_by) VALUES ($1, $2, $3)",
    )
    .bind(id)
    .bind(user.company_id)
    .bind(user.user_id)
    .execute(&mut *conn)
    .await?;
    insert_takes(&mut *conn, user.company_id, id, &takes).await?;
    let difference: Decimal = takes.iter().map(|t| t.amount).sum();
    if !difference.is_zero() {
        let date = rows.iter().map(|r| r.entry_date).max().unwrap_or_default();
        let line = exchange_entry(
            &mut *conn,
            user,
            id,
            first.account_id,
            (first.partner_type.clone(), first.partner_id),
            -difference,
            date,
        )
        .await?;
        insert_takes(
            &mut *conn,
            user.company_id,
            id,
            &[Take {
                id: line,
                amount: -difference,
                amount_currency: None,
            }],
        )
        .await?;
    }
    audit::record(
        &mut *conn,
        user,
        "reconciliation",
        id,
        "created",
        serde_json::json!({ "lines": takes.iter().map(|t| t.id).collect::<Vec<_>>() }),
    )
    .await?;
    load(conn, user.company_id, id).await
}

async fn insert_takes(
    conn: &mut PgConnection,
    company_id: Uuid,
    reconciliation_id: Uuid,
    takes: &[Take],
) -> AppResult<()> {
    let ids: Vec<Uuid> = takes.iter().map(|t| t.id).collect();
    let amounts: Vec<Decimal> = takes.iter().map(|t| t.amount).collect();
    let currencies: Vec<Option<Decimal>> = takes.iter().map(|t| t.amount_currency).collect();
    sqlx::query(
        "INSERT INTO accounting.reconciliation_lines
                (reconciliation_id, company_id, line_id, amount, amount_currency)
         SELECT $1, $2, t.line_id, t.amount, t.amount_currency
           FROM unnest($3::uuid[], $4::numeric[], $5::numeric[]) AS t (line_id, amount, amount_currency)",
    )
    .bind(reconciliation_id)
    .bind(company_id)
    .bind(&ids)
    .bind(&amounts)
    .bind(&currencies)
    .execute(conn)
    .await?;
    Ok(())
}

/// Posts the exchange difference of a reconciliation in the general journal: `amount` on the
/// reconciled account (positive for a debit) against the exchange gain or loss. Returns the id of
/// its line on the reconciled account.
async fn exchange_entry(
    conn: &mut PgConnection,
    user: &CurrentUser,
    reconciliation_id: Uuid,
    account_id: Uuid,
    partner: (Option<String>, Option<Uuid>),
    amount: Decimal,
    date: NaiveDate,
) -> AppResult<Uuid> {
    let role = if amount > Decimal::ZERO {
        "exchange_gain"
    } else {
        "exchange_loss"
    };
    let counter = account_for(&mut *conn, user.company_id, role, None).await?;
    let journal_id = journal_of_kind(&mut *conn, user.company_id, "general").await?;
    let label = "Exchange difference".to_string();
    let entry = posting::post_entry(
        &mut *conn,
        user,
        NewEntry {
            journal_id,
            entry_date: date,
            reference: String::new(),
            memo: label.clone(),
            source: Some(Source {
                kind: EXCHANGE_SOURCE.into(),
                id: reconciliation_id,
                purpose: String::new(),
            }),
            lines: vec![
                LineInput {
                    account_id,
                    label: label.clone(),
                    debit: amount.max(Decimal::ZERO),
                    credit: (-amount).max(Decimal::ZERO),
                    partner_type: partner.0,
                    partner_id: partner.1,
                    ..Default::default()
                },
                LineInput {
                    account_id: counter,
                    label,
                    debit: (-amount).max(Decimal::ZERO),
                    credit: amount.max(Decimal::ZERO),
                    ..Default::default()
                },
            ],
        },
    )
    .await?;
    sqlx::query(
        "UPDATE accounting.reconciliations SET exchange_entry_id = $3
          WHERE company_id = $1 AND id = $2",
    )
    .bind(user.company_id)
    .bind(reconciliation_id)
    .bind(entry.id)
    .execute(&mut *conn)
    .await?;
    entry
        .lines
        .iter()
        .find(|l| l.account_id == account_id)
        .map(|l| l.id)
        .ok_or(AppError::NotFound("exchange difference line"))
}

/// Matches the lines of a reversal with the lines of the entry it reverses, on reconcilable
/// accounts, so neither stays open. The entry must have no reconciled line.
pub(crate) async fn reconcile_reversal(
    conn: &mut PgConnection,
    user: &CurrentUser,
    original: Uuid,
    reversal: Uuid,
) -> AppResult<()> {
    let takes: Vec<(Uuid, Decimal, Option<Decimal>)> = sqlx::query_as(
        "SELECT l.id, l.debit - l.credit, l.amount_currency
           FROM accounting.journal_lines l
           JOIN accounting.accounts a ON a.company_id = l.company_id AND a.id = l.account_id
          WHERE l.company_id = $1 AND l.entry_id = ANY($2) AND a.reconcilable
          ORDER BY l.entry_id, l.line_no",
    )
    .bind(user.company_id)
    .bind([original, reversal])
    .fetch_all(&mut *conn)
    .await?;
    if takes.is_empty() {
        return Ok(());
    }
    let id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO accounting.reconciliations (id, company_id, created_by) VALUES ($1, $2, $3)",
    )
    .bind(id)
    .bind(user.company_id)
    .bind(user.user_id)
    .execute(&mut *conn)
    .await?;
    let takes: Vec<Take> = takes
        .into_iter()
        .map(|(id, amount, amount_currency)| Take {
            id,
            amount,
            amount_currency,
        })
        .collect();
    insert_takes(conn, user.company_id, id, &takes).await
}

/// Whether a line of the entry was taken by a reconciliation. The entry's lines are locked
/// first, in the order a reconciliation locks them, and stay locked until the commit: a
/// reconciliation of them waits for the reversal, then finds them matched with it.
pub(crate) async fn entry_is_reconciled(
    conn: &mut PgConnection,
    company_id: Uuid,
    entry_id: Uuid,
) -> AppResult<bool> {
    sqlx::query(
        "SELECT 1 FROM accounting.journal_lines
          WHERE company_id = $1 AND entry_id = $2 ORDER BY id FOR UPDATE",
    )
    .bind(company_id)
    .bind(entry_id)
    .execute(&mut *conn)
    .await?;
    Ok(sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM accounting.reconciliation_lines r
                          JOIN accounting.journal_lines l ON l.company_id = r.company_id AND l.id = r.line_id
                         WHERE r.company_id = $1 AND l.entry_id = $2)",
    )
    .bind(company_id)
    .bind(entry_id)
    .fetch_one(conn)
    .await?)
}

/// Undoes a reconciliation (audited): its lines are open again by what it took, and its exchange
/// difference entry is reversed.
pub async fn unreconcile(conn: &mut PgConnection, user: &CurrentUser, id: Uuid) -> AppResult<()> {
    let found: Option<Option<Uuid>> = sqlx::query_scalar(
        "SELECT exchange_entry_id FROM accounting.reconciliations
          WHERE company_id = $1 AND id = $2 FOR UPDATE",
    )
    .bind(user.company_id)
    .bind(id)
    .fetch_optional(&mut *conn)
    .await?;
    let Some(exchange) = found else {
        return Err(AppError::NotFound("reconciliation"));
    };
    let before = load(&mut *conn, user.company_id, id).await?;
    sqlx::query("DELETE FROM accounting.reconciliations WHERE company_id = $1 AND id = $2")
        .bind(user.company_id)
        .bind(id)
        .execute(&mut *conn)
        .await?;
    if let Some(entry) = exchange {
        posting::reverse_entry(&mut *conn, user, entry, None, None).await?;
    }
    audit::record(
        &mut *conn,
        user,
        "reconciliation",
        id,
        "deleted",
        serde_json::json!({
            "lines": before.lines.iter().map(|l| l.line_id).collect::<Vec<_>>(),
            "exchange_entry_id": exchange,
        }),
    )
    .await?;
    Ok(())
}

pub async fn load(
    conn: &mut PgConnection,
    company_id: Uuid,
    id: Uuid,
) -> AppResult<Reconciliation> {
    let head: Option<(Option<Uuid>, DateTime<Utc>)> = sqlx::query_as(
        "SELECT exchange_entry_id, created_at FROM accounting.reconciliations
          WHERE company_id = $1 AND id = $2",
    )
    .bind(company_id)
    .bind(id)
    .fetch_optional(&mut *conn)
    .await?;
    let (exchange_entry_id, created_at) = head.ok_or(AppError::NotFound("reconciliation"))?;
    let lines = sqlx::query_as(
        "SELECT r.line_id, l.entry_id, e.number AS entry_number, e.entry_date, l.label,
                r.amount, r.amount_currency, l.currency::text AS currency
           FROM accounting.reconciliation_lines r
           JOIN accounting.journal_lines l ON l.company_id = r.company_id AND l.id = r.line_id
           JOIN accounting.journal_entries e ON e.company_id = l.company_id AND e.id = l.entry_id
          WHERE r.company_id = $1 AND r.reconciliation_id = $2
          ORDER BY e.entry_date, e.number, l.line_no",
    )
    .bind(company_id)
    .bind(id)
    .fetch_all(conn)
    .await?;
    Ok(Reconciliation {
        id,
        exchange_entry_id,
        created_at,
        lines,
    })
}

/// Reconciles lines of one reconcilable account and one partner.
#[utoipa::path(post, path = "/accounting/reconciliations", tag = "accounting",
    request_body = ReconcileInput,
    responses((status = 201, body = Reconciliation), (status = 403, body = ErrorBody),
              (status = 404, body = ErrorBody),
              (status = 409, body = ErrorBody, description = "The exchange difference falls in a closed period"),
              (status = 422, body = ErrorBody)))]
pub(crate) async fn create_reconciliation(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(input): Json<ReconcileInput>,
) -> AppResult<(StatusCode, Json<Reconciliation>)> {
    user.require(Permission::AccountingPost)?;
    let mut tx = state.db.begin().await?;
    let r = reconcile(&mut tx, &user, &input.line_ids).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(r)))
}

/// The reconciliations that took a line.
#[utoipa::path(get, path = "/accounting/reconciliations", tag = "accounting",
    params(ReconciliationParams),
    responses((status = 200, body = Vec<Reconciliation>), (status = 403, body = ErrorBody)))]
pub(crate) async fn list_reconciliations(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(params): Query<ReconciliationParams>,
) -> AppResult<Json<Vec<Reconciliation>>> {
    user.require(Permission::AccountingRead)?;
    let mut conn = state.db.acquire().await?;
    let ids: Vec<Uuid> = sqlx::query_scalar(
        "SELECT r.id FROM accounting.reconciliations r
          WHERE r.company_id = $1
            AND EXISTS (SELECT 1 FROM accounting.reconciliation_lines x
                         WHERE x.company_id = r.company_id AND x.reconciliation_id = r.id
                           AND x.line_id = $2)
          ORDER BY r.created_at, r.id",
    )
    .bind(user.company_id)
    .bind(params.line_id)
    .fetch_all(&mut *conn)
    .await?;
    let mut out = Vec::with_capacity(ids.len());
    for id in ids {
        out.push(load(&mut conn, user.company_id, id).await?);
    }
    Ok(Json(out))
}

/// Undoes a reconciliation; its exchange difference entry, if any, is reversed.
#[utoipa::path(delete, path = "/accounting/reconciliations/{id}", tag = "accounting",
    params(("id" = Uuid, Path)),
    responses((status = 204), (status = 403, body = ErrorBody), (status = 404, body = ErrorBody),
              (status = 409, body = ErrorBody, description = "The reversal of the exchange difference falls in a closed period")))]
pub(crate) async fn delete_reconciliation(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> AppResult<StatusCode> {
    user.require(Permission::AccountingPost)?;
    let mut tx = state.db.begin().await?;
    unreconcile(&mut tx, &user, id).await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    fn open(n: u128, residual: Decimal, currency: Option<Decimal>) -> Open {
        Open {
            id: Uuid::from_u128(n),
            residual,
            residual_currency: currency,
        }
    }

    #[test]
    fn a_payment_settles_the_oldest_invoice_first() {
        let lines = [
            open(1, dec!(100), None),
            open(2, dec!(50), None),
            open(3, dec!(-120), None),
        ];
        let t = allocate(&lines, false);
        assert_eq!(
            t,
            vec![
                Take {
                    id: Uuid::from_u128(1),
                    amount: dec!(100),
                    amount_currency: None
                },
                Take {
                    id: Uuid::from_u128(2),
                    amount: dec!(20),
                    amount_currency: None
                },
                Take {
                    id: Uuid::from_u128(3),
                    amount: dec!(-120),
                    amount_currency: None
                },
            ]
        );
        assert!(t.iter().map(|t| t.amount).sum::<Decimal>().is_zero());
    }

    #[test]
    fn foreign_lines_match_by_their_foreign_amounts() {
        // 100 USD invoiced at 0.90 and paid at 0.95.
        let lines = [
            open(1, dec!(90), Some(dec!(100))),
            open(2, dec!(-95), Some(dec!(-100))),
        ];
        let t = allocate(&lines, true);
        assert_eq!(t[0].amount, dec!(90));
        assert_eq!(t[1].amount, dec!(-95));
        // What is left in the company currency is the exchange difference.
        assert_eq!(t.iter().map(|t| t.amount).sum::<Decimal>(), dec!(-5));
    }

    #[test]
    fn a_part_of_a_foreign_line_takes_its_share_of_the_company_amount() {
        let lines = [
            open(1, dec!(90), Some(dec!(100))),
            open(2, dec!(-38), Some(dec!(-40))),
        ];
        let t = allocate(&lines, true);
        assert_eq!(t[0].amount, dec!(36));
        assert_eq!(t[0].amount_currency, Some(dec!(40)));
        assert_eq!(t[1].amount, dec!(-38));
    }

    #[test]
    fn only_debits_reconcile_nothing() {
        let lines = [open(1, dec!(10), None), open(2, dec!(5), None)];
        assert!(allocate(&lines, false).is_empty());
    }
}
