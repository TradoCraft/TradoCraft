# Quotations and orders

This page follows a sale from the first quotation to the invoice: quotation, order, delivery, invoice. Back to the [[User-Guide]]. For customers see [[Customers-and-Contacts]]; for prices see [[Prices-and-Price-Lists]].

The path of a sale:

1. A **quotation** is made and sent to the customer.
2. The customer says yes: you **convert it to an order**.
3. The order is sent to the customer as an **order confirmation**, and the customer confirms it.
4. Production builds what is needed (see [[Production-and-Planning]]).
5. The goods leave on a **delivery note**.
6. A **customer invoice** is made from the shipped delivery.

## Quotations

### How do I find a quotation?

Open **Sales > Quotations**. Use **Search**, sort by a column heading, or use **Filters > Status** (leave ticked what you want to see, for example **draft** or **sent**). **Group by > Status** shows how many quotations are in each status. The first column shows the number and the revision, for example `r2`.

### How do I create a quotation?

1. Open **Sales > Quotations** and click **New quotation**. (From an opportunity, open the opportunity and click **New quotation**.)
2. Choose the **Customer**. You can also link an **Opportunity (optional)**.
3. Add the lines (see below).
4. Click **Save draft**.

If something is missing you see "Choose a customer and add at least one valid line."

After saving, the quotation gets a number and the title area shows the price zone and the general rebate of the customer, for example "Zone EXPORT · general rebate 5 %". The prices come from the customer's **price zone**: each product has a price for each zone, and the price that is valid on the quotation date is used. Under the lines you see "Priced on the price list of {date}". To use the prices of another date, click the calendar button next to it (**Use another price list date**).

Also check **Purpose** (**Installation** or **Stock**), the **Delivery country** and, for work on a building, the **Building construction year**: the VAT depends on them. If nobody has set the VAT rate for that country and date, saving is refused; tell your administrator.

A draft can save itself every few minutes. Your company sets the default, and you can change it for yourself: **Account** button > **Preferences** > **Draft autosave**.

### How do I add lines?

1. Click **Add product** and choose a product. Enter the **Quantity**.
2. The line shows the **List price**, the standard rebate (**Std. rebate**), an extra discount field (**Extra disc. ±**) and the **Net price**. A product with a fixed net price is marked "net" and has no discount.
3. To add a part of a line, click **Add sub-item**. Lines can also be marked **Option of the line above**.
4. For products that need configuring, click **Configure**.
5. To replace a product by another one, click **Change product** on the line. The quantity, the options and the remarks stay, and the price is worked out again. Options that do not fit the new product are marked.
6. To remove a line, click **Remove line**.

Tips:

- Products can have standard options. You are offered them when you add the product: required options are added for you and optional ones you can tick.
- A product that is "price on request" has no price yet. Enter the agreed price in the **List price** field. The quotation cannot be sent while such a line has no price ("N price-on-request line(s) without a price").
- If an option does not fit its main product, you see "N option(s) do not apply to {product}: remove them." You can still send; you are told afterwards.
- With the lines you may see **Warnings and suggestions** (not on a draft with the purpose **Stock**): a product that does not fit the power grid at the delivery site, two products that do not go together, or **Suggested additions** that customers often buy along, each with a button to add it. They are advice and never stop you. An order shows them too.
- The totals show **Total excl. VAT**, the VAT per rate and **Total incl. VAT**. The **VAT regime** is taken from the customer ("Automatic (default)"); you can override it with **VAT regime override**.

### Remarks

Each line has two remarks. Click **Remarks** on the line to open them:

- **Customer remark**: printed on the quotation and the order confirmation. Use it for what the customer should read, such as "delivered on a pallet".
- **Production remark**: internal. The workshop sees it. The customer never sees it.

Next to each remark field there is a button for **Earlier remarks**. It shows what was written before for this product, in three tabs: this customer, this language, all. Click an entry to use it.

### A line has to be delivered earlier or later than the rest

On a draft quotation, open the remarks of the line and choose the **Delivery date**. On a draft order, click **Edit** and choose it in the line itself. The date goes along when the quotation becomes an order.

A line without a date of its own follows the order: its promised date, or else its order date. The cross next to a date takes it away again. The planning buys and builds for each line on its own date. The date is not printed on the quotation or the order confirmation.

### How do I send a quotation (PDF)?

1. On a **draft** quotation click **PDF** to create the document in the customer's language. Download it.
2. Send the PDF to the customer yourself, by e-mail or any other way.
3. Click **Mark as sent**. The quotation is now frozen: it can only be accepted, rejected or revised.

Tips:

- **Mark as sent** does not send an e-mail. It records that you sent the quotation. (The order confirmation is different: that is e-mailed by TradoCraft. See below.)
- If you see "Waiting for a shipping quote from logistics. The quotation cannot be sent until the cost has been entered.", logistics must first enter the shipping cost (see "Shipping requests" below). People with the logistics right can choose **Send anyway** to send without the shipping cost.
- When the shipping cost is quoted you see "The shipping cost has been quoted and is on the quotation as a shipping line."

### Quotation statuses

| Status | Meaning | What you can do |
|---|---|---|
| draft | Being prepared | Edit, **Save draft**, **PDF**, **Mark as sent** |
| sent | Sent to the customer | **Accepted**, **Rejected**, **Convert to order**, **New revision** |
| accepted | The customer said yes | **Convert to order** |
| rejected | The customer said no | **New revision** |
| superseded | Replaced by a newer revision | Read only |

### How do I change a quotation that was already sent?

1. Open it and click **New revision**. (Possible for sent and rejected quotations.)
2. TradoCraft compares the agreed prices with today's prices and asks you to choose: **Keep agreed prices**, or **Update to current prices**. It also tells you how the shipping cost is handled: with agreed prices the quoted shipping is carried over; with current prices the shipping charge is reset and logistics must quote again.
3. The new revision opens as a draft. The old one becomes **superseded**.

### How do I turn a quotation into an order?

1. Open a **sent** or **accepted** quotation and click **Convert to order**.
2. Enter the **Customer reference** (the customer's own order number) if you have one, and confirm.
3. The new order opens, as revision 1 in status **draft**.

Prices, rebates and remarks are copied as agreed on the quotation. If the customer wants changes first, make a new revision of the quotation, then convert that one.

## Orders

### How do I find an order?

Open **Sales > Orders**. Use **Search**, or pick a status (the default is **All statuses**). Open an order to see its lines, totals, revisions, priority, stock and deliveries.

### Order statuses

An order moves along these statuses:

| Status | Meaning |
|---|---|
| draft | Just converted. You can edit it. |
| sent | The order confirmation went to the customer. |
| confirmed | The customer confirmed. The order is frozen. |
| in planning | Production orders are being planned. |
| planned | All production orders have a planned-ready date. |
| in production | Work has started. |
| ready for shipping | Everything is built. Delivery can ship. |
| partially shipped | Part of the goods have shipped. |
| shipped | Everything has shipped. Final. |
| cancelled | Cancelled. |

The status from **in planning** to **ready for shipping** follows production by itself. The order shows the **Promised** date once all open production orders have a planned-ready date.

### How do I edit a draft order?

1. Open the order and click **Edit**.
2. You can change quantities, discounts, descriptions and notes per line. Prices and rebates stay as agreed on the quotation. A new product means a new quotation, not an order edit.
3. Click **Save**.

### How do I send the order confirmation?

1. On a **draft** order click **Send order confirmation**.
2. Confirm. TradoCraft e-mails the confirmation to the customer as a PDF, in the customer's language ("Order confirmation queued for sending."). The revision can no longer be edited.
3. The order is now **sent**.

The e-mail goes to the contact on the linked ticket or quotation, otherwise to the customer's main address. Without any address the action is refused and nothing changes. Internal order notes are never printed.

Click **PDF** at any time to download a revision.

### How do I record the customer's confirmation?

Customers usually confirm in writing or by phone.

1. On a **sent** order click **Confirm on behalf of customer**. The help text says: record that the customer has confirmed this revision, for example by phone or e-mail.
2. Add a note (optional) and confirm.
3. The order is **confirmed**. The order now shows **Confirmation**: **Confirmed on**, **Confirmed revision**, and **Confirmed via**.

Only the latest revision can be sent or confirmed.

### How do I change an order the customer has not confirmed yet?

1. On a **sent** order click **New revision**.
2. The new revision is a draft copy. The old one is kept as **superseded**. Edit, send and confirm as above. The order number stays the same; the revision is shown next to it.

The **Revisions** list shows every revision with its status. Click one to read it ("You are viewing revision N (read-only)"). **Back to current revision** returns you.

A confirmed order cannot be revised. If the customer asks for changes after confirming, talk to your sales manager. Not documented yet: a process for changes after confirmation.

### How do I cancel an order?

1. Click **Cancel order** and give the **Reason for cancelling**.
2. An order in production can be cancelled only while none of its production orders is open. From **ready for shipping** on it can no longer be cancelled. Open production orders of a cancelled order must be cancelled in production to free their components.

### Priority

An order has the priority **low**, **normal** or **expedite**.

1. Click **Change priority**.
2. Choose the **New priority** and give a **Reason**. A reason is required.
3. The **Priority history** lists every change: when, from, to, by whom.

If customers have asked for a different priority, they appear under **Customer priority requests**. You decide: click **Apply** to follow the request or **Dismiss** to refuse it. You cannot change the priority once the order is ready for shipping or shipped.

### Stock for an order

The **Stock availability** part shows per line whether the goods are in stock, partly in stock, reserved or short. Once the order is confirmed you can **Reserve** stock for a line and **Release** it again. "Stock can be reserved once the customer has confirmed the order."

### Question to sales

On an order, the **Question to sales** button lets a colleague ask the salesperson something. The salesperson gets the question and asks the customer in their language. See [[Helpdesk-Daily-Work]].

## Shipping requests (logistics)

For some quotations the shipping cost must be quoted by logistics before the quotation can be sent.

1. Open **Operations > Shipping requests**. The list shows **Open and requested** requests with **Quotation**, **Customer**, **Delivery country**, **Status**, **Carrier**, **Quoted amount** and **Requested**.
2. On a request click **Mark as requested**. Enter the **Carrier** (required) and **Notes**, then **Save**.
3. When the carrier answers, click **Enter quote**. Enter the **Amount**, **Currency**, **Carrier** and **Notes**, then **Save**.
4. The quoted cost is added to the quotation as a shipping line ("Added by logistics").

## Deliveries and shipping

### How do I plan a delivery?

1. Reserve stock for the order first (see "Stock for an order"). If you see "Nothing to deliver yet: reserve stock for the order first.", that has not been done.
2. Open the order. In its deliveries part click **New delivery**, or open **Sales > Deliveries** to see all delivery notes.
3. A delivery note is made with a picking list proposed from the reserved stock: one line per location and lot. You can change the lines while the note is planned.
4. Set the **Planned date**, the **Carrier**, the **Tracking number** and **Notes**. Check the **Deliver to** address.
5. Click **Save**.

Delivery note statuses: **planned** (can be edited), **shipped**, **cancelled**. Click **PDF** to print the delivery note or the picking list.

Tips:

- If the customer is closed on the planned date, you see "The customer is closed from {from} to {to}. Next open day: {next}." with a button to use that day. Depending on your company settings, the date is saved with a warning, or you must give a reason, or the date is refused ("Deliveries on a closed day are not allowed. Choose another date.").
- Products tracked by lot or serial number need their **Lot** and **Serial number** before they can ship. Pick the serial number with **Choose serial number**. Lots past their expiry date cannot be shipped.

### How do I ship?

1. Open the planned delivery note.
2. Click **Ship**. You see "Delivery shipped".
3. Stock is booked out. The order becomes **partially shipped**, or **shipped** when the last quantity has gone.

Click **Cancel delivery** and give a reason to cancel a note that has not shipped. A shipped note cannot be cancelled.

### How do I pick several deliveries in one walk?

1. Open **Sales > Deliveries** and click **Pick lists**, then **Plan picking**.
2. Filter by carrier, date, warehouse or zone, and tick the delivery notes.
3. Click **Make pick lists**. You get one list per warehouse, or one per zone if you ask for that. Lists you make together are a wave.
4. Open a list on a phone or handheld. It shows one pick at a time, in walking order: scan the **location**, then the **goods** until the quantity is there. The next pick follows by itself.

You can do every step by hand too, for example when a label is damaged. The delivery notes are updated as you pick.

**Not everything there?** Click **Less found**, enter what you found and why. Then choose what happens to the rest: it stays open on the order, or it is looked for in another place and added to the list. Have the place counted afterwards: a short pick does not change the stock.

### How do I pack?

1. Open the delivery note and click **Pack**. Packing is optional.
2. Scan the goods. They go into the current package; click **New package** for the next one, or scan the label of a package to go back to it.
3. Edit a package to enter its type, weight, size and SSCC. TradoCraft can make the SSCC if your GS1 company prefix is in the delivery settings.
4. Print the packing slips and the package labels with the buttons at the top.
5. Click **Ship** and scan the tracking number.

While a delivery is being picked or has packages, its lines cannot be changed. It ships when everything is picked and, if it has packages, packed.

## Customer invoices and credit notes

TradoCraft makes and numbers customer invoices and credit notes. Your company can keep its books in TradoCraft too: posted invoices are then booked by themselves ([[Bookkeeping]]), and the list shows whether each one is **not paid**, **partly paid** or **paid** once payments are matched ([[Bank-Statements]]). Otherwise your accounting program stays the book of record.

### How do I make an invoice?

1. Open **Back office > Finance** and choose **Customer invoices**.
2. Click **New customer invoice**.
3. Choose the **Shipped delivery** it is for. Only shipped deliveries can be invoiced.
4. Check the lines and quantities (you can invoice part of a delivery), and the **Document date**.
5. Click **Save draft**, then **Post document**.

The draft has no number yet. Posting gives it a number like `INV-2027-000001`. You can click **Discard draft** instead. A posted invoice cannot be changed or deleted. The VAT is taken from the order's VAT regime, and the due date from the customer's payment days.

Posting also gives the invoice a **payment reference**: what the customer mentions when paying, so that you recognise the payment. It is printed on the PDF with your IBAN, and written in the electronic invoice. A Belgian customer of a Belgian company gets a structured communication such as `+++202/7000/00122+++`; other customers get an international reference that starts with `RF`. Invoices posted before this existed have none, and are paid with the invoice number.

If the invoice says "No valid IBAN is set for the company", fill it in under **Finance > E-invoicing** before you post. A posted invoice keeps the account it had.

If you see "Shipped before unit conversions were recorded: cannot be invoiced until the ordered quantity is recorded in the stock unit.", ask your administrator or finance colleague to record the conversion.

### How do I correct an invoice (credit note)?

1. In **Finance > Customer invoices** open the posted invoice and click **New credit note** at the bottom.
2. Fill in the **Credit reason** (required) and the quantity to credit per line; put 0 for a line you do not credit. To give back only part of the price, also fill in the net amount.
3. Click **Save draft**, then **Post document**. Credit notes are numbered like `CN-2027-000001`.

### Electronic invoice

An open invoice or credit note shows a section **Electronic invoice**. It says one of these:

- **Complete**, with the customer's address on Peppol. Once the document is posted, **XML** downloads the electronic invoice.
- **Not needed**: a private customer, or a customer without a Peppol address.
- **Fix this before posting**, or **cannot be made yet**, with everything that is missing. The buttons below the list open the customer or the settings. After you corrected the customer or the company, click **Take over the current details of customer and company**, because the draft holds a copy.

#### Sending it over Peppol

This needs a connection to an access point, which an administrator sets up (see the settings below). Without one you can download the XML and upload it yourself, for example in your accounting program.

On a posted invoice, click **Send over Peppol**. The background worker sends it within about a minute. If the company chose to send on posting, this happens by itself. The section then says how far it is:

| Status | Meaning |
|---|---|
| Waiting to be sent | In the queue. **Do not send** takes it out |
| On its way | The access point has it |
| Delivered | The customer's access point has it. This does not mean that the customer accepts it |
| Sending failed, Did not arrive | The reason is shown. Correct it and click **Send again** |
| Not known whether it was sent | TradoCraft looks for it at the access point. After a day you choose **It arrived** or **It was not sent** |

If the customer is not on Peppol, deliver the invoice in another way and click **Record another delivery**.

In the list, **Needs attention** shows only the invoices that wait for you. Administrators also get a mail about invoices that did not arrive.

#### Settings

**Finance > E-invoicing** is for administrators and accountants:

- **Refuse to post an invoice that cannot become an electronic invoice**: applies between two Belgian businesses. Off by default.
- **Peppol address of the company**: empty means the one from your Belgian VAT number.
- **Bank account customers pay to (IBAN)**: printed on invoices and written in electronic ones. A mistyped number is refused. Changing it does not change invoices that are posted.
- **Domestic lines at 0 % VAT**: taxed at a zero rate, or exempt with a reason. Ask your accountant.
- **Connection to Peppol**: the account at the access point, and whether an invoice is sent as soon as it is posted. First stop sending these invoices from your accounting program, or customers get them twice. The [runbook](https://github.com/TradoCraft/TradoCraft/blob/main/docs/runbooks/peppol-sending.md) has the steps, starting with a trial.
- **Unit codes**: the official code of each unit. The usual units are filled in. Units you added yourself need one, for example `XBX` for a box. The codes are shared by all companies.

Tips:

- The same screen lists all invoices and credit notes. A posted invoice that has been credited shows what is still creditable.
- **Register historical invoice** is for invoices made before TradoCraft did the billing.

## Annual rebates

Some customers get a rebate that depends on what they bought the year before. An administrator manages this under **Finance > Annual rebates** (permission `rebates.admin`).

1. Under **Rebate schedules** click **Add schedule**. Give it a name and a **Rate year**, and add a tier for each step: from which amount of sales, and how many percent.
2. Under **Customers** choose the customer and the **Assigned schedule**.
3. For each customer and each year of sales, click **Import verified balance** and enter the eligible sales up to a **Cutoff date**, as checked with your accounting. TradoCraft counts its own posted invoices and credit notes from there. Are all sales of that year in TradoCraft, then enter 0 with 31 December of the year before. Without a balance no rate can be approved. First post what is dated on or before the cutoff: afterwards an invoice or credit note that counts for the turnover is refused there.
4. When the year is over, choose the **Rate year** and click **Review earned rate**. You see the **Eligible sales** and the rate they earn. Click **Approve rate** to fix it. After that, no more sales can be posted in the year it is based on.

Only products marked as counting for the turnover are included. Under **Invoice wording** you choose whether the customer's progress to the next step is printed on invoices, and with which text.
