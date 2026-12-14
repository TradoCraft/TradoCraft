-- Planning skips a preferred supplier that is no longer active, so activating or retiring a
-- supplier changes the plan: mark it for a net-change run, as a change of its order days does.
DROP TRIGGER mrp_dirty ON purchasing.suppliers;
CREATE TRIGGER mrp_dirty BEFORE UPDATE OF order_weekdays, active
    ON purchasing.suppliers FOR EACH ROW
    WHEN ((OLD.order_weekdays, OLD.active) IS DISTINCT FROM (NEW.order_weekdays, NEW.active))
    EXECUTE FUNCTION mrp.mark_changed_input('company');
