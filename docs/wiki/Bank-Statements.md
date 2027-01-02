# Bank statements

Import the statements of your bank, and TradoCraft says which invoices were paid. Back to the [[User-Guide]].

This works when your company keeps its ledger in TradoCraft (see [[Bookkeeping]]). You need the permission `accounting.post` to import and book, and `accounting.admin` to add a bank account ([[Users-Roles-and-Modules]]).

## How do I start?

1. Open **Accounting > Bank** and click **Bank accounts**, then **New bank account**.
2. Fill in the **IBAN** and the currency, and choose the **Bank journal**. Every bank account has a journal of its own, and the journal needs a default account: the bank account in your chart of accounts. The journal **Bank** of the accounting setup has one. For a second bank account you need another journal, and the app cannot fill in its default account yet: see [[Bookkeeping]].
3. Download the statement from your bank as **CODA** or **CAMT.053**.
4. Click **Import statement** and choose the file.

Import your statements in order. If one is missing you see "A statement before this one is missing."

If you import a month after the statements of its days, the movements you already have show "Also on the statement of ... Nothing to do." They are not booked twice. If it is a different payment after all, press **Match…**.

Sometimes it is not clear which movement you already have, for example when the month has two payments of the same amount on a day and you had one. Then you see "Perhaps also on the statement of ...". Press **Same payment** if it is the one you have. If it is new, book it with **Confirm** or **Match…**.

## What do I do with a statement?

Every movement shows what it probably is. Nothing is booked or linked before you confirm it.

- **Certain**: the customer used the payment reference of your invoice and paid exactly what was open. The payment of a payment run is certain too when the bank names the run ([[Purchasing-and-Inventory]]). **Confirm … certain** books all of these at once.
- **Check this**: something points to an invoice, such as its number in the text, or a bank account the customer used before. The reason is shown. Look at it, then press **Confirm** or **Match…**.
- **Registered before**: you entered this payment by hand on **Open items**. Only the amount and a date nearby say so, so check that the entry shown is this payment. **Confirm** links the two and books nothing new.
- No proposal: press **Match…**.

## How do I match a movement myself?

1. Press **Match…**.
2. Choose customers or suppliers and select the invoices that were paid. Find a customer or supplier by name to see only theirs.
3. Change the amount for these items if only a part of the movement is for them. If the customer took an early-payment discount, fill it in under **Early-payment discount**. The VAT is not corrected for it.
4. What is left goes to an account that you pick, such as bank costs. If the account needs a cost centre or another dimension, pick that too.
5. Press **Book**.

If you find a customer but select no invoice, the amount stays open for that customer. You can match it later under **Open items**.

## I made a mistake

Press **Undo** on the movement. If it was booked, the entry is reversed, the invoices are open again and you can match the movement anew. If it was linked to a payment you registered yourself, only the link goes: that payment stays, and so do the invoices it paid.

When somebody else changed the movement meanwhile, nothing is done and you are asked to look again. **Delete statement** works while nothing of the statement is booked or linked.
