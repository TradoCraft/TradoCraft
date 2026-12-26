//! Fixed assets and their depreciation (ADR 0143, phase L4).

mod common;

use std::collections::HashMap;

use axum::http::{Method, StatusCode};
use chrono::{Datelike, NaiveDate};
use common::{call, dec, setup_test_environment};
use rust_decimal::Decimal;
use serde_json::{json, Value};
use sqlx::PgPool;

const ADMIN: &str = "admin@example.com";
const SALES: &str = "sales@example.com";
const COMPANY: &str = "00000000-0000-7000-8000-000000000001";
const COMPANY_B: &str = "00000000-0000-7000-8000-0000000000b2";

fn q(s: &str) -> Decimal {
    s.parse().unwrap()
}

fn id(v: &Value) -> String {
    v["id"].as_str().unwrap().to_string()
}

/// The company after the accounting setup, with last year open as well: its months have all
/// ended, whatever today is.
struct Ledger {
    app: axum::Router,
    db: PgPool,
    accounts: HashMap<String, String>,
    year: i32,
    category: String,
}

impl Ledger {
    async fn new(db: PgPool) -> Self {
        let app = setup_test_environment(db.clone()).await;
        let year = tradocraft_core::today().year() - 1;
        let mut l = Ledger {
            app,
            db,
            accounts: HashMap::new(),
            year,
            category: String::new(),
        };
        l.post("/accounting/setup", json!({}), StatusCode::OK).await;
        l.post(
            "/accounting/fiscal-years",
            json!({ "start_date": format!("{year}-01-01") }),
            StatusCode::CREATED,
        )
        .await;
        l.accounts = l
            .get("/accounting/accounts")
            .await
            .as_array()
            .unwrap()
            .iter()
            .map(|a| (a["code"].as_str().unwrap().to_string(), id(a)))
            .collect();
        let made = l
            .post(
                "/accounting/asset-categories",
                l.category_input("Machines"),
                StatusCode::CREATED,
            )
            .await;
        l.category = id(&made);
        l
    }

    fn category_input(&self, name: &str) -> Value {
        json!({ "name": name, "asset_account_id": self.accounts["1500"],
                "depreciation_account_id": self.accounts["1510"],
                "expense_account_id": self.accounts["6100"],
                "gain_account_id": self.accounts["4970"],
                "loss_account_id": self.accounts["6150"], "method": "straight_line",
                "life_months": 12, "proration": "month" })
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

    async fn get(&self, uri: &str) -> Value {
        let (s, body) = self.req(ADMIN, Method::GET, uri, None).await;
        assert_eq!(s, StatusCode::OK, "{uri}: {body}");
        body
    }

    async fn send(&self, m: Method, uri: &str, body: Value, expect: StatusCode) -> Value {
        let (s, body) = self.req(ADMIN, m, uri, Some(body)).await;
        assert_eq!(s, expect, "{uri}: {body}");
        body
    }

    async fn post(&self, uri: &str, body: Value, expect: StatusCode) -> Value {
        self.send(Method::POST, uri, body, expect).await
    }

    /// A day of last year: `03-31`.
    fn day(&self, md: &str) -> String {
        format!("{}-{md}", self.year)
    }

    /// An asset of 1200 over 12 months from the first of January of last year.
    fn asset_input(&self, more: Value) -> Value {
        let mut input = json!({ "name": "Lathe", "category_id": self.category, "value": "1200",
            "start_date": self.day("01-01"), "method": "straight_line", "life_months": 12,
            "proration": "month" });
        for (k, v) in more.as_object().unwrap() {
            input[k] = v.clone();
        }
        input
    }

    async fn draft(&self, more: Value) -> Value {
        self.post(
            "/accounting/assets",
            self.asset_input(more),
            StatusCode::CREATED,
        )
        .await
    }

    /// Adds an asset and activates it; returns its id.
    async fn asset(&self, more: Value) -> String {
        let made = self.draft(more).await;
        self.post(
            &format!("/accounting/assets/{}/activate", id(&made)),
            json!({ "version": made["version"] }),
            StatusCode::OK,
        )
        .await;
        id(&made)
    }

    async fn run(&self, md: &str) -> Value {
        self.post(
            "/accounting/depreciation",
            json!({ "through": self.day(md) }),
            StatusCode::OK,
        )
        .await
    }

    /// What an account holds over last year and this one, positive for a debit.
    async fn balance(&self, code: &str) -> Decimal {
        sqlx::query_scalar(
            "SELECT COALESCE(sum(l.debit - l.credit), 0) FROM accounting.journal_lines l
               JOIN accounting.journal_entries e ON e.id = l.entry_id
               JOIN accounting.accounts a ON a.id = l.account_id
              WHERE a.company_id = $2::uuid AND a.code = $1 AND e.status = 'posted'",
        )
        .bind(code)
        .bind(COMPANY)
        .fetch_one(&self.db)
        .await
        .unwrap()
    }

    async fn close(&self, month: usize) {
        let years = self.get("/accounting/fiscal-years").await;
        let year = years
            .as_array()
            .unwrap()
            .iter()
            .find(|y| y["start_date"] == json!(self.day("01-01")))
            .unwrap()
            .clone();
        self.post(
            &format!(
                "/accounting/periods/{}/close",
                id(&year["periods"][month - 1])
            ),
            json!({}),
            StatusCode::OK,
        )
        .await;
    }
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn an_asset_is_depreciated_month_by_month(db: PgPool) {
    let l = Ledger::new(db).await;
    let draft = l.draft(json!({ "salvage_value": "120" })).await;
    let a = id(&draft);
    assert_eq!(draft["status"], "draft");
    assert_eq!(draft["planned"].as_array().unwrap().len(), 12);
    assert_eq!(dec(&draft["planned"][0]["amount"]), q("90"));
    assert_eq!(dec(&draft["planned"][11]["book_value"]), q("120"));

    // A draft is not depreciated.
    assert_eq!(l.run("03-31").await["posted"], 0);
    l.post(
        &format!("/accounting/assets/{a}/activate"),
        json!({}),
        StatusCode::OK,
    )
    .await;
    l.post(
        &format!("/accounting/assets/{a}/activate"),
        json!({}),
        StatusCode::CONFLICT,
    )
    .await;

    // The preview says what the run then posts; a month that has not ended by then waits.
    let due = l
        .get(&format!(
            "/accounting/depreciation?through={}",
            l.day("03-30")
        ))
        .await;
    assert_eq!(due["due"][0]["months"], 2);
    assert_eq!(
        due["due"][0]["until"],
        json!(l.day("02-28").replace(
            "02-28",
            if NaiveDate::from_ymd_opt(l.year, 2, 29).is_some() {
                "02-29"
            } else {
                "02-28"
            }
        ))
    );
    assert_eq!(dec(&due["amount"]), q("180"));
    let run = l.run("03-31").await;
    assert_eq!(
        (run["posted"].clone(), run["more"].clone()),
        (json!(3), json!(false))
    );
    assert_eq!(dec(&run["amount"]), q("270"));
    // The same run again posts nothing.
    assert_eq!(l.run("03-31").await["posted"], 0);
    assert_eq!(l.balance("6100").await, q("270"));
    assert_eq!(l.balance("1510").await, q("-270"));

    let now = l.get(&format!("/accounting/assets/{a}")).await;
    assert_eq!(dec(&now["book_value"]), q("930"));
    assert_eq!(now["depreciated_until"], json!(l.day("03-31")));
    assert_eq!(now["posted"][2]["entry_date"], json!(l.day("03-31")));
    let entry = now["posted"][2]["entry_id"].as_str().unwrap().to_string();

    // An entry of an asset is undone on the asset, the last month first.
    l.post(
        &format!("/accounting/entries/{entry}/reverse"),
        json!({}),
        StatusCode::CONFLICT,
    )
    .await;
    l.post(
        &format!("/accounting/assets/{a}/draft"),
        json!({}),
        StatusCode::CONFLICT,
    )
    .await;
    let undone = l
        .post(
            &format!("/accounting/assets/{a}/undo-depreciation"),
            json!({}),
            StatusCode::OK,
        )
        .await;
    assert_eq!(undone["posted"].as_array().unwrap().len(), 2);
    assert_eq!(undone["planned"][0]["month_end"], json!(l.day("03-31")));
    assert_eq!(l.balance("6100").await, q("180"));

    // The rest over twice the life: the posted months stay.
    let longer = l
        .send(
            Method::PUT,
            &format!("/accounting/assets/{a}"),
            l.asset_input(json!({ "salvage_value": "120", "life_months": 20,
                                  "version": undone["version"] })),
            StatusCode::OK,
        )
        .await;
    assert_eq!(dec(&longer["planned"][0]["amount"]), q("50"));
    assert_eq!(dec(&longer["posted"][0]["amount"]), q("90"));
    // What it cost is fixed.
    l.send(
        Method::PUT,
        &format!("/accounting/assets/{a}"),
        l.asset_input(json!({ "salvage_value": "120", "value": "1300" })),
        StatusCode::CONFLICT,
    )
    .await;
    assert_eq!(l.run("12-31").await["posted"], 10);
    assert_eq!(l.balance("6100").await, q("680"));

    let check = l.get("/accounting/integrity").await;
    assert_eq!(check["ok"], json!(true), "{check}");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_value_moves_from_the_account_it_was_bought_on(db: PgPool) {
    let l = Ledger::new(db).await;
    let from = json!({ "from_account_id": l.accounts["6000"] });
    let made = l.draft(from.clone()).await;
    let a = id(&made);
    l.close(1).await;
    // January is closed: another date is needed.
    let refused = l
        .post(
            &format!("/accounting/assets/{a}/activate"),
            json!({}),
            StatusCode::CONFLICT,
        )
        .await;
    assert_eq!(refused["code"], "period_closed");
    let active = l
        .post(
            &format!("/accounting/assets/{a}/activate"),
            json!({ "entry_date": l.day("02-01") }),
            StatusCode::OK,
        )
        .await;
    assert_eq!(l.balance("1500").await, q("1200"));
    assert_eq!(l.balance("6000").await, q("-1200"));
    let entry = active["acquisition_entry_id"].as_str().unwrap();
    l.post(
        &format!("/accounting/entries/{entry}/reverse"),
        json!({}),
        StatusCode::CONFLICT,
    )
    .await;

    // January is booked at the end of February, the first month that is open.
    assert_eq!(l.run("03-31").await["posted"], 3);
    let now = l.get(&format!("/accounting/assets/{a}")).await;
    assert_eq!(now["posted"][0]["month_end"], json!(l.day("01-31")));
    assert_eq!(
        now["posted"][0]["entry_date"],
        now["posted"][1]["entry_date"]
    );

    // Back to draft and active again: a new entry each time.
    for _ in 0..3 {
        l.post(
            &format!("/accounting/assets/{a}/undo-depreciation"),
            json!({}),
            StatusCode::OK,
        )
        .await;
    }
    l.post(
        &format!("/accounting/assets/{a}/draft"),
        json!({}),
        StatusCode::OK,
    )
    .await;
    assert_eq!(l.balance("1500").await, Decimal::ZERO);
    l.post(
        &format!("/accounting/assets/{a}/activate"),
        json!({ "entry_date": l.day("02-01") }),
        StatusCode::OK,
    )
    .await;
    assert_eq!(l.balance("1500").await, q("1200"));
    l.post(
        &format!("/accounting/assets/{a}/draft"),
        json!({}),
        StatusCode::OK,
    )
    .await;
    let (s, _) = l
        .req(
            ADMIN,
            Method::DELETE,
            &format!("/accounting/assets/{a}"),
            None,
        )
        .await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    for code in ["1500", "1510", "6000", "6100"] {
        assert_eq!(l.balance(code).await, Decimal::ZERO, "{code}");
    }
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn one_asset_that_fails_does_not_hold_up_the_others(db: PgPool) {
    let l = Ledger::new(db).await;
    let other = l
        .post(
            "/accounting/accounts",
            json!({ "code": "6110", "name": "Depreciation of cars", "kind": "expense" }),
            StatusCode::CREATED,
        )
        .await;
    let mut cars = l.category_input("Cars");
    cars["expense_account_id"] = other["id"].clone();
    let cars = l
        .post("/accounting/asset-categories", cars, StatusCode::CREATED)
        .await;
    let car = l
        .asset(json!({ "name": "Van", "category_id": cars["id"] }))
        .await;
    l.asset(json!({})).await;
    l.send(
        Method::PUT,
        &format!("/accounting/accounts/{}", id(&other)),
        json!({ "code": "6110", "name": "Depreciation of cars", "kind": "expense", "active": false }),
        StatusCode::OK,
    )
    .await;
    let run = l.run("02-28").await;
    assert_eq!(run["problems"][0]["asset_id"], json!(car));
    assert!(run["posted"].as_i64().unwrap() >= 1, "{run}");
    assert_eq!(l.balance("6110").await, Decimal::ZERO);
    assert!(l.balance("6100").await > Decimal::ZERO);

    // A category with assets is not deleted.
    let (s, _) = l
        .req(
            ADMIN,
            Method::DELETE,
            &format!("/accounting/asset-categories/{}", id(&cars)),
            None,
        )
        .await;
    assert_eq!(s, StatusCode::CONFLICT);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_input_is_checked(db: PgPool) {
    let l = Ledger::new(db).await;
    for bad in [
        json!({ "value": "0" }),
        json!({ "value": "10.001" }),
        json!({ "salvage_value": "1200" }),
        json!({ "life_months": 0 }),
        json!({ "declining_rate": "40" }),
        json!({ "prior_depreciation": "100" }),
        json!({ "prior_until": l.day("06-30") }),
        json!({ "prior_depreciation": "100", "prior_until": l.day("06-15") }),
        json!({ "prior_depreciation": "1300", "prior_until": l.day("06-30") }),
        json!({ "from_account_id": l.accounts["1500"] }),
        json!({ "analytics": [l.category] }),
    ] {
        l.post(
            "/accounting/assets",
            l.asset_input(bad),
            StatusCode::UNPROCESSABLE_ENTITY,
        )
        .await;
    }
    let mut wrong = l.category_input("Wrong");
    wrong["expense_account_id"] = json!(l.accounts["1500"]);
    l.post(
        "/accounting/asset-categories",
        wrong,
        StatusCode::UNPROCESSABLE_ENTITY,
    )
    .await;

    // Older than the first fiscal year: what was depreciated before that has to be known.
    let older = json!({ "start_date": format!("{}-07-01", l.year - 1), "life_months": 24 });
    let made = l.draft(older.clone()).await;
    l.post(
        &format!("/accounting/assets/{}/activate", id(&made)),
        json!({}),
        StatusCode::UNPROCESSABLE_ENTITY,
    )
    .await;
    let mut known = older;
    known["prior_depreciation"] = json!("300");
    known["prior_until"] = json!(format!("{}-12-31", l.year - 1));
    let a = l.asset(known).await;
    let now = l.get(&format!("/accounting/assets/{a}")).await;
    assert_eq!(now["planned"][0]["month_end"], json!(l.day("01-31")));
    assert_eq!(dec(&now["planned"][0]["amount"]), q("50"));

    // Never further than the current month.
    let far = tradocraft_core::today() + chrono::Months::new(2);
    l.post(
        "/accounting/depreciation",
        json!({ "through": far }),
        StatusCode::UNPROCESSABLE_ENTITY,
    )
    .await;
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_worker_posts_what_has_ended_once_a_day(db: PgPool) {
    let l = Ledger::new(db).await;
    l.asset(json!({})).await;
    let day = NaiveDate::from_ymd_opt(l.year, 4, 1).unwrap();
    let run = |d: NaiveDate| {
        let db = l.db.clone();
        async move {
            tradocraft_accounting::assets::run_due(&db, d)
                .await
                .unwrap()
        }
    };
    // Off until somebody switches it on.
    assert_eq!(run(day).await, 0);
    let saved = l
        .send(
            Method::PUT,
            "/accounting/settings",
            json!({ "automatic_depreciation": true }),
            StatusCode::OK,
        )
        .await;
    assert_eq!(saved["automatic_depreciation"], json!(true));
    assert_eq!(run(day).await, 3);
    assert_eq!(run(day).await, 0);
    // The next month is not over yet, on its last day either.
    assert_eq!(
        run(NaiveDate::from_ymd_opt(l.year, 4, 30).unwrap()).await,
        0
    );
    assert_eq!(run(NaiveDate::from_ymd_opt(l.year, 5, 1).unwrap()).await, 1);

    // Another setting leaves it as it is; who may no longer post is said on the screen.
    l.send(
        Method::PUT,
        "/accounting/settings",
        json!({ "mode": "export" }),
        StatusCode::OK,
    )
    .await;
    sqlx::query("UPDATE core.user_companies SET roles = '{sales}' WHERE user_id = (SELECT depreciation_user_id FROM accounting.settings WHERE company_id = $1::uuid)")
        .bind(COMPANY)
        .execute(&l.db)
        .await
        .unwrap();
    assert_eq!(run(NaiveDate::from_ymd_opt(l.year, 6, 1).unwrap()).await, 0);
    let problem: String = sqlx::query_scalar(
        "SELECT depreciation_problem FROM accounting.settings WHERE company_id = $1::uuid",
    )
    .bind(COMPANY)
    .fetch_one(&l.db)
    .await
    .unwrap();
    assert!(problem.contains("may no longer post"), "{problem}");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn an_invoice_line_becomes_assets(db: PgPool) {
    let l = Ledger::new(db).await;
    let supplier = l
        .post(
            "/suppliers",
            json!({ "code": "DESK", "name": "Desk and Chair", "country": "BE", "currency": "EUR" }),
            StatusCode::CREATED,
        )
        .await;
    let invoice = l
        .post(
            "/supplier-invoices",
            json!({ "supplier_id": supplier["id"], "invoice_number": "D-1",
                    "invoice_date": l.day("03-10"),
                    "lines": [
                        { "description": "Laptop", "quantity": "3", "unit_price": "333.34", "vat_rate": "21" },
                        { "description": "Paper", "quantity": "1", "unit_price": "10", "vat_rate": "21" }
                    ] }),
            StatusCode::CREATED,
        )
        .await;
    let i = id(&invoice);
    let line = |n: usize| {
        format!(
            "/supplier-invoices/{i}/lines/{}/assets",
            id(&invoice["lines"][n])
        )
    };
    let input = json!({ "category_id": l.category, "per_unit": true });
    // Not approved yet; then approved, but not in the ledger.
    l.post(&line(0), input.clone(), StatusCode::CONFLICT).await;
    l.send(
        Method::PUT,
        "/accounting/settings",
        json!({ "automatic_posting": true }),
        StatusCode::OK,
    )
    .await;
    l.post(
        &format!("/supplier-invoices/{i}/approve"),
        json!({ "override_reason": "no order" }),
        StatusCode::OK,
    )
    .await;
    assert_eq!(l.balance("6000").await, q("1010.02"));
    let made = l.post(&line(0), input.clone(), StatusCode::CREATED).await;
    let made = made.as_array().unwrap();
    assert_eq!(made.len(), 3);
    assert_eq!(made[0]["name"], "Laptop (1/3)");
    assert_eq!(dec(&made[0]["value"]), q("333.34"));
    assert_eq!(made[0]["start_date"], json!(l.day("03-10")));
    // Once per line.
    l.post(&line(0), input, StatusCode::CONFLICT).await;
    for a in made {
        l.post(
            &format!("/accounting/assets/{}/activate", id(a)),
            json!({}),
            StatusCode::OK,
        )
        .await;
    }
    assert_eq!(l.balance("6000").await, q("10"));
    assert_eq!(l.balance("1500").await, q("1000.02"));
    let listed = l
        .get(&format!(
            "/accounting/assets?source_type=supplier_invoice&source_id={i}"
        ))
        .await;
    assert_eq!(listed["total"], 3);

    // The invoice stands as long as it has assets.
    let dispute = format!("/supplier-invoices/{i}/dispute");
    l.post(&dispute, json!({ "reason": "wrong" }), StatusCode::CONFLICT)
        .await;
    for a in made {
        l.post(
            &format!("/accounting/assets/{}/draft", id(a)),
            json!({}),
            StatusCode::OK,
        )
        .await;
        let (s, _) = l
            .req(
                ADMIN,
                Method::DELETE,
                &format!("/accounting/assets/{}", id(a)),
                None,
            )
            .await;
        assert_eq!(s, StatusCode::NO_CONTENT);
    }
    l.post(&dispute, json!({ "reason": "wrong" }), StatusCode::OK)
        .await;
    assert_eq!(l.balance("6000").await, Decimal::ZERO);
}

/// The project loses the expense when it becomes an asset, also of another project (ADR 0147).
#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn an_asset_takes_its_value_off_the_project_of_the_invoice_line(db: PgPool) {
    let l = Ledger::new(db).await;
    l.send(
        Method::PUT,
        "/accounting/settings",
        json!({ "automatic_posting": true }),
        StatusCode::OK,
    )
    .await;
    let dimensions = l.get("/accounting/analytic-dimensions").await;
    let mut dimensions = dimensions.as_array().unwrap().iter();
    let project = id(dimensions.find(|d| d["code"] == "project").unwrap());
    let mut made = vec![];
    for code in ["P1", "P2"] {
        let input = json!({ "dimension_id": project, "code": code, "name": code });
        let v = l
            .post("/accounting/analytic-accounts", input, StatusCode::CREATED)
            .await;
        made.push(id(&v));
    }
    let supplier = l
        .post(
            "/suppliers",
            json!({ "name": "Tools", "code": "TL", "country": "be" }),
            StatusCode::CREATED,
        )
        .await;
    let invoice = l
        .post(
            "/supplier-invoices",
            json!({ "supplier_id": supplier["id"], "invoice_number": "P-1",
                    "invoice_date": l.day("03-10"),
                    "lines": [{ "description": "Lathe", "quantity": "1", "unit_price": "900",
                                "vat_rate": "21", "analytics": [made[0]] },
                              { "description": "Drill", "quantity": "1", "unit_price": "100",
                                "vat_rate": "21", "analytics": [made[0]] }] }),
            StatusCode::CREATED,
        )
        .await;
    let i = id(&invoice);
    l.post(
        &format!("/supplier-invoices/{i}/approve"),
        json!({ "override_reason": "no order" }),
        StatusCode::OK,
    )
    .await;
    let mut assets = vec![];
    for line in invoice["lines"].as_array().unwrap() {
        let uri = format!("/supplier-invoices/{i}/lines/{}/assets", id(line));
        let input = json!({ "category_id": l.category });
        assets.push(id(&l.post(&uri, input, StatusCode::CREATED).await[0]));
    }
    // The lathe is for the second project, the drill stays on the first, which is closed.
    sqlx::query("UPDATE accounting.asset_analytics SET analytic_account_id = $1::uuid WHERE asset_id = $2::uuid")
        .bind(&made[1])
        .bind(&assets[0])
        .execute(&l.db)
        .await
        .unwrap();
    sqlx::query("UPDATE accounting.analytic_accounts SET active = false WHERE id = $1::uuid")
        .bind(&made[0])
        .execute(&l.db)
        .await
        .unwrap();
    for a in &assets {
        let uri = format!("/accounting/assets/{a}/activate");
        l.post(&uri, json!({}), StatusCode::OK).await;
    }
    let sums: Vec<(String, String, Decimal)> = sqlx::query_as(
        "SELECT v.code, a.code, sum(l.debit - l.credit)
           FROM accounting.journal_lines l
           JOIN accounting.journal_line_analytics x ON x.line_id = l.id
           JOIN accounting.analytic_accounts v ON v.id = x.analytic_account_id
           JOIN accounting.accounts a ON a.id = l.account_id
          GROUP BY 1, 2 ORDER BY 1, 2",
    )
    .fetch_all(&l.db)
    .await
    .unwrap();
    assert_eq!(
        sums,
        [
            ("P1".into(), "1500".into(), q("100")),
            ("P1".into(), "6000".into(), Decimal::ZERO),
            ("P2".into(), "1500".into(), q("900")),
        ]
    );
    // The closed project stays on the asset when something else changes; another closed one cannot
    // be chosen.
    sqlx::query("UPDATE accounting.analytic_accounts SET active = false WHERE id = $1::uuid")
        .bind(&made[1])
        .execute(&l.db)
        .await
        .unwrap();
    let change = |a: &Value, analytics: Value| {
        let mut body = a.clone();
        body["notes"] = json!("changed");
        body["analytics"] = analytics;
        body
    };
    for (n, status) in [(0, StatusCode::OK), (1, StatusCode::UNPROCESSABLE_ENTITY)] {
        let uri = format!("/accounting/assets/{}", assets[1]);
        let body = change(&l.get(&uri).await, json!([made[n]]));
        l.send(Method::PUT, &uri, body, status).await;
    }
    // The asset outlives its project: it is depreciated and scrapped as any other.
    let drill = &assets[1];
    l.post(
        "/accounting/depreciation",
        json!({ "through": l.day("04-30") }),
        StatusCode::OK,
    )
    .await;
    let a = l.get(&format!("/accounting/assets/{drill}")).await;
    assert!(dec(&a["depreciated"]) > Decimal::ZERO, "{a}");
    l.post(
        &format!("/accounting/assets/{drill}/disposal"),
        json!({ "disposed_on": l.day("05-15") }),
        StatusCode::OK,
    )
    .await;
    let a = l.get(&format!("/accounting/assets/{drill}")).await;
    assert_eq!(a["status"], "disposed");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn an_asset_in_dollars_costs_what_the_ledger_booked(db: PgPool) {
    let l = Ledger::new(db).await;
    l.post(
        "/exchange-rates",
        json!({ "currency": "USD", "rate_date": l.day("01-01"), "rate": "0.8" }),
        StatusCode::CREATED,
    )
    .await;
    l.send(
        Method::PUT,
        "/accounting/settings",
        json!({ "automatic_posting": true }),
        StatusCode::OK,
    )
    .await;
    let supplier = l
        .post(
            "/suppliers",
            json!({ "code": "USA", "name": "Tools Inc", "country": "US", "currency": "USD" }),
            StatusCode::CREATED,
        )
        .await;
    let invoice = l
        .post(
            "/supplier-invoices",
            json!({ "supplier_id": supplier["id"], "invoice_number": "U-1",
                    "invoice_date": l.day("03-10"),
                    "lines": [{ "description": "Drill", "quantity": "4", "unit_price": "250" }] }),
            StatusCode::CREATED,
        )
        .await;
    let i = id(&invoice);
    let line = id(&invoice["lines"][0]);
    let approve = json!({ "override_reason": "no order" });
    l.post(
        &format!("/supplier-invoices/{i}/approve"),
        approve.clone(),
        StatusCode::OK,
    )
    .await;
    assert_eq!(l.balance("6000").await, q("800"));
    // One of the four went back.
    let note = l
        .post(
            &format!("/supplier-invoices/{i}/credit-notes"),
            json!({ "invoice_number": "U-1-C", "invoice_date": l.day("03-20"),
                    "lines": [{ "credited_line_id": line, "quantity": "1" }] }),
            StatusCode::CREATED,
        )
        .await;
    l.post(
        &format!("/supplier-invoices/{}/approve", id(&note)),
        json!({}),
        StatusCode::OK,
    )
    .await;
    assert_eq!(l.balance("6000").await, q("600"));
    let made = l
        .post(
            &format!("/supplier-invoices/{i}/lines/{line}/assets"),
            json!({ "category_id": l.category }),
            StatusCode::CREATED,
        )
        .await;
    assert_eq!(dec(&made[0]["value"]), q("600"));
    l.post(
        &format!("/accounting/assets/{}/activate", id(&made[0])),
        json!({}),
        StatusCode::OK,
    )
    .await;
    assert_eq!(l.balance("6000").await, Decimal::ZERO);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn assets_stay_inside_the_company_and_need_the_permission(db: PgPool) {
    let l = Ledger::new(db).await;
    let a = l.asset(json!({})).await;
    // The administrator works for a second company as well: nothing of the first is there.
    let entry = json!({ "through": l.day("12-31") });
    for (m, uri, body, expect) in [
        (Method::GET, format!("/accounting/assets/{a}"), None, 404),
        (
            Method::POST,
            format!("/accounting/assets/{a}/undo-depreciation"),
            Some(json!({})),
            404,
        ),
        (
            Method::POST,
            "/accounting/assets".into(),
            Some(l.asset_input(json!({}))),
            404,
        ),
        (
            Method::POST,
            "/accounting/asset-categories".into(),
            Some(l.category_input("Theirs")),
            422,
        ),
        (Method::DELETE, format!("/accounting/assets/{a}"), None, 404),
    ] {
        let (s, body) = as_company_b(&l, m, &uri, body).await;
        assert_eq!(s.as_u16(), expect, "{uri}: {body}");
    }
    let (_, run) = as_company_b(&l, Method::POST, "/accounting/depreciation", Some(entry)).await;
    assert_eq!(run["posted"], 0);
    let (_, list) = as_company_b(&l, Method::GET, "/accounting/assets", None).await;
    assert_eq!(list["total"], 0);

    for (m, uri, body) in [
        (Method::GET, "/accounting/assets".to_string(), None),
        (Method::GET, format!("/accounting/assets/{a}"), None),
        (
            Method::GET,
            "/accounting/asset-categories".to_string(),
            None,
        ),
        (
            Method::POST,
            "/accounting/assets".to_string(),
            Some(l.asset_input(json!({}))),
        ),
        (
            Method::POST,
            "/accounting/depreciation".to_string(),
            Some(json!({ "through": l.day("01-31") })),
        ),
        (
            Method::POST,
            format!("/accounting/assets/{a}/undo-depreciation"),
            Some(json!({})),
        ),
    ] {
        let (s, _) = l.req(SALES, m, &uri, body).await;
        assert_eq!(s, StatusCode::FORBIDDEN, "{uri}");
    }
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
            body.map(|v| v.to_string()).unwrap_or_default(),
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

/// The amounts of a line of the cash flow statement over the whole of last year.
fn amount(statement: &Value, code: &str) -> Decimal {
    let lines = statement["lines"].as_array().unwrap();
    dec(&lines.iter().find(|x| x["code"] == code).unwrap()["amounts"][0])
}

impl Ledger {
    async fn dispose(&self, a: &str, body: Value, expect: StatusCode) -> Value {
        self.post(&format!("/accounting/assets/{a}/disposal"), body, expect)
            .await
    }

    async fn year_id(&self) -> String {
        let years = self.get("/accounting/fiscal-years").await;
        id(years
            .as_array()
            .unwrap()
            .iter()
            .find(|y| y["start_date"] == json!(self.day("01-01")))
            .unwrap())
    }

    /// The depreciation table of last year as rows of cells.
    async fn table(&self, more: &str) -> Vec<Vec<String>> {
        let uri = format!(
            "/api/v1/accounting/reports/fixed_assets/export?format=csv&language=en&fiscal_year_id={}{more}",
            self.year_id().await
        );
        let (s, _, body) = common::raw(
            &self.app,
            common::Who::Staff(ADMIN),
            Method::GET,
            &uri,
            None,
        )
        .await;
        assert_eq!(s, StatusCode::OK);
        let text = String::from_utf8(body).unwrap();
        text.trim_start_matches('\u{feff}')
            .lines()
            .map(|r| {
                r.split([',', ';'])
                    .map(|c| c.trim_matches('"').to_string())
                    .collect()
            })
            .collect()
    }
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_sold_asset_leaves_the_books_with_its_profit(db: PgPool) {
    let l = Ledger::new(db).await;
    let a = l
        .asset(json!({ "from_account_id": l.accounts["1000"] }))
        .await;
    l.run("02-28").await;
    // The sale itself: 1000 received, on the revenue account.
    let sale = json!({ "disposed_on": l.day("06-30"), "proceeds": "1000",
                       "proceeds_account_id": l.accounts["4000"] });
    let journals = l.get("/accounting/journals").await;
    let general = journals
        .as_array()
        .unwrap()
        .iter()
        .find(|j| j["kind"] == "general")
        .unwrap();
    let entry = l
        .post(
            "/accounting/entries",
            json!({ "journal_id": id(general), "entry_date": l.day("06-30"), "memo": "Sale",
                    "lines": [{ "account_id": l.accounts["1000"], "debit": "1000" },
                              { "account_id": l.accounts["4000"], "credit": "1000" }] }),
            StatusCode::CREATED,
        )
        .await;
    l.post(
        &format!("/accounting/entries/{}/post", id(&entry)),
        json!({}),
        StatusCode::OK,
    )
    .await;

    let preview = l
        .get(&format!(
            "/accounting/assets/{a}/disposal?disposed_on={}&proceeds=1000",
            l.day("06-30")
        ))
        .await;
    assert_eq!(dec(&preview["book_value"]), q("600"));
    assert_eq!(dec(&preview["result"]), q("400"));
    let sold = l.dispose(&a, sale.clone(), StatusCode::OK).await;
    assert_eq!(sold["status"], "disposed");
    assert_eq!(dec(&sold["book_value"]), q("0"));
    assert_eq!(sold["planned"], json!([]));
    assert_eq!(sold["posted"].as_array().unwrap().len(), 6);
    assert_eq!(dec(&sold["disposal"]["result"]), q("400"));
    for (code, expected) in [
        ("1500", "0"),
        ("1510", "0"),
        ("6100", "600"),
        ("4000", "0"),
        ("4970", "-400"),
        ("1000", "-200"),
    ] {
        assert_eq!(l.balance(code).await, q(expected), "{code}");
    }

    // The profit is no cash of the operating activities; the price is one of the investing ones.
    let statement = l
        .get(&format!(
            "/accounting/reports/statement?kind=cash_flow&fiscal_year_id={}",
            l.year_id().await
        ))
        .await;
    for (code, expected) in [
        ("result", "-200"),
        ("depreciation", "600"),
        ("disposal_result", "-400"),
        ("total_operating", "0"),
        ("change_fixed_assets", "-1200"),
        ("disposal_proceeds", "1000"),
        ("total_investing", "-200"),
        ("cash_change", "-200"),
    ] {
        assert_eq!(amount(&statement, code), q(expected), "{code}");
    }

    let table = l.table("").await;
    let row = table.iter().find(|r| r[1] == "Lathe").unwrap();
    assert_eq!(
        row[2..],
        ["0", "1200", "1200", "0", "0", "600", "600", "0", "0"]
    );
    let spring = l.table("&from_period=3&to_period=5").await;
    let row = spring.iter().find(|r| r[1] == "Lathe").unwrap();
    assert_eq!(
        row[2..],
        ["1200", "0", "0", "1200", "200", "300", "0", "500", "700"]
    );

    // Nothing else happens to it until that is undone.
    assert_eq!(l.run("12-31").await["posted"], 0);
    l.dispose(&a, sale, StatusCode::CONFLICT).await;
    let entry = sold["disposal"]["entry_id"].as_str().unwrap();
    let booked = l.get(&format!("/accounting/entries/{entry}")).await;
    assert_eq!(booked["source_type"], "asset");
    assert_eq!(booked["source_id"], json!(a));
    l.post(
        &format!("/accounting/entries/{entry}/reverse"),
        json!({}),
        StatusCode::CONFLICT,
    )
    .await;
    for uri in ["undo-depreciation", "draft"] {
        l.post(
            &format!("/accounting/assets/{a}/{uri}"),
            json!({}),
            StatusCode::CONFLICT,
        )
        .await;
    }
    l.send(
        Method::PUT,
        &format!("/accounting/assets/{a}"),
        l.asset_input(json!({ "from_account_id": l.accounts["1000"], "name": "Other" })),
        StatusCode::CONFLICT,
    )
    .await;

    // Undone: active again with only the months that were posted before it.
    let undone = l
        .post(
            &format!("/accounting/assets/{a}/undo-disposal"),
            json!({}),
            StatusCode::OK,
        )
        .await;
    assert_eq!(undone["status"], "active");
    assert_eq!(undone["disposal"], Value::Null);
    assert_eq!(dec(&undone["book_value"]), q("1000"));
    for (code, expected) in [("1500", "1200"), ("1510", "-200"), ("4970", "0")] {
        assert_eq!(l.balance(code).await, q(expected), "{code}");
    }
    l.post(
        &format!("/accounting/assets/{a}/undo-disposal"),
        json!({}),
        StatusCode::CONFLICT,
    )
    .await;
    // The entries that undid the disposal are not reversed by hand either.
    let undoing: Vec<uuid::Uuid> = sqlx::query_scalar(
        "SELECT undone_entry_id FROM accounting.asset_disposals
          UNION ALL SELECT undone_entry_id FROM accounting.asset_depreciations
                     WHERE undone_entry_id IS NOT NULL",
    )
    .fetch_all(&l.db)
    .await
    .unwrap();
    assert_eq!(undoing.len(), 5);
    for entry in undoing {
        l.post(
            &format!("/accounting/entries/{entry}/reverse"),
            json!({}),
            StatusCode::CONFLICT,
        )
        .await;
    }
    assert_eq!(l.run("12-31").await["posted"], 10);
    let check = l.get("/accounting/integrity").await;
    assert_eq!(check["ok"], json!(true), "{check}");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn earlier_reports_stay_as_they_were(db: PgPool) {
    let l = Ledger::new(db).await;
    let a = l
        .asset(json!({ "from_account_id": l.accounts["1000"] }))
        .await;
    l.dispose(&a, json!({ "disposed_on": l.day("01-15") }), StatusCode::OK)
        .await;
    let statement = format!(
        "/accounting/reports/statement?kind=cash_flow&to_period=1&fiscal_year_id={}",
        l.year_id().await
    );
    let undo = json!({ "date": l.day("02-10") });
    for uri in ["undo-disposal", "draft"] {
        l.post(
            &format!("/accounting/assets/{a}/{uri}"),
            undo.clone(),
            StatusCode::OK,
        )
        .await;
    }
    // A draft now, but in January it was bought and thrown away.
    let january = l.table("&to_period=1").await;
    let row = january.iter().find(|r| r[1] == "Lathe").unwrap();
    assert_eq!(row[2..6], ["0", "1200", "1200", "0"]);
    let february = l.table("&from_period=2&to_period=2").await;
    let row = february.iter().find(|r| r[1] == "Lathe").unwrap();
    assert_eq!(row[2..6], ["0", "-1200", "-1200", "0"]);
    assert_eq!(february.last().unwrap()[1], "Total");

    // Active again, with a value that is on the account already: January does not count it twice.
    let uri = format!("/accounting/assets/{a}");
    l.send(Method::PUT, &uri, l.asset_input(json!({})), StatusCode::OK)
        .await;
    l.post(&format!("{uri}/activate"), json!({}), StatusCode::OK)
        .await;
    for (periods, cost) in [
        ("&to_period=1", ["0", "1200", "1200", "0"]),
        ("&from_period=2&to_period=2", ["0", "0", "-1200", "1200"]),
        ("&from_period=3", ["1200", "0", "0", "1200"]),
    ] {
        let table = l.table(periods).await;
        let row = table.iter().find(|r| r[1] == "Lathe").unwrap();
        assert_eq!(row[2..6], cost, "{periods}");
    }
    l.post(&format!("{uri}/draft"), json!({}), StatusCode::OK)
        .await;

    let before = l.get(&statement).await;
    assert_eq!(amount(&before, "disposal_result"), q("1200"));
    let (s, _) = l
        .req(
            ADMIN,
            Method::DELETE,
            &format!("/accounting/assets/{a}"),
            None,
        )
        .await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    assert_eq!(l.get(&statement).await["lines"], before["lines"]);

    // What is booked on the account without an asset is named, also without any asset.
    let journals = l.get("/accounting/journals").await;
    let general = journals
        .as_array()
        .unwrap()
        .iter()
        .find(|j| j["kind"] == "general")
        .unwrap();
    let entry = l
        .post(
            "/accounting/entries",
            json!({ "journal_id": id(general), "entry_date": l.day("05-01"), "memo": "By hand",
                    "lines": [{ "account_id": l.accounts["1500"], "debit": "70" },
                              { "account_id": l.accounts["1000"], "credit": "70" }] }),
            StatusCode::CREATED,
        )
        .await;
    l.post(
        &format!("/accounting/entries/{}/post", id(&entry)),
        json!({}),
        StatusCode::OK,
    )
    .await;
    let table = l.table("&from_period=5").await;
    let note = &table.last().unwrap()[1];
    assert!(note.starts_with("1500 Fixed assets"), "{table:?}");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn an_asset_that_is_thrown_away_is_a_loss(db: PgPool) {
    let l = Ledger::new(db).await;
    // By the day: 15 of the 30 days of April.
    let a = l
        .asset(json!({ "from_account_id": l.accounts["1000"], "proration": "day" }))
        .await;
    l.close(1).await;
    let gone = l
        .dispose(&a, json!({ "disposed_on": l.day("04-15") }), StatusCode::OK)
        .await;
    assert_eq!(gone["posted"].as_array().unwrap().len(), 4);
    let depreciated = l.balance("6100").await;
    assert_eq!(dec(&gone["disposal"]["result"]), depreciated - q("1200"));
    assert_eq!(l.balance("6150").await, q("1200") - depreciated);
    assert_eq!(l.balance("1500").await, q("0"));
    assert_eq!(l.balance("1510").await, q("0"));
    // The part of April is booked on the day it left.
    assert_eq!(gone["posted"][3]["entry_date"], json!(l.day("04-15")));
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_disposal_that_cannot_be_is_refused(db: PgPool) {
    let l = Ledger::new(db).await;
    let made = l.draft(json!({})).await;
    let on = |md: &str| json!({ "disposed_on": l.day(md) });
    l.dispose(&id(&made), on("06-30"), StatusCode::CONFLICT)
        .await;
    let a = l.asset(json!({})).await;
    l.run("05-31").await;
    // Months after that day are posted already.
    l.dispose(&a, on("04-30"), StatusCode::CONFLICT).await;
    let refused = [
        json!({ "disposed_on": tradocraft_core::today() + chrono::Duration::days(1) }),
        json!({ "disposed_on": l.day("06-30"), "proceeds": "10" }),
        json!({ "disposed_on": l.day("06-30"), "proceeds_account_id": l.accounts["4000"] }),
        json!({ "disposed_on": l.day("06-30"), "proceeds": "-10",
                "proceeds_account_id": l.accounts["4000"] }),
        json!({ "disposed_on": l.day("06-30"), "proceeds": "10",
                "proceeds_account_id": l.accounts["1500"] }),
        json!({ "disposed_on": l.day("06-30"), "entry_date": l.day("06-29") }),
    ];
    for body in refused {
        l.dispose(&a, body, StatusCode::UNPROCESSABLE_ENTITY).await;
    }
    // Depreciated elsewhere until the end of June: it cannot leave in the middle of that month.
    let brought = l
        .asset(json!({ "prior_depreciation": "600", "prior_until": l.day("06-30") }))
        .await;
    l.dispose(&brought, on("06-15"), StatusCode::UNPROCESSABLE_ENTITY)
        .await;
    let gone = l.dispose(&brought, on("06-30"), StatusCode::OK).await;
    assert_eq!(dec(&gone["disposal"]["book_value"]), q("600"));

    // Without an account for losses there is no loss; nothing is left half done.
    let mut category = l.category_input("Machines");
    category["loss_account_id"] = Value::Null;
    l.send(
        Method::PUT,
        &format!("/accounting/asset-categories/{}", l.category),
        category,
        StatusCode::OK,
    )
    .await;
    l.dispose(&a, on("06-30"), StatusCode::UNPROCESSABLE_ENTITY)
        .await;
    let now = l.get(&format!("/accounting/assets/{a}")).await;
    assert_eq!(now["status"], "active");
    assert_eq!(now["posted"].as_array().unwrap().len(), 5);

    // Another company does not see it, and sales may not do it.
    let uri = format!("/accounting/assets/{a}/disposal");
    let (s, _) = as_company_b(&l, Method::POST, &uri, Some(on("06-30"))).await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    let (s, _) = l.req(SALES, Method::POST, &uri, Some(on("06-30"))).await;
    assert_eq!(s, StatusCode::FORBIDDEN);
}
