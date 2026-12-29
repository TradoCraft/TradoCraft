//! Automatic posting (ADR 0123, phase L2): the account and tax mappings, switching automatic
//! posting on, and customer invoices and credit notes posting to the ledger in their own
//! transaction.

mod common;

use axum::http::{Method, StatusCode};
use common::{call, dec, raw, setup_test_environment, typst_available, Who};
use rust_decimal::Decimal;
use serde_json::{json, Value};
use sqlx::PgPool;
use uuid::Uuid;

const ADMIN: &str = "admin@example.com";
const SALES: &str = "sales@example.com";
const STORES: &str = "stores@example.com";
const COMPANY: &str = "00000000-0000-7000-8000-000000000001";
const ALPHA: &str = "00000000-0000-7000-8000-000000000401";
const FRAME: &str = "00000000-0000-7000-8000-000000000307"; // 21% VAT

fn uid() -> String {
    Uuid::now_v7().to_string()
}

fn id(v: &Value) -> String {
    v["id"].as_str().unwrap().to_string()
}

async fn req(
    app: &axum::Router,
    user: &str,
    m: Method,
    uri: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    call(app, user, m, &format!("/api/v1{uri}"), body).await
}

async fn get(app: &axum::Router, user: &str, uri: &str) -> (StatusCode, Value) {
    req(app, user, Method::GET, uri, None).await
}

async fn post(app: &axum::Router, user: &str, uri: &str, body: Value) -> (StatusCode, Value) {
    req(app, user, Method::POST, uri, Some(body)).await
}

async fn put(app: &axum::Router, user: &str, uri: &str, body: Value) -> (StatusCode, Value) {
    req(app, user, Method::PUT, uri, Some(body)).await
}

async fn delete(app: &axum::Router, user: &str, uri: &str) -> (StatusCode, Value) {
    req(app, user, Method::DELETE, uri, None).await
}

struct Env {
    app: axum::Router,
    db: PgPool,
    main: String,
}

impl Env {
    async fn new(db: PgPool) -> Env {
        let app = setup_test_environment(db.clone()).await;
        let uid = Uuid::now_v7();
        sqlx::query("INSERT INTO core.users (id, email, display_name) VALUES ($1, $2, $2)")
            .bind(uid)
            .bind(STORES)
            .execute(&db)
            .await
            .unwrap();
        sqlx::query("INSERT INTO core.user_companies (user_id, company_id, roles, is_default) VALUES ($1, $2::uuid, '{warehouse}', true)")
            .bind(uid)
            .bind(COMPANY)
            .execute(&db)
            .await
            .unwrap();
        let (s, w) = post(
            &app,
            ADMIN,
            "/inventory/warehouses",
            json!({ "code": "WH1", "name": "Main warehouse" }),
        )
        .await;
        assert_eq!(s, StatusCode::CREATED, "{w}");
        sqlx::query("UPDATE products.products SET included_in_turnover = true WHERE id = $1::uuid")
            .bind(FRAME)
            .execute(&db)
            .await
            .unwrap();
        let (s, done) = post(&app, ADMIN, "/accounting/setup", json!({})).await;
        assert_eq!(s, StatusCode::OK, "{done}");
        Env {
            app,
            db,
            main: w["locations"][0]["id"].as_str().unwrap().into(),
        }
    }

    async fn automatic_posting(&self, on: bool) -> (StatusCode, Value) {
        put(
            &self.app,
            ADMIN,
            "/accounting/settings",
            json!({ "mode": "export", "automatic_posting": on }),
        )
        .await
    }

    async fn journal(&self, code: &str) -> String {
        sqlx::query_scalar::<_, Uuid>(
            "SELECT id FROM accounting.journals WHERE company_id = $1::uuid AND code = $2",
        )
        .bind(COMPANY)
        .bind(code)
        .fetch_one(&self.db)
        .await
        .unwrap()
        .to_string()
    }

    async fn account(&self, code: &str) -> String {
        sqlx::query_scalar::<_, Uuid>(
            "SELECT id FROM accounting.accounts WHERE company_id = $1::uuid AND code = $2",
        )
        .bind(COMPANY)
        .bind(code)
        .fetch_one(&self.db)
        .await
        .unwrap()
        .to_string()
    }

    /// A shipped delivery of `quantity` frames to Alpha; returns the note.
    async fn shipped(&self, quantity: &str) -> Value {
        self.shipped_to(ALPHA, "domestic", quantity).await
    }

    async fn shipped_to(&self, customer: &str, regime: &str, quantity: &str) -> Value {
        let (s, m) = post(
            &self.app,
            STORES,
            "/inventory/receipts",
            json!({ "id": uid(), "product_id": FRAME, "quantity": quantity, "location_id": self.main }),
        )
        .await;
        assert_eq!(s, StatusCode::CREATED, "{m}");
        let (s, qn) = post(
            &self.app,
            SALES,
            "/quotations",
            json!({ "customer_id": customer, "vat_regime_override": regime,
                    "lines": [{ "product_id": FRAME, "quantity": quantity }] }),
        )
        .await;
        assert_eq!(s, StatusCode::CREATED, "{qn}");
        let qid = id(&qn);
        post(
            &self.app,
            SALES,
            &format!("/quotations/{qid}/send"),
            json!({}),
        )
        .await;
        let (s, o) = post(
            &self.app,
            SALES,
            &format!("/quotations/{qid}/convert"),
            json!({ "customer_reference": "PO" }),
        )
        .await;
        assert_eq!(s, StatusCode::CREATED, "{o}");
        let order = id(&o["order"]);
        let line = id(&o["lines"][0]);
        for step in ["send", "confirm"] {
            let (s, r) = post(
                &self.app,
                SALES,
                &format!("/orders/{order}/{step}"),
                json!({}),
            )
            .await;
            assert_eq!(s, StatusCode::OK, "{r}");
        }
        let (s, r) = put(
            &self.app,
            STORES,
            &format!("/inventory/order-lines/{line}/reservation"),
            json!({ "quantity": quantity }),
        )
        .await;
        assert_eq!(s, StatusCode::OK, "{r}");
        let (s, note) = post(
            &self.app,
            ADMIN,
            &format!("/orders/{order}/deliveries"),
            json!({}),
        )
        .await;
        assert_eq!(s, StatusCode::CREATED, "{note}");
        let (s, shipped) = post(
            &self.app,
            STORES,
            &format!("/deliveries/{}/ship", id(&note)),
            json!({}),
        )
        .await;
        assert_eq!(s, StatusCode::OK, "{shipped}");
        shipped
    }

    async fn invoice_draft(&self, note: &Value, quantity: &str) -> Value {
        let (s, draft) = post(
            &self.app,
            ADMIN,
            "/customer-invoices",
            json!({
                "request_id": uid(),
                "delivery_note_id": id(note),
                "document_date": tradocraft_core::today(),
                "lines": [{ "delivery_line_id": id(&note["lines"][0]), "quantity": quantity }]
            }),
        )
        .await;
        assert_eq!(s, StatusCode::OK, "{draft}");
        draft
    }

    async fn post_document(&self, draft: &Value) -> (StatusCode, Value) {
        post(
            &self.app,
            ADMIN,
            &format!("/customer-invoices/{}/post", id(&draft["document"])),
            json!({}),
        )
        .await
    }

    /// The entry posted for a source, if any.
    async fn entry_of(&self, kind: &str, source: &str) -> Option<Value> {
        let entry: Option<Uuid> = sqlx::query_scalar(
            "SELECT id FROM accounting.journal_entries
              WHERE company_id = $1::uuid AND source_type = $2 AND source_id = $3::uuid",
        )
        .bind(COMPANY)
        .bind(kind)
        .bind(source)
        .fetch_optional(&self.db)
        .await
        .unwrap();
        let entry = entry?;
        let (s, e) = get(&self.app, ADMIN, &format!("/accounting/entries/{entry}")).await;
        assert_eq!(s, StatusCode::OK, "{e}");
        Some(e)
    }

    async fn entries(&self) -> i64 {
        sqlx::query_scalar(
            "SELECT count(*) FROM accounting.journal_entries WHERE company_id = $1::uuid",
        )
        .bind(COMPANY)
        .fetch_one(&self.db)
        .await
        .unwrap()
    }
}

/// (debit, credit) of the entry's lines on an account.
fn on(entry: &Value, account: &str) -> (Decimal, Decimal) {
    entry["lines"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|l| l["account_id"] == account)
        .fold((Decimal::ZERO, Decimal::ZERO), |(d, c), l| {
            (d + dec(&l["debit"]), c + dec(&l["credit"]))
        })
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn setup_maps_every_role_and_the_vat_rates_of_the_country(db: PgPool) {
    let e = Env::new(db).await;
    let (_, roles) = get(&e.app, ADMIN, "/accounting/posting-roles").await;
    let (_, mappings) = get(&e.app, ADMIN, "/accounting/account-mappings").await;
    assert_eq!(
        mappings.as_array().unwrap().len(),
        roles.as_array().unwrap().len()
    );
    let sales = mappings
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["role"] == "sales_goods")
        .unwrap();
    assert_eq!(sales["account_code"], "4000");
    let (_, taxes) = get(&e.app, ADMIN, "/accounting/tax-mappings").await;
    let taxes = taxes.as_array().unwrap();
    let standard = taxes
        .iter()
        .find(|t| {
            t["direction"] == "sales"
                && t["vat_regime"] == "domestic"
                && dec(&t["vat_rate"]) == Decimal::from(21)
        })
        .expect("the Belgian standard rate");
    assert_eq!(standard["account_id"], e.account("2100").await.as_str());
    let intra = taxes
        .iter()
        .find(|t| t["direction"] == "purchase" && t["vat_regime"] == "intra_eu")
        .unwrap();
    assert!(intra["account_id"].is_null());
    assert!(dec(&intra["vat_rate"]).is_zero());
    // Running the setup again adds nothing.
    let (_, again) = post(&e.app, ADMIN, "/accounting/setup", json!({})).await;
    assert_eq!(again["mappings_created"], 0);
    assert_eq!(again["tax_mappings_created"], 0);

    // Automatic posting needs every role; a company mapping cannot go while it is on.
    let cogs = mappings
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["role"] == "cost_of_goods_sold")
        .unwrap();
    let (s, _) = delete(
        &e.app,
        ADMIN,
        &format!("/accounting/account-mappings/{}", id(cogs)),
    )
    .await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    let (s, refused) = e.automatic_posting(true).await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{refused}");
    assert!(
        refused["message"]
            .as_str()
            .unwrap()
            .contains("cost_of_goods_sold"),
        "{refused}"
    );
    let (s, m) = post(
        &e.app,
        ADMIN,
        "/accounting/account-mappings",
        json!({ "role": "cost_of_goods_sold", "account_id": e.account("5000").await }),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{m}");
    let (s, on) = e.automatic_posting(true).await;
    assert_eq!(s, StatusCode::OK, "{on}");
    assert_eq!(on["automatic_posting"], true);
    // A settings change that leaves the flag out keeps it; the lock date can come as a
    // date and time, as the app sends it.
    let (s, kept) = put(
        &e.app,
        ADMIN,
        "/accounting/settings",
        json!({ "mode": "export", "lock_date": "2020-01-31T00:00:00.000" }),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{kept}");
    assert_eq!(kept["automatic_posting"], true);
    assert_eq!(kept["lock_date"], "2020-01-31");
    // Only what is sent changes: the switch alone keeps the mode and lock date, and a null
    // lock date clears it.
    let (s, switched) = put(
        &e.app,
        ADMIN,
        "/accounting/settings",
        json!({ "automatic_posting": false }),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{switched}");
    assert_eq!(switched["automatic_posting"], false);
    assert_eq!(switched["mode"], kept["mode"]);
    assert_eq!(switched["lock_date"], "2020-01-31");
    let (s, cleared) = put(
        &e.app,
        ADMIN,
        "/accounting/settings",
        json!({ "lock_date": null, "automatic_posting": true }),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{cleared}");
    assert_eq!(cleared["lock_date"], Value::Null);
    assert_eq!(cleared["mode"], kept["mode"]);
    let (s, refused) = delete(
        &e.app,
        ADMIN,
        &format!("/accounting/account-mappings/{}", id(&m)),
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT, "{refused}");

    // Receivables have one account for the company; a regime without VAT has rate 0.
    let (s, r) = post(
        &e.app,
        ADMIN,
        "/accounting/account-mappings",
        json!({ "role": "receivable", "product_id": FRAME, "account_id": e.account("1100").await }),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{r}");
    let (s, r) = post(
        &e.app,
        ADMIN,
        "/accounting/tax-mappings",
        json!({ "direction": "sales", "vat_regime": "intra_eu", "vat_rate": "21" }),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{r}");
    // Configuration is for the administrator.
    let (s, _) = post(
        &e.app,
        SALES,
        "/accounting/account-mappings",
        json!({ "role": "scrap", "product_id": FRAME, "account_id": e.account("5200").await }),
    )
    .await;
    assert_eq!(s, StatusCode::FORBIDDEN);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn an_invoice_and_its_credit_note_post_to_the_ledger_with_the_document(db: PgPool) {
    let e = Env::new(db).await;
    // Nothing posts while automatic posting is off.
    let note = e.shipped("3").await;
    let draft = e.invoice_draft(&note, "1").await;
    let (s, unposted) = e.post_document(&draft).await;
    assert_eq!(s, StatusCode::OK, "{unposted}");
    assert_eq!(e.entries().await, 0);

    let (s, _) = e.automatic_posting(true).await;
    assert_eq!(s, StatusCode::OK);
    let draft = e.invoice_draft(&note, "2").await;
    let (s, invoice) = e.post_document(&draft).await;
    assert_eq!(s, StatusCode::OK, "{invoice}");
    let doc = &invoice["document"];
    let entry = e
        .entry_of("customer_invoice", &id(doc))
        .await
        .expect("the invoice's entry");
    assert_eq!(entry["status"], "posted");
    assert_eq!(entry["journal_code"], "SAL");
    assert_eq!(entry["reference"], doc["number"]);
    assert_eq!(entry["entry_date"], doc["document_date"]);
    let (net, vat, gross) = (
        dec(&doc["net_total"]),
        dec(&doc["vat_total"]),
        dec(&doc["gross_total"]),
    );
    assert!(vat > Decimal::ZERO);
    assert_eq!(on(&entry, &e.account("1100").await), (gross, Decimal::ZERO));
    assert_eq!(on(&entry, &e.account("4000").await), (Decimal::ZERO, net));
    assert_eq!(on(&entry, &e.account("2100").await), (Decimal::ZERO, vat));
    let receivable = entry["lines"]
        .as_array()
        .unwrap()
        .iter()
        .find(|l| l["account_code"] == "1100")
        .unwrap();
    assert_eq!(receivable["partner_type"], "customer");
    assert_eq!(receivable["partner_id"], ALPHA);
    assert_eq!(receivable["due_date"], doc["due_date"]);
    // Posting the invoice again changes nothing.
    let before = e.entries().await;
    let (s, _) = e.post_document(&draft).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(e.entries().await, before);

    // The credit note takes back one frame.
    let (s, credit) = post(
        &e.app,
        ADMIN,
        "/customer-invoices/credits",
        json!({
            "invoice_id": id(doc),
            "document_date": tradocraft_core::today(),
            "reason": "One returned",
            "lines": [{ "invoice_line_id": id(&invoice["lines"][0]), "quantity": "1" }]
        }),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{credit}");
    let (s, credit) = e.post_document(&credit).await;
    assert_eq!(s, StatusCode::OK, "{credit}");
    let cdoc = &credit["document"];
    let centry = e
        .entry_of("customer_credit_note", &id(cdoc))
        .await
        .expect("the credit note's entry");
    assert_eq!(
        on(&centry, &e.account("1100").await),
        (Decimal::ZERO, dec(&cdoc["gross_total"]))
    );
    assert_eq!(
        on(&centry, &e.account("4000").await),
        (dec(&cdoc["net_total"]), Decimal::ZERO)
    );
    assert_eq!(
        on(&centry, &e.account("2100").await),
        (dec(&cdoc["vat_total"]), Decimal::ZERO)
    );
    // The credit note settles the invoice it credits as far as it goes (ADR 0135).
    assert_eq!(cdoc["payment_state"], "paid", "{cdoc}");
    assert_eq!(dec(&cdoc["amount_due"]), Decimal::ZERO);
    let (s, inv) = get(&e.app, ADMIN, &format!("/customer-invoices/{}", id(doc))).await;
    assert_eq!(s, StatusCode::OK, "{inv}");
    assert_eq!(inv["document"]["payment_state"], "partial", "{inv}");
    assert_eq!(
        dec(&inv["document"]["amount_due"]),
        gross - dec(&cdoc["gross_total"])
    );
    let (s, partial) = get(&e.app, ADMIN, "/customer-invoices?payment_state=partial").await;
    assert_eq!(s, StatusCode::OK, "{partial}");
    let ids: Vec<String> = partial.as_array().unwrap().iter().map(id).collect();
    assert_eq!(ids, vec![id(doc)]);
    // The invoice posted while automatic posting was off is not in the ledger.
    let (_, unposted) = get(
        &e.app,
        ADMIN,
        &format!("/customer-invoices/{}", id(&unposted["document"])),
    )
    .await;
    assert_eq!(unposted["document"]["payment_state"], Value::Null);
    let (s, integrity) = get(&e.app, ADMIN, "/accounting/integrity").await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(integrity["ok"], true, "{integrity}");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_product_mapping_wins_and_a_missing_mapping_keeps_the_invoice_a_draft(db: PgPool) {
    let e = Env::new(db).await;
    let (s, _) = e.automatic_posting(true).await;
    assert_eq!(s, StatusCode::OK);
    let note = e.shipped("2").await;

    // Without the VAT mapping of 21%, the invoice is not posted either.
    let (_, taxes) = get(&e.app, ADMIN, "/accounting/tax-mappings").await;
    let standard = taxes
        .as_array()
        .unwrap()
        .iter()
        .find(|t| {
            t["direction"] == "sales"
                && t["vat_regime"] == "domestic"
                && dec(&t["vat_rate"]) == Decimal::from(21)
        })
        .unwrap()
        .clone();
    let (s, _) = delete(
        &e.app,
        ADMIN,
        &format!("/accounting/tax-mappings/{}", id(&standard)),
    )
    .await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    let draft = e.invoice_draft(&note, "1").await;
    let (s, refused) = e.post_document(&draft).await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{refused}");
    assert!(
        refused["message"]
            .as_str()
            .unwrap()
            .contains("no VAT mapping for sales, domestic, 21%"),
        "{refused}"
    );
    let (_, still) = get(
        &e.app,
        ADMIN,
        &format!("/customer-invoices/{}", id(&draft["document"])),
    )
    .await;
    assert_eq!(still["document"]["status"], "draft");
    assert!(still["document"]["number"].is_null());
    assert_eq!(e.entries().await, 0);

    // The mapping comes back, and the frame gets an account of its own.
    let (s, t) = post(
        &e.app,
        ADMIN,
        "/accounting/tax-mappings",
        json!({ "direction": "sales", "vat_regime": "domestic", "vat_rate": "21",
                "account_id": e.account("2100").await, "tax_code": "S21",
                "base_tags": ["03"], "tax_tags": ["54"] }),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{t}");
    let (s, m) = post(
        &e.app,
        ADMIN,
        "/accounting/account-mappings",
        json!({ "role": "sales_goods", "product_id": FRAME, "account_id": e.account("4900").await }),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{m}");
    let (s, invoice) = e.post_document(&draft).await;
    assert_eq!(s, StatusCode::OK, "{invoice}");
    let entry = e
        .entry_of("customer_invoice", &id(&invoice["document"]))
        .await
        .unwrap();
    let revenue = entry["lines"]
        .as_array()
        .unwrap()
        .iter()
        .find(|l| l["account_code"] == "4900")
        .expect("revenue on the product's account");
    assert_eq!(revenue["tax_code"], "S21");
    assert_eq!(revenue["tax_tags"], json!(["03"]));
    let tax = entry["lines"]
        .as_array()
        .unwrap()
        .iter()
        .find(|l| l["account_code"] == "2100")
        .unwrap();
    assert_eq!(tax["tax_tags"], json!(["54"]));
    assert!(on(&entry, &e.account("4000").await) == (Decimal::ZERO, Decimal::ZERO));
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_goods_receipt_posts_stock_against_goods_received_not_invoiced(db: PgPool) {
    let e = Env::new(db).await;
    let warehouse: Uuid =
        sqlx::query_scalar("SELECT warehouse_id FROM inventory.locations WHERE id = $1::uuid")
            .bind(&e.main)
            .fetch_one(&e.db)
            .await
            .unwrap();
    let (s, supplier) = post(
        &e.app,
        ADMIN,
        "/suppliers",
        json!({ "name": "Supplier GR", "code": "GR1", "country": "de", "currency": "USD" }),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{supplier}");
    let (s, r) = post(
        &e.app,
        ADMIN,
        "/exchange-rates",
        json!({ "currency": "USD", "rate_date": "2026-01-01", "rate": "0.8" }),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{r}");
    let order = || async {
        let (s, po) = post(
            &e.app,
            ADMIN,
            "/purchase-orders",
            json!({ "supplier_id": id(&supplier), "lines": [
                { "product_id": FRAME, "quantity": "10", "unit_price": "12.50" } ] }),
        )
        .await;
        assert_eq!(s, StatusCode::CREATED, "{po}");
        let (s, po) = post(
            &e.app,
            ADMIN,
            &format!("/purchase-orders/{}/approve", id(&po)),
            json!({}),
        )
        .await;
        assert_eq!(s, StatusCode::OK, "{po}");
        po
    };
    let receive = |po: Value, body_id: String, quantity: &'static str| {
        let app = e.app.clone();
        let main = e.main.clone();
        async move {
            post(
                &app,
                STORES,
                &format!("/purchase-orders/{}/receipts", id(&po)),
                json!({ "id": body_id, "warehouse_id": warehouse, "location_id": main,
                        "lines": [{ "po_line_id": po["lines"][0]["id"], "quantity": quantity }] }),
            )
            .await
        }
    };

    // Nothing posts while automatic posting is off.
    let po = order().await;
    let (s, gr) = receive(po.clone(), uid(), "2").await;
    assert_eq!(s, StatusCode::CREATED, "{gr}");
    assert!(e.entry_of("goods_receipt", &id(&gr)).await.is_none());

    // 4 frames at 12.50 USD and a rate of 0.8: 40.00 in the company currency.
    let (s, _) = e.automatic_posting(true).await;
    assert_eq!(s, StatusCode::OK);
    let receipt_id = uid();
    let (s, gr) = receive(po.clone(), receipt_id.clone(), "4").await;
    assert_eq!(s, StatusCode::CREATED, "{gr}");
    let entry = e
        .entry_of("goods_receipt", &receipt_id)
        .await
        .expect("the receipt's entry");
    assert_eq!(entry["status"], "posted");
    assert_eq!(entry["journal_code"], "STK");
    assert_eq!(entry["reference"], gr["number"]);
    assert_eq!(entry["memo"], "Supplier GR");
    let value = Decimal::from(40);
    assert_eq!(on(&entry, &e.account("1200").await), (value, Decimal::ZERO));
    assert_eq!(on(&entry, &e.account("2150").await), (Decimal::ZERO, value));
    let grni = entry["lines"]
        .as_array()
        .unwrap()
        .iter()
        .find(|l| l["account_code"] == "2150")
        .unwrap();
    assert_eq!(grni["partner_type"], "supplier");
    assert_eq!(grni["partner_id"], supplier["id"]);
    // The stock moves carry the same value.
    let moved: Decimal = sqlx::query_scalar(
        "SELECT SUM(value) FROM inventory.stock_moves WHERE reference_type = 'goods_receipt' AND reference_id = $1::uuid",
    )
    .bind(&receipt_id)
    .fetch_one(&e.db)
    .await
    .unwrap();
    assert_eq!(moved, value);
    // A retry of the receipt posts nothing new.
    let before = e.entries().await;
    let (s, again) = receive(po.clone(), receipt_id.clone(), "4").await;
    assert_eq!(s, StatusCode::OK, "{again}");
    assert_eq!(e.entries().await, before);

    // A product mapping for stock wins; without the GRNI mapping the receipt is refused whole.
    let (s, m) = post(
        &e.app,
        ADMIN,
        "/accounting/account-mappings",
        json!({ "role": "stock", "product_id": FRAME, "account_id": e.account("1250").await }),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{m}");
    let (s, gr) = receive(po.clone(), uid(), "1").await;
    assert_eq!(s, StatusCode::CREATED, "{gr}");
    let entry = e.entry_of("goods_receipt", &id(&gr)).await.unwrap();
    assert_eq!(
        on(&entry, &e.account("1250").await),
        (Decimal::from(10), Decimal::ZERO)
    );
    sqlx::query(
        "UPDATE accounting.settings SET automatic_posting = false WHERE company_id = $1::uuid",
    )
    .bind(COMPANY)
    .execute(&e.db)
    .await
    .unwrap();
    sqlx::query(
        "DELETE FROM accounting.account_mappings WHERE company_id = $1::uuid AND role = 'goods_received_not_invoiced'",
    )
    .bind(COMPANY)
    .execute(&e.db)
    .await
    .unwrap();
    sqlx::query(
        "UPDATE accounting.settings SET automatic_posting = true WHERE company_id = $1::uuid",
    )
    .bind(COMPANY)
    .execute(&e.db)
    .await
    .unwrap();
    let (s, refused) = receive(po.clone(), uid(), "1").await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{refused}");
    assert!(
        refused["message"]
            .as_str()
            .unwrap()
            .contains("goods_received_not_invoiced"),
        "{refused}"
    );
    let (_, after) = get(&e.app, ADMIN, &format!("/purchase-orders/{}", id(&po))).await;
    assert_eq!(
        dec(&after["lines"][0]["quantity_received"]),
        Decimal::from(7)
    );

    let (s, integrity) = get(&e.app, ADMIN, "/accounting/integrity").await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(integrity["ok"], true, "{integrity}");
}

/// The entries of a source, oldest first.
async fn entries_of(e: &Env, kind: &str, source: &str) -> Vec<Value> {
    let ids: Vec<Uuid> = sqlx::query_scalar(
        "SELECT id FROM accounting.journal_entries
          WHERE company_id = $1::uuid AND source_type = $2 AND source_id = $3::uuid
          ORDER BY created_at, purpose",
    )
    .bind(COMPANY)
    .bind(kind)
    .bind(source)
    .fetch_all(&e.db)
    .await
    .unwrap();
    let mut out = vec![];
    for entry in ids {
        let (s, v) = get(&e.app, ADMIN, &format!("/accounting/entries/{entry}")).await;
        assert_eq!(s, StatusCode::OK, "{v}");
        out.push(v);
    }
    out
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_supplier_invoice_clears_goods_received_and_splits_the_price_difference(db: PgPool) {
    let e = Env::new(db).await;
    let (s, _) = e.automatic_posting(true).await;
    assert_eq!(s, StatusCode::OK);
    let warehouse: Uuid =
        sqlx::query_scalar("SELECT warehouse_id FROM inventory.locations WHERE id = $1::uuid")
            .bind(&e.main)
            .fetch_one(&e.db)
            .await
            .unwrap();
    let (s, supplier) = post(
        &e.app,
        ADMIN,
        "/suppliers",
        json!({ "name": "Supplier SI", "code": "SI1", "country": "be", "payment_terms_days": 30 }),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{supplier}");
    let (s, po) = post(
        &e.app,
        ADMIN,
        "/purchase-orders",
        json!({ "supplier_id": id(&supplier), "lines": [
            { "product_id": FRAME, "quantity": "10", "unit_price": "12.50", "vat_rate": "21" } ] }),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{po}");
    let (s, po) = post(
        &e.app,
        ADMIN,
        &format!("/purchase-orders/{}/approve", id(&po)),
        json!({}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{po}");
    let (s, gr) = post(
        &e.app,
        STORES,
        &format!("/purchase-orders/{}/receipts", id(&po)),
        json!({ "warehouse_id": warehouse, "location_id": e.main,
                "lines": [{ "po_line_id": po["lines"][0]["id"], "quantity": "10" }] }),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{gr}");
    // 6 of the 10 frames leave stock before the invoice comes.
    let (s, m) = post(
        &e.app,
        ADMIN,
        "/inventory/issues",
        json!({ "id": uid(), "product_id": FRAME, "location_id": e.main, "quantity": "6" }),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{m}");

    // Billed at 13.00 instead of 12.50, with freight on a free line.
    let (s, inv) = post(
        &e.app,
        ADMIN,
        "/supplier-invoices",
        json!({
            "purchase_order_id": id(&po),
            "invoice_number": "S-100",
            "invoice_date": tradocraft_core::today(),
            "lines": [
                { "purchase_order_line_id": po["lines"][0]["id"], "quantity": "10",
                  "unit_price": "13.00", "vat_rate": "21" },
                { "description": "Freight", "quantity": "1", "unit_price": "20.00",
                  "vat_rate": "21" } ]
        }),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{inv}");
    let inv_id = id(&inv);
    let act = |what: &'static str, body: Value| {
        let app = e.app.clone();
        let inv_id = inv_id.clone();
        async move {
            post(
                &app,
                ADMIN,
                &format!("/supplier-invoices/{inv_id}/{what}"),
                body,
            )
            .await
        }
    };
    let (s, approved) = act("approve", json!({ "override_reason": "agreed price" })).await;
    assert_eq!(s, StatusCode::OK, "{approved}");
    assert_eq!(dec(&approved["gross_total"]), Decimal::new(18150, 2));

    let entries = entries_of(&e, "supplier_invoice", &inv_id).await;
    assert_eq!(entries.len(), 1);
    let entry = &entries[0];
    assert_eq!(entry["journal_code"], "PUR");
    assert_eq!(entry["entry_date"], approved["invoice_date"]);
    let d = |v: i64| Decimal::new(v, 2);
    // Goods received not invoiced is cleared at the receipt's value.
    assert_eq!(
        on(entry, &e.account("2150").await),
        (d(12500), Decimal::ZERO)
    );
    // Of the 5.00 difference, the 4 frames still in stock take 2.00; 3.00 was already issued.
    assert_eq!(on(entry, &e.account("1200").await), (d(200), Decimal::ZERO));
    assert_eq!(on(entry, &e.account("5100").await), (d(300), Decimal::ZERO));
    assert_eq!(
        on(entry, &e.account("6000").await),
        (d(2000), Decimal::ZERO)
    );
    assert_eq!(
        on(entry, &e.account("2000").await),
        (Decimal::ZERO, d(18150))
    );
    let payable = entry["lines"]
        .as_array()
        .unwrap()
        .iter()
        .find(|l| l["account_code"] == "2000")
        .unwrap();
    assert_eq!(payable["partner_type"], "supplier");
    assert_eq!(payable["partner_id"], supplier["id"]);
    assert_eq!(payable["due_date"], approved["due_date"]);
    let vat: Decimal = entry["lines"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|l| l["label"] == "VAT 21%")
        .map(|l| dec(&l["debit"]))
        .sum();
    assert_eq!(vat, d(3150));
    // The stock part is what the stock valuation took.
    let revalued: Decimal = sqlx::query_scalar(
        "SELECT SUM(amount) FROM inventory.cost_adjustments WHERE reference_type = 'supplier_invoice_line'",
    )
    .fetch_one(&e.db)
    .await
    .unwrap();
    assert_eq!(revalued, d(200));

    // A dispute withdraws the approval: the opposite entry, and the stock part as withdrawn.
    let (s, disputed) = act("dispute", json!({ "reason": "wrong price" })).await;
    assert_eq!(s, StatusCode::OK, "{disputed}");
    let entries = entries_of(&e, "supplier_invoice", &inv_id).await;
    assert_eq!(entries.len(), 2);
    let withdrawal = entries
        .iter()
        .find(|x| x["purpose"] == "withdrawal 1")
        .expect("the withdrawal");
    assert_eq!(
        on(withdrawal, &e.account("2150").await),
        (Decimal::ZERO, d(12500))
    );
    assert_eq!(
        on(withdrawal, &e.account("1200").await),
        (Decimal::ZERO, d(200))
    );
    assert_eq!(
        on(withdrawal, &e.account("2000").await),
        (d(18150), Decimal::ZERO)
    );

    // Approved again, it posts a second approval.
    let (s, r) = act("reopen", json!({})).await;
    assert_eq!(s, StatusCode::OK, "{r}");
    let (s, r) = act("approve", json!({ "override_reason": "agreed after all" })).await;
    assert_eq!(s, StatusCode::OK, "{r}");
    let entries = entries_of(&e, "supplier_invoice", &inv_id).await;
    assert_eq!(entries.len(), 3);
    assert!(entries.iter().any(|x| x["purpose"] == "approval 2"));

    let (s, integrity) = get(&e.app, ADMIN, "/accounting/integrity").await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(integrity["ok"], true, "{integrity}");
}

/// A supplier with an approved order for `lines` of (quantity, unit price) frames.
async fn approved_order(e: &Env, code: &str, currency: &str, lines: &[(&str, &str)]) -> Value {
    let (s, supplier) = post(
        &e.app,
        ADMIN,
        "/suppliers",
        json!({ "name": format!("Supplier {code}"), "code": code, "country": "be",
                "currency": currency }),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{supplier}");
    let lines: Vec<Value> = lines
        .iter()
        .map(|(q, p)| json!({ "product_id": FRAME, "quantity": q, "unit_price": p, "vat_rate": "21" }))
        .collect();
    let (s, po) = post(
        &e.app,
        ADMIN,
        "/purchase-orders",
        json!({ "supplier_id": id(&supplier), "lines": lines }),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{po}");
    let (s, po) = post(
        &e.app,
        ADMIN,
        &format!("/purchase-orders/{}/approve", id(&po)),
        json!({}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{po}");
    po
}

/// Receives (order line index, quantity) of the order; returns the receipt.
async fn receive(e: &Env, po: &Value, lines: &[(usize, &str)]) -> Value {
    let warehouse: Uuid =
        sqlx::query_scalar("SELECT warehouse_id FROM inventory.locations WHERE id = $1::uuid")
            .bind(&e.main)
            .fetch_one(&e.db)
            .await
            .unwrap();
    let lines: Vec<Value> = lines
        .iter()
        .map(|(i, q)| json!({ "po_line_id": po["lines"][*i]["id"], "quantity": q }))
        .collect();
    let (s, gr) = post(
        &e.app,
        STORES,
        &format!("/purchase-orders/{}/receipts", id(po)),
        json!({ "id": uid(), "warehouse_id": warehouse, "location_id": e.main, "lines": lines }),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{gr}");
    gr
}

/// Invoices (order line index, quantity, unit price) of the order and approves it.
async fn approved_invoice(
    e: &Env,
    po: &Value,
    number: &str,
    lines: &[(usize, &str, &str)],
) -> String {
    let lines: Vec<Value> = lines
        .iter()
        .map(|(i, q, p)| {
            json!({ "purchase_order_line_id": po["lines"][*i]["id"], "quantity": q,
                    "unit_price": p, "vat_rate": "21" })
        })
        .collect();
    let (s, inv) = post(
        &e.app,
        ADMIN,
        "/supplier-invoices",
        json!({ "purchase_order_id": id(po), "invoice_number": number,
                "invoice_date": tradocraft_core::today(), "lines": lines }),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{inv}");
    let (s, approved) = post(
        &e.app,
        ADMIN,
        &format!("/supplier-invoices/{}/approve", id(&inv)),
        json!({ "override_reason": "agreed" }),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{approved}");
    id(&inv)
}

/// What is left on goods received not invoiced over every posted entry.
async fn grni_balance(e: &Env) -> Decimal {
    sqlx::query_scalar(
        "SELECT COALESCE(SUM(l.debit - l.credit), 0) FROM accounting.journal_lines l
           JOIN accounting.journal_entries j ON j.id = l.entry_id
           JOIN accounting.accounts a ON a.id = l.account_id
          WHERE j.company_id = $1::uuid AND j.status = 'posted' AND a.code = '2150'",
    )
    .bind(COMPANY)
    .fetch_one(&e.db)
    .await
    .unwrap()
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn receipts_round_to_cents_and_each_order_line_clears_its_own_value(db: PgPool) {
    let e = Env::new(db).await;
    let (s, _) = e.automatic_posting(true).await;
    assert_eq!(s, StatusCode::OK);
    // The same product on two lines at different prices; 3 × 3.335 is 10.005.
    let po = approved_order(&e, "RD1", "EUR", &[("3", "3.335"), ("2", "5.00")]).await;
    let gr = receive(&e, &po, &[(0, "3"), (1, "2")]).await;
    let entry = e
        .entry_of("goods_receipt", &id(&gr))
        .await
        .expect("the receipt's entry");
    assert_eq!(entry["status"], "posted");
    let d = |v: i64| Decimal::new(v, 2);
    assert_eq!(
        on(&entry, &e.account("1200").await),
        (d(2001), Decimal::ZERO)
    );
    assert_eq!(
        on(&entry, &e.account("2150").await),
        (Decimal::ZERO, d(2001))
    );
    for line in entry["lines"].as_array().unwrap() {
        assert!(dec(&line["debit"]).scale() <= 2 && dec(&line["credit"]).scale() <= 2);
    }
    // Each receipt line keeps the value its own moves took.
    let values: Vec<Decimal> = sqlx::query_scalar(
        "SELECT value FROM purchasing.goods_receipt_lines WHERE goods_receipt_id = $1::uuid ORDER BY value",
    )
    .bind(id(&gr))
    .fetch_all(&e.db)
    .await
    .unwrap();
    assert_eq!(
        values,
        vec![Decimal::new(10_000, 3), Decimal::new(10_005, 3)]
    );

    // Billed at the order price on the first line and 1.00 more on the second: the first
    // clears its 10.01 and the second its 10.00, the difference goes to stock.
    let inv = approved_invoice(&e, &po, "RD-1", &[(0, "3", "3.335"), (1, "2", "6.00")]).await;
    let entries = entries_of(&e, "supplier_invoice", &inv).await;
    assert_eq!(entries.len(), 1);
    assert_eq!(
        on(&entries[0], &e.account("2150").await),
        (d(2001), Decimal::ZERO)
    );
    assert_eq!(
        on(&entries[0], &e.account("1200").await),
        (d(200), Decimal::ZERO)
    );
    assert_eq!(grni_balance(&e).await, Decimal::ZERO);

    let (s, integrity) = get(&e.app, ADMIN, "/accounting/integrity").await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(integrity["ok"], true, "{integrity}");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn partial_invoices_clear_receipts_at_their_own_rates(db: PgPool) {
    let e = Env::new(db).await;
    let (s, _) = e.automatic_posting(true).await;
    assert_eq!(s, StatusCode::OK);
    let rate = |date: &'static str, rate: &'static str| {
        let app = e.app.clone();
        async move {
            let (s, r) = post(
                &app,
                ADMIN,
                "/exchange-rates",
                json!({ "currency": "USD", "rate_date": date, "rate": rate }),
            )
            .await;
            assert_eq!(s, StatusCode::CREATED, "{r}");
        }
    };
    rate("2026-01-01", "0.8").await;
    let po = approved_order(&e, "PI1", "USD", &[("10", "12.50")]).await;
    // 4 frames at 0.8 (40.00), then 6 at 1.0 (75.00).
    receive(&e, &po, &[(0, "4")]).await;
    let today: &'static str = tradocraft_core::today().to_string().leak();
    rate(today, "1.0").await;
    receive(&e, &po, &[(0, "6")]).await;
    assert_eq!(grni_balance(&e).await, Decimal::from(-115));

    // The first 5 billed take the 4 of the first receipt and 1 of the second.
    let first = approved_invoice(&e, &po, "PI-1", &[(0, "5", "12.50")]).await;
    let entry = &entries_of(&e, "supplier_invoice", &first).await[0];
    assert_eq!(
        on(entry, &e.account("2150").await),
        (Decimal::new(5250, 2), Decimal::ZERO)
    );
    let second = approved_invoice(&e, &po, "PI-2", &[(0, "5", "12.50")]).await;
    let entry = &entries_of(&e, "supplier_invoice", &second).await[0];
    assert_eq!(
        on(entry, &e.account("2150").await),
        (Decimal::new(6250, 2), Decimal::ZERO)
    );
    assert_eq!(grni_balance(&e).await, Decimal::ZERO);

    let (s, integrity) = get(&e.app, ADMIN, "/accounting/integrity").await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(integrity["ok"], true, "{integrity}");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_receipt_that_did_not_post_is_billed_to_stock(db: PgPool) {
    let e = Env::new(db).await;
    let po = approved_order(&e, "UP1", "EUR", &[("4", "12.50")]).await;
    // Received while automatic posting is off: nothing sits on goods received not invoiced.
    receive(&e, &po, &[(0, "4")]).await;
    let (s, _) = e.automatic_posting(true).await;
    assert_eq!(s, StatusCode::OK);
    let inv = approved_invoice(&e, &po, "UP-1", &[(0, "4", "12.50")]).await;
    let entry = &entries_of(&e, "supplier_invoice", &inv).await[0];
    assert_eq!(
        on(entry, &e.account("2150").await),
        (Decimal::ZERO, Decimal::ZERO)
    );
    assert_eq!(
        on(entry, &e.account("1200").await),
        (Decimal::from(50), Decimal::ZERO)
    );
    assert_eq!(grni_balance(&e).await, Decimal::ZERO);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_dispute_withdraws_only_what_is_still_posted(db: PgPool) {
    let e = Env::new(db).await;
    let (s, _) = e.automatic_posting(true).await;
    assert_eq!(s, StatusCode::OK);
    let po = approved_order(&e, "WD1", "EUR", &[("4", "12.50")]).await;
    receive(&e, &po, &[(0, "2")]).await;
    receive(&e, &po, &[(0, "2")]).await;
    let dispute = |inv: String| {
        let app = e.app.clone();
        async move {
            let (s, r) = post(
                &app,
                ADMIN,
                &format!("/supplier-invoices/{inv}/dispute"),
                json!({ "reason": "wrong" }),
            )
            .await;
            assert_eq!(s, StatusCode::OK, "{r}");
        }
    };
    let cleared = |inv: String| {
        let db = e.db.clone();
        async move {
            sqlx::query_scalar::<_, Decimal>(
                "SELECT SUM(grni_value) FROM finance.supplier_invoice_lines WHERE invoice_id = $1::uuid",
            )
            .bind(inv)
            .fetch_one(&db)
            .await
            .unwrap()
        }
    };

    // The approval reversed by hand: the dispute posts nothing more.
    let first = approved_invoice(&e, &po, "WD-1", &[(0, "2", "12.50")]).await;
    assert_eq!(cleared(first.clone()).await, Decimal::from(25));
    let approval = id(&entries_of(&e, "supplier_invoice", &first).await[0]);
    let (s, r) = post(
        &e.app,
        ADMIN,
        &format!("/accounting/entries/{approval}/reverse"),
        json!({}),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{r}");
    let before = e.entries().await;
    dispute(first.clone()).await;
    assert_eq!(e.entries().await, before);
    // What the invoice cleared is free again for the next one.
    assert_eq!(cleared(first).await, Decimal::ZERO);

    // Switched off, a dispute still withdraws the approval that posted.
    let second = approved_invoice(&e, &po, "WD-2", &[(0, "4", "12.50")]).await;
    let entry = &entries_of(&e, "supplier_invoice", &second).await[0];
    assert_eq!(
        on(entry, &e.account("2150").await),
        (Decimal::from(50), Decimal::ZERO)
    );
    let (s, _) = e.automatic_posting(false).await;
    assert_eq!(s, StatusCode::OK);
    dispute(second.clone()).await;
    let entries = entries_of(&e, "supplier_invoice", &second).await;
    let withdrawal = entries
        .iter()
        .find(|x| x["purpose"] == "withdrawal 1")
        .expect("the withdrawal");
    assert_eq!(
        on(withdrawal, &e.account("2150").await),
        (Decimal::ZERO, Decimal::from(50))
    );
    assert_eq!(grni_balance(&e).await, Decimal::from(-50));

    let (s, integrity) = get(&e.app, ADMIN, "/accounting/integrity").await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(integrity["ok"], true, "{integrity}");
}

const PROFILE: &str = "00000000-0000-7000-8000-000000000308"; // metres
const BOLT: &str = "00000000-0000-7000-8000-000000000309";

/// A manual receipt of `quantity` at `unit_cost` into the main location; returns the move.
async fn stock_in(e: &Env, product: &str, quantity: &str, unit_cost: &str) -> Value {
    let (s, m) = post(
        &e.app,
        ADMIN,
        "/inventory/receipts",
        json!({ "id": uid(), "product_id": product, "quantity": quantity,
                "location_id": e.main, "unit_cost": unit_cost, "currency": "EUR" }),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{m}");
    m
}

/// The value of the stock moves of a reference, in the company currency.
async fn moved_value(e: &Env, reference_type: &str, reference_id: &str, to_kind: &str) -> Decimal {
    sqlx::query_scalar(
        "SELECT COALESCE(SUM(m.value), 0) FROM inventory.stock_moves m
           JOIN inventory.locations t ON t.id = m.to_location_id
          WHERE m.reference_type = $1 AND m.reference_id = $2::uuid AND t.kind = $3",
    )
    .bind(reference_type)
    .bind(reference_id)
    .bind(to_kind)
    .fetch_one(&e.db)
    .await
    .unwrap()
}

fn money(v: Decimal) -> Decimal {
    v.round_dp_with_strategy(2, rust_decimal::RoundingStrategy::MidpointAwayFromZero)
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn stock_moves_post_against_where_the_stock_went(db: PgPool) {
    let e = Env::new(db).await;
    let (s, _) = e.automatic_posting(true).await;
    assert_eq!(s, StatusCode::OK);
    let d = |v: i64| Decimal::new(v, 2);
    let stock = e.account("1200").await;

    // A receipt without a purchase order is a stock adjustment.
    let m = stock_in(&e, FRAME, "10", "12.00").await;
    let entry = e
        .entry_of("stock_move", &id(&m))
        .await
        .expect("the receipt's entry");
    assert_eq!(entry["journal_code"], "STK");
    assert_eq!(on(&entry, &stock), (d(12000), Decimal::ZERO));
    assert_eq!(
        on(&entry, &e.account("5200").await),
        (Decimal::ZERO, d(12000))
    );

    // A shipment costs what left stock.
    let shipped = e.shipped("2").await;
    let note = id(&shipped);
    let entry = e
        .entry_of("delivery_note", &note)
        .await
        .expect("the shipment's entry");
    let cost = money(moved_value(&e, "delivery_note", &note, "customer").await);
    assert!(cost > Decimal::ZERO);
    assert_eq!(entry["reference"], shipped["number"]);
    assert_eq!(on(&entry, &e.account("5000").await), (cost, Decimal::ZERO));
    assert_eq!(on(&entry, &stock), (Decimal::ZERO, cost));

    // Scrap, and its reversal posts the opposite.
    let (s, scrapped) = post(
        &e.app,
        STORES,
        "/inventory/issues",
        json!({ "id": uid(), "product_id": FRAME, "location_id": e.main, "quantity": "1",
                "reason": "scrap" }),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{scrapped}");
    let value: Decimal =
        sqlx::query_scalar("SELECT value FROM inventory.stock_moves WHERE id = $1::uuid")
            .bind(id(&scrapped))
            .fetch_one(&e.db)
            .await
            .unwrap();
    let value = money(value);
    let entry = e.entry_of("stock_move", &id(&scrapped)).await.unwrap();
    assert_eq!(on(&entry, &e.account("5300").await), (value, Decimal::ZERO));
    let (s, reversal) = post(
        &e.app,
        ADMIN,
        &format!("/inventory/moves/{}/reverse", id(&scrapped)),
        json!({ "id": uid(), "note": "found it" }),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{reversal}");
    let entry = e.entry_of("stock_move", &id(&reversal)).await.unwrap();
    assert_eq!(on(&entry, &e.account("5300").await), (Decimal::ZERO, value));
    assert_eq!(on(&entry, &stock), (value, Decimal::ZERO));

    // A count posts its differences as one entry.
    let warehouse: Uuid =
        sqlx::query_scalar("SELECT warehouse_id FROM inventory.locations WHERE id = $1::uuid")
            .bind(&e.main)
            .fetch_one(&e.db)
            .await
            .unwrap();
    let (s, count) = post(
        &e.app,
        ADMIN,
        "/inventory/counts",
        json!({ "warehouse_id": warehouse, "product_id": FRAME }),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{count}");
    let line = count["lines"]
        .as_array()
        .unwrap()
        .iter()
        .find(|l| l["location_id"] == e.main.as_str())
        .unwrap()["id"]
        .clone();
    let (s, r) = put(
        &e.app,
        ADMIN,
        &format!("/inventory/counts/{}/lines", id(&count["count"])),
        json!({ "entries": [{ "line_id": line, "counted_quantity": "7" }] }),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{r}");
    let (s, r) = post(
        &e.app,
        ADMIN,
        &format!("/inventory/counts/{}/post", id(&count["count"])),
        json!({}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{r}");
    let entry = e
        .entry_of("stock_count", &id(&count["count"]))
        .await
        .expect("the count's entry");
    let lost = money(moved_value(&e, "stock_count", &id(&count["count"]), "adjustment").await);
    assert!(lost > Decimal::ZERO);
    assert_eq!(on(&entry, &e.account("5200").await), (lost, Decimal::ZERO));

    // Transfers post nothing; a move made while the switch was off is not reversed in the ledger.
    let before = e.entries().await;
    let (s, _) = e.automatic_posting(false).await;
    assert_eq!(s, StatusCode::OK);
    let (s, off) = post(
        &e.app,
        STORES,
        "/inventory/issues",
        json!({ "id": uid(), "product_id": FRAME, "location_id": e.main, "quantity": "1",
                "reason": "scrap" }),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{off}");
    let (s, _) = e.automatic_posting(true).await;
    assert_eq!(s, StatusCode::OK);
    let (s, r) = post(
        &e.app,
        ADMIN,
        &format!("/inventory/moves/{}/reverse", id(&off)),
        json!({ "id": uid(), "note": "back" }),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{r}");
    assert_eq!(e.entries().await, before);

    // The ledger's stock follows the stock valuation.
    let in_ledger: Decimal = sqlx::query_scalar(
        "SELECT COALESCE(SUM(l.debit - l.credit), 0) FROM accounting.journal_lines l
           JOIN accounting.journal_entries j ON j.id = l.entry_id
          WHERE j.company_id = $1::uuid AND j.status = 'posted' AND l.account_id = $2::uuid",
    )
    .bind(COMPANY)
    .bind(&stock)
    .fetch_one(&e.db)
    .await
    .unwrap();
    let valued: Decimal = sqlx::query_scalar(
        "SELECT value FROM inventory.product_costs WHERE company_id = $1::uuid AND product_id = $2::uuid",
    )
    .bind(COMPANY)
    .bind(FRAME)
    .fetch_one(&e.db)
    .await
    .unwrap();
    // The move made while the switch was off came back at the same value, so up to the cents.
    assert!(
        (in_ledger - money(valued)).abs() < Decimal::new(5, 2),
        "{in_ledger} vs {valued}"
    );

    let (s, integrity) = get(&e.app, ADMIN, "/accounting/integrity").await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(integrity["ok"], true, "{integrity}");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_production_order_clears_work_in_progress_and_credits_its_labour(db: PgPool) {
    let e = Env::new(db).await;
    let (s, _) = e.automatic_posting(true).await;
    assert_eq!(s, StatusCode::OK);
    stock_in(&e, PROFILE, "20", "3.00").await;
    stock_in(&e, BOLT, "100", "0.10").await;
    let (s, po) = post(
        &e.app,
        ADMIN,
        "/production-orders",
        json!({ "product_id": FRAME, "quantity": "2" }),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{po}");
    let po_id = id(&po);
    // One hour at 30.00 an hour was worked on it.
    let (s, wc) = post(
        &e.app,
        ADMIN,
        "/production/work-centres",
        json!({ "code": "CUT", "name": "Cutting" }),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{wc}");
    sqlx::query(
        "INSERT INTO production.order_operations
             (id, company_id, production_order_id, position, name, work_centre_id, setup_minutes,
              run_minutes_per_unit, planned_minutes, planned_start, planned_end, status,
              actual_minutes, cost_rate)
         VALUES (gen_random_uuid(), $1::uuid, $2::uuid, 1, 'Cut', $3::uuid, 0, 30, 60,
                 CURRENT_DATE, CURRENT_DATE, 'done', 60, 30)",
    )
    .bind(COMPANY)
    .bind(&po_id)
    .bind(id(&wc))
    .execute(&e.db)
    .await
    .unwrap();
    let (s, done) = post(
        &e.app,
        ADMIN,
        &format!("/production-orders/{po_id}/complete"),
        json!({ "output": { "quantity": "2", "location_id": e.main } }),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{done}");

    let entry = e
        .entry_of("production_order", &po_id)
        .await
        .expect("the order's entry");
    assert_eq!(entry["reference"], po["number"]);
    let consumed = moved_value(&e, "production_order", &po_id, "production_consumption").await
        + moved_value(&e, "production_order", &po_id, "scrap").await;
    let output: Decimal = sqlx::query_scalar(
        "SELECT SUM(m.value) FROM inventory.stock_moves m
           JOIN inventory.locations f ON f.id = m.from_location_id
          WHERE m.reference_type = 'production_order' AND m.reference_id = $1::uuid
            AND f.kind = 'production_output'",
    )
    .bind(&po_id)
    .fetch_one(&e.db)
    .await
    .unwrap();
    let labour = Decimal::from(30);
    // The output is the components plus the labour, up to the rounding of its unit cost.
    assert!(
        (output - consumed - labour).abs() < Decimal::new(1, 2),
        "{output} {consumed}"
    );
    // Work in progress is cleared, the labour is credited, and stock nets to what was added.
    assert_eq!(
        on(&entry, &e.account("1250").await),
        (Decimal::ZERO, Decimal::ZERO)
    );
    assert_eq!(
        on(&entry, &e.account("5500").await),
        (Decimal::ZERO, labour)
    );
    let (debit, credit) = on(&entry, &e.account("1200").await);
    assert_eq!(debit - credit, money(output) - money(consumed));

    let (s, integrity) = get(&e.app, ADMIN, "/accounting/integrity").await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(integrity["ok"], true, "{integrity}");
}

/// The balance of an account over every posted entry.
async fn balance(e: &Env, code: &str) -> Decimal {
    sqlx::query_scalar(
        "SELECT COALESCE(SUM(l.debit - l.credit), 0) FROM accounting.journal_lines l
           JOIN accounting.journal_entries j ON j.id = l.entry_id
           JOIN accounting.accounts a ON a.id = l.account_id
          WHERE j.company_id = $1::uuid AND j.status = 'posted' AND a.code = $2",
    )
    .bind(COMPANY)
    .bind(code)
    .fetch_one(&e.db)
    .await
    .unwrap()
}

/// The number of documents of a kind in a backfill report (0 when the kind is left out).
fn backfilled(report: &Value, kind: &str) -> (i64, i64) {
    report["kinds"]
        .as_array()
        .unwrap()
        .iter()
        .find(|k| k["source_type"] == kind)
        .map(|k| {
            (
                k["documents"].as_i64().unwrap(),
                k["entries"].as_i64().unwrap(),
            )
        })
        .unwrap_or((0, 0))
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_backfill_posts_what_was_booked_while_posting_was_off(db: PgPool) {
    let e = Env::new(db).await;
    // Booked while automatic posting is off: stock in, a shipment and its invoice, scrap and its
    // reversal, a receipt and its supplier invoice at another price.
    stock_in(&e, FRAME, "10", "12.00").await;
    let note = e.shipped("2").await;
    let draft = e.invoice_draft(&note, "2").await;
    let (s, posted) = e.post_document(&draft).await;
    assert_eq!(s, StatusCode::OK, "{posted}");
    let (s, scrapped) = post(
        &e.app,
        STORES,
        "/inventory/issues",
        json!({ "id": uid(), "product_id": FRAME, "location_id": e.main, "quantity": "1",
                "reason": "scrap" }),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{scrapped}");
    let (s, r) = post(
        &e.app,
        ADMIN,
        &format!("/inventory/moves/{}/reverse", id(&scrapped)),
        json!({ "id": uid(), "note": "found it" }),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{r}");
    let po = approved_order(&e, "BF1", "EUR", &[("4", "12.50")]).await;
    let gr = receive(&e, &po, &[(0, "4")]).await;
    let inv = approved_invoice(&e, &po, "BF-1", &[(0, "4", "13.00")]).await;
    assert_eq!(e.entries().await, 0);

    // The backfill needs the switch on and accounting.admin.
    let (s, r) = post(&e.app, ADMIN, "/accounting/backfill", json!({})).await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{r}");
    let (s, _) = e.automatic_posting(true).await;
    assert_eq!(s, StatusCode::OK);
    let (s, r) = post(&e.app, STORES, "/accounting/backfill", json!({})).await;
    assert_eq!(s, StatusCode::FORBIDDEN, "{r}");

    // A dry run says what would be posted and posts nothing.
    let (s, dry) = post(
        &e.app,
        ADMIN,
        "/accounting/backfill",
        json!({ "dry_run": true }),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{dry}");
    assert_eq!(dry["dry_run"], true);
    assert!(dry["entries"].as_i64().unwrap() >= 6, "{dry}");
    assert_eq!(e.entries().await, 0);

    let (s, report) = post(&e.app, ADMIN, "/accounting/backfill", json!({})).await;
    assert_eq!(s, StatusCode::OK, "{report}");
    assert_eq!(report["entries"], dry["entries"], "{report}");
    assert_eq!(backfilled(&report, "customer_invoice"), (1, 1), "{report}");
    assert_eq!(backfilled(&report, "goods_receipt"), (1, 1), "{report}");
    assert_eq!(backfilled(&report, "delivery_note"), (1, 1), "{report}");
    assert_eq!(backfilled(&report, "supplier_invoice"), (1, 1), "{report}");
    // Two receipts without an order (one of them by the shipment's setup), the scrap and its
    // reversal.
    assert_eq!(backfilled(&report, "stock_move").1, 4, "{report}");
    assert_eq!(
        e.entries().await,
        report["entries"].as_i64().unwrap(),
        "{report}"
    );

    // Each entry is the one the document would have posted.
    let entry = e
        .entry_of("customer_invoice", &id(&draft["document"]))
        .await
        .expect("the invoice's entry");
    assert_eq!(entry["reference"], posted["document"]["number"]);
    let entry = e
        .entry_of("goods_receipt", &id(&gr))
        .await
        .expect("the receipt's entry");
    assert_eq!(
        on(&entry, &e.account("2150").await),
        (Decimal::ZERO, Decimal::from(50))
    );
    let entry = e
        .entry_of("delivery_note", &id(&note))
        .await
        .expect("the shipment's entry");
    let cost = money(moved_value(&e, "delivery_note", &id(&note), "customer").await);
    assert_eq!(on(&entry, &e.account("5000").await), (cost, Decimal::ZERO));
    let entry = &entries_of(&e, "supplier_invoice", &inv).await[0];
    assert_eq!(
        on(entry, &e.account("2150").await),
        (Decimal::from(50), Decimal::ZERO)
    );
    assert_eq!(grni_balance(&e).await, Decimal::ZERO);
    // The scrap and its reversal cancel out.
    assert_eq!(balance(&e, "5300").await, Decimal::ZERO);

    // The ledger's stock follows the stock valuation, up to the cents of each entry.
    let valued: Decimal = sqlx::query_scalar(
        "SELECT COALESCE(SUM(value), 0) FROM inventory.product_costs WHERE company_id = $1::uuid",
    )
    .bind(COMPANY)
    .fetch_one(&e.db)
    .await
    .unwrap();
    let in_ledger = balance(&e, "1200").await;
    assert!(
        (in_ledger - money(valued)).abs() < Decimal::new(10, 2),
        "{in_ledger} vs {valued}"
    );

    // A second run finds nothing left.
    let (s, again) = post(&e.app, ADMIN, "/accounting/backfill", json!({})).await;
    assert_eq!(s, StatusCode::OK, "{again}");
    assert_eq!(again["entries"], 0, "{again}");
    assert_eq!(again["kinds"], json!([]), "{again}");

    let (s, integrity) = get(&e.app, ADMIN, "/accounting/integrity").await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(integrity["ok"], true, "{integrity}");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_backfill_leaves_a_receipt_an_approval_already_took_to_stock(db: PgPool) {
    let e = Env::new(db).await;
    let po = approved_order(&e, "BF2", "EUR", &[("4", "12.50")]).await;
    // Received while the switch is off and invoiced once it is on: the approval took the
    // receipt's value to stock.
    receive(&e, &po, &[(0, "4")]).await;
    let (s, _) = e.automatic_posting(true).await;
    assert_eq!(s, StatusCode::OK);
    approved_invoice(&e, &po, "BF-2", &[(0, "4", "12.50")]).await;
    let (s, report) = post(&e.app, ADMIN, "/accounting/backfill", json!({})).await;
    assert_eq!(s, StatusCode::OK, "{report}");
    assert_eq!(backfilled(&report, "goods_receipt"), (0, 0), "{report}");
    assert_eq!(backfilled(&report, "supplier_invoice"), (0, 0), "{report}");
    assert_eq!(grni_balance(&e).await, Decimal::ZERO);
    assert_eq!(balance(&e, "1200").await, Decimal::from(50));
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn opening_stock_posts_against_the_opening_balance(db: PgPool) {
    let e = Env::new(db).await;
    // What the stock was worth when it was first valued.
    sqlx::query(
        "INSERT INTO inventory.cost_adjustments (seq, company_id, product_id, amount, reason)
         VALUES (nextval(pg_get_serial_sequence('inventory.stock_moves', 'seq')), $1::uuid,
                 $2::uuid, 123.456, 'opening')",
    )
    .bind(COMPANY)
    .bind(BOLT)
    .execute(&e.db)
    .await
    .unwrap();
    let (s, _) = e.automatic_posting(true).await;
    assert_eq!(s, StatusCode::OK);
    let (s, report) = post(&e.app, ADMIN, "/accounting/backfill", json!({})).await;
    assert_eq!(s, StatusCode::OK, "{report}");
    assert_eq!(
        backfilled(&report, "stock_opening_value"),
        (1, 1),
        "{report}"
    );
    let entry = e
        .entry_of("stock_opening_value", COMPANY)
        .await
        .expect("the opening value's entry");
    let d = |v: i64| Decimal::new(v, 2);
    assert_eq!(
        on(&entry, &e.account("1200").await),
        (d(12346), Decimal::ZERO)
    );
    assert_eq!(
        on(&entry, &e.account("3900").await),
        (Decimal::ZERO, d(12346))
    );

    // A failure names the document and posts nothing.
    let before = e.entries().await;
    sqlx::query(
        "DELETE FROM accounting.account_mappings WHERE company_id = $1::uuid AND role = 'scrap'",
    )
    .bind(COMPANY)
    .execute(&e.db)
    .await
    .unwrap();
    let (s, _) = e.automatic_posting(false).await;
    assert_eq!(s, StatusCode::OK);
    stock_in(&e, BOLT, "5", "2.00").await;
    let (s, scrapped) = post(
        &e.app,
        STORES,
        "/inventory/issues",
        json!({ "id": uid(), "product_id": BOLT, "location_id": e.main, "quantity": "1",
                "reason": "scrap" }),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{scrapped}");
    sqlx::query(
        "UPDATE accounting.settings SET automatic_posting = true WHERE company_id = $1::uuid",
    )
    .bind(COMPANY)
    .execute(&e.db)
    .await
    .unwrap();
    let (s, r) = post(&e.app, ADMIN, "/accounting/backfill", json!({})).await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{r}");
    let message = r["message"].as_str().unwrap();
    assert!(message.starts_with("stock move BOLT"), "{r}");
    assert!(message.contains("scrap"), "{r}");
    assert_eq!(e.entries().await, before);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_reversal_posts_back_to_the_accounts_of_the_move_it_reverses(db: PgPool) {
    let e = Env::new(db).await;
    let (s, _) = e.automatic_posting(true).await;
    assert_eq!(s, StatusCode::OK);
    let old_stock = e.account("1200").await;
    let m = stock_in(&e, FRAME, "10", "12.00").await;
    let po = approved_order(&e, "RV1", "EUR", &[("4", "12.50")]).await;
    let gr = receive(&e, &po, &[(0, "4")]).await;

    // The stock moves to another account after the moves were posted.
    let new_stock = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO accounting.accounts (id, company_id, code, name, kind)
         VALUES ($1, $2::uuid, '1210', 'Stock elsewhere', 'asset')",
    )
    .bind(new_stock)
    .bind(COMPANY)
    .execute(&e.db)
    .await
    .unwrap();
    sqlx::query(
        "UPDATE accounting.account_mappings SET account_id = $2
          WHERE company_id = $1::uuid AND role = 'stock'
            AND product_id IS NULL AND product_family_id IS NULL",
    )
    .bind(COMPANY)
    .bind(new_stock)
    .execute(&e.db)
    .await
    .unwrap();

    let (s, reversal) = post(
        &e.app,
        ADMIN,
        &format!("/inventory/moves/{}/reverse", id(&m)),
        json!({ "id": uid(), "note": "wrong product" }),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{reversal}");
    let entry = e.entry_of("stock_move", &id(&reversal)).await.unwrap();
    // The move comes back at its own cost; the adjustment that restores the average goes with it.
    let (debit, credit) = on(&entry, &old_stock);
    assert_eq!(debit, Decimal::ZERO);
    assert!(credit >= Decimal::from(120), "{entry}");
    assert_eq!(
        on(&entry, &e.account("5200").await),
        (Decimal::from(120), Decimal::ZERO)
    );
    assert_eq!(
        on(&entry, &new_stock.to_string()),
        (Decimal::ZERO, Decimal::ZERO)
    );

    // A receipt move reversed goes back to goods received not invoiced, with the supplier.
    let receipt_move: Uuid = sqlx::query_scalar(
        "SELECT id FROM inventory.stock_moves
          WHERE reference_type = 'goods_receipt' AND reference_id = $1::uuid",
    )
    .bind(id(&gr))
    .fetch_one(&e.db)
    .await
    .unwrap();
    let (s, reversal) = post(
        &e.app,
        ADMIN,
        &format!("/inventory/moves/{receipt_move}/reverse"),
        json!({ "id": uid(), "note": "sent back" }),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{reversal}");
    let entry = e.entry_of("stock_move", &id(&reversal)).await.unwrap();
    let grni = e.account("2150").await;
    let line = entry["lines"]
        .as_array()
        .unwrap()
        .iter()
        .find(|l| l["account_id"] == grni.as_str())
        .expect("the goods received not invoiced line")
        .clone();
    assert_eq!(dec(&line["debit"]), Decimal::from(50));
    assert_eq!(line["partner_type"], "supplier");
    assert_eq!(line["partner_id"], po["supplier_id"]);
    assert_eq!(
        on(&entry, &new_stock.to_string()),
        (Decimal::ZERO, Decimal::ZERO)
    );
    assert!(on(&entry, &old_stock).1 > Decimal::ZERO, "{entry}");
    assert_eq!(grni_balance(&e).await, Decimal::ZERO);
}

/// Goods receipts posted before the accounts of each move were kept get them from their entry.
#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_receipt_posted_before_the_accounts_were_kept_reverses_to_its_own(db: PgPool) {
    let e = Env::new(db).await;
    let (s, _) = e.automatic_posting(true).await;
    assert_eq!(s, StatusCode::OK);
    let old_stock = e.account("1200").await;
    let po = approved_order(&e, "RV2", "EUR", &[("4", "12.50")]).await;
    let gr = receive(&e, &po, &[(0, "4")]).await;
    let receipt_move: Uuid = sqlx::query_scalar(
        "SELECT id FROM inventory.stock_moves
          WHERE reference_type = 'goods_receipt' AND reference_id = $1::uuid",
    )
    .bind(id(&gr))
    .fetch_one(&e.db)
    .await
    .unwrap();

    // The stock mapping moved before the upgrade: the receipt keeps the account it debited.
    let new_stock = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO accounting.accounts (id, company_id, code, name, kind)
         VALUES ($1, $2::uuid, '1210', 'Stock elsewhere', 'asset')",
    )
    .bind(new_stock)
    .bind(COMPANY)
    .execute(&e.db)
    .await
    .unwrap();
    sqlx::query(
        "UPDATE accounting.account_mappings SET account_id = $2
          WHERE company_id = $1::uuid AND role = 'stock'
            AND product_id IS NULL AND product_family_id IS NULL",
    )
    .bind(COMPANY)
    .bind(new_stock)
    .execute(&e.db)
    .await
    .unwrap();
    // As before the upgrade: no record, which the migration fills in from the entry.
    sqlx::query("DELETE FROM inventory.move_postings WHERE move_id = $1")
        .bind(receipt_move)
        .execute(&e.db)
        .await
        .unwrap();
    let migration = include_str!("../../../migrations/20270412000001_posting_backfill.sql");
    let fill = &migration[migration
        .find("-- Goods receipts were posted before")
        .unwrap()..];
    sqlx::raw_sql(fill).execute(&e.db).await.unwrap();
    let (stock, counter, partner): (Uuid, Uuid, Option<Uuid>) = sqlx::query_as(
        "SELECT stock_account_id, counter_account_id, partner_id
           FROM inventory.move_postings WHERE move_id = $1",
    )
    .bind(receipt_move)
    .fetch_one(&e.db)
    .await
    .unwrap();
    assert_eq!(stock.to_string(), old_stock);
    assert_eq!(counter.to_string(), e.account("2150").await);
    assert_eq!(
        partner.map(|p| p.to_string()),
        po["supplier_id"].as_str().map(String::from)
    );

    let (s, reversal) = post(
        &e.app,
        ADMIN,
        &format!("/inventory/moves/{receipt_move}/reverse"),
        json!({ "id": uid(), "note": "sent back" }),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{reversal}");
    let entry = e.entry_of("stock_move", &id(&reversal)).await.unwrap();
    assert_eq!(on(&entry, &old_stock), (Decimal::ZERO, Decimal::from(50)));
    assert_eq!(
        on(&entry, &new_stock.to_string()),
        (Decimal::ZERO, Decimal::ZERO)
    );
    assert_eq!(grni_balance(&e).await, Decimal::ZERO);
}

/// A receipt posted before the upgrade to several stock accounts does not tell which account a
/// move went to: its reversal is refused rather than posted to a guess.
#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_receipt_split_over_stock_accounts_before_the_upgrade_is_not_reversed_to_a_guess(
    db: PgPool,
) {
    let e = Env::new(db).await;
    let (s, _) = e.automatic_posting(true).await;
    assert_eq!(s, StatusCode::OK);
    // The bolts have their own stock account.
    let bolts_stock = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO accounting.accounts (id, company_id, code, name, kind)
         VALUES ($1, $2::uuid, '1220', 'Stock of bolts', 'asset')",
    )
    .bind(bolts_stock)
    .bind(COMPANY)
    .execute(&e.db)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO accounting.account_mappings (id, company_id, role, account_id, product_id)
         VALUES ($1, $2::uuid, 'stock', $3, $4::uuid)",
    )
    .bind(Uuid::now_v7())
    .bind(COMPANY)
    .bind(bolts_stock)
    .bind(BOLT)
    .execute(&e.db)
    .await
    .unwrap();
    let (s, supplier) = post(
        &e.app,
        ADMIN,
        "/suppliers",
        json!({ "name": "Supplier RV3", "code": "RV3", "country": "be", "currency": "EUR" }),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{supplier}");
    let (s, po) = post(
        &e.app,
        ADMIN,
        "/purchase-orders",
        json!({ "supplier_id": id(&supplier), "lines": [
            { "product_id": FRAME, "quantity": "4", "unit_price": "12.50", "vat_rate": "21" },
            { "product_id": BOLT, "quantity": "10", "unit_price": "1.00", "vat_rate": "21" },
            { "product_id": BOLT, "quantity": "10", "unit_price": "0.00", "vat_rate": "21" },
        ] }),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{po}");
    let (s, po) = post(
        &e.app,
        ADMIN,
        &format!("/purchase-orders/{}/approve", id(&po)),
        json!({}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{po}");
    let gr = receive(&e, &po, &[(0, "4"), (1, "10"), (2, "10")]).await;

    // As before the upgrade, and the bolts' mapping removed since: the entry does not tell.
    sqlx::query(
        "DELETE FROM inventory.move_postings WHERE move_id IN
           (SELECT id FROM inventory.stock_moves WHERE reference_id = $1::uuid)",
    )
    .bind(id(&gr))
    .execute(&e.db)
    .await
    .unwrap();
    sqlx::query("DELETE FROM accounting.account_mappings WHERE product_id = $1::uuid")
        .bind(BOLT)
        .execute(&e.db)
        .await
        .unwrap();
    let migration = include_str!("../../../migrations/20270412000001_posting_backfill.sql");
    let fill = &migration[migration
        .find("-- Goods receipts were posted before")
        .unwrap()..];
    sqlx::raw_sql(fill).execute(&e.db).await.unwrap();
    let kept: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM inventory.move_postings WHERE move_id IN
           (SELECT id FROM inventory.stock_moves WHERE reference_id = $1::uuid)",
    )
    .bind(id(&gr))
    .fetch_one(&e.db)
    .await
    .unwrap();
    assert_eq!(kept, 0);

    let bolts_move: Uuid = sqlx::query_scalar(
        "SELECT id FROM inventory.stock_moves
          WHERE reference_id = $1::uuid AND product_id = $2::uuid
          ORDER BY value DESC LIMIT 1",
    )
    .bind(id(&gr))
    .bind(BOLT)
    .fetch_one(&e.db)
    .await
    .unwrap();
    let (s, body) = post(
        &e.app,
        ADMIN,
        &format!("/inventory/moves/{bolts_move}/reverse"),
        json!({ "id": uid(), "note": "sent back" }),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    assert!(
        body.to_string().contains("several stock accounts"),
        "{body}"
    );
    let reversed: i64 =
        sqlx::query_scalar("SELECT count(*) FROM inventory.stock_moves WHERE reversed_of = $1")
            .bind(bolts_move)
            .fetch_one(&e.db)
            .await
            .unwrap();
    // The free bolts are worth nothing, but their reversal restores the average cost of the
    // others: that adjustment cannot go to a guessed account either.
    let free_move: Uuid = sqlx::query_scalar(
        "SELECT id FROM inventory.stock_moves
          WHERE reference_id = $1::uuid AND product_id = $2::uuid AND value = 0",
    )
    .bind(id(&gr))
    .bind(BOLT)
    .fetch_one(&e.db)
    .await
    .unwrap();
    let (s, body) = post(
        &e.app,
        ADMIN,
        &format!("/inventory/moves/{free_move}/reverse"),
        json!({ "id": uid(), "note": "sent back" }),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    assert!(
        body.to_string().contains("several stock accounts"),
        "{body}"
    );

    assert_eq!(reversed, 0);

    // The way out: reversed with automatic posting off, its entry posted by hand. The backfill
    // leaves that reversal alone afterwards rather than refusing to run.
    let (s, _) = e.automatic_posting(false).await;
    assert_eq!(s, StatusCode::OK);
    let (s, reversal) = post(
        &e.app,
        ADMIN,
        &format!("/inventory/moves/{bolts_move}/reverse"),
        json!({ "id": uid(), "note": "sent back" }),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{reversal}");
    let (s, _) = e.automatic_posting(true).await;
    assert_eq!(s, StatusCode::OK);
    let (s, report) = post(&e.app, ADMIN, "/accounting/backfill", json!({})).await;
    assert_eq!(s, StatusCode::OK, "{report}");
    assert!(e.entry_of("stock_move", &id(&reversal)).await.is_none());
}

/// A shipment issue that names a sales order line is a move on its own: the backfill posts it.
#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_backfill_posts_an_issue_that_names_an_order_line(db: PgPool) {
    let e = Env::new(db).await;
    stock_in(&e, FRAME, "10", "12.00").await;
    let line = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO inventory.reservations
                (id, company_id, reference_type, reference_id, product_id, location_id, quantity)
         VALUES ($1, $2::uuid, 'sales_order_line', $3, $4::uuid, $5::uuid, 2)",
    )
    .bind(Uuid::now_v7())
    .bind(COMPANY)
    .bind(line)
    .bind(FRAME)
    .bind(&e.main)
    .execute(&e.db)
    .await
    .unwrap();
    let (s, issue) = post(
        &e.app,
        STORES,
        "/inventory/issues",
        json!({ "id": uid(), "product_id": FRAME, "location_id": e.main, "quantity": "2",
                "reason": "shipment", "consume_reservation_line": line }),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{issue}");

    let (s, _) = e.automatic_posting(true).await;
    assert_eq!(s, StatusCode::OK);
    let (s, report) = post(&e.app, ADMIN, "/accounting/backfill", json!({})).await;
    assert_eq!(s, StatusCode::OK, "{report}");
    let entry = e
        .entry_of("stock_move", &id(&issue))
        .await
        .expect("the issue's entry");
    assert_eq!(
        on(&entry, &e.account("1200").await),
        (Decimal::ZERO, Decimal::from(24))
    );
}

/// An entry a stock reversal took back cannot be reversed by hand on top of it.
#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn an_entry_a_stock_reversal_took_back_is_not_reversed_by_hand(db: PgPool) {
    let e = Env::new(db).await;
    let (s, _) = e.automatic_posting(true).await;
    assert_eq!(s, StatusCode::OK);
    let m = stock_in(&e, FRAME, "10", "12.00").await;
    let entry = e.entry_of("stock_move", &id(&m)).await.unwrap();
    let (s, r) = post(
        &e.app,
        ADMIN,
        &format!("/inventory/moves/{}/reverse", id(&m)),
        json!({ "id": uid(), "note": "wrong" }),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{r}");
    let (s, r) = post(
        &e.app,
        ADMIN,
        &format!("/accounting/entries/{}/reverse", id(&entry)),
        json!({}),
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT, "{r}");
    assert!(r.to_string().contains("reversed in part"), "{r}");
    assert_eq!(balance(&e, "1200").await, Decimal::ZERO);
}

/// The revaluation an approval booked on lines that were replaced afterwards still reaches the
/// ledger in the backfill, so the ledger's stock follows the stock valuation.
#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_backfill_posts_revaluations_of_replaced_invoice_lines(db: PgPool) {
    let e = Env::new(db).await;
    let po = approved_order(&e, "RL1", "EUR", &[("10", "10.00")]).await;
    receive(&e, &po, &[(0, "10")]).await;
    let inv = approved_invoice(&e, &po, "RL-1", &[(0, "10", "12.00")]).await;
    // Half of the stock leaves before the dispute: its share of the revaluation stays booked.
    let (s, r) = post(
        &e.app,
        STORES,
        "/inventory/issues",
        json!({ "id": uid(), "product_id": FRAME, "location_id": e.main, "quantity": "5",
                "reason": "scrap" }),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{r}");
    let act = |what: &'static str, body: Value| {
        let app = e.app.clone();
        let inv = inv.clone();
        async move {
            post(
                &app,
                ADMIN,
                &format!("/supplier-invoices/{inv}/{what}"),
                body,
            )
            .await
        }
    };
    let (s, r) = act("dispute", json!({ "reason": "wrong price" })).await;
    assert_eq!(s, StatusCode::OK, "{r}");
    let (s, r) = act("reopen", json!({})).await;
    assert_eq!(s, StatusCode::OK, "{r}");
    let (s, r) = put(
        &e.app,
        ADMIN,
        &format!("/supplier-invoices/{inv}"),
        json!({ "lines": [{ "purchase_order_line_id": po["lines"][0]["id"], "quantity": "10",
                            "unit_price": "11.00", "vat_rate": "21" }] }),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{r}");
    let (s, r) = act("approve", json!({ "override_reason": "agreed" })).await;
    assert_eq!(s, StatusCode::OK, "{r}");

    let (s, _) = e.automatic_posting(true).await;
    assert_eq!(s, StatusCode::OK);
    let (s, report) = post(&e.app, ADMIN, "/accounting/backfill", json!({})).await;
    assert_eq!(s, StatusCode::OK, "{report}");
    assert_eq!(
        backfilled(&report, "replaced_invoice_lines"),
        (1, 1),
        "{report}"
    );
    let valued: Decimal = sqlx::query_scalar(
        "SELECT COALESCE(SUM(value), 0) FROM inventory.product_costs WHERE company_id = $1::uuid",
    )
    .bind(COMPANY)
    .fetch_one(&e.db)
    .await
    .unwrap();
    let in_ledger = balance(&e, "1200").await;
    assert!(
        (in_ledger - money(valued)).abs() < Decimal::new(10, 2),
        "{in_ledger} vs {valued}"
    );
    let (s, again) = post(&e.app, ADMIN, "/accounting/backfill", json!({})).await;
    assert_eq!(s, StatusCode::OK, "{again}");
    assert_eq!(again["entries"], 0, "{again}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_revaluation_older_than_the_last_backfilled_one_is_posted_when_its_line_is_replaced(
    db: PgPool,
) {
    let e = Env::new(db).await;
    let invoice_action = |inv: String, what: &'static str, body: Value| {
        let app = e.app.clone();
        async move {
            post(
                &app,
                ADMIN,
                &format!("/supplier-invoices/{inv}/{what}"),
                body,
            )
            .await
        }
    };
    let scrap = |quantity: &'static str| {
        let app = e.app.clone();
        let main = e.main.clone();
        async move {
            let (s, r) = post(
                &app,
                STORES,
                "/inventory/issues",
                json!({ "id": uid(), "product_id": FRAME, "location_id": main,
                        "quantity": quantity, "reason": "scrap" }),
            )
            .await;
            assert_eq!(s, StatusCode::CREATED, "{r}");
        }
    };
    let replace_lines = |inv: String, po: Value, price: &'static str| {
        let app = e.app.clone();
        async move {
            let (s, r) = put(
                &app,
                ADMIN,
                &format!("/supplier-invoices/{inv}"),
                json!({ "lines": [{ "purchase_order_line_id": po["lines"][0]["id"],
                                    "quantity": "10", "unit_price": price, "vat_rate": "21" }] }),
            )
            .await;
            assert_eq!(s, StatusCode::OK, "{r}");
        }
    };

    // Invoice A is revalued and disputed first; its lines are still there at the first backfill.
    let po_a = approved_order(&e, "RLA", "EUR", &[("10", "10.00")]).await;
    receive(&e, &po_a, &[(0, "10")]).await;
    let a = approved_invoice(&e, &po_a, "RLA-1", &[(0, "10", "12.00")]).await;
    scrap("5").await;
    let (s, r) = invoice_action(a.clone(), "dispute", json!({ "reason": "wrong price" })).await;
    assert_eq!(s, StatusCode::OK, "{r}");
    // Invoice B's lines are replaced later in time, so its revaluations come after A's.
    let po_b = approved_order(&e, "RLB", "EUR", &[("10", "10.00")]).await;
    receive(&e, &po_b, &[(0, "10")]).await;
    let b = approved_invoice(&e, &po_b, "RLB-1", &[(0, "10", "12.00")]).await;
    scrap("5").await;
    let (s, r) = invoice_action(b.clone(), "dispute", json!({ "reason": "wrong price" })).await;
    assert_eq!(s, StatusCode::OK, "{r}");
    let (s, r) = invoice_action(b.clone(), "reopen", json!({})).await;
    assert_eq!(s, StatusCode::OK, "{r}");
    replace_lines(b.clone(), po_b.clone(), "11.00").await;
    let (s, r) = invoice_action(b.clone(), "approve", json!({ "override_reason": "agreed" })).await;
    assert_eq!(s, StatusCode::OK, "{r}");

    let (s, _) = e.automatic_posting(true).await;
    assert_eq!(s, StatusCode::OK);
    let (s, report) = post(&e.app, ADMIN, "/accounting/backfill", json!({})).await;
    assert_eq!(s, StatusCode::OK, "{report}");
    assert_eq!(
        backfilled(&report, "replaced_invoice_lines"),
        (1, 1),
        "{report}"
    );

    // A's lines are replaced only now: its older revaluations are posted by the next run.
    let (s, r) = invoice_action(a.clone(), "reopen", json!({})).await;
    assert_eq!(s, StatusCode::OK, "{r}");
    replace_lines(a.clone(), po_a.clone(), "11.00").await;
    let (s, report) = post(&e.app, ADMIN, "/accounting/backfill", json!({})).await;
    assert_eq!(s, StatusCode::OK, "{report}");
    assert_eq!(
        backfilled(&report, "replaced_invoice_lines"),
        (1, 1),
        "{report}"
    );
    let valued: Decimal = sqlx::query_scalar(
        "SELECT COALESCE(SUM(value), 0) FROM inventory.product_costs WHERE company_id = $1::uuid",
    )
    .bind(COMPANY)
    .fetch_one(&e.db)
    .await
    .unwrap();
    let in_ledger = balance(&e, "1200").await;
    assert!(
        (in_ledger - money(valued)).abs() < Decimal::new(10, 2),
        "{in_ledger} vs {valued}"
    );
    let (s, again) = post(&e.app, ADMIN, "/accounting/backfill", json!({})).await;
    assert_eq!(s, StatusCode::OK, "{again}");
    assert_eq!(again["entries"], 0, "{again}");
}

async fn export_file(e: &Env, export: &Value) -> (axum::http::HeaderMap, String) {
    let (s, headers, body) = raw(
        &e.app,
        Who::Staff(ADMIN),
        Method::GET,
        &format!("/api/v1/accounting/exports/{}/file", id(export)),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    (headers, String::from_utf8(body).unwrap())
}

/// Each posted entry is exported once, with its partner; the file stays downloadable.
#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn posted_entries_are_exported_once(db: PgPool) {
    let e = Env::new(db).await;
    let (s, _) = e.automatic_posting(true).await;
    assert_eq!(s, StatusCode::OK);
    stock_in(&e, PROFILE, "4", "3.00").await;
    let note = e.shipped("3").await;
    let draft = e.invoice_draft(&note, "1").await;
    let (s, invoice) = e.post_document(&draft).await;
    assert_eq!(s, StatusCode::OK, "{invoice}");
    // A draft is not exported.
    let (s, draft_entry) = post(
        &e.app,
        ADMIN,
        "/accounting/entries",
        json!({ "journal_id": e.journal("GEN").await, "entry_date": "2027-01-10",
                "lines": [
                    { "account_id": e.account("1100").await, "debit": "5", "credit": "0" },
                    { "account_id": e.account("4000").await, "debit": "0", "credit": "5" },
                ] }),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{draft_entry}");

    let posted: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM accounting.journal_entries
          WHERE company_id = $1::uuid AND status = 'posted'",
    )
    .bind(COMPANY)
    .fetch_one(&e.db)
    .await
    .unwrap();
    assert_eq!(posted, 2, "the stock receipt and the invoice");
    let (s, pending) = get(&e.app, ADMIN, "/accounting/exports/pending").await;
    assert_eq!(s, StatusCode::OK, "{pending}");
    assert_eq!(pending["entries"], posted, "{pending}");

    let (s, export) = post(
        &e.app,
        ADMIN,
        "/accounting/exports",
        json!({ "format": "csv" }),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{export}");
    assert_eq!(export["number"], 1);
    assert_eq!(export["entries"], posted);
    assert_eq!(export["filename"], "ledger-export-1.csv");
    let (headers, csv) = export_file(&e, &export).await;
    assert!(headers[header_name()]
        .to_str()
        .unwrap()
        .starts_with("text/csv"));
    let doc = &invoice["document"];
    let customer_code: String =
        sqlx::query_scalar("SELECT code FROM crm.customers WHERE id = $1::uuid")
            .bind(ALPHA)
            .fetch_one(&e.db)
            .await
            .unwrap();
    let receivable = csv
        .lines()
        .find(|l| l.contains(doc["number"].as_str().unwrap()) && l.contains(",1100,"))
        .unwrap_or_else(|| panic!("the receivable line: {csv}"));
    assert!(
        receivable.contains(&format!(",customer,{customer_code},")),
        "{receivable}"
    );
    assert_eq!(
        csv.lines().count() as i64 - 1,
        export["lines"].as_i64().unwrap()
    );

    // Nothing is left: a second export is refused, and the first can be downloaded again.
    let (s, body) = post(
        &e.app,
        ADMIN,
        "/accounting/exports",
        json!({ "format": "xml" }),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    let (_, again) = export_file(&e, &export).await;
    assert_eq!(again, csv);

    // What is posted since goes into the next one.
    stock_in(&e, FRAME, "2", "10.00").await;
    let (s, export2) = post(
        &e.app,
        ADMIN,
        "/accounting/exports",
        json!({ "format": "xml" }),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{export2}");
    assert_eq!(export2["number"], 2);
    assert_eq!(export2["entries"], 1);
    let (headers, xml) = export_file(&e, &export2).await;
    assert!(headers[header_name()]
        .to_str()
        .unwrap()
        .starts_with("application/xml"));
    assert!(xml.contains("<LedgerExport "), "{xml}");
    assert_eq!(xml.matches("<Entry ").count(), 1, "{xml}");

    let (s, list) = get(&e.app, ADMIN, "/accounting/exports").await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(list[0]["number"], 2);
    assert_eq!(list[1]["number"], 1);
    // Exports are a record of what was sent.
    assert!(sqlx::query("DELETE FROM accounting.exported_entries")
        .execute(&e.db)
        .await
        .is_err());
}

fn header_name() -> axum::http::header::HeaderName {
    axum::http::header::CONTENT_TYPE
}

/// The filters choose the journals and the dates; the rest waits for a later export.
#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn an_export_takes_only_the_journals_and_dates_asked(db: PgPool) {
    let e = Env::new(db).await;
    let (s, _) = e.automatic_posting(true).await;
    assert_eq!(s, StatusCode::OK);
    stock_in(&e, PROFILE, "4", "3.00").await;
    let note = e.shipped("2").await;
    let draft = e.invoice_draft(&note, "1").await;
    let (s, invoice) = e.post_document(&draft).await;
    assert_eq!(s, StatusCode::OK, "{invoice}");
    let sales = e.journal("SAL").await;

    let (s, pending) = get(
        &e.app,
        ADMIN,
        &format!("/accounting/exports/pending?journal_id={sales}"),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{pending}");
    assert_eq!(pending["entries"], 1, "{pending}");
    let date = invoice["document"]["document_date"].as_str().unwrap();
    let (s, none) = get(
        &e.app,
        ADMIN,
        &format!("/accounting/exports/pending?journal_id={sales}&to=2000-01-01"),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(none["entries"], 0);

    let (s, export) = post(
        &e.app,
        ADMIN,
        "/accounting/exports",
        json!({ "format": "csv", "journal_ids": [sales], "from": date, "to": date }),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{export}");
    assert_eq!(export["entries"], 1);
    assert_eq!(export["journal_ids"][0], sales);
    // The stock entry is still to be exported.
    let (_, rest) = get(&e.app, ADMIN, "/accounting/exports/pending").await;
    assert_eq!(rest["entries"], 1, "{rest}");

    let (s, body) = post(
        &e.app,
        ADMIN,
        "/accounting/exports",
        json!({ "format": "csv", "from": "2027-02-01", "to": "2027-01-01" }),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    let (s, body) = post(
        &e.app,
        ADMIN,
        "/accounting/exports",
        json!({ "format": "pdf" }),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    // Exporting marks entries as sent: it needs the right to post.
    let (s, body) = post(
        &e.app,
        STORES,
        "/accounting/exports",
        json!({ "format": "csv" }),
    )
    .await;
    assert_eq!(s, StatusCode::FORBIDDEN, "{body}");
}

/// The open items of a document's entries.
async fn open_items_of(e: &Env, partner_type: &str, source: &str) -> Vec<Value> {
    let (s, items) = get(
        &e.app,
        ADMIN,
        &format!("/accounting/open-items?partner_type={partner_type}"),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{items}");
    items
        .as_array()
        .unwrap()
        .iter()
        .filter(|i| i["source_id"] == source)
        .cloned()
        .collect()
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_supplier_invoice_is_paid_when_payments_settle_its_approval(db: PgPool) {
    let e = Env::new(db).await;
    let (s, _) = e.automatic_posting(true).await;
    assert_eq!(s, StatusCode::OK);
    let po = approved_order(&e, "PS1", "EUR", &[("4", "25")]).await;
    receive(&e, &po, &[(0, "4")]).await;
    let inv = approved_invoice(&e, &po, "PS-1", &[(0, "4", "25")]).await;
    let state = |inv: String| {
        let app = e.app.clone();
        async move {
            let (s, d) = get(&app, ADMIN, &format!("/supplier-invoices/{inv}")).await;
            assert_eq!(s, StatusCode::OK, "{d}");
            (d["payment_state"].clone(), d["amount_due"].clone())
        }
    };
    assert_eq!(
        state(inv.clone()).await,
        (json!("not_paid"), json!("121.00"))
    );
    let payable = open_items_of(&e, "supplier", &inv).await;
    assert_eq!(payable.len(), 1, "{payable:?}");
    let bank = e.journal("BNK").await;
    let pay = |amount: &'static str| {
        let app = e.app.clone();
        let body = json!({
            "partner_type": "supplier", "partner_id": po["supplier_id"],
            "journal_id": bank, "date": tradocraft_core::today(), "amount": amount,
            "reference": "WIRE", "line_ids": [payable[0]["line_id"]]
        });
        async move {
            let (s, p) = post(&app, ADMIN, "/accounting/payments", body).await;
            assert_eq!(s, StatusCode::CREATED, "{p}");
            p
        }
    };
    let first = pay("21").await;
    assert_eq!(
        state(inv.clone()).await,
        (json!("partial"), json!("100.00"))
    );
    let listed = |filter: &'static str| {
        let app = e.app.clone();
        async move {
            let (s, page) = get(
                &app,
                ADMIN,
                &format!("/supplier-invoices?payment_state={filter}"),
            )
            .await;
            assert_eq!(s, StatusCode::OK, "{page}");
            page["items"]
                .as_array()
                .unwrap()
                .iter()
                .map(id)
                .collect::<Vec<_>>()
        }
    };
    assert_eq!(listed("partial").await, vec![inv.clone()]);
    assert!(listed("paid").await.is_empty());
    let (s, bad) = get(&e.app, ADMIN, "/supplier-invoices?payment_state=settled").await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{bad}");
    // A paid invoice is not disputed while its payments are matched with it.
    let (s, refused) = post(
        &e.app,
        ADMIN,
        &format!("/supplier-invoices/{inv}/dispute"),
        json!({ "reason": "wrong" }),
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT, "{refused}");
    let second = pay("100").await;
    assert_eq!(state(inv.clone()).await, (json!("paid"), json!("0.00")));
    assert_eq!(listed("paid").await, vec![inv.clone()]);

    // Undoing the payments' matching opens it again; a dispute then settles the approval with its
    // withdrawal, so neither stays open.
    for p in [&first, &second] {
        let (s, _) = delete(
            &e.app,
            ADMIN,
            &format!("/accounting/reconciliations/{}", id(&p["reconciliation"])),
        )
        .await;
        assert_eq!(s, StatusCode::NO_CONTENT);
    }
    assert_eq!(
        state(inv.clone()).await,
        (json!("not_paid"), json!("121.00"))
    );
    let (s, d) = post(
        &e.app,
        ADMIN,
        &format!("/supplier-invoices/{inv}/dispute"),
        json!({ "reason": "wrong" }),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{d}");
    assert_eq!(d["payment_state"], Value::Null);
    assert!(open_items_of(&e, "supplier", &inv).await.is_empty());
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn credit_notes_and_payments_settle_invoices_on_the_account_they_were_booked_on(db: PgPool) {
    let e = Env::new(db).await;
    let customer_doc = |doc: String| {
        let app = e.app.clone();
        async move {
            let (s, d) = get(&app, ADMIN, &format!("/customer-invoices/{doc}")).await;
            assert_eq!(s, StatusCode::OK, "{d}");
            d["document"].clone()
        }
    };
    let credit = |invoice: Value| {
        let app = e.app.clone();
        async move {
            let (s, c) = post(
                &app,
                ADMIN,
                "/customer-invoices/credits",
                json!({
                    "invoice_id": id(&invoice["document"]),
                    "document_date": tradocraft_core::today(),
                    "reason": "One returned",
                    "lines": [{ "invoice_line_id": id(&invoice["lines"][0]), "quantity": "1" }]
                }),
            )
            .await;
            assert_eq!(s, StatusCode::OK, "{c}");
            c
        }
    };

    // An invoice posted while automatic posting was off, and its credit note posted after the
    // switch: the backfill brings the invoice in and matches it with the credit note.
    let note = e.shipped("2").await;
    let draft = e.invoice_draft(&note, "2").await;
    let (s, early) = e.post_document(&draft).await;
    assert_eq!(s, StatusCode::OK, "{early}");
    let (s, _) = e.automatic_posting(true).await;
    assert_eq!(s, StatusCode::OK);
    let (s, early_credit) = e.post_document(&credit(early.clone()).await).await;
    assert_eq!(s, StatusCode::OK, "{early_credit}");
    assert_eq!(early_credit["document"]["payment_state"], "not_paid");
    let (s, r) = post(&e.app, ADMIN, "/accounting/backfill", json!({})).await;
    assert_eq!(s, StatusCode::OK, "{r}");
    let early_doc = customer_doc(id(&early["document"])).await;
    assert_eq!(early_doc["payment_state"], "partial", "{early_doc}");
    let early_credit = customer_doc(id(&early_credit["document"])).await;
    assert_eq!(early_credit["payment_state"], "paid", "{early_credit}");

    // The receivable is remapped after an invoice was booked: its credit note and its payment
    // still go to the account it was booked on, and settle it.
    let note = e.shipped("3").await;
    let draft = e.invoice_draft(&note, "3").await;
    let (s, invoice) = e.post_document(&draft).await;
    assert_eq!(s, StatusCode::OK, "{invoice}");
    let doc = id(&invoice["document"]);
    let (s, other) = post(
        &e.app,
        ADMIN,
        "/accounting/accounts",
        json!({ "code": "1101", "name": "Trade receivables, new", "kind": "asset",
                "subkind": "receivable", "reconcilable": true }),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{other}");
    sqlx::query(
        "UPDATE accounting.account_mappings SET account_id = $2::uuid
          WHERE company_id = $1::uuid AND role = 'receivable'",
    )
    .bind(COMPANY)
    .bind(id(&other))
    .execute(&e.db)
    .await
    .unwrap();
    let (s, c) = e.post_document(&credit(invoice.clone()).await).await;
    assert_eq!(s, StatusCode::OK, "{c}");
    let centry = e
        .entry_of("customer_credit_note", &id(&c["document"]))
        .await
        .expect("the credit note's entry");
    assert_eq!(
        on(&centry, &e.account("1100").await),
        (Decimal::ZERO, dec(&c["document"]["gross_total"]))
    );
    assert_eq!(c["document"]["payment_state"], "paid", "{c}");
    let d = customer_doc(doc.clone()).await;
    assert_eq!(d["payment_state"], "partial", "{d}");
    let open = open_items_of(&e, "customer", &doc).await;
    assert_eq!(open.len(), 1, "{open:?}");
    let (s, p) = post(
        &e.app,
        ADMIN,
        "/accounting/payments",
        json!({
            "partner_type": "customer", "partner_id": ALPHA,
            "journal_id": e.journal("BNK").await, "date": tradocraft_core::today(),
            "amount": d["amount_due"], "reference": "RECEIPT",
            "line_ids": [open[0]["line_id"]]
        }),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{p}");
    let d = customer_doc(doc.clone()).await;
    assert_eq!(d["payment_state"], "paid", "{d}");

    // An account that stops being reconcilable keeps what its documents show.
    sqlx::query(
        "UPDATE accounting.accounts SET reconcilable = false
          WHERE company_id = $1::uuid AND code = '1100'",
    )
    .bind(COMPANY)
    .execute(&e.db)
    .await
    .unwrap();
    let d = customer_doc(doc).await;
    assert_eq!(d["payment_state"], "paid", "{d}");
    let early_doc = customer_doc(id(&early["document"])).await;
    assert_eq!(early_doc["payment_state"], "partial", "{early_doc}");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_retired_receivable_a_foreign_account_and_an_unmatched_pair_are_handled(db: PgPool) {
    let e = Env::new(db).await;
    let (s, _) = e.automatic_posting(true).await;
    assert_eq!(s, StatusCode::OK);
    let credit = |invoice: Value| {
        let app = e.app.clone();
        async move {
            let (s, c) = post(
                &app,
                ADMIN,
                "/customer-invoices/credits",
                json!({
                    "invoice_id": id(&invoice["document"]),
                    "document_date": tradocraft_core::today(),
                    "reason": "One returned",
                    "lines": [{ "invoice_line_id": id(&invoice["lines"][0]), "quantity": "1" }]
                }),
            )
            .await;
            assert_eq!(s, StatusCode::OK, "{c}");
            c
        }
    };

    // A credit note and its invoice that were left unmatched are matched by the next backfill.
    let note = e.shipped("2").await;
    let draft = e.invoice_draft(&note, "2").await;
    let (s, first) = e.post_document(&draft).await;
    assert_eq!(s, StatusCode::OK, "{first}");
    let (s, first_credit) = e.post_document(&credit(first.clone()).await).await;
    assert_eq!(s, StatusCode::OK, "{first_credit}");
    assert_eq!(first_credit["document"]["payment_state"], "paid");
    let reconciliation: Uuid = sqlx::query_scalar(
        "SELECT r.reconciliation_id FROM accounting.reconciliation_lines r
           JOIN accounting.journal_lines l ON l.company_id = r.company_id AND l.id = r.line_id
           JOIN accounting.journal_entries j ON j.company_id = l.company_id AND j.id = l.entry_id
          WHERE j.company_id = $1::uuid AND j.source_type = 'customer_credit_note'
            AND j.source_id = $2::uuid",
    )
    .bind(COMPANY)
    .bind(id(&first_credit["document"]))
    .fetch_one(&e.db)
    .await
    .unwrap();
    let (s, _) = delete(
        &e.app,
        ADMIN,
        &format!("/accounting/reconciliations/{reconciliation}"),
    )
    .await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    let state = |doc: String| {
        let app = e.app.clone();
        async move {
            let (_, d) = get(&app, ADMIN, &format!("/customer-invoices/{doc}")).await;
            d["document"]["payment_state"].clone()
        }
    };
    assert_eq!(state(id(&first_credit["document"])).await, "not_paid");
    let (s, r) = post(&e.app, ADMIN, "/accounting/backfill", json!({})).await;
    assert_eq!(s, StatusCode::OK, "{r}");
    assert_eq!(state(id(&first_credit["document"])).await, "paid");
    assert_eq!(state(id(&first["document"])).await, "partial");

    // A payment settles items on the receivable they were booked on, but not a partner line of
    // another kind of account: that one is not taken as the payment's account.
    let (s, draft) = post(
        &e.app,
        ADMIN,
        "/accounting/entries",
        json!({ "journal_id": e.journal("GEN").await, "entry_date": tradocraft_core::today(),
                "reference": "ODD", "lines": [
                    { "account_id": e.account("2000").await, "debit": "10.00",
                      "partner_type": "customer", "partner_id": ALPHA },
                    { "account_id": e.account("4000").await, "credit": "10.00" }] }),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{draft}");
    let (s, odd) = post(
        &e.app,
        ADMIN,
        &format!("/accounting/entries/{}/post", id(&draft)),
        json!({}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{odd}");
    let odd_line = odd["lines"]
        .as_array()
        .unwrap()
        .iter()
        .find(|l| l["partner_id"] == ALPHA)
        .unwrap()["id"]
        .clone();
    let (s, refused) = post(
        &e.app,
        ADMIN,
        "/accounting/payments",
        json!({
            "partner_type": "customer", "partner_id": ALPHA,
            "journal_id": e.journal("BNK").await, "date": tradocraft_core::today(),
            "amount": "10.00", "reference": "ODD", "line_ids": [odd_line]
        }),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{refused}");
    assert!(
        refused["message"]
            .as_str()
            .unwrap()
            .contains("on one account"),
        "{refused}"
    );

    // The receivable an invoice was booked on is remapped and deactivated: its credit note goes
    // to the current receivable, and both stay open for the accountant.
    let note = e.shipped("3").await;
    let draft = e.invoice_draft(&note, "3").await;
    let (s, invoice) = e.post_document(&draft).await;
    assert_eq!(s, StatusCode::OK, "{invoice}");
    let (s, other) = post(
        &e.app,
        ADMIN,
        "/accounting/accounts",
        json!({ "code": "1101", "name": "Trade receivables, new", "kind": "asset",
                "subkind": "receivable", "reconcilable": true }),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{other}");
    sqlx::query(
        "UPDATE accounting.account_mappings SET account_id = $2::uuid
          WHERE company_id = $1::uuid AND role = 'receivable'",
    )
    .bind(COMPANY)
    .bind(id(&other))
    .execute(&e.db)
    .await
    .unwrap();
    sqlx::query(
        "UPDATE accounting.accounts SET active = false WHERE company_id = $1::uuid AND code = '1100'",
    )
    .bind(COMPANY)
    .execute(&e.db)
    .await
    .unwrap();
    let (s, c) = e.post_document(&credit(invoice.clone()).await).await;
    assert_eq!(s, StatusCode::OK, "{c}");
    let centry = e
        .entry_of("customer_credit_note", &id(&c["document"]))
        .await
        .expect("the credit note's entry");
    assert_eq!(
        on(&centry, &id(&other)),
        (Decimal::ZERO, dec(&c["document"]["gross_total"]))
    );
    assert_eq!(c["document"]["payment_state"], "not_paid", "{c}");
    assert_eq!(state(id(&invoice["document"])).await, "not_paid");
}

/// Registers a credit note of the invoice for (invoice line index, quantity, unit price).
async fn credit_note(
    e: &Env,
    inv: &str,
    number: &str,
    lines: &[(usize, &str, Option<&str>)],
) -> (StatusCode, Value) {
    let (s, d) = get(&e.app, ADMIN, &format!("/supplier-invoices/{inv}")).await;
    assert_eq!(s, StatusCode::OK, "{d}");
    let lines: Vec<Value> = lines
        .iter()
        .map(|(i, q, p)| {
            json!({ "credited_line_id": d["lines"][*i]["id"], "quantity": q, "unit_price": p })
        })
        .collect();
    post(
        &e.app,
        ADMIN,
        &format!("/supplier-invoices/{inv}/credit-notes"),
        json!({ "invoice_number": number, "invoice_date": tradocraft_core::today(),
                "lines": lines }),
    )
    .await
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_supplier_credit_note_credits_its_invoice_and_settles_it(db: PgPool) {
    let e = Env::new(db).await;
    let (s, _) = e.automatic_posting(true).await;
    assert_eq!(s, StatusCode::OK);
    let po = approved_order(&e, "CN1", "EUR", &[("4", "25")]).await;
    receive(&e, &po, &[(0, "4")]).await;
    let inv = approved_invoice(&e, &po, "CN-INV", &[(0, "4", "25")]).await;

    // Only an approved invoice is credited, and only its own lines.
    let (s, refused) = post(
        &e.app,
        ADMIN,
        &format!("/supplier-invoices/{inv}/credit-notes"),
        json!({ "invoice_number": "X", "invoice_date": tradocraft_core::today(),
                "lines": [{ "credited_line_id": uid(), "quantity": "1" }] }),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{refused}");

    // A credit note of one frame at the invoice price: 25.00 net, 5.25 VAT.
    let (s, note) = credit_note(&e, &inv, "CN-1", &[(0, "1", None)]).await;
    assert_eq!(s, StatusCode::CREATED, "{note}");
    assert_eq!(note["kind"], "credit_note");
    assert_eq!(note["credited_invoice_id"], inv.as_str());
    let (_, invoice) = get(&e.app, ADMIN, &format!("/supplier-invoices/{inv}")).await;
    assert_eq!(note["credited_invoice_number"], invoice["number"]);
    assert_eq!(note["purchase_order_id"], Value::Null);
    assert_eq!(note["gross_total"], "30.25");
    assert_eq!(note["match_report"]["matched"], true);
    let note_id = id(&note);
    // The lines of a credit note are not replaced; those of its invoice are kept too.
    let (s, refused) = put(
        &e.app,
        ADMIN,
        &format!("/supplier-invoices/{note_id}"),
        json!({ "lines": [] }),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{refused}");

    // A second draft that, with the first, would credit more than the line billed.
    let (s, too_much) = credit_note(&e, &inv, "CN-2", &[(0, "4", None)]).await;
    assert_eq!(s, StatusCode::CREATED, "{too_much}");

    let (s, approved) = post(
        &e.app,
        ADMIN,
        &format!("/supplier-invoices/{note_id}/approve"),
        json!({}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{approved}");
    assert_eq!(approved["status"], "approved");
    let (s, refused) = post(
        &e.app,
        ADMIN,
        &format!("/supplier-invoices/{}/approve", id(&too_much)),
        json!({ "override_reason": "agreed" }),
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT, "{refused}");
    let (s, report) = post(
        &e.app,
        ADMIN,
        &format!("/supplier-invoices/{}/submit-match", id(&too_much)),
        json!({}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{report}");
    assert_eq!(
        report["match_report"]["lines"][0]["status"],
        "over_credited"
    );

    // The credit note debits the payable and credits VAT and the price difference.
    let entries = entries_of(&e, "supplier_credit_note", &note_id).await;
    assert_eq!(entries.len(), 1);
    let entry = &entries[0];
    assert_eq!(entry["journal_code"], "PUR");
    let d = |v: i64| Decimal::new(v, 2);
    assert_eq!(
        on(entry, &e.account("2000").await),
        (d(3025), Decimal::ZERO)
    );
    assert_eq!(on(entry, &e.account("1300").await), (Decimal::ZERO, d(525)));
    assert_eq!(
        on(entry, &e.account("5100").await),
        (Decimal::ZERO, d(2500))
    );

    // It settles that much of the invoice; nothing of it stays open.
    let (s, invoice) = get(&e.app, ADMIN, &format!("/supplier-invoices/{inv}")).await;
    assert_eq!(s, StatusCode::OK, "{invoice}");
    assert_eq!(invoice["payment_state"], "partial");
    assert_eq!(invoice["amount_due"], "90.75");
    assert_eq!(approved["payment_state"], "paid");
    assert!(open_items_of(&e, "supplier", &note_id).await.is_empty());
    let (s, page) = get(
        &e.app,
        ADMIN,
        &format!("/supplier-invoices?kind=credit_note&credited_invoice_id={inv}"),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{page}");
    assert_eq!(page["total"], 2);

    // The invoice is not disputed, edited or deleted while it has credit notes.
    let (s, refused) = post(
        &e.app,
        ADMIN,
        &format!("/supplier-invoices/{inv}/dispute"),
        json!({ "reason": "wrong" }),
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT, "{refused}");
    assert!(refused.to_string().contains("credit notes"), "{refused}");

    // Disputing the credit note withdraws it and undoes its matching with the invoice.
    let (s, disputed) = post(
        &e.app,
        ADMIN,
        &format!("/supplier-invoices/{note_id}/dispute"),
        json!({ "reason": "sent by mistake" }),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{disputed}");
    assert_eq!(disputed["payment_state"], Value::Null);
    let entries = entries_of(&e, "supplier_credit_note", &note_id).await;
    assert_eq!(entries.len(), 2);
    assert_eq!(
        on(&entries[1], &e.account("2000").await),
        (Decimal::ZERO, d(3025))
    );
    let (s, invoice) = get(&e.app, ADMIN, &format!("/supplier-invoices/{inv}")).await;
    assert_eq!(s, StatusCode::OK, "{invoice}");
    assert_eq!(invoice["payment_state"], "not_paid");
    assert_eq!(invoice["amount_due"], "121.00");
    assert!(open_items_of(&e, "supplier", &note_id).await.is_empty());

    // With no approved credit note left, the invoice can be disputed; its drafts then keep it
    // from being deleted.
    let (s, d2) = post(
        &e.app,
        ADMIN,
        &format!("/supplier-invoices/{inv}/dispute"),
        json!({ "reason": "wrong" }),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{d2}");
    let (s, reopened) = post(
        &e.app,
        ADMIN,
        &format!("/supplier-invoices/{inv}/reopen"),
        json!({}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{reopened}");
    let (s, refused) = delete(&e.app, ADMIN, &format!("/supplier-invoices/{inv}")).await;
    assert_eq!(s, StatusCode::CONFLICT, "{refused}");
    // A credit note of a disputed note's invoice cannot be approved while it is not approved.
    let (s, refused) = post(
        &e.app,
        ADMIN,
        &format!("/supplier-invoices/{note_id}/reopen"),
        json!({}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{refused}");
    let (s, refused) = post(
        &e.app,
        ADMIN,
        &format!("/supplier-invoices/{note_id}/approve"),
        json!({}),
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT, "{refused}");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_backfill_posts_a_supplier_credit_note_after_its_invoice(db: PgPool) {
    let e = Env::new(db).await;
    let po = approved_order(&e, "CN2", "EUR", &[("2", "50")]).await;
    receive(&e, &po, &[(0, "2")]).await;
    let inv = approved_invoice(&e, &po, "CN2-INV", &[(0, "2", "50")]).await;
    let (s, note) = credit_note(&e, &inv, "CN2-1", &[(0, "1", Some("10"))]).await;
    assert_eq!(s, StatusCode::CREATED, "{note}");
    let (s, approved) = post(
        &e.app,
        ADMIN,
        &format!("/supplier-invoices/{}/approve", id(&note)),
        json!({}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{approved}");
    assert_eq!(approved["payment_state"], Value::Null);

    let (s, _) = e.automatic_posting(true).await;
    assert_eq!(s, StatusCode::OK);
    let (s, report) = post(&e.app, ADMIN, "/accounting/backfill", json!({})).await;
    assert_eq!(s, StatusCode::OK, "{report}");
    assert_eq!(backfilled(&report, "supplier_credit_note").0, 1, "{report}");
    let (s, invoice) = get(&e.app, ADMIN, &format!("/supplier-invoices/{inv}")).await;
    assert_eq!(s, StatusCode::OK, "{invoice}");
    assert_eq!(invoice["amount_due"], "108.90");
    let (s, note) = get(&e.app, ADMIN, &format!("/supplier-invoices/{}", id(&note))).await;
    assert_eq!(s, StatusCode::OK, "{note}");
    assert_eq!(note["payment_state"], "paid");
}

/// (code of the analytic account, debit, credit) of the lines of an entry that have one.
fn tagged(entry: &Value) -> Vec<(String, Decimal, Decimal)> {
    let mut found: Vec<_> = entry["lines"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|l| {
            l["analytics"].as_array().unwrap().iter().map(|a| {
                (
                    a["analytic_code"].as_str().unwrap().to_string(),
                    dec(&l["debit"]),
                    dec(&l["credit"]),
                )
            })
        })
        .collect();
    found.sort();
    found
}

/// Purchase orders and invoice lines with a cost centre and a project (ADR 0147).
#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn orders_and_invoices_of_a_project_count_against_its_budget(db: PgPool) {
    let e = Env::new(db).await;
    let (s, _) = e.automatic_posting(true).await;
    assert_eq!(s, StatusCode::OK);
    let d = |s: &str| s.parse::<Decimal>().unwrap();
    let ok = |r: (StatusCode, Value)| {
        assert!(r.0.is_success(), "{}: {}", r.0, r.1);
        r.1
    };
    let refused = |r: (StatusCode, Value), status: StatusCode| {
        assert_eq!(r.0, status, "{}", r.1);
    };

    // Those who order may choose from the values without reading the books.
    refused(
        get(&e.app, STORES, "/accounting/budgets").await,
        StatusCode::FORBIDDEN,
    );
    let dimensions = ok(get(&e.app, STORES, "/accounting/analytic-dimensions").await);
    let dimension = |code: &str| {
        let all = dimensions.as_array().unwrap();
        id(all.iter().find(|x| x["code"] == code).unwrap())
    };
    let value = |dimension: String, code: &'static str| {
        let app = e.app.clone();
        async move {
            let body = json!({ "dimension_id": dimension, "code": code, "name": code });
            let (s, v) = post(&app, ADMIN, "/accounting/analytic-accounts", body).await;
            assert_eq!(s, StatusCode::CREATED, "{v}");
            id(&v)
        }
    };
    let (c1, c2) = (
        value(dimension("cost_centre"), "C1").await,
        value(dimension("cost_centre"), "C2").await,
    );
    let p1 = value(dimension("project"), "P1").await;
    let values = ok(get(&e.app, STORES, "/accounting/analytic-accounts").await);
    assert_eq!(values.as_array().unwrap().len(), 3);

    let supplier = id(&ok(post(
        &e.app,
        ADMIN,
        "/suppliers",
        json!({ "name": "Supplier", "code": "AN1", "country": "be" }),
    )
    .await));
    let order = |quantity: &str, analytics: Value| {
        json!({ "supplier_id": supplier, "analytics": analytics,
        "lines": [{ "product_id": FRAME, "quantity": quantity, "unit_price": "10", "vat_rate": "21" }] })
    };
    for wrong in [json!([c1, c2]), json!([uid()])] {
        refused(
            post(&e.app, ADMIN, "/purchase-orders", order("1", wrong)).await,
            StatusCode::UNPROCESSABLE_ENTITY,
        );
    }
    let po = ok(post(
        &e.app,
        ADMIN,
        "/purchase-orders",
        order("30", json!([p1, c1])),
    )
    .await);
    let codes = |v: &Value| -> Vec<String> {
        let all = v["analytics"].as_array().unwrap();
        all.iter()
            .map(|a| a["code"].as_str().unwrap().into())
            .collect()
    };
    assert_eq!(codes(&po), ["C1", "P1"]);
    let uri = format!("/purchase-orders/{}", id(&po));
    // A change that does not name them keeps them.
    let po = ok(put(&e.app, ADMIN, &uri, json!({ "notes": "x" })).await);
    assert_eq!(codes(&po), ["C1", "P1"]);
    let changed = ok(put(&e.app, ADMIN, &uri, json!({ "analytics": [] })).await);
    assert!(codes(&changed).is_empty());
    ok(put(&e.app, ADMIN, &uri, json!({ "analytics": [c1, p1] })).await);

    // No fiscal year, no budget: nothing to go over.
    let check_uri = format!("{uri}/budget-check");
    let check = ok(get(&e.app, ADMIN, &check_uri).await);
    assert_eq!(check["values"], json!([]));

    let today = tradocraft_core::today();
    let years = ok(get(&e.app, ADMIN, "/accounting/fiscal-years").await);
    let year = years
        .as_array()
        .unwrap()
        .iter()
        .find(|y| {
            y["start_date"].as_str().unwrap() <= today.to_string().as_str()
                && y["end_date"].as_str().unwrap() >= today.to_string().as_str()
        })
        .map(id)
        .expect("the setup made the year of today");
    let budget = ok(post(
        &e.app,
        ADMIN,
        "/accounting/budgets",
        json!({ "fiscal_year_id": year, "name": "B" }),
    )
    .await);
    let budget_uri = format!("/accounting/budgets/{}", id(&budget["budget"]));
    let expense = e.account("6100").await;
    ok(post(
        &e.app,
        ADMIN,
        &format!("{budget_uri}/lines"),
        json!({ "account_id": expense, "analytics": [p1], "year_amount": "500" }),
    )
    .await);
    // A draft budget does not count yet, and is approved as it was read.
    assert_eq!(
        ok(get(&e.app, ADMIN, &check_uri).await)["values"],
        json!([])
    );
    let approve = format!("{budget_uri}/approve");
    refused(
        post(&e.app, ADMIN, &approve, json!({})).await,
        StatusCode::UNPROCESSABLE_ENTITY,
    );
    let version = ok(get(&e.app, ADMIN, &budget_uri).await)["budget"]["version"].clone();
    ok(post(&e.app, ADMIN, &approve, json!({ "version": version })).await);

    // 300 of 500; the cost centre has no budget, so it is not in the check.
    let check = ok(get(&e.app, ADMIN, &check_uri).await);
    assert_eq!(dec(&check["amount"]), d("300"));
    let only = |v: &Value| {
        assert_eq!(v["values"].as_array().unwrap().len(), 1, "{v}");
        v["values"][0].clone()
    };
    let of = only(&check);
    assert_eq!(of["name"], "P1 P1");
    assert_eq!(
        (
            dec(&of["exceeded_by"]),
            dec(&of["budget"]),
            dec(&of["used"])
        ),
        (d("0"), d("500"), d("0"))
    );
    let told = ok(get(&e.app, STORES, &check_uri).await);
    assert_eq!(told["values"], json!([]));
    ok(post(&e.app, ADMIN, &format!("{uri}/approve"), json!({})).await);

    // A second order of 250 goes over by 50; without the books only that is told.
    let second = ok(post(&e.app, ADMIN, "/purchase-orders", order("25", json!([p1]))).await);
    let second_uri = format!("/purchase-orders/{}", id(&second));
    let of = only(&ok(get(
        &e.app,
        STORES,
        &format!("{second_uri}/budget-check"),
    )
    .await));
    assert_eq!(dec(&of["exceeded_by"]), d("50"));
    assert_eq!((&of["budget"], &of["used"]), (&Value::Null, &Value::Null));
    // It is advice, and a cancelled order no longer counts.
    ok(post(&e.app, ADMIN, &format!("{second_uri}/approve"), json!({})).await);
    let report_uri = format!(
        "/purchase-orders/budget-report?dimension_id={}",
        dimension("project")
    );
    let row = |report: &Value| {
        let r = &report["rows"][0];
        ["budget", "actual", "received", "open", "available"].map(|k| dec(&r[k]))
    };
    let report = ok(get(&e.app, ADMIN, &report_uri).await);
    assert_eq!(row(&report), [d("500"), d("0"), d("0"), d("550"), d("-50")]);
    ok(post(&e.app, ADMIN, &format!("{second_uri}/cancel"), json!({})).await);
    refused(
        get(&e.app, STORES, &report_uri).await,
        StatusCode::FORBIDDEN,
    );

    // What is received moves from open to received: it is in stock, not in the expenses.
    receive(&e, &po, &[(0, "20")]).await;
    let report = ok(get(&e.app, ADMIN, &report_uri).await);
    assert_eq!(
        row(&report),
        [d("500"), d("0"), d("200"), d("100"), d("200")]
    );

    // The invoice takes them from the order. Billed at 11, with freight and a line of another
    // cost centre.
    let line = &po["lines"][0]["id"];
    let invoice = ok(post(
        &e.app,
        ADMIN,
        "/supplier-invoices",
        json!({ "purchase_order_id": id(&po), "invoice_number": "A-1", "invoice_date": today,
            "lines": [
                { "purchase_order_line_id": line, "quantity": "20", "unit_price": "11", "vat_rate": "21" },
                { "description": "Freight", "quantity": "1", "unit_price": "40", "vat_rate": "21" },
                { "description": "Permit", "quantity": "1", "unit_price": "15", "vat_rate": "21",
                  "analytics": [c2] },
                { "description": "Other", "quantity": "1", "unit_price": "5", "vat_rate": "21",
                  "analytics": [] } ] }),
    )
    .await);
    let of_lines = |inv: &Value| -> Vec<Vec<String>> {
        inv["lines"].as_array().unwrap().iter().map(codes).collect()
    };
    let expected: [&[&str]; 4] = [&["C1", "P1"], &["C1", "P1"], &["C2"], &[]];
    assert_eq!(of_lines(&invoice), expected);
    let inv_uri = format!("/supplier-invoices/{}", id(&invoice));
    // A program that does not know them sends the lines without: they stay as they are.
    let plain = json!({ "lines": [
        { "purchase_order_line_id": line, "quantity": "20", "unit_price": "11", "vat_rate": "21" },
        { "description": "Freight", "quantity": "1", "unit_price": "40", "vat_rate": "21" },
        { "description": "Permit", "quantity": "1", "unit_price": "15", "vat_rate": "21" },
        { "description": "Other", "quantity": "1", "unit_price": "5", "vat_rate": "21" } ] });
    let saved = ok(put(&e.app, ADMIN, &inv_uri, plain).await);
    assert_eq!(of_lines(&saved), expected);
    refused(
        put(
            &e.app,
            ADMIN,
            &inv_uri,
            json!({ "lines": [{ "description": "x", "quantity": "1", "unit_price": "1",
                                "analytics": [c1, c2] }] }),
        )
        .await,
        StatusCode::UNPROCESSABLE_ENTITY,
    );
    // Two lines of one order line, and the program takes the first one away: the other keeps its own.
    // When its quantity changes too it can be either of them, and takes those of the order.
    let of_order = |quantity: &str, unit_price: &str| {
        json!({ "purchase_order_line_id": line, "quantity": quantity, "unit_price": unit_price,
                "vat_rate": "21" })
    };
    let split = |first: Value, second: Value| {
        let (mut a, mut b) = (of_order("1", "11"), of_order("2", "11"));
        (a["analytics"], b["analytics"]) = (first, second);
        json!({ "purchase_order_id": id(&po), "invoice_number": "A-2", "invoice_date": today,
                "lines": [a, b] })
    };
    let other = ok(post(
        &e.app,
        ADMIN,
        "/supplier-invoices",
        split(json!([]), json!([c2])),
    )
    .await);
    let other_uri = format!("/supplier-invoices/{}", id(&other));
    let left = json!({ "lines": [of_order("2", "11")] });
    let saved = ok(put(&e.app, ADMIN, &other_uri, left).await);
    assert_eq!(of_lines(&saved), [["C2"]]);
    let both = json!({ "lines": split(json!([]), json!([c2]))["lines"] });
    ok(put(&e.app, ADMIN, &other_uri, both).await);
    let left = json!({ "lines": [of_order("3", "11")] });
    let saved = ok(put(&e.app, ADMIN, &other_uri, left).await);
    assert_eq!(of_lines(&saved), [["C1", "P1"]]);
    let (s, _) = req(&e.app, ADMIN, Method::DELETE, &other_uri, None).await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    // 20 frames leave stock first, so that the whole price difference is an expense.
    ok(post(
        &e.app,
        ADMIN,
        "/inventory/issues",
        json!({ "id": uid(), "product_id": FRAME, "location_id": e.main, "quantity": "20" }),
    )
    .await);
    let reason = json!({ "override_reason": "agreed" });
    ok(post(&e.app, ADMIN, &format!("{inv_uri}/approve"), reason).await);
    let entry = &entries_of(&e, "supplier_invoice", &id(&invoice)).await[0];
    let t = |code: &str, debit: &str, credit: &str| (code.to_string(), d(debit), d(credit));
    let booked = [
        t("C1", "20", "0"),
        t("C1", "40", "0"),
        t("C2", "15", "0"),
        t("P1", "20", "0"),
        t("P1", "40", "0"),
    ];
    assert_eq!(tagged(entry), booked);
    let report = ok(get(&e.app, ADMIN, &report_uri).await);
    assert_eq!(
        row(&report),
        [d("500"), d("60"), d("200"), d("100"), d("140")]
    );

    // A cost centre that is closed now does not keep its invoice from being credited or disputed.
    ok(put(
        &e.app,
        ADMIN,
        &format!("/accounting/analytic-accounts/{c1}"),
        json!({ "dimension_id": dimension("cost_centre"), "code": "C1", "name": "C1", "active": false }),
    )
    .await);
    // A credit note goes back to where its line was booked.
    let (s, note) = credit_note(&e, &id(&invoice), "CN-A", &[(1, "0.5", None)]).await;
    assert_eq!(s, StatusCode::CREATED);
    assert_eq!(of_lines(&note), [["C1", "P1"]]);
    let note_uri = format!("/supplier-invoices/{}", id(&note));
    ok(post(&e.app, ADMIN, &format!("{note_uri}/approve"), json!({})).await);
    let credit = &entries_of(&e, "supplier_credit_note", &id(&note)).await[0];
    assert_eq!(tagged(credit), [t("C1", "0", "20"), t("P1", "0", "20")]);
    let report = ok(get(&e.app, ADMIN, &report_uri).await);
    assert_eq!(row(&report)[1], d("40"));

    // Disputes take both back.
    for u in [&note_uri, &inv_uri] {
        ok(post(
            &e.app,
            ADMIN,
            &format!("{u}/dispute"),
            json!({ "reason": "wrong" }),
        )
        .await);
    }
    let report = ok(get(&e.app, ADMIN, &report_uri).await);
    assert_eq!(
        row(&report),
        [d("500"), d("0"), d("200"), d("100"), d("200")]
    );

    // And it is not chosen again.
    refused(
        post(&e.app, ADMIN, "/purchase-orders", order("1", json!([c1]))).await,
        StatusCode::UNPROCESSABLE_ENTITY,
    );
    let integrity = ok(get(&e.app, ADMIN, "/accounting/integrity").await);
    assert_eq!(integrity["ok"], true, "{integrity}");
}

/// Registers an invoice of a new supplier without an order; `more` adds to the request.
async fn invoice_from(e: &Env, code: &str, country: &str, lines: Value, more: Value) -> Value {
    let supplier = json!({ "name": format!("Supplier {code}"), "code": code, "country": country });
    let (s, supplier) = post(&e.app, ADMIN, "/suppliers", supplier).await;
    assert_eq!(s, StatusCode::CREATED, "{supplier}");
    let mut body = json!({ "supplier_id": id(&supplier), "invoice_number": format!("R-{code}"),
                           "invoice_date": tradocraft_core::today(), "lines": lines });
    let fields = more.as_object().unwrap().clone();
    body.as_object_mut().unwrap().extend(fields);
    let (s, inv) = post(&e.app, ADMIN, "/supplier-invoices", body).await;
    assert_eq!(s, StatusCode::CREATED, "{inv}");
    inv
}

async fn approve(e: &Env, inv: &Value) -> (StatusCode, Value) {
    let uri = format!("/supplier-invoices/{}/approve", id(inv));
    post(&e.app, ADMIN, &uri, json!({ "override_reason": "agreed" })).await
}

/// What the supplier charged no VAT on is owed by the company itself: due and deductible, next to
/// a payable of what the supplier asks (ADR 0150).
#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn reverse_charge_books_the_vat_due_and_deductible(db: PgPool) {
    let e = Env::new(db).await;
    assert_eq!(e.automatic_posting(true).await.0, StatusCode::OK);
    let (_, taxes) = get(&e.app, ADMIN, "/accounting/tax-mappings").await;
    let mapping = taxes.as_array().unwrap().iter().find(|t| {
        t["direction"] == "purchase"
            && t["vat_regime"] == "intra_eu"
            && dec(&t["vat_rate"]) == Decimal::from(21)
    });
    let mapping = mapping.expect("the setup adds it").clone();
    let mut tagged = mapping.clone();
    tagged["base_tags"] = json!(["86"]);
    tagged["tax_tags"] = json!(["59"]);
    tagged["due_tags"] = json!(["55"]);
    let uri = format!("/accounting/tax-mappings/{}", id(&mapping));
    let (s, v) = put(&e.app, ADMIN, &uri, tagged).await;
    assert_eq!(s, StatusCode::OK, "{v}");

    let lines = json!([{ "description": "Software", "quantity": "1", "unit_price": "100.10" },
                       { "description": "Support", "quantity": "1", "unit_price": "50" },
                       { "description": "Books", "quantity": "1", "unit_price": "10",
                         "reverse_charge_rate": "6" }]);
    let inv = invoice_from(&e, "RC1", "NL", lines, json!({})).await;
    assert_eq!(inv["vat_regime"], "intra_eu");
    assert_eq!(dec(&inv["gross_total"]), "160.10".parse().unwrap());
    assert_eq!(dec(&inv["vat_total"]), Decimal::ZERO);
    // 21% of 150.10 is 31.52, and 6% of 10.
    assert_eq!(dec(&inv["reverse_charge_vat"]), "32.12".parse().unwrap());
    let (s, v) = approve(&e, &inv).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let entry = &entries_of(&e, "supplier_invoice", &id(&inv)).await[0];
    let (deductible, due) = (e.account("1300").await, e.account("2100").await);
    let d = |s: &str| -> Decimal { s.parse().unwrap() };
    assert_eq!(on(entry, &deductible), (d("32.12"), d("0")));
    assert_eq!(on(entry, &due), (d("0"), d("32.12")));
    let lines = entry["lines"].as_array().unwrap();
    let payable = lines.iter().find(|l| l["partner_type"] == "supplier");
    assert_eq!(dec(&payable.unwrap()["credit"]), d("160.10"));
    let tag = |tag: &str| -> Decimal {
        let with = lines
            .iter()
            .filter(|l| l["tax_tags"].as_array().unwrap().contains(&json!(tag)));
        with.map(|l| dec(&l["debit"]) - dec(&l["credit"])).sum()
    };
    assert_eq!(
        (tag("86"), tag("59"), tag("55")),
        (d("150.10"), d("31.52"), d("-31.52"))
    );

    // A credit note takes it back in part.
    let (s, note) = credit_note(&e, &id(&inv), "RC1-C", &[(1, "1", None)]).await;
    assert_eq!(s, StatusCode::CREATED);
    assert_eq!(note["vat_regime"], "intra_eu");
    assert_eq!(dec(&note["gross_total"]), d("50"));
    let (s, v) = approve(&e, &note).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let entry = &entries_of(&e, "supplier_credit_note", &id(&note)).await[0];
    assert_eq!(on(entry, &deductible), (d("0"), d("10.50")));
    assert_eq!(on(entry, &due), (d("10.50"), d("0")));

    // Without an account for the VAT due the approval is refused.
    let uri = format!("/accounting/tax-mappings/{}", id(&mapping));
    let (_, current) = get(&e.app, ADMIN, "/accounting/tax-mappings").await;
    let mut current = current
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["id"] == mapping["id"])
        .unwrap()
        .clone();
    current["due_account_id"] = Value::Null;
    let (s, v) = put(&e.app, ADMIN, &uri, current).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let line = json!([{ "description": "Software", "quantity": "1", "unit_price": "5" }]);
    let inv = invoice_from(&e, "RC2", "FR", line, json!({})).await;
    let (s, v) = approve(&e, &inv).await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{v}");
    assert!(v["message"].as_str().unwrap().contains("VAT due"), "{v}");
}

/// A withdrawn approval takes the VAT due and deductible back, also in another currency.
#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_disputed_reverse_charge_is_taken_back(db: PgPool) {
    let e = Env::new(db).await;
    assert_eq!(e.automatic_posting(true).await.0, StatusCode::OK);
    let rate = json!({ "currency": "USD", "rate_date": tradocraft_core::today(), "rate": "0.9" });
    let (s, v) = post(&e.app, ADMIN, "/exchange-rates", rate).await;
    assert!(s.is_success(), "{v}");
    let line = json!([{ "description": "Hosting", "quantity": "1", "unit_price": "33.33" }]);
    let inv = invoice_from(&e, "RC3", "US", line, json!({ "currency": "USD" })).await;
    assert_eq!(inv["vat_regime"], "outside_eu");
    let (s, v) = approve(&e, &inv).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    // 7.00 USD of VAT.
    assert_eq!(balance(&e, "2100").await, "-6.30".parse().unwrap());
    // The VAT return is in euros too, at the rate of the invoice.
    assert_eq!(
        return_grids(&e).await.0,
        ["82:30.00", "87:30.00", "56:6.30", "59:6.30"]
    );
    let uri = format!("/supplier-invoices/{}/dispute", id(&inv));
    let (s, v) = post(&e.app, ADMIN, &uri, json!({ "reason": "wrong" })).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(balance(&e, "2100").await, Decimal::ZERO);
    assert_eq!(balance(&e, "1300").await, Decimal::ZERO);
}

/// The regime follows from the supplier, unless the supplier charged VAT or somebody chose.
#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_vat_regime_of_a_purchase_is_proposed_and_can_be_changed(db: PgPool) {
    let e = Env::new(db).await;
    let line = |more: Value| -> Value {
        let mut l = json!({ "description": "Work", "quantity": "1", "unit_price": "100" });
        l.as_object_mut()
            .unwrap()
            .extend(more.as_object().unwrap().clone());
        json!([l])
    };
    let rates = |inv: &Value| {
        let l = &inv["lines"][0];
        (dec(&l["vat_rate"]), dec(&l["reverse_charge_rate"]))
    };
    let n = Decimal::from;
    for (code, country, body, more, regime, expect) in [
        ("V1", "BE", json!({}), json!({}), "domestic", (21, 0)),
        ("V2", "DE", json!({}), json!({}), "intra_eu", (0, 21)),
        ("V3", "GB", json!({}), json!({}), "outside_eu", (0, 21)),
        // Goods: customs charges the VAT.
        (
            "V4",
            "GB",
            json!({ "product_id": FRAME }),
            json!({}),
            "outside_eu",
            (0, 0),
        ),
        // The supplier charged VAT.
        (
            "V5",
            "DE",
            json!({ "vat_rate": "21" }),
            json!({}),
            "domestic",
            (21, 0),
        ),
        (
            "V6",
            "BE",
            json!({}),
            json!({ "vat_regime": "domestic_reverse_charge" }),
            "domestic_reverse_charge",
            (0, 21),
        ),
    ] {
        let inv = invoice_from(&e, code, country, line(body), more).await;
        assert_eq!(inv["vat_regime"], regime, "{code}");
        assert_eq!(rates(&inv), (n(expect.0), n(expect.1)), "{code}");
    }

    let own = json!({ "reverse_charge_rate": "6" });
    let inv = invoice_from(&e, "V7", "DE", line(own), json!({})).await;
    let uri = format!("/supplier-invoices/{}", id(&inv));
    // A program that does not know the rate leaves it as it is.
    let (s, v) = put(&e.app, ADMIN, &uri, json!({ "lines": line(json!({})) })).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(rates(&v), (n(0), n(6)));
    // Two lines with the same description each keep their own.
    let two = |rates: [Value; 2]| -> Value {
        let lines = rates.into_iter().zip(["100", "50"]).map(|(more, price)| {
            let mut l = line(more)[0].clone();
            l["unit_price"] = json!(price);
            l
        });
        lines.collect()
    };
    let own = |r: &str| json!({ "reverse_charge_rate": r });
    for lines in [two([own("6"), own("21")]), two([json!({}), json!({})])] {
        let (s, v) = put(&e.app, ADMIN, &uri, json!({ "lines": lines })).await;
        assert_eq!(s, StatusCode::OK, "{v}");
        let kept: Vec<Decimal> = v["lines"]
            .as_array()
            .unwrap()
            .iter()
            .map(|l| dec(&l["reverse_charge_rate"]))
            .collect();
        assert_eq!(kept, [n(6), n(21)]);
    }
    for body in [
        json!({ "vat_regime": "domestic" }),
        json!({ "vat_regime": "export", "lines": line(json!({})) }),
        json!({ "vat_regime": "intra_eu", "lines": line(json!({ "vat_rate": "21" })) }),
        json!({ "lines": line(json!({ "reverse_charge_rate": "101" })) }),
        json!({ "vat_regime": "domestic", "lines": line(json!({ "reverse_charge_rate": "21" })) }),
    ] {
        let (s, v) = put(&e.app, ADMIN, &uri, body.clone()).await;
        assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{body}: {v}");
    }
    // VAT on a line: the supplier charged it after all.
    let body = json!({ "lines": line(json!({ "vat_rate": "21" })) });
    let (s, v) = put(&e.app, ADMIN, &uri, body).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["vat_regime"], "domestic");
    assert_eq!(rates(&v), (n(21), n(0)));
    assert_eq!(dec(&v["gross_total"]), n(121));
}

/// The grids of the Belgian VAT return of this month, as `grid:amount`.
async fn return_grids(e: &Env) -> (Vec<String>, Value) {
    use chrono::Datelike;
    let month = tradocraft_core::today().month();
    let uri =
        format!("/accounting/reports/belgian-vat-return?from_period={month}&to_period={month}");
    let (s, r) = get(&e.app, ADMIN, &uri).await;
    assert_eq!(s, StatusCode::OK, "{r}");
    let grids = r["grids"].as_array().unwrap().iter();
    let grids = grids
        .map(|g| format!("{}:{}", g["grid"].as_str().unwrap(), dec(&g["amount"])))
        .collect();
    (grids, r)
}

/// Every document reaches the grids at what was invoiced (ADR 0151).
#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_belgian_vat_return_adds_up_the_documents(db: PgPool) {
    use chrono::Datelike;
    let e = Env::new(db).await;
    assert_eq!(e.automatic_posting(true).await.0, StatusCode::OK);
    let (grids, r) = return_grids(&e).await;
    assert!(grids.is_empty(), "{r}");

    // Received at 10, invoiced at 12: the return has what was invoiced.
    let po = approved_order(&e, "BV1", "EUR", &[("10", "10")]).await;
    receive(&e, &po, &[(0, "10")]).await;
    let order_invoice = approved_invoice(&e, &po, "BV1-1", &[(0, "10", "12")]).await;
    assert_eq!(
        return_grids(&e).await.0,
        ["81:120.00", "59:25.20", "72:25.20"]
    );
    let details: Vec<(Decimal, Decimal)> = sqlx::query_as(
        "SELECT v.base, v.vat FROM accounting.vat_details v
           JOIN accounting.journal_entries e ON e.id = v.entry_id
          WHERE v.company_id = $1::uuid AND e.source_id = $2::uuid",
    )
    .bind(COMPANY)
    .bind(&order_invoice)
    .fetch_all(&e.db)
    .await
    .unwrap();
    assert_eq!(details.len(), 1);

    // From another EU country: a service and a machine; then half of the service is credited.
    let line = |d: &str, price: &str, nature: Value| json!({ "description": d, "quantity": "2", "unit_price": price, "nature": nature });
    let lines = json!([
        line("Hosting", "50", Value::Null),
        line("Machine", "500", json!("investment"))
    ]);
    let abroad = invoice_from(&e, "BV2", "NL", lines, json!({})).await;
    assert_eq!(abroad["lines"][0]["nature"], "services");
    let (s, v) = approve(&e, &abroad).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let (s, note) = credit_note(&e, &id(&abroad), "BV2-C", &[(0, "1", None)]).await;
    assert_eq!(s, StatusCode::CREATED);
    let (s, _) = approve(&e, &note).await;
    assert_eq!(s, StatusCode::OK);
    let expected = [
        "81:120.00",
        "82:50.00",
        "83:1000.00",
        "84:50.00",
        "86:1000.00",
        "88:100.00",
        "55:231.00",
        "61:10.50",
        "59:256.20",
        "62:10.50",
        "72:25.20",
    ];
    let (grids, r) = return_grids(&e).await;
    assert_eq!(grids, expected);
    assert_eq!(
        (dec(&r["due"]), dec(&r["deductible"])),
        ("241.50".parse().unwrap(), "266.70".parse().unwrap())
    );

    // A dispute takes its invoice out again.
    let line = json!([{ "description": "Cleaning", "quantity": "1", "unit_price": "80" }]);
    let home = invoice_from(&e, "BV3", "BE", line, json!({})).await;
    let (s, v) = approve(&e, &home).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_ne!(return_grids(&e).await.0, expected);
    let uri = format!("/supplier-invoices/{}/dispute", id(&home));
    let (s, v) = post(&e.app, ADMIN, &uri, json!({ "reason": "wrong" })).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(return_grids(&e).await.0, expected);

    // The VAT customs charged is booked by hand, with the grid as tag; its reversal takes it out.
    let draft = json!({ "journal_id": e.journal("GEN").await, "entry_date": tradocraft_core::today(),
        "lines": [{ "account_id": e.account("1300").await, "debit": "21.00", "tax_tags": ["59"] },
                  { "account_id": e.account("2000").await, "credit": "21.00",
                    "partner_type": "supplier", "partner_id": home["supplier_id"] }] });
    let (s, draft) = post(&e.app, ADMIN, "/accounting/entries", draft).await;
    assert_eq!(s, StatusCode::CREATED, "{draft}");
    let codes = |r: &Value| -> Vec<String> {
        let all = r["problems"].as_array().unwrap().iter();
        all.map(|p| p["code"].as_str().unwrap().to_string())
            .collect()
    };
    let (grids, r) = return_grids(&e).await;
    assert_eq!(grids, expected);
    assert!(codes(&r).contains(&"drafts".to_string()), "{r}");
    let uri = format!("/accounting/entries/{}", id(&draft));
    let (s, v) = post(&e.app, ADMIN, &format!("{uri}/post"), json!({})).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let (grids, r) = return_grids(&e).await;
    assert!(grids.contains(&"59:277.20".to_string()), "{r}");
    assert!(!codes(&r).contains(&"drafts".to_string()), "{r}");
    let (s, v) = post(&e.app, ADMIN, &format!("{uri}/reverse"), json!({})).await;
    assert!(s.is_success(), "{v}");
    assert_eq!(return_grids(&e).await.0, expected);

    // The entries behind a grid add up to it.
    let month = tradocraft_core::today().month();
    let periods = format!("from_period={month}&to_period={month}");
    let base = "/accounting/reports/belgian-vat-return";
    let uri = format!("{base}/lines?grid=82&{periods}");
    let (s, v) = get(&e.app, ADMIN, &uri).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let amounts: Vec<Decimal> = v["lines"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| dec(&l["amount"]))
        .collect();
    assert_eq!(amounts.iter().sum::<Decimal>(), Decimal::from(50));
    assert!(amounts.contains(&Decimal::from(100)));
    let (s, _) = get(&e.app, ADMIN, &format!("{base}/lines?grid=99&{periods}")).await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    let (s, _) = get(&e.app, SALES, &format!("{base}?{periods}")).await;
    assert_eq!(s, StatusCode::FORBIDDEN);

    // The entry of an invoice reversed by hand, and that reversal reversed. With grids on its VAT
    // mapping too, an invoice counts once.
    sqlx::query(
        "UPDATE accounting.tax_mappings SET tax_tags = '{59}' WHERE direction = 'purchase'",
    )
    .execute(&e.db)
    .await
    .unwrap();
    let line = json!([{ "description": "Paper", "quantity": "1", "unit_price": "10",
                        "vat_rate": "21", "nature": "goods" }]);
    let paper = invoice_from(&e, "BV4", "BE", line, json!({})).await;
    let (s, v) = approve(&e, &paper).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let (with_paper, r) = return_grids(&e).await;
    assert!(with_paper.contains(&"59:258.30".to_string()), "{r}");
    let mut entry = id(&e.entry_of("supplier_invoice", &id(&paper)).await.unwrap());
    for after in [expected.map(String::from).to_vec(), with_paper] {
        let uri = format!("/accounting/entries/{entry}/reverse");
        let (s, v) = post(&e.app, ADMIN, &uri, json!({})).await;
        assert!(s.is_success(), "{v}");
        entry = id(&v);
        assert_eq!(return_grids(&e).await.0, after);
        // A reversal settles what it reverses; that is undone before it can be reversed too.
        let settled: Vec<Uuid> = sqlx::query_scalar(
            "SELECT DISTINCT r.reconciliation_id FROM accounting.reconciliation_lines r
               JOIN accounting.journal_lines l ON l.company_id = r.company_id AND l.id = r.line_id
              WHERE r.company_id = $1::uuid AND l.entry_id = $2::uuid",
        )
        .bind(COMPANY)
        .bind(&entry)
        .fetch_all(&e.db)
        .await
        .unwrap();
        for r in settled {
            let uri = format!("/accounting/reconciliations/{r}");
            let (s, v) = delete(&e.app, ADMIN, &uri).await;
            assert!(s.is_success(), "{v}");
        }
    }
    let expected = return_grids(&e).await.0;

    // What the migration makes of the entries of before is what posting keeps.
    let all = "SELECT string_agg(concat_ws(' ', entry_id, direction, credit_note, vat_regime, vat_rate, nature,
                                         partner_id, base, vat), E'\\n'
                               ORDER BY entry_id, vat_rate, nature)
                 FROM accounting.vat_details WHERE entry_id NOT IN
                      (SELECT id FROM accounting.journal_entries WHERE source_id = $1::uuid)";
    let kept: String = sqlx::query_scalar(all)
        .bind(id(&home))
        .fetch_one(&e.db)
        .await
        .unwrap();
    sqlx::query("DELETE FROM accounting.vat_details")
        .execute(&e.db)
        .await
        .unwrap();
    let sql = include_str!("../../../migrations/20270504000001_vat_details.sql");
    let fill = &sql[sql.find("-- Entries posted before").unwrap()..];
    sqlx::raw_sql(fill).execute(&e.db).await.unwrap();
    let filled: String = sqlx::query_scalar(all)
        .bind(id(&home))
        .fetch_one(&e.db)
        .await
        .unwrap();
    assert_eq!(filled, kept);
    // The disputed one has no figures; the return names its two entries.
    let (grids, r) = return_grids(&e).await;
    assert_eq!(grids, expected);
    let missing = |r: &Value| -> String {
        let all = r["problems"].as_array().unwrap();
        let p = all.iter().find(|p| p["code"] == "without_figures");
        p.map(|p| p["message"].to_string()).unwrap_or_default()
    };
    // Nor has what reverses one of them; the reversals of the other invoice have theirs.
    let taken_back: Vec<(Uuid, String)> = sqlx::query_as(
        "SELECT id, number FROM accounting.journal_entries
          WHERE company_id = $1::uuid AND source_id = $2::uuid AND purpose LIKE 'withdrawal %'",
    )
    .bind(COMPANY)
    .bind(id(&home))
    .fetch_all(&e.db)
    .await
    .unwrap();
    assert!(missing(&r).contains(&taken_back[0].1), "{r}");
    let settled: Vec<Uuid> = sqlx::query_scalar(
        "SELECT DISTINCT r.reconciliation_id FROM accounting.reconciliation_lines r
           JOIN accounting.journal_lines l ON l.company_id = r.company_id AND l.id = r.line_id
          WHERE r.company_id = $1::uuid AND l.entry_id = $2",
    )
    .bind(COMPANY)
    .bind(taken_back[0].0)
    .fetch_all(&e.db)
    .await
    .unwrap();
    for r in settled {
        let uri = format!("/accounting/reconciliations/{r}");
        assert!(delete(&e.app, ADMIN, &uri).await.0.is_success());
    }
    let uri = format!("/accounting/entries/{}/reverse", taken_back[0].0);
    let (s, reversal) = post(&e.app, ADMIN, &uri, json!({})).await;
    assert!(s.is_success(), "{reversal}");
    let (_, r) = return_grids(&e).await;
    assert!(
        missing(&r).contains(reversal["number"].as_str().unwrap()),
        "{r}"
    );
    let with_figures: String =
        sqlx::query_scalar("SELECT number FROM accounting.journal_entries WHERE id = $1::uuid")
            .bind(&entry)
            .fetch_one(&e.db)
            .await
            .unwrap();
    assert!(!missing(&r).contains(&with_figures), "{r}");

    // As a file, and not for a company elsewhere.
    let uri = format!(
        "/api/v1/accounting/reports/belgian_vat_return/export?format=csv&language=nl&{periods}"
    );
    let (s, _, bytes) = raw(&e.app, Who::Staff(ADMIN), Method::GET, &uri, None).await;
    assert_eq!(s, StatusCode::OK);
    let csv = String::from_utf8_lossy(&bytes);
    assert!(csv.contains("Aankopen van bedrijfsmiddelen"), "{csv}");
    sqlx::query("UPDATE core.companies SET country_code = 'NL' WHERE id = $1::uuid")
        .bind(COMPANY)
        .execute(&e.db)
        .await
        .unwrap();
    let (s, _) = get(&e.app, ADMIN, &format!("{base}?{periods}")).await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
}

/// Goods received at a value and invoiced for nothing have figures: zero.
#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn an_invoice_of_nothing_is_not_missing_from_the_belgian_vat_return(db: PgPool) {
    let e = Env::new(db).await;
    assert_eq!(e.automatic_posting(true).await.0, StatusCode::OK);
    let po = approved_order(&e, "BV0", "EUR", &[("10", "10")]).await;
    receive(&e, &po, &[(0, "10")]).await;
    let inv = approved_invoice(&e, &po, "BV0-1", &[(0, "10", "0")]).await;
    assert!(e.entry_of("supplier_invoice", &inv).await.is_some());
    let (grids, r) = return_grids(&e).await;
    assert!(grids.is_empty(), "{r}");
    assert!(
        !r["problems"].to_string().contains("without_figures"),
        "{r}"
    );
}

/// Sales and their credit notes.
#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn customer_invoices_and_credit_notes_reach_the_belgian_vat_return(db: PgPool) {
    let e = Env::new(db).await;
    assert_eq!(e.automatic_posting(true).await.0, StatusCode::OK);
    let note = e.shipped("3").await;
    let (_, before) = return_grids(&e).await;
    assert_eq!(before["grids"], json!([]));
    let draft = e.invoice_draft(&note, "2").await;
    let (s, invoice) = e.post_document(&draft).await;
    assert_eq!(s, StatusCode::OK);
    let doc = &invoice["document"];
    let (net, vat) = (dec(&doc["net_total"]), dec(&doc["vat_total"]));
    assert_eq!(
        return_grids(&e).await.0,
        [
            format!("03:{net}"),
            format!("54:{vat}"),
            format!("71:{vat}")
        ]
    );
    let credit = json!({ "invoice_id": id(doc), "document_date": tradocraft_core::today(),
        "reason": "One returned",
        "lines": [{ "invoice_line_id": id(&invoice["lines"][0]), "quantity": "2" }] });
    let (s, credit) = post(&e.app, ADMIN, "/customer-invoices/credits", credit).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(e.post_document(&credit).await.0, StatusCode::OK);
    assert_eq!(
        return_grids(&e).await.0,
        [
            format!("03:{net}"),
            format!("49:{net}"),
            format!("54:{vat}"),
            format!("64:{vat}")
        ]
    );
}

/// The kind of a purchase line follows from its product, and stays when a program leaves it out.
#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_purchase_line_has_a_kind(db: PgPool) {
    let e = Env::new(db).await;
    let line = |more: Value| -> Value {
        let mut l = json!({ "description": "Thing", "quantity": "1", "unit_price": "100" });
        l.as_object_mut()
            .unwrap()
            .extend(more.as_object().unwrap().clone());
        l
    };
    let lines = json!([
        line(json!({})),
        line(json!({ "product_id": FRAME })),
        line(json!({ "nature": "other_goods", "unit_price": "7" }))
    ]);
    let inv = invoice_from(&e, "KP1", "GB", lines, json!({})).await;
    let natures = |v: &Value| -> Vec<String> {
        let lines = v["lines"].as_array().unwrap().iter();
        lines
            .map(|l| {
                format!(
                    "{} {}",
                    l["nature"].as_str().unwrap(),
                    dec(&l["reverse_charge_rate"]).normalize()
                )
            })
            .collect()
    };
    // Customs charges the VAT of goods, also of those without a product.
    let expected = ["services 21", "goods 0", "other_goods 0"];
    assert_eq!(natures(&inv), expected);
    let uri = format!("/supplier-invoices/{}", id(&inv));
    let same = json!({ "lines": [line(json!({})), line(json!({ "product_id": FRAME })),
                                 line(json!({ "unit_price": "7" }))] });
    let (s, v) = put(&e.app, ADMIN, &uri, same).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(natures(&v), expected);
    // Another description is still the same line.
    let renamed = json!({ "lines": [line(json!({})), line(json!({ "product_id": FRAME })),
                                    line(json!({ "unit_price": "7", "description": "Desk" }))] });
    let (s, v) = put(&e.app, ADMIN, &uri, renamed).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(natures(&v), expected);
    let wrong = json!({ "lines": [line(json!({ "nature": "gift" }))] });
    let (s, v) = put(&e.app, ADMIN, &uri, wrong).await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{v}");
}

async fn listing(e: &Env, uri: &str) -> Value {
    let (s, r) = get(&e.app, ADMIN, uri).await;
    assert_eq!(s, StatusCode::OK, "{r}");
    r
}

fn problem(r: &Value, code: &str) -> String {
    let all = r["problems"].as_array().unwrap();
    let found = all.iter().find(|p| p["code"] == code);
    found
        .map(|p| p["message"].as_str().unwrap().to_string())
        .unwrap_or_default()
}

/// A posted customer invoice for frames.
async fn sale(e: &Env, customer: &str, regime: &str, quantity: &str) -> Value {
    let note = e.shipped_to(customer, regime, quantity).await;
    let draft = e.invoice_draft(&note, quantity).await;
    let (s, invoice) = e.post_document(&draft).await;
    assert_eq!(s, StatusCode::OK, "{invoice}");
    invoice
}

async fn credit_sale(e: &Env, invoice: &Value, quantity: &str) -> Value {
    let credit = json!({ "invoice_id": id(&invoice["document"]),
        "document_date": tradocraft_core::today(), "reason": "Returned",
        "lines": [{ "invoice_line_id": id(&invoice["lines"][0]), "quantity": quantity }] });
    let (s, credit) = post(&e.app, ADMIN, "/customer-invoices/credits", credit).await;
    assert_eq!(s, StatusCode::OK, "{credit}");
    let (s, credit) = e.post_document(&credit).await;
    assert_eq!(s, StatusCode::OK, "{credit}");
    credit
}

async fn customer(e: &Env, name: &str, country: &str, vat: Option<&str>) -> String {
    let zone = "00000000-0000-7000-8000-000000000202";
    let body = json!({ "name": name, "code": name, "country_code": country, "vat_number": vat,
                       "price_zone_id": zone, "discount_percent": "0", "email": "books@example.com",
                       "street": "Street 1", "postal_code": "1000", "city": "Town" });
    let (s, c) = post(&e.app, ADMIN, "/customers", body).await;
    assert_eq!(s, StatusCode::CREATED, "{c}");
    id(&c)
}

/// Customers with a Belgian number are listed once per number, above 250 euro after credit notes.
#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_belgian_client_listing_adds_up_a_year_per_vat_number(db: PgPool) {
    use chrono::Datelike;
    let e = Env::new(db).await;
    let year = tradocraft_core::today().year();
    let uri = format!("/accounting/belgian-client-listing?year={year}&language=en");
    let one = customer(&e, "One", "BE", Some("BE 0403.170.701")).await;
    let branch = customer(&e, "Branch", "BE", Some("BE403170701")).await;
    let person = customer(&e, "Person", "BE", None).await;
    let odd = customer(&e, "Odd", "BE", Some("US123")).await;
    // Before automatic posting an invoice does not reach the ledger.
    let unbooked = sale(&e, &one, "domestic", "1").await;
    assert_eq!(e.automatic_posting(true).await.0, StatusCode::OK);
    let r = listing(&e, &uri).await;
    assert_eq!(r["lines"], json!([]));
    let number = unbooked["document"]["number"].as_str().unwrap();
    assert!(problem(&r, "not_booked").contains(number), "{r}");
    assert!(!problem(&r, "unfinished").is_empty(), "{r}");

    let first = sale(&e, &one, "domestic", "10").await;
    let second = sale(&e, &branch, "domestic_reverse_charge", "10").await;
    sale(&e, &person, "domestic", "10").await;
    sale(&e, &odd, "domestic", "10").await;
    let r = listing(&e, &uri).await;
    let lines = r["lines"].as_array().unwrap();
    assert_eq!(lines.len(), 1, "{r}");
    assert_eq!(lines[0]["vat_number"], "BE0403170701");
    let net = |i: &Value| dec(&i["document"]["net_total"]);
    assert_eq!(dec(&lines[0]["turnover"]), net(&first) + net(&second));
    assert_eq!(dec(&lines[0]["vat"]), dec(&first["document"]["vat_total"]));
    assert_eq!(dec(&r["turnover"]), dec(&lines[0]["turnover"]));
    let without = problem(&r, "no_number");
    assert!(without.contains("Person") && without.contains("Odd"), "{r}");
    assert_eq!(problem(&r, "invalid_number"), "");

    // Credited in full, the customer is no longer above 250 euro.
    credit_sale(&e, &first, "10").await;
    credit_sale(&e, &second, "10").await;
    let r = listing(&e, &uri).await;
    assert_eq!(r["lines"], json!([]), "{r}");
    let last = format!("/accounting/belgian-client-listing?year={}", year - 1);
    assert_eq!(problem(&listing(&e, &last).await, "unfinished"), "");

    let (s, _) = get(&e.app, SALES, &uri).await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    let (s, _) = get(&e.app, ADMIN, "/accounting/belgian-client-listing?year=0").await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    for format in ["csv", "xlsx", "pdf"] {
        if format == "pdf" && !typst_available() {
            continue;
        }
        let uri = format!("/api/v1/accounting/belgian-client-listing/file?format={format}&year={year}&language=nl");
        let (s, _, bytes) = raw(&e.app, Who::Staff(ADMIN), Method::GET, &uri, None).await;
        assert_eq!(s, StatusCode::OK);
        if format == "csv" {
            let csv = String::from_utf8_lossy(&bytes);
            assert!(
                csv.contains("Btw-nummer") && csv.contains("Person"),
                "{csv}"
            );
        }
    }
    for change in ["currency = 'USD'", "currency = 'EUR', country_code = 'NL'"] {
        let sql = format!("UPDATE core.companies SET {change} WHERE id = $1::uuid");
        sqlx::query(sqlx::AssertSqlSafe(sql))
            .bind(COMPANY)
            .execute(&e.db)
            .await
            .unwrap();
        let (s, _) = get(&e.app, ADMIN, &uri).await;
        assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{change}");
    }
}

/// The intra-EU listing agrees with the VAT return, and a credit note on an earlier invoice names
/// the period it corrects.
#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_belgian_intra_eu_listing_agrees_with_the_vat_return(db: PgPool) {
    use chrono::Datelike;
    let e = Env::new(db).await;
    assert_eq!(e.automatic_posting(true).await.0, StatusCode::OK);
    let today = tradocraft_core::today();
    let month = today.month();
    let periods = format!("from_period={month}&to_period={month}&language=en");
    let uri = format!("/accounting/belgian-intra-eu-listing?{periods}");
    let german = customer(&e, "German", "DE", Some("DE136695976")).await;
    let nameless = customer(&e, "Nameless", "FR", None).await;
    let first = sale(&e, &german, "intra_eu", "3").await;
    let second = sale(&e, &german, "intra_eu", "2").await;
    sale(&e, ALPHA, "domestic", "1").await;
    credit_sale(&e, &second, "1").await;
    let price = dec(&first["document"]["net_total"]) / Decimal::from(3);

    let r = listing(&e, &uri).await;
    let lines = r["lines"].as_array().unwrap();
    assert_eq!(lines.len(), 1, "{r}");
    assert_eq!(lines[0]["vat_number"], "DE136695976");
    assert_eq!(lines[0]["code"], "L");
    assert_eq!(lines[0]["corrects"], Value::Null);
    assert_eq!(dec(&lines[0]["amount"]), price * Decimal::from(4));
    let (_, grids) = return_grids(&e).await;
    let grid = |g: &str| {
        let all = grids["grids"].as_array().unwrap();
        dec(&all.iter().find(|x| x["grid"] == g).unwrap()["amount"])
    };
    assert_eq!(dec(&r["total"]), grid("46") - grid("48"));

    // An invoice of an earlier month, credited now.
    let earlier = today - chrono::Duration::days(i64::from(today.day()));
    sqlx::query("UPDATE finance.customer_documents SET document_date = $2 WHERE id = $1::uuid")
        .bind(id(&first["document"]))
        .bind(earlier)
        .execute(&e.db)
        .await
        .unwrap();
    let credit = credit_sale(&e, &first, "1").await;
    let r = listing(&e, &uri).await;
    let lines = r["lines"].as_array().unwrap();
    assert_eq!(lines.len(), 2, "{r}");
    assert_eq!(lines[1]["corrects"], earlier.format("%Y-%m").to_string());
    assert_eq!(dec(&lines[1]["amount"]), -price);
    // Without the number both lines are missing, also when they add up to nothing.
    let set_number = |number: Option<&'static str>| {
        sqlx::query("UPDATE crm.customers SET vat_number = $2 WHERE id = $1::uuid")
            .bind(german.clone())
            .bind(number)
            .execute(&e.db)
    };
    set_number(None).await.unwrap();
    let missing = problem(&listing(&e, &uri).await, "no_eu_number");
    assert_eq!(missing.matches("German").count(), 2, "{missing}");
    set_number(Some("DE136695976")).await.unwrap();
    // Reversed in the same month, the credit note and its reversal cancel out.
    let entry = id(&entries_of(&e, "customer_credit_note", &id(&credit["document"])).await[0]);
    let matches: Vec<Uuid> = sqlx::query_scalar(
        "SELECT DISTINCT r.reconciliation_id FROM accounting.reconciliation_lines r
           JOIN accounting.journal_lines l ON l.company_id = r.company_id AND l.id = r.line_id
          WHERE r.company_id = $1::uuid AND l.entry_id = $2::uuid",
    )
    .bind(COMPANY)
    .bind(&entry)
    .fetch_all(&e.db)
    .await
    .unwrap();
    for m in matches {
        let uri = format!("/accounting/reconciliations/{m}");
        let (s, r) = delete(&e.app, ADMIN, &uri).await;
        assert!(s.is_success(), "{r}");
    }
    let reverse = format!("/accounting/entries/{entry}/reverse");
    let (s, reversal) = post(&e.app, ADMIN, &reverse, json!({})).await;
    assert_eq!(s, StatusCode::CREATED, "{reversal}");
    let r = listing(&e, &uri).await;
    assert_eq!(r["lines"].as_array().unwrap().len(), 1, "{r}");
    assert_eq!(dec(&r["total"]), price * Decimal::from(4));

    // Without a VAT number the customer cannot be listed; the listing says so.
    sale(&e, &nameless, "intra_eu", "1").await;
    let r = listing(&e, &uri).await;
    assert_eq!(r["lines"].as_array().unwrap().len(), 1);
    assert!(problem(&r, "no_eu_number").contains("Nameless"), "{r}");
    assert_eq!(problem(&r, "period"), "");
    assert!(!problem(
        &listing(&e, "/accounting/belgian-intra-eu-listing").await,
        "period"
    )
    .is_empty());

    // A sale booked by hand has no customer to list.
    let draft = json!({ "journal_id": e.journal("GEN").await, "entry_date": today,
        "lines": [{ "account_id": e.account("1100").await, "debit": "9", "partner_type": "customer",
                    "partner_id": german },
                  { "account_id": e.account("4000").await, "credit": "9", "tax_tags": ["44"] }] });
    let (s, draft) = post(&e.app, ADMIN, "/accounting/entries", draft).await;
    assert_eq!(s, StatusCode::CREATED, "{draft}");
    let entry = format!("/accounting/entries/{}/post", id(&draft));
    let (s, entry) = post(&e.app, ADMIN, &entry, json!({})).await;
    assert_eq!(s, StatusCode::OK, "{entry}");
    let r = listing(&e, &uri).await;
    assert!(
        problem(&r, "by_hand").contains(entry["number"].as_str().unwrap()),
        "{r}"
    );
    let file = format!("/api/v1/accounting/belgian-intra-eu-listing/file?format=csv&{periods}");
    let (s, _, bytes) = raw(&e.app, Who::Staff(ADMIN), Method::GET, &file, None).await;
    assert_eq!(s, StatusCode::OK);
    assert!(String::from_utf8_lossy(&bytes).contains("DE136695976"));
}

/// The three files for Intervat hold what the reports show (ADR 0153).
#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_belgian_filings_are_files_for_intervat(db: PgPool) {
    use chrono::Datelike;
    let e = Env::new(db).await;
    assert_eq!(e.automatic_posting(true).await.0, StatusCode::OK);
    let today = tradocraft_core::today();
    let (year, month) = (today.year(), today.month());
    let file = async |uri: &str| {
        let uri = format!("/api/v1/accounting/{uri}");
        let (s, _, bytes) = raw(&e.app, Who::Staff(ADMIN), Method::GET, &uri, None).await;
        (s, String::from_utf8(bytes.to_vec()).unwrap())
    };
    let number = async |number: &str| {
        sqlx::query("UPDATE core.companies SET vat_number = $2 WHERE id = $1::uuid")
            .bind(COMPANY)
            .bind(number.to_string())
            .execute(&e.db)
            .await
            .unwrap();
    };
    let periods = format!("from_period={month}&to_period={month}&language=en");
    let vat = format!("reports/belgian-vat-return/intervat?{periods}");
    number("BE0403170702").await;
    let (s, r) = file(&vat).await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(r.contains("no valid Belgian VAT number"), "{r}");
    number("BE 403.170.701").await;

    // Nothing sold yet: a return that owes nothing, and no intra-EU listing.
    let intra = format!("belgian-intra-eu-listing/intervat?{periods}");
    let (s, r) = file(&vat).await;
    assert_eq!(s, StatusCode::OK, "{r}");
    assert!(r.contains(r#"<ns2:Amount GridNumber="71">0.00<"#), "{r}");
    let (s, r) = file(&intra).await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(r.contains("nothing to list"), "{r}");

    let german = customer(&e, "German", "DE", Some("DE136695976")).await;
    let belgian = customer(&e, "Belgian", "BE", Some("BE428759497")).await;
    let abroad = sale(&e, &german, "intra_eu", "3").await;
    let home = sale(&e, &belgian, "domestic", "10").await;
    let amount = |i: &Value, field: &str| format!("{:.2}", dec(&i["document"][field]));
    let (s, r) = file(&vat).await;
    assert_eq!(s, StatusCode::OK, "{r}");
    for (grid, amount) in [
        ("46", amount(&abroad, "net_total")),
        ("54", amount(&home, "vat_total")),
        ("71", amount(&home, "vat_total")),
    ] {
        let line = format!(r#"<ns2:Amount GridNumber="{grid}">{amount}</ns2:Amount>"#);
        assert!(r.contains(&line), "{line} in {r}");
    }
    assert!(r.contains("<VATNumber>0403170701</VATNumber>"), "{r}");
    assert!(
        r.contains(&format!("<ns2:Month>{month}</ns2:Month>")),
        "{r}"
    );
    for wrong in ["refund=true", "replaces=123", "from_period=1&to_period=2"] {
        let uri = match wrong {
            w if w.starts_with("from") => format!("reports/belgian-vat-return/intervat?{w}"),
            w => format!("{vat}&{w}"),
        };
        assert_eq!(
            file(&uri).await.0,
            StatusCode::UNPROCESSABLE_ENTITY,
            "{wrong}"
        );
    }

    let (s, r) = file(&format!("{intra}&replaces=12-0403170701-123456")).await;
    assert_eq!(s, StatusCode::OK, "{r}");
    assert!(r.contains(r#"issuedBy="DE">136695976<"#), "{r}");
    assert!(r.contains(&format!(
        r#"ClientsNbr="1" AmountSum="{}""#,
        amount(&abroad, "net_total")
    )));
    assert!(
        r.contains("<ns2:ReplacedIntraListing>12-0403170701-123456<"),
        "{r}"
    );
    assert!(!r.contains("CorrectingPeriod"), "{r}");
    // A credit note on an invoice of an earlier month names that month.
    let earlier = today - chrono::Duration::days(i64::from(today.day()));
    sqlx::query("UPDATE finance.customer_documents SET document_date = $2 WHERE id = $1::uuid")
        .bind(id(&abroad["document"]))
        .bind(earlier)
        .execute(&e.db)
        .await
        .unwrap();
    credit_sale(&e, &abroad, "1").await;
    let (s, r) = file(&intra).await;
    assert_eq!(s, StatusCode::OK, "{r}");
    let corrects = &r[r.find("<ns2:CorrectingPeriod>").expect("a correction")..];
    let of = format!("<ns2:Month>{}</ns2:Month>", earlier.month());
    assert!(corrects.contains(&of), "{r}");

    // The client listing is of a year that is over.
    let clients = "belgian-client-listing/intervat?language=en";
    let (s, r) = file(&format!("{clients}&year={year}")).await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(r.contains("not over yet"), "{r}");
    let (s, r) = file(clients).await;
    assert_eq!(s, StatusCode::OK, "{r}");
    assert!(
        r.contains(r#"ClientsNbr="0" TurnOverSum="0.00" VATAmountSum="0.00""#),
        "{r}"
    );
    assert!(
        r.contains(&format!("<ns2:Period>{}</ns2:Period>", year - 1)),
        "{r}"
    );

    for uri in [vat.as_str(), intra.as_str(), clients] {
        let (s, _) = get(&e.app, SALES, &format!("/accounting/{uri}")).await;
        assert_eq!(s, StatusCode::FORBIDDEN, "{uri}");
    }
}

/// Two pumps, one of them written off earlier: the count finds that one, and misses the other.
async fn posted_serial_count(e: &Env) -> (String, String) {
    const PUMP: &str = "00000000-0000-7000-8000-000000000303"; // serial
    let mut units = Vec::new();
    for serial in ["GL-1", "GL-2"] {
        let (s, m) = post(
            &e.app,
            ADMIN,
            "/inventory/receipts",
            json!({ "id": uid(), "product_id": PUMP, "quantity": "1", "location_id": e.main,
                    "serial_number": serial, "unit_cost": "80.00", "currency": "EUR" }),
        )
        .await;
        assert_eq!(s, StatusCode::CREATED, "{m}");
        units.push(m["serial_unit_id"].as_str().unwrap().to_owned());
    }
    let (s, scrap) = post(
        &e.app,
        STORES,
        "/inventory/issues",
        json!({ "id": uid(), "product_id": PUMP, "location_id": e.main, "quantity": "1",
                "serial_unit_id": units[1], "reason": "scrap" }),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{scrap}");
    let body = json!({ "location_id": e.main, "product_id": PUMP });
    let (s, d) = post(&e.app, STORES, "/inventory/serial-counts", body).await;
    assert_eq!(s, StatusCode::CREATED, "{d}");
    let uri = format!("/inventory/serial-counts/{}", id(&d["count"]));
    let body = json!({ "serial_unit_id": units[1] });
    let (s, u) = post(&e.app, STORES, &format!("{uri}/units"), body).await;
    assert_eq!(s, StatusCode::OK, "{u}");
    let body = json!({ "missing": [{ "serial_unit_id": units[0], "action": "scrap" }],
                       "found": [units[1]] });
    let (s, d) = post(&e.app, ADMIN, &format!("{uri}/post"), body).await;
    assert_eq!(s, StatusCode::OK, "{d}");
    let moves: Vec<String> = sqlx::query_scalar(
        "SELECT id::text FROM inventory.stock_moves WHERE serial_unit_id IN ($1::uuid, $2::uuid)
           AND (reference_type = 'serial_count' OR reversed_of = $3::uuid) ORDER BY serial_unit_id = $2::uuid",
    )
    .bind(&units[0])
    .bind(&units[1])
    .bind(id(&scrap))
    .fetch_all(&e.db)
    .await
    .unwrap();
    let [written_off, undone] = &moves[..] else {
        panic!("one move per unit: {moves:?}")
    };
    (written_off.clone(), undone.clone())
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_serial_count_posts_what_it_writes_off_and_finds_again(db: PgPool) {
    let e = Env::new(db).await;
    let (s, _) = e.automatic_posting(true).await;
    assert_eq!(s, StatusCode::OK);
    let (written_off, undone) = posted_serial_count(&e).await;
    let value = Decimal::new(8000, 2);
    let (stock, scrap) = (e.account("1200").await, e.account("5300").await);
    let entry = e.entry_of("stock_move", &written_off).await.unwrap();
    assert_eq!(on(&entry, &scrap), (value, Decimal::ZERO));
    assert_eq!(on(&entry, &stock), (Decimal::ZERO, value));
    let entry = e.entry_of("stock_move", &undone).await.unwrap();
    assert_eq!(on(&entry, &scrap), (Decimal::ZERO, value));
    assert_eq!(on(&entry, &stock), (value, Decimal::ZERO));
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_backfill_posts_the_moves_of_a_serial_count(db: PgPool) {
    let e = Env::new(db).await;
    let (written_off, undone) = posted_serial_count(&e).await;
    assert!(e.entry_of("stock_move", &written_off).await.is_none());
    let (s, _) = e.automatic_posting(true).await;
    assert_eq!(s, StatusCode::OK);
    let (s, report) = post(&e.app, ADMIN, "/accounting/backfill", json!({})).await;
    assert_eq!(s, StatusCode::OK, "{report}");
    for m in [&written_off, &undone] {
        assert!(e.entry_of("stock_move", m).await.is_some(), "{report}");
    }
}
