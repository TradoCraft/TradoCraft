-- A mark is append-only until a planner consumes it. Two transactions marking the same
-- product never update the same row, so a newer mark is invisible to the planning snapshot
-- and survives its DELETE. Within a transaction, repeated marks are coalesced.
CREATE TABLE mrp.dirty_products (
    company_id uuid NOT NULL REFERENCES core.companies(id) ON DELETE CASCADE,
    product_id uuid NOT NULL,
    marked_at timestamptz NOT NULL DEFAULT clock_timestamp(),
    marked_by_xact xid8 NOT NULL DEFAULT pg_current_xact_id(),
    UNIQUE (company_id, product_id, marked_by_xact)
);

-- Existing runs are historical and cannot establish a baseline for incremental planning.
ALTER TABLE mrp.runs ADD COLUMN mode text CHECK (mode IN ('regenerative', 'net_change'));
CREATE INDEX mrp_runs_latest_plan_idx ON mrp.runs (company_id, created_at DESC, id DESC)
    WHERE mode IS NOT NULL;

CREATE FUNCTION mrp.mark_products(company uuid, products uuid[]) RETURNS void LANGUAGE sql AS $$
    INSERT INTO mrp.dirty_products (company_id, product_id)
    SELECT company, product FROM unnest(products) AS product
    WHERE company IS NOT NULL AND product IS NOT NULL
    ON CONFLICT DO NOTHING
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
                -- Products and BOMs are shared by all companies.
                INSERT INTO mrp.dirty_products (company_id, product_id)
                SELECT c.id, p.id
                FROM core.companies c
                CROSS JOIN (
                    SELECT record_id AS id
                    UNION
                    SELECT l.component_product_id
                    FROM engineering.boms b JOIN engineering.bom_lines l ON l.bom_id = b.id
                    WHERE b.product_id = record_id AND b.status = 'active'
                      AND row_data->>'product_type' IN ('manufactured', 'configurable')
                ) p
                ON CONFLICT DO NOTHING;
                CONTINUE;
            WHEN 'bom' THEN
                IF row_data->>'status' = 'active' THEN
                    INSERT INTO mrp.dirty_products (company_id, product_id)
                    SELECT c.id, p.id
                    FROM core.companies c
                    CROSS JOIN (
                        SELECT product AS id
                        UNION
                        SELECT component_product_id FROM engineering.bom_lines WHERE bom_id = record_id
                    ) p
                    ON CONFLICT DO NOTHING;
                END IF;
                CONTINUE;
            WHEN 'bom_line' THEN
                INSERT INTO mrp.dirty_products (company_id, product_id)
                SELECT c.id, p.id
                FROM engineering.boms b CROSS JOIN core.companies c
                CROSS JOIN LATERAL (VALUES (b.product_id), ((row_data->>'component_product_id')::uuid)) p(id)
                WHERE b.id = (row_data->>'bom_id')::uuid AND b.status = 'active'
                ON CONFLICT DO NOTHING;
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
                affected := ARRAY(
                    SELECT product_id FROM purchasing.purchase_order_lines WHERE purchase_order_id = record_id
                );
            WHEN 'purchase_line' THEN
                SELECT company_id INTO company FROM purchasing.purchase_orders
                WHERE id = (row_data->>'purchase_order_id')::uuid;
                affected := affected || ARRAY(
                    SELECT product_id FROM purchasing.purchase_order_lines
                    WHERE purchase_order_id = (row_data->>'purchase_order_id')::uuid
                );
            WHEN 'production_order' THEN
                affected := affected || ARRAY(
                    SELECT component_product_id FROM production.order_components WHERE production_order_id = record_id
                );
            WHEN 'production_component' THEN
                SELECT company_id INTO company FROM production.production_orders
                WHERE id = (row_data->>'production_order_id')::uuid;
                affected := ARRAY[(row_data->>'component_product_id')::uuid];
            WHEN 'supplier_calendar' THEN
                affected := ARRAY(
                    SELECT product_id FROM purchasing.supplier_products
                    WHERE company_id = company AND supplier_id = COALESCE((row_data->>'supplier_id')::uuid, record_id)
                    AND is_preferred
                );
            WHEN 'routing' THEN
                affected := ARRAY(SELECT product_id FROM engineering.boms WHERE id = (row_data->>'bom_id')::uuid);
            WHEN 'work_calendar' THEN
                affected := ARRAY(
                    SELECT b.product_id FROM production.routing_operations r
                    JOIN engineering.boms b ON b.id = r.bom_id
                    WHERE r.company_id = company AND b.status = 'active'
                      AND (r.work_centre_id = (row_data->>'work_centre_id')::uuid
                           OR r.work_centre_id = record_id AND TG_TABLE_NAME = 'work_centres'
                           OR TG_TABLE_NAME = 'work_centre_closures' AND row_data->>'work_centre_id' IS NULL)
                );
            WHEN 'location' THEN
                -- Balances carry their own company. Honour the actual rows the runner reads.
                INSERT INTO mrp.dirty_products (company_id, product_id)
                SELECT company_id, product_id FROM inventory.stock_balances WHERE location_id = record_id
                ON CONFLICT DO NOTHING;
                CONTINUE;
            WHEN 'warehouse' THEN
                INSERT INTO mrp.dirty_products (company_id, product_id)
                SELECT b.company_id, b.product_id FROM inventory.locations l
                JOIN inventory.stock_balances b ON b.location_id = l.id WHERE l.warehouse_id = record_id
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
    FOR EACH ROW EXECUTE FUNCTION mrp.mark_changed_input('location');
CREATE TRIGGER mrp_dirty BEFORE UPDATE OF active, kind ON inventory.warehouses
    FOR EACH ROW EXECUTE FUNCTION mrp.mark_changed_input('warehouse');

CREATE TRIGGER mrp_dirty BEFORE INSERT OR DELETE OR UPDATE OF id, company_id, number, status, expected_delivery_date
    ON purchasing.purchase_orders FOR EACH ROW EXECUTE FUNCTION mrp.mark_changed_input('purchase_order');
CREATE TRIGGER mrp_dirty BEFORE INSERT OR DELETE OR UPDATE OF purchase_order_id, product_id, quantity, quantity_received
    ON purchasing.purchase_order_lines FOR EACH ROW EXECUTE FUNCTION mrp.mark_changed_input('purchase_line');
CREATE TRIGGER mrp_dirty BEFORE INSERT OR DELETE OR UPDATE OF
    id, company_id, product_id, supplier_id, is_preferred, moq, lead_time_days, created_at
    ON purchasing.supplier_products FOR EACH ROW EXECUTE FUNCTION mrp.mark_changed_input('direct');
CREATE TRIGGER mrp_dirty BEFORE UPDATE OF order_weekdays
    ON purchasing.suppliers FOR EACH ROW EXECUTE FUNCTION mrp.mark_changed_input('supplier_calendar');
CREATE TRIGGER mrp_dirty BEFORE INSERT OR DELETE OR UPDATE OF company_id, supplier_id, starts_on, ends_on
    ON purchasing.supplier_closures FOR EACH ROW EXECUTE FUNCTION mrp.mark_changed_input('supplier_calendar');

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
    FOR EACH ROW EXECUTE FUNCTION mrp.mark_changed_input('work_calendar');
CREATE TRIGGER mrp_dirty BEFORE INSERT OR DELETE OR UPDATE OF company_id, work_centre_id, weekday, start_time, end_time
    ON production.work_centre_hours FOR EACH ROW EXECUTE FUNCTION mrp.mark_changed_input('work_calendar');
CREATE TRIGGER mrp_dirty BEFORE INSERT OR DELETE OR UPDATE OF company_id, work_centre_id, from_date, to_date
    ON production.work_centre_closures FOR EACH ROW EXECUTE FUNCTION mrp.mark_changed_input('work_calendar');
