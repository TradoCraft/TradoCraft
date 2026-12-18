# 0120 — Customer delivery address, blocked state and contact fields

**Status:** Accepted (implemented in the API, import, export, Flutter and web screens)

**Context.** The customer record had one address, an `active` flag and e-mail and phone. Business
systems generally also keep a delivery address apart from the invoice address, a way to stop selling
to a customer without deactivating it (an unpaid-invoice stop, a credit hold), and a website, mobile
and fax number. These are not company-specific, so they belong to the record itself and not to the
integrator-defined custom fields of ADR 0118.

**Decision.** Migration `20270401000001_customer_general_fields.sql` adds nine columns to
`crm.customers`, the shared customer record (ADR 0003). There is no `company_id`: the fields are
the same in every company.

* **Delivery address.** `delivery_street`, `delivery_postal_code`, `delivery_city` (text, empty by
  default) and `delivery_country_code` (nullable two-letter code, checked like `country_code`).
  All empty means "same as the main address"; so do empty lines with only a country: such a
  country is kept and shown, but it counts nowhere, not for the delivery note and not for the
  default country of a quotation or order. A row with only a country is accepted, not refused:
  imports from other systems often fill only the country, and refusing them would fail whole
  files. The one completeness rule: when any delivery line is filled in, `delivery_country_code`
  is required (422). Nothing else is forced.
* **Blocked.** `blocked` (boolean, default false) and `blocked_reason` (text, at most 500
  characters, optional). The reason is cleared when the customer is not blocked. Blocked is not
  inactive: an inactive customer is also out of the lists and its portal sessions are ended
  (ADR 0014); a blocked customer only gets no new documents.
* **Contact fields.** `website` (at most 200 characters, trimmed, no scheme required), `mobile` and
  `fax` (at most 50 characters each). They are free text; no number format is checked.
* **Whole-record saves.** `PUT /customers/{id}` is a whole-record save. The new input fields are all
  optional: a field left out keeps its stored value, so a client that does not know them (an older
  screen, the portal, a script) cannot wipe them. An empty string clears a text field; for
  `delivery_country_code` too. The rules are checked on the merged record. Create treats a missing
  field as empty.
* **Where blocked is enforced.** Wherever a new sales document starts, with a message that names the
  customer and, when there is one, the reason (`customer C0001 is blocked: <reason>`):
  `crm::get_customer_for_quoting` (new quotations, new revisions, repricing and edits of an existing
  quotation, configured quotations, the configurator's customer check, the quotation import) beside
  its inactive check; the open sales order import (a row error on `customer_code`); and the
  conversion of a quotation into an order (nothing was checked there before). The refusal changes
  nothing: the quotation stays as it was.
* **Where it is not.** Existing quotations and orders stay readable; delivery notes, shipping and
  invoicing of existing orders go on; the portal and its sessions are untouched; the customer
  itself can be edited, which is how it is unblocked.
* **Blocked applies in every company.** Because the fields sit on the shared record, a customer
  blocked by one company is blocked in all of them. Per-company blocking would need the flag on the
  per-company terms; it is deferred.
* **Delivery address consumers.** The customer has a delivery address when at least one delivery
  line is filled in (`Customer::has_delivery_address()`). A new delivery note takes its `ship_to_*`
  from that address, else from the main address as before (`Customer::shipping_address()`). The
  default destination country follows the same rule (`Customer::delivery_country()`): the
  delivery country when there is a delivery address, else the main country. Sales and delivery
  therefore agree: a quotation is never priced for freight to a country its delivery note does not
  ship to by default. Where the default applies: an installation quotation without an explicit
  `delivery_country_code` (ADR 0026) takes it, and so does the quotation import (installation
  quotations) and the open sales order import. A stock quotation without an explicit country has
  no country; the customer's country is not filled in for it. An order converted from a quotation
  copies the country of the quotation.
* **Snapshots unchanged.** The customer address copied onto a quotation (`customer_street`, ...),
  the `sales.order_customer_snapshots` view, invoices, their PDFs and e-invoicing keep using the main
  address. The delivery address is not an invoice address.
* **Import and export.** The customer import and export (ADR 0029, ADR 0067) have the columns
  `delivery_street`, `delivery_postal_code`, `delivery_city`, `delivery_country_code`, `blocked`,
  `blocked_reason`, `website`, `mobile` and `fax`, all optional. A missing column keeps the value, a
  blank cell clears it, so an export imports back unchanged. The list filters on `blocked`
  (`GET /customers?blocked=`, also as a group), and the report catalog offers the fields.
* **Audit.** Every change is in the audit trail field by field. The chatter shows none of them yet.

**Consequences.** One shared flag stops all selling to a customer, which is what a credit hold
usually means, but a company that wants to block alone cannot. Editing an existing quotation of a
blocked customer is refused like that of an inactive customer, because both go through the same
check. An inactive customer can
still be converted from an existing quotation (unchanged, not a decision of this ADR).

**Deferred.** Several delivery addresses per customer (a list with a default and a choice per
order); delivery addresses of suppliers; blocking per company; a block that lets some document types
through; showing the block and the delivery address on printed documents; chatter messages for the new fields.
