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
- Status: fixed (59bb1df)

When a purchase proposal is converted, `convert_proposal` (`crates/mrp/src/routes.rs:359-394`) reads only `unit_price` and `supplier_product_code` from `purchasing.supplier_products`. It does not read that row's `currency`, and it passes `currency: None`, so `orders::create` uses the supplier's default currency (`crates/purchasing/src/orders.rs:208-221`). A supplier price quoted in another currency ends up on the draft under the wrong currency, and so does the fallback `standard_cost`, which is in the company currency. The goods receipt then copies the order currency onto the stock move (`crates/purchasing/src/receipts.rs:355-356`).

Resolution: `convert_proposal` now reads the supplier product's `currency` with its price and passes it to `orders::create`; without a supplier product the standard cost goes in with the company's currency. The supplier's default currency only applies to orders typed in by a buyer. Test: `a_converted_purchase_is_in_the_currency_of_its_price_and_retired_suppliers_are_skipped`.

### Short builds deduct unused materials

- Level: action_required · Correctness
- Location: `crates/production/src/complete.rs:245-248`
- Status: fixed (80c8804, refined in b35c5f8)

If a component has no actual consumption given, `complete_order` uses the component's `required_quantity`. That figure was calculated for the full ordered quantity, and the reported output does not change it. Reporting 5 of 10 units therefore backflushes components for 10 and records them as consumed. ADR 0036 says the rest of a short build is covered by another production order, and that order reserves the same components again. The complete dialog has the same gap: it pre-fills each component with `requiredQuantity` (`app/lib/features/production/complete_dialog.dart:26`).

### Short builds mark sales orders ready

- Level: action_required · Correctness
- Location: `crates/production/src/orders.rs:447-450`
- Status: fixed (80c8804, refined in b35c5f8)

`sync_order_status` moves the sales order to `ready_for_shipping` once every production order is `completed`, whatever `completed_quantity` says. The status only moves forward (`orders.rs:459`). `release` and `to_release` both count `sum(quantity)` of the non-cancelled production orders, not their output (`orders.rs:837-843`, `orders.rs:1446-1450`), and both accept only `RELEASABLE` statuses, which do not include `ready_for_shipping` (`orders.rs:33`, `orders.rs:818`). After a short completion, the order drops out of the release queue and nobody can release the missing units against it. That contradicts ADR 0036 ("another production order covers the rest").

### Stock enters deactivated locations

- Level: action_required · Correctness
- Location: `crates/inventory/src/ledger.rs:344-346`
- Status: fixed (2c38485)

`post_move` checks that the destination is active using a plain read (`load_location`, `ledger.rs:246-258`). It never checks again. Deactivating a location or warehouse locks the row and checks that it is empty (`crates/inventory/src/setup.rs:300-326`, `setup.rs:422-438`). That check does not see a move that has not been committed yet. Take a move that read `active = true` before the deactivation took its lock. Its insert waits on the location's foreign-key lock, then goes ahead once the deactivation commits. Warehouse rows are not referenced by the move at all, so a move into a warehouse being deactivated never waits. Either way, stock lands in an inactive location.

Resolution: `post_move` reads an internal destination again with its location row and its warehouse row held `FOR SHARE` until the move commits, and checks `active` on that read. A deactivation (`FOR UPDATE`, then the emptiness check) either waits for the move and then sees its stock (409), or the move waits for the deactivation and then sees the place inactive (422). Virtual destinations are not locked, so the shared virtual rows do not become a hot spot. Test: `stock_does_not_enter_a_location_or_warehouse_deactivated_meanwhile` (holds the deactivation's lock in a transaction). The MRP test `warehouse_change_replans_stock_added_while_the_change_was_uncommitted` relied on a receipt landing in a warehouse whose deactivation was uncommitted, which now waits; it books the receipt first and still checks that a run in between does not lose the warehouse change.

### A correction can return the wrong move

- Level: remediation_recommended · Correctness
- Location: `crates/inventory/src/moves.rs:467-470`
- Status: fixed (2c38485)

If a move with the same ID already exists, `adjust` treats the request as a replay when company, product and either location match. It does not check kind, lot or the requested delta (`moves.rs:458-475`). An ID reused for a different delta or another lot, or one that belonged to a receipt or transfer at that location, returns 200 with the old move and posts nothing. Now take two identical `new_quantity` requests racing for the same ID. The second waits on `lock_balance`, then reads the stock the first one already corrected, so it fails with "the stock is already that quantity" (`moves.rs:524-528`) when it should replay.

Resolution: an id that exists only replays when it was a correction (`adjustment`/`correction`) of the same product at the same location, with the same lot (by id or number), the same note and, for a `delta`, the same signed change; anything else is a 409. A `new_quantity` request checks again for its id after it has locked the balance, so an identical request that waited behind its original replays (200) instead of failing with "the stock is already that quantity". Tests: `a_correction_id_replays_only_the_same_correction`, `a_set_to_retry_racing_its_original_is_replayed` (holds the balance lock while both copies queue).

### Buyers can order unreceivable lines

- Level: remediation_recommended · Correctness
- Location: `crates/purchasing/src/orders.rs:327-330`
- Status: fixed (a6c1098)

`validate_lines` checks that the product exists, the quantity is positive and there are at most 4 decimals. It does not check the product type or its tracking. At receipt, `post_move` rejects service products (`crates/inventory/src/ledger.rs:333-338`), and serial-tracked quantities have to be whole numbers (`crates/purchasing/src/receipts.rs:294-304`). A service line can therefore never be received, and a serial line ordered as 2.5 can never receive its last 0.5. The order stays `partially_received`.

Resolution: `validate_lines` (create and line updates) refuses a service product and a fractional quantity of a serial-tracked product with a 422 naming the line. Test: `lines_that_could_never_be_received_are_refused`.

### Duplicate material entries lose usage

- Level: remediation_recommended · Correctness
- Location: `crates/production/src/complete.rs:244-245`
- Status: fixed (bd4d30d)

Each submitted component actual is validated on its own (`complete.rs:205-226`), and nothing rejects two entries for the same `component_id`. The consumption loop then takes the first match with `.find()` (`complete.rs:244`). Any later entry, with its consumption, scrap and serial units, is silently ignored, and the order still closes.

Resolution: `complete_order` refuses a component that is listed more than once with a 422, before anything is booked. Test: `a_component_listed_twice_on_completion_is_refused`.

### Invalid supplier countries skew tax

- Level: remediation_recommended · Correctness
- Location: `crates/purchasing/src/suppliers.rs:158-159`
- Status: fixed (a6c1098)

`suppliers::create` and `update` only check that the country is 2 bytes long (`suppliers.rs:158-163`, `suppliers.rs:254-260`). The table has no CHECK constraint on `country` (`migrations/20270109000001_purchasing.sql:11`), and `vat::problem` returns nothing when the tax ID is blank. A typo such as `12` is stored. `validate_lines` then treats the supplier as foreign and uses 0 % VAT on any line without an explicit rate (`crates/purchasing/src/orders.rs:299-302`, `orders.rs:372`).

Resolution: supplier create and update use `suppliers::normalize_country`, which reuses `core::filter::country_code` (two ASCII letters, upper-cased), the rule the supplier import and the other country fields already apply; no ISO 3166 list exists in the code base, so a well-formed but unassigned code such as `XX` is still accepted. Migration `20270321000001_supplier_country_check.sql` normalises case and spaces and adds `CHECK (country ~ '^[A-Z]{2}$')`; a stored value that is still invalid stops the migration so it is corrected by hand instead of guessed. Test: `supplier_validation_and_duplicate_codes` (now also `12`, `1D` and a direct SQL update).

### Planners see wrong component needs

- Level: remediation_recommended · Correctness
- Location: `crates/mrp/src/engine.rs:565-565`
- Status: fixed (59bb1df)

For a planned build, a component requirement's flow quantity is `need`, which is BOM quantity × build quantity plus scrap. The peg on it carries the parent build `quantity` (`engine.rs:555-566`). On every other peg the quantity is the requirement itself (`crates/mrp/src/run.rs:448`, `run.rs:488`), so the `pegging` in the API shows the wrong amount for planned builds. The Flutter screen shows only the peg number, not this quantity (`app/lib/features/mrp/mrp_page.dart:374-380`), so for now only API users see it.

Resolution: the `Planned` peg on a component requirement now carries `need` (the component quantity with scrap), like every other peg; ADR 0091 says pegging lists the requirements a proposal serves. Test: the engine unit test `a_built_product_asks_its_components_for_the_day_its_build_starts` now expects 12 (4 frames × 3 parts).

### Planning recommends retired suppliers

- Level: remediation_recommended · Correctness
- Location: `crates/mrp/src/run.rs:584-588`
- Status: fixed (59bb1df)

The query for preferred suppliers reads `purchasing.supplier_products` and never joins `purchasing.suppliers`, so it does not check whether the supplier is still active. Deactivating a supplier does not clear `is_preferred` either. Proposals keep that supplier's MOQ, lead time and calendar. Converting one without picking another supplier fails, because `orders::create` requires an active supplier (`crates/purchasing/src/orders.rs:208-219`).

Resolution: the preferred-supplier query joins `purchasing.suppliers` and keeps only active suppliers, so a product whose preferred supplier is retired is planned without one (no MOQ, lead time or calendar of that supplier) and the buyer chooses a supplier when converting. Test: `a_converted_purchase_is_in_the_currency_of_its_price_and_retired_suppliers_are_skipped`.

### Receipt retries ignore changed currency

- Level: remediation_recommended · Correctness
- Location: `crates/inventory/src/ledger.rs:300-301`
- Status: fixed (2c38485)

`same_move` compares `unit_cost`, but only when the retry gives one, and it never compares `currency`. `Existing` does not even load the currency (`ledger.rs:218-236`). A retry with the same move ID and number but a different currency is accepted as a replay of the original. It should be rejected as a conflict.

Resolution: the replay check loads the stored `currency` and, when the retry gives a cost, compares it with the currency the retry would book: the one it gives (trimmed, upper-cased) or else the company's. A retry without a cost is still not compared on cost, as before. ADR 0019 updated. Test: `a_receipt_retry_in_another_currency_is_a_conflict`.

### Reversed serial receipts leave units wrongly in stock

- Level: remediation_recommended · Correctness
- Location: `crates/inventory/src/ledger.rs:938-946`
- Status: fixed (2c38485)

`reverse_move` sets a serial effect only for `shipment` and `scrap`. For every other reason the effect is `SerialEffect::None`. When a receipt is reversed, `move_serial` deletes the unit's `serial_stock` row (`ledger.rs:825-838`) but leaves its status at `in_stock`, so the unit counts as in stock with no location. Reversing a customer `return` also leaves it `in_stock` with the customer cleared, even though it went back to the customer. No trigger keeps `engineering.serial_units.status` in step with `serial_stock`.

Resolution: reversing a `return` receipt of a serial unit is now refused (409): the return cleared the unit's customer and its delivered or installed status, the ledger keeps neither, and a reversal would have left the unit `in_stock` at the customer. Shipping the unit again records the customer. For the other receipts the behaviour is kept on purpose: the unit is left `in_stock` without a location, which ADR 0019 defines as a unit registered but not received (stock is counted from `serial_stock`, not from the status), and a later receipt takes it in again. ADR 0019 updated. Tests: `a_delivered_serial_unit_comes_back_through_a_return_receipt` (reversal refused), `a_reversed_serial_receipt_leaves_the_unit_registered_and_receivable`.

### Stock counts can deadlock with moves

- Level: remediation_recommended · Reliability
- Location: `crates/inventory/src/counts.rs:484-486`
- Status: fixed (2c38485)

`post_count` locks each physical balance with `lock_balance`, going through the lines in line-ID order (`counts.rs:485-499`). It then calls `post_move`, which locks both sides, including the shared `adjustment` virtual balance, in location-ID order (`crates/inventory/src/ledger.rs:406-424`). Suppose a count holds physical balance A and waits for the virtual balance. Another count or a delta `adjust` holding the virtual balance can be waiting for A. Two counts whose lines are in opposite location order deadlock the same way. PostgreSQL aborts one of them rather than hanging, so the user gets an error and has to try again.

Resolution: new `ledger::lock_balances` locks a set of balances (creating missing rows) ordered by product, location and lot, the order `post_move` takes the two sides of one move in. `post_count` locks every counted place and its `adjustment` balance this way before reading any, and a `new_quantity` adjustment locks its place and the adjustment balance the same way, so neither holds a place while waiting for the shared adjustment balance. Test: `a_count_waiting_for_the_adjustment_balance_holds_no_place_a_move_needs` (holds the adjustment balance like a move in progress, then takes the counted place with a lock timeout).

### Unrelated builds can delay parent work

- Level: remediation_recommended · Correctness
- Location: `crates/production/src/orders.rs:631-633`
- Status: fixed (bd4d30d)

`POST /production-orders` passes `input.parent_order_id` straight through (`orders.rs:882`). `release_in_tx` only locks that order within the company. It does not check its status, its product, or whether the new order builds one of its components. Scheduling then treats any order with that parent as a subassembly that has to finish first (`crates/production/src/operations.rs:654-666`). An unrelated or mistaken link therefore pushes back the parent's start date. Closed parents can be linked too.

Resolution: `release_in_tx` checks the locked parent: it must be `released` or `in_progress` (409 otherwise) and must have a component of the product being released (422 otherwise). The automatic and per-component subassembly releases already satisfy both. Test: `a_parent_order_must_be_open_and_use_the_product`; the existing "older way" release with a parent still passes.

### Currency edits misprice purchase orders

- Level: remediation_recommended · Correctness
- Location: `crates/purchasing/src/orders.rs:438-441`
- Status: fixed (a6c1098)

`orders::update` only works on drafts (`orders.rs:425-437`). It changes the currency and keeps every line amount as it is; there is no exchange-rate conversion. For a draft the buyer typed in, that is the buyer saying what currency those amounts are in.

Drafts created by MRP are different. `convert_proposal` copies each line price from the supplier product or, without one, from the product's standard cost (`crates/mrp/src/routes.rs:359-392`); the buyer never typed those amounts. If the buyer then changes the draft's currency without re-sending the lines, the amounts stay as they were, now labelled with the new currency, and the goods receipt values the stock with them (`crates/purchasing/src/receipts.rs:355-356`). This is separate from "Planning mislabels supplier prices" above, which covers the currency MRP gives the draft when it creates it, not later edits. A currency change on a draft whose lines are not re-sent should re-price or reject those lines, or at least warn the buyer.

Resolution: `orders::update` refuses (422) a currency change on a draft with lines unless the lines are sent with it, priced in the new currency. Converting the amounts was not chosen: there are no exchange rates in the system, and a draft's prices may be typed or copied from planning. Re-sending the same currency, in any spelling, is not a change. The Flutter app and the web UI always send the lines with an edit, so neither is affected. Test: `a_new_currency_on_a_draft_needs_its_lines_priced_again`.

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
