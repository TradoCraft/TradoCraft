# 0151 — The Belgian VAT return

**Status:** Accepted (implemented). Third part of phase L8 of the
[accounting and warehouse plan](../superpowers/plans/2026-12-20-accounting-and-warehouse.md). Builds on
[ADR 0129](0129-automatic-posting.md) and [ADR 0150](0150-vat-on-purchases-without-vat.md).

**Context.** A Belgian company files a periodic VAT return with a fixed set of grids. The report "VAT by grid" adds up what was booked
with the tags of the VAT mappings. That cannot fill the return: an invoice of a purchase order books the value of the receipt, not what was
invoiced, one mapping cannot tell goods from services, and somebody has to type every grid first.

## Decision

1. **The VAT figures of a document are kept next to its entry**, in `accounting.vat_details`: base and VAT per regime, rate and kind of supply,
   in the company currency, with the partner. They are written in the transaction that posts the entry. The VAT adds up to what was booked per
   rate. A dispute or a reversal by hand has the same figures with the opposite sign, on its own date. The client listing and
   the intra-EU listing will use the same table.

2. **A supplier invoice line has a kind**: `goods` (to sell or use in production, grid 81), `other_goods` and `services` (82) or `investment` (83).
   By default a product that is no service is `goods` and everything else is `services`. A sale follows its product; without one it is goods, as
   its account already was.

3. **The rules are in code** (`belgian_vat.rs`), not in the mappings, because the law sets them and not the company:

   | Document | Base | VAT |
   |---|---|---|
   | Sale at 0, 6, 12, 21% | 00, 01, 02, 03 | 54 |
   | Sale with domestic reverse charge | 45 | |
   | Sale to another EU country: services, goods | 44, 46 | |
   | Sale outside the EU | 47 | |
   | Credit note issued: to another EU country, other | 48, 49 | 64 |
   | Purchase with VAT | 81 to 83 | 59 |
   | Purchase with domestic reverse charge | 81 to 83 and 87 | 56 and 59 |
   | Purchase from another EU country: goods, services | 81 to 83 and 86, 88 | 55 and 59 |
   | Service from outside the EU | 82 and 87 | 56 and 59 |
   | Goods from outside the EU, import VAT in the return | 81 to 83 and 87 | 57 and 59 |
   | Goods from outside the EU, VAT paid to customs | 81 to 83 | by hand |
   | Credit note received with VAT (domestic) | less in 81 to 83; 85 | 63 |
   | Credit note received without VAT: from another EU country, other reverse charge | less in 81 to 83; 84, 85 | 61 and 62 |

   71 or 72 is the difference between 54 + 55 + 56 + 57 + 61 + 63 and 59 + 62 + 64.

4. **Entries made by hand count by their tags**: a line with one of these grids as tag counts on the natural side of that grid. That is how
   the VAT that customs charged and corrections (61, 62) get in. Tags of documents are ignored here, so nothing counts twice.

5. **The return says what is wrong with it**: periods that are no month or quarter, a missing VAT number, drafts, a rate Belgium does not
   have, entries without figures and grids below zero. It does not block; the user decides.

6. **Existing entries are filled by the migration**, except approvals that were disputed later, since their lines may have changed. The return
   names those entries. A filled amount can differ by a cent from what was booked when one rate has goods and services.

7. Only a company in Belgium has the report. It can be downloaded as PDF, Excel and CSV like the other reports. "VAT by grid" stays for companies elsewhere.

## To confirm with an accountant

* A credit note on a purchase with reverse charge has no VAT on it, so its VAT goes to 61 and 62 and not to 63.
* All sales outside the EU go to 47.

## Not covered

* Filing at Intervat (XML): see [ADR 0153](0153-intervat-files.md). The client listing and the intra-EU listing are in [ADR 0152](0152-belgian-listings.md).
* Partial deduction, and prepayments.
* Services under a special scheme, such as triangular trade.
* The Rust web screens do not show the kind of purchase. An edit there keeps it.
