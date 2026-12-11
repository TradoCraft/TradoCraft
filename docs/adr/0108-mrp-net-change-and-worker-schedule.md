# 0108 — MRP net-change runs and scheduled worker job

**Status:** Proposed (extends [ADR 0091](0091-material-requirements-planning.md); C2 of the roadmap)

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
3. **Scheduled worker job.** Add a per-company MRP schedule configuration (`mrp.schedules`:
   `enabled`, `cron` or interval, `horizon_days`, `mode`) and a polling pass in `apps/worker` that
   runs MRP in the background using the same `tradocraft-mrp` runner and planning lock.

**Consequences.**

- Nightly or periodic MRP runs keep proposals fresh without blocking a planner's browser session.
- Full `regenerative` runs remain available at any time to reconcile the entire company.
