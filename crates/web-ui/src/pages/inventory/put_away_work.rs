//! What is being put away, and what a scanned code means there (ADR 0154).

use rust_decimal::Decimal;
use tradocraft_api_client::inventory::{
    Location, PutAwayInput, PutAwayLine, PutAwayList, StockMove, Warehouse,
};
use tradocraft_api_client::picking::{ScanMatch, ScanResult};
use tradocraft_api_client::{ApiError, Client};
use uuid::Uuid;

use super::guided::{self, keep_named, Scanned};
use crate::components::inputs::{format_decimal_clean, parse_decimal_input};
use crate::pages::desk::{amount, is_goods, not_for_here};

const NO_PLACE: &str = "Choose where it goes.";

/// Whether goods can be put away in a location.
fn takes_goods(l: &Location) -> bool {
    l.active && matches!(l.purpose.as_str(), "storage" | "picking" | "quarantine")
}

/// Where goods stand and what they are; one line of the list each.
pub(super) type Key = (Uuid, Uuid, Option<Uuid>);

pub(super) fn key(line: &PutAwayLine) -> Key {
    (line.location_id, line.product_id, line.lot_id)
}

/// The list of a warehouse, and the goods in hand.
#[derive(Clone)]
pub(super) struct Work {
    pub list: PutAwayList,
    warehouse_code: String,
    pub places: Vec<Location>,
    selected: Option<Key>,
    pub place: Option<Uuid>,
    pub unit: Option<Uuid>,
    /// As typed.
    pub quantity: String,
    /// The goods in hand were booked: what is left of them gets a proposal of its own.
    booked: bool,
}

fn places(warehouse: &Warehouse) -> Vec<Location> {
    warehouse
        .locations
        .iter()
        .filter(|l| takes_goods(l))
        .cloned()
        .collect()
}

impl Work {
    pub fn line(&self) -> Option<&PutAwayLine> {
        let selected = self.selected?;
        self.list.lines.iter().find(|l| key(l) == selected)
    }

    /// Takes the goods in hand, with the first place proposed for them.
    pub fn select(&mut self, selected: Option<Key>) {
        self.selected = selected;
        self.unit = None;
        let line = self.line().cloned();
        let proposal = line.as_ref().and_then(|l| l.proposals.first());
        self.place = proposal.map(|p| p.location_id);
        self.quantity = match &line {
            None => String::new(),
            Some(l) if l.tracking == "serial" => "1".into(),
            Some(l) => format_decimal_clean(proposal.map_or(l.quantity, |p| p.quantity)),
        };
        self.selected = line.as_ref().map(key);
    }

    pub fn place_name(&self, id: Uuid) -> String {
        self.places
            .iter()
            .find(|l| l.id == id)
            .map(|l| format!("{}/{}", self.warehouse_code, l.code))
            .unwrap_or_default()
    }

    /// The shown place books the move; another one is shown first, to be confirmed.
    fn scan_place(&mut self, id: Uuid) -> Result<Scanned, String> {
        if self.line().is_none() {
            return Err("Scan or choose the goods first.".into());
        }
        if !self.places.iter().any(|l| l.id == id) {
            return Err("Goods are not put away there: it is not a storage, picking or quarantine location of this warehouse.".into());
        }
        if self.place == Some(id) {
            return Ok(Scanned::Book);
        }
        self.place = Some(id);
        Ok(Scanned::Next(format!(
            "{} is not the place that was proposed. Scan it again or press the button to use it.",
            self.place_name(id)
        )))
    }
}

impl guided::Work for Work {
    type List = PutAwayList;
    type Input = PutAwayInput;

    const PAGE: &'static str = "put-away";
    const HOME: &'static str = "receiving";

    async fn fetch(client: Client, warehouse: Uuid) -> Result<PutAwayList, ApiError> {
        client.put_away_list(warehouse).await
    }

    async fn send(client: Client, input: &PutAwayInput) -> Result<StockMove, ApiError> {
        client.put_away(input).await
    }

    fn new(warehouse: &Warehouse, list: PutAwayList) -> Self {
        Self {
            list,
            warehouse_code: warehouse.code.clone(),
            places: places(warehouse),
            selected: None,
            place: None,
            unit: None,
            quantity: String::new(),
            booked: false,
        }
    }

    /// Takes the list and the places as they are now. What was chosen stays as long as nothing
    /// changed about the goods in hand and the chosen place is still there.
    fn show(&mut self, warehouse: &Warehouse, list: PutAwayList) {
        let before = self.line().cloned();
        self.list = list;
        self.places = places(warehouse);
        let gone = self
            .place
            .is_some_and(|id| !self.places.iter().any(|l| l.id == id));
        if std::mem::take(&mut self.booked) || gone || self.line() != before.as_ref() {
            self.select(self.selected);
        }
    }

    fn booked(&mut self) {
        self.booked = true;
    }

    fn prompt(&self) -> String {
        match (self.line(), self.place) {
            (None, _) => "Scan the goods".into(),
            (Some(l), _) if l.tracking == "serial" && self.unit.is_none() => {
                "Scan the serial number".into()
            }
            (Some(_), None) => "Scan the place".into(),
            (Some(_), Some(place)) => format!("Scan location {}", self.place_name(place)),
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
            return self.scan_place(place);
        }
        let mut found: Vec<(Key, &ScanMatch)> = Vec::new();
        for line in &self.list.lines {
            for m in result.matches.iter().filter(|m| is_goods(m)) {
                let fits = m.product_id == Some(line.product_id)
                    // A lot or unit nobody knows cannot stand here.
                    && (m.lot_number.is_none() || m.lot_id.is_some() && m.lot_id == line.lot_id)
                    && (m.serial_number.is_none() && m.serial_unit_id.is_none()
                        || line.serial_units.iter().any(|u| Some(u.id) == m.serial_unit_id));
                if fits {
                    found.push((key(line), m));
                }
            }
        }
        keep_named(&mut found);
        // The goods in hand, when the code fits them too.
        let in_hand = found.iter().find(|(k, _)| Some(*k) == self.selected);
        let Some(&(line, scanned)) = in_hand.or(found.first()) else {
            return Err(if result.matches.iter().any(is_goods) {
                format!("{} is not waiting to be put away here.", result.code)
            } else {
                not_for_here(result)
            });
        };
        if in_hand.is_none() && found.iter().any(|(k, _)| *k != line) {
            return Err(ambiguous());
        }
        if Some(line) != self.selected {
            if let Some(l) = self.list.lines.iter().find(|l| key(l) == line)
                && l.quantity <= Decimal::ZERO
            {
                return Err(format!(
                    "{} is reserved for orders and stays where it is.",
                    l.product_code
                ));
            }
            self.select(Some(line));
        }
        if scanned.serial_unit_id.is_some() {
            self.unit = scanned.serial_unit_id;
        }
        Ok(Scanned::Next(self.prompt()))
    }

    fn booking(&self, id: Uuid) -> Result<(PutAwayInput, String), String> {
        let line = self.line().ok_or("Scan or choose the goods first.")?;
        let quantity = parse_decimal_input(&self.quantity)
            .filter(|q| *q > Decimal::ZERO)
            .ok_or("Enter a quantity above 0.")?;
        if quantity > line.quantity {
            return Err(format!(
                "Only {} can be put away.",
                amount(line.quantity, &line.unit)
            ));
        }
        if line.tracking == "serial" && self.unit.is_none() {
            return Err("Scan or choose the serial number first.".into());
        }
        let place = self.place.ok_or(NO_PLACE)?;
        let done = format!(
            "{} {} put away at {}",
            amount(quantity, &line.unit),
            line.product_code,
            self.place_name(place)
        );
        let input = PutAwayInput {
            id,
            product_id: line.product_id,
            lot_id: line.lot_id,
            serial_unit_id: self.unit,
            from_location_id: line.location_id,
            to_location_id: place,
            quantity,
        };
        Ok((input, done))
    }
}

#[cfg(test)]
mod tests {
    use super::guided::Work as _;
    use super::*;
    use serde_json::json;

    fn id(n: u128) -> Uuid {
        Uuid::from_u128(n)
    }

    fn line(product: u128, lot: Option<u128>, quantity: &str) -> serde_json::Value {
        json!({
            "location_id": id(1), "location": "MAIN/DOCK", "product_id": id(product),
            "product_code": format!("P{product}"), "product_name": "Product",
            "tracking": if lot.is_some() { "lot" } else { "none" }, "unit": "pcs",
            "lot_id": lot.map(id), "lot_number": lot.map(|l| format!("LOT{l}")),
            "quantity": quantity, "reserved": "0", "serial_units": [],
            "proposals": [
                {"location_id": id(2), "location": "MAIN/A", "quantity": "3"},
                {"location_id": id(3), "location": "MAIN/B", "quantity": "2"}
            ]
        })
    }

    fn list(lines: Vec<serde_json::Value>) -> PutAwayList {
        serde_json::from_value(json!({
            "warehouse_id": id(9), "has_receiving": true, "lines": lines
        }))
        .unwrap()
    }

    fn warehouse(places: &[(u128, &str, &str)]) -> Warehouse {
        let locations: Vec<_> = places
            .iter()
            .map(|(n, code, purpose)| {
                json!({
                    "id": id(*n), "warehouse_id": id(9), "code": code, "name": "",
                    "purpose": purpose, "active": true
                })
            })
            .collect();
        serde_json::from_value(json!({
            "id": id(9), "code": "MAIN", "name": "Main", "kind": "warehouse", "active": true,
            "locations": locations
        }))
        .unwrap()
    }

    fn main_warehouse() -> Warehouse {
        warehouse(&[
            (1, "DOCK", "receiving"),
            (2, "A", "storage"),
            (3, "B", "picking"),
            (4, "SHIP", "shipping"),
            (5, "Q", "quarantine"),
        ])
    }

    fn work(lines: Vec<serde_json::Value>) -> Work {
        Work::new(&main_warehouse(), list(lines))
    }

    fn code(matches: Vec<ScanMatch>) -> ScanResult {
        ScanResult {
            code: "CODE".into(),
            problem: None,
            matches,
        }
    }

    fn place(n: u128) -> ScanMatch {
        ScanMatch {
            kind: "location".into(),
            location_id: Some(id(n)),
            ..Default::default()
        }
    }

    fn product(n: u128) -> ScanMatch {
        ScanMatch {
            kind: "product".into(),
            product_id: Some(id(n)),
            ..Default::default()
        }
    }

    #[test]
    fn goods_then_the_proposed_place() {
        let mut w = work(vec![line(10, None, "5")]);
        assert_eq!(w.prompt(), "Scan the goods");
        assert!(w.scan(&code(vec![place(2)])).unwrap_err().contains("first"));
        assert!(w
            .scan(&code(vec![product(11)]))
            .unwrap_err()
            .contains("not waiting"));
        w.scan(&code(vec![product(10)])).unwrap();
        assert_eq!(w.prompt(), "Scan location MAIN/A");
        assert_eq!(w.quantity, "3");
        assert_eq!(w.scan(&code(vec![place(2)])), Ok(Scanned::Book));
        let (input, done) = w.booking(id(99)).unwrap();
        assert_eq!(done, "3 pcs P10 put away at MAIN/A");
        assert_eq!(
            (input.id, input.from_location_id, input.to_location_id),
            (id(99), id(1), id(2))
        );
    }

    #[test]
    fn another_place_is_shown_before_it_is_used() {
        let mut w = work(vec![line(10, None, "5")]);
        w.scan(&code(vec![product(10)])).unwrap();
        for wrong in [1, 4, 77] {
            assert!(w.scan(&code(vec![place(wrong)])).is_err());
            assert_eq!(w.place, Some(id(2)));
        }
        assert!(matches!(
            w.scan(&code(vec![place(5)])),
            Ok(Scanned::Next(_))
        ));
        assert_eq!(w.scan(&code(vec![place(5)])), Ok(Scanned::Book));
        // A code that is also a product never books.
        assert!(w.scan(&code(vec![place(5), product(10)])).is_err());
    }

    #[test]
    fn a_code_for_more_lots_is_not_guessed() {
        let mut w = work(vec![line(10, Some(20), "5"), line(10, Some(21), "5")]);
        assert!(w
            .scan(&code(vec![product(10)]))
            .unwrap_err()
            .contains("several"));
        let lot = |lot_id: Option<Uuid>| ScanMatch {
            kind: "lot".into(),
            lot_id,
            lot_number: Some("LOT".into()),
            ..product(10)
        };
        assert!(w.scan(&code(vec![lot(None)])).is_err());
        w.scan(&code(vec![lot(Some(id(21)))])).unwrap();
        assert_eq!(w.line().unwrap().lot_id, Some(id(21)));
        // The goods in hand win.
        w.scan(&code(vec![product(10)])).unwrap();
        assert_eq!(w.line().unwrap().lot_id, Some(id(21)));
        assert_eq!(w.booking(id(99)).unwrap().0.lot_id, Some(id(21)));
    }

    #[test]
    fn a_lot_goes_before_the_product_with_the_same_code() {
        let mut w = work(vec![line(10, Some(20), "5"), line(10, Some(21), "5")]);
        w.select(Some((id(1), id(10), Some(id(20)))));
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
    fn a_unit_is_named_first() {
        let mut l = line(10, None, "2");
        l["tracking"] = json!("serial");
        l["serial_units"] = json!([{"id": id(30), "serial_number": "SN30"}]);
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
    fn the_quantity_is_checked() {
        let mut w = work(vec![line(10, None, "5")]);
        w.select(Some((id(1), id(10), None)));
        for wrong in ["", "x", "0", "-1", "6"] {
            w.quantity = wrong.into();
            assert!(w.booking(id(99)).is_err(), "{wrong}");
        }
        w.quantity = "5".into();
        w.place = None;
        assert_eq!(w.booking(id(99)).unwrap_err(), NO_PLACE);
    }

    #[test]
    fn a_new_list_keeps_what_was_chosen_while_the_goods_are_the_same() {
        let main = main_warehouse();
        let mut w = work(vec![line(10, None, "5")]);
        w.select(Some((id(1), id(10), None)));
        w.place = Some(id(5));
        w.quantity = "4".into();
        w.show(&main, list(vec![line(10, None, "5"), line(11, None, "1")]));
        assert_eq!((w.place, w.quantity.as_str()), (Some(id(5)), "4"));
        w.booked = true;
        w.show(&main, list(vec![line(10, None, "5")]));
        assert_eq!((w.place, w.quantity.as_str()), (Some(id(2)), "3"));
        w.place = Some(id(5));
        w.show(&main, list(vec![line(10, None, "2")]));
        assert_eq!((w.place, w.quantity.as_str()), (Some(id(2)), "3"));
        w.show(&main, list(vec![]));
        assert!(w.line().is_none());
        assert_eq!(w.prompt(), "Scan the goods");
    }

    #[test]
    fn a_new_list_comes_with_the_places_there_are_now() {
        let mut w = work(vec![line(10, None, "5")]);
        w.select(Some((id(1), id(10), None)));
        w.place = Some(id(5));
        w.quantity = "4".into();
        assert!(w.scan(&code(vec![place(6)])).is_err());
        let now = warehouse(&[
            (2, "A", "storage"),
            (5, "Q", "quarantine"),
            (6, "C", "storage"),
        ]);
        w.show(&now, list(vec![line(10, None, "5")]));
        assert_eq!((w.place, w.quantity.as_str()), (Some(id(5)), "4"));
        assert!(matches!(
            w.scan(&code(vec![place(6)])),
            Ok(Scanned::Next(_))
        ));
        // The chosen place is gone: the proposal comes back.
        w.show(
            &warehouse(&[(2, "A", "storage")]),
            list(vec![line(10, None, "5")]),
        );
        assert_eq!((w.place, w.quantity.as_str()), (Some(id(2)), "3"));
    }

    #[test]
    fn reserved_goods_stay() {
        let mut w = work(vec![line(10, None, "0")]);
        assert!(w
            .scan(&code(vec![product(10)]))
            .unwrap_err()
            .contains("reserved"));
        assert!(w.line().is_none());
    }
}
