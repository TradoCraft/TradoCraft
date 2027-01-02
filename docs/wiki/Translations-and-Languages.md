# Translations and languages

**Purpose:** decide which languages your company writes and prints in, and add or correct the language
of the application's own screens, documents and system mails.

**Who can do it:** `users.admin` (the `admin` role).

**Where:** web app, **Admin**, then **Company** (`/app/admin/company`), sections **Content languages** and
**Interface translations**. Flutter: Administration, tabs **Company** (content languages) and
**Translations** (all translation work).

## Two kinds of language

| | Content languages | Interface languages |
|---|---|---|
| What | The language of what your company writes and prints for customers: product names, price lists, knowledge base, prepared answers, tickets, customer and contact language, mail merge, printed documents, system mails | The language of the application's own screens: Flutter app, web app, customer portal |
| Chosen by | The administrator, per company | Each person, per device or browser |
| Codes | Any ISO 639-1 two-letter code | Shipped: Dutch, French, English, German, Spanish; plus any you upload |

Nothing assumes a country. A new company has only its own default language until you add more. English is
the fallback everywhere, because it is the language the application is written in. Neither kind needs a
software release: adding a content language is configuration, adding an interface language is uploading a
file. Background: [ADR 0101](https://github.com/TradoCraft/TradoCraft/blob/main/docs/adr/0101-open-content-and-interface-languages.md).

## Content languages

1. Open **Admin**, **Company**, section **Content languages**. The list shows each language with its own
   name, English name and code, and a **Default** badge.
2. **Add language**: choose one from the picker, press **Add**.
3. Use the up and down arrows to set the order, **Make default** to choose the company's default language,
   **Remove** to take one away. The default cannot be removed.
4. **Save languages** ("Languages saved"). A company can have at most 50.

**Result:** every language picker in the application (customers, contacts, tickets, prepared answers,
knowledge base, product translations, mail merge, price list zones) offers your languages in this order.
Where a company publishes in languages it chose, such as the languages of a price list zone, the choice
is limited to these.

Rules and effects:

- Removing a language only hides it in pickers and from new price list zones. Stored texts in that
  language stay, remain editable, and are shown through the fallback.
- **Fallback when a text is missing in the wanted language:** the wanted language, then English, then the
  company default, then the company's other languages in order, then any available text. (Price lists use
  their own chain: wanted language, company default, the list's languages, any.)
- Imports, inbound mail and records written before a language was removed stay valid.
- Detecting the language of incoming mail knows Dutch, French, English, German and Spanish; mail in another
  language is not detected, and the ticket takes the customer's language.
- Knowledge base search uses the database's text-search configuration for the language when one exists,
  otherwise a plain one.

## Interface translations

You can add an interface language or correct texts in a shipped one by uploading a catalogue: a file of
`key -> text` pairs. Texts missing from a language are shown in English.

### In the web app

**Admin**, **Company**, section **Interface translations**:

1. **Export English template**. This downloads `web_en.json`, the complete list of keys with their English
   text.
2. Translate the values; keep the keys and any `{placeholders}` unchanged. A JSON object of strings, or an
   ARB file, both work; keys starting with `@` and non-text values are ignored.
3. Type the two-letter language code in the **ISO 639-1** box (for example `pl`) first, then choose the file
   with **Upload catalogue** (at most 2 MB). The message says "Catalogue saved".
4. The language appears in the list as "pl · N texts". Uploading again replaces that language's company
   texts; **Remove** deletes them.

People choose the language with the **Interface language** selector on the sign-in page, in the application header
and in the customer portal. It offers English, Dutch, French, German and Spanish, which come with the web app, and to signed-in
staff every other language with company texts. Customers in the portal of the web app get the five languages as they come. The choice is stored in that browser. To correct a text in a language that comes with the web
app, English included, upload a file with only that text: it replaces the original for all signed-in staff.

So far a part of the web app is translated: the menu, sign-in, the home page, to-do, the calendar,
additional fields, the shared parts of every page (tables, dialogs, messages, attachments) and parts of the
company administration, customer and import pages. Other texts are still English.

### In the Flutter app

**Administration**, tab **Translations**. A switch selects the domain:

| Domain | What it translates |
|---|---|
| **Interface** | The Flutter app and the customer portal |
| **Documents** | The fixed words of printed documents ("Invoice", "Quantity", "Page") and the price list in PDF and Excel |
| **System mails** | The fixed text of system mails |

For each domain: **Export English template**, **Add language**, and per language **Edit** (with a **Missing
only** filter to see what still needs translating), **Import file**, **Export** and **Remove company
texts**. Languages that ship with the application are marked **Included**; your changes layer on top of
them. Each person then picks their interface language from the shipped plus installed ones; it is stored
per device.

### Limits and validation

- Language codes are ISO 639-1 (two letters). A catalogue holds at most 20,000 texts; a key may use letters,
  digits, `_`, `.` and `-` (200 characters at most); a text at most 20,000 characters. Empty texts are
  dropped.
- For Documents and System mails the keys must exist in the English template; an unknown key is refused
  ("Unknown keys or invalid messages: ..." in the Flutter app). A file that is not JSON or ARB is refused.
- Not every system mail is on the catalogue yet: the portal login mail, worker outage mail, order
  confirmation, service report, customer statement and electronic invoice mail are, and the others (SLA notices and escalations, satisfaction survey, to-do reminders, scheduled reports,
  notifications) still have fixed texts in five languages with English for the rest. The Documents domain
  covers every printed template and the price list.
- In the web app, the prepared-answer and knowledge base editors still have fixed slots for Dutch, French,
  English, German and Spanish; the Flutter prepared-answer editor follows the company's content languages.

## Common problems

- **A language is missing from a picker.** Add it under Content languages and save.
- **An uploaded interface language shows English texts.** Those keys are missing from your file; they fall
  back to English. Export the template again and compare.
- **"Enter the two-letter code of the language first."** Fill the ISO 639-1 box before choosing the file.
- **Printed documents or mails stay English.** The language has no Documents or System mails catalogue yet,
  or that text is one of the mails not yet on the catalogue. See [[Document-Templates]].
- **A price list does not offer a language.** Add it to the company languages, then to the zone on the
  price list ([[Prices-and-Price-Lists]]).
