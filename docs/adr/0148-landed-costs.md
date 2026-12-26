# 0148 — Landed costs: freight and duties in the value of the stock

**Status:** Accepted (implemented). Phase L7 of the
[accounting and warehouse plan](../superpowers/plans/2026-12-20-accounting-and-warehouse.md). Builds on
[ADR 0019](0019-inventory-stock-ledger.md) (average cost), [ADR 0046](0046-supplier-invoices-and-three-way-match.md) and
[ADR 0129](0129-automatic-posting.md).

**Context.** The approval of a supplier invoice books a line without a purchase order as an expense. For freight, customs duties and
insurance on goods for stock that is wrong: they are part of what the goods cost. The invoice of a forwarder or customs agent often
comes after the goods, covers several receipts, and has no purchase order of its own.

## Decision

1. **A line of an approved invoice is spread afterwards.** The approval stays as it is. On a line that bills no purchase order,
   someone with `finance.approve` chooses **Spread over receipts**, as a fixed asset is made of such a line (ADR 0143). So a freight invoice
   can be approved and paid before the goods arrive, and the match and the payment are not involved. A line that
   bills a purchase order is refused: its price is in the stock value already.

2. **Over goods receipt lines, of any order and supplier**, by the value they were received at, by quantity or by weight (the
   weight of the product). The person chooses the lines, not only whole receipts, because a duty can concern one product. A product
   without a weight is refused by name when spreading by weight. The shares are in cents and add up to the amount. A receipt
   that was reversed is refused.

3. **The amount** is the net of the line less its approved credit notes, in the company currency at the rate the invoice was booked at. A line
   is spread once and whole; it cannot be spread and be a fixed asset too.

4. **The stock takes the share of the goods that are still there**, in the same way as an invoice price that differs from the order (ADR
   0019): a cost adjustment with the reason `landed_cost` per receipt line raises the value and so the average cost. The share of the goods
   that have left the stock is a price difference. Moves already made keep their cost: there is no back-dated recalculation.

5. **One entry in the stock journal**, dated on the day it is spread: stock and price difference are debited, the expense account of the approval is
   credited, with the cost centre and project of the line, so the cost leaves them too. The approval keeps the account it booked each free
   line on (`supplier_invoice_lines.expense_account_id`), so a mapping that changed since does not matter. For an invoice booked before
   that was kept, the account mapped now is used, and the line is refused when the entry has less on it than its lines come to. All that is booked of the line leaves the
   account: a credit note was booked at the rate of its own date, and what that differs is a price difference. The tax tags of the invoice stay where they are.
   The entry comes from the invoice (source `landed_cost`).

6. **A preview** does the same in a transaction that is rolled back, so it uses the same calculation. When goods leave the stock
   between the preview and the booking, the booking measures again and the division between stock and price difference changes.

7. **Taking it back** puts the amount on the expense account again and takes out of the stock what is still there of it, in an entry of its own.
   What was issued meanwhile was booked at the higher average, so its part stays between the cost of those issues and the price difference. An
   invoice with spread lines cannot be disputed, a spread line cannot be credited, and a credit note on it cannot be disputed, until that is done; then the rest can be spread again. What was
   taken back stays in the list of the invoice.

8. **With automatic posting off** only the stock value changes, and the backfill posts it later, after the approvals. The
   expense then leaves its account at the rate the approval is booked at; if that rate was changed since the cost was spread, the
   difference is a price difference. When an accountant reversed the entry of the invoice or of a credit note on the line, or the
   credit note was booked on another account, the backfill leaves the cost out and its report names it, to book by hand. With it on, a line
   whose approval is not in the ledger is refused until the backfill has run, so that the stock account and the stock value stay equal.

9. **No FIFO.** The plan has it only for when a user needs it, and nobody has asked. Average cost stays the only method.

## Consequences

* The average cost, the stock valuation, cost of goods sold and the cost of production output follow from the moment the cost is spread.
* The price differences account also holds freight for goods that were sold before the freight invoice came. A company that spreads
  costs soon after the receipt keeps it small.
* Not built: an estimate of the freight booked at the receipt, a rule that spreads costs by itself, dividing one line over several
  spreads, and shares typed by hand.
