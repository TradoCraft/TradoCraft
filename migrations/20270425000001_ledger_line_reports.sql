-- Lines of posted ledger entries in the report builder (ADR 0142): a report on them can be saved.
ALTER TABLE reports.reports
    DROP CONSTRAINT reports_object_check,
    ADD CONSTRAINT reports_object_check
        CHECK (object IN ('customer', 'quotation', 'order', 'product', 'stock', 'ticket', 'ledger_line'));
