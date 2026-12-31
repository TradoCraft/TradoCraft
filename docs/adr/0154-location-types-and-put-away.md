# 0154 — Location types and put-away

**Status:** Accepted (implemented). First part of phase WH2 of the
[accounting and warehouse plan](../superpowers/plans/2026-12-20-accounting-and-warehouse.md). Builds on
[ADR 0019](0019-inventory-stock-ledger.md), [ADR 0125](0125-barcodes-and-scanning.md) and [ADR 0144](0144-pick-pack-and-ship.md).

**Context.** A location was a code with a zone and a pick order. The system did not know where goods arrive, where they are kept, or which
stock may not be used, and whoever received goods had to know where they go.

## Decision

### Locations

1. **A location has a purpose**: receiving, storage, picking, packing, shipping or quarantine. Existing and new locations are storage unless
   someone says otherwise, so nothing changes for who does not use it. The column is `purpose`, because `kind` already tells internal
   locations from the virtual ones of the ledger. Packing and shipping are only labels for now.

2. **Stock in quarantine counts as on hand but not as available.** It is not reserved, and a move to a customer or into production is
   refused. It can be scrapped, counted, transferred, and moves of it can be reversed. The availability of an order shows it apart
   (`quarantined`). A location with active reservations cannot become a quarantine location. Reserving and booking stock out hold a
   shared lock on the location, so that this also holds when they happen at the same moment.

3. **Stock in receiving can be sold**, but reservations take it last among stock with the same expiry date. Since
   [ADR 0156](0156-pick-face-replenishment.md) they take stock in picking locations first.

4. **A location can have limits**: stock units, weight, volume, and whether products or lots may lie together. Only put-away keeps to them. A
   transfer, receipt or count records what happened, and refusing that would make the stock wrong. A weight or size that is not in the
   product data does not count.

### Put-away

5. **The list is computed, not kept**: it is what stands in the receiving locations at that moment. There are no tasks that can differ
   from the stock, whichever way the goods came in or left.

6. **Rules** send a product, a product family or everything to a location or a zone of a warehouse. The rule for the product goes first, then
   the one for its family, then the one for everything, each in their order. After the rules comes where the product already is.
   Without either there is no proposal, and the operator chooses. Within a zone the places that hold the product come first, then
   the pick order. A rule never sends goods to quarantine; the location of a rule has to stay a storage or picking location.

7. **What does not fit goes on to the next place.** Whole quantities are split in whole units. Goods earlier in the list take
   their room first, so that the proposals fit together.

8. **Confirming is an ordinary transfer** with the reason `put_away`, from receiving to a storage, picking or quarantine location of the
   same warehouse. The proposal binds nobody: another place is fine when the goods fit. The id comes from the client, so a retry
   books nothing twice.

9. **Reserved stock stays in receiving** and is picked from there. Moving it would mean moving the reservation, for goods that leave soon.

10. **Two people filling one location take turns** (an advisory lock per target), so a limit holds between them.

### Screens

11. **One screen for phones, handhelds and desktops**: scan the goods, scan the place. The proposed place books at once; another place is
    shown first and confirmed by a second scan or the button. Everything can be done by hand.

12. **No new permissions**: seeing needs `inventory.read`, putting away `inventory.write`, rules and locations `inventory.admin`.

## Consequences

* Material planning still counts stock in quarantine, as it does expired lots: it is expected to come free. A company that rejects
  goods scraps them.
* A whole lot can be put in quarantine or blocked wherever it lies since [ADR 0160](0160-lot-quality.md).
* The limits are not checked when goods come in another way, so a location can be over its limit. Put-away then
  proposes nothing more there.
* The Leptos web UI has the same screens: Inventory > Put away, its rules, and the type and limits of a location under Warehouses.
* Two-step transfers between warehouses followed in [ADR 0155](0155-two-step-warehouse-transfers.md). Filling picking locations followed in
  [ADR 0156](0156-pick-face-replenishment.md).
