# Fixed assets

Keep a list of what your company uses for years, such as machines, cars and computers, and spread the cost over that time. Back to the [[User-Guide]].

This works when your company keeps its ledger in TradoCraft (see [[Bookkeeping]]). You need the permission `accounting.read` to look, `accounting.write` to add assets and `accounting.post` to activate and depreciate them ([[Users-Roles-and-Modules]]).

## Before you start

Someone with the permission `accounting.admin` adds the categories: open **Accounting > Fixed assets > Asset categories**. A category has three accounts (what the assets cost, what was depreciated, and the expense), two more for the profit or loss when you sell something, a method and a useful life. Ask your accountant which ones to use.

## How do I add an asset?

From a supplier invoice:

1. Open the approved invoice and press **Create asset** on the line.
2. Pick the category. For several of the same thing you can choose **One asset per unit**.

The invoice has to be in the ledger. Lines of a purchase order have no button, because those goods go into stock.

An invoice with assets cannot be disputed: first undo the months that are posted, take the assets back to draft and delete them (see "I made a mistake"). A credit note that you approve after you made the asset does not lower its value: correct the asset yourself in the same way. Is everything credited, then delete the asset.

By hand: open **Accounting > Fixed assets** and press **New asset**. Under **Bought on account**, pick the account the purchase was booked on. Leave it empty when the value is on the asset account already.

The asset is a draft. Check it, then press **Activate**. Its value and start date cannot change after that.

## The asset comes from another program

Fill in **Depreciated earlier, outside TradoCraft** and until when. TradoCraft goes on from the month after. It makes no entry for the earlier part: that belongs in your opening balances.

## How do I post the depreciation?

1. Press **Depreciation** on the page **Fixed assets**.
2. Pick the month to go up to. You see what is due per asset.
3. Press **Post**. Every asset gets one entry per month.

If a month is closed, its depreciation is booked in the next month that is open.

To have this done for you, turn on **Post every month automatically**. You need `accounting.admin` and `accounting.post` for that. The entries are made in your name when a month is over.

## I made a mistake

- **The useful life or the method is wrong**: press **Edit**. The change counts for the months that are not posted yet.
- **A month should not have been posted**: press **Undo last month** on the asset. Repeat it for the months before.
- **The value or the start date is wrong**: undo all months, press **Back to draft**, correct the asset and activate it again.

An entry of an asset cannot be reversed from the entry itself.

## I sold an asset or threw it away

1. For a sale, make the customer invoice first, as for any other sale.
2. Open the asset and press **Sell or dispose of**.
3. Fill in the day it left. For a sale, also fill in the price without VAT and the account the sale is booked on, usually the revenue account of that invoice.
4. Check the profit or loss, then press **Post**.

Is the month it left in closed already? Fill in a later day under **Another date for the entry**. The disposal is booked on that day.

TradoCraft first posts the depreciation up to that day. Then it takes the asset out of your books with the profit or loss.

The category needs an account for profits and one for losses. Someone with `accounting.admin` fills them in under **Asset categories**.

Did you make a mistake? Press **Undo disposal** on the asset. It is active again after that.

You cannot sell or dispose of a part of an asset yet.

An asset keeps its cost centre or project when that is closed later: it is still depreciated, and you can still sell it. For another asset you can no longer choose the closed one.

## I need the depreciation table for my accountant

Open **Accounting > Financial reports**, choose **Depreciation table** and the year, and press **PDF**, **Excel** or **CSV**. It has every asset with its cost, its depreciation and its book value at the end.

If a note at the end of the table says that an account differs from the ledger, something was booked on that account without the asset, or the other way around. Show it to your accountant.
