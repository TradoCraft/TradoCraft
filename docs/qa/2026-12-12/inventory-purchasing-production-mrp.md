# Qodo review: crates/inventory + crates/purchasing + crates/production + crates/mrp

- Date: 2026-12-12
- Commit reviewed: `adb4278c68a4f451e3357951ac47ed28e5397f41` (branch `main`)
- Scope: `crates/inventory`, `crates/purchasing`, `crates/production`, `crates/mrp`
- Mode: `--full --deep`
- Reviewed as a partial tree. Each finding below was checked against the full tree at the reviewed commit.

None of these findings is the Rust side of a stock-ledger problem already listed in [the migrations report](../2026-12-09/migrations.md).

## Findings

### Planning mislabels supplier prices

- Level: action_required · Correctness
- Location: `crates/mrp/src/routes.rs:384-384`
- Status: open

When a purchase proposal is converted, `convert_proposal` (`crates/mrp/src/routes.rs:359-394`) reads only `unit_price` and `supplier_product_code` from `purchasing.supplier_products`. It does not read that row's `currency`, and it passes `currency: None`, so `orders::create` uses the supplier's default currency (`crates/purchasing/src/orders.rs:208-221`). A supplier price quoted in another currency ends up on the draft under the wrong currency, and so does the fallback `standard_cost`, which is in the company currency. The goods receipt then copies the order currency onto the stock move (`crates/purchasing/src/receipts.rs:355-356`).

### Short builds deduct unused materials

- Level: action_required · Correctness
- Location: `crates/production/src/complete.rs:245-248`
- Status: fixed (80c8804, refined in b35c5f8)

If a component has no actual consumption given, `complete_order` uses the component's `required_quantity`. That figure was calculated for the full ordered quantity, and the reported output does not change it. Reporting 5 of 10 units therefore backflushes components for 10 and records them as consumed. ADR 0036 says the rest of a short build is covered by another production order, and that order reserves the same components again. The complete dialog has the same gap: it pre-fills each component with `requiredQuantity` (`app/lib/features/production/complete_dialog.dart:26`).

### Short builds mark sales orders ready

- Level: action_required · Correctness
- Location: `crates/production/src/orders.rs:447-450`
- Status: fixed (80c8804)

`sync_order_status` moves the sales order to `ready_for_shipping` once every production order is `completed`, whatever `completed_quantity` says. The status only moves forward (`orders.rs:459`). `release` and `to_release` both count `sum(quantity)` of the non-cancelled production orders, not their output (`orders.rs:837-843`, `orders.rs:1446-1450`), and both accept only `RELEASABLE` statuses, which do not include `ready_for_shipping` (`orders.rs:33`, `orders.rs:818`). After a short completion, the order drops out of the release queue and nobody can release the missing units against it. That contradicts ADR 0036 ("another production order covers the rest").

### Stock enters deactivated locations

- Level: action_required · Correctness
- Location: `crates/inventory/src/ledger.rs:344-346`
- Status: open

`post_move` checks that the destination is active using a plain read (`load_location`, `ledger.rs:246-258`). It never checks again. Deactivating a location or warehouse locks the row and checks that it is empty (`crates/inventory/src/setup.rs:300-326`, `setup.rs:422-438`). That check does not see a move that has not been committed yet. Take a move that read `active = true` before the deactivation took its lock. Its insert waits on the location's foreign-key lock, then goes ahead once the deactivation commits. Warehouse rows are not referenced by the move at all, so a move into a warehouse being deactivated never waits. Either way, stock lands in an inactive location.

### A correction can return the wrong move

- Level: remediation_recommended · Correctness
- Location: `crates/inventory/src/moves.rs:467-470`
- Status: open

If a move with the same ID already exists, `adjust` treats the request as a replay when company, product and either location match. It does not check kind, lot or the requested delta (`moves.rs:458-475`). An ID reused for a different delta or another lot, or one that belonged to a receipt or transfer at that location, returns 200 with the old move and posts nothing. Now take two identical `new_quantity` requests racing for the same ID. The second waits on `lock_balance`, then reads the stock the first one already corrected, so it fails with "the stock is already that quantity" (`moves.rs:524-528`) when it should replay.

### Buyers can order unreceivable lines

- Level: remediation_recommended · Correctness
- Location: `crates/purchasing/src/orders.rs:327-330`
- Status: open

`validate_lines` checks that the product exists, the quantity is positive and there are at most 4 decimals. It does not check the product type or its tracking. At receipt, `post_move` rejects service products (`crates/inventory/src/ledger.rs:333-338`), and serial-tracked quantities have to be whole numbers (`crates/purchasing/src/receipts.rs:294-304`). A service line can therefore never be received, and a serial line ordered as 2.5 can never receive its last 0.5. The order stays `partially_received`.

### Duplicate material entries lose usage

- Level: remediation_recommended · Correctness
- Location: `crates/production/src/complete.rs:244-245`
- Status: open

Each submitted component actual is validated on its own (`complete.rs:205-226`), and nothing rejects two entries for the same `component_id`. The consumption loop then takes the first match with `.find()` (`complete.rs:244`). Any later entry, with its consumption, scrap and serial units, is silently ignored, and the order still closes.

### Invalid supplier countries skew tax

- Level: remediation_recommended · Correctness
- Location: `crates/purchasing/src/suppliers.rs:158-159`
- Status: open

`suppliers::create` and `update` only check that the country is 2 bytes long (`suppliers.rs:158-163`, `suppliers.rs:254-260`). The table has no CHECK constraint on `country` (`migrations/20270109000001_purchasing.sql:11`), and `vat::problem` returns nothing when the tax ID is blank. A typo such as `12` is stored. `validate_lines` then treats the supplier as foreign and uses 0 % VAT on any line without an explicit rate (`crates/purchasing/src/orders.rs:299-302`, `orders.rs:372`).

### Planners see wrong component needs

- Level: remediation_recommended · Correctness
- Location: `crates/mrp/src/engine.rs:565-565`
- Status: open

For a planned build, a component requirement's flow quantity is `need`, which is BOM quantity × build quantity plus scrap. The peg on it carries the parent build `quantity` (`engine.rs:555-566`). On every other peg the quantity is the requirement itself (`crates/mrp/src/run.rs:448`, `run.rs:488`), so the `pegging` in the API shows the wrong amount for planned builds. The Flutter screen shows only the peg number, not this quantity (`app/lib/features/mrp/mrp_page.dart:374-380`), so for now only API users see it.

### Planning recommends retired suppliers

- Level: remediation_recommended · Correctness
- Location: `crates/mrp/src/run.rs:584-588`
- Status: open

The query for preferred suppliers reads `purchasing.supplier_products` and never joins `purchasing.suppliers`, so it does not check whether the supplier is still active. Deactivating a supplier does not clear `is_preferred` either. Proposals keep that supplier's MOQ, lead time and calendar. Converting one without picking another supplier fails, because `orders::create` requires an active supplier (`crates/purchasing/src/orders.rs:208-219`).

### Receipt retries ignore changed currency

- Level: remediation_recommended · Correctness
- Location: `crates/inventory/src/ledger.rs:300-301`
- Status: open

`same_move` compares `unit_cost`, but only when the retry gives one, and it never compares `currency`. `Existing` does not even load the currency (`ledger.rs:218-236`). A retry with the same move ID and number but a different currency is accepted as a replay of the original. It should be rejected as a conflict.

### Reversed serial receipts leave units wrongly in stock

- Level: remediation_recommended · Correctness
- Location: `crates/inventory/src/ledger.rs:938-946`
- Status: open

`reverse_move` sets a serial effect only for `shipment` and `scrap`. For every other reason the effect is `SerialEffect::None`. When a receipt is reversed, `move_serial` deletes the unit's `serial_stock` row (`ledger.rs:825-838`) but leaves its status at `in_stock`, so the unit counts as in stock with no location. Reversing a customer `return` also leaves it `in_stock` with the customer cleared, even though it went back to the customer. No trigger keeps `engineering.serial_units.status` in step with `serial_stock`.

### Stock counts can deadlock with moves

- Level: remediation_recommended · Reliability
- Location: `crates/inventory/src/counts.rs:484-486`
- Status: open

`post_count` locks each physical balance with `lock_balance`, going through the lines in line-ID order (`counts.rs:485-499`). It then calls `post_move`, which locks both sides, including the shared `adjustment` virtual balance, in location-ID order (`crates/inventory/src/ledger.rs:406-424`). Suppose a count holds physical balance A and waits for the virtual balance. Another count or a delta `adjust` holding the virtual balance can be waiting for A. Two counts whose lines are in opposite location order deadlock the same way. PostgreSQL aborts one of them rather than hanging, so the user gets an error and has to try again.

### Unrelated builds can delay parent work

- Level: remediation_recommended · Correctness
- Location: `crates/production/src/orders.rs:631-633`
- Status: open

`POST /production-orders` passes `input.parent_order_id` straight through (`orders.rs:882`). `release_in_tx` only locks that order within the company. It does not check its status, its product, or whether the new order builds one of its components. Scheduling then treats any order with that parent as a subassembly that has to finish first (`crates/production/src/operations.rs:654-666`). An unrelated or mistaken link therefore pushes back the parent's start date. Closed parents can be linked too.

### Currency edits misprice purchase orders

- Level: remediation_recommended · Correctness
- Location: `crates/purchasing/src/orders.rs:438-441`
- Status: open

`orders::update` only works on drafts (`orders.rs:425-437`). It changes the currency and keeps every line amount as it is; there is no exchange-rate conversion. For a draft the buyer typed in, that is the buyer saying what currency those amounts are in.

Drafts created by MRP are different. `convert_proposal` copies each line price from the supplier product or, without one, from the product's standard cost (`crates/mrp/src/routes.rs:359-392`); the buyer never typed those amounts. If the buyer then changes the draft's currency without re-sending the lines, the amounts stay as they were, now labelled with the new currency, and the goods receipt values the stock with them (`crates/purchasing/src/receipts.rs:355-356`). This is separate from "Planning mislabels supplier prices" above, which covers the currency MRP gives the draft when it creates it, not later edits. A currency change on a draft whose lines are not re-sent should re-price or reject those lines, or at least warn the buyer.

### Missing build plans prompt purchases

- Level: remediation_recommended · Correctness
- Location: `crates/mrp/src/run.rs:536-539`
- Status: dismissed (documented rule in ADR 0091)

ADR 0091 item 4 states: "A product with an active BOM (manufactured or configurable) is built; anything else is bought". A manufactured product without an active BOM (or with an empty one) therefore becomes a purchase proposal by design. Releasing such a product would fail anyway (`crates/production/src/orders.rs:603-613`). Showing a warning for it would be a new feature, not a fix for a bug.

### Schedulers can book newly closed days

- Level: remediation_recommended · Reliability
- Location: `crates/production/src/work_centres.rs:630-632`
- Status: dismissed (closures never re-check bookings, so locking would change nothing)

Creating or changing a closure only writes the closure row (`work_centres.rs:630-651`, `work_centres.rs:669-697`). It never checks or moves bookings that already exist. A closure that commits while a booking is being written has the same effect as one that commits a moment after the booking: the booking stays on the closed day either way. Locking the work centre would only change which of the two commits first.

### Supplier terms can go below zero

- Level: remediation_recommended · Correctness
- Location: `crates/purchasing/src/suppliers.rs:194-194`
- Status: dismissed (a CHECK constraint in the database rejects negative terms)

`purchasing.suppliers.payment_terms_days` has `CHECK (payment_terms_days >= 0)` (`migrations/20270109000001_purchasing.sql:16`), and no later migration removes it. A negative value fails the insert or update. The error code `23514` becomes a 422 validation error (`crates/core/src/error.rs:66-75`). A negative value cannot be saved, so it cannot break the import later. Validating it in Rust would only give a clearer error message.
