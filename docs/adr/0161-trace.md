# ADR 0161: Tracing a lot or serial number

Status: accepted (second part of phase WH5 implemented)

## Context
When a part turns out to be bad, somebody has to know where it came from, what it went into and which customers have it. All of that was
recorded already: every stock move names its lot or unit and the document it belongs to ([ADR 0019](0019-inventory-stock-ledger.md)),
and the genealogy says which unit is built into which ([ADR 0011](0011-bom-revisions-and-serial-genealogy.md)). Nobody could follow it.

## Decision
1. **The trace is read, not kept.** `GET /inventory/lots/{id}/trace` and `GET /inventory/serial-units/{id}/trace` follow the stock moves
   and the genealogy, in both directions, from one moment in time. There is no table that could disagree with the ledger. Moves that
   were reversed do not count.
2. **A production order links what it used to what it made.** Which bolt of a lot went into which unit is not known, so every unit of the
   order is listed. Units that were built in with their own serial number come from the genealogy, which does know it.
3. **A part that was taken out again** is listed with the date, but the trace does not go on from there: whoever has the unit now does not
   have that part.
4. **Every lot and unit is listed once**, at its shortest distance, with all the ways it is connected.
5. **The customers** are those a lot was shipped to or used up for (an issue against their order), and for a unit the customer who has it now. A unit that came back is with nobody. A
   lot that came back in part keeps its customer: a return does not say who sent it.
6. **What is missing is said.** The list of customers may be used to call goods back, so the answer tells when it can be too short: goods
   went into products without lots or serial numbers, goods were shipped, used by hand or used in a repair without a customer being named, there were more than 2,000 lots and units in one
   direction, or the user may not see a number or name (they need the right to read purchasing, production, deliveries, orders or
   customers). The app says "no customer received it" only when none of these is the case.

## Consequences
* Parts without a lot or serial number are not in the trace.
* Goods used in a repair or a job through a stock issue do not say whose repair it was, unless the unit was built in with its serial number.
  The trace counts them, so that somebody looks them up.
* The screen is in the app only, from the page of a lot and of a serial number. The Leptos web UI does not have it.
* Calling the customers back, with a mail merge, is the last part of WH5.
