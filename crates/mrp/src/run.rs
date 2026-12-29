//! A planning run: loads what is needed and what is there, plans it with [`crate::engine`] and
//! keeps the proposals (ADR 0091). One transaction: a run that fails leaves the open proposals as
//! they were.

use std::collections::{BTreeSet, HashMap, HashSet};

use chrono::{Datelike, Days, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::Deserialize;
use sqlx::{Connection, FromRow, PgConnection, PgPool};
use tradocraft_core::{audit, new_id, numbering, AppError, AppResult, CurrentUser};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::engine::{
    plan, BomUse, Flow, Item, OpenOrder, Peg, PegKind, PlanError, Proposal, ProposalKind, Reason,
    RoutingOp, Settings, Supply, TargetOrderKind, DEFAULT_RESCHEDULE_TOLERANCE_DAYS,
};
use crate::schedule::{hold_claim, zone};
use tradocraft_production::schedule::Calendar;
use tradocraft_purchasing::suppliers::{
    load_calendars as load_supplier_calendars, SupplierCalendar,
};

/// The longest horizon of a run.
pub const MAX_HORIZON_DAYS: i32 = 730;
/// The horizon when none is asked for.
pub const DEFAULT_HORIZON_DAYS: i32 = 90;

/// How much of the company's plan to rebuild.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum RunMode {
    #[default]
    Regenerative,
    NetChange,
}

impl RunMode {
    fn as_str(self) -> &'static str {
        match self {
            Self::Regenerative => "regenerative",
            Self::NetChange => "net_change",
        }
    }
}

/// What a run made.
#[derive(Debug, Clone)]
pub struct RunOutcome {
    pub id: Uuid,
    pub number: String,
    pub planned_on: NaiveDate,
    pub horizon_days: i32,
    pub proposals: usize,
}

#[derive(FromRow)]
struct OrderDemand {
    order_id: Uuid,
    number: String,
    product_id: Uuid,
    due: NaiveDate,
    open_qty: Decimal,
}

#[derive(FromRow)]
struct PoReceipt {
    id: Uuid,
    number: String,
    status: String,
    product_id: Uuid,
    due: Option<NaiveDate>,
    open_qty: Decimal,
    po_line_count: i64,
}

#[derive(FromRow)]
struct OpenBuild {
    id: Uuid,
    number: String,
    status: String,
    product_id: Uuid,
    quantity: Decimal,
    ready: Option<NaiveDate>,
}

#[derive(FromRow)]
struct BuildComponent {
    id: Uuid,
    number: String,
    product_id: Uuid,
    remaining: Decimal,
    /// The day the order's work starts, when it is known.
    needed: Option<NaiveDate>,
}

#[derive(FromRow)]
struct Preferred {
    product_id: Uuid,
    supplier_id: Uuid,
    moq: Decimal,
    lead_time_days: i32,
    order_multiple: Option<Decimal>,
}

#[derive(FromRow)]
struct ProductInfo {
    id: Uuid,
    code: String,
    product_type: String,
    lead_time_days: Option<i32>,
    reorder_min: Option<Decimal>,
    reorder_max: Option<Decimal>,
    safety_stock: Option<Decimal>,
    order_multiple: Option<Decimal>,
}

fn peg(kind: PegKind, id: Uuid, number: &str, quantity: Decimal) -> Peg {
    Peg {
        kind,
        id: Some(id),
        number: number.to_string(),
        quantity,
    }
}

/// The name of the lock that serialises everything that changes the proposals of a company: a run
/// (which replaces the open ones), converting a proposal and dismissing one.
fn lock_name(company: Uuid) -> String {
    format!("mrp:{company}")
}

/// Takes the company's planning lock for the rest of the transaction. A conversion or a dismissal
/// calls this first: it waits for a run in progress and then finds its proposal superseded, and a
/// run waits for it and then sees the order it made.
pub(crate) async fn lock_company(conn: &mut PgConnection, company: Uuid) -> AppResult<()> {
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1, 0))")
        .bind(lock_name(company))
        .execute(conn)
        .await?;
    Ok(())
}

/// Runs the planning for a company: alone (a second run, a conversion and a dismissal of the same
/// company wait for it, other companies do not) and on one snapshot of the data, so that the
/// demand, the supply and the stock it reads belong together.
///
/// The lock is a session lock taken on a connection of its own *before* the transaction starts: a
/// snapshot is fixed by the first statement of a repeatable-read transaction, so a lock taken
/// inside it would be waited for with a snapshot that does not yet show what the holder commits.
/// The work runs in a task of its own so that a client that goes away cannot leave the lock held.
pub async fn run_locked(
    pool: &PgPool,
    user: &CurrentUser,
    horizon_days: i32,
    mode: RunMode,
) -> AppResult<RunOutcome> {
    let planner = Planner::User(user.clone());
    plan_company(pool, planner, horizon_days, mode).await
}

/// The same run by the worker, with nobody behind it (ADR 0108): a net change.
pub(crate) async fn run_automatic(
    pool: &PgPool,
    company: Uuid,
    horizon_days: i32,
    claim: Uuid,
) -> AppResult<RunOutcome> {
    let planner = Planner::Worker { company, claim };
    plan_company(pool, planner, horizon_days, RunMode::NetChange).await
}

/// Who runs the planning.
enum Planner {
    User(CurrentUser),
    /// With its claim on the schedule: the run counts only while it holds that.
    Worker {
        company: Uuid,
        claim: Uuid,
    },
}

impl Planner {
    fn company(&self) -> Uuid {
        match self {
            Self::User(u) => u.company_id,
            Self::Worker { company, .. } => *company,
        }
    }
}

async fn plan_company(
    pool: &PgPool,
    planner: Planner,
    horizon_days: i32,
    mode: RunMode,
) -> AppResult<RunOutcome> {
    check_horizon(horizon_days)?;
    let pool = pool.clone();
    tokio::spawn(async move {
        let key = lock_name(planner.company());
        let mut conn = pool.acquire().await?;
        sqlx::query("SELECT pg_advisory_lock(hashtextextended($1, 0))")
            .bind(&key)
            .execute(&mut *conn)
            .await?;
        let result = async {
            // After the wait: the day it is for the company when the planning starts.
            let tz = zone(&mut conn, planner.company()).await?;
            let today = Utc::now().with_timezone(&tz).date_naive();
            let mut tx = conn.begin().await?;
            sqlx::query("SET TRANSACTION ISOLATION LEVEL REPEATABLE READ")
                .execute(&mut *tx)
                .await?;
            let outcome = run(&mut tx, &planner, horizon_days, mode, today).await?;
            if let Planner::Worker { company, claim } = planner {
                // In a transaction of its own: this one reads the schedule as it was when the
                // planning started. The lock keeps the claim from being taken until the commit.
                let mut held = pool.begin().await?;
                if !hold_claim(&mut held, company, claim).await? {
                    return Err(AppError::Conflict(
                        "another worker took over this planning run".into(),
                    ));
                }
                tx.commit().await?;
                held.rollback().await?;
            } else {
                tx.commit().await?;
            }
            Ok::<_, AppError>(outcome)
        }
        .await;
        let unlocked = sqlx::query("SELECT pg_advisory_unlock(hashtextextended($1, 0))")
            .bind(&key)
            .execute(&mut *conn)
            .await;
        if unlocked.is_err() {
            // Closing the session releases the lock; the connection is not given back to the pool.
            let _ = conn.detach().close().await;
        }
        result
    })
    .await
    .map_err(|e| AppError::Internal(e.into()))?
}

pub(crate) fn check_horizon(horizon_days: i32) -> AppResult<()> {
    if !(1..=MAX_HORIZON_DAYS).contains(&horizon_days) {
        return Err(AppError::Validation(format!(
            "the horizon must be between 1 and {MAX_HORIZON_DAYS} days"
        )));
    }
    Ok(())
}

/// Return None when the whole plan must be rebuilt. A matching baseline and no dirty
/// products gives an empty scope, which skips the input loaders and engine.
async fn planning_scope(
    conn: &mut PgConnection,
    company: Uuid,
    today: NaiveDate,
    horizon_days: i32,
    mode: RunMode,
) -> AppResult<Option<Vec<Uuid>>> {
    if mode == RunMode::Regenerative {
        return Ok(None);
    }
    let baseline: Option<(NaiveDate, i32, Option<String>)> = sqlx::query_as(
        "SELECT planned_on, horizon_days,
                CASE WHEN input_server_started_at = pg_postmaster_start_time()
                     THEN input_snapshot::text END
         FROM mrp.runs
         WHERE company_id = $1 AND mode IS NOT NULL ORDER BY created_at DESC, id DESC LIMIT 1",
    )
    .bind(company)
    .fetch_optional(&mut *conn)
    .await?;
    // Snapshot transaction IDs are local to the database cluster. A server restart
    // also covers a restore into a new cluster, where the old IDs cannot be compared.
    let snapshot = match baseline {
        Some((date, horizon, Some(snapshot))) if date == today && horizon == horizon_days => {
            snapshot
        }
        _ => return Ok(None),
    };
    let dirty: Vec<Option<Uuid>> = sqlx::query_scalar(
        "SELECT product_id FROM mrp.dirty_products WHERE company_id = $1
         UNION
         SELECT product_id FROM mrp.shared_dirty_products
         WHERE server_started_at = pg_postmaster_start_time()
           AND marked_by_xact >= pg_snapshot_xmin($2::text::pg_snapshot)
           AND NOT pg_visible_in_snapshot(marked_by_xact, $2::text::pg_snapshot)",
    )
    .bind(company)
    .bind(snapshot)
    .fetch_all(&mut *conn)
    .await?;
    let Some(dirty) = dirty.into_iter().collect::<Option<Vec<_>>>() else {
        return Ok(None);
    };
    if dirty.is_empty() {
        return Ok(Some(dirty));
    }

    // Follow BOM and PO dependencies together to a fixed point. Each open PO is
    // represented as a star so rescheduling can still consider all its open lines.
    Ok(Some(
        sqlx::query_scalar(
            "WITH RECURSIVE links (source, target) AS (
                 SELECT b.product_id, l.component_product_id
                 FROM engineering.boms b
                 JOIN engineering.bom_lines l ON l.bom_id = b.id
                 JOIN products.products p ON p.id = b.product_id
                 WHERE b.status = 'active' AND p.product_type IN ('manufactured', 'configurable')
                 UNION ALL
                 SELECT l.product_id,
                        first_value(l.product_id) OVER (PARTITION BY po.id ORDER BY l.product_id)
                 FROM purchasing.purchase_orders po
                 JOIN purchasing.purchase_order_lines l ON l.purchase_order_id = po.id
                 WHERE po.company_id = $1 AND po.status IN ('approved', 'sent', 'partially_received')
                   AND l.quantity > l.quantity_received
             ), edges AS (
                 SELECT source, target FROM links WHERE source <> target
                 UNION
                 SELECT target, source FROM links WHERE source <> target
             ), scope (product_id) AS (
                 SELECT unnest($2::uuid[])
                 UNION
                 SELECT e.target FROM scope s JOIN edges e ON e.source = s.product_id
             )
             SELECT product_id FROM scope",
        )
        .bind(company)
        .bind(&dirty)
        .fetch_all(conn)
        .await?,
    ))
}

/// Runs the planning and keeps its proposals. The open proposals of earlier runs are replaced
/// (marked `superseded`); the converted and dismissed ones stay as they were. The caller holds the
/// company's lock ([`plan_company`]).
async fn run(
    conn: &mut PgConnection,
    planner: &Planner,
    horizon_days: i32,
    mode: RunMode,
    today: NaiveDate,
) -> AppResult<RunOutcome> {
    let company = planner.company();
    let scope = planning_scope(conn, company, today, horizon_days, mode).await?;
    let no_op = scope.as_ref().is_some_and(Vec::is_empty);
    let proposals = if no_op {
        Vec::new()
    } else {
        calculate(conn, company, today, horizon_days, scope.as_deref()).await?
    };

    // Keep the result.
    if !no_op {
        sqlx::query(
            "UPDATE mrp.proposals SET status = 'superseded'
             WHERE company_id = $1 AND status = 'open'
               AND ($2::uuid[] IS NULL OR product_id = ANY($2))",
        )
        .bind(company)
        .bind(scope.as_deref())
        .execute(&mut *conn)
        .await?;
        // This transaction can delete only rows visible to its planning snapshot.
        sqlx::query("DELETE FROM mrp.dirty_products WHERE company_id = $1")
            .bind(company)
            .execute(&mut *conn)
            .await?;
    }
    let year = today.year();
    let seq = numbering::next_number(&mut *conn, company, "MRP", year).await?;
    let number = format!("MRP{year}-{seq:05}");
    let run_id = new_id();
    sqlx::query(
        "INSERT INTO mrp.runs (id, company_id, number, planned_on, horizon_days, run_by, proposals,
                               mode, input_snapshot, input_server_started_at)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, pg_current_snapshot(), pg_postmaster_start_time())",
    )
    .bind(run_id)
    .bind(company)
    .bind(&number)
    .bind(today)
    .bind(horizon_days)
    .bind(match planner {
        Planner::User(u) => Some(u.user_id),
        Planner::Worker { .. } => None,
    })
    .bind(proposals.len() as i32)
    .bind(mode.as_str())
    .execute(&mut *conn)
    .await?;
    for p in &proposals {
        insert_proposal(conn, company, run_id, p).await?;
    }
    let data = serde_json::json!({
        "number": number, "horizon_days": horizon_days, "proposals": proposals.len(),
        "mode": mode.as_str(), "regenerative": scope.is_none(), "no_op": no_op,
    });
    match planner {
        Planner::User(u) => audit::record(conn, u, "mrp_run", run_id, "run", data).await?,
        Planner::Worker { .. } => {
            audit::record_system(conn, company, "mrp_run", run_id, "run", data).await?
        }
    }
    Ok(RunOutcome {
        id: run_id,
        number,
        planned_on: today,
        horizon_days,
        proposals: proposals.len(),
    })
}

async fn calculate(
    conn: &mut PgConnection,
    company: Uuid,
    today: NaiveDate,
    horizon_days: i32,
    scope: Option<&[Uuid]>,
) -> AppResult<Vec<Proposal>> {
    let horizon_end = today
        .checked_add_days(Days::new(horizon_days as u64))
        .unwrap_or(today);

    // What customers still wait for: the lines of the confirmed revision of an order that is
    // being worked on, less what has shipped, due on the line's delivery date, else the order's
    // promised date, else the order date (ADR 0107).
    let demand: Vec<OrderDemand> = sqlx::query_as(
        "SELECT o.id AS order_id, o.number, l.product_id,
                COALESCE(l.delivery_date, o.promised_date, o.order_date) AS due,
                l.quantity - COALESCE(sh.q, 0) AS open_qty
         FROM sales.orders o
         JOIN sales.order_lines l
           ON l.order_id = o.id AND l.revision = COALESCE(o.confirmed_revision, o.current_revision)
         LEFT JOIN LATERAL (
             SELECT sum(dl.quantity) AS q
             FROM delivery.delivery_note_lines dl
             JOIN delivery.delivery_notes n ON n.id = dl.delivery_note_id AND n.status = 'shipped'
             WHERE dl.order_line_id = l.id
         ) sh ON true
         WHERE o.company_id = $1 AND l.product_id IS NOT NULL
           AND o.status IN ('confirmed', 'in_planning', 'planned', 'in_production',
                            'ready_for_shipping', 'partially_shipped')
           AND l.quantity - COALESCE(sh.q, 0) > 0
           AND ($2::uuid[] IS NULL OR l.product_id = ANY($2))",
    )
    .bind(company)
    .bind(scope)
    .fetch_all(&mut *conn)
    .await?;
    // What suppliers still owe.
    let receipts: Vec<PoReceipt> = sqlx::query_as(
        "SELECT po.id, po.number, po.status, l.product_id, po.expected_delivery_date AS due,
                l.quantity - l.quantity_received AS open_qty,
                COUNT(*) OVER (PARTITION BY po.id) AS po_line_count
         FROM purchasing.purchase_orders po
         JOIN purchasing.purchase_order_lines l ON l.purchase_order_id = po.id
         WHERE po.company_id = $1 AND po.status IN ('approved', 'sent', 'partially_received')
           AND l.quantity - l.quantity_received > 0
           AND ($2::uuid[] IS NULL OR l.product_id = ANY($2))",
    )
    .bind(company)
    .bind(scope)
    .fetch_all(&mut *conn)
    .await?;
    // What is being built, and what it still takes from stock.
    let builds: Vec<OpenBuild> = sqlx::query_as(
        "SELECT id, number, status, product_id, quantity, planned_ready_date AS ready
         FROM production.production_orders
         WHERE company_id = $1 AND status IN ('released', 'in_progress')
           AND ($2::uuid[] IS NULL OR product_id = ANY($2))",
    )
    .bind(company)
    .bind(scope)
    .fetch_all(&mut *conn)
    .await?;
    let components: Vec<BuildComponent> = sqlx::query_as(
        "SELECT po.id, po.number, c.component_product_id AS product_id,
                c.required_quantity - c.consumed_quantity AS remaining,
                po.planned_start_date AS needed
         FROM production.order_components c
         JOIN production.production_orders po ON po.id = c.production_order_id
         WHERE po.company_id = $1 AND po.status IN ('released', 'in_progress')
           AND c.required_quantity - c.consumed_quantity > 0
           AND ($2::uuid[] IS NULL OR c.component_product_id = ANY($2))",
    )
    .bind(company)
    .bind(scope)
    .fetch_all(&mut *conn)
    .await?;

    let mut requirements: HashMap<Uuid, Vec<Flow>> = HashMap::new();
    let mut incoming: HashMap<Uuid, Vec<Flow>> = HashMap::new();
    for d in &demand {
        requirements.entry(d.product_id).or_default().push(Flow {
            date: d.due,
            quantity: d.open_qty,
            peg: peg(PegKind::SalesOrder, d.order_id, &d.number, d.open_qty),
            open_order: None,
        });
    }
    // What is expected on top of the orders: needed from the first day of its period.
    for f in crate::forecast::open(conn, company, today, horizon_end, scope).await? {
        let number = format!("{}/{}", f.period_start, f.period_end);
        requirements.entry(f.product_id).or_default().push(Flow {
            date: f.period_start,
            quantity: f.remaining,
            peg: peg(PegKind::Forecast, f.id, &number, f.remaining),
            open_order: None,
        });
    }
    for r in &receipts {
        incoming.entry(r.product_id).or_default().push(Flow {
            date: r.due.unwrap_or(today),
            quantity: r.open_qty,
            peg: peg(PegKind::PurchaseOrder, r.id, &r.number, r.open_qty),
            open_order: Some(OpenOrder {
                kind: TargetOrderKind::PurchaseOrder,
                id: r.id,
                number: r.number.clone(),
                status: r.status.clone(),
                current_date: r.due,
                po_line_count: usize::try_from(r.po_line_count).unwrap_or(1),
            }),
        });
    }
    for b in &builds {
        incoming.entry(b.product_id).or_default().push(Flow {
            date: b.ready.unwrap_or(today),
            quantity: b.quantity,
            peg: peg(PegKind::ProductionOrder, b.id, &b.number, b.quantity),
            open_order: Some(OpenOrder {
                kind: TargetOrderKind::ProductionOrder,
                id: b.id,
                number: b.number.clone(),
                status: b.status.clone(),
                current_date: b.ready,
                po_line_count: 1,
            }),
        });
    }
    for c in &components {
        // Reserved at release, but still in the warehouse until it is used: needed from the day the
        // work starts (today for an order that has no start day; a day gone by counts as today).
        requirements.entry(c.product_id).or_default().push(Flow {
            date: c.needed.unwrap_or(today),
            quantity: c.remaining,
            peg: peg(PegKind::ProductionOrder, c.id, &c.number, c.remaining),
            open_order: None,
        });
    }

    // The products to plan: everything with a requirement or a supply, everything that keeps a
    // stock level, and (below) whatever the built ones are made of.
    let mut frontier: Vec<Uuid> = requirements
        .keys()
        .chain(incoming.keys())
        .copied()
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let kept: Vec<Uuid> = sqlx::query_scalar(
        "SELECT id FROM products.products
         WHERE active AND product_type <> 'service'
           AND (COALESCE(safety_stock, 0) > 0 OR COALESCE(reorder_min, 0) > 0)
           AND ($1::uuid[] IS NULL OR id = ANY($1))",
    )
    .bind(scope)
    .fetch_all(&mut *conn)
    .await?;
    frontier.extend(kept);
    struct ActiveBom {
        id: Uuid,
        uses: Vec<BomUse>,
    }
    // One query per level of the bills of materials, not one per product.
    let mut seen: HashSet<Uuid> = HashSet::new();
    let mut infos: Vec<(ProductInfo, Option<ActiveBom>)> = Vec::new();
    loop {
        let batch: Vec<Uuid> = frontier.drain(..).filter(|p| seen.insert(*p)).collect();
        if batch.is_empty() {
            break;
        }
        let rows: Vec<ProductInfo> = sqlx::query_as(
            "SELECT id, code, product_type, lead_time_days, reorder_min, reorder_max,
                    safety_stock, order_multiple
             FROM products.products WHERE id = ANY($1)",
        )
        .bind(&batch)
        .fetch_all(&mut *conn)
        .await?;
        for info in rows {
            if info.product_type == "service" {
                continue;
            }
            let built = matches!(info.product_type.as_str(), "manufactured" | "configurable");
            let bom = if built {
                tradocraft_engineering::bom::active_bom_lines(&mut *conn, info.id)
                    .await?
                    .and_then(|(bom_id, _, lines)| (!lines.is_empty()).then_some((bom_id, lines)))
            } else {
                None
            };
            let uses = bom.map(|(id, lines)| {
                let uses = lines
                    .into_iter()
                    .map(|l| {
                        frontier.push(l.component_product_id);
                        BomUse {
                            component: l.component_product_id,
                            quantity: l.quantity,
                            scrap_percent: l.scrap_percent,
                        }
                    })
                    .collect::<Vec<_>>();
                ActiveBom { id, uses }
            });
            infos.push((info, uses));
        }
    }

    // Stock in the normal warehouses (reserved stock included: what is reserved is a requirement),
    // and what is on its way to one of them. A lot in quarantine is expected to be released; a blocked
    // one is not.
    let ids: Vec<Uuid> = infos.iter().map(|(i, _)| i.id).collect();
    let stock: Vec<(Uuid, Decimal)> = sqlx::query_as(
        "SELECT product_id, sum(quantity) FROM (
         SELECT b.product_id, b.quantity
         FROM inventory.stock_balances b
         JOIN inventory.locations l ON l.id = b.location_id AND l.kind = 'internal' AND l.active
         JOIN inventory.warehouses w ON w.id = l.warehouse_id AND w.active AND w.kind = 'warehouse'
         LEFT JOIN inventory.lots lot ON lot.id = b.lot_id
         WHERE b.company_id = $1 AND b.product_id = ANY($2) AND lot.status IS DISTINCT FROM 'blocked'
         UNION ALL
         SELECT l.product_id, l.quantity - l.received_quantity - l.returned_quantity - l.lost_quantity
         FROM inventory.transfer_lines l
         JOIN inventory.transfers t ON t.id = l.transfer_id AND t.status = 'in_transit'
         JOIN inventory.warehouses w ON w.id = t.to_warehouse_id AND w.active AND w.kind = 'warehouse'
         LEFT JOIN inventory.lots lot ON lot.id = l.lot_id
         WHERE l.company_id = $1 AND l.product_id = ANY($2) AND lot.status IS DISTINCT FROM 'blocked'
         ) s GROUP BY product_id",
    )
    .bind(company)
    .bind(&ids)
    .fetch_all(&mut *conn)
    .await?;
    let on_hand: HashMap<Uuid, Decimal> = stock.into_iter().collect();

    // The preferred supplier of everything that is bought, in one query. A deactivated supplier
    // is skipped: nothing can be ordered from it (`orders::create` refuses it), so the product is
    // planned as if it had no preferred supplier and the buyer picks one when converting.
    let bought: Vec<Uuid> = infos
        .iter()
        .filter(|(_, uses)| uses.is_none())
        .map(|(i, _)| i.id)
        .collect();
    let preferred: HashMap<Uuid, Preferred> = sqlx::query_as::<_, Preferred>(
        "SELECT DISTINCT ON (sp.product_id) sp.product_id, sp.supplier_id, sp.moq, sp.lead_time_days,
                sp.order_multiple
         FROM purchasing.supplier_products sp
         JOIN purchasing.suppliers s ON s.id = sp.supplier_id AND s.company_id = sp.company_id AND s.active
         WHERE sp.company_id = $1 AND sp.product_id = ANY($2) AND sp.is_preferred
         ORDER BY sp.product_id, sp.created_at, sp.id",
    )
    .bind(company)
    .bind(&bought)
    .fetch_all(&mut *conn)
    .await?
    .into_iter()
    .map(|p| (p.product_id, p))
    .collect();

    // Active BOM routings and their work-centre calendars (ADR 0104), in two batch queries.
    let bom_ids: Vec<Uuid> = infos
        .iter()
        .filter_map(|(_, bom)| bom.as_ref().map(|b| b.id))
        .collect();
    #[derive(FromRow)]
    struct RoutingRow {
        bom_id: Uuid,
        work_centre_id: Uuid,
        setup_minutes: i32,
        run_minutes_per_unit: Decimal,
    }
    let routing_rows: Vec<RoutingRow> = if bom_ids.is_empty() {
        Vec::new()
    } else {
        sqlx::query_as(
            "SELECT bom_id, work_centre_id, setup_minutes, run_minutes_per_unit
             FROM production.routing_operations
             WHERE company_id = $1 AND bom_id = ANY($2)
             ORDER BY bom_id, position",
        )
        .bind(company)
        .bind(&bom_ids)
        .fetch_all(&mut *conn)
        .await?
    };
    let wc_ids: Vec<Uuid> = routing_rows
        .iter()
        .map(|r| r.work_centre_id)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let cal_map = if wc_ids.is_empty() {
        HashMap::new()
    } else {
        tradocraft_production::work_centres::load_calendars(&mut *conn, company, &wc_ids, today)
            .await?
    };
    let mut calendars: Vec<Calendar> = Vec::new();
    let mut cal_idx: HashMap<Uuid, usize> = HashMap::new();
    for (wc_id, cal) in cal_map {
        cal_idx.insert(wc_id, calendars.len());
        calendars.push(cal);
    }
    let mut routings: HashMap<Uuid, Vec<RoutingOp>> = HashMap::new();
    for r in routing_rows {
        if let Some(&calendar) = cal_idx.get(&r.work_centre_id) {
            routings.entry(r.bom_id).or_default().push(RoutingOp {
                setup_minutes: r.setup_minutes,
                run_minutes_per_unit: r.run_minutes_per_unit,
                calendar,
            });
        }
    }

    let supplier_ids: Vec<Uuid> = preferred
        .values()
        .map(|p| p.supplier_id)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let sup_cal_map = load_supplier_calendars(&mut *conn, company, &supplier_ids, today).await?;
    let mut supplier_calendars: Vec<SupplierCalendar> = Vec::new();
    let mut sup_cal_idx: HashMap<Uuid, usize> = HashMap::new();
    for (sup_id, cal) in sup_cal_map {
        sup_cal_idx.insert(sup_id, supplier_calendars.len());
        supplier_calendars.push(cal);
    }

    let mut items: Vec<Item> = Vec::with_capacity(infos.len());
    for (info, bom) in infos {
        let (supply, lead, uses, routing) = match bom {
            Some(bom) => (
                Supply::Make,
                info.lead_time_days.unwrap_or(0),
                bom.uses,
                routings.remove(&bom.id).unwrap_or_default(),
            ),
            None => {
                let preferred = preferred.get(&info.id);
                // The supplier's lead time wins when it has one; else the product's.
                let lead = preferred
                    .map(|p| p.lead_time_days)
                    .filter(|d| *d > 0)
                    .or(info.lead_time_days)
                    .unwrap_or(0);
                (
                    Supply::Buy {
                        supplier_id: preferred.map(|p| p.supplier_id),
                        moq: preferred.map(|p| p.moq).unwrap_or(Decimal::ZERO),
                        calendar: preferred.and_then(|p| sup_cal_idx.get(&p.supplier_id).copied()),
                    },
                    lead,
                    Vec::new(),
                    Vec::new(),
                )
            }
        };
        let floor = info
            .safety_stock
            .unwrap_or(Decimal::ZERO)
            .max(info.reorder_min.unwrap_or(Decimal::ZERO));
        items.push(Item {
            product_id: info.id,
            code: info.code,
            supply,
            on_hand: on_hand.get(&info.id).copied().unwrap_or(Decimal::ZERO),
            floor,
            reorder_max: info.reorder_max,
            lead_days: i64::from(lead.max(0)),
            // The supplier's order multiple wins when it has one (ADR 0112); else the product's.
            multiple: preferred
                .get(&info.id)
                .and_then(|p| p.order_multiple)
                .or(info.order_multiple),
            bom: uses,
            routing,
            requirements: requirements.remove(&info.id).unwrap_or_default(),
            receipts: incoming.remove(&info.id).unwrap_or_default(),
        });
    }

    plan(
        items,
        &Settings {
            today,
            horizon_end,
            calendars,
            supplier_calendars,
            reschedule_tolerance_days: DEFAULT_RESCHEDULE_TOLERANCE_DAYS,
        },
    )
    .map_err(|err| match err {
        PlanError::BomCycle => AppError::Validation(
            "the bills of materials call each other; planning is not possible".into(),
        ),
        PlanError::Unschedulable { product_code } => AppError::Validation(format!(
            "product {product_code}: cannot schedule within its work-centre or supplier calendar"
        )),
    })
}

async fn insert_proposal(
    conn: &mut PgConnection,
    company: Uuid,
    run_id: Uuid,
    p: &Proposal,
) -> AppResult<()> {
    sqlx::query(
        "INSERT INTO mrp.proposals
            (id, company_id, run_id, product_id, kind, quantity, need_date, order_date, late,
             supplier_id, reason, pegging, target_kind, target_order_id, target_order_number,
             target_order_status, current_due_date)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17)",
    )
    .bind(new_id())
    .bind(company)
    .bind(run_id)
    .bind(p.product_id)
    .bind(match p.kind {
        ProposalKind::Purchase => "purchase",
        ProposalKind::Production => "production",
        ProposalKind::RescheduleIn => "reschedule_in",
        ProposalKind::RescheduleOut => "reschedule_out",
    })
    .bind(p.quantity)
    .bind(p.need_date)
    .bind(p.order_date)
    .bind(p.late)
    .bind(p.supplier_id)
    .bind(match p.reason {
        Reason::Demand => "demand",
        Reason::SafetyStock => "safety_stock",
    })
    .bind(serde_json::to_value(&p.pegging).map_err(|e| AppError::Internal(e.into()))?)
    .bind(p.target_kind.map(|k| match k {
        TargetOrderKind::PurchaseOrder => "purchase_order",
        TargetOrderKind::ProductionOrder => "production_order",
    }))
    .bind(p.target_order_id)
    .bind(&p.target_order_number)
    .bind(&p.target_order_status)
    .bind(p.current_date)
    .execute(conn)
    .await?;
    Ok(())
}
