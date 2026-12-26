//! Budgets, budget against actual and the import of budget lines (ADR 0146, phase L5).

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
const COMPANY_B: &str = "00000000-0000-7000-8000-0000000000b2";

fn d(s: &str) -> Decimal {
    s.parse().unwrap()
}

fn id(v: &Value) -> String {
    v["id"].as_str().unwrap().to_string()
}

/// The company with the last two years open, two cost centres and a project.
struct Books {
    app: axum::Router,
    db: PgPool,
    accounts: HashMap<String, String>,
    journals: HashMap<String, String>,
    /// Last year and the one before.
    year: i32,
    year_id: String,
    before_id: String,
    dimensions: HashMap<String, String>,
    values: HashMap<String, String>,
}

impl Books {
    async fn new(db: PgPool) -> Self {
        let app = setup_test_environment(db.clone()).await;
        let year = tradocraft_core::today().year() - 1;
        let mut b = Books {
            app,
            db,
            accounts: HashMap::new(),
            journals: HashMap::new(),
            year,
            year_id: String::new(),
            before_id: String::new(),
            dimensions: HashMap::new(),
            values: HashMap::new(),
        };
        b.post("/accounting/setup", json!({}), StatusCode::OK).await;
        for y in [year - 1, year] {
            let made = b
                .post(
                    "/accounting/fiscal-years",
                    json!({ "start_date": format!("{y}-01-01") }),
                    StatusCode::CREATED,
                )
                .await;
            b.before_id = std::mem::take(&mut b.year_id);
            b.year_id = made["id"].as_str().unwrap().into();
        }
        let ids = |v: Value| -> HashMap<String, String> {
            let text = |v: &Value| v.as_str().unwrap().to_string();
            let rows = v.as_array().unwrap().iter();
            rows.map(|a| (text(&a["code"]), text(&a["id"]))).collect()
        };
        b.accounts = ids(b.get("/accounting/accounts").await);
        b.journals = ids(b.get("/accounting/journals").await);
        b.dimensions = ids(b.get("/accounting/analytic-dimensions").await);
        for (dimension, code) in [
            ("cost_centre", "C1"),
            ("cost_centre", "C2"),
            ("project", "P1"),
        ] {
            let made = b
                .post(
                    "/accounting/analytic-accounts",
                    json!({ "dimension_id": b.dimensions[dimension], "code": code, "name": code }),
                    StatusCode::CREATED,
                )
                .await;
            b.values.insert(code.into(), id(&made));
        }
        b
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
        assert_eq!(s, StatusCode::OK, "{body}");
        body
    }

    async fn post(&self, uri: &str, body: Value, expect: StatusCode) -> Value {
        let (s, body) = self.req(ADMIN, Method::POST, uri, Some(body)).await;
        assert_eq!(s, expect, "{uri}: {body}");
        body
    }

    /// A draft of (account, signed amount, codes of analytic accounts) lines; positive is debit.
    async fn draft(
        &self,
        journal: &str,
        date: &str,
        lines: &[(&str, &str, Option<&str>)],
    ) -> String {
        let lines: Vec<Value> = lines
            .iter()
            .map(|(account, amount, analytic)| {
                let side = if amount.starts_with('-') {
                    "credit"
                } else {
                    "debit"
                };
                let analytics: Vec<&String> = analytic
                    .iter()
                    .flat_map(|a| a.split(' '))
                    .map(|code| &self.values[code])
                    .collect();
                json!({ "account_id": self.accounts[*account], side: amount.trim_start_matches('-'),
                        "label": format!("Line {account}"),
                        "analytics": analytics })
            })
            .collect();
        let made = self
            .post(
                "/accounting/entries",
                json!({ "journal_id": self.journals[journal], "entry_date": date,
                        "reference": "REF", "lines": lines }),
                StatusCode::CREATED,
            )
            .await;
        made["id"].as_str().unwrap().into()
    }

    async fn book(
        &self,
        journal: &str,
        date: &str,
        lines: &[(&str, &str, Option<&str>)],
    ) -> String {
        let id = self.draft(journal, date, lines).await;
        self.post(
            &format!("/accounting/entries/{id}/post"),
            json!({}),
            StatusCode::OK,
        )
        .await;
        id
    }

    async fn file(&self, uri: &str) -> (String, Vec<u8>) {
        let (s, headers, body) = raw(
            &self.app,
            Who::Staff(ADMIN),
            Method::GET,
            &format!("/api/v1{uri}"),
            None,
        )
        .await;
        assert_eq!(
            s,
            StatusCode::OK,
            "{uri}: {}",
            String::from_utf8_lossy(&body)
        );
        (headers["content-type"].to_str().unwrap().into(), body)
    }

    async fn csv(&self, report: &str, more: &str) -> Vec<Vec<String>> {
        let uri = format!(
            "/accounting/reports/{report}/export?format=csv&fiscal_year_id={}{more}",
            self.year_id
        );
        let text = String::from_utf8(self.file(&uri).await.1).unwrap();
        text.trim_start_matches('\u{feff}')
            .lines()
            .map(|l| {
                l.split(',')
                    .map(|c| c.trim_matches('"').to_string())
                    .collect()
            })
            .collect()
    }

    async fn budget(&self, input: Value) -> Value {
        self.post("/accounting/budgets", input, StatusCode::CREATED)
            .await
    }

    /// An empty budget of last year; returns its id.
    async fn empty(&self, name: &str) -> String {
        let made = self
            .budget(json!({ "fiscal_year_id": self.year_id, "name": name }))
            .await;
        id(&made["budget"])
    }

    fn line_input(&self, account: &str, analytics: &[&str], more: Value) -> Value {
        let mut input = json!({ "account_id": self.accounts[account],
            "analytics": analytics.iter().map(|c| &self.values[*c]).collect::<Vec<_>>() });
        for (k, v) in more.as_object().unwrap() {
            input[k] = v.clone();
        }
        input
    }

    async fn add(&self, budget: &str, account: &str, analytics: &[&str], year: &str) -> Value {
        self.post(
            &format!("/accounting/budgets/{budget}/lines"),
            self.line_input(account, analytics, json!({ "year_amount": year })),
            StatusCode::CREATED,
        )
        .await
    }

    async fn approve(&self, budget: &str) -> Value {
        let uri = format!("/accounting/budgets/{budget}");
        let version = self.get(&uri).await["budget"]["version"].clone();
        self.post(
            &format!("{uri}/approve"),
            json!({ "version": version }),
            StatusCode::OK,
        )
        .await
    }

    async fn report(&self, more: &str) -> Value {
        self.get(&format!(
            "/accounting/budget-report?fiscal_year_id={}{more}",
            self.year_id
        ))
        .await
    }

    /// Runs a CSV file as budget lines.
    async fn import(&self, csv: &str, dry_run: bool) -> Value {
        let (s, _, body) = raw(
            &self.app,
            Who::Staff(ADMIN),
            Method::POST,
            "/api/v1/imports/files?filename=b.csv",
            Some(("application/octet-stream", csv.as_bytes().to_vec())),
        )
        .await;
        let file: Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(s, StatusCode::CREATED, "{file}");
        self.post(
            "/imports/jobs",
            json!({ "file_id": file["id"], "entity": "budget_lines", "columns": null,
                    "dry_run": dry_run }),
            StatusCode::OK,
        )
        .await
    }
}

/// (account, budget, actual) of the lines of a group.
fn lines(group: &Value) -> Vec<(String, Decimal, Decimal)> {
    group["lines"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| {
            let a = &l["amounts"];
            (
                l["code"].as_str().unwrap().into(),
                dec(&a["budget"]),
                dec(&a["actual"]),
            )
        })
        .collect()
}

fn l(code: &str, budget: &str, actual: &str) -> (String, Decimal, Decimal) {
    (code.into(), d(budget), d(actual))
}

fn counts(job: &Value) -> [i64; 3] {
    ["created", "updated", "unchanged"].map(|k| job[k].as_i64().unwrap())
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_draft_budget_is_filled_approved_and_reopened(db: PgPool) {
    let b = Books::new(db).await;
    let budget = b.empty("First").await;
    let uri = format!("/accounting/budgets/{budget}");
    let lines_uri = format!("{uri}/lines");

    let line = b.add(&budget, "6000", &["C1"], "100").await;
    let amounts: Vec<Decimal> = line["amounts"]
        .as_array()
        .unwrap()
        .iter()
        .map(dec)
        .collect();
    assert_eq!(amounts.len(), 12);
    assert_eq!(amounts.iter().sum::<Decimal>(), d("100"));
    assert_eq!(dec(&line["total"]), d("100"));

    // The same account again: with other values, not with the same ones in another order.
    b.add(&budget, "6000", &[], "50").await;
    b.add(&budget, "6000", &["C1", "P1"], "10").await;
    b.post(
        &lines_uri,
        b.line_input("6000", &["P1", "C1"], json!({ "year_amount": "1" })),
        StatusCode::CONFLICT,
    )
    .await;
    for input in [
        // No income or expense account, two values of a dimension, no or too many amounts.
        b.line_input("1000", &[], json!({ "year_amount": "1" })),
        b.line_input("6100", &["C1", "C2"], json!({ "year_amount": "1" })),
        b.line_input("6100", &[], json!({})),
        b.line_input("6100", &[], json!({ "amounts": ["1", "2"] })),
        b.line_input("6100", &[], json!({ "year_amount": "1.005" })),
        b.line_input(
            "6100",
            &[],
            json!({ "year_amount": "1", "amounts": vec!["1"; 12] }),
        ),
    ] {
        b.post(&lines_uri, input, StatusCode::UNPROCESSABLE_ENTITY)
            .await;
    }

    // Per period; a version that was read before is refused.
    let line_uri = format!("{lines_uri}/{}", id(&line));
    let mut months = vec!["0"; 12];
    months[2] = "70.50";
    let input = b.line_input(
        "6000",
        &["C2"],
        json!({ "amounts": months, "version": line["version"] }),
    );
    let (s, changed) = b
        .req(ADMIN, Method::PUT, &line_uri, Some(input.clone()))
        .await;
    assert_eq!(s, StatusCode::OK, "{changed}");
    assert_eq!(dec(&changed["total"]), d("70.5"));
    assert_eq!(dec(&changed["amounts"][2]), d("70.5"));
    assert_eq!(changed["analytics"][0]["code"], "C2");
    let (s, _) = b
        .req(ADMIN, Method::PUT, &line_uri, Some(input.clone()))
        .await;
    assert_eq!(s, StatusCode::CONFLICT);

    // An account in a budget keeps its kind.
    let accounts = b.get("/accounting/accounts").await;
    let mut account = accounts
        .as_array()
        .unwrap()
        .iter()
        .find(|a| a["code"] == "6000")
        .unwrap()
        .clone();
    account["kind"] = json!("asset");
    let (s, _) = b
        .req(
            ADMIN,
            Method::PUT,
            &format!("/accounting/accounts/{}", b.accounts["6000"]),
            Some(account),
        )
        .await;
    assert_eq!(s, StatusCode::CONFLICT);

    // A change of the lines after the budget was read stops the approval.
    let read = b.get(&uri).await["budget"]["version"].clone();
    let extra = b.add(&budget, "6100", &[], "9").await;
    b.post(
        &format!("{uri}/approve"),
        json!({ "version": read }),
        StatusCode::CONFLICT,
    )
    .await;
    let extra = format!("{lines_uri}/{}", id(&extra));
    let (s, _) = b.req(ADMIN, Method::DELETE, &extra, None).await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    let approved = b.approve(&budget).await;
    assert_eq!(approved["status"], "approved");
    assert_eq!(dec(&approved["expense"]), d("130.5"));
    for (m, uri, body) in [
        (Method::PUT, &uri, json!({ "name": "Other" })),
        (Method::DELETE, &uri, json!({})),
        (Method::PUT, &line_uri, input),
        (Method::DELETE, &line_uri, json!({})),
        (
            Method::POST,
            &lines_uri,
            b.line_input("6100", &[], json!({ "year_amount": "1" })),
        ),
        (
            Method::POST,
            &format!("{uri}/approve"),
            json!({ "version": approved["version"] }),
        ),
    ] {
        let (s, r) = b.req(ADMIN, m.clone(), uri, Some(body)).await;
        assert_eq!(s, StatusCode::CONFLICT, "{m} {uri}: {r}");
    }

    let draft = b
        .post(
            &format!("{uri}/draft"),
            json!({ "version": approved["version"] }),
            StatusCode::OK,
        )
        .await;
    assert_eq!(draft["status"], "draft");
    assert_eq!(draft["approved_at"], Value::Null);
    let (s, _) = b.req(ADMIN, Method::DELETE, &line_uri, None).await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    let (s, _) = b.req(ADMIN, Method::DELETE, &uri, None).await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    let actions: Vec<String> = sqlx::query_scalar(
        "SELECT action FROM audit.events WHERE entity = 'budget' AND entity_id = $1::uuid
          ORDER BY id",
    )
    .bind(&budget)
    .fetch_all(&b.db)
    .await
    .unwrap();
    assert_eq!(
        actions,
        [
            "created",
            "line_added",
            "line_added",
            "line_added",
            "line_changed",
            "line_added",
            "line_deleted",
            "approved",
            "reopened",
            "line_deleted",
            "deleted"
        ]
    );
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_budget_is_copied_to_another_year(db: PgPool) {
    let b = Books::new(db).await;
    let first = b
        .budget(json!({ "fiscal_year_id": b.before_id, "name": "First" }))
        .await;
    let first = id(&first["budget"]);
    b.add(&first, "4000", &[], "12000").await;
    b.add(&first, "6000", &["C1", "P1"], "1200").await;
    let copy = json!({ "fiscal_year_id": b.year_id, "name": "First", "copy_from_id": first,
                       "percentage": "2.5" });
    let made = b.budget(copy.clone()).await;
    assert_eq!(dec(&made["budget"]["income"]), d("12300"));
    assert_eq!(dec(&made["budget"]["expense"]), d("1230"));
    assert_eq!(made["lines"][0]["account_code"], "4000");
    assert_eq!(dec(&made["lines"][0]["amounts"][11]), d("1025"));
    assert_eq!(made["lines"][1]["analytics"].as_array().unwrap().len(), 2);

    b.post("/accounting/budgets", copy, StatusCode::CONFLICT)
        .await;
    b.post(
        "/accounting/budgets",
        json!({ "fiscal_year_id": b.year_id, "name": "X", "percentage": "5" }),
        StatusCode::UNPROCESSABLE_ENTITY,
    )
    .await;
    let all = b.get("/accounting/budgets").await;
    assert_eq!(all.as_array().unwrap().len(), 2);
    assert_eq!(all[0]["fiscal_year_id"], json!(b.year_id));
    let one = b
        .get(&format!(
            "/accounting/budgets?fiscal_year_id={}",
            b.before_id
        ))
        .await;
    assert_eq!(one.as_array().unwrap().len(), 1);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_report_compares_the_budget_with_what_was_booked(db: PgPool) {
    let b = Books::new(db).await;
    let y = b.year;
    let day = |md: &str| format!("{y}-{md}");
    b.book(
        "SAL",
        &day("01-10"),
        &[("1100", "900", None), ("4000", "-900", None)],
    )
    .await;
    b.book(
        "GEN",
        &day("01-12"),
        &[
            ("6000", "80", Some("C1 P1")),
            ("6000", "30", Some("C2")),
            ("6000", "5", None),
            ("1000", "-115", None),
        ],
    )
    .await;
    b.book(
        "GEN",
        &day("02-12"),
        &[("6100", "40", Some("C1")), ("1000", "-40", None)],
    )
    .await;
    // Moves the result to equity: not a cost or a revenue.
    let closing = b
        .post(
            "/accounting/journals",
            json!({ "code": "CLO", "name": "Closing", "kind": "closing" }),
            StatusCode::CREATED,
        )
        .await;
    let mut b = b;
    b.journals.insert("CLO".into(), id(&closing));
    let b = b;
    b.book(
        "CLO",
        &day("12-31"),
        &[
            ("4000", "900", None),
            ("6000", "-80", Some("C1")),
            ("3000", "-820", None),
        ],
    )
    .await;

    let year = format!("fiscal_year_id={}", b.year_id);
    let (s, r) = b
        .req(
            ADMIN,
            Method::GET,
            &format!("/accounting/budget-report?{year}"),
            None,
        )
        .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{r}");
    let budget = b.empty("First").await;
    b.add(&budget, "4000", &[], "12000").await;
    b.add(&budget, "6000", &["C1"], "1200").await;
    b.add(&budget, "6000", &["C1", "P1"], "600").await;
    b.add(&budget, "6000", &[], "120").await;
    let draft = b.report(&format!("&budget_id={budget}")).await;
    assert_eq!(draft["budget_status"], "draft");
    b.approve(&budget).await;

    let r = b.report("").await;
    assert_eq!(r["budget_name"], "First");
    let all = [
        l("4000", "12000", "900"),
        l("6000", "1920", "115"),
        l("6100", "0", "40"),
    ];
    assert_eq!(lines(&r["groups"][0]), all);
    assert_eq!(dec(&r["totals"]["result"]["budget"]), d("10080"));
    assert_eq!(dec(&r["totals"]["result"]["actual"]), d("745"));
    let sales = &r["groups"][0]["lines"][0]["amounts"];
    assert_eq!(dec(&sales["difference"]), d("-11100"));
    assert_eq!(dec(&sales["percentage"]), d("7.5"));
    assert_eq!(
        r["groups"][0]["lines"][2]["amounts"]["percentage"],
        Value::Null
    );

    // One period, per cost centre: the groups add up to the whole.
    let cc = &b.dimensions["cost_centre"];
    let r = b
        .report(&format!("&from_period=1&to_period=1&dimension_id={cc}"))
        .await;
    let groups = r["groups"].as_array().unwrap();
    assert_eq!(groups.len(), 3);
    assert_eq!(groups[0]["analytic_name"], "C1 C1");
    assert_eq!(lines(&groups[0]), [l("6000", "150", "80")]);
    assert_eq!(lines(&groups[1]), [l("6000", "0", "30")]);
    assert_eq!(groups[2]["analytic_account_id"], Value::Null);
    assert_eq!(
        lines(&groups[2]),
        [l("4000", "1000", "900"), l("6000", "10", "5")]
    );
    let whole = b.report("&from_period=1&to_period=1").await;
    assert_eq!(r["totals"], whole["totals"]);

    // One project; and the entries behind an amount.
    let p1 = &b.values["P1"];
    let r = b.report(&format!("&analytic_account_id={p1}")).await;
    assert_eq!(lines(&r["groups"][0]), [l("6000", "600", "80")]);
    let ledger = format!(
        "/accounting/accounts/{}/ledger?from={}&to={}",
        b.accounts["6000"],
        day("01-01"),
        day("01-31")
    );
    let r = b.get(&format!("{ledger}&analytic_account_id={p1}")).await;
    assert_eq!(r["lines"].as_array().unwrap().len(), 1);
    assert_eq!(dec(&r["closing"]), d("80"));
    // Closing entries are on the ledger, but not among those behind the report.
    let year_ledger = format!(
        "/accounting/accounts/{}/ledger?from={}&to={}&analytic_account_id={}",
        b.accounts["6000"],
        day("01-01"),
        day("12-31"),
        b.values["C1"]
    );
    let r = b.get(&year_ledger).await;
    assert_eq!(r["lines"].as_array().unwrap().len(), 2);
    let r = b.get(&format!("{year_ledger}&without_closing=true")).await;
    assert_eq!(r["lines"].as_array().unwrap().len(), 1);
    assert_eq!(dec(&r["closing"]), d("80"));
    let r = b.get(&format!("{ledger}&without_dimension_id={cc}")).await;
    assert_eq!(r["lines"].as_array().unwrap().len(), 1);
    assert_eq!(dec(&r["closing"]), d("5"));

    // The budget approved last is the one of the year; both choices at once are refused.
    let second = b
        .budget(json!({ "fiscal_year_id": b.year_id, "name": "Revised", "copy_from_id": budget }))
        .await;
    b.approve(&id(&second["budget"])).await;
    assert_eq!(b.report("").await["budget_name"], "Revised");
    let (s, _) = b
        .req(
            ADMIN,
            Method::GET,
            &format!("/accounting/budget-report?dimension_id={cc}&analytic_account_id={p1}&{year}"),
            None,
        )
        .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);

    // The files.
    let rows = b
        .csv("budget", &format!("&language=en&dimension_id={cc}"))
        .await;
    assert_eq!(
        rows[0][1..],
        [
            "Account",
            "Name",
            "Budget",
            "Actual",
            "Difference",
            "% of budget"
        ]
    );
    assert_eq!(rows[1][0], "C1 C1");
    assert_eq!(rows[1][3..], ["1800", "80", "-1720", "4.4"]);
    assert_eq!(rows.last().unwrap()[0], "Total");
    assert_eq!(rows.last().unwrap()[3], "10080");
    for format in ["xlsx", "pdf"] {
        if format == "pdf" && !typst_available() {
            continue;
        }
        let (_, body) = b
            .file(&format!(
                "/accounting/reports/budget/export?format={format}&{year}&language=fr"
            ))
            .await;
        assert!(body.len() > 1000);
    }
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn budget_lines_are_imported(db: PgPool) {
    let b = Books::new(db).await;
    let y = b.year;
    let budget = b.empty("First").await;
    let csv = format!(
        "fiscal_year,budget,account,analytics,notes,year_amount,period_1,period_3\n\
         {y},First,4000,,Shops,1000,,\n\
         {y},First,6000,project=P1|cost_centre=C1,,,10,30.50\n"
    );
    let job = b.import(&csv, false).await;
    assert_eq!(job["errors"], json!([]), "{job}");
    assert_eq!(counts(&job), [2, 0, 0]);
    let made = b.get(&format!("/accounting/budgets/{budget}")).await;
    assert_eq!(dec(&made["lines"][0]["total"]), d("1000"));
    assert_eq!(made["lines"][0]["notes"], "Shops");
    assert_eq!(dec(&made["lines"][1]["amounts"][2]), d("30.5"));
    assert_eq!(made["lines"][1]["analytics"].as_array().unwrap().len(), 2);

    // What is exported changes nothing when it comes back, and the order of the values is free.
    let export = |s: Vec<u8>| String::from_utf8(s).unwrap();
    let file = export(b.file("/imports/entities/budget_lines/export").await.1);
    assert!(file.contains("cost_centre=C1|project=P1"), "{file}");
    assert_eq!(counts(&b.import(&file, false).await), [0, 0, 2]);
    let more = format!(
        "fiscal_year,budget,account,analytics,year_amount\n\
         {y},First,6000,cost_centre=C1|project=P1,1200\n{y},First,4000,,1000\n"
    );
    assert_eq!(counts(&b.import(&more, false).await), [0, 1, 1]);
    let audited: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM audit.events WHERE entity = 'budget' AND entity_id = $1::uuid
            AND action IN ('line_added', 'line_changed')",
    )
    .bind(&budget)
    .fetch_one(&b.db)
    .await
    .unwrap();
    assert_eq!(audited, 3);

    let wrong = format!(
        "fiscal_year,budget,account,analytics,year_amount,period_1,period_13\n\
         {y},Other,4000,,1,,\n\
         {y},First,1000,,1,,\n\
         {y},First,6100,cost_centre=NO,1,,\n\
         {y},First,6100,cost_centre=C1|cost_centre=C2,1,,\n\
         {y},First,6100,,,,\n\
         {y},First,6150,,5,6,\n\
         {y},First,6100,cost_centre=C1,,,7\n\
         {y},First,6100,cost_centre=C2,1.234,,\n"
    );
    let job = b.import(&wrong, true).await;
    // A code with a sign of the notation in it is another code, and big periods come back too.
    let odd = b
        .post(
            "/accounting/analytic-accounts",
            json!({ "dimension_id": b.dimensions["project"], "code": "P1|", "name": "Odd" }),
            StatusCode::CREATED,
        )
        .await;
    let mut big = vec!["0"; 12];
    big[0] = "600000000000";
    big[1] = "600000000000";
    b.post(
        &format!("/accounting/budgets/{budget}/lines"),
        json!({ "account_id": b.accounts["6100"], "analytics": [id(&odd)], "amounts": big }),
        StatusCode::CREATED,
    )
    .await;
    let version =
        b.get(&format!("/accounting/budgets/{budget}")).await["budget"]["version"].clone();
    let file = export(b.file("/imports/entities/budget_lines/export").await.1);
    assert_eq!(counts(&b.import(&file, false).await), [0, 0, 3], "{file}");
    let p1 =
        format!("fiscal_year,budget,account,analytics,year_amount\n{y},First,6100,project=P1,5\n");
    assert_eq!(counts(&b.import(&p1, false).await), [1, 0, 0]);
    b.post(
        &format!("/accounting/budgets/{budget}/approve"),
        json!({ "version": version }),
        StatusCode::CONFLICT,
    )
    .await;

    // The first line of the file is the header.
    let errors: Vec<(i64, &str)> = job["errors"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| (e["row"].as_i64().unwrap(), e["column"].as_str().unwrap()))
        .collect();
    assert_eq!(
        errors,
        [
            (2, "budget"),
            (3, "account"),
            (4, "analytics"),
            (5, "analytics"),
            (6, "year_amount"),
            (7, "year_amount"),
            (8, "period_13"),
            (9, "year_amount"),
        ],
        "{job}"
    );

    b.approve(&budget).await;
    let job = b.import(&more, true).await;
    assert_eq!(job["errors"].as_array().unwrap().len(), 2, "{job}");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn budgets_stay_inside_the_company_and_need_the_permission(db: PgPool) {
    let b = Books::new(db).await;
    let budget = b.empty("First").await;
    let line = b.add(&budget, "6000", &[], "100").await;
    let uri = format!("/accounting/budgets/{budget}");
    for (m, uri) in [
        (Method::GET, "/accounting/budgets".to_string()),
        (Method::GET, uri.clone()),
        (Method::DELETE, uri.clone()),
        (Method::GET, "/accounting/budget-report".into()),
    ] {
        let (s, _) = b.req(SALES, m, &uri, None).await;
        assert_eq!(s, StatusCode::FORBIDDEN, "{uri}");
    }
    let (s, _) = as_company_b(
        &b,
        Method::POST,
        "/accounting/setup".into(),
        Some(json!({})),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let input = b.line_input("6000", &[], json!({ "year_amount": "1" }));
    for (m, uri, body) in [
        (Method::GET, uri.clone(), None),
        (Method::PUT, uri.clone(), Some(json!({ "name": "X" }))),
        (Method::DELETE, uri.clone(), None),
        (
            Method::POST,
            format!("{uri}/approve"),
            Some(json!({ "version": 1 })),
        ),
        (Method::POST, format!("{uri}/lines"), Some(input.clone())),
        (Method::DELETE, format!("{uri}/lines/{}", id(&line)), None),
        (
            Method::POST,
            "/accounting/budgets".into(),
            Some(json!({ "fiscal_year_id": b.year_id, "name": "X" })),
        ),
        (
            Method::GET,
            format!("/accounting/budget-report?budget_id={budget}"),
            None,
        ),
    ] {
        let (s, r) = as_company_b(&b, m.clone(), uri.clone(), body).await;
        assert_eq!(s, StatusCode::NOT_FOUND, "{m} {uri}: {r}");
    }
    let (_, all) = as_company_b(&b, Method::GET, "/accounting/budgets".into(), None).await;
    assert_eq!(all, json!([]));
}

/// A request of the administrator, who works for a second company as well.
async fn as_company_b(
    b: &Books,
    m: Method,
    uri: String,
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
        sqlx::query(sql).bind(COMPANY_B).execute(&b.db).await.unwrap();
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
    let res = tower::ServiceExt::oneshot(b.app.clone(), req)
        .await
        .unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}
