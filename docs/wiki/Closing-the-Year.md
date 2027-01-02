# Closing the year

Add fiscal years, close months, and close a year when its figures are final. Back to the [[User-Guide]].

You need the permission `accounting.read` to look and `accounting.admin` to change something. To close or reopen a year you also need `accounting.post` ([[Users-Roles-and-Modules]]).

## Do I close the year here?

Only if TradoCraft is your official ledger. Open **Accounting > Fiscal years** and look at **TradoCraft is our official ledger**. If your accountant works in another package, leave it off: the year is closed there, and you send your entries to it ([[Bookkeeping]]).

## How do I add a year?

Press **New fiscal year** and pick its first day. The year gets twelve months. Do this before the new year starts, because nothing can be booked on a day without a fiscal year. You cannot add a year before one that is closed.

## How do I close a month?

Click the year and press **Close** next to the month. Nothing can be booked in it after that. **Reopen** opens it again.

## How do I close a year?

1. Click the year and press **Close the year**. You can do this from the first day after the year.
2. Look at the profit or loss, and the equity account it goes to.
3. Fix what is under **Fix this first**, and check what is under **Check this before you close**. Ask your accountant whether all entries of the year are in.
4. Press **Close the year**.

TradoCraft books one entry on the last day of the year that moves the result to equity, and closes all months. Your bank, customer, supplier and other balances carry over to the next year by themselves. There is no opening entry.

The profit and loss account still shows the closed year as before.

## Where does the result go?

To the account of the role `retained_earnings` under **Accounting > Posting**. It must be an equity account.

## I closed the year too early

Press **Reopen the year**. The closing entry is reversed. Then reopen the month you need, make your correction and close the year again. If a later year is closed too, reopen that one first.

This is not possible when the last month of the year is locked, also when it was locked before you closed the year. The app has no button to lock one month, but another program that uses the API can do it.

## What does "Lock for good" do?

It locks the year and all its months. Nobody can reopen them, so do this only when your accountant says the year is final.
