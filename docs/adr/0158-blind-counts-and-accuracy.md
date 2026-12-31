# 0158 — Blind counts, recounts and stock accuracy

**Status:** Accepted. Second part of phase WH4 of the
[accounting and warehouse plan](../superpowers/plans/2026-12-20-accounting-and-warehouse.md). Builds on the counts of
[ADR 0019](0019-inventory-stock-ledger.md) and the planned counts of [ADR 0157](0157-planned-cycle-counts.md).

**Context.** Who sees the expected quantity tends to write it down. A large difference is more often a counting mistake than a stock
mistake. And posting a count made the counted quantity the stock, so goods that moved between counting and posting were lost.

## Decision

1. **Every count is blind while it is open.** The server leaves out what is expected, the differences and the first quantity, unless the
   reader has `inventory.admin`. Once a count is posted or cancelled everybody with `inventory.read` sees them.

2. **A tolerance per warehouse**, in its count plan: a percentage of the stock, a value in the company currency, or both; empty means not
   looked at. A difference above either one is counted again. The value uses the average cost; without a known cost only the percentage
   counts. A warehouse without a plan has no tolerance.

3. **Checking is a separate step** (`POST /inventory/counts/{id}/check`, `inventory.write`), so that saving halfway does not mark lines that
   are still being counted. Lines outside the tolerance lose their quantity and are counted a second time. The first quantity is kept. The
   second one stands, however large the difference is; only the case at the end of point 6 asks for another.

4. **Posting is refused** while a line waits for its second count, or is outside the tolerance and was counted only once. The app checks
   before it posts.

5. **An entry says which round of counting it is for** (`round`, which goes up each time a line has to be counted again). A screen from
   before the check would otherwise send the quantity of the round before.

6. **The stock when a quantity is entered is kept with it**, and posting corrects the difference with that stock. What moves afterwards
   stays. This replaces the rule of ADR 0019 that the counted quantity becomes the stock. Saving the same quantity again keeps the first
   moment. When more left a place after counting than was found there, the count cannot be right and the line is counted again.

7. **The accuracy report** (`GET /inventory/count-accuracy`) takes the counted lines of the counts posted in a period: how many were exactly
   right, how many were counted twice, and with `inventory.cost` the value of surplus and shortage. In total, by class, by month, and the
   20 products with the largest differences.

8. **A difference is corrected once.** Two counts of the same place, or a count and an adjustment by hand, find the same missing goods. Posting
   therefore takes the corrections since the quantity was entered into account: adjustments, also those of other counts, and reversals of
   moves from before it. The count remembers the last move of the product (`counted_seq`) for this; moves of one product wait for each other,
   so that order is reliable.

## Consequences

* Blind counting is a help, not a secret: who may read the stock can look it up on the stock page.
* The second count is not forced to be done by somebody else.
* What moved between counting on the shelf and entering the quantity is not known. Enter quantities at the shelf.
* The report uses the class a product has now, not the one it had when it was counted. Lines counted twice are judged by the second count.
* For counts that were open during the update, the stock at the moment of the update is taken for the quantities entered before it.
* Counting a place again and finding the same quantity is not seen as a new count. Clear and save the line first.
* The Leptos web UI can check a count and count lines again, and set the tolerance on the page of the planned counts; the report is only in the app.
