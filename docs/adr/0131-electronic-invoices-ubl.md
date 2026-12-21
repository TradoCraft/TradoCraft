# 0131 — Electronic invoices as Peppol UBL

**Status:** Accepted (implemented: the format only. Nothing is connected to the billing documents or
sent yet; see the [Peppol sending plan](../superpowers/plans/2026-12-21-peppol-sending.md))

**Context.** Invoices between Belgian businesses must be electronic and travel over Peppol. A
certified access point carries them ([ADR 0123](0123-accounting-ledger.md)), and somebody has to write
the document it carries. Access points offer their own JSON formats for that, each different. A posted
invoice cannot change ([ADR 0097](0097-customer-billing-and-rebates.md)), so a document that turns out
to be invalid after posting is a problem that is hard to repair.

**Decision.**

1. **TradoCraft writes the UBL itself**, as Peppol BIS Billing 3.0, in a new crate
   `tradocraft-einvoice` without I/O, like the pricing engine. What was sent is ours to keep, and
   another access point needs no other mapping.
2. **`check` lists every problem at once**, as typed values with the line number, so the app can show
   them on the draft and point at the field. `to_ubl` refuses a document that has any.
3. **Amounts are copied, not recalculated.** VAT per category is the sum of the lines' VAT. Totals must
   match exactly; the VAT of a rate may differ by less than one unit of currency, which the rules allow
   and partial credits need.
4. **A rounded price is replaced by the line total for the whole quantity** when quantity times price
   misses the line total by more than a cent. The rules allow two cents, and a price of four decimals
   drifts further on large quantities.
5. **Greek VAT numbers are written with `GR`.** BIS 3.1.0 refuses `EL` for customers and says it will
   accept it later.
6. **The official rules decide, not our reading of them.** `scripts/validate-einvoices` runs the UBL
   schema and both official Schematron files over `crates/einvoice/samples`, in CI. The Rust tests hold
   the samples equal to what the code writes. The script first breaks a sample on purpose and stops
   when that goes unnoticed. Rules and tools are downloaded with fixed checksums, not copied here.

**Consequences.**

- Peppol publishes rules twice a year. The script has a table of releases; BIS 3.0.22 leaves it on
  22 February 2027, when 3.1.0 becomes mandatory.
- `check` only sees the shape of unit, currency, country and scheme codes. A code that looks right but is
  not in the official list passes, so the unit mapping of P2 has to be validated by the script too.
- The extra rules for sellers in some countries, such as Germany and the Netherlands, are not covered.
- Discounts and charges are not written separately: the net price already holds them. Attachments,
  prepaid amounts and cash rounding are not supported.
