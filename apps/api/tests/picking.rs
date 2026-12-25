//! Pick, pack and ship (ADR 0144): pick lists over several delivery notes, confirming by
//! scanning, short picks, packages with their SSCC and documents, and what all of that means for
//! the delivery note.

mod common;

use axum::http::{Method, StatusCode};
use common::{call, dec, raw, setup, Who};
use rust_decimal::Decimal;
use serde_json::{json, Value};
use sqlx::PgPool;
use uuid::Uuid;

const ADMIN: &str = "admin@example.com";
const SALES: &str = "sales@example.com";
const VIEWER: &str = "viewer@example.com";
const SUPPORT: &str = "support@example.com";
const LOGISTICS: &str = "logistics@example.com";
const STORES: &str = "stores@example.com"; // role warehouse
const COMPANY: &str = "00000000-0000-7000-8000-000000000001";
const OTHER_COMPANY: &str = "00000000-0000-7000-8000-0000000fff01";
const ALPHA: &str = "00000000-0000-7000-8000-000000000401";
const FRAME: &str = "00000000-0000-7000-8000-000000000307"; // pcs, no tracking
const BOLT: &str = "00000000-0000-7000-8000-000000000309"; // pcs, made lot-tracked in tests
const PUMP: &str = "00000000-0000-7000-8000-000000000303"; // serial

fn fresh_id() -> String {
    Uuid::now_v7().to_string()
}

fn q(s: &str) -> Decimal {
    s.parse().unwrap()
}

fn id(v: &Value) -> String {
    v["id"].as_str().unwrap().to_string()
}

fn text(v: &Value) -> &str {
    v.as_str().unwrap()
}

struct Env {
    app: axum::Router,
    db: PgPool,
    wh: String,
    /// The first location of the warehouse: no zone, no place in the walk.
    main: String,
    /// Zone FRONT, second in the walk.
    front: String,
    /// Zone BACK, first in the walk.
    back: String,
}

async fn env(db: PgPool) -> Env {
    let app = setup(db.clone()).await;
    let user = Uuid::now_v7();
    sqlx::query("INSERT INTO core.users (id, email, display_name) VALUES ($1, $2, $2)")
        .bind(user)
        .bind(STORES)
        .execute(&db)
        .await
        .unwrap();
    sqlx::query("INSERT INTO core.user_companies (user_id, company_id, roles, is_default) VALUES ($1, $2::uuid, '{warehouse}', true)")
        .bind(user)
        .bind(COMPANY)
        .execute(&db)
        .await
        .unwrap();
    sqlx::query("UPDATE products.products SET tracking = 'lot' WHERE id = $1::uuid")
        .bind(BOLT)
        .execute(&db)
        .await
        .unwrap();
    let mut e = Env {
        app,
        db,
        wh: String::new(),
        main: String::new(),
        front: String::new(),
        back: String::new(),
    };
    let w = e
        .created(
            ADMIN,
            "/inventory/warehouses",
            json!({ "code": "WH1", "name": "Main warehouse" }),
        )
        .await;
    e.wh = id(&w);
    e.main = id(&w["locations"][0]);
    let l = e
        .created(
            ADMIN,
            "/inventory/locations",
            json!({ "warehouse_id": e.wh, "code": "A-01", "pick_sequence": 20, "zone": "FRONT" }),
        )
        .await;
    assert_eq!(
        (&l["pick_sequence"], &l["zone"]),
        (&json!(20), &json!("FRONT"))
    );
    e.front = id(&l);
    e.back = id(&e
        .created(
            ADMIN,
            "/inventory/locations",
            json!({ "warehouse_id": e.wh, "code": "Z-09", "pick_sequence": 10, "zone": "BACK" }),
        )
        .await);
    e
}

impl Env {
    async fn api(
        &self,
        user: &str,
        method: Method,
        uri: &str,
        body: Option<Value>,
    ) -> (StatusCode, Value) {
        call(&self.app, user, method, &format!("/api/v1{uri}"), body).await
    }
    async fn post(&self, user: &str, uri: &str, body: Value) -> (StatusCode, Value) {
        self.api(user, Method::POST, uri, Some(body)).await
    }
    async fn put(&self, user: &str, uri: &str, body: Value) -> (StatusCode, Value) {
        self.api(user, Method::PUT, uri, Some(body)).await
    }
    async fn get(&self, user: &str, uri: &str) -> Value {
        let (status, v) = self.api(user, Method::GET, uri, None).await;
        assert_eq!(status, StatusCode::OK, "{uri}: {v}");
        v
    }
    async fn created(&self, user: &str, uri: &str, body: Value) -> Value {
        let (status, v) = self.post(user, uri, body).await;
        assert_eq!(status, StatusCode::CREATED, "{uri}: {v}");
        v
    }

    async fn receive(&self, at: &str, mut body: Value) {
        body["id"] = json!(fresh_id());
        body["location_id"] = json!(at);
        self.created(STORES, "/inventory/receipts", body).await;
    }

    async fn stock(&self, at: &str, product: &str, quantity: &str) {
        self.receive(at, json!({ "product_id": product, "quantity": quantity }))
            .await;
    }

    /// A confirmed order of one line; returns (order id, line id).
    async fn order(&self, product: &str, quantity: &str) -> (String, String) {
        let quotation = self
            .created(
                SALES,
                "/quotations",
                json!({ "customer_id": ALPHA, "lines": [{ "product_id": product, "quantity": quantity }] }),
            )
            .await;
        let qid = id(&quotation);
        self.post(SALES, &format!("/quotations/{qid}/send"), json!({}))
            .await;
        let o = self
            .created(
                SALES,
                &format!("/quotations/{qid}/convert"),
                json!({ "customer_reference": "PO" }),
            )
            .await;
        let (order, line) = (id(&o["order"]), id(&o["lines"][0]));
        for step in ["send", "confirm"] {
            let (status, o) = self
                .post(SALES, &format!("/orders/{order}/{step}"), json!({}))
                .await;
            assert_eq!(status, StatusCode::OK, "{o}");
        }
        (order, line)
    }

    /// A planned delivery note over everything of a new order, which is in stock and reserved.
    async fn note(&self, product: &str, quantity: &str, carrier: &str, on: &str) -> Value {
        let (order, line) = self.order(product, quantity).await;
        let (status, r) = self
            .put(
                STORES,
                &format!("/inventory/order-lines/{line}/reservation"),
                json!({ "quantity": quantity }),
            )
            .await;
        assert_eq!(status, StatusCode::OK, "{r}");
        self.created(
            LOGISTICS,
            &format!("/orders/{order}/deliveries"),
            json!({ "carrier": carrier, "planned_date": on }),
        )
        .await
    }

    /// The one pick list over these notes, with its lines.
    async fn list_of(&self, notes: &[&Value]) -> Value {
        let ids: Vec<_> = notes.iter().map(|n| &n["id"]).collect();
        let made = self
            .created(
                LOGISTICS,
                "/pick-lists",
                json!({ "delivery_note_ids": ids }),
            )
            .await;
        assert_eq!(made.as_array().unwrap().len(), 1, "{made}");
        self.get(STORES, &format!("/pick-lists/{}", id(&made[0])))
            .await
    }

    async fn pick(&self, list: &Value, line: &Value, body: Value) -> (StatusCode, Value) {
        self.post(
            STORES,
            &format!("/pick-lists/{}/lines/{}/confirm", id(list), id(line)),
            body,
        )
        .await
    }

    async fn delivery(&self, note: &Value) -> Value {
        self.get(LOGISTICS, &format!("/deliveries/{}", id(note)))
            .await
    }

    async fn ship(&self, note: &Value) -> (StatusCode, Value) {
        self.post(
            STORES,
            &format!("/deliveries/{}/ship", id(note)),
            json!({ "tracking_number": "T-1" }),
        )
        .await
    }

    async fn on_hand_and_reserved(&self, product: &str) -> (Decimal, Decimal) {
        let p = self
            .get(
                ADMIN,
                &format!("/inventory/stock/products?product_id={product}"),
            )
            .await;
        (
            dec(&p["items"][0]["on_hand"]),
            dec(&p["items"][0]["reserved"]),
        )
    }

    async fn integrity_ok(&self) {
        let i = self.get(ADMIN, "/inventory/integrity").await;
        assert_eq!(i["ok"], true, "{i}");
    }

    async fn set_prefix(&self, prefix: &str) {
        let (status, s) = self
            .put(
                ADMIN,
                "/delivery/settings",
                json!({ "closure_policy": "warn", "gs1_company_prefix": prefix }),
            )
            .await;
        assert_eq!(status, StatusCode::OK, "{s}");
    }
}

fn numbers(list: &Value, key: &str) -> Vec<String> {
    list.as_array()
        .unwrap()
        .iter()
        .map(|v| text(&v[key]).to_string())
        .collect()
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_wave_is_walked_once_and_updates_the_delivery_notes(db: PgPool) {
    let e = env(db).await;
    // Each order is reserved while only one place has stock, so the notes pick at three places.
    e.stock(&e.main, FRAME, "2").await;
    let last = e.note(FRAME, "2", "DHL Express", "2030-03-01").await;
    e.stock(&e.front, FRAME, "5").await;
    let second = e.note(FRAME, "5", "DHL Express", "2030-03-02").await;
    e.stock(&e.back, FRAME, "3").await;
    let first = e.note(FRAME, "3", "Post", "2030-03-03").await;

    // Candidates: by carrier, date and zone.
    let on = async |query: &str| {
        numbers(
            &e.get(VIEWER, &format!("/pick-lists/candidates{query}"))
                .await,
            "delivery_note_number",
        )
    };
    let number = |n: &Value| text(&n["number"]).to_string();
    assert_eq!(
        on("").await,
        [number(&last), number(&second), number(&first)],
        "by planned date"
    );
    assert_eq!(
        on("?carrier=dhl").await,
        [number(&last), number(&second)],
        "{:?}",
        on("").await
    );
    assert_eq!(
        on("?planned_from=2030-03-02&planned_to=2030-03-02").await,
        [number(&second)]
    );
    assert_eq!(on("?zone=BACK").await, [number(&first)]);
    assert!(on(&format!("?warehouse_id={}", fresh_id()))
        .await
        .is_empty());

    let list = e.list_of(&[&last, &second, &first]).await;
    assert!(text(&list["number"]).starts_with("PL"), "{list}");
    assert_eq!(list["status"], "open");
    assert_eq!(list["wave_number"], Value::Null, "one list is no wave");
    assert_eq!(list["note_count"], 3);
    assert_eq!(list["open_count"], 3);
    let lines = &list["lines"];
    assert_eq!(
        numbers(lines, "location"),
        ["WH1/Z-09", "WH1/A-01", "WH1/MAIN"],
        "in walking order; a place without a sequence comes last"
    );
    assert_eq!(
        numbers(lines, "delivery_note_number"),
        [number(&first), number(&second), number(&last)]
    );
    assert!(on("").await.is_empty(), "everything is on a list");
    let (status, err) = e
        .post(
            LOGISTICS,
            "/pick-lists",
            json!({ "delivery_note_ids": [first["id"]] }),
        )
        .await;
    assert_eq!(status, StatusCode::CONFLICT, "{err}");
    assert_eq!(err["code"], "nothing_to_pick", "{err}");

    // While it is being picked a note neither ships nor changes its lines; its texts can change.
    let (status, err) = e.ship(&first).await;
    assert_eq!(status, StatusCode::CONFLICT, "{err}");
    assert_eq!(err["code"], "delivery_note_being_picked", "{err}");
    let edit = |quantity: &str, carrier: &str| {
        json!({ "carrier": carrier, "lines": [{ "order_line_id": first["lines"][0]["order_line_id"],
                 "quantity": quantity, "location_id": e.back }] })
    };
    let uri = format!("/deliveries/{}", id(&first));
    let (status, err) = e.put(LOGISTICS, &uri, edit("1", "Post")).await;
    assert_eq!(status, StatusCode::CONFLICT, "{err}");
    assert_eq!(err["code"], "delivery_note_being_picked", "{err}");
    let (status, n) = e.put(LOGISTICS, &uri, edit("3", "Bpost")).await;
    assert_eq!(status, StatusCode::OK, "{n}");
    assert_eq!(
        (&n["carrier"], &n["open_picks"]),
        (&json!("Bpost"), &json!(1))
    );

    // The wrong place is refused; the right one is confirmed, also when the answer got lost.
    let (status, err) = e
        .pick(
            &list,
            &lines[0],
            json!({ "quantity": "3", "location_id": e.front }),
        )
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{err}");
    for _ in 0..2 {
        let (status, l) = e
            .pick(
                &list,
                &lines[0],
                json!({ "quantity": "3", "location_id": e.back }),
            )
            .await;
        assert_eq!(status, StatusCode::OK, "{l}");
        assert_eq!(l["lines"][0]["status"], "picked");
        assert_eq!(l["open_count"], 2);
    }
    let (status, err) = e
        .pick(
            &list,
            &lines[0],
            json!({ "quantity": "1", "short_reason": "damaged" }),
        )
        .await;
    assert_eq!(status, StatusCode::CONFLICT, "{err}");
    assert_eq!(err["code"], "pick_already_confirmed", "{err}");
    let (status, shipped) = e.ship(&first).await;
    assert_eq!(status, StatusCode::OK, "picked, so it can go: {shipped}");

    // More than asked is refused, and less needs a reason.
    for body in [
        json!({ "quantity": "6" }),
        json!({ "quantity": "-1" }),
        json!({ "quantity": "4" }),
        json!({ "quantity": "4", "short_reason": "bored" }),
    ] {
        let (status, err) = e.pick(&list, &lines[1], body.clone()).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}: {err}");
    }
    let (status, _) = e.pick(&list, &lines[1], json!({ "quantity": "5" })).await;
    assert_eq!(status, StatusCode::OK);
    // The last pick completes the list.
    let (status, done) = e.pick(&list, &lines[2], json!({ "quantity": "2" })).await;
    assert_eq!(status, StatusCode::OK, "{done}");
    assert_eq!(done["status"], "completed", "{done}");
    assert!(done["closed_at"].is_string());
    for n in [&second, &last] {
        let (status, s) = e.ship(n).await;
        assert_eq!(status, StatusCode::OK, "{s}");
    }
    assert_eq!(e.on_hand_and_reserved(FRAME).await, (q("0"), q("0")));
    e.integrity_ok().await;

    // The lists can be searched, also by a delivery note.
    let page = e
        .get(
            VIEWER,
            &format!("/pick-lists?status=completed&q={}", number(&second)),
        )
        .await;
    assert_eq!(page["total"], 1, "{page}");
    assert_eq!(page["items"][0]["number"], list["number"]);
    let page = e.get(VIEWER, "/pick-lists?status=open").await;
    assert_eq!(page["total"], 0, "{page}");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_wave_can_be_split_by_zone(db: PgPool) {
    let e = env(db).await;
    e.stock(&e.front, FRAME, "1").await;
    let a = e.note(FRAME, "1", "", "2030-03-01").await;
    e.stock(&e.back, FRAME, "1").await;
    let b = e.note(FRAME, "1", "", "2030-03-01").await;
    let me: String = sqlx::query_scalar("SELECT id::text FROM core.users WHERE email = $1")
        .bind(STORES)
        .fetch_one(&e.db)
        .await
        .unwrap();
    let body = json!({ "delivery_note_ids": [a["id"], b["id"], a["id"]], "split_by_zone": true, "assigned_to": me });
    let made = e.created(LOGISTICS, "/pick-lists", body).await;
    let mut zones = numbers(&made, "zone");
    zones.sort();
    assert_eq!(zones, ["BACK", "FRONT"]);
    assert!(text(&made[0]["wave_number"]).starts_with("WV"), "{made}");
    assert_eq!(made[0]["wave_number"], made[1]["wave_number"]);
    assert_ne!(made[0]["number"], made[1]["number"]);
    assert_eq!(e.get(STORES, "/pick-lists?mine=true").await["total"], 2);
    assert_eq!(e.get(LOGISTICS, "/pick-lists?mine=true").await["total"], 0);

    // Anybody can take over, or nobody in particular.
    let uri = format!("/pick-lists/{}/assignee", id(&made[0]));
    let (status, l) = e.put(STORES, &uri, json!({ "user_id": null })).await;
    assert_eq!(status, StatusCode::OK, "{l}");
    assert_eq!(l["assigned_to"], Value::Null);
    let (status, _) = e.put(STORES, &uri, json!({ "user_id": fresh_id() })).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    // One zone at a time leaves the rest of the wave for another list.
    for l in made.as_array().unwrap() {
        let (status, l) = e
            .post(
                LOGISTICS,
                &format!("/pick-lists/{}/close", id(l)),
                json!({}),
            )
            .await;
        assert_eq!(status, StatusCode::OK, "{l}");
        assert_eq!(l["status"], "cancelled", "nothing was picked");
        assert_eq!(l["lines"][0]["status"], "released");
    }
    let made = e
        .created(
            LOGISTICS,
            "/pick-lists",
            json!({ "delivery_note_ids": [a["id"], b["id"]], "zone": "FRONT" }),
        )
        .await;
    assert_eq!(numbers(&made, "zone"), ["FRONT"]);
    let left = e.get(VIEWER, "/pick-lists/candidates").await;
    assert_eq!(numbers(&left, "delivery_note_number"), [text(&b["number"])]);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_short_pick_is_back_ordered_or_found_elsewhere(db: PgPool) {
    let e = env(db).await;
    e.stock(&e.front, FRAME, "10").await;
    let a = e.note(FRAME, "6", "", "2030-03-01").await;
    let b = e.note(FRAME, "4", "", "2030-03-02").await;
    let list = e.list_of(&[&a, &b]).await;
    let line_of = |list: &Value, n: &Value, status: &str| {
        list["lines"]
            .as_array()
            .unwrap()
            .iter()
            .find(|l| l["delivery_note_id"] == n["id"] && l["status"] == status)
            .cloned()
            .unwrap_or_else(|| panic!("no {status} line in {list}"))
    };

    // Back order: the note keeps what was picked, the rest stays reserved for the order.
    let (status, l) = e
        .pick(
            &list,
            &line_of(&list, &a, "open"),
            json!({ "quantity": "4", "short_reason": "too_few", "short_note": " two are missing " }),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{l}");
    let short = line_of(&l, &a, "short");
    // The same confirmation again is fine; asking for something else with the rest is not.
    let mut again =
        json!({ "quantity": "4", "short_reason": "too_few", "short_note": "two are missing" });
    let (status, err) = e.pick(&list, &short, again.clone()).await;
    assert_eq!(status, StatusCode::OK, "{err}");
    again["short_action"] = json!("reallocate");
    let (status, err) = e.pick(&list, &short, again).await;
    assert_eq!(status, StatusCode::CONFLICT, "{err}");
    assert_eq!(err["code"], "pick_already_confirmed", "{err}");
    // Its own picks are done, but the list is not: the lines stay as they were picked.
    let (status, err) = e
        .put(
            LOGISTICS,
            &format!("/deliveries/{}", id(&a)),
            json!({ "lines": [{ "order_line_id": a["lines"][0]["order_line_id"], "quantity": "1", "location_id": e.front }] }),
        )
        .await;
    assert_eq!(status, StatusCode::CONFLICT, "{err}");
    assert_eq!(err["code"], "delivery_note_being_picked", "{err}");
    assert_eq!(dec(&short["quantity"]), q("6"), "what was asked is kept");
    assert_eq!(dec(&short["picked_quantity"]), q("4"));
    assert_eq!(short["short_note"], "two are missing");
    assert_eq!(dec(&e.delivery(&a).await["lines"][0]["quantity"]), q("4"));
    assert_eq!(e.on_hand_and_reserved(FRAME).await, (q("10"), q("10")));

    // Reallocate: 3 are free at another place, 1 is found nowhere.
    e.stock(&e.back, FRAME, "3").await;
    let (status, l) = e
        .pick(
            &list,
            &line_of(&list, &b, "open"),
            json!({ "quantity": "0", "short_reason": "not_found", "short_action": "reallocate" }),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{l}");
    assert_eq!(l["status"], "open", "there is a new pick to do: {l}");
    assert_eq!(
        dec(&line_of(&l, &b, "short")["reallocated_quantity"]),
        q("3")
    );
    let new = line_of(&l, &b, "open");
    assert_eq!(dec(&new["quantity"]), q("3"));
    assert_eq!(new["location_id"], e.back.as_str());
    let note = e.delivery(&b).await;
    assert_eq!(note["lines"].as_array().unwrap().len(), 1, "{note}");
    assert_eq!(note["lines"][0]["location_id"], e.back.as_str());
    // The order still holds 4: 3 at the new place and 1 where it was not found.
    assert_eq!(e.on_hand_and_reserved(FRAME).await, (q("13"), q("10")));
    e.integrity_ok().await;

    let (status, l) = e.pick(&l, &new, json!({ "quantity": "3" })).await;
    assert_eq!(status, StatusCode::OK, "{l}");
    assert_eq!(l["status"], "completed");
    for n in [&a, &b] {
        let (status, s) = e.ship(n).await;
        assert_eq!(status, StatusCode::OK, "{s}");
    }
    assert_eq!(e.on_hand_and_reserved(FRAME).await, (q("6"), q("3")));
    e.integrity_ok().await;
    // The rest goes with the next delivery of the order.
    let next = e
        .created(
            LOGISTICS,
            &format!("/orders/{}/deliveries", text(&a["order_id"])),
            json!({}),
        )
        .await;
    assert_eq!(dec(&next["lines"][0]["quantity"]), q("2"));
    let audited: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM audit.events WHERE entity = 'pick_list' AND action = 'short_pick'",
    )
    .fetch_one(&e.db)
    .await
    .unwrap();
    assert_eq!(audited, 2);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn lots_and_serial_numbers_are_checked_while_picking(db: PgPool) {
    let e = env(db).await;
    e.receive(
        &e.front,
        json!({ "product_id": BOLT, "quantity": "4", "lot_number": "L-A" }),
    )
    .await;
    let bolts = e.note(BOLT, "4", "", "2030-03-01").await;
    e.receive(
        &e.front,
        json!({ "product_id": BOLT, "quantity": "4", "lot_number": "L-B" }),
    )
    .await;
    for sn in ["SN-1", "SN-2"] {
        e.receive(
            &e.back,
            json!({ "product_id": PUMP, "quantity": "1", "serial_number": sn }),
        )
        .await;
    }
    let one = e.note(PUMP, "1", "", "2030-03-01").await;
    let two = e.note(PUMP, "1", "", "2030-03-01").await;
    let list = e.list_of(&[&bolts, &one, &two]).await;
    let scan = async |code: &str| {
        let r = e.get(STORES, &format!("/inventory/scan?code={code}")).await;
        r["matches"][0].clone()
    };
    let find = |n: &Value| {
        list["lines"]
            .as_array()
            .unwrap()
            .iter()
            .find(|l| l["delivery_note_id"] == n["id"])
            .unwrap()
            .clone()
    };
    let (a, b) = (scan("L-A").await, scan("L-B").await);
    let line = find(&bolts);
    assert_eq!(line["lot_number"], "L-A");
    let (status, err) = e
        .pick(
            &list,
            &line,
            json!({ "quantity": "4", "lot_id": b["lot_id"] }),
        )
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{b}: {err}");
    let (status, l) = e
        .pick(
            &list,
            &line,
            json!({ "quantity": "4", "lot_id": a["lot_id"] }),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{l}");

    // The unit is chosen by scanning it; the same unit cannot go out twice.
    let (status, err) = e.pick(&list, &find(&one), json!({ "quantity": "1" })).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{err}");
    let unit = scan("SN-2").await["serial_unit_id"].clone();
    let (status, l) = e
        .pick(
            &list,
            &find(&one),
            json!({ "quantity": "1", "serial_unit_id": unit }),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{l}");
    assert_eq!(e.delivery(&one).await["lines"][0]["serial_number"], "SN-2");
    let (status, err) = e
        .pick(
            &list,
            &find(&two),
            json!({ "quantity": "1", "serial_unit_id": unit }),
        )
        .await;
    assert_eq!(status, StatusCode::CONFLICT, "{err}");
    let unit = scan("SN-1").await["serial_unit_id"].clone();
    let (status, l) = e
        .pick(
            &list,
            &find(&two),
            json!({ "quantity": "1", "serial_unit_id": unit }),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{l}");
    assert_eq!(l["status"], "completed");
    for n in [&bolts, &one, &two] {
        let (status, s) = e.ship(n).await;
        assert_eq!(status, StatusCode::OK, "{s}");
    }
    e.integrity_ok().await;
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn two_pickers_cannot_take_the_same_unit(db: PgPool) {
    let e = env(db).await;
    for sn in ["SN-1", "SN-2", "SN-3"] {
        e.receive(
            &e.back,
            json!({ "product_id": PUMP, "quantity": "1", "serial_number": sn }),
        )
        .await;
    }
    let one = e.note(PUMP, "1", "", "2030-03-01").await;
    let two = e.note(PUMP, "1", "", "2030-03-01").await;
    let (a, b) = (e.list_of(&[&one]).await, e.list_of(&[&two]).await);
    let r = e.get(STORES, "/inventory/scan?code=SN-1").await;
    let unit = &r["matches"][0]["serial_unit_id"];

    // Not known yet which unit it is: it cannot be packed.
    let three = e.note(PUMP, "1", "", "2030-03-01").await;
    let packages = format!("/deliveries/{}/packages", id(&three));
    let p = e.created(STORES, &packages, json!({})).await;
    let (status, err) = e
        .put(
            STORES,
            &format!(
                "{packages}/{}/lines/{}",
                id(&p["packages"][0]),
                id(&three["lines"][0])
            ),
            json!({ "quantity": "1" }),
        )
        .await;
    assert_eq!(status, StatusCode::CONFLICT, "{err}");
    assert!(text(&err["message"]).contains("serial number"), "{err}");

    // Half a unit does not exist.
    let (status, err) = e
        .pick(
            &a,
            &a["lines"][0],
            json!({ "quantity": "0.5", "serial_unit_id": unit, "short_reason": "too_few" }),
        )
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{err}");
    assert_eq!(dec(&e.delivery(&one).await["lines"][0]["quantity"]), q("1"));

    // While one confirmation has the unit, another one for it waits, and is then refused.
    let mut other = e.db.begin().await.unwrap();
    sqlx::query("SELECT id FROM engineering.serial_units WHERE id = $1::uuid FOR UPDATE")
        .bind(text(unit))
        .execute(&mut *other)
        .await
        .unwrap();
    let body = json!({ "quantity": "1", "serial_unit_id": unit });
    let waiting = e.pick(&a, &a["lines"][0], body.clone());
    tokio::pin!(waiting);
    tokio::time::timeout(std::time::Duration::from_millis(500), &mut waiting)
        .await
        .expect_err("it waits for the unit");
    other.rollback().await.unwrap();
    let (first, second) = tokio::join!(waiting, e.pick(&b, &b["lines"][0], body));
    let mut statuses = [first.0, second.0];
    statuses.sort();
    assert_eq!(
        statuses,
        [StatusCode::OK, StatusCode::CONFLICT],
        "{} {}",
        first.1,
        second.1
    );
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_cancelled_delivery_leaves_the_list(db: PgPool) {
    let e = env(db).await;
    e.stock(&e.front, FRAME, "3").await;
    let gone = e.note(FRAME, "1", "", "2030-03-01").await;
    let order_gone = e.note(FRAME, "1", "", "2030-03-01").await;
    let stays = e.note(FRAME, "1", "", "2030-03-01").await;
    let list = e.list_of(&[&gone, &order_gone, &stays]).await;
    let (status, n) = e
        .post(
            LOGISTICS,
            &format!("/deliveries/{}/cancel", id(&gone)),
            json!({ "reason": "x" }),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{n}");
    let (status, o) = e
        .post(
            SALES,
            &format!("/orders/{}/cancel", text(&order_gone["order_id"])),
            json!({ "reason": "x" }),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{o}");
    let list = e.get(STORES, &format!("/pick-lists/{}", id(&list))).await;
    assert_eq!(list["open_count"], 1, "{list}");
    let mut left = None;
    for l in list["lines"].as_array().unwrap() {
        if l["delivery_note_id"] == stays["id"] {
            left = Some(l);
            continue;
        }
        assert_eq!(l["status"], "cancelled");
        let (status, err) = e.pick(&list, l, json!({ "quantity": "1" })).await;
        assert_eq!(status, StatusCode::CONFLICT, "{err}");
    }
    // The last pick that still counts completes the list.
    let (status, l) = e
        .pick(&list, left.unwrap(), json!({ "quantity": "1" }))
        .await;
    assert_eq!(status, StatusCode::OK, "{l}");
    assert_eq!(l["status"], "completed", "{l}");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn packages_hold_everything_before_the_note_ships(db: PgPool) {
    let e = env(db).await;
    e.stock(&e.front, FRAME, "5").await;
    let note = e.note(FRAME, "5", "DHL", "2030-03-01").await;
    let n = id(&note);
    let line = id(&note["lines"][0]);
    let packages = format!("/deliveries/{n}/packages");
    let first = fresh_id();
    // Creating it twice gives one package.
    for _ in 0..2 {
        let p = e
            .created(
                STORES,
                &packages,
                json!({ "id": first, "package_type": "pallet", "weight_kg": "120.5",
                        "length_cm": "120", "width_cm": "80", "height_cm": "100" }),
            )
            .await;
        assert_eq!(p["packages"].as_array().unwrap().len(), 1, "{p}");
        assert_eq!(p["packages"][0]["position"], 1);
        assert_eq!(p["complete"], false);
    }
    for body in [
        json!({ "package_type": "bag" }),
        json!({ "weight_kg": "0" }),
        json!({ "length_cm": "1.25" }),
        json!({ "sscc": "123456789012345678" }),
        json!({ "generate_sscc": true }), // no company prefix yet
    ] {
        let (status, err) = e.post(STORES, &packages, body.clone()).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}: {err}");
    }

    // A line that is still to be picked cannot be packed.
    let list = e.list_of(&[&note]).await;
    let in_first = format!("{packages}/{first}/lines/{line}");
    let (status, err) = e.put(STORES, &in_first, json!({ "quantity": "3" })).await;
    assert_eq!(status, StatusCode::CONFLICT, "{err}");
    let (status, l) = e
        .pick(&list, &list["lines"][0], json!({ "quantity": "5" }))
        .await;
    assert_eq!(status, StatusCode::OK, "{l}");
    let (status, p) = e.put(STORES, &in_first, json!({ "quantity": "3" })).await;
    assert_eq!(status, StatusCode::OK, "{p}");
    assert_eq!(dec(&p["lines"][0]["packed"]), q("3"));

    // Not everything is packed: it does not ship, and its lines cannot change.
    let (status, err) = e.ship(&note).await;
    assert_eq!(status, StatusCode::CONFLICT, "{err}");
    assert_eq!(err["code"], "delivery_note_not_packed", "{err}");
    let (status, err) = e
        .put(
            LOGISTICS,
            &format!("/deliveries/{n}"),
            json!({ "lines": [{ "order_line_id": note["lines"][0]["order_line_id"], "quantity": "3", "location_id": e.front }] }),
        )
        .await;
    assert_eq!(status, StatusCode::CONFLICT, "{err}");
    assert_eq!(err["code"], "delivery_note_packed", "{err}");

    // The second package gets a generated SSCC; together they never hold more than the line.
    e.set_prefix("541234567").await;
    let p = e
        .created(STORES, &packages, json!({ "generate_sscc": true }))
        .await;
    let second = id(&p["packages"][1]);
    assert_eq!(p["packages"][1]["package_type"], "box");
    let sscc = text(&p["packages"][1]["sscc"]).to_string();
    assert!(sscc.starts_with("0541234567") && sscc.len() == 18, "{sscc}");
    // Asking again does not use up another number.
    let (status, p) = e
        .put(
            STORES,
            &format!("{packages}/{second}"),
            json!({ "generate_sscc": true }),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{p}");
    assert_eq!(p["packages"][1]["sscc"], sscc.as_str(), "{p}");
    let in_second = format!("{packages}/{second}/lines/{line}");
    let (status, err) = e.put(STORES, &in_second, json!({ "quantity": "3" })).await;
    assert_eq!(status, StatusCode::CONFLICT, "{err}");
    let (status, err) = e.ship(&note).await;
    assert_eq!(status, StatusCode::CONFLICT, "an empty package: {err}");
    let (status, p) = e.put(STORES, &in_second, json!({ "quantity": "2" })).await;
    assert_eq!(status, StatusCode::OK, "{p}");
    assert_eq!(p["complete"], true, "{p}");

    // The same SSCC is not on two packages; typed with its AI it is the same.
    let (status, err) = e
        .put(
            STORES,
            &format!("{packages}/{first}"),
            json!({ "sscc": format!("(00){sscc}") }),
        )
        .await;
    assert_eq!(status, StatusCode::CONFLICT, "{err}");
    let (status, p) = e
        .put(
            STORES,
            &format!("{packages}/{second}"),
            json!({ "sscc": format!("00{sscc}"), "weight_kg": "4.25" }),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{p}");
    assert_eq!(p["packages"][1]["sscc"], sscc.as_str());

    // Both labels are found by scanning: the SSCC, and the number of a package without one.
    let label = format!("{}-P1", text(&note["number"]));
    for (code, which) in [(sscc.as_str(), &second), (label.as_str(), &first)] {
        let r = e.get(STORES, &format!("/inventory/scan?code={code}")).await;
        let m = r["matches"]
            .as_array()
            .unwrap()
            .iter()
            .find(|m| m["kind"] == "package")
            .unwrap_or_else(|| panic!("{code}: {r}"));
        assert_eq!(m["id"], which.as_str(), "{m}");
        assert_eq!(m["delivery_note_id"], n.as_str());
    }

    // Slips and labels in every language, for all packages or one.
    let pdf = async |uri: String| {
        raw(
            &e.app,
            Who::Staff(VIEWER),
            Method::GET,
            &format!("/api/v1/deliveries/{n}/{uri}"),
            None,
        )
        .await
    };
    for lang in ["en", "nl", "fr", "de", "es"] {
        for doc in ["packing-slips", "package-labels"] {
            let (status, headers, bytes) = pdf(format!("{doc}?lang={lang}")).await;
            assert_eq!(status, StatusCode::OK, "{doc} {lang}");
            assert_eq!(headers["content-type"], "application/pdf");
            assert!(bytes.starts_with(b"%PDF"));
        }
    }
    let (status, _, _) = pdf(format!("package-labels?size=100x50&package_id={first}")).await;
    assert_eq!(status, StatusCode::OK);
    let (status, _, _) = pdf("package-labels?size=a4".into()).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let (status, _, _) = pdf(format!("packing-slips?package_id={}", fresh_id())).await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // It ships, and then nothing about the packages changes any more.
    let (status, s) = e.ship(&note).await;
    assert_eq!(status, StatusCode::OK, "{s}");
    assert_eq!(s["package_count"], 2);
    let (status, _) = e.put(STORES, &in_second, json!({ "quantity": "1" })).await;
    assert_eq!(status, StatusCode::CONFLICT);
    let (status, _) = e
        .api(
            STORES,
            Method::DELETE,
            &format!("{packages}/{second}"),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::CONFLICT);
    let (status, _, _) = pdf("packing-slips".into()).await;
    assert_eq!(status, StatusCode::OK);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn packages_can_be_emptied_and_removed_again(db: PgPool) {
    let e = env(db).await;
    e.stock(&e.front, FRAME, "2").await;
    let note = e.note(FRAME, "2", "", "2030-03-01").await;
    let packages = format!("/deliveries/{}/packages", id(&note));
    let line = id(&note["lines"][0]);
    let p = e.created(STORES, &packages, json!({})).await;
    let package = format!("{packages}/{}", id(&p["packages"][0]));
    for quantity in ["2", "0", "1"] {
        let (status, p) = e
            .put(
                STORES,
                &format!("{package}/lines/{line}"),
                json!({ "quantity": quantity }),
            )
            .await;
        assert_eq!(status, StatusCode::OK, "{p}");
        assert_eq!(dec(&p["lines"][0]["packed"]), q(quantity));
    }
    // Another device that has not seen the last change does not overwrite it.
    let (status, err) = e
        .put(
            STORES,
            &format!("{package}/lines/{line}"),
            json!({ "quantity": "1", "expected_quantity": "0" }),
        )
        .await;
    assert_eq!(status, StatusCode::CONFLICT, "{err}");
    assert_eq!(err["code"], "package_changed", "{err}");
    let (status, p) = e
        .put(
            STORES,
            &format!("{package}/lines/{line}"),
            json!({ "quantity": "0", "expected_quantity": "1.0" }),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{p}");
    // A package keeps the lines as they are, also while it is empty.
    let (status, err) = e
        .put(
            LOGISTICS,
            &format!("/deliveries/{}", id(&note)),
            json!({ "lines": [{ "order_line_id": note["lines"][0]["order_line_id"], "quantity": "1", "location_id": e.front }] }),
        )
        .await;
    assert_eq!(status, StatusCode::CONFLICT, "{err}");
    assert_eq!(err["code"], "delivery_note_packed", "{err}");
    let (status, p) = e
        .put(
            STORES,
            &format!("{package}/lines/{line}"),
            json!({ "quantity": "2" }),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{p}");
    // A packed line does not go on a pick list.
    let (status, err) = e
        .post(
            LOGISTICS,
            "/pick-lists",
            json!({ "delivery_note_ids": [note["id"]] }),
        )
        .await;
    assert_eq!(status, StatusCode::CONFLICT, "{err}");
    let (status, p) = e.api(STORES, Method::DELETE, &package, None).await;
    assert_eq!(status, StatusCode::OK, "{p}");
    assert_eq!(p["packages"], json!([]));
    // The label of the removed package does not become that of the next one.
    let p = e.created(STORES, &packages, json!({})).await;
    assert_eq!(p["packages"][0]["position"], 2, "{p}");
    let scan = async |number: u8| {
        let code = format!("{}-P{number}", text(&note["number"]));
        let r = e.get(STORES, &format!("/inventory/scan?code={code}")).await;
        r["matches"].as_array().unwrap().len()
    };
    assert_eq!((scan(1).await, scan(2).await), (0, 1));
    let package = format!("{packages}/{}", id(&p["packages"][0]));
    let (status, p) = e.api(STORES, Method::DELETE, &package, None).await;
    assert_eq!(status, StatusCode::OK, "{p}");
    // Without packages the note ships as it always did.
    let (status, s) = e.ship(&note).await;
    assert_eq!(status, StatusCode::OK, "{s}");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn permissions_and_other_companies(db: PgPool) {
    let e = env(db).await;
    e.stock(&e.front, FRAME, "2").await;
    let note = e.note(FRAME, "2", "", "2030-03-01").await;
    let n = id(&note);
    // Planning a wave is planning deliveries; picking and packing go with shipping.
    let wave = json!({ "delivery_note_ids": [n] });
    for user in [VIEWER, SUPPORT] {
        let (status, _) = e.post(user, "/pick-lists", wave.clone()).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{user}");
    }
    let list = e.list_of(&[&note]).await;
    let confirm = format!(
        "/pick-lists/{}/lines/{}/confirm",
        id(&list),
        id(&list["lines"][0])
    );
    let close = format!("/pick-lists/{}/close", id(&list));
    let packages = format!("/deliveries/{n}/packages");
    for (uri, body) in [
        (&confirm, json!({ "quantity": "2" })),
        (&close, json!({})),
        (&packages, json!({})),
    ] {
        let (status, _) = e.post(VIEWER, uri, body).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{uri}");
    }
    for (uri, body) in [
        (&confirm, json!({ "quantity": "2" })),
        (&packages, json!({})),
    ] {
        let (status, _) = e.post(SALES, uri, body).await;
        assert_eq!(
            status,
            StatusCode::FORBIDDEN,
            "sales plans, but does not pick: {uri}"
        );
    }

    // The same requests as somebody of another company find nothing.
    sqlx::query("INSERT INTO core.companies (id, name) VALUES ($1::uuid, 'Other BV')")
        .bind(OTHER_COMPANY)
        .execute(&e.db)
        .await
        .unwrap();
    let stranger = Uuid::now_v7();
    sqlx::query("INSERT INTO core.users (id, email, display_name) VALUES ($1, 'other@example.com', 'Other')")
        .bind(stranger)
        .execute(&e.db)
        .await
        .unwrap();
    sqlx::query("INSERT INTO core.user_companies (user_id, company_id, roles, is_default) VALUES ($1, $2::uuid, '{admin}', true)")
        .bind(stranger)
        .bind(OTHER_COMPANY)
        .execute(&e.db)
        .await
        .unwrap();
    let other = "other@example.com";
    assert_eq!(e.get(other, "/pick-lists").await["total"], 0);
    assert_eq!(e.get(other, "/pick-lists/candidates").await, json!([]));
    for uri in [
        format!("/pick-lists/{}", id(&list)),
        format!("/deliveries/{n}/packing"),
        format!("/deliveries/{n}/packing-slips"),
    ] {
        let (status, v) = e.api(other, Method::GET, &uri, None).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{uri}: {v}");
    }
    for (uri, body) in [
        ("/pick-lists".to_string(), wave),
        (confirm, json!({ "quantity": "2" })),
        (close, json!({})),
        (packages, json!({})),
    ] {
        let (status, v) = e.post(other, &uri, body).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{uri}: {v}");
    }
}
