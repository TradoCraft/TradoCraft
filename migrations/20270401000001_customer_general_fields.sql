-- General customer fields (ADR 0120): a delivery address apart from the main address, a blocked
-- state apart from inactive, and website, mobile and fax. Customers are shared master data, so
-- these belong to the shared record. Empty delivery fields mean "same as the main address".
ALTER TABLE crm.customers
    ADD COLUMN delivery_street        text NOT NULL DEFAULT '',
    ADD COLUMN delivery_postal_code   text NOT NULL DEFAULT '',
    ADD COLUMN delivery_city          text NOT NULL DEFAULT '',
    ADD COLUMN delivery_country_code  char(2),
    ADD COLUMN blocked                boolean NOT NULL DEFAULT false,
    ADD COLUMN blocked_reason         text NOT NULL DEFAULT '',
    ADD COLUMN website                text NOT NULL DEFAULT '',
    ADD COLUMN mobile                 text NOT NULL DEFAULT '',
    ADD COLUMN fax                    text NOT NULL DEFAULT '',
    ADD CONSTRAINT customers_blocked_reason_len CHECK (char_length(blocked_reason) <= 500),
    ADD CONSTRAINT customers_website_len CHECK (char_length(website) <= 200),
    ADD CONSTRAINT customers_mobile_len CHECK (char_length(mobile) <= 50),
    ADD CONSTRAINT customers_fax_len CHECK (char_length(fax) <= 50);
