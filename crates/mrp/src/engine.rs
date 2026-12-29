//! The planning engine. Pure: no database, no clock. Everything it needs is in [`Item`]s and
//! [`Settings`], and what it makes are [`Proposal`]s.
//!
//! For every product, the day by day projection starts at what is on hand, adds the receipts
//! (open purchase orders, production orders in progress) and subtracts the requirements (open
//! sales orders, components of production orders, what forecasts still expect). Whenever the projection falls below the floor
//! (safety stock or reorder level) a proposal is made for the shortfall, rounded to the minimum
//! order quantity and the order multiple, and placed one lead time before it is needed. A proposal
//! counts as supply at once, so one shortage is covered once, even when it is late.
//!
//! Products are planned from the top of the bills of materials down: a proposal to build something
//! is a requirement for its components on the day the build has to start.
//!
//! Simplifications, on purpose (ADR 0091): the lead time is a number of calendar days (a built
//! product's routing times are not used), nothing is reserved for a particular order, and demand
//! beyond the horizon is ignored.

use std::collections::{BTreeMap, HashMap};

use chrono::{Days, NaiveDate};
use rust_decimal::Decimal;
use serde::Serialize;
use tradocraft_production::operations::planned_minutes;
use tradocraft_production::schedule::{schedule_backward, Calendar, OpSpec};
use tradocraft_purchasing::suppliers::SupplierCalendar;
use uuid::Uuid;

/// What a quantity in a projection is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PegKind {
    SalesOrder,
    ProductionOrder,
    PurchaseOrder,
    /// What is expected to be sold in a period and is not sold yet (ADR 0109).
    Forecast,
    /// A proposal to build the product this is a component of.
    Planned,
}

/// A requirement or receipt and where it comes from.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Peg {
    pub kind: PegKind,
    pub id: Option<Uuid>,
    pub number: String,
    #[serde(with = "rust_decimal::serde::str")]
    pub quantity: Decimal,
}

/// The default tolerance (days) before an early open receipt triggers `reschedule_out` (ADR 0106).
pub const DEFAULT_RESCHEDULE_TOLERANCE_DAYS: i64 = 3;

/// Which kind of existing order a reschedule proposal targets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TargetOrderKind {
    PurchaseOrder,
    ProductionOrder,
}

/// Metadata for an existing open receipt (PO or MO) that MRP may propose rescheduling.
#[derive(Debug, Clone)]
pub struct OpenOrder {
    pub kind: TargetOrderKind,
    pub id: Uuid,
    pub number: String,
    pub status: String,
    /// Original due date on the order header (`expected_delivery_date` / `planned_ready_date`).
    pub current_date: Option<NaiveDate>,
    /// Number of open lines on a purchase order sharing `expected_delivery_date` (1 for MOs).
    pub po_line_count: usize,
}

/// Stock leaving (a requirement) or arriving (a receipt) on a day.
#[derive(Debug, Clone)]
pub struct Flow {
    pub date: NaiveDate,
    pub quantity: Decimal,
    pub peg: Peg,
    pub open_order: Option<OpenOrder>,
}

/// One component of a bill of materials.
#[derive(Debug, Clone)]
pub struct BomUse {
    pub component: Uuid,
    pub quantity: Decimal,
    pub scrap_percent: Decimal,
}

/// How a product is supplied.
#[derive(Debug, Clone)]
pub enum Supply {
    /// Bought: from the preferred supplier, at least `moq` at a time.
    Buy {
        supplier_id: Option<Uuid>,
        moq: Decimal,
        /// Optional index into [`Settings::supplier_calendars`].
        calendar: Option<usize>,
    },
    /// Built from its bill of materials.
    Make,
}

/// One routing operation of a manufactured product's active BOM revision.
#[derive(Debug, Clone)]
pub struct RoutingOp {
    pub setup_minutes: i32,
    pub run_minutes_per_unit: Decimal,
    /// Index into [`Settings::calendars`].
    pub calendar: usize,
}

/// A product to plan.
#[derive(Debug, Clone)]
pub struct Item {
    pub product_id: Uuid,
    pub code: String,
    pub supply: Supply,
    pub on_hand: Decimal,
    /// The projection is kept at or above this: the larger of the safety stock and the reorder level.
    pub floor: Decimal,
    /// When set and above the floor, an order tops the projection up to this.
    pub reorder_max: Option<Decimal>,
    pub lead_days: i64,
    pub multiple: Option<Decimal>,
    /// The components of a built product.
    pub bom: Vec<BomUse>,
    /// The active BOM revision's routing operations in order (empty falls back to `lead_days`).
    pub routing: Vec<RoutingOp>,
    pub requirements: Vec<Flow>,
    pub receipts: Vec<Flow>,
}

/// The day the plan starts, the last day that counts, and the work-centre and supplier calendars.
#[derive(Debug, Clone)]
pub struct Settings {
    pub today: NaiveDate,
    pub horizon_end: NaiveDate,
    pub calendars: Vec<Calendar>,
    pub supplier_calendars: Vec<SupplierCalendar>,
    /// Minimum days early before an open receipt emits `reschedule_out` (ADR 0106).
    pub reschedule_tolerance_days: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ProposalKind {
    Purchase,
    Production,
    RescheduleIn,
    RescheduleOut,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Reason {
    /// A requirement is not covered: the projection would go below zero.
    Demand,
    /// Only the safety stock or the reorder level is not kept.
    SafetyStock,
}

/// What to buy, build, or reschedule.
#[derive(Debug, Clone, PartialEq)]
pub struct Proposal {
    pub product_id: Uuid,
    pub kind: ProposalKind,
    pub quantity: Decimal,
    pub need_date: NaiveDate,
    /// When to order (or start): the need date less the lead time, but not before today.
    pub order_date: NaiveDate,
    /// The lead time reaches past the need date: the goods will be late.
    pub late: bool,
    pub supplier_id: Option<Uuid>,
    pub reason: Reason,
    /// The requirements this covers.
    pub pegging: Vec<Peg>,
    pub target_kind: Option<TargetOrderKind>,
    pub target_order_id: Option<Uuid>,
    pub target_order_number: Option<String>,
    pub target_order_status: Option<String>,
    pub current_date: Option<NaiveDate>,
}

/// Why planning could not complete.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlanError {
    /// The bills of materials call each other.
    BomCycle,
    /// A routing or supplier calendar could not be scheduled within the calendar horizon.
    Unschedulable { product_code: String },
}

fn add_days(d: NaiveDate, n: i64) -> NaiveDate {
    d.checked_add_days(Days::new(n.max(0) as u64)).unwrap_or(d)
}

fn sub_days(d: NaiveDate, n: i64) -> NaiveDate {
    d.checked_sub_days(Days::new(n.max(0) as u64)).unwrap_or(d)
}

/// The quantity to order for a shortfall: at least the minimum order quantity, then up to a
/// multiple of the order multiple.
fn lot(target: Decimal, moq: Decimal, multiple: Option<Decimal>) -> Decimal {
    let mut q = target.max(moq);
    if let Some(m) = multiple.filter(|m| *m > Decimal::ZERO) {
        q = (q / m).ceil() * m;
    }
    q.round_dp(4)
}

/// The depth of each item below the top of the bills of materials (0: nobody uses it).
fn levels(items: &[Item], index: &HashMap<Uuid, usize>) -> Result<Vec<usize>, PlanError> {
    let n = items.len();
    let mut level = vec![0_usize; n];
    for _ in 0..=n {
        let mut changed = false;
        for (i, it) in items.iter().enumerate() {
            for b in &it.bom {
                if let Some(&c) = index.get(&b.component) {
                    if c == i {
                        return Err(PlanError::BomCycle);
                    }
                    if level[c] < level[i] + 1 {
                        level[c] = level[i] + 1;
                        changed = true;
                    }
                }
            }
        }
        if !changed {
            return Ok(level);
        }
    }
    Err(PlanError::BomCycle)
}

/// Plans the items. Products that are built come before their components, so what a proposal to
/// build needs of its components is part of their requirements.
pub fn plan(mut items: Vec<Item>, s: &Settings) -> Result<Vec<Proposal>, PlanError> {
    let index: HashMap<Uuid, usize> = items
        .iter()
        .enumerate()
        .map(|(i, it)| (it.product_id, i))
        .collect();
    let level = levels(&items, &index)?;
    let mut order: Vec<usize> = (0..items.len()).collect();
    order.sort_by(|a, b| {
        level[*a]
            .cmp(&level[*b])
            .then_with(|| items[*a].code.cmp(&items[*b].code))
    });
    let mut out = Vec::new();
    let mut po_pulled_dates: HashMap<Uuid, NaiveDate> = HashMap::new();
    let mut po_push_candidates: HashMap<Uuid, Vec<PoPushCandidate>> = HashMap::new();
    for i in order {
        let before = out.len();
        plan_item(
            &mut items,
            i,
            &index,
            s,
            &mut out,
            &mut po_pulled_dates,
            &mut po_push_candidates,
        )?;
        debug_assert!(out.len() >= before);
    }
    // Collapse multiple RescheduleIn proposals for the same PO header to the earliest shortage
    // date across its lines (ADR 0106).
    let mut po_pull_proposals: HashMap<Uuid, Proposal> = HashMap::new();
    let mut deduped = Vec::with_capacity(out.len());
    for p in out {
        if p.kind == ProposalKind::RescheduleIn
            && p.target_kind == Some(TargetOrderKind::PurchaseOrder)
            && let Some(po_id) = p.target_order_id
        {
            po_pull_proposals
                .entry(po_id)
                .and_modify(|existing| {
                    if p.need_date < existing.need_date {
                        existing.need_date = p.need_date;
                        existing.order_date = p.order_date;
                    }
                    existing.pegging.extend(p.pegging.iter().cloned());
                })
                .or_insert(p);
        } else {
            deduped.push(p);
        }
    }
    deduped.extend(po_pull_proposals.into_values());
    let mut out = deduped;

    // Emit whole-PO reschedule_out only when every open line on a multi-line PO can move past
    // the tolerance and the PO was not already pulled in (ADR 0106).
    for (po_id, cands) in po_push_candidates {
        if po_pulled_dates.contains_key(&po_id) {
            continue;
        }
        let covered_lines: usize = cands.iter().map(|c| c.lines_covered).sum();
        if let Some(first) = cands.first()
            && covered_lines == first.order.po_line_count
            && let Some(min_push_to) = cands.iter().map(|c| c.push_to).min()
            && min_push_to
                .signed_duration_since(first.effective_date)
                .num_days()
                > s.reschedule_tolerance_days
        {
            out.push(Proposal {
                product_id: first.product_id,
                kind: ProposalKind::RescheduleOut,
                quantity: first.quantity,
                need_date: min_push_to,
                order_date: min_push_to,
                late: false,
                supplier_id: None,
                reason: first.reason,
                pegging: Vec::new(),
                target_kind: Some(TargetOrderKind::PurchaseOrder),
                target_order_id: Some(po_id),
                target_order_number: Some(first.order.number.clone()),
                target_order_status: Some(first.order.status.clone()),
                current_date: first.order.current_date,
            });
        }
    }
    for proposal in &mut out {
        proposal.pegging.sort_by(|a, b| {
            (a.kind, a.id, &a.number, a.quantity).cmp(&(b.kind, b.id, &b.number, b.quantity))
        });
    }
    out.sort_by(|a, b| {
        a.order_date
            .cmp(&b.order_date)
            .then(a.need_date.cmp(&b.need_date))
    });
    Ok(out)
}

struct PoPushCandidate {
    product_id: Uuid,
    quantity: Decimal,
    effective_date: NaiveDate,
    push_to: NaiveDate,
    reason: Reason,
    lines_covered: usize,
    order: OpenOrder,
}

struct OpenReceipt {
    effective_date: NaiveDate,
    quantity: Decimal,
    lines_covered: usize,
    order: OpenOrder,
    pulled_in: bool,
}

struct Event {
    delta: Decimal,
    peg: Option<Peg>,
}

fn plan_item(
    items: &mut [Item],
    i: usize,
    index: &HashMap<Uuid, usize>,
    s: &Settings,
    out: &mut Vec<Proposal>,
    po_pulled_dates: &mut HashMap<Uuid, NaiveDate>,
    po_push_candidates: &mut HashMap<Uuid, Vec<PoPushCandidate>>,
) -> Result<(), PlanError> {
    let requirements = std::mem::take(&mut items[i].requirements);
    let receipts = std::mem::take(&mut items[i].receipts);
    let it = items[i].clone();
    let mut events: BTreeMap<NaiveDate, Vec<Event>> = BTreeMap::new();
    let mut base_events: BTreeMap<NaiveDate, Decimal> = BTreeMap::new();
    for f in &requirements {
        let date = f.date.max(s.today);
        if f.quantity > Decimal::ZERO && date <= s.horizon_end {
            events.entry(date).or_default().push(Event {
                delta: -f.quantity,
                peg: Some(f.peg.clone()),
            });
            *base_events.entry(date).or_default() -= f.quantity;
        }
    }
    // Group open PO lines for the same product and PO header so a PO move accounts for its
    // combined quantity on this product, and respect any earlier pull-in on the same PO.
    let mut open_receipts: Vec<OpenReceipt> = Vec::new();
    let mut po_groups: HashMap<Uuid, usize> = HashMap::new();
    for f in &receipts {
        let raw_date = f.date.max(s.today);
        if f.quantity <= Decimal::ZERO || raw_date > s.horizon_end {
            continue;
        }
        let date = match &f.open_order {
            Some(order) if order.kind == TargetOrderKind::PurchaseOrder => {
                if let Some(&pulled) = po_pulled_dates.get(&order.id)
                    && pulled < raw_date
                {
                    pulled
                } else {
                    raw_date
                }
            }
            _ => raw_date,
        };
        events.entry(date).or_default().push(Event {
            delta: f.quantity,
            peg: None,
        });
        *base_events.entry(date).or_default() += f.quantity;
        if let Some(order) = &f.open_order {
            if order.kind == TargetOrderKind::PurchaseOrder
                && let Some(&idx) = po_groups.get(&order.id)
            {
                open_receipts[idx].quantity += f.quantity;
                open_receipts[idx].lines_covered += 1;
            } else {
                if order.kind == TargetOrderKind::PurchaseOrder {
                    po_groups.insert(order.id, open_receipts.len());
                }
                open_receipts.push(OpenReceipt {
                    effective_date: date,
                    quantity: f.quantity,
                    lines_covered: 1,
                    order: order.clone(),
                    pulled_in: false,
                });
            }
        }
    }
    // A scoped query can return same-day receipts in a different order than a full run.
    open_receipts.sort_by_key(|r| (r.effective_date, r.order.kind, r.order.id));
    // The start is always looked at: stock may be below the floor with nothing due.
    events.entry(s.today).or_default();

    let (supplier_id, moq, kind) = match &it.supply {
        Supply::Buy {
            supplier_id, moq, ..
        } => (*supplier_id, *moq, ProposalKind::Purchase),
        Supply::Make => (None, Decimal::ZERO, ProposalKind::Production),
    };
    let mut projected = it.on_hand;
    let mut pegs: Vec<Peg> = Vec::new();
    while let Some((date, evs)) = events.pop_first() {
        for ev in evs {
            projected += ev.delta;
            pegs.extend(ev.peg);
        }
        if projected >= it.floor {
            // Covered: the requirements so far are not what a later order is for.
            if projected >= Decimal::ZERO {
                pegs.clear();
            }
            continue;
        }
        // Try pulling in an existing open receipt scheduled later in the horizon (ADR 0106).
        for r in &mut open_receipts {
            if projected >= it.floor {
                break;
            }
            if r.pulled_in || r.effective_date <= date {
                continue;
            }
            r.pulled_in = true;
            if r.order.kind == TargetOrderKind::PurchaseOrder {
                po_pulled_dates
                    .entry(r.order.id)
                    .and_modify(|d| *d = (*d).min(date))
                    .or_insert(date);
            }
            // Move the receipt in both `events` and `base_events` so it is neither double-counted
            // nor misread as still sitting on its original date during delay checks.
            events.entry(r.effective_date).or_default().push(Event {
                delta: -r.quantity,
                peg: None,
            });
            *base_events.entry(r.effective_date).or_default() -= r.quantity;
            *base_events.entry(date).or_default() += r.quantity;
            r.effective_date = date;
            let reason = if projected < Decimal::ZERO {
                Reason::Demand
            } else {
                Reason::SafetyStock
            };
            projected += r.quantity;
            let pegging = if projected >= it.floor {
                std::mem::take(&mut pegs)
            } else {
                pegs.clone()
            };
            out.push(Proposal {
                product_id: it.product_id,
                kind: ProposalKind::RescheduleIn,
                quantity: r.quantity,
                need_date: date,
                order_date: date,
                late: false,
                supplier_id: None,
                reason,
                pegging,
                target_kind: Some(r.order.kind),
                target_order_id: Some(r.order.id),
                target_order_number: Some(r.order.number.clone()),
                target_order_status: Some(r.order.status.clone()),
                current_date: r.order.current_date,
            });
        }
        if projected >= it.floor {
            if projected >= Decimal::ZERO {
                pegs.clear();
            }
            continue;
        }
        let mut target = it.floor - projected;
        if let Some(max) = it.reorder_max.filter(|m| *m > it.floor) {
            target = target.max(max - projected);
        }
        let quantity = lot(target, moq, it.multiple);
        if quantity <= Decimal::ZERO {
            continue;
        }
        let (order_date, need_date, late) = schedule_order_date(&it, quantity, date, s)?;
        out.push(Proposal {
            product_id: it.product_id,
            kind,
            quantity,
            need_date,
            order_date,
            late,
            supplier_id,
            reason: if projected < Decimal::ZERO {
                Reason::Demand
            } else {
                Reason::SafetyStock
            },
            pegging: std::mem::take(&mut pegs),
            target_kind: None,
            target_order_id: None,
            target_order_number: None,
            target_order_status: None,
            current_date: None,
        });
        // Planned supply counts for this product's forward shortage check, but is NOT added to
        // `base_events` (unapproved proposals are not committed supply for delaying open orders).
        projected += quantity;
        if matches!(it.supply, Supply::Make) {
            for b in &it.bom {
                let Some(&c) = index.get(&b.component) else {
                    continue;
                };
                // The same quantity, rounded the same way (up to four places), as a release makes.
                let need =
                    tradocraft_production::orders::required(b.quantity, quantity, b.scrap_percent);
                if need > Decimal::ZERO {
                    items[c].requirements.push(Flow {
                        date: order_date,
                        quantity: need,
                        // Like every other peg, the quantity of the requirement itself (the
                        // component quantity), not the parent build's.
                        peg: Peg {
                            kind: PegKind::Planned,
                            id: Some(it.product_id),
                            number: it.code.clone(),
                            quantity: need,
                        },
                        open_order: None,
                    });
                }
            }
        }
    }

    // Check un-pulled open receipts to see if any arrive significantly earlier than needed (ADR 0106).
    for r in &open_receipts {
        if r.pulled_in
            || (r.order.kind == TargetOrderKind::PurchaseOrder
                && po_pulled_dates.contains_key(&r.order.id))
        {
            continue;
        }
        // Recompute projection without `r` from `today` to `horizon_end` to find the first date
        // >= `r.effective_date` where committed stock drops below `it.floor`.
        let mut proj = it.on_hand;
        let mut first_breach: Option<(NaiveDate, Reason)> = None;
        let mut subtracted_self = false;
        for (&d, &delta) in &base_events {
            let adj = if !subtracted_self && d == r.effective_date {
                subtracted_self = true;
                delta - r.quantity
            } else {
                delta
            };
            proj += adj;
            if d >= r.effective_date && proj < it.floor {
                let reason = if proj < Decimal::ZERO {
                    Reason::Demand
                } else {
                    Reason::SafetyStock
                };
                first_breach = Some((d, reason));
                break;
            }
        }
        let (push_to, reason) = first_breach.unwrap_or((s.horizon_end, Reason::Demand));
        if push_to.signed_duration_since(r.effective_date).num_days() <= s.reschedule_tolerance_days
        {
            continue;
        }
        if r.order.kind == TargetOrderKind::PurchaseOrder && r.order.po_line_count > 1 {
            po_push_candidates
                .entry(r.order.id)
                .or_default()
                .push(PoPushCandidate {
                    product_id: it.product_id,
                    quantity: r.quantity,
                    effective_date: r.effective_date,
                    push_to,
                    reason,
                    lines_covered: r.lines_covered,
                    order: r.order.clone(),
                });
        } else {
            // Reflect this accepted delay in `base_events` before evaluating subsequent receipts.
            *base_events.entry(r.effective_date).or_default() -= r.quantity;
            *base_events.entry(push_to).or_default() += r.quantity;
            out.push(Proposal {
                product_id: it.product_id,
                kind: ProposalKind::RescheduleOut,
                quantity: r.quantity,
                need_date: push_to,
                order_date: push_to,
                late: false,
                supplier_id: None,
                reason,
                pegging: Vec::new(),
                target_kind: Some(r.order.kind),
                target_order_id: Some(r.order.id),
                target_order_number: Some(r.order.number.clone()),
                target_order_status: Some(r.order.status.clone()),
                current_date: r.order.current_date,
            });
        }
    }
    Ok(())
}

/// Computes `(order_date, need_date, late)` for a proposal of `quantity` needed on `need_date`.
/// Manufactured products with an active routing schedule backward onto work-centre calendars
/// (ADR 0104); purchased products with a supplier calendar snap to valid order/delivery days
/// (ADR 0105); everything else offsets by `lead_days` in calendar days.
fn schedule_order_date(
    it: &Item,
    quantity: Decimal,
    need_date: NaiveDate,
    s: &Settings,
) -> Result<(NaiveDate, NaiveDate, bool), PlanError> {
    if matches!(it.supply, Supply::Make) && !it.routing.is_empty() {
        let specs: Vec<OpSpec> = it
            .routing
            .iter()
            .map(|op| {
                planned_minutes(op.setup_minutes, op.run_minutes_per_unit, quantity).map(|m| {
                    OpSpec {
                        minutes: i64::from(m),
                        calendar: op.calendar,
                    }
                })
            })
            .collect::<Option<Vec<_>>>()
            .ok_or_else(|| PlanError::Unschedulable {
                product_code: it.code.clone(),
            })?;
        let placed = schedule_backward(&specs, &s.calendars, need_date).map_err(|_| {
            PlanError::Unschedulable {
                product_code: it.code.clone(),
            }
        })?;
        let ideal = placed[0].start;
        return Ok((ideal.max(s.today), need_date, ideal < s.today));
    }
    if let Supply::Buy {
        calendar: Some(cal_idx),
        ..
    } = it.supply
        && let Some(cal) = s.supplier_calendars.get(cal_idx)
    {
        let (ideal, snapped_need) =
            cal.schedule_backward(need_date, it.lead_days)
                .map_err(|_| PlanError::Unschedulable {
                    product_code: it.code.clone(),
                })?;
        let (order_date, late) = if ideal < s.today {
            let next = cal
                .snap_forward(s.today)
                .map_err(|_| PlanError::Unschedulable {
                    product_code: it.code.clone(),
                })?;
            (next, true)
        } else {
            (ideal, false)
        };
        return Ok((order_date, snapped_need, late));
    }
    let order_date = sub_days(need_date, it.lead_days).max(s.today);
    let arrival = add_days(order_date, it.lead_days);
    Ok((order_date, need_date, arrival > need_date))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    fn d(day: u32) -> NaiveDate {
        // March 2027: the 1st is a Monday.
        NaiveDate::from_ymd_opt(2027, 3, day).unwrap()
    }

    fn id(n: u128) -> Uuid {
        Uuid::from_u128(n)
    }

    fn settings() -> Settings {
        Settings {
            today: d(1),
            horizon_end: d(31),
            calendars: vec![],
            supplier_calendars: vec![],
            reschedule_tolerance_days: DEFAULT_RESCHEDULE_TOLERANCE_DAYS,
        }
    }

    fn peg(kind: PegKind, number: &str, q: Decimal) -> Peg {
        Peg {
            kind,
            id: None,
            number: number.into(),
            quantity: q,
        }
    }

    fn need(day: u32, q: Decimal) -> Flow {
        Flow {
            date: d(day),
            quantity: q,
            peg: peg(PegKind::SalesOrder, "SO-1", q),
            open_order: None,
        }
    }

    fn receipt(day: u32, q: Decimal) -> Flow {
        Flow {
            date: d(day),
            quantity: q,
            peg: peg(PegKind::PurchaseOrder, "PO-1", q),
            open_order: None,
        }
    }

    fn open_po_receipt(day: u32, q: Decimal, po_num: u128, lines: usize) -> Flow {
        Flow {
            date: d(day),
            quantity: q,
            peg: peg(PegKind::PurchaseOrder, &format!("PO-{po_num}"), q),
            open_order: Some(OpenOrder {
                kind: TargetOrderKind::PurchaseOrder,
                id: id(po_num),
                number: format!("PO-{po_num}"),
                status: "sent".into(),
                current_date: Some(d(day)),
                po_line_count: lines,
            }),
        }
    }

    fn bought(n: u128, on_hand: Decimal, lead: i64) -> Item {
        Item {
            product_id: id(n),
            code: format!("P{n}"),
            supply: Supply::Buy {
                supplier_id: Some(id(900)),
                moq: Decimal::ZERO,
                calendar: None,
            },
            on_hand,
            floor: Decimal::ZERO,
            reorder_max: None,
            lead_days: lead,
            multiple: None,
            bom: vec![],
            routing: vec![],
            requirements: vec![],
            receipts: vec![],
        }
    }

    fn made(n: u128, on_hand: Decimal, lead: i64, bom: Vec<BomUse>) -> Item {
        Item {
            supply: Supply::Make,
            bom,
            ..bought(n, on_hand, lead)
        }
    }

    fn uses(n: u128, q: Decimal) -> BomUse {
        BomUse {
            component: id(n),
            quantity: q,
            scrap_percent: Decimal::ZERO,
        }
    }

    #[test]
    fn nothing_is_proposed_when_nothing_is_needed() {
        let mut p = bought(1, dec!(5), 3);
        p.requirements = vec![need(10, dec!(4))];
        assert!(plan(vec![p], &settings()).unwrap().is_empty());
        assert!(plan(vec![], &settings()).unwrap().is_empty());
    }

    #[test]
    fn a_shortage_is_bought_one_lead_time_before_it_is_needed() {
        let mut p = bought(1, dec!(5), 3);
        p.requirements = vec![need(10, dec!(8))];
        let r = plan(vec![p], &settings()).unwrap();
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].kind, ProposalKind::Purchase);
        assert_eq!(r[0].quantity, dec!(3));
        assert_eq!((r[0].need_date, r[0].order_date), (d(10), d(7)));
        assert!(!r[0].late);
        assert_eq!(r[0].reason, Reason::Demand);
        assert_eq!(r[0].supplier_id, Some(id(900)));
        assert_eq!(r[0].pegging.len(), 1);
        assert_eq!(r[0].pegging[0].number, "SO-1");
    }

    #[test]
    fn what_is_already_on_order_counts() {
        let mut p = bought(1, dec!(0), 3);
        p.requirements = vec![need(10, dec!(8))];
        p.receipts = vec![receipt(8, dec!(8))];
        assert!(plan(vec![p.clone()], &settings()).unwrap().is_empty());
        // Arriving after the need leaves a gap until then: a proposal for the day it is needed.
        p.receipts = vec![receipt(12, dec!(8))];
        let r = plan(vec![p], &settings()).unwrap();
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].need_date, d(10));
    }

    #[test]
    fn a_lead_time_that_reaches_before_today_makes_a_late_proposal() {
        let mut p = bought(1, dec!(0), 10);
        p.requirements = vec![need(5, dec!(2))];
        let r = plan(vec![p], &settings()).unwrap();
        assert_eq!(
            (r[0].need_date, r[0].order_date),
            (d(5), d(1)),
            "ordered today"
        );
        assert!(r[0].late, "it arrives on the 11th");
    }

    #[test]
    fn past_due_requirements_count_as_due_today() {
        let mut p = bought(1, dec!(0), 0);
        p.requirements = vec![Flow {
            date: NaiveDate::from_ymd_opt(2027, 2, 1).unwrap(),
            quantity: dec!(3),
            peg: peg(PegKind::SalesOrder, "SO-0", dec!(3)),
            open_order: None,
        }];
        let r = plan(vec![p], &settings()).unwrap();
        assert_eq!((r[0].need_date, r[0].order_date), (d(1), d(1)));
        assert!(!r[0].late);
    }

    #[test]
    fn demand_beyond_the_horizon_is_ignored() {
        let mut p = bought(1, dec!(0), 0);
        p.requirements = vec![Flow {
            date: NaiveDate::from_ymd_opt(2027, 4, 15).unwrap(),
            quantity: dec!(3),
            peg: peg(PegKind::SalesOrder, "SO-9", dec!(3)),
            open_order: None,
        }];
        assert!(plan(vec![p], &settings()).unwrap().is_empty());
    }

    #[test]
    fn the_safety_stock_is_kept_and_says_so() {
        let mut p = bought(1, dec!(10), 2);
        p.floor = dec!(8);
        p.requirements = vec![need(5, dec!(4))];
        let r = plan(vec![p], &settings()).unwrap();
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].quantity, dec!(2), "10 - 4 = 6, 2 short of 8");
        assert_eq!(r[0].reason, Reason::SafetyStock);
    }

    #[test]
    fn stock_below_the_reorder_level_is_topped_up_to_the_maximum_today() {
        let mut p = bought(1, dec!(3), 4);
        p.floor = dec!(5);
        p.reorder_max = Some(dec!(20));
        let r = plan(vec![p], &settings()).unwrap();
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].quantity, dec!(17));
        assert_eq!((r[0].need_date, r[0].order_date), (d(1), d(1)));
        assert!(
            r[0].late,
            "four days of lead time for something needed today"
        );
        assert!(r[0].pegging.is_empty());
    }

    #[test]
    fn the_minimum_and_the_multiple_round_the_quantity_up() {
        let mut p = bought(1, dec!(0), 0);
        p.supply = Supply::Buy {
            supplier_id: None,
            moq: dec!(10),
            calendar: None,
        };
        p.multiple = Some(dec!(6));
        p.requirements = vec![need(5, dec!(3))];
        assert_eq!(
            plan(vec![p.clone()], &settings()).unwrap()[0].quantity,
            dec!(12)
        );
        p.requirements = vec![need(5, dec!(25))];
        assert_eq!(plan(vec![p], &settings()).unwrap()[0].quantity, dec!(30));
    }

    #[test]
    fn one_shortage_is_covered_once_even_when_the_order_is_late() {
        let mut p = bought(1, dec!(0), 10);
        p.requirements = vec![need(3, dec!(2)), need(5, dec!(2)), need(8, dec!(2))];
        let r = plan(vec![p], &settings()).unwrap();
        // The first shortage is covered when it appears; each later requirement adds its own.
        let total: Decimal = r.iter().map(|x| x.quantity).sum();
        assert_eq!(total, dec!(6));
        assert!(r.iter().all(|x| x.late));
    }

    #[test]
    fn a_built_product_asks_its_components_for_the_day_its_build_starts() {
        let mut top = made(1, dec!(0), 5, vec![uses(2, dec!(3)), uses(3, dec!(1))]);
        top.requirements = vec![need(15, dec!(4))];
        let part = bought(2, dec!(5), 4);
        let sub = made(3, dec!(0), 2, vec![uses(4, dec!(2))]);
        let raw = bought(4, dec!(0), 6);
        let r = plan(vec![raw, sub, part, top], &settings()).unwrap();
        let by = |n: u128| {
            r.iter()
                .filter(|x| x.product_id == id(n))
                .collect::<Vec<_>>()
        };
        // The frame is built from the 10th (needed on the 15th, five days).
        assert_eq!(by(1).len(), 1);
        assert_eq!(by(1)[0].kind, ProposalKind::Production);
        assert_eq!((by(1)[0].need_date, by(1)[0].order_date), (d(15), d(10)));
        assert_eq!(by(1)[0].supplier_id, None);
        // 4 frames need 12 parts; 5 are in stock: 7 are bought, to arrive on the 10th.
        assert_eq!(by(2)[0].quantity, dec!(7));
        assert_eq!((by(2)[0].need_date, by(2)[0].order_date), (d(10), d(6)));
        // The subassembly is built for the 10th (two days), and asks the raw material for the 8th.
        assert_eq!(by(3)[0].quantity, dec!(4));
        assert_eq!((by(3)[0].need_date, by(3)[0].order_date), (d(10), d(8)));
        assert_eq!(by(4)[0].quantity, dec!(8));
        assert_eq!((by(4)[0].need_date, by(4)[0].order_date), (d(8), d(2)));
        // Where it comes from is kept.
        assert_eq!(by(2)[0].pegging[0].kind, PegKind::Planned);
        assert_eq!(by(2)[0].pegging[0].number, "P1");
        // 4 frames × 3 parts: the peg carries the component requirement, not the 4 frames.
        assert_eq!(by(2)[0].pegging[0].quantity, dec!(12));
        // Sorted by when to order.
        assert!(r.windows(2).all(|w| w[0].order_date <= w[1].order_date));
    }

    #[test]
    fn scrap_adds_to_what_the_components_need() {
        let mut top = made(
            1,
            dec!(0),
            0,
            vec![BomUse {
                component: id(2),
                quantity: dec!(10),
                scrap_percent: dec!(5),
            }],
        );
        top.requirements = vec![need(10, dec!(2))];
        let part = bought(2, dec!(0), 0);
        let r = plan(vec![top, part], &settings()).unwrap();
        let part_q = r.iter().find(|x| x.product_id == id(2)).unwrap().quantity;
        assert_eq!(part_q, dec!(21), "2 x 10 x 1.05");
    }

    #[test]
    fn components_are_rounded_up_like_a_release_rounds_them() {
        // A fraction beyond the fourth place: 0.00011 per piece is 0.0002 when a production order is
        // released (rounded away from zero), not 0.0001.
        for (per, qty, scrap) in [
            (dec!(0.00011), dec!(1), dec!(0)),
            (dec!(0.3333), dec!(3), dec!(0)),
            (dec!(1.1), dec!(0.37), dec!(2.5)),
            (dec!(10), dec!(2), dec!(5)),
        ] {
            let mut top = made(
                1,
                dec!(0),
                0,
                vec![BomUse {
                    component: id(2),
                    quantity: per,
                    scrap_percent: scrap,
                }],
            );
            top.requirements = vec![need(10, qty)];
            let r = plan(vec![top, bought(2, dec!(0), 0)], &settings()).unwrap();
            let planned = r.iter().find(|x| x.product_id == id(2)).unwrap().quantity;
            // The proposal builds `qty` (nothing is on hand), so a release for it needs this much.
            assert_eq!(
                planned,
                tradocraft_production::orders::required(per, qty, scrap),
                "{per} x {qty} + {scrap} %"
            );
        }
        // Exact quantities stay exact.
        let mut top = made(
            1,
            dec!(0),
            0,
            vec![BomUse {
                component: id(2),
                quantity: dec!(10),
                scrap_percent: dec!(5),
            }],
        );
        top.requirements = vec![need(10, dec!(2))];
        let r = plan(vec![top, bought(2, dec!(0), 0)], &settings()).unwrap();
        assert_eq!(
            r.iter().find(|x| x.product_id == id(2)).unwrap().quantity,
            dec!(21)
        );
    }

    #[test]
    fn a_component_used_by_two_products_adds_up() {
        let mut a = made(1, dec!(0), 0, vec![uses(3, dec!(2))]);
        a.requirements = vec![need(10, dec!(5))];
        let mut b = made(2, dec!(0), 0, vec![uses(3, dec!(1))]);
        b.requirements = vec![need(10, dec!(4))];
        let c = bought(3, dec!(0), 0);
        let r = plan(vec![c, a, b], &settings()).unwrap();
        let q: Decimal = r
            .iter()
            .filter(|x| x.product_id == id(3))
            .map(|x| x.quantity)
            .sum();
        assert_eq!(q, dec!(14), "10 + 4");
    }

    #[test]
    fn a_bill_of_materials_that_calls_itself_is_refused() {
        let a = made(1, dec!(0), 0, vec![uses(2, dec!(1))]);
        let b = made(2, dec!(0), 0, vec![uses(1, dec!(1))]);
        assert_eq!(
            plan(vec![a, b], &settings()).unwrap_err(),
            PlanError::BomCycle
        );
        let own = made(3, dec!(0), 0, vec![uses(3, dec!(1))]);
        assert_eq!(
            plan(vec![own], &settings()).unwrap_err(),
            PlanError::BomCycle
        );
    }

    #[test]
    fn the_projection_never_ends_below_the_floor_after_the_plan() {
        // Whatever the arrangement, the planned supply makes up every shortfall.
        for on_hand in [dec!(0), dec!(7), dec!(50)] {
            for floor in [dec!(0), dec!(5)] {
                for lead in [0_i64, 3, 40] {
                    let mut p = bought(1, on_hand, lead);
                    p.floor = floor;
                    p.requirements = vec![need(3, dec!(9)), need(9, dec!(4)), need(20, dec!(30))];
                    p.receipts = vec![receipt(6, dec!(5))];
                    p.multiple = Some(dec!(4));
                    let r = plan(vec![p], &settings()).unwrap();
                    let supply: Decimal = r.iter().map(|x| x.quantity).sum();
                    let projected = on_hand + dec!(5) + supply - dec!(43);
                    assert!(
                        projected >= floor,
                        "on hand {on_hand}, floor {floor}, lead {lead}: ends at {projected}"
                    );
                }
            }
        }
    }

    #[test]
    fn routing_and_work_centre_calendar_drive_built_order_date() {
        // 2027-02-01 is Monday. Requirement on Friday 2027-02-12.
        // Routing: 60 min setup + 120 min/unit. For 5 units = 660 min (> 480 min/day -> 2 working days).
        let mut s = settings();
        s.calendars = vec![Calendar::new(vec![], vec![], 1)];
        let mut p = made(1, dec!(0), 10, vec![]);
        p.routing = vec![RoutingOp {
            setup_minutes: 60,
            run_minutes_per_unit: dec!(120),
            calendar: 0,
        }];
        p.requirements = vec![need(12, dec!(5))];

        let r = plan(vec![p], &s).unwrap();
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].need_date, d(12));
        // 660 min finishes Friday 12 (480 min) and starts Thursday 11 (180 min).
        assert_eq!(r[0].order_date, d(11));
        assert!(!r[0].late);
    }

    #[test]
    fn routing_respects_weekends_closures_and_marks_late() {
        // 2027-02-01 is Monday. Closure on 2027-02-05 (Friday).
        // Need 600 min on Monday 2027-02-08 -> skips Sun 7, Sat 6, closed Fri 5 -> starts Thu 4.
        let mut s = settings();
        s.calendars = vec![Calendar::new(vec![], vec![(d(5), d(5))], 1)];
        let mut p = made(1, dec!(0), 0, vec![]);
        p.routing = vec![RoutingOp {
            setup_minutes: 0,
            run_minutes_per_unit: dec!(600),
            calendar: 0,
        }];
        p.requirements = vec![need(8, dec!(1))];
        let r = plan(vec![p], &s).unwrap();
        assert_eq!(r[0].order_date, d(4));
        assert!(!r[0].late);

        // If needed on Tuesday 2027-02-02 with 1000 min (3 working days), ideal start is before Mon 1 -> clamped & late.
        let mut p2 = made(2, dec!(0), 0, vec![]);
        p2.routing = vec![RoutingOp {
            setup_minutes: 0,
            run_minutes_per_unit: dec!(1000),
            calendar: 0,
        }];
        p2.requirements = vec![need(2, dec!(1))];
        let r2 = plan(vec![p2], &s).unwrap();
        assert_eq!(r2[0].order_date, d(1));
        assert!(r2[0].late);
    }

    #[test]
    fn supplier_calendar_snaps_need_and_order_dates_past_weekends_and_closures() {
        // 2027-02-01 is Monday. Supplier works Mon-Fri, closed Thu 4..=Fri 5.
        let mut s = settings();
        s.supplier_calendars = vec![SupplierCalendar::new(
            vec![1, 2, 3, 4, 5],
            vec![(d(4), d(5))],
        )];
        let mut p = bought(1, dec!(0), 2);
        p.supply = Supply::Buy {
            supplier_id: Some(id(900)),
            moq: Decimal::ZERO,
            calendar: Some(0),
        };
        // Need Sunday 7 -> snaps to Wed 3; 2 working days earlier -> Mon 1.
        p.requirements = vec![need(7, dec!(5))];
        let r = plan(vec![p], &s).unwrap();
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].need_date, d(3));
        assert_eq!(r[0].order_date, d(1));
        assert!(!r[0].late);
    }

    #[test]
    fn late_supplier_order_advances_today_to_next_working_day() {
        // today = Saturday 2027-03-06. Supplier works Mon-Fri.
        // Need Tuesday 2027-03-09 with 5 working days lead -> ideal < today -> clamped to Mon 8, late.
        let mut s = settings();
        s.today = d(6);
        s.supplier_calendars = vec![SupplierCalendar::new(vec![1, 2, 3, 4, 5], vec![])];
        let mut p = bought(1, dec!(0), 5);
        p.supply = Supply::Buy {
            supplier_id: Some(id(900)),
            moq: Decimal::ZERO,
            calendar: Some(0),
        };
        p.requirements = vec![need(9, dec!(1))];
        let r = plan(vec![p], &s).unwrap();
        assert_eq!(r[0].order_date, d(8));
        assert!(r[0].late);
    }

    #[test]
    fn unschedulable_routing_or_supplier_calendar_fails_instead_of_falling_back() {
        let forever = (
            NaiveDate::from_ymd_opt(2020, 1, 1).unwrap(),
            NaiveDate::from_ymd_opt(2035, 12, 31).unwrap(),
        );
        let mut s = settings();
        s.calendars = vec![Calendar::new(vec![], vec![forever], 1)];
        let mut p = made(1, dec!(0), 1, vec![]);
        p.routing = vec![RoutingOp {
            setup_minutes: 60,
            run_minutes_per_unit: dec!(0),
            calendar: 0,
        }];
        p.requirements = vec![need(10, dec!(1))];
        assert_eq!(
            plan(vec![p], &s).unwrap_err(),
            PlanError::Unschedulable {
                product_code: "P1".into()
            }
        );

        let mut s2 = settings();
        s2.supplier_calendars = vec![SupplierCalendar::new(vec![1, 2, 3, 4, 5], vec![forever])];
        let mut p2 = bought(2, dec!(0), 1);
        p2.supply = Supply::Buy {
            supplier_id: Some(id(900)),
            moq: Decimal::ZERO,
            calendar: Some(0),
        };
        p2.requirements = vec![need(10, dec!(1))];
        assert_eq!(
            plan(vec![p2], &s2).unwrap_err(),
            PlanError::Unschedulable {
                product_code: "P2".into()
            }
        );
    }

    #[test]
    fn early_shortage_pulls_later_open_order_in_instead_of_duplicate_buy() {
        let mut p = bought(1, dec!(0), 3);
        p.requirements = vec![need(10, dec!(5))];
        p.receipts = vec![open_po_receipt(20, dec!(5), 100, 1)];
        let r = plan(vec![p], &settings()).unwrap();
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].kind, ProposalKind::RescheduleIn);
        assert_eq!(r[0].need_date, d(10));
        assert_eq!(r[0].current_date, Some(d(20)));
        assert_eq!(r[0].target_kind, Some(TargetOrderKind::PurchaseOrder));
        assert_eq!(r[0].target_order_id, Some(id(100)));
    }

    #[test]
    fn same_day_receipts_choose_the_same_order_to_pull_regardless_of_input_order() {
        let mut item = bought(1, dec!(0), 3);
        item.requirements = vec![need(10, dec!(5))];
        item.receipts = vec![
            open_po_receipt(20, dec!(5), 102, 1),
            open_po_receipt(20, dec!(5), 101, 1),
        ];
        for _ in 0..2 {
            let proposals = plan(vec![item.clone()], &settings()).unwrap();
            let pull = proposals
                .iter()
                .find(|proposal| proposal.kind == ProposalKind::RescheduleIn)
                .unwrap();
            assert_eq!(pull.target_order_id, Some(id(101)));
            item.receipts.reverse();
        }
    }

    #[test]
    fn early_open_order_beyond_tolerance_emits_reschedule_out() {
        let mut p = bought(1, dec!(0), 3);
        // PO arrives day 5, demand is day 15 (> 3 day tolerance) -> push out to day 15.
        p.receipts = vec![open_po_receipt(5, dec!(5), 101, 1)];
        p.requirements = vec![need(15, dec!(5))];
        let r = plan(vec![p], &settings()).unwrap();
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].kind, ProposalKind::RescheduleOut);
        assert_eq!(r[0].need_date, d(15));
        assert_eq!(r[0].current_date, Some(d(5)));

        // Within 3-day tolerance (day 5 -> day 8): no reschedule_out.
        let mut p2 = bought(2, dec!(0), 3);
        p2.receipts = vec![open_po_receipt(5, dec!(5), 102, 1)];
        p2.requirements = vec![need(8, dec!(5))];
        assert!(plan(vec![p2], &settings()).unwrap().is_empty());
    }

    #[test]
    fn multi_line_po_reschedule_out_requires_all_lines_to_move() {
        // PO-200 has 2 lines arriving day 5. Product 1 doesn't need its line until day 20,
        // but Product 2 needs its line on day 6 (within tolerance) -> no whole-PO reschedule_out.
        let mut p1 = bought(1, dec!(0), 2);
        p1.receipts = vec![open_po_receipt(5, dec!(5), 200, 2)];
        p1.requirements = vec![need(20, dec!(5))];

        let mut p2 = bought(2, dec!(0), 2);
        p2.receipts = vec![open_po_receipt(5, dec!(5), 200, 2)];
        p2.requirements = vec![need(6, dec!(5))];

        assert!(plan(vec![p1.clone(), p2], &settings()).unwrap().is_empty());

        // When both lines can push out (day 15 and day 20), emit one PO reschedule_out to min (15).
        let mut p2_late = bought(2, dec!(0), 2);
        p2_late.receipts = vec![open_po_receipt(5, dec!(5), 200, 2)];
        p2_late.requirements = vec![need(15, dec!(5))];
        let r = plan(vec![p1, p2_late], &settings()).unwrap();
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].kind, ProposalKind::RescheduleOut);
        assert_eq!(r[0].need_date, d(15));
        assert_eq!(r[0].target_order_id, Some(id(200)));
    }

    #[test]
    fn sequential_delays_and_unapproved_buys_do_not_double_count_supply() {
        let mut p = bought(1, dec!(0), 0);
        p.requirements = vec![need(2, dec!(3)), need(10, dec!(5))];
        p.receipts = vec![open_po_receipt(5, dec!(5), 300, 1)];
        let r = plan(vec![p], &settings()).unwrap();
        assert!(r.iter().all(|x| x.kind != ProposalKind::RescheduleOut));
        assert!(r
            .iter()
            .any(|x| x.kind == ProposalKind::RescheduleIn && x.need_date == d(2)));
    }

    #[test]
    fn two_sequential_open_orders_for_same_demand_only_delay_one() {
        let mut p = bought(1, dec!(0), 0);
        p.receipts = vec![
            open_po_receipt(2, dec!(5), 401, 1),
            open_po_receipt(3, dec!(5), 402, 1),
        ];
        p.requirements = vec![need(10, dec!(5))];
        let r = plan(vec![p], &settings()).unwrap();
        assert_eq!(r.len(), 2);
        let p401 = r
            .iter()
            .find(|x| x.target_order_id == Some(id(401)))
            .unwrap();
        let p402 = r
            .iter()
            .find(|x| x.target_order_id == Some(id(402)))
            .unwrap();
        assert_eq!(p401.need_date, d(31));
        assert_eq!(p402.need_date, d(10));
    }

    #[test]
    fn multi_line_po_reschedule_in_emits_one_proposal_at_earliest_shortage() {
        let mut p1 = bought(1, dec!(0), 0);
        p1.receipts = vec![open_po_receipt(20, dec!(5), 500, 2)];
        p1.requirements = vec![need(12, dec!(5))];

        let mut p2 = bought(2, dec!(0), 0);
        p2.receipts = vec![open_po_receipt(20, dec!(5), 500, 2)];
        p2.requirements = vec![need(8, dec!(5))];

        let r = plan(vec![p1, p2], &settings()).unwrap();
        let pulls: Vec<_> = r
            .iter()
            .filter(|x| x.kind == ProposalKind::RescheduleIn)
            .collect();
        assert_eq!(pulls.len(), 1);
        assert_eq!(pulls[0].need_date, d(8));
        assert_eq!(pulls[0].target_order_id, Some(id(500)));
    }
}
