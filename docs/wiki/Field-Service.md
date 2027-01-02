# Field service

This page is for field technicians, dispatchers and workshop staff. It covers service jobs at the customer's site, what you record on a job, maintenance contracts and their visits, working without a connection, and repairs that come into the workshop. Back to the [[User-Guide]]. Planning who does which job is in [[Production-and-Planning]].

## Jobs

### Job statuses

| Status | Meaning |
|---|---|
| Planned | Created, and perhaps scheduled |
| In progress | The technician has started |
| Completed | Finished |
| Cancelled | Cancelled |

### How do I find my jobs?

1. Open **Service > Jobs**.
2. Technicians see **My jobs**: only the jobs assigned to them. If there are none you see "No jobs assigned to you." Planners see all jobs.
3. Planners can switch **Active only** off to see finished jobs too, and filter on **All**, **Nobody assigned** or **My jobs**.
4. Each row shows the job, for planners who is assigned ("Nobody assigned" if no one), when it is scheduled ("Not scheduled" if no time yet) and the task progress ("2 of 5 done").
5. Click a job to open it.

### How do I create a job?

You need the right to plan jobs.

1. In **Service > Jobs** click **New job**.
2. Fill in **Title**, **Customer**, **Priority**, **Category** and **Instructions** for the technician.
3. Under **Where to go** fill in **Site name**, **Street and number**, **Postal code** and **City**. Add the **Person on site**.
4. Choose the **Technicians**, and the **Start** and **End** times. You can leave a job "Not scheduled" and plan it on the planning board (see [[Production-and-Planning]]).
5. Type the checklist under **Tasks**, one task per line. After the job is made, tasks are added on the job itself.
6. Save.

Open a job and click **Edit job** to change it, or **Cancel job** to cancel it (you are asked for notes).

### How do I do a job?

On the job screen, from top to bottom:

1. **Navigate** helps you find the address.
2. **Start job** when you begin. The job is now **In progress**.
3. Work through the **Tasks**: tick each one when it is done. "N of M done" counts them.
4. **Log work** to record your time: choose **Work** or **Travel**, and fill in **From** and **Until**. The page shows "Work ... Travel ..." totals under **Time registered**.
5. Under **Parts used** click **Add part**. Pick a product or type a description (**Pick a product or type a description**), enter the **Quantity**, and tick **Billable** if the customer pays for it. "No parts recorded" means none yet. This records the part only: it does not take it out of stock. Book that separately with **Issue** (see [[Purchasing-and-Inventory]]).
6. Add **Photos** of the work.
7. Under **Equipment** you can link the installed units you worked on (**Add equipment**). Each unit shows "In warranty ... until {date}", "Warranty expired" or "Unknown" (see [How do I set the warranty of a unit?](#how-do-i-set-the-warranty-of-a-unit)). A unit must belong to the job's customer. If the customer has no units you see "This customer has no installed units".
8. Get the **Customer signature** (see below).
9. Click **Complete job**. Write **What was done (and anything left open)**. If some tasks are not ticked, the window shows how many ("N of M done") as a warning. Click **Complete job** again.

If you added the wrong things to a finished job, a planner can click **Reopen job**.

### How do I set the warranty of a unit?

1. Open the customer and click **Customer equipment**. You see the customer's installed units, with the jobs done on each.
2. Click **Set warranty**, choose the date under **Warranty until** and **Save**. You need the right to change serial numbers.

### How do I get a signature?

The job must be started first.

1. Under **Customer signature** click **Capture signature**. You see "Not signed yet" until then.
2. Enter the **Name of the signer** and let the customer draw in the box that says **Sign here**. Click **Clear** to start over. If you try to save an empty box you see "Draw a signature first".
3. Save. The job then says "Signed by {name} on {date}".

If the customer refuses, choose "The customer declined to sign" and give a **Reason**. The job then shows "Declined to sign: {reason}".

To sign again, click **Replace signature**. This is possible until the service report has been sent.

### The service report

When the job is completed you can make the document for the customer.

1. Click **View report (PDF)**. The report shows the customer and site, dates, technicians, the tasks and their results, work and travel totals, parts, equipment with warranty, what was done, up to six photos and the signature. It does not show the instructions, your notes on time entries, or the priority.
2. Click **Send report by e-mail**. The report goes to the contact's e-mail address, or the customer's main address. You see "The report will be sent". Later the job says "Sent to {address} on {date}".

A report on a job that is not completed has a draft watermark. If there is no e-mail address to send to, the action is refused.

## Maintenance contracts and visits

A maintenance contract describes recurring visits that TradoCraft turns into jobs for you.

### Contract statuses

**Draft**, **Active**, **Suspended** and **Ended**. Buttons on a contract: **Activate**, **Suspend**, **End contract**.

### How do I make a contract?

1. Open **Service > Jobs** and click **Contracts**. You see "No contracts" until you add one.
2. Click **New contract**. Choose the **Customer** and fill in a **Title** (both are required), the **Start date** and the **End date** (leave open for no end).
3. Fill in the targets **Response within (hours)** and **Resolution within (hours)**. They are for information, and the response target sets the priority of the jobs that are generated.
4. Tick **Renew automatically** if the contract should be extended by itself: by a year, when its end is 30 days away.
5. Choose the **Equipment** the contract covers.
6. Under **Visits** click **Add visit** for each recurring visit. Give it a **Title** (required: "Every visit needs a title"), **Instructions**, the **Checklist (one task per line)**, **Estimated minutes** and the technicians.
7. Choose the rhythm under **Interval**: **Every N weeks**, **Every N months** or **In chosen months**. Enter the **First due date** and **Create the job (days before)**.
8. Save, then click **Activate**.

The contract screen shows **Upcoming visits** ("Due {date}", "job created on {date}") or "No visits due", and **Jobs of this contract** with "N open jobs". The visits take place at the customer's own address; another site cannot be entered on the contract in the app. Change it on the job itself if needed. (A contract made through the API can have a site address of its own: its visits then go there, and the app keeps that address.) Visits are created as jobs by themselves, a number of days before they are due. Month steps are counted from the first due date and cut back to the end of the month (31 January, then 28 February).

## Working without a connection (technician offline queue)

In a cellar or on a building site there may be no signal. The app keeps working:

- You still see your job list and the jobs you opened. A banner says "Offline: data from {time}".
- What you do is saved on your device and sent later. This covers starting a job, ticking tasks, adding tasks, time entries, parts used, photos, the customer signature or a declined signature, and completing the job.
- You see "No connection: saved on this device, it will be sent when you are back online."

### How do I see what is waiting?

1. A banner shows "N changes waiting to sync" (and "N photos waiting to upload"). If something needs attention it says "N need your attention".
2. Click the banner. The window **Changes waiting to sync** lists every change: for example **Time entry**, **Part used**, **Photo**, **Customer signature**, **Complete job**.
3. Click **Sync now** to send them at once. When all is sent: "Everything is synced."

If the server refuses a change, the list shows "Last error: ..." and "Attempts: N". Typically "The server refused this change. The job may have been reassigned, cancelled or changed in the meantime." Choose **Try again**, **Reload** to get the current job, or **Discard** to drop the change ("Discard this change? It will not be sent to the server."). Very large photos or signatures say "Too large to keep offline. Connect to send it."

Tip: do not close or uninstall the app before everything has synced.

## Repairs

A repair is a customer's product that comes to the workshop.

### Repair statuses

| Status | Meaning |
|---|---|
| Announced | The customer said it is coming ("Announced, not received yet") |
| Received | The product arrived |
| In department queue | Routed to a workshop department |
| In progress | Being worked on |
| Waiting for customer | |
| Waiting for parts | |
| Completed | Repaired |
| Shipped back | On its way to the customer |
| Cancelled | |

### How do I register an incoming parcel and start a repair?

1. At the goods door, open **Service > Receiving** and click **Register parcel**. Fill in the **Carrier**, **Tracking number**, **Sender**, **Number of parcels**, the **Condition of the box** and, if it is damaged, a **Note on the condition**. You can set the **Customer (optional)** and a **Customer reference**, and **Add photo**. You see "Parcel {number} registered". The list **Registered parcels** shows all of them.
2. The repair team opens **Service > Repair intake**. It has three tabs: **To open** (parcels nobody has opened yet), **To process** (opened parcels that are not yet linked to a repair) and **To route** (repairs that still need a department).
3. In **To open**, click **Open parcel** and say what is in it (**What is in the parcel?**).
4. In **To process**, click **Match with a repair**. TradoCraft lists **Suggested repairs** with a score ("Score N") and a suggested customer. Choose the right repair and click **Match with a repair** again, then confirm ("Confirm match"). An announced repair is then marked as received. If the parcel's customer is not the repair's customer you must confirm ("Yes, it was sent by someone else"). If nothing matches ("No announced repair matches."), click **Create new repair** and fill in the **Customer**, **Product**, **Serial number** and **What is wrong**.
5. In **To route**, click **Route to department** (see below). Click **Close parcel** when you are done with a parcel (a note is required).

Is there no parcel? Open **Service > Repairs** and click **New repair**. Tick **Announced, not received yet** if the product still has to come.

Customers can also announce a repair themselves in the customer portal. It appears under **Repairs** with the status **Announced**, with what the customer wrote and the photos. When the parcel arrives TradoCraft can suggest it under **Suggested repairs**.

### How do I work on a repair?

1. Open **Service > Repairs**. Filter by status, or use **Not closed**.
2. If the repair is **Announced** and the product has arrived, click **Mark as received**.
3. Someone with routing rights clicks **Route to department** and adds a **Note for the department**. Only colleagues who belong to a department can work on its repairs.
4. The workshop clicks **Start work**. Record the **Diagnosis** and **What was found** under **Findings**.
5. Use **Waiting for customer** or **Waiting for parts** while you wait, and **Back into work** afterwards.
6. Click **Mark as completed** when it is fixed, then **Mark as shipped back** when it leaves.

Other buttons: **Cancel repair**, **Send back to triage** (a routed repair that went to the wrong department), **Link serial unit** (the repaired unit, if it has a serial number), and **Photos**.

### Warranty

The **Warranty** part checks the serial unit's warranty date against the day the product arrived ("Compared with the arrival date {date}"). If the product has not arrived yet it says "Not received yet: compared with today, so provisional." Click **Check warranty again** after you link a serial unit. If the product was misused, click **Mark warranty void (misuse)** and give a **Reason (required)**. The result then shows "Overridden to void by {name}...". You can remove that override again.

### Departments

Administrators create the workshop departments with the **Departments** button under **Service > Repairs** ("Repairs are routed to these departments. Only colleagues who belong to a department can work on its repairs.").

### How do I invoice a repair?

There is no button that makes an invoice from a repair. There is no list of parts on a repair either: write the parts in a note, and take them out of stock with **Issue** and the reason **Used in repair** (see [[Purchasing-and-Inventory]]).
