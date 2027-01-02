# Aged balances and statements

See what customers owe and what you owe suppliers on any day, send a customer an overview, and revalue open invoices in a foreign currency. Back to the [[User-Guide]].

This works when your company keeps its ledger in TradoCraft (see [[Bookkeeping]]). You need the permission `accounting.read` ([[Users-Roles-and-Modules]]).

## Who is late with paying?

1. Open **Accounting > Aged balances** and choose **Customers** or **Suppliers**.
2. Pick the day. You see what was open at the end of that day, also when it was paid since.

Every row is a customer or supplier. **Not due** is what they still have time for; the other columns are what is overdue, by the number of days. A negative amount is a payment or credit that had not settled an invoice completely on that day. If it is still under **Open items** now, match it there. If it is not, it was matched later and there is nothing to do.

Amounts are in the currency of your company. Below the table you see that the total is the balance of the account on that day. If a message says that the items and the balance differ, tell your administrator.

**Without customer or supplier** holds what was booked on the account without a name, such as an opening balance.

## How do I send a customer a statement?

1. Click the customer. You see the open items.
2. Press **Statement as PDF** to look at it.
3. Press **Mail the statement**. The address of the customer is filled in; change it if needed, then press **Send**. This needs the permission `accounting.write`.

The statement is in the language of the customer and in the currency of the invoices. It is about the day you picked.

## How do I revalue invoices in a foreign currency?

An invoice in dollars is booked at the rate of its own day. At the end of a month or year your accountant may want it at the rate of that day. This needs the permission `accounting.post`.

1. Make sure the rate of that day is entered. The latest rate on or before the day is used, and its date is shown.
2. In **Aged balances**, press **Revalue foreign currency**. The last day of the previous month is filled in.
3. Check the amounts and press **Book**.

The difference is booked on that day and taken back the day after, so both days must be in an open period. The invoices themselves do not change. Money on bank accounts in a foreign currency is not included.

Did you book something on or before that day afterwards, or was the rate wrong? Press **Undo** next to the revaluation and book it again.

The gains and losses go to the accounts under **Accounting > Posting** for exchange gains and losses on foreign items that are still open. At first these are the same accounts as for other exchange differences. Ask your accountant whether they need accounts of their own.
