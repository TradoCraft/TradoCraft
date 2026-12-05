-- Reschedule proposals for open purchase and production orders (ADR 0106).

ALTER TABLE mrp.proposals
    DROP CONSTRAINT IF EXISTS proposals_kind_check,
    DROP CONSTRAINT IF EXISTS proposals_check1;

DO $$
DECLARE
    c RECORD;
BEGIN
    FOR c IN
        SELECT conname
        FROM pg_constraint
        WHERE conrelid = 'mrp.proposals'::regclass
          AND contype = 'c'
          AND (
              (pg_get_constraintdef(oid) LIKE '%kind%' AND pg_get_constraintdef(oid) LIKE '%purchase%')
              OR pg_get_constraintdef(oid) LIKE '%supplier_id IS NULL%'
          )
    LOOP
        EXECUTE format('ALTER TABLE mrp.proposals DROP CONSTRAINT %I', c.conname);
    END LOOP;
END $$;

ALTER TABLE mrp.proposals
    ADD COLUMN target_kind         TEXT CHECK (target_kind IN ('purchase_order', 'production_order')),
    ADD COLUMN target_order_id     UUID,
    ADD COLUMN target_order_number TEXT,
    ADD COLUMN target_order_status TEXT,
    ADD COLUMN current_due_date    DATE,
    ADD CONSTRAINT mrp_proposals_kind_check
        CHECK (kind IN ('purchase', 'production', 'reschedule_in', 'reschedule_out')),
    ADD CONSTRAINT mrp_proposals_supplier_kind_check
        CHECK (kind IN ('purchase', 'reschedule_in', 'reschedule_out') OR supplier_id IS NULL),
    ADD CONSTRAINT mrp_proposals_reschedule_target_check
        CHECK (
            (kind IN ('reschedule_in', 'reschedule_out')
                AND target_kind IS NOT NULL
                AND target_order_id IS NOT NULL
                AND target_order_status IS NOT NULL)
            OR (kind IN ('purchase', 'production') AND target_order_id IS NULL)
        );
