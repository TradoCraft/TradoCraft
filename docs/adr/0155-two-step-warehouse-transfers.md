# 0155 — Two-step transfers between warehouses

**Status:** Accepted (implemented). Second part of phase WH2 of the
[accounting and warehouse plan](../superpowers/plans/2026-12-20-accounting-and-warehouse.md). Builds on
[ADR 0019](0019-inventory-stock-ledger.md), [ADR 0129](0129-automatic-posting.md) and [ADR 0154](0154-location-types-and-put-away.md).

**Context.** A transfer was one move: the stock was in the other place at once. Between two buildings goods are on the road for hours or
days. Until they arrive nobody should sell them there, and somebody has to notice when they do not arrive. The ledger had a virtual
location `transit` for this, which nothing used.

## Decision

### The document

1. **A transfer between warehouses is a document** (`inventory.transfers`, number `TR-YYYY-NNNNN`) with lines: product, the location the goods
   leave, lot or serial unit, and quantity in the stock unit. It is a `draft`, then `in_transit`, then `done` when nothing is on its way any
   more. A draft can be `cancelled`. A service van counts as a warehouse. The transfer of one move stays, for moves inside a warehouse and
   for who does not need the steps.

2. **A draft holds nothing.** It does not reserve stock. Sending takes all lines or none, and refuses what is not there or is reserved for orders.

3. **What was sent arrives in parts.** Each line keeps what was received, returned and lost; the rest is on its way. More than was sent
   cannot be received: a surplus is a mistake at the warehouse it left, corrected there by a count.

4. **Goods can also go back** to a location of the warehouse they left, **or be written off** when they are lost. Writing off is a stock
   correction, so it needs `inventory.admin` and a reason.

### The ledger

5. **Goods in transit are still the company's.** The average cost, the stock valuation and the stock account count `transit` like an internal
   location. Sending, receiving and returning therefore change no value and post nothing. A loss leaves the stock at the average cost and is
   posted to the stock corrections.

6. **They are not on hand.** Nobody can reserve, ship, use or count them. The stock list shows them apart as `in_transit`.

7. **Only a transfer moves stock through `transit`**, and its balance cannot go below zero, unlike that of the other virtual locations. The
   moves of a transfer cannot be reversed one by one, because the document would no longer match the stock.

8. **A serial unit stays registered at `transit`** while it travels. Without that it would look like a unit that has no place yet, and could be
   received a second time by hand. A lost unit has no place and can be received again when it turns up.

9. **Material planning counts what is on its way** to an active warehouse as stock, whatever day it is expected, and so does the warning for the
   reorder level. A transfer between two warehouses does not lead to a purchase. Goods on their way to a van do not count, like stock in vans.

10. **A warehouse cannot be closed** while goods are on their way to or from it, nor the location they were taken from: they can still come back.

### Retries

11. **The ids of the transfer and of every arrival come from the client**, and `inventory.transfer_moves` keeps which move belongs to which
    line and step. A request that is repeated books nothing twice, also when the transfer is done by then. The same id with other content is
    refused. Requests for one transfer take turns on its row. When the app gets no clear answer, it first repeats that request as it was;
    until then nothing else is booked, whatever was counted since.

12. **A draft has a version.** Changing or sending it names the version that was on the screen, and is refused when somebody changed the draft
    in the meantime. Two people who scan on the same draft cannot drop each other's lines.

### Screens

13. **Scan what leaves and scan what arrives.** On a draft a scan adds goods from the location scanned last. On arrival a scan counts them, and
    one button books what was counted. The goods arrive in the receiving location of the warehouse when it has one, so put-away takes over
    from there. Everything can be done by hand.

14. **No new permissions**: seeing needs `inventory.read`; preparing, sending, receiving and returning `inventory.write`.

## Consequences

* The stock per location no longer adds up to the valuation while goods are on their way: the difference is what is in transit.
* The Leptos web UI has the same screens: Inventory > Transfers between warehouses lists them, and a transfer is filled, sent and received there.
* There is no document to print yet that travels with the goods.
* Deliveries to customers do not go through `transit`; they still leave the stock when they are shipped.
* The last part of WH2, filling picking locations, followed in [ADR 0156](0156-pick-face-replenishment.md).
