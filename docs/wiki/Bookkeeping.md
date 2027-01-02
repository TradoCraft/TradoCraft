# Bookkeeping

Start your books in TradoCraft, let invoices and goods movements book themselves, make an entry by hand, match payments with invoices, and send the entries to your accounting package. Back to the [[User-Guide]].

Everything here is under **Back office > Accounting** in the main app. The lighter web page has no accounting screens. You need `accounting.read` to look, `accounting.write` to make drafts, `accounting.post` to post, match and export, and `accounting.admin` for accounts, journals and settings ([[Users-Roles-and-Modules]]). The role Accountant has all four.

Ask your accountant to look at the setup before you start.

## How do I start?

1. Open **Accounting > Posting** and press **Set up accounting**. You get a general chart of accounts, the journals, an account for every kind of booking, the VAT rates of your country and a fiscal year for this calendar year. What is there already stays as it is.
2. Look through the accounts under **Chart of accounts**. If your accountant uses other codes, change them now: a code cannot change once something is posted on the account.
3. Look at the accounts and VAT rates under **Posting**.
4. Turn on **Automatic posting**.

The chart is a general one, in English. There is no ready-made chart for your country yet.

## Is TradoCraft our official ledger?

You choose. By default your accounting package stays the official ledger, and you send the entries to it (see "How do I send the entries to my accounting package?" below). If TradoCraft is the official ledger, turn that on under **Accounting > Fiscal years**: see [[Closing-the-Year]].

## What is booked by itself?

With **Automatic posting** on, and the Accounting module switched on for the company:

| When you... | This is booked |
|---|---|
| Post a customer invoice or credit note | What the customer owes, the revenue and the VAT |
| Receive goods on a purchase order | The value in stock, and that the invoice is still to come |
| Approve a supplier invoice or credit note | What you owe, the VAT, and the cost or the price difference |
| Ship, produce, scrap or count goods, or use parts for a repair | The change in the value of the stock |

Moving goods between your own locations books nothing.

If an account or a VAT rate is missing, or the date is in a closed month or outside your fiscal years, the document is refused. The message says what to correct.

## What about documents from before I turned it on?

1. Check the accounts under **Posting** first. They are used for all these documents.
2. At **Post earlier documents**, press **Post them**. You see what would be posted. Nothing is booked yet.
3. Press **Post them** again to do it.

Every document is booked on its own date, so those months must be open and have a fiscal year. If one document cannot be booked, nothing is, and the message names that document. You may also see a list of documents to book by hand.

Invoices you registered as historical are not booked.

## Which account does a booking go to?

**Account mappings** under **Posting** shows one account for each kind of booking, such as revenue from goods. Click it to change the account. This counts for what is booked after that.

To use another account for one product or product family, press **Add override**. The product goes before the product family, and the family before the company. Not every kind of booking can have one: what customers owe, for example, is one account for the whole company.

**Tax mappings** does the same for VAT: for sales and purchases, per VAT regime and rate. The tags are the boxes ("grids") of your VAT return, for the report **VAT by grid**. The Belgian VAT return does not need them for invoices. See [[Financial-Reports]].

## How do I add an account or a journal?

- **Accounting > Chart of accounts > New account**. Give it a code, a name and a **Kind**. Turn on **Reconcilable** when you want to match what is on it, such as invoices with payments.
- **Accounting > Journals > New journal**. Give it a code in capitals, a name and a **Kind**. The code cannot change later.

Accounts and journals are not deleted. Switch off **Active** when you no longer use one.

You cannot fill in the default account of a journal in the app yet. A bank or cash journal needs one before you can use it for payments or a bank account. The journals **Bank** and **Cash** of the setup have one. For another bank account, ask your administrator to add the journal through the API (`/api/v1/accounting/journals`).

## How do I see what is on an account?

Open **Accounting > Chart of accounts**, click the account and press **Ledger**. You see every entry with the balance after it. Use **From** and **To** for a part of it. Click a line to open its entry, or use the button at the end of the line to open the invoice or other document behind it.

## How do I make an entry by hand?

1. Open **Accounting > Entries** and press **New entry**.
2. Pick the journal and the date. Fill in a reference and a memo if you like.
3. Give each line an account and a debit or credit amount. A new line starts with the amount that is still missing.
4. When it says **Balanced**, press **Post**. Press **Save draft** to finish it later.

The entry gets its number when you post it. After that it cannot change or be deleted.

On a line you can fill in the account, a label and the amount. A customer or supplier, a cost centre, a due date, a foreign currency or a VAT tag cannot be filled in here yet. What you book by hand on the account of your customers or suppliers therefore has no name, and is not in the lists under **Open items**. Use **Register payment** for payments.

To bring in balances from another program, make an entry in the journal **Opening**. The cash flow statement then counts them as the start. Leave out the stock if you imported your opening stock: with automatic posting, its value is booked by itself.

## I made a mistake in an entry

Open the entry and press **Reverse**. TradoCraft posts the opposite on the same date, so that month must be open. Then make the right entry.

Some entries cannot be reversed here:

- An entry that is matched with a payment. Undo the match first.
- The entry of a fixed asset, a closed year or a payment run. Undo it on the asset, the year or the run.

For an invoice, do not reverse the entry. Make a credit note, or dispute the supplier invoice. That books the correction too.

## How do I register a payment?

Importing bank statements is easier: see [[Bank-Statements]]. To pay many supplier invoices at once, see payment runs in [[Purchasing-and-Inventory]]. By hand:

1. Open **Accounting > Open items** and choose **Customers** or **Suppliers**. What you owe a supplier has a minus sign.
2. Select the invoices that were paid. They must be of one customer or supplier.
3. Press **Register payment**. Pick the bank or cash journal and the date.
4. Change the amount if only a part was paid. If an early-payment discount was taken, fill it in.
5. Press **Save**.

The invoice then shows that it is paid, or partly paid, and the amount that is still due. The VAT is not corrected for an early-payment discount.

## How do I match a payment that is already booked?

Select the payment and the invoices under **Open items** and press **Reconcile**. The oldest invoice is settled first. If the amounts differ, the rest stays open. For a foreign currency, the exchange difference is booked by itself.

Was it wrong? Press **Undo** in the message that appears. When that message is gone, the app has no button for it: ask your administrator to undo it through the API (`/api/v1/accounting/reconciliations`). What you booked from a bank statement is undone on the statement.

A credit note is matched with its invoice by itself.

## How do I send the entries to my accounting package?

1. Open **Accounting > Exports** and choose **CSV** or **XML**.
2. Pick the dates and journals if you do not want everything. You see how many entries wait.
3. Press **Export**. The file is downloaded.

Every posted entry goes into one export only, so the next file has what came after it. Drafts are left out. Download an earlier file again with the button next to it.

The files have a general format of TradoCraft. Ask the supplier of your package whether it can read them.

## Can TradoCraft receive electronic invoices?

No. It can send them: see [[Quotations-and-Orders]]. Register the invoice of a supplier by hand, as explained in [[Purchasing-and-Inventory]].
