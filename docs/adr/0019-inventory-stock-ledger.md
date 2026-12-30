# 0019 — Inventory: stock ledger, balances, lots, reservations and counts

**Status:** Accepted. Supersedes the stock part of [ADR 0007](0007-ledgers.md); the money and
finance ledgers of 0007 are accepted by [ADR 0123](0123-accounting-ledger.md), which also
replaces the valuation with weighted average cost (phase L1b, done: see *Average cost*).

**Context.** Purchasing (B2), delivery (B3), production (C1) and MRP (C2) all move or reserve
stock, and repairs and field service (A3) will consume parts. They must build on one shape, so the
tables below are explicit. The crate is `crates/inventory`, schema `inventory`, migration
`20261201000001_inventory`.

## Decision

### Locations
* **Warehouses** (`inventory.warehouses`): `code` and `name` unique per company, `kind`
  `warehouse | van`, an optional `assigned_user_id` (the technician of a service van), `active`.
  A van is a warehouse of kind `van` with its own locations, so replenishing a van is an ordinary
  transfer. Vans do not count towards availability for orders (see *Availability*).
* **Locations** (`inventory.locations`): bins inside a warehouse, `code` unique per warehouse,
  `kind = internal`. A warehouse is deactivated, a location is deactivated only when its balance is
  zero; neither is ever deleted once it has moves.
* **Virtual locations** (`warehouse_id IS NULL`, one per company and kind). They are the other side
  of a move, so **every move has a `from` and a `to`** (double entry): for each product the balances
  over all locations of a company add up to zero. Virtual locations may go negative, internal ones
  may not (`stock_balances.allow_negative` + a check). They are created on first use. The kinds
  (**decision**; a new kind widens the CHECK in the migration):

  | kind | the other side of | used by |
  |---|---|---|
  | `supplier` | receipts | manual receipt now, purchase receipt (B2) |
  | `customer` | shipments and customer returns | shipment, `return` receipt, delivery (B3) |
  | `production_consumption` | components used up | `consumption`, `repair_use`, production (C1) |
  | `production_output` | finished goods coming in | production output (C1) |
  | `transit` | stock on its way | two-step transfers ([ADR 0155](0155-two-step-warehouse-transfers.md)); deliveries later |
  | `adjustment` | stock found or lost | adjustments, counts |
  | `scrap` | stock thrown away | `scrap` |

  Production output and consumption are separate kinds so each can be read on its own (what was
  produced against what was consumed). The earlier single `production` kind was dropped before the
  migration was deployed.

### The ledger: `inventory.stock_moves`
* One row per product and lot or serial unit: `id` (client-chosen UUID, see *Idempotency*),
  `seq` (identity; the total order of the ledger), `company_id`, `product_id`, `quantity`
  (`numeric(18,4)`, > 0, **always in the product's stock unit**), `from_location_id`,
  `to_location_id` (different), `lot_id`, `serial_unit_id`, `kind`
  (`receipt | issue | transfer | adjustment`), `reason` (text, validated in code so later modules
  add reasons without a migration: `manual_receipt`, `purchase_receipt`, `production_output`,
  `return`, `shipment`, `consumption`, `repair_use`, `scrap`, `transfer`, `put_away`, `replenishment`, `van_replenishment`,
  `count`, `correction`, `opening_balance`, `reversal`), `reference_type` + `reference_id` (the source document: a
  count, later a purchase receipt, delivery or production order), `note`, `entered_quantity` +
  `entered_uom` (what the user typed, for display), `unit_cost` + `currency` (see *Cost on moves*),
  `reversed_of`, `occurred_at`, `created_by`, `created_at`.
* **Immutable.** A trigger refuses `UPDATE`, `DELETE` and `TRUNCATE` on the table. A correction is
  a **reversal**: a new move with `from` and `to` swapped, `reversed_of` = the original and reason
  `reversal`. A move can be reversed once (unique `reversed_of`); a reversal cannot be reversed
  (post a new move instead). A reversal fails like any move when it would make stock negative, and
  (**decision**) when it would take stock below what is reserved for orders (409); an inventory
  administrator can pass `force` to reverse anyway (the orders then lack stock, shown as negative
  available). A reversal copies the cost and currency of the original.
* Money values use the project's decimals (ADR 0002): `numeric(18,4)` unit cost, strings in JSON,
  `rust_decimal` in Rust. Quantities are `numeric(18,4)`. Average costing keeps values with 8
  decimals and averages with 6; a move out of stock is booked at the average rounded to 4.

### Balances: `inventory.stock_balances`
* One row per `(company, product, location, lot)` (lot may be `NULL`, unique through an expression
  index), `quantity`, `allow_negative`. It is written **in the same transaction** as each move
  (`INSERT ... ON CONFLICT DO UPDATE`, rows touched in a fixed order to avoid deadlocks).
* **Locking** (**decision**). Every writer takes row locks on balances in the order
  `(location_id, lot)`: `post_move` (source and destination sorted by location id), reservations
  (`set_reserved` locks all balance rows of the product in that order first). A place without a
  balance row is locked by inserting the zero row first (`ledger::lock_balance`), which `adjust` with
  `new_quantity` and `post_count` use: two concurrent "set to 5" calls queue up and the second one
  finds 5. `rebuild_balances` takes `LOCK TABLE ... IN SHARE ROW EXCLUSIVE MODE` on
  `stock_balances` and `serial_stock` inside its transaction, which waits for running moves and
  blocks new ones until it commits.
* It is a projection: `inventory::rebuild_balances` recomputes it from the ledger and
  `inventory::check_balances` reports differences. Both are exposed to the inventory admin.
* Serial-tracked units: a balance of 1 at the unit's location plus a row in
  `inventory.serial_stock (serial_unit_id, location_id)`, also a projection of the last move.

### Idempotency
The move `id` is chosen by the client (like the work-log ids in field service). A retry with the
same id and the same content (product, quantity, locations, lot, serial unit, kind, reason, note,
reference, entered quantity and unit, and the cost and its currency when a cost was given) returns the existing move with
`200`; the same id with different content is a `409` naming the id. A concurrent retry that loses the
race (`INSERT ... ON CONFLICT (id) DO NOTHING`) re-reads the winner and takes the same path. Reversals
take their own client id.

### Opening-balance import

The shared importer (ADR 0067) previews and posts opening quantities for active untracked stock
products in active internal locations. An inventory administrator identifies each row by product,
warehouse and location code. Quantity is in the stock unit and must be positive. The ledger posts
an `opening_balance` adjustment from the company's virtual adjustment location only if the
destination balance is zero when it writes. The import commits the moves, balances and audit
events in one transaction.

The lot-tracked import also requires a lot number and accepts an optional expiry date. It uses
the existing lot or creates it when posting. A supplied expiry must agree with any date already
recorded for the lot and with other rows for that lot. An omitted date leaves an existing date
in place.

A partial unique index allows one opening balance for each company, product, destination and
lot, including untracked stock. Rerunning the same quantity leaves the ledger unchanged.
Corrections use ordinary stock movements, and exports show the original posted quantities and
the current expiry dates of their lots.

The serial-tracked import takes one row per product and serial number, with a warehouse and
location. It posts a one-unit `opening_balance` receipt from the virtual adjustment location,
registering a new serial or using an in-stock registered unit without a location or stock history.
The ledger and serial projection are written in the same transaction. An identical rerun skips
the original receipt, and a different destination requires a stock transfer.

### Units of measure
* `inventory.uoms` (master data, no company): `code`, `name`, `category`
  (`unit | weight | length | area | volume | time`) and `factor`, the size of the unit in the
  category's base unit (`kg` 1, `g` 0.001). Seeded with the usual units; products keep their text
  `unit` (the **stock unit**).
* `inventory.product_uoms (product_id, uom_code, factor)` holds product-specific units (a box of
  12 pcs: factor 12). A move may be *entered* in another unit; it is converted to the stock unit
  and stored in the stock unit with the entered amount kept for display. Conversion rule
  (**decision**): the product-specific factor first; else, for the measurable categories (`weight`,
  `length`, `area`, `volume`, `time`), the ratio of the two `factor`s; units of the category `unit`
  (`pcs`, `set`, and every unit taken over from existing products, such as `box` or `Stk`) **never**
  convert by themselves, because their `factor` of 1 means nothing. "5 set" on a product kept in
  pieces is a 422 that names both units, unless the product has a `product_uoms` entry for `set`. The
  same rule and the same error apply to order availability and to reservations (an order line in
  a unit that does not convert is an error, never a guess). The stock unit of a product cannot be
  changed once it has moves (database trigger).

### Tracking
`products.products.tracking` becomes `none | serial | lot`, and (as before) cannot change once the
product has moves (trigger). Services are not stocked.
* **Lot:** `inventory.lots (company, product, lot_number, expiry_date)`, unique per product. Every
  move of a lot-tracked product names a lot; a receipt creates the lot by number if it is new. A
  balance exists per lot. Reservations pick the earliest expiry first (FEFO).
* **Serial:** one move per unit with `quantity = 1` and `serial_unit_id`. See *Serial units*.

### Serial units and ADR 0011
`engineering.serial_units.status` stays the as-built status; the ledger decides *where* a unit is.
* Receiving a serial product registers the unit through `engineering` (or takes an existing unit
  that is `in_stock` without a location) and puts it at the location.
* Issue reasons change the status in the same transaction: `shipment` → `delivered` (customer
  required), `scrap` → `scrapped`, `consumption` leaves it `in_stock` without a location until it is
  attached to a parent unit (which sets `built_in`, ADR 0011). Reversing restores `in_stock`. Only
  the unit's latest move can be reversed this way: once it moved again, reversing an older shipment
  or scrapping is a 409.
* **Customer return** (**decision**): a `return` receipt of a serial product takes an existing unit
  that is `delivered` or `installed` and not built into another unit (a unit that is still a
  component of another is refused; ADR 0011 genealogy links are untouched). The unit is `in_stock`
  at the receiving location again and its customer is cleared. A `scrapped` unit does not come
  back this way, and an unknown serial number is a 422 (nothing is registered by a return).
  Such a return cannot be reversed (409): the ledger does not keep the customer and status it
  cleared, so the unit is shipped to the customer again instead. Reversing any other receipt of a
  serial unit leaves it `in_stock` without a location, like a unit registered but never received.
* `engineering` refuses to change the status of, or attach, a unit that currently has a location
  (409, "issue it from stock"), so the two cannot disagree. Units that were registered before
  inventory existed have no location until they are received; they are not counted as stock.
* Counts do not cover serial products (every unit has its own record): they are counted by scanning
  the units at a location ([ADR 0159](0159-serial-counts.md)).

### Reservations: `inventory.reservations`
* **Generic reference** (**decision**). A row holds stock for `(reference_type, reference_id)`:
  `sales_order_line` today, `production_component` for C1; the CHECK lists the allowed types and a new
  one widens it. There is no foreign key (the owning module checks that the reference exists and
  releases when it goes away): sales checks `sales.order_lines` and calls `release_for_order` on
  cancel, production will call `release_reference`.
* **Shape.** A row is the allocation of one reference and product to one `(location, lot)`:
  `quantity` is what is **still held** while the row is `active`, `consumed_quantity` what was already
  shipped or consumed from it, `status` is `active | released | consumed`, with `closed_at`,
  `closed_by` and `closed_move_id` (the last consuming move). A partial unique index allows **one
  active row per reference, product, location and lot**: more stock at the same place adds to the
  row. Other modules use `reservations::set_reserved(reference, product, quantity, pin)` (all or
  nothing, in their transaction); sales exposes
  `PUT /inventory/order-lines/{id}/reservation {quantity}`, which is idempotent: more allocates from
  available stock (optionally pinned to a warehouse, location or lot; otherwise FEFO, then location
  code, normal warehouses only), less releases the newest allocations first, `0` releases all.
* **Consuming** (**decision**). `NewMove.consume_reservation` (HTTP: `consume_reservation_line` on
  `/inventory/issues`) names the reservation a move ships or consumes. For such a move only that
  reservation's quantity at the source location and lot is exempt from the "reserved for orders" check,
  it may take **at most** what the reservation holds there (more is a 409 naming both quantities),
  and in the same transaction the row's `quantity` shrinks and `consumed_quantity` grows, or the row
  closes as `consumed` when nothing is left. The move gets the reservation as its reference. A reversal
  does **not** recreate the reservation (the stock is free again; reserve again if wanted), but it
  lowers `consumed_quantity`, so the order line counts as still to be shipped. Delivery
  (B3) ships with `consume_reservation_line`; without it an issue still cannot touch reserved stock.
* Only lines of **confirmed** orders (status `confirmed` up to `ready_for_shipping`, the confirmed
  revision) of stocked products can be reserved, at most the line quantity (in the stock unit; an
  order line whose unit does not convert is a 422). Cancelling an order releases its reservations in
  the same transaction (`inventory::release_for_order`, called from `sales`). The order lifecycle
  states are unchanged.
* Reserved stock is protected: an issue or transfer cannot take stock that is reserved. Adjustments
  and counts can (physical reality wins); the line then shows a negative available quantity.

### Availability
For a product: `on_hand` = sum of balances in internal locations, `reserved` = active
reservations, `available = on_hand - reserved`. The same three numbers are given per location and
lot. **ATP on an order** counts warehouses of kind `warehouse` only (van stock belongs to the
technician) and is `GET /inventory/orders/{id}/availability`. **Expired lots** (`expiry_date` before
today) stay in `on_hand` but are reported separately (`expired`) and are not available; what was
reserved in them no longer reduces the good stock. Open purchase orders and production
orders are not included until B2 and C1 exist.

### Counts and adjustments: `inventory.counts`, `inventory.count_lines`
* A count (`CNT-2026-00001`, `core::numbering`) covers a warehouse or one location, optionally one
  product. Creating it snapshots the expected quantity per product, location and lot; users enter
  counted quantities (and may add lines for stock that was not expected). `status`:
  `counting → posted | cancelled`.
* **Since [ADR 0158](0158-blind-counts-and-accuracy.md)** posting corrects the difference with the stock at the moment the quantity was
  entered, so later movements are kept; the comparison at posting time below no longer holds.
* **Posting** compares the counted quantity with the balance *at that moment* (it locks the place
  first) and creates one adjustment move per difference against the `adjustment` virtual location,
  with reference to the count. Lines that were not counted are left alone. **Movements made during the
  count are therefore overwritten by what was counted** (the count is the truth at posting time): the
  line records `quantity_at_post`, the response reports `difference_to_expected` (counted minus what
  was expected when the count started) per line and `moved_during_count` (lines where the stock
  changed since), and the screen warns before posting.
* A single quick **adjustment** (`POST /inventory/adjustments`, a new quantity or a delta with a
  reason) creates the same kind of move.

### Transfers
A transfer is one move between two internal locations, instant and atomic. Van replenishment is a
transfer with reason `van_replenishment`. A transfer between warehouses in two steps, through
the `transit` location, is a document of its own ([ADR 0155](0155-two-step-warehouse-transfers.md)).

### Cost on moves
**Decision.** `stock_moves.unit_cost` is the cost per stock unit and `currency` its currency (both set
or both `NULL`). Since average costing (phase L1b of [ADR 0123](0123-accounting-ledger.md),
migration `20270404000001_average_cost`) every move also stores `value`, its value in the company
currency, and `exchange_rate` when `currency` is another one; moves posted before keep `value`
empty. The HTTP receipt accepts `unit_cost`/`currency` only with `inventory.cost` (403 otherwise).
Cost, currency, rate and value are removed from every move in every response for users without
`inventory.cost`.

### Average cost
**Decision.** The inventory keeps **one weighted average cost per company and product**
(`inventory.product_costs`: quantity at internal locations, value and average), written by
`post_move` in the transaction of the move, in ledger order. The row is locked before any balance of
the product (`lock_balance` and `lock_balances` take it first too), so moves cannot deadlock on it.

* **Into stock.** A move into stock adds its quantity and value and the average becomes value /
  quantity. Its cost is the caller's (purchase receipt: the price paid; production output: the
  average cost of the components consumed and scrapped plus the operation minutes at the work
  centres' rates, over the quantity built; opening balances: the cost in the import file, else the
  standard cost; a manual receipt: the cost given), else the current average (stock found by an
  adjustment or a count, a return without a cost), else the standard cost before the product has
  an average, else zero.
* **Currencies.** A cost in another currency is converted at the rate of the posting date from
  `core.exchange_rates` (the latest rate dated on or before it): the average is only ever computed
  from company currency values. A receipt without a rate is refused (422) and names the currency and
  date. Purchase orders have no fixed rate yet; when they get one it replaces the dated rate. Rates
  are entered by hand (`/exchange-rates`, `inventory.cost` to read, also `inventory.admin` to write)
  or imported (entity `exchange_rates`); a daily import from a rate provider by the worker is left
  for later. A move keeps the rate it used.
* **Out of stock.** Issues, shipments, scrap and consumption are booked at the current average (the
  `unit_cost` of the move, four decimals); a caller cannot give a cost for them. Transfers between
  internal locations do not change the average.
* **Reversals** still copy the cost (and the value) of the original move, but never change the
  average: a **cost adjustment** in the same transaction sets the remaining value to the remaining
  quantity × the average before the reversal (zero when nothing is left, never negative).
* **Rounding.** Whenever the quantity reaches zero (or less) the value left over is taken out by a
  rounding adjustment.
* **Cost adjustments** (`inventory.cost_adjustments`: product, move, amount, price difference,
  reason `reversal`, `rounding`, `opening`, `invoice_price` or `landed_cost`) are append-only and take their `seq`
  from the stock move sequence, so moves and adjustments together are the ledger of stock value.
  The accounting ledger (L2) posts each one.
* **Supplier invoices.** When an approved invoice prices a received order line differently from the
  order, the difference (at the rate of the invoice date) revalues the stock for the share still on
  hand; the share already issued is kept as the price difference of the adjustment. What is still
  on hand is what is left of the line's goods receipts: every move out of stock since a receipt took
  the same share of it as of the stock, and a reversal brings that share back. The received units
  are billed once across invoices, and what is left of them is shared by the invoices in proportion
  to the units they bill. An approval cannot bill more than has been received (ADR 0046), so every
  approved invoice revalues all of its units. The share still in stock is measured when the invoice
  is approved and is not recomputed by later receipts, so approvals interleaved with receipts and
  issues can split the difference differently. A lower price never takes the stock value below
  zero; the rest is price difference. Disputing an approved invoice takes out what its approval put in, as far as that is
  still in stock; a new approval books only the change.
* **Landed costs.** Freight and duties spread over goods receipt lines (ADR 0148) revalue the stock in the
  same way, with the reason `landed_cost`.
* **Capacity.** Values hold 20 integer digits (eight decimals), the quantity on hand 16 and the
  average 14; a move or revaluation that would exceed them is refused with a 422 (a single move holds
  14 integer digits of quantity). An opening value that does not fit stops the start migration
  with a numeric overflow, so nothing is truncated.
* **Lock order.** A move locks the product's cost row first, then the serial number and unit, then
  the balances; an invoice locks the cost rows of its products in id order.
* **No back-dated recalculation.** A move posted late uses the average when it is posted.
* **Start.** The migration values the stock on hand at the standard cost (zero without one) with an
  `opening` adjustment per product.
* **Integrity.** `GET /inventory/integrity` also compares the projection with the sum of the moves'
  values and the adjustments (`cost_differences`); `POST /inventory/balances/rebuild` recomputes it
  (the average from value / quantity, the last average kept where there is no stock).
* **Valuation.** `GET /inventory/valuation?date=` gives quantity, value and average per product at
  the end of a day (UTC) or now, from the ledger, with `inventory.cost`.
* **What changed the cost.** `GET /inventory/products/{id}/cost` gives the value and average of a product now and, page by page, the
  entries behind it with the average before and after: goods that came in, reversals, and value booked later (`invoice_price`,
  `landed_cost`, `opening`). The adjustments of a move are part of that move, and what one booking of an invoice added for several
  receipts is one entry. Goods that leave at the average are not listed. The number of the receipt or invoice is only given to who
  may read purchasing or finance. An adjustment keeps the id of its invoice, as editing a reopened invoice replaces the lines it refers to.

### Products and cost
`products.products` gains `standard_cost` (`numeric(18,4)`), `reorder_min`, `reorder_max`,
`lead_time_days` and `barcode` (unique when set; replaced by several barcodes per product in ADR 0125). **Cost is hidden** (ADR 0004): `standard_cost`
and the `unit_cost` of moves are only returned, and only accepted, with the permission
`inventory.cost` (admin and product manager); everyone else gets `null`, and a product update
without it leaves the stored cost untouched. No margin is shown anywhere today; when one is added it
needs the same permission.

### Permissions
`inventory.read` (stock, moves, availability; sales, sales manager, support, product manager,
production, warehouse, viewer, admin), `inventory.write` (receive, issue, transfer, reserve, count;
production, warehouse, admin), `inventory.admin` (warehouses, locations, units, reversals, posting
counts and adjustments, rebuilding balances; admin) and `inventory.cost`. A new `warehouse` role is
added. Technicians get nothing yet (A3 decides how they use van stock). Every table has `company_id`
and every query filters on it; an id of another company is "not found".

## Details settled in the implementation
* A new warehouse or van gets one location (`MAIN`, for a van `VAN`) so it is usable at once.
* Order lines now carry their `id` in the order API; reservations are made against it.
* Posting a count and adjusting need `inventory.admin`, counting (entering quantities) only
  `inventory.write`. A date sent as a date-time (what the generated Dart client does) is accepted
  for expiry dates, as for other dates.
* The balance row of a location is locked before an issue or transfer checks the stock and the
  reservations, so two concurrent moves cannot both take the last unit.
* Moves are not audited one by one (the ledger is the record); configuration, reversals,
  adjustments, counts, reservation changes and balance rebuilds write `audit.events`.
* `sales` calls `inventory::release_for_order` when an order is cancelled; `inventory` reads the
  sales tables with SQL only, so the crate dependency points one way (sales to inventory).
* Second review round:
  * Reserving locks the order row until commit, so a cancellation and a reservation of the same order
    cannot interleave and leave stock held for a cancelled order.
  * What a shipment consumed is no longer demand: the limit for raising a reservation and the
    availability use `ordered - consumed` (`consumed` is the sum of `consumed_quantity` over the
    rows of the line; a reversal of a shipment does not give it back). `ordered_stock` is the
    ordered quantity in the stock unit, for clients that cap a reservation.
  * Lowering or releasing a reservation does not need the unit conversion of the line any more; the
    response then reports `ordered` as 0. Raising, reading and availability still refuse.
  * A serial-tracked product is reserved in whole units only.
  * In availability an allocation in an expired lot does not cover the line, and later lines of the
    same product only get the good stock earlier lines of the order did not already count on.
  * A retry of a posted move keeps the stock quantity it was posted with, whatever the product's
    conversions say now; the replay is rechecked once a serial unit is locked, and registering a
    new serial number takes an advisory lock so racing retries find the unit instead of failing.
  * The reservation list and the count list are paged (`limit`, `offset`; counts also return the
    total and can be searched by number or warehouse code). `in_stock` on the lot list is applied
    before the limit. A lot id on a count line must belong to the product and the company.

## Consequences
* Availability is a cheap read of the balance table; history is complete and auditable
  (`audit.events` for configuration, the ledger itself for moves).
* Stock is valued at weighted average cost per company and product (see *Average cost*); landed
  costs join it afterwards (ADR 0148), and it is posted to the accounting ledger (ADR 0129).
* The reservation shape is fixed for B2, B3 and C1: they reserve and consume through
  `set_reserved`, `release_reference` and `NewMove.consume_reservation`, and add their reference
  type to the CHECK in the migration. A reversal never recreates a consumed reservation.
* (No longer so since [ADR 0158](0158-blind-counts-and-accuracy.md).) Counts overwrite movements made while counting (see *Counts*); a count that must not do that has to
  be done on a place that is not moving.

## Not yet
Purchasing receipts (B2) and delivery consumption (B3) will post moves with their own reasons and
references; production (C1a, [ADR 0036](0036-production.md)) posts `production_output`, `consumption` and `scrap`. Deferred: deliveries
through the `transit` location (two-step transfers are done: [ADR 0155](0155-two-step-warehouse-transfers.md)),
stock on open POs/MOs in ATP, cycle-count
scheduling (done: [ADR 0157](0157-planned-cycle-counts.md)), put-away rules, bin capacity and quarantine locations (done: [ADR 0154](0154-location-types-and-put-away.md)),
reorder proposals (MRP, done: [ADR 0091](0091-material-requirements-planning.md)); in the app, naming the reservation to consume
when issuing (the API has it) and an HTTP endpoint for non-sales reservations (the Rust function
exists).
