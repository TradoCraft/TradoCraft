//! Backfill of automatic posting (ADR 0129, phase L2): posts the documents that were booked while
//! automatic posting was off, so the ledger shows them as if it had been on. It runs while the
//! switch is on, in one transaction: either every document is posted or none is, and an error
//! names the document that could not be posted. A dry run does the same and rolls back.
//!
//! Each document is posted by the rule that posts it when it is booked, dated as that rule dates
//! it, and only when it has no entry yet, so the backfill can run again and a document posted when
//! it was booked is left alone. The documents go in this order:
//!
//! 1. customer invoices and credit notes, oldest first;
//! 2. goods receipts, oldest first, except a receipt of a purchase order with an invoice whose
//!    approval entry is outstanding: that approval took the receipt's units to stock because the
//!    receipt was not posted, and the receipt then stays unposted, as it was;
//! 3. the stock: the opening values of the average cost, then the shipped delivery notes,
//!    completed production orders, posted stock counts and moves made on their own, in the order
//!    their last move was made;
//! 4. approved supplier invoices without an outstanding approval entry, in the order they were
//!    approved, after the receipts they clear;
//! 5. the revaluations booked on supplier invoice lines that were replaced or deleted since and
//!    that no invoice entry took, in one entry of the company;
//! 6. costs of supplier invoices spread over goods receipts (ADR 0148), in the order they were
//!    spread, dated on that day. One whose invoice or credit note has no outstanding entry on the
//!    expense account is left out and named in the report: it is posted by hand.
//!
//! A reversal of a goods receipt move whose accounts are not known (the receipt was posted to
//! several stock accounts before each move kept its accounts) is left out: it is posted by hand.

use std::collections::BTreeMap;

use axum::extract::State;
use axum::Json;
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgConnection};
use tradocraft_accounting as accounting;
use tradocraft_core::{audit, AppError, AppResult, AppState, CurrentUser, Permission};
use utoipa::ToSchema;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use uuid::Uuid;

use crate::landed_costs::Posted;

type ErrorBody = tradocraft_core::error::ErrorBody;

/// What to backfill.
#[derive(Debug, Default, Deserialize, ToSchema)]
pub struct BackfillInput {
    /// Post everything and roll it back, to see what would be posted and whether anything blocks.
    #[serde(default)]
    pub dry_run: bool,
}

/// The documents of one kind the backfill looked at.
#[derive(Debug, Serialize, ToSchema)]
pub struct BackfillKind {
    /// The source of their entries, such as `customer_invoice` or `stock_move`.
    pub source_type: String,
    /// Documents that had no entry.
    pub documents: i64,
    /// Entries written for them (a document worth nothing writes none).
    pub entries: i64,
}

/// A document the backfill cannot post, which is booked by hand.
#[derive(Debug, Serialize, ToSchema)]
pub struct BackfillBlocked {
    /// The document itself: of a landed cost, its id.
    pub id: Uuid,
    /// The source its entry would have, such as `landed_cost`.
    pub source_type: String,
    /// The document, such as the description of the landed cost.
    pub label: String,
    /// The number of the document whose entry is missing: an accountant reversed it, or it is on
    /// another account.
    pub blocked_by: String,
}

/// What the backfill posted, or would post in a dry run.
#[derive(Debug, Serialize, ToSchema)]
pub struct BackfillReport {
    pub dry_run: bool,
    /// Per kind of document, in the order they were posted; kinds without documents are left out.
    pub kinds: Vec<BackfillKind>,
    /// What was left out and has to be booked by hand.
    pub blocked: Vec<BackfillBlocked>,
    /// All entries written.
    pub entries: i64,
}

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new().routes(routes!(backfill))
}

/// Posts the documents booked while automatic posting was off (ADR 0129).
///
/// Needs `accounting.admin` and automatic posting on.
/// All or nothing: a document that cannot be posted fails the whole run with an error naming it.
/// The exception is a landed cost whose invoice or credit note is not in the ledger on the expense
/// account: the run leaves it out, posts the rest and names it in `blocked`, to be booked by hand.
#[utoipa::path(post, path = "/accounting/backfill", tag = "accounting", request_body = BackfillInput,
    responses((status = 200, body = BackfillReport), (status = 403, body = ErrorBody),
        (status = 409, body = ErrorBody), (status = 422, body = ErrorBody)))]
async fn backfill(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(input): Json<BackfillInput>,
) -> AppResult<Json<BackfillReport>> {
    user.require(Permission::AccountingAdmin)?;
    let mut tx = state.db.begin().await?;
    // One backfill at a time per company.
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1, 0))")
        .bind(format!("accounting.backfill:{}", user.company_id))
        .execute(&mut *tx)
        .await?;
    if !accounting::posting_active(&mut tx, user.company_id).await? {
        return Err(AppError::Validation(
            "automatic posting is off: turn it on in the accounting settings before posting earlier documents"
                .into(),
        ));
    }
    let report = run(&mut tx, &user, input.dry_run).await?;
    if input.dry_run {
        tx.rollback().await?;
    } else {
        audit::record(
            &mut tx,
            &user,
            "accounting_settings",
            user.company_id,
            "backfilled",
            serde_json::json!({ "entries": report.entries }),
        )
        .await?;
        tx.commit().await?;
    }
    Ok(Json(report))
}

/// Adds the document to an error, so the administrator knows what to fix.
/// Whether a goods receipt still has no entry and no approval of its order's invoices took its
/// units to stock (an approval with outstanding entries books unposted receipts to stock).
async fn receipt_still_unposted(
    conn: &mut PgConnection,
    company_id: Uuid,
    id: Uuid,
) -> AppResult<bool> {
    Ok(sqlx::query_scalar(
        "SELECT NOT EXISTS (
                    SELECT 1 FROM accounting.journal_entries e
                     WHERE e.company_id = gr.company_id AND e.source_type = 'goods_receipt'
                       AND e.source_id = gr.id)
                AND NOT EXISTS (
                    SELECT 1 FROM finance.supplier_invoices i
                     WHERE i.company_id = gr.company_id
                       AND i.purchase_order_id = gr.purchase_order_id
                       AND (SELECT count(*) FILTER (WHERE e.purpose LIKE 'approval %')
                                 - count(*) FILTER (WHERE e.purpose LIKE 'withdrawal %')
                              FROM accounting.journal_entries e
                             WHERE e.company_id = i.company_id
                               AND e.source_type = 'supplier_invoice'
                               AND e.source_id = i.id) > 0)
           FROM purchasing.goods_receipts gr
          WHERE gr.company_id = $1 AND gr.id = $2",
    )
    .bind(company_id)
    .bind(id)
    .fetch_one(conn)
    .await?)
}

fn in_document(e: AppError, what: &str) -> AppError {
    match e {
        AppError::Validation(m) => AppError::Validation(format!("{what}: {m}")),
        AppError::Conflict(m) => AppError::Conflict(format!("{what}: {m}")),
        AppError::ConflictCode(c, m) => AppError::ConflictCode(c, format!("{what}: {m}")),
        other => other,
    }
}

#[derive(FromRow)]
struct Document {
    kind: String,
    id: Uuid,
    label: String,
    day: Option<NaiveDate>,
}

/// Posts what has no entry, in the order of the module doc.
pub async fn run(
    conn: &mut PgConnection,
    user: &CurrentUser,
    dry_run: bool,
) -> AppResult<BackfillReport> {
    let company_id = user.company_id;
    let mut documents: BTreeMap<String, i64> = BTreeMap::new();
    let mut order: Vec<String> = Vec::new();
    let mut seen = |kind: &str| {
        if !order.iter().any(|k| k == kind) {
            order.push(kind.to_string());
        }
        *documents.entry(kind.to_string()).or_default() += 1;
    };

    let customer: Vec<Document> = sqlx::query_as(
        "SELECT CASE d.kind WHEN 'invoice' THEN 'customer_invoice' ELSE 'customer_credit_note' END
                    AS kind,
                d.id, d.number AS label, NULL::date AS day
           FROM finance.customer_documents d
          WHERE d.company_id = $1 AND d.status = 'posted' AND NOT d.is_legacy
            AND NOT EXISTS (
                SELECT 1 FROM accounting.journal_entries e
                 WHERE e.company_id = d.company_id AND e.source_id = d.id
                   AND e.source_type IN ('customer_invoice', 'customer_credit_note'))
          ORDER BY d.posted_at, d.id",
    )
    .bind(company_id)
    .fetch_all(&mut *conn)
    .await?;
    for d in customer {
        seen(&d.kind);
        crate::ledger::post_customer_document(&mut *conn, user, d.id)
            .await
            .map_err(|e| in_document(e, &format!("customer document {}", d.label)))?;
    }

    let receipts: Vec<Document> = sqlx::query_as(
        "SELECT 'goods_receipt' AS kind, gr.id, gr.number AS label, NULL::date AS day
           FROM purchasing.goods_receipts gr
          WHERE gr.company_id = $1
            AND NOT EXISTS (
                SELECT 1 FROM accounting.journal_entries e
                 WHERE e.company_id = gr.company_id AND e.source_type = 'goods_receipt'
                   AND e.source_id = gr.id)
            AND NOT EXISTS (
                SELECT 1 FROM finance.supplier_invoices i
                 WHERE i.company_id = gr.company_id AND i.purchase_order_id = gr.purchase_order_id
                   AND (SELECT count(*) FILTER (WHERE e.purpose LIKE 'approval %')
                             - count(*) FILTER (WHERE e.purpose LIKE 'withdrawal %')
                          FROM accounting.journal_entries e
                         WHERE e.company_id = i.company_id AND e.source_type = 'supplier_invoice'
                           AND e.source_id = i.id) > 0)
          ORDER BY gr.created_at, gr.id",
    )
    .bind(company_id)
    .fetch_all(&mut *conn)
    .await?;
    for d in receipts {
        // As an approval does, under the lock of the order: an approval of its invoice that
        // committed since the receipts were read took the units to stock, and one that waits on
        // the lock sees this entry.
        let order: Uuid = sqlx::query_scalar(
            "SELECT purchase_order_id FROM purchasing.goods_receipts WHERE company_id = $1 AND id = $2",
        )
        .bind(company_id)
        .bind(d.id)
        .fetch_one(&mut *conn)
        .await?;
        tradocraft_purchasing::orders::lock(&mut *conn, company_id, order).await?;
        if !receipt_still_unposted(&mut *conn, company_id, d.id).await? {
            continue;
        }
        seen(&d.kind);
        tradocraft_purchasing::ledger::post_goods_receipt(&mut *conn, user, d.id)
            .await
            .map_err(|e| in_document(e, &format!("goods receipt {}", d.label)))?;
    }

    let opening_values: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM inventory.cost_adjustments
                         WHERE company_id = $1 AND reason = 'opening' AND amount <> 0)
            AND NOT EXISTS (SELECT 1 FROM accounting.journal_entries
                             WHERE company_id = $1 AND source_type = $2 AND source_id = $1)",
    )
    .bind(company_id)
    .bind(tradocraft_inventory::posting::OPENING_VALUE_SOURCE)
    .fetch_one(&mut *conn)
    .await?;
    if opening_values {
        seen(tradocraft_inventory::posting::OPENING_VALUE_SOURCE);
        tradocraft_inventory::posting::post_opening_values(&mut *conn, user)
            .await
            .map_err(|e| in_document(e, "opening stock value"))?;
    }

    // The stock documents, each with the day and the `seq` of its last move.
    let stock: Vec<Document> = sqlx::query_as(
        "WITH units AS (
             SELECT 'delivery_note' AS kind, m.reference_id AS id, n.number AS label,
                    max(m.seq) AS last_seq, max(m.occurred_at) AS last_at
               FROM inventory.stock_moves m
               JOIN delivery.delivery_notes n ON n.id = m.reference_id
              WHERE m.company_id = $1 AND m.reference_type = 'delivery_note'
              GROUP BY m.reference_id, n.number
             UNION ALL
             SELECT 'production_order', m.reference_id, o.number, max(m.seq), max(m.occurred_at)
               FROM inventory.stock_moves m
               JOIN production.production_orders o
                 ON o.id = m.reference_id AND o.status = 'completed'
              WHERE m.company_id = $1 AND m.reference_type = 'production_order'
              GROUP BY m.reference_id, o.number
             UNION ALL
             SELECT 'stock_count', m.reference_id, c.number, max(m.seq), max(m.occurred_at)
               FROM inventory.stock_moves m
               JOIN inventory.counts c ON c.id = m.reference_id AND c.status = 'posted'
              WHERE m.company_id = $1 AND m.reference_type = 'stock_count'
              GROUP BY m.reference_id, c.number
             UNION ALL
             SELECT 'stock_move', m.id, p.code || ' ' || m.reason, m.seq, m.occurred_at
               FROM inventory.stock_moves m
               JOIN products.products p ON p.id = m.product_id
              WHERE m.company_id = $1 AND m.kind <> 'transfer'
                AND (m.reference_type IS NULL
                     OR m.reference_type IN ('stock_move', 'sales_order_line', 'warehouse_transfer', 'serial_count')))
         SELECT u.kind, u.id, u.label, (u.last_at AT TIME ZONE 'UTC')::date AS day
           FROM units u
          WHERE NOT EXISTS (
                SELECT 1 FROM accounting.journal_entries e
                 WHERE e.company_id = $1 AND e.source_type = u.kind AND e.source_id = u.id)
          ORDER BY u.last_seq",
    )
    .bind(company_id)
    .fetch_all(&mut *conn)
    .await?;
    for d in stock {
        let day = d.day.unwrap_or_else(tradocraft_core::today);
        let posted = match d.kind.as_str() {
            "delivery_note" => {
                tradocraft_delivery::notes::post_shipment(&mut *conn, user, d.id, day).await
            }
            "production_order" => {
                tradocraft_production::complete::post_order(&mut *conn, user, d.id, day).await
            }
            "stock_count" => {
                tradocraft_inventory::posting::post_stock_count(&mut *conn, user, d.id, day).await
            }
            _ => {
                // A reversal posts only when the move it reverses was posted, as when it is made.
                let original: Option<Uuid> = sqlx::query_scalar(
                    "SELECT reversed_of FROM inventory.stock_moves WHERE company_id = $1 AND id = $2",
                )
                .bind(company_id)
                .bind(d.id)
                .fetch_one(&mut *conn)
                .await?;
                match original {
                    Some(original) => {
                        // A reversal of a receipt move whose accounts are not known is posted by
                        // hand (with automatic posting off when it is made).
                        if tradocraft_inventory::posting::reversal_needs_manual_posting(
                            &mut *conn, company_id, d.id,
                        )
                        .await?
                        {
                            continue;
                        }
                        match tradocraft_inventory::posting::post_reversal(
                            &mut *conn, user, d.id, original, day,
                        )
                        .await
                        {
                            Ok(false) => continue,
                            other => other.map(|_| ()),
                        }
                    }
                    None => {
                        tradocraft_inventory::posting::post_stock_move(&mut *conn, user, d.id, day)
                            .await
                    }
                }
            }
        };
        seen(&d.kind);
        posted.map_err(|e| in_document(e, &format!("{} {}", d.kind.replace('_', " "), d.label)))?;
    }

    let invoices: Vec<Document> = sqlx::query_as(
        "SELECT CASE i.kind WHEN 'credit_note' THEN 'supplier_credit_note'
                            ELSE 'supplier_invoice' END AS kind,
                i.id, i.number AS label, NULL::date AS day
           FROM finance.supplier_invoices i
          WHERE i.company_id = $1 AND i.status = 'approved'
            AND (SELECT count(*) FILTER (WHERE e.purpose LIKE 'approval %')
                      - count(*) FILTER (WHERE e.purpose LIKE 'withdrawal %')
                   FROM accounting.journal_entries e
                  WHERE e.company_id = i.company_id
                    AND e.source_type = CASE i.kind WHEN 'credit_note' THEN 'supplier_credit_note'
                                                    ELSE 'supplier_invoice' END
                    AND e.source_id = i.id) = 0
          ORDER BY i.approved_at, i.id",
    )
    .bind(company_id)
    .fetch_all(&mut *conn)
    .await?;
    for d in invoices {
        if crate::invoices::post_unposted_approval(&mut *conn, user, d.id)
            .await
            .map_err(|e| in_document(e, &format!("{} {}", d.kind.replace('_', " "), d.label)))?
        {
            seen(&d.kind);
        }
    }

    // Revaluations of invoice lines replaced or deleted since, which no invoice entry takes.
    if crate::ledger::post_replaced_line_revaluations(&mut *conn, user)
        .await
        .map_err(|e| in_document(e, "revaluations of replaced invoice lines"))?
    {
        seen(crate::ledger::REPLACED_LINES_SOURCE);
    }

    let mut blocked: Vec<BackfillBlocked> = Vec::new();
    for (id, label, day) in crate::landed_costs::unposted(&mut *conn, company_id).await? {
        let posted = crate::landed_costs::post_unposted(&mut *conn, user, id, day)
            .await
            .map_err(|e| in_document(e, &format!("landed cost {label}")))?;
        match posted {
            Posted::As(kind) => seen(kind),
            Posted::BlockedBy(blocked_by) => blocked.push(BackfillBlocked {
                id,
                source_type: crate::landed_costs::SOURCE.into(),
                label,
                blocked_by,
            }),
            Posted::Nothing => {}
        }
    }

    // The entries this transaction wrote, per source.
    let written: Vec<(String, i64)> = sqlx::query_as(
        "SELECT source_type, count(*) FROM accounting.journal_entries
          WHERE company_id = $1 AND created_at = now() AND source_type IS NOT NULL
          GROUP BY source_type",
    )
    .bind(company_id)
    .fetch_all(&mut *conn)
    .await?;
    let written: BTreeMap<String, i64> = written.into_iter().collect();
    let kinds: Vec<BackfillKind> = order
        .into_iter()
        .map(|kind| BackfillKind {
            documents: documents[&kind],
            entries: written.get(&kind).copied().unwrap_or_default(),
            source_type: kind,
        })
        .collect();
    // Credit notes and invoices that both reached the ledger without being matched.
    crate::ledger::match_open_credit_notes(conn, user).await?;
    let entries = kinds.iter().map(|k| k.entries).sum();
    Ok(BackfillReport {
        dry_run,
        kinds,
        blocked,
        entries,
    })
}
