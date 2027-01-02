# Custom fields

**Purpose.** Store, show, import and export the columns that only your company has, for example a service region, a maximum weight or a "price on request" flag, without waiting for them to become part of the standard records. They are called **Additional fields** on screen. Design and API: [ADR 0118](https://github.com/TradoCraft/TradoCraft/blob/main/docs/adr/0118-integrator-defined-custom-fields.md).

Additional fields exist for **customers, contacts, suppliers and products**. Each company defines its own; a field of one company is never seen by another, even where the customers or products themselves are shared.

## Defining a field

You need the permission `custom_fields.admin`.

1. Open **Administration > Additional fields**.
2. Choose whose fields you are working on: **Customers**, **Contacts**, **Suppliers** or **Products**.
3. Click **New field**.
4. Fill in:
   - **Key**: lowercase letters, digits and underscores, starting with a letter, at most 64 characters, for example `service_region`. It is the name in the API, in import files (`cf_service_region`) and in exports. It cannot be changed once the field exists.
   - **Type**: **Text**, **Number**, **Yes/No**, **Date** or **Choice**. The type cannot be changed once the field exists.
   - **Label per language**: what people see, one for each content language of the company. One is enough; a person who reads in a language without a label sees the English one, else the first one there is, else the key.
   - **Options** (a choice only): a value (what is stored) and a label per language for each option. Values must be unique.
   - **Sort order**: fields are shown from the lowest number up, then by key.
   - **Active**: only active fields can be filled in.
5. Click **Save**. Problems the server finds are shown above the buttons.

Changes to the key, the type or the entity are refused with a message once a record has a value for the field. The same goes for removing an option that records use.

## Where the fields show

Open an existing customer, supplier or product: below its details is a section **Additional fields** with one input per active field: a text box, a number box, a date picker, a Yes/No/Not set list, or a list of the options. For contacts, open the customer and go to **Contacts**: in the web interface click **Open** on the contact's row (the column is there only when the company has contact fields); in the app, open the contact, and the section is below its details.

- The section is not there at all while the company has no field for that kind of record, and not on the form for a new record: save the record first.
- The section has its own **Save additional fields** button. It sends only what you changed. Clearing an input removes the value.
- Someone else saved the same record meanwhile: you see "These fields were changed by someone else", the latest values appear and you make your change again.
- Without the permission to change the record (`customers.write`, `contacts.write`, `purchasing.write` or `products.write`) the values are shown as text, without inputs.
- A value stored for a field that has since been made inactive is still shown, read-only, with "(inactive)".

## Importing and exporting

In the import wizard, choosing customers, contacts, suppliers or products adds every active additional field to the list of fields, after the standard ones, as for example **Service region (cf_service_region)**. A file column named `cf_service_region` is paired with it automatically, and the field can also be given a **fixed value**. A saved mapping that names a field that was deleted or made inactive since shows "The saved mapping uses additional fields that no longer exist or are inactive" and those columns are set to **Ignore**. With `custom_fields.admin` you can also create a field from a file column without leaving the wizard (**New additional field…**). More on this and on the cell rules in [[Importing-Data]].

An export has one `cf_<key>` column per active field, after the standard columns.

## Deactivate or delete

- **Deactivate** (clear **Active**) when records already have values: the stored values stay and stay visible, the field is no longer offered for new input, and it is left out of exports and of the import field list. You can activate it again.
- **Delete** removes the definition. The server refuses while any record has a value for it ("... deactivate it instead"). A field nobody used can be deleted.

Every change of a value is recorded in the [[Audit trail and worker health|Audit-Trail-and-Worker-Health]].
