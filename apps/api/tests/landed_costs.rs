//! Landed costs (ADR 0148, phase L7): a freight or duty line of a supplier invoice spread over
//! goods receipts.

mod common;

use axum::http::{Method, StatusCode};
use chrono::Datelike;
use common::{call, dec, setup_test_environment};
use rust_decimal::Decimal;
use serde_json::{json, Value};
use sqlx::PgPool;
use uuid::Uuid;

const ADMIN: &str = "admin@example.com";
const SALES: &str = "sales@example.com";
const COMPANY: &str = "00000000-0000-7000-8000-000000000001";
const COMPANY_B: &str = "00000000-0000-7000-8000-0000000000b2";
const FRAME: &str = "00000000-0000-7000-8000-000000000307";
const BOLT: &str = "00000000-0000-7000-8000-000000000309";

const STOCK: &str = "1200";
const DIFFERENCE: &str = "5100";
const EXPENSE: &str = "6000";

fn uid() -> String {
    Uuid::now_v7().to_string()
}

fn id(v: &Value) -> String {
    v["id"].as_str().unwrap().to_string()
}

fn q(s: &str) -> Decimal {
    s.parse().unwrap()
}

struct Env {
    app: axum::Router,
    db: PgPool,
    warehouse: String,
    location: String,
}

impl Env {
    async fn new(db: PgPool, posting: bool) -> Env {
        let app = setup_test_environment(db.clone()).await;
        let mut e = Env {
            app,
            db,
            warehouse: String::new(),
            location: String::new(),
        };
        let w = e
            .ok(
                "/inventory/warehouses",
                json!({ "code": "WH1", "name": "Main" }),
            )
            .await;
        e.warehouse = id(&w);
        e.location = id(&w["locations"][0]);
        e.ok("/accounting/setup", json!({})).await;
        if posting {
            e.posting(true).await;
        }
        e
    }

    async fn req(&self, user: &str, m: Method, uri: &str, body: Value) -> (StatusCode, Value) {
        let body = (m != Method::GET).then_some(body);
        call(&self.app, user, m, &format!("/api/v1{uri}"), body).await
    }

    /// A POST by the administrator that succeeds.
    async fn ok(&self, uri: &str, body: Value) -> Value {
        let (s, v) = self.req(ADMIN, Method::POST, uri, body).await;
        assert!(s.is_success(), "{uri}: {s} {v}");
        v
    }

    /// A POST by the administrator that is refused with `status`; returns the message.
    async fn refused(&self, uri: &str, body: Value, status: StatusCode) -> String {
        let (s, v) = self.req(ADMIN, Method::POST, uri, body).await;
        assert_eq!(s, status, "{uri}: {v}");
        v.to_string()
    }

    async fn get(&self, uri: &str) -> Value {
        let (s, v) = self.req(ADMIN, Method::GET, uri, Value::Null).await;
        assert_eq!(s, StatusCode::OK, "{uri}: {v}");
        v
    }

    async fn posting(&self, on: bool) {
        let body = json!({ "mode": "export", "automatic_posting": on });
        let (s, v) = self
            .req(ADMIN, Method::PUT, "/accounting/settings", body)
            .await;
        assert_eq!(s, StatusCode::OK, "{v}");
    }

    /// Orders and receives `(product, quantity, unit price)`; returns the receipt.
    async fn received(&self, code: &str, lines: &[(&str, &str, &str)]) -> Value {
        let supplier = self
            .ok(
                "/suppliers",
                json!({ "name": code, "code": code, "country": "be" }),
            )
            .await;
        let lines: Vec<Value> = lines
            .iter()
            .map(|(p, q, u)| {
                json!({ "product_id": p, "quantity": q, "unit_price": u, "vat_rate": "21" })
            })
            .collect();
        let po = self
            .ok(
                "/purchase-orders",
                json!({ "supplier_id": id(&supplier), "lines": lines }),
            )
            .await;
        let po = self
            .ok(&format!("/purchase-orders/{}/approve", id(&po)), json!({}))
            .await;
        let lines: Vec<Value> = po["lines"]
            .as_array()
            .unwrap()
            .iter()
            .map(|l| json!({ "po_line_id": l["id"], "quantity": l["quantity"] }))
            .collect();
        self.ok(
            &format!("/purchase-orders/{}/receipts", id(&po)),
            json!({ "warehouse_id": self.warehouse, "location_id": self.location, "lines": lines }),
        )
        .await
    }

    /// An invoice of a forwarder with these lines `(description, amount)`, approved.
    async fn freight(&self, code: &str, currency: &str, lines: &[(&str, &str)]) -> Value {
        let supplier = self
            .ok(
                "/suppliers",
                json!({ "name": code, "code": code, "country": "be", "currency": currency }),
            )
            .await;
        let lines: Vec<Value> = lines
            .iter()
            .map(|(d, a)| {
                json!({ "description": d, "quantity": "1", "unit_price": a, "vat_rate": "21" })
            })
            .collect();
        let inv = self
            .ok(
                "/supplier-invoices",
                json!({ "supplier_id": id(&supplier), "invoice_number": format!("{code}-1"),
                        "invoice_date": tradocraft_core::today(), "currency": currency,
                        "lines": lines }),
            )
            .await;
        self.ok(
            &format!("/supplier-invoices/{}/approve", id(&inv)),
            json!({ "override_reason": "freight" }),
        )
        .await
    }

    async fn issue(&self, product: &str, quantity: &str) {
        self.ok(
            "/inventory/issues",
            json!({ "id": uid(), "product_id": product, "location_id": self.location,
                    "quantity": quantity }),
        )
        .await;
    }

    /// The balance of an account over every posted entry.
    async fn balance(&self, code: &str) -> Decimal {
        sqlx::query_scalar(
            "SELECT COALESCE(SUM(l.debit - l.credit), 0) FROM accounting.journal_lines l
               JOIN accounting.journal_entries j ON j.id = l.entry_id
               JOIN accounting.accounts a ON a.id = l.account_id
              WHERE j.company_id = $1::uuid AND j.status = 'posted' AND a.code = $2",
        )
        .bind(COMPANY)
        .bind(code)
        .fetch_one(&self.db)
        .await
        .unwrap()
    }

    /// Value and average cost of a product.
    async fn cost(&self, product: &str) -> (Decimal, Decimal) {
        sqlx::query_as(
            "SELECT value, average_cost FROM inventory.product_costs
              WHERE company_id = $1::uuid AND product_id = $2::uuid",
        )
        .bind(COMPANY)
        .bind(product)
        .fetch_one(&self.db)
        .await
        .unwrap()
    }

    /// The stock account equals the stock valuation, and both ledgers are sound.
    async fn check(&self) {
        let value: Decimal = sqlx::query_scalar(
            "SELECT COALESCE(SUM(value), 0) FROM inventory.product_costs WHERE company_id = $1::uuid",
        )
        .bind(COMPANY)
        .fetch_one(&self.db)
        .await
        .unwrap();
        assert_eq!(self.balance(STOCK).await, value.round_dp(2));
        let stock = self.get("/inventory/integrity").await;
        assert_eq!(stock["cost_differences"], json!([]), "{stock}");
        let ledger = self.get("/accounting/integrity").await;
        assert_eq!(ledger["ok"], true, "{ledger}");
    }
}

fn line_ids(receipt: &Value) -> Vec<String> {
    receipt["lines"]
        .as_array()
        .unwrap()
        .iter()
        .map(id)
        .collect()
}

fn spread_uri(invoice: &Value, line: usize) -> String {
    format!(
        "/supplier-invoices/{}/lines/{}/landed-cost",
        id(invoice),
        id(&invoice["lines"][line])
    )
}

fn amounts(cost: &Value, field: &str) -> Vec<Decimal> {
    let lines = cost["lines"].as_array().unwrap();
    lines.iter().map(|l| dec(&l[field])).collect()
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn freight_raises_the_average_cost_of_what_is_still_in_stock(db: PgPool) {
    let e = Env::new(db, true).await;
    // 10 frames at 30 and 100 bolts at 1: 300 and 100.
    let gr = e
        .received("GOODS", &[(FRAME, "10", "30"), (BOLT, "100", "1")])
        .await;
    e.issue(FRAME, "4").await;
    let inv = e
        .freight("FREIGHT", "EUR", &[("Sea freight", "80"), ("Duties", "10")])
        .await;
    assert_eq!(e.balance(EXPENSE).await, q("90"));
    let uri = spread_uri(&inv, 0);
    let input = json!({ "basis": "value", "goods_receipt_line_ids": line_ids(&gr) });

    // The preview says what will happen and changes nothing.
    let preview = e.ok(&format!("{uri}/preview"), input.clone()).await;
    assert_eq!(amounts(&preview, "amount"), [q("60"), q("20")]);
    assert_eq!(amounts(&preview, "in_stock"), [q("36"), q("20")]);
    assert_eq!(amounts(&preview, "price_difference"), [q("24"), q("0")]);
    assert_eq!(e.cost(FRAME).await, (q("180"), q("30")));
    let list = format!("/supplier-invoices/{}/landed-costs", id(&inv));
    assert_eq!(e.get(&list).await, json!([]));

    let made = e.ok(&uri, input.clone()).await;
    assert_eq!(amounts(&made, "in_stock"), [q("36"), q("20")]);
    assert_eq!(e.cost(FRAME).await, (q("216"), q("36")));
    assert_eq!(e.cost(BOLT).await, (q("120"), q("1.2")));
    assert_eq!(e.balance(EXPENSE).await, q("10"));
    assert_eq!(e.balance(DIFFERENCE).await, q("24"));
    e.check().await;

    // The receipt lines say what was spread over them.
    let options = e.get("/landed-costs/receipt-lines?q=goods").await;
    let options = options.as_array().unwrap();
    assert_eq!(options.len(), 2);
    assert_eq!(dec(&options[0]["landed_costs"]), q("60"));
    assert_eq!(
        e.get("/landed-costs/receipt-lines?q=%25").await,
        json!([]),
        "a wildcard is an ordinary character"
    );

    // Once per line; and the invoice stays as it is while it is spread.
    let twice = e.refused(&uri, input.clone(), StatusCode::CONFLICT).await;
    assert!(twice.contains("Sea freight"), "{twice}");
    let dispute = format!("/supplier-invoices/{}/dispute", id(&inv));
    let reason = json!({ "reason": "too much" });
    e.refused(&dispute, reason.clone(), StatusCode::CONFLICT)
        .await;
    let note = e
        .ok(
            &format!("/supplier-invoices/{}/credit-notes", id(&inv)),
            json!({ "invoice_number": "CN-1", "invoice_date": tradocraft_core::today(),
                    "lines": [{ "credited_line_id": id(&inv["lines"][0]), "quantity": "1",
                                "unit_price": "40" }] }),
        )
        .await;
    let approve_note = format!("/supplier-invoices/{}/approve", id(&note));
    e.refused(&approve_note, json!({}), StatusCode::CONFLICT)
        .await;

    // Taken back after 3 more frames left: their part of the freight stays a price difference.
    e.issue(FRAME, "3").await;
    let cancel = format!("/landed-costs/{}/cancel", id(&made));
    let back = e.ok(&cancel, json!({})).await;
    assert!(back["cancelled_at"].is_string());
    assert_eq!(e.cost(FRAME).await, (q("90"), q("30")));
    assert_eq!(e.cost(BOLT).await, (q("100"), q("1")));
    assert_eq!(e.balance(EXPENSE).await, q("90"));
    assert_eq!(e.balance(DIFFERENCE).await, q("-18"));
    e.check().await;
    e.refused(&cancel, json!({}), StatusCode::CONFLICT).await;

    // Credited by half, the other half is spread again; the one taken back stays in the list.
    e.ok(&approve_note, json!({})).await;
    let again = e
        .ok(
            &uri,
            json!({ "basis": "quantity", "goods_receipt_line_ids": line_ids(&gr) }),
        )
        .await;
    assert_eq!(dec(&again["amount"]), q("40"));
    assert_eq!(amounts(&again, "amount"), [q("3.64"), q("36.36")]);
    e.check().await;
    assert_eq!(e.get(&list).await.as_array().unwrap().len(), 2);

    // Taken back, the invoice can be disputed, edited and approved again.
    e.ok(&format!("/landed-costs/{}/cancel", id(&again)), json!({}))
        .await;
    e.ok(
        &format!("/supplier-invoices/{}/dispute", id(&note)),
        reason.clone(),
    )
    .await;
    e.ok(&dispute, reason).await;
    e.ok(
        &format!("/supplier-invoices/{}/reopen", id(&inv)),
        json!({}),
    )
    .await;
    e.check().await;
    assert_eq!(e.get(&list).await.as_array().unwrap().len(), 2);
}

/// The cost of a product names the receipt and the invoice, to who may see those.
#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_cost_of_a_product_shows_the_freight_as_one_change(db: PgPool) {
    let e = Env::new(db, true).await;
    let a = e.received("ONE", &[(FRAME, "10", "30")]).await;
    let b = e.received("TWO", &[(FRAME, "10", "30")]).await;
    e.issue(FRAME, "5").await;
    let inv = e.freight("FREIGHT", "EUR", &[("Sea freight", "40")]).await;
    let mut lines = line_ids(&a);
    lines.extend(line_ids(&b));
    let made = e
        .ok(
            &spread_uri(&inv, 0),
            json!({ "basis": "quantity", "goods_receipt_line_ids": lines }),
        )
        .await;
    let uri = format!("/inventory/products/{FRAME}/cost");
    let cost = e.get(&uri).await;
    assert_eq!(dec(&cost["average_cost"]), q("32"));
    assert_eq!(dec(&cost["value"]), q("480"));
    // Spread over two receipts, booked once.
    assert_eq!(cost["total"], 3, "{cost}");
    let freight = &cost["items"][0];
    assert_eq!(freight["reason"], "landed_cost");
    assert_eq!(freight["document_type"], "supplier_invoice");
    assert_eq!(freight["document_id"], inv["id"]);
    assert_eq!(freight["document_number"], "FREIGHT-1");
    assert_eq!(dec(&freight["quantity"]), q("0"));
    assert_eq!(dec(&freight["amount"]), q("30"));
    assert_eq!(dec(&freight["price_difference"]), q("10"));
    assert_eq!(dec(&freight["average_before"]), q("30"));
    assert_eq!(dec(&freight["average_after"]), q("32"));
    let receipt = &cost["items"][1];
    assert_eq!(receipt["reason"], "purchase_receipt");
    assert_eq!(receipt["document_type"], "purchase_order");
    assert_eq!(receipt["document_id"], b["purchase_order_id"]);
    assert_eq!(receipt["document_number"], b["number"]);

    // Taken back is a change of its own.
    e.ok(&format!("/landed-costs/{}/cancel", id(&made)), json!({}))
        .await;
    let cost = e.get(&uri).await;
    assert_eq!(cost["total"], 4);
    assert_eq!(dec(&cost["items"][0]["amount"]), q("-30"));
    assert_eq!(dec(&cost["items"][0]["average_after"]), q("30"));

    // A product manager sees costs, but neither purchasing nor finance documents they may not open.
    let user = Uuid::now_v7();
    sqlx::query("INSERT INTO core.users (id, email, display_name) VALUES ($1, 'pm@x.be', 'PM')")
        .bind(user)
        .execute(&e.db)
        .await
        .unwrap();
    sqlx::query("INSERT INTO core.user_companies (user_id, company_id, roles, is_default) VALUES ($1, $2::uuid, $3, true)")
        .bind(user)
        .bind(COMPANY)
        .bind(vec!["product_manager".to_string()])
        .execute(&e.db)
        .await
        .unwrap();
    let (s, seen) = e.req("pm@x.be", Method::GET, &uri, Value::Null).await;
    assert_eq!(s, StatusCode::OK, "{seen}");
    assert_eq!(seen["items"][0]["reason"], "landed_cost");
    assert_eq!(seen["items"][0]["document_number"], Value::Null);
    assert_eq!(seen["items"][0]["document_id"], Value::Null);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_cost_is_spread_by_weight_in_the_company_currency(db: PgPool) {
    let e = Env::new(db, true).await;
    let first = e.received("G1", &[(FRAME, "2", "30")]).await;
    let second = e.received("G2", &[(BOLT, "10", "1")]).await;
    let (s, r) = e
        .req(
            ADMIN,
            Method::POST,
            "/exchange-rates",
            json!({ "currency": "USD", "rate_date": tradocraft_core::today(), "rate": "0.5" }),
        )
        .await;
    assert!(s.is_success(), "{r}");
    let inv = e.freight("FWD", "USD", &[("Air freight", "100.01")]).await;
    let mut ids = line_ids(&first);
    ids.extend(line_ids(&second));
    let input = json!({ "basis": "weight", "goods_receipt_line_ids": ids });
    let uri = spread_uri(&inv, 0);
    sqlx::query("UPDATE products.products SET weight_g = NULL WHERE id = $1::uuid")
        .bind(BOLT)
        .execute(&e.db)
        .await
        .unwrap();
    sqlx::query("UPDATE products.products SET weight_g = 2000 WHERE id = $1::uuid")
        .bind(FRAME)
        .execute(&e.db)
        .await
        .unwrap();
    let missing = e
        .refused(&uri, input.clone(), StatusCode::UNPROCESSABLE_ENTITY)
        .await;
    assert!(missing.contains("no weight"), "{missing}");
    sqlx::query("UPDATE products.products SET weight_g = 100 WHERE id = $1::uuid")
        .bind(BOLT)
        .execute(&e.db)
        .await
        .unwrap();
    // 4 kg and 1 kg share 50.01 euro (100.01 dollar at 0.5).
    let made = e.ok(&uri, input).await;
    assert_eq!(dec(&made["amount"]), q("50.01"));
    assert_eq!(made["currency"], "EUR");
    assert_eq!(amounts(&made, "amount"), [q("40.01"), q("10")]);
    assert_eq!(e.balance(EXPENSE).await, Decimal::ZERO);
    e.check().await;
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn what_cannot_be_spread_is_refused(db: PgPool) {
    let e = Env::new(db, true).await;
    let gr = e.received("GOODS", &[(FRAME, "10", "30")]).await;
    let free = e.received("GIFT", &[(BOLT, "10", "0")]).await;
    let inv = e.freight("FREIGHT", "EUR", &[("Freight", "80")]).await;
    let uri = spread_uri(&inv, 0);
    let over = |ids: Value| json!({ "basis": "value", "goods_receipt_line_ids": ids });
    let unprocessable = StatusCode::UNPROCESSABLE_ENTITY;
    e.refused(&uri, over(json!([])), unprocessable).await;
    e.refused(&uri, over(json!([uid()])), StatusCode::NOT_FOUND)
        .await;
    let worthless = e
        .refused(&uri, over(json!(line_ids(&free))), unprocessable)
        .await;
    assert!(worthless.contains("no value"), "{worthless}");

    // A line that bills the order is in the stock value already.
    let po = e
        .get(&format!(
            "/purchase-orders/{}",
            gr["purchase_order_id"].as_str().unwrap()
        ))
        .await;
    let goods = e
        .ok(
            "/supplier-invoices",
            json!({ "purchase_order_id": po["id"], "invoice_number": "G-1",
                    "invoice_date": tradocraft_core::today() }),
        )
        .await;
    let input = over(json!(line_ids(&gr)));
    e.refused(&spread_uri(&goods, 0), input.clone(), StatusCode::CONFLICT)
        .await;
    e.ok(
        &format!("/supplier-invoices/{}/approve", id(&goods)),
        json!({}),
    )
    .await;
    e.refused(&spread_uri(&goods, 0), input.clone(), unprocessable)
        .await;

    // It needs the right to approve, also for the preview; reading is enough to see it.
    for uri in [uri.clone(), format!("{uri}/preview")] {
        let (s, _) = e.req(SALES, Method::POST, &uri, input.clone()).await;
        assert_eq!(s, StatusCode::FORBIDDEN);
    }

    // A receipt that was reversed has nothing left to carry a cost.
    let moved: Uuid = sqlx::query_scalar(
        "SELECT id FROM inventory.stock_moves WHERE reference_id = $1::uuid AND product_id = $2::uuid",
    )
    .bind(id(&free))
    .bind(BOLT)
    .fetch_one(&e.db)
    .await
    .unwrap();
    e.ok(
        &format!("/inventory/moves/{moved}/reverse"),
        json!({ "id": uid(), "reason": "sent back" }),
    )
    .await;
    let input_free = json!({ "basis": "quantity", "goods_receipt_line_ids": line_ids(&free) });
    let reversed = e.refused(&uri, input_free, StatusCode::CONFLICT).await;
    assert!(reversed.contains("reversed"), "{reversed}");
    let options = e.get("/landed-costs/receipt-lines").await;
    assert_eq!(options.as_array().unwrap().len(), 1, "{options}");

    // Another company neither sees nor changes any of it.
    let made = e.ok(&uri, input).await;
    for sql in [
        "INSERT INTO core.companies (id, name, legal_name, country_code, currency, default_language)
         VALUES ($1::uuid, 'Company B', 'Company B NV', 'BE', 'EUR', 'en') ON CONFLICT DO NOTHING",
        "INSERT INTO core.user_companies (user_id, company_id, roles)
         SELECT id, $1::uuid, ARRAY['admin'] FROM core.users WHERE email = 'admin@example.com'
         ON CONFLICT DO NOTHING",
    ] {
        sqlx::query(sql)
            .bind(COMPANY_B)
            .execute(&e.db)
            .await
            .unwrap();
    }
    for (m, uri) in [
        (
            Method::GET,
            format!("/supplier-invoices/{}/landed-costs", id(&inv)),
        ),
        (Method::POST, format!("/landed-costs/{}/cancel", id(&made))),
    ] {
        let s = as_company_b(&e, m, &uri).await;
        assert_eq!(s, StatusCode::NOT_FOUND, "{uri}");
    }
}

async fn as_company_b(e: &Env, m: Method, uri: &str) -> StatusCode {
    use tower::ServiceExt;
    let request = axum::http::Request::builder()
        .method(m)
        .uri(format!("/api/v1{uri}"))
        .header("x-dev-user", ADMIN)
        .header("x-company-id", COMPANY_B)
        .header("content-type", "application/json")
        .body(axum::body::Body::from("{}"))
        .unwrap();
    e.app.clone().oneshot(request).await.unwrap().status()
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_line_is_either_an_asset_or_a_landed_cost(db: PgPool) {
    let e = Env::new(db, true).await;
    let gr = e.received("GOODS", &[(FRAME, "10", "30")]).await;
    let inv = e
        .freight(
            "FREIGHT",
            "EUR",
            &[("Freight", "80"), ("Pallet truck", "500")],
        )
        .await;
    let accounts = e.get("/accounting/accounts").await;
    let account = |code: &str| {
        let all = accounts.as_array().unwrap();
        id(all.iter().find(|a| a["code"] == code).unwrap())
    };
    let category = e
        .ok(
            "/accounting/asset-categories",
            json!({ "name": "Machines", "asset_account_id": account("1500"),
                    "depreciation_account_id": account("1510"),
                    "expense_account_id": account("6100"), "gain_account_id": account("4970"),
                    "loss_account_id": account("6150"), "method": "straight_line",
                    "life_months": 12, "proration": "month" }),
        )
        .await;
    let input = json!({ "basis": "value", "goods_receipt_line_ids": line_ids(&gr) });
    let asset = |line: usize| {
        format!(
            "/supplier-invoices/{}/lines/{}/assets",
            id(&inv),
            id(&inv["lines"][line])
        )
    };
    let of = json!({ "category_id": id(&category) });
    e.ok(&spread_uri(&inv, 0), input.clone()).await;
    e.refused(&asset(0), of.clone(), StatusCode::CONFLICT).await;
    e.ok(&asset(1), of).await;
    e.refused(&spread_uri(&inv, 1), input, StatusCode::CONFLICT)
        .await;
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_backfill_posts_what_was_spread_while_posting_was_off(db: PgPool) {
    let e = Env::new(db, false).await;
    let gr = e.received("GOODS", &[(FRAME, "10", "30")]).await;
    let inv = e
        .freight("FREIGHT", "EUR", &[("Freight", "80"), ("Duties", "20")])
        .await;
    let input = json!({ "basis": "value", "goods_receipt_line_ids": line_ids(&gr) });
    let freight = e.ok(&spread_uri(&inv, 0), input.clone()).await;
    let duties = e.ok(&spread_uri(&inv, 1), input.clone()).await;
    assert_eq!(e.cost(FRAME).await, (q("400"), q("40")));
    // Half of the duties was issued before they were taken back.
    e.issue(FRAME, "5").await;
    e.ok(&format!("/landed-costs/{}/cancel", id(&duties)), json!({}))
        .await;
    assert_eq!(e.cost(FRAME).await, (q("190"), q("38")));
    assert_eq!(e.balance(STOCK).await, Decimal::ZERO);

    // With posting on, a line whose approval is not in the ledger waits for the backfill.
    e.posting(true).await;
    e.refused(&spread_uri(&inv, 1), input, StatusCode::CONFLICT)
        .await;
    let report = e.ok("/accounting/backfill", json!({})).await;
    let kinds = report["kinds"].as_array().unwrap();
    let landed = kinds
        .iter()
        .find(|k| k["source_type"] == "landed_cost")
        .unwrap();
    assert_eq!(landed["documents"], 2);
    assert_eq!(landed["entries"], 2);
    assert_eq!(e.balance(EXPENSE).await, q("20"));
    e.check().await;
    let again = e.ok("/accounting/backfill", json!({})).await;
    assert_eq!(again["entries"], 0, "{again}");

    // What was posted by the backfill is taken back in the ledger, also with posting off.
    e.posting(false).await;
    e.ok(&format!("/landed-costs/{}/cancel", id(&freight)), json!({}))
        .await;
    assert_eq!(e.balance(EXPENSE).await, q("100"));
    e.check().await;
}

/// The cost leaves the project of the invoice line with the expense, and returns to it.
#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_cost_leaves_the_project_of_the_line(db: PgPool) {
    let e = Env::new(db, true).await;
    let gr = e.received("GOODS", &[(FRAME, "10", "30")]).await;
    e.issue(FRAME, "10").await;
    let dimensions = e.get("/accounting/analytic-dimensions").await;
    let project = dimensions
        .as_array()
        .unwrap()
        .iter()
        .find(|d| d["code"] == "project")
        .unwrap();
    let p1 = id(&e
        .ok(
            "/accounting/analytic-accounts",
            json!({ "dimension_id": id(project), "code": "P1", "name": "P1" }),
        )
        .await);
    let supplier = e
        .ok(
            "/suppliers",
            json!({ "name": "FWD", "code": "FWD", "country": "be" }),
        )
        .await;
    let inv = e
        .ok(
            "/supplier-invoices",
            json!({ "supplier_id": id(&supplier), "invoice_number": "F-1",
                    "invoice_date": tradocraft_core::today(),
                    "lines": [{ "description": "Freight", "quantity": "1", "unit_price": "80",
                                "vat_rate": "21", "analytics": [p1] }] }),
        )
        .await;
    let inv = e
        .ok(
            &format!("/supplier-invoices/{}/approve", id(&inv)),
            json!({ "override_reason": "freight" }),
        )
        .await;
    let on_project = |code: &'static str| {
        let db = e.db.clone();
        async move {
            sqlx::query_scalar::<_, Decimal>(
                "SELECT COALESCE(SUM(l.debit - l.credit), 0) FROM accounting.journal_lines l
                   JOIN accounting.accounts a ON a.id = l.account_id
                   JOIN accounting.journal_line_analytics t ON t.line_id = l.id
                  WHERE a.code = $1",
            )
            .bind(code)
            .fetch_one(&db)
            .await
            .unwrap()
        }
    };
    assert_eq!(on_project(EXPENSE).await, q("80"));
    let made = e
        .ok(
            &spread_uri(&inv, 0),
            json!({ "basis": "value", "goods_receipt_line_ids": line_ids(&gr) }),
        )
        .await;
    // All of the goods had left: everything is a price difference, still of the project.
    assert_eq!(amounts(&made, "in_stock"), [Decimal::ZERO]);
    assert_eq!(on_project(EXPENSE).await, Decimal::ZERO);
    assert_eq!(on_project(DIFFERENCE).await, q("80"));
    e.ok(&format!("/landed-costs/{}/cancel", id(&made)), json!({}))
        .await;
    assert_eq!(on_project(EXPENSE).await, q("80"));
    assert_eq!(on_project(DIFFERENCE).await, Decimal::ZERO);
}

/// A rate changed afterwards leaves nothing behind on the expense account.
#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_changed_rate_leaves_nothing_on_the_expense_account(db: PgPool) {
    let e = Env::new(db, true).await;
    let gr = e.received("GOODS", &[(FRAME, "10", "30")]).await;
    e.ok(
        "/exchange-rates",
        json!({ "currency": "USD", "rate_date": tradocraft_core::today(), "rate": "0.5" }),
    )
    .await;
    let rate = |rate: &'static str| {
        let db = e.db.clone();
        async move {
            sqlx::query("UPDATE core.exchange_rates SET rate = $1 WHERE currency = 'USD'")
                .bind(q(rate))
                .execute(&db)
                .await
                .unwrap();
        }
    };
    let input = json!({ "basis": "value", "goods_receipt_line_ids": line_ids(&gr) });

    // Approved in the ledger at 0.5, spread with posting off: the rate of the approval counts.
    let booked = e.freight("BOOKED", "USD", &[("Freight", "100")]).await;
    e.posting(false).await;
    rate("0.6").await;
    let made = e.ok(&spread_uri(&booked, 0), input.clone()).await;
    assert_eq!(dec(&made["amount"]), q("50"));

    // Approved and spread with posting off at 0.6; the backfill books the approval at 0.7.
    let later = e.freight("LATER", "USD", &[("Freight", "100")]).await;
    let made = e.ok(&spread_uri(&later, 0), input).await;
    assert_eq!(dec(&made["amount"]), q("60"));
    rate("0.7").await;
    e.posting(true).await;
    e.ok("/accounting/backfill", json!({})).await;
    assert_eq!(e.balance(EXPENSE).await, Decimal::ZERO);
    assert_eq!(e.balance(DIFFERENCE).await, q("10"));
    e.check().await;

    // Taken back, all of it is an expense again.
    e.ok(&format!("/landed-costs/{}/cancel", id(&made)), json!({}))
        .await;
    assert_eq!(e.balance(EXPENSE).await, q("70"));
    assert_eq!(e.balance(DIFFERENCE).await, Decimal::ZERO);
    e.check().await;
}

/// What a deleted invoice left in the stock value is posted without pointing to the invoice.
#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_backfill_posts_what_a_deleted_invoice_left(db: PgPool) {
    let e = Env::new(db, false).await;
    let gr = e.received("GOODS", &[(FRAME, "10", "30")]).await;
    let inv = e.freight("FREIGHT", "EUR", &[("Freight", "80")]).await;
    let made = e
        .ok(
            &spread_uri(&inv, 0),
            json!({ "basis": "value", "goods_receipt_line_ids": line_ids(&gr) }),
        )
        .await;
    e.issue(FRAME, "5").await;
    e.ok(&format!("/landed-costs/{}/cancel", id(&made)), json!({}))
        .await;
    let invoice = format!("/supplier-invoices/{}", id(&inv));
    e.ok(&format!("{invoice}/dispute"), json!({ "reason": "wrong" }))
        .await;
    e.ok(&format!("{invoice}/reopen"), json!({})).await;
    let (s, v) = e.req(ADMIN, Method::DELETE, &invoice, json!({})).await;
    assert_eq!(s, StatusCode::NO_CONTENT, "{v}");
    e.posting(true).await;
    let report = e.ok("/accounting/backfill", json!({})).await.to_string();
    assert!(report.contains("deleted_landed_cost"), "{report}");
    e.check().await;
    let again = e.ok("/accounting/backfill", json!({})).await;
    assert_eq!(again["entries"], 0, "{again}");
}

/// A credit note at another rate leaves nothing behind on the expense account, and cannot be
/// disputed while the line it credits is spread.
#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_credit_note_at_another_rate_leaves_nothing_on_the_expense_account(db: PgPool) {
    let e = Env::new(db, true).await;
    let gr = e.received("GOODS", &[(FRAME, "10", "30")]).await;
    let today = tradocraft_core::today();
    let yesterday = today - chrono::Days::new(1);
    // The setup makes the fiscal year of today only.
    if yesterday.year() != today.year() {
        let start = json!({ "start_date": format!("{}-01-01", yesterday.year()) });
        e.ok("/accounting/fiscal-years", start).await;
    }
    for (day, rate) in [(yesterday, "0.7"), (today, "0.5")] {
        e.ok(
            "/exchange-rates",
            json!({ "currency": "USD", "rate_date": day, "rate": rate }),
        )
        .await;
    }
    let inv = e.freight("FREIGHT", "USD", &[("Freight", "100")]).await;
    let note = e
        .ok(
            &format!("/supplier-invoices/{}/credit-notes", id(&inv)),
            json!({ "invoice_number": "CN-1", "invoice_date": yesterday,
                    "lines": [{ "credited_line_id": id(&inv["lines"][0]), "quantity": "1",
                                "unit_price": "20" }] }),
        )
        .await;
    let note = format!("/supplier-invoices/{}", id(&note));
    e.ok(&format!("{note}/approve"), json!({})).await;
    // 100 at 0.5 less 20 at 0.7.
    assert_eq!(e.balance(EXPENSE).await, q("36"));

    let input = json!({ "basis": "value", "goods_receipt_line_ids": line_ids(&gr) });
    let made = e.ok(&spread_uri(&inv, 0), input.clone()).await;
    assert_eq!(dec(&made["amount"]), q("40"));
    assert_eq!(e.balance(EXPENSE).await, Decimal::ZERO);
    assert_eq!(e.balance(DIFFERENCE).await, q("-4"));
    e.check().await;

    let reason = json!({ "reason": "wrong" });
    let dispute = format!("{note}/dispute");
    let why = e
        .refused(&dispute, reason.clone(), StatusCode::CONFLICT)
        .await;
    assert!(why.contains("Freight"), "{why}");
    e.ok(&format!("/landed-costs/{}/cancel", id(&made)), json!({}))
        .await;
    assert_eq!(e.balance(EXPENSE).await, q("36"));
    assert_eq!(e.balance(DIFFERENCE).await, Decimal::ZERO);
    e.ok(&dispute, reason).await;
    assert_eq!(e.balance(EXPENSE).await, q("50"));
    e.check().await;

    // Without posting the credit note, the line cannot be spread with posting on.
    e.posting(false).await;
    e.ok(&format!("{note}/reopen"), json!({})).await;
    e.ok(&format!("{note}/approve"), json!({})).await;
    e.posting(true).await;
    let why = e
        .refused(&spread_uri(&inv, 0), input.clone(), StatusCode::CONFLICT)
        .await;
    assert!(why.contains("credit note"), "{why}");

    // Spread with posting off, the backfill books the credit note first.
    e.posting(false).await;
    e.ok(&spread_uri(&inv, 0), input).await;
    e.posting(true).await;
    e.ok("/accounting/backfill", json!({})).await;
    assert_eq!(e.balance(EXPENSE).await, Decimal::ZERO);
    assert_eq!(e.balance(DIFFERENCE).await, q("-4"));
    e.check().await;
}

impl Env {
    /// A credit note for `price` on the first line of an invoice, approved; returns its number.
    async fn credited(&self, invoice: &Value, number: &str, price: &str) -> String {
        let note = self
            .ok(
                &format!("/supplier-invoices/{}/credit-notes", id(invoice)),
                json!({ "invoice_number": number, "invoice_date": tradocraft_core::today(),
                        "lines": [{ "credited_line_id": id(&invoice["lines"][0]),
                                    "quantity": "1", "unit_price": price }] }),
            )
            .await;
        self.ok(
            &format!("/supplier-invoices/{}/approve", id(&note)),
            json!({}),
        )
        .await;
        note["number"].as_str().unwrap().to_string()
    }
}

/// A credit note of nothing has no entry; that does not hold the line back.
#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_credit_note_of_nothing_does_not_block(db: PgPool) {
    let e = Env::new(db, true).await;
    let gr = e.received("GOODS", &[(FRAME, "10", "30")]).await;
    let input = json!({ "basis": "value", "goods_receipt_line_ids": line_ids(&gr) });
    let inv = e.freight("ON", "EUR", &[("Freight", "80")]).await;
    e.credited(&inv, "CN-1", "0").await;
    e.ok(&spread_uri(&inv, 0), input.clone()).await;
    assert_eq!(e.balance(EXPENSE).await, Decimal::ZERO);

    e.posting(false).await;
    let inv = e.freight("OFF", "EUR", &[("Freight", "20")]).await;
    e.credited(&inv, "CN-2", "0").await;
    e.ok(&spread_uri(&inv, 0), input).await;
    e.posting(true).await;
    let report = e.ok("/accounting/backfill", json!({})).await;
    assert_eq!(report["blocked"], json!([]));
    assert_eq!(e.balance(EXPENSE).await, Decimal::ZERO);
    e.check().await;
}

/// A credit note booked on another account than its invoice, and an approval that was reversed by
/// hand: the line is refused, and the backfill names what it leaves out.
#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_backfill_names_what_it_cannot_post(db: PgPool) {
    let e = Env::new(db, true).await;
    let gr = e.received("GOODS", &[(FRAME, "10", "30")]).await;
    let input = json!({ "basis": "value", "goods_receipt_line_ids": line_ids(&gr) });
    let expense_is = |code: &'static str| {
        let db = e.db.clone();
        async move {
            let done = sqlx::query(
                "UPDATE accounting.account_mappings m SET account_id = a.id
                   FROM accounting.accounts a
                  WHERE m.company_id = $1::uuid AND m.role = 'purchase_expense'
                    AND a.company_id = m.company_id AND a.code = $2",
            )
            .bind(COMPANY)
            .bind(code)
            .execute(&db)
            .await
            .unwrap();
            assert_eq!(done.rows_affected(), 1);
        }
    };
    let moved = e.freight("MOVED", "EUR", &[("Sea freight", "80")]).await;
    expense_is(DIFFERENCE).await;
    let note = e.credited(&moved, "CN-1", "20").await;
    expense_is(EXPENSE).await;
    let why = e
        .refused(&spread_uri(&moved, 0), input.clone(), StatusCode::CONFLICT)
        .await;
    assert!(why.contains(&note), "{why}");

    let reversed = e.freight("REVERSED", "EUR", &[("Duties", "10")]).await;
    let entry: Uuid =
        sqlx::query_scalar("SELECT id FROM accounting.journal_entries WHERE source_id = $1::uuid")
            .bind(id(&reversed))
            .fetch_one(&e.db)
            .await
            .unwrap();
    e.ok(&format!("/accounting/entries/{entry}/reverse"), json!({}))
        .await;

    e.posting(false).await;
    let first = e.ok(&spread_uri(&moved, 0), input.clone()).await;
    let second = e.ok(&spread_uri(&reversed, 0), input).await;
    e.posting(true).await;
    let report = e
        .ok("/accounting/backfill", json!({ "dry_run": true }))
        .await;
    assert_eq!(report["kinds"], json!([]));
    assert_eq!(
        report["blocked"],
        json!([
            { "id": id(&first), "source_type": "landed_cost", "label": "Sea freight", "blocked_by": note },
            { "id": id(&second), "source_type": "landed_cost", "label": "Duties", "blocked_by": reversed["number"] },
        ])
    );
}

/// A receipt whose reversal is not committed yet is waited for, and then refused.
#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_receipt_that_is_being_reversed_is_refused(db: PgPool) {
    let e = Env::new(db, true).await;
    let gr = e.received("GOODS", &[(FRAME, "10", "30")]).await;
    let inv = e.freight("FREIGHT", "EUR", &[("Freight", "80")]).await;
    let uri = spread_uri(&inv, 0);
    let input = json!({ "basis": "value", "goods_receipt_line_ids": line_ids(&gr) });

    let mut reversal = e.db.begin().await.unwrap();
    sqlx::query("SELECT 1 FROM inventory.product_costs WHERE product_id = $1::uuid FOR UPDATE")
        .bind(FRAME)
        .execute(&mut *reversal)
        .await
        .unwrap();
    let moved = sqlx::query(
        "INSERT INTO inventory.stock_moves
                (id, company_id, product_id, quantity, from_location_id, to_location_id, kind,
                 reason, unit_cost, currency, reversed_of, created_by)
         SELECT gen_random_uuid(), company_id, product_id, quantity, to_location_id,
                from_location_id, kind, 'reversal', unit_cost, currency, id, created_by
           FROM inventory.stock_moves
          WHERE reference_type = 'goods_receipt' AND reference_id = $1::uuid",
    )
    .bind(id(&gr))
    .execute(&mut *reversal)
    .await
    .unwrap();
    assert_eq!(moved.rows_affected(), 1);

    let commit = async {
        // Until the spread waits for the reversal.
        for _ in 0..200 {
            let waiting: bool = sqlx::query_scalar(
                "SELECT EXISTS (SELECT 1 FROM pg_stat_activity
                                 WHERE datname = current_database() AND wait_event_type = 'Lock')",
            )
            .fetch_one(&e.db)
            .await
            .unwrap();
            if waiting {
                reversal.commit().await.unwrap();
                return;
            }
            tokio::time::sleep(std::time::Duration::from_millis(25)).await;
        }
        panic!("the spread did not wait for the reversal");
    };
    let (why, ()) = tokio::join!(e.refused(&uri, input, StatusCode::CONFLICT), commit);
    assert!(why.contains("was reversed"), "{why}");
}

/// Another line on the same account does not hide that the line was booked elsewhere, on the
/// credit note or on the invoice.
#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn another_line_on_the_account_hides_nothing(db: PgPool) {
    let e = Env::new(db, true).await;
    let gr = e.received("GOODS", &[(FRAME, "10", "30")]).await;
    let input = json!({ "basis": "value", "goods_receipt_line_ids": line_ids(&gr) });
    // The purchases of the frame go to another account, or again to that of the company.
    let apart = |on: bool| {
        let db = e.db.clone();
        async move {
            let sql = if on {
                "INSERT INTO accounting.account_mappings (id, company_id, role, product_id, account_id)
                 SELECT gen_random_uuid(), company_id, 'purchase_expense', $2::uuid, id
                   FROM accounting.accounts WHERE company_id = $1::uuid AND code = $3"
            } else {
                "DELETE FROM accounting.account_mappings
                  WHERE company_id = $1::uuid AND product_id = $2::uuid AND $3 <> ''"
            };
            let done = sqlx::query(sql)
                .bind(COMPANY)
                .bind(FRAME)
                .bind(DIFFERENCE)
                .execute(&db)
                .await
                .unwrap();
            assert_eq!(done.rows_affected(), 1);
        }
    };
    let supplier = e
        .ok(
            "/suppliers",
            json!({ "name": "Forwarder", "code": "FWD", "country": "be" }),
        )
        .await;
    let invoice = |number: &'static str| {
        let body = json!({
            "supplier_id": id(&supplier), "invoice_number": number,
            "invoice_date": tradocraft_core::today(),
            "lines": [
                { "product_id": FRAME, "description": "Freight of the frames", "quantity": "1",
                  "unit_price": "80", "vat_rate": "21" },
                { "description": "Duties", "quantity": "1", "unit_price": "50", "vat_rate": "21" },
            ],
        });
        let e = &e;
        async move {
            let inv = e.ok("/supplier-invoices", body).await;
            let uri = format!("/supplier-invoices/{}/approve", id(&inv));
            e.ok(&uri, json!({ "override_reason": "freight" })).await
        }
    };

    // The credit note of both lines is booked while the first has its own account.
    let inv = invoice("F-1").await;
    e.ok(&format!("{}/preview", spread_uri(&inv, 0)), input.clone())
        .await;
    apart(true).await;
    let note = e
        .ok(
            &format!("/supplier-invoices/{}/credit-notes", id(&inv)),
            json!({ "invoice_number": "CN-1", "invoice_date": tradocraft_core::today(),
                    "lines": [
                        { "credited_line_id": id(&inv["lines"][0]), "quantity": "1", "unit_price": "20" },
                        { "credited_line_id": id(&inv["lines"][1]), "quantity": "1", "unit_price": "10" },
                    ] }),
        )
        .await;
    e.ok(
        &format!("/supplier-invoices/{}/approve", id(&note)),
        json!({}),
    )
    .await;
    apart(false).await;
    let why = e
        .refused(&spread_uri(&inv, 0), input.clone(), StatusCode::CONFLICT)
        .await;
    assert!(why.contains(note["number"].as_str().unwrap()), "{why}");

    // Swapped accounts do not hide it either: the other line, credited as much, is on the account
    // the first has now.
    let note = |inv: &Value, number: &str, price: &str| {
        json!({ "invoice_number": number, "invoice_date": tradocraft_core::today(),
                "lines": [
                    { "credited_line_id": id(&inv["lines"][0]), "quantity": "1", "unit_price": price },
                    { "credited_line_id": id(&inv["lines"][1]), "quantity": "1", "unit_price": price },
                ] })
    };
    let company_is = |code: &'static str| {
        let db = e.db.clone();
        async move {
            sqlx::query(
                "UPDATE accounting.account_mappings m SET account_id = a.id
                   FROM accounting.accounts a
                  WHERE m.company_id = $1::uuid AND m.role = 'purchase_expense'
                    AND m.product_id IS NULL AND a.company_id = m.company_id AND a.code = $2",
            )
            .bind(COMPANY)
            .bind(code)
            .execute(&db)
            .await
            .unwrap();
        }
    };
    let inv = invoice("F-2").await;
    apart(true).await;
    let made = e
        .ok(
            &format!("/supplier-invoices/{}/credit-notes", id(&inv)),
            note(&inv, "CN-2", "20"),
        )
        .await;
    e.ok(
        &format!("/supplier-invoices/{}/approve", id(&made)),
        json!({}),
    )
    .await;
    // Now the frame is on the account of the company, and the rest on the other.
    apart(false).await;
    sqlx::query(
        "INSERT INTO accounting.account_mappings (id, company_id, role, product_id, account_id)
         SELECT gen_random_uuid(), company_id, 'purchase_expense', $2::uuid, id
           FROM accounting.accounts WHERE company_id = $1::uuid AND code = $3",
    )
    .bind(COMPANY)
    .bind(FRAME)
    .bind(EXPENSE)
    .execute(&e.db)
    .await
    .unwrap();
    company_is(DIFFERENCE).await;
    let why = e
        .refused(&spread_uri(&inv, 0), input.clone(), StatusCode::CONFLICT)
        .await;
    assert!(why.contains(made["number"].as_str().unwrap()), "{why}");
    company_is(EXPENSE).await;
    apart(false).await;

    // An invoice whose line was booked elsewhere is taken off the account it was booked on.
    apart(true).await;
    let inv = invoice("F-3").await;
    apart(false).await;
    let (expense, difference) = (e.balance(EXPENSE).await, e.balance(DIFFERENCE).await);
    let uri = spread_uri(&inv, 0);
    let made = e.ok(&uri, input.clone()).await;
    assert_eq!(e.balance(EXPENSE).await, expense);
    assert_eq!(e.balance(DIFFERENCE).await, difference - q("80"));
    e.ok(&format!("/landed-costs/{}/cancel", id(&made)), json!({}))
        .await;

    // One booked before the account was kept is refused, because it cannot be told.
    sqlx::query("UPDATE finance.supplier_invoice_lines SET expense_account_id = NULL")
        .execute(&e.db)
        .await
        .unwrap();
    let why = e.refused(&uri, input.clone(), StatusCode::CONFLICT).await;
    assert!(why.contains("changed"), "{why}");
    // Spread before the mapping changed, it does not hold up the backfill, which names it.
    e.posting(false).await;
    apart(true).await;
    let made = e.ok(&uri, input).await;
    apart(false).await;
    e.posting(true).await;
    let report = e.ok("/accounting/backfill", json!({})).await;
    assert_eq!(
        report["blocked"],
        json!([{ "id": id(&made), "source_type": "landed_cost",
                 "label": made["description"], "blocked_by": inv["number"] }])
    );

    // A dispute forgets the account.
    let inv = invoice("F-4").await;
    let kept = || async {
        sqlx::query_scalar::<_, i64>(
            "SELECT count(expense_account_id) FROM finance.supplier_invoice_lines
              WHERE invoice_id = $1::uuid",
        )
        .bind(id(&inv))
        .fetch_one(&e.db)
        .await
        .unwrap()
    };
    assert_eq!(kept().await, 2);
    e.ok(
        &format!("/supplier-invoices/{}/dispute", id(&inv)),
        json!({ "reason": "wrong" }),
    )
    .await;
    assert_eq!(kept().await, 0);
}
