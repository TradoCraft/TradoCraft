# 0109 — MRP demand forecasts

**Status:** Accepted (extends [ADR 0091](0091-material-requirements-planning.md); C2 of the roadmap)

**Context.** [ADR 0091](0091-material-requirements-planning.md) plans only against confirmed sales
orders and open production orders. For long-lead-time purchased components or make-to-stock
subassemblies, waiting for a confirmed customer order leaves insufficient time to procure or build.

**Decision.** Add company-scoped product demand forecasts in `tradocraft-mrp` and feed them into
the planning engine.

1. **Forecast table & API.** `mrp.forecasts` (`company_id`, `product_id`, `period_start`, `period_end`,
   `quantity`, `notes`) with `GET`, `POST`, `PUT` and `DELETE` under `/mrp/forecasts`. Whoever may read
   proposals may read them; `production.write` or `purchasing.write` changes them. A `POST` takes one
   product and 1 to 60 periods, all or none, so that a year is entered at once. Every change is audited.
2. **Periods.** Both days are included, at most 366 days. The periods of a product do not overlap: every
   write takes a lock per company and product and then checks. An exclusion constraint would need the
   `btree_gist` extension, which not every database role may create. So an order belongs to one forecast
   at most.
3. **Consumption.** What was sold in the period is the quantity on order lines of the confirmed revision,
   due in the period by the same date the planning uses (ADR 0107), of orders that are confirmed or
   further. **Shipped quantities count too**: the forecast is for the whole period, and a delivery halfway
   does not bring the expectation back. A cancelled order gives its part back. What remains,
   `max(0, quantity - sold)`, is a requirement on `period_start`, or today when the period has begun.
   A period that is over is no longer planned.
4. **Pegging.** The remainder appears as `forecast` in the pegging, with the period as its number
   (`2027-01-01/2027-01-31`), next to the confirmed orders.
5. **Net change.** A changed forecast marks its product for the next net-change run (ADR 0108). Orders
   did so already.

**Consequences.**

- Planners can pre-order long-lead-time materials ahead of confirmed sales orders without inflating
  `safety_stock` permanently.
- Confirmed orders automatically eat into the forecast rather than stacking on top of it.
- Only sales use a forecast up. A forecast of a component is on top of what the builds need, so forecast
  what is sold; components follow from the bills of materials.
- Near the end of a period the remainder is still needed at once. Shorter periods follow the sales closer.
- Not built: importing forecasts, computing them from past sales, and a page in the web UI.
