//! Customer documents as electronic invoices (ADR 0133): what is reported on a draft, what blocks
//! posting, what is stored, and who may see and change what.
//!
//! With `EINVOICE_OUT=<folder>` the XML these tests make is written there, for
//! `scripts/validate-einvoices <files>`.

mod common;

use axum::http::{Method, StatusCode};
use common::invoicing::{codes, text, Env, ADMIN, ALPHA, COMPANY, SALES, VIEWER};
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_draft_names_every_problem_and_posting_waits_for_them(db: PgPool) {
    let e = Env::new(db).await;
    let settings = e.settings(json!({ "required_to_post": true })).await;
    assert_eq!(settings["effective_peppol_id"], "0208:0123456749");
    let id = e.draft().await;
    let state = e.state(&id).await;
    assert_eq!(state["scope"], "required", "{state}");
    assert_eq!(state["problems"], json!([]));
    assert_eq!(state["blocks_posting"], false);
    assert_eq!(state["recipient_id"], "0208:0000000097");
    assert!(state["written_at"].is_null());

    // Several things go wrong at once: all are named, and the number is not used up.
    e.sql("UPDATE inventory.uoms SET unece_code = NULL WHERE code = 'pcs'")
        .await;
    e.sql(&format!(
        "UPDATE core.companies SET iban = 'BE00000' WHERE id = '{COMPANY}'"
    ))
    .await;
    let state = e.state(&id).await;
    assert_eq!(codes(&state), ["unit_code_missing", "iban_invalid"]);
    assert_eq!(state["problems"][0]["value"], "pcs");
    assert_eq!(state["problems"][0]["fix"], "unit");
    assert_eq!(state["blocks_posting"], true);
    let (status, refused) = e.post(&id).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{refused}");
    let message = text(&refused["message"]);
    assert!(
        message.contains("\"pcs\"") && message.contains("IBAN"),
        "{message}"
    );

    e.ok(
        Method::PUT,
        "/finance/einvoice-settings/units",
        json!({ "code": "pcs", "unece_code": "h87" }),
    )
    .await;
    let (status, refused) = e.post(&id).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "only the IBAN");
    assert!(text(&refused["message"]).contains("IBAN"), "{refused}");
    e.settings(json!({ "iban": "be68 5390 0754 7034" })).await;
    let (status, posted) = e.post(&id).await;
    assert_eq!(status, StatusCode::OK, "{posted}");
    let number = text(&posted["document"]["number"]);
    assert!(number.ends_with("-000001"), "{number}");
    let reference = text(&posted["payment_reference"]);
    let year = &number[4..8];
    assert!(
        reference.starts_with(&format!("+++{}/{}000/001", &year[..3], &year[3..])),
        "{reference}"
    );
    assert_eq!(posted["payment_iban"], "BE68539007547034");

    // What was stored is what is downloaded, whatever changes later.
    let xml = e.xml("invoice", &id).await;
    for part in [
        format!("<cbc:ID>{number}</cbc:ID>"),
        "<cbc:EndpointID schemeID=\"0208\">0000000097</cbc:EndpointID>".into(),
        "<cbc:BuyerReference>PO-778</cbc:BuyerReference>".into(),
        "unitCode=\"H87\"".into(),
        "<cbc:ID>BE68539007547034</cbc:ID>".into(),
        format!("<cbc:PaymentID>{reference}</cbc:PaymentID>"),
    ] {
        assert!(xml.contains(&part), "{part} in {xml}");
    }
    e.sql(&format!(
        "UPDATE crm.customers SET peppol_id = '0208:0403170701' WHERE id = '{ALPHA}'"
    ))
    .await;
    assert_eq!(e.xml("invoice", &id).await, xml);
    assert!(e.state(&id).await["written_at"].is_string());

    // A credit note repeats the references and names its invoice.
    let detail = e
        .ok(Method::GET, &format!("/customer-invoices/{id}"), json!({}))
        .await;
    let credit = e
        .ok(
            Method::POST,
            "/customer-invoices/credits",
            json!({
                "invoice_id": id, "reason": "One came back",
                "document_date": chrono::Utc::now().date_naive(),
                "lines": [{ "invoice_line_id": detail["lines"][0]["id"], "quantity": "1" }],
            }),
        )
        .await;
    let credit = text(&credit["document"]["id"]);
    let (status, posted) = e.post(&credit).await;
    assert_eq!(status, StatusCode::OK, "{posted}");
    assert!(posted["payment_reference"].is_null() && posted["payment_iban"].is_null());
    let xml = e.xml("credit", &credit).await;
    assert!(
        xml.contains("<CreditNote ") && xml.contains(&number),
        "{xml}"
    );
    assert!(
        xml.contains("0403170701") && xml.contains("PO-778"),
        "{xml}"
    );
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn without_the_switch_nothing_is_refused_or_stored(db: PgPool) {
    let e = Env::new(db).await;
    let id = e.draft().await;
    e.sql("UPDATE inventory.uoms SET unece_code = NULL").await;
    assert_eq!(e.state(&id).await["blocks_posting"], false);
    let uri = format!("/customer-invoices/{id}/einvoice/xml");
    let (status, _) = e.call(ADMIN, Method::GET, &uri, json!({})).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "a draft has none");
    assert_eq!(e.post(&id).await.0, StatusCode::OK);
    let (status, refused) = e.call(ADMIN, Method::GET, &uri, json!({})).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{refused}");
    // It can still be made once the unit has a code.
    e.sql("UPDATE inventory.uoms SET unece_code = 'H87' WHERE code = 'pcs'")
        .await;
    e.xml("later", &id).await;
    assert!(e.state(&id).await["written_at"].is_null());
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_posted_invoice_keeps_the_account_and_reference_it_had(db: PgPool) {
    let e = Env::new(db).await;
    let get = |id: String| {
        let e = &e;
        async move {
            e.ok(Method::GET, &format!("/customer-invoices/{id}"), json!({}))
                .await
        }
    };
    e.settings(json!({ "iban": "" })).await;
    let id = e.draft().await;
    assert!(get(id.clone()).await["payment_iban"].is_null());

    let uri = "/finance/einvoice-settings";
    let wrong = json!({ "iban": "BE68 5390 0754 7035" });
    let (status, _) = e.call(ADMIN, Method::PUT, uri, wrong).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let saved = e
        .settings(json!({ "iban": "BE68 5390 0754 7034", "zero_vat_category": "Z" }))
        .await;
    assert_eq!(saved["iban"], "BE68539007547034");
    // A draft shows what it would get. It has no number, so no reference either.
    let draft = get(id.clone()).await;
    assert_eq!(draft["payment_iban"], "BE68539007547034");
    assert!(draft["payment_reference"].is_null());

    // A customer abroad gets the international reference.
    e.sql("UPDATE finance.customer_documents SET customer = jsonb_set(customer, '{country_code}', '\"NL\"')")
        .await;
    let (status, posted) = e.post(&id).await;
    assert_eq!(status, StatusCode::OK, "{posted}");
    let number = text(&posted["document"]["number"]).replace('-', "");
    let reference = text(&posted["payment_reference"]);
    assert!(
        reference.starts_with("RF") && reference.ends_with(&number),
        "{reference}"
    );

    let uri = format!("/api/v1/customer-invoices/{id}/pdf");
    let who = common::Who::Staff(ADMIN);
    let (status, headers, bytes) = common::raw(&e.app, who, Method::GET, &uri, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(headers["content-type"], "application/pdf");
    if let Ok(folder) = std::env::var("EINVOICE_OUT") {
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(format!("{folder}/invoice.pdf"), &bytes).unwrap();
    }

    // Another setting leaves the account alone; another account leaves the invoice alone.
    let saved = e.settings(json!({ "zero_vat_category": "" })).await;
    assert_eq!(saved["iban"], "BE68539007547034");
    e.settings(json!({ "iban": "GB82 WEST 1234 5698 7654 32" }))
        .await;
    let after = get(id.clone()).await;
    assert_eq!(after["payment_iban"], "BE68539007547034");
    assert_eq!(after["payment_reference"], posted["payment_reference"]);
    let changes: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM audit.events
         WHERE entity = 'einvoice_settings' AND data::text LIKE '%GB82WEST12345698765432%'",
    )
    .fetch_one(&e.db)
    .await
    .unwrap();
    assert_eq!(changes, 1);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn an_invoice_posted_without_an_account_does_not_get_one_later(db: PgPool) {
    let e = Env::new(db).await;
    e.settings(json!({ "iban": "" })).await;
    let id = e.draft().await;
    let (status, posted) = e.post(&id).await;
    assert_eq!(status, StatusCode::OK, "{posted}");
    assert!(posted["payment_reference"].is_string() && posted["payment_iban"].is_null());
    e.settings(json!({ "iban": "BE68 5390 0754 7034" })).await;
    // Whatever was stored at posting is set aside, so that the XML is made again.
    e.sql("DELETE FROM finance.einvoices").await;
    let xml = e.xml("without-account", &id).await;
    assert!(!xml.contains("BE68539007547034"), "{xml}");
    // One from before the account was kept takes the current one.
    e.sql("UPDATE finance.customer_documents SET payment_reference = NULL")
        .await;
    let xml = e.xml("before-references", &id).await;
    assert!(xml.contains("BE68539007547034"), "{xml}");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn an_account_saved_during_the_posting_does_not_stop_it(db: PgPool) {
    let e = Env::new(db).await;
    e.settings(json!({ "iban": "", "required_to_post": true }))
        .await;
    let id = e.draft().await;
    // Stands for an administrator who saves the first account right after the invoice looked for it.
    e.sql(
        "CREATE FUNCTION public.save_account() RETURNS trigger LANGUAGE plpgsql AS $$
         BEGIN
             UPDATE core.companies SET iban = 'BE68539007547034' WHERE id = NEW.company_id;
             RETURN NEW;
         END $$;
         CREATE TRIGGER save_account AFTER UPDATE ON finance.customer_documents
             FOR EACH ROW WHEN (NEW.status = 'posted') EXECUTE FUNCTION public.save_account()",
    )
    .await;
    let (status, posted) = e.post(&id).await;
    assert_eq!(status, StatusCode::OK, "{posted}");
    assert!(posted["payment_iban"].is_null(), "{posted}");
    assert!(!e.state(&id).await["written_at"].is_null());
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_vat_number_added_after_the_order_is_noticed_and_taken_over(db: PgPool) {
    let e = Env::new(db).await;
    e.settings(json!({ "required_to_post": true })).await;
    let id = e.draft().await;
    e.sql("UPDATE finance.customer_documents SET customer = jsonb_set(customer, '{vat_number}', 'null')")
        .await;
    let state = e.state(&id).await;
    assert_eq!(state["scope"], "required", "{state}");
    assert!(
        codes(&state).contains(&"buyer_vat_number_missing".into()),
        "{state}"
    );
    assert_eq!(state["problems"][0]["fix"], "customer");
    assert_eq!(e.post(&id).await.0, StatusCode::UNPROCESSABLE_ENTITY);

    let refresh = format!("/customer-invoices/{id}/refresh-parties");
    let (status, _) = e.call(VIEWER, Method::POST, &refresh, json!({})).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let fresh = e.ok(Method::POST, &refresh, json!({})).await;
    assert_eq!(fresh["customer"]["vat_number"], "BE0000000097");
    assert_eq!(e.post(&id).await.0, StatusCode::OK);
    let (status, _) = e.call(ADMIN, Method::POST, &refresh, json!({})).await;
    assert_eq!(
        status,
        StatusCode::CONFLICT,
        "posted documents stay as they are"
    );

    // Without a number anywhere it is a private person.
    let id = e.draft().await;
    e.sql("UPDATE finance.customer_documents SET customer = customer - 'vat_number' WHERE status = 'draft';
           UPDATE crm.customers SET vat_number = NULL")
        .await;
    let state = e.state(&id).await;
    assert_eq!(state["scope"], "not_applicable");
    assert_eq!(e.post(&id).await.0, StatusCode::OK);
}

/// The other VAT treatments, set on the draft itself: the order flow has its own tests.
#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn every_vat_treatment_and_a_foreign_currency(db: PgPool) {
    let e = Env::new(db).await;
    let buyer = |country: &str, vat: &str, peppol: &str| {
        format!(
            "UPDATE crm.customers SET peppol_id = '{peppol}' WHERE id = '{ALPHA}';
             UPDATE finance.customer_documents
                SET customer = customer || '{{\"country_code\": \"{country}\", \"vat_number\": \"{vat}\"}}'
              WHERE status = 'draft';"
        )
    };
    let no_vat = "UPDATE finance.customer_document_lines SET vat_total = 0, gross_total = net_total
                   WHERE document_id = (SELECT id FROM finance.customer_documents WHERE status = 'draft');
                  UPDATE finance.customer_documents SET vat_total = 0, gross_total = net_total
                   WHERE status = 'draft';";
    let regime = |r: &str| {
        format!("UPDATE finance.customer_documents SET vat_regime = '{r}' WHERE status = 'draft';")
    };
    for (name, sql, category) in [
        (
            "reverse-charge",
            format!("{no_vat}{}", regime("domestic_reverse_charge")),
            "AE",
        ),
        (
            "intra-eu",
            format!(
                "{no_vat}{}{}",
                regime("intra_eu"),
                buyer("NL", "NL123456782B90", "9944:NL123456782B90")
            ),
            "K",
        ),
        (
            "export",
            format!(
                "{no_vat}{}{}",
                regime("outside_eu"),
                buyer("CH", "CHE123456788", "0183:CHE123456788")
            ),
            "G",
        ),
    ] {
        let id = e.draft().await;
        e.sql(&sql).await;
        assert_eq!(codes(&e.state(&id).await), Vec::<String>::new(), "{name}");
        assert_eq!(e.post(&id).await.0, StatusCode::OK);
        let xml = e.xml(name, &id).await;
        assert!(
            xml.contains(&format!("<cbc:ID>{category}</cbc:ID>")),
            "{name}: {xml}"
        );
    }

    // A domestic line at 0 % needs a choice.
    let zero = "UPDATE finance.customer_document_lines SET vat_rate = 0
                 WHERE document_id = (SELECT id FROM finance.customer_documents WHERE status = 'draft');";
    let belgian = buyer("BE", "BE0000000097", "");
    for (name, settings, category) in [
        ("zero-rated", json!({ "zero_vat_category": "Z" }), "Z"),
        (
            "exempt",
            json!({ "zero_vat_category": "e", "zero_vat_reason": "Article 44 of the VAT code" }),
            "E",
        ),
    ] {
        let id = e.draft().await;
        e.sql(&format!("{no_vat}{zero}{belgian}")).await;
        if name == "zero-rated" {
            assert_eq!(codes(&e.state(&id).await), ["zero_vat_undecided"]);
        }
        e.settings(settings).await;
        assert_eq!(codes(&e.state(&id).await), Vec::<String>::new(), "{name}");
        assert_eq!(e.post(&id).await.0, StatusCode::OK);
        let xml = e.xml(name, &id).await;
        assert!(
            xml.contains(&format!("<cbc:ID>{category}</cbc:ID>")),
            "{name}: {xml}"
        );
    }

    // A foreign currency states the VAT in euro too, so it needs a rate.
    let id = e.draft().await;
    e.sql("UPDATE finance.customer_documents SET currency = 'USD' WHERE status = 'draft'")
        .await;
    let state = e.state(&id).await;
    assert_eq!(codes(&state), ["exchange_rate_missing"]);
    assert_eq!(state["problems"][0]["fix"], "exchange_rate");
    e.sql(&format!(
        "INSERT INTO core.exchange_rates (id, company_id, currency, rate_date, rate) VALUES (gen_random_uuid(), '{COMPANY}', 'USD', '2020-01-01', 0.9)"
    ))
    .await;
    assert_eq!(codes(&e.state(&id).await), Vec::<String>::new());
    assert_eq!(e.post(&id).await.0, StatusCode::OK);
    let xml = e.xml("foreign", &id).await;
    assert!(
        xml.contains("<cbc:TaxCurrencyCode>EUR</cbc:TaxCurrencyCode>"),
        "{xml}"
    );
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn settings_and_customer_fields_are_checked(db: PgPool) {
    let e = Env::new(db).await;
    let url = "/finance/einvoice-settings";
    for user in [SALES, VIEWER] {
        assert_eq!(
            e.call(user, Method::GET, url, json!({})).await.0,
            StatusCode::FORBIDDEN
        );
        assert_eq!(
            e.call(user, Method::PUT, url, json!({})).await.0,
            StatusCode::FORBIDDEN
        );
        let units = format!("{url}/units");
        assert_eq!(
            e.call(user, Method::PUT, &units, json!({ "code": "pcs" }))
                .await
                .0,
            StatusCode::FORBIDDEN
        );
    }
    for (body, word) in [
        (json!({ "peppol_id": "0208:0403170702" }), "peppol_id"),
        (json!({ "zero_vat_category": "S" }), "zero_vat_category"),
        (json!({ "zero_vat_category": "E" }), "zero_vat_reason"),
    ] {
        let (status, v) = e.call(ADMIN, Method::PUT, url, body).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{v}");
        assert!(text(&v["message"]).contains(word), "{v}");
    }
    // One field at a time leaves the others alone.
    e.settings(json!({ "peppol_id": "0208:0403170701", "zero_vat_category": "Z" }))
        .await;
    let s = e.settings(json!({ "required_to_post": true })).await;
    assert_eq!(
        (&s["peppol_id"], &s["zero_vat_category"]),
        (&json!("0208:0403170701"), &json!("Z"))
    );
    let s = e
        .settings(json!({ "peppol_id": "", "zero_vat_category": "" }))
        .await;
    assert_eq!(s["effective_peppol_id"], "0208:0123456749");
    assert!(s["zero_vat_category"].is_null());

    let units = format!("{url}/units");
    let (status, v) = e
        .call(
            ADMIN,
            Method::PUT,
            &units,
            json!({ "code": "pcs", "unece_code": "QQQ" }),
        )
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{v}");
    let (status, _) = e
        .call(
            ADMIN,
            Method::PUT,
            &units,
            json!({ "code": "nope", "unece_code": "H87" }),
        )
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // The customer: a wrong address is refused, a save that leaves the fields out keeps them.
    let uri = format!("/customers/{ALPHA}");
    let mut c = e.ok(Method::GET, &uri, json!({})).await;
    c["peppol_id"] = json!("0208:123");
    let (status, v) = e.call(ADMIN, Method::PUT, &uri, c.clone()).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{v}");
    c["peppol_id"] = json!("0208:0403170701");
    c["invoice_reference"] = json!("Dept 7");
    e.ok(Method::PUT, &uri, c.clone()).await;
    c.as_object_mut().unwrap().remove("peppol_id");
    c.as_object_mut().unwrap().remove("invoice_reference");
    c.as_object_mut().unwrap().remove("expected_version");
    let c = e.ok(Method::PUT, &uri, c).await;
    assert_eq!(
        (&c["peppol_id"], &c["invoice_reference"]),
        (&json!("0208:0403170701"), &json!("Dept 7"))
    );
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn another_company_sees_nothing(db: PgPool) {
    let e = Env::new(db).await;
    let id = e.draft().await;
    e.sql("INSERT INTO core.companies (id, name, vat_number) VALUES ('00000000-0000-7000-8000-0000000000ff', 'Other', 'BE0403170701');
           INSERT INTO core.users (id, email, display_name) VALUES ('00000000-0000-7000-8000-0000000000fe', 'other@example.com', 'Other');
           INSERT INTO core.user_companies (user_id, company_id, roles, is_default) VALUES ('00000000-0000-7000-8000-0000000000fe', '00000000-0000-7000-8000-0000000000ff', '{admin}', true)")
        .await;
    for (method, tail) in [
        (Method::GET, "einvoice"),
        (Method::GET, "einvoice/xml"),
        (Method::POST, "refresh-parties"),
    ] {
        let uri = format!("/customer-invoices/{id}/{tail}");
        let (status, v) = e.call("other@example.com", method, &uri, json!({})).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{tail}: {v}");
    }
    e.settings(json!({ "required_to_post": true })).await;
    let (_, s) = e
        .call(
            "other@example.com",
            Method::GET,
            "/finance/einvoice-settings",
            json!({}),
        )
        .await;
    assert_eq!(
        (&s["required_to_post"], &s["effective_peppol_id"]),
        (&json!(false), &json!("0208:0403170701"))
    );
}
