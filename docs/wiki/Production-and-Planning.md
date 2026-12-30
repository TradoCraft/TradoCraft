# Production and planning

This page is for production planners and workshop staff. It covers production orders, work centres and operations, finishing a job, and the two planning boards: one for field jobs and one for work centres. Back to the [[User-Guide]]. Field jobs themselves are in [[Field-Service]]; what to buy or build is in [[Purchasing-and-Inventory]] (planning proposals).

How it fits together: when a customer confirms an order (see [[Quotations-and-Orders]]), the manufactured lines must be **released** to production. A **production order** is then made for each line, the components are reserved from stock, the work is done in **operations** on **work centres**, and finishing the production order puts the finished goods in stock.

## Production orders

### Production order statuses

| Status | Meaning |
|---|---|
| released | Created and waiting. Components are reserved. |
| in progress | Work has started. |
| completed | Finished. The output is in stock. |
| cancelled | Cancelled. |

The status of the sales order follows by itself: **in planning** or **planned** while orders are released, **in production** once one has started, and **ready for shipping** when all are completed. The order then shows the **Promised** date.

### How do I find a production order?

1. Open **Operations > Production**.
2. Choose **My divisions** (the default for workshop staff) or **All divisions**. A division is a team the work is queued for. You can also filter by **Division** and by status (**All statuses**).
3. Click an order to open it.

If you see "No orders in your divisions. Orders without a division are included.", click **Show all divisions**.

### How do I release work to production?

1. On the **Production** page click **To release**. You see the manufactured lines of confirmed orders that do not yet have a production order, most urgent first. If everything is covered you see "Nothing to release: every manufactured line is covered by production orders."
2. Click **Release to production** on a line.
3. A production order is created. You see "Released to production".

When a release explodes the bill of materials one level, each component is **Required** (quantity times the order quantity, plus the scrap allowance). Each component is **Reserved** from stock if the full quantity is there. A component that is not fully available is marked "short of stock".

Tips:

- If a component is itself a subassembly that is short, click **Build it** next to it to make a subassembly production order. Orders made this way show "Subassembly of {number}", and the parent lists them under **Subassembly orders**.
- Tick **Also release the subassemblies that stock does not cover** to do that for all of them in one go.
- The production order remembers the BOM revision at release ("BOM revision N"). Later changes to the BOM do not change an open order.
- To make something for stock rather than for an order, click **Build for stock**, choose the **Product** and **Quantity** and click **Release to production**.

### The production order screen

The screen shows the product, quantity, division, **Planned ready** date, and:

- **Components**: for each component the **Required**, **Reserved** and, when done, **Consumed** quantities.
- **Operations**: the steps of the job (see below).
- A warning **Behind schedule** ("the last operation is planned for {date}, after the planned-ready date"). Click **Use {date} as planned-ready date** to accept the later date, or reschedule.

If a component was short when you released, click **Reserve again** once stock has arrived.

### How do I start a production order?

Open the order (status **released**) and click **Start**. The status becomes **in progress**.

### How do I finish (complete) a production order?

1. Open the order and click **Complete**.
2. Enter the **Quantity built**. You can complete less than ordered: the order then closes with the shortfall visible, and another production order must cover the rest.
3. Check the **Components**: the **Consumed** quantities are filled in from what was reserved. Change them if you used more or less. Enter **Scrap** if material was wasted. If you took extra stock beyond the reservation, choose where from in **Extra stock taken from**.
4. Under **Output**, choose **Put into** (the stock location of the finished goods). For a lot-tracked product enter the **Lot number** and **Expiry date**. For a serial-tracked product enter the **Serial numbers, one per line** (exactly as many as you built). If a component is serial-tracked, choose its serial numbers under **Choose serial numbers**.
5. If operations are still open you see "N operations are still open. Fill in the minutes worked to finish them; leave the field empty to skip one." Fill in the **Minutes worked** (a whole number) for each, or leave it empty to skip.
6. Confirm. You see "Production order completed".

The components are used up (backflushed), the finished goods are in stock, and the reservation that was left is released.

### How do I cancel a production order?

Click **Cancel production order** and give the **Reason for cancelling**. This frees the reserved components. If the sales order was cancelled you see "The sales order was cancelled. Cancel this production order to free its components." A sales order can only be cancelled when none of its production orders is open.

## Operations

An operation is one step of the work on one work centre, such as cutting or assembling. They are listed in order on the production order screen. Each has a status: **Not started**, **in progress**, **Done** or **Skipped**, plus the **Planned** dates and, when done, **Worked** minutes and "by {name}".

Use the buttons on an operation:

- **Start operation** (only on a not-started operation).
- **Finish operation**: enter the **Minutes worked**.
- **Reopen operation**: bring a finished or skipped one back.
- **Find a free slot**: see the first free days and move the operation there (see below).
- **Move operation**: change its planned dates (see the work-centre board below).
- **Schedule again** places the operations that have not started again.

You need the right to run production for these buttons.

## Work centres

A work centre is a machine, a bench or a group of them where operations run.

### How do I add or change a work centre?

1. Open **Operations > Production** and click the **Work centres** button (the factory icon). You see "No work centres yet. Add the machines and benches your operations run on." until you add one.
2. Click **Add work centre**. Fill in the **Code** and **Name**, the **Division**, the **Capacity (units working at once)** and the **Cost per hour**.
3. Under **Working hours** click **Add block** to enter the hours. Without any, "No hours of its own: Monday to Friday 08:00-12:00 and 13:00-17:00." applies.
4. Under **Closures** click **Add closure** for a day or period the centre does not work. Choose the **Kind**: **Holiday**, **Maintenance** or **Other**, or **Whole plant** for the entire factory.
5. Click **Save**.

Each work centre shows "N open operations". Adding and changing work centres and their hours needs the production administration right; planners with write rights can add closures.

### Divisions

Administrators keep the divisions (teams) under **Production > Divisions**. A division has **Members**. A product can have a default division.

## Seeing the load

### The capacity page

On **Operations > Production** click the **Capacity** button. It shows, for each work centre and day, the load of the open operations against what the centre can work. Red means **Overloaded**. Use **Earlier**, **Today** and **Later** to move through time. Click **Work-centre board** to plan.

### The work-centre board

1. Open the capacity page and click **Work-centre board**.
2. Each row is a work centre, with a badge such as "80% loaded". Days that are closed or overloaded are shaded. **Late operations** lists operations that are behind ("Nothing is late." if none).
3. Drag an operation to another day or another work centre. While you drag, TradoCraft checks the move ("Checking...", then "No conflicts." or the problems).
4. Drop it. If there are problems you see "Move with conflicts?" and the list of errors. Click **Move anyway** to force it, or cancel.

What the board checks:

- The work centre must be active.
- An operation that has started or finished cannot be moved: "This operation cannot be moved".
- The first and last day must be working days (not a closure or day off).
- A day must not be overloaded.
- It must not start before the previous operation ends. It should not end after the next operation starts, or after the planned-ready date (these two are warnings).

#### Where is there room for an operation?

Click **Find a free slot** (the magnifying glass) on a late operation, in the order of work of a work centre, or on an operation of a production order. You see the first free days on its own work centre and on the other active ones of the same division; what is done first is at the top. TradoCraft counts the work that is planned there and the work that is late, and does not go before the previous operation or before the subassemblies are ready. Choose another day under **Not before** to search from then on. Check that the work centre can do the job, then click **Move here**. A text under the days is a warning, for example that it would end after the planned-ready date.

#### In which order is the work of a day done?

Click the numbered list next to a work centre and choose the day. Drag the operations into the order in which they are to be done; it is kept at once, and the board shows them from top to bottom in that order. Work that was started, or goes on from an earlier day, comes first and stays there. The operations of one production order stay in the order of its routing. An operation that you move to another day or work centre joins the end there.

Everybody who sees production sees the order. Only planners change it.

After a move you see "Operation moved." Use **Previous**, **Today** and **Next** to change the period.

## Field jobs planning board

The **Planning** board is for field jobs: it shows technicians on a calendar so that you can give each job to a free, skilled technician. Open it with **Operations > Planning**. See [[Field-Service]] for the jobs themselves.

### How do I read the board?

- Each row is a technician (users with the technician role). If you see "No technicians to show. Give users the technician role.", ask your administrator.
- Switch between **Day** and **Week**. Use **Previous**, **Today** and **Next** to move.
- Use the **Skill** filter (**All skills**) to show only technicians with a skill.
- The panel **To plan (N)** lists jobs that have no technician or no appointment, most urgent first. If there is nothing: "Nothing left to plan."

### How do I schedule a job?

1. In **To plan**, click **Plan** next to a job. A window **Schedule {number}** opens. (You can also drag a job onto a technician's row: press and hold, then drag.)
2. Choose the **Technicians**, and the **Start** and **End** times. The **Required skills** of the job are shown.
3. To find a time, click **Show suggestions**. The **Suggestions** lists free slots, and notes "N skill(s) missing" if a technician lacks one. If there is none: "No free slot found in the next two weeks."
4. TradoCraft checks while you work: "Checking..." then "No conflicts.", or the conflicts:
   - "{name} has another job at that time (travel time included)."
   - "{name} is absent."
   - "{name} is outside working hours."
   - "{name} lacks the skill {skill}."
   - "The job runs past midnight."
5. Click **Save**. You see "Job scheduled." If there are conflicts you are asked "Schedule with conflicts?" and can choose **Schedule anyway**.

The travel time kept free between two jobs on one day is a fixed number of minutes set in the planning settings, not a route calculation.

### Planning settings

Administrators open **Planning settings** (button on the board) to set the **Default job length (minutes)**, **Travel time between jobs (minutes)**, the **Time zone**, the **Working hours** (a company default, with **Add block**), **Absences** (**Add absence**: vacation, sick, training or other) and the **Skills** of each technician (**Add skill**, levels 1 to 3). See [[Administrator-Guide]].

Not documented yet: the cost roll-up of a production order (planned and actual cost) is not described in this guide.
