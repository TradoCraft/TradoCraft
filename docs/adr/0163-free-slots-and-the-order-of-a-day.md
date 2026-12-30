# 0163 — Free slots and the order of work within a day

**Status:** Accepted (implemented; continues the work-centre half of C3 of the roadmap; extends
[ADR 0090](0090-work-centre-planning-board.md))

**Context.** The work-centre board checks a move but does not say where there is room: a planner with a late
operation tries one day after the other. And two operations on the same day have no order, so the workshop
cannot see what to do first.

**Decision.**

1. **Earliest free slot.** `GET /production-orders/{id}/operations/{operation_id}/slots?from`
   (`production.read`) returns, per work centre, the first days on which a pending operation fits.
   - Work centres: the one it is planned on and the other active ones of the same division. There is no list
     of which work centre can do which work, so the planner chooses.
   - Not before today, `from`, the end of the previous operation of the order, and the day after the open
     subassembly orders end, at every level. Scheduling an order uses the same rule.
   - The search is the finite rule of ADR 0090 (`finite::schedule_finite`), so a slot is accepted by the move
     endpoint without `force`. Warnings (after the next operation starts, after the planned-ready date) come
     with the slot.
   - **Late work** (planned to end before today) still has to be done. It takes the first free minutes from
     today on before a slot is looked for. The check of a move does not count it, so a slot can be later than
     the first day the check would accept, never the other way round.
   - Nothing is reserved. The app moves the operation with the checked move; when somebody took the days in
     the meantime it says so and searches again.
2. **Order within a day.** `production.order_operations.day_rank` is the place of an operation among those that
   start on the same day on the same work centre; null comes last, by order number and routing position.
   `PUT /production/work-centres/{id}/queue` (`production.write`) takes the day and **all** pending operations that
   start then, in order. A list that is not exactly what waits there is a 409, so an old screen cannot
   decide over work it does not show. Operations of one production order stay in the order of the routing (422).
   - An operation that goes to another day or work centre loses its place and joins the end. So do later
     operations of its order on that day, which could otherwise come before it. Other days keep their order.
   - Work that was started comes first and is not in the list. Work that goes on from an earlier day comes
     before what starts that day.
   - The change is in the audit trail of the work centre (`queue_ordered`).
3. **App.** On the board a button on each work centre opens its work day by day, to drag into order; the board
   shows the blocks of a day in that order. **Find a free slot** is there, on the late operations and on the
   operations of a production order.

**Consequences.**

- The order changes no dates and no load, and nothing has to be back-filled.
- The order is a place, not a time: a work centre with several units does several operations at once, and no
  start time is worked out.
- Saving a queue first locks the production orders in it, as a move and a schedule do, and then reads the day.
  So a move that is under way is seen (409), and a later one finds the new places. The work centre is not
  locked.

**Not done yet.** A re-flow of the queue after a move; the subassembly dependencies in the check of a move (the
search for a slot has them); clock times within a day; which work centres can do which work; both functions in
the web user interface, which does show the order of the day.
