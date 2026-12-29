# ADR 0160: The quality of a lot

Status: accepted (first part of phase WH5 implemented)

## Context
Stock could be kept apart in a quarantine location ([ADR 0154](0154-location-types-and-put-away.md)). That says something about a place,
not about goods: a lot that turns out to be bad can lie at five places, and stopping it meant moving all of it first. An expired lot was
already left out of reservations and shipments ([ADR 0019](0019-inventory-stock-ledger.md)).

## Decision
1. **A lot has a status**: `available`, `quarantine` (being checked) or `blocked` (rejected). Existing lots are available.
2. **Only stock of an available lot is reserved, picked, shipped, or used** in production, a repair or a job. The ledger itself refuses
   the move, so this holds for every way out. Other stock moves stay possible: put away, transfer, count, scrap, return to the supplier,
   and reversing a move. The stock is on hand and keeps its value, but it is not available: in the stock lists, the availability of an
   order, reports, and when filling picking locations.
3. **Stopping is easy, releasing is not.** Whoever has `inventory.write` can put a lot in quarantine or block it, with a reason. Releasing
   it, or going from blocked back to quarantine, takes `inventory.admin`. Who changed what, when and why is kept with the lot.
   A request names the status that was on the screen; when the lot has another one by now it is refused, so nobody releases a lot that
   was blocked a moment ago.
4. **A change of the status waits for moves of the product**, through the cost row that every move locks first. A shipment either went
   before the lot was stopped, or it is refused.
5. **Reservations in a stopped lot stay**, as they do in an expired one, but cover nothing: the order shows what it lacks. Refusing to
   stop a lot because it is reserved would be the wrong way round, and dropping the reservations would lose the claim of an order when
   the lot is released an hour later. Reserving again takes good stock instead, as far as there is any, and gives up the same amount in
   the lot that cannot be used. This now goes for expired lots too, and for production orders: the component shows as short, and
   reserving again replaces it.
6. **Quarantine on arrival**: rules for a product or a supplier. A new lot starts in quarantine when it comes in through a purchase
   order or a receipt by hand and, for a rule on the product, out of production. A lot that is known already keeps its status, also when
   more of it arrives. Lots made by a count or an import are goods that were there already, and are available.
7. **Planning** counts a lot in quarantine, which is expected to be released, and does not count a blocked one. A change of the status marks the product for net-change
   planning.

## Consequences
* Goods without a lot, and units with a serial number, still use a quarantine location.
* The status is about the whole lot. When a part of it is bad, scrap that part or move it to a quarantine location.
* A delivery note or production order that was prepared with a lot that is stopped afterwards is refused when it is posted. Reserve again
  and prepare it again.
* The Leptos web UI shows the status; changing it and the rules are only in the app.
* Where a lot came from and where it went is in [ADR 0161](0161-trace.md). Calling back customers is the last part of WH5.
