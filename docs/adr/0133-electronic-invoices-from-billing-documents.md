# 0133 — Electronic invoices from billing documents

**Status:** Accepted (implemented)

**Context.** [ADR 0132](0132-electronic-invoices-ubl.md) writes a document as Peppol UBL when it is given
everything the format needs. A TradoCraft invoice ([ADR 0097](0097-customer-billing-and-rebates.md)) had
only part of it: no Peppol addresses, no customer reference or order number, no delivery, units without
an official code, and no reason for a domestic line without VAT. A posted invoice has a number and cannot
change, so what is missing has to be found before.

**Decision.**

1. **What belongs to the sale is copied into the draft**: the customer's reference, our order number,
   and the date and address of the delivery. A credit note copies them from its invoice. Existing
   documents were filled in by the migration.
2. **What belongs to the format is read when the XML is made**: Peppol addresses, unit codes, the bank
   account and the VAT choice. A missing one can then be added while the draft stands, or even after
   posting.
3. **The Peppol address is one text, `scheme:value`**, on the customer and in the company's settings,
   with its check digits verified. Left empty, a Belgian business gets the one that follows from its VAT
   number (`0208` and the enterprise number).
4. **`GET /customer-invoices/{id}/einvoice` lists all problems**, each with a stable `code`, the value it
   is about and the place to `fix` it. The app shows them on the draft in the user's language.
5. **Who gets one** is a `scope`: `required` between two Belgian businesses, `optional` for others with a
   Peppol address, `not_applicable` for private persons and customers without an address, `historical` for
   registered old invoices. A customer whose VAT number was added after the order counts as a business
   and gets a problem. Otherwise it would pass for a private person without anybody noticing.
6. **`POST /customer-invoices/{id}/refresh-parties`** copies the present details of both parties into a
   draft, audited. The buyer comes from the order, which does not change, so without this a wrong VAT
   number could never be corrected.
7. **A company switch `required_to_post`, off by default**, refuses (422) to post a `required` document
   with problems and names them all. The check runs after numbering in the same transaction, so a refused
   document gives its number back. With the switch on, the XML is stored with its SHA-256 in
   `finance.einvoices`, and a download returns those bytes. With it off, the XML is made on request.
8. **Units carry a UN/ECE code** (`inventory.uoms.unece_code`). The migration fills the built-in ones;
   only codes of the official list are accepted. Units are shared by all companies, and so are the codes.
9. **Domestic lines at 0 % need a choice** by the company: zero-rated or exempt, with a reason. Without
   one they are a problem.
10. **A foreign-currency invoice with VAT states it in the company's currency too**, at the latest rate on
    or before the invoice date.
11. A new permission **`einvoicing.admin`** for the settings and unit codes, held by administrators and
    accountants.

**Consequences.**

- The customer's reference is written both as purchase order number and as buyer reference. A reference on
  the customer record replaces the second one. When there is none, our order number satisfies the rule.
- Posting an invoice gives it a **payment reference** and keeps the company's IBAN of that moment (phase L3b). Both are
  on the PDF and in the XML (`PaymentID`, `PayeeFinancialAccount`). Between a Belgian seller and customer the reference
  is the structured communication, written with its `+++` and slashes; otherwise it is an ISO 11649 `RF` reference.
  Invoices posted before keep their number as reference in the XML. The IBAN is entered in the e-invoice settings.
- A payment by bank transfer is only mentioned when the company has an IBAN. An invoice without one is
  valid, so this is not reported.
- The customer's fields are shared by all companies, like the rest of that record.
- The web UI keeps the new customer fields when it saves a customer, but does not show them yet.
- Sending is [ADR 0134](0134-sending-electronic-invoices.md). Without a connection the XML can be downloaded and
  uploaded somewhere else by hand.
