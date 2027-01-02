# Barcodes and scanning

This page is for everybody who works with a scanner in the warehouse. It covers the barcodes of products, which scanners work, where you can scan, and printing labels. Back to the [[User-Guide]]. What you do with the goods is in [[Purchasing-and-Inventory]]; picking and packing is in [[Quotations-and-Orders]].

## What can I scan?

| Code | What TradoCraft finds |
|---|---|
| A barcode of a product, or the product code | The product. A barcode for a box counts the pieces in the box |
| The code of a location | The location |
| A lot number or serial number | The lot or the unit |
| A GS1 code on a supplier's packaging | The product with its lot, expiry date, serial number and quantity, as far as the code holds them |
| The label of a package, or its SSCC | The package of a delivery note |

If a code stands for several things, for example the same lot number for two products, you see that and choose by hand. TradoCraft does not guess.

## Barcodes of a product

### How do I give a product a barcode?

1. Open the product and go to **Barcodes** on its form. You need the right to change products.
2. Scan or type the code under **Add a barcode**.
3. Choose the unit it stands for. With the unit of a box, one scan counts all the pieces in the box. The unit must be one of the units of the product.
4. Save the product.

- A product can have several barcodes. The first one for a single stock unit is its main barcode: that one is printed on labels and is in the product export.
- A barcode belongs to one product only, in all your companies together.
- A code of 8, 12, 13 or 14 digits is taken for an EAN, UPC or GTIN. Its last digit is checked, and the message says which digit it should be.
- On the web pages you can only change the main barcode. The other ones are kept.

### Which code does a location have?

Every location gets a code by itself: the code of the warehouse, a hyphen and the code of the location. You see it as **Code to scan** under **Operations > Stock > Warehouses**. It cannot be changed on the screen.

## Scanners

### Which scanners can I use?

- **The camera of a phone or tablet**, in the TradoCraft app. Click the scan button (**Scan with the camera**). In the dark, switch on **Light**.
- **A USB or Bluetooth scanner** that works as a keyboard. It must send Enter after every code.
- **An Android handheld** such as those of Zebra and Honeywell, as a keyboard or by sending its scans to the app (see the settings below).
- **No scanner?** Type the code in the **Scan** field and press Enter.

### Where can I scan?

- In the TradoCraft app: the windows **Receive**, **Issue** and **Transfer** of the stock, **Put away**, **Fill picking locations**, **Transfers between warehouses**, **Stock counts**, **Serial numbers** counts, pick lists and **Pack**.
- On the web pages: putting away, filling picking locations, transfers between warehouses, **Serial numbers** counts, picking and packing. In the other stock counts there you type the quantities.
- The window **Receive goods** of a purchase order has no scan field. Click in the field of the lot number or the serial numbers and scan: the code comes in as if you typed it. This suits plain codes, not GS1 codes, which hold more than the number.

### How do I scan during a stock count?

Scan the location first, then the goods. Every scan adds its quantity to the line of that product. If the product has no line at that location yet, a window opens to add it.

### My scanner does not work well. What can I set?

Open **Operations > Stock** and click **Scanner settings**. The settings are for this device only.

| Setting | When to change it |
|---|---|
| **Longest pause between two characters of a scan (ms)** | Make it larger if scans of a slow scanner are missed |
| **Shortest code** | Codes with fewer characters are not seen as a scan |
| **Character the scanner sends for the GS1 separator** | If the lot and the serial number in GS1 codes run into each other |
| **Intent action (Android handheld)** and **Intent extras with the code, separated by commas** | Only on Android, for a handheld that sends its scans to the app. They must be the same as in the scanner profile of the device |

## Labels

### How do I print labels?

Labels are made in the TradoCraft app.

- **For the locations of a warehouse**: open **Operations > Stock > Warehouses** and click **Print labels** next to the warehouse. You get a label for every active location.
- **For a product**: open its stock page and click **Print labels**.

Choose the **Label size**: one of the sizes for a label printer, or an A4 sheet with 3 × 8 labels. You get a PDF to print.

- There is no button yet for labels of lots and serial numbers. An integrator can make them through the API.
- Labels for packages are made when you pack, see [[Quotations-and-Orders]].
- Your company can have its own design, see [[Document-Templates]].
