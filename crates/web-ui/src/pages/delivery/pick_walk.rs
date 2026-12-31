//! Where the picker is on a pick list, and what a scanned code means there (ADR 0144).

use rust_decimal::Decimal;
use tradocraft_api_client::picking::{PickList, PickListLine, ScanMatch, ScanResult};
use uuid::Uuid;

use super::desk::amount;
use crate::components::inputs::format_decimal_clean;

pub(super) fn is_goods(m: &ScanMatch) -> bool {
    matches!(m.kind.as_str(), "product" | "lot" | "serial_unit")
}

/// Why a code that is no goods of this screen is refused.
pub(super) fn not_for_here(result: &ScanResult) -> String {
    if result.matches.is_empty() {
        result
            .problem
            .clone()
            .unwrap_or_else(|| format!("Nothing found for {}.", result.code))
    } else {
        format!("{} does not belong here.", result.code)
    }
}

#[derive(Debug, PartialEq)]
pub(super) enum Scanned {
    /// It fits; there is more to scan.
    Counted(String),
    /// The pick is complete with this quantity.
    Complete(Decimal),
}

#[derive(Clone)]
pub(super) struct Walk {
    pub list: PickList,
    line_id: Option<Uuid>,
    /// The scanned location of the pick; kept for the next pick at the same place.
    location_id: Option<Uuid>,
    lot: Option<ScanMatch>,
    serial_unit_id: Option<Uuid>,
    pub counted: Decimal,
}

impl Walk {
    pub fn new(list: PickList) -> Self {
        let mut walk = Self {
            list,
            line_id: None,
            location_id: None,
            lot: None,
            serial_unit_id: None,
            counted: Decimal::ZERO,
        };
        walk.line_id = walk.line().map(|l| l.id);
        walk
    }

    fn open(&self) -> impl Iterator<Item = &PickListLine> {
        self.list.lines.iter().filter(|l| l.status == "open")
    }

    /// The pick to do: the chosen one while it is open, else the first open one.
    pub fn line(&self) -> Option<&PickListLine> {
        self.open()
            .find(|l| Some(l.id) == self.line_id)
            .or_else(|| self.open().next())
    }

    /// Takes the list as the server has it now; a pick that is still open goes on.
    pub fn show(&mut self, list: PickList) {
        self.list = list;
        if let Some(id) = self.line().map(|l| l.id)
            && Some(id) != self.line_id
        {
            self.select(id);
        }
    }

    pub fn select(&mut self, id: Uuid) {
        self.line_id = Some(id);
        self.lot = None;
        self.serial_unit_id = None;
        self.counted = Decimal::ZERO;
        if self.location_id != self.line().map(|l| l.location_id) {
            self.location_id = None;
        }
    }

    /// The next open pick, or the first one after the last.
    pub fn skip(&mut self) {
        let open: Vec<Uuid> = self.open().map(|l| l.id).collect();
        let at = open.iter().position(|id| Some(*id) == self.line_id);
        if let Some(next) = at.and_then(|at| open.get((at + 1) % open.len())) {
            self.select(*next);
        }
    }

    pub fn at_location(&self) -> bool {
        self.line()
            .is_some_and(|l| Some(l.location_id) == self.location_id)
    }

    /// The scanned location, lot and unit, to confirm the pick with.
    pub fn scanned(&self) -> (Option<Uuid>, Option<Uuid>, Option<Uuid>) {
        let lot = self.lot.as_ref().and_then(|m| m.lot_id);
        (
            self.location_id.filter(|_| self.at_location()),
            lot,
            self.serial_unit_id,
        )
    }

    /// The lot or serial number that has to be known before the pick can be confirmed.
    pub fn missing(&self) -> Option<&'static str> {
        let line = self.line()?;
        match line.tracking.as_str() {
            "lot" if line.lot_id.is_none() && self.lot.is_none() => Some("Scan the lot"),
            "serial" if line.serial_unit_id.is_none() && self.serial_unit_id.is_none() => {
                Some("Scan the serial number")
            }
            _ => None,
        }
    }

    /// What to scan next.
    pub fn prompt(&self) -> String {
        let Some(line) = self.line() else {
            return String::new();
        };
        if !self.at_location() {
            return format!("Scan location {}", line.location);
        }
        match line.tracking.as_str() {
            "serial" => "Scan the serial number".into(),
            "lot" if self.lot.is_none() => scan_lot(line),
            _ => format!("Scan {}", line.product_code),
        }
    }

    pub fn scan(&mut self, result: &ScanResult) -> Result<Scanned, String> {
        let Some(line) = self.line().cloned() else {
            return Err("There is nothing left to pick.".into());
        };
        let goods: Vec<&ScanMatch> = result.matches.iter().filter(|m| is_goods(m)).collect();
        if goods.is_empty() {
            let mut locations = result.matches.iter().filter(|m| m.kind == "location");
            return match (locations.next(), locations.next()) {
                (Some(location), None) => self.scan_location(&line, location),
                _ => Err(not_for_here(result)),
            };
        }
        if !self.at_location() {
            return Err(format!("First scan the location {}.", line.location));
        }
        // The goods of this pick, or else of another pick at this place.
        let mut here = vec![line.clone()];
        here.extend(
            self.open()
                .filter(|l| l.id != line.id && l.location_id == line.location_id)
                .cloned(),
        );
        let ambiguous = format!(
            "{} stands for more than one thing. Scan another code.",
            result.code
        );
        // Not this pick: then the code has to name one product among the others.
        if !goods.iter().any(|m| fits(&line, m)) {
            let mut products = here
                .iter()
                .filter(|pick| goods.iter().any(|m| fits(pick, m)))
                .map(|pick| pick.product_id);
            if let Some(first) = products.next()
                && products.any(|id| id != first)
            {
                return Err(ambiguous);
            }
        }
        for pick in here {
            let fits: Vec<_> = goods.iter().filter(|m| fits(&pick, m)).collect();
            match fits[..] {
                [] => {}
                [m] => {
                    if pick.id != line.id {
                        self.select(pick.id);
                    }
                    return self.take(&pick, m);
                }
                _ => return Err(ambiguous),
            }
        }
        // Nothing fits: say what is wrong, closest first.
        Err(
            if !goods.iter().any(|m| m.product_id == Some(line.product_id)) {
                format!("Wrong product: take {}.", line.product_code)
            } else if let Some(serial) = &line.serial_number {
                format!("Wrong unit: take serial number {serial}.")
            } else if let Some(lot) = &line.lot_number {
                format!("Wrong lot: take lot {lot}.")
            } else {
                format!("{} is not in stock.", result.code)
            },
        )
    }

    fn scan_location(
        &mut self,
        line: &PickListLine,
        location: &ScanMatch,
    ) -> Result<Scanned, String> {
        let there = |l: &&PickListLine| Some(l.location_id) == location.location_id;
        // Standing at the place of another pick: that one is done now.
        let Some(at) = Some(line)
            .filter(there)
            .or_else(|| self.open().find(there))
            .cloned()
        else {
            return Err(format!("Wrong place: this pick is at {}.", line.location));
        };
        if at.id != line.id {
            self.select(at.id);
        }
        self.location_id = Some(at.location_id);
        Ok(Scanned::Counted(format!("Location {}", at.location)))
    }

    fn take(&mut self, line: &PickListLine, m: &ScanMatch) -> Result<Scanned, String> {
        match line.tracking.as_str() {
            "serial" => {
                if m.serial_unit_id.is_none() {
                    return Err("Scan the serial number".into());
                }
                self.serial_unit_id = m.serial_unit_id;
                return Ok(Scanned::Complete(line.quantity));
            }
            "lot" => match (&self.lot, m.lot_id) {
                (None, None) => return Err(scan_lot(line)),
                (Some(lot), Some(id)) if lot.lot_id != Some(id) => {
                    return Err(format!(
                        "Wrong lot: take lot {}.",
                        lot.lot_number.as_deref().unwrap_or_default()
                    ))
                }
                _ => {}
            },
            _ => {}
        }
        let counted = self.counted + m.quantity.unwrap_or(Decimal::ONE);
        let asked = amount(line.quantity, &line.unit);
        if counted > line.quantity {
            return Err(format!("More than asked: only {asked} to pick."));
        }
        if m.lot_id.is_some() {
            self.lot = Some(m.clone());
        }
        self.counted = counted;
        Ok(if counted == line.quantity {
            Scanned::Complete(counted)
        } else {
            Scanned::Counted(format!(
                "{} of {asked} scanned",
                format_decimal_clean(counted)
            ))
        })
    }
}

fn scan_lot(line: &PickListLine) -> String {
    match &line.lot_number {
        Some(lot) => format!("Scan lot {lot}"),
        None => "Scan the lot".into(),
    }
}

/// Whether a code is the product of a pick, and not another lot or unit than the one to take.
fn fits(line: &PickListLine, m: &ScanMatch) -> bool {
    if m.product_id != Some(line.product_id) {
        return false;
    }
    // Also a GS1 code of the product that names the unit.
    if let (Some(scanned), Some(asked)) = (m.serial_unit_id, line.serial_unit_id)
        && scanned != asked
    {
        return false;
    }
    if line.tracking == "lot" && m.lot_number.is_some() {
        // A lot number that is not known in the company cannot be in stock.
        return m.lot_id.is_some() && (line.lot_id.is_none() || m.lot_id == line.lot_id);
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn id(n: u128) -> Uuid {
        Uuid::from_u128(n)
    }

    fn line(n: u128, product: u128, location: u128, quantity: &str) -> serde_json::Value {
        json!({
            "id": id(n), "status": "open", "delivery_note_id": id(90), "delivery_note_number": "DN-1",
            "customer_name": "Alpha", "product_id": id(product), "product_code": format!("P{product}"),
            "product_name": "Product", "tracking": "none", "unit": "pcs", "location_id": id(location),
            "location": format!("L{location}"), "zone": "", "quantity": quantity, "short_note": "",
            "reallocated_quantity": "0"
        })
    }

    fn walk(lines: Vec<serde_json::Value>) -> Walk {
        Walk::new(
            serde_json::from_value(json!({
                "id": id(99), "number": "PL-1", "status": "open", "warehouse_id": id(98),
                "warehouse_code": "MAIN", "zone": "", "notes": "", "note_count": 1,
                "line_count": lines.len(), "open_count": lines.len(),
                "created_at": "2026-12-30T10:00:00Z", "lines": lines
            }))
            .unwrap(),
        )
    }

    fn code(m: ScanMatch) -> ScanResult {
        ScanResult {
            code: "CODE".into(),
            problem: None,
            matches: vec![m],
        }
    }

    fn location(n: u128) -> ScanResult {
        code(ScanMatch {
            kind: "location".into(),
            location_id: Some(id(n)),
            ..Default::default()
        })
    }

    fn product(n: u128) -> ScanMatch {
        ScanMatch {
            kind: "product".into(),
            product_id: Some(id(n)),
            quantity: Some(Decimal::ONE),
            ..Default::default()
        }
    }

    #[test]
    fn location_then_goods_until_the_quantity_is_there() {
        let mut w = walk(vec![line(1, 10, 20, "2")]);
        assert_eq!(w.prompt(), "Scan location L20");
        assert_eq!(
            w.scan(&code(product(10))),
            Err("First scan the location L20.".into())
        );
        assert_eq!(
            w.scan(&location(21)),
            Err("Wrong place: this pick is at L20.".into())
        );
        w.scan(&location(20)).unwrap();
        assert_eq!(w.prompt(), "Scan P10");
        assert_eq!(
            w.scan(&code(product(11))),
            Err("Wrong product: take P10.".into())
        );
        assert_eq!(
            w.scan(&code(product(10))),
            Ok(Scanned::Counted("1 of 2 pcs scanned".into()))
        );
        let carton = ScanMatch {
            quantity: Some(Decimal::from(6)),
            ..product(10)
        };
        assert_eq!(
            w.scan(&code(carton)),
            Err("More than asked: only 2 pcs to pick.".into())
        );
        assert_eq!(
            w.scan(&code(product(10))),
            Ok(Scanned::Complete(Decimal::from(2)))
        );
        assert_eq!(w.scanned(), (Some(id(20)), None, None));
    }

    #[test]
    fn a_scan_of_another_pick_goes_there() {
        let mut w = walk(vec![
            line(1, 10, 20, "2"),
            line(2, 11, 20, "2"),
            line(3, 10, 21, "2"),
        ]);
        w.scan(&location(21)).unwrap();
        assert_eq!(w.line().unwrap().id, id(3));
        w.scan(&location(20)).unwrap();
        assert_eq!(w.line().unwrap().id, id(1));
        // The place stays known for the other pick there.
        w.scan(&code(product(11))).unwrap();
        assert_eq!((w.line().unwrap().id, w.counted), (id(2), Decimal::ONE));
        w.skip();
        assert_eq!((w.line().unwrap().id, w.counted), (id(3), Decimal::ZERO));
        assert!(!w.at_location());
        w.skip();
        assert_eq!(w.line().unwrap().id, id(1));
    }

    #[test]
    fn a_code_for_two_other_picks_is_refused() {
        let mut lot = line(3, 12, 20, "2");
        lot["tracking"] = json!("lot");
        let mut w = walk(vec![line(1, 10, 20, "2"), line(2, 11, 20, "2"), lot]);
        w.scan(&location(20)).unwrap();
        let mut both = code(product(11));
        both.matches.push(ScanMatch {
            kind: "lot".into(),
            lot_id: Some(id(30)),
            lot_number: Some("CODE".into()),
            ..product(12)
        });
        assert_eq!(
            w.scan(&both),
            Err("CODE stands for more than one thing. Scan another code.".into())
        );
        // It is what this pick asks for.
        w.select(id(2));
        w.scan(&both).unwrap();
        assert_eq!((w.line().unwrap().id, w.counted), (id(2), Decimal::ONE));
    }

    #[test]
    fn a_lot_is_named_once_and_not_mixed() {
        let mut l = line(1, 10, 20, "3");
        l["tracking"] = json!("lot");
        let mut w = walk(vec![l.clone()]);
        w.scan(&location(20)).unwrap();
        assert_eq!(w.missing(), Some("Scan the lot"));
        assert_eq!(w.scan(&code(product(10))), Err("Scan the lot".into()));
        let lot = |n: u128| ScanMatch {
            kind: "lot".into(),
            lot_id: Some(id(n)),
            lot_number: Some(format!("LOT{n}")),
            ..product(10)
        };
        w.scan(&code(lot(30))).unwrap();
        assert_eq!(w.missing(), None);
        w.scan(&code(product(10))).unwrap();
        assert_eq!(
            w.scan(&code(lot(31))),
            Err("Wrong lot: take lot LOT30.".into())
        );
        assert_eq!(w.scanned().1, Some(id(30)));

        // The list says which lot; one that nobody knows is not in stock.
        l["lot_id"] = json!(id(30));
        l["lot_number"] = json!("LOT30");
        let mut w = walk(vec![l]);
        w.scan(&location(20)).unwrap();
        let unknown = ScanMatch {
            lot_id: None,
            ..lot(30)
        };
        for wrong in [lot(31), unknown] {
            assert_eq!(
                w.scan(&code(wrong)),
                Err("Wrong lot: take lot LOT30.".into())
            );
        }
    }

    #[test]
    fn a_unit_completes_its_pick() {
        let mut l = line(1, 10, 20, "1");
        l["tracking"] = json!("serial");
        l["serial_unit_id"] = json!(id(40));
        l["serial_number"] = json!("SN40");
        let mut w = walk(vec![l]);
        w.scan(&location(20)).unwrap();
        let unit = |n| ScanMatch {
            kind: "serial_unit".into(),
            serial_unit_id: Some(id(n)),
            quantity: None,
            ..product(10)
        };
        assert_eq!(
            w.scan(&code(product(10))),
            Err("Scan the serial number".into())
        );
        assert_eq!(
            w.scan(&code(unit(41))),
            Err("Wrong unit: take serial number SN40.".into())
        );
        assert_eq!(w.scan(&code(unit(40))), Ok(Scanned::Complete(Decimal::ONE)));
        assert_eq!(w.scanned().2, Some(id(40)));
    }

    #[test]
    fn the_list_as_it_is_now_keeps_an_open_pick() {
        let lines = vec![line(1, 10, 20, "2"), line(2, 11, 20, "2")];
        let mut w = walk(lines.clone());
        w.scan(&location(20)).unwrap();
        w.scan(&code(product(10))).unwrap();
        w.show(walk(lines.clone()).list);
        assert_eq!(w.counted, Decimal::ONE);
        let mut picked = lines;
        picked[0]["status"] = json!("picked");
        w.show(walk(picked).list);
        assert_eq!((w.line().unwrap().id, w.counted), (id(2), Decimal::ZERO));
        assert!(w.at_location());
    }
}
