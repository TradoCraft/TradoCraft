# 0108 — MRP net-change runs and scheduled worker job

**Status:** Accepted (extends [ADR 0091](0091-material-requirements-planning.md); C2 of the roadmap)

**Context.** [ADR 0091](0091-material-requirements-planning.md) runs a full-company MRP
calculation synchronously inside a single `POST /mrp/runs` HTTP request. As the product catalogue,
BOM depth, and open order volume grow, full synchronous runs increase request latency and hold the
company planning lock longer than necessary.

**Decision.** Support incremental net-change MRP runs and scheduled execution in `apps/worker`.

1. **Dirty-product tracking.** Planning input changes write to `mrp.dirty_products`
   in the same transaction. The database triggers cover shared products and BOMs, sales and
   shipments, stock and warehouse settings, purchasing and supplier calendars, and production,
   routings and work-centre calendars. Each transaction writes its own marks, coalescing repeats
   for the same company and product. Marks written after a run's snapshot survive its cleanup.
   Shared product and BOM changes have catalogue-wide transaction markers evaluated against
   each company's previous planning snapshot, including companies provisioned during an edit.
   Warehouse eligibility and calendar edits mark the whole company. Their dependents can be
   added by another transaction while the edit is in progress.
2. **Manual runs.** `POST /mrp/runs` accepts optional `mode` (`regenerative` by default, or
   `net_change`). A net-change run follows active BOM links in both directions and includes all
   open lines of any affected PO, recursively. Rescheduling a PO is a decision about the whole
   order (ADR 0106). The run supersedes open proposals only in the affected scope and consumes
   the marks visible in the same repeatable-read transaction. Removed dependencies mark their
   former endpoints too.
   - Net change falls back to regeneration when there is no baseline for the same planning date,
     horizon length and database server session. This handles horizon rollover, date-dependent
     proposals, and transaction IDs from a previous server after a restore or restart.
   - With a matching baseline and no dirty products, the run records a zero-proposal result
     without loading planning inputs or replacing proposals.
3. **Scheduled worker job.** `mrp.schedules` holds at most one schedule per company: days of the week, up
   to 24 times of the day on the clock of the company, and the horizon. Planners (`production.write`)
   set it with `PUT /mrp/schedule`; who may read proposals sees when the next run is and why the last
   one failed.
   - An automatic run is always a net change, so there is no mode to choose: the first run of a day has
     no baseline for that day and plans everything again, a later one only what changed.
   - Every run, also by hand, plans from the date it is in the time zone of the company when the planning
     starts, so that midnight in UTC is no second start of a day. The worker has nobody's rights to
     check, so the run and its audit event have no user; `automatic` tells such a run apart.
   - The worker plans in a task of its own, next to the imports, so that a long run does not hold up
     the mail. It claims a schedule and renews the claim every minute while it is at it, so that no
     other worker makes the same run; one that lost its claim all the same does not keep its run. A
     run cut off when the worker stops is rolled back and done again after 10 minutes.
   - The next run follows when the company changes its time zone. It is computed from now: a worker
     that was away plans once, not once for every run it missed. A run that fails leaves the open
     proposals as they were and waits for its next time.
   - Nothing is planned while the production module is switched off for the company.

**Consequences.**

- Nightly or periodic MRP runs keep proposals fresh without blocking a planner's browser session.
- Full `regenerative` runs remain available at any time to reconcile the entire company.
- An automatic run can replace a proposal that a planner is looking at. Converting it is then refused, as
  after a run by hand, and the app shows the new proposals. A dismissed proposal that is still needed
  comes back with the first run on a later day.
- Replaced proposals are kept, as before. With a run every day they add up; removing old ones is left for
  when that becomes a burden.
