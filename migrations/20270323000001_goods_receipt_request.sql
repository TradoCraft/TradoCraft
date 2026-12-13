-- The request a goods receipt was booked from. A client that resends a receipt with the same id
-- gets the booked receipt back only when it sends the same content; with other content (edited
-- after a reply went missing) it is told the receipt was already booked as first sent, instead
-- of being shown the earlier receipt as if the edit had been booked. Receipts booked before this
-- column keep NULL and replay as before.
ALTER TABLE purchasing.goods_receipts ADD COLUMN request jsonb;
