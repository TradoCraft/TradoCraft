# 0145 — Sale and disposal of fixed assets, and the depreciation table

**Status:** Accepted (implemented). Second part of phase L4 of the
[accounting and warehouse plan](../superpowers/plans/2026-12-20-accounting-and-warehouse.md). Builds on
[ADR 0143](0143-fixed-assets-and-depreciation.md) and [ADR 0142](0142-cash-flow-and-scheduled-financial-reports.md).

**Context.** An asset that is sold or thrown away has to leave the books: what it cost, what was depreciated, and the profit or
loss that is left. An accountant also wants one table per year with those amounts for every asset.

## Decision

1. **A disposal is one action on an active asset**: a day, and for a sale the price without VAT and the account the sale was
   booked on. A preview shows the depreciation, the book value and the profit or loss before anything is booked. The day
   cannot be in the future, or before a month that is depreciated already.

2. **The depreciation up to the day comes first**, with an entry per month as in a normal run. By the day, the last month counts
   by its days. By the month, the month the asset leaves in does not count, unless it stayed until the last day: the first
   month counted in full.

3. **One entry takes the asset out.** It clears the depreciation and the cost, takes the price off the account of the sale, and books the
   difference as a profit or a loss with the analytic accounts of the asset. The accounts for profit and loss are on the category.
   They are optional, and a disposal that needs one that is missing is refused.

4. **The sale itself is an ordinary customer invoice** (or an entry). The invoice books the price as revenue; the disposal moves
   it from there to the profit or loss. The user picks the account, because assets have no link with invoices or products.

5. **Undoing goes through the asset.** It reverses the entry of the disposal and the months the disposal posted. The months from
   before stay. The disposal that was undone is kept, also when the asset is deleted later, because the cash flow statement of its
   periods needs it. The ledger refuses to reverse the entries of an asset, and the entries that undid them.

6. **The cash flow statement tells sales apart.** The generic layout has two new lines: the profit on disposals, taken off the
   operating activities, and what was received, under the investing activities. With those lines the entries of disposals no
   longer count on the accounts of the assets, so the depreciation line shows depreciation only. A company's own layout can have both
   lines or neither. Without them it works as before. The change in cash is the same either way.

7. **The depreciation table is a report file**, `fixed_assets`, in PDF, Excel and CSV, also by e-mail on a schedule. Per asset it has the cost
   and the depreciation at the start of the periods, what changed, the end, and the book value, with totals per category. It goes by
   the dates of the entries, and a note names each account whose balance in the ledger differs from the assets on it. In Excel and CSV those notes are the last rows.

## Consequences

- An asset that went back to draft stays in the table of the periods it was active in, with its present accounts. A draft that is
  deleted is no longer in any table, and the note then shows the difference.
- Part of an asset cannot be disposed of yet.
- An asset without an entry of its own counts as bought on the day it was first used, which can differ from the day it was booked.
- The price that was received is under the investing activities in the period of the disposal, also when the customer pays later; the
  difference is in the change in trade receivables.
- Existing companies add accounts for profit and loss to their categories themselves. The generic chart has 4970 and 6150 for new
  companies.
