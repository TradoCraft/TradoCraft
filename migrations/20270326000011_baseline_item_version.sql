-- Concurrent-edit protection (ADR 0073) for the site baseline items of an opportunity: two people
-- editing the same item no longer overwrite each other without a warning.

ALTER TABLE crm.opportunity_baseline_items ADD COLUMN version bigint NOT NULL DEFAULT 1;

CREATE TRIGGER opportunity_baseline_items_bump_version BEFORE UPDATE ON crm.opportunity_baseline_items
    FOR EACH ROW EXECUTE FUNCTION core.bump_row_version();
