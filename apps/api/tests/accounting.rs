//! General ledger (ADR 0123, phase L1): setup, drafts and posting, numbering, periods and the
//! lock date, reversals, analytic dimensions, foreign currency, the projections, permissions,
//! the idempotent posting API and, as a property test, random entries that must always balance.

mod common;

use std::collections::HashMap;

use axum::http::{Method, StatusCode};
use chrono::Datelike;
use common::{call, dec, setup};
use rust_decimal::Decimal;
use serde_json::{json, Value};
use sqlx::PgPool;
use uuid::Uuid;

const ADMIN: &str = "admin@example.com";
const COMPANY: &str = "00000000-0000-7000-8000-000000000001";

async fn add_user(db: &PgPool, email: &str, role: &str, company: &str) -> Uuid {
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
    id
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

fn q(s: &str) -> Decimal {
    s.parse().unwrap()
}

/// The company after `POST /accounting/setup`: accounts and journals by code.
struct Ledger {
    app: axum::Router,
    db: PgPool,
    accounts: HashMap<String, String>,
    journals: HashMap<String, String>,
    year: i32,
}

impl Ledger {
    async fn new(db: PgPool) -> Self {
        let app = setup(db.clone()).await;
        let (s, body) = post(&app, ADMIN, "/accounting/setup", json!({})).await;
        assert_eq!(s, StatusCode::OK, "{body}");
        let (_, accounts) = get(&app, ADMIN, "/accounting/accounts").await;
        let (_, journals) = get(&app, ADMIN, "/accounting/journals").await;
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
            year: tradocraft_core::today().year(),
        }
    }

    fn a(&self, code: &str) -> &str {
        &self.accounts[code]
    }

    fn date(&self, month: u32, day: u32) -> String {
        format!("{}-{month:02}-{day:02}", self.year)
    }

    fn entry(&self, journal: &str, date: &str, lines: Value) -> Value {
        json!({ "journal_id": self.journals[journal], "entry_date": date, "lines": lines })
    }

    /// Writes and posts an entry; returns it.
    async fn book(&self, journal: &str, date: &str, lines: Value) -> Value {
        let (s, draft) = post(
            &self.app,
            ADMIN,
            "/accounting/entries",
            self.entry(journal, date, lines),
        )
        .await;
        assert_eq!(s, StatusCode::CREATED, "{draft}");
        let id = draft["id"].as_str().unwrap();
        let (s, posted) = post(
            &self.app,
            ADMIN,
            &format!("/accounting/entries/{id}/post"),
            json!({}),
        )
        .await;
        assert_eq!(s, StatusCode::OK, "{posted}");
        posted
    }

    async fn integrity_ok(&self) {
        let (s, body) = get(&self.app, ADMIN, "/accounting/integrity").await;
        assert_eq!(s, StatusCode::OK);
        assert_eq!(body["ok"], true, "{body}");
    }
}

fn dr(account: &str, amount: &str) -> Value {
    json!({ "account_id": account, "debit": amount })
}

fn cr(account: &str, amount: &str) -> Value {
    json!({ "account_id": account, "credit": amount })
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn setup_gives_a_chart_journals_dimensions_and_a_year_and_can_run_again(db: PgPool) {
    let l = Ledger::new(db).await;
    assert_eq!(l.accounts.len(), 34);
    assert_eq!(l.journals.len(), 8);
    let (_, again) = post(&l.app, ADMIN, "/accounting/setup", json!({})).await;
    assert_eq!(again["accounts_created"], 0);
    assert_eq!(again["journals_created"], 0);
    assert_eq!(again["dimensions_created"], 0);
    assert!(again["fiscal_year_id"].is_null());
    let (_, years) = get(&l.app, ADMIN, "/accounting/fiscal-years").await;
    assert_eq!(years[0]["name"], l.year.to_string());
    assert_eq!(years[0]["periods"].as_array().unwrap().len(), 12);
    let (_, dims) = get(&l.app, ADMIN, "/accounting/analytic-dimensions").await;
    let codes: Vec<&str> = dims
        .as_array()
        .unwrap()
        .iter()
        .map(|d| d["code"].as_str().unwrap())
        .collect();
    assert_eq!(codes, ["cost_centre", "division", "project"]);
    let (_, journals) = get(&l.app, ADMIN, "/accounting/journals").await;
    let bank = journals
        .as_array()
        .unwrap()
        .iter()
        .find(|j| j["code"] == "BNK")
        .unwrap();
    assert_eq!(bank["default_account_id"], l.a("1000"));
    let (_, settings) = get(&l.app, ADMIN, "/accounting/settings").await;
    assert_eq!(settings["mode"], "export");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_draft_balances_before_it_is_posted_and_is_numbered_per_journal_and_year(db: PgPool) {
    let l = Ledger::new(db).await;
    let date = l.date(3, 15);
    // A draft may be out of balance. The date may come as a datetime at midnight, as the app
    // sends it.
    let (s, draft) = post(
        &l.app,
        ADMIN,
        "/accounting/entries",
        l.entry(
            "GEN",
            &format!("{date}T00:00:00.000Z"),
            json!([dr(l.a("6000"), "100.00"), cr(l.a("1000"), "90")]),
        ),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{draft}");
    assert_eq!(draft["status"], "draft");
    assert_eq!(draft["entry_date"], date);
    assert!(draft["number"].is_null());
    let id = draft["id"].as_str().unwrap().to_string();
    let (s, body) = post(
        &l.app,
        ADMIN,
        &format!("/accounting/entries/{id}/post"),
        json!({}),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    assert!(
        body["message"]
            .as_str()
            .unwrap()
            .contains("does not balance"),
        "{body}"
    );

    // Fix it, with the version read; a stale version is refused.
    let mut fixed = l.entry(
        "GEN",
        &date,
        json!([dr(l.a("6000"), "100.00"), cr(l.a("1000"), "100")]),
    );
    fixed["version"] = json!(draft["version"].as_i64().unwrap() + 5);
    let (s, _) = put(
        &l.app,
        ADMIN,
        &format!("/accounting/entries/{id}"),
        fixed.clone(),
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT);
    fixed["version"] = draft["version"].clone();
    let (s, draft) = put(&l.app, ADMIN, &format!("/accounting/entries/{id}"), fixed).await;
    assert_eq!(s, StatusCode::OK, "{draft}");
    let (s, posted) = post(
        &l.app,
        ADMIN,
        &format!("/accounting/entries/{id}/post"),
        json!({ "version": draft["version"] }),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{posted}");
    assert_eq!(posted["status"], "posted");
    assert_eq!(posted["number"], format!("GEN/{}/00001", l.year));
    assert_eq!(dec(&posted["total_debit"]), q("100"));
    assert!(!posted["period_id"].is_null());

    // A posted entry cannot change, be deleted or be posted again.
    let (s, _) = put(
        &l.app,
        ADMIN,
        &format!("/accounting/entries/{id}"),
        l.entry(
            "GEN",
            &date,
            json!([dr(l.a("6000"), "1"), cr(l.a("1000"), "1")]),
        ),
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT);
    let (s, _) = req(
        &l.app,
        ADMIN,
        Method::DELETE,
        &format!("/accounting/entries/{id}"),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT);
    let (s, _) = post(
        &l.app,
        ADMIN,
        &format!("/accounting/entries/{id}/post"),
        json!({}),
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT);
    // Not even in the database.
    let refused =
        sqlx::query("UPDATE accounting.journal_lines SET label = 'x' WHERE entry_id = $1::uuid")
            .bind(&id)
            .execute(&l.db)
            .await;
    assert!(refused.is_err());
    let refused = sqlx::query("DELETE FROM accounting.journal_entries WHERE id = $1::uuid")
        .bind(&id)
        .execute(&l.db)
        .await;
    assert!(refused.is_err());

    // Numbers follow per journal; another journal starts at 1.
    let second = l
        .book(
            "GEN",
            &date,
            json!([dr(l.a("6000"), "5"), cr(l.a("1010"), "5")]),
        )
        .await;
    assert_eq!(second["number"], format!("GEN/{}/00002", l.year));
    let bank = l
        .book(
            "BNK",
            &date,
            json!([dr(l.a("1000"), "5"), cr(l.a("1100"), "5")]),
        )
        .await;
    assert_eq!(bank["number"], format!("BNK/{}/00001", l.year));

    // A draft is deleted; a line with both sides, none, or an unknown account is refused.
    let (_, d) = post(
        &l.app,
        ADMIN,
        "/accounting/entries",
        l.entry("GEN", &date, json!([dr(l.a("6000"), "1")])),
    )
    .await;
    let (s, _) = req(
        &l.app,
        ADMIN,
        Method::DELETE,
        &format!("/accounting/entries/{}", d["id"].as_str().unwrap()),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    for line in [
        json!({ "account_id": l.a("6000"), "debit": "1", "credit": "1" }),
        json!({ "account_id": l.a("6000") }),
        json!({ "account_id": l.a("6000"), "debit": "1.001" }),
        json!({ "account_id": Uuid::now_v7(), "debit": "1" }),
    ] {
        let (s, body) = post(
            &l.app,
            ADMIN,
            "/accounting/entries",
            l.entry("GEN", &date, json!([line])),
        )
        .await;
        assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    }

    // The list and the trial balance.
    let (_, list) = get(
        &l.app,
        ADMIN,
        &format!(
            "/accounting/entries?status=posted&account_id={}",
            l.a("6000")
        ),
    )
    .await;
    assert_eq!(list["total"], 2);
    // Filters take several values, comma separated.
    let (s, all) = get(
        &l.app,
        ADMIN,
        &format!(
            "/accounting/entries?status=draft,posted&journal_id={},{}&account_id={}",
            l.journals["GEN"],
            l.journals["SAL"],
            l.a("6000")
        ),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{all}");
    assert_eq!(all["total"], 2);
    let (s, _) = get(&l.app, ADMIN, "/accounting/entries?journal_id=nope").await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    let (s, tb) = get(&l.app, ADMIN, "/accounting/trial-balance").await;
    assert_eq!(s, StatusCode::OK, "{tb}");
    assert_eq!(dec(&tb["total_debit"]), q("110"));
    assert_eq!(dec(&tb["total_debit"]), dec(&tb["total_credit"]));
    let expenses = tb["lines"]
        .as_array()
        .unwrap()
        .iter()
        .find(|x| x["code"] == "6000")
        .unwrap();
    assert_eq!(dec(&expenses["closing"]), q("105"));
    l.integrity_ok().await;
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn nothing_is_posted_into_a_closed_period_before_the_lock_date_or_outside_a_year(db: PgPool) {
    let l = Ledger::new(db).await;
    let (_, years) = get(&l.app, ADMIN, "/accounting/fiscal-years").await;
    let march = years[0]["periods"][2]["id"].as_str().unwrap().to_string();
    let date = l.date(3, 10);
    let lines = json!([dr(l.a("6000"), "10"), cr(l.a("1000"), "10")]);
    let (_, draft) = post(
        &l.app,
        ADMIN,
        "/accounting/entries",
        l.entry("GEN", &date, lines.clone()),
    )
    .await;
    let id = draft["id"].as_str().unwrap().to_string();

    // Locking needs a closed period.
    let (s, _) = post(
        &l.app,
        ADMIN,
        &format!("/accounting/periods/{march}/lock"),
        json!({}),
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT);
    let (s, p) = post(
        &l.app,
        ADMIN,
        &format!("/accounting/periods/{march}/close"),
        json!({}),
    )
    .await;
    assert_eq!((s, p["status"].as_str()), (StatusCode::OK, Some("closed")));
    let (s, body) = post(
        &l.app,
        ADMIN,
        &format!("/accounting/entries/{id}/post"),
        json!({}),
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT);
    assert_eq!(body["code"], "period_closed", "{body}");
    let (s, _) = post(
        &l.app,
        ADMIN,
        &format!("/accounting/periods/{march}/reopen"),
        json!({}),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let audited: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM audit.events WHERE entity = 'fiscal_period' AND action = 'reopened'",
    )
    .fetch_one(&l.db)
    .await
    .unwrap();
    assert_eq!(audited, 1);

    // The lock date.
    let (s, _) = put(
        &l.app,
        ADMIN,
        "/accounting/settings",
        json!({ "mode": "export", "lock_date": l.date(3, 10) }),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let (s, body) = post(
        &l.app,
        ADMIN,
        &format!("/accounting/entries/{id}/post"),
        json!({}),
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT);
    assert_eq!(body["code"], "before_lock_date", "{body}");
    put(
        &l.app,
        ADMIN,
        "/accounting/settings",
        json!({ "mode": "export", "lock_date": l.date(3, 9) }),
    )
    .await;
    let (s, _) = post(
        &l.app,
        ADMIN,
        &format!("/accounting/entries/{id}/post"),
        json!({}),
    )
    .await;
    assert_eq!(s, StatusCode::OK);

    // No year holds the date: 422 until the year exists. Years cannot overlap.
    let next = format!("{}-02-01", l.year + 1);
    let (_, d) = post(
        &l.app,
        ADMIN,
        "/accounting/entries",
        l.entry("GEN", &next, lines.clone()),
    )
    .await;
    let next_id = d["id"].as_str().unwrap().to_string();
    let (s, body) = post(
        &l.app,
        ADMIN,
        &format!("/accounting/entries/{next_id}/post"),
        json!({}),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    let (s, _) = post(
        &l.app,
        ADMIN,
        "/accounting/fiscal-years",
        json!({ "start_date": format!("{}-06-01", l.year) }),
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT);
    let (s, y) = post(
        &l.app,
        ADMIN,
        "/accounting/fiscal-years",
        // As the app sends a date: with a time.
        json!({ "start_date": format!("{}-01-01T00:00:00.000", l.year + 1) }),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{y}");
    assert_eq!(y["start_date"], format!("{}-01-01", l.year + 1));
    assert_eq!(y["periods"].as_array().unwrap().len(), 12);
    let (s, posted) = post(
        &l.app,
        ADMIN,
        &format!("/accounting/entries/{next_id}/post"),
        json!({}),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(posted["number"], format!("GEN/{}/00001", l.year + 1));

    // A locked period stays locked.
    post(
        &l.app,
        ADMIN,
        &format!("/accounting/periods/{march}/close"),
        json!({}),
    )
    .await;
    let (s, _) = post(
        &l.app,
        ADMIN,
        &format!("/accounting/periods/{march}/lock"),
        json!({}),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let (s, _) = post(
        &l.app,
        ADMIN,
        &format!("/accounting/periods/{march}/reopen"),
        json!({}),
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_reversal_swaps_every_line_once(db: PgPool) {
    let l = Ledger::new(db).await;
    let (_, dims) = get(&l.app, ADMIN, "/accounting/analytic-dimensions").await;
    let cc = dims[0]["id"].as_str().unwrap();
    let (_, sales_dept) = post(
        &l.app,
        ADMIN,
        "/accounting/analytic-accounts",
        json!({ "dimension_id": cc, "code": "SALES", "name": "Sales" }),
    )
    .await;
    let customer = Uuid::now_v7();
    let original = l
        .book(
            "SAL",
            &l.date(4, 2),
            json!([
                { "account_id": l.a("1100"), "debit": "121", "partner_type": "customer", "partner_id": customer },
                { "account_id": l.a("4000"), "credit": "100", "analytics": [sales_dept["id"]] },
                { "account_id": l.a("2100"), "credit": "21", "tax_tags": ["vat_21"] }
            ]),
        )
        .await;
    let id = original["id"].as_str().unwrap();
    // The account is deactivated since: the reversal still goes through.
    let (_, income) = get(
        &l.app,
        ADMIN,
        &format!("/accounting/accounts/{}", l.a("4000")),
    )
    .await;
    let mut deactivated = income.clone();
    deactivated["active"] = json!(false);
    let (s, body) = put(
        &l.app,
        ADMIN,
        &format!("/accounting/accounts/{}", l.a("4000")),
        deactivated,
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{body}");
    // So is its journal.
    let (_, journals) = get(&l.app, ADMIN, "/accounting/journals").await;
    let mut sal = journals
        .as_array()
        .unwrap()
        .iter()
        .find(|j| j["code"] == "SAL")
        .unwrap()
        .clone();
    sal["active"] = json!(false);
    let (s, body) = put(
        &l.app,
        ADMIN,
        &format!("/accounting/journals/{}", sal["id"].as_str().unwrap()),
        sal,
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{body}");

    let (s, reversal) = post(
        &l.app,
        ADMIN,
        &format!("/accounting/entries/{id}/reverse"),
        json!({ "date": l.date(4, 30) }),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{reversal}");
    assert_eq!(reversal["reversed_of"], id);
    assert_eq!(reversal["entry_date"], l.date(4, 30));
    assert_eq!(reversal["reference"], original["number"]);
    assert_eq!(reversal["source_type"], "journal_entry");
    let lines = reversal["lines"].as_array().unwrap();
    assert_eq!(dec(&lines[0]["credit"]), q("121"));
    assert_eq!(lines[0]["partner_id"], customer.to_string());
    assert_eq!(dec(&lines[1]["debit"]), q("100"));
    assert_eq!(lines[1]["analytics"][0]["analytic_code"], "SALES");
    assert_eq!(lines[2]["tax_tags"], json!(["vat_21"]));
    let (_, original) = get(&l.app, ADMIN, &format!("/accounting/entries/{id}")).await;
    assert_eq!(original["reversed_by"], reversal["id"]);

    let (s, body) = post(
        &l.app,
        ADMIN,
        &format!("/accounting/entries/{id}/reverse"),
        json!({}),
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT);
    assert_eq!(body["code"], "already_reversed");

    // Everything nets to zero, per partner too.
    let (_, ledger) = get(
        &l.app,
        ADMIN,
        &format!(
            "/accounting/accounts/{}/ledger?partner_id={customer}",
            l.a("1100")
        ),
    )
    .await;
    assert_eq!(ledger["lines"].as_array().unwrap().len(), 2);
    assert_eq!(dec(&ledger["lines"][0]["balance"]), q("121"));
    assert_eq!(dec(&ledger["closing"]), Decimal::ZERO);
    let (_, tb) = get(&l.app, ADMIN, "/accounting/trial-balance").await;
    for line in tb["lines"].as_array().unwrap() {
        assert_eq!(dec(&line["closing"]), Decimal::ZERO, "{line}");
    }
    // A new posting to the inactive account is refused.
    let (_, d) = post(
        &l.app,
        ADMIN,
        "/accounting/entries",
        l.entry(
            "GEN",
            &l.date(5, 1),
            json!([dr(l.a("1100"), "1"), cr(l.a("4000"), "1")]),
        ),
    )
    .await;
    let (s, body) = post(
        &l.app,
        ADMIN,
        &format!("/accounting/entries/{}/post", d["id"].as_str().unwrap()),
        json!({}),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(body["message"].as_str().unwrap().contains("4000"), "{body}");
    // A draft cannot be reversed.
    let (s, _) = post(
        &l.app,
        ADMIN,
        &format!("/accounting/entries/{}/reverse", d["id"].as_str().unwrap()),
        json!({}),
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT);
    l.integrity_ok().await;
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_required_dimension_needs_one_value_per_line(db: PgPool) {
    let l = Ledger::new(db).await;
    let (_, dims) = get(&l.app, ADMIN, "/accounting/analytic-dimensions").await;
    let dim = |code: &str| {
        dims.as_array()
            .unwrap()
            .iter()
            .find(|d| d["code"] == code)
            .unwrap()["id"]
            .as_str()
            .unwrap()
            .to_string()
    };
    let cc = dim("cost_centre");
    let (_, ops) = post(
        &l.app,
        ADMIN,
        "/accounting/analytic-accounts",
        json!({ "dimension_id": cc, "code": "OPS", "name": "Operations" }),
    )
    .await;
    let (_, adm) = post(
        &l.app,
        ADMIN,
        "/accounting/analytic-accounts",
        json!({ "dimension_id": cc, "code": "ADM", "name": "Administration" }),
    )
    .await;
    let (_, proj) = post(
        &l.app,
        ADMIN,
        "/accounting/analytic-accounts",
        json!({ "dimension_id": dim("project"), "code": "P1", "name": "Project one" }),
    )
    .await;
    let (s, dup) = post(
        &l.app,
        ADMIN,
        "/accounting/analytic-accounts",
        json!({ "dimension_id": cc, "code": "OPS", "name": "Again" }),
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT, "{dup}");
    let (s, r) = post(
        &l.app,
        ADMIN,
        "/accounting/analytic-requirements",
        json!({ "dimension_id": cc, "account_kind": "expense" }),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{r}");
    let (s, _) = post(
        &l.app,
        ADMIN,
        "/accounting/analytic-requirements",
        json!({ "dimension_id": cc, "account_kind": "expense" }),
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT);

    let date = l.date(6, 1);
    let (_, d) = post(
        &l.app,
        ADMIN,
        "/accounting/entries",
        l.entry(
            "GEN",
            &date,
            json!([dr(l.a("6000"), "50"), cr(l.a("1000"), "50")]),
        ),
    )
    .await;
    let (s, body) = post(
        &l.app,
        ADMIN,
        &format!("/accounting/entries/{}/post", d["id"].as_str().unwrap()),
        json!({}),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(
        body["message"].as_str().unwrap().contains("cost_centre"),
        "{body}"
    );

    // Two values of one dimension on a line are refused.
    let (s, _) = post(
        &l.app,
        ADMIN,
        "/accounting/entries",
        l.entry("GEN", &date, json!([{ "account_id": l.a("6000"), "debit": "50", "analytics": [ops["id"], adm["id"]] }, cr(l.a("1000"), "50")])),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);

    l.book("GEN", &date, json!([{ "account_id": l.a("6000"), "debit": "50", "analytics": [ops["id"], proj["id"]] }, cr(l.a("1000"), "50")])).await;
    l.book("GEN", &date, json!([{ "account_id": l.a("6000"), "debit": "20", "analytics": [adm["id"]] }, cr(l.a("1000"), "20")])).await;
    let (s, report) = get(
        &l.app,
        ADMIN,
        &format!("/accounting/analytic-balances?dimension_id={cc}"),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{report}");
    let lines = report["lines"].as_array().unwrap();
    assert_eq!(lines.len(), 2);
    assert_eq!(
        (
            lines[0]["analytic_code"].as_str(),
            dec(&lines[0]["balance"])
        ),
        (Some("ADM"), q("20"))
    );
    assert_eq!(
        (
            lines[1]["analytic_code"].as_str(),
            dec(&lines[1]["balance"])
        ),
        (Some("OPS"), q("50"))
    );

    // An inactive dimension is no longer required.
    let (s, _) = put(
        &l.app,
        ADMIN,
        &format!("/accounting/analytic-dimensions/{cc}"),
        json!({ "code": "x", "name": "Cost centre", "active": false }),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    l.book(
        "GEN",
        &date,
        json!([dr(l.a("6000"), "1"), cr(l.a("1000"), "1")]),
    )
    .await;
    l.integrity_ok().await;
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_foreign_currency_line_is_converted_at_the_rate_of_the_entry_date(db: PgPool) {
    let l = Ledger::new(db).await;
    let date = l.date(2, 10);
    let lines = json!([
        { "account_id": l.a("6000"), "currency": "USD", "amount_currency": "100" },
        { "account_id": l.a("2000"), "currency": "USD", "amount_currency": "-100" }
    ]);
    let (s, body) = post(
        &l.app,
        ADMIN,
        "/accounting/entries",
        l.entry("PUR", &date, lines.clone()),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    assert!(body["message"].as_str().unwrap().contains("USD"), "{body}");
    let (s, _) = post(
        &l.app,
        ADMIN,
        "/exchange-rates",
        json!({ "currency": "USD", "rate_date": l.date(1, 1), "rate": "0.91234" }),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED);
    let entry = l.book("PUR", &date, lines).await;
    let l0 = &entry["lines"][0];
    assert_eq!(
        (dec(&l0["debit"]), l0["currency"].as_str(), dec(&l0["rate"])),
        (q("91.23"), Some("USD"), q("0.91234"))
    );
    assert_eq!(dec(&entry["lines"][1]["credit"]), q("91.23"));
    assert_eq!(dec(&entry["lines"][1]["amount_currency"]), q("-100"));
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn accounts_keep_their_code_and_kind_once_used(db: PgPool) {
    let l = Ledger::new(db).await;
    let (s, _) = post(
        &l.app,
        ADMIN,
        "/accounting/accounts",
        json!({ "code": "6000", "name": "Again", "kind": "expense" }),
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT);
    let (s, group) = post(
        &l.app,
        ADMIN,
        "/accounting/accounts",
        json!({ "code": "60", "name": "Expenses", "kind": "expense" }),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{group}");
    let (s, rent) = post(
        &l.app,
        ADMIN,
        "/accounting/accounts",
        json!({ "code": "6010", "name": "Rent", "kind": "expense", "parent_id": group["id"], "name_translations": { "nl": "Huur" } }),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{rent}");
    assert_eq!(rent["name_translations"]["nl"], "Huur");
    // No loops.
    let mut looped = group.clone();
    looped["parent_id"] = rent["id"].clone();
    let (s, _) = put(
        &l.app,
        ADMIN,
        &format!("/accounting/accounts/{}", group["id"].as_str().unwrap()),
        looped,
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    let (s, _) = post(
        &l.app,
        ADMIN,
        "/accounting/accounts",
        json!({ "code": "X", "name": "Bad", "kind": "cost" }),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);

    let rent_id = rent["id"].as_str().unwrap();
    let mut renamed = rent.clone();
    renamed["code"] = json!("6011");
    let (s, renamed) = put(
        &l.app,
        ADMIN,
        &format!("/accounting/accounts/{rent_id}"),
        renamed,
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{renamed}");
    l.book(
        "GEN",
        &l.date(1, 5),
        json!([dr(rent_id, "800"), cr(l.a("1000"), "800")]),
    )
    .await;
    let (_, used) = get(&l.app, ADMIN, &format!("/accounting/accounts/{rent_id}")).await;
    assert_eq!(used["used"], true);
    let mut changed = used.clone();
    changed["kind"] = json!("asset");
    let (s, _) = put(
        &l.app,
        ADMIN,
        &format!("/accounting/accounts/{rent_id}"),
        changed,
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT);
    let mut changed = used.clone();
    changed["name"] = json!("Office rent");
    let (s, saved) = put(
        &l.app,
        ADMIN,
        &format!("/accounting/accounts/{rent_id}"),
        changed,
    )
    .await;
    assert_eq!(
        (s, saved["name"].as_str()),
        (StatusCode::OK, Some("Office rent"))
    );
    // A stale version is refused.
    let (s, _) = put(
        &l.app,
        ADMIN,
        &format!("/accounting/accounts/{rent_id}"),
        used,
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT);
    let (_, found) = get(&l.app, ADMIN, "/accounting/accounts?q=rent").await;
    assert_eq!(found.as_array().unwrap().len(), 1);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_roles_read_write_post_and_administer_as_granted(db: PgPool) {
    let l = Ledger::new(db.clone()).await;
    add_user(&db, "acc@example.com", "accountant", COMPANY).await;
    add_user(&db, "ap@example.com", "finance", COMPANY).await;
    add_user(&db, "view@example.com", "viewer", COMPANY).await;
    add_user(&db, "store@example.com", "warehouse", COMPANY).await;
    let date = l.date(7, 1);
    let body = l.entry(
        "GEN",
        &date,
        json!([dr(l.a("6000"), "3"), cr(l.a("1000"), "3")]),
    );

    for reader in ["acc@example.com", "ap@example.com", "view@example.com"] {
        let (s, _) = get(&l.app, reader, "/accounting/entries").await;
        assert_eq!(s, StatusCode::OK, "{reader}");
    }
    let (s, _) = get(&l.app, "store@example.com", "/accounting/accounts").await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    for writer in ["ap@example.com", "view@example.com"] {
        let (s, _) = post(&l.app, writer, "/accounting/entries", body.clone()).await;
        assert_eq!(s, StatusCode::FORBIDDEN, "{writer}");
    }
    let (s, d) = post(&l.app, "acc@example.com", "/accounting/entries", body).await;
    assert_eq!(s, StatusCode::CREATED);
    let (s, posted) = post(
        &l.app,
        "acc@example.com",
        &format!("/accounting/entries/{}/post", d["id"].as_str().unwrap()),
        json!({}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{posted}");
    let (s, _) = post(&l.app, "acc@example.com", "/accounting/rebuild", json!({})).await;
    assert_eq!(s, StatusCode::OK);
    let (s, _) = post(&l.app, "ap@example.com", "/accounting/setup", json!({})).await;
    assert_eq!(s, StatusCode::FORBIDDEN);

    // Another company sees none of it.
    let other = Uuid::now_v7().to_string();
    sqlx::query("INSERT INTO core.companies (id, name, country_code, currency) VALUES ($1::uuid, 'Other BV', 'BE', 'EUR')")
        .bind(&other)
        .execute(&db)
        .await
        .unwrap();
    add_user(&db, "other@example.com", "accountant", &other).await;
    let (s, _) = get(
        &l.app,
        "other@example.com",
        &format!("/accounting/entries/{}", posted["id"].as_str().unwrap()),
    )
    .await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    let (_, accounts) = get(&l.app, "other@example.com", "/accounting/accounts").await;
    assert_eq!(accounts.as_array().unwrap().len(), 0);
    let (s, _) = post(
        &l.app,
        "other@example.com",
        "/accounting/entries",
        l.entry(
            "GEN",
            &date,
            json!([dr(l.a("6000"), "1"), cr(l.a("1000"), "1")]),
        ),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn posting_the_same_source_twice_returns_the_first_entry(db: PgPool) {
    let l = Ledger::new(db.clone()).await;
    let user_id: Uuid = sqlx::query_scalar("SELECT id FROM core.users WHERE email = $1")
        .bind(ADMIN)
        .fetch_one(&db)
        .await
        .unwrap();
    let user = tradocraft_core::CurrentUser {
        user_id,
        email: ADMIN.into(),
        display_name: "Admin".into(),
        company_id: COMPANY.parse().unwrap(),
        roles: vec!["admin".into()],
        disabled_modules: vec![],
        machine: false,
    };
    let invoice = Uuid::now_v7();
    let mut conn = db.acquire().await.unwrap();
    let journal = tradocraft_accounting::journal_of_kind(&mut conn, user.company_id, "sales")
        .await
        .unwrap();
    let entry = |amount: &str| tradocraft_accounting::NewEntry {
        journal_id: journal,
        entry_date: l.date(8, 1).parse().unwrap(),
        reference: "INV-1".into(),
        memo: String::new(),
        source: Some(tradocraft_accounting::Source {
            kind: "customer_invoice".into(),
            id: invoice,
            purpose: String::new(),
        }),
        lines: vec![
            tradocraft_accounting::LineInput {
                account_id: l.a("1100").parse().unwrap(),
                debit: q(amount),
                ..Default::default()
            },
            tradocraft_accounting::LineInput {
                account_id: l.a("4000").parse().unwrap(),
                credit: q(amount),
                ..Default::default()
            },
        ],
    };
    let first = tradocraft_accounting::post_entry(&mut conn, &user, entry("10"))
        .await
        .unwrap();
    let again = tradocraft_accounting::post_entry(&mut conn, &user, entry("10"))
        .await
        .unwrap();
    assert_eq!(first.id, again.id);
    assert_eq!(first.status, "posted");
    let count: i64 =
        sqlx::query_scalar("SELECT count(*) FROM accounting.journal_entries WHERE source_id = $1")
            .bind(invoice)
            .fetch_one(&db)
            .await
            .unwrap();
    assert_eq!(count, 1);
    // A failing posting leaves nothing behind in the caller's transaction.
    let mut tx = db.begin().await.unwrap();
    let mut bad = entry("10");
    bad.source = None;
    bad.lines[1].credit = q("9");
    assert!(tradocraft_accounting::post_entry(&mut tx, &user, bad)
        .await
        .is_err());
    drop(tx);
    let (_, list) = get(&l.app, ADMIN, "/accounting/entries").await;
    assert_eq!(list["total"], 1);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_database_refuses_an_unbalanced_posted_entry(db: PgPool) {
    let l = Ledger::new(db.clone()).await;
    let (_, d) = post(
        &l.app,
        ADMIN,
        "/accounting/entries",
        l.entry(
            "GEN",
            &l.date(1, 2),
            json!([dr(l.a("6000"), "10"), cr(l.a("1000"), "9")]),
        ),
    )
    .await;
    let period: Uuid = sqlx::query_scalar(
        "SELECT id FROM accounting.fiscal_periods WHERE $1::date BETWEEN start_date AND end_date",
    )
    .bind(l.date(1, 2))
    .fetch_one(&db)
    .await
    .unwrap();
    let mut tx = db.begin().await.unwrap();
    sqlx::query("UPDATE accounting.journal_entries SET status = 'posted', number = 'X', period_id = $2, posted_at = now() WHERE id = $1::uuid")
        .bind(d["id"].as_str().unwrap())
        .bind(period)
        .execute(&mut *tx)
        .await
        .unwrap();
    // The check runs when the transaction commits.
    let err = tx.commit().await.unwrap_err();
    assert!(err.to_string().contains("does not balance"), "{err}");
}

/// A small deterministic generator, so a failure can be replayed.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn random_entries_always_balance_and_the_projections_follow_the_lines(db: PgPool) {
    let l = Ledger::new(db.clone()).await;
    let (_, dims) = get(&l.app, ADMIN, "/accounting/analytic-dimensions").await;
    let mut analytic = Vec::new();
    for (i, d) in dims.as_array().unwrap().iter().enumerate() {
        let (_, a) = post(
            &l.app,
            ADMIN,
            "/accounting/analytic-accounts",
            json!({ "dimension_id": d["id"], "code": format!("V{i}"), "name": "Value" }),
        )
        .await;
        analytic.push(a["id"].as_str().unwrap().to_string());
    }
    let codes: Vec<String> = {
        let mut c: Vec<String> = l.accounts.keys().cloned().collect();
        c.sort();
        c
    };
    let partners = [Uuid::now_v7(), Uuid::now_v7()];
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    let mut expected_total = Decimal::ZERO;
    let mut posted = Vec::new();
    for _ in 0..40 {
        // Random debits; the credits split the same total over other random lines.
        let n_debit = 1 + rng.below(3);
        let n_credit = 1 + rng.below(3);
        let mut lines = Vec::new();
        let mut total_cents = 0u64;
        for _ in 0..n_debit {
            let cents = 1 + rng.below(1_000_000);
            total_cents += cents;
            let amount = Decimal::new(cents as i64, 2);
            let mut line = json!({ "account_id": l.a(&codes[rng.below(codes.len() as u64) as usize]), "debit": amount.to_string() });
            if rng.below(2) == 0 {
                line["analytics"] = json!([analytic[rng.below(analytic.len() as u64) as usize]]);
            }
            if rng.below(3) == 0 {
                line["partner_type"] = json!("customer");
                line["partner_id"] = json!(partners[rng.below(2) as usize]);
            }
            lines.push(line);
        }
        let total = Decimal::new(total_cents as i64, 2);
        let mut left = total_cents;
        for i in 0..n_credit {
            let cents = if i + 1 == n_credit {
                left
            } else {
                rng.below(left)
            };
            left -= cents;
            let amount = Decimal::new(cents as i64, 2);
            if amount.is_zero() {
                continue;
            }
            lines.push(json!({ "account_id": l.a(&codes[rng.below(codes.len() as u64) as usize]), "credit": amount.to_string() }));
        }
        let month = 1 + rng.below(12) as u32;
        let e = l
            .book(
                "GEN",
                &l.date(month, 1 + rng.below(28) as u32),
                Value::Array(lines),
            )
            .await;
        assert_eq!(dec(&e["total_debit"]), dec(&e["total_credit"]));
        expected_total += total;
        posted.push(e["id"].as_str().unwrap().to_string());
    }
    // Reverse a few.
    for id in posted.iter().take(5) {
        let (s, r) = post(
            &l.app,
            ADMIN,
            &format!("/accounting/entries/{id}/reverse"),
            json!({}),
        )
        .await;
        assert_eq!(s, StatusCode::CREATED, "{r}");
        expected_total += dec(&r["total_debit"]);
    }
    l.integrity_ok().await;
    let (_, tb) = get(&l.app, ADMIN, "/accounting/trial-balance").await;
    assert_eq!(dec(&tb["total_debit"]), expected_total);
    assert_eq!(dec(&tb["total_debit"]), dec(&tb["total_credit"]));
    let closing: Decimal = tb["lines"]
        .as_array()
        .unwrap()
        .iter()
        .map(|x| dec(&x["closing"]))
        .sum();
    assert_eq!(closing, Decimal::ZERO);
    // Every account ledger ends on its trial balance line.
    for line in tb["lines"].as_array().unwrap() {
        let (_, ledger) = get(
            &l.app,
            ADMIN,
            &format!(
                "/accounting/accounts/{}/ledger",
                line["account_id"].as_str().unwrap()
            ),
        )
        .await;
        assert_eq!(
            dec(&ledger["closing"]),
            dec(&line["closing"]),
            "{}",
            line["code"]
        );
    }

    // A damaged projection is found and rebuilt.
    sqlx::query("UPDATE accounting.account_balances SET debit = debit + 1 WHERE ctid = (SELECT ctid FROM accounting.account_balances LIMIT 1)")
        .execute(&db)
        .await
        .unwrap();
    sqlx::query("DELETE FROM accounting.analytic_balances WHERE ctid = (SELECT ctid FROM accounting.analytic_balances LIMIT 1)")
        .execute(&db)
        .await
        .unwrap();
    let (_, broken) = get(&l.app, ADMIN, "/accounting/integrity").await;
    assert_eq!(broken["ok"], false);
    assert_eq!(broken["account_differences"].as_array().unwrap().len(), 1);
    assert_eq!(broken["analytic_differences"].as_array().unwrap().len(), 1);
    let (s, rebuilt) = post(&l.app, ADMIN, "/accounting/rebuild", json!({})).await;
    assert_eq!(s, StatusCode::OK, "{rebuilt}");
    l.integrity_ok().await;
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_loop_through_a_long_chain_of_groups_is_refused(db: PgPool) {
    let l = Ledger::new(db).await;
    let mut parent: Option<Value> = None;
    let mut chain = Vec::new();
    for n in 0..60 {
        let (s, a) = post(
            &l.app,
            ADMIN,
            "/accounting/accounts",
            json!({ "code": format!("9{n:03}"), "name": format!("Group {n}"), "kind": "expense",
                    "parent_id": parent.as_ref().map(|p| p["id"].clone()) }),
        )
        .await;
        assert_eq!(s, StatusCode::CREATED, "{a}");
        parent = Some(a.clone());
        chain.push(a);
    }
    // The root under the deepest account: a loop of 60.
    let mut root = chain[0].clone();
    root["parent_id"] = chain[59]["id"].clone();
    let (s, body) = put(
        &l.app,
        ADMIN,
        &format!("/accounting/accounts/{}", root["id"].as_str().unwrap()),
        root,
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_database_keeps_posted_lines_and_analytics_in_place(db: PgPool) {
    let l = Ledger::new(db.clone()).await;
    let posted = l
        .book(
            "GEN",
            &l.date(1, 2),
            json!([dr(l.a("6000"), "10"), cr(l.a("1000"), "10")]),
        )
        .await;
    let (s, draft) = post(
        &l.app,
        ADMIN,
        "/accounting/entries",
        l.entry(
            "GEN",
            &l.date(1, 3),
            json!([dr(l.a("6000"), "5"), cr(l.a("1000"), "5")]),
        ),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{draft}");
    // A draft line cannot be moved into a posted entry.
    let err = sqlx::query(
        "UPDATE accounting.journal_lines SET entry_id = $1::uuid, line_no = 99
          WHERE entry_id = $2::uuid AND line_no = 1",
    )
    .bind(posted["id"].as_str().unwrap())
    .bind(draft["id"].as_str().unwrap())
    .execute(&db)
    .await
    .unwrap_err();
    assert!(err.to_string().contains("immutable"), "{err}");
    for table in ["journal_entries", "journal_lines", "journal_line_analytics"] {
        let err = sqlx::query(sqlx::AssertSqlSafe(format!(
            "TRUNCATE accounting.{table} CASCADE"
        )))
        .execute(&db)
        .await
        .unwrap_err();
        assert!(err.to_string().contains("append-only"), "{table}: {err}");
    }
}

/// While a writer changes a draft line's analytics, the line cannot move to another entry (which
/// could then be posted with the analytics the writer is about to remove): the move waits.
#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_line_cannot_move_while_its_analytics_change(db: PgPool) {
    let l = Ledger::new(db.clone()).await;
    let (_, dims) = get(&l.app, ADMIN, "/accounting/analytic-dimensions").await;
    let (s, ops) = post(
        &l.app,
        ADMIN,
        "/accounting/analytic-accounts",
        json!({ "dimension_id": dims[0]["id"], "code": "OPS", "name": "Operations" }),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{ops}");
    let mut drafts = Vec::new();
    for day in [2, 3] {
        let (s, d) = post(
            &l.app,
            ADMIN,
            "/accounting/entries",
            l.entry(
                "GEN",
                &l.date(1, day),
                json!([{ "account_id": l.a("6000"), "debit": "5", "analytics": [ops["id"]] }, cr(l.a("1000"), "5")]),
            ),
        )
        .await;
        assert_eq!(s, StatusCode::CREATED, "{d}");
        drafts.push(d);
    }
    let line = drafts[0]["lines"][0]["id"].as_str().unwrap();

    let mut writer = db.begin().await.unwrap();
    sqlx::query("DELETE FROM accounting.journal_line_analytics WHERE line_id = $1::uuid")
        .bind(line)
        .execute(&mut *writer)
        .await
        .unwrap();
    let mut mover = db.begin().await.unwrap();
    sqlx::query("SET LOCAL lock_timeout = '300ms'")
        .execute(&mut *mover)
        .await
        .unwrap();
    let err = sqlx::query(
        "UPDATE accounting.journal_lines SET entry_id = $1::uuid, line_no = 99 WHERE id = $2::uuid",
    )
    .bind(drafts[1]["id"].as_str().unwrap())
    .bind(line)
    .execute(&mut *mover)
    .await
    .unwrap_err();
    assert!(err.to_string().contains("lock timeout"), "{err}");
    mover.rollback().await.unwrap();
    writer.rollback().await.unwrap();
}
