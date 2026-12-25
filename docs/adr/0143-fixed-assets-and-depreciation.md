# 0143 — Fixed assets and depreciation

**Status:** Accepted (implemented). First part of phase L4 of the
[accounting and warehouse plan](../superpowers/plans/2026-12-20-accounting-and-warehouse.md); the sale and disposal of an
asset and the yearly depreciation table are the second part ([ADR 0144](0144-disposal-of-fixed-assets.md)). Builds on [ADR 0127](0127-general-ledger-core.md) and
[ADR 0129](0129-automatic-posting.md).

**Context.** A machine that is used for ten years is not a cost of the month it was bought in. Until now it had to be
moved to an asset account by hand, and somebody had to work out and post each month of depreciation.

## Decision

1. **The register is part of the `accounting` module**: categories, assets, their analytic accounts and the
   depreciation that was posted. A category gives a new asset its accounts and its terms. An asset keeps its own copy of
   both, so a later change of the category does not touch assets that are active.

2. **A draft is free, an active asset is not.** Activating an asset fixes its value, start date, category, first month and
   earlier depreciation. Its name, notes, analytic accounts, salvage value, life, method and rate can still change.
   An asset without depreciation can go back to draft; a draft can be deleted.

3. **The plan is computed, not stored.** What is still to come follows from the terms and the posted months, each time
   it is asked for. A change of the terms spreads what is left over the months that are left. A posted month never
   changes, and there is no second copy of the plan that could differ.

4. **Two methods.** Straight-line, and a declining balance: a rate of the book value at the start of the fiscal year,
   by default twice the straight-line rate, until the straight line over what is left is more. The first month
   counts in full or by its days. The last month takes what is left, so the total is right to the cent.

5. **One entry per asset and month**, in the general journal, dated the last day of the month, with the analytic accounts
   of the asset. The months are unique per asset in the database, and the asset is locked while it is depreciated, so
   two runs at the same time post a month once.

6. **A month that is closed is booked in the first later month that is open**, up to the day the run goes to. An asset that is
   entered late catches up that way without opening old periods. A run never goes past the end of the current
   month.

7. **One asset that fails does not hold up the rest.** Each asset has its own transaction; what could not be posted is
   returned with the reason. A request posts at most 200 entries and says when there is more.

8. **The worker can do it.** With `automatic_depreciation` on, it posts the months that have ended, once a day per company, in the
   name of the person who switched it on. That person needs `accounting.post` when it is switched on and at each run. What went
   wrong is shown with the depreciation in the app and tried again the next day.

9. **An asset can come from a line of a supplier invoice** that is approved, is in the ledger and bills no purchase order. The
   approval booked the line as an expense, and that entry stays. Activating the asset posts a second entry that
   moves the value from that account to the asset account. The value is the net amount of the line at the rate of the approval,
   less its approved credit notes. A line can become one asset, or one per unit. An invoice with assets cannot be disputed.
   Goods from a purchase order go through stock, so those assets are added by hand.

10. **Undoing goes through the asset**: the last month first, with a reversal. The ledger refuses to reverse these entries
    directly, because the register would not know.

11. **An asset from another program** gets what was depreciated before and until when. This is needed when it started before
    the first fiscal year. No entry is made for it: it is part of the opening balances.

## Consequences

- A credit note that is approved after an asset was made does not lower the value of the asset; the asset has to go back to draft.
- The declining balance has no legal limits per country, such as the Belgian rules on who may use it. Those belong in the
  localisation pack.
- The API is ready for `accounting.read` (see), `accounting.write` (drafts), `accounting.post` (activate, depreciate, undo, change an
  active asset) and `accounting.admin` (categories, the automatic switch).
