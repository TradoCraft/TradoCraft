//! Closing a fiscal year (ADR 0149, phase L8).

mod common;

use std::collections::HashMap;

use axum::http::{Method, StatusCode};
use chrono::Datelike;
use common::{call, dec, setup_test_environment};
use rust_decimal::Decimal;
use serde_json::{json, Value};
use sqlx::PgPool;

const ADMIN: &str = "admin@example.com";
const SALES: &str = "sales@example.com";

fn d(s: &str) -> Decimal {
    s.parse().unwrap()
}

/// The company as book of record, with two years that have ended and this one.
struct Books {
    app: axum::Router,
    db: PgPool,
    accounts: HashMap<String, String>,
    journals: HashMap<String, String>,
    /// The years by their number: 0 is the oldest.
    years: Vec<String>,
    first: i32,
}

impl Books {
    async fn new(db: PgPool) -> Self {
        let app = setup_test_environment(db.clone()).await;
        let first = tradocraft_core::today().year() - 2;
        let mut b = Books {
            app,
            db,
            accounts: HashMap::new(),
            journals: HashMap::new(),
            years: vec![],
            first,
        };
        // Creates the year that holds today as well.
        let made = b.post("/accounting/setup", json!({}), 200).await;
        for y in [first, first + 1] {
            let input = json!({ "start_date": format!("{y}-01-01") });
            let year = b.post("/accounting/fiscal-years", input, 201).await;
            b.years.push(year["id"].as_str().unwrap().into());
        }
        b.years
            .push(made["fiscal_year_id"].as_str().unwrap().into());
        let ids = |v: Value| -> HashMap<String, String> {
            let text = |v: &Value| v.as_str().unwrap().to_string();
            let rows = v.as_array().unwrap().iter();
            rows.map(|a| (text(&a["code"]), text(&a["id"]))).collect()
        };
        b.accounts = ids(b.get("/accounting/accounts").await);
        b.journals = ids(b.get("/accounting/journals").await);
        b.settings(json!({ "mode": "book_of_record" })).await;
        b
    }

    async fn send(&self, user: &str, m: Method, uri: &str, body: Option<Value>) -> (u16, Value) {
        let (s, v) = call(&self.app, user, m, &format!("/api/v1{uri}"), body).await;
        (s.as_u16(), v)
    }

    async fn get(&self, uri: &str) -> Value {
        let (s, v) = self.send(ADMIN, Method::GET, uri, None).await;
        assert_eq!(s, 200, "{uri}: {v}");
        v
    }

    async fn post(&self, uri: &str, body: Value, expect: u16) -> Value {
        let (s, v) = self.send(ADMIN, Method::POST, uri, Some(body)).await;
        assert_eq!(s, expect, "{uri}: {v}");
        v
    }

    async fn settings(&self, body: Value) {
        let uri = "/accounting/settings";
        let (s, v) = self.send(ADMIN, Method::PUT, uri, Some(body)).await;
        assert_eq!(s, 200, "{v}");
    }

    async fn draft(&self, year: usize, md: &str, lines: &[(&str, &str)]) -> String {
        let lines: Vec<Value> = lines
            .iter()
            .map(|(account, amount)| {
                let side = if amount.starts_with('-') {
                    "credit"
                } else {
                    "debit"
                };
                json!({ "account_id": self.accounts[*account], side: amount.trim_start_matches('-') })
            })
            .collect();
        let body = json!({ "journal_id": self.journals["GEN"], "lines": lines,
                           "entry_date": format!("{}-{md}", self.first + year as i32) });
        let made = self.post("/accounting/entries", body, 201).await;
        made["id"].as_str().unwrap().into()
    }

    async fn book(&self, year: usize, md: &str, lines: &[(&str, &str)]) -> String {
        let id = self.draft(year, md, lines).await;
        let uri = format!("/accounting/entries/{id}/post");
        self.post(&uri, json!({}), 200).await;
        id
    }

    fn uri(&self, year: usize, action: &str) -> String {
        format!("/accounting/fiscal-years/{}/{action}", self.years[year])
    }

    async fn preview(&self, year: usize) -> Value {
        self.get(&self.uri(year, "close-preview")).await
    }

    async fn close(&self, year: usize, result: &str, expect: u16) -> Value {
        let uri = self.uri(year, "close");
        self.post(&uri, json!({ "result": result }), expect).await
    }

    /// The balance of an account at the end of a year.
    async fn balance(&self, year: usize, account: &str) -> Decimal {
        let uri = format!(
            "/accounting/trial-balance?fiscal_year_id={}",
            self.years[year]
        );
        let t = self.get(&uri).await;
        let mut lines = t["lines"].as_array().unwrap().iter();
        lines
            .find(|l| l["code"] == account)
            .map_or(Decimal::ZERO, |l| dec(&l["closing"]))
    }

    async fn statement(&self, year: usize, kind: &str, line: &str) -> Decimal {
        let uri = format!(
            "/accounting/reports/statement?kind={kind}&fiscal_year_id={}",
            self.years[year]
        );
        let s = self.get(&uri).await;
        let mut lines = s["lines"].as_array().unwrap().iter();
        let found = lines.find(|l| l["code"] == line).expect(line);
        dec(&found["amounts"][0])
    }

    async fn sound(&self) {
        let check = self.get("/accounting/integrity").await;
        assert_eq!(check["ok"], json!(true), "{check}");
    }
}

fn codes(v: &Value) -> Vec<&str> {
    let rows = v.as_array().unwrap().iter();
    rows.map(|i| i["code"].as_str().unwrap()).collect()
}

fn statuses(year: &Value) -> Vec<&str> {
    let rows = year["periods"].as_array().unwrap().iter();
    rows.map(|p| p["status"].as_str().unwrap()).collect()
}

/// A profit of 200 in the first year and a loss of 50 in the second.
async fn traded(db: PgPool) -> Books {
    let b = Books::new(db).await;
    b.book(0, "01-02", &[("1000", "1000"), ("3000", "-1000")])
        .await;
    b.book(0, "03-10", &[("1100", "500"), ("4000", "-500")])
        .await;
    b.book(0, "04-10", &[("6000", "300"), ("1000", "-300")])
        .await;
    b.book(1, "05-10", &[("6000", "50"), ("1000", "-50")]).await;
    b
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_result_goes_to_equity_and_the_reports_keep_it(db: PgPool) {
    let b = traded(db).await;
    let p = b.preview(0).await;
    assert_eq!(p["problems"], json!([]));
    assert_eq!(codes(&p["warnings"]), ["posting_off"]);
    assert_eq!(dec(&p["income"]), d("500"));
    assert_eq!(dec(&p["expenses"]), d("300"));
    assert_eq!(dec(&p["result"]), d("200"));
    assert_eq!(p["account_code"], "3100");
    assert_eq!(codes(&p["lines"]), ["4000", "6000"]);

    b.close(0, "199", 409).await;
    let year = b.close(0, "200", 200).await;
    assert_eq!(dec(&year["result"]), d("200"));
    assert!(year["closed_at"].is_string());
    assert_eq!(statuses(&year), ["closed"; 12]);
    let number = year["closing_entry_number"].as_str().unwrap();
    assert!(number.starts_with("CLS/"), "{number}");
    let entry = b
        .get(&format!(
            "/accounting/entries/{}",
            year["closing_entry_id"].as_str().unwrap()
        ))
        .await;
    assert_eq!(entry["entry_date"], json!(format!("{}-12-31", b.first)));

    for (account, amount) in [
        ("4000", "0"),
        ("6000", "0"),
        ("3100", "-200"),
        ("1000", "700"),
    ] {
        assert_eq!(b.balance(0, account).await, d(amount));
    }
    // The next year starts with the balances and without the result.
    assert_eq!(b.balance(1, "1000").await, d("650"));
    assert_eq!(b.balance(1, "6000").await, d("50"));
    assert_eq!(b.statement(0, "profit_loss", "result").await, d("200"));
    for (year, line, amount) in [
        (0, "result_year", "0"),
        (0, "result_earlier", "0"),
        (0, "total_assets", "1200"),
        (0, "total_equity_and_liabilities", "1200"),
        (1, "result_year", "-50"),
        (1, "result_earlier", "0"),
        (1, "total_equity_and_liabilities", "1150"),
    ] {
        let shown = b.statement(year, "balance_sheet", line).await;
        assert_eq!(shown, d(amount), "{year} {line}");
    }
    b.sound().await;

    // A loss is taken from equity.
    b.close(1, "-50", 200).await;
    assert_eq!(b.balance(1, "3100").await, d("-150"));
    b.sound().await;
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn what_stands_in_the_way_is_named(db: PgPool) {
    let b = traded(db).await;
    assert_eq!(
        codes(&b.preview(1).await["problems"]),
        ["earlier_year_open"]
    );
    b.close(1, "-50", 409).await;
    let p = b.preview(2).await;
    assert_eq!(codes(&p["problems"]), ["not_ended", "earlier_year_open"]);
    assert!(codes(&p["warnings"]).contains(&"no_next_year"));

    let draft = b.draft(0, "06-01", &[("6000", "5"), ("1000", "-5")]).await;
    b.settings(json!({ "mode": "export" })).await;
    sqlx::query(
        "UPDATE accounting.account_mappings m SET account_id = a.id
           FROM accounting.accounts a
          WHERE m.role = 'retained_earnings' AND a.company_id = m.company_id AND a.code = '2300'",
    )
    .execute(&b.db)
    .await
    .unwrap();
    let journal = json!({ "code": "CLS", "name": "Closing", "kind": "closing", "active": false });
    let uri = format!("/accounting/journals/{}", b.journals["CLS"]);
    let (s, v) = b.send(ADMIN, Method::PUT, &uri, Some(journal)).await;
    assert_eq!(s, 200, "{v}");
    assert_eq!(
        codes(&b.preview(0).await["problems"]),
        ["export_mode", "drafts", "account", "journal"]
    );
    b.close(0, "200", 409).await;
    sqlx::query("DELETE FROM accounting.account_mappings WHERE role = 'retained_earnings'")
        .execute(&b.db)
        .await
        .unwrap();
    // Only the closing needs that account.
    b.settings(json!({ "automatic_posting": true })).await;
    let p = b.preview(0).await;
    assert_eq!(p["account_id"], Value::Null);
    assert!(codes(&p["problems"]).contains(&"account"));
    let year = &b.get("/accounting/fiscal-years").await[2];
    assert_eq!(year["closed_at"], Value::Null);
    assert_eq!(statuses(year), ["open"; 12]);
    assert_eq!(
        b.get(&format!("/accounting/entries/{draft}")).await["status"],
        "draft"
    );
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_closed_year_is_reopened_in_order_until_it_is_locked(db: PgPool) {
    let b = traded(db).await;
    b.post(&b.uri(0, "reopen"), json!({}), 409).await;
    b.post(&b.uri(0, "lock"), json!({}), 409).await;
    let closed = b.close(0, "200", 200).await;
    b.close(0, "200", 409).await;
    let (s, _) = b
        .send(ADMIN, Method::GET, &b.uri(0, "close-preview"), None)
        .await;
    assert_eq!(s, 409);

    // Nothing gets into the year, and its entry is not reversed by hand.
    let period = closed["periods"][5]["id"].as_str().unwrap();
    let period = format!("/accounting/periods/{period}/reopen");
    b.post(&period, json!({}), 409).await;
    let entry = closed["closing_entry_id"].as_str().unwrap();
    let reverse = format!("/accounting/entries/{entry}/reverse");
    b.post(&reverse, json!({}), 409).await;
    let before = json!({ "start_date": format!("{}-01-01", b.first - 1) });
    b.post("/accounting/fiscal-years", before, 409).await;

    b.close(1, "-50", 200).await;
    b.post(&b.uri(0, "reopen"), json!({}), 409).await;
    b.post(&b.uri(1, "reopen"), json!({}), 200).await;
    let open = b.post(&b.uri(0, "reopen"), json!({}), 200).await;
    assert_eq!(open["closed_at"], Value::Null);
    assert_eq!(open["result"], Value::Null);
    assert_eq!(statuses(&open), ["closed"; 12]);
    assert_eq!(b.balance(0, "4000").await, d("-500"));
    assert_eq!(b.balance(0, "3100").await, Decimal::ZERO);
    assert_eq!(b.statement(0, "profit_loss", "result").await, d("200"));

    // Corrected and closed again.
    b.post(&period, json!({}), 200).await;
    b.book(0, "06-20", &[("6000", "20"), ("1000", "-20")]).await;
    b.close(0, "200", 409).await;
    b.close(0, "180", 200).await;
    assert_eq!(b.balance(0, "3100").await, d("-180"));
    b.sound().await;

    let locked = b.post(&b.uri(0, "lock"), json!({}), 200).await;
    assert_eq!(statuses(&locked), ["locked"; 12]);
    b.post(&b.uri(0, "lock"), json!({}), 200).await;
    b.post(&b.uri(0, "reopen"), json!({}), 409).await;
}

/// Months that were closed or locked before, a lock date, accounts switched off since and a
/// required dimension do not keep the year from being closed.
#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_year_whose_months_are_closed_can_still_be_closed(db: PgPool) {
    let b = traded(db).await;
    sqlx::query("UPDATE accounting.accounts SET active = false WHERE code = '6000'")
        .execute(&b.db)
        .await
        .unwrap();
    let dims = b.get("/accounting/analytic-dimensions").await;
    let required = json!({ "dimension_id": dims[0]["id"], "account_kind": "expense" });
    b.post("/accounting/analytic-requirements", required, 201)
        .await;
    b.settings(json!({ "lock_date": format!("{}-12-31", b.first) }))
        .await;
    let years = b.get("/accounting/fiscal-years").await;
    let december = years[2]["periods"][11]["id"].as_str().unwrap();
    for action in ["close", "lock"] {
        let uri = format!("/accounting/periods/{december}/{action}");
        b.post(&uri, json!({}), 200).await;
    }
    let year = b.close(0, "200", 200).await;
    let months = statuses(&year);
    assert_eq!((months[0], months[11]), ("closed", "locked"));
    b.post(&b.uri(0, "reopen"), json!({}), 409).await;
    b.sound().await;
}

/// A year without any result closes without an entry.
#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn an_empty_year_has_no_closing_entry(db: PgPool) {
    let b = Books::new(db).await;
    let year = b.close(0, "0", 200).await;
    assert_eq!(year["closing_entry_id"], Value::Null);
    assert_eq!(dec(&year["result"]), Decimal::ZERO);
    // One that breaks even has an entry without a line for equity.
    b.book(1, "03-01", &[("1000", "70"), ("4000", "-70")]).await;
    b.book(1, "03-02", &[("6000", "70"), ("1000", "-70")]).await;
    let year = b.close(1, "0", 200).await;
    let entry = year["closing_entry_id"].as_str().unwrap();
    let entry = b.get(&format!("/accounting/entries/{entry}")).await;
    assert_eq!(entry["lines"].as_array().unwrap().len(), 2);
    b.sound().await;
}

/// A posting that is under way is waited for and counts in the result.
#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn closing_waits_for_a_posting(db: PgPool) {
    let b = traded(db).await;
    let mut tx = b.db.begin().await.unwrap();
    sqlx::query("SELECT 1 FROM accounting.settings FOR SHARE")
        .execute(&mut *tx)
        .await
        .unwrap();
    let closing = b.close(0, "200", 200);
    let release = async {
        common::wait_for_blocked(&b.db, 1).await;
        tx.commit().await.unwrap();
    };
    tokio::join!(closing, release);
}

/// The account and the journal are held: a change of their kind that commits while the year is
/// being closed is seen.
#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_changed_account_or_journal_stops_the_closing(db: PgPool) {
    let b = traded(db).await;
    for (change, back) in [
        (
            "UPDATE accounting.accounts SET kind = 'expense' WHERE code = '3100'",
            "UPDATE accounting.accounts SET kind = 'equity' WHERE code = '3100'",
        ),
        (
            "UPDATE accounting.journals SET kind = 'general' WHERE code = 'CLS'",
            "UPDATE accounting.journals SET kind = 'closing' WHERE code = 'CLS'",
        ),
    ] {
        let mut tx = b.db.begin().await.unwrap();
        sqlx::query(change).execute(&mut *tx).await.unwrap();
        let closing = b.close(0, "200", 409);
        let release = async {
            common::wait_for_blocked(&b.db, 1).await;
            tx.commit().await.unwrap();
        };
        tokio::join!(closing, release);
        sqlx::query(back).execute(&b.db).await.unwrap();
    }
    b.close(0, "200", 200).await;
}

/// The closing entry is not bound to the 1000 lines of an entry made by hand.
#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_long_chart_closes_and_reopens(db: PgPool) {
    let mut b = Books::new(db).await;
    sqlx::query(
        "INSERT INTO accounting.accounts (id, company_id, code, name, kind)
         SELECT gen_random_uuid(), a.company_id, 'X' || n, 'Sales ' || n, 'income'
           FROM accounting.accounts a, generate_series(1000, 2000) n WHERE a.code = '4000'",
    )
    .execute(&b.db)
    .await
    .unwrap();
    let added: Vec<(String, uuid::Uuid)> =
        sqlx::query_as("SELECT code, id FROM accounting.accounts WHERE code LIKE 'X%'")
            .fetch_all(&b.db)
            .await
            .unwrap();
    let codes: Vec<String> = added.iter().map(|a| a.0.clone()).collect();
    let added = added.into_iter().map(|(code, id)| (code, id.to_string()));
    b.accounts.extend(added);
    for part in codes.chunks(600) {
        let total = part.len().to_string();
        let mut lines = vec![("1000", total.as_str())];
        lines.extend(part.iter().map(|code| (code.as_str(), "-1")));
        b.book(0, "02-01", &lines).await;
    }
    b.close(0, "1001", 200).await;
    b.post(&b.uri(0, "reopen"), json!({}), 200).await;
    b.sound().await;
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn others_cannot_close(db: PgPool) {
    let b = traded(db).await;
    for (m, action, body) in [
        (Method::GET, "close-preview", None),
        (Method::POST, "close", Some(json!({ "result": "200" }))),
        (Method::POST, "reopen", None),
        (Method::POST, "lock", None),
    ] {
        let uri = b.uri(0, action);
        let (s, v) = b.send(SALES, m.clone(), &uri, body.clone()).await;
        assert_eq!(s, 403, "{action}: {v}");
        let uri = format!("/accounting/fiscal-years/{}/{action}", uuid::Uuid::nil());
        let (s, v) = b.send(ADMIN, m, &uri, body).await;
        assert_eq!(StatusCode::from_u16(s).unwrap(), 404, "{action}: {v}");
    }
}
