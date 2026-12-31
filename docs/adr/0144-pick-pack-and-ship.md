# 0144 — Pick lists, short picks and packages

**Status:** Accepted (implemented; not yet tried on a dedicated handheld). Phase WH3 of the
[accounting and warehouse plan](../superpowers/plans/2026-12-20-accounting-and-warehouse.md). Builds on
[ADR 0035](0035-delivery.md) (delivery notes and shipping) and [ADR 0125](0125-barcodes-and-scanning.md) (scanning).

**Context.** A delivery note proposes its picks from the reservations of the order, and is shipped as a whole. Somebody
who walks through the warehouse for ten notes had ten papers, wrote down what was missing, and corrected the notes
afterwards. Nothing recorded which goods went into which box.

## Decision

### Pick lists

1. **A pick list does not decide what to pick.** Its lines are the lines of planned delivery notes, which come from the
   reservations as before. Shipping stays in the delivery note.

2. **One list is one walk**: one warehouse, and one zone when the planner chooses or splits by zone. Making lists for
   several notes at once makes as many lists as that needs. Lists made together share a wave number.

3. **Locations get a zone and a pick order** (`pick_sequence`, 0 is none and comes last). Lines are sorted by it. The
   plan had this in WH2; it came forward because WH3 is built first.

4. **A note line is on one list at a time and is picked once.** The database guards it with a partial unique index. The
   lines of a cancelled note or order show as cancelled; nothing has to be cleaned up.

5. **Confirming a pick writes it to the note**: the quantity, the lot and the serial unit that were scanned. A pick of
   nothing removes the line. When a line names a lot or unit, another one is refused. Sending the same confirmation
   again changes nothing, so a handheld with a bad connection can repeat it; a different one is refused,
   also when only what to do with the rest of a short pick differs.

6. **A short pick gives a reason** (`not_found`, `too_few`, `damaged`, `other`) and says what happens to the rest:
   * `back_order`: the rest stays open on the order. Its reservation stays where it was, so stock that was not found
     is not promised to somebody else.
   * `reallocate`: the rest is looked for elsewhere in the warehouse, first in what the order has reserved itself, then
     in free stock, and is added to the same list. The order never holds more than it still needs. The reservation at
     the short place is given up.

7. **A short pick does not correct the stock.** Only a count does. After `reallocate` the missing goods count as free
   stock until somebody counts the place.

8. **A list completes itself** with its last pick. Closing one earlier lets go of what is still open, which can then go on another list.
   Assigning a list to somebody is information, not a lock.

### Packages

9. **Packing is optional.** A note without packages ships as before. Once it has packages, everything on it must be
   packed and no package may be empty before it ships. A line whose lot or serial number is not known yet cannot be packed.

10. **An SSCC is scanned, typed, or made here** from the GS1 company prefix in the delivery settings and a running number. It is
    checked (18 digits with a check digit) and unique in the company. A package without one gets a label with the note
    number and the package number, and that code scans as well. The number of a removed package is not used again, because its label may
    still be on a box.

11. **Packing slips and package labels** are Typst templates like the other documents: a page per package, and labels of
    100 × 150 or 100 × 50 mm.

12. **A note that is being picked or packed keeps its lines.** Its date, address and carrier can still change. It does not ship
    with open picks.

### Screens

13. **One picking screen** for phones and handhelds. It shows one pick at a time and asks for the location, then the goods, until
    the quantity is there; it then confirms and goes on. A scan at the wrong place or of the wrong goods says what was expected.
    Every step can be done by hand, because labels are missing or damaged. A camera button only shows where there is a camera.

14. **The wave planner** lists the planned notes that still have something to pick, filtered by carrier, date, warehouse and zone.

15. **No new permissions.** Making lists needs `delivery.write`; picking and packing need `delivery.ship`; either may assign
    and close lists.

## Consequences

* The scan endpoint answers with packages and pick lists too.
* Changing the lines of a note that is on an open list, also when its own picks are done, or packed, is refused (`delivery_note_being_picked`,
  `delivery_note_packed`). Clients that send unchanged lines with other changes keep working.
* The carrier and tracking number are typed or scanned. Carrier integration stays out of scope.
* There is no printed pick list; the picking list of a delivery note still exists.
* The Leptos web UI has the same screens under Delivery > Pick lists. A keyboard scanner works there, also when no field has the focus. The camera,
  the sounds and the scanner settings are only in the app.
