//! Reconciliation, open items and payments (ADR 0135, phase L3).

mod common;

use std::collections::HashMap;

use axum::http::{Method, StatusCode};
use common::{call, dec, setup_test_environment};
use rust_decimal::Decimal;
use serde_json::{json, Value};
use sqlx::PgPool;

const ADMIN: &str = "admin@example.com";
const SALES: &str = "sales@example.com";
const COMPANY: &str = "00000000-0000-7000-8000-000000000001";
const ALPHA: &str = "00000000-0000-7000-8000-000000000401";

async fn req(
    app: &axum::Router,
    user: &str,
    m: Method,
    uri: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    call(app, user, m, &format!("/api/v1{uri}"), body).await
}

async fn get(app: &axum::Router, uri: &str) -> (StatusCode, Value) {
    req(app, ADMIN, Method::GET, uri, None).await
}

async fn post(app: &axum::Router, user: &str, uri: &str, body: Value) -> (StatusCode, Value) {
    req(app, user, Method::POST, uri, Some(body)).await
}

fn q(s: &str) -> Decimal {
    s.parse().unwrap()
}

/// The company after the accounting setup: accounts and journals by code.
struct Ledger {
    app: axum::Router,
    db: PgPool,
    accounts: HashMap<String, String>,
    journals: HashMap<String, String>,
    today: String,
}

impl Ledger {
    async fn new(db: PgPool) -> Self {
        let app = setup_test_environment(db.clone()).await;
        let (s, body) = post(&app, ADMIN, "/accounting/setup", json!({})).await;
        assert_eq!(s, StatusCode::OK, "{body}");
        let (_, accounts) = get(&app, "/accounting/accounts").await;
        let (_, journals) = get(&app, "/accounting/journals").await;
        let by_code = |v: &Value| {
            v.as_array()
                .unwrap()
                .iter()
                .map(|a| {
                    (
                        a["code"].as_str().unwrap().to_string(),
                        a["id"].as_str().unwrap().to_string(),
                    )
                })
                .collect()
        };
        Ledger {
            accounts: by_code(&accounts),
            journals: by_code(&journals),
            app,
            db,
            today: tradocraft_core::today().to_string(),
        }
    }

    fn a(&self, code: &str) -> &str {
        &self.accounts[code]
    }

    /// Writes and posts an entry dated today; returns it.
    async fn book(&self, journal: &str, lines: Value) -> Value {
        let (s, draft) = post(
            &self.app,
            ADMIN,
            "/accounting/entries",
            json!({ "journal_id": self.journals[journal], "entry_date": self.today, "lines": lines }),
        )
        .await;
        assert_eq!(s, StatusCode::CREATED, "{draft}");
        let (s, entry) = post(
            &self.app,
            ADMIN,
            &format!("/accounting/entries/{}/post", draft["id"].as_str().unwrap()),
            json!({}),
        )
        .await;
        assert_eq!(s, StatusCode::OK, "{entry}");
        entry
    }

    /// A customer invoice of `gross` to Alpha, booked by hand; returns its receivable line id.
    async fn invoice(&self, gross: &str) -> String {
        let entry = self
            .book(
                "SAL",
                json!([
                    { "account_id": self.a("1100"), "debit": gross,
                      "partner_type": "customer", "partner_id": ALPHA, "due_date": self.today },
                    { "account_id": self.a("4000"), "credit": gross },
                ]),
            )
            .await;
        line_on(&entry, self.a("1100"))
    }

    async fn open_items(&self, query: &str) -> Vec<Value> {
        let (s, items) = get(&self.app, &format!("/accounting/open-items?{query}")).await;
        assert_eq!(s, StatusCode::OK, "{items}");
        items.as_array().unwrap().clone()
    }

    async fn pay(&self, body: Value) -> (StatusCode, Value) {
        let mut body = body;
        body["date"] = json!(self.today);
        body["journal_id"] = json!(self.journals["BNK"]);
        post(&self.app, ADMIN, "/accounting/payments", body).await
    }

    /// The balance of an account, debit minus credit.
    async fn balance(&self, code: &str) -> Decimal {
        sqlx::query_scalar(
            "SELECT COALESCE(sum(l.debit - l.credit), 0) FROM accounting.journal_lines l
               JOIN accounting.journal_entries e ON e.id = l.entry_id
              WHERE l.company_id = $1::uuid AND l.account_id = $2::uuid AND e.status = 'posted'",
        )
        .bind(COMPANY)
        .bind(self.a(code))
        .fetch_one(&self.db)
        .await
        .unwrap()
    }
}

fn line_on(entry: &Value, account: &str) -> String {
    entry["lines"]
        .as_array()
        .unwrap()
        .iter()
        .find(|l| l["account_id"] == account)
        .unwrap()["id"]
        .as_str()
        .unwrap()
        .to_string()
}

fn residuals(items: &[Value]) -> Vec<Decimal> {
    items.iter().map(|i| dec(&i["residual"])).collect()
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_receipt_settles_the_oldest_invoice_first_and_can_be_undone(db: PgPool) {
    let l = Ledger::new(db).await;
    let first = l.invoice("100.00").await;
    let second = l.invoice("50.00").await;
    let alpha = format!("partner_type=customer&partner_id={ALPHA}");
    let items = l.open_items(&alpha).await;
    assert_eq!(residuals(&items), vec![q("100"), q("50")]);
    assert_eq!(items[0]["partner_name"], "Alpha Installaties NV");

    let (s, paid) = l
        .pay(
            json!({ "partner_type": "customer", "partner_id": ALPHA, "amount": "120.00",
                     "reference": "Transfer 17", "line_ids": [first, second] }),
        )
        .await;
    assert_eq!(s, StatusCode::CREATED, "{paid}");
    assert!(paid["entry_number"].as_str().unwrap().starts_with("BNK/"));
    let rec = &paid["reconciliation"];
    assert_eq!(rec["lines"].as_array().unwrap().len(), 3);
    assert!(rec["exchange_entry_id"].is_null());
    // The first invoice is paid; 30 of the second is still open.
    let items = l.open_items(&alpha).await;
    assert_eq!(residuals(&items), vec![q("30")]);
    assert_eq!(items[0]["line_id"], second.as_str());
    assert_eq!(l.balance("1000").await, q("120"));
    assert_eq!(l.balance("1100").await, q("30"));

    // A reconciled entry cannot be reversed until the reconciliation is undone.
    let (s, body) = post(
        &l.app,
        ADMIN,
        &format!(
            "/accounting/entries/{}/reverse",
            paid["entry_id"].as_str().unwrap()
        ),
        json!({}),
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT, "{body}");

    let (s, found) = get(
        &l.app,
        &format!("/accounting/reconciliations?line_id={first}"),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(found.as_array().unwrap().len(), 1);
    let (s, _) = req(
        &l.app,
        ADMIN,
        Method::DELETE,
        &format!(
            "/accounting/reconciliations/{}",
            rec["id"].as_str().unwrap()
        ),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    let items = l.open_items(&alpha).await;
    assert_eq!(residuals(&items), vec![q("-120"), q("100"), q("50")]);

    // Reversing the payment now matches it with its reversal: neither stays open.
    let (s, body) = post(
        &l.app,
        ADMIN,
        &format!(
            "/accounting/entries/{}/reverse",
            paid["entry_id"].as_str().unwrap()
        ),
        json!({}),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{body}");
    assert_eq!(
        residuals(&l.open_items(&alpha).await),
        vec![q("100"), q("50")]
    );

    // A credit and a debit reconcile by hand, in part.
    let credit = l
        .book(
            "SAL",
            json!([
                { "account_id": l.a("4000"), "debit": "20" },
                { "account_id": l.a("1100"), "credit": "20",
                  "partner_type": "customer", "partner_id": ALPHA },
            ]),
        )
        .await;
    let (s, rec) = post(
        &l.app,
        ADMIN,
        "/accounting/reconciliations",
        json!({ "line_ids": [second, line_on(&credit, l.a("1100"))] }),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{rec}");
    assert_eq!(
        residuals(&l.open_items(&alpha).await),
        vec![q("100"), q("30")]
    );
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_foreign_payment_at_another_rate_posts_the_exchange_difference(db: PgPool) {
    let l = Ledger::new(db).await;
    let (s, r) = post(
        &l.app,
        ADMIN,
        "/exchange-rates",
        json!({ "currency": "USD", "rate_date": l.today, "rate": "0.95" }),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{r}");
    // 100 USD invoiced at 0.90.
    let invoice = l
        .book(
            "SAL",
            json!([
                { "account_id": l.a("1100"), "currency": "USD", "amount_currency": "100",
                  "rate": "0.90", "partner_type": "customer", "partner_id": ALPHA },
                { "account_id": l.a("4000"), "credit": "90" },
            ]),
        )
        .await;
    let line = line_on(&invoice, l.a("1100"));
    // Paid in full at today's 0.95: 95 in the company currency.
    let (s, paid) = l
        .pay(
            json!({ "partner_type": "customer", "partner_id": ALPHA, "amount": "100",
                     "currency": "USD", "line_ids": [line] }),
        )
        .await;
    assert_eq!(s, StatusCode::CREATED, "{paid}");
    let rec = &paid["reconciliation"];
    assert!(rec["exchange_entry_id"].is_string(), "{rec}");
    assert!(l.open_items("partner_type=customer").await.is_empty());
    assert_eq!(l.balance("1100").await, Decimal::ZERO);
    assert_eq!(l.balance("4950").await, q("-5"));

    // Undoing it reverses the exchange difference and opens both lines again.
    let (s, _) = req(
        &l.app,
        ADMIN,
        Method::DELETE,
        &format!(
            "/accounting/reconciliations/{}",
            rec["id"].as_str().unwrap()
        ),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    assert_eq!(l.balance("4950").await, Decimal::ZERO);
    let mut open: Vec<(Decimal, Decimal)> = l
        .open_items("partner_type=customer")
        .await
        .iter()
        .map(|i| (dec(&i["residual"]), dec(&i["residual_currency"])))
        .collect();
    open.sort();
    assert_eq!(open, vec![(q("-95"), q("-100")), (q("90"), q("100"))]);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_supplier_payment_takes_an_early_payment_discount(db: PgPool) {
    let l = Ledger::new(db).await;
    let (s, supplier) = post(
        &l.app,
        ADMIN,
        "/suppliers",
        json!({ "name": "Parts Ltd", "code": "PL1", "country": "be", "currency": "EUR" }),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{supplier}");
    let supplier = supplier["id"].as_str().unwrap().to_string();
    let bill = l
        .book(
            "PUR",
            json!([
                { "account_id": l.a("6000"), "debit": "200" },
                { "account_id": l.a("2000"), "credit": "200",
                  "partner_type": "supplier", "partner_id": supplier },
            ]),
        )
        .await;
    let line = line_on(&bill, l.a("2000"));
    let items = l
        .open_items(&format!("partner_type=supplier&partner_id={supplier}"))
        .await;
    assert_eq!(residuals(&items), vec![q("-200")]);
    assert_eq!(items[0]["partner_name"], "Parts Ltd");

    let payment = json!({ "partner_type": "supplier", "partner_id": supplier,
                          "amount": "196", "discount": "4", "line_ids": [line] });
    // Checks before anything is posted.
    let mut no_items = payment.clone();
    no_items["line_ids"] = json!([]);
    let (s, body) = l.pay(no_items).await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    // The discount cannot settle more than the bill leaves open after the payment.
    let mut too_much = payment.clone();
    too_much["discount"] = json!("5");
    let (s, body) = l.pay(too_much).await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    assert!(
        body["message"].as_str().unwrap().contains("at most 4"),
        "{body}"
    );
    let mut bad = payment.clone();
    bad["amount"] = json!("0");
    assert_eq!(l.pay(bad).await.0, StatusCode::UNPROCESSABLE_ENTITY);
    let mut bad = payment.clone();
    bad["partner_type"] = json!("employee");
    assert_eq!(l.pay(bad).await.0, StatusCode::UNPROCESSABLE_ENTITY);
    let mut sales_journal = payment.clone();
    sales_journal["date"] = json!(l.today);
    sales_journal["journal_id"] = json!(l.journals["SAL"]);
    let (s, _) = post(&l.app, ADMIN, "/accounting/payments", sales_journal.clone()).await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    sales_journal["journal_id"] = json!(l.journals["BNK"]);
    let (s, _) = post(&l.app, SALES, "/accounting/payments", sales_journal).await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    // A customer's invoice and a supplier's bill do not reconcile together.
    let customer = l.invoice("10").await;
    let (s, body) = post(
        &l.app,
        ADMIN,
        "/accounting/reconciliations",
        json!({ "line_ids": [customer, line] }),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{body}");

    let (s, paid) = l.pay(payment).await;
    assert_eq!(s, StatusCode::CREATED, "{paid}");
    assert!(l
        .open_items(&format!("partner_type=supplier&partner_id={supplier}"))
        .await
        .is_empty());
    assert_eq!(l.balance("1000").await, q("-196"));
    assert_eq!(l.balance("2000").await, Decimal::ZERO);
    assert_eq!(l.balance("4960").await, q("-4"));
    // The audit names the payment.
    let audited: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM audit.events WHERE entity = 'payment' AND action = 'registered'",
    )
    .fetch_one(&l.db)
    .await
    .unwrap();
    assert_eq!(audited, 1);
}
