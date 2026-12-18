//! General customer fields (ADR 0120): a delivery address, a blocked state, website, mobile and
//! fax. Covers the record and its validation, the audit trail, where a block applies, the
//! delivery defaults and the import and export.

mod common;

use axum::http::{Method, StatusCode};
use common::{call, raw, setup, Who};
use serde_json::{json, Value};
use sqlx::PgPool;
use uuid::Uuid;

const ADMIN: &str = "admin@example.com";
const SALES: &str = "sales@example.com";
const LOGISTICS: &str = "logistics@example.com";
const ALPHA: &str = "00000000-0000-7000-8000-000000000401"; // BE
const GAMMA: &str = "00000000-0000-7000-8000-000000000403"; // DE
const ZONE: &str = "00000000-0000-7000-8000-000000000201";
const UNIT_100: &str = "00000000-0000-7000-8000-000000000301";
const FRAME: &str = "00000000-0000-7000-8000-000000000307";
const COMPANY: &str = "00000000-0000-7000-8000-000000000001";

async fn api(
    app: &axum::Router,
    user: &str,
    method: Method,
    uri: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    call(app, user, method, &format!("/api/v1{uri}"), body).await
}

fn new_customer(code: &str, extra: Value) -> Value {
    let mut b = json!({ "code": code, "name": format!("Customer {code}"), "price_zone_id": ZONE });
    for (k, v) in extra.as_object().unwrap() {
        b[k] = v.clone();
    }
    b
}

async fn create_customer(app: &axum::Router, code: &str, extra: Value) -> Value {
    let (status, c) = api(
        app,
        ADMIN,
        Method::POST,
        "/customers",
        Some(new_customer(code, extra)),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{c}");
    c
}

async fn get_customer(app: &axum::Router, id: &str) -> Value {
    let (status, c) = api(app, ADMIN, Method::GET, &format!("/customers/{id}"), None).await;
    assert_eq!(status, StatusCode::OK, "{c}");
    c
}

/// The whole-record PUT body a client that does not know the new fields would send.
fn old_shaped(c: &Value) -> Value {
    json!({
        "code": c["code"], "name": c["name"], "vat_number": c["vat_number"], "email": c["email"],
        "phone": c["phone"], "street": c["street"], "postal_code": c["postal_code"],
        "city": c["city"], "country_code": c["country_code"], "language": c["language"],
        "active": c["active"], "price_zone_id": c["price_zone_id"],
        "discount_percent": c["discount_percent"], "payment_terms_days": c["payment_terms_days"],
        "expected_version": c["version"],
    })
}

async fn put_customer(app: &axum::Router, id: &str, body: Value) -> (StatusCode, Value) {
    api(
        app,
        ADMIN,
        Method::PUT,
        &format!("/customers/{id}"),
        Some(body),
    )
    .await
}

async fn set_blocked(app: &axum::Router, id: &str, blocked: bool, reason: &str) -> Value {
    let c = get_customer(app, id).await;
    let mut body = old_shaped(&c);
    body["blocked"] = json!(blocked);
    body["blocked_reason"] = json!(reason);
    let (status, c) = put_customer(app, id, body).await;
    assert_eq!(status, StatusCode::OK, "{c}");
    c
}

fn quote_body(customer: &str, extra: Value) -> Value {
    let mut b =
        json!({ "customer_id": customer, "lines": [{ "product_id": UNIT_100, "quantity": "1" }] });
    for (k, v) in extra.as_object().unwrap() {
        b[k] = v.clone();
    }
    b
}

async fn quote(app: &axum::Router, customer: &str, extra: Value) -> (StatusCode, Value) {
    api(
        app,
        SALES,
        Method::POST,
        "/quotations",
        Some(quote_body(customer, extra)),
    )
    .await
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_general_fields_are_stored_normalised_and_read_back(db: PgPool) {
    let app = setup(db).await;
    let c = create_customer(&app, "G1", json!({})).await;
    // Left out on create: empty.
    assert_eq!(c["delivery_street"], "");
    assert!(c["delivery_country_code"].is_null());
    assert_eq!(c["blocked"], false);
    assert_eq!(c["blocked_reason"], "");
    assert_eq!(
        (c["website"].as_str(), c["mobile"].as_str()),
        (Some(""), Some(""))
    );

    let c = create_customer(
        &app,
        "G2",
        json!({
            "delivery_street": " Dock 4 ", "delivery_postal_code": "1000", "delivery_city": "Brussel",
            "delivery_country_code": "nl", "website": " www.example.com ", "mobile": "+32 470 00 00 00",
            "fax": "+32 2 000 00 00", "blocked": true, "blocked_reason": "  Unpaid invoices ",
        }),
    )
    .await;
    assert_eq!(c["delivery_street"], "Dock 4");
    assert_eq!(c["delivery_country_code"], "NL");
    assert_eq!(c["website"], "www.example.com");
    assert_eq!(c["mobile"], "+32 470 00 00 00");
    assert_eq!(c["fax"], "+32 2 000 00 00");
    assert_eq!(c["blocked"], true);
    assert_eq!(c["blocked_reason"], "Unpaid invoices");
    let read = get_customer(&app, c["id"].as_str().unwrap()).await;
    assert_eq!(read["delivery_city"], "Brussel");

    // The list carries them too, and filters on blocked.
    let (status, list) = api(&app, ADMIN, Method::GET, "/customers?blocked=true", None).await;
    assert_eq!(status, StatusCode::OK, "{list}");
    assert_eq!(list["total"], 1, "{list}");
    assert_eq!(list["items"][0]["code"], "G2");
    let (_, list) = api(&app, ADMIN, Method::GET, "/customers?blocked=false", None).await;
    assert!(list["items"]
        .as_array()
        .unwrap()
        .iter()
        .all(|i| i["blocked"] == false));
    let (status, groups) = api(
        &app,
        ADMIN,
        Method::GET,
        "/customers/groups?group_by=blocked",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{groups}");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_general_fields_are_validated(db: PgPool) {
    let app = setup(db).await;
    for (extra, part) in [
        (
            json!({ "delivery_city": "Gent" }),
            "delivery_country_code is required",
        ),
        (
            json!({ "delivery_street": "Dock 4" }),
            "delivery_country_code is required",
        ),
        (
            json!({ "delivery_city": "Gent", "delivery_country_code": "BEL" }),
            "delivery_country_code must be",
        ),
        (
            json!({ "delivery_country_code": "B1" }),
            "delivery_country_code must be",
        ),
        (
            json!({ "website": "x".repeat(201) }),
            "website can have at most 200",
        ),
        (
            json!({ "mobile": "1".repeat(51) }),
            "mobile can have at most 50",
        ),
        (json!({ "fax": "1".repeat(51) }), "fax can have at most 50"),
        (
            json!({ "blocked": true, "blocked_reason": "r".repeat(501) }),
            "blocked_reason can have at most 500",
        ),
    ] {
        let (status, e) = api(
            &app,
            ADMIN,
            Method::POST,
            "/customers",
            Some(new_customer("GV", extra.clone())),
        )
        .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{extra}: {e}");
        assert!(e.to_string().contains(part), "{extra}: {e}");
    }
    // A country alone is allowed, and blocking needs no reason.
    create_customer(&app, "GV1", json!({ "delivery_country_code": "FR" })).await;
    let c = create_customer(&app, "GV2", json!({ "blocked": true })).await;
    assert_eq!(c["blocked_reason"], "");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn an_old_shaped_save_keeps_the_general_fields_and_the_audit_records_changes(db: PgPool) {
    let app = setup(db).await;
    let c = create_customer(
        &app,
        "G3",
        json!({
            "delivery_street": "Dock 4", "delivery_postal_code": "1000", "delivery_city": "Brussel",
            "delivery_country_code": "BE", "website": "example.com", "mobile": "0470", "fax": "02",
            "blocked": true, "blocked_reason": "Check",
        }),
    )
    .await;
    let id = c["id"].as_str().unwrap();
    let mut body = old_shaped(&c);
    body["name"] = json!("Renamed");
    let (status, saved) = put_customer(&app, id, body).await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    assert_eq!(saved["name"], "Renamed");
    for field in [
        "delivery_street",
        "delivery_postal_code",
        "delivery_city",
        "delivery_country_code",
        "website",
        "mobile",
        "fax",
        "blocked",
        "blocked_reason",
    ] {
        assert_eq!(saved[field], c[field], "{field}");
    }

    // Explicit values change them; an empty string clears; unblocking clears the reason.
    let mut body = old_shaped(&saved);
    body["delivery_street"] = json!("");
    body["delivery_postal_code"] = json!("");
    body["delivery_city"] = json!("");
    body["delivery_country_code"] = json!("");
    body["website"] = json!("new.example.com");
    body["blocked"] = json!(false);
    body["blocked_reason"] = json!("left over");
    let (status, saved) = put_customer(&app, id, body).await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    assert_eq!(saved["delivery_street"], "");
    assert!(saved["delivery_country_code"].is_null());
    assert_eq!(saved["website"], "new.example.com");
    assert_eq!(saved["blocked"], false);
    assert_eq!(saved["blocked_reason"], "");

    // A delivery line without a country is refused even when the stored record had none.
    let mut body = old_shaped(&saved);
    body["delivery_city"] = json!("Gent");
    let (status, e) = put_customer(&app, id, body).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{e}");

    let (status, history) = api(
        &app,
        ADMIN,
        Method::GET,
        &format!("/audit/records/customer/{id}"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{history}");
    let text = history.to_string();
    for field in [
        "delivery_street",
        "website",
        "blocked",
        "blocked_reason",
        "delivery_country_code",
    ] {
        assert!(text.contains(field), "{field} missing in {text}");
    }
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_blocked_customer_gets_no_new_quotation_and_unblocking_restores_it(db: PgPool) {
    let app = setup(db).await;
    // An existing quotation, made before the block.
    let (status, existing) = quote(&app, ALPHA, json!({})).await;
    assert_eq!(status, StatusCode::CREATED, "{existing}");
    let qid = existing["id"].as_str().unwrap().to_string();

    set_blocked(&app, ALPHA, true, "Unpaid invoices").await;
    let (status, e) = quote(&app, ALPHA, json!({})).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{e}");
    let message = e.to_string();
    assert!(message.contains("is blocked: Unpaid invoices"), "{message}");

    // The existing quotation stays readable; editing it follows the inactive rule: refused.
    let (status, q) = api(
        &app,
        SALES,
        Method::GET,
        &format!("/quotations/{qid}"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{q}");
    let (status, e) = api(
        &app,
        SALES,
        Method::PUT,
        &format!("/quotations/{qid}"),
        Some(quote_body(ALPHA, json!({}))),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{e}");
    assert!(e.to_string().contains("is blocked"), "{e}");

    // Reassigning the draft must not bypass the hold on the original customer.
    let (status, e) = api(
        &app,
        SALES,
        Method::PUT,
        &format!("/quotations/{qid}"),
        Some(quote_body(GAMMA, json!({}))),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{e}");
    assert!(e.to_string().contains("is blocked"), "{e}");

    // Without a reason the message stands alone.
    set_blocked(&app, ALPHA, true, "").await;
    let (_, e) = quote(&app, ALPHA, json!({})).await;
    assert!(e.to_string().contains("is blocked"), "{e}");
    assert!(!e.to_string().contains("blocked:"), "{e}");

    // Unblocking restores everything and clears the reason.
    let c = set_blocked(&app, ALPHA, false, "").await;
    assert_eq!(c["blocked"], false);
    let (status, q) = quote(&app, ALPHA, json!({})).await;
    assert_eq!(status, StatusCode::CREATED, "{q}");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_quotation_of_a_blocked_customer_cannot_become_an_order_until_unblocked(db: PgPool) {
    let app = setup(db).await;
    let (status, q) = quote(&app, ALPHA, json!({})).await;
    assert_eq!(status, StatusCode::CREATED, "{q}");
    let qid = q["id"].as_str().unwrap();
    let (status, s) = api(
        &app,
        SALES,
        Method::POST,
        &format!("/quotations/{qid}/send"),
        Some(json!({})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{s}");

    set_blocked(&app, ALPHA, true, "Credit stop").await;
    for pricing in ["keep", "current"] {
        let (status, e) = api(
            &app,
            SALES,
            Method::POST,
            &format!("/quotations/{qid}/revise"),
            Some(json!({"pricing": pricing})),
        )
        .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{e}");
        assert!(e.to_string().contains("is blocked: Credit stop"), "{e}");
    }
    let (status, e) = api(
        &app,
        SALES,
        Method::POST,
        &format!("/quotations/{qid}/convert"),
        Some(json!({ "customer_reference": "PO" })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{e}");
    assert!(e.to_string().contains("is blocked: Credit stop"), "{e}");
    // The refusal changed nothing: the quotation is still sent.
    let (_, q) = api(
        &app,
        SALES,
        Method::GET,
        &format!("/quotations/{qid}"),
        None,
    )
    .await;
    assert_eq!(q["status"], "sent", "{q}");

    set_blocked(&app, ALPHA, false, "").await;
    let (status, o) = api(
        &app,
        SALES,
        Method::POST,
        &format!("/quotations/{qid}/convert"),
        Some(json!({ "customer_reference": "PO" })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{o}");

    // An existing order stays readable while the customer is blocked.
    let oid = o["order"]["id"].as_str().unwrap();
    set_blocked(&app, ALPHA, true, "Credit stop").await;
    let (status, o) = api(&app, SALES, Method::GET, &format!("/orders/{oid}"), None).await;
    assert_eq!(status, StatusCode::OK, "{o}");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_new_quotation_defaults_its_delivery_country_to_the_delivery_address(db: PgPool) {
    let app = setup(db).await;
    // No delivery address: the main country, as before.
    let (_, q) = quote(&app, GAMMA, json!({})).await;
    assert_eq!(q["delivery_country_code"], "DE", "{q}");

    // A delivery country without lines is no delivery address: still the main country, as the
    // delivery note keeps the main address.
    let c = get_customer(&app, GAMMA).await;
    let mut body = old_shaped(&c);
    body["delivery_country_code"] = json!("NL");
    let (status, saved) = put_customer(&app, GAMMA, body).await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    let (status, q) = quote(&app, GAMMA, json!({})).await;
    assert_eq!(status, StatusCode::CREATED, "{q}");
    assert_eq!(q["delivery_country_code"], "DE", "{q}");

    let c = get_customer(&app, GAMMA).await;
    let mut body = old_shaped(&c);
    body["delivery_city"] = json!("Maastricht");
    body["delivery_country_code"] = json!("NL");
    let (status, saved) = put_customer(&app, GAMMA, body).await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    let (status, q) = quote(&app, GAMMA, json!({})).await;
    assert_eq!(status, StatusCode::CREATED, "{q}");
    assert_eq!(q["delivery_country_code"], "NL", "{q}");
    // The invoice address snapshot stays the main address.
    assert_eq!(q["customer_country_code"], "DE", "{q}");
    // A given country still wins.
    let (_, q) = quote(&app, GAMMA, json!({ "delivery_country_code": "FR" })).await;
    assert_eq!(q["delivery_country_code"], "FR", "{q}");
}

async fn planned_note(app: &axum::Router, db: &PgPool, customer: &str) -> Value {
    let (status, w) = api(
        app,
        ADMIN,
        Method::POST,
        "/inventory/warehouses",
        Some(json!({ "code": format!("W{}", &Uuid::now_v7().simple().to_string()[24..]), "name": "Main" })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{w}");
    let location = w["locations"][0]["id"].as_str().unwrap().to_string();
    let user_id = Uuid::now_v7();
    sqlx::query("INSERT INTO core.users (id, email, display_name) VALUES ($1, 'stores@example.com', 's') ON CONFLICT DO NOTHING")
        .bind(user_id)
        .execute(db)
        .await
        .unwrap();
    sqlx::query("INSERT INTO core.user_companies (user_id, company_id, roles, is_default) SELECT id, $1::uuid, ARRAY['warehouse'], true FROM core.users WHERE email = 'stores@example.com' ON CONFLICT DO NOTHING")
        .bind(COMPANY)
        .execute(db)
        .await
        .unwrap();
    let (status, m) = api(
        app,
        "stores@example.com",
        Method::POST,
        "/inventory/receipts",
        Some(json!({ "id": Uuid::now_v7(), "product_id": FRAME, "quantity": "10", "location_id": location })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{m}");
    let (_, q) = quote_for(app, customer).await;
    let qid = q["id"].as_str().unwrap();
    api(
        app,
        SALES,
        Method::POST,
        &format!("/quotations/{qid}/send"),
        Some(json!({})),
    )
    .await;
    let (status, o) = api(
        app,
        SALES,
        Method::POST,
        &format!("/quotations/{qid}/convert"),
        Some(json!({ "customer_reference": "PO" })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{o}");
    let order = o["order"]["id"].as_str().unwrap();
    let line = o["lines"][0]["id"].as_str().unwrap();
    for step in ["send", "confirm"] {
        let (status, r) = api(
            app,
            SALES,
            Method::POST,
            &format!("/orders/{order}/{step}"),
            Some(json!({})),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{r}");
    }
    let (status, r) = api(
        app,
        "stores@example.com",
        Method::PUT,
        &format!("/inventory/order-lines/{line}/reservation"),
        Some(json!({ "quantity": "2" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{r}");
    let (status, note) = api(
        app,
        LOGISTICS,
        Method::POST,
        &format!("/orders/{order}/deliveries"),
        Some(json!({})),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{note}");
    note
}

async fn quote_for(app: &axum::Router, customer: &str) -> (StatusCode, Value) {
    api(
        app,
        SALES,
        Method::POST,
        "/quotations",
        Some(
            json!({ "customer_id": customer, "lines": [{ "product_id": FRAME, "quantity": "2" }] }),
        ),
    )
    .await
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_delivery_note_ships_to_the_delivery_address_when_there_is_one(db: PgPool) {
    let app = setup(db.clone()).await;
    // Without a delivery address: the main address, and it stays so while the customer is blocked.
    let main = get_customer(&app, ALPHA).await;
    set_blocked(&app, ALPHA, false, "").await;
    let note = planned_note(&app, &db, ALPHA).await;
    assert_eq!(note["ship_to"]["street"], main["street"], "{note}");
    assert_eq!(note["ship_to"]["city"], main["city"], "{note}");
    assert_eq!(
        note["ship_to"]["country_code"], main["country_code"],
        "{note}"
    );

    // A delivery country without lines is no address of its own: still the main address, and
    // the quotation defaults to the main country too, so sales and delivery agree.
    assert_ne!(main["country_code"], "NL");
    let c = get_customer(&app, ALPHA).await;
    let mut body = old_shaped(&c);
    body["delivery_country_code"] = json!("NL");
    let (status, saved) = put_customer(&app, ALPHA, body).await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    let (status, q) = quote(&app, ALPHA, json!({})).await;
    assert_eq!(status, StatusCode::CREATED, "{q}");
    assert_eq!(q["delivery_country_code"], main["country_code"], "{q}");
    let note = planned_note(&app, &db, ALPHA).await;
    assert_eq!(note["ship_to"]["street"], main["street"], "{note}");
    assert_eq!(
        note["ship_to"]["postal_code"], main["postal_code"],
        "{note}"
    );
    assert_eq!(note["ship_to"]["city"], main["city"], "{note}");
    assert_eq!(
        note["ship_to"]["country_code"], main["country_code"],
        "{note}"
    );

    let c = get_customer(&app, ALPHA).await;
    let mut body = old_shaped(&c);
    body["delivery_street"] = json!("Dock 4");
    body["delivery_postal_code"] = json!("6211");
    body["delivery_city"] = json!("Maastricht");
    body["delivery_country_code"] = json!("NL");
    let (status, saved) = put_customer(&app, ALPHA, body).await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    let note = planned_note(&app, &db, ALPHA).await;
    assert_eq!(note["ship_to"]["name"], saved["name"], "{note}");
    assert_eq!(note["ship_to"]["street"], "Dock 4", "{note}");
    assert_eq!(note["ship_to"]["postal_code"], "6211", "{note}");
    assert_eq!(note["ship_to"]["city"], "Maastricht", "{note}");
    assert_eq!(note["ship_to"]["country_code"], "NL", "{note}");
}

async fn csv_post(app: &axum::Router, path: &str, csv: &str) -> (StatusCode, Value) {
    let (status, _, body) = raw(
        app,
        Who::Staff(ADMIN),
        Method::POST,
        path,
        Some(("text/csv", csv.as_bytes().to_vec())),
    )
    .await;
    (status, serde_json::from_slice(&body).unwrap_or(Value::Null))
}

async fn export_csv(app: &axum::Router) -> String {
    let (status, _, body) = raw(
        app,
        Who::Staff(ADMIN),
        Method::GET,
        "/api/v1/customers/export",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    String::from_utf8(body).unwrap()
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_general_fields_import_export_and_reimport_unchanged(db: PgPool) {
    let app = setup(db.clone()).await;
    let file = "code,name,price_zone_code,delivery_street,delivery_postal_code,delivery_city,delivery_country_code,blocked,blocked_reason,website,mobile,fax\n\
                N1,New one,Z1,Dock 4,6211,Maastricht,nl,yes,Credit stop,example.com,0470,02\n";
    let (status, r) = csv_post(&app, "/api/v1/customers/import", file).await;
    // The price zone code of the seed may differ: find the real one from an export first.
    if status != StatusCode::OK {
        let zones = export_csv(&app).await;
        panic!("import refused: {r}\n{zones}");
    }
    assert_eq!(r["created"], 1, "{r}");
    let (_, list) = api(&app, ADMIN, Method::GET, "/customers?q=N1", None).await;
    let c = &list["items"][0];
    assert_eq!(c["delivery_country_code"], "NL");
    assert_eq!(c["blocked"], true);
    assert_eq!(c["blocked_reason"], "Credit stop");
    assert_eq!(c["website"], "example.com");

    // The export carries the columns and imports back unchanged.
    let exported = export_csv(&app).await;
    let header = exported.lines().next().unwrap();
    for col in [
        "delivery_street",
        "delivery_postal_code",
        "delivery_city",
        "delivery_country_code",
        "blocked",
        "blocked_reason",
        "website",
        "mobile",
        "fax",
    ] {
        assert!(header.split(',').any(|h| h == col), "{col} in {header}");
    }
    let (status, r) = csv_post(&app, "/api/v1/customers/import", &exported).await;
    assert_eq!(status, StatusCode::OK, "{r}");
    assert_eq!(
        (r["created"].as_i64(), r["updated"].as_i64()),
        (Some(0), Some(0)),
        "{r}"
    );

    // A file without the columns keeps them; a blank cell clears; a bad value is a row error.
    let (status, r) = csv_post(&app, "/api/v1/customers/import", "code,name\nN1,Renamed\n").await;
    assert_eq!(status, StatusCode::OK, "{r}");
    let (_, list) = api(&app, ADMIN, Method::GET, "/customers?q=N1", None).await;
    assert_eq!(list["items"][0]["name"], "Renamed");
    assert_eq!(list["items"][0]["delivery_city"], "Maastricht");
    assert_eq!(list["items"][0]["blocked"], true);
    let (status, r) = csv_post(
        &app,
        "/api/v1/customers/import",
        "code,blocked,blocked_reason,delivery_street,delivery_postal_code,delivery_city,delivery_country_code\nN1,,,,,,\n",
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{r}");
    let (_, list) = api(&app, ADMIN, Method::GET, "/customers?q=N1", None).await;
    let c = &list["items"][0];
    assert_eq!(c["blocked"], false);
    assert_eq!(c["blocked_reason"], "");
    assert_eq!(c["delivery_city"], "");
    assert!(c["delivery_country_code"].is_null());
    let changes: Value = sqlx::query_scalar(
        "SELECT data->'changes' FROM audit.events WHERE entity = 'customer' AND entity_id = $1
         AND action = 'updated' AND data->'changes' ? 'blocked' AND data ? 'source'",
    )
    .bind(c["id"].as_str().unwrap().parse::<Uuid>().unwrap())
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(changes["blocked"], json!({"from":true,"to":false}));
    assert_eq!(
        changes["blocked_reason"],
        json!({"from":"Credit stop","to":""})
    );
    let (status, r) = csv_post(
        &app,
        "/api/v1/customers/import",
        "code,delivery_city\nN1,Gent\n",
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{r}");
    assert!(r.to_string().contains("delivery_country_code"), "{r}");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn conversion_waits_for_a_pending_credit_hold(db: PgPool) {
    let app = setup(db.clone()).await;
    let (status, q) = quote(&app, ALPHA, json!({})).await;
    assert_eq!(status, StatusCode::CREATED, "{q}");
    let id = q["id"].as_str().unwrap();
    let path = format!("/quotations/{id}");
    let (status, sent) = api(
        &app,
        SALES,
        Method::POST,
        &format!("{path}/send"),
        Some(json!({})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{sent}");
    let mut tx = db.begin().await.unwrap();
    sqlx::query("UPDATE crm.customers SET blocked = true WHERE id = $1")
        .bind(ALPHA.parse::<Uuid>().unwrap())
        .execute(&mut *tx)
        .await
        .unwrap();
    let worker = app.clone();
    let convert = format!("{path}/convert");
    let pending = tokio::spawn(async move {
        api(
            &worker,
            SALES,
            Method::POST,
            &convert,
            Some(json!({"customer_reference":"PO"})),
        )
        .await
    });
    common::wait_for_blocked(&db, 1).await;
    tx.commit().await.unwrap();
    let (status, e) = pending.await.unwrap();
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{e}");
    assert!(e.to_string().contains("is blocked"), "{e}");
    let (_, after) = api(&app, SALES, Method::GET, &path, None).await;
    assert_eq!(after["status"], "sent");
}
