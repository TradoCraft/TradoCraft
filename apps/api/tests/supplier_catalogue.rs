//! Supplier catalogues (ADR 0112): dated price sets with quantity breaks, the supplier's discount
//! and price flags, and the imports of supplier products and supplier prices.

mod common;

use axum::http::{Method, StatusCode};
use chrono::{Days, NaiveDate};
use common::{call, dec, raw, setup, Who};
use rust_decimal::Decimal;
use serde_json::{json, Value};
use sqlx::PgPool;

const ADMIN: &str = "admin@example.com";
const VIEWER: &str = "viewer@example.com";
const SALES: &str = "sales@example.com";
const FRAME: &str = "00000000-0000-7000-8000-000000000307"; // FRAME-A
const PROFILE: &str = "00000000-0000-7000-8000-000000000308"; // PROFILE-40
const BOLT: &str = "00000000-0000-7000-8000-000000000309"; // BOLT-M8

async fn api(
    app: &axum::Router,
    user: &str,
    method: Method,
    uri: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    call(app, user, method, &format!("/api/v1{uri}"), body).await
}
async fn post(app: &axum::Router, uri: &str, body: Value) -> (StatusCode, Value) {
    api(app, ADMIN, Method::POST, uri, Some(body)).await
}
async fn put(app: &axum::Router, uri: &str, body: Value) -> (StatusCode, Value) {
    api(app, ADMIN, Method::PUT, uri, Some(body)).await
}
async fn get(app: &axum::Router, uri: &str) -> (StatusCode, Value) {
    api(app, ADMIN, Method::GET, uri, None).await
}

fn q(s: &str) -> Decimal {
    s.parse().unwrap()
}

fn today() -> NaiveDate {
    chrono::Utc::now().date_naive()
}
fn in_days(days: u64) -> NaiveDate {
    today().checked_add_days(Days::new(days)).unwrap()
}
fn days_ago(days: u64) -> NaiveDate {
    today().checked_sub_days(Days::new(days)).unwrap()
}

async fn supplier(app: &axum::Router, name: &str, code: &str, discount: &str) -> String {
    let (status, s) = post(
        app,
        "/suppliers",
        json!({ "name": name, "code": code, "country": "de", "discount_percent": discount }),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{s}");
    assert_eq!(dec(&s["discount_percent"]), q(discount));
    s["id"].as_str().unwrap().into()
}

/// `(valid_from, in_effect, planned, [(min_quantity, unit_price)])` of one listed set.
type Set = (String, bool, bool, Vec<(Decimal, Decimal)>);

/// The listed price sets.
fn sets(v: &Value) -> Vec<Set> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|s| {
            (
                s["valid_from"].as_str().unwrap().to_string(),
                s["in_effect"].as_bool().unwrap(),
                s["planned"].as_bool().unwrap(),
                s["breaks"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|b| (dec(&b["min_quantity"]), dec(&b["unit_price"])))
                    .collect(),
            )
        })
        .collect()
}

// ---------------------------------------------------------------------------------------------
// Price sets
// ---------------------------------------------------------------------------------------------

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn price_sets_have_breaks_start_dates_and_a_discount(db: PgPool) {
    let app = setup(db).await;
    let s = supplier(&app, "Acme", "ACME", "10").await;
    let base = format!("/suppliers/{s}/products/{BOLT}");

    // A supplier product without a price: nothing is in effect.
    let (status, sp) = post(&app, &base, json!({ "moq": "10", "order_multiple": "5" })).await;
    assert_eq!(status, StatusCode::OK, "{sp}");
    assert!(sp["unit_price"].is_null(), "{sp}");
    assert!(sp["net_unit_price"].is_null());
    assert_eq!(dec(&sp["order_multiple"]), q("5"));
    let (status, _) = get(&app, &format!("{base}/price")).await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // A set that started a month ago, with a break at 100.
    let past = days_ago(30);
    let (status, list) = put(
        &app,
        &format!("{base}/prices"),
        json!({ "valid_from": past, "breaks": [
            { "min_quantity": "100", "unit_price": "0.80" },
            { "min_quantity": "10", "unit_price": "1.00" } ] }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{list}");
    assert_eq!(
        sets(&list),
        vec![(
            past.to_string(),
            true,
            false,
            vec![(q("10"), q("1")), (q("100"), q("0.8"))]
        )]
    );

    // The supplier product shows the price at its minimum quantity, and the price after discount.
    let (_, listed) = get(&app, &format!("/suppliers/{s}/products")).await;
    assert_eq!(dec(&listed[0]["unit_price"]), q("1"));
    assert_eq!(dec(&listed[0]["net_unit_price"]), q("0.9"));

    // Quotes: by quantity, below every break, and by date.
    let (_, quote) = get(&app, &format!("{base}/price")).await;
    assert_eq!(
        (dec(&quote["list"]), dec(&quote["net"])),
        (q("1"), q("0.9"))
    );
    assert_eq!(quote["valid_from"], past.to_string());
    let (_, quote) = get(&app, &format!("{base}/price?quantity=250")).await;
    assert_eq!(
        (dec(&quote["list"]), dec(&quote["net"])),
        (q("0.8"), q("0.72"))
    );
    let (status, _) = get(&app, &format!("{base}/price?quantity=9")).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "below every break");
    let (status, _) = get(&app, &format!("{base}/price?date={}", days_ago(31))).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "before the first set");

    // A planned set replaces the earlier one entirely from its start date: no break at 100.
    let next = in_days(30);
    let (status, list) = put(
        &app,
        &format!("{base}/prices"),
        json!({ "valid_from": next, "breaks": [{ "min_quantity": "10", "unit_price": "1.10" }] }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{list}");
    let listed = sets(&list);
    assert_eq!(listed.len(), 2);
    assert_eq!(
        (listed[0].1, listed[0].2),
        (false, true),
        "planned, newest first"
    );
    assert_eq!((listed[1].1, listed[1].2), (true, false));
    let (_, quote) = get(&app, &format!("{base}/price?quantity=250&date={next}")).await;
    assert_eq!(dec(&quote["list"]), q("1.1"));
    let (_, quote) = get(&app, &format!("{base}/price?quantity=250")).await;
    assert_eq!(
        dec(&quote["list"]),
        q("0.8"),
        "today the old set still applies"
    );

    // A non-discountable product keeps its list price; one priced on request has no price.
    let (status, sp) = post(
        &app,
        &base,
        json!({ "moq": "10", "non_discountable": true }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{sp}");
    assert_eq!(dec(&sp["net_unit_price"]), q("1"));
    assert_eq!(
        dec(&sp["order_multiple"]),
        q("5"),
        "an omitted field keeps its value"
    );
    let (_, quote) = get(&app, &format!("{base}/price")).await;
    assert_eq!(dec(&quote["net"]), q("1"));
    let (_, sp) = post(
        &app,
        &base,
        json!({ "moq": "10", "price_on_request": true, "order_multiple": "0",
                "url": " https://example.com/bolt.pdf " }),
    )
    .await;
    assert!(sp["unit_price"].is_null(), "{sp}");
    assert!(sp["order_multiple"].is_null(), "zero removes the multiple");
    assert_eq!(sp["url"], "https://example.com/bolt.pdf");
    assert_eq!(sp["non_discountable"], true);
    let (status, _) = get(&app, &format!("{base}/price")).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn prices_in_effect_are_history_and_planned_ones_can_change(db: PgPool) {
    let app = setup(db.clone()).await;
    let s = supplier(&app, "Acme", "ACME", "0").await;
    let base = format!("/suppliers/{s}/products/{BOLT}");
    let prices = format!("{base}/prices");
    post(&app, &base, json!({})).await;

    let past = days_ago(5);
    let set = |from: NaiveDate, price: &str| json!({ "valid_from": from, "breaks": [{ "min_quantity": "1", "unit_price": price }] });
    let (status, _) = put(&app, &prices, set(past, "2")).await;
    assert_eq!(status, StatusCode::OK);
    // The same set again is fine and changes nothing; another price for it is refused.
    let (status, _) = put(&app, &prices, set(past, "2.0")).await;
    assert_eq!(status, StatusCode::OK);
    let (status, err) = put(&app, &prices, set(past, "3")).await;
    assert_eq!(status, StatusCode::CONFLICT, "{err}");
    let (status, err) = put(&app, &prices, set(today(), "3")).await;
    assert_eq!(status, StatusCode::OK, "a new set may start today: {err}");
    let (status, _) = put(&app, &prices, set(today(), "4")).await;
    assert_eq!(status, StatusCode::CONFLICT, "today's set is in effect");
    let (status, _) = api(
        &app,
        ADMIN,
        Method::DELETE,
        &format!("{prices}/{past}"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);

    // A planned set is corrected and deleted freely.
    let next = in_days(10);
    put(&app, &prices, set(next, "5")).await;
    let (status, list) = put(
        &app,
        &prices,
        json!({ "valid_from": next, "breaks": [
            { "min_quantity": "1", "unit_price": "5.5" }, { "min_quantity": "50", "unit_price": "5" } ] }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{list}");
    assert_eq!(
        sets(&list)[0].3,
        vec![(q("1"), q("5.5")), (q("50"), q("5"))]
    );
    let (status, _) = api(
        &app,
        ADMIN,
        Method::DELETE,
        &format!("{prices}/{next}"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _) = api(
        &app,
        ADMIN,
        Method::DELETE,
        &format!("{prices}/{next}"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (_, list) = get(&app, &prices).await;
    assert_eq!(sets(&list).len(), 2);

    // The changes are in the audit trail of the supplier product.
    let actions: Vec<String> = sqlx::query_scalar(
        "SELECT action FROM audit.events WHERE entity = 'supplier_product'
         AND action LIKE 'prices_%' ORDER BY occurred_at, id",
    )
    .fetch_all(&db)
    .await
    .unwrap();
    assert_eq!(
        actions,
        [
            "prices_added",
            "prices_added",
            "prices_added",
            "prices_corrected",
            "prices_deleted"
        ]
    );

    // Bad input.
    for body in [
        json!({ "valid_from": next, "breaks": [] }),
        json!({ "valid_from": next, "breaks": [{ "min_quantity": "0", "unit_price": "1" }] }),
        json!({ "valid_from": next, "breaks": [{ "min_quantity": "1", "unit_price": "-1" }] }),
        json!({ "valid_from": next, "breaks": [
            { "min_quantity": "1", "unit_price": "1" }, { "min_quantity": "1.0", "unit_price": "2" } ] }),
    ] {
        let (status, err) = put(&app, &prices, body.clone()).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body} -> {err}");
    }
    // Reading needs purchasing.read, writing purchasing.write; an unknown pair is 404.
    let (status, _) = api(&app, VIEWER, Method::GET, &prices, None).await;
    assert_eq!(status, StatusCode::OK);
    let (status, _) = api(&app, VIEWER, Method::PUT, &prices, Some(set(next, "1"))).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, _) = api(&app, SALES, Method::GET, &prices, None).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, _) = get(&app, &format!("/suppliers/{s}/products/{FRAME}/prices")).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_unit_price_of_a_supplier_product_starts_today_when_it_changes(db: PgPool) {
    let app = setup(db).await;
    let s = supplier(&app, "Acme", "ACME", "0").await;
    let base = format!("/suppliers/{s}/products/{BOLT}");
    let (_, sp) = post(&app, &base, json!({ "unit_price": "2.50" })).await;
    assert_eq!(dec(&sp["unit_price"]), q("2.5"));
    // The same price again, or no price at all, adds nothing.
    post(
        &app,
        &base,
        json!({ "unit_price": "2.5", "lead_time_days": 3 }),
    )
    .await;
    post(&app, &base, json!({ "lead_time_days": 4 })).await;
    let (_, list) = get(&app, &format!("{base}/prices")).await;
    assert_eq!(
        sets(&list),
        vec![(today().to_string(), true, false, vec![(q("1"), q("2.5"))])]
    );
    // A different price replaces today's.
    let (_, sp) = post(&app, &base, json!({ "unit_price": "2.75" })).await;
    assert_eq!(dec(&sp["unit_price"]), q("2.75"));
    let (_, list) = get(&app, &format!("{base}/prices")).await;
    assert_eq!(sets(&list)[0].3, vec![(q("1"), q("2.75"))]);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_supplier_discount_is_checked(db: PgPool) {
    let app = setup(db).await;
    let s = supplier(&app, "Acme", "ACME", "12.5").await;
    for bad in ["-1", "100.01", "1.234"] {
        let (status, err) = api(
            &app,
            ADMIN,
            Method::PUT,
            &format!("/suppliers/{s}"),
            Some(json!({ "discount_percent": bad })),
        )
        .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{bad} -> {err}");
    }
    let (status, updated) = api(
        &app,
        ADMIN,
        Method::PUT,
        &format!("/suppliers/{s}"),
        Some(json!({ "name": "Acme GmbH" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{updated}");
    assert_eq!(
        dec(&updated["discount_percent"]),
        q("12.5"),
        "kept when omitted"
    );
}

// ---------------------------------------------------------------------------------------------
// Imports
// ---------------------------------------------------------------------------------------------

async fn upload(app: &axum::Router, body: &str) -> String {
    let (status, _, body) = raw(
        app,
        Who::Staff(ADMIN),
        Method::POST,
        "/api/v1/imports/files?filename=f.csv",
        Some(("application/octet-stream", body.as_bytes().to_vec())),
    )
    .await;
    let f: Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(status, StatusCode::CREATED, "{f}");
    f["id"].as_str().unwrap().to_string()
}

/// Uploads `csv` and runs it inline as `entity` with the mapping `columns` (null: header names).
async fn run(app: &axum::Router, entity: &str, csv: &str, columns: Value, dry_run: bool) -> Value {
    let file = upload(app, csv).await;
    let (status, job) = call(
        app,
        ADMIN,
        Method::POST,
        "/api/v1/imports/jobs",
        Some(json!({"file_id": file, "entity": entity, "columns": columns, "dry_run": dry_run})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{job}");
    assert_eq!(job["status"], "done", "{job}");
    job
}

fn counts(job: &Value) -> (i64, i64, i64) {
    (
        job["created"].as_i64().unwrap(),
        job["updated"].as_i64().unwrap(),
        job["unchanged"].as_i64().unwrap(),
    )
}

fn has_error(job: &Value, row: i64, column: &str, part: &str) -> bool {
    job["errors"].as_array().unwrap().iter().any(|e| {
        e["row"].as_i64() == Some(row)
            && e["column"].as_str().unwrap_or("") == column
            && e["message"].as_str().unwrap().contains(part)
    })
}

async fn export(app: &axum::Router, entity: &str) -> String {
    let (status, _, body) = raw(
        app,
        Who::Staff(ADMIN),
        Method::GET,
        &format!("/api/v1/imports/entities/{entity}/export"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    String::from_utf8(body).unwrap()
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn supplier_products_are_imported_updated_and_exported(db: PgPool) {
    let app = setup(db.clone()).await;
    let acme = supplier(&app, "Acme", "ACME", "0").await;
    supplier(&app, "Bolt Bros", "BB", "0").await;

    let csv = "supplier_code,product_code,supplier_product_code,supplier_product_name,moq,order_multiple,lead_time_days,is_preferred,price_on_request,non_discountable,url\n\
               acme,BOLT-M8,A-88,Hex bolt M8,100,50,7,true,false,true,https://example.com/a-88\n\
               ACME,PROFILE-40,A-40,,6,,14,,true,,\n\
               BB,BOLT-M8,,,,,,false,,,\n";
    let dry = run(&app, "supplier_products", csv, Value::Null, true).await;
    assert_eq!(counts(&dry), (3, 0, 0), "{dry}");
    let (_, none) = get(&app, &format!("/suppliers/{acme}/products")).await;
    assert_eq!(none, json!([]), "a dry run writes nothing");

    let job = run(&app, "supplier_products", csv, Value::Null, false).await;
    assert_eq!(counts(&job), (3, 0, 0), "{job}");
    let (_, list) = get(&app, &format!("/suppliers/{acme}/products")).await;
    let bolt = list
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["product_code"] == "BOLT-M8")
        .unwrap();
    assert_eq!(bolt["supplier_product_code"], "A-88");
    assert_eq!(bolt["supplier_product_name"], "Hex bolt M8");
    assert_eq!(bolt["currency"], "EUR", "the supplier's currency");
    assert_eq!(dec(&bolt["moq"]), q("100"));
    assert_eq!(dec(&bolt["order_multiple"]), q("50"));
    assert_eq!(bolt["lead_time_days"], 7);
    assert_eq!(bolt["is_preferred"], true);
    assert_eq!(bolt["non_discountable"], true);
    assert_eq!(bolt["url"], "https://example.com/a-88");

    // The same file again changes nothing; a file touches only its columns.
    let again = run(&app, "supplier_products", csv, Value::Null, false).await;
    assert_eq!(counts(&again), (0, 0, 3), "{again}");
    let job = run(
        &app,
        "supplier_products",
        "supplier_code,product_code,is_preferred,order_multiple\nBB,BOLT-M8,true,\nACME,BOLT-M8,,\n",
        Value::Null,
        false,
    )
    .await;
    assert_eq!(counts(&job), (0, 2, 0), "{job}");
    let (_, by_product) = get(&app, &format!("/products/{BOLT}/suppliers")).await;
    let rows = by_product.as_array().unwrap();
    assert_eq!(
        rows[0]["supplier_name"], "Bolt Bros",
        "the preferred supplier moved"
    );
    assert_eq!(rows[1]["is_preferred"], false);
    assert!(rows[1]["order_multiple"].is_null(), "a blank cell clears");
    assert_eq!(dec(&rows[1]["moq"]), q("100"), "an absent column keeps");

    // The export reads back as unchanged.
    let exported = export(&app, "supplier_products").await;
    assert!(
        exported.starts_with("supplier_code,product_code,product_code_type,"),
        "{exported}"
    );
    let back = run(&app, "supplier_products", &exported, Value::Null, false).await;
    assert_eq!(counts(&back), (0, 0, 3), "{back}");

    // Problems are reported per row.
    let bad = run(
        &app,
        "supplier_products",
        "supplier_code,product_code,product_code_type,moq,url,is_preferred\n\
         NOPE,BOLT-M8,,1,,\n\
         ACME,NOPE,,1,,\n\
         ACME,FRAME-A,theirs,1,,\n\
         ACME,FRAME-A,,0,http://example.com,\n\
         ACME,PROFILE-40,own,1,,true\n\
         BB,PROFILE-40,,1,,true\n\
         ACME,BOLT-M8,,1,,\n\
         acme,BOLT-M8,own,2,,\n",
        Value::Null,
        false,
    )
    .await;
    assert!(job_failed(&bad), "{bad}");
    assert!(
        has_error(&bad, 2, "supplier_code", "unknown supplier"),
        "{bad}"
    );
    assert!(
        has_error(&bad, 3, "product_code", "unknown product"),
        "{bad}"
    );
    assert!(has_error(&bad, 4, "product_code_type", "is not"), "{bad}");
    assert!(has_error(&bad, 5, "moq", "greater than zero"), "{bad}");
    assert!(has_error(&bad, 5, "url", "https"), "{bad}");
    assert!(
        has_error(&bad, 7, "is_preferred", "preferred supplier on line 6"),
        "{bad}"
    );
    assert!(
        has_error(&bad, 9, "supplier_code", "appears twice"),
        "{bad}"
    );
}

/// A job with row errors writes nothing and says so.
fn job_failed(job: &Value) -> bool {
    !job["errors"].as_array().unwrap().is_empty() && counts(job) == (0, 0, 0)
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_suppliers_own_file_is_loaded_by_the_suppliers_codes(db: PgPool) {
    let app = setup(db.clone()).await;
    let acme = supplier(&app, "Acme", "ACME", "0").await;

    // The products carry the supplier's codes as external references (ADR 0103).
    let products = run(
        &app,
        "products",
        "code,sku\nBOLT-M8,A-88\nPROFILE-40,A-40\n",
        json!([
            {"column": "code", "field": "code"},
            {"column": "sku", "field": "external_id"},
            {"value": "ACME", "field": "external_source"}
        ]),
        false,
    )
    .await;
    assert_eq!(products["errors"], json!([]), "{products}");

    // The supplier's price list: its own codes, one start date for the whole file.
    let file =
        "Art.,Name,Price,From 100\nA-88,Hex bolt,1.00,0.80\nA-40,Profile,18.00,\nA-99,Unknown,5,\n";
    let links = json!([
        {"value": "ACME", "field": "supplier_code"},
        {"value": "supplier", "field": "product_code_type"},
        {"column": "Art.", "field": "product_code"},
        {"column": "Name", "field": "supplier_product_name"}
    ]);
    let job = run(&app, "supplier_products", file, links.clone(), false).await;
    assert!(
        has_error(&job, 4, "product_code", "unknown product"),
        "{job}"
    );
    let known = "Art.,Name,Price,From 100\nA-88,Hex bolt,1.00,0.80\nA-40,Profile,18.00,\n";
    let job = run(&app, "supplier_products", known, links.clone(), false).await;
    assert_eq!(counts(&job), (2, 0, 0), "{job}");
    let (_, list) = get(&app, &format!("/suppliers/{acme}/products")).await;
    let bolt = list
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["product_code"] == "BOLT-M8")
        .unwrap();
    assert_eq!(
        bolt["supplier_product_code"], "A-88",
        "sold under the code it was found by"
    );
    assert_eq!(bolt["supplier_product_name"], "Hex bolt");
    // Found again through the supplier product itself.
    let job = run(&app, "supplier_products", known, links, false).await;
    assert_eq!(counts(&job), (0, 0, 2), "{job}");

    // Prices at the minimum quantity, then the break at 100 from another column of the file.
    let from = days_ago(10).to_string();
    let prices = |column: &str, quantity: Value| {
        let mut fields = vec![
            json!({"value": "ACME", "field": "supplier_code"}),
            json!({"value": "supplier", "field": "product_code_type"}),
            json!({"value": from, "field": "valid_from"}),
            json!({"column": "Art.", "field": "product_code"}),
            json!({"column": column, "field": "unit_price"}),
        ];
        if !quantity.is_null() {
            fields.push(json!({"value": quantity, "field": "min_quantity"}));
        }
        Value::Array(fields)
    };
    let job = run(
        &app,
        "supplier_prices",
        known,
        prices("Price", Value::Null),
        false,
    )
    .await;
    assert_eq!(counts(&job), (2, 0, 0), "{job}");
    let (_, list) = get(&app, &format!("/suppliers/{acme}/products/{BOLT}/prices")).await;
    assert_eq!(
        sets(&list),
        vec![(from.clone(), true, false, vec![(q("1"), q("1"))])]
    );

    // The set is in effect now: the same prices again are unchanged, a break added later is refused.
    let job = run(
        &app,
        "supplier_prices",
        known,
        prices("Price", Value::Null),
        false,
    )
    .await;
    assert_eq!(counts(&job), (0, 0, 2), "{job}");
    let job = run(
        &app,
        "supplier_prices",
        "Art.,From 100\nA-88,0.80\n",
        prices("From 100", json!("100")),
        false,
    )
    .await;
    assert!(
        has_error(&job, 2, "unit_price", "are or were in effect"),
        "{job}"
    );
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn supplier_prices_are_imported_with_breaks_and_exported(db: PgPool) {
    let app = setup(db.clone()).await;
    let acme = supplier(&app, "Acme", "ACME", "0").await;
    post(
        &app,
        &format!("/suppliers/{acme}/products/{BOLT}"),
        json!({ "moq": "10" }),
    )
    .await;
    post(
        &app,
        &format!("/suppliers/{acme}/products/{PROFILE}"),
        json!({}),
    )
    .await;
    let (past, next) = (days_ago(3), in_days(20));

    // Two sets for the bolt (one in the past, one planned), one for the profile.
    let csv = format!(
        "supplier_code,product_code,valid_from,min_quantity,unit_price\n\
         ACME,BOLT-M8,{past},,1.00\n\
         ACME,BOLT-M8,{past},100.0,0.80\n\
         ACME,BOLT-M8,{next},10,1.10\n\
         acme,PROFILE-40,{past},1,18.5\n"
    );
    let job = run(&app, "supplier_prices", &csv, Value::Null, false).await;
    assert_eq!(counts(&job), (4, 0, 0), "{job}");
    let (_, list) = get(&app, &format!("/suppliers/{acme}/products/{BOLT}/prices")).await;
    assert_eq!(
        sets(&list),
        vec![
            (next.to_string(), false, true, vec![(q("10"), q("1.1"))]),
            (
                past.to_string(),
                true,
                false,
                vec![(q("10"), q("1")), (q("100"), q("0.8"))]
            ),
        ],
        "a blank quantity is the minimum order quantity"
    );
    let again = run(&app, "supplier_prices", &csv, Value::Null, false).await;
    assert_eq!(counts(&again), (0, 0, 4), "{again}");

    // A planned set gains a break and has a price corrected; the set in effect does not change.
    let job = run(
        &app,
        "supplier_prices",
        &format!(
            "supplier_code,product_code,valid_from,min_quantity,unit_price\n\
             ACME,BOLT-M8,{next},10,1.15\nACME,BOLT-M8,{next},500,0.9\n"
        ),
        Value::Null,
        false,
    )
    .await;
    assert_eq!(counts(&job), (1, 1, 0), "{job}");
    let bad = run(
        &app,
        "supplier_prices",
        &format!(
            "supplier_code,product_code,valid_from,min_quantity,unit_price\n\
             ACME,BOLT-M8,{past},10,1.05\n\
             ACME,BOLT-M8,{past},50,0.95\n\
             ACME,FRAME-A,{next},1,5\n\
             ACME,BOLT-M8,01/02/2030,1,5\n\
             ACME,BOLT-M8,{next},0,5\n\
             ACME,BOLT-M8,{next},20,\n\
             ACME,PROFILE-40,{next},,7\n\
             ACME,PROFILE-40,{next},1.0,8\n"
        ),
        Value::Null,
        false,
    )
    .await;
    assert!(job_failed(&bad), "{bad}");
    assert!(
        has_error(&bad, 2, "unit_price", "are or were in effect"),
        "{bad}"
    );
    assert!(
        has_error(&bad, 3, "unit_price", "are or were in effect"),
        "{bad}"
    );
    assert!(
        has_error(&bad, 4, "product_code", "does not offer"),
        "{bad}"
    );
    assert!(has_error(&bad, 5, "valid_from", "not a date"), "{bad}");
    assert!(
        has_error(&bad, 6, "min_quantity", "greater than zero"),
        "{bad}"
    );
    assert!(has_error(&bad, 7, "unit_price", "required"), "{bad}");
    assert!(has_error(&bad, 9, "min_quantity", "appears twice"), "{bad}");

    // The whole history exports and reads back unchanged.
    let exported = export(&app, "supplier_prices").await;
    assert_eq!(exported.lines().count(), 6, "{exported}");
    let back = run(&app, "supplier_prices", &exported, Value::Null, false).await;
    assert_eq!(counts(&back), (0, 0, 5), "{back}");

    // The import is audited on the supplier product.
    let actions: Vec<(String, i64)> = sqlx::query_as(
        "SELECT action, count(*) FROM audit.events WHERE entity = 'supplier_product'
         AND action LIKE 'price_%' GROUP BY action ORDER BY action",
    )
    .fetch_all(&db)
    .await
    .unwrap();
    assert_eq!(
        actions,
        [
            ("price_added".to_string(), 5),
            ("price_corrected".to_string(), 1)
        ]
    );
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_suppliers_import_carries_the_discount(db: PgPool) {
    let app = setup(db).await;
    let job = run(
        &app,
        "suppliers",
        "code,name,country,discount_percent\nACME,Acme,DE,\"12,5\"\nBB,Bolt Bros,BE,\n",
        Value::Null,
        false,
    )
    .await;
    assert_eq!(counts(&job), (2, 0, 0), "{job}");
    let (_, list) = get(&app, "/suppliers?search=Acme").await;
    assert_eq!(dec(&list[0]["discount_percent"]), q("12.5"), "{list}");
    let bad = run(
        &app,
        "suppliers",
        "code,name,country,discount_percent\nACME,Acme,DE,120\n",
        Value::Null,
        false,
    )
    .await;
    assert!(
        has_error(&bad, 2, "discount_percent", "between 0 and 100"),
        "{bad}"
    );
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_duplicate_rule_keeps_the_price_of_every_quantity(db: PgPool) {
    let app = setup(db.clone()).await;
    let acme = supplier(&app, "Acme", "ACME", "0").await;
    post(
        &app,
        &format!("/suppliers/{acme}/products/{BOLT}"),
        json!({}),
    )
    .await;
    let from = in_days(20);
    let file = upload(
        &app,
        &format!(
            "supplier_code,product_code,valid_from,min_quantity,unit_price\n\
             ACME,BOLT-M8,{from},1,5\n\
             ACME,BOLT-M8,{from},100,4\n\
             ACME,BOLT-M8,{from},1.0,6\n"
        ),
    )
    .await;
    // Rows 2 and 4 are the same price (the engine compares 1 and 1.0 as equal), row 3 is another.
    for (rule, price) in [("first", "5"), ("last", "6")] {
        let (status, job) = call(
            &app,
            ADMIN,
            Method::POST,
            "/api/v1/imports/jobs",
            Some(
                json!({"file_id": file, "entity": "supplier_prices", "columns": null,
                        "dry_run": false, "on_duplicate": rule}),
            ),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{job}");
        assert_eq!(job["error_count"], 0, "{job}");
        assert_eq!(job["skipped"], 1, "{job}");
        let (_, list) = get(&app, &format!("/suppliers/{acme}/products/{BOLT}/prices")).await;
        assert_eq!(
            sets(&list),
            vec![(
                from.to_string(),
                false,
                true,
                vec![(q("1"), q(price)), (q("100"), q("4"))]
            )],
            "{rule}"
        );
    }
}
