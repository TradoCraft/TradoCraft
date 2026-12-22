# Sending invoices over Peppol through an access point: implementation plan

> **For implementers:** one phase per branch and pull request from `origin/main`. P0 writes the ADR
> (P1 took [0131](../../adr/0131-electronic-invoices-ubl.md) for the format; the provider gets its own). Verify with the commands under *Verification* in
> the [ROADMAP](../../ROADMAP.md). **Status:** P1 to P4 are built
> ([ADR 0132](../../adr/0132-electronic-invoices-from-billing-documents.md) and
> [ADR 0133](../../adr/0133-sending-electronic-invoices.md) say where they differ from this plan). P0, the trial with a
> real test account, and P5, the pilot, are still to do.

**Goal:** a customer invoice or credit note posted in TradoCraft reaches the customer over Peppol once,
and staff can see whether it arrived. TradoCraft makes the UBL; a certified access point carries it
([ADR 0123](../../adr/0123-accounting-ledger.md)).

**Not in this plan:** receiving supplier invoices, running an access point, e-reporting (planned in
Belgium for 2028), self-billing, and sending by e-mail to customers who are not on Peppol.

---

## 1. Starting point

| Needed | State today |
|---|---|
| Immutable, numbered invoices and credit notes with party snapshots | Done ([ADR 0097](../../adr/0097-customer-billing-and-rebates.md)) |
| VAT rounded per rate, spread over the lines | Done; matches how EN 16931 adds up VAT |
| VAT regimes `domestic`, `domestic_reverse_charge`, `intra_eu`, `outside_eu` | Done |
| VAT number check digits, VIES lookup | Done (`core::vat`, `core::vies`) |
| Worker, heartbeat, secrets bound to a company, "live only" rule | Done (ADR 0048, 0052, 0054) |
| XML and HTTP libraries | `quick-xml` and `reqwest` are workspace dependencies |
| Live posting | Closed: `CUSTOMER_BILLING_LIVE_COMPANIES` waits for "invoice delivery" and the accounting handoff |

### Gaps that make an invoice invalid or unsendable

The rule names are from the official validation files
([OpenPEPPOL/peppol-bis-invoice-3](https://github.com/OpenPEPPOL/peppol-bis-invoice-3)).

| Gap | Rule | Fix |
|---|---|---|
| No Peppol address for seller or buyer | R010, R020 | New fields; a Belgian one is proposed from the VAT number as scheme `0208` plus the ten digits (R043 checks them) |
| The customer's reference is on the order (`customer_reference`) but not on the invoice, and may be empty | R003 | Snapshot it; when empty, use a default reference on the customer, then our order number |
| `net_unit_price` is rounded to 4 decimals while `net_total` comes from the exact price, or is typed in on a credit | R120: line total within 0.02 of quantity x price | When the normal price misses, write the line total as the price and the quantity as its base quantity. This is exact |
| Units are free text (`pcs`, `m2`, units taken over from products) | BR-CL-23 | Map `inventory.uoms` to UN/ECE codes; seed the built-in ones; an unmapped unit blocks |
| Delivery date and country are not on the invoice | BR-IC-11, BR-IC-12 (intra-EU) | Snapshot `shipped_at` and the `ship_to_*` fields of the delivery note |
| IBAN is on the company but not in the seller snapshot | BR-61 for a credit transfer | Snapshot it |
| A domestic line at 0 % does not say why | Zero-rated and exempt are different categories | The company chooses the category and reason; without a choice it blocks |

### Two limits outside this plan

- **Only shipped goods can be invoiced.** Repairs, field service, freight and deposits have no TradoCraft
  invoice (ADR 0097), so Peppol sending does not cover them. They keep going out through the accounting
  package until free invoice lines exist.
- **The accounting handoff is still open.** Peppol removes one of the two reasons live posting is closed.
  The export of entries in phase L2 is the other.

---

## 2. Decisions

1. **We generate the UBL ourselves**, as Peppol BIS Billing 3.0, instead of a provider's JSON format. What
   was sent is then ours to keep, and changing provider does not touch the mapping.
2. **A provider sits behind a small trait**: `check_recipient`, `send`, `status`. One adapter first.
3. **Recommended provider: Recommand**, subject to the P0 trial. See section 3.
4. **Checks run before posting, not after.** A posted invoice has a number and cannot change, so a missing
   unit code or address must be a 422 on the draft that names every problem.
5. **Posting never waits for the network.** The XML and a queue row are written in the posting
   transaction; the worker sends. If the access point is down, posting still works.
6. **An uncertain result is never resent blindly.** See section 4.
7. **We poll for status; no webhooks.** The staff API is on the internal network
   ([ADR 0050](../../adr/0050-portal-surface.md)) and should not be opened for this.
8. **Send only.** A company normally receives at one access point, often its accounting package. We do not
   register it as a receiver, so its incoming invoices keep arriving where they do now.
9. **Sending starts with a button.** `auto_send` per company is off until the pilot has gone well.
10. **Real sending happens in a live environment only.** Elsewhere the XML is made and checked. A test
    environment may use the provider's test account after an explicit opt-in.

---

## 3. Choosing the access point

The providers' own sites could not be opened while this was written. This table comes from their public
code on GitHub, and from search results where marked *. **Prices and contracts are not verified.**

| | Recommand | e-invoice.be | Peppyrus |
|---|---|---|---|
| Takes our UBL | Yes | Yes | Yes |
| Protects against double sending | **`Idempotency-Key`**, and says when an outcome is unknown | No key found in the official Python client; upload and send are separate calls | None found in a third-party client |
| Recipient check | Yes | Yes, with supported document types | Yes |
| Status | Per delivery | `DRAFT`, `TRANSIT`, `SENT`, `FAILED` | Message report |
| Test mode | Playground, simulated | Sandbox company* | Separate test host |
| Send without registering to receive | Yes ("send only") | Not found | Not found |
| Notes | Server code is AGPL-3.0, like ours | From EUR 0.25 per document* | Free of charge* |

Recommand fits best because of the idempotency key and the send-only mode. e-invoice.be is the fallback:
store its document id after the upload, before the send.

**To confirm in P0:** price; certification and contract; how long an idempotency key is kept; whether the
XML is sent unchanged; company verification steps; data location; how long documents are kept.

---

## 4. Design

### Code

- **`crates/einvoice`** (new, no I/O, like `pricing`): an `Invoice` model, the checks, and the UBL writer.
- **`finance::einvoice`**: builds that model from a document, the settings, the queue, the endpoints.
- **`finance::access_point`**: the trait, the Recommand adapter and a fake for tests.
- **`apps/worker`**: one more step per pass, with a short timeout so a slow provider does not hold up mail.

### Data (one migration, `finance` schema unless noted)

- `einvoice_connections`: company, provider, provider's company id, seller scheme and id, `secret_ref`,
  `active`, `auto_send`, `last_ok_at`, `last_error`. No secret in the database.
- `einvoice_transmissions`: document, company, recipient, XML, SHA-256, BIS version, status, provider
  document id, attempts, `next_try_at`, `last_error`, timestamps. The row id is the idempotency key. A
  partial unique index allows **one transmission per document that is not `failed` or `rejected`**.
- `einvoice_events`: append-only history of status changes and provider answers.
- `customer_documents`: `buyer_reference`, `order_number`, `delivery` (jsonb), `payment_iban`.
- `crm.customers`: Peppol scheme and id, default buyer reference, last check and its result.
- `inventory.uoms`: `unece_code`.

The XML is about 20 KB without attachments, so it stays in the table and is backed up with it.

### Status

```
queued -> sending -> accepted -> delivered
             |           `-----> rejected
             |-> queued     nothing was sent (refused connection, 429, 5xx that says so)
             |-> failed     refused; needs a person
             `-> unknown    timeout or lost answer
```

- The worker commits `sending` before the call. A row left in `sending` by a crash becomes `unknown`.
- `unknown` is retried with the **same key and the same bytes** while the provider still keeps the key.
  After that, look the document up by invoice number; if that is not conclusive, a person decides.
- Resending after `failed` or `rejected` makes a new row with the same invoice number, for example after a
  unit code was fixed. If the amounts or parties are wrong, a credit note corrects the invoice.
- `delivered` means the customer's access point has it. It does not mean the customer accepted it.

### VAT mapping

| Regime | Category | Reason code |
|---|---|---|
| `domestic`, rate above 0 | S | none |
| `domestic`, rate 0 | Z or E, chosen by the company | for E |
| `domestic_reverse_charge` | AE | `VATEX-EU-AE` |
| `intra_eu` (goods) | K | `VATEX-EU-IC` |
| `outside_eu` | G | `VATEX-EU-G` |

A credit note is a UBL `CreditNote` with positive amounts and a reference to the original invoice.

### Who gets one

| Customer | Behaviour |
|---|---|
| Belgian business, Belgian seller | Required: posting is blocked until the checks pass |
| Business elsewhere with a Peppol address | Optional |
| Required, but not found on Peppol | Posting is allowed after a warning; the invoice is listed as "not sent", with a place to record how it was delivered |
| Private person, or no VAT number | Not applicable |
| Registered historical invoice | Never sent |

An accountant must confirm the "not found on Peppol" row, and the fallback reference in section 1.

### API and screens

- `POST /customer-invoices/{id}/einvoice/check`, `.../send`, `.../retry`, `.../record-delivery`;
  `GET .../einvoice` (status and history) and `.../einvoice/xml`; `GET`/`PUT /finance/einvoice-settings`.
- Permissions: `billing.read` to view, `billing.post` to send, new `einvoicing.admin` for the settings.
- App, in five languages: a Peppol status on the list with a "needs attention" filter; problems on the
  draft, each with a link to the field to fix; history and actions on the invoice; the settings page; the
  Peppol fields on the customer.
- Administrators get a mail when an invoice is `failed`, `rejected`, or `unknown` for over a day.

---

## 5. Phases

| Phase | Content | Size | Done when |
|---|---|---|---|
| **P0** | ADR; trial with a Recommand test account; the open questions in sections 3 and 6 | S | One hand-made invoice passes validation and the provider is confirmed |
| **P1** (done) | `crates/einvoice`: model, checks, UBL invoice and credit note | M | The samples below pass the official rules in CI |
| **P2** (done) | Migration, snapshots at draft and posting, checks on the draft, unit codes, customer and company fields, their screens, XML download | L | Every postable demo invoice gives valid XML, or a clear list of problems |
| **P3** (done) | Connection, adapter, queue, worker step, polling, retry, audit | L | The failure tests below pass against the fake |
| **P4** (done) | Status in the app, needs-attention list, mail, runbook, wiki | M | A user can send, follow and fix an invoice without help |
| **P5** | Pilot with one company, then `auto_send` | S | See below |

Order: P0 beside P1 or P2, then P3, P4, P5. P1 and P2 do not depend on the provider.
After P2 the XML can already be downloaded and uploaded by hand somewhere else, which is a usable stopgap.

**Later:** PDF inside the XML, invoice responses from the buyer, receiving supplier invoices into the
three-way match, invoices for services and repairs, and the web UI.

### Tests

- **Official rules in CI.** Run the EN 16931 and Peppol Schematron files, pinned to a release, on: each VAT
  regime, mixed rates, a partial delivery, a quantity over 400 with a rounded price, a full credit, a
  partial credit with a typed amount, special characters, and a foreign currency.
- **Release change.** BIS 3.0.21 is mandatory since 17 August 2026; 3.1.0 becomes mandatory on
  22 February 2027. Test against both until then.
- **Property test:** random lines always satisfy R120 and the totals.
- **Failures:** timeout after the provider accepted, crash while sending, two workers, a double click, a key
  that has expired, 429 and 5xx answers. In each case the fake provider must end up with one invoice.
- **Isolation:** another company cannot read the XML, use the connection or use the secret.
- **Environments:** a clone of live data never sends; `envctl clone` clears the connection.

### Pilot

1. Send test invoices to the provider's test account and compare each with its PDF.
2. **Turn off sending in the accounting package** for the invoices TradoCraft now sends. Otherwise
   customers get them twice.
3. Allow the company in `CUSTOMER_BILLING_LIVE_COMPANIES`, once the accounting handoff works too.
4. Send to a few known customers by hand, and ask them to confirm what they received.
5. Switch on `auto_send` when a full invoicing run needed no manual repair.

---

## 6. Open questions

| Question | Who | Proposed answer |
|---|---|---|
| Which access point? | Owner | Recommand, after the P0 trial |
| Where does the company receive Peppol invoices today? | Owner | Leave it there |
| How are service and repair invoices sent meanwhile? | Owner | From the accounting package |
| What is required when a Belgian customer is not on Peppol? | Accountant | Record another delivery and warn |
| May our order number stand in for a missing customer reference? | Accountant | Yes |
| Which reason applies to domestic 0 % lines? | Accountant | Choose per company |
| How long must the XML be kept? | Accountant | Never delete it automatically |
| Exact scope and fines | Accountant | Check the FPS Finance pages; they could not be opened for this plan |
