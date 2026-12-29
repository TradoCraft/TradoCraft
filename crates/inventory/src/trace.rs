//! Where a lot or a serial number came from and where it went (ADR 0161): read from the stock
//! moves of production orders and from the genealogy of serial units (ADR 0011).

use std::collections::{BTreeMap, HashMap, HashSet};

use axum::extract::{Path, State};
use axum::Json;
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgConnection};
use tradocraft_core::{AppError, AppResult, AppState, CurrentUser, Permission};
use utoipa::ToSchema;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use uuid::Uuid;

type ErrorBody = tradocraft_core::error::ErrorBody;

/// The most lots and units followed in one direction. Beyond it the answer says it is cut off.
const MAX_ITEMS: usize = 2000;

/// How an item of a trace is connected to one that is a step closer to the start.
#[derive(Debug, Clone, Serialize, FromRow, ToSchema)]
pub struct StockTraceLink {
    /// The item a step closer to the start.
    pub item_id: Uuid,
    #[serde(skip)]
    far_id: Uuid,
    #[serde(skip)]
    far_kind: String,
    /// The production order that used the one to make the other. Empty for a unit that was built
    /// in with its serial number, and when the user may not see production orders.
    pub production_order_id: Option<Uuid>,
    pub production_order_number: Option<String>,
    /// How much of the component the production order used in all.
    #[schema(value_type = String)]
    pub quantity: Decimal,
    pub at: DateTime<Utc>,
    /// The component was taken out again: the trace does not go on from here.
    pub removed_at: Option<DateTime<Utc>>,
}

/// How goods came into stock or left it. Moves of one document are added up.
#[derive(Debug, Clone, Serialize, FromRow, ToSchema)]
pub struct StockTraceEvent {
    #[serde(skip)]
    item_id: Uuid,
    /// Out of stock; otherwise into stock.
    pub outgoing: bool,
    /// The reason of the stock move, such as purchase_receipt, shipment or scrap.
    pub reason: String,
    #[schema(value_type = String)]
    pub quantity: Decimal,
    /// The first move.
    pub at: DateTime<Utc>,
    /// goods_receipt | production_order | delivery_note | sales_order | stock_count | …
    pub document_type: Option<String>,
    pub document_id: Option<Uuid>,
    pub document_number: Option<String>,
    pub supplier_id: Option<Uuid>,
    pub supplier_name: Option<String>,
    pub customer_id: Option<Uuid>,
    pub customer_name: Option<String>,
    pub note: String,
}

/// A lot, a unit, or what a production order made of a product without lots or serial numbers.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct StockTraceItem {
    /// The lot or serial unit; for `untracked` the production order.
    pub id: Uuid,
    /// lot | serial | untracked (cannot be followed any further)
    pub kind: String,
    pub product_id: Uuid,
    pub product_code: String,
    pub product_name: String,
    pub unit: String,
    /// The lot or serial number.
    pub number: String,
    /// The quality of a lot (available | quarantine | blocked), or the status of a unit.
    pub status: String,
    /// Still in our warehouses, or on its way between them. Empty for `untracked`.
    #[schema(value_type = Option<String>)]
    pub on_hand: Option<Decimal>,
    /// The customer who has the unit.
    pub customer_id: Option<Uuid>,
    pub customer_name: Option<String>,
    /// Steps from the start of the trace.
    pub level: i32,
    pub links: Vec<StockTraceLink>,
    pub events: Vec<StockTraceEvent>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct StockTraceCustomer {
    pub id: Uuid,
    pub name: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct StockTrace {
    /// The lot or unit the trace is of, with everything that came in and went out.
    pub item: StockTraceItem,
    /// What it was made of, step by step.
    pub sources: Vec<StockTraceItem>,
    /// What it was used in, step by step.
    pub uses: Vec<StockTraceItem>,
    /// Who received it, or something it was used in. Units that came back are left out.
    pub customers: Vec<StockTraceCustomer>,
    /// How often these goods went out, shipped, for a repair or used by hand, without a customer
    /// being named.
    pub issues_without_customer: i64,
    /// Not everything is shown: there are more items than can be followed.
    pub truncated: bool,
    /// Numbers or names are left out that the user may not see.
    pub hidden: bool,
}

/// SQL: not a reversal of a move, and not reversed.
const STANDS: &str = "m.reversed_of IS NULL AND NOT EXISTS (SELECT 1 FROM inventory.stock_moves r
             WHERE r.company_id = m.company_id AND r.reversed_of = m.id)";

/// What the lots and units `$2` were made of. Units that were built in come from the genealogy:
/// the order alone does not say which of its units got which component.
async fn made_of(
    conn: &mut PgConnection,
    company_id: Uuid,
    ids: &[Uuid],
) -> AppResult<Vec<StockTraceLink>> {
    let mut links: Vec<StockTraceLink> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "WITH made AS (
             SELECT DISTINCT COALESCE(m.lot_id, m.serial_unit_id) AS item_id, m.reference_id
             FROM inventory.stock_moves m
             WHERE m.company_id = $1 AND (m.lot_id = ANY($2) OR m.serial_unit_id = ANY($2))
               AND m.reference_type = 'production_order' AND m.reason = 'production_output' AND {STANDS})
         SELECT made.item_id, m.lot_id AS far_id, 'lot' AS far_kind, po.id AS production_order_id,
                po.number AS production_order_number, sum(m.quantity) AS quantity,
                min(m.occurred_at) AS at, NULL::timestamptz AS removed_at
         FROM made
         JOIN inventory.stock_moves m ON m.reference_type = 'production_order' AND m.reference_id = made.reference_id
         JOIN production.production_orders po ON po.id = made.reference_id
         WHERE m.company_id = $1 AND m.reason = 'consumption' AND m.lot_id IS NOT NULL AND {STANDS}
         GROUP BY made.item_id, m.lot_id, po.id, po.number
         ORDER BY min(m.occurred_at), m.lot_id"
    )))
    .bind(company_id)
    .bind(ids)
    .fetch_all(&mut *conn)
    .await?;
    links.extend(genealogy(conn, company_id, ids, true).await?);
    Ok(links)
}

/// What the lots and units `$2` were used in.
async fn used_in(
    conn: &mut PgConnection,
    company_id: Uuid,
    ids: &[Uuid],
) -> AppResult<Vec<StockTraceLink>> {
    let mut links: Vec<StockTraceLink> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "WITH used AS (
             SELECT m.lot_id AS item_id, m.reference_id, sum(m.quantity) AS quantity
             FROM inventory.stock_moves m
             WHERE m.company_id = $1 AND m.lot_id = ANY($2)
               AND m.reference_type = 'production_order' AND m.reason = 'consumption' AND {STANDS}
             GROUP BY m.lot_id, m.reference_id)
         SELECT used.item_id, COALESCE(m.lot_id, m.serial_unit_id, po.id) AS far_id,
                CASE WHEN m.lot_id IS NOT NULL THEN 'lot' WHEN m.serial_unit_id IS NOT NULL THEN 'serial'
                     ELSE 'untracked' END AS far_kind,
                po.id AS production_order_id, po.number AS production_order_number, used.quantity,
                min(m.occurred_at) AS at, NULL::timestamptz AS removed_at
         FROM used
         JOIN inventory.stock_moves m ON m.reference_type = 'production_order' AND m.reference_id = used.reference_id
         JOIN production.production_orders po ON po.id = used.reference_id
         WHERE m.company_id = $1 AND m.reason = 'production_output' AND {STANDS}
         GROUP BY used.item_id, m.lot_id, m.serial_unit_id, po.id, po.number, used.quantity
         ORDER BY min(m.occurred_at), 2"
    )))
    .bind(company_id)
    .bind(ids)
    .fetch_all(&mut *conn)
    .await?;
    links.extend(genealogy(conn, company_id, ids, false).await?);
    Ok(links)
}

/// The components of the units `ids`, or the units they were built into.
async fn genealogy(
    conn: &mut PgConnection,
    company_id: Uuid,
    ids: &[Uuid],
    components: bool,
) -> AppResult<Vec<StockTraceLink>> {
    let (near, far) = if components {
        ("parent_id", "child_id")
    } else {
        ("child_id", "parent_id")
    };
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT c.{near} AS item_id, c.{far} AS far_id, 'serial' AS far_kind, NULL::uuid AS production_order_id,
                NULL::text AS production_order_number, 1::numeric AS quantity, c.added_at AS at, c.removed_at
         FROM engineering.serial_unit_components c
         JOIN engineering.serial_units u ON u.id = c.{far} AND u.company_id = $1
         WHERE c.{near} = ANY($2) ORDER BY c.added_at, c.id"
    )))
    .bind(company_id)
    .bind(ids)
    .fetch_all(conn)
    .await?)
}

/// One step of the trace: the items reached, in order, and how.
struct Reached {
    id: Uuid,
    kind: String,
    level: i32,
    links: Vec<StockTraceLink>,
}

/// Follows the links from `start`, breadth first. Every item is listed once, with all its links.
async fn follow(
    conn: &mut PgConnection,
    company_id: Uuid,
    start: Uuid,
    back: bool,
) -> AppResult<(Vec<Reached>, bool)> {
    let mut found: Vec<Reached> = Vec::new();
    let mut place: HashMap<Uuid, usize> = HashMap::new();
    let mut followed = HashSet::from([start]);
    let mut next = vec![start];
    let mut truncated = false;
    let mut level = 0;
    while !next.is_empty() {
        level += 1;
        let links = if back {
            made_of(&mut *conn, company_id, &next).await?
        } else {
            used_in(&mut *conn, company_id, &next).await?
        };
        next.clear();
        for link in links {
            // Rework: a lot that was used to make more of itself.
            if link.far_id == start {
                continue;
            }
            if !place.contains_key(&link.far_id) && found.len() == MAX_ITEMS {
                truncated = true;
                continue;
            }
            // A component that was taken out is shown, but what it is in or made of now has
            // nothing to do with this item.
            let go_on = link.removed_at.is_none() && link.far_kind != "untracked";
            if go_on && followed.insert(link.far_id) {
                next.push(link.far_id);
            }
            let at = *place.entry(link.far_id).or_insert_with(|| {
                found.push(Reached {
                    id: link.far_id,
                    kind: link.far_kind.clone(),
                    level,
                    links: Vec::new(),
                });
                found.len() - 1
            });
            found[at].links.push(link);
        }
    }
    Ok((found, truncated))
}

#[derive(FromRow)]
struct Head {
    id: Uuid,
    kind: String,
    product_id: Uuid,
    product_code: String,
    product_name: String,
    unit: String,
    number: String,
    status: String,
    on_hand: Option<Decimal>,
    customer_id: Option<Uuid>,
    customer_name: Option<String>,
}

/// What the lots, units and production orders `ids` are.
async fn heads(
    conn: &mut PgConnection,
    company_id: Uuid,
    ids: &[Uuid],
) -> AppResult<HashMap<Uuid, Head>> {
    let rows: Vec<Head> = sqlx::query_as(
        "SELECT l.id, 'lot' AS kind, l.product_id, p.code AS product_code, p.name AS product_name, p.unit,
                l.lot_number AS number, l.status,
                COALESCE((SELECT sum(b.quantity) FROM inventory.stock_balances b
                          JOIN inventory.locations loc ON loc.id = b.location_id AND loc.kind IN ('internal', 'transit')
                          WHERE b.company_id = l.company_id AND b.lot_id = l.id), 0) AS on_hand,
                NULL::uuid AS customer_id, NULL::text AS customer_name
         FROM inventory.lots l JOIN products.products p ON p.id = l.product_id
         WHERE l.company_id = $1 AND l.id = ANY($2)
         UNION ALL
         SELECT s.id, 'serial', s.product_id, p.code, p.name, p.unit, s.serial_number, s.status,
                COALESCE((SELECT CASE WHEN loc.kind IN ('internal', 'transit') THEN 1::numeric ELSE 0::numeric END
                          FROM inventory.stock_moves m JOIN inventory.locations loc ON loc.id = m.to_location_id
                          WHERE m.company_id = s.company_id AND m.serial_unit_id = s.id
                          ORDER BY m.seq DESC LIMIT 1), 0::numeric),
                CASE WHEN s.status IN ('delivered', 'installed') THEN c.id END,
                CASE WHEN s.status IN ('delivered', 'installed') THEN c.name END
         FROM engineering.serial_units s JOIN products.products p ON p.id = s.product_id
         LEFT JOIN crm.customers c ON c.id = s.customer_id
         WHERE s.company_id = $1 AND s.id = ANY($2)
         UNION ALL
         SELECT po.id, 'untracked', po.product_id, p.code, p.name, p.unit, '', '', NULL, NULL, NULL
         FROM production.production_orders po JOIN products.products p ON p.id = po.product_id
         WHERE po.company_id = $1 AND po.id = ANY($2)",
    )
    .bind(company_id)
    .bind(ids)
    .fetch_all(conn)
    .await?;
    Ok(rows.into_iter().map(|h| (h.id, h)).collect())
}

/// What came into stock and went out of it, oldest first.
async fn events(
    conn: &mut PgConnection,
    company_id: Uuid,
    ids: &[Uuid],
) -> AppResult<HashMap<Uuid, Vec<StockTraceEvent>>> {
    let rows: Vec<StockTraceEvent> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT COALESCE(m.lot_id, m.serial_unit_id) AS item_id, fl.kind IN ('internal', 'transit') AS outgoing,
                m.reason, sum(m.quantity) AS quantity, min(m.occurred_at) AS at,
                CASE WHEN o.id IS NOT NULL AND dn.id IS NULL THEN 'sales_order' ELSE m.reference_type END AS document_type,
                CASE WHEN o.id IS NOT NULL AND dn.id IS NULL THEN o.id ELSE m.reference_id END AS document_id,
                COALESCE(gr.number, po.number, dn.number, o.number, sc.number) AS document_number,
                s.id AS supplier_id, s.name AS supplier_name, c.id AS customer_id, c.name AS customer_name,
                max(m.note) AS note
         FROM inventory.stock_moves m
         JOIN inventory.locations fl ON fl.id = m.from_location_id
         JOIN inventory.locations tl ON tl.id = m.to_location_id
         LEFT JOIN purchasing.goods_receipts gr ON m.reference_type = 'goods_receipt' AND gr.id = m.reference_id
         LEFT JOIN purchasing.purchase_orders pu ON pu.id = gr.purchase_order_id
         LEFT JOIN purchasing.suppliers s ON s.id = pu.supplier_id
         LEFT JOIN production.production_orders po ON m.reference_type = 'production_order' AND po.id = m.reference_id
         LEFT JOIN delivery.delivery_notes dn ON m.reference_type = 'delivery_note' AND dn.id = m.reference_id
         LEFT JOIN sales.order_lines ol ON m.reference_type = 'sales_order_line' AND ol.id = m.reference_id
         LEFT JOIN sales.orders o ON o.id = ol.order_id
         LEFT JOIN crm.customers c ON c.id = COALESCE(dn.customer_id, o.customer_id)
         LEFT JOIN inventory.counts sc ON m.reference_type = 'stock_count' AND sc.id = m.reference_id
         WHERE m.company_id = $1 AND (m.lot_id = ANY($2) OR m.serial_unit_id = ANY($2))
           AND (fl.kind IN ('internal', 'transit')) <> (tl.kind IN ('internal', 'transit')) AND {STANDS}
         GROUP BY 1, 2, m.reason, m.reference_type, m.reference_id, COALESCE(m.reference_id, m.id),
                  gr.number, po.number, dn.id, dn.number, o.id, o.number, sc.number, s.id, s.name, c.id, c.name
         ORDER BY min(m.seq)"
    )))
    .bind(company_id)
    .bind(ids)
    .fetch_all(conn)
    .await?;
    let mut by_item: HashMap<Uuid, Vec<StockTraceEvent>> = HashMap::new();
    for e in rows {
        by_item.entry(e.item_id).or_default().push(e);
    }
    Ok(by_item)
}

/// Whether the user may see documents of a type, and so their numbers.
pub(crate) fn may_see(user: &CurrentUser, document_type: Option<&str>) -> bool {
    match document_type {
        Some("goods_receipt") => user.can(Permission::PurchasingRead),
        Some("production_order") => user.can(Permission::ProductionRead),
        Some("delivery_note") => user.can(Permission::DeliveryRead),
        Some("sales_order") => user.can(Permission::OrdersRead),
        _ => true,
    }
}

/// Leaves out what the user may not see. Returns whether anything was.
fn hide(user: &CurrentUser, items: &mut [&mut StockTraceItem]) -> bool {
    let mut hidden = false;
    let customers = user.can(Permission::CustomersRead);
    for item in items {
        if !customers && item.customer_id.is_some() {
            (item.customer_id, item.customer_name) = (None, None);
            hidden = true;
        }
        for link in &mut item.links {
            if link.production_order_id.is_some() && !user.can(Permission::ProductionRead) {
                (link.production_order_id, link.production_order_number) = (None, None);
                hidden = true;
            }
        }
        for e in &mut item.events {
            if !may_see(user, e.document_type.as_deref()) {
                (e.document_id, e.document_number) = (None, None);
                (e.supplier_id, e.supplier_name) = (None, None);
                hidden = true;
            }
            if !customers && e.customer_id.is_some() {
                (e.customer_id, e.customer_name) = (None, None);
                hidden = true;
            }
        }
    }
    hidden
}

/// What one customer received.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct ReceivedGoods {
    pub product_code: String,
    pub product_name: String,
    /// lot | serial
    pub kind: String,
    /// The lot or serial number.
    pub number: String,
    #[schema(value_type = String)]
    pub quantity: Decimal,
    pub unit: String,
    /// delivery_note | sales_order
    pub document_type: Option<String>,
    /// The delivery note or order, when there is one that the user may see.
    pub document_number: Option<String>,
    pub shipped_at: Option<DateTime<Utc>>,
}

/// Goods that went out, and to whom. Without a customer when nobody is named.
struct Received {
    customer: Option<(Uuid, String)>,
    goods: ReceivedGoods,
}

/// Who has the goods `items`. A unit is with the customer it was last delivered to; a lot went to
/// everybody it was shipped to.
fn receivers<'a>(items: impl Iterator<Item = &'a StockTraceItem>) -> Vec<Received> {
    let mut received = Vec::new();
    for item in items {
        // Only what is still inside counts: a part that was taken out went no further with it.
        if !item.links.is_empty() && item.links.iter().all(|l| l.removed_at.is_some()) {
            continue;
        }
        // What a production order used is followed; everything else may be with a customer.
        let mut shipped = item.events.iter().filter(|e| {
            e.outgoing
                && (matches!(e.reason.as_str(), "shipment" | "repair_use")
                    || (e.reason == "consumption"
                        && e.document_type.as_deref() != Some("production_order")))
        });
        let went = |event: Option<&StockTraceEvent>, customer: Option<(Uuid, String)>| Received {
            customer: customer
                .or_else(|| event.and_then(|e| e.customer_id.zip(e.customer_name.clone()))),
            goods: ReceivedGoods {
                product_code: item.product_code.clone(),
                product_name: item.product_name.clone(),
                kind: item.kind.clone(),
                number: item.number.clone(),
                quantity: event.map_or(Decimal::ONE, |e| e.quantity),
                unit: item.unit.clone(),
                document_type: event.and_then(|e| e.document_type.clone()),
                document_number: event.and_then(|e| e.document_number.clone()),
                shipped_at: event.map(|e| e.at),
            },
        };
        if item.kind == "serial" {
            // Issued for a repair, a unit keeps the status it had in stock.
            let issued = item.status == "in_stock"
                && item.on_hand == Some(Decimal::ZERO)
                && !item.events.is_empty();
            if issued || matches!(item.status.as_str(), "delivered" | "installed") {
                let customer = item.customer_id.zip(item.customer_name.clone());
                // Handed on since, the unit was not shipped to who has it now.
                let shipment = shipped.next_back().filter(|e| {
                    customer.is_none()
                        || e.customer_id.is_none()
                        || e.customer_id == item.customer_id
                });
                received.push(went(shipment, customer));
            }
        } else {
            received.extend(shipped.map(|e| went(Some(e), None)));
        }
    }
    received
}

/// A trace with everything in it, whoever asks, and what each customer received.
pub(crate) struct FullTrace {
    pub trace: StockTrace,
    pub goods: BTreeMap<Uuid, Vec<ReceivedGoods>>,
}

/// The trace of a lot or serial unit of the company, before anything is hidden.
pub(crate) async fn full_trace(
    conn: &mut PgConnection,
    company: Uuid,
    id: Uuid,
    kind: &'static str,
) -> AppResult<FullTrace> {
    let (back, back_cut) = follow(&mut *conn, company, id, true).await?;
    let (forward, forward_cut) = follow(&mut *conn, company, id, false).await?;
    let ids: Vec<Uuid> = std::iter::once(id)
        .chain(back.iter().chain(&forward).map(|r| r.id))
        .collect();
    let heads = heads(&mut *conn, company, &ids).await?;
    let events = events(conn, company, &ids).await?;
    let build = |r: Reached, keep: fn(&StockTraceEvent) -> bool| {
        let h = heads.get(&r.id).filter(|h| h.kind == r.kind)?;
        let mut events = events.get(&r.id).cloned().unwrap_or_default();
        events.retain(keep);
        Some(StockTraceItem {
            id: r.id,
            kind: r.kind,
            product_id: h.product_id,
            product_code: h.product_code.clone(),
            product_name: h.product_name.clone(),
            unit: h.unit.clone(),
            number: h.number.clone(),
            status: h.status.clone(),
            on_hand: h.on_hand,
            customer_id: h.customer_id,
            customer_name: h.customer_name.clone(),
            level: r.level,
            links: r.links,
            events,
        })
    };
    let start = Reached {
        id,
        kind: kind.to_string(),
        level: 0,
        links: Vec::new(),
    };
    let item = build(start, |_| true).ok_or(AppError::NotFound(if kind == "lot" {
        "lot"
    } else {
        "serial unit"
    }))?;
    let sources: Vec<StockTraceItem> = back
        .into_iter()
        .filter_map(|r| build(r, |e| !e.outgoing))
        .collect();
    let uses: Vec<StockTraceItem> = forward
        .into_iter()
        .filter_map(|r| build(r, |e| e.outgoing || e.reason == "return"))
        .collect();
    let mut customers = BTreeMap::new();
    let mut goods: BTreeMap<Uuid, Vec<ReceivedGoods>> = BTreeMap::new();
    let mut issues_without_customer = 0;
    for r in receivers(std::iter::once(&item).chain(&uses)) {
        match r.customer {
            Some((id, name)) => {
                customers.insert((name, id), ());
                goods.entry(id).or_default().push(r.goods);
            }
            None => issues_without_customer += 1,
        }
    }
    let customers = customers
        .into_keys()
        .map(|(name, id)| StockTraceCustomer { id, name })
        .collect();
    let trace = StockTrace {
        item,
        sources,
        uses,
        customers,
        issues_without_customer,
        truncated: back_cut || forward_cut,
        hidden: false,
    };
    Ok(FullTrace { trace, goods })
}

/// The trace as `user` may see it.
async fn trace(
    conn: &mut PgConnection,
    user: &CurrentUser,
    id: Uuid,
    kind: &'static str,
) -> AppResult<StockTrace> {
    let mut t = full_trace(conn, user.company_id, id, kind).await?.trace;
    if !user.can(Permission::CustomersRead) {
        t.customers.clear();
    }
    let mut all: Vec<&mut StockTraceItem> = std::iter::once(&mut t.item)
        .chain(&mut t.sources)
        .chain(&mut t.uses)
        .collect();
    t.hidden = hide(user, &mut all);
    Ok(t)
}

/// Reads everything from one moment, so that a shipment in between does not show up half.
async fn read(
    state: &AppState,
    user: &CurrentUser,
    id: Uuid,
    kind: &'static str,
) -> AppResult<Json<StockTrace>> {
    user.require(Permission::InventoryRead)?;
    let mut tx = state.db.begin().await?;
    sqlx::query("SET TRANSACTION ISOLATION LEVEL REPEATABLE READ, READ ONLY")
        .execute(&mut *tx)
        .await?;
    let trace = trace(&mut tx, user, id, kind).await?;
    tx.commit().await?;
    Ok(Json(trace))
}

/// Where a lot came from, what it was used in and who received it.
#[utoipa::path(get, path = "/inventory/lots/{id}/trace", tag = "inventory", params(("id" = Uuid, Path)),
    responses((status = 200, body = StockTrace), (status = 404, body = ErrorBody)))]
async fn trace_lot(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<StockTrace>> {
    read(&state, &user, id, "lot").await
}

/// Where a serial unit came from, what it was built into and who received it.
#[utoipa::path(get, path = "/inventory/serial-units/{id}/trace", tag = "inventory", params(("id" = Uuid, Path)),
    responses((status = 200, body = StockTrace), (status = 404, body = ErrorBody)))]
async fn trace_serial_unit(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<StockTrace>> {
    read(&state, &user, id, "serial").await
}

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(trace_lot))
        .routes(routes!(trace_serial_unit))
}
