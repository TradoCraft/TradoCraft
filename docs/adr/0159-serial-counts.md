# ADR 0159: Counting units with a serial number

Status: accepted (last part of phase WH4 implemented)

## Context
Counts work with quantities per location ([ADR 0019](0019-inventory-stock-ledger.md),
[ADR 0157](0157-planned-cycle-counts.md), [ADR 0158](0158-blind-counts-and-accuracy.md)) and leave
products with serial numbers out: every unit is a record of its own, so "2 of 3 found" does not
say which one is gone. Until now a missing unit had to be noticed and issued as scrap by hand.

## Decision
* **A document of its own**, `inventory.serial_counts` (`SNC-2027-00001`), for one internal
  location and, when wanted, one product. Mixing it with quantity counts would give two kinds of
  lines, tolerances and recounts that mean nothing for a unit that is there or not.
* **Starting** keeps which units the system has at the location. **Scanning** records a unit as
  found, with its last move in the ledger at that moment. Several people can scan at once. Scanning a
  unit again refreshes that; a scan can be taken back.
* **The result of a unit** follows the stock until the count is closed, and is kept then:

  | Result | Meaning | Posted |
  |---|---|---|
  | `here` | scanned, and at this location | nothing |
  | `missing` | not scanned, and there without a break since the count started | what is decided |
  | `left` | not scanned, but it left (and perhaps came back) during the count | nothing |
  | `elsewhere` | scanned, at another location according to the system | transfer to here |
  | `unlocated` | scanned, in stock without a location | adjustment to here |
  | `scrapped` | scanned, written off before | that move is reversed, and a transfer to here if needed |
  | `unavailable` | scanned, but delivered, installed, built in or on its way | nothing, only reported |
  | `moved` | it moved after it was scanned | nothing; scan it again if it is there |

  Whether a unit moved is read from the ledger, by its last move, and not from the time in the stock
  of units: rebuilding the balances changes that time, and a unit without a place has none.

  A unit scrapped in production, or by another document, is `unavailable`: undoing that belongs to
  the document that wrote it off.
* **Counting is blind** as in ADR 0158: what is expected and missing is only shown to
  `inventory.admin` while the count is open.
* **Approval** needs `inventory.admin`. Per missing unit it is written off, moved to where it is,
  or kept as it is. Keeping is what the app proposes, so nothing is written off by not looking. The
  request names every missing unit and every unit to be booked here; when that is not what the count
  shows at that moment, it is refused (409). Nothing is posted that the approver did not see.
* **Moves** are ordinary moves of the ledger with the reference `serial_count`. Before the results
  are read, the cost rows of all products in the count are locked in one order: every move of a
  product takes that lock first, so the results stay true until the count is posted. As with
  quantity counts, a reservation does not stop a correction: the stock was not there.
* **The general ledger** gets one entry per written off, found or reversed unit, like the same move
  made by hand, and the backfill includes them. Transfers post nothing.
* Cancelling closes the count without changing stock and keeps what was seen.

## Consequences
* A missing unit is found, decided on and traceable to the count. A unit that turns up after it was
  written off gets its cost back.
* Units with a serial number are not part of the planned counts, nor of the accuracy report. A count
  of a location is started by hand.
* The screens are in the TradoCraft app only, not in the web pages.
