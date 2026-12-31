//! What is being brought to a picking location, and what a scanned code means there (ADR 0156).

use rust_decimal::Decimal;
use tradocraft_api_client::inventory::{
    ReplenishmentInput, ReplenishmentLine, ReplenishmentList, ReplenishmentProposal, StockMove,
    Warehouse,
};
use tradocraft_api_client::picking::{ScanMatch, ScanResult};
use tradocraft_api_client::{ApiError, Client};
use uuid::Uuid;

use super::guided::{self, keep_named, Scanned};
use crate::components::inputs::{format_decimal_clean, parse_decimal_input};
use crate::pages::desk::{amount, is_goods, not_for_here};

/// Goods to bring from one storage location to one picking location.
#[derive(Clone, PartialEq)]
pub(super) struct Task {
    pub line: ReplenishmentLine,
    pub from: ReplenishmentProposal,
}

/// The level that is filled, and where the goods come from.
pub(super) type Key = (Uuid, Uuid, Option<Uuid>);

impl Task {
    pub fn key(&self) -> Key {
        (self.line.level_id, self.from.location_id, self.from.lot_id)
    }

    /// What to take, and from where to where.
    fn take(&self) -> String {
        format!(
            "{}: take it from {} to {}",
            self.line.product_code, self.from.location, self.line.location
        )
    }
}

/// Whether storage cannot fill the location, or not completely.
pub(super) fn is_short(line: &ReplenishmentLine) -> bool {
    line.proposals.iter().map(|p| p.quantity).sum::<Decimal>() < line.quantity
}

/// The list of a warehouse, and the goods in hand.
#[derive(Clone)]
pub(super) struct Work {
    pub list: ReplenishmentList,
    selected: Option<Key>,
    pub unit: Option<Uuid>,
    /// As typed.
    pub quantity: String,
    /// The goods in hand were booked: what is left of them gets a quantity of its own.
    booked: bool,
}

impl Work {
    pub fn tasks(&self) -> Vec<Task> {
        self.list
            .lines
            .iter()
            .flat_map(|line| {
                line.proposals.iter().map(|from| Task {
                    line: line.clone(),
                    from: from.clone(),
                })
            })
            .collect()
    }

    pub fn task(&self) -> Option<Task> {
        let selected = self.selected?;
        self.tasks().into_iter().find(|t| t.key() == selected)
    }

    /// Takes the goods in hand, with the quantity proposed for them.
    pub fn select(&mut self, selected: Option<Key>) {
        self.selected = selected;
        self.unit = None;
        let task = self.task();
        self.quantity = match &task {
            None => String::new(),
            Some(t) if t.line.tracking == "serial" => "1".into(),
            Some(t) => format_decimal_clean(t.from.quantity),
        };
        self.selected = task.as_ref().map(Task::key);
    }

    /// The picking location books the move; a storage location shows what to take there.
    fn scan_place(&mut self, code: &str, id: Uuid) -> Result<Scanned, String> {
        let tasks = self.tasks();
        let in_hand = self.task();
        if in_hand.as_ref().is_some_and(|t| t.line.location_id == id) {
            return Ok(Scanned::Book);
        }
        // The same goods for another picking location: how much goes there is shown first.
        let same_goods = tasks.iter().find(|t| {
            t.line.location_id == id
                && in_hand.as_ref().is_some_and(|h| {
                    h.line.product_id == t.line.product_id
                        && h.from.location_id == t.from.location_id
                        && h.from.lot_id == t.from.lot_id
                })
        });
        let to_take = || {
            in_hand
                .as_ref()
                .filter(|t| t.from.location_id == id)
                .or_else(|| tasks.iter().find(|t| t.from.location_id == id))
        };
        let Some(next) = same_goods.or_else(to_take) else {
            return Err(
                if in_hand.is_none() && tasks.iter().any(|t| t.line.location_id == id) {
                    "Scan or choose the goods first.".into()
                } else {
                    format!("{code} is not on this list.")
                },
            );
        };
        if Some(next.key()) != self.selected {
            self.select(Some(next.key()));
        }
        Ok(Scanned::Next(next.take()))
    }
}

impl guided::Work for Work {
    type List = ReplenishmentList;
    type Input = ReplenishmentInput;

    const PAGE: &'static str = "replenishment";
    const HOME: &'static str = "picking";

    async fn fetch(client: Client, warehouse: Uuid) -> Result<ReplenishmentList, ApiError> {
        client.replenishment_list(warehouse).await
    }

    async fn send(client: Client, input: &ReplenishmentInput) -> Result<StockMove, ApiError> {
        client.replenish(input).await
    }

    fn new(_: &Warehouse, list: ReplenishmentList) -> Self {
        Self {
            list,
            selected: None,
            unit: None,
            quantity: String::new(),
            booked: false,
        }
    }

    /// Takes the list as it is now. What was typed stays as long as nothing changed about the
    /// goods in hand.
    fn show(&mut self, _: &Warehouse, list: ReplenishmentList) {
        let before = self.task();
        self.list = list;
        if std::mem::take(&mut self.booked) || self.task() != before {
            self.select(self.selected);
        }
    }

    fn booked(&mut self) {
        self.booked = true;
    }

    fn prompt(&self) -> String {
        match self.task() {
            None => "Scan the goods".into(),
            Some(t) if t.line.tracking == "serial" && self.unit.is_none() => {
                "Scan the serial number".into()
            }
            Some(t) => format!("Scan location {}", t.line.location),
        }
    }

    fn scan(&mut self, result: &ScanResult) -> Result<Scanned, String> {
        let ambiguous = || {
            format!(
                "{} stands for several records: choose by hand.",
                result.code
            )
        };
        let place = result
            .matches
            .iter()
            .filter(|m| m.kind == "location")
            .find_map(|m| m.location_id);
        if let Some(place) = place {
            // A place books the move, so it has to be a place and nothing else.
            if result.matches.iter().any(is_goods) {
                return Err(ambiguous());
            }
            return self.scan_place(&result.code, place);
        }
        let mut found: Vec<(Task, &ScanMatch)> = Vec::new();
        for task in self.tasks() {
            for m in result.matches.iter().filter(|m| is_goods(m)) {
                let fits = m.product_id == Some(task.line.product_id)
                    // A lot or unit nobody knows cannot stand here.
                    && (m.lot_number.is_none() || m.lot_id.is_some() && m.lot_id == task.from.lot_id)
                    && (m.serial_number.is_none() && m.serial_unit_id.is_none()
                        || task.from.serial_units.iter().any(|u| Some(u.id) == m.serial_unit_id));
                if fits {
                    found.push((task.clone(), m));
                }
            }
        }
        keep_named(&mut found);
        // The goods in hand, when the code fits them too; otherwise the first to do.
        let in_hand = found.iter().find(|(t, _)| Some(t.key()) == self.selected);
        let Some((task, scanned)) = in_hand.or(found.first()) else {
            return Err(if result.matches.iter().any(is_goods) {
                format!("{} is not on this list.", result.code)
            } else {
                not_for_here(result)
            });
        };
        if found
            .iter()
            .any(|(t, _)| t.line.product_id != task.line.product_id)
        {
            return Err(ambiguous());
        }
        if Some(task.key()) != self.selected {
            self.select(Some(task.key()));
        }
        if scanned.serial_unit_id.is_some() {
            self.unit = scanned.serial_unit_id;
        }
        Ok(Scanned::Next(task.take()))
    }

    fn booking(&self, id: Uuid) -> Result<(ReplenishmentInput, String), String> {
        let task = self.task().ok_or("Scan or choose the goods first.")?;
        // More than proposed is fine: a box is not opened for it.
        let quantity = parse_decimal_input(&self.quantity)
            .filter(|q| *q > Decimal::ZERO)
            .ok_or("Enter a quantity above 0.")?;
        if task.line.tracking == "serial" && self.unit.is_none() {
            return Err("Scan or choose the serial number first.".into());
        }
        let done = format!(
            "{} {} moved to {}",
            amount(quantity, &task.line.unit),
            task.line.product_code,
            task.line.location
        );
        let input = ReplenishmentInput {
            id,
            product_id: task.line.product_id,
            lot_id: task.from.lot_id,
            serial_unit_id: self.unit,
            from_location_id: task.from.location_id,
            to_location_id: task.line.location_id,
            quantity,
        };
        Ok((input, done))
    }
}

#[cfg(test)]
mod tests {
    use super::guided::Work as _;
    use super::*;
    use serde_json::{json, Value};

    fn id(n: u128) -> Uuid {
        Uuid::from_u128(n)
    }

    /// A picking location `to` that is filled from the given storage locations and lots.
    fn line(product: u128, to: u128, from: &[(u128, Option<u128>, &str)]) -> Value {
        let proposals: Vec<_> = from
            .iter()
            .map(|(n, lot, quantity)| {
                json!({
                    "location_id": id(*n), "location": format!("MAIN/S{n}"), "quantity": quantity,
                    "lot_id": lot.map(id), "lot_number": lot.map(|l| format!("LOT{l}")),
                    "serial_units": []
                })
            })
            .collect();
        json!({
            "level_id": id(product * 100 + to), "product_id": id(product),
            "product_code": format!("P{product}"), "product_name": "Product", "unit": "pcs",
            "tracking": "none", "location_id": id(to), "location": format!("MAIN/F{to}"),
            "on_hand": "1", "min_quantity": "5", "max_quantity": "11", "quantity": "10",
            "proposals": proposals, "no_room": false
        })
    }

    fn list(lines: Vec<Value>) -> ReplenishmentList {
        serde_json::from_value(json!({
            "warehouse_id": id(9), "has_levels": true, "lines": lines
        }))
        .unwrap()
    }

    fn main_warehouse() -> Warehouse {
        serde_json::from_value(json!({
            "id": id(9), "code": "MAIN", "name": "Main", "kind": "warehouse", "active": true,
            "locations": []
        }))
        .unwrap()
    }

    fn work(lines: Vec<Value>) -> Work {
        Work::new(&main_warehouse(), list(lines))
    }

    fn code(matches: Vec<ScanMatch>) -> ScanResult {
        ScanResult {
            code: "CODE".into(),
            problem: None,
            matches,
        }
    }

    fn place(n: u128) -> ScanResult {
        code(vec![ScanMatch {
            kind: "location".into(),
            location_id: Some(id(n)),
            ..Default::default()
        }])
    }

    fn product(n: u128) -> ScanMatch {
        ScanMatch {
            kind: "product".into(),
            product_id: Some(id(n)),
            ..Default::default()
        }
    }

    #[test]
    fn goods_then_the_picking_location() {
        let mut w = work(vec![line(10, 1, &[(2, None, "7"), (3, None, "3")])]);
        assert_eq!(w.prompt(), "Scan the goods");
        assert!(w.scan(&place(1)).unwrap_err().contains("first"));
        assert!(w.scan(&place(77)).unwrap_err().contains("not on this list"));
        assert!(w.scan(&code(vec![product(11)])).is_err());
        assert_eq!(
            w.scan(&code(vec![product(10)])),
            Ok(Scanned::Next("P10: take it from MAIN/S2 to MAIN/F1".into()))
        );
        assert_eq!(
            (w.prompt().as_str(), w.quantity.as_str()),
            ("Scan location MAIN/F1", "7")
        );
        assert_eq!(w.scan(&place(1)), Ok(Scanned::Book));
        let (input, done) = w.booking(id(99)).unwrap();
        assert_eq!(done, "7 pcs P10 moved to MAIN/F1");
        assert_eq!(
            (input.id, input.from_location_id, input.to_location_id),
            (id(99), id(2), id(1))
        );
        // A code that is also a product never books.
        let mut both = place(1);
        both.matches.push(product(10));
        assert!(w.scan(&both).is_err());
    }

    #[test]
    fn a_storage_location_shows_what_to_take_there() {
        let mut w = work(vec![
            line(10, 1, &[(2, None, "7")]),
            line(11, 1, &[(3, None, "4"), (2, None, "1")]),
        ]);
        w.scan(&place(3)).unwrap();
        assert_eq!(w.task().unwrap().line.product_id, id(11));
        // The goods in hand stay when they are from the scanned place, with what was typed.
        w.scan(&place(2)).unwrap();
        assert_eq!(w.task().unwrap().line.product_id, id(10));
        w.quantity = "2".into();
        assert!(matches!(w.scan(&place(2)), Ok(Scanned::Next(_))));
        assert_eq!(w.quantity, "2");
    }

    #[test]
    fn the_same_goods_for_another_location_are_shown_before_they_are_booked() {
        let mut w = work(vec![
            line(10, 1, &[(2, None, "7")]),
            line(10, 4, &[(2, None, "3")]),
        ]);
        w.scan(&code(vec![product(10)])).unwrap();
        assert!(matches!(w.scan(&place(4)), Ok(Scanned::Next(_))));
        assert_eq!(w.quantity, "3");
        assert_eq!(w.scan(&place(4)), Ok(Scanned::Book));
        assert_eq!(w.booking(id(99)).unwrap().0.to_location_id, id(4));
    }

    #[test]
    fn the_lot_in_hand_is_the_scanned_one() {
        let mut w = work(vec![line(10, 1, &[(2, Some(20), "7"), (2, Some(21), "3")])]);
        let lot = |lot_id: Option<Uuid>| ScanMatch {
            kind: "lot".into(),
            lot_id,
            lot_number: Some("LOT".into()),
            ..product(10)
        };
        assert!(w.scan(&code(vec![lot(None)])).is_err());
        // The first to do is the one that expires first.
        w.scan(&code(vec![product(10)])).unwrap();
        assert_eq!(w.booking(id(99)).unwrap().0.lot_id, Some(id(20)));
        w.scan(&code(vec![lot(Some(id(21)))])).unwrap();
        w.scan(&code(vec![product(10)])).unwrap();
        assert_eq!(w.booking(id(99)).unwrap().0.lot_id, Some(id(21)));
    }

    #[test]
    fn a_lot_goes_before_the_product_with_the_same_code() {
        let mut w = work(vec![line(10, 1, &[(2, Some(20), "7"), (2, Some(21), "3")])]);
        w.scan(&code(vec![product(10)])).unwrap();
        let named = |n: u128| ScanMatch {
            kind: "lot".into(),
            lot_id: Some(id(n)),
            lot_number: Some("CODE".into()),
            ..product(10)
        };
        w.scan(&code(vec![product(10), named(21)])).unwrap();
        assert_eq!(w.booking(id(99)).unwrap().0.lot_id, Some(id(21)));
        // A lot that is not here does not stop the code of the product.
        w.scan(&code(vec![product(10), named(22)])).unwrap();
        assert_eq!(w.booking(id(99)).unwrap().0.lot_id, Some(id(21)));
    }

    #[test]
    fn a_code_for_more_products_is_not_guessed() {
        let mut w = work(vec![
            line(10, 1, &[(2, None, "7")]),
            line(11, 1, &[(2, None, "4")]),
        ]);
        let both = code(vec![product(10), product(11)]);
        assert!(w.scan(&both).unwrap_err().contains("several"));
        assert!(w.task().is_none());
    }

    #[test]
    fn a_unit_is_named_first() {
        let mut l = line(10, 1, &[(2, None, "2")]);
        l["tracking"] = json!("serial");
        l["proposals"][0]["serial_units"] = json!([{"id": id(30), "serial_number": "SN30"}]);
        let mut w = work(vec![l]);
        w.scan(&code(vec![product(10)])).unwrap();
        assert_eq!(
            (w.prompt().as_str(), w.quantity.as_str()),
            ("Scan the serial number", "1")
        );
        assert!(w.booking(id(99)).unwrap_err().contains("serial number"));
        let unit = |n: u128| ScanMatch {
            kind: "serial_unit".into(),
            serial_unit_id: Some(id(n)),
            ..product(10)
        };
        assert!(w.scan(&code(vec![unit(31)])).is_err());
        w.scan(&code(vec![unit(30)])).unwrap();
        assert_eq!(w.booking(id(99)).unwrap().0.serial_unit_id, Some(id(30)));
    }

    #[test]
    fn the_quantity_may_be_more_than_proposed_but_not_nothing() {
        let mut w = work(vec![line(10, 1, &[(2, None, "7")])]);
        w.scan(&code(vec![product(10)])).unwrap();
        for wrong in ["", "x", "0", "-1"] {
            w.quantity = wrong.into();
            assert!(w.booking(id(99)).is_err(), "{wrong}");
        }
        w.quantity = "12".into();
        assert_eq!(w.booking(id(99)).unwrap().0.quantity, Decimal::from(12));
    }

    #[test]
    fn a_new_list_keeps_what_was_typed_while_the_goods_are_the_same() {
        let main = main_warehouse();
        let one = || line(10, 1, &[(2, None, "7")]);
        let mut w = work(vec![one()]);
        w.scan(&code(vec![product(10)])).unwrap();
        w.quantity = "4".into();
        w.show(&main, list(vec![one(), line(11, 1, &[])]));
        assert_eq!(w.quantity, "4");
        w.booked();
        w.show(&main, list(vec![one()]));
        assert_eq!(w.quantity, "7");
        w.show(&main, list(vec![line(10, 1, &[(2, None, "3")])]));
        assert_eq!(w.quantity, "3");
        w.show(&main, list(vec![]));
        assert!(w.task().is_none());
        assert_eq!(w.prompt(), "Scan the goods");
    }

    #[test]
    fn a_location_that_storage_cannot_fill_is_short() {
        let short = |from: &[(u128, Option<u128>, &str)]| {
            is_short(&serde_json::from_value(line(10, 1, from)).unwrap())
        };
        assert!(short(&[]));
        assert!(short(&[(2, None, "7"), (3, None, "2.5")]));
        assert!(!short(&[(2, None, "7"), (3, None, "3")]));
    }
}
