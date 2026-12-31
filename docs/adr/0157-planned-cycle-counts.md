# 0157 — Planned cycle counts

**Status:** Accepted. First part of phase WH4 of the
[accounting and warehouse plan](../superpowers/plans/2026-12-20-accounting-and-warehouse.md): classes and planning. Blind counts with
recounts and an accuracy report are in [ADR 0158](0158-blind-counts-and-accuracy.md); counting serial numbers is in [ADR 0159](0159-serial-counts.md). Builds on the counts of
[ADR 0019](0019-inventory-stock-ledger.md).

**Context.** Counting everything once a year stops the warehouse for a day and finds mistakes long after they were made. Counting a little
every day avoids both, but then somebody has to decide what, and how often. What matters most in money should be counted most often.

## Decision

1. **A plan per warehouse** (`inventory.count_plans`), off until an inventory administrator saves it. It holds the period that is looked
   at, the limits of the classes and the number of days in which each class is counted once. Usual values: 12 months, 80 and 95 %, and
   30, 90 and 365 days.

2. **Classes follow the value of what was used**: the issues out of the warehouse in the period, each at the cost it was booked at. The products of
   the highest value that together make up the first share are A, including the one that crosses the line; then B; the rest is C, also
   what was not used. Issues that were reversed and scrap do not count; a transfer to another warehouse or a van is not use.

3. **Older issues are kept apart.** Those from before average costing count at the standard cost they were recorded with, converted at the
   rate of their day when that is in another currency, and the page says what share of the value they are. An issue without a known cost
   adds nothing to the value; its quantity is shown and the product is flagged, because its class may be too low.

4. **A class can be set by hand** and then stays, also when the classes are worked out again. That happens in the first planning of each
   month and whenever the plan is saved.

5. **What is counted is a product at a location**, all lots together, in storage, picking and quarantine. In receiving, packing and
   shipping goods only pass. It is due when it was never counted there, or its last posted count is at least the days of its class ago. A line that
   was left empty was not counted, so it stays due; when one lot was left empty, so does the whole place.

6. **Each class gets its own share of the day**: as many places as it takes to get round in its days, with five working days a week. Those
   never counted go first, then the longest ago. So the first round is spread by itself, and the many C products do not hold up the
   A products.

7. **One count per working day and warehouse**, made by the worker as an ordinary count marked `planned`. While it is open no other is made;
   the next one catches up on the working days since the last, at most five. *Make a count now* does the same without waiting, also on a day off.
   Counts of the worker are in the name of who last saved the plan; the app shows *Planned*.

8. **No new permissions**: seeing needs `inventory.read`, making a count now `inventory.write`, the plan and the classes
   `inventory.admin`. Values are only shown with `inventory.cost`.

## Consequences

* Working days are Monday to Friday; public holidays are not known. A count made on a holiday waits for the next day.
* When counts stay open longer than a week, the rounds take longer than planned. The page shows how many places are due.
* A place that the system thinks is empty is not planned; stock found there is added to a count by hand.
* A planned count is best posted the same day. What moves after a line was counted is kept ([ADR 0158](0158-blind-counts-and-accuracy.md)).
* A plan that fails is tried again the next working day, and the failure is in the log of the worker.
* The Leptos web UI has the page too, with the settings, the classes and *Make a count now*.
