-- Automatic posting (ADR 0129): what each goods receipt line brought into stock, and what each
-- supplier invoice line cleared from goods received not invoiced.
--
-- A receipt credits goods received not invoiced with the value of its stock moves. Two lines of
-- one order can bring in the same product at different prices, so the value is kept per receipt
-- line instead of being shared out per product. The approval of a supplier invoice clears it for
-- the units it bills; the line keeps what its posted approval cleared, so the next approval of
-- the order line clears what is left, whatever the order of approvals and disputes.

ALTER TABLE purchasing.goods_receipt_lines
    -- In the company currency; the sum of the line's stock move values.
    ADD COLUMN value numeric(28, 8);

-- Receipts booked before: their stock move value of the product, shared over the receipt's lines
-- of that product by quantity.
WITH moved AS (
    SELECT m.reference_id AS receipt_id, m.product_id,
           SUM(m.value) AS value, SUM(m.quantity) AS quantity
      FROM inventory.stock_moves m
     WHERE m.reference_type = 'goods_receipt' AND m.value IS NOT NULL
     GROUP BY m.reference_id, m.product_id
)
UPDATE purchasing.goods_receipt_lines grl
   SET value = round(grl.quantity_received * mv.value / mv.quantity, 8)
  FROM moved mv
 WHERE mv.receipt_id = grl.goods_receipt_id AND mv.product_id = grl.product_id
   AND mv.quantity > 0;

ALTER TABLE finance.supplier_invoice_lines
    -- The units and value (company currency) that the line's posted approval cleared from goods
    -- received not invoiced; 0 while it is not approved or nothing was posted.
    ADD COLUMN grni_quantity numeric(15, 4) NOT NULL DEFAULT 0,
    ADD COLUMN grni_value numeric(28, 8) NOT NULL DEFAULT 0;
