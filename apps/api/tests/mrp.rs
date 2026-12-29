//! Material requirements planning (ADR 0091): a run nets what confirmed orders and production still
//! need against stock and what is on order, and proposes what to buy or build; a proposal becomes
//! a draft purchase order or a released production order, or is dismissed.

mod common;

use axum::http::{Method, StatusCode};
use common::{call, dec, setup, wait_for_blocked};
use rust_decimal::Decimal;
use serde_json::{json, Value};
use sqlx::PgPool;
use uuid::Uuid;

const ADMIN: &str = "admin@example.com";
const SALES: &str = "sales@example.com";
const VIEWER: &str = "viewer@example.com";
const TECHNICIAN: &str = "technician@example.com"; // no production rights
const PLANNER: &str = "planner@example.com"; // role production
const BUYER: &str = "buyer@example.com"; // role purchaser
const STORES: &str = "stores@example.com"; // role warehouse
const COMPANY: &str = "00000000-0000-7000-8000-000000000001";
const ALPHA: &str = "00000000-0000-7000-8000-000000000401";
// Manufactured: per frame 6.5 m of profile (+10 % scrap) and 24 bolts (+2 %).
const FRAME: &str = "00000000-0000-7000-8000-000000000307";
const PROFILE: &str = "00000000-0000-7000-8000-000000000308";
const BOLT: &str = "00000000-0000-7000-8000-000000000309";

async fn add_user(db: &PgPool, email: &str, role: &str) {
    let uid = Uuid::now_v7();
    sqlx::query("INSERT INTO core.users (id, email, display_name) VALUES ($1, $2, $3)")
        .bind(uid)
        .bind(email)
        .bind(email)
        .execute(db)
        .await
        .unwrap();
    sqlx::query("INSERT INTO core.user_companies (user_id, company_id, roles, is_default) VALUES ($1, $2::uuid, $3, true)")
        .bind(uid)
        .bind(COMPANY)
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

fn id(v: &Value) -> String {
    v["id"].as_str().unwrap().to_string()
}

async fn set_zone(db: &PgPool, zone: &str) {
    sqlx::query("UPDATE core.companies SET time_zone = $1 WHERE id = $2::uuid")
        .bind(zone)
        .bind(COMPANY)
        .execute(db)
        .await
        .unwrap();
}

struct Env {
    app: axum::Router,
    db: PgPool,
    main: String,
}

async fn env(db: PgPool) -> Env {
    let app = setup(db.clone()).await;
    // The dates in these tests are those of the database, which is on UTC.
    set_zone(&db, "UTC").await;
    add_user(&db, PLANNER, "production").await;
    add_user(&db, BUYER, "purchaser").await;
    add_user(&db, STORES, "warehouse").await;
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
        main: w["locations"][0]["id"].as_str().unwrap().into(),
    }
}

impl Env {
    async fn today(&self) -> String {
        sqlx::query_scalar("SELECT current_date::text")
            .fetch_one(&self.db)
            .await
            .unwrap()
    }

    async fn receive(&self, product: &str, quantity: &str) {
        let (status, m) = post(
            &self.app,
            STORES,
            "/inventory/receipts",
            json!({ "id": Uuid::now_v7().to_string(), "location_id": self.main, "product_id": product, "quantity": quantity }),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{m}");
    }

    /// A confirmed order of one line.
    async fn order(&self, product: &str, quantity: &str) -> String {
        let (status, qn) = post(
            &self.app,
            SALES,
            "/quotations",
            json!({ "customer_id": ALPHA, "lines": [{ "product_id": product, "quantity": quantity }] }),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{qn}");
        let qid = id(&qn);
        post(
            &self.app,
            SALES,
            &format!("/quotations/{qid}/send"),
            json!({}),
        )
        .await;
        let (status, o) = post(
            &self.app,
            SALES,
            &format!("/quotations/{qid}/convert"),
            json!({ "customer_reference": "PO" }),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{o}");
        let order = id(&o["order"]);
        post(
            &self.app,
            SALES,
            &format!("/orders/{order}/send"),
            json!({}),
        )
        .await;
        let (status, o) = post(
            &self.app,
            SALES,
            &format!("/orders/{order}/confirm"),
            json!({}),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{o}");
        let (status, o) = get(&self.app, SALES, &format!("/orders/{order}")).await;
        assert_eq!(status, StatusCode::OK, "{o}");
        o["order"]["number"].as_str().unwrap().into()
    }

    async fn run(&self, who: &str, body: Value) -> (StatusCode, Value) {
        post(&self.app, who, "/mrp/runs", body).await
    }

    async fn proposals(&self, who: &str, query: &str) -> Vec<Value> {
        let (status, p) = get(&self.app, who, &format!("/mrp/proposals?{query}")).await;
        assert_eq!(status, StatusCode::OK, "{who}: {p}");
        p.as_array().unwrap().clone()
    }
}

fn of<'a>(list: &'a [Value], product: &str) -> &'a Value {
    list.iter()
        .find(|p| p["product_id"] == product)
        .unwrap_or_else(|| panic!("no proposal for {product} in {list:?}"))
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_run_proposes_what_the_orders_still_need_and_replaces_the_open_proposals(db: PgPool) {
    let e = env(db).await;
    let number = e.order(FRAME, "2").await;
    let today = e.today().await;

    let (status, run) = e.run(PLANNER, json!({})).await;
    assert_eq!(status, StatusCode::CREATED, "{run}");
    assert!(run["number"].as_str().unwrap().starts_with("MRP"), "{run}");
    assert_eq!(run["horizon_days"], 90);
    assert_eq!(run["proposals"], 3);
    assert_eq!(run["planned_on"], today.as_str());

    let open = e.proposals(PLANNER, "").await;
    assert_eq!(open.len(), 3);
    // The frames are built, from the order.
    let frame = of(&open, FRAME);
    assert_eq!(frame["kind"], "production");
    assert_eq!(dec(&frame["quantity"]), Decimal::from(2));
    assert_eq!(frame["reason"], "demand");
    assert_eq!(frame["need_date"], today.as_str());
    assert_eq!(frame["pegging"][0]["kind"], "sales_order");
    assert_eq!(frame["pegging"][0]["number"], number.as_str());
    assert_eq!(frame["supplier_id"], Value::Null);
    assert_eq!(frame["status"], "open");
    // The components are bought for the day the build starts: 2 x 6.5 x 1.10 and 2 x 24 x 1.02.
    let profile = of(&open, PROFILE);
    assert_eq!(profile["kind"], "purchase");
    assert_eq!(
        dec(&profile["quantity"]),
        "14.3".parse::<Decimal>().unwrap()
    );
    assert_eq!(profile["pegging"][0]["kind"], "planned");
    assert_eq!(profile["pegging"][0]["number"], "FRAME-A");
    assert_eq!(
        dec(&of(&open, BOLT)["quantity"]),
        "48.96".parse::<Decimal>().unwrap()
    );

    // With the parts in stock only the frames are left to build.
    e.receive(PROFILE, "20").await;
    e.receive(BOLT, "100").await;
    let (_, run2) = e.run(PLANNER, json!({ "horizon_days": 30 })).await;
    assert_eq!(run2["proposals"], 1);
    assert_eq!(run2["horizon_days"], 30);
    let open = e.proposals(PLANNER, "").await;
    assert_eq!(open.len(), 1);
    assert_eq!(open[0]["product_id"], FRAME);
    assert_eq!(open[0]["run_number"], run2["number"]);
    // The first run's proposals were replaced, not deleted.
    let old = e.proposals(PLANNER, "status=superseded").await;
    assert_eq!(old.len(), 3);
    assert_eq!(e.proposals(PLANNER, "status=all").await.len(), 4);
    let (_, runs) = get(&e.app, PLANNER, "/mrp/runs").await;
    assert_eq!(runs.as_array().unwrap().len(), 2);
    assert_eq!(runs[0]["number"], run2["number"], "newest first");

    // Frames in stock cover the order: nothing to do.
    e.receive(FRAME, "2").await;
    let (_, run3) = e.run(PLANNER, json!({})).await;
    assert_eq!(run3["proposals"], 0);
    assert!(e.proposals(PLANNER, "").await.is_empty());

    // The filters.
    assert_eq!(
        e.proposals(PLANNER, &format!("product_id={FRAME}&status=all"))
            .await
            .len(),
        2
    );
    assert_eq!(
        e.proposals(PLANNER, &format!("run_id={}&status=all", id(&run2)))
            .await
            .len(),
        1
    );
    assert_eq!(
        e.proposals(PLANNER, "kind=purchase&status=all").await.len(),
        2
    );
    for bad in ["status=nope", "kind=nope"] {
        let (status, _) = get(&e.app, PLANNER, &format!("/mrp/proposals?{bad}")).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{bad}");
    }
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_blocked_lot_covers_no_demand_and_one_in_quarantine_does(db: PgPool) {
    let e = env(db).await;
    e.order(FRAME, "2").await;
    sqlx::query("UPDATE products.products SET tracking = 'lot' WHERE id = $1::uuid")
        .bind(FRAME)
        .execute(&e.db)
        .await
        .unwrap();
    let body = json!({ "id": Uuid::now_v7().to_string(), "location_id": e.main, "product_id": FRAME,
                       "quantity": "2", "lot_number": "F-1" });
    let (status, m) = post(&e.app, STORES, "/inventory/receipts", body).await;
    assert_eq!(status, StatusCode::CREATED, "{m}");
    for (lot, frames) in [("available", 0), ("quarantine", 0), ("blocked", 1)] {
        sqlx::query("UPDATE inventory.lots SET status = $1")
            .bind(lot)
            .execute(&e.db)
            .await
            .unwrap();
        let (status, run) = e.run(PLANNER, json!({})).await;
        assert_eq!(status, StatusCode::CREATED, "{run}");
        let open = e.proposals(PLANNER, &format!("product_id={FRAME}")).await;
        assert_eq!(open.len(), frames, "{lot}: {open:?}");
    }
    // Net-change planning sees it too, both ways.
    for (lot, frames) in [("available", 0), ("blocked", 1)] {
        sqlx::query("UPDATE inventory.lots SET status = $1")
            .bind(lot)
            .execute(&e.db)
            .await
            .unwrap();
        let (status, run) = e.run(PLANNER, json!({ "mode": "net_change" })).await;
        assert_eq!(status, StatusCode::CREATED, "{run}");
        let open = e.proposals(PLANNER, &format!("product_id={FRAME}")).await;
        assert_eq!(open.len(), frames, "net change, {lot}: {open:?}");
    }
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn planning_parameters_and_the_preferred_supplier_shape_a_proposal(db: PgPool) {
    let e = env(db).await;
    e.order(FRAME, "2").await;
    let (status, supplier) = post(
        &e.app,
        BUYER,
        "/suppliers",
        json!({ "name": "Steel NV", "code": "STEEL", "country": "be", "order_weekdays": [1, 2, 3, 4, 5, 6, 7] }),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{supplier}");
    let supplier = id(&supplier);
    // Preferred for the profile: at least 50 at a time, four days of lead time.
    let (status, sp) = post(
        &e.app,
        BUYER,
        &format!("/suppliers/{supplier}/products/{PROFILE}"),
        json!({ "unit_price": "3.20", "moq": "50", "lead_time_days": 4, "is_preferred": true }),
    )
    .await;
    assert!(status.is_success(), "{status}: {sp}");
    // Packs of 12, and 5 to keep in stock.
    let (_, product) = get(&e.app, ADMIN, &format!("/products/{PROFILE}")).await;
    let mut body = product.clone();
    body["order_multiple"] = json!("12");
    body["safety_stock"] = json!("5");
    let (status, saved) = put(&e.app, ADMIN, &format!("/products/{PROFILE}"), body.clone()).await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    assert_eq!(dec(&saved["order_multiple"]), Decimal::from(12));
    assert_eq!(dec(&saved["safety_stock"]), Decimal::from(5));
    // A multiple of nothing, a negative stock and a fraction the column would round away.
    for (field, value) in [
        ("order_multiple", "0"),
        ("order_multiple", "0.00004"),
        ("order_multiple", "1.23456"),
        ("safety_stock", "-1"),
    ] {
        let mut bad = body.clone();
        bad[field] = json!(value);
        let (status, _) = put(&e.app, ADMIN, &format!("/products/{PROFILE}"), bad).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{field} {value}");
    }
    // Four decimals, and zeros after them, are fine.
    for value in ["0.0001", "12.0000", "12"] {
        let mut ok = body.clone();
        ok["order_multiple"] = json!(value);
        let (status, saved) = put(&e.app, ADMIN, &format!("/products/{PROFILE}"), ok).await;
        assert_eq!(status, StatusCode::OK, "{value}: {saved}");
    }
    let (status, _) = put(&e.app, ADMIN, &format!("/products/{PROFILE}"), body.clone()).await;
    assert_eq!(status, StatusCode::OK);

    e.run(PLANNER, json!({})).await;
    let open = e.proposals(PLANNER, "").await;
    let profile = of(&open, PROFILE);
    // 14.3 to build, plus 5 safety stock = 19.3; the supplier wants 50; packs of 12 make 60.
    assert_eq!(dec(&profile["quantity"]), Decimal::from(60));
    assert_eq!(profile["supplier_id"], supplier.as_str());
    assert_eq!(profile["supplier_name"], "Steel NV");
    // The build starts today, so the four days of lead time reach past the day it is needed.
    assert_eq!(profile["order_date"], e.today().await.as_str());
    assert_eq!(profile["late"], true);

    // The safety stock alone makes a proposal for a product nothing needs.
    sqlx::query("UPDATE products.products SET safety_stock = 3 WHERE id = $1::uuid")
        .bind(BOLT)
        .execute(&e.db)
        .await
        .unwrap();
    e.receive(PROFILE, "100").await;
    e.receive(BOLT, "50").await;
    e.run(PLANNER, json!({})).await;
    let open = e.proposals(PLANNER, "").await;
    let bolt = of(&open, BOLT);
    // 50 - 48.96 = 1.04 is left, which is above zero but below the 3 to keep: not a shortage of
    // what the build needs, only of the safety stock.
    assert_eq!(bolt["reason"], "safety_stock", "{bolt}");
    assert_eq!(dec(&bolt["quantity"]), "1.96".parse::<Decimal>().unwrap());
    assert!(
        open.iter().all(|p| p["product_id"] != PROFILE),
        "100 m cover it"
    );
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn proposals_become_draft_purchase_orders_and_released_production_orders(db: PgPool) {
    let e = env(db).await;
    e.order(FRAME, "2").await;
    let (_, supplier) = post(
        &e.app,
        BUYER,
        "/suppliers",
        json!({ "name": "Steel NV", "code": "STEEL", "country": "be", "order_weekdays": [1, 2, 3, 4, 5, 6, 7] }),
    )
    .await;
    let supplier = id(&supplier);
    e.run(PLANNER, json!({})).await;
    let open = e.proposals(PLANNER, "").await;
    let profile = id(of(&open, PROFILE));
    let frame = id(of(&open, FRAME));
    let bolt = id(of(&open, BOLT));

    // A purchase needs a supplier: the product has no preferred one.
    let (status, r) = post(
        &e.app,
        BUYER,
        &format!("/mrp/proposals/{profile}/convert"),
        json!({}),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{r}");
    let (status, r) = post(
        &e.app,
        BUYER,
        &format!("/mrp/proposals/{profile}/convert"),
        json!({ "supplier_id": supplier }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{r}");
    assert_eq!(r["proposal"]["status"], "converted");
    let po = r["converted_to"].as_str().unwrap();
    assert_eq!(r["proposal"]["converted_to"], po);
    let (status, order) = get(&e.app, BUYER, &format!("/purchase-orders/{po}")).await;
    assert_eq!(status, StatusCode::OK, "{order}");
    assert_eq!(order["number"], r["number"]);
    assert_eq!(order["status"], "draft");
    assert_eq!(order["supplier_id"], supplier.as_str());
    assert_eq!(order["expected_delivery_date"], e.today().await.as_str());
    assert_eq!(order["lines"][0]["product_id"], PROFILE);
    assert_eq!(
        dec(&order["lines"][0]["quantity"]),
        "14.3".parse::<Decimal>().unwrap()
    );
    // It is acted on once.
    let (status, _) = post(
        &e.app,
        BUYER,
        &format!("/mrp/proposals/{profile}/convert"),
        json!({ "supplier_id": supplier }),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);

    // Who may do what: a buyer does not build, a planner does not buy.
    let (status, _) = post(
        &e.app,
        BUYER,
        &format!("/mrp/proposals/{frame}/convert"),
        json!({}),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, _) = post(
        &e.app,
        PLANNER,
        &format!("/mrp/proposals/{bolt}/convert"),
        json!({ "supplier_id": supplier }),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, _) = post(
        &e.app,
        TECHNICIAN,
        &format!("/mrp/proposals/{frame}/dismiss"),
        json!({}),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    // The frames are released to production for stock, ready on the need date.
    e.receive(PROFILE, "20").await;
    e.receive(BOLT, "100").await;
    let (status, r) = post(
        &e.app,
        PLANNER,
        &format!("/mrp/proposals/{frame}/convert"),
        json!({}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{r}");
    let mo = r["converted_to"].as_str().unwrap();
    let (status, order) = get(&e.app, PLANNER, &format!("/production-orders/{mo}")).await;
    assert_eq!(status, StatusCode::OK, "{order}");
    assert_eq!(order["number"], r["number"]);
    assert_eq!(order["status"], "released");
    assert_eq!(order["product_id"], FRAME);
    assert_eq!(dec(&order["quantity"]), Decimal::from(2));
    assert_eq!(order["planned_ready_date"], e.today().await.as_str());
    let actions: Vec<String> = sqlx::query_scalar(
        "SELECT action FROM audit.events WHERE entity = 'mrp_proposal' ORDER BY id",
    )
    .fetch_all(&e.db)
    .await
    .unwrap();
    assert_eq!(actions, ["converted", "converted"]);

    // A proposal can also be dismissed, once.
    let (status, r) = post(
        &e.app,
        BUYER,
        &format!("/mrp/proposals/{bolt}/dismiss"),
        json!({}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{r}");
    assert_eq!(r["status"], "dismissed");
    let (status, _) = post(
        &e.app,
        BUYER,
        &format!("/mrp/proposals/{bolt}/dismiss"),
        json!({}),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(e.proposals(PLANNER, "status=dismissed").await.len(), 1);
    assert!(
        e.proposals(PLANNER, "").await.is_empty(),
        "nothing is open any more"
    );
    let (status, _) = post(
        &e.app,
        PLANNER,
        &format!("/mrp/proposals/{}/dismiss", Uuid::now_v7()),
        json!({}),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn running_needs_production_rights_and_reading_follows_what_one_may_see(db: PgPool) {
    let e = env(db).await;
    e.order(FRAME, "2").await;
    for who in [SALES, VIEWER, BUYER, STORES, TECHNICIAN] {
        let (status, _) = e.run(who, json!({})).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{who} cannot run");
    }
    for horizon in [0, -5, 731] {
        let (status, _) = e.run(PLANNER, json!({ "horizon_days": horizon })).await;
        assert_eq!(
            status,
            StatusCode::UNPROCESSABLE_ENTITY,
            "horizon {horizon}"
        );
    }
    let (status, _) = e.run(ADMIN, json!({})).await;
    assert_eq!(status, StatusCode::CREATED);

    // The planner sees everything; the buyer only what is bought; others nothing.
    assert_eq!(e.proposals(PLANNER, "").await.len(), 3);
    let buyer = e.proposals(BUYER, "").await;
    assert_eq!(buyer.len(), 2);
    assert!(buyer.iter().all(|p| p["kind"] == "purchase"));
    // Sales follows production, so it sees what is built, and nothing that is bought.
    let sales = e.proposals(SALES, "").await;
    assert_eq!(sales.len(), 1);
    assert_eq!(sales[0]["kind"], "production");
    let (status, _) = get(&e.app, TECHNICIAN, "/mrp/proposals").await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, _) = get(&e.app, TECHNICIAN, "/mrp/runs").await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, runs) = get(&e.app, BUYER, "/mrp/runs").await;
    assert_eq!(status, StatusCode::OK, "{runs}");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn what_is_on_order_and_in_production_counts(db: PgPool) {
    let e = env(db).await;
    e.order(FRAME, "2").await;
    let (_, supplier) = post(
        &e.app,
        BUYER,
        "/suppliers",
        json!({ "name": "Steel NV", "code": "STEEL", "country": "be", "order_weekdays": [1, 2, 3, 4, 5, 6, 7] }),
    )
    .await;
    let supplier = id(&supplier);
    // 10 m of profile (4.3 short of what the frames need) and 100 bolts (enough) are on a purchase
    // order.
    let (status, po) = post(
        &e.app,
        BUYER,
        "/purchase-orders",
        json!({ "supplier_id": supplier, "lines": [
            { "product_id": PROFILE, "quantity": "10", "unit_price": "3" },
            { "product_id": BOLT, "quantity": "100", "unit_price": "0.1" } ] }),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{po}");
    // A draft is only an intention: it does not count yet.
    e.run(PLANNER, json!({})).await;
    assert_eq!(e.proposals(PLANNER, "").await.len(), 3);
    let (status, a) = post(
        &e.app,
        ADMIN,
        &format!("/purchase-orders/{}/approve", id(&po)),
        json!({}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{a}");
    e.run(PLANNER, json!({})).await;
    let open = e.proposals(PLANNER, "").await;
    assert_eq!(open.len(), 2, "the frames and 4.3 m of profile: {open:?}");
    assert_eq!(of(&open, FRAME)["kind"], "production");
    assert_eq!(
        dec(&of(&open, PROFILE)["quantity"]),
        "4.3".parse::<Decimal>().unwrap()
    );

    // A production order that is released counts as supply, and its components as demand.
    let (status, mo) = post(
        &e.app,
        PLANNER,
        "/production-orders",
        json!({ "product_id": FRAME, "quantity": "2" }),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{mo}");
    let (_, run) = e.run(PLANNER, json!({})).await;
    // The build covers the order, so no frames are proposed again. Its components are asked for
    // from stock that is not there: the purchase order covers the bolts and 10 m of the 14.3 m of
    // profile, and what is still short is exactly the 4.3 m.
    assert_eq!(run["proposals"], 1, "{run}");
    let open = e.proposals(PLANNER, "").await;
    assert_eq!(open[0]["product_id"], PROFILE);
    assert_eq!(open[0]["reason"], "demand");
    assert_eq!(dec(&open[0]["quantity"]), "4.3".parse::<Decimal>().unwrap());
    assert_eq!(open[0]["pegging"][0]["kind"], "production_order");
    assert_eq!(open[0]["pegging"][0]["number"], mo["number"]);
    let (_, runs) = get(&e.app, PLANNER, "/mrp/runs").await;
    assert_eq!(runs.as_array().unwrap().len(), 3);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_proposals_are_paged_in_a_stable_order(db: PgPool) {
    let e = env(db).await;
    e.order(FRAME, "2").await;
    e.run(PLANNER, json!({})).await;
    let all = e.proposals(PLANNER, "").await;
    assert_eq!(all.len(), 3);
    // One at a time, each page after the last one of the page before, gives the same list.
    let mut paged: Vec<String> = Vec::new();
    let mut after = String::new();
    loop {
        let query = if after.is_empty() {
            "limit=1".to_string()
        } else {
            format!("limit=1&after={after}")
        };
        let page = e.proposals(PLANNER, &query).await;
        assert!(page.len() <= 1);
        let Some(last) = page.last() else { break };
        after = id(last);
        paged.push(after.clone());
    }
    let all_ids: Vec<String> = all.iter().map(id).collect();
    assert_eq!(paged, all_ids);
    // The filters carry over, and the page size is bounded.
    let page = e.proposals(PLANNER, "kind=purchase&limit=1").await;
    assert_eq!(page.len(), 1);
    let rest = e
        .proposals(
            PLANNER,
            &format!("kind=purchase&limit=500&after={}", id(&page[0])),
        )
        .await;
    assert_eq!(rest.len(), 1);
    assert_ne!(id(&rest[0]), id(&page[0]));
    // Out-of-range limits are clamped, not refused: both give a page of one.
    for limit in ["limit=0", "limit=-3"] {
        assert_eq!(e.proposals(PLANNER, limit).await.len(), 1, "{limit}");
    }
    let (status, _) = get(
        &e.app,
        PLANNER,
        &format!("/mrp/proposals?after={}", Uuid::now_v7()),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn runs_of_one_company_follow_each_other_and_do_not_duplicate_proposals(db: PgPool) {
    let e = env(db).await;
    e.order(FRAME, "2").await;
    let (a, b) = tokio::join!(e.run(PLANNER, json!({})), e.run(PLANNER, json!({})));
    assert_eq!(a.0, StatusCode::CREATED, "{}", a.1);
    assert_eq!(b.0, StatusCode::CREATED, "{}", b.1);
    // Whichever came second replaced what the first made: three open, three replaced.
    assert_eq!(e.proposals(PLANNER, "").await.len(), 3);
    assert_eq!(e.proposals(PLANNER, "status=superseded").await.len(), 3);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_conversion_waits_for_the_run_in_progress_and_finds_its_proposal_replaced(db: PgPool) {
    let e = env(db.clone()).await;
    e.order(FRAME, "2").await;
    let (_, supplier) = post(
        &e.app,
        BUYER,
        "/suppliers",
        json!({ "name": "Steel NV", "code": "STEEL", "country": "be", "order_weekdays": [1, 2, 3, 4, 5, 6, 7] }),
    )
    .await;
    let supplier = id(&supplier);
    e.run(PLANNER, json!({})).await;
    let profile = id(of(&e.proposals(PLANNER, "").await, PROFILE));

    // Stand in for a run that is half way: it holds the company's planning lock.
    let mut holder = db.acquire().await.unwrap();
    sqlx::query("SELECT pg_advisory_lock(hashtextextended($1, 0))")
        .bind(format!("mrp:{COMPANY}"))
        .execute(&mut *holder)
        .await
        .unwrap();
    let app = e.app.clone();
    let convert = tokio::spawn({
        let profile = profile.clone();
        async move {
            post(
                &app,
                BUYER,
                &format!("/mrp/proposals/{profile}/convert"),
                json!({ "supplier_id": supplier }),
            )
            .await
        }
    });
    wait_for_blocked(&db, 1).await;
    assert!(!convert.is_finished(), "the conversion waits for the run");
    // The run replaces the proposals and ends.
    sqlx::query("UPDATE mrp.proposals SET status = 'superseded' WHERE status = 'open'")
        .execute(&mut *holder)
        .await
        .unwrap();
    sqlx::query("SELECT pg_advisory_unlock(hashtextextended($1, 0))")
        .bind(format!("mrp:{COMPANY}"))
        .execute(&mut *holder)
        .await
        .unwrap();
    let (status, r) = convert.await.unwrap();
    assert_eq!(status, StatusCode::CONFLICT, "{r}");
    let orders: i64 = sqlx::query_scalar("SELECT count(*) FROM purchasing.purchase_orders")
        .fetch_one(&e.db)
        .await
        .unwrap();
    assert_eq!(orders, 0, "nothing was ordered from a replaced proposal");

    // A run waits for a conversion in the same way (the lock is the company's, not the proposal's).
    sqlx::query("SELECT pg_advisory_lock(hashtextextended($1, 0))")
        .bind(format!("mrp:{COMPANY}"))
        .execute(&mut *holder)
        .await
        .unwrap();
    let app = e.app.clone();
    let run = tokio::spawn(async move { post(&app, PLANNER, "/mrp/runs", json!({})).await });
    wait_for_blocked(&db, 1).await;
    assert!(!run.is_finished(), "the run waits for the lock");
    sqlx::query("SELECT pg_advisory_unlock(hashtextextended($1, 0))")
        .bind(format!("mrp:{COMPANY}"))
        .execute(&mut *holder)
        .await
        .unwrap();
    let (status, r) = run.await.unwrap();
    assert_eq!(status, StatusCode::CREATED, "{r}");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_components_of_a_build_are_needed_from_the_day_its_work_starts(db: PgPool) {
    let e = env(db).await;
    // A build for stock that starts in five days: nothing is on hand for its components.
    let start: String = sqlx::query_scalar("SELECT (current_date + 5)::text")
        .fetch_one(&e.db)
        .await
        .unwrap();
    let (status, mo) = post(
        &e.app,
        PLANNER,
        "/production-orders",
        json!({ "product_id": FRAME, "quantity": "2", "start_date": start }),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{mo}");
    e.run(PLANNER, json!({})).await;
    let open = e.proposals(PLANNER, "").await;
    let profile = of(&open, PROFILE);
    assert_eq!(profile["need_date"], start.as_str(), "{profile}");
    assert_eq!(profile["pegging"][0]["kind"], "production_order");
    // Scheduling the order again from another day moves the day its materials are needed.
    let later: String = sqlx::query_scalar("SELECT (current_date + 9)::text")
        .fetch_one(&e.db)
        .await
        .unwrap();
    let (status, r) = post(
        &e.app,
        PLANNER,
        &format!("/production-orders/{}/schedule", id(&mo)),
        json!({ "start_date": later }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{r}");
    e.run(PLANNER, json!({})).await;
    let open = e.proposals(PLANNER, "").await;
    assert_eq!(of(&open, PROFILE)["need_date"], later.as_str());
    // An order from before the planning knew start days is needed today.
    sqlx::query("UPDATE production.production_orders SET planned_start_date = NULL")
        .execute(&e.db)
        .await
        .unwrap();
    e.run(PLANNER, json!({})).await;
    let today = e.today().await;
    assert_eq!(
        of(&e.proposals(PLANNER, "").await, PROFILE)["need_date"],
        today.as_str()
    );
}

const HOSE: &str = "00000000-0000-7000-8000-000000000304";

fn proposal_decisions(mut proposals: Vec<Value>) -> Vec<Value> {
    for proposal in &mut proposals {
        let fields = proposal.as_object_mut().unwrap();
        for field in ["id", "run_id", "run_number", "created_at"] {
            fields.remove(field);
        }
    }
    proposals.sort_unstable_by_key(Value::to_string);
    proposals
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn net_change_retires_removed_bom_demand_and_preserves_unrelated_proposals(db: PgPool) {
    let e = env(db).await;
    e.order(FRAME, "2").await;
    e.order(HOSE, "1").await;
    let input = json!({ "mode": "net_change" });
    let (status, baseline) = e.run(PLANNER, input.clone()).await;
    assert_eq!(status, StatusCode::CREATED, "{baseline}");
    let before = e.proposals(PLANNER, "").await;
    assert_eq!(before.len(), 4);

    let (status, noop) = e.run(PLANNER, input.clone()).await;
    assert_eq!(status, StatusCode::CREATED, "{noop}");
    assert_eq!(noop["proposals"], 0);
    assert_eq!(e.proposals(PLANNER, "").await, before);

    sqlx::query("UPDATE engineering.boms SET status = 'obsolete' WHERE product_id = $1::uuid")
        .bind(FRAME)
        .execute(&e.db)
        .await
        .unwrap();
    let (status, run) = e.run(PLANNER, input).await;
    assert_eq!(status, StatusCode::CREATED, "{run}");
    let incremental = e.proposals(PLANNER, "").await;
    assert_eq!(incremental.len(), 2);
    assert_eq!(of(&incremental, FRAME)["kind"], "purchase");
    assert_eq!(id(of(&incremental, HOSE)), id(of(&before, HOSE)));

    let (status, full) = e.run(PLANNER, json!({})).await;
    assert_eq!(status, StatusCode::CREATED, "{full}");
    assert_eq!(
        proposal_decisions(incremental),
        proposal_decisions(e.proposals(PLANNER, "").await)
    );
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn net_change_keeps_a_mark_committed_after_its_snapshot(db: PgPool) {
    let e = env(db).await;
    e.order(HOSE, "3").await;
    let (status, _) = e.run(PLANNER, json!({})).await;
    assert_eq!(status, StatusCode::CREATED);
    let initial = e.proposals(PLANNER, "").await;
    e.receive(HOSE, "1").await;

    // Pause proposal replacement after the run has captured its inputs.
    let mut blocker = e.db.begin().await.unwrap();
    sqlx::query("SELECT id FROM mrp.proposals WHERE id = $1::uuid FOR UPDATE")
        .bind(id(of(&initial, HOSE)))
        .execute(&mut *blocker)
        .await
        .unwrap();
    let input = json!({ "mode": "net_change" });
    let request = {
        let app = e.app.clone();
        let input = input.clone();
        tokio::spawn(async move { post(&app, PLANNER, "/mrp/runs", input).await })
    };
    tokio::time::timeout(std::time::Duration::from_secs(10), async {
        loop {
            let waiting: bool = sqlx::query_scalar(
                "SELECT EXISTS (SELECT FROM pg_stat_activity
                 WHERE datname = current_database() AND wait_event_type = 'Lock'
                   AND query LIKE 'UPDATE mrp.proposals SET status = %')",
            )
            .fetch_one(&e.db)
            .await
            .unwrap();
            if waiting {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(20)).await;
        }
    })
    .await
    .expect("MRP runner did not reach proposal replacement");
    e.receive(HOSE, "2").await;
    blocker.commit().await.unwrap();

    let (status, run) = request.await.unwrap();
    assert_eq!(status, StatusCode::CREATED, "{run}");
    let snapshot = e.proposals(PLANNER, "").await;
    assert_eq!(dec(&of(&snapshot, HOSE)["quantity"]), Decimal::from(2));
    let (status, run) = e.run(PLANNER, input).await;
    assert_eq!(status, StatusCode::CREATED, "{run}");
    assert!(e.proposals(PLANNER, "").await.is_empty());
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn net_change_rebuilds_when_the_horizon_advances(db: PgPool) {
    let e = env(db).await;
    e.order(HOSE, "1").await;
    sqlx::query(
        "UPDATE sales.order_lines SET delivery_date = $1::date + 5 WHERE product_id = $2::uuid",
    )
    .bind(tradocraft_core::today())
    .bind(HOSE)
    .execute(&e.db)
    .await
    .unwrap();
    let input = json!({ "mode": "net_change", "horizon_days": 4 });
    let (status, first) = e.run(PLANNER, input.clone()).await;
    assert_eq!(status, StatusCode::CREATED, "{first}");
    assert_eq!(first["proposals"], 0);

    let (status, expanded) = e
        .run(PLANNER, json!({ "mode": "net_change", "horizon_days": 5 }))
        .await;
    assert_eq!(status, StatusCode::CREATED, "{expanded}");
    let original = id(of(&e.proposals(PLANNER, "").await, HOSE));

    // Simulate arriving the day after the last compatible planning run.
    sqlx::query("UPDATE mrp.runs SET planned_on = planned_on - 1 WHERE company_id = $1::uuid")
        .bind(COMPANY)
        .execute(&e.db)
        .await
        .unwrap();
    let (status, rollover) = e
        .run(PLANNER, json!({ "mode": "net_change", "horizon_days": 5 }))
        .await;
    assert_eq!(status, StatusCode::CREATED, "{rollover}");
    assert_ne!(original, id(of(&e.proposals(PLANNER, "").await, HOSE)));
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn net_change_replans_all_lines_of_a_shared_purchase_order(db: PgPool) {
    let e = env(db).await;
    e.order(HOSE, "5").await;
    e.order(PROFILE, "5").await;
    let today = tradocraft_core::today();
    sqlx::query(
        "UPDATE sales.order_lines SET delivery_date = $1::date + 20
         WHERE product_id IN ($2::uuid, $3::uuid)",
    )
    .bind(today)
    .bind(HOSE)
    .bind(PROFILE)
    .execute(&e.db)
    .await
    .unwrap();
    let (status, supplier) = post(
        &e.app,
        BUYER,
        "/suppliers",
        json!({ "name": "Net change supplier", "country": "be", "order_weekdays": [1, 2, 3, 4, 5, 6, 7] }),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{supplier}");
    let (status, po) = post(
        &e.app,
        BUYER,
        "/purchase-orders",
        json!({ "supplier_id": id(&supplier), "expected_delivery_date": today,
            "lines": [
                { "product_id": HOSE, "quantity": "5", "unit_price": "1" },
                { "product_id": PROFILE, "quantity": "5", "unit_price": "1" }
            ] }),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{po}");
    let (status, approved) = post(
        &e.app,
        ADMIN,
        &format!("/purchase-orders/{}/approve", id(&po)),
        json!({}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{approved}");

    let (status, full) = e.run(PLANNER, json!({})).await;
    assert_eq!(status, StatusCode::CREATED, "{full}");
    let initial = e.proposals(PLANNER, "").await;
    assert_eq!(initial.len(), 1);
    assert_eq!(initial[0]["kind"], "reschedule_out");

    // Only the profile's sales date changes. The PO proposal is anchored to the hose.
    assert_eq!(initial[0]["product_id"], HOSE);
    sqlx::query(
        "UPDATE sales.order_lines SET delivery_date = $1::date WHERE product_id = $2::uuid",
    )
    .bind(today)
    .bind(PROFILE)
    .execute(&e.db)
    .await
    .unwrap();
    let (status, incremental) = e.run(PLANNER, json!({ "mode": "net_change" })).await;
    assert_eq!(status, StatusCode::CREATED, "{incremental}");
    assert!(e.proposals(PLANNER, "").await.is_empty());

    let (status, full) = e.run(PLANNER, json!({})).await;
    assert_eq!(status, StatusCode::CREATED, "{full}");
    assert!(e.proposals(PLANNER, "").await.is_empty());
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn warehouse_change_replans_stock_added_while_the_change_was_uncommitted(db: PgPool) {
    let e = env(db).await;
    e.order(HOSE, "3").await;
    let input = json!({ "mode": "net_change" });
    let (status, first) = e.run(PLANNER, input.clone()).await;
    assert_eq!(status, StatusCode::CREATED, "{first}");
    assert_eq!(
        dec(&of(&e.proposals(PLANNER, "").await, HOSE)["quantity"]),
        Decimal::from(3)
    );

    // Stock arrives. A receipt can no longer land in a warehouse while a change to it is
    // uncommitted (the receipt holds the warehouse row FOR SHARE and waits), so the receipt goes
    // first; what matters here is that the run below consumes its product mark while the
    // warehouse change is still uncommitted.
    e.receive(HOSE, "3").await;
    let mut warehouse_change = e.db.begin().await.unwrap();
    sqlx::query(
        "UPDATE inventory.warehouses SET active = false
         WHERE id = (SELECT warehouse_id FROM inventory.locations WHERE id = $1::uuid)",
    )
    .bind(&e.main)
    .execute(&mut *warehouse_change)
    .await
    .unwrap();
    // The run still sees the active warehouse and consumes the receipt's product mark.
    let (status, intermediate) = e.run(PLANNER, input.clone()).await;
    assert_eq!(status, StatusCode::CREATED, "{intermediate}");
    assert!(e.proposals(PLANNER, "").await.is_empty());

    warehouse_change.commit().await.unwrap();
    let (status, last) = e.run(PLANNER, input).await;
    assert_eq!(status, StatusCode::CREATED, "{last}");
    assert_eq!(
        dec(&of(&e.proposals(PLANNER, "").await, HOSE)["quantity"]),
        Decimal::from(3)
    );
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_new_company_sees_shared_product_changes_committed_after_its_baseline(db: PgPool) {
    use tradocraft_core::companies::{provision, ProvisionSpec};
    use tradocraft_mrp::run::{run_locked, RunMode};

    let e = env(db).await;
    let mut shared_change = e.db.begin().await.unwrap();
    sqlx::query("UPDATE products.products SET safety_stock = 3 WHERE id = $1::uuid")
        .bind(HOSE)
        .execute(&mut *shared_change)
        .await
        .unwrap();

    let mut provisioning = e.db.begin().await.unwrap();
    let company = provision(
        &mut provisioning,
        &ProvisionSpec {
            name: "New plans BV".into(),
            legal_name: None,
            vat_number: None,
            country_code: "BE".into(),
            currency: "EUR".into(),
            default_language: "en".into(),
            languages: vec![],
            admin_email: "new-plans@example.com".into(),
            admin_display_name: "New Planner".into(),
        },
    )
    .await
    .unwrap();
    provisioning.commit().await.unwrap();

    let baseline = run_locked(&e.db, &company.admin, 90, RunMode::Regenerative)
        .await
        .unwrap();
    assert_eq!(baseline.proposals, 0);
    shared_change.commit().await.unwrap();

    let run = run_locked(&e.db, &company.admin, 90, RunMode::NetChange)
        .await
        .unwrap();
    assert_eq!(run.proposals, 1);
    let quantity: Decimal =
        sqlx::query_scalar("SELECT quantity FROM mrp.proposals WHERE company_id = $1 AND product_id = $2::uuid AND status = 'open'")
            .bind(company.admin.company_id)
            .bind(HOSE)
            .fetch_one(&e.db)
            .await
            .unwrap();
    assert_eq!(quantity, Decimal::from(3));
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_converted_purchase_is_in_the_currency_of_its_price_and_retired_suppliers_are_skipped(
    db: PgPool,
) {
    let e = env(db).await;
    e.order(FRAME, "2").await;
    // The supplier invoices in euros by default, but quotes the profile in dollars.
    let (status, steel) = post(
        &e.app,
        BUYER,
        "/suppliers",
        json!({ "name": "Steel NV", "code": "STEEL", "country": "be", "currency": "EUR",
                "order_weekdays": [1, 2, 3, 4, 5, 6, 7] }),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{steel}");
    let steel = id(&steel);
    let (status, sp) = post(
        &e.app,
        BUYER,
        &format!("/suppliers/{steel}/products/{PROFILE}"),
        json!({ "unit_price": "3.20", "currency": "USD", "is_preferred": true }),
    )
    .await;
    assert!(status.is_success(), "{status}: {sp}");
    // The preferred supplier of the bolts has been retired.
    let (status, old) = post(
        &e.app,
        BUYER,
        "/suppliers",
        json!({ "name": "Old Bolts", "code": "OLD", "country": "be" }),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{old}");
    let old = id(&old);
    let (status, sp) = post(
        &e.app,
        BUYER,
        &format!("/suppliers/{old}/products/{BOLT}"),
        json!({ "unit_price": "0.10", "moq": "1000", "is_preferred": true }),
    )
    .await;
    assert!(status.is_success(), "{status}: {sp}");
    let (status, s) = put(
        &e.app,
        BUYER,
        &format!("/suppliers/{old}"),
        json!({ "active": false }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{s}");

    e.run(PLANNER, json!({})).await;
    let open = e.proposals(PLANNER, "").await;
    let bolt = of(&open, BOLT);
    assert_eq!(bolt["supplier_id"], Value::Null, "{bolt}");
    // Its minimum order quantity no longer applies either: 2 frames need 48.96 bolts.
    assert_eq!(dec(&bolt["quantity"]), "48.96".parse::<Decimal>().unwrap());

    let profile = id(of(&open, PROFILE));
    let (status, r) = post(
        &e.app,
        BUYER,
        &format!("/mrp/proposals/{profile}/convert"),
        json!({}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{r}");
    let po = r["converted_to"].as_str().unwrap();
    let (_, order) = get(&e.app, BUYER, &format!("/purchase-orders/{po}")).await;
    assert_eq!(order["currency"], "USD", "{order}");
    assert_eq!(
        dec(&order["lines"][0]["unit_price"]),
        "3.20".parse::<Decimal>().unwrap()
    );

    // Without a supplier product the standard cost is used, in the company's currency, not in
    // the supplier's default one.
    let (status, pounds) = post(
        &e.app,
        BUYER,
        "/suppliers",
        json!({ "name": "Bolt Trading Ltd", "code": "BOLTGB", "country": "gb", "currency": "GBP",
                "order_weekdays": [1, 2, 3, 4, 5, 6, 7] }),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{pounds}");
    let (status, r) = post(
        &e.app,
        BUYER,
        &format!("/mrp/proposals/{}/convert", id(bolt)),
        json!({ "supplier_id": id(&pounds) }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{r}");
    let po = r["converted_to"].as_str().unwrap();
    let (_, order) = get(&e.app, BUYER, &format!("/purchase-orders/{po}")).await;
    let company: String =
        sqlx::query_scalar("SELECT currency::text FROM core.companies WHERE id = $1::uuid")
            .bind(COMPANY)
            .fetch_one(&e.db)
            .await
            .unwrap();
    assert_eq!(order["currency"], company.as_str(), "{order}");
    assert_ne!(company, "GBP");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn net_change_follows_a_supplier_that_is_retired_or_brought_back(db: PgPool) {
    let e = env(db).await;
    e.order(FRAME, "2").await;
    let (status, bolts) = post(
        &e.app,
        BUYER,
        "/suppliers",
        json!({ "name": "Bolts NV", "code": "BOLTS", "country": "be",
                "order_weekdays": [1, 2, 3, 4, 5, 6, 7] }),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{bolts}");
    let bolts = id(&bolts);
    let (status, sp) = post(
        &e.app,
        BUYER,
        &format!("/suppliers/{bolts}/products/{BOLT}"),
        json!({ "unit_price": "0.10", "moq": "1000", "is_preferred": true }),
    )
    .await;
    assert!(status.is_success(), "{status}: {sp}");
    let input = json!({ "mode": "net_change" });
    let (status, run) = e.run(PLANNER, input.clone()).await;
    assert_eq!(status, StatusCode::CREATED, "{run}");
    let bolt = |open: &[Value]| {
        let p = of(open, BOLT).clone();
        (p["supplier_id"].clone(), dec(&p["quantity"]))
    };
    let with_supplier = (json!(bolts), Decimal::from(1000));
    let without = (Value::Null, "48.96".parse::<Decimal>().unwrap());
    assert_eq!(bolt(&e.proposals(PLANNER, "").await), with_supplier);

    // Retired: the next net-change run plans without it, and its minimum order no longer applies.
    let (status, s) = put(
        &e.app,
        BUYER,
        &format!("/suppliers/{bolts}"),
        json!({ "active": false }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{s}");
    let (status, run) = e.run(PLANNER, input.clone()).await;
    assert_eq!(status, StatusCode::CREATED, "{run}");
    assert_eq!(bolt(&e.proposals(PLANNER, "").await), without);

    // Brought back: the next net-change run uses it again.
    let (status, s) = put(
        &e.app,
        BUYER,
        &format!("/suppliers/{bolts}"),
        json!({ "active": true }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{s}");
    let (status, run) = e.run(PLANNER, input).await;
    assert_eq!(status, StatusCode::CREATED, "{run}");
    assert_eq!(bolt(&e.proposals(PLANNER, "").await), with_supplier);
}

/// Makes the schedule due and has the worker look at it.
async fn worker_pass(db: &PgPool) -> usize {
    sqlx::query("UPDATE mrp.schedules SET next_run_at = now() - interval '1 minute' WHERE active")
        .execute(db)
        .await
        .unwrap();
    tradocraft_mrp::schedule::run_due(db).await.unwrap()
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_worker_plans_by_the_schedule(db: PgPool) {
    let e = env(db).await;
    e.order(FRAME, "2").await;
    // Nothing is set up: the form starts with every working day at five, switched off.
    let (status, s) = get(&e.app, PLANNER, "/mrp/schedule").await;
    assert_eq!(status, StatusCode::OK, "{s}");
    assert_eq!(s["active"], false);
    assert_eq!(s["times"], json!(["05:00"]));
    assert_eq!(worker_pass(&e.db).await, 0);

    let body = json!({ "active": true, "weekdays": [5, 1, 1], "times": ["12:00", "05:00"], "horizon_days": 90 });
    let (status, s) = put(&e.app, PLANNER, "/mrp/schedule", body.clone()).await;
    assert_eq!(status, StatusCode::OK, "{s}");
    assert_eq!(s["weekdays"], json!([1, 5]));
    assert_eq!(s["times"], json!(["05:00", "12:00"]));
    assert!(s["next_run_at"].is_string(), "{s}");
    // Not before its time.
    assert_eq!(tradocraft_mrp::schedule::run_due(&e.db).await.unwrap(), 0);

    assert_eq!(worker_pass(&e.db).await, 1);
    let open = e.proposals(PLANNER, "").await;
    assert!(open.iter().any(|p| p["product_id"] == FRAME), "{open:?}");
    let (_, runs) = get(&e.app, PLANNER, "/mrp/runs").await;
    assert_eq!(runs[0]["automatic"], true, "{runs}");
    let (_, s) = get(&e.app, PLANNER, "/mrp/schedule").await;
    assert!(
        s["last_run_at"].is_string() && s["last_error"].is_null(),
        "{s}"
    );
    let due: bool = sqlx::query_scalar("SELECT next_run_at <= now() FROM mrp.schedules")
        .fetch_one(&e.db)
        .await
        .unwrap();
    assert!(!due, "the next run is ahead");

    // Later that day nothing changed: the proposals stay as they are.
    assert_eq!(worker_pass(&e.db).await, 1);
    let again = e.proposals(PLANNER, "").await;
    assert_eq!(open, again);
    // A run by hand is not automatic.
    let (status, r) = e.run(PLANNER, json!({})).await;
    assert_eq!(status, StatusCode::CREATED, "{r}");
    assert_eq!(r["automatic"], false);

    // Without the module nobody could do anything with it.
    let module = "UPDATE core.companies SET disabled_modules = $1 WHERE id = $2::uuid";
    for (disabled, planned) in [(vec!["production"], 0), (vec![], 1)] {
        sqlx::query(module)
            .bind(disabled)
            .bind(COMPANY)
            .execute(&e.db)
            .await
            .unwrap();
        assert_eq!(worker_pass(&e.db).await, planned);
    }

    // Switched off.
    let mut off = body;
    off["active"] = json!(false);
    let (_, s) = put(&e.app, PLANNER, "/mrp/schedule", off).await;
    assert!(s["next_run_at"].is_null(), "{s}");
    assert_eq!(worker_pass(&e.db).await, 0);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_failed_automatic_run_is_shown_and_a_cut_off_one_done_again(db: PgPool) {
    let e = env(db).await;
    e.order(FRAME, "2").await;
    let body = json!({ "active": true, "weekdays": [1, 2, 3, 4, 5, 6, 7], "times": ["05:00"], "horizon_days": 90 });
    let (status, s) = put(&e.app, PLANNER, "/mrp/schedule", body).await;
    assert_eq!(status, StatusCode::OK, "{s}");

    // A frame in its own profile: the bills of materials call each other.
    sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
        "UPDATE products.products SET product_type = 'manufactured' WHERE id = '{PROFILE}';
         INSERT INTO engineering.boms (id, product_id, revision, status, created_by)
         VALUES ('00000000-0000-7000-8000-0000000009b1', '{PROFILE}', 1, 'active',
                 (SELECT id FROM core.users LIMIT 1));
         INSERT INTO engineering.bom_lines (id, bom_id, position, component_product_id, quantity)
         VALUES ('00000000-0000-7000-8000-0000000009b2', '00000000-0000-7000-8000-0000000009b1', 1, '{FRAME}', 1);"
    )))
    .execute(&e.db)
    .await
    .unwrap();
    assert_eq!(worker_pass(&e.db).await, 0);
    let (_, s) = get(&e.app, PLANNER, "/mrp/schedule").await;
    assert!(
        s["last_error"]
            .as_str()
            .unwrap()
            .contains("bills of materials"),
        "{s}"
    );
    assert!(e.proposals(PLANNER, "").await.is_empty());
    // Not again until its next time.
    assert_eq!(tradocraft_mrp::schedule::run_due(&e.db).await.unwrap(), 0);

    sqlx::query("UPDATE engineering.boms SET status = 'obsolete' WHERE id = '00000000-0000-7000-8000-0000000009b1'")
        .execute(&e.db)
        .await
        .unwrap();
    // Another worker is at it; when that one was stopped, the run is taken over.
    for (minutes, planned) in [(5, 0), (11, 1)] {
        sqlx::query("UPDATE mrp.schedules SET claim = company_id, claimed_at = now() - make_interval(mins => $1)")
            .bind(minutes)
            .execute(&e.db)
            .await
            .unwrap();
        assert_eq!(worker_pass(&e.db).await, planned, "{minutes}");
    }
    let (_, s) = get(&e.app, PLANNER, "/mrp/schedule").await;
    assert!(s["last_error"].is_null(), "{s}");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_schedule_is_checked_and_set_by_planners_only(db: PgPool) {
    let e = env(db).await;
    let good = json!({ "active": true, "weekdays": [1], "times": ["05:00"], "horizon_days": 90 });
    let (status, _) = put(&e.app, BUYER, "/mrp/schedule", good.clone()).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, _) = get(&e.app, BUYER, "/mrp/schedule").await;
    assert_eq!(status, StatusCode::OK);
    let (status, _) = get(&e.app, TECHNICIAN, "/mrp/schedule").await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    for (field, wrong) in [
        ("weekdays", json!([])),
        ("weekdays", json!([0])),
        ("times", json!([])),
        ("times", json!(["25:00"])),
        ("horizon_days", json!(0)),
    ] {
        let mut body = good.clone();
        body[field] = wrong;
        let (status, r) = put(&e.app, PLANNER, "/mrp/schedule", body).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{field}: {r}");
    }
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_run_plans_from_the_day_it_is_for_the_company(db: PgPool) {
    let e = env(db).await;
    // 14 hours ahead of UTC and 11 behind: at any moment one of them is on another day than UTC.
    for zone in ["Pacific/Kiritimati", "Pacific/Pago_Pago"] {
        set_zone(&e.db, zone).await;
        let (status, run) = e.run(PLANNER, json!({})).await;
        assert_eq!(status, StatusCode::CREATED, "{run}");
        let day: String = sqlx::query_scalar("SELECT (now() AT TIME ZONE $1)::date::text")
            .bind(zone)
            .fetch_one(&e.db)
            .await
            .unwrap();
        assert_eq!(run["planned_on"], day.as_str(), "{zone}");
    }
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_next_run_follows_the_time_zone_of_the_company(db: PgPool) {
    let e = env(db).await;
    let body = json!({ "active": true, "weekdays": [1, 2, 3, 4, 5, 6, 7], "times": ["05:00"], "horizon_days": 90 });
    put(&e.app, PLANNER, "/mrp/schedule", body).await;
    // Not due: only the clock moves.
    set_zone(&e.db, "Asia/Tokyo").await;
    sqlx::query("UPDATE mrp.schedules SET next_run_at = now() + interval '1 hour'")
        .execute(&e.db)
        .await
        .unwrap();
    assert_eq!(tradocraft_mrp::schedule::run_due(&e.db).await.unwrap(), 0);
    let local: String = sqlx::query_scalar(
        "SELECT to_char(next_run_at AT TIME ZONE 'Asia/Tokyo', 'HH24:MI') FROM mrp.schedules",
    )
    .fetch_one(&e.db)
    .await
    .unwrap();
    assert_eq!(local, "05:00");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_run_that_was_taken_over_is_not_kept(db: PgPool) {
    let e = env(db).await;
    let body = json!({ "active": true, "weekdays": [1, 2, 3, 4, 5, 6, 7], "times": ["05:00"], "horizon_days": 90 });
    put(&e.app, PLANNER, "/mrp/schedule", body).await;
    // Somebody plans by hand; the worker waits for that.
    let mut holder = e.db.acquire().await.unwrap();
    let key = format!("mrp:{COMPANY}");
    sqlx::query("SELECT pg_advisory_lock(hashtextextended($1, 0))")
        .bind(&key)
        .execute(&mut *holder)
        .await
        .unwrap();
    let pool = e.db.clone();
    let worker = tokio::spawn(async move { worker_pass(&pool).await });
    wait_for_blocked(&e.db, 1).await;
    let other: Uuid =
        sqlx::query_scalar("UPDATE mrp.schedules SET claim = gen_random_uuid() RETURNING claim")
            .fetch_one(&e.db)
            .await
            .unwrap();
    sqlx::query("SELECT pg_advisory_unlock(hashtextextended($1, 0))")
        .bind(&key)
        .execute(&mut *holder)
        .await
        .unwrap();
    assert_eq!(worker.await.unwrap(), 0);
    let runs: i64 = sqlx::query_scalar("SELECT count(*) FROM mrp.runs")
        .fetch_one(&e.db)
        .await
        .unwrap();
    assert_eq!(runs, 0);
    let claim: Option<Uuid> = sqlx::query_scalar("SELECT claim FROM mrp.schedules")
        .fetch_one(&e.db)
        .await
        .unwrap();
    assert_eq!(claim, Some(other));
}

impl Env {
    /// The date so many days from today.
    async fn day(&self, days: i32) -> String {
        sqlx::query_scalar("SELECT (current_date + $1)::text")
            .bind(days)
            .fetch_one(&self.db)
            .await
            .unwrap()
    }

    /// A forecast of the frame from one day to another, counted from today.
    async fn expect_frames(&self, from: i32, to: i32, quantity: &str) -> (StatusCode, Value) {
        // The app sends a day as a time at midnight.
        let start = format!("{}T00:00:00.000Z", self.day(from).await);
        let period = json!({ "period_start": start, "period_end": self.day(to).await, "quantity": quantity });
        post(
            &self.app,
            PLANNER,
            "/mrp/forecasts",
            json!({ "product_id": FRAME, "periods": [period] }),
        )
        .await
    }
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_forecast_is_planned_less_what_was_sold_in_its_period(db: PgPool) {
    let e = env(db).await;
    // The order is due today: in the first period, not in the second.
    e.order(FRAME, "4").await;
    let (status, first) = e.expect_frames(-3, 3, "10").await;
    assert_eq!(status, StatusCode::CREATED, "{first}");
    assert_eq!(dec(&first[0]["sold"]), Decimal::from(4), "{first}");
    assert_eq!(dec(&first[0]["remaining"]), Decimal::from(6));
    let (status, second) = e.expect_frames(4, 10, "5").await;
    assert_eq!(status, StatusCode::CREATED, "{second}");
    assert_eq!(dec(&second[0]["sold"]), Decimal::ZERO);

    let (status, run) = e.run(PLANNER, json!({})).await;
    assert_eq!(status, StatusCode::CREATED, "{run}");
    let builds = e.proposals(PLANNER, &format!("product_id={FRAME}")).await;
    let total: Decimal = builds.iter().map(|p| dec(&p["quantity"])).sum();
    assert_eq!(total, Decimal::from(15), "{builds:?}");
    let pegs: Vec<&Value> = builds
        .iter()
        .flat_map(|p| p["pegging"].as_array().unwrap())
        .filter(|p| p["kind"] == "forecast")
        .collect();
    assert_eq!(pegs.len(), 2, "{builds:?}");
    let expected = format!(
        "{}/{}",
        first[0]["period_start"].as_str().unwrap(),
        first[0]["period_end"].as_str().unwrap()
    );
    let peg = pegs.iter().find(|p| p["id"] == first[0]["id"]).unwrap();
    assert_eq!(peg["number"], expected.as_str());
    assert_eq!(dec(&peg["quantity"]), Decimal::from(6));
    // The components follow.
    assert!(!e
        .proposals(BUYER, &format!("product_id={BOLT}"))
        .await
        .is_empty());

    // More is sold than expected: only the orders count, and a net change sees it.
    e.order(FRAME, "8").await;
    let (_, run) = e.run(PLANNER, json!({ "mode": "net_change" })).await;
    assert!(run["proposals"].as_i64().unwrap() > 0, "{run}");
    let builds = e.proposals(PLANNER, &format!("product_id={FRAME}")).await;
    let total: Decimal = builds.iter().map(|p| dec(&p["quantity"])).sum();
    assert_eq!(total, Decimal::from(17), "{builds:?}");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn what_shipped_in_the_period_stays_used_up(db: PgPool) {
    let e = env(db).await;
    let number = e.order(FRAME, "4").await;
    e.expect_frames(-3, 3, "10").await;
    sqlx::query("UPDATE sales.orders SET status = 'shipped' WHERE number = $1")
        .bind(&number)
        .execute(&e.db)
        .await
        .unwrap();
    e.run(PLANNER, json!({})).await;
    let builds = e.proposals(PLANNER, &format!("product_id={FRAME}")).await;
    let total: Decimal = builds.iter().map(|p| dec(&p["quantity"])).sum();
    assert_eq!(total, Decimal::from(6), "{builds:?}");
    // An order that is cancelled gives its part back.
    sqlx::query("UPDATE sales.orders SET status = 'cancelled' WHERE number = $1")
        .bind(&number)
        .execute(&e.db)
        .await
        .unwrap();
    let (_, all) = get(&e.app, PLANNER, "/mrp/forecasts").await;
    assert_eq!(dec(&all[0]["remaining"]), Decimal::from(10), "{all}");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_net_change_run_follows_a_forecast_and_ignores_periods_out_of_reach(db: PgPool) {
    let e = env(db).await;
    e.run(PLANNER, json!({})).await;
    let query = format!("product_id={FRAME}");
    let net = json!({ "mode": "net_change" });

    let (_, made) = e.expect_frames(5, 9, "10").await;
    let uri = format!("/mrp/forecasts/{}", id(&made[0]));
    e.run(PLANNER, net.clone()).await;
    assert_eq!(
        dec(&e.proposals(PLANNER, &query).await[0]["quantity"]),
        Decimal::from(10)
    );
    let mut body = json!({ "period_start": made[0]["period_start"], "period_end": made[0]["period_end"], "quantity": "7", "notes": " fair " });
    let (status, changed) = put(&e.app, BUYER, &uri, body.clone()).await;
    assert_eq!(status, StatusCode::OK, "{changed}");
    assert_eq!(changed["notes"], "fair");
    e.run(PLANNER, net.clone()).await;
    assert_eq!(
        dec(&e.proposals(PLANNER, &query).await[0]["quantity"]),
        Decimal::from(7)
    );
    // Beyond the 90 days, then over: neither is planned.
    for (from, to) in [(91, 95), (-9, -1)] {
        body["period_start"] = json!(e.day(from).await);
        body["period_end"] = json!(e.day(to).await);
        let (status, r) = put(&e.app, PLANNER, &uri, body.clone()).await;
        assert_eq!(status, StatusCode::OK, "{r}");
        e.run(PLANNER, net.clone()).await;
        assert!(e.proposals(PLANNER, &query).await.is_empty(), "{from}");
    }
    let (_, now) = get(&e.app, PLANNER, "/mrp/forecasts").await;
    assert_eq!(now.as_array().unwrap().len(), 0);
    let (_, past) = get(&e.app, PLANNER, "/mrp/forecasts?past=true").await;
    assert_eq!(past.as_array().unwrap().len(), 1);

    let (status, _) = api(&e.app, PLANNER, Method::DELETE, &uri, None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _) = api(&e.app, PLANNER, Method::DELETE, &uri, None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _) = put(&e.app, PLANNER, &uri, body).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn forecasts_are_checked_and_paged_and_need_planning_rights(db: PgPool) {
    let e = env(db).await;
    let (status, a) = e.expect_frames(0, 6, "10").await;
    assert_eq!(status, StatusCode::CREATED, "{a}");
    // One day in common.
    let (status, r) = e.expect_frames(6, 12, "10").await;
    assert_eq!(status, StatusCode::CONFLICT, "{r}");
    let (status, b) = e.expect_frames(7, 12, "10").await;
    assert_eq!(status, StatusCode::CREATED, "{b}");
    let onto_a =
        json!({ "period_start": e.day(6).await, "period_end": e.day(12).await, "quantity": "1" });
    let uri = format!("/mrp/forecasts/{}", id(&b[0]));
    let (status, r) = put(&e.app, PLANNER, &uri, onto_a.clone()).await;
    assert_eq!(status, StatusCode::CONFLICT, "{r}");

    for (from, to, quantity) in [
        (20, 19, "1"),
        (20, 400, "1"),
        (20, 21, "0"),
        (20, 21, "-1"),
        (20, 21, "0.00001"),
        (-5, -1, "1"),
    ] {
        let (status, r) = e.expect_frames(from, to, quantity).await;
        assert_eq!(
            status,
            StatusCode::UNPROCESSABLE_ENTITY,
            "{from} {to} {quantity}: {r}"
        );
    }
    // All or none: the second period overlaps the first.
    let twice =
        json!({ "period_start": e.day(30).await, "period_end": e.day(31).await, "quantity": "1" });
    let body = json!({ "product_id": FRAME, "periods": [twice.clone(), twice] });
    let (status, r) = post(&e.app, PLANNER, "/mrp/forecasts", body).await;
    assert_eq!(status, StatusCode::CONFLICT, "{r}");
    for body in [
        json!({ "product_id": FRAME, "periods": [] }),
        json!({ "product_id": Uuid::now_v7(), "periods": [onto_a.clone()] }),
    ] {
        let (status, r) = post(&e.app, PLANNER, "/mrp/forecasts", body).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{r}");
    }

    let (_, page) = get(&e.app, BUYER, "/mrp/forecasts?limit=1").await;
    assert_eq!(page[0]["id"], a[0]["id"], "{page}");
    let next = format!("/mrp/forecasts?limit=1&after={}", id(&page[0]));
    let (_, page) = get(&e.app, BUYER, &next).await;
    assert_eq!(page[0]["id"], b[0]["id"], "{page}");
    let next = format!("/mrp/forecasts?after={}", id(&page[0]));
    let (_, page) = get(&e.app, BUYER, &next).await;
    assert_eq!(page, json!([]));

    let body = json!({ "product_id": FRAME, "periods": [onto_a.clone()] });
    for who in [VIEWER, TECHNICIAN, SALES] {
        let (status, r) = post(&e.app, who, "/mrp/forecasts", body.clone()).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{who}: {r}");
        let (status, _) = put(&e.app, who, &uri, onto_a.clone()).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{who}");
        let (status, _) = api(&e.app, who, Method::DELETE, &uri, None).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{who}");
    }
    let (status, _) = get(&e.app, TECHNICIAN, "/mrp/forecasts").await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    // Another company neither sees nor changes it.
    sqlx::query(
        "WITH c AS (INSERT INTO core.companies (id, name) VALUES (gen_random_uuid(), 'Other') RETURNING id)
         UPDATE mrp.forecasts SET company_id = (SELECT id FROM c) WHERE id = $1::uuid",
    )
    .bind(id(&b[0]))
    .execute(&e.db)
    .await
    .unwrap();
    let (_, all) = get(&e.app, PLANNER, "/mrp/forecasts").await;
    assert_eq!(all.as_array().unwrap().len(), 1, "{all}");
    let (status, _) = put(&e.app, PLANNER, &uri, onto_a).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _) = api(&e.app, PLANNER, Method::DELETE, &uri, None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _) = get(
        &e.app,
        PLANNER,
        &format!("/mrp/forecasts?after={}", id(&b[0])),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
}
