//! Average cost (ADR 0019, ADR 0123 decision 4): receipts average, issues are booked at the
//! average, transfers change nothing, reversals keep the average through a cost adjustment,
//! foreign-currency costs need an exchange rate, and the projection matches the ledger.

mod common;

use axum::http::{Method, StatusCode};
use common::{call, dec, raw, setup, typst_available, Who};
use rust_decimal::Decimal;
use serde_json::{json, Value};
use sqlx::PgPool;
use uuid::Uuid;

const ADMIN: &str = "admin@example.com";
const STORES: &str = "stores@example.com"; // role warehouse
const COMPANY: &str = "00000000-0000-7000-8000-000000000001";
const FRAME: &str = "00000000-0000-7000-8000-000000000307"; // pcs, no tracking

fn uid() -> String {
    Uuid::now_v7().to_string()
}

fn q(s: &str) -> Decimal {
    s.parse().unwrap()
}

async fn add_user(db: &PgPool, email: &str, role: &str) {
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
        .bind(COMPANY)
        .bind(vec![role.to_string()])
        .execute(db)
        .await
        .unwrap();
}

async fn post(app: &axum::Router, user: &str, uri: &str, body: Value) -> (StatusCode, Value) {
    call(
        app,
        user,
        Method::POST,
        &format!("/api/v1{uri}"),
        Some(body),
    )
    .await
}

async fn get(app: &axum::Router, user: &str, uri: &str) -> (StatusCode, Value) {
    call(app, user, Method::GET, &format!("/api/v1{uri}"), None).await
}

struct Env {
    app: axum::Router,
    db: PgPool,
    wh: String,
    main: String,
}

async fn env(db: PgPool) -> Env {
    let app = setup(db.clone()).await;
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
        wh: w["id"].as_str().unwrap().into(),
        main: w["locations"][0]["id"].as_str().unwrap().into(),
    }
}

impl Env {
    async fn receive_at(&self, quantity: &str, cost: &str) -> Value {
        let (status, m) = post(
            &self.app,
            ADMIN,
            "/inventory/receipts",
            json!({ "id": uid(), "product_id": FRAME, "location_id": self.main, "quantity": quantity, "unit_cost": cost }),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{m}");
        m
    }

    async fn issue(&self, quantity: &str) -> Value {
        let (status, m) = post(
            &self.app,
            ADMIN,
            "/inventory/issues",
            json!({ "id": uid(), "product_id": FRAME, "location_id": self.main, "quantity": quantity }),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{m}");
        m
    }

    async fn reverse(&self, m: &Value) -> Value {
        let (status, r) = post(
            &self.app,
            ADMIN,
            &format!("/inventory/moves/{}/reverse", m["id"].as_str().unwrap()),
            json!({ "id": uid() }),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{r}");
        r
    }

    /// (quantity, value, average) of FRAME in the projection.
    async fn cost(&self) -> (Decimal, Decimal, Option<Decimal>) {
        sqlx::query_as(
            "SELECT quantity, value, average_cost FROM inventory.product_costs
             WHERE company_id = $1::uuid AND product_id = $2::uuid",
        )
        .bind(COMPANY)
        .bind(FRAME)
        .fetch_optional(&self.db)
        .await
        .unwrap()
        .unwrap_or((Decimal::ZERO, Decimal::ZERO, None))
    }

    /// (amount, reason) of the cost adjustments of FRAME, in ledger order.
    async fn adjustments(&self) -> Vec<(Decimal, String)> {
        sqlx::query_as(
            "SELECT amount, reason FROM inventory.cost_adjustments
             WHERE company_id = $1::uuid AND product_id = $2::uuid ORDER BY seq",
        )
        .bind(COMPANY)
        .bind(FRAME)
        .fetch_all(&self.db)
        .await
        .unwrap()
    }

    async fn integrity_ok(&self) {
        let (status, i) = get(&self.app, ADMIN, "/inventory/integrity").await;
        assert_eq!(status, StatusCode::OK, "{i}");
        assert_eq!(i["ok"], true, "the projection differs from the ledger: {i}");
    }
}

/// The stock FRAME starts with in the seed, so that the examples start from nothing.
async fn clear_frame(e: &Env) {
    let (q0, _, _) = e.cost().await;
    if q0 > Decimal::ZERO {
        e.issue(&q0.to_string()).await;
    }
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn receipts_average_issues_are_booked_at_it_and_transfers_change_nothing(db: PgPool) {
    let e = env(db).await;
    clear_frame(&e).await;
    e.receive_at("10", "100").await;
    e.receive_at("10", "0").await;
    assert_eq!(e.cost().await, (q("20"), q("1000"), Some(q("50"))));
    let issued = e.issue("5").await;
    assert_eq!(
        (dec(&issued["unit_cost"]), dec(&issued["value"])),
        (q("50"), q("250"))
    );
    assert_eq!(e.cost().await, (q("15"), q("750"), Some(q("50"))));

    let (status, other) = post(
        &e.app,
        ADMIN,
        "/inventory/locations",
        json!({ "warehouse_id": e.wh, "code": "B-01" }),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{other}");
    let (status, t) = post(&e.app, ADMIN, "/inventory/transfers", json!({ "id": uid(), "product_id": FRAME, "from_location_id": e.main, "to_location_id": other["id"], "quantity": "3" })).await;
    assert_eq!(status, StatusCode::CREATED, "{t}");
    assert_eq!(dec(&t["unit_cost"]), q("50"));
    assert_eq!(e.cost().await, (q("15"), q("750"), Some(q("50"))));

    // Stock found by an adjustment enters at the average.
    let (status, found) = post(&e.app, ADMIN, "/inventory/adjustments", json!({ "id": uid(), "product_id": FRAME, "location_id": e.main, "delta": "1", "note": "found" })).await;
    assert_eq!(status, StatusCode::CREATED, "{found}");
    assert_eq!(dec(&found["unit_cost"]), q("50"));
    assert_eq!(e.cost().await, (q("16"), q("800"), Some(q("50"))));
    e.integrity_ok().await;
}

/// ADR 0123 decision 4, first example.
#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_reversal_with_nothing_left_takes_the_value_out(db: PgPool) {
    let e = env(db).await;
    clear_frame(&e).await;
    let before = e.adjustments().await.len();
    e.receive_at("1", "100").await;
    let zero = e.receive_at("1", "0").await;
    e.issue("1").await;
    let r = e.reverse(&zero).await;
    assert_eq!((dec(&r["unit_cost"]), dec(&r["value"])), (q("0"), q("0")));
    assert_eq!(e.cost().await, (q("0"), q("0"), Some(q("50"))));
    let adj = e.adjustments().await;
    assert_eq!(adj[before..], [(q("-50"), "reversal".to_string())]);
    e.integrity_ok().await;
}

/// ADR 0123 decision 4, second example.
#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_reversal_never_leaves_a_negative_value(db: PgPool) {
    let e = env(db).await;
    clear_frame(&e).await;
    let before = e.adjustments().await.len();
    let hundred = e.receive_at("10", "100").await;
    e.receive_at("10", "0").await;
    e.issue("5").await;
    let r = e.reverse(&hundred).await;
    assert_eq!(dec(&r["unit_cost"]), q("100"));
    assert_eq!(e.cost().await, (q("5"), q("250"), Some(q("50"))));
    let adj = e.adjustments().await;
    assert_eq!(adj[before..], [(q("500"), "reversal".to_string())]);
    // The valuation reads the same from the ledger.
    let (status, v) = get(&e.app, ADMIN, "/inventory/valuation").await;
    assert_eq!(status, StatusCode::OK, "{v}");
    let line = v["lines"]
        .as_array()
        .unwrap()
        .iter()
        .find(|l| l["product_id"] == FRAME)
        .unwrap();
    assert_eq!(
        (
            dec(&line["quantity"]),
            dec(&line["value"]),
            dec(&line["average_cost"])
        ),
        (q("5"), q("250"), q("50"))
    );
    assert_eq!(v["currency"], "EUR");
    e.integrity_ok().await;
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn rounding_left_when_the_stock_runs_out_is_cleared(db: PgPool) {
    let e = env(db).await;
    clear_frame(&e).await;
    let before = e.adjustments().await.len();
    e.receive_at("1", "1").await;
    e.receive_at("2", "0").await;
    let out = e.issue("3").await;
    assert_eq!(dec(&out["unit_cost"]), q("0.3333"));
    assert_eq!(e.cost().await.1, q("0"));
    let adj = e.adjustments().await;
    assert_eq!(adj[before..], [(q("-0.0001"), "rounding".to_string())]);
    e.integrity_ok().await;
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_cost_in_another_currency_needs_the_rate_of_its_date(db: PgPool) {
    let e = env(db).await;
    clear_frame(&e).await;
    let body = || json!({ "id": uid(), "product_id": FRAME, "location_id": e.main, "quantity": "2", "unit_cost": "10", "currency": "USD" });
    let (status, err) = post(&e.app, ADMIN, "/inventory/receipts", body()).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{err}");
    assert!(err.to_string().contains("USD"), "{err}");

    // Rates: the company currency needs none, the warehouse cannot enter them.
    let (status, _) = post(
        &e.app,
        ADMIN,
        "/exchange-rates",
        json!({ "currency": "EUR", "rate_date": "2026-01-01", "rate": "1" }),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let (status, _) = post(
        &e.app,
        STORES,
        "/exchange-rates",
        json!({ "currency": "USD", "rate_date": "2026-01-01", "rate": "0.9" }),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, r) = post(
        &e.app,
        ADMIN,
        "/exchange-rates",
        json!({ "currency": "usd", "rate_date": "2026-01-01", "rate": "0.8" }),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{r}");
    // A second rate on the same date replaces it.
    let (status, r) = post(
        &e.app,
        ADMIN,
        "/exchange-rates",
        json!({ "currency": "USD", "rate_date": "2026-01-01", "rate": "0.9" }),
    )
    .await;
    assert_eq!(
        (status, r["currency"].as_str()),
        (StatusCode::OK, Some("USD"))
    );
    // A rate dated in the future does not apply today.
    post(
        &e.app,
        ADMIN,
        "/exchange-rates",
        json!({ "currency": "USD", "rate_date": "2999-01-01", "rate": "5" }),
    )
    .await;

    let (status, m) = post(&e.app, ADMIN, "/inventory/receipts", body()).await;
    assert_eq!(status, StatusCode::CREATED, "{m}");
    assert_eq!(
        (
            dec(&m["unit_cost"]),
            m["currency"].as_str(),
            dec(&m["exchange_rate"]),
            dec(&m["value"])
        ),
        (q("10"), Some("USD"), q("0.9"), q("18"))
    );
    assert_eq!(e.cost().await, (q("2"), q("18"), Some(q("9"))));
    let (status, list) = get(&e.app, ADMIN, "/exchange-rates?currency=usd").await;
    assert_eq!(status, StatusCode::OK, "{list}");
    assert_eq!(list["company_currency"], "EUR");
    assert_eq!(list["items"].as_array().unwrap().len(), 2);
    let (status, _) = get(&e.app, STORES, "/exchange-rates").await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    e.integrity_ok().await;
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn an_issue_is_booked_at_the_average_rounded_to_four_decimals(db: PgPool) {
    let e = env(db).await;
    e.receive_at("2", "5").await;
    e.receive_at("1", "1").await;
    let average = e.cost().await.2.unwrap();
    assert_eq!(average, q("3.666667"));
    let out = e.issue("1").await;
    assert_eq!(dec(&out["unit_cost"]), q("3.6667"));
    // The issue leaves the average as it was.
    assert_eq!(e.cost().await.2, Some(average));
    e.integrity_ok().await;
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_cost_projection_is_rebuilt_from_the_ledger(db: PgPool) {
    let e = env(db).await;
    e.receive_at("4", "12.5").await;
    e.issue("1").await;
    let good = e.cost().await;
    sqlx::query(
        "UPDATE inventory.product_costs SET quantity = 99, value = 1 WHERE company_id = $1::uuid AND product_id = $2::uuid",
    )
    .bind(COMPANY)
    .bind(FRAME)
    .execute(&e.db)
    .await
    .unwrap();
    let (_, i) = get(&e.app, ADMIN, "/inventory/integrity").await;
    assert_eq!(i["ok"], false, "{i}");
    assert_eq!(i["cost_differences"][0]["product_id"], FRAME, "{i}");
    let (status, r) = post(&e.app, ADMIN, "/inventory/balances/rebuild", json!({})).await;
    assert_eq!(status, StatusCode::OK, "{r}");
    assert!(r["cost_rows"].as_i64().unwrap() >= 1, "{r}");
    assert_eq!(e.cost().await, good);
    e.integrity_ok().await;
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_valuation_at_a_date_before_the_moves_is_empty_and_needs_the_cost_permission(
    db: PgPool,
) {
    let e = env(db).await;
    e.receive_at("3", "2").await;
    let (status, v) = get(&e.app, ADMIN, "/inventory/valuation?date=2000-01-01").await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["lines"].as_array().unwrap().len(), 0, "{v}");
    assert_eq!(dec(&v["total_value"]), q("0"));
    let (status, v) = get(&e.app, ADMIN, "/inventory/valuation?date=2999-01-01").await;
    assert_eq!(status, StatusCode::OK);
    assert!(dec(&v["total_value"]) >= q("6"), "{v}");
    // The app sends a day as a moment.
    let (status, v) = get(
        &e.app,
        ADMIN,
        "/inventory/valuation?date=2000-01-01T00:00:00.000",
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["date"], "2000-01-01");
    let (status, _) = get(&e.app, STORES, "/inventory/valuation").await;
    assert_eq!(status, StatusCode::FORBIDDEN);
}

/// The file tells what the page tells: every product, the total, and which products have no cost.
#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_valuation_as_a_file(db: PgPool) {
    let e = env(db).await;
    clear_frame(&e).await;
    e.receive_at("8", "0.0125").await;
    let file = async |query: &str| {
        let uri = format!("/api/v1/inventory/valuation/file?{query}");
        let (status, headers, bytes) =
            raw(&e.app, Who::Staff(ADMIN), Method::GET, &uri, None).await;
        assert_eq!(
            status,
            StatusCode::OK,
            "{query}: {}",
            String::from_utf8_lossy(&bytes)
        );
        let name = headers["content-disposition"].to_str().unwrap().to_string();
        (name, bytes)
    };
    let csv = async |query: &str| {
        let (name, bytes) = file(&format!("format=csv&{query}")).await;
        (name, String::from_utf8(bytes).unwrap())
    };
    let (_, v) = get(&e.app, ADMIN, "/inventory/valuation").await;
    let lines = v["lines"].as_array().unwrap();
    let (name, text) = csv("language=en").await;
    let today = tradocraft_core::today();
    assert_eq!(
        name,
        format!("attachment; filename=\"stock-value-{today}.csv\"")
    );
    let rows: Vec<Vec<&str>> = text
        .trim_start_matches('\u{feff}')
        .lines()
        .map(|r| r.split(',').collect())
        .collect();
    assert_eq!(
        rows[0],
        ["Code", "Name", "Unit", "Quantity", "Average cost", "Value"],
        "{text}"
    );
    let code = lines.iter().find(|l| l["product_id"] == FRAME).unwrap()["product_code"]
        .as_str()
        .unwrap();
    let frame = rows.iter().find(|r| r[0] == code).unwrap();
    assert_eq!(
        (q(frame[3]), q(frame[4]), q(frame[5])),
        (q("8"), q("0.0125"), q("0.1"))
    );
    let total = rows.iter().find(|r| r[1] == "Total").unwrap();
    assert_eq!(q(total[5]), dec(&v["total_value"]));
    assert_eq!(
        rows.iter().position(|r| r[1] == "Total"),
        Some(lines.len() + 1)
    );

    // Goods that came in without a cost make the total too low, and the file says so.
    let without = |text: &str| {
        text.lines()
            .find_map(|r| r.split("may be too low: ").nth(1))
            .map_or(0, |n| n.trim_matches('"').parse::<usize>().unwrap())
    };
    let before = without(&text);
    clear_frame(&e).await;
    e.receive_at("2", "0").await;
    let (_, text) = csv("language=en").await;
    assert_eq!(without(&text), before + 1, "{text}");
    let frame = text.lines().find(|r| r.starts_with(code)).unwrap();
    assert_eq!(frame.split(',').nth(4), Some(""), "{frame}");

    // A day before the first goods, in the language asked for.
    let (name, text) = csv("language=nl&date=2000-01-01").await;
    assert!(name.contains("stock-value-2000-01-01.csv"), "{name}");
    assert_eq!(text.trim_end().lines().count(), 2, "{text}");
    assert!(
        text.contains("Gemiddelde kostprijs") && text.contains("Totaal"),
        "{text}"
    );

    let (name, bytes) = file("format=xlsx").await;
    assert!(
        name.ends_with(".xlsx\"") && bytes.starts_with(b"PK"),
        "{name}"
    );
    if typst_available() {
        let (name, bytes) = file("format=pdf&language=de").await;
        assert!(
            name.ends_with(".pdf\"") && bytes.starts_with(b"%PDF"),
            "{name}"
        );
        if let Some(path) = std::env::var_os("KEEP_VALUATION_PDF") {
            std::fs::write(path, bytes).unwrap();
        }
    }
    // Today by its date is what there is now.
    let (_, now) = csv("language=en").await;
    let (_, dated) = csv(&format!("language=en&date={today}")).await;
    assert_eq!(dated, now);
    let (status, _) = get(&e.app, STORES, "/inventory/valuation/file?format=csv").await;
    assert_eq!(status, StatusCode::FORBIDDEN);
}

/// What came in and was reversed, with the average around it; what left the stock is not shown.
#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_cost_of_a_product_says_what_changed_it(db: PgPool) {
    let e = env(db).await;
    clear_frame(&e).await;
    let uri = format!("/inventory/products/{FRAME}/cost");
    let (status, start) = get(&e.app, ADMIN, &uri).await;
    assert_eq!(status, StatusCode::OK, "{start}");
    assert_eq!(start["average_cost"], Value::Null);
    let before = start["total"].as_i64().unwrap();

    let hundred = e.receive_at("10", "100").await;
    e.receive_at("10", "0").await;
    e.issue("5").await;
    e.reverse(&hundred).await;
    let (_, c) = get(&e.app, ADMIN, &uri).await;
    assert_eq!(
        (
            dec(&c["quantity"]),
            dec(&c["value"]),
            dec(&c["average_cost"])
        ),
        (q("5"), q("250"), q("50"))
    );
    assert_eq!(c["currency"], "EUR");
    assert_eq!(c["total"].as_i64().unwrap(), before + 3, "{c}");
    let row = |i: usize| {
        let r = &c["items"][i];
        let average = |k: &str| (!r[k].is_null()).then(|| dec(&r[k]));
        (
            r["reason"].as_str().unwrap().to_string(),
            dec(&r["quantity"]),
            dec(&r["amount"]),
            average("average_before"),
            average("average_after"),
        )
    };
    // The reversal and the adjustment that keeps the average are one entry.
    assert_eq!(
        row(0),
        (
            "reversal".into(),
            q("-10"),
            q("-500"),
            Some(q("50")),
            Some(q("50"))
        )
    );
    assert_eq!(
        row(1),
        (
            "manual_receipt".into(),
            q("10"),
            q("0"),
            Some(q("100")),
            Some(q("50"))
        )
    );
    assert_eq!(
        row(2),
        (
            "manual_receipt".into(),
            q("10"),
            q("1000"),
            None,
            Some(q("100"))
        )
    );

    // Page by page the same list.
    let (_, second) = get(&e.app, ADMIN, &format!("{uri}?limit=1&offset=1")).await;
    assert_eq!(second["items"], json!([c["items"][1]]));
    assert_eq!(second["total"], c["total"]);

    let (status, _) = get(&e.app, STORES, &uri).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, _) = get(
        &e.app,
        ADMIN,
        &format!("/inventory/products/{}/cost", uid()),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // Halves are rounded the same way in the average, the list of changes and the valuation.
    clear_frame(&e).await;
    e.receive_at("1", "12.5").await;
    e.receive_at("1", "12.5001").await;
    let (_, c) = get(&e.app, ADMIN, &uri).await;
    assert_eq!(dec(&c["value"]), q("25.0001"), "{c}");
    assert_eq!(dec(&c["average_cost"]), q("12.5001"), "{c}");
    assert_eq!(c["average_cost"], c["items"][0]["average_after"]);
}

/// A value the ledger cannot hold is refused with a 422 instead of failing in the database.
#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_value_too_large_to_store_is_refused(db: PgPool) {
    let e = env(db).await;
    let (status, err) = post(
        &e.app,
        ADMIN,
        "/inventory/receipts",
        json!({ "id": uid(), "product_id": FRAME, "location_id": e.main,
                "quantity": "100000000000", "unit_cost": "1000000000" }),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{err}");
    assert!(
        err["message"].as_str().unwrap().contains("too large"),
        "{err}"
    );
}
