//! Zone prices from supplier prices (ADR 0112, section 6): markups per price zone and supplier,
//! the proposal they give from the preferred supplier's net price, and applying it.

mod common;

use axum::http::{Method, StatusCode};
use chrono::{Days, NaiveDate};
use common::{call, dec, setup};
use rust_decimal::Decimal;
use serde_json::{json, Value};
use sqlx::PgPool;

const ADMIN: &str = "admin@example.com";
const VIEWER: &str = "viewer@example.com";
const FRAME: &str = "00000000-0000-7000-8000-000000000307"; // FRAME-A
const PROFILE: &str = "00000000-0000-7000-8000-000000000308"; // PROFILE-40
const BOLT: &str = "00000000-0000-7000-8000-000000000309"; // BOLT-M8

async fn api(
    app: &axum::Router,
    method: Method,
    uri: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    call(app, ADMIN, method, &format!("/api/v1{uri}"), body).await
}
async fn post(app: &axum::Router, uri: &str, body: Value) -> (StatusCode, Value) {
    api(app, Method::POST, uri, Some(body)).await
}
async fn put(app: &axum::Router, uri: &str, body: Value) -> (StatusCode, Value) {
    api(app, Method::PUT, uri, Some(body)).await
}
async fn get(app: &axum::Router, uri: &str) -> (StatusCode, Value) {
    api(app, Method::GET, uri, None).await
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

async fn created(app: &axum::Router, uri: &str, body: Value) -> String {
    let (status, v) = post(app, uri, body).await;
    assert_eq!(status, StatusCode::CREATED, "{v}");
    v["id"].as_str().unwrap().into()
}

/// Offers `product` at `supplier` with a list price that started a month ago.
async fn offer(app: &axum::Router, supplier: &str, product: &str, price: &str, extra: Value) {
    let base = format!("/suppliers/{supplier}/products/{product}");
    let mut body = json!({ "moq": "1", "is_preferred": true });
    body.as_object_mut()
        .unwrap()
        .extend(extra.as_object().unwrap().clone());
    let (status, v) = post(app, &base, body).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    let from = today().checked_sub_days(Days::new(30)).unwrap();
    let (status, v) = put(
        app,
        &format!("{base}/prices"),
        json!({ "valid_from": from, "breaks": [
            { "min_quantity": "1", "unit_price": price },
            { "min_quantity": "100", "unit_price": "0.01" } ] }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{v}");
}

/// The proposal line of a product.
fn line<'a>(proposal: &'a Value, product: &str) -> &'a Value {
    proposal["lines"]
        .as_array()
        .unwrap()
        .iter()
        .find(|l| l["product_id"] == product)
        .unwrap_or_else(|| panic!("no line for {product} in {proposal}"))
}

async fn zone_price(db: &PgPool, zone: &str, product: &str, on: NaiveDate) -> Option<Decimal> {
    sqlx::query_scalar(
        "SELECT unit_price FROM pricing.zone_prices
         WHERE zone_id = $1::uuid AND product_id = $2::uuid AND valid_from <= $3
         ORDER BY valid_from DESC LIMIT 1",
    )
    .bind(zone)
    .bind(product)
    .bind(on)
    .fetch_optional(db)
    .await
    .unwrap()
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn zone_prices_are_proposed_from_net_prices_and_applied(db: PgPool) {
    let app = setup(db.clone()).await;
    let zone = created(
        &app,
        "/price-zones",
        json!({ "code": "MK", "name": "Marked up", "sort_order": 9, "default_rounding": "0.05" }),
    )
    .await;
    let acme = created(
        &app,
        "/suppliers",
        json!({ "name": "Acme", "code": "ACME", "country": "de", "discount_percent": "10" }),
    )
    .await;
    let bolts = created(
        &app,
        "/suppliers",
        json!({ "name": "Bolts", "code": "BOLTS", "country": "de" }),
    )
    .await;
    offer(&app, &acme, FRAME, "100", json!({})).await; // net 90
    offer(
        &app,
        &acme,
        PROFILE,
        "9.99",
        json!({ "non_discountable": true }),
    )
    .await; // net 9.99
    offer(
        &app,
        &bolts,
        BOLT,
        "0.33",
        json!({ "price_is_indicative": true }),
    )
    .await;
    let base = format!("/price-zones/{zone}");

    // Without markups nothing is proposed.
    let (status, m) = get(&app, &format!("{base}/supplier-markups")).await;
    assert_eq!(status, StatusCode::OK, "{m}");
    assert_eq!(
        m,
        json!({ "default_percent": null, "suppliers": [], "families": [] })
    );
    let (_, p) = get(&app, &format!("{base}/supplier-price-proposal")).await;
    assert_eq!(p["lines"], json!([]), "{p}");

    // A markup for Acme only: its products are proposed, Bolts' are not.
    let (status, m) = put(
        &app,
        &format!("{base}/supplier-markups"),
        json!({ "suppliers": [{ "supplier_id": acme, "markup_percent": "50" }] }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{m}");
    let (_, p) = get(&app, &format!("{base}/supplier-price-proposal")).await;
    assert_eq!(p["lines"].as_array().unwrap().len(), 2, "{p}");
    assert_eq!(p["valid_from"], today().to_string());
    assert_eq!(dec(&p["rounding"]), q("0.05"));
    let frame = line(&p, FRAME);
    assert_eq!(dec(&frame["net_price"]), q("90"), "list less 10 %");
    assert_eq!(dec(&frame["proposed_price"]), q("135"));
    assert_eq!(frame["status"], "new");
    assert!(frame["current_price"].is_null());
    let profile = line(&p, PROFILE);
    assert_eq!(dec(&profile["net_price"]), q("9.99"), "non-discountable");
    assert_eq!(
        dec(&profile["proposed_price"]),
        q("15"),
        "14.985 to the nearest 0.05"
    );

    // A markup for every supplier brings in Bolts; Acme keeps its own.
    let (status, m) = put(
        &app,
        &format!("{base}/supplier-markups"),
        json!({ "default_percent": "100",
                "suppliers": [{ "supplier_id": acme, "markup_percent": "50" }] }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{m}");
    assert_eq!(dec(&m["default_percent"]), q("100"));
    let (_, p) = get(&app, &format!("{base}/supplier-price-proposal")).await;
    let bolt = line(&p, BOLT);
    assert_eq!(dec(&bolt["markup_percent"]), q("100"));
    assert_eq!(
        dec(&bolt["proposed_price"]),
        q("0.65"),
        "0.66 to the nearest 0.05"
    );
    assert_eq!(bolt["price_is_indicative"], true);
    assert_eq!(dec(&line(&p, FRAME)["markup_percent"]), q("50"));

    // Nothing was stored so far.
    assert_eq!(zone_price(&db, &zone, FRAME, today()).await, None);

    // Applying stores zone prices from today; the indicative one is left out unless asked for.
    let (status, a) = post(&app, &format!("{base}/supplier-price-proposal"), json!({})).await;
    assert_eq!(status, StatusCode::OK, "{a}");
    assert_eq!(
        (a["written"].as_i64(), a["skipped"].as_i64()),
        (Some(2), Some(1)),
        "{a}"
    );
    assert_eq!(zone_price(&db, &zone, FRAME, today()).await, Some(q("135")));
    assert_eq!(
        zone_price(&db, &zone, PROFILE, today()).await,
        Some(q("15"))
    );
    assert_eq!(zone_price(&db, &zone, BOLT, today()).await, None);
    let (_, prices) = get(&app, &format!("/products/{FRAME}/prices")).await;
    assert!(
        prices
            .as_array()
            .unwrap()
            .iter()
            .any(|e| e["zone_id"] == zone && dec(&e["unit_price"]) == q("135")),
        "an ordinary zone price: {prices}"
    );

    // The same proposal again changes nothing.
    let (_, p) = get(&app, &format!("{base}/supplier-price-proposal")).await;
    assert_eq!(line(&p, FRAME)["status"], "unchanged");
    assert_eq!(dec(&line(&p, FRAME)["current_price"]), q("135"));
    let (_, a) = post(&app, &format!("{base}/supplier-price-proposal"), json!({})).await;
    assert_eq!(a["written"], 0, "{a}");

    // Only the chosen products, with the indicative price accepted.
    let (_, a) = post(
        &app,
        &format!("{base}/supplier-price-proposal"),
        json!({ "product_ids": [BOLT], "include_indicative": true }),
    )
    .await;
    assert_eq!(
        (a["written"].as_i64(), a["skipped"].as_i64()),
        (Some(1), Some(0)),
        "{a}"
    );
    assert_eq!(zone_price(&db, &zone, BOLT, today()).await, Some(q("0.65")));

    // A changed markup: today's price is in effect and stays; a later start date supersedes it,
    // and a planned price is corrected by applying again.
    let (status, _) = put(
        &app,
        &format!("{base}/supplier-markups"),
        json!({ "default_percent": "60" }),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (_, p) = get(&app, &format!("{base}/supplier-price-proposal")).await;
    assert_eq!(line(&p, FRAME)["status"], "fixed", "{p}");
    let (_, a) = post(&app, &format!("{base}/supplier-price-proposal"), json!({})).await;
    assert_eq!(a["written"], 0, "{a}");
    assert_eq!(zone_price(&db, &zone, FRAME, today()).await, Some(q("135")));
    let next = in_days(10);
    let (_, p) = get(
        &app,
        &format!("{base}/supplier-price-proposal?valid_from={next}"),
    )
    .await;
    assert_eq!(line(&p, FRAME)["status"], "change");
    assert_eq!(dec(&line(&p, FRAME)["proposed_price"]), q("144"));
    let (_, a) = post(
        &app,
        &format!("{base}/supplier-price-proposal"),
        // As the app sends a date: with a time.
        json!({ "valid_from": format!("{next}T00:00:00.000"), "product_ids": [FRAME] }),
    )
    .await;
    assert_eq!(a["written"], 1, "{a}");
    assert_eq!(zone_price(&db, &zone, FRAME, today()).await, Some(q("135")));
    assert_eq!(zone_price(&db, &zone, FRAME, next).await, Some(q("144")));
    put(
        &app,
        &format!("{base}/supplier-markups"),
        json!({ "default_percent": "70" }),
    )
    .await;
    let (_, a) = post(
        &app,
        &format!("{base}/supplier-price-proposal"),
        json!({ "valid_from": next, "product_ids": [FRAME] }),
    )
    .await;
    assert_eq!(a["written"], 1, "the planned price is corrected: {a}");
    assert_eq!(zone_price(&db, &zone, FRAME, next).await, Some(q("153")));
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn products_without_a_usable_supplier_price_are_reported_not_priced(db: PgPool) {
    let app = setup(db.clone()).await;
    let zone = created(
        &app,
        "/price-zones",
        json!({ "code": "MK", "name": "Marked up" }),
    )
    .await;
    let acme = created(
        &app,
        "/suppliers",
        json!({ "name": "Acme", "code": "ACME", "country": "de" }),
    )
    .await;
    let other = created(
        &app,
        "/suppliers",
        json!({ "name": "Other", "code": "OTHER", "country": "de" }),
    )
    .await;
    offer(
        &app,
        &acme,
        FRAME,
        "100",
        json!({ "price_on_request": true }),
    )
    .await;
    offer(&app, &acme, PROFILE, "10", json!({ "currency": "USD" })).await;
    // BOLT: the preferred supplier has no price; another supplier's price is not used.
    let (status, v) = post(
        &app,
        &format!("/suppliers/{acme}/products/{BOLT}"),
        json!({ "moq": "1", "is_preferred": true }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    offer(&app, &other, BOLT, "1", json!({ "is_preferred": false })).await;
    let base = format!("/price-zones/{zone}");
    put(
        &app,
        &format!("{base}/supplier-markups"),
        json!({ "default_percent": "25.5" }),
    )
    .await;

    let (status, p) = get(&app, &format!("{base}/supplier-price-proposal")).await;
    assert_eq!(status, StatusCode::OK, "{p}");
    assert_eq!(dec(&p["rounding"]), q("0.01"), "no zone rounding: cents");
    assert_eq!(line(&p, FRAME)["status"], "price_on_request");
    assert_eq!(line(&p, PROFILE)["status"], "currency");
    assert_eq!(line(&p, BOLT)["status"], "no_price");
    assert_eq!(line(&p, BOLT)["supplier_id"], acme);
    assert!(line(&p, BOLT)["proposed_price"].is_null());
    let (_, a) = post(&app, &format!("{base}/supplier-price-proposal"), json!({})).await;
    assert_eq!(
        (a["written"].as_i64(), a["skipped"].as_i64()),
        (Some(0), Some(3)),
        "{a}"
    );
    let stored: i64 =
        sqlx::query_scalar("SELECT count(*) FROM pricing.zone_prices WHERE zone_id = $1::uuid")
            .bind(&zone)
            .fetch_one(&db)
            .await
            .unwrap();
    assert_eq!(stored, 0);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn markups_are_checked_and_need_both_permissions(db: PgPool) {
    let app = setup(db).await;
    let zone = created(
        &app,
        "/price-zones",
        json!({ "code": "MK", "name": "Marked up" }),
    )
    .await;
    let acme = created(
        &app,
        "/suppliers",
        json!({ "name": "Acme", "code": "ACME", "country": "de" }),
    )
    .await;
    let base = format!("/price-zones/{zone}");
    let markups = format!("{base}/supplier-markups");
    for body in [
        json!({ "default_percent": "-100" }),
        json!({ "default_percent": "1.234" }),
        json!({ "suppliers": [{ "supplier_id": acme, "markup_percent": "10001" }] }),
        json!({ "suppliers": [{ "supplier_id": acme, "markup_percent": "1" },
                              { "supplier_id": acme, "markup_percent": "2" }] }),
        json!({ "suppliers": [{ "supplier_id": "00000000-0000-7000-8000-00000000dead",
                                "markup_percent": "1" }] }),
    ] {
        let (status, v) = put(&app, &markups, body.clone()).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}: {v}");
    }
    let (status, _) = get(
        &app,
        "/price-zones/00000000-0000-7000-8000-00000000dead/supplier-markups",
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let yesterday = today().checked_sub_days(Days::new(1)).unwrap();
    let (status, _) = get(
        &app,
        &format!("{base}/supplier-price-proposal?valid_from={yesterday}"),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "not for the past");

    // Emptying the markups is allowed.
    let (status, m) = put(&app, &markups, json!({ "default_percent": "5" })).await;
    assert_eq!(status, StatusCode::OK, "{m}");
    let (status, m) = put(&app, &markups, json!({})).await;
    assert_eq!(status, StatusCode::OK, "{m}");
    assert!(m["default_percent"].is_null());

    for (method, uri) in [
        (Method::GET, markups.clone()),
        (Method::PUT, markups.clone()),
        (Method::GET, format!("{base}/supplier-price-proposal")),
        (Method::POST, format!("{base}/supplier-price-proposal")),
    ] {
        let body = (method != Method::GET).then(|| json!({}));
        let (status, _) = call(&app, VIEWER, method, &format!("/api/v1{uri}"), body).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{uri}");
    }
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_family_markup_comes_before_a_supplier_markup(db: PgPool) {
    let app = setup(db.clone()).await;
    let zone = created(
        &app,
        "/price-zones",
        json!({ "code": "FM", "name": "By family", "sort_order": 9 }),
    )
    .await;
    let acme = created(
        &app,
        "/suppliers",
        json!({ "name": "Acme", "code": "ACME", "country": "de" }),
    )
    .await;
    let bolts = created(
        &app,
        "/suppliers",
        json!({ "name": "Bolts", "code": "BOLTS", "country": "de" }),
    )
    .await;
    let metal = created(
        &app,
        "/product-families",
        json!({ "code": "METAL", "name": "Metal parts" }),
    )
    .await;
    let small = created(
        &app,
        "/product-families",
        json!({ "code": "SMALL", "name": "Small parts" }),
    )
    .await;
    for (product, family) in [
        (FRAME, Some(&metal)),
        (PROFILE, Some(&metal)),
        (BOLT, Some(&small)),
    ] {
        sqlx::query("UPDATE products.products SET family_id = $2::uuid WHERE id = $1::uuid")
            .bind(product)
            .bind(family)
            .execute(&db)
            .await
            .unwrap();
    }
    offer(&app, &acme, FRAME, "100", json!({})).await;
    offer(&app, &bolts, PROFILE, "10", json!({})).await;
    offer(&app, &bolts, BOLT, "1", json!({})).await;
    let base = format!("/price-zones/{zone}");

    // A family markup alone proposes the products of the family, whoever supplies them.
    let (status, m) = put(
        &app,
        &format!("{base}/supplier-markups"),
        json!({ "families": [{ "family_id": metal, "markup_percent": "60" }] }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{m}");
    assert_eq!(m["families"][0]["family_id"], metal);
    assert!(m["families"][0]["supplier_id"].is_null());
    let (_, p) = get(&app, &format!("{base}/supplier-price-proposal")).await;
    assert_eq!(p["lines"].as_array().unwrap().len(), 2, "{p}");
    assert_eq!(dec(&line(&p, FRAME)["proposed_price"]), q("160"));
    assert_eq!(dec(&line(&p, PROFILE)["proposed_price"]), q("16"));

    // Family at a supplier, then family, then supplier, then the markup for every supplier.
    let (status, m) = put(
        &app,
        &format!("{base}/supplier-markups"),
        json!({
            "default_percent": "10",
            "suppliers": [{ "supplier_id": bolts, "markup_percent": "20" }],
            "families": [
                { "family_id": metal, "markup_percent": "60" },
                { "family_id": metal, "supplier_id": acme, "markup_percent": "80" }
            ]
        }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{m}");
    assert_eq!(m["families"].as_array().unwrap().len(), 2, "{m}");
    let (_, p) = get(&app, &format!("{base}/supplier-price-proposal")).await;
    assert_eq!(dec(&line(&p, FRAME)["markup_percent"]), q("80"));
    assert_eq!(dec(&line(&p, FRAME)["proposed_price"]), q("180"));
    assert_eq!(dec(&line(&p, PROFILE)["markup_percent"]), q("60"));
    assert_eq!(dec(&line(&p, BOLT)["markup_percent"]), q("20"));
    assert_eq!(dec(&line(&p, BOLT)["proposed_price"]), q("1.2"));

    // What is stored is what was proposed.
    let (status, a) = post(&app, &format!("{base}/supplier-price-proposal"), json!({})).await;
    assert_eq!(status, StatusCode::OK, "{a}");
    assert_eq!(a["written"], 3, "{a}");
    assert_eq!(zone_price(&db, &zone, FRAME, today()).await, Some(q("180")));

    // A family has one markup per supplier, and must exist.
    for families in [
        json!([{ "family_id": metal, "markup_percent": "1" },
               { "family_id": metal, "markup_percent": "2" }]),
        json!([{ "family_id": "00000000-0000-7000-8000-00000000dead", "markup_percent": "1" }]),
        json!([{ "family_id": metal, "markup_percent": "-100" }]),
        json!([{ "family_id": metal, "supplier_id": "00000000-0000-7000-8000-00000000dead",
                 "markup_percent": "1" }]),
    ] {
        let (status, r) = put(
            &app,
            &format!("{base}/supplier-markups"),
            json!({ "families": families }),
        )
        .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{r}");
    }
    // The refused requests changed nothing.
    let (_, m) = get(&app, &format!("{base}/supplier-markups")).await;
    assert_eq!(m["families"].as_array().unwrap().len(), 2, "{m}");

    // Deleting a family takes its markups along.
    sqlx::query("UPDATE products.products SET family_id = NULL WHERE family_id = $1::uuid")
        .bind(&metal)
        .execute(&db)
        .await
        .unwrap();
    sqlx::query("DELETE FROM products.product_families WHERE id = $1::uuid")
        .bind(&metal)
        .execute(&db)
        .await
        .unwrap();
    let (_, m) = get(&app, &format!("{base}/supplier-markups")).await;
    assert_eq!(m["families"], json!([]), "{m}");
    assert_eq!(dec(&m["default_percent"]), q("10"));
}
