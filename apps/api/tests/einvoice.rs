//! Customer documents as electronic invoices (ADR 0132): what is reported on a draft, what blocks
//! posting, what is stored, and who may see and change what.
//!
//! With `EINVOICE_OUT=<folder>` the XML these tests make is written there, for
//! `scripts/validate-einvoices <files>`.

mod common;

use axum::http::{Method, StatusCode};
use common::{call, raw, setup_test_environment};
use serde_json::{json, Value};
use sqlx::PgPool;
use uuid::Uuid;

const ADMIN: &str = "admin@example.com";
const SALES: &str = "sales@example.com";
const VIEWER: &str = "viewer@example.com";
const COMPANY: &str = "00000000-0000-7000-8000-000000000001";
const ALPHA: &str = "00000000-0000-7000-8000-000000000401";
const FRAME: &str = "00000000-0000-7000-8000-000000000307";

struct Env {
    app: axum::Router,
    db: PgPool,
}

fn text(v: &Value) -> String {
    v.as_str().unwrap_or_else(|| panic!("{v}")).to_string()
}

fn codes(state: &Value) -> Vec<String> {
    state["problems"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| text(&p["code"]))
        .collect()
}

impl Env {
    async fn new(db: PgPool) -> Self {
        let app = setup_test_environment(db.clone()).await;
        let e = Env { app, db };
        e.sql("UPDATE products.products SET included_in_turnover = true")
            .await;
        e
    }

    async fn sql(&self, sql: &str) {
        sqlx::raw_sql(sqlx::AssertSqlSafe(sql.to_string()))
            .execute(&self.db)
            .await
            .unwrap();
    }

    async fn call(
        &self,
        user: &str,
        method: Method,
        uri: &str,
        body: Value,
    ) -> (StatusCode, Value) {
        let body = (method != Method::GET).then_some(body);
        call(&self.app, user, method, &format!("/api/v1{uri}"), body).await
    }

    async fn ok(&self, method: Method, uri: &str, body: Value) -> Value {
        let (status, v) = self.call(ADMIN, method.clone(), uri, body).await;
        assert!(status.is_success(), "{method} {uri}: {status} {v}");
        v
    }

    async fn state(&self, id: &str) -> Value {
        self.ok(
            Method::GET,
            &format!("/customer-invoices/{id}/einvoice"),
            json!({}),
        )
        .await
    }

    async fn settings(&self, body: Value) -> Value {
        self.ok(Method::PUT, "/finance/einvoice-settings", body)
            .await
    }

    async fn post(&self, id: &str) -> (StatusCode, Value) {
        self.call(
            ADMIN,
            Method::POST,
            &format!("/customer-invoices/{id}/post"),
            json!({}),
        )
        .await
    }

    async fn xml(&self, name: &str, id: &str) -> String {
        let (status, headers, bytes) = raw(
            &self.app,
            common::Who::Staff(ADMIN),
            Method::GET,
            &format!("/api/v1/customer-invoices/{id}/einvoice/xml"),
            None,
        )
        .await;
        let xml = String::from_utf8(bytes).unwrap();
        assert_eq!(status, StatusCode::OK, "{xml}");
        assert_eq!(headers["content-type"], "application/xml");
        assert_eq!(headers["cache-control"], "private, no-store");
        if let Ok(folder) = std::env::var("EINVOICE_OUT") {
            std::fs::create_dir_all(&folder).unwrap();
            std::fs::write(format!("{folder}/{name}.xml"), &xml).unwrap();
        }
        xml
    }

    /// A draft invoice for three frames that were ordered, picked and shipped.
    async fn draft(&self) -> String {
        let p = Method::POST;
        let code = Uuid::now_v7().simple().to_string();
        let wh = self
            .ok(
                p.clone(),
                "/inventory/warehouses",
                json!({ "code": &code[20..], "name": code }),
            )
            .await;
        let at = text(&wh["locations"][0]["id"]);
        self.ok(
            p.clone(),
            "/inventory/receipts",
            json!({ "id": Uuid::now_v7(), "location_id": at, "product_id": FRAME, "quantity": "3" }),
        )
        .await;
        let quote = self
            .ok(
                p.clone(),
                "/quotations",
                json!({ "customer_id": ALPHA, "purpose": "stock", "lines": [{ "product_id": FRAME, "quantity": "3" }] }),
            )
            .await;
        let quote = text(&quote["id"]);
        self.ok(p.clone(), &format!("/quotations/{quote}/send"), json!({}))
            .await;
        let order = self
            .ok(
                p.clone(),
                &format!("/quotations/{quote}/convert"),
                json!({ "customer_reference": "PO-778" }),
            )
            .await;
        let line = text(&order["lines"][0]["id"]);
        let order = text(&order["order"]["id"]);
        self.ok(p.clone(), &format!("/orders/{order}/send"), json!({}))
            .await;
        self.ok(p.clone(), &format!("/orders/{order}/confirm"), json!({}))
            .await;
        self.ok(
            Method::PUT,
            &format!("/inventory/order-lines/{line}/reservation"),
            json!({ "quantity": "3" }),
        )
        .await;
        let note = self
            .ok(p.clone(), &format!("/orders/{order}/deliveries"), json!({}))
            .await;
        let shipped = self
            .ok(
                p.clone(),
                &format!("/deliveries/{}/ship", text(&note["id"])),
                json!({}),
            )
            .await;
        let draft = self
            .ok(
                p,
                "/customer-invoices",
                json!({
                    "delivery_note_id": shipped["id"],
                    "document_date": chrono::Utc::now().date_naive(),
                    "lines": [{ "delivery_line_id": shipped["lines"][0]["id"], "quantity": "3" }],
                }),
            )
            .await;
        text(&draft["document"]["id"])
    }
}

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
    e.sql(&format!(
        "UPDATE core.companies SET iban = 'BE68 5390 0754 7034' WHERE id = '{COMPANY}'"
    ))
    .await;
    let (status, posted) = e.post(&id).await;
    assert_eq!(status, StatusCode::OK, "{posted}");
    let number = text(&posted["document"]["number"]);
    assert!(number.ends_with("-000001"), "{number}");

    // What was stored is what is downloaded, whatever changes later.
    let xml = e.xml("invoice", &id).await;
    for part in [
        format!("<cbc:ID>{number}</cbc:ID>"),
        "<cbc:EndpointID schemeID=\"0208\">0000000097</cbc:EndpointID>".into(),
        "<cbc:BuyerReference>PO-778</cbc:BuyerReference>".into(),
        "unitCode=\"H87\"".into(),
        "BE68539007547034".into(),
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
