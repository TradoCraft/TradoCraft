# Financial reports

See your profit and loss account, balance sheet and cash flow, check the VAT, and download the general ledger and journals. Back to the [[User-Guide]].

This works when your company keeps its ledger in TradoCraft (see [[Bookkeeping]]). You need the permission `accounting.read` ([[Users-Roles-and-Modules]]).

## How do I see my result?

1. Open **Accounting > Financial reports**. **Profit and loss** is chosen.
2. Pick the fiscal year. To see a part of it, pick **From period** and **To period**.
3. Under **Compare with** you can put last year or the periods before next to it, or give every period a column.

Click an amount of an account to see its entries on the days of that column. Turn off **Show the accounts** to see only the lines.

If your company uses cost centres, projects or other analytic values, **Analytic** gives every value a column, or shows one value only. **Without value** is what was booked without one. The entries you see behind an account are all of its entries on those days, not only those with that value.

The last line, **Result in the ledger**, is worked out from all income and expense accounts. If it differs from the result above it, the layout is not complete.

## How do I read the balance sheet?

It shows what your company owns and owes at the end of the last period you picked. Two lines are worked out from the income and expense accounts:

- **Result of this year** is the profit or loss so far.
- **Results of earlier years, not closed yet** is what has not been moved to an equity account. That happens when you close the year: see [[Closing-the-Year]].

## How do I see the balance of every account?

Choose **Trial balance** and the periods. It shows per account the opening balance, the debit and credit of those periods, and the closing balance.

## Did we stay within the budget?

Choose **Budget against actual**, or **Budget with orders** to count your purchase orders too. **Budget with orders** is only on the screen. See [[Budgets]].

## Where did the money go?

Choose **Cash flow** and the periods. The statement starts with your result and works towards the change in your bank and cash accounts:

- **Operating activities**: customers who have not paid yet and stock you bought take money. Suppliers you have not paid yet leave you money.
- **Investing activities**: what you bought and sold in fixed assets. The profit on something you sold is taken off the operating activities, because the whole price is here. If your company has its own layout without the two lines for sold assets, that profit stays in the operating activities, and only the book value of what you sold is here.
- **Financing activities**: loans, and capital paid in or out.

The last lines show the cash at the start and at the end. Balances you brought in from another program count as cash at the start.

## An account is under "Not in the layout"

Your company has its own layout, and no line of it takes this account. The totals miss the amount. Ask your administrator to add the account to the layout.

## How do I fill in the Belgian VAT return?

This report is there for companies in Belgium.

1. Choose **VAT return (Belgium)**. Set **From** and **To** to the month or quarter of the return.
2. Correct what is listed at the top, such as draft entries.
3. Click a grid to see its entries, and an entry to open it.
4. Press **File for Intervat** and upload the file at Intervat, or copy the amounts there. TradoCraft does not send the return.

The amounts come from posted invoices and credit notes. Purchases go to grid 81, 82 or 83 by the **Kind of purchase** on the line of the supplier invoice.

An entry made by hand counts only when a line has the grid as tax tag. That is meant for the VAT you paid to customs (59) and for corrections (61 and 62). The app has no field for the tag yet: another program can fill it in through the API. Otherwise, fill in the return at Intervat by hand, with these amounts added.

A grid cannot be negative on the return. If it is, for example because of a large credit note, carry the amount over to the next return.

Have your accountant check the first return.

## How do I make the yearly client listing?

1. Choose **Client listing (Belgium)** and the **Calendar year**.
2. Correct what is listed at the top. A business without a VAT number is not on the listing: fill in the number at the customer.
3. Press **File for Intervat** and upload the file at Intervat. It is due by 31 March. You can make the file once the year is over.

A customer is on it with a Belgian VAT number and more than 250 euro of turnover without VAT in that year, after credit notes. When the credit notes are larger, it is on it below -250 euro. Customers with the same VAT number are one line.

Take out customers to whom you made only sales that are exempt under article 44 of the VAT code. TradoCraft does not know which these are.

## How do I make the intra-EU listing?

1. Choose **Intra-EU listing (Belgium)** and the same month or quarter as your VAT return.
2. Correct what is listed at the top. A customer without a VAT number of another EU country is left out.
3. Press **File for Intervat** and upload the file at Intervat.

The code is **L** for goods and **S** for services. **Corrects** shows the earlier month or quarter when a credit note is for an invoice of that time. Triangular trade (code T) is not told apart: change the code yourself.

The total is grid 44 plus 46 minus 48 of the VAT return. If it is not, look at the list at the top.

## How do I use the file for Intervat?

1. Check the report and the list at the top.
2. Press **File for Intervat**. At the VAT return you can ask to pay out VAT that comes back, and say that there are no customers for the yearly client listing.
3. Press **Make the file**, and upload it at Intervat. Intervat checks it and shows the figures. Sign there.

To correct what you filed before, fill in the reference on the receipt of Intervat. The new file then replaces that filing.

No file is made when Intervat would refuse it, for example with a grid below zero or a wrong VAT number. The message says what to correct.

The files have not been checked against the official format of Intervat yet, so Intervat may refuse one. In that case, copy the amounts there by hand.

Intervat can ask to explain figures it finds unlikely. Fill in the December prepayment (grid 91) at Intervat too.

The first time, compare the figures that Intervat shows with the report before you sign.

## How do I check the VAT?

1. Choose **VAT by grid** and the periods of your return.
2. Compare each grid with the return. The balance is debit minus credit, so VAT on sales is negative.
3. Click a grid to see its lines, and a line to open the entry.

**On VAT accounts without a grid** lists the rest. The payment of the VAT belongs there. An invoice does not: its VAT mapping has no grid. Fill it in under **Accounting > Posting**. It counts for invoices posted after that. A purchase without VAT on the invoice (reverse charge) has two accounts and two lists of grids there: for the VAT due and for the deductible VAT.

For a Belgian return, use **VAT return (Belgium)** instead.

## How do I give my accountant the books?

Choose a report and press **PDF**, **Excel** or **CSV**. The **General ledger** (every account with its entries) and **Journals** (every entry per journal) exist only as files, and so does the **Depreciation table** (see [[Fixed-Assets]]). In an Excel or CSV file of one analytic value, the headings of the amounts name that value. Very long reports do not fit in a PDF: use Excel, or fewer periods.

## Can the reports be mailed every month?

Yes. Someone with the permission `reports.schedule`, who can also read the books, adds it under **Reports > Scheduled mails**. See [[Reports-and-Scheduled-Mail]].

## Can we have our own layout?

Yes. Someone with the permission `accounting.admin` can add one through the API, at `/api/v1/accounting/report-layouts`. The app cannot edit layouts yet. As a start, read the list: it begins with the three generic layouts. A layout marked as default is used for everybody; others can be chosen under **Layout**.
