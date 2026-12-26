# 0150 — VAT on purchases without VAT

**Status:** Accepted (implemented). Second part of phase L8 of the
[accounting and warehouse plan](../superpowers/plans/2026-12-20-accounting-and-warehouse.md). Builds on
[ADR 0046](0046-supplier-invoices-and-three-way-match.md) and [ADR 0129](0129-automatic-posting.md).

**Context.** Every supplier invoice was booked as a domestic purchase. A purchase from another EU country, a service from outside the EU
and a domestic reverse charge have no VAT on the invoice, but the company owes it itself and usually deducts it at once. That
VAT was missing in the ledger, so no VAT return could be made from it.

## Decision

1. **A supplier invoice has a VAT regime**: `domestic`, `domestic_reverse_charge`, `intra_eu` or `outside_eu`, the same four as sales.
   Existing invoices stay `domestic`, because that is how they were booked. A credit note has the regime of its invoice.

2. **When nobody chooses, the regime follows from the invoice.** VAT on a line means the supplier charged it: `domestic`. Otherwise the
   countries of the company and the supplier decide. Only the country counts, not whether the supplier has a VAT number. The regime
   can be changed while the invoice is a draft.

3. **A line has a separate `reverse_charge_rate`.** `vat_rate` stays what the supplier charged. At most one of the two is above 0. The
   totals, the three-way match, the payable and payments therefore do not change; the VAT owed is shown apart.

4. **The default rate** is that of the order line when above 0, else the standard rate of the company's country. For a line outside the EU
   with a product that is no service it is 0, whatever the order says, since customs charges that VAT on import. A line without a
   product is not known to be goods, so there the user enters 0. A company that reports import VAT in its own return enters the rate. A program that
   does not send the rate leaves that of an unchanged line as it is.

5. **The VAT mapping has a second account and second list of grids**, for the VAT due. Approval posts the VAT per rate twice: debit on the
   account of the deductible VAT, credit on that of the VAT due, for the same amount. A credit note does the opposite, and a dispute
   reverses the entry as before. Without one of the accounts the approval is refused.

6. **Mappings are seeded** for every rate above 0, with the accounts of domestic purchases and domestic sales, for new companies by the
   setup and for existing ones by the migration. Grids stay empty until the Belgian pack fills them.

## Not covered

* Partial deduction: all VAT is deducted.
* VAT of another country on an invoice: it goes in the price, with a rate of 0.
* Goods, services and investments, which the Belgian grids tell apart: added with the VAT return ([ADR 0151](0151-belgian-vat-return.md)).
* The Rust web screens do not show the regime. An edit there keeps it, unless VAT is entered on a line.
