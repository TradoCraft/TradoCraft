-- Applied by `envctl clone --anonymize` after scrub_credentials.sql (ADR 0048). One transaction.
-- Replaces e-mail addresses and phone numbers of customers, suppliers, contacts, tickets, mailing
-- opt-outs (mapped to the replaced customer and contact addresses) and queued mail, clears
-- unsubscribe token hashes, and drops stored raw e-mails and mail attachments. Ids, codes, names,
-- amounts and links between records are kept so the data still behaves like the original. Users
-- keep their e-mail address when they hold the admin role in some company (so sign-in still
-- works); all other users are replaced.
-- Bank statements lose who paid, from which account and with what message.
-- Not scrubbed: company, customer and product names, street addresses, VAT numbers, the company's own IBANs,
-- free-text notes, ticket subjects and bodies, audit data. A privacy aid, not a guarantee.
BEGIN;

-- Mailing opt-outs (ADR 0099) are keyed by address. Before customer and contact addresses are
-- replaced, record which replacement address(es) each original address gets (the same
-- expressions as the updates below), so an opted-out person stays opted out after anonymizing.
-- Customers and contacts can share an address: one original can map to several replacements.
CREATE TEMP TABLE opt_out_addresses ON COMMIT DROP AS
SELECT lower(btrim(email)) AS original,
       'customer-' || left(md5(id::text), 10) || '@example.test' AS replacement
  FROM crm.customers
 WHERE lower(btrim(email)) IN (SELECT email FROM crm.mailing_opt_outs)
UNION
SELECT lower(btrim(email)),
       'contact-' || left(md5(contact_id::text), 10) || '-' || left(md5(id::text), 10) || '@example.test'
  FROM crm.contact_emails
 WHERE lower(btrim(email)) IN (SELECT email FROM crm.mailing_opt_outs);

UPDATE crm.customers
   SET email = 'customer-' || left(md5(id::text), 10) || '@example.test',
       phone = CASE WHEN phone IS NULL OR phone = '' THEN phone ELSE '+32 000 00 00 00' END;

UPDATE purchasing.suppliers
   SET email = 'supplier-' || left(md5(id::text), 10) || '@example.test',
       phone = CASE WHEN phone = '' THEN '' ELSE '+32 000 00 00 00' END,
       contact_person = CASE WHEN contact_person = '' THEN '' ELSE 'Contact' END;

UPDATE core.companies
   SET email = 'company-' || left(md5(id::text), 10) || '@example.test',
       phone = CASE WHEN phone IS NULL OR phone = '' THEN phone ELSE '+32 000 00 00 00' END;

-- Contact addresses are unique and lower case.
UPDATE crm.contact_emails
   SET email = 'contact-' || left(md5(contact_id::text), 10) || '-' || left(md5(id::text), 10)
               || '@example.test';

-- Contact phone numbers: a synthetic international number per row ("+32 470 000001"), unique in
-- the table. `normalized` is the same number as crm normalises it (digits with country code, here
-- 32470000001), which is what find_by_phone looks up.
UPDATE crm.contact_phones p
   SET number = '+32 470 ' || lpad(r.rn::text, 6, '0'),
       normalized = '32470' || lpad(r.rn::text, 6, '0')
  FROM (SELECT id, row_number() OVER (ORDER BY id) AS rn FROM crm.contact_phones) r
 WHERE r.id = p.id;

-- Users other than admins (the unique lower-case index stays satisfied: ids differ).
UPDATE core.users u
   SET email = 'user-' || left(md5(u.id::text), 10) || '@example.test',
       display_name = 'User ' || left(md5(u.id::text), 4)
 WHERE NOT EXISTS (SELECT 1 FROM core.user_companies uc
                    WHERE uc.user_id = u.id AND 'admin' = ANY (uc.roles));

-- Helpdesk: addresses and raw messages.
UPDATE helpdesk.tickets
   SET contact_email = CASE WHEN contact_email = '' THEN ''
                            ELSE 'ticket-' || left(md5(id::text), 10) || '@example.test' END,
       contact_name = CASE WHEN contact_name = '' THEN '' ELSE 'Contact' END;
UPDATE helpdesk.articles
   SET from_address = CASE WHEN from_address = '' THEN ''
                           ELSE 'sender-' || left(md5(id::text), 10) || '@example.test' END,
       from_name = CASE WHEN from_name = '' THEN '' ELSE 'Sender' END,
       to_addresses = ARRAY(SELECT 'recipient-' || left(md5(id::text), 10) || '-' || n || '@example.test'
                              FROM generate_series(1, COALESCE(array_length(to_addresses, 1), 0)) n),
       cc_addresses = ARRAY(SELECT 'cc-' || left(md5(id::text), 10) || '-' || n || '@example.test'
                              FROM generate_series(1, COALESCE(array_length(cc_addresses, 1), 0)) n),
       raw_message_storage_key = NULL,
       phone_number = NULL;

-- Ticket attachments (links, metadata and blobs). A file is only deleted when nothing else
-- (knowledge base, field service, repairs, packages) references it.
DO $$
DECLARE
    r record;
BEGIN
    CREATE TEMP TABLE gone_files ON COMMIT DROP AS SELECT file_id FROM helpdesk.ticket_attachments;
    DELETE FROM helpdesk.ticket_attachments;
    FOR r IN
        SELECT k.conrelid::regclass::text AS tbl, a.attname AS col
          FROM pg_constraint k
          JOIN pg_attribute a ON a.attrelid = k.conrelid AND a.attnum = k.conkey[1]
         WHERE k.contype = 'f' AND k.confrelid = 'core.files'::regclass
    LOOP
        EXECUTE format('DELETE FROM gone_files WHERE file_id IN (SELECT %I FROM %s)', r.col, r.tbl);
    END LOOP;
    DELETE FROM core.files WHERE id IN (SELECT file_id FROM gone_files);
END $$;

-- System mail still in the table: addresses and the attached document.
-- Rebuild mailing previews from the anonymized contacts before they can be confirmed.
UPDATE crm.mail_merge_drafts SET approved_preview = NULL;
-- What was agreed with a customer about a recall (ADR 0162) is free text.
UPDATE inventory.recall_customers SET note = CASE WHEN note = '' THEN '' ELSE 'Anonymized note' END;
-- Mailing opt-outs (ADR 0099): the register is rewritten with the replacement addresses mapped
-- above, so no original address is kept. An opt-out that matches no customer or contact gets a
-- hashed placeholder. When several originals end up at one address, the earliest opt-out is kept.
CREATE TEMP TABLE opt_outs_anonymized ON COMMIT DROP AS
SELECT DISTINCT ON (o.company_id, a.email)
       o.company_id, a.email, o.opted_out_at, o.source, o.recorded_by
  FROM crm.mailing_opt_outs o
  CROSS JOIN LATERAL (
      SELECT m.replacement AS email FROM opt_out_addresses m WHERE m.original = o.email
      UNION ALL
      SELECT 'opt-out-' || left(md5(o.email), 16) || '@example.test'
       WHERE NOT EXISTS (SELECT 1 FROM opt_out_addresses m WHERE m.original = o.email)
  ) a
 ORDER BY o.company_id, a.email, o.opted_out_at;
DELETE FROM crm.mailing_opt_outs;
INSERT INTO crm.mailing_opt_outs (company_id, email, opted_out_at, source, recorded_by)
SELECT company_id, email, opted_out_at, source, recorded_by FROM opt_outs_anonymized;
-- The unsubscribe links in the real mailboxes must not work against the clone.
UPDATE crm.mailing_deliveries SET unsubscribe_token_hash = NULL
 WHERE unsubscribe_token_hash IS NOT NULL;
UPDATE core.mail_outbox o
   SET subject = 'Anonymized mailing', body = 'Anonymized mailing', delivery_error = NULL
  FROM crm.mailing_deliveries d
 WHERE o.id = d.outbox_id;
UPDATE core.mail_outbox
   SET to_address = 'recipient-' || left(md5(id::text), 10) || '@example.test',
       attachment_name = NULL, attachment_type = NULL, attachment_storage_key = NULL,
       calendar_part = NULL, calendar_method = NULL;

-- Calendar (ADR 0124): meeting titles, descriptions, places and links are free text typed by staff,
-- and attendees can be outside people by e-mail address. Keep the shape (times, attendees, answers),
-- drop what identifies people.
-- Meeting mails (invitations, changes, cancellations, reminders) repeat the title, place and link:
-- a mail whose subject ends in ": <title>" of a meeting of its company is replaced as a whole, and
-- a meeting link anywhere else in a mail is replaced by the placeholder the meeting gets below.
-- Runs before the meetings themselves are anonymized, while the originals can still be matched.
UPDATE core.mail_outbox o
   SET subject = 'Anonymized meeting mail', body = 'Anonymized meeting mail'
 WHERE EXISTS (
     SELECT 1 FROM calendar.events e
      WHERE e.company_id = o.company_id AND e.title <> ''
        AND right(o.subject, length(e.title) + 2) = ': ' || e.title
     UNION ALL
     SELECT 1 FROM calendar.exceptions x JOIN calendar.events e ON e.id = x.event_id
      WHERE e.company_id = o.company_id AND coalesce(x.title, '') <> ''
        AND right(o.subject, length(x.title) + 2) = ': ' || x.title);
UPDATE core.mail_outbox o
   SET body = replace(o.body, e.online_url, 'https://meet.example.test/' || left(md5(e.id::text), 8))
  FROM calendar.events e
 WHERE e.company_id = o.company_id AND e.online_url <> '' AND strpos(o.body, e.online_url) > 0;
UPDATE core.mail_outbox o
   SET body = replace(o.body, x.online_url, 'https://meet.example.test/' || left(md5(x.id::text), 8))
  FROM calendar.exceptions x JOIN calendar.events e ON e.id = x.event_id
 WHERE e.company_id = o.company_id AND coalesce(x.online_url, '') <> ''
   AND strpos(o.body, x.online_url) > 0;
-- The meeting messages on records (scheduled, time changed, cancelled) carry the title.
UPDATE chatter.messages m
   SET changes = (
       SELECT jsonb_agg(
                CASE WHEN c->>'field' IN ('meeting_scheduled', 'meeting_rescheduled', 'meeting_cancelled')
                     THEN c || jsonb_build_object(
                            'from', CASE WHEN jsonb_typeof(c->'from') = 'string'
                                         THEN to_jsonb('Meeting'::text) ELSE c->'from' END,
                            'to', CASE WHEN jsonb_typeof(c->'to') = 'string'
                                       THEN to_jsonb('Meeting'::text) ELSE c->'to' END)
                     ELSE c END
                ORDER BY i)
         FROM jsonb_array_elements(m.changes) WITH ORDINALITY AS a(c, i))
 WHERE jsonb_typeof(m.changes) = 'array'
   AND EXISTS (SELECT 1 FROM jsonb_array_elements(m.changes) c
                WHERE c->>'field' IN ('meeting_scheduled', 'meeting_rescheduled', 'meeting_cancelled'));
UPDATE calendar.events
   SET title = 'Meeting ' || left(md5(id::text), 6),
       description = '',
       location = CASE WHEN location = '' THEN '' ELSE 'Location' END,
       online_url = CASE WHEN online_url = '' THEN '' ELSE 'https://meet.example.test/' || left(md5(id::text), 8) END;
UPDATE calendar.exceptions
   SET title = CASE WHEN title IS NULL THEN NULL ELSE 'Meeting ' || left(md5(id::text), 6) END,
       description = CASE WHEN description IS NULL THEN NULL ELSE '' END,
       location = CASE WHEN location IS NULL OR location = '' THEN location ELSE 'Location' END,
       online_url = CASE WHEN online_url IS NULL OR online_url = '' THEN online_url
                         ELSE 'https://meet.example.test/' || left(md5(id::text), 8) END;
UPDATE calendar.attendees
   SET email = 'attendee-' || left(md5(id::text), 10) || '@example.test'
 WHERE email IS NOT NULL;
-- The organizers' mailboxes the Microsoft 365 sync wrote to, and errors that may quote them.
UPDATE calendar.microsoft_events
   SET mailbox = 'organizer-' || left(md5(event_id::text), 10) || '@example.test',
       last_error = NULL;
UPDATE calendar.microsoft_connections SET last_error = NULL;
-- The same for the Google calendar sync (ADR 0130).
UPDATE calendar.google_events
   SET mailbox = 'organizer-' || left(md5(event_id::text), 10) || '@example.test',
       last_error = NULL, answers_error = NULL, answers_seen = '{}'::jsonb;
UPDATE calendar.google_connections SET last_error = NULL;
-- Supplier bank accounts and the payment files made from them (ADR 0135, decision 14): the
-- accounts become fakes, the files empty, so a copy cannot yield a file the bank accepts.
UPDATE finance.supplier_bank_accounts
   SET iban = 'XX00' || upper(left(md5(id::text), 16)), bic = '', holder = '';
UPDATE finance.payment_run_payments
   SET iban = 'XX00' || upper(left(md5(id::text), 16)), bic = '', holder = '';
UPDATE finance.payment_runs SET file = '\x'::bytea WHERE file IS NOT NULL;

-- Bank statements (ADR 0139): the movements name everybody who paid the company or was paid, with
-- account number and message. Dates, amounts and what each movement became are kept.
UPDATE finance.bank_statement_lines
   SET counterparty_name = CASE WHEN counterparty_name = '' THEN '' ELSE 'Counterparty' END,
       counterparty_account = '', reference = '', communication = '', bank_reference = '',
       details = (SELECT COALESCE(jsonb_agg(jsonb_build_object(
                             'amount', d->'amount', 'name', '', 'account', '', 'reference', '',
                             'communication', '') ORDER BY i), '[]'::jsonb)
                    FROM jsonb_array_elements(details) WITH ORDINALITY AS a(d, i));
UPDATE finance.bank_statements SET file_name = '';
-- The entries booked for them, and their reversals, repeat the name and the message. Posted entries
-- are immutable, so the guards are off for these two updates only.
CREATE TEMP TABLE bank_entries ON COMMIT DROP AS
SELECT e.id FROM accounting.journal_entries e
  LEFT JOIN accounting.journal_entries o ON o.id = e.reversed_of
 WHERE 'bank_statement_line' IN (e.source_type, o.source_type);
ALTER TABLE accounting.journal_entries DISABLE TRIGGER journal_entries_immutable;
ALTER TABLE accounting.journal_lines DISABLE TRIGGER journal_lines_immutable;
-- The reference of a booking is that of the bank; a reversal has the number of its entry.
UPDATE accounting.journal_entries
   SET memo = 'Bank movement',
       reference = CASE WHEN source_type = 'bank_statement_line' THEN '' ELSE reference END
 WHERE id IN (SELECT id FROM bank_entries);
UPDATE accounting.journal_lines SET label = 'Bank movement'
 WHERE entry_id IN (SELECT id FROM bank_entries);
-- The files of earlier ledger exports repeat all of it. What was exported stays recorded.
ALTER TABLE accounting.exports DISABLE TRIGGER exports_immutable;
UPDATE accounting.exports SET content = 'The content is not kept in an anonymized copy.';
-- The checks that wait for the commit run now: a table with waiting checks cannot be altered.
SET CONSTRAINTS ALL IMMEDIATE;
ALTER TABLE accounting.exports ENABLE TRIGGER exports_immutable;
ALTER TABLE accounting.journal_lines ENABLE TRIGGER journal_lines_immutable;
ALTER TABLE accounting.journal_entries ENABLE TRIGGER journal_entries_immutable;

COMMIT;
