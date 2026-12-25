# 0125 — Barcodes and scanning

**Status:** Accepted (implemented: phase WH1 of the accounting and warehouse plan)

**Context.** Warehouse work (receipts, transfers, counts, and later picking and packing) is done
with a scanner in hand. Until now a product had one optional `products.barcode`, locations had no
code to scan, nothing read the GS1 codes printed on supplier packaging, and every screen looked up
what it needed itself. The owner decided that both kinds of hardware are supported: phones and
tablets with their camera, and dedicated scanners (USB and Bluetooth scanners, and Android
handhelds such as Zebra and Honeywell devices).

**Decision.**

**1. Several barcodes per product (`inventory.product_barcodes`).** A product has any number of
barcodes, in order. Each may be tied to one of the product's own units (`inventory.product_uoms`):
the box barcode stands for a box of 12, through the factor of that unit; without a unit a barcode
is one stock unit. The first barcode without a unit is the product's *main* barcode (exported,
printed on labels). The table replaces `products.barcode`; the migration moves the existing
values (no installation was in use, so no compatibility column is kept).

- Products are master data shared by every company, and so are their barcodes: a code belongs to
  one product in the whole installation (unique index on `code`). There is no `company_id`, as on
  `products.products` and `inventory.product_uoms`.
- Every length of GTIN (EAN-8, UPC-A, EAN-13, GTIN-14) is also stored in its GTIN-14 form
  (`gtin14`, generated), unique as well: the GTIN read from a GS1 code is always 14 digits and must
  find the EAN-13 printed on the product, and `5412345678908` and `05412345678908` cannot belong
  to two products.
- A code of 8, 12, 13 or 14 digits entered by a person is taken for a GTIN and must have the right
  check digit; the message gives the expected digit. Other codes (internal codes) are accepted as
  they are, in printable ASCII (what Code 128 prints), at most 100 characters.
- The unit is checked at commit (a deferrable foreign key on `(product_id, uom_code)`), so the
  units of a product can still be replaced as a whole. Removing a unit that a barcode uses is a
  conflict that names the barcode. When the stock unit changes to a unit a barcode is for, that
  barcode loses its unit (it now names the stock unit).
- API: `Product.barcodes` (code and unit) replaces `Product.barcode`; `ProductInput.barcodes`
  replaces the whole list when given and leaves it alone when omitted. The stock lists search all
  barcodes and `ProductStock.barcodes` lists them.
- Import and export (ADRs 0029 and 0067): the products file keeps its `barcode` column, which is
  the main barcode. A value replaces it (or puts it first), a blank removes it; the other barcodes
  stay. A blank is refused when the product has several barcodes without a unit, since it would
  remove one of them only. An entity of its own for product barcodes is left for later.

**2. A code on every location.** `inventory.locations.barcode` is unique per company without
regard to case. It defaults to `<warehouse code>-<location code>` (a trigger, with `-2`, `-3`
added when taken), can be set when creating or updating a location, and an update without it
keeps it. Virtual locations have none. A location code is printable ASCII, like a barcode; the
default replaces other characters with `-`.

**3. GS1 in `core` (`tradocraft_core::gs1`).** Check digits of GTINs and SSCCs, and element strings
of GS1-128, GS1 DataMatrix and GS1 QR codes:

- raw, with the group separator (ASCII 29) after variable-length elements, with or without a
  symbology identifier (`]C1`, `]d2`, `]Q3`, `]e0`) or a leading separator; and the human-readable
  form with the AIs in parentheses;
- the AIs a warehouse meets, with their lengths: 00 (SSCC), 01 and 02 (GTIN), 10 (lot), 11 to 17
  (dates; 17 expiry, day `00` is the end of the month, the century chosen as GS1 prescribes), 20,
  21 (serial), 22, 240, 241, 242, 250, 251, 254, 30 and 37 (counts), 310n to 369n (measures),
  400 to 403, 410 to 417, 420 to 426, 7003, 7006, 8004, 8020 and 90 to 99 (90 up to 30 characters, 91 to 99 up to 90). An unknown AI cannot be
  read (its length is unknown) and is an error;
- the data checked: lengths, digits, the GS1 character set, check digits of GTINs and SSCCs,
  dates.

A code is read as an element string only when it carries a symbology identifier or a separator,
is written with parentheses, or is longer than a GTIN, starts with AI 00, 01 or 02 with a valid
check digit and reads completely. A plain EAN-13 or an internal code is never taken for one.

**4. One endpoint: `GET /inventory/scan?code=`.** It says what a code is, for the user's company
and permissions, as a list of matches (`kind`, `id`, a label and the fields of that kind):

- `product`, by barcode (exactly, by GTIN-14, then case-insensitively) or else by product code,
  with the unit of the barcode and `quantity`, the stock units one scan stands for (the unit's
  factor, times the count of a GS1 code);
- `location` by its code; `lot` by lot number (several products can share one); `serial_unit` by
  serial number, with the location it is in;
- `delivery_note` (with `delivery.read`), `purchase_order` and `goods_receipt` (with
  `purchasing.read`) by number.

A GS1 code resolves to its parts (`gs1`: elements, SSCC, GTIN, lot, expiry, serial, count) and one
product match: the product of the GTIN (or of AI 240, the product code, see 6), with the lot
(`lot_id` when it is known; otherwise only the number and expiry, so a receipt can create it) and
the serial unit. What could not be understood is in `problem` (a GTIN no product has, a wrong
check digit); the code is then also looked up as a plain code. The endpoint needs any of
`inventory.read`, `delivery.read`, `purchasing.read`; products, locations, lots and serial units are
only returned with `inventory.read`, and a serial unit that was never in a stock move only with
`serials.read` as well. A screen takes the kind it expects from the list and says
clearly when the code is something else; it never guesses between two matches of its kind.

**5. Labels (`POST /inventory/labels`).** A PDF of labels for locations, lots, serial units and
products, each item with a number of copies (at most 1,000 labels), made with the Typst template
`labels` (ADR 0009; a company can have its own source, ADR 0116). Sizes: `62x29`, `57x32`,
`100x50` and `100x150` mm, one label per page for label printers, and `a4`, a sheet of 3 × 8 labels
of 70 × 37 mm. The texts come from the document labels (ADR 0101).

**6. Symbols on labels.** Every label carries a Code 128 symbol, because every scanner reads it:
laser handhelds, imagers and phone cameras. The encoder is in `tradocraft_documents::code128`
(code sets B and C, FNC1 for GS1-128); the template draws the bars from the widths it is given,
so no Typst package or download is needed. A location label holds its code. A lot or serial unit
label holds a GS1-128 code: the product's GTIN (AI 01) when its main barcode is one, else its
product code (AI 240), with the expiry (17) and lot (10), or the serial number (21); so one scan
names the product and the lot or unit. When that cannot be a GS1 code (a space in the product
code, a number longer than GS1 allows) the label holds the plain number. A product label holds
`(01)` and the GTIN, or the main barcode, or else the product code as a GS1-128 code with AI 240,
so that a scan finds the product even when its code is another product's barcode. The module width is fitted to the label
(at most 0.5 mm) with quiet zones of 10 modules. DataMatrix symbols are not printed yet: no
current flow needs the smaller symbol, and 1D-only scanners could not read it.

**7. Flutter: one scan stream.** `ScanService` passes every scan on as a `ScanEvent` (the code and
its source); screens never depend on where it came from. The newest registered handler (the
dialog on top, else the screen) receives a scan, so a dialog takes the scans from the page under
it. Sources:

- *Camera* (`mobile_scanner`) on Android and iOS, opened from a scan button that is only shown
  where there is a camera; GS1 codes keep their group separators.
- *Keyboard wedge* for USB and Bluetooth scanners on desktop and web, and Android handhelds set to
  keyboard output: a burst of characters faster than a person types (by default at most 50 ms
  between keys, at least 4 characters) ended by Enter or Tab is a scan. The listener sits on the
  hardware keyboard and catches scans while no text field has the focus; in a text field a scan is
  typed like any keyboard input (the barcode field of a product takes it as it is), and a
  `ScanField` hands what it receives (scanned or typed, ended by Enter) to the stream. `Ctrl+]`, or
  a character set per device that the scanner sends instead, gives the group separator.
- *Broadcast intents* on Android handhelds (Zebra DataWedge, Honeywell and similar): a platform
  channel registers a receiver for a configurable intent action (default `be.tradocraft.SCAN`, set
  as the intent output of the scanner profile, delivered as a broadcast) and reads the first extra
  present of a configurable list (defaults: DataWedge's `com.symbol.datawedge.data_string`,
  Honeywell's `com.honeywell.decode.intent.extra.DATA_STRING`, `data`), and passes the scan to the
  same stream whatever has the focus.

A shared `ScanField` (a text field with a camera button where there is a camera) gives a sound and
a vibration on a scan and a clear error when the scanned code does not fit the screen. Codes are
resolved through `ScanRepository` (ADR 0078). The product form edits the list of barcodes (scanned
or typed, with their unit), and the receipt, issue and transfer dialogs and the count screen take
scanned products, locations, lots, serial units and GS1 codes. The scanner settings (wedge timing,
separator character, intent action and extras) are kept per device.

**Consequences.**

- Every phase of the warehouse plan uses this endpoint and stream (put-away, picking, packing,
  cycle counts). An SSCC is parsed but resolves to the package that has it since phase WH3 (ADR 0144).
- `products.barcode` is gone from the API, the CSV files keep one `barcode` column. The migration
  first checks the data and stops, naming the products, when one GTIN is on several products or a
  barcode holds control characters; those barcodes are corrected and the migrations run again. Clients that
  read `barcode` read `barcodes`.
- Lot and serial numbers repeat across products; a plain scan of one may return several matches,
  a GS1 label never does.
- Device testing on a phone and on a dedicated Android handheld (keyboard mode and intent mode)
  remains to be done by hand before the phase is closed.
