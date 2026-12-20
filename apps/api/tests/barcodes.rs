//! Barcodes and scanning (ADR 0124): several barcodes per product with units, location codes,
//! the scan endpoint with GS1 codes, permissions and company scope, and label PDFs.

mod common;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use common::{call, setup};
use http_body_util::BodyExt;
use serde_json::{json, Value};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

const ADMIN: &str = "admin@example.com";
const SALES: &str = "sales@example.com";
const STORES: &str = "stores@example.com"; // role warehouse
const COMPANY: &str = "00000000-0000-7000-8000-000000000001";
const FRAME: &str = "00000000-0000-7000-8000-000000000307"; // pcs, no tracking
const BOLT: &str = "00000000-0000-7000-8000-000000000309"; // pcs, made lot-tracked here
const PUMP: &str = "00000000-0000-7000-8000-000000000303"; // serial

fn uid() -> String {
    Uuid::now_v7().to_string()
}

async fn add_user(db: &PgPool, email: &str, role: &str, company: &str) {
    let id = Uuid::now_v7();
    sqlx::query("INSERT INTO core.users (id, email, display_name) VALUES ($1, $2, $3)")
        .bind(id)
        .bind(email)
        .bind(email)
        .execute(db)
        .await
        .unwrap();
    sqlx::query("INSERT INTO core.user_companies (user_id, company_id, roles, is_default) VALUES ($1, $2::uuid, $3, true)")
        .bind(id)
        .bind(company)
        .bind(vec![role.to_string()])
        .execute(db)
        .await
        .unwrap();
}

async fn api(
    app: &axum::Router,
    user: &str,
    method: Method,
    uri: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    call(app, user, method, &format!("/api/v1{uri}"), body).await
}
async fn post(app: &axum::Router, user: &str, uri: &str, body: Value) -> (StatusCode, Value) {
    api(app, user, Method::POST, uri, Some(body)).await
}
async fn put(app: &axum::Router, user: &str, uri: &str, body: Value) -> (StatusCode, Value) {
    api(app, user, Method::PUT, uri, Some(body)).await
}
async fn get(app: &axum::Router, user: &str, uri: &str) -> (StatusCode, Value) {
    api(app, user, Method::GET, uri, None).await
}

/// `GET /inventory/scan` with the code encoded for a query string.
async fn scan(app: &axum::Router, user: &str, code: &str) -> (StatusCode, Value) {
    let code: String = code
        .bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' => (b as char).to_string(),
            _ => format!("%{b:02X}"),
        })
        .collect();
    get(app, user, &format!("/inventory/scan?code={code}")).await
}

struct Env {
    app: axum::Router,
    db: PgPool,
    wh: String,
    main: String,
}

async fn env(db: PgPool) -> Env {
    let app = setup(db.clone()).await;
    add_user(&db, STORES, "warehouse", COMPANY).await;
    let (status, w) = post(
        &app,
        ADMIN,
        "/inventory/warehouses",
        json!({ "code": "WH1", "name": "Main warehouse" }),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{w}");
    Env {
        app,
        db,
        wh: w["id"].as_str().unwrap().into(),
        main: w["locations"][0]["id"].as_str().unwrap().into(),
    }
}

impl Env {
    /// Saves the product with these barcodes.
    async fn set_barcodes(&self, product: &str, barcodes: Value) -> (StatusCode, Value) {
        let (_, mut p) = get(&self.app, ADMIN, &format!("/products/{product}")).await;
        p["barcodes"] = barcodes;
        put(&self.app, ADMIN, &format!("/products/{product}"), p).await
    }

    async fn set_box(&self, product: &str, factor: &str) {
        let (status, u) = put(
            &self.app,
            ADMIN,
            &format!("/inventory/products/{product}/uoms"),
            json!({ "uoms": [{ "uom_code": "box", "factor": factor }] }),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{u}");
    }
}

fn kinds(r: &Value) -> Vec<String> {
    r["matches"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| m["kind"].as_str().unwrap().to_string())
        .collect()
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn products_have_several_barcodes_with_units_and_check_digits(db: PgPool) {
    let e = env(db).await;
    sqlx::query("INSERT INTO inventory.uoms (code, name, category, factor) VALUES ('box', 'Box', 'unit', 1) ON CONFLICT DO NOTHING")
        .execute(&e.db)
        .await
        .unwrap();
    // A unit the product does not have is refused.
    let (status, r) = e
        .set_barcodes(
            FRAME,
            json!([{ "code": "15412345678905", "uom_code": "box" }]),
        )
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{r}");
    assert!(
        r["error"].as_str().unwrap_or_default().contains("box") || r.to_string().contains("box"),
        "{r}"
    );
    e.set_box(FRAME, "12").await;
    let (status, p) = e
        .set_barcodes(
            FRAME,
            json!([
                { "code": "5412345678908" },
                { "code": "15412345678905", "uom_code": "box" },
                { "code": " FRAME-INT " },
                { "code": "x", "uom_code": "pcs" }
            ]),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{p}");
    assert_eq!(
        p["barcodes"],
        json!([
            { "code": "5412345678908", "uom_code": null },
            { "code": "15412345678905", "uom_code": "box" },
            { "code": "FRAME-INT", "uom_code": null },
            { "code": "x", "uom_code": null }
        ]),
        "trimmed, the stock unit stored as none, in order"
    );
    // Saving without the field keeps them.
    let (_, mut again) = get(&e.app, ADMIN, &format!("/products/{FRAME}")).await;
    again.as_object_mut().unwrap().remove("barcodes");
    again["name"] = json!("Frame renamed");
    let (status, saved) = put(&e.app, ADMIN, &format!("/products/{FRAME}"), again).await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    assert_eq!(saved["barcodes"].as_array().unwrap().len(), 4);

    // A wrong check digit is refused with the right one.
    let (status, r) = e
        .set_barcodes(BOLT, json!([{ "code": "5412345678901" }]))
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{r}");
    assert!(r.to_string().contains("should be 8"), "{r}");
    // Twice in one product, and another product's code, also as GTIN-14.
    let (status, r) = e
        .set_barcodes(BOLT, json!([{ "code": "B1" }, { "code": "B1" }]))
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{r}");
    let (status, r) = e
        .set_barcodes(BOLT, json!([{ "code": "05412345678908" }]))
        .await;
    assert_eq!(status, StatusCode::CONFLICT, "{r}");
    assert!(
        r.to_string().contains("FRAME") || r.to_string().contains("is used by product"),
        "{r}"
    );

    // A unit in use by a barcode cannot be removed from the product.
    let (status, r) = put(
        &e.app,
        ADMIN,
        &format!("/inventory/products/{FRAME}/uoms"),
        json!({ "uoms": [] }),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{r}");
    assert!(r.to_string().contains("15412345678905"), "{r}");

    // The stock list finds a product by any of its barcodes and lists them.
    let (_, s) = get(&e.app, ADMIN, "/inventory/stock/products?q=FRAME-INT").await;
    assert_eq!(s["items"][0]["product_id"], FRAME, "{s}");
    assert_eq!(s["items"][0]["barcodes"][0], "5412345678908");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn locations_get_a_code_to_scan(db: PgPool) {
    let e = env(db).await;
    let (_, list) = get(&e.app, ADMIN, "/inventory/warehouses").await;
    let w = list
        .as_array()
        .unwrap()
        .iter()
        .find(|w| w["id"] == e.wh.as_str())
        .unwrap();
    assert_eq!(w["locations"][0]["barcode"], "WH1-MAIN", "{w}");
    let (status, a) = post(
        &e.app,
        ADMIN,
        "/inventory/locations",
        json!({ "warehouse_id": e.wh, "code": "A-01" }),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{a}");
    assert_eq!(a["barcode"], "WH1-A-01");
    // A code of its own; another location cannot take it, whatever the case.
    let (status, b) = post(
        &e.app,
        ADMIN,
        "/inventory/locations",
        json!({ "warehouse_id": e.wh, "code": "B-01", "barcode": "LOC-B1" }),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{b}");
    assert_eq!(b["barcode"], "LOC-B1");
    let (status, r) = put(
        &e.app,
        ADMIN,
        &format!("/inventory/locations/{}", a["id"].as_str().unwrap()),
        json!({ "code": "A-01", "barcode": "loc-b1" }),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{r}");
    // Updating without a code keeps it.
    let (status, a2) = put(
        &e.app,
        ADMIN,
        &format!("/inventory/locations/{}", a["id"].as_str().unwrap()),
        json!({ "code": "A-01", "name": "Rack A" }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{a2}");
    assert_eq!(a2["barcode"], "WH1-A-01");
    // The default takes a number when it is taken.
    let (status, c) = post(
        &e.app,
        ADMIN,
        "/inventory/locations",
        json!({ "warehouse_id": e.wh, "code": "C", "barcode": "WH1-D" }),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{c}");
    let (status, d) = post(
        &e.app,
        ADMIN,
        "/inventory/locations",
        json!({ "warehouse_id": e.wh, "code": "D" }),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{d}");
    assert_eq!(d["barcode"], "WH1-D-2");

    // Scanned, in any case.
    let (status, r) = scan(&e.app, STORES, "wh1-a-01\r\n").await;
    assert_eq!(status, StatusCode::OK, "{r}");
    assert_eq!(kinds(&r), vec!["location"]);
    assert_eq!(r["matches"][0]["location_id"], a["id"]);
    assert_eq!(
        r["matches"][0]["warehouse_id"].as_str(),
        Some(e.wh.as_str())
    );
    assert_eq!(r["matches"][0]["label"], "WH1/A-01 Rack A");
    let _ = &e.main;
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn scanning_products_units_and_gs1_codes(db: PgPool) {
    let e = env(db).await;
    sqlx::query("INSERT INTO inventory.uoms (code, name, category, factor) VALUES ('box', 'Box', 'unit', 1) ON CONFLICT DO NOTHING")
        .execute(&e.db)
        .await
        .unwrap();
    e.set_box(BOLT, "12").await;
    sqlx::query("UPDATE products.products SET tracking = 'lot' WHERE id = $1::uuid")
        .bind(BOLT)
        .execute(&e.db)
        .await
        .unwrap();
    let (status, p) = e
        .set_barcodes(
            BOLT,
            json!([{ "code": "5412345678908" }, { "code": "15412345678905", "uom_code": "box" }]),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{p}");
    let bolt_code = p["code"].as_str().unwrap().to_string();

    // The EAN-13 itself: one piece.
    let (status, r) = scan(&e.app, STORES, "5412345678908").await;
    assert_eq!(status, StatusCode::OK, "{r}");
    assert_eq!(kinds(&r), vec!["product"]);
    let m = &r["matches"][0];
    assert_eq!(m["product_id"], BOLT);
    assert_eq!(m["quantity"], "1");
    assert!(m["uom_code"].is_null());
    assert_eq!(m["tracking"], "lot");
    // The box barcode: 12 pieces.
    let (_, r) = scan(&e.app, STORES, "15412345678905").await;
    assert_eq!(r["matches"][0]["uom_code"], "box");
    assert_eq!(r["matches"][0]["quantity"], "12");
    // The product code itself.
    let (_, r) = scan(&e.app, STORES, &bolt_code.to_lowercase()).await;
    assert_eq!(kinds(&r), vec!["product"], "{r}");

    // A lot received with an expiry date.
    let (status, m) = post(&e.app, STORES, "/inventory/receipts", json!({ "id": uid(), "product_id": BOLT, "location_id": e.main, "quantity": "24", "lot_number": "L-7", "expiry_date": "2027-12-31" })).await;
    assert_eq!(status, StatusCode::CREATED, "{m}");
    // GS1-128 as a scanner sends it: symbology identifier, GTIN-14 of the EAN, expiry, lot.
    let (status, r) = scan(&e.app, STORES, "]C101054123456789081727123110L-7").await;
    assert_eq!(status, StatusCode::OK, "{r}");
    assert_eq!(r["gs1"]["gtin"], "05412345678908", "{r}");
    assert_eq!(r["gs1"]["lot"], "L-7");
    assert_eq!(r["gs1"]["expiry"], "2027-12-31");
    let m = &r["matches"][0];
    assert_eq!(m["kind"], "product");
    assert_eq!(m["product_id"], BOLT);
    assert_eq!(m["lot_number"], "L-7");
    assert!(m["lot_id"].is_string(), "the lot is known: {m}");
    // The box GTIN with a count of 3 boxes (AI 02 + 37), in the form with parentheses.
    let (_, r) = scan(&e.app, STORES, "(02)15412345678905(37)3(10)L-NEW").await;
    let m = &r["matches"][0];
    assert_eq!(m["quantity"], "36", "{r}");
    assert_eq!(m["lot_number"], "L-NEW");
    assert!(
        m["lot_id"].is_null(),
        "an unknown lot is named, not created"
    );
    // A group separator between variable-length elements.
    let (_, r) = scan(&e.app, STORES, "0105412345678908\u{1d}10L-7\u{1d}3712").await;
    assert_eq!(r["gs1"]["count"], 12, "{r}");
    assert_eq!(r["matches"][0]["quantity"], "12");
    // A GS1 code of an unknown GTIN, and one with a wrong check digit.
    let (_, r) = scan(&e.app, STORES, "(01)04006381333931").await;
    assert_eq!(kinds(&r), Vec::<String>::new());
    assert!(
        r["problem"].as_str().unwrap().contains("04006381333931"),
        "{r}"
    );
    let (status, r) = scan(&e.app, STORES, "(01)05412345678909").await;
    assert_eq!(status, StatusCode::OK);
    assert!(
        r["problem"].as_str().unwrap().contains("check digit"),
        "{r}"
    );
    // A product code in a GS1 code (AI 240), as on labels of products without a GTIN.
    let (_, r) = scan(&e.app, STORES, &format!("(240){bolt_code}(10)L-7")).await;
    assert_eq!(r["matches"][0]["product_id"], BOLT, "{r}");
    assert!(r["matches"][0]["lot_id"].is_string());

    // The lot number alone.
    let (_, r) = scan(&e.app, STORES, "l-7").await;
    assert_eq!(kinds(&r), vec!["lot"], "{r}");
    assert_eq!(r["matches"][0]["expiry_date"], "2027-12-31");

    // A serial unit, plainly and with its product in GS1.
    let (status, m) = post(&e.app, STORES, "/inventory/receipts", json!({ "id": uid(), "product_id": PUMP, "location_id": e.main, "quantity": "1", "serial_number": "SN-SCAN-1" })).await;
    assert_eq!(status, StatusCode::CREATED, "{m}");
    let (_, r) = scan(&e.app, STORES, "SN-SCAN-1").await;
    assert_eq!(kinds(&r), vec!["serial_unit"], "{r}");
    assert_eq!(
        r["matches"][0]["location_id"].as_str(),
        Some(e.main.as_str())
    );
    let (_, pump) = get(&e.app, ADMIN, &format!("/products/{PUMP}")).await;
    let (_, r) = scan(
        &e.app,
        STORES,
        &format!("(240){}(21)SN-SCAN-1", pump["code"].as_str().unwrap()),
    )
    .await;
    assert!(r["matches"][0]["serial_unit_id"].is_string(), "{r}");

    // Nothing known by a code.
    let (status, r) = scan(&e.app, STORES, "NOTHING-HERE").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(kinds(&r), Vec::<String>::new());
    let (status, _) = scan(&e.app, STORES, "  ").await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn scanning_is_scoped_to_the_company_and_the_permissions(db: PgPool) {
    let e = env(db).await;
    // Another company with a location of the same code.
    let other: Uuid = sqlx::query_scalar(
        "INSERT INTO core.companies (id, name, country_code) VALUES ($1, 'Other', 'BE') RETURNING id",
    )
    .bind(Uuid::now_v7())
    .fetch_one(&e.db)
    .await
    .unwrap();
    add_user(&e.db, "other@example.com", "admin", &other.to_string()).await;
    let (status, w) = post(
        &e.app,
        "other@example.com",
        "/inventory/warehouses",
        json!({ "code": "WH9", "name": "Elsewhere" }),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{w}");
    let (_, r) = scan(&e.app, STORES, "WH9-MAIN").await;
    assert_eq!(kinds(&r), Vec::<String>::new(), "{r}");
    let (_, r) = scan(&e.app, "other@example.com", "WH9-MAIN").await;
    assert_eq!(kinds(&r), vec!["location"], "{r}");
    let (_, r) = scan(&e.app, "other@example.com", "WH1-MAIN").await;
    assert_eq!(kinds(&r), Vec::<String>::new(), "{r}");

    // A purchase order number: found by who may read purchasing, not by sales.
    let supplier = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO purchasing.suppliers (id, company_id, name, country) VALUES ($1, $2::uuid, 'S', 'BE')",
    )
    .bind(supplier)
    .bind(COMPANY)
    .execute(&e.db)
    .await
    .unwrap();
    let admin: Uuid = sqlx::query_scalar("SELECT id FROM core.users WHERE email = $1")
        .bind(ADMIN)
        .fetch_one(&e.db)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO purchasing.purchase_orders (id, company_id, number, supplier_id, created_by_user_id)
         VALUES ($1, $2::uuid, 'PO-SCAN-1', $3, $4)",
    )
    .bind(Uuid::now_v7())
    .bind(COMPANY)
    .bind(supplier)
    .bind(admin)
    .execute(&e.db)
    .await
    .unwrap();
    let number = "PO-SCAN-1".to_string();
    let (status, r) = scan(&e.app, ADMIN, &number.to_lowercase()).await;
    assert_eq!(status, StatusCode::OK, "{r}");
    assert!(kinds(&r).contains(&"purchase_order".to_string()), "{r}");
    let (status, r) = scan(&e.app, SALES, &number).await;
    // Sales reads neither inventory nor purchasing in the default roles, or only part of it.
    if status == StatusCode::OK {
        assert!(!kinds(&r).contains(&"purchase_order".to_string()), "{r}");
    } else {
        assert_eq!(status, StatusCode::FORBIDDEN);
    }
}

/// Barcodes a label cannot print are refused when they are saved; a barcode for the new stock
/// unit becomes one stock unit when the unit changes; a serial unit that never was in stock is
/// found only with `serials.read`.
#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn printable_codes_stock_unit_changes_and_serial_visibility(db: PgPool) {
    let e = env(db).await;
    let (status, r) = e.set_barcodes(FRAME, json!([{ "code": "CAFÉ-1" }])).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{r}");
    let (status, r) = post(
        &e.app,
        ADMIN,
        "/inventory/locations",
        json!({ "warehouse_id": e.wh, "code": "B-01", "barcode": "ÉTAGE-1" }),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{r}");
    // A location whose own code has an accent gets a default code a label can print.
    let (status, r) = post(
        &e.app,
        ADMIN,
        "/inventory/locations",
        json!({ "warehouse_id": e.wh, "code": "É-02" }),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{r}");
    assert_eq!(r["barcode"], "WH1---02", "{r}");

    // A new product with a box barcode, whose stock unit then becomes the box.
    sqlx::query("INSERT INTO inventory.uoms (code, name, category, factor) VALUES ('box', 'Box', 'unit', 1) ON CONFLICT DO NOTHING")
        .execute(&e.db)
        .await
        .unwrap();
    let (_, mut p) = get(&e.app, ADMIN, &format!("/products/{FRAME}")).await;
    p["code"] = json!("UNIT-CHANGE");
    p["barcodes"] = json!([]);
    for field in ["id", "version"] {
        p.as_object_mut().unwrap().remove(field);
    }
    let (status, p) = post(&e.app, ADMIN, "/products", p).await;
    assert_eq!(status, StatusCode::CREATED, "{p}");
    let id = p["id"].as_str().unwrap().to_string();
    e.set_box(&id, "12").await;
    let (status, r) = e
        .set_barcodes(&id, json!([{ "code": "BOX-CODE-1", "uom_code": "box" }]))
        .await;
    assert_eq!(status, StatusCode::OK, "{r}");
    let (_, mut p) = get(&e.app, ADMIN, &format!("/products/{id}")).await;
    p["unit"] = json!("box");
    p.as_object_mut().unwrap().remove("barcodes");
    let (status, r) = put(&e.app, ADMIN, &format!("/products/{id}"), p).await;
    assert_eq!(status, StatusCode::OK, "{r}");
    assert_eq!(
        r["barcodes"],
        json!([{ "code": "BOX-CODE-1", "uom_code": null }]),
        "{r}"
    );
    let (_, r) = scan(&e.app, STORES, "BOX-CODE-1").await;
    assert_eq!(r["matches"][0]["quantity"], "1", "{r}");

    // A serial unit that was never in stock.
    add_user(&e.db, "purchaser@example.com", "purchaser", COMPANY).await;
    sqlx::query(
        "INSERT INTO engineering.serial_units (id, company_id, product_id, serial_number, created_by)
         SELECT $1, $2::uuid, $3::uuid, 'SN-NEVER-STOCKED', id FROM core.users WHERE email = $4",
    )
    .bind(Uuid::now_v7())
    .bind(COMPANY)
    .bind(PUMP)
    .bind(ADMIN)
    .execute(&e.db)
    .await
    .unwrap();
    let (_, r) = scan(&e.app, STORES, "SN-NEVER-STOCKED").await;
    assert_eq!(kinds(&r), vec!["serial_unit"], "serials.read: {r}");
    let (status, r) = scan(&e.app, "purchaser@example.com", "SN-NEVER-STOCKED").await;
    assert_eq!(status, StatusCode::OK, "{r}");
    assert_eq!(kinds(&r), Vec::<String>::new(), "inventory only: {r}");
    // Once received, the purchaser finds it.
    post(&e.app, STORES, "/inventory/receipts", json!({ "id": uid(), "product_id": PUMP, "location_id": e.main, "quantity": "1", "serial_number": "SN-STOCKED" })).await;
    let (_, r) = scan(&e.app, "purchaser@example.com", "SN-STOCKED").await;
    assert_eq!(kinds(&r), vec!["serial_unit"], "{r}");
}

/// Raw bytes of a request (a PDF).
async fn raw(
    app: &axum::Router,
    user: &str,
    uri: &str,
    body: Value,
) -> (StatusCode, String, Vec<u8>) {
    let req = Request::builder()
        .method(Method::POST)
        .uri(format!("/api/v1{uri}"))
        .header("x-dev-user", user)
        .header("content-type", "application/json")
        .body(Body::from(body.to_string()))
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    let ct = res
        .headers()
        .get("content-type")
        .map(|v| v.to_str().unwrap().to_string())
        .unwrap_or_default();
    let bytes = res.into_body().collect().await.unwrap().to_bytes().to_vec();
    (status, ct, bytes)
}

fn typst_installed() -> bool {
    std::process::Command::new("typst")
        .arg("--version")
        .output()
        .is_ok_and(|o| o.status.success())
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn labels_are_printed_for_locations_lots_serial_units_and_products(db: PgPool) {
    let e = env(db).await;
    sqlx::query("UPDATE products.products SET tracking = 'lot' WHERE id = $1::uuid")
        .bind(BOLT)
        .execute(&e.db)
        .await
        .unwrap();
    e.set_barcodes(BOLT, json!([{ "code": "5412345678908" }]))
        .await;
    post(&e.app, STORES, "/inventory/receipts", json!({ "id": uid(), "product_id": BOLT, "location_id": e.main, "quantity": "5", "lot_number": "L-1", "expiry_date": "2027-12-31" })).await;
    post(&e.app, STORES, "/inventory/receipts", json!({ "id": uid(), "product_id": PUMP, "location_id": e.main, "quantity": "1", "serial_number": "SN-LABEL" })).await;
    let lot: Uuid = sqlx::query_scalar("SELECT id FROM inventory.lots WHERE lot_number = 'L-1'")
        .fetch_one(&e.db)
        .await
        .unwrap();
    let unit: Uuid = sqlx::query_scalar(
        "SELECT id FROM engineering.serial_units WHERE serial_number = 'SN-LABEL'",
    )
    .fetch_one(&e.db)
    .await
    .unwrap();
    let items = json!([
        { "kind": "location", "id": e.main, "copies": 2 },
        { "kind": "lot", "id": lot },
        { "kind": "serial_unit", "id": unit },
        { "kind": "product", "id": BOLT },
        { "kind": "product", "id": FRAME }
    ]);
    // Wrong requests.
    let (status, _, _) = raw(
        &e.app,
        STORES,
        "/inventory/labels",
        json!({ "size": "a5", "items": items }),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let (status, _, _) = raw(&e.app, STORES, "/inventory/labels", json!({ "items": [] })).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let (status, _, _) = raw(
        &e.app,
        STORES,
        "/inventory/labels",
        json!({ "items": [{ "kind": "lot", "id": Uuid::now_v7() }] }),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _, _) = raw(
        &e.app,
        STORES,
        "/inventory/labels",
        json!({ "items": [{ "kind": "location", "id": e.main, "copies": 0 }] }),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    // FRAME has no barcode: its label holds its product code in a GS1 code (AI 240), so a scan
    // finds FRAME even when another product has a barcode equal to that code.
    let (_, frame) = get(&e.app, ADMIN, &format!("/products/{FRAME}")).await;
    let frame_code = frame["code"].as_str().unwrap().to_string();
    let (status, r) = scan(&e.app, STORES, &format!("(240){frame_code}")).await;
    assert_eq!(status, StatusCode::OK, "{r}");
    assert_eq!(r["matches"][0]["product_id"], FRAME, "{r}");
    if !typst_installed() {
        eprintln!("typst is not installed: the PDFs are not made");
        return;
    }
    for size in ["62x29", "57x32", "100x50", "100x150", "a4"] {
        let (status, ct, pdf) = raw(
            &e.app,
            STORES,
            "/inventory/labels",
            json!({ "size": size, "items": items }),
        )
        .await;
        assert_eq!(
            status,
            StatusCode::OK,
            "{size}: {}",
            String::from_utf8_lossy(&pdf)
        );
        assert_eq!(ct, "application/pdf");
        assert!(pdf.starts_with(b"%PDF"), "{size}");
    }
}
