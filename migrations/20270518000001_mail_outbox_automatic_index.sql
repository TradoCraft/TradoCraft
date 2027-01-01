-- Rules count the automatic e-mails an address got in the last hour.
CREATE INDEX mail_outbox_automatic_idx ON core.mail_outbox (company_id, lower(to_address), created_at)
    WHERE auto_generated;
