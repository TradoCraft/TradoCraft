# 0121 — Import records identified by their external reference alone

**Status:** Accepted (implemented; extends [ADR 0103](0103-import-external-references.md))

**Context.** Contact person files of other systems routinely hold people with a name, a phone
number and the other system's id, but no e-mail address. The database allows such contacts
(`crm.contacts` without a `crm.contact_emails` row), and a contact without an address is already
found through its reference (`keys_of` gives it the pseudo key `ContactId:<uuid>`). The import
engine nevertheless required the key column (`email`) in every row, even when rows are matched on
the external id (ADR 0103 section 4), so such people could not be migrated.

**Decision.**

**1. An opt-in of the entity.** `Importable::KEY_OPTIONAL_WITH_EXTERNAL_ID` (default `false`,
also `key_optional_with_external_id` in the entity description). It needs
`EXTERNAL_REFS` and a single key column. Only the contacts opt in.

**2. When a key may be empty.** A row may leave the key empty, or the file may have no key column,
when all of these hold: the entity opted in, the run matches on `external_id`, and the row has a
non-empty `external_id` (with its `external_source`). Such a row is identified by its reference
alone:

- The reference is stored and its record exists: the row updates that record, whatever it has
  as key (an address or the pseudo key). The row is not a key conflict.
- The reference is unknown, or names a record that is gone: the row creates a new record and
  stores the reference. The entity is told the empty text as key and creates the record without
  a key value. Rows without a key never meet each other through the key: two such rows are two
  records.

Every other row keeps the rule "the key is required". With `match_on = key`, or without an
`external_id` on the row, the error is `email is required unless the row is matched on an
external id`; a run on the key without the key column mapped is still a header error. The
duplicate rule is part of this: a file where every key column is empty or absent and the
reference is the only identity.

**3. Duplicates.** Rows with a key follow the existing rule on the key. Rows without a key are
compared on `(external_source, external_id)` instead, with the same three rules of the run:
`error` (the engine reports the second row: `external_id ... appears twice`), `first` and `last`
(the other rows are left out and counted as skipped). A keyless row and a keyed row that name
the same reference are reported by the engine as before.

**4. Contacts.**

- A contact without an e-mail address is created without a `crm.contact_emails` row. Its audit
  event has no `email`. `last_name` stays required (the existing message).
- A later import of the same reference with an e-mail address adds it as the primary address of a
  contact that has none. When that address belongs to another contact, the row fails with the
  existing conflict message on `email`.
- An address a contact has is never removed or replaced by an import: an empty `email` cell, or
  another address in the file, changes nothing. The other optional columns keep their rule (an
  empty cell clears the value; an absent column keeps it).
- The new optional column `mobile` is stored in `crm.contact_phones` with the label `mobile`,
  exactly as `phone` is stored with the label `work`: a value replaces the number of that label or
  adds one, an empty cell removes it, a number that equals another number of the contact is an
  error of the row.
- The export lists every contact, with an empty `email` cell for those without an address, and
  has the `mobile` column. An exported row without an address has no external id in the file, so a
  plain re-import matched on the key reports the message above; omit these rows or match by external id using the
  source and id still linked to that contact. A fresh reference can create a duplicate.
- The worker commits the successful job result with the imported records. Recovery cannot replay
  a committed file after someone removes or reassigns an external reference.

**5. Screens.** The entity description carries `key_optional_with_external_id`. A wizard does
not require the key column while the run is sent as matched on `external_id` and the entity has
the flag; it needs no other change, because it takes the contact fields from the description.

**6. Other entities.** They are unaffected. Customers, suppliers and products could opt in
later if their key becomes optional in storage (today the key is the code, which every record
has); until then a keyless row there would only be created with a made-up code.

**Consequences.** A migration of people without an address is repeatable: the same file again
changes nothing, and a corrected file updates the same people. The engine keeps one rule for
keys, and the opt-in keeps it from weakening for entities whose key is the record.
