//! Transfers between warehouses in two steps (ADR 0155): draft, send, receive, return and write
//! off, and what goods in transit mean for stock, cost, planning and the ledger.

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
const STORES: &str = "stores@example.com"; // role warehouse
const COMPANY: &str = "00000000-0000-7000-8000-000000000001";
const ALPHA: &str = "00000000-0000-7000-8000-000000000401";
const PUMP: &str = "00000000-0000-7000-8000-000000000303"; // serial
const SERVICE: &str = "00000000-0000-7000-8000-000000000305";
const FRAME: &str = "00000000-0000-7000-8000-000000000307"; // pcs, no tracking
const BOLT: &str = "00000000-0000-7000-8000-000000000309"; // pcs, made lot-tracked in tests

const TRANSFERS: &str = "/inventory/warehouse-transfers";

fn uid() -> String {
    Uuid::now_v7().to_string()
}

fn id(v: &Value) -> String {
    v["id"].as_str().unwrap().into()
}

fn q(s: &str) -> Decimal {
    s.parse().unwrap()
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

async fn get(app: &axum::Router, user: &str, uri: &str) -> (StatusCode, Value) {
    api(app, user, Method::GET, uri, None).await
}

struct Env {
    app: axum::Router,
    db: PgPool,
    /// The warehouse the goods leave, and its location.
    a: String,
    a_main: String,
    /// The warehouse they go to, and its location.
    b: String,
    b_main: String,
}

async fn env(db: PgPool) -> Env {
    let app = setup(db.clone()).await;
    let user = Uuid::now_v7();
    sqlx::query("INSERT INTO core.users (id, email, display_name) VALUES ($1, $2, 'Stores')")
        .bind(user)
        .bind(STORES)
        .execute(&db)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO core.user_companies (user_id, company_id, roles, is_default)
         VALUES ($1, $2::uuid, '{warehouse}', true)",
    )
    .bind(user)
    .bind(COMPANY)
    .execute(&db)
    .await
    .unwrap();
    let mut made = Vec::new();
    for code in ["WA", "WB"] {
        let (status, w) = post(
            &app,
            ADMIN,
            "/inventory/warehouses",
            json!({ "code": code, "name": code }),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{w}");
        made.push((id(&w), id(&w["locations"][0])));
    }
    let (b, b_main) = made.pop().unwrap();
    let (a, a_main) = made.pop().unwrap();
    Env {
        app,
        db,
        a,
        a_main,
        b,
        b_main,
    }
}

impl Env {
    async fn stock_in(&self, extra: Value) -> Value {
        let mut body = json!({ "id": uid(), "location_id": self.a_main });
        body.as_object_mut()
            .unwrap()
            .extend(extra.as_object().unwrap().clone());
        let (status, m) = post(&self.app, ADMIN, "/inventory/receipts", body).await;
        assert_eq!(status, StatusCode::CREATED, "{m}");
        m
    }

    fn body(&self, lines: Value) -> Value {
        json!({ "id": uid(), "from_warehouse_id": self.a, "to_warehouse_id": self.b, "lines": lines })
    }

    fn frames(&self, quantity: &str) -> Value {
        json!([{ "product_id": FRAME, "from_location_id": self.a_main, "quantity": quantity }])
    }

    async fn draft(&self, lines: Value) -> Value {
        let (status, d) = post(&self.app, STORES, TRANSFERS, self.body(lines)).await;
        assert_eq!(status, StatusCode::CREATED, "{d}");
        d
    }

    async fn step(
        &self,
        user: &str,
        transfer: &str,
        step: &str,
        mut body: Value,
    ) -> (StatusCode, Value) {
        // Sending names the version: unless a test does, the one the transfer has now.
        if step == "send" && body.get("version").is_none() {
            let (_, d) = get(&self.app, user, &format!("{TRANSFERS}/{transfer}")).await;
            body["version"] = json!(d["transfer"]["version"].as_i64().unwrap_or(0));
        }
        post(
            &self.app,
            user,
            &format!("{TRANSFERS}/{transfer}/{step}"),
            body,
        )
        .await
    }

    /// A transfer of these lines that is on its way.
    async fn sent(&self, lines: Value) -> Value {
        let d = self.draft(lines).await;
        let (status, d) = self
            .step(STORES, &id(&d["transfer"]), "send", json!({}))
            .await;
        assert_eq!(status, StatusCode::OK, "{d}");
        assert_eq!(d["transfer"]["status"], "in_transit");
        d
    }

    /// The stock of a product as the stock list has it, in one warehouse or in all.
    async fn stock(&self, product: &str, warehouse: Option<&str>) -> Value {
        let filter = warehouse.map_or(String::new(), |w| format!("&warehouse_id={w}"));
        let (status, p) = get(
            &self.app,
            ADMIN,
            &format!("/inventory/stock/products?product_id={product}{filter}"),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{p}");
        p["items"][0].clone()
    }

    /// (on hand, in transit) in the warehouses.
    async fn totals(&self, product: &str) -> (Decimal, Decimal) {
        let s = self.stock(product, None).await;
        (dec(&s["on_hand"]), dec(&s["in_transit"]))
    }

    /// Quantity and value of a product in the stock valuation.
    async fn valued(&self, product: &str) -> (Decimal, Decimal) {
        sqlx::query_as(
            "SELECT quantity, value FROM inventory.product_costs
              WHERE company_id = $1::uuid AND product_id = $2::uuid",
        )
        .bind(COMPANY)
        .bind(product)
        .fetch_one(&self.db)
        .await
        .unwrap()
    }

    /// The projections equal the ledger, and what the transfers have open is what is in transit.
    async fn integrity_ok(&self) {
        let (status, i) = get(&self.app, ADMIN, "/inventory/integrity").await;
        assert_eq!(status, StatusCode::OK, "{i}");
        assert_eq!(i["ok"], true, "{i}");
        let wrong: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM (
                SELECT l.product_id, l.lot_id,
                       sum(l.quantity - l.received_quantity - l.returned_quantity - l.lost_quantity) AS q
                  FROM inventory.transfer_lines l
                  JOIN inventory.transfers t ON t.id = l.transfer_id AND t.sent_at IS NOT NULL
                 GROUP BY 1, 2) o
             FULL JOIN (
                SELECT b.product_id, b.lot_id, b.quantity AS q FROM inventory.stock_balances b
                  JOIN inventory.locations x ON x.id = b.location_id AND x.kind = 'transit') b
               ON b.product_id = o.product_id AND b.lot_id IS NOT DISTINCT FROM o.lot_id
             WHERE COALESCE(o.q, 0) <> COALESCE(b.q, 0)",
        )
        .fetch_one(&self.db)
        .await
        .unwrap();
        assert_eq!(wrong, 0, "the transfers and the stock in transit differ");
    }
}

fn arrival(line: &Value, quantity: &str, location: &str) -> Value {
    json!({ "entries": [{ "id": uid(), "line_id": line["id"], "quantity": quantity, "location_id": location }] })
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn goods_leave_one_warehouse_and_arrive_in_the_other(db: PgPool) {
    let e = env(db).await;
    e.stock_in(json!({ "product_id": FRAME, "quantity": "10", "unit_cost": "12.50" }))
        .await;

    // A draft moves nothing, and a retry makes no second one.
    let body = e.body(e.frames("6"));
    let (status, d) = post(&e.app, STORES, TRANSFERS, body.clone()).await;
    assert_eq!(status, StatusCode::CREATED, "{d}");
    let transfer = id(&d["transfer"]);
    assert_eq!(d["transfer"]["status"], "draft");
    assert!(d["transfer"]["number"].as_str().unwrap().starts_with("TR-"));
    assert_eq!(dec(&d["lines"][0]["open_quantity"]), q("0"));
    let (status, again) = post(&e.app, STORES, TRANSFERS, body.clone()).await;
    assert_eq!(status, StatusCode::OK, "{again}");
    assert_eq!(again["transfer"]["number"], d["transfer"]["number"]);
    let mut other = body;
    other["lines"][0]["quantity"] = json!("5");
    let (status, r) = post(&e.app, STORES, TRANSFERS, other.clone()).await;
    assert_eq!(status, StatusCode::CONFLICT, "{r}");
    assert_eq!(e.totals(FRAME).await, (q("10"), q("0")));

    // Nothing arrives before it is sent; then it leaves the stock, but keeps its value.
    let (status, r) = e
        .step(
            STORES,
            &transfer,
            "receive",
            arrival(&d["lines"][0], "1", &e.b_main),
        )
        .await;
    assert_eq!(status, StatusCode::CONFLICT, "{r}");
    let (status, d) = e.step(STORES, &transfer, "send", json!({})).await;
    assert_eq!(status, StatusCode::OK, "{d}");
    assert_eq!(d["transfer"]["status"], "in_transit");
    assert_eq!(d["transfer"]["sent_by_name"], "Stores");
    assert_eq!(dec(&d["lines"][0]["open_quantity"]), q("6"));
    let (status, _) = e.step(STORES, &transfer, "send", json!({})).await;
    assert_eq!(status, StatusCode::OK, "sending twice sends once");
    assert_eq!(e.totals(FRAME).await, (q("4"), q("6")));
    assert_eq!(e.valued(FRAME).await, (q("10"), q("125")));
    let there = e.stock(FRAME, Some(&e.b)).await;
    assert_eq!(dec(&there["in_transit"]), q("6"), "{there}");
    let here = e.stock(FRAME, Some(&e.a)).await;
    assert_eq!(dec(&here["in_transit"]), q("0"), "{here}");
    e.integrity_ok().await;

    // The list of what is on its way.
    let (_, list) = get(
        &e.app,
        SALES,
        &format!("{TRANSFERS}?status=in_transit&warehouse_id={}", e.b),
    )
    .await;
    assert_eq!(list["total"], 1, "{list}");
    assert_eq!(list["items"][0]["open_line_count"], 1);
    let (_, list) = get(&e.app, SALES, &format!("{TRANSFERS}?status=done")).await;
    assert_eq!(list["total"], 0, "{list}");

    // It arrives in parts. A part that is booked twice counts once, more than was sent is refused.
    let line = &d["lines"][0];
    let part = arrival(line, "4", &e.b_main);
    for _ in 0..2 {
        let (status, d) = e.step(STORES, &transfer, "receive", part.clone()).await;
        assert_eq!(status, StatusCode::OK, "{d}");
        assert_eq!(dec(&d["lines"][0]["received_quantity"]), q("4"));
        assert_eq!(d["transfer"]["status"], "in_transit");
    }
    let mut changed = part.clone();
    changed["entries"][0]["quantity"] = json!("1");
    let (status, r) = e.step(STORES, &transfer, "receive", changed).await;
    assert_eq!(status, StatusCode::CONFLICT, "{r}");
    let (status, r) = e
        .step(STORES, &transfer, "receive", arrival(line, "3", &e.b_main))
        .await;
    assert_eq!(status, StatusCode::CONFLICT, "{r}");
    assert!(r["message"].as_str().unwrap().contains("only 2"), "{r}");
    // Not in the warehouse it came from.
    let (status, r) = e
        .step(STORES, &transfer, "receive", arrival(line, "2", &e.a_main))
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{r}");
    assert_eq!(e.totals(FRAME).await, (q("8"), q("2")));

    let (status, d) = e
        .step(STORES, &transfer, "receive", arrival(line, "2", &e.b_main))
        .await;
    assert_eq!(status, StatusCode::OK, "{d}");
    assert_eq!(d["transfer"]["status"], "done");
    assert_eq!(e.totals(FRAME).await, (q("10"), q("0")));
    assert_eq!(e.valued(FRAME).await, (q("10"), q("125")));
    let there = e.stock(FRAME, Some(&e.b)).await;
    assert_eq!(dec(&there["on_hand"]), q("6"), "{there}");
    // The first part again, now that all is done, and something new.
    let (status, _) = e.step(STORES, &transfer, "receive", part).await;
    assert_eq!(status, StatusCode::OK);
    let (status, r) = e
        .step(STORES, &transfer, "receive", arrival(line, "1", &e.b_main))
        .await;
    assert_eq!(status, StatusCode::CONFLICT, "{r}");
    e.integrity_ok().await;

    // The rebuild finds the same, and its moves are only changed on the transfer.
    let (status, _) = post(&e.app, ADMIN, "/inventory/balances/rebuild", json!({})).await;
    assert_eq!(status, StatusCode::OK);
    e.integrity_ok().await;
    let moves: Vec<Uuid> = sqlx::query_scalar("SELECT move_id FROM inventory.transfer_moves")
        .fetch_all(&e.db)
        .await
        .unwrap();
    assert_eq!(moves.len(), 3);
    for m in moves {
        let (status, r) = post(
            &e.app,
            ADMIN,
            &format!("/inventory/moves/{m}/reverse"),
            json!({ "id": uid(), "force": true }),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT, "{r}");
    }
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn goods_that_do_not_arrive_go_back_or_are_written_off(db: PgPool) {
    let e = env(db).await;
    e.stock_in(json!({ "product_id": FRAME, "quantity": "10", "unit_cost": "10" }))
        .await;
    let (status, r) = post(&e.app, ADMIN, "/accounting/setup", json!({})).await;
    assert_eq!(status, StatusCode::OK, "{r}");
    let (status, r) = api(
        &e.app,
        ADMIN,
        Method::PUT,
        "/accounting/settings",
        Some(json!({ "mode": "export", "automatic_posting": true })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{r}");
    let d = e.sent(e.frames("6")).await;
    let (transfer, line) = (id(&d["transfer"]), &d["lines"][0]);

    let (status, r) = e
        .step(STORES, &transfer, "return", arrival(line, "2", &e.b_main))
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{r}");
    let (status, d) = e
        .step(STORES, &transfer, "return", arrival(line, "2", &e.a_main))
        .await;
    assert_eq!(status, StatusCode::OK, "{d}");
    assert_eq!(dec(&d["lines"][0]["returned_quantity"]), q("2"));
    assert_eq!(e.totals(FRAME).await, (q("6"), q("4")));
    let entries = "SELECT count(*) FROM accounting.journal_entries WHERE company_id = $1::uuid
                      AND source_type = 'stock_move'";
    let before: i64 = sqlx::query_scalar(entries)
        .bind(COMPANY)
        .fetch_one(&e.db)
        .await
        .unwrap();
    assert_eq!(before, 0, "sending and returning post nothing");

    // Writing off is for who may correct stock, with a reason.
    let lost = uid();
    let loss = json!({ "entries": [{ "id": lost, "line_id": line["id"], "quantity": "4" }], "note": "fell off the truck" });
    let (status, _) = e.step(STORES, &transfer, "write-off", loss.clone()).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let mut silent = loss.clone();
    silent["note"] = json!(" ");
    let (status, _) = e.step(ADMIN, &transfer, "write-off", silent).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    for _ in 0..2 {
        let (status, d) = e.step(ADMIN, &transfer, "write-off", loss.clone()).await;
        assert_eq!(status, StatusCode::OK, "{d}");
        assert_eq!(dec(&d["lines"][0]["lost_quantity"]), q("4"));
        assert_eq!(d["transfer"]["status"], "done");
    }
    // The same loss for another reason is not a retry.
    let mut other = loss.clone();
    other["note"] = json!("found damaged");
    let (status, _) = e.step(ADMIN, &transfer, "write-off", other).await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(e.totals(FRAME).await, (q("6"), q("0")));
    assert_eq!(e.valued(FRAME).await, (q("6"), q("60")));
    e.integrity_ok().await;

    // The loss is a cost: the stock account down, the stock corrections up.
    let posted: Vec<(String, Decimal)> = sqlx::query_as(
        "SELECT a.code, l.debit - l.credit FROM accounting.journal_entries j
           JOIN accounting.journal_lines l ON l.entry_id = j.id
           JOIN accounting.accounts a ON a.id = l.account_id
          WHERE j.company_id = $1::uuid AND j.source_type = 'stock_move' AND j.source_id = $2::uuid
          ORDER BY l.debit DESC",
    )
    .bind(COMPANY)
    .bind(&lost)
    .fetch_all(&e.db)
    .await
    .unwrap();
    assert_eq!(posted.len(), 2, "{posted:?}");
    assert_eq!(posted[0], ("5200".into(), q("40")));
    assert_eq!(posted[1].1, q("-40"));
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_loss_from_before_automatic_posting_is_caught_up(db: PgPool) {
    let e = env(db).await;
    e.stock_in(json!({ "product_id": FRAME, "quantity": "5", "unit_cost": "10" }))
        .await;
    let d = e.sent(e.frames("3")).await;
    let lost = uid();
    let loss = json!({ "entries": [{ "id": lost, "line_id": d["lines"][0]["id"], "quantity": "3" }], "note": "stolen" });
    let (status, r) = e.step(ADMIN, &id(&d["transfer"]), "write-off", loss).await;
    assert_eq!(status, StatusCode::OK, "{r}");
    let (status, r) = post(&e.app, ADMIN, "/accounting/setup", json!({})).await;
    assert_eq!(status, StatusCode::OK, "{r}");
    let (status, r) = api(
        &e.app,
        ADMIN,
        Method::PUT,
        "/accounting/settings",
        Some(json!({ "mode": "export", "automatic_posting": true })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{r}");
    let (status, r) = post(&e.app, ADMIN, "/accounting/backfill", json!({})).await;
    assert_eq!(status, StatusCode::OK, "{r}");
    let booked: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM accounting.journal_entries
                         WHERE company_id = $1::uuid AND source_type = 'stock_move' AND source_id = $2::uuid)",
    )
    .bind(COMPANY)
    .bind(&lost)
    .fetch_one(&e.db)
    .await
    .unwrap();
    assert!(booked, "{r}");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn lots_and_serial_units_travel_as_themselves(db: PgPool) {
    let e = env(db).await;
    sqlx::query("UPDATE products.products SET tracking = 'lot' WHERE id = $1::uuid")
        .bind(BOLT)
        .execute(&e.db)
        .await
        .unwrap();
    let lot = e
        .stock_in(json!({ "product_id": BOLT, "quantity": "100", "lot_number": "L-A" }))
        .await["lot_id"]
        .clone();
    let unit = e
        .stock_in(json!({ "product_id": PUMP, "quantity": "1", "serial_number": "P-1" }))
        .await["serial_unit_id"]
        .clone();
    let line = |product: &str, extra: Value| {
        let mut l = json!({ "product_id": product, "from_location_id": e.a_main, "quantity": "1" });
        l.as_object_mut()
            .unwrap()
            .extend(extra.as_object().unwrap().clone());
        l
    };

    // What does not fit the product is refused in the draft.
    for (lines, expect) in [
        (json!([line(BOLT, json!({}))]), 422),
        (json!([line(BOLT, json!({ "lot_id": uid() }))]), 404),
        (json!([line(PUMP, json!({}))]), 422),
        (
            json!([line(
                PUMP,
                json!({ "serial_unit_id": unit, "quantity": "2" })
            )]),
            422,
        ),
        (
            json!([
                line(PUMP, json!({ "serial_unit_id": unit })),
                line(PUMP, json!({ "serial_unit_id": unit }))
            ]),
            422,
        ),
        (json!([line(FRAME, json!({ "lot_id": lot }))]), 422),
        (json!([line(SERVICE, json!({}))]), 422),
        (json!([line(FRAME, json!({ "quantity": "0" }))]), 422),
        (json!([line(FRAME, json!({ "quantity": "0.00001" }))]), 422),
        (
            json!([line(FRAME, json!({ "from_location_id": e.b_main }))]),
            404,
        ),
    ] {
        let (status, r) = post(&e.app, STORES, TRANSFERS, e.body(lines.clone())).await;
        assert_eq!(status.as_u16(), expect, "{lines}: {r}");
    }

    let d = e
        .sent(json!([
            line(BOLT, json!({ "lot_id": lot, "quantity": "40" })),
            line(PUMP, json!({ "serial_unit_id": unit }))
        ]))
        .await;
    assert_eq!(d["lines"][0]["lot_number"], "L-A");
    assert_eq!(d["lines"][1]["serial_number"], "P-1");
    e.integrity_ok().await;

    // On its way the unit cannot be received by hand, scrapped, built in or sent again.
    let (status, r) = post(
        &e.app,
        STORES,
        "/inventory/receipts",
        json!({ "id": uid(), "product_id": PUMP, "location_id": e.b_main, "quantity": "1", "serial_unit_id": unit }),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{r}");
    let (status, r) = api(
        &e.app,
        ADMIN,
        Method::PUT,
        &format!("/serials/{}/status", unit.as_str().unwrap()),
        Some(json!({ "status": "scrapped" })),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{r}");
    let second = e
        .draft(json!([line(PUMP, json!({ "serial_unit_id": unit }))]))
        .await;
    let (status, r) = e
        .step(STORES, &id(&second["transfer"]), "send", json!({}))
        .await;
    assert_eq!(status, StatusCode::CONFLICT, "{r}");
    // A scan finds the unit, in no location.
    let (_, r) = get(&e.app, STORES, "/inventory/scan?code=P-1").await;
    assert_eq!(r["matches"][0]["serial_unit_id"], unit, "{r}");
    assert_eq!(r["matches"][0]["location_id"], Value::Null, "{r}");
    // A rebuild keeps it in transit.
    let (status, _) = post(&e.app, ADMIN, "/inventory/balances/rebuild", json!({})).await;
    assert_eq!(status, StatusCode::OK);
    e.integrity_ok().await;

    let entries = json!({ "entries": [
        { "id": uid(), "line_id": d["lines"][0]["id"], "quantity": "40", "location_id": e.b_main },
        { "id": uid(), "line_id": d["lines"][1]["id"], "quantity": "1", "location_id": e.b_main },
    ] });
    let (status, d) = e
        .step(STORES, &id(&d["transfer"]), "receive", entries)
        .await;
    assert_eq!(status, StatusCode::OK, "{d}");
    assert_eq!(d["transfer"]["status"], "done");
    let place: String = sqlx::query_scalar(
        "SELECT location_id::text FROM inventory.serial_stock WHERE serial_unit_id = $1::uuid",
    )
    .bind(unit.as_str().unwrap())
    .fetch_one(&e.db)
    .await
    .unwrap();
    assert_eq!(place, e.b_main);
    e.integrity_ok().await;
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_draft_is_changed_or_cancelled_and_is_sent_whole_or_not_at_all(db: PgPool) {
    let e = env(db).await;
    e.stock_in(json!({ "product_id": FRAME, "quantity": "3" }))
        .await;
    e.stock_in(json!({ "product_id": BOLT, "quantity": "50" }))
        .await;
    let lines = json!([
        { "product_id": BOLT, "from_location_id": e.a_main, "quantity": "50" },
        { "product_id": FRAME, "from_location_id": e.a_main, "quantity": "4" }
    ]);
    let d = e.draft(lines).await;
    let transfer = id(&d["transfer"]);
    let (status, r) = e.step(STORES, &transfer, "send", json!({})).await;
    assert_eq!(status, StatusCode::CONFLICT, "{r}");
    assert_eq!(e.totals(BOLT).await, (q("50"), q("0")));

    let uri = format!("{TRANSFERS}/{transfer}");
    let change = |quantity: &str| {
        let mut b = e.body(e.frames(quantity));
        b["version"] = json!(1);
        b["note"] = json!(" for the fair ");
        b["expected_on"] = json!("2027-01-04T00:00:00.000");
        Some(b)
    };
    let (status, d) = api(&e.app, STORES, Method::PUT, &uri, change("3")).await;
    assert_eq!(status, StatusCode::OK, "{d}");
    assert_eq!(d["lines"].as_array().unwrap().len(), 1);
    assert_eq!(d["transfer"]["note"], "for the fair");
    assert_eq!(d["transfer"]["expected_on"], "2027-01-04");
    assert_eq!(d["transfer"]["version"], 2);
    // The same once more is a retry; another change or sending needs the draft as it is now.
    let (status, d) = api(&e.app, STORES, Method::PUT, &uri, change("3")).await;
    assert_eq!(status, StatusCode::OK, "{d}");
    assert_eq!(d["transfer"]["version"], 2);
    let (status, r) = api(&e.app, STORES, Method::PUT, &uri, change("2")).await;
    assert_eq!(status, StatusCode::CONFLICT, "{r}");
    let (status, r) = e
        .step(STORES, &transfer, "send", json!({ "version": 1 }))
        .await;
    assert_eq!(status, StatusCode::CONFLICT, "{r}");
    assert!(
        r["message"].as_str().unwrap().contains("in the meantime"),
        "{r}"
    );
    let (_, list) = get(&e.app, STORES, &format!("{TRANSFERS}?q=FAIR")).await;
    assert_eq!(list["total"], 1, "{list}");

    // Not to itself, not to a warehouse that is closed or unknown.
    for to in [e.a.clone(), uid()] {
        let mut b = change("3").unwrap();
        b["version"] = json!(2);
        b["to_warehouse_id"] = json!(to);
        let (status, r) = api(&e.app, STORES, Method::PUT, &uri, Some(b)).await;
        assert!(status.is_client_error(), "{r}");
    }

    // Goods reserved for an order stay.
    let (order, line) = order_with(&e.app, "2").await;
    let (status, r) = api(
        &e.app,
        STORES,
        Method::PUT,
        &format!("/inventory/order-lines/{line}/reservation"),
        Some(json!({ "quantity": "2" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{order}: {r}");
    let (status, r) = e.step(STORES, &transfer, "send", json!({})).await;
    assert_eq!(status, StatusCode::CONFLICT, "{r}");
    assert!(r["message"].as_str().unwrap().contains("reserved"), "{r}");

    let (status, d) = e.step(STORES, &transfer, "cancel", json!({})).await;
    assert_eq!(status, StatusCode::OK, "{d}");
    assert_eq!(d["transfer"]["status"], "cancelled");
    let (status, _) = e.step(STORES, &transfer, "send", json!({})).await;
    assert_eq!(status, StatusCode::CONFLICT);
    let (status, _) = api(&e.app, STORES, Method::PUT, &uri, change("1")).await;
    assert_eq!(status, StatusCode::CONFLICT);

    // An empty draft is not sent; what is on its way is not changed or cancelled.
    let empty = e.draft(json!([])).await;
    let (status, _) = e
        .step(STORES, &id(&empty["transfer"]), "send", json!({}))
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let sent = id(&e.sent(e.frames("1")).await["transfer"]);
    let (status, _) = e.step(STORES, &sent, "cancel", json!({})).await;
    assert_eq!(status, StatusCode::CONFLICT);
    let uri = format!("{TRANSFERS}/{sent}");
    let (status, _) = api(&e.app, STORES, Method::PUT, &uri, change("1")).await;
    assert_eq!(status, StatusCode::CONFLICT);

    // While goods are on their way, neither warehouse can be closed, nor the location they left.
    let (status, r) = api(
        &e.app,
        ADMIN,
        Method::PUT,
        &format!("/inventory/warehouses/{}", e.a),
        Some(json!({ "code": "WA", "name": "WA", "active": false })),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{r}");
    let (status, r) = api(
        &e.app,
        ADMIN,
        Method::PUT,
        &format!("/inventory/warehouses/{}", e.b),
        Some(json!({ "code": "WB", "name": "WB", "active": false })),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{r}");
    assert!(
        r["message"].as_str().unwrap().contains("on their way"),
        "{r}"
    );
    e.integrity_ok().await;
}

/// A confirmed order of `quantity` frames: (order, line).
async fn order_with(app: &axum::Router, quantity: &str) -> (String, String) {
    let (status, qn) = post(
        app,
        SALES,
        "/quotations",
        json!({ "customer_id": ALPHA, "lines": [{ "product_id": FRAME, "quantity": quantity }] }),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{qn}");
    let quotation = id(&qn);
    post(
        app,
        SALES,
        &format!("/quotations/{quotation}/send"),
        json!({}),
    )
    .await;
    let (status, o) = post(
        app,
        SALES,
        &format!("/quotations/{quotation}/convert"),
        json!({ "customer_reference": "PO" }),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{o}");
    let order = id(&o["order"]);
    for step in ["send", "confirm"] {
        let (status, r) = post(app, SALES, &format!("/orders/{order}/{step}"), json!({})).await;
        assert_eq!(status, StatusCode::OK, "{r}");
    }
    (order, id(&o["lines"][0]))
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn only_a_transfer_moves_stock_through_transit(db: PgPool) {
    let e = env(db).await;
    e.stock_in(json!({ "product_id": FRAME, "quantity": "10" }))
        .await;
    e.sent(e.frames("5")).await;
    let transit: String = sqlx::query_scalar(
        "SELECT id::text FROM inventory.locations WHERE company_id = $1::uuid AND kind = 'transit'",
    )
    .bind(COMPANY)
    .fetch_one(&e.db)
    .await
    .unwrap();
    for (uri, body) in [
        (
            "transfers",
            json!({ "from_location_id": e.a_main, "to_location_id": transit }),
        ),
        (
            "transfers",
            json!({ "from_location_id": transit, "to_location_id": e.b_main }),
        ),
        ("receipts", json!({ "location_id": transit })),
        (
            "issues",
            json!({ "location_id": transit, "reason": "scrap" }),
        ),
        (
            "adjustments",
            json!({ "location_id": transit, "delta": "-1", "note": "x" }),
        ),
        (
            "adjustments",
            json!({ "location_id": transit, "new_quantity": "1", "note": "x" }),
        ),
    ] {
        let mut b = body;
        b["id"] = json!(uid());
        b["product_id"] = json!(FRAME);
        if uri != "adjustments" {
            b["quantity"] = json!("1");
        }
        let (status, r) = post(&e.app, ADMIN, &format!("/inventory/{uri}"), b.clone()).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{uri} {b}: {r}");
    }
    assert_eq!(e.totals(FRAME).await, (q("5"), q("5")));
    e.integrity_ok().await;
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn planning_counts_what_is_on_its_way_to_a_warehouse(db: PgPool) {
    let e = env(db).await;
    e.stock_in(json!({ "product_id": FRAME, "quantity": "2" }))
        .await;
    sqlx::query("UPDATE products.products SET reorder_min = 2 WHERE id = $1::uuid")
        .bind(FRAME)
        .execute(&e.db)
        .await
        .unwrap();
    let proposed = |e: &Env| {
        let app = e.app.clone();
        async move {
            let (status, r) = post(&app, ADMIN, "/mrp/runs", json!({})).await;
            assert_eq!(status, StatusCode::CREATED, "{r}");
            let (_, p) = get(&app, ADMIN, &format!("/mrp/proposals?product_id={FRAME}")).await;
            p.as_array().unwrap().len()
        }
    };
    assert_eq!(proposed(&e).await, 0);
    let d = e.sent(e.frames("2")).await;
    assert_eq!(proposed(&e).await, 0, "it is only on its way");
    assert_eq!(e.stock(FRAME, None).await["below_reorder"], false);
    let loss = json!({ "entries": [{ "id": uid(), "line_id": d["lines"][0]["id"], "quantity": "2" }], "note": "lost" });
    let (status, r) = e.step(ADMIN, &id(&d["transfer"]), "write-off", loss).await;
    assert_eq!(status, StatusCode::OK, "{r}");
    assert_eq!(proposed(&e).await, 1, "now it is short");
    assert_eq!(e.stock(FRAME, None).await["below_reorder"], true);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn two_people_receive_the_same_goods_once(db: PgPool) {
    let e = env(db).await;
    e.stock_in(json!({ "product_id": FRAME, "quantity": "5" }))
        .await;
    let d = e.sent(e.frames("5")).await;
    let transfer = id(&d["transfer"]);
    // Both requests wait for the transfer, then take turns.
    let mut hold = e.db.begin().await.unwrap();
    sqlx::query("SELECT 1 FROM inventory.transfers WHERE id = $1::uuid FOR UPDATE")
        .bind(&transfer)
        .execute(&mut *hold)
        .await
        .unwrap();
    let mut tasks = Vec::new();
    for _ in 0..2 {
        let (app, uri) = (e.app.clone(), format!("{TRANSFERS}/{transfer}/receive"));
        let body = arrival(&d["lines"][0], "5", &e.b_main);
        tasks.push(tokio::spawn(async move {
            post(&app, STORES, &uri, body).await.0
        }));
    }
    wait_for_blocked(&e.db, 2).await;
    hold.commit().await.unwrap();
    let mut seen = Vec::new();
    for t in tasks {
        seen.push(t.await.unwrap().as_u16());
    }
    seen.sort();
    assert_eq!(seen, [200, 409]);
    assert_eq!(e.totals(FRAME).await, (q("5"), q("0")));
    e.integrity_ok().await;
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn transfers_need_rights_and_stay_in_their_company(db: PgPool) {
    let e = env(db).await;
    e.stock_in(json!({ "product_id": FRAME, "quantity": "5" }))
        .await;
    let d = e.sent(e.frames("5")).await;
    let transfer = id(&d["transfer"]);
    let uri = format!("{TRANSFERS}/{transfer}");
    let (status, _) = get(&e.app, VIEWER, &uri).await;
    assert_eq!(status, StatusCode::OK);
    let (status, _) = post(&e.app, SALES, TRANSFERS, e.body(e.frames("1"))).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    for step in ["send", "cancel", "receive", "return"] {
        let body = arrival(&d["lines"][0], "1", &e.b_main);
        let (status, _) = e.step(SALES, &transfer, step, body).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{step}");
    }

    // The administrator of another company.
    let other = Uuid::now_v7();
    sqlx::query("INSERT INTO core.companies (id, name) VALUES ($1, 'Other')")
        .bind(other)
        .execute(&e.db)
        .await
        .unwrap();
    sqlx::query(
        "UPDATE core.user_companies SET company_id = $1, roles = '{admin}'
          WHERE user_id = (SELECT id FROM core.users WHERE email = $2)",
    )
    .bind(other)
    .bind(STORES)
    .execute(&e.db)
    .await
    .unwrap();
    let (_, list) = get(&e.app, STORES, TRANSFERS).await;
    assert_eq!(list["total"], 0, "{list}");
    let (status, _) = get(&e.app, STORES, &uri).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _) = api(
        &e.app,
        STORES,
        Method::PUT,
        &uri,
        Some({
            let mut b = e.body(e.frames("1"));
            b["version"] = json!(2);
            b
        }),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    for step in ["send", "cancel", "receive", "return", "write-off"] {
        let mut body = arrival(&d["lines"][0], "1", &e.b_main);
        body["note"] = json!("x");
        let (status, r) = e.step(STORES, &transfer, step, body).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{step}: {r}");
    }
    let (status, _) = post(&e.app, STORES, TRANSFERS, e.body(e.frames("1"))).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    // An id of the first company tells nothing about it.
    let mut taken = e.body(e.frames("1"));
    taken["id"] = json!(transfer);
    let (status, r) = post(&e.app, STORES, TRANSFERS, taken).await;
    assert_eq!(status, StatusCode::CONFLICT, "{r}");
    assert!(r.get("transfer").is_none(), "{r}");
    e.integrity_ok().await;
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_location_stays_open_while_its_goods_can_come_back(db: PgPool) {
    let e = env(db).await;
    e.stock_in(json!({ "product_id": FRAME, "quantity": "2" }))
        .await;
    let d = e.sent(e.frames("2")).await;
    let uri = format!("/inventory/locations/{}", e.a_main);
    let close = || Some(json!({ "code": "MAIN", "name": "", "active": false }));
    let (status, r) = api(&e.app, ADMIN, Method::PUT, &uri, close()).await;
    assert_eq!(status, StatusCode::CONFLICT, "{r}");
    assert!(
        r["message"].as_str().unwrap().contains("on their way"),
        "{r}"
    );
    let (status, r) = e
        .step(
            STORES,
            &id(&d["transfer"]),
            "receive",
            arrival(&d["lines"][0], "2", &e.b_main),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{r}");
    let (status, r) = api(&e.app, ADMIN, Method::PUT, &uri, close()).await;
    assert_eq!(status, StatusCode::OK, "{r}");
}
