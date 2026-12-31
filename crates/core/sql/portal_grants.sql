-- What the customer-facing server (apps/portal-api) may do in the database (ADR 0050).
--
-- `{role}` is replaced by the quoted name of the portal's login role. The staff API applies this
-- file after its migrations whenever that role exists, so it is idempotent: it first takes every
-- right away and then grants exactly the list below. A new table the portal reads or writes must
-- be added here; `apps/portal-api/tests` run as this role and fail with "permission denied".
--
-- Rights follow what the portal handlers and the triggers they fire do: SELECT ... FOR UPDATE
-- needs UPDATE, and an UPDATE or ON CONFLICT DO UPDATE that reads a column (WHERE, RETURNING)
-- needs SELECT as well. Automation mail failures are only logged, so a missing right there shows
-- up as a missing mail in `a_portal_ticket_is_acknowledged_and_runs_mail_rules`.

DO $$
DECLARE
    s name;
BEGIN
    FOR s IN
        SELECT nspname FROM pg_namespace
        WHERE nspname !~ '^pg_' AND nspname <> 'information_schema'
    LOOP
        EXECUTE format('REVOKE ALL ON ALL TABLES IN SCHEMA %I FROM {role}', s);
        EXECUTE format('REVOKE ALL ON ALL SEQUENCES IN SCHEMA %I FROM {role}', s);
        EXECUTE format('REVOKE ALL ON SCHEMA %I FROM {role}', s);
    END LOOP;
END
$$;

GRANT USAGE ON SCHEMA audit, chatter, core, crm, helpdesk, kb, mrp, portal, repairs, sales
    TO {role};

-- Sign-in and sessions.
GRANT SELECT, INSERT, UPDATE, DELETE ON portal.login_links TO {role};
GRANT SELECT, INSERT, UPDATE ON portal.sessions TO {role};

-- Who the customer is, and the company they deal with.
GRANT SELECT ON core.companies, core.company_languages, core.users, core.user_companies,
    core.translations
    TO {role};
GRANT SELECT, INSERT ON core.files TO {role};
GRANT SELECT, INSERT, UPDATE ON core.number_sequences TO {role};
-- Mail is queued, never read back: the waiting login links of other customers are in there. An
-- unsubscribe stops what is queued for that address, and rules count their mail per address.
GRANT INSERT, SELECT (id, company_id, to_address, delivery, auto_generated, created_at),
    UPDATE (delivery, delivery_error) ON core.mail_outbox
    TO {role};
-- A contact changes their own preferences, not who they work for or what they may see.
GRANT SELECT, UPDATE (language, address_form, title, updated_at) ON crm.contacts TO {role};
GRANT SELECT ON crm.customers, crm.customer_terms, crm.contact_emails, crm.contact_phones
    TO {role};

-- What every change leaves behind.
GRANT INSERT ON audit.events, chatter.messages TO {role};
GRANT USAGE ON ALL SEQUENCES IN SCHEMA audit TO {role};

-- Tickets, and what opening or answering one sets off (SLA, automation, checklists).
GRANT SELECT, INSERT, UPDATE ON helpdesk.tickets, helpdesk.ticket_attachments,
    helpdesk.sla_pauses, helpdesk.ticket_checklist_items
    TO {role};
GRANT SELECT, INSERT ON helpdesk.articles, helpdesk.ticket_events, helpdesk.ticket_tags,
    helpdesk.sla_policies, helpdesk.ticket_applied_templates
    TO {role};
-- A rule that applies a checklist locks the template (FOR SHARE), which needs UPDATE on a column.
GRANT UPDATE (updated_at) ON helpdesk.checklist_templates TO {role};
GRANT SELECT, UPDATE ON helpdesk.ticket_watchers, helpdesk.csat_surveys TO {role};
GRANT SELECT, INSERT, UPDATE ON helpdesk.automation_mail_log TO {role};
GRANT SELECT, INSERT ON helpdesk.sla_notice_log TO {role};
GRANT SELECT ON helpdesk.automation_rules, helpdesk.sla_notice_settings,
    helpdesk.checklist_templates, helpdesk.checklist_template_items, helpdesk.teams,
    helpdesk.team_members, helpdesk.settings, helpdesk.business_calendars,
    helpdesk.business_hours, helpdesk.holidays, helpdesk.ticket_links,
    helpdesk.prepared_answers, helpdesk.prepared_answer_texts
    TO {role};
-- Prepared answers can name the ticket's quotation: these columns, nothing else of a quotation.
GRANT SELECT (id, number, revision, total) ON sales.quotations TO {role};

-- The knowledge base, read and voted on.
GRANT SELECT, UPDATE (view_count, helpful_yes, helpful_no) ON kb.entries TO {role};
GRANT SELECT, INSERT, UPDATE ON kb.votes TO {role};
GRANT SELECT ON kb.categories, kb.category_names, kb.entry_texts, kb.entry_tags,
    kb.entry_links, kb.entry_images, kb.entry_ticket_categories, kb.documents,
    kb.document_revisions, kb.document_pdfs
    TO {role};

-- Mailing unsubscribe links.
GRANT SELECT, INSERT ON crm.mailing_opt_outs TO {role};
GRANT SELECT ON crm.mailings, crm.mailing_deliveries TO {role};

-- Repairs a customer announces.
GRANT SELECT, INSERT, UPDATE ON repairs.repairs TO {role};
GRANT SELECT, INSERT ON repairs.photos, repairs.events TO {role};

-- Orders a customer confirms or asks to have sooner; confirming marks planning inputs.
GRANT SELECT, UPDATE ON sales.orders, sales.order_revisions TO {role};
GRANT SELECT ON sales.order_lines TO {role};
GRANT SELECT, INSERT, UPDATE ON sales.order_priority_requests TO {role};
GRANT INSERT ON mrp.dirty_products TO {role};
