-- Blocking or releasing a lot changes the stock planning counts on (ADR 0160).
CREATE TRIGGER mrp_dirty BEFORE UPDATE OF status ON inventory.lots
    FOR EACH ROW WHEN (OLD.status IS DISTINCT FROM NEW.status)
    EXECUTE FUNCTION mrp.mark_changed_input('direct');
