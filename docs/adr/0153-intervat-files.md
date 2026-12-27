# 0153 — Files for Intervat

**Status:** Accepted (implemented; not yet checked against the official schemas, see below). Fifth part of phase L8 of the
[accounting and warehouse plan](../superpowers/plans/2026-12-20-accounting-and-warehouse.md). Builds on
[ADR 0151](0151-belgian-vat-return.md) and [ADR 0152](0152-belgian-listings.md).

**Context.** The VAT return, the client listing and the intra-EU listing had to be typed over at Intervat, the portal of the Belgian tax
administration. Intervat also takes an XML file for each.

## Decision

1. **Each report has a file for Intervat** with the figures it shows: one company, one filing per file. The user checks the report, uploads
   the file and signs there. TradoCraft sends nothing, because that needs an access of the company at the administration.

2. **No file is made when the format cannot hold it**: periods that are no month or quarter, a missing or wrong own VAT number, a grid below
   zero, a Belgian VAT number that cannot be right, books in another currency, an intra-EU listing without customers, and a client listing of a
   year that is not over. The message says what to correct. What is only suspicious stays a message in the report.

3. **An intra-EU number of another country is refused only for its shape**, not for its check digits, whose exceptions we do not all know.

4. **What the figures do not say is asked**: whether to pay out VAT that comes back, whether there is nobody to put on the client listing, and the
   reference of an earlier filing that this one replaces. Nothing is chosen for the user.

5. **A return without figures** has grid 71 with 0.00, because the format wants one amount at least.

6. Optional details of the company that do not fit, such as a faulty e-mail address, are left out.

## Checks

The site of the administration does not let programs download its schemas (`NewTVA-in_v0_9.xsd`, `NewICO-in_v0_9.xsd`, that of the client listing and the
two they share). The files are written from copies of the schemas of the two listings in an open source package (`l10n_be_vat_reports` of the
Odoo Community Association), and for the VAT return from two open source libraries that agree with each other. The two listings were validated
against those copies, with stand-ins for the shared types. **Before the first real filing** the files have to be validated against the official schemas.

## Not covered

* Sending to Intervat, filing for several companies in one file, and filing by a representative.
* Payment forms, attachments, and the explanations that Intervat asks for figures it finds unlikely: these are given at Intervat.
* The December prepayment (grid 91).
* A client listing in the year itself, when a company stops.
* A correction of a period that was filed in the other rhythm (month or quarter): it is named in the rhythm of the new listing.
