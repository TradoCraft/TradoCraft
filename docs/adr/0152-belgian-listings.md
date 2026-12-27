# 0152 — The Belgian client listing and intra-EU listing

**Status:** Accepted (implemented). Fourth part of phase L8 of the
[accounting and warehouse plan](../superpowers/plans/2026-12-20-accounting-and-warehouse.md). Builds on
[ADR 0151](0151-belgian-vat-return.md).

**Context.** Next to its VAT return a Belgian company files two listings: once a year the customers with a Belgian VAT number, and per month or
quarter the sales to customers with a VAT number of another EU country.

## Decision

1. **Both add up the VAT figures kept per ledger entry**, the figures the VAT return is made of. The client listing leaves out customers
   below the threshold, so its total is not that of the returns. Credit notes count as
   negative amounts on their own date, and so do reversals.

2. **Customers are taken together by VAT number**, in one spelling, because two customers can be branches of one company. The number is the
   one the customer has now: correcting it corrects the listing.

3. **The client listing is of a calendar year**, whatever the fiscal years are. It takes sales with regime `domestic` and
   `domestic_reverse_charge`. A number is listed when its turnover without VAT is above 250 euro after credit notes, or below -250.

4. **The intra-EU listing is of fiscal periods**, like the VAT return. Goods have code `L`, services `S`. A credit note on an invoice of an earlier month
   or quarter gets a line of its own with the period it corrects, and so does a reversal of an earlier entry.
   A reversed credit note is about the period of its invoice too, so the two cancel out.

5. **Only for books in euro.** The threshold and the amounts to file are in euro, so a company with another currency is refused.

6. **The listings say what is missing** instead of blocking: no own VAT number, invoices that never reached the ledger, entries made by hand in
   the grids of the listing, customers without a VAT number or with one that cannot be right, and for the client listing a year that is
   not over and sales to another country on a Belgian number.

7. **They live in the finance module**, which knows customers and invoices; the ledger module does not. It writes its files with the
   table of the financial reports, so PDF, Excel and CSV look the same.

## To confirm with an accountant

* The threshold of 250 euro applies after credit notes, and a negative total beyond 250 euro is listed too.
* Every credit note on an earlier invoice is a correction of that earlier period.
* Exempt sales under article 44 are not told apart: such customers must be taken out by hand.

## Not covered

* Filing at Intervat (XML): see [ADR 0153](0153-intervat-files.md).
* Triangular trade (code `T`): such a sale is listed as `L`.
* Whether a quarterly filer must file the intra-EU listing monthly.
