//! A transfer between warehouses on the screen, and what a scanned code means there (ADR 0155).

use std::collections::{HashMap, HashSet};

use rust_decimal::Decimal;
use tradocraft_api_client::inventory::{Location, Warehouse};
use tradocraft_api_client::picking::{ScanMatch, ScanResult};
use tradocraft_api_client::transfers::{
    TransferArrival, TransferArrivals, TransferLoss, TransferLosses, WarehouseTransfer,
    WarehouseTransferChange, WarehouseTransferDetail, WarehouseTransferInput,
    WarehouseTransferLine, WarehouseTransferLineInput,
};
use uuid::Uuid;

use crate::components::inputs::{format_decimal_clean, parse_decimal_input};
use crate::pages::desk::{amount, is_goods, not_for_here};

/// A step for goods that are on their way. It keeps the ids of its moves, so that sending it again
/// books nothing twice.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Step {
    Receive(TransferArrivals),
    Return(TransferArrivals),
    WriteOff(TransferLosses),
}

impl Step {
    /// How much of which line.
    fn quantities(&self) -> Vec<(Uuid, Decimal)> {
        match self {
            Self::Receive(a) | Self::Return(a) => {
                a.entries.iter().map(|e| (e.line_id, e.quantity)).collect()
            }
            Self::WriteOff(l) => l.entries.iter().map(|e| (e.line_id, e.quantity)).collect(),
        }
    }

    pub fn done(&self) -> &'static str {
        match self {
            Self::Receive(_) => "The goods are received.",
            Self::Return(_) => "The goods are back in stock where they were taken from.",
            Self::WriteOff(_) => "The goods are written off.",
        }
    }
}

#[derive(Debug, PartialEq)]
pub(super) enum Scanned {
    Said(String),
    /// Goods for the draft, and how they are called.
    Add(WarehouseTransferLineInput, String),
}

/// Goods with how much of them was entered.
pub(super) type Entered = Vec<(WarehouseTransferLine, Decimal)>;

#[derive(Clone)]
pub(super) struct Work {
    pub transfer: WarehouseTransfer,
    pub lines: Vec<WarehouseTransferLine>,
    warehouses: Vec<Warehouse>,
    /// Where the goods of a draft are taken from.
    pub from: Option<Uuid>,
    /// Where goods that arrive are put.
    pub into: Option<Uuid>,
    /// What was counted or typed per line that is still on its way, as typed.
    pub entered: HashMap<Uuid, String>,
}

/// The only one, when there is exactly one.
fn single<'a>(mut found: impl Iterator<Item = &'a Location>) -> Option<Uuid> {
    let first = found.next()?.id;
    found.next().is_none().then_some(first)
}

impl Work {
    pub fn new(d: WarehouseTransferDetail, warehouses: Vec<Warehouse>) -> Self {
        let mut work = Self {
            transfer: d.transfer,
            lines: d.lines,
            warehouses,
            from: None,
            into: None,
            entered: HashMap::new(),
        };
        work.settle();
        work
    }

    /// Shows the transfer as it is now. An answer that was overtaken by a newer one is left out.
    pub fn show(&mut self, d: WarehouseTransferDetail) {
        if d.transfer.version < self.transfer.version {
            return;
        }
        self.transfer = d.transfer;
        self.lines = d.lines;
        self.settle();
    }

    pub fn show_warehouses(&mut self, warehouses: Vec<Warehouse>) {
        self.warehouses = warehouses;
        self.settle();
    }

    /// Lets go of what does not fit any more, and chooses the places there is no choice about.
    fn settle(&mut self) {
        let from = self.locations(self.transfer.from_warehouse_id);
        if !from.iter().any(|l| Some(l.id) == self.from) {
            self.from = single(from.iter());
        }
        let into = self.locations(self.transfer.to_warehouse_id);
        if !into.iter().any(|l| Some(l.id) == self.into) {
            // Goods arrive at the receiving location, when there is one.
            self.into = single(into.iter().filter(|l| l.purpose == "receiving"))
                .or_else(|| single(into.iter()));
        }
        let open: HashSet<Uuid> = if self.on_its_way() {
            self.lines
                .iter()
                .filter(|l| l.open_quantity > Decimal::ZERO)
                .map(|l| l.id)
                .collect()
        } else {
            HashSet::new()
        };
        self.entered.retain(|id, _| open.contains(id));
    }

    pub fn is_draft(&self) -> bool {
        self.transfer.status == "draft"
    }

    pub fn on_its_way(&self) -> bool {
        self.transfer.status == "in_transit"
    }

    fn locations(&self, warehouse: Uuid) -> Vec<Location> {
        self.warehouses
            .iter()
            .filter(|w| w.id == warehouse)
            .flat_map(|w| &w.locations)
            .filter(|l| l.active)
            .cloned()
            .collect()
    }

    /// The places to choose from now: of the warehouse the goods leave, or once they left of the
    /// one they go to.
    pub fn places(&self) -> Vec<Location> {
        self.locations(if self.is_draft() {
            self.transfer.from_warehouse_id
        } else {
            self.transfer.to_warehouse_id
        })
    }

    pub fn place(&self) -> Option<Uuid> {
        if self.is_draft() {
            self.from
        } else {
            self.into
        }
    }

    pub fn set_place(&mut self, id: Option<Uuid>) {
        if self.is_draft() {
            self.from = id;
        } else {
            self.into = id;
        }
    }

    /// What to scan next.
    pub fn prompt(&self) -> &'static str {
        match (self.is_draft(), self.from) {
            (true, None) => "Scan the location the goods are taken from",
            (true, Some(_)) => "Scan the goods to add",
            _ => "Scan what arrived",
        }
    }

    // ---- the draft ----

    /// The draft with other goods on it.
    pub fn change(&self, lines: Vec<WarehouseTransferLineInput>) -> WarehouseTransferChange {
        let t = &self.transfer;
        WarehouseTransferChange {
            version: t.version,
            transfer: WarehouseTransferInput {
                from_warehouse_id: t.from_warehouse_id,
                to_warehouse_id: t.to_warehouse_id,
                expected_on: t.expected_on,
                note: t.note.clone(),
                lines,
            },
        }
    }

    /// The goods with `goods` added: to the line that has the same ones, or on a new line.
    pub fn with(&self, goods: WarehouseTransferLineInput) -> Vec<WarehouseTransferLineInput> {
        let mut lines: Vec<_> = self.lines.iter().map(as_input).collect();
        let same = lines.iter_mut().find(|l| {
            goods.serial_unit_id.is_none()
                && l.product_id == goods.product_id
                && l.from_location_id == goods.from_location_id
                && l.lot_id == goods.lot_id
        });
        match same {
            Some(line) => line.quantity += goods.quantity,
            None => lines.push(goods),
        }
        lines
    }

    pub fn without(&self, line: Uuid) -> Vec<WarehouseTransferLineInput> {
        self.lines
            .iter()
            .filter(|l| l.id != line)
            .map(as_input)
            .collect()
    }

    // ---- on its way ----

    fn counted(&self, line: Uuid) -> Decimal {
        self.entered
            .get(&line)
            .and_then(|text| parse_decimal_input(text))
            .unwrap_or_default()
    }

    pub fn everything_arrived(&mut self) {
        self.entered = self
            .lines
            .iter()
            .filter(|l| l.open_quantity > Decimal::ZERO)
            .map(|l| (l.id, format_decimal_clean(l.open_quantity)))
            .collect();
    }

    /// The lines with a quantity, or what is wrong with one.
    pub fn quantities(&self) -> Result<Entered, String> {
        let mut entered = Vec::new();
        for l in &self.lines {
            let Some(text) = self.entered.get(&l.id).filter(|t| !t.trim().is_empty()) else {
                continue;
            };
            let quantity = parse_decimal_input(text)
                .filter(|q| *q >= Decimal::ZERO)
                .ok_or_else(|| format!("{}: enter a number of 0 or more.", l.product_code))?;
            if quantity > l.open_quantity {
                return Err(too_many(l, l.open_quantity));
            }
            if quantity > Decimal::ZERO {
                entered.push((l.clone(), quantity));
            }
        }
        if entered.is_empty() {
            return Err("Enter the quantity of at least one line.".into());
        }
        Ok(entered)
    }

    /// Receiving what was entered.
    pub fn receipt(&self, new_id: impl Fn() -> Uuid) -> Result<Step, String> {
        let into = self
            .into
            .ok_or("Choose the location the goods are received in.")?;
        Ok(Step::Receive(arrivals(&self.quantities()?, new_id, |_| {
            into
        })))
    }

    /// Takes what was booked off what was counted; what was counted in the meantime stays.
    pub fn booked(&mut self, step: &Step) {
        for (line, quantity) in step.quantities() {
            let left = self.counted(line) - quantity;
            if left > Decimal::ZERO {
                self.entered.insert(line, format_decimal_clean(left));
            } else {
                self.entered.remove(&line);
            }
        }
    }

    // ---- scanning ----

    pub fn scan(&mut self, result: &ScanResult) -> Result<Scanned, String> {
        let code = &result.code;
        let places: Vec<_> = result
            .matches
            .iter()
            .filter(|m| m.kind == "location")
            .collect();
        let goods: Vec<_> = result.matches.iter().filter(|m| is_goods(m)).collect();
        match (places.as_slice(), goods.as_slice()) {
            ([place], []) => self.scan_place(place),
            ([], []) => Err(not_for_here(result)),
            ([], [only]) if self.is_draft() => self.scan_goods(code, only),
            ([], goods) if !self.is_draft() => self.scan_arrival(code, goods),
            _ => Err(ambiguous(code)),
        }
    }

    fn scan_place(&mut self, m: &ScanMatch) -> Result<Scanned, String> {
        if !self.places().iter().any(|l| Some(l.id) == m.location_id) {
            return Err(format!(
                "{} is not a location of {}.",
                m.label,
                if self.is_draft() {
                    &self.transfer.from_warehouse_code
                } else {
                    &self.transfer.to_warehouse_code
                }
            ));
        }
        self.set_place(m.location_id);
        Ok(Scanned::Said(format!("Location {}", m.label)))
    }

    fn scan_goods(&self, code: &str, m: &ScanMatch) -> Result<Scanned, String> {
        let not_in_stock =
            || format!("{code} is not in stock: no such lot or serial unit to take.");
        if m.lot_number.is_some() && m.lot_id.is_none()
            || m.serial_number.is_some() && m.serial_unit_id.is_none()
        {
            return Err(not_in_stock());
        }
        let Some(product_id) = m.product_id else {
            return Err(format!("{code} does not belong here."));
        };
        match m.tracking.as_deref() {
            Some("lot") if m.lot_id.is_none() => return Err("Scan the lot".into()),
            Some("serial") if m.serial_unit_id.is_none() => {
                return Err("Scan the serial number".into())
            }
            _ => {}
        }
        let serial = m.serial_unit_id.is_some();
        if serial
            && self
                .lines
                .iter()
                .any(|l| l.serial_unit_id == m.serial_unit_id)
        {
            return Err(format!("{code} is already on this transfer."));
        }
        // A serial unit is where the stock says it is; other goods are at the place scanned last.
        let from = if serial { m.location_id } else { self.from };
        if serial && !self.places().iter().any(|l| Some(l.id) == from) {
            return Err(not_in_stock());
        }
        let from_location_id =
            from.ok_or("Scan or choose the location the goods are taken from first.")?;
        let quantity = if serial {
            Decimal::ONE
        } else {
            m.quantity.unwrap_or(Decimal::ONE)
        };
        let goods = WarehouseTransferLineInput {
            product_id,
            from_location_id,
            lot_id: m.lot_id,
            serial_unit_id: m.serial_unit_id,
            quantity,
        };
        Ok(Scanned::Add(goods, m.label.clone()))
    }

    fn scan_arrival(&mut self, code: &str, goods: &[&ScanMatch]) -> Result<Scanned, String> {
        let fits: Vec<(&WarehouseTransferLine, &ScanMatch)> = self
            .lines
            .iter()
            .flat_map(|l| goods.iter().map(move |m| (l, *m)))
            .filter(|(l, m)| {
                m.product_id == Some(l.product_id)
                    && (m.lot_number.is_none() || m.lot_id.is_some() && m.lot_id == l.lot_id)
                    && (m.serial_number.is_none()
                        || m.serial_unit_id.is_some() && m.serial_unit_id == l.serial_unit_id)
            })
            .collect();
        let Some(&(first, m)) = fits.first() else {
            return Err(format!("{code} is not on this transfer."));
        };
        if fits.iter().any(|(l, _)| l.product_id != first.product_id) {
            return Err(ambiguous(code));
        }
        // A code of the product alone does not say which lot or unit it is.
        if first.tracking == "serial" && m.serial_unit_id.is_none() {
            return Err("Scan the serial number".into());
        }
        if first.tracking == "lot"
            && m.lot_id.is_none()
            && fits.iter().any(|(l, _)| l.lot_id != first.lot_id)
        {
            return Err("Scan the lot".into());
        }
        let quantity = m.quantity.unwrap_or(Decimal::ONE);
        // The same goods can be on several lines, taken from different places.
        let room = fits
            .iter()
            .find(|(l, _)| self.counted(l.id) + quantity <= l.open_quantity);
        let Some(&(line, _)) = room else {
            let mut seen = HashSet::new();
            let open = fits
                .iter()
                .filter(|(l, _)| seen.insert(l.id))
                .map(|(l, _)| l.open_quantity)
                .sum();
            return Err(too_many(first, open));
        };
        let now = self.counted(line.id) + quantity;
        let said = format!(
            "{}: {} of {}",
            m.label,
            amount(now, &line.unit),
            amount(line.open_quantity, &line.unit)
        );
        let id = line.id;
        self.entered.insert(id, format_decimal_clean(now));
        Ok(Scanned::Said(said))
    }
}

fn as_input(l: &WarehouseTransferLine) -> WarehouseTransferLineInput {
    WarehouseTransferLineInput {
        product_id: l.product_id,
        from_location_id: l.from_location_id,
        lot_id: l.lot_id,
        serial_unit_id: l.serial_unit_id,
        quantity: l.quantity,
    }
}

fn ambiguous(code: &str) -> String {
    format!("{code} stands for several records: choose by hand.")
}

fn too_many(line: &WarehouseTransferLine, open: Decimal) -> String {
    format!(
        "Only {} of {} is still on its way.",
        amount(open, &line.unit),
        line.product_code
    )
}

fn arrivals(
    entered: &Entered,
    new_id: impl Fn() -> Uuid,
    place: impl Fn(&WarehouseTransferLine) -> Uuid,
) -> TransferArrivals {
    TransferArrivals {
        entries: entered
            .iter()
            .map(|(line, quantity)| TransferArrival {
                id: new_id(),
                line_id: line.id,
                quantity: *quantity,
                location_id: place(line),
            })
            .collect(),
    }
}

/// Everything goes back to where it was taken from.
pub(super) fn sent_back(entered: &Entered, new_id: impl Fn() -> Uuid) -> Step {
    Step::Return(arrivals(entered, new_id, |line| line.from_location_id))
}

pub(super) fn written_off(entered: &Entered, note: String, new_id: impl Fn() -> Uuid) -> Step {
    Step::WriteOff(TransferLosses {
        entries: entered
            .iter()
            .map(|(line, quantity)| TransferLoss {
                id: new_id(),
                line_id: line.id,
                quantity: *quantity,
            })
            .collect(),
        note,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};

    fn id(n: u128) -> Uuid {
        Uuid::from_u128(n)
    }

    /// Two warehouses: A (10) with two locations, and B (20) with a receiving and a storage one.
    fn warehouses() -> Vec<Warehouse> {
        let warehouse = |n: u128, code: &str, places: &[(u128, &str, &str)]| {
            let locations: Vec<_> = places
                .iter()
                .map(|(n, code, purpose)| {
                    json!({
                        "id": id(*n), "warehouse_id": id(n / 10 * 10), "code": code, "name": "",
                        "purpose": purpose, "active": true
                    })
                })
                .collect();
            json!({
                "id": id(n), "code": code, "name": code, "kind": "warehouse", "active": true,
                "locations": locations
            })
        };
        serde_json::from_value(json!([
            warehouse(10, "A", &[(11, "A-1", "storage"), (12, "A-2", "storage")]),
            warehouse(
                20,
                "B",
                &[(21, "DOCK", "receiving"), (22, "B-1", "storage")]
            ),
        ]))
        .unwrap()
    }

    fn detail(status: &str, version: i64, lines: Vec<Value>) -> WarehouseTransferDetail {
        serde_json::from_value(json!({
            "transfer": {
                "id": id(1), "number": "TR-1", "status": status, "version": version,
                "from_warehouse_id": id(10), "from_warehouse_code": "A", "from_warehouse_name": "A",
                "to_warehouse_id": id(20), "to_warehouse_code": "B", "to_warehouse_name": "B",
                "note": "by van", "created_by_name": "Me", "created_at": "2026-12-01T08:00:00Z",
                "line_count": lines.len(), "open_line_count": lines.len()
            },
            "lines": lines
        }))
        .unwrap()
    }

    fn line(n: u128, product: u128, from: u128, quantity: &str) -> Value {
        json!({
            "id": id(n), "product_id": id(product), "product_code": format!("P{product}"),
            "product_name": "Product", "unit": "pcs", "tracking": "none",
            "from_location_id": id(from), "from_location": "A/A-1", "quantity": quantity,
            "received_quantity": "0", "returned_quantity": "0", "lost_quantity": "0",
            "open_quantity": quantity
        })
    }

    fn with(mut base: Value, more: Value) -> Value {
        for (key, value) in more.as_object().unwrap() {
            base[key] = value.clone();
        }
        base
    }

    fn work(status: &str, lines: Vec<Value>) -> Work {
        Work::new(detail(status, 1, lines), warehouses())
    }

    fn scan(matches: Vec<Value>) -> ScanResult {
        serde_json::from_value(json!({ "code": "X", "matches": matches })).unwrap()
    }

    fn product(n: u128) -> Value {
        json!({"kind": "product", "id": id(n), "label": format!("P{n}"), "product_id": id(n), "tracking": "none"})
    }

    fn place(n: u128) -> Value {
        json!({"kind": "location", "id": id(n), "label": format!("L{n}"), "location_id": id(n)})
    }

    #[test]
    fn places_without_a_choice_are_chosen() {
        let w = work("draft", vec![]);
        // Two places to take from; one receiving location to arrive at.
        assert_eq!((w.from, w.into), (None, Some(id(21))));
        assert_eq!(w.places().len(), 2);
        let mut one = warehouses();
        one[0].locations[1].active = false;
        one[1].locations.remove(0);
        let w = Work::new(detail("in_transit", 1, vec![]), one);
        assert_eq!((w.from, w.into), (Some(id(11)), Some(id(22))));
    }

    #[test]
    fn scanned_goods_are_added_from_the_scanned_place() {
        let mut w = work("draft", vec![line(1, 5, 11, "2")]);
        assert!(w
            .scan(&scan(vec![product(5)]))
            .unwrap_err()
            .contains("taken from first"));
        // Not a place of the other warehouse.
        assert_eq!(
            w.scan(&scan(vec![place(21)])).unwrap_err(),
            "L21 is not a location of A."
        );
        assert!(w.scan(&scan(vec![place(11)])).is_ok());
        let Ok(Scanned::Add(goods, label)) =
            w.scan(&scan(vec![with(product(5), json!({"quantity": "6"}))]))
        else {
            panic!("goods expected");
        };
        assert_eq!((label.as_str(), goods.quantity), ("P5", Decimal::from(6)));
        // On the line that has the same goods from the same place, else on a new one.
        let lines = w.with(goods.clone());
        assert_eq!((lines.len(), lines[0].quantity), (1, Decimal::from(8)));
        let elsewhere = WarehouseTransferLineInput {
            from_location_id: id(12),
            ..goods
        };
        assert_eq!(w.with(elsewhere).len(), 2);
        assert!(w.without(id(1)).is_empty());
        // Changing the goods keeps what else the draft says.
        let change = w.change(lines);
        assert_eq!(
            (change.version, change.transfer.note.as_str()),
            (1, "by van")
        );
        // Two kinds of goods with one code, or goods and a place.
        for matches in [vec![product(5), product(6)], vec![product(5), place(11)]] {
            assert!(w.scan(&scan(matches)).unwrap_err().contains("several"));
        }
    }

    #[test]
    fn a_draft_takes_known_lots_and_units_only() {
        let on_it = with(
            line(1, 5, 11, "1"),
            json!({"tracking": "serial", "serial_unit_id": id(70), "serial_number": "S70"}),
        );
        let mut w = work("draft", vec![on_it]);
        w.from = Some(id(11));
        let mut said = |more: Value| match w.scan(&scan(vec![with(product(5), more)])) {
            Ok(Scanned::Add(goods, _)) => Ok(goods),
            Ok(other) => panic!("{other:?}"),
            Err(text) => Err(text),
        };
        assert_eq!(
            said(json!({"tracking": "lot"})).unwrap_err(),
            "Scan the lot"
        );
        assert_eq!(
            said(json!({"tracking": "serial"})).unwrap_err(),
            "Scan the serial number"
        );
        assert!(said(json!({"tracking": "lot", "lot_number": "NEW"}))
            .unwrap_err()
            .contains("not in stock"));
        let unit = |n: u128, at: u128| {
            json!({
                "tracking": "serial", "serial_unit_id": id(n), "serial_number": "S",
                "location_id": id(at)
            })
        };
        assert!(said(unit(70, 11)).unwrap_err().contains("already on"));
        assert!(said(unit(71, 21)).unwrap_err().contains("not in stock"));
        // From where it is, not from the place scanned last.
        assert_eq!(said(unit(71, 12)).unwrap().from_location_id, id(12));
        let lot = said(json!({"tracking": "lot", "lot_id": id(8), "lot_number": "L"})).unwrap();
        assert_eq!((lot.lot_id, lot.from_location_id), (Some(id(8)), id(11)));
    }

    #[test]
    fn arrivals_are_counted_on_a_line_with_room() {
        let mut w = work(
            "in_transit",
            vec![
                line(1, 5, 11, "2"),
                line(2, 5, 12, "1"),
                line(3, 6, 11, "4"),
            ],
        );
        let five = scan(vec![product(5)]);
        for said in [
            "P5: 1 pcs of 2 pcs",
            "P5: 2 pcs of 2 pcs",
            "P5: 1 pcs of 1 pcs",
        ] {
            assert_eq!(w.scan(&five), Ok(Scanned::Said(said.into())));
        }
        assert_eq!(
            w.scan(&five).unwrap_err(),
            "Only 3 pcs of P5 is still on its way."
        );
        assert!(w
            .scan(&scan(vec![product(7)]))
            .unwrap_err()
            .contains("not on this transfer"));
        assert!(w
            .scan(&scan(vec![product(5), product(6)]))
            .unwrap_err()
            .contains("several"));
        // Another product with the same code that is not on the transfer is no trouble.
        assert!(w.scan(&scan(vec![product(6), product(7)])).is_ok());
        assert!(w.scan(&scan(vec![place(22)])).is_ok());
        let Ok(Step::Receive(all)) = w.receipt(Uuid::new_v4) else {
            panic!("a receipt expected");
        };
        assert_eq!(all.entries.len(), 3);
        assert!(all.entries.iter().all(|e| e.location_id == id(22)));
    }

    #[test]
    fn arrivals_need_the_lot_or_unit_when_there_are_several() {
        let lot = |n: u128, lot: u128| {
            with(
                line(n, 5, 11, "2"),
                json!({"tracking": "lot", "lot_id": id(lot), "lot_number": "L"}),
            )
        };
        let mut w = work("in_transit", vec![lot(1, 80), lot(2, 81)]);
        let bare = scan(vec![product(5)]);
        assert_eq!(w.scan(&bare).unwrap_err(), "Scan the lot");
        let second = with(product(5), json!({"lot_id": id(81), "lot_number": "L"}));
        assert!(w.scan(&scan(vec![second])).is_ok());
        assert_eq!(w.entered.get(&id(2)).map(String::as_str), Some("1"));
        let unknown = with(product(5), json!({"lot_number": "L9"}));
        assert!(w.scan(&scan(vec![unknown])).is_err());
        // One lot: the product says enough.
        assert!(work("in_transit", vec![lot(1, 80)]).scan(&bare).is_ok());
        let unit = with(line(1, 5, 11, "1"), json!({"tracking": "serial"}));
        assert_eq!(
            work("in_transit", vec![unit]).scan(&bare).unwrap_err(),
            "Scan the serial number"
        );
    }

    #[test]
    fn quantities_are_checked_and_taken_off_once_booked() {
        let mut w = work(
            "in_transit",
            vec![line(1, 5, 12, "2.5"), line(2, 6, 11, "4")],
        );
        assert!(w.quantities().unwrap_err().contains("at least one"));
        w.entered.insert(id(1), "abc".into());
        assert_eq!(
            w.quantities().unwrap_err(),
            "P5: enter a number of 0 or more."
        );
        w.entered.insert(id(1), "3".into());
        assert!(w.quantities().unwrap_err().contains("Only 2.5 pcs"));
        w.everything_arrived();
        w.entered.insert(id(2), "0".into());
        let entered = w.quantities().unwrap();
        assert_eq!(entered.len(), 1);
        let Step::Return(back) = sent_back(&entered, || id(99)) else {
            panic!("a return expected");
        };
        assert_eq!(back.entries[0].location_id, id(12));

        // One more was counted while a part was booked.
        w.entered.insert(id(2), "3".into());
        let step = written_off(
            &[(w.lines[1].clone(), Decimal::TWO)].to_vec(),
            "".into(),
            || id(99),
        );
        w.booked(&step);
        assert_eq!(w.entered.get(&id(2)).map(String::as_str), Some("1"));
        w.into = None;
        assert!(w.receipt(|| id(99)).unwrap_err().contains("received in"));
    }

    #[test]
    fn an_overtaken_answer_is_left_out() {
        let mut w = work("in_transit", vec![line(1, 5, 11, "2")]);
        w.everything_arrived();
        w.show(detail("draft", 0, vec![]));
        assert!(w.on_its_way() && w.entered.len() == 1);
        let rest = with(line(1, 5, 11, "2"), json!({"open_quantity": "0"}));
        w.show(detail("done", 2, vec![rest]));
        assert!(!w.on_its_way() && w.entered.is_empty());
    }
}
