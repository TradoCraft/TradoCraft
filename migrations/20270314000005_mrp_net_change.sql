-- A mark is append-only until a planner consumes it. Two transactions marking the same
-- product never update the same row, so a newer mark is invisible to the planning snapshot
-- and survives its DELETE. Within a transaction, repeated marks are coalesced.
CREATE TABLE mrp.dirty_products (
    company_id uuid NOT NULL REFERENCES core.companies(id) ON DELETE CASCADE,
    -- NULL means any product could be affected.
    product_id uuid,
    marked_at timestamptz NOT NULL DEFAULT clock_timestamp(),
    marked_by_xact xid8 NOT NULL DEFAULT pg_current_xact_id(),
    server_started_at timestamptz NOT NULL DEFAULT pg_postmaster_start_time(),
    UNIQUE NULLS NOT DISTINCT (company_id, product_id, marked_by_xact, server_started_at)
);

-- A shared input can change while a company is being provisioned, so record the
-- change without enumerating companies. Each company compares these markers with
-- its own last planning snapshot. Updating the same marker serializes its writers:
-- a snapshot that sees the latest mark must also see all its predecessors.
CREATE TABLE mrp.shared_dirty_products (
    product_id uuid PRIMARY KEY,
    marked_by_xact xid8 NOT NULL DEFAULT pg_current_xact_id(),
    server_started_at timestamptz NOT NULL DEFAULT pg_postmaster_start_time()
);
CREATE INDEX mrp_shared_dirty_products_xact_idx
    ON mrp.shared_dirty_products (server_started_at, marked_by_xact);

-- Existing runs are historical and cannot establish a baseline for incremental planning.
ALTER TABLE mrp.runs
    ADD COLUMN mode text CHECK (mode IN ('regenerative', 'net_change')),
    ADD COLUMN input_snapshot pg_snapshot,
    ADD COLUMN input_server_started_at timestamptz;
CREATE INDEX mrp_runs_latest_plan_idx ON mrp.runs (company_id, created_at DESC, id DESC)
    WHERE mode IS NOT NULL;

CREATE FUNCTION mrp.mark_products(company uuid, products uuid[]) RETURNS void LANGUAGE sql AS $$
    INSERT INTO mrp.dirty_products (company_id, product_id)
    SELECT company, product FROM unnest(products) AS product
    WHERE company IS NOT NULL AND product IS NOT NULL
    ON CONFLICT DO NOTHING
$$;

CREATE FUNCTION mrp.mark_shared_products(products uuid[]) RETURNS void LANGUAGE sql AS $$
    INSERT INTO mrp.shared_dirty_products AS dirty (product_id)
    SELECT DISTINCT product FROM unnest(products) AS product
    ORDER BY product
    ON CONFLICT (product_id) DO UPDATE
        SET marked_by_xact = EXCLUDED.marked_by_xact, server_started_at = EXCLUDED.server_started_at
    WHERE (dirty.marked_by_xact, dirty.server_started_at)
          <> (EXCLUDED.marked_by_xact, EXCLUDED.server_started_at)
$$;

-- Evaluate both row images. Before-row triggers can still see the children of a
-- deleted parent and the peers of a PO line whose removal would break a dependency.
CREATE FUNCTION mrp.mark_changed_input() RETURNS trigger LANGUAGE plpgsql AS $$
DECLARE
    images jsonb[] := ARRAY[]::jsonb[];
    row_data jsonb;
    company uuid;
    record_id uuid;
    product uuid;
    affected uuid[];
BEGIN
    IF TG_OP <> 'INSERT' THEN
        images := array_append(images, to_jsonb(OLD));
    END IF;
    IF TG_OP <> 'DELETE' THEN
        images := array_append(images, to_jsonb(NEW));
    END IF;

    FOREACH row_data IN ARRAY images LOOP
        company := (row_data->>'company_id')::uuid;
        record_id := (row_data->>'id')::uuid;
        product := (row_data->>'product_id')::uuid;
        affected := ARRAY[product];

        CASE TG_ARGV[0]
            WHEN 'product' THEN
                affected := ARRAY[record_id] || ARRAY(
                    SELECT l.component_product_id
                    FROM engineering.boms b JOIN engineering.bom_lines l ON l.bom_id = b.id
                    WHERE b.product_id = record_id AND b.status = 'active'
                      AND row_data->>'product_type' IN ('manufactured', 'configurable')
                );
                PERFORM mrp.mark_shared_products(affected);
                CONTINUE;
            WHEN 'bom' THEN
                IF row_data->>'status' = 'active' THEN
                    affected := ARRAY[product] || ARRAY(
                        SELECT component_product_id FROM engineering.bom_lines WHERE bom_id = record_id
                    );
                    PERFORM mrp.mark_shared_products(affected);
                END IF;
                CONTINUE;
            WHEN 'bom_line' THEN
                affected := ARRAY(
                    SELECT p.id FROM engineering.boms b
                    CROSS JOIN LATERAL (VALUES (b.product_id), ((row_data->>'component_product_id')::uuid)) p(id)
                    WHERE b.id = (row_data->>'bom_id')::uuid AND b.status = 'active'
                );
                PERFORM mrp.mark_shared_products(affected);
                CONTINUE;
            WHEN 'sales_order' THEN
                affected := ARRAY(SELECT product_id FROM sales.order_lines WHERE order_id = record_id);
            WHEN 'sales_line' THEN
                SELECT company_id INTO company FROM sales.orders WHERE id = (row_data->>'order_id')::uuid;
            WHEN 'delivery_note' THEN
                affected := ARRAY(
                    SELECT l.product_id FROM delivery.delivery_note_lines d
                    JOIN sales.order_lines l ON l.id = d.order_line_id
                    WHERE d.delivery_note_id = record_id
                );
            WHEN 'delivery_line' THEN
                SELECT company_id INTO company FROM delivery.delivery_notes
                WHERE id = (row_data->>'delivery_note_id')::uuid;
                affected := ARRAY(
                    SELECT product_id FROM sales.order_lines WHERE id = (row_data->>'order_line_id')::uuid
                );
            WHEN 'purchase_order' THEN
                IF row_data->>'status' NOT IN ('approved', 'sent', 'partially_received') THEN
                    CONTINUE;
                END IF;
                affected := ARRAY(
                    SELECT product_id FROM purchasing.purchase_order_lines
                    WHERE purchase_order_id = record_id AND quantity > quantity_received
                );
            WHEN 'purchase_line' THEN
                -- Draft lines are not planning inputs. Approval marks the whole PO.
                SELECT company_id INTO company FROM purchasing.purchase_orders
                WHERE id = (row_data->>'purchase_order_id')::uuid
                  AND status IN ('approved', 'sent', 'partially_received');
                IF company IS NULL THEN
                    CONTINUE;
                END IF;
                affected := affected || ARRAY(
                    SELECT product_id FROM purchasing.purchase_order_lines
                    WHERE purchase_order_id = (row_data->>'purchase_order_id')::uuid
                      AND quantity > quantity_received
                );
            WHEN 'production_order' THEN
                affected := affected || ARRAY(
                    SELECT component_product_id FROM production.order_components WHERE production_order_id = record_id
                );
            WHEN 'production_component' THEN
                SELECT company_id INTO company FROM production.production_orders
                WHERE id = (row_data->>'production_order_id')::uuid;
                affected := ARRAY[(row_data->>'component_product_id')::uuid];
            WHEN 'routing' THEN
                affected := ARRAY(SELECT product_id FROM engineering.boms WHERE id = (row_data->>'bom_id')::uuid);
            WHEN 'company' THEN
                -- Dependents can be added by a concurrent transaction, and a plan
                -- could consume that transaction's own marks before this edit commits.
                -- Rebuild instead of enumerating dependents in the writer's snapshot.
                INSERT INTO mrp.dirty_products (company_id) VALUES (company)
                ON CONFLICT DO NOTHING;
                CONTINUE;
            ELSE
                -- Input row already carries both company_id and product_id.
                NULL;
        END CASE;

        PERFORM mrp.mark_products(company, affected);
    END LOOP;
    IF TG_OP = 'DELETE' THEN
        RETURN OLD;
    END IF;
    RETURN NEW;
END
$$;

CREATE TRIGGER mrp_dirty BEFORE INSERT OR DELETE OR UPDATE OF
    id, code, active, product_type, lead_time_days, reorder_min, reorder_max, safety_stock, order_multiple
    ON products.products FOR EACH ROW EXECUTE FUNCTION mrp.mark_changed_input('product');
CREATE TRIGGER mrp_dirty BEFORE INSERT OR DELETE OR UPDATE OF id, product_id, status
    ON engineering.boms FOR EACH ROW EXECUTE FUNCTION mrp.mark_changed_input('bom');
CREATE TRIGGER mrp_dirty BEFORE INSERT OR DELETE OR UPDATE OF bom_id, component_product_id, position, quantity, scrap_percent
    ON engineering.bom_lines FOR EACH ROW EXECUTE FUNCTION mrp.mark_changed_input('bom_line');

CREATE TRIGGER mrp_dirty BEFORE INSERT OR DELETE OR UPDATE OF
    id, company_id, number, status, confirmed_revision, current_revision, promised_date, order_date
    ON sales.orders FOR EACH ROW EXECUTE FUNCTION mrp.mark_changed_input('sales_order');
CREATE TRIGGER mrp_dirty BEFORE INSERT OR DELETE OR UPDATE OF order_id, revision, product_id, quantity, delivery_date
    ON sales.order_lines FOR EACH ROW EXECUTE FUNCTION mrp.mark_changed_input('sales_line');
CREATE TRIGGER mrp_dirty BEFORE INSERT OR DELETE OR UPDATE OF id, company_id, status
    ON delivery.delivery_notes FOR EACH ROW EXECUTE FUNCTION mrp.mark_changed_input('delivery_note');
CREATE TRIGGER mrp_dirty BEFORE INSERT OR DELETE OR UPDATE OF delivery_note_id, order_line_id, quantity
    ON delivery.delivery_note_lines FOR EACH ROW EXECUTE FUNCTION mrp.mark_changed_input('delivery_line');

CREATE TRIGGER mrp_dirty BEFORE INSERT OR DELETE OR UPDATE OF company_id, product_id, location_id, quantity
    ON inventory.stock_balances FOR EACH ROW EXECUTE FUNCTION mrp.mark_changed_input('direct');
CREATE TRIGGER mrp_dirty BEFORE UPDATE OF warehouse_id, active, kind ON inventory.locations
    FOR EACH ROW WHEN ((OLD.warehouse_id, OLD.active, OLD.kind) IS DISTINCT FROM
                       (NEW.warehouse_id, NEW.active, NEW.kind))
    EXECUTE FUNCTION mrp.mark_changed_input('company');
CREATE TRIGGER mrp_dirty BEFORE UPDATE OF active, kind ON inventory.warehouses
    FOR EACH ROW WHEN ((OLD.active, OLD.kind) IS DISTINCT FROM (NEW.active, NEW.kind))
    EXECUTE FUNCTION mrp.mark_changed_input('company');

CREATE TRIGGER mrp_dirty BEFORE INSERT OR DELETE OR UPDATE OF id, company_id, number, status, expected_delivery_date
    ON purchasing.purchase_orders FOR EACH ROW EXECUTE FUNCTION mrp.mark_changed_input('purchase_order');
CREATE TRIGGER mrp_dirty BEFORE INSERT OR DELETE OR UPDATE OF purchase_order_id, product_id, quantity, quantity_received
    ON purchasing.purchase_order_lines FOR EACH ROW EXECUTE FUNCTION mrp.mark_changed_input('purchase_line');
CREATE TRIGGER mrp_dirty BEFORE INSERT OR DELETE OR UPDATE OF
    id, company_id, product_id, supplier_id, is_preferred, moq, lead_time_days, created_at
    ON purchasing.supplier_products FOR EACH ROW EXECUTE FUNCTION mrp.mark_changed_input('direct');
CREATE TRIGGER mrp_dirty BEFORE UPDATE OF order_weekdays
    ON purchasing.suppliers FOR EACH ROW WHEN (OLD.order_weekdays IS DISTINCT FROM NEW.order_weekdays)
    EXECUTE FUNCTION mrp.mark_changed_input('company');
CREATE TRIGGER mrp_dirty BEFORE INSERT OR DELETE OR UPDATE OF company_id, supplier_id, starts_on, ends_on
    ON purchasing.supplier_closures FOR EACH ROW EXECUTE FUNCTION mrp.mark_changed_input('company');

CREATE TRIGGER mrp_dirty BEFORE INSERT OR DELETE OR UPDATE OF
    id, company_id, product_id, number, status, quantity, planned_ready_date, planned_start_date
    ON production.production_orders FOR EACH ROW EXECUTE FUNCTION mrp.mark_changed_input('production_order');
CREATE TRIGGER mrp_dirty BEFORE INSERT OR DELETE OR UPDATE OF
    production_order_id, component_product_id, required_quantity, consumed_quantity
    ON production.order_components FOR EACH ROW EXECUTE FUNCTION mrp.mark_changed_input('production_component');
CREATE TRIGGER mrp_dirty BEFORE INSERT OR DELETE OR UPDATE OF
    company_id, bom_id, work_centre_id, position, setup_minutes, run_minutes_per_unit
    ON production.routing_operations FOR EACH ROW EXECUTE FUNCTION mrp.mark_changed_input('routing');
CREATE TRIGGER mrp_dirty BEFORE UPDATE OF capacity ON production.work_centres
    FOR EACH ROW WHEN (OLD.capacity IS DISTINCT FROM NEW.capacity)
    EXECUTE FUNCTION mrp.mark_changed_input('company');
CREATE TRIGGER mrp_dirty BEFORE INSERT OR DELETE OR UPDATE OF company_id, work_centre_id, weekday, start_time, end_time
    ON production.work_centre_hours FOR EACH ROW EXECUTE FUNCTION mrp.mark_changed_input('company');
CREATE TRIGGER mrp_dirty BEFORE INSERT OR DELETE OR UPDATE OF company_id, work_centre_id, from_date, to_date
    ON production.work_centre_closures FOR EACH ROW EXECUTE FUNCTION mrp.mark_changed_input('company');
