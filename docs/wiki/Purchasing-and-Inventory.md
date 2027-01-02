# Purchasing and inventory

This page covers buying from suppliers, receiving the goods, checking supplier invoices, and keeping stock right. Back to the [[User-Guide]]. Warehouses, locations and numbering are set up by an administrator: see [[Warehouses-and-Numbering]]. How scanning works and how you print labels is in [[Barcodes-and-Scanning]].

The menu names are those of the TradoCraft app. On the web pages, **Operations > Stock** is called **Inventory**.

The path of a purchase:

1. A **purchase order** is made, approved and sent to the supplier.
2. The goods arrive and you **receive** them. Stock goes up.
3. The supplier's **invoice** arrives. You register it and TradoCraft checks it against the order and the receipts.
4. You approve it. Its payment is registered in Accounting, and the invoice shows when it is paid.

## Suppliers

### How do I find a supplier?

Open **Back office > Purchasing**. The page has two parts: **Suppliers** and **Purchase orders**. In **Suppliers**, search or filter on **Active only**. You see "No suppliers found." when nothing matches. Click a supplier to open it.

### How do I add a supplier?

1. In **Suppliers** click **New supplier**.
2. Fill in the **Name** and the **Country** (two letters, your own country to start with). Both are required. Leave the **Code** empty to have TradoCraft number the supplier. As needed fill in **Currency** (three letters, for example EUR), **Payment terms** (in days), **VAT number**, **Contact person**, **E-mail**, **Phone** and **Notes**.
3. Click **Save**.

### When does a supplier take orders, and when is it closed?

Open the supplier. **Order days** shows the weekdays on which it takes orders; click **Edit** to change them. A new supplier takes orders from Monday to Friday.

Under **Closed days**, click **Add closure** and choose the first and the last day, for example of the summer holidays. Both days are included. Past periods are hidden until you switch on **Show past closures**. You need the right to change purchasing data.

When the planning proposes a new purchase, it uses the calendar of the active preferred supplier: it proposes to order on order days only, counts the lead time in those days and expects no goods while the supplier is closed. A proposal to move an existing purchase order to another date does not look at the calendar, so check that date yourself.

### How do I keep a supplier's price list?

A supplier's price list says what you can buy from them and for how much.

1. Open the supplier. In the **Price list** part click **Add product**.
2. Choose the product. Fill in the **Supplier article code**, **Supplier article name**, the **Unit price**, the **Currency**, the **Min. order qty** (MOQ) and the **Lead time (days)**. Tick **Preferred supplier** if this is the supplier to use first.
3. Save.

Each line later shows, for example, "MOQ 10", "lead time 14 d" and "Preferred supplier". Use the pencil to change a price, and the remove button to take a product off the list. The preferred supplier is the one planning proposals use (see below).

The same form holds the supplier's terms for the product: an **Order multiple** (orders are placed in multiples of it), a **Link to the supplier's page** (https only), and the switches **Price on request** (there is no list price), **Indicative price** (the list price is a guide) and **Supplier discount does not apply**. Some suppliers give you a fixed discount on their list prices: a new purchase order then takes the price after the discount. Turn on **Supplier discount does not apply** for a product that is left out of it: the order then takes the full price. The discount itself is not on the supplier's screen; it is set with the `suppliers` import ([[Import-Entity-Reference]]). Leave **Unit price** empty to keep the prices as they are; a changed unit price starts today.

### How do I enter prices for a later date, or quantity breaks?

Prices are kept per start date. The prices that start on one date replace the earlier ones entirely.

1. On the product's line press the calendar button (**Prices by date**; in the web app: **Prices**).
2. You see every set of prices with its start date and whether it is **In effect**, **Planned** or **Earlier**, each with its quantity breaks ("From quantity 100").
3. Press **New prices from a date**, choose the start date (today or later), and enter a price per quantity. **Add a quantity break** adds a row. Save.

Prices in effect are history and cannot be changed: add new prices from today or later instead. A **Planned** set can still be edited or deleted. To load many at once, use the `supplier_prices` import ([[Importing-Data]]).

## Purchase orders

### Purchase order statuses

| Status | Meaning |
|---|---|
| draft | Being prepared. You can edit it. |
| approved | Approved by someone with the right to approve. |
| sent | Sent to the supplier. |
| partially received | Some goods have arrived. |
| received | Everything has arrived. |
| cancelled | Cancelled. |

### How do I make a purchase order?

1. Open **Back office > Purchasing > Purchase orders** and click **New purchase order**.
2. Choose the **Supplier**. TradoCraft then lists **Goods of this supplier: tick what you want to order**. Tick the goods and enter the quantities. A line that is below the minimum order quantity says "Below the minimum order quantity (N)".
3. For something not on the supplier's price list, use **Other products (not on the price list)**.
4. Set the **Expected delivery** date and any **Notes**. Check the summary ("N lines, total ...").
5. Click **Save**. Add at least one line, or you see "Add at least one line."

If you change the supplier, the ticked goods are cleared: "The selected goods were cleared because the supplier changed."

### How do I order for a cost centre or project?

Choose it under **Cost centre** or **Project** when you make the order, or later with **Edit** while it is a draft. The fields appear when your company has cost centres or projects. The supplier invoice of the order takes the same ones. You add them under **Accounting > Cost centres** ([[Budgets]]).

If there is an approved budget for it in the fiscal year of the order date ([[Budgets]]), a draft order that goes over what is left says by how much. **Approve** then asks whether you want to approve it anyway. There is no warning when the costs planned for it add up to zero.

### How do I approve and send it?

1. Open the **draft** order. Click **Approve**. (You need the right to approve purchases.)
2. The order is now **approved**. Click **Send**. The status becomes **sent**.

Tips:

- **Send** records that the order has been sent. TradoCraft does not e-mail the supplier and does not make a PDF of the order: pass it on to the supplier yourself.
- You can change a **draft** with **Edit**. You can cancel a draft, approved or sent order with **Cancel order**. It cannot be undone.

### How do I receive goods?

1. Open the purchase order (status approved, sent or partially received) and click **Receive goods**. You need the goods-receipt right.
2. Choose the **Destination location**.
3. For each line check the **Quantity to receive**. It starts with what remains ("Remaining: N"). Lower it if less arrived, or enter 0 for a line that did not arrive. You can receive the rest later, but never more than was ordered.
4. If the product is tracked by lot, enter the **Lot number**. If it is tracked by serial number, enter exactly as many **Serial numbers** as the quantity, one per line.
5. Optionally fill in **Carrier**, **Tracking number**, **Supplier delivery note** and **Notes**.
6. Click **Receive goods**. You see "Goods receipt {number} booked."

The stock goes up at once. The order becomes **partially received** or **received**. Click **Open receipt** in the message, or the receipt under **Goods receipts** on the order, to see it.

If you see "Enter a quantity for at least one line." or "Choose a destination location.", fill in what the message says.

### How do I put received goods away?

This works when the warehouse has a location of the type **Receiving**; see [[Warehouses-and-Numbering]]. If your company has exactly one, **Receive goods** proposes it as the destination.

1. Open **Operations > Stock** and click **Put away**. You see what stands in receiving, and where each product goes.
2. Scan the goods (product, lot or serial number), or click them in the list. For a product with serial numbers, scan or choose the **Serial number** too.
3. Change the **Quantity** if you put away less.
4. Scan the place shown. That books the move. By hand, click **Put away**. If no place is shown, choose one under **To**, or scan one and confirm it.

If you scan another place than the one shown, it is filled in and you confirm it by scanning it again or with the button. A place that is full, or that takes only one product and holds another one, is refused. Goods reserved for orders stay in receiving and are picked from there.

## Supplier invoices and matching

TradoCraft keeps a register of supplier invoices and checks them. When the company keeps its ledger in TradoCraft, it also pays them with payment runs: a file you upload to your bank. Making a credit note, spreading freight costs, supplier bank accounts and payment runs are only in the TradoCraft app, not on the web pages.

### How do I register a supplier invoice?

1. Open the purchase order (status partially received or received) and click **Create supplier invoice**. Or open **Back office > Finance > Supplier invoices** and click **New supplier invoice**.
2. When you pick the **Purchase order (optional)**, the lines are filled in for you: "The lines are filled from the goods received and not yet invoiced."
3. Fill in the **Invoice number** (the supplier's own number, required), **Invoice date** and **Due date**. Check the lines, **VAT**, and the totals.
4. Save. The invoice starts as **draft**.

To book a line on a cost centre or project, open the draft with **Edit** and press the button under **Analytic** on that line. Lines of a purchase order start with those of the order. What is booked as a cost goes to that cost centre or project. Goods for stock are not a cost, so of those only a price difference is booked on it.

An invoice has one currency, and it must be the currency of its purchase order. A duplicate invoice number from the same supplier is refused.

### The supplier charged no VAT. What do I enter?

Choose the **VAT regime** on the invoice. **Automatic** looks at the country of the supplier: another EU country, or outside the EU.

| VAT regime | When |
|---|---|
| VAT on the invoice, or none due | The supplier charged VAT, or the purchase has none (exempt) |
| Reverse charge in our own country | A supplier in your country leaves the VAT to you, as in construction |
| Another EU country, no VAT charged | Goods or services from a supplier in another EU country |
| Outside the EU, no VAT charged | Services, or goods from outside the EU |

In the last three you owe the VAT yourself. Each line has **VAT you owe %** instead of **VAT %**. Leave it empty for the rate of the order line, or the standard rate of your country if the order has none. For goods from outside the EU customs charges the VAT: a line with a product that is no service then gets 0. On a line without a product, enter 0 yourself for such goods, or choose goods as the **Kind of purchase** and leave the rate empty. The invoice shows **VAT you owe yourself**; what you pay the supplier does not change.

On approval the ledger gets this VAT twice, as VAT due and as deductible VAT. TradoCraft deducts all of it. Ask your accountant if you may deduct only a part.

If a foreign supplier charged the VAT of its own country, you cannot deduct it here. Include it in the unit price, enter 0 as the VAT % and choose **VAT on the invoice, or none due**.

### What is the kind of purchase?

The VAT return tells purchases apart. Each line has a **Kind of purchase**:

| Kind | For |
|---|---|
| Goods to sell or use | Goods you sell, and materials for production |
| Other goods | Goods for your own use, such as office supplies |
| Services | Services, rent, energy, transport |
| Investment goods | What you use for years, such as a machine or a van |

A new line follows its product: goods, or services if the product is a service. A line without a product becomes a service. Change it while the invoice is a draft.

### How does the check (three-way match) work?

Click **Check match**. TradoCraft compares every invoice line with what you ordered and what you received. For each line it shows **Ordered**, **Received**, **Invoiced**, **Order price**, **Invoice price** and **Variance**, and a result:

| Result | Meaning |
|---|---|
| ok | The line agrees |
| not received | You were invoiced for more than you received |
| over invoiced | More invoiced than ordered |
| price variance | The price differs by more than the allowed tolerance |
| no order line | The invoice line does not match any order line |

At the top you read either "The invoice matches the order and the receipts." or "The invoice does not match the order and the receipts." and the tolerances in use, such as "Tolerances: quantity 0 %, price 2 %". Your administrator sets the tolerances under **Settings** in the Finance area (**Quantity tolerance (%)**, **Price tolerance (%)**).

### Invoice statuses and actions

| Status | What you can do |
|---|---|
| draft | Edit, **Check match**, **Approve**, **Dispute**, **Delete draft** |
| matched | **Check match**, **Approve**, **Dispute**, **Reopen** |
| approved | **Dispute**, **Create credit note**, **Spread over receipts** (per line) |
| disputed | **Reopen** (back to draft, to edit) |

- **Approve**: allowed when the match is clean. If it is not, you see "Approve despite mismatch": "The invoice does not match. Give the reason for approving it anyway; it is stored with the approval." Fill in the **Override reason**. One thing no reason covers: an invoice that bills more of an order line than you received, counting the other approved invoices, is refused. Approve it once the goods are in, or correct the quantities.
- **Dispute**: give a **Dispute reason**. A disputed invoice does not count as invoiced on the order.
- **Paid?** When the company keeps its ledger in TradoCraft, an approved invoice shows **not paid**, **partly paid**, **in payment** (in a payment run) or **paid** and the **Amount due**. Register the payment under **Accounting > Open items**: pick the invoice and press **Register payment**. An invoice with payments matched to it cannot be disputed until those are undone.

### How do I register a supplier credit note?

1. Open the approved invoice the supplier credits and press **Create credit note**.
2. Enter the supplier's **Credit note number** and, per invoice line, the **Quantity** credited. The **Unit price** is the invoice's; change it for a price correction. Lines left empty are not credited.
3. The credit note opens as a draft, marked **Credit note**, with a link to its invoice. Press **Approve**.

A line cannot be credited for more than it billed, counting the credit notes approved before; the match then shows **credits more than billed** and approval is refused. Once approved, the credit note lowers what is due on the invoice. If the invoice was already paid, the supplier owes you a refund: register it under **Accounting > Open items**. A credit note does not take goods out of stock.

To undo a credit note, **Dispute** it. An invoice cannot be disputed while it has approved credit notes, and an invoice with credit notes cannot be deleted or have its lines replaced.

### How do I add freight or customs duties to the cost of the goods?

Freight, duties and insurance are part of what goods for stock cost. Their invoice often comes later, from another supplier. You need the right to approve invoices.

1. Register and approve the invoice as usual, without a purchase order. Its lines are booked as expenses.
2. Open it and press **Spread over receipts** on the line.
3. Choose to spread by **Value**, **Quantity** or **Weight**. For weight, every product needs a weight.
4. Search for the goods receipts and tick them, or only some of their lines. They can be of several orders and suppliers.
5. Press **Show the shares**. You see per product its **Share**, how much goes **In stock value** and how much is a **Price difference**, because those goods have left the stock already.
6. Press **Spread over receipts**. The average cost of the products rises from now on. Earlier sales keep the cost they had.

Lines of a purchase order have no button, because their price is in the stock value already.

**It was wrong**: under **Landed costs** on the invoice, press **Take back**, then spread the line again. You also have to do this before you dispute the invoice, or approve or dispute a credit note for that line.

If you are told that the invoice or a credit note is not in the ledger, it was usually approved while automatic posting was off. Have the earlier documents posted first, under **Accounting > Posting**. If the message stays, its entry was reversed in the ledger, or the credit note was booked on another account: ask your accountant.

### How do I enter a supplier's bank account?

1. Open **Back office > Finance > Supplier bank accounts** and press **Add a bank account**. Pick the supplier and enter the **IBAN**, and the **BIC** and **Account holder** if you have them. Press **Save**.
2. The account shows **Waiting for confirmation**. Someone else, with the right to approve payments, checks the IBAN with the supplier (preferably by calling a number you already had, not one from the mail that announced the change) and presses **Confirm**.

Until it is confirmed, payment runs leave the supplier out. Changing the IBAN, BIC or holder makes it wait for confirmation again: a mail saying "our bank account has changed" is the most common payment fraud. In a company where one person does the finance alone, an administrator can switch on **One person may pay alone** under **Settings** in the Finance area.

### How do I pay suppliers with a payment run?

1. Open **Back office > Finance > Payment runs** and press **New payment run**. Choose the bank account to **Pay from**, the date the invoices are **due by** and the **Day the bank pays**, then press **Prepare**. The run takes every approved invoice due by that date, less the supplier's open credit notes, one transfer per supplier. Suppliers left out are named, for example when their bank account waits for confirmation, or when a payment to them is not matched with an invoice yet: match it first under **Accounting > Open items**, so that no invoice is paid twice.
2. Open a transfer to see the invoices and credit notes it pays. A transfer you do not want to pay yet can be taken out of the draft.
3. Someone else presses **Approve**.
4. Press **Make the file** and upload the downloaded file in your bank's online banking. **Download the file** gives the same file again: the bank recognises it when it is uploaded twice. The file is refused when it is no longer right: a transfer was taken out of it, one of its invoices was paid otherwise, or the bank account of a supplier changed.
5. When the bank has paid, import its statement under **Accounting > Bank** (see [[Bank-Statements]]). The payment of the batch shows **payment run** with the run's number: **Certain** when the bank names the run, booked with the other certain movements by **Confirm … certain**, otherwise press **Confirm** on it. Without statements, press **Book as paid** and give the day the bank paid. **Undo the booking** takes that back, for example after a wrong day; a run booked from a statement is undone on the statement.

While an invoice is in a run its payment state is **In payment** and it cannot be disputed. If the bank rejected a transfer, take it out of the run before booking and confirm that the bank rejected it: its invoices are open again, and the file of the run is not given out any more. A run that was not paid can be cancelled; once its file was made, only after you confirm that it was not uploaded to the bank. Payment files are made only in the live environment.

So that the supplier recognises the payment, enter the **Payment reference** the supplier asks for (a structured communication such as +++090/9337/55493+++, an RF reference or a text) on the supplier invoice.


## Stock

### How do I see the stock?

Open **Operations > Stock**. Each product shows what is on hand, reserved and available, and what is in service vans. Use the filters **Only in stock** and **Below reorder level**. Click a product to open its stock screen. There you see:

- **Stock by location**: how much is where, with lot numbers and expiry dates.
- **Reserved for orders**: which orders have claimed stock.
- **Movements**: every movement ever booked.

### What is my stock worth?

You need the right to see cost prices. This is only in the TradoCraft app, not on the web pages.

1. Open **Operations > Stock** and press **Stock value**. You see the **Total value** at the top, and per product the quantity, the **Average cost** and the value. Goods on their way between warehouses are included.
2. For another day, press the date and choose one. You see the value at the end of that day, for example the last day of the year. Days start and end in UTC.
3. Press **PDF**, **Excel** or **CSV** to save it for your accountant. The file has every product of that day, also when you searched for something. The day is in the name of the file.

Press a product to see under **Cost price** what changed its average cost.

If you are told that products have no cost price, the total may be too low: they came in without a price. The file says so too.

### How do I book stock in or out?

On the product's stock screen (or on the Stock list) use these buttons:

- **Receive**: stock arrives outside a purchase order. Choose the reason: **Manual receipt** or **Customer return**.
- **Issue**: stock leaves. Reasons: **Consumption**, **Shipment**, **Scrap** or **Used in repair**. For a **Shipment** of a product with serial numbers you can choose the **Customer**.
- **Transfer**: stock moves between locations (**From**, **To**). Reasons: **Transfer** or **Van replenishment**.

Fill in the **Product** and **Quantity**, the **Location**, and a **Note**. For lot-tracked products give the **Lot number** (and an **Expiry date**); for serial-tracked products give the **Serial number**.

Stock bought on a purchase order is booked through **Receive goods**, not here.

### How do I keep picking locations filled?

This works the same in the Flutter app and in the web app. It is for locations of the type **Picking**; see [[Warehouses-and-Numbering]].

1. Open **Operations > Stock**, click **Fill picking locations** and then **Minimum and maximum**. Click **Add product**, and choose the product, the **Picking location**, the **Minimum** and the **Maximum**. You need the stock administration right for this.
2. Back on the list you see every location that holds less than its minimum, and where in storage the goods are. Locations where the product has run out come first.
3. Scan the goods, or click them in the list. If you stand at a storage location, scan its code to see what to take there. For a product with serial numbers, scan or choose the serial number too.
4. Change the **Quantity** if you take more or less. More than the maximum is fine, more than fits in the location is refused.
5. Scan the picking location. That books the move. By hand, click **Move**.

If storage has nothing free, or the goods do not fit, the line stays on the list and says so. Goods that are reserved for orders stay where they are.

### How do I send goods to another warehouse?

**Transfer** moves stock at once, which suits moves inside a warehouse. When goods are on the road for a while, use a transfer between warehouses. This works the same in the web app.

1. Open **Operations > Stock** and click **Transfers between warehouses**, then **New transfer**. Choose the warehouses under **From** and **To**, and if you like the day it is **Expected on** and a **Note**.
2. Scan the location, then the goods, or click **Add goods**. This is still a draft: no stock has moved and nothing is reserved.
3. Click **Send**. All goods leave the stock, or none if something is missing or reserved for orders. The transfer is now **on its way**.
4. In the other warehouse, open the transfer and scan what arrives, or click **Everything arrived**. Check the location under **Received in** and click **Receive**. What did not come yet stays on its way.

If something does not arrive, enter its quantity and click **Send back** to put it back in the location it came from. Someone with the stock administration right can also **Write off as lost** and say what happened. The value is then booked as a cost if automatic posting is on; if you switch it on later, the posting of earlier movements includes it.

The list opens with what is **on its way**. A date in red means the goods should have arrived already. On the stock list, **On its way** shows these goods apart: they still belong to your stock value, but cannot be sold or used. The planning does count them, unless they go to a van.

### How do I correct the stock (adjustment)?

Use this when you find that the real stock is not what the system says. You need the stock administration right.

1. Open the product's stock screen and click **Adjust**.
2. Choose the **Location**. Enter either the **New quantity** or **Change by (+/-)**.
3. Answer **Why is the stock corrected?** A reason is required: "Choose a location, enter a quantity and give a reason."
4. Confirm.

Adjusting is not offered for products tracked by serial number: move or receive those units one by one.

### How do I undo a wrong movement?

On the product's **Movements**, click the **Reverse** button of the movement. You need the stock administration right. Reversed movements are marked "reversed". A movement that shipped a delivery note, or that belongs to a transfer between warehouses, cannot be reversed here. If the stock is reserved for orders, an administrator can still reverse it with **Reverse anyway**.

### How do I stop a bad lot?

1. Open **Operations > Stock** (on the web pages **Inventory**) and click **Lots**. Open the lot. You can also click it on the stock page of the product.
2. Click **Put in quarantine** when it has to be checked, or **Block** when it is rejected. Give a **Reason**.
3. An inventory administrator clicks **Release** when the lot is good.

A lot in quarantine or blocked still counts as stock, but it cannot be reserved, shipped or used, wherever it lies. You can move it, count it and scrap it. Under **What was decided** you see who did what, and why.

- Was it reserved for orders? The lot page shows how much. Open those orders and click **Reserve** again: they take other stock, if there is any.
- Is only a part of the lot bad? Scrap that part, or move it to a quarantine location.

**Check goods when they arrive:** click **Lots > Quarantine on arrival** and add products or suppliers (needs the right to manage inventory). Their new lots then start in quarantine. A lot you already have keeps its status when more of it arrives.

### Where did a lot or serial number come from, and who has it?

1. In the TradoCraft app, open the lot (**Operations > Stock > Lots**), or the serial number on the **Serial numbers** tab of the product. In the web UI it is **Inventory > Lots**, or the **Serials & Genealogy** tab of the product.
2. Click **Trace**.

You see:

- **Customers who received it**: also those who received something it was used in. A unit that came back is no longer counted.
- **In and out of stock**: the receipt and supplier or the production order, and the deliveries. Click a line, or in the web UI its document number, to open the document.
- **What it was made of** and **What it was used in**: lots and serial numbers, step by step. Click one to see its own trace.

Red text at the top means the list of customers may be too short, for example because goods went into a product without lots or serial numbers. Parts without a lot or serial number are not listed. A production order that used a lot lists every unit it made: which part of
the lot went into which unit is not known.

### How do I call goods back from customers?

You need the right to change stock and to see customers. To mail them, you also need the rights to edit customers, to read the knowledge base and to send mailings (`mail_merge.send`).

1. Open the lot or serial number, click **Trace** and then **Call back**. Give a **Reason**.
2. The recall lists the **Customers** who received it, and what each received. Red text means somebody may be missing: look them up, and add them with **Add customer**.
3. Is the lot still available? The recall says so. Click the lot and **Block** it, so that no more of it leaves.
4. Click **Write to the customers** to mail those who were not dealt with yet. Fill in a **Subject** and **Message** per language. Write `{{goods}}` where the list of what the customer received has to come. A PDF is not needed. Click **Save and preview**, check the list, then **Confirm mailing** (in the web UI: **Send**).
5. Click the pencil next to a customer (in the web UI: the **Edit** button) to note what you agreed, and switch on **Dealt with** when it is settled. They get no more mail about this recall, also not one that was still waiting to be sent.
6. When everybody was dealt with, click **Close the recall**.

- The mail also goes to customers who unsubscribed from mailings, so only write about the recall. See also [[Customers-and-Contacts]] for how a mailing works and which rights it needs.
- The recall shows per customer whether the mail was sent. **Failed** means it was not sent, or that this is not certain. Call them before you write again.
- Did more of the lot leave since? Click **Look for customers again**.
- You find all recalls under **Operations > Stock**, button **Recalls** (in the web UI: **Inventory > Recalls**).

### Stock counts

Use a count to check a whole warehouse or one product.

1. Open **Operations > Stock** and click **Stock counts**.
2. Click **New count**. Choose the **Warehouse**, and either **Whole warehouse** or one **Location**. To count one product only, fill in **Only one product (optional)**. Add a **Note** if you like.
3. Click **Start count**. The status is **Counting**.
4. For each line enter the **Counted** quantity. Only inventory administrators see what is **Expected** and the **Difference**; everybody else counts blind. To add stock that was not listed, click **Add stock not listed**. Click **Save** now and then.
5. Click **Check** (**Save and check** on the web pages). It saves what you typed. Lines that differ too much are marked **Count again** and their field is empty: go back and count them a second time. The second quantity stands, unless more goods left the place afterwards than you found there: then **Check** asks you to count once more.
6. When all is counted, an inventory administrator clicks **Post count**. The differences are posted as stock adjustments. Lines you left without a counted quantity are not touched.

Warnings to remember:

- Save what you count at a place before goods are moved there. What moves after you saved it is kept.
- Did you count a place again and find the same quantity? Clear the line, click **Save**, and enter it again. Otherwise it stays the count of the first time.
- A count cannot be posted while lines have to be counted again.
- After posting, you see how many lines had stock movements during the count.
- **Cancel count** drops the count without changing any stock.

The count list shows the status (**Counting**, **Posted**, **cancelled**), progress and who started it.

**When is a difference too large?** An inventory administrator sets it per warehouse under **Stock counts > Planned counts > Settings**: a percentage of the stock, a value, or both. A field you leave empty is not checked. The value is only checked for products with a known average cost; for the others only the percentage counts. The settings work without planned counts too: switch **Make a count every working day** off.

### How accurate is my stock?

Open **Operations > Stock > Stock counts** (on the web pages **Inventory > Cycle Counts**) and click **Stock accuracy**. Choose the warehouse and the period. You see how many counted lines were exactly right, by class, by month, and at most 20 products. With the right to see costs, those are the products with the largest value of differences, and you see the value of what was missing or too much. Without it, they are the products with the most wrong lines.

### How do I count products with serial numbers?

Units with a serial number are counted by scanning them, one location at a time.

1. Open **Operations > Stock > Stock counts** (on the web pages **Inventory > Cycle Counts**), click **Serial numbers** and then **New serial number count**. Choose the **Location**, and one product if you want to count only that.
2. Scan every unit at the location, or type its serial number. Scanned the wrong one? Click the cross next to it (on the web pages **Take back**).
3. An inventory administrator sees under **Missing** which units were not scanned, and chooses for each one: **Leave as it is**, **Write off**, or **It is at another location**.
4. Under **Found, will be booked at this location** are units the system has somewhere else, or that were written off before.
5. Click **Post count** and confirm. Only then does the stock change.

- Units that were delivered, installed or built in according to the system are shown, but nothing is changed for them: find out what happened first.
- If units are moved during the count, the list follows. **Reload** (on the web pages **Refresh**) shows the latest state.
- **Cancel count** closes the count without changing any stock.

### How do I have stock counted a little every day?

Instead of one large count a year, TradoCraft can make a small count every working day. Products that matter most are counted most often.

1. Open **Operations > Stock > Stock counts** (on the web pages **Inventory > Cycle Counts**) and click **Planned counts**. Choose the warehouse.
2. Click **Settings** (needs the right to manage inventory). Fill in how often each class is counted, for example every 30, 90 and 365 days, and **Save**.
3. Every working day a new count appears in the list, marked **Planned**. Count it like any other and post it, best on the same day. Until it is posted or cancelled no other planned count is made.

**Which products are in which class?** TradoCraft looks at what was used in the last months. The products that make up the first 80 % of the value are class A, up to 95 % class B, and the rest class C. This is worked out again every month. To choose yourself, pick the class next to the product; **Automatic** goes back to the computed one.

- **Make a count now** makes the next planned count at once, also in the weekend.
- "… product(s) were used without a known cost" means their class may be too low. Filter on **Without a known cost** and set their class by hand.
- Lines you leave empty stay due and come back in a later count. If one lot of a product at a location is left empty, all its lots there come back.
- Products with serial numbers are not planned: count them yourself, see [How do I count products with serial numbers?](#how-do-i-count-products-with-serial-numbers). Goods in receiving, packing and shipping are not planned.

### Lots and serial numbers

- A **lot** is a batch of one product, with a lot number and sometimes an expiry date. Enter the lot number when receiving. Lots past their expiry date cannot be shipped.
- A **serial number** identifies one unit. Receive and ship them one by one. When you receive a quantity of serial-tracked goods, you must enter exactly that many different serial numbers.

### Warehouses and service vans

A warehouse has locations (bins). A **service van** is a warehouse that belongs to a technician. Stock in vans is shown separately ("In vans") and does not count as available for orders. Fill a van with **Transfer** and the reason **Van replenishment**.

Administrators create warehouses, vans and locations under **Operations > Stock > Warehouses** (**New warehouse**, **New service van**, **New location**). Without locations you see "No locations yet. An administrator creates a warehouse and a location under Stock > Warehouses." See [[Warehouses-and-Numbering]].

## Planning proposals (MRP)

The **Planning proposals** page tells you what to buy or build so that you do not run short. Open it with the **Planning proposals** button (a checklist icon) on the **Purchase orders** list or on **Operations > Production**. On the web pages it is the menu entry **MRP**.

1. Choose the horizon (**30 days**, **90 days** or **180 days**) and click **Run planning**. You see "Planning done: N proposals." The page shows "Last run: ..." or "No planning has been run yet." The empty state reads "Nothing to buy or build."
2. Each proposal says **Buy** or **Build**, for which product and how many, **Needed {date}** and, where it applies, **Order by {date}**. The reason is **Needed** (an order needs it) or **Safety stock**. **Late** marks proposals that should already have been ordered. It also shows what it is for: "Order {number}", "For building {number}", "Production order {number}", "Purchase order {number}", "Forecast {period}".
3. Click **Create order**. For a **Buy** proposal you choose a supplier ("Choose a supplier"), unless the product has a preferred supplier. A draft purchase order, which you still approve and send, or a released production order is created ("Order {number} created.").
4. Or click **Dismiss** if you do not want it ("Proposal dismissed.").
5. A **Reschedule** proposal appears for an order that already exists: it suggests moving its date earlier or later. Click **Reschedule** to apply it ("Order {number} rescheduled."). For a purchase order the supplier is not told: ask first whether the new date is possible.

### How do I have the planning run by itself?

You need the right to change production. You set this in the TradoCraft app; the web pages only show which runs were automatic.

1. On **Planning proposals**, click **Automatic planning** and switch on **Plan automatically**.
2. Choose the **Days** and one or more **Times**, for example every working day at 05:00. The times are on the clock of your company.
3. Choose **How far ahead** to plan and click **Save**. The page then shows "Next automatic run: ...".

- The first run of a day looks at everything again; a later run only at what changed.
- Each run replaces the open proposals it looks at. If you see that a proposal was replaced when you click **Create order**, use the new one in the list.
- A proposal you dismissed comes back with the first run on a later day if the goods are still needed.
- Red text says why the last automatic run failed. The earlier proposals are then still there. Solve the cause and click **Run planning**, or wait for the next run.
- The automatic runs are made by the background worker. See [[Audit-Trail-and-Worker-Health]] if nothing happens.

### How do I plan for sales I expect?

Without a forecast the planning waits for a confirmed order. With one it proposes long-lead parts in time. You need the right to change production or purchasing.

1. On **Planning proposals**, click **Demand forecasts** and then **New forecast**.
2. Choose the **Product** you sell, **Per month** or **Per week**, the **First period** and the **Number of periods**.
3. Enter what is **Expected per period** and click **Save**. The next planning run counts with it.

- Confirmed orders due in the period are taken off, also when they have shipped. The list shows **Ordered** and **Still expected**.
- What is still expected is needed on the first day of the period; once the period has begun, today. After its last day it is no longer planned.
- Forecast the product you sell, not its components: those follow from the bill of materials.
- Click a forecast to change the quantity. To change its period, delete it and enter it again. **Also past periods** shows the older ones.

### Finding proposals

Filter by status with **Open**, **Converted**, **Dismissed**, **Replaced** or **All**. If the product has no preferred supplier you see "This product has no preferred supplier."
