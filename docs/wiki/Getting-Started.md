# Getting started

This page shows you how to sign in, find your way around, and use the things every screen has in common: lists, forms, notes and what happens when a colleague edits the same record. Back to the [[User-Guide]].

## How do I sign in?

1. Open TradoCraft: the app on your computer or phone, or the web address your administrator gave you.
2. On the sign-in screen, click **Sign in with ...** (the name of your company's sign-in service). Your browser opens: sign in there. The app says "Continue in your browser. This window waits until you have signed in there." and goes on by itself. If no browser opened, click **Copy link** and open the link yourself.
3. After signing in you land on the **Overview**.

Tips:

- Your administrator decides how people sign in at your company. There can be more than one **Sign in with ...** button, or none. Without one (and always under "or") the screen offers **Access token**, or **Development user** with an **E-mail** field for a test server. Fill it in and click **Sign in**.
- The **Server** field holds the address of your company's TradoCraft. An access token is not sent over an unencrypted connection to another computer: use an address that starts with `https://`.
- If you see "Your sign-in has ended. Sign in again to continue.", sign in again the same way.
- If the screen says "This server has no company yet" and offers **Set up a new company**, nobody has set up the system yet. Tell your administrator.
- If you are signed in but see "Your account has no access to any section yet. Ask an administrator", your account has no role yet. See [[Users-Roles-and-Modules]].

> What you see in the browser belongs to your company's sign-in service and differs per company, so it is not described here. The **Sign in with ...** buttons are in the app for Windows, Linux and Android.

## How do I find my way around?

On a wide screen, a narrow bar at the left is the same on every screen: the **Overview**, search, the application switcher, the entries of the group you are in, and at the bottom the bell and the **Account** button. On a phone, search, the switcher, the bell and the **Account** button are in the top bar, and the entries of the group are in a bar at the bottom (the rest is under **More**).

### The application switcher and the menu

1. Click the **Switch application** button (a grid icon). A window titled **Applications** opens.
2. Click a group: **Sales**, **Service**, **Operations**, **Master data**, **Back office** or **Insight**.
3. The menu now shows the entries of that group. Click an entry to open it.

What is in each group:

| Group | Entries |
|---|---|
| Sales | Opportunities, Quotations, Configurator, Orders, Deliveries |
| Service | Helpdesk, Knowledge base, Repairs, Receiving, Repair intake, Jobs |
| Operations | Production, Shipping requests, Stock, Planning |
| Master data | Customers, Products, Price lists |
| Back office | Purchasing, Finance, Accounting |
| Insight | Reports, To-dos, Calendar, Administration |

You only see the groups and entries you may use. If everything you may use is in one group, there is no switcher. (On a narrow screen, the lighter web page at `/app/` has a **Menu** button that opens the menu instead of the bar at the bottom.)

Throughout this guide, a path such as **Sales > Quotations** means: switch to the **Sales** group, then click **Quotations**.

### Tabs

Records open in tabs above the page. The first tab is the **Overview**. If you close a tab that has changes you have not saved, TradoCraft asks "Unsaved changes. This tab has unsaved changes. Close it and discard them?".

### Search everything

1. Click the search button (its tooltip shows the shortcut), or press **Ctrl+K**.
2. Type in the box "Search records and sections". You can find customers, orders, tickets and more, and also jump to a section ("Go to").
3. Pick a result to open it.

If nothing matches you see "No results for ...".

### Notifications

The bell shows a number when something needs your attention. Click it to see the list, then click an entry to go there. It can show:

- overdue, open and due-today to-dos (see [[To-Do]]),
- new messages on records you follow, and activities that are due (see "Notes, followers and activities" below),
- for administrators: "The background worker is down". That means mail is neither sent nor fetched. Tell your administrator at once.

When there is nothing to see, the bell says "Nothing needs your attention".

### Your profile menu

Click the **Account** button (a person icon: bottom left on a wide screen, in the top bar on a phone). The menu has:

- **New to-do** (if you use to-dos),
- **Tutorial**,
- **Preferences**: change the keyboard shortcuts, and choose how often an open draft quotation is saved by itself (**Draft autosave**),
- **Environment**: shows which environment you work in, and lets you switch to another (see [[Environments-and-Testing]]),
- **Language**: **Device language**, or one of the available languages,
- **Theme**: **System**, **Light** or **Dark**,
- **Sign out**,
- **Sign out everywhere** (not for a development user): signs you out on every device and browser where you are signed in now,
  this one included, for example when you lost a laptop or phone. Sign in again where you want to
  go on working. A device that is still signed in at your organisation's sign-in page can get back
  in without a password, so also end your sessions there (your administrator knows how).

#### How do I change the language?

Profile menu > pick a language under **Language**. The screen changes at once. **Device language** follows your computer or phone. This changes only what you see; the language of a customer or a ticket is a separate setting on that record.

#### How do I switch to dark mode?

Profile menu > **Theme** > **Dark**. Choose **System** to follow your device, or **Light** to go back. (On the lighter web page at `/app/`, the top bar has a **Dark mode** / **Light mode** button instead.)

### Keyboard shortcuts

Press **Ctrl+/** to see all shortcuts. A few useful ones: **Ctrl+K** search, **Ctrl+S** save, **Esc** cancel or leave, **Alt+Shift+T** a new to-do (on a Mac **Ctrl+Shift+T**, and **Cmd** instead of **Ctrl** for the others). Hold **Alt** to see a letter on every button; press that letter to use the button.

## The Overview

Click **Overview** (first tab) to see cards with your work. Which cards you get depends on your rights:

- **Open tabs**: your open tabs. Click one to go to it.
- **To-dos**: a summary of your to-dos.
- **Helpdesk**: the latest open tickets (number and subject).
- **Quotations**: the latest quotations.
- **Purchasing**: the latest purchase orders.

Click an entry to open it, or the title of a card to open the full list.

## How do lists work?

Most screens start with a list: customers, quotations, tickets and so on.

### Search

Type in the **Search** box above the list. The list narrows as you type. Searching ignores accents.

### Sort

Click a column heading to sort by it. Click again for the opposite order, and a third time to remove the sorting. Hold **Shift** while clicking to add a second sort column (up to three). Not every column can be sorted.

### Choose and resize columns

On wide screens, the **Columns** menu lets you show or hide columns, and **Reset layout** puts everything back. Drag the edge of a heading to resize a column. Your choices are remembered for you.

### Filters

1. Open the **Filters** menu next to the search box.
2. At first every value is ticked, so nothing is filtered out. Untick what you do not want to see. To keep only one or two values, click **Deselect all** and tick those.
3. Each active filter shows as a chip next to the search box, for example "Status: Draft". Click the chip's remove button to drop it. **Clear filters** removes all of them.

Several values of one filter mean "or". Different filters mean "and". Filters exist on some lists only. For example, **Customers** can be filtered by **Status** (Active or inactive), **Quotations** by **Status**.

### Favourites (saved views)

A favourite saves your current search, filters and grouping under a name.

1. Set up the search and filters you use often.
2. Open the **Filters** menu > **Favourites** > **Save current view as favourite** and type a **Favourite name**.
3. Later, open the menu and click the favourite to apply it. The delete button next to it removes it.

Favourites belong to you and to the device you saved them on. The section is not shown on lists that do not support it.

### Group by

On lists that offer it (**Customers**, **Quotations**, **Products**), open the **Filters** menu and pick **Group by** > for example **Status**. The list then shows collapsed groups with a row count. Click a group to open it; **Load more** shows further rows. Choose **None** to go back to the plain list.

### Selecting several rows

On lists that allow it, tick the box at the start of a row, or **Select all loaded rows** in the header. Hold Shift to select a range. A bar shows "{count} selected" with the actions you can apply to all of them, and **Clear selection** to start over.

### Load more

Lists load in pages. Click **Load more** at the bottom to see more rows.

## How do forms work?

- Fill in the fields. Fields marked as required must be filled before you can save.
- Click **Save** (or press **Ctrl+S**). Some screens say **Save draft** or **Save changes**.
- Click **Cancel** to leave without saving.
- Phone numbers: include the country code, for example +32 475 12 34 56.
- Many records have a document language. Texts such as quotations and e-mails are produced in that language.

## Notes, followers and activities (chatter)

Customers, opportunities, quotations and orders have a **Chatter** panel. It is the shared notebook of the record. (Tickets have their own conversation: see [[Helpdesk-Daily-Work]].) Only colleagues see it. Customers never see it.

For a customer, open the customer through search (**Ctrl+K**) or through a link on a quotation or order: the window that opens from the **Customers** list has no Chatter.

### How do I write a note?

1. Open the record and find the **Chatter** panel.
2. Type in the box "Write a note...".
3. To add files, attach them to the note (up to 10).
4. Click **Post**.

You can **Edit** or **Delete** your own note for 15 minutes after you posted it. The panel also shows automatic entries, for example "Jo changed Status: draft → sent". Click **Show older** to read further back. If it cannot load, click **Retry**.

### How do I follow a record?

Click **Follow**. The button then says **Following** and the record shows how many followers it has. New messages on followed records appear in your notifications bell.

### How do I schedule an activity?

An activity is a reminder for yourself or a colleague, such as "call back on Friday", that everyone on the record can see.

1. In the **Activities** part of the panel, click **Schedule activity**.
2. Choose the kind: **To do**, **Call**, **E-mail** or **Meeting**.
3. Fill in **Summary**, **Assigned to**, **Due** and, if you wish, a **Note**.
4. Save it.

When it is done, click **Mark done**. You can add "What came of it?" (optional). Late activities are marked **Overdue**. To plan a real meeting with a time and guests, click **Plan meeting** in the same panel: see [[Calendar]].

## What if a colleague edits the same record?

TradoCraft does not lock records. Instead it tells you.

- **Live updates.** When a colleague saves a record you have open, you see "Updated by {name}. Reload to see the latest changes." Click **Reload** to see their changes.
- **Save refused.** If you try to save an older version, nothing is overwritten. You see "Someone else saved changes to this record. Reload to see their changes before saving again." Click **Reload**, check what changed, and make your edit again if needed.
- **Tickets are smarter.** On a ticket, the changes of a colleague are merged into your form. If you and a colleague changed the same field, a **Compare** button opens a window that shows your value and theirs for each field so you can pick one. You also see who is viewing the ticket and who is replying. See [[Helpdesk-Daily-Work]].

Tip: if your screen says someone else changed a record, always reload before you continue. It is the only way to see their work.

## Where do I get help?

- The **Tutorial** in the profile menu.
- The videos listed in the [[User-Guide]].
- Your administrator, and [[Troubleshooting]].
