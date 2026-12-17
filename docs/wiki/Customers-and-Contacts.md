# Customers and contacts

This page covers your customers, the people who work for them, the sales pipeline, VAT numbers, mailings and the document library. Back to the [[User-Guide]]. If you have not used lists yet, read [[Getting-Started]] first.

## How do I find a customer?

1. Open **Master data > Customers**.
2. Type in **Search**.
3. To see only active customers, use **Filters > Status > Active**.
4. Click a row to open the customer.

The list shows **Code**, **Name**, **City**, **VAT** and **Zone** (the price zone). Click a heading to sort. Use **Group by > Status** to see how many customers are active and inactive. See [[Getting-Started]] for sorting, filters and favourites.

## How do I add a customer?

1. Open **Master data > Customers** and click **New customer**.
2. Fill in **Code** and **Name**. Both are required.
3. Fill in **VAT number**, **VAT regime**, **E-mail**, **Phone**, **Street**, **Postal code**, **Country** (two letters, for example BE), **City** and **Language**.
4. Choose the **Price zone**. It decides which prices the customer gets on quotations. See [[Prices-and-Price-Lists]].
5. Click **Save**.

The **VAT regime** is one of: "EU customer, VAT charged", "Domestic reverse charge (construction)", "EU business, VAT reverse-charged" or "Outside the EU, no VAT". Quotations and invoices use it.

Tips:

- The **Language** you choose here is the language of documents and e-mails to this customer.
- The customer also has a general rebate percentage and payment days. They are used on quotations and invoices.

## Delivery address, blocked customers, website, mobile and fax

A customer can have a **delivery address** next to its main (invoice) address. Leave it empty when goods go to the main address. When you fill in any part of it, the delivery country is required. New delivery notes ship to the delivery address, and a new quotation starts with the delivery country of the customer. Invoices and the address printed on quotations keep the main address.

A customer can be **blocked**, with an optional reason. A blocked customer gets no new quotations, no new orders (also not from a quotation made earlier or from an order import), until you unblock it. Existing quotations and orders stay visible, deliveries and invoicing go on, and the customer keeps its portal access. Blocking is not the same as unticking **Active**. The block counts in every company, because customers are shared.

**Website**, **mobile** and **fax** are plain text.

These fields can be set through the import (see [[Import-Entity-Reference]]) and the API. The screens for them follow.

## How do I check a VAT number?

1. Type the number in the **VAT number** field, including the country letters.
2. After a moment, TradoCraft checks it by itself and shows one of these messages:
   - "The format and check digits are right. This does not show that the number is registered."
   - "The format is right. This country's check digits are not verified here."
   - "The check digits do not match: please check for a typo."
   - "This is not shaped like a VAT number of this country."
   - "Not an EU VAT number, so it is not checked."
3. To ask the official EU register, click the **Look up in VIES** button next to the field.
4. You will see "Registered and active in VIES", or "VIES does not know this number". When the register returns a name and address, empty fields are filled in ("Empty fields filled in from VIES").

If VIES cannot answer you see "VIES could not answer ... Fill in the details by hand". If your administrator switched the lookup off you see "The VIES lookup is switched off on this server".

## How do I spot duplicate customers?

When you type a VAT number that another customer already uses, the field shows "Also used by:" and the names of those customers (inactive ones are marked "(inactive)"). This is a warning only. You can still save, because branches or related companies can legitimately share a number. Open the other customer and check before you create a second one.

## How do I add a contact person?

1. Open the customer.
2. Click **Contacts**. You see the existing people, or "No contacts yet."
3. Click **New contact**.
4. Fill in **First name**, **Last name**, **Title**, **Job title**.
5. Under **E-mail addresses (the first is primary)** add one or more addresses. Under **Phone numbers** add numbers with the country code (click **Add phone number** for more).
6. Choose the contact's **Language**. The default is "Same as company". Choose **Form of address**: "Formal (Dear Mr. Smith)" or "Informal (Hi Sam)". A **Greeting** preview shows what the e-mails will say.
7. Click **Save**.

When someone leaves the company, edit the contact and untick **Active**. The contact is then marked "No longer active (left the company)" and is hidden unless you tick **Show inactive**.

Tips:

- The first e-mail address is the one TradoCraft uses.
- Under the customer you also find **Customer equipment** (units installed at the customer), **Closed days** (when the customer is closed: add a closure with **Add closure** and a reason) and **Product rebates** (rebates for one product or a product family).

## How do I follow a sales opportunity?

An opportunity is a possible sale that you are working on.

### As a board

1. Open **Sales > Opportunities**. Choose **Board** (the other choice is **List**).
2. You see one column for each stage, in this order: **lead**, **qualified**, **proposal**, **negotiation**, **won**, **lost**. Each card is one opportunity.
3. Drag a card to another column to change its stage. You can also use the card's menu, **Move to...**.
4. Click a card to open it.

What happens when you move a card:

- The probability is reset to the usual percentage of the new stage. The card shows it.
- To move a card to **lost**, you must give a **Reason**. If you leave it empty, the card goes back with the message "Moved back: a reason is needed to mark an opportunity as lost."
- You cannot create a new opportunity straight into **won** or **lost**.

Click the **+** at the top of a column to create an opportunity in that stage. Use **Open only** and **Search** to narrow the cards.

### How do I create an opportunity?

1. Click **New opportunity**.
2. Fill in **Title**, **Customer**, **Expected value (EUR)**, **Probability %**, the expected close date and **Notes**.
3. Click **Save**.

### How do I make a quotation from an opportunity?

Open the opportunity and click **New quotation**. The opportunity then lists its quotations. See [[Quotations-and-Orders]].

Opportunities also have a **Chatter** panel for notes and follow-up activities.

## How do I send a mailing to my customers (mail merge)?

Use it to send a prepared PDF, such as a technical memo, to many customers at once, each in their own language. You need the right to edit customers and to read the knowledge base.

1. Open **Master data > Customers** and click **Mail merge**.
2. Under **Documents**, choose the document from the library. Choose the **Published revision**. If you see "No published PDFs found", ask the person who keeps the library (see below).
3. Pick a **Language** and fill in **Subject** and **Message** for it. Repeat for every language your customers use. In both fields you can write `{{customer.name}}` and `{{contact.name}}`; they are replaced for each customer.
4. Click **Save and preview**. The **Audience preview** lists the customers who will get the mail, grouped by language, with the subject and message as they will be sent.
5. Check the list. A customer is left out and shown with a problem when:
   - several contacts exist and none is chosen: use **Select a contact**,
   - there is "Missing email address",
   - there is "Missing subject or message translation" for the customer's language,
   - there is "Missing PDF in this language",
   - there is a "Duplicate email address" (two rows would go to the same address),
   - the address is "Unsubscribed from mailings".
6. Click **Confirm mailing**. TradoCraft asks "Queue one email for each of the N eligible recipients in this preview?". Click **Queue mailing**.
7. Mails are sent in the background. Look at **Delivery history** and click **Refresh status**. The state of each mail is **Queued**, **Sent** or **Failed**.

If you change anything after the preview, it says "Save to refresh the preview." Save and preview again before you confirm. If the people on the list changed since you looked (for example someone unsubscribed), the mailing is refused until you review it again.

Tips:

- Customers are mailed unless they objected. Every mail ends with an unsubscribe link in the recipient's language.
- Your administrator must have filled in the portal web address of the company, or confirming is refused with a message.
- Your test or training environment does not send real mail.

### Opt-out and unsubscribe

- When someone clicks the unsubscribe link, their address is added to the list of unsubscribed addresses automatically. They get no more mailings from your company.
- To add or remove an address yourself, click **Unsubscribed addresses** on the mail merge page. The list says how each address got there: "Via the unsubscribe link" or "Added by {name}". Add an address when someone asks not to be mailed. Remove it only when they ask to receive mailings again.

## How do I use the document library?

The library holds finished PDFs, such as technical memos and product presentations, often one per language. They can be sent in a mailing and attached to ticket replies (see [[Helpdesk-Daily-Work]]).

1. Open **Service > Knowledge base**, then click **Documents**.
2. Search the list. Each document shows its PDFs by language and revision. A PDF that is not yet public is marked **Draft**.
3. Click **Download PDF** or **Preview PDF** to read one.

If you maintain the library (you need library administration rights):

1. Click **New document**. Give it a **Document title**, choose the kind (**Technical memo** or **Product presentation**), and fill in **Keywords** and **Product codes** (comma separated).
2. Click **Upload PDF** for each language.
3. Click **Publish revision** when the set is ready. Published files never change. To correct one, upload the new PDF: this starts a new draft revision that begins as a copy of the published one. Publish it when ready.
4. Tick **Allow in customer replies** on a revision to let helpdesk agents attach it to replies.
