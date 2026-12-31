# 0156 — Filling picking locations from storage

**Status:** Accepted (implemented). Third and last part of phase WH2 of the
[accounting and warehouse plan](../superpowers/plans/2026-12-20-accounting-and-warehouse.md). Builds on
[ADR 0019](0019-inventory-stock-ledger.md) and [ADR 0154](0154-location-types-and-put-away.md).

**Context.** Picking is fast when a small quantity of what sells often lies within reach, with the rest elsewhere. Somebody has to
see in time that such a place runs empty, and know where the goods come from. ADR 0154 gave locations the type picking, but nothing
happened with it.

## Decision

1. **A level per product and picking location**: a minimum and a maximum in the stock unit (`inventory.replenishment_levels`). A location can
   have levels for several products. Only a picking location can have them, and it stays one as long as it does.

2. **Below the minimum it is filled up to the maximum.** What counts is what lies there, also when it is reserved: the proposal is about
   space on the shelf. At the minimum nothing is proposed, so a location is filled in one go and not piece by piece.

3. **The list is computed, not kept**, like that of put-away. Locations where the product has run out
   come first, then the pick order.

4. **Goods come from storage locations of the same warehouse**, without what is reserved there. Lots that expire first go first and expired lots
   stay where they are; then the pick order. Stock that is proposed for one location is not proposed for the next. Receiving is left out:
   put-away takes care of that, and its rules can name a picking location.

5. **The limits of the location hold** (ADR 0154): only what fits is proposed. When storage has nothing, or it does not fit, the line stays on
   the list and says which of the two it is.

6. **Confirming is an ordinary transfer** with the reason `replenishment`, from a storage to a picking location of the same warehouse. Another
   quantity is fine, also above the maximum, because a box is not opened for it; more than fits in the location is refused. It takes
   turns with put-away on the location, and the id comes from the client.

7. **Reservations take stock from picking locations first**, among stock of a warehouse with the same expiry date. Without this, orders
   would still be picked from storage and the picking location would never run empty. A company without picking locations notices nothing.

8. **Scan the goods, then the picking location.** The code of a storage location shows what to take there. When the app gets no clear answer
   it first sends the same move again.

9. **No new permissions**: seeing needs `inventory.read`, moving `inventory.write`, levels `inventory.admin`.

## Consequences

* Goods reserved in storage are picked in storage, also when the picking location is filled afterwards. Reservations are not moved.
* An earlier expiry date in storage still goes before the picking location.
* Nothing warns by itself: somebody opens the list.
* The Leptos web UI has the same screens: Inventory > Fill picking locations, and the minimum and maximum behind it.
