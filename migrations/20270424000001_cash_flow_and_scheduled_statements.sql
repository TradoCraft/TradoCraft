-- Second part of the financial reports (ADR 0142, phase L6 of the accounting plan).

-- Layouts of a cash flow statement.
ALTER TABLE accounting.report_layouts DROP CONSTRAINT report_layouts_kind_check;
ALTER TABLE accounting.report_layouts ADD CONSTRAINT report_layouts_kind_check
    CHECK (kind IN ('profit_loss', 'balance_sheet', 'cash_flow'));

-- Financial reports in the scheduled mails (ADR 0065), also as an Excel file.
ALTER TABLE reports.schedules
    -- {report, period, layout_id, compare, dimension_id, analytic_account_id, lines_only}
    ADD COLUMN financial jsonb,
    DROP CONSTRAINT schedules_source_check,
    DROP CONSTRAINT schedules_format_check,
    DROP CONSTRAINT schedules_check;
ALTER TABLE reports.schedules
    ADD CONSTRAINT schedules_source_check CHECK (source IN ('custom', 'helpdesk', 'financial')),
    ADD CONSTRAINT schedules_format_check
        CHECK (format IN ('csv', 'pdf') OR (format = 'xlsx' AND source = 'financial')),
    ADD CONSTRAINT schedules_check CHECK (
        (source = 'custom') = (report_id IS NOT NULL)
        AND (source = 'helpdesk') = (helpdesk IS NOT NULL)
        AND (source = 'financial') = (financial IS NOT NULL));
