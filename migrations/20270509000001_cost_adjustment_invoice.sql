-- The supplier invoice behind a cost adjustment (ADR 0019, ADR 0123). The adjustment refers to the
-- invoice line, or to the landed cost line, that it was booked for; editing a reopened invoice
-- replaces its lines, after which the invoice could no longer be found.
-- No foreign key: an adjustment is never changed, also not when a draft invoice is deleted.
ALTER TABLE inventory.cost_adjustments ADD COLUMN invoice_id uuid;

ALTER TABLE inventory.cost_adjustments DISABLE TRIGGER cost_adjustments_immutable;

UPDATE inventory.cost_adjustments a
   SET invoice_id = l.invoice_id
  FROM finance.supplier_invoice_lines l
  JOIN finance.supplier_invoices i ON i.id = l.invoice_id
 WHERE a.reference_type = 'supplier_invoice_line' AND l.id = a.reference_id
   AND i.company_id = a.company_id;

UPDATE inventory.cost_adjustments a
   SET invoice_id = c.invoice_id
  FROM finance.landed_cost_lines l
  JOIN finance.landed_costs c ON c.company_id = l.company_id AND c.id = l.landed_cost_id
 WHERE a.reference_type = 'landed_cost_line' AND l.id = a.reference_id
   AND l.company_id = a.company_id;

-- Lines that were replaced already: the audit log has the approval or the dispute that booked the
-- adjustment, written in the same transaction and so with the same time. Only where that is one
-- invoice.
UPDATE inventory.cost_adjustments a
   SET invoice_id = e.invoice_id
  FROM (SELECT company_id, occurred_at, (array_agg(entity_id))[1] AS invoice_id
          FROM audit.events
         WHERE entity = 'supplier_invoice' AND action IN ('approved', 'disputed')
         GROUP BY company_id, occurred_at
        HAVING count(DISTINCT entity_id) = 1) e
 WHERE a.invoice_id IS NULL AND a.reference_type = 'supplier_invoice_line'
   AND e.company_id = a.company_id AND e.occurred_at = a.created_at;

ALTER TABLE inventory.cost_adjustments ENABLE TRIGGER cost_adjustments_immutable;
