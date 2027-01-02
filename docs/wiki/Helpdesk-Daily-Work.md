# Helpdesk: daily work

This page is for helpdesk agents. A **ticket** is one conversation with a customer (or between colleagues) about one question. Back to the [[User-Guide]]. Rules and settings such as teams, service levels and automation are explained in [[Helpdesk-Setup]].

Tickets arrive by e-mail, by phone (you log the call), through the customer portal, or you create them yourself.

## Ticket statuses

| Status | Meaning |
|---|---|
| new | Just arrived, nobody has looked yet |
| open | Being worked on |
| waiting for customer | You asked the customer something. The service-level clock stops. |
| waiting for colleague | You wait for someone inside the company |
| closed | Done |

## How do I find and open a ticket?

1. Open **Service > Helpdesk**.
2. Choose whose tickets to see: **My tickets**, **Unassigned**, or **All**. "My tickets" are those you own, plus unowned ones in a team you belong to.
3. The status list starts at **Not closed**. Change it to **All statuses** or to one status.
4. Use **Search** to find a ticket by subject or number.
5. Use the extra filters: **Unread**, **Watching**, **Escalated**, **Bundled tickets**, a team, a tag, or an SLA state (**Any SLA state**, **At risk**, **Breached**).
6. Click a row to open the ticket.

Each row shows the number, subject, status, priority, owner, team and the **SLA** indicator. A ticket can also show a checklist progress such as `2/5`, an **Escalated** badge, and an "unread" marker.

A ticket is **unread** for you when you are involved (you are the owner, in the team, or watching) and somebody else did something on it since you last looked.

## How do I create a ticket?

1. On the helpdesk list click **New ticket**.
2. Fill in **Subject** and **What was asked?**, and choose the **Customer (optional)** and the **Contact person**. You can also type a **Contact name** and **E-mail** for someone who is not yet in the system.
3. Choose **Priority**, **Category**, **Team** and **Language** (**Automatic** takes the language of the contact person or customer, otherwise that of your company; for an internal ticket without a customer it takes your own language first).
4. For a question between colleagues tick **Internal ticket**: "A question between colleagues; nothing is sent to the customer."
5. Click **Create**.

The categories are: question, lead, quote change, order confirmation, production question, service, complaint, other. The priorities are: low, normal, high, urgent.

## How do I log a phone call?

When the phone rings:

1. On the helpdesk list click **Who is calling?**.
2. Type the **Phone number** and click **Look up**. If the number is known you see the person (with a greeting suggestion) or the customer's main number. If not you see "Nobody found with this number."
3. Click **Log call** next to the right person, or **Unknown caller** if you cannot tell.
4. In the **Log call** window choose **Incoming call** or **Outgoing call**. Fill in the **Duration (minutes)**, optionally the customer, a **Subject**, a **Category**, and a summary of what was asked.
5. Click **Save**. A ticket is created, or the call is added to the ticket.

On an open ticket you can also click **Log call** to add a call to that ticket. You see "Call logged".

An outgoing call counts as a response to the customer. An incoming call reopens a ticket that waited for the customer or was closed.

## The ticket screen

The ticket shows the conversation (customer messages, your replies, internal notes, calls and events), and the **Ticket details** (customer, contact, owner, team, status, priority, category, language). You also see **Actions**, **Checklist**, **Time tracking**, **Linked tickets**, and the customer satisfaction rating when one exists. The calendar button at the top (**Plan meeting**) plans a meeting about the ticket: see [[Calendar]].

If the sender is not a customer yet, click **New customer** in **Ticket details**.

### How do I assign a ticket?

1. In **Ticket details** choose the **Owner** (the person) and the **Team** (the queue). A ticket has at most one of each.
2. Click **Save changes**.

An owner and a team can be set independently. **Unassigned** means no owner.

### How do I reply to the customer?

1. At the bottom of the ticket choose **Reply to customer** (not **Internal note**). Check **To**, **Cc** and **Subject**; you can change them.
2. Under the box you see "Write in {language}": the reply is in the language of the ticket (the customer's language).
3. Type the **Message**. You can insert a standard answer or an article (see below), and attach files.
4. Choose **Status afterwards**. For a reply it starts at **waiting for customer**; you can choose another status. For a note it starts at **Unchanged**.
5. Click **Send**. You see "Reply queued for sending".

Each reply shows whether it is "waiting to send", "sent" or "not sent". If it says "not sent", tell your administrator.

If a colleague is writing a reply to the same ticket you see "{name} is replying - coordinate before sending". If you send anyway, TradoCraft asks "Send anyway?" first.

### How do I write an internal note?

1. Choose **Internal note** instead of **Reply to customer**.
2. Type in the **Internal note** box. A lock icon reminds you: "Internal: never sent to the customer."
3. Click **Add note**. You see "Note added".

Internal notes are for colleagues only. The customer never sees them, or the files on them. Use a note to ask a colleague something, or to record what you found.

### How do I attach a file?

1. Click **Attach file** above the send button.
2. Choose images (JPEG, PNG, WebP) or PDF files, up to 12 MB each. A reply can carry up to ten files.
3. Send the reply or note. The files travel with it.

Click **Attach from Documents** to attach a PDF from the document library (see [[Customers-and-Contacts]]). Choose the PDF and its language. You see only PDFs that your company allowed in customer replies, and you see "No PDF in the ticket language. Choose an available language." when the language is missing.

### How do I use standard (prepared) answers?

A prepared answer is a reusable text for a question that comes up often, with one version per language.

1. In a reply or note click **Insert prepared answer**, then choose the answer. Or type `/` followed by the answer's code, as the hint says: "Type /code to insert an answer".
2. The text appears in your message. Placeholders such as the quotation number are filled in for this ticket.
3. Read it, edit it if you like, and send.

Tips:

- If the answer has no text in the ticket's language you see "No {ticketLanguage} text yet: the {usedLanguage} text was used. Translate it before sending." Translate before you send.
- Answers that match words in the subject are suggested first.
- To make or change answers, open **Prepared answers** on the helpdesk list. You need the right to write answers. Give each answer a **Code**, **Subject (optional)**, **Keywords**, a **Kind** (**Reply**, **Internal note**, **Hand-over** or **Notice**), optionally a **Team** and **Category**, and the **Text** per language. Click a placeholder to insert it.

### How do I insert a knowledge base article?

Click **Insert article** (only on a reply). Pick from the **Suggested articles** panel, or search. Internal articles can only have their text inserted, not a link ("This article is internal: only its text can be inserted."). See [[Knowledge-Base]].

### Writing tools

The message boxes check your spelling and grammar when your administrator has set that up.

- Click **Check spelling and grammar** to see suggestions, or switch **Live suggestions** on to see them while you type.
- Use **Editor language** to choose the language that is checked.
- Select text and click **Writing tools** to open it in an outside writing site. TradoCraft only copies the selected text; you paste it yourself if you want to share it.

If you see "No spelling or grammar suggestions", the text is fine.

### How do I change the status, or reopen a ticket?

- When you reply or note, use **Status afterwards**.
- Or change **Status** in **Ticket details** and click **Save changes**.
- To **reopen** a closed ticket, set the status back to **open**.
- If the customer writes again, a ticket that was **waiting for customer** or **closed** is reopened automatically.

Closing:

- If the team uses checklists, you may not close until every item is done: "Complete all checklist items before closing this ticket".
- Closing can send the customer a satisfaction survey, if your company switched that on. It cannot be taken back.

### Checklists

A checklist is a list of steps to tick off on a ticket.

1. In the **Checklist** part click **Add checklist item** and type the step, or click **Apply template** to add the steps of a ready-made list. Applying the same template twice changes nothing.
2. Tick a step when it is done. TradoCraft records who and when.
3. Drag steps to reorder them.

### Time, tags and satisfaction

- **Time tracking**: click **Log time**, enter **Minutes** and a **Note**, and tick **Billable** if it is billable. The part shows "Total ..., billable ...".
- **Tags**: add short free words to find tickets again.
- **Customer satisfaction** shows **Satisfied**, **Not satisfied** or "No rating yet".

## Links, bundles, merging and splitting

### How do I link tickets?

1. In **Linked tickets** click **Add link...**.
2. **Search tickets** and choose the other ticket.
3. Choose the relation:
   - **Related to the other ticket**.
   - **This ticket is a duplicate of the other** or **The other ticket is a duplicate of this one**.
   - **Join the bundle of the other ticket** or **Add the other ticket to this bundle**.
4. Click **Link**. Use **Remove link** to undo.

A **bundle** is a group of tickets about the same problem, with one parent. The parent shows "N of M still open".

### How do I answer a whole bundle at once?

1. Open the parent ticket and click **Update bundle...**.
2. Choose what to send to all tickets: **Reply to the customers**, **Internal note** or **Change status**. Write the text or choose the status.
3. Click **Preview**. You see for each ticket whether it **Will be updated**, is **Left out** or **Refused**, and the recipient of each reply. Nothing has changed yet.
4. Click **Apply to N tickets**. You see "N tickets updated."

To close a bundle parent, TradoCraft asks whether to **Close parent only**, or **Close parent and selected tickets** (with a preview of which child tickets can be closed).

### How do I merge two tickets?

Use this for duplicates of the same customer.

1. Open the ticket you want to get rid of and click **Merge into another ticket...**.
2. Choose the other ticket. (Only open tickets of the same customer are offered; otherwise "No other open ticket of this customer.")
3. Click **Merge**.

An internal ticket and a customer ticket cannot be merged. If the other ticket belongs to another contact person, set the same contact on both first.

All messages, files, tags and time entries move to the chosen ticket. This ticket is closed and points to the other ("Merged into {number}"). **This cannot be undone.** The merged ticket can no longer be answered or changed. A later e-mail with the old ticket number lands on the other ticket, if it comes from someone who has to do with that ticket.

### How do I split a ticket?

Use this when one ticket holds two questions.

1. Click **Split ticket...**.
2. Tick the messages that move to a new ticket for the same customer. You can type a **Subject of the new ticket (optional)**. At least one message must stay: "At least one message must stay in this ticket."
3. Click **Split**. You see "Created ticket {number}".

Files move with their messages. Splitting cannot be undone, but tickets can be merged again.

## Watching, escalating and handing over

### How do I watch a ticket?

Click **Watch** on the ticket. You then get an e-mail when the customer replies or the owner changes (at most one e-mail per ticket every ten minutes). Click **Stop watching** to stop. The **Watchers** list shows who follows the ticket; **Add watcher** adds a colleague. You become a watcher automatically when you create a ticket, own it, reply, write a note, hand it over or escalate it.

### How do I escalate a ticket?

Escalate when a ticket needs more attention.

1. Click **Escalate**.
2. Choose **Escalate to**: a **Colleague** or a **Team**. If you pick nobody, it goes to "Leads of the ticket's team".
3. Fill in the **Reason (required)**. Tick **Raise priority one step** if the ticket is more urgent.
4. Confirm. You see "Ticket escalated". The ticket gets an **Escalated** badge ("Escalated by {name}"), and the target gets an e-mail.

Escalating does not change the owner or the team. A closed ticket cannot be escalated.

### How do I hand a ticket over?

1. Click **Hand over**.
2. Choose the **New owner**. Add a **Comment for the new owner (optional)**. It is internal.
3. Confirm. You see "Ticket handed over". The new owner gets an e-mail with your comment. The team stays the same.

### Who is looking at the ticket?

The ticket shows "{names} is viewing this ticket" and "{names} is replying". "Seen by" tells which colleagues opened it and when. The activity timeline shows what happened, in order: created, assigned, handed over, escalated, status and priority changes, tags, merges and messages. Only colleagues see it. Customers never do.

## SLA indicators

The **SLA** badge shows the service-level targets of the ticket (service level agreement: how fast you promised to answer and solve it). It has two targets: **First response** and **Resolution**.

| You see | It means |
|---|---|
| On time / "{time} left" | The target is not due yet |
| At risk | Less than a quarter of the time is left |
| Breached / "{time} overdue" | The target has passed |
| Met | You reached it in time |
| No SLA | Internal tickets have no target |
| Clock stopped: waiting for the customer | The ticket waits for the customer. The clock is paused. |

Tips:

- Raising a ticket's priority recalculates the targets from the creation time. An old ticket can become breached at once.
- The time a ticket was closed does not count. A ticket that is reopened after weeks is not overdue because of that. Was it overdue when it was closed, then it still is.
- When a target runs out, the owner and team leads get an e-mail automatically.
- Your administrator sets the target times: see [[Helpdesk-Setup]].

## The ticket board

1. On the helpdesk list choose **Board** (the other choice is **List**).
2. You see one column per status: new, open, waiting for customer, waiting for colleague, closed. The **My tickets** / **Unassigned** / **All** filter and the search apply here too.
3. Drag a card to another column to change its status, or use the card's menu **Move to...**. Click the **+** on a column to create a ticket in that status.

A move is the same as changing the status on the ticket: automation rules, the SLA and the checklist rule all apply. Moving a card to **closed** asks "Close this ticket? Closing {number} can send the customer a satisfaction survey, which cannot be taken back." Click **Close ticket** to continue.

## Reports

On the helpdesk list click **Reports** to see how the helpdesk is doing: open tickets, tickets created and closed, **SLA compliance**, response times, satisfaction, top categories and logged time.

Choose the period, and if you like a team, an owner or a category. **Copy as CSV** copies the figures so that you can paste them in a spreadsheet. **Scheduled mails** sends a report by mail at a fixed time: see [[Reports-and-Scheduled-Mail]].

## Turning a ticket into sales or work

In the **Actions** part of a ticket you can click **Create lead**, **New quotation**, **Convert to order** and **Create repair**. The help text for converting says: "Does the customer want changes? Make a new revision of the quotation first, link it here, then convert." See [[Quotations-and-Orders]] and [[Field-Service]].

## When two people edit

TradoCraft merges what a colleague changed into your open ticket form. If you both changed the same field, a **Compare** button opens "Your changes and theirs": for each field choose **Mine** or the colleague's value and click **Apply**. Until you decide, your save would be refused rather than overwrite their work. See [[Getting-Started]].
