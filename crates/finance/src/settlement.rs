//! The payment state of invoices and credit notes, from the reconciliation of their partner lines
//! in the ledger (ADR 0135).

use std::collections::HashMap;

use rust_decimal::Decimal;
use sqlx::{PgConnection, Postgres, QueryBuilder};
use tradocraft_core::{AppError, AppResult};
use uuid::Uuid;

/// Payment states.
pub const STATES: [&str; 3] = ["not_paid", "partial", "paid"];

/// What a document's entries still leave open, and the state that follows. `None` while the
/// document is not in the ledger (automatic posting off, nothing to post, or reversed).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Settlement {
    /// Still to be paid (or refunded, for a credit note), in the document currency.
    pub amount_due: Decimal,
    /// not_paid | partial | paid
    pub state: &'static str,
}

/// The settlement of documents of the given source types, by document id.
pub(crate) async fn of(
    conn: &mut PgConnection,
    company_id: Uuid,
    source_types: &[&str],
    ids: &[Uuid],
) -> AppResult<HashMap<Uuid, Settlement>> {
    if ids.is_empty() {
        return Ok(HashMap::new());
    }
    let types: Vec<String> = source_types.iter().map(|s| s.to_string()).collect();
    let rows: Vec<(Uuid, Decimal, Decimal)> = sqlx::query_as(
        "SELECT source_id, total, open FROM accounting.source_balances
          WHERE company_id = $1 AND source_type = ANY($2) AND source_id = ANY($3)",
    )
    .bind(company_id)
    .bind(&types)
    .bind(ids)
    .fetch_all(&mut *conn)
    .await?;
    let mut out = HashMap::new();
    for (id, total, open) in rows {
        if total.is_zero() {
            continue;
        }
        let state = if open.is_zero() {
            "paid"
        } else if open == total {
            "not_paid"
        } else {
            "partial"
        };
        let mut amount_due = open.abs();
        amount_due.rescale(2);
        out.insert(id, Settlement { amount_due, state });
    }
    Ok(out)
}

/// Checks a payment state filter.
pub(crate) fn check_state(state: &str) -> AppResult<()> {
    if STATES.contains(&state) {
        Ok(())
    } else {
        Err(AppError::Validation(format!(
            "payment_state must be one of {}",
            STATES.join(", ")
        )))
    }
}

/// Appends ` AND <id_column> IN (...)`: the documents of the source types in the given payment
/// state. The state must have been checked.
pub(crate) fn push_filter(
    qb: &mut QueryBuilder<Postgres>,
    company_id: Uuid,
    id_column: &str,
    source_types: &[&str],
    state: &str,
) {
    let types: Vec<String> = source_types.iter().map(|s| s.to_string()).collect();
    let condition = match state {
        "paid" => "open = 0",
        "partial" => "open <> 0 AND open <> total",
        "not_paid_or_partial" => "open <> 0",
        _ => "open = total",
    };
    qb.push(" AND ")
        .push(id_column)
        .push(" IN (SELECT source_id FROM accounting.source_balances WHERE company_id = ")
        .push_bind(company_id)
        .push(" AND source_type = ANY(")
        .push_bind(types)
        .push(") AND total <> 0 AND ")
        .push(condition)
        .push(")");
}
