//! Aged receivables and payables, customer statements and the revaluation of open items in a
//! foreign currency (ADR 0140, phase L3g).

mod common;

use std::collections::HashMap;

use axum::http::{Method, StatusCode};
use chrono::Datelike;
use common::{call, dec, raw, setup_test_environment, typst_available, Who};
use rust_decimal::Decimal;
use serde_json::{json, Value};
use sqlx::PgPool;

const ADMIN: &str = "admin@example.com";
const SALES: &str = "sales@example.com";
const COMPANY: &str = "00000000-0000-7000-8000-000000000001";
const COMPANY_B: &str = "00000000-0000-7000-8000-0000000000b2";
const ALPHA: &str = "00000000-0000-7000-8000-000000000401";

fn q(s: &str) -> Decimal {
    s.parse().unwrap()
}

/// The company after the accounting setup, with last year open as well: its dates are past
/// whatever today is.
struct Ledger {
    app: axum::Router,
    db: PgPool,
    accounts: HashMap<String, String>,
    journals: HashMap<String, String>,
    year: i32,
    year_id: String,
    beta: String,
}

impl Ledger {
    async fn new(db: PgPool) -> Self {
        let app = setup_test_environment(db.clone()).await;
        let year = tradocraft_core::today().year() - 1;
        let mut l = Ledger {
            app,
            db,
            accounts: HashMap::new(),
            journals: HashMap::new(),
            year,
            year_id: String::new(),
            beta: String::new(),
        };
        l.post("/accounting/setup", json!({}), StatusCode::OK).await;
        let made = l
            .post(
                "/accounting/fiscal-years",
                json!({ "start_date": format!("{year}-01-01") }),
                StatusCode::CREATED,
            )
            .await;
        l.year_id = made["id"].as_str().unwrap().into();
        let by_code = |v: Value| -> HashMap<String, String> {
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
        l.accounts = by_code(l.get("/accounting/accounts", StatusCode::OK).await);
        l.journals = by_code(l.get("/accounting/journals", StatusCode::OK).await);
        l.beta = sqlx::query_scalar(
            "SELECT id::text FROM crm.customers WHERE id <> $1::uuid ORDER BY code LIMIT 1",
        )
        .bind(ALPHA)
        .fetch_one(&l.db)
        .await
        .unwrap();
        l
    }

    async fn req(
        &self,
        user: &str,
        m: Method,
        uri: &str,
        body: Option<Value>,
    ) -> (StatusCode, Value) {
        call(&self.app, user, m, &format!("/api/v1{uri}"), body).await
    }

    async fn get(&self, uri: &str, expect: StatusCode) -> Value {
        let (s, body) = self.req(ADMIN, Method::GET, uri, None).await;
        assert_eq!(s, expect, "{uri}: {body}");
        body
    }

    async fn post(&self, uri: &str, body: Value, expect: StatusCode) -> Value {
        let (s, body) = self.req(ADMIN, Method::POST, uri, Some(body)).await;
        assert_eq!(s, expect, "{uri}: {body}");
        body
    }

    fn a(&self, code: &str) -> &str {
        &self.accounts[code]
    }

    /// A day of last year: `03-31`.
    fn day(&self, md: &str) -> String {
        format!("{}-{md}", self.year)
    }

    async fn rate(&self, md: &str, rate: &str) {
        self.post(
            "/exchange-rates",
            json!({ "currency": "USD", "rate_date": self.day(md), "rate": rate }),
            StatusCode::CREATED,
        )
        .await;
    }

    /// Posts an entry; returns the id of its first line.
    async fn book(&self, journal: &str, md: &str, reference: &str, lines: Value) -> String {
        let first = lines[0]["account_id"].clone();
        let draft = self
            .post(
                "/accounting/entries",
                json!({ "journal_id": self.journals[journal], "entry_date": self.day(md),
                        "reference": reference, "lines": lines }),
                StatusCode::CREATED,
            )
            .await;
        let entry = self
            .post(
                &format!("/accounting/entries/{}/post", draft["id"].as_str().unwrap()),
                json!({}),
                StatusCode::OK,
            )
            .await;
        let lines = entry["lines"].as_array().unwrap();
        lines.iter().find(|l| l["account_id"] == first).unwrap()["id"]
            .as_str()
            .unwrap()
            .into()
    }

    /// An invoice in the company currency; returns its receivable line.
    async fn invoice(&self, customer: &str, md: &str, due: &str, amount: &str) -> String {
        self.book(
            "SAL",
            md,
            &format!("INV-{md}"),
            json!([
                { "account_id": self.a("1100"), "debit": amount, "partner_type": "customer",
                  "partner_id": customer, "due_date": self.day(due) },
                { "account_id": self.a("4000"), "credit": amount },
            ]),
        )
        .await
    }

    /// An invoice of `amount` dollars at `rate`.
    async fn dollar_invoice(
        &self,
        customer: &str,
        md: &str,
        due: &str,
        amount: &str,
        rate: &str,
    ) -> String {
        self.book(
            "SAL",
            md,
            &format!("USD-{md}"),
            json!([
                { "account_id": self.a("1100"), "currency": "USD", "amount_currency": amount,
                  "rate": rate, "partner_type": "customer", "partner_id": customer,
                  "due_date": self.day(due) },
                { "account_id": self.a("4000"),
                  "credit": (q(amount) * q(rate)).round_dp(2).to_string() },
            ]),
        )
        .await
    }

    async fn pay(&self, body: Value) -> Value {
        let mut body = body;
        body["journal_id"] = json!(self.journals["BNK"]);
        self.post("/accounting/payments", body, StatusCode::CREATED)
            .await
    }

    async fn aged(&self, partner_type: &str, day: &str) -> Value {
        self.get(
            &format!("/accounting/aged-balances?partner_type={partner_type}&day={day}"),
            StatusCode::OK,
        )
        .await
    }

    /// The balance of an account in the trial balance at the end of a month of last year.
    async fn trial_balance(&self, code: &str, month: u32) -> Decimal {
        let t = self
            .get(
                &format!(
                    "/accounting/trial-balance?fiscal_year_id={}&to_period={month}",
                    self.year_id
                ),
                StatusCode::OK,
            )
            .await;
        t["lines"]
            .as_array()
            .unwrap()
            .iter()
            .find(|l| l["code"] == code)
            .map(|l| dec(&l["closing"]))
            .unwrap_or_default()
    }

    /// The aged totals are those of the trial balance at every month end, and of the ledger on
    /// days in between.
    async fn check_totals(&self) {
        for month in 1..=12u32 {
            let next =
                chrono::NaiveDate::from_ymd_opt(self.year + (month / 12) as i32, month % 12 + 1, 1)
                    .unwrap();
            let end = next.pred_opt().unwrap().to_string();
            for (side, code, sign) in [("customer", "1100", "1"), ("supplier", "2000", "-1")] {
                let aged = self.aged(side, &end).await;
                assert_eq!(
                    dec(&aged["total"]),
                    q(sign) * self.trial_balance(code, month).await,
                    "{side} on {end}: {aged}"
                );
            }
        }
        for md in ["01-15", "02-20", "03-28", "04-04", "04-05", "04-06"] {
            for side in ["customer", "supplier"] {
                let aged = self.aged(side, &self.day(md)).await;
                let mut total = Decimal::ZERO;
                for account in aged["accounts"].as_array().unwrap() {
                    assert_eq!(
                        dec(&account["open"]),
                        dec(&account["balance"]),
                        "{md}: {aged}"
                    );
                    total += dec(&account["balance"]);
                }
                assert_eq!(dec(&aged["total"]), total);
            }
        }
    }

    async fn preview(&self, md: &str) -> Value {
        self.get(
            &format!("/accounting/revaluations/preview?day={}", self.day(md)),
            StatusCode::OK,
        )
        .await
    }

    /// Books the revaluation as its preview shows it.
    async fn revalue(&self, md: &str) -> (StatusCode, Value) {
        let p = self.preview(md).await;
        self.req(
            ADMIN,
            Method::POST,
            "/accounting/revaluations",
            Some(json!({ "day": self.day(md), "gain": p["gain"], "loss": p["loss"] })),
        )
        .await
    }

    /// The balance of an account at the end of a day, debit minus credit.
    async fn balance(&self, code: &str, md: &str) -> Decimal {
        sqlx::query_scalar(
            "SELECT COALESCE(sum(l.debit - l.credit), 0) FROM accounting.journal_lines l
               JOIN accounting.journal_entries e ON e.id = l.entry_id
              WHERE l.company_id = $1::uuid AND l.account_id = $2::uuid AND e.status = 'posted'
                AND e.entry_date <= $3::date",
        )
        .bind(COMPANY)
        .bind(self.a(code))
        .bind(self.day(md))
        .fetch_one(&self.db)
        .await
        .unwrap()
    }
}

/// not due, then the overdue columns.
fn columns(row: &Value) -> Vec<Decimal> {
    std::iter::once(dec(&row["not_due"]))
        .chain(row["overdue"].as_array().unwrap().iter().map(dec))
        .collect()
}

fn row<'a>(aged: &'a Value, partner: &str) -> &'a Value {
    aged["partners"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["partner_id"] == partner)
        .unwrap_or_else(|| panic!("no row of {partner}: {aged}"))
}

fn amounts(texts: &[&str]) -> Vec<Decimal> {
    texts.iter().map(|t| q(t)).collect()
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_aged_totals_are_the_trial_balance_on_every_date(db: PgPool) {
    let l = Ledger::new(db).await;
    l.rate("01-01", "0.90").await;
    l.rate("04-01", "0.95").await;
    let first = l.invoice(ALPHA, "01-10", "02-09", "100").await;
    l.invoice(&l.beta, "02-01", "03-03", "60").await;
    let dollars = l
        .dollar_invoice(ALPHA, "03-01", "03-31", "100", "0.90")
        .await;
    // Part of the first invoice, and money that belongs to no invoice yet.
    l.pay(
        json!({ "partner_type": "customer", "partner_id": ALPHA, "date": l.day("02-20"),
                  "amount": "70", "line_ids": [first] }),
    )
    .await;
    l.pay(
        json!({ "partner_type": "customer", "partner_id": ALPHA, "date": l.day("03-15"),
                  "amount": "20", "line_ids": [] }),
    )
    .await;
    // The dollars at another rate, which books an exchange difference.
    let paid = l
        .pay(
            json!({ "partner_type": "customer", "partner_id": ALPHA, "date": l.day("04-05"),
                     "amount": "100", "currency": "USD", "line_ids": [dollars] }),
        )
        .await;
    // A balance without a customer.
    l.book(
        "GEN",
        "01-02",
        "Opening",
        json!([{ "account_id": l.a("1100"), "debit": "7" }, { "account_id": l.a("4000"), "credit": "7" }]),
    )
    .await;
    // A supplier who was paid in part.
    let supplier = l
        .post(
            "/suppliers",
            json!({ "name": "Parts Ltd", "code": "PL1", "country": "be", "currency": "EUR" }),
            StatusCode::CREATED,
        )
        .await;
    let supplier = supplier["id"].as_str().unwrap();
    let bill = l
        .book(
            "PUR",
            "01-05",
            "B-1",
            json!([
                { "account_id": l.a("2000"), "credit": "200", "partner_type": "supplier",
                  "partner_id": supplier, "due_date": l.day("01-20") },
                { "account_id": l.a("6000"), "debit": "200" },
            ]),
        )
        .await;
    l.pay(
        json!({ "partner_type": "supplier", "partner_id": supplier, "date": l.day("03-10"),
                  "amount": "50", "line_ids": [bill] }),
    )
    .await;
    l.check_totals().await;

    // Before the payment of 20 February the whole invoice was open.
    let aged = l.aged("customer", &l.day("02-19")).await;
    assert_eq!(
        columns(row(&aged, ALPHA)),
        amounts(&["0", "100", "0", "0", "0"])
    );
    let aged = l.aged("customer", &l.day("03-31")).await;
    // 90 of dollars is due that day; 30 is 50 days late, less the 20 of 15 March.
    assert_eq!(
        columns(row(&aged, ALPHA)),
        amounts(&["90", "-20", "30", "0", "0"])
    );
    assert_eq!(
        columns(row(&aged, &l.beta)),
        amounts(&["0", "60", "0", "0", "0"])
    );
    let last = aged["partners"].as_array().unwrap().last().unwrap();
    assert!(last["partner_id"].is_null(), "{last}");
    assert_eq!(columns(last), amounts(&["0", "0", "0", "7", "0"]));
    assert_eq!(columns(&aged), amounts(&["90", "40", "30", "7", "0"]));
    assert_eq!(dec(&aged["total"]), q("167"));
    // What is owed to a supplier is positive.
    let aged = l.aged("supplier", &l.day("03-31")).await;
    assert_eq!(
        columns(row(&aged, supplier)),
        amounts(&["0", "0", "0", "150", "0"])
    );
    assert_eq!(aged["partners"][0]["partner_name"], "Parts Ltd");

    // The app sends a day with a time.
    let same = l
        .aged("customer", &format!("{}T00:00:00.000Z", l.day("03-31")))
        .await;
    assert_eq!(dec(&same["total"]), q("167"));

    // Other columns, and the items behind a row.
    let uri = format!(
        "/accounting/aged-balances?partner_type=customer&day={}",
        l.day("03-31")
    );
    let aged = l.get(&format!("{uri}&days=45"), StatusCode::OK).await;
    assert_eq!(columns(row(&aged, ALPHA)), amounts(&["90", "-20", "30"]));
    l.get(
        &format!("{uri}&days=60,30"),
        StatusCode::UNPROCESSABLE_ENTITY,
    )
    .await;
    l.get(
        "/accounting/aged-balances?partner_type=employee",
        StatusCode::UNPROCESSABLE_ENTITY,
    )
    .await;
    let items_uri = format!(
        "/accounting/aged-balances/items?partner_type=customer&day={}",
        l.day("03-31")
    );
    let items = l
        .get(&format!("{items_uri}&partner_id={ALPHA}"), StatusCode::OK)
        .await;
    let open: Vec<_> = items
        .as_array()
        .unwrap()
        .iter()
        .map(|i| dec(&i["open"]))
        .collect();
    assert_eq!(open, amounts(&["30", "-20", "90"]));
    assert_eq!(dec(&items[0]["amount"]), q("100"));
    assert_eq!(dec(&items[2]["open_currency"]), q("100"));
    let items = l.get(&items_uri, StatusCode::OK).await;
    assert_eq!(items.as_array().unwrap().len(), 1, "{items}");

    // Undoing the reconciliation opens both sides again; the totals stay those of the ledger.
    let (s, body) = l
        .req(
            ADMIN,
            Method::DELETE,
            &format!(
                "/accounting/reconciliations/{}",
                paid["reconciliation"]["id"].as_str().unwrap()
            ),
            None,
        )
        .await;
    assert_eq!(s, StatusCode::NO_CONTENT, "{body}");
    l.check_totals().await;

    // Reading needs its permission, and another company sees none of it.
    let (s, _) = l.req(SALES, Method::GET, &uri, None).await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    let (s, aged) = as_company_b(&l, Method::GET, &uri, None).await;
    assert_eq!(s, StatusCode::OK, "{aged}");
    assert_eq!(aged["partners"], json!([]));
    assert_eq!(aged["accounts"], json!([]));
    let (_, items) = as_company_b(
        &l,
        Method::GET,
        &format!("{items_uri}&partner_id={ALPHA}"),
        None,
    )
    .await;
    assert_eq!(items, json!([]));
}

/// A request of the administrator, who works for a second company as well.
async fn as_company_b(
    l: &Ledger,
    m: Method,
    uri: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    use http_body_util::BodyExt;
    for sql in [
        "INSERT INTO core.companies (id, name, legal_name, country_code, currency, default_language)
         VALUES ($1::uuid, 'Company B', 'Company B NV', 'BE', 'EUR', 'en') ON CONFLICT DO NOTHING",
        "INSERT INTO core.user_companies (user_id, company_id, roles)
         SELECT id, $1::uuid, ARRAY['admin'] FROM core.users WHERE email = 'admin@example.com'
         ON CONFLICT DO NOTHING",
    ] {
        sqlx::query(sql).bind(COMPANY_B).execute(&l.db).await.unwrap();
    }
    let req = axum::http::Request::builder()
        .method(m)
        .uri(format!("/api/v1{uri}"))
        .header("x-dev-user", ADMIN)
        .header("x-company-id", COMPANY_B)
        .header("content-type", "application/json")
        .body(axum::body::Body::from(
            body.map(|b| b.to_string()).unwrap_or_default(),
        ))
        .unwrap();
    let res = tower::ServiceExt::oneshot(l.app.clone(), req)
        .await
        .unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_revaluation_counts_for_its_day_only_and_can_be_undone(db: PgPool) {
    let l = Ledger::new(db).await;
    l.rate("01-01", "0.90").await;
    l.rate("03-30", "0.95").await;
    let first = l
        .dollar_invoice(ALPHA, "02-01", "03-03", "100", "0.90")
        .await;
    l.dollar_invoice(&l.beta, "02-10", "03-12", "100", "0.99")
        .await;
    l.invoice(ALPHA, "02-11", "03-13", "40").await;

    let p = l.preview("03-31").await;
    assert_eq!((dec(&p["gain"]), dec(&p["loss"])), (q("5"), q("4")), "{p}");
    assert_eq!(p["balances"].as_array().unwrap().len(), 1);
    let b = &p["balances"][0];
    assert_eq!(
        (dec(&b["open"]), dec(&b["booked"]), dec(&b["value"])),
        (q("200"), q("189"), q("190"))
    );
    assert_eq!(b["rate_date"], json!(l.day("03-30")));
    assert!(p["booked_id"].is_null());

    // Only what was seen is booked, by who may post.
    let input = json!({ "day": l.day("03-31"), "gain": "5", "loss": "4" });
    let (s, _) = l
        .req(
            SALES,
            Method::POST,
            "/accounting/revaluations",
            Some(input.clone()),
        )
        .await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    let mut stale = input.clone();
    stale["gain"] = json!("6");
    l.post("/accounting/revaluations", stale, StatusCode::CONFLICT)
        .await;
    let made = l
        .post(
            "/accounting/revaluations",
            input.clone(),
            StatusCode::CREATED,
        )
        .await;
    assert_eq!(made["rates"], json!({ "USD": "0.95" }));
    let id = made["id"].as_str().unwrap();
    // 1 more on the day itself, gone the day after.
    assert_eq!(l.balance("1100", "03-31").await, q("230"));
    assert_eq!(l.balance("1100", "04-01").await, q("229"));
    assert_eq!(l.balance("4950", "03-31").await, q("-5"));
    assert_eq!(l.balance("6900", "03-31").await, q("4"));
    assert_eq!(l.balance("4950", "04-01").await, Decimal::ZERO);
    assert_eq!(l.balance("6900", "04-01").await, Decimal::ZERO);
    // On the partner it is about, in the column of the item.
    let aged = l.aged("customer", &l.day("03-31")).await;
    assert_eq!(dec(&row(&aged, ALPHA)["total"]), q("135"));
    assert_eq!(dec(&row(&aged, &l.beta)["total"]), q("95"));
    assert_eq!(dec(&row(&aged, ALPHA)["overdue"][0]), q("135"));
    l.check_totals().await;
    // The pair is not among what can be paid.
    let open = l
        .get(
            "/accounting/open-items?partner_type=customer",
            StatusCode::OK,
        )
        .await;
    assert_eq!(open.as_array().unwrap().len(), 3, "{open}");

    let body = l
        .post("/accounting/revaluations", input, StatusCode::CONFLICT)
        .await;
    assert!(body["message"].as_str().unwrap().contains("undo"), "{body}");
    assert_eq!(l.preview("03-31").await["booked_id"], made["id"]);

    // The next month starts from what the items are booked at, not from the revaluation.
    l.rate("04-30", "0.90").await;
    let p = l.preview("04-30").await;
    assert_eq!((dec(&p["gain"]), dec(&p["loss"])), (q("0"), q("9")), "{p}");
    // The payment books its own difference with the rate of the invoice.
    l.pay(
        json!({ "partner_type": "customer", "partner_id": ALPHA, "date": l.day("04-15"),
                  "amount": "100", "currency": "USD", "line_ids": [first] }),
    )
    .await;
    assert_eq!(l.balance("4950", "04-15").await, q("-5"));

    // Another company cannot touch it.
    let uri = format!("/accounting/revaluations/{id}");
    assert_eq!(
        as_company_b(&l, Method::DELETE, &uri, None).await.0,
        StatusCode::NOT_FOUND
    );
    let (_, list) = as_company_b(&l, Method::GET, "/accounting/revaluations", None).await;
    assert_eq!(list, json!([]));
    assert_eq!(
        l.req(SALES, Method::DELETE, &uri, None).await.0,
        StatusCode::FORBIDDEN
    );
    // Undone, both days are as before.
    let (s, body) = l.req(ADMIN, Method::DELETE, &uri, None).await;
    assert_eq!(s, StatusCode::NO_CONTENT, "{body}");
    assert_eq!(l.balance("1100", "03-31").await, q("229"));
    assert_eq!(l.balance("1100", "04-01").await, q("229"));
    assert_eq!(l.balance("4950", "03-31").await, Decimal::ZERO);
    let aged = l.aged("customer", &l.day("03-31")).await;
    assert_eq!(dec(&row(&aged, ALPHA)["total"]), q("130"));
    l.check_totals().await;
    assert_eq!(
        l.req(ADMIN, Method::DELETE, &uri, None).await.0,
        StatusCode::CONFLICT
    );
    // It can be booked again, and both stay in the list.
    let (s, body) = l.revalue("03-31").await;
    assert_eq!(s, StatusCode::CREATED, "{body}");
    let list = l.get("/accounting/revaluations", StatusCode::OK).await;
    assert_eq!(list.as_array().unwrap().len(), 2);
    assert!(list[0]["undone_at"].is_null() && !list[1]["undone_at"].is_null());
    let actions: Vec<String> = sqlx::query_scalar(
        "SELECT action FROM audit.events WHERE entity = 'revaluation' ORDER BY id",
    )
    .fetch_all(&l.db)
    .await
    .unwrap();
    assert_eq!(actions, ["booked", "undone", "booked"]);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_revaluation_needs_rates_open_periods_and_something_to_revalue(db: PgPool) {
    let l = Ledger::new(db).await;
    // No foreign items: nothing to do, and no rate is asked for.
    let (s, body) = l.revalue("03-31").await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    let tomorrow = tradocraft_core::today().succ_opt().unwrap();
    l.get(
        &format!("/accounting/revaluations/preview?day={tomorrow}"),
        StatusCode::UNPROCESSABLE_ENTITY,
    )
    .await;
    // A dearer dollar makes a debt larger: a loss.
    l.rate("03-01", "0.95").await;
    l.book(
        "PUR",
        "02-01",
        "B-1",
        json!([
            { "account_id": l.a("2000"), "currency": "USD", "amount_currency": "-100",
              "rate": "0.90", "due_date": l.day("03-03") },
            { "account_id": l.a("6000"), "debit": "90" },
        ]),
    )
    .await;
    // There is no rate on or before 28 February.
    l.get(
        &format!("/accounting/revaluations/preview?day={}", l.day("02-28")),
        StatusCode::UNPROCESSABLE_ENTITY,
    )
    .await;
    // The day after has to be open too.
    let april: String = sqlx::query_scalar(
        "SELECT id::text FROM accounting.fiscal_periods WHERE company_id = $1::uuid AND start_date = $2::date",
    )
    .bind(COMPANY)
    .bind(l.day("04-01"))
    .fetch_one(&l.db)
    .await
    .unwrap();
    l.post(
        &format!("/accounting/periods/{april}/close"),
        json!({}),
        StatusCode::OK,
    )
    .await;
    let (s, body) = l.revalue("03-31").await;
    assert_eq!(s, StatusCode::CONFLICT, "{body}");
    assert_eq!(l.balance("2000", "12-31").await, q("-90"));
    l.post(
        &format!("/accounting/periods/{april}/reopen"),
        json!({}),
        StatusCode::OK,
    )
    .await;

    // Unrealised differences can have their own accounts.
    let mappings = l.get("/accounting/account-mappings", StatusCode::OK).await;
    let roles: Vec<&str> = mappings
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|m| m["role"].as_str())
        .collect();
    assert!(
        roles.contains(&"unrealised_exchange_gain") && roles.contains(&"unrealised_exchange_loss")
    );
    let (s, body) = l.revalue("03-31").await;
    assert_eq!(s, StatusCode::CREATED, "{body}");
    assert_eq!((dec(&body["gain"]), dec(&body["loss"])), (q("0"), q("5")));
    assert_eq!(l.balance("2000", "03-31").await, q("-95"));
    assert_eq!(l.balance("2000", "04-01").await, q("-90"));
    l.check_totals().await;
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_customer_gets_a_statement_as_pdf_and_by_mail(db: PgPool) {
    let l = Ledger::new(db).await;
    l.rate("01-01", "0.90").await;
    l.rate("03-30", "0.95").await;
    let uri = format!("/accounting/customer-statements/{ALPHA}");
    let on = |md: &str| format!("day={}", l.day(md));
    // Nothing open: no statement.
    l.get(
        &format!("{uri}?{}", on("03-31")),
        StatusCode::UNPROCESSABLE_ENTITY,
    )
    .await;
    l.get(
        "/accounting/customer-statements/00000000-0000-7000-8000-00000000dead",
        StatusCode::NOT_FOUND,
    )
    .await;

    l.invoice(ALPHA, "01-10", "02-09", "100").await;
    l.invoice(ALPHA, "03-10", "04-09", "50").await;
    l.dollar_invoice(ALPHA, "02-01", "03-03", "200", "0.90")
        .await;
    l.invoice(&l.beta, "01-11", "02-10", "999").await;
    l.pay(
        json!({ "partner_type": "customer", "partner_id": ALPHA, "date": l.day("03-15"),
                  "amount": "20", "reference": "Transfer 17", "line_ids": [] }),
    )
    .await;
    let (s, body) = l.revalue("03-31").await;
    assert_eq!(s, StatusCode::CREATED, "{body}");

    // The revaluation is no business of the customer.
    let st = l
        .get(&format!("{uri}?{}", on("03-31")), StatusCode::OK)
        .await;
    let sections = st["currencies"].as_array().unwrap();
    assert_eq!(sections.len(), 2, "{st}");
    assert_eq!(sections[0]["currency"], "EUR");
    assert_eq!(
        (dec(&sections[0]["total"]), dec(&sections[0]["overdue"])),
        (q("130"), q("100"))
    );
    let items = sections[0]["items"].as_array().unwrap();
    assert_eq!(items.len(), 3);
    assert_eq!(items[0]["document"], "INV-01-10");
    assert!(items[0]["days_overdue"].as_i64().unwrap() >= 50);
    assert_eq!(
        (&items[1]["kind"], &items[1]["document"]),
        (&json!("payment"), &json!("Transfer 17"))
    );
    assert_eq!(dec(&sections[1]["total"]), q("200"));
    // Neither is its reversal, also when somebody undid the match of the two.
    let matches: Vec<String> = sqlx::query_scalar(
        "SELECT DISTINCT x.reconciliation_id::text FROM accounting.reconciliation_lines x
           JOIN accounting.journal_lines l ON l.id = x.line_id
          WHERE l.entry_id = $1::uuid",
    )
    .bind(body["entry_id"].as_str().unwrap())
    .fetch_all(&l.db)
    .await
    .unwrap();
    assert_eq!(matches.len(), 1);
    let (s, undone) = l
        .req(
            ADMIN,
            Method::DELETE,
            &format!("/accounting/reconciliations/{}", matches[0]),
            None,
        )
        .await;
    assert_eq!(s, StatusCode::NO_CONTENT, "{undone}");
    let next = l
        .get(&format!("{uri}?{}", on("04-01")), StatusCode::OK)
        .await;
    assert_eq!(dec(&next["currencies"][0]["total"]), q("130"), "{next}");

    let (s, _) = l.req(SALES, Method::GET, &uri, None).await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    let send = format!("{uri}/send");
    let (s, _) = l.req(SALES, Method::POST, &send, Some(json!({}))).await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    let (s, _) = as_company_b(&l, Method::GET, &uri, None).await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    l.post(
        &send,
        json!({ "day": l.day("03-31"), "to": "nobody" }),
        StatusCode::UNPROCESSABLE_ENTITY,
    )
    .await;
    sqlx::query("UPDATE crm.customers SET email = NULL WHERE id = $1::uuid")
        .bind(ALPHA)
        .execute(&l.db)
        .await
        .unwrap();
    l.post(
        &send,
        json!({ "day": l.day("03-31") }),
        StatusCode::CONFLICT,
    )
    .await;

    if !typst_available() {
        return;
    }
    let (s, headers, pdf) = raw(
        &l.app,
        Who::Staff(ADMIN),
        Method::GET,
        &format!("/api/v1{uri}/pdf?{}", on("03-31")),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(headers["content-type"], "application/pdf");
    assert!(pdf.starts_with(b"%PDF"));
    sqlx::query("UPDATE crm.customers SET email = 'books@alpha.example', language = 'nl' WHERE id = $1::uuid")
        .bind(ALPHA)
        .execute(&l.db)
        .await
        .unwrap();
    let sent = l
        .post(&send, json!({ "day": l.day("03-31") }), StatusCode::OK)
        .await;
    assert_eq!(sent["to"], "books@alpha.example");
    let (to, subject, file): (String, String, String) = sqlx::query_as(
        "SELECT to_address, subject, attachment_name FROM core.mail_outbox ORDER BY created_at DESC LIMIT 1",
    )
    .fetch_one(&l.db)
    .await
    .unwrap();
    assert_eq!(to, "books@alpha.example");
    assert_eq!(subject, format!("Rekeningoverzicht op 31/03/{}", l.year));
    assert_eq!(file, format!("statement-{}.pdf", l.day("03-31")));
    let audited: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM audit.events WHERE entity = 'customer_statement' AND action = 'sent'",
    )
    .fetch_one(&l.db)
    .await
    .unwrap();
    assert_eq!(audited, 1);
}
