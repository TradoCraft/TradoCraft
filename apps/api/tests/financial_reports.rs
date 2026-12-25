//! Profit and loss account, balance sheet, report layouts, VAT by grid and the report files
//! (ADR 0141, phase L6).

mod common;

use std::collections::HashMap;

use axum::http::{Method, StatusCode};
use chrono::Datelike;
use common::{call, dec, raw, setup_test_environment, typst_available, Who};
use rust_decimal::Decimal;
use serde_json::{json, Value};
use sqlx::PgPool;
use uuid::Uuid;

const ADMIN: &str = "admin@example.com";
const SALES: &str = "sales@example.com";
const COMPANY_B: &str = "00000000-0000-7000-8000-0000000000b2";

fn d(s: &str) -> Decimal {
    s.parse().unwrap()
}

/// The company with the last two years open.
struct Books {
    app: axum::Router,
    db: PgPool,
    accounts: HashMap<String, String>,
    journals: HashMap<String, String>,
    /// Last year and the one before.
    year: i32,
    year_id: String,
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
            b.year_id = made["id"].as_str().unwrap().into();
        }
        let ids = |v: Value| -> HashMap<String, String> {
            let text = |v: &Value| v.as_str().unwrap().to_string();
            let rows = v.as_array().unwrap().iter();
            rows.map(|a| (text(&a["code"]), text(&a["id"]))).collect()
        };
        b.accounts = ids(b.get("/accounting/accounts").await);
        b.journals = ids(b.get("/accounting/journals").await);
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
        assert_eq!(s, StatusCode::OK, "{uri}: {body}");
        body
    }

    async fn refused(&self, uri: &str) {
        let (s, body) = self.req(ADMIN, Method::GET, uri, None).await;
        assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{uri}: {body}");
    }

    async fn post(&self, uri: &str, body: Value, expect: StatusCode) -> Value {
        let (s, body) = self.req(ADMIN, Method::POST, uri, Some(body)).await;
        assert_eq!(s, expect, "{uri}: {body}");
        body
    }

    /// A draft of (account, signed amount, analytic account) lines; positive is debit.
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
                json!({ "account_id": self.accounts[*account], side: amount.trim_start_matches('-'),
                        "label": format!("Line {account}"),
                        "analytics": analytic.iter().collect::<Vec<_>>() })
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

    /// Capital, sales and costs over both years.
    async fn trade(&self) {
        let (y, before) = (self.year, self.year - 1);
        let day = |y: i32, md: &str| format!("{y}-{md}");
        self.book(
            "GEN",
            &day(before, "01-02"),
            &[("1000", "5000", None), ("3000", "-5000", None)],
        )
        .await;
        self.book(
            "SAL",
            &day(before, "02-10"),
            &[("1100", "800", None), ("4000", "-800", None)],
        )
        .await;
        self.book(
            "GEN",
            &day(before, "02-11"),
            &[("6000", "900", None), ("1000", "-900", None)],
        )
        .await;
        self.book(
            "SAL",
            &day(before, "12-10"),
            &[("1100", "50", None), ("4000", "-50", None)],
        )
        .await;
        self.book(
            "SAL",
            &day(y, "01-10"),
            &[("1100", "1000", None), ("4000", "-1000", None)],
        )
        .await;
        self.book(
            "GEN",
            &day(y, "01-10"),
            &[("5000", "600", None), ("1200", "-600", None)],
        )
        .await;
        self.book(
            "SAL",
            &day(y, "02-05"),
            &[("1100", "300", None), ("4100", "-300", None)],
        )
        .await;
        self.book(
            "GEN",
            &day(y, "02-06"),
            &[("6000", "120", None), ("1000", "-120", None)],
        )
        .await;
        self.book(
            "GEN",
            &day(y, "03-06"),
            &[("1000", "15", None), ("4950", "-15", None)],
        )
        .await;
    }

    async fn statement(&self, kind: &str, more: &str) -> Value {
        self.get(&format!(
            "/accounting/reports/statement?kind={kind}&fiscal_year_id={}{more}",
            self.year_id
        ))
        .await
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
}

fn line<'a>(statement: &'a Value, code: &str) -> &'a Value {
    let mut lines = statement["lines"].as_array().unwrap().iter();
    lines
        .find(|l| l["code"] == code)
        .unwrap_or_else(|| panic!("no line {code}: {statement}"))
}

fn amounts(line: &Value) -> Vec<Decimal> {
    line["amounts"]
        .as_array()
        .unwrap()
        .iter()
        .map(dec)
        .collect()
}

fn ds(values: &[&str]) -> Vec<Decimal> {
    values.iter().map(|v| d(v)).collect()
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_profit_and_loss_account_compares_periods(db: PgPool) {
    let b = Books::new(db).await;
    b.trade().await;

    let s = b.statement("profit_loss", "&to_period=2").await;
    assert_eq!(amounts(line(&s, "revenue")), ds(&["1300"]));
    assert_eq!(amounts(line(&s, "cost_of_sales")), ds(&["600"]));
    assert_eq!(amounts(line(&s, "gross_margin")), ds(&["700"]));
    assert_eq!(amounts(line(&s, "other_costs")), ds(&["120"]));
    assert_eq!(amounts(line(&s, "result")), ds(&["580"]));
    assert_eq!(dec(&s["result"][0]), d("580"));
    assert!(s["unassigned"].as_array().unwrap().is_empty());
    let codes: Vec<&str> = line(&s, "revenue")["accounts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|a| a["code"].as_str().unwrap())
        .collect();
    assert_eq!(codes, ["4000", "4100"]);

    let s = b
        .statement("profit_loss", "&to_period=2&compare=previous_year")
        .await;
    assert_eq!(amounts(line(&s, "revenue")), ds(&["1300", "800"]));
    assert_eq!(amounts(line(&s, "result")), ds(&["580", "-100"]));
    assert_eq!(
        s["columns"][1]["from_date"],
        format!("{}-01-01", b.year - 1)
    );

    // One month before January is December of the year before.
    let s = b
        .statement(
            "profit_loss",
            "&from_period=1&to_period=1&compare=previous_period",
        )
        .await;
    assert_eq!(amounts(line(&s, "revenue")), ds(&["1000", "50"]));

    let s = b
        .statement("profit_loss", "&to_period=3&compare=periods")
        .await;
    assert_eq!(
        amounts(line(&s, "result")),
        ds(&["400", "180", "15", "595"])
    );
    assert_eq!(s["columns"][3]["column_type"], "total");

    let s = b.statement("profit_loss", "&language=nl").await;
    assert_eq!(line(&s, "revenue")["label"], "Omzet");

    let base = format!("/accounting/reports/statement?fiscal_year_id={}", b.year_id);
    b.refused(&format!("{base}&kind=budget")).await;
    b.refused(&format!("{base}&kind=profit_loss&compare=budget"))
        .await;
    b.refused(&format!(
        "{base}&kind=balance_sheet&analytic_account_id={}",
        Uuid::nil()
    ))
    .await;
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_balance_sheet_balances_before_and_after_a_closing_entry(db: PgPool) {
    let b = Books::new(db).await;
    b.trade().await;
    let s = b
        .statement("balance_sheet", "&to_period=2&compare=previous_year")
        .await;
    assert_eq!(amounts(line(&s, "receivables")), ds(&["2150", "800"]));
    // Last year's sheet misses its December: the loss was 100 until February, 50 in the end.
    assert_eq!(amounts(line(&s, "result_year")), ds(&["580", "-100"]));
    assert_eq!(amounts(line(&s, "result_earlier")), ds(&["-50", "0"]));
    assert_eq!(amounts(line(&s, "total_assets")), ds(&["5530", "4900"]));
    assert_eq!(
        amounts(line(&s, "total_assets")),
        amounts(line(&s, "total_equity_and_liabilities"))
    );
    assert_eq!(amounts(line(&s, "assets")), ds(&[]));

    // The result of the year before is moved to equity by hand, in the closing journal.
    b.post(
        "/accounting/journals",
        json!({ "code": "CLO", "name": "Closing", "kind": "closing" }),
        StatusCode::CREATED,
    )
    .await;
    let journals = b.get("/accounting/journals").await;
    let closing = journals
        .as_array()
        .unwrap()
        .iter()
        .find(|j| j["code"] == "CLO")
        .unwrap();
    let mut b = b;
    b.journals
        .insert("CLO".into(), closing["id"].as_str().unwrap().into());
    b.book(
        "CLO",
        &format!("{}-12-31", b.year - 1),
        &[
            ("4000", "850", None),
            ("6000", "-900", None),
            ("3100", "50", None),
        ],
    )
    .await;
    let s = b.statement("balance_sheet", "&to_period=2").await;
    assert_eq!(amounts(line(&s, "result_earlier")), ds(&["0"]));
    assert_eq!(amounts(line(&s, "equity")), ds(&["4950"]));
    assert_eq!(
        amounts(line(&s, "total_equity_and_liabilities")),
        ds(&["5530"])
    );
    // The profit and loss account of that year still tells what happened.
    let s = b.statement("profit_loss", "&compare=previous_year").await;
    assert_eq!(amounts(line(&s, "revenue")), ds(&["1300", "850"]));
    assert_eq!(amounts(line(&s, "result")), ds(&["595", "-50"]));
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_cash_flow_statement_explains_the_change_in_cash(db: PgPool) {
    let b = Books::new(db).await;
    b.trade().await;
    let day = |md: &str| format!("{}-{md}", b.year);
    // Balances brought in from another program are no cash flow: they are there at the start.
    b.book(
        "OPN",
        &day("01-01"),
        &[("1000", "200", None), ("2300", "-200", None)],
    )
    .await;
    b.book(
        "GEN",
        &day("03-15"),
        &[("6100", "60", None), ("1510", "-60", None)],
    )
    .await;
    b.book(
        "GEN",
        &day("03-16"),
        &[("1500", "500", None), ("2300", "-500", None)],
    )
    .await;
    // The result of last year goes to equity, which moves no cash either.
    b.book(
        "CLS",
        &format!("{}-12-31", b.year - 1),
        &[
            ("4000", "850", None),
            ("6000", "-900", None),
            ("3100", "50", None),
        ],
    )
    .await;
    let s = b.statement("cash_flow", "&compare=previous_year").await;
    for (code, expected) in [
        ("result", ["535", "-50"]),
        ("depreciation", ["60", "0"]),
        ("change_stock", ["600", "0"]),
        ("change_receivables", ["-1300", "-850"]),
        ("total_operating", ["-105", "-900"]),
        ("total_investing", ["-500", "0"]),
        ("change_loans", ["500", "0"]),
        ("change_equity", ["0", "5000"]),
        ("cash_change", ["-105", "4100"]),
        ("cash_opening", ["4300", "0"]),
        ("cash_closing", ["4195", "4100"]),
    ] {
        assert_eq!(amounts(line(&s, code)), ds(&expected), "{code}");
    }
    assert_eq!(s["unassigned"], json!([]));
    assert_eq!(line(&s, "cash_closing")["accounts"][0]["code"], "1000");

    // A column per month: each starts with what the one before left.
    let s = b
        .statement("cash_flow", "&compare=periods&to_period=3")
        .await;
    assert_eq!(
        amounts(line(&s, "cash_opening")),
        ds(&["4300", "4300", "4180", "4300"])
    );
    assert_eq!(
        amounts(line(&s, "cash_closing")),
        ds(&["4300", "4180", "4195", "4195"])
    );
    let rows = b.csv("cash_flow", "&language=en&lines_only=true").await;
    assert_eq!(rows.last().unwrap()[1..], ["Cash at the end", "4195"]);

    b.refused(&format!(
        "/accounting/reports/statement?kind=cash_flow&dimension_id={}",
        Uuid::nil()
    ))
    .await;
    // A layout says which accounts are cash.
    let layout = |lines: Value| json!({ "kind": "cash_flow", "name": "Short", "lines": lines });
    let result = json!({ "code": "result", "label": "Result", "line_type": "result_year",
                         "sign": "credit" });
    let rest = json!({ "code": "rest", "label": "All else", "line_type": "accounts",
                       "sign": "credit", "accounts": [{ "rest": true }] });
    let opening = json!({ "code": "from", "label": "Start", "line_type": "cash_opening",
                          "accounts": [{ "subkind": "bank" }] });
    let closing = json!({ "code": "to", "label": "End", "line_type": "cash_closing" });
    b.post(
        "/accounting/report-layouts",
        layout(json!([result, rest, opening])),
        StatusCode::UNPROCESSABLE_ENTITY,
    )
    .await;
    let made = b
        .post(
            "/accounting/report-layouts",
            layout(json!([result, rest, opening, closing])),
            StatusCode::CREATED,
        )
        .await;
    let s = b
        .statement(
            "cash_flow",
            &format!("&layout_id={}", made["id"].as_str().unwrap()),
        )
        .await;
    assert_eq!(amounts(line(&s, "rest")), ds(&["-640"]));
    assert_eq!(amounts(line(&s, "to")), ds(&["4195"]));
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn posted_lines_are_in_the_report_builder(db: PgPool) {
    let b = Books::new(db).await;
    b.trade().await;
    // A draft does not count.
    b.draft(
        "SAL",
        &format!("{}-03-01", b.year),
        &[("1100", "999", None), ("4000", "-999", None)],
    )
    .await;
    let definition = json!({
        "object": "ledger_line",
        "columns": [{ "field": "ledger_line.credit", "summary": "sum" },
                    { "field": "ledger_line.records", "summary": "count" }],
        "group_by": [{ "field": "ledger_line.account_code" }],
        "filters": [{ "field": "ledger_line.journal", "op": "eq", "value": "SAL" },
                    { "field": "ledger_line.account_kind", "op": "eq", "value": "income" }],
        "sort": [{ "column": "ledger_line.account_code", "dir": "asc" }],
    });
    let run = |user: &'static str| {
        b.req(
            user,
            Method::POST,
            "/custom-reports/run",
            Some(json!({ "definition": definition })),
        )
    };
    let (status, r) = run(ADMIN).await;
    assert_eq!(status, StatusCode::OK, "{r}");
    let rows: Vec<(String, Decimal)> = r["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|x| (x[0].as_str().unwrap().into(), d(&x[1].to_string())))
        .collect();
    assert_eq!(
        rows,
        [("4000".into(), d("1850")), ("4100".into(), d("300"))]
    );
    assert_eq!(run(SALES).await.0, StatusCode::FORBIDDEN);
    // Every field can be read, for a company with nothing booked too.
    let catalog = b.get("/custom-reports/catalog").await;
    let object = catalog["objects"]
        .as_array()
        .unwrap()
        .iter()
        .find(|o| o["name"] == "ledger_line")
        .unwrap();
    let columns: Vec<Value> = object["fields"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|f| f["name"] != "ledger_line.records")
        .map(|f| json!({ "field": f["name"] }))
        .collect();
    let all = json!({ "definition": { "object": "ledger_line", "columns": columns } });
    let (status, r) = b
        .req(
            ADMIN,
            Method::POST,
            "/custom-reports/run",
            Some(all.clone()),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{r}");
    assert_eq!(r["total"], 18);
    let (status, r) = as_company_b(&b, Method::POST, "/custom-reports/run".into(), Some(all)).await;
    assert_eq!((status, &r["total"]), (StatusCode::OK, &json!(0)));
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_profit_and_loss_account_splits_by_a_dimension(db: PgPool) {
    let b = Books::new(db).await;
    let dims = b.get("/accounting/analytic-dimensions").await;
    let cc = dims
        .as_array()
        .unwrap()
        .iter()
        .find(|x| x["code"] == "cost_centre")
        .unwrap()["id"]
        .clone();
    let mut values = Vec::new();
    // The first code would be a formula in a spreadsheet.
    for code in ["=ADM", "OPS", "OLD"] {
        let v = b
            .post(
                "/accounting/analytic-accounts",
                json!({ "dimension_id": cc, "code": code, "name": code }),
                StatusCode::CREATED,
            )
            .await;
        values.push(v["id"].as_str().unwrap().to_string());
    }
    let day = format!("{}-04-01", b.year);
    b.book(
        "GEN",
        &day,
        &[
            ("6000", "70", Some(&values[0])),
            ("6000", "30", Some(&values[1])),
            ("6000", "5", None),
            ("1000", "-105", None),
        ],
    )
    .await;
    let s = b
        .statement(
            "profit_loss",
            &format!("&dimension_id={}", cc.as_str().unwrap()),
        )
        .await;
    // A value without bookings has no column.
    let kinds: Vec<&str> = s["columns"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["column_type"].as_str().unwrap())
        .collect();
    assert_eq!(kinds, ["analytic", "analytic", "without_analytic", "total"]);
    assert_eq!(s["columns"][0]["analytic_name"], "=ADM =ADM");
    assert_eq!(
        amounts(line(&s, "other_costs")),
        ds(&["70", "30", "5", "105"])
    );

    let s = b
        .statement(
            "profit_loss",
            &format!("&analytic_account_id={}", values[1]),
        )
        .await;
    assert_eq!(amounts(line(&s, "result")), ds(&["-30"]));

    let split = format!("&dimension_id={}", cc.as_str().unwrap());
    let headings = b.csv("profit_loss", &split).await.remove(0);
    assert_eq!(headings[2..4], ["'=ADM =ADM", "OPS OPS"]);
    // A file has no subtitle, so the headings say which value its amounts are of.
    let one = format!("&analytic_account_id={}", values[1]);
    let headings = b.csv("profit_loss", &one).await.remove(0);
    assert!(headings[2].ends_with(" (OPS OPS)"), "{headings:?}");
    assert_eq!(headings[..2], ["Rekening", "Naam"]);
    let (status, _) = b
        .req(
            ADMIN,
            Method::GET,
            &format!("/accounting/reports/statement?kind=profit_loss&fiscal_year_id={}&analytic_account_id={}", b.year_id, Uuid::nil()),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_company_can_have_its_own_layout(db: PgPool) {
    let b = Books::new(db).await;
    b.trade().await;
    let all = b.get("/accounting/report-layouts").await;
    assert_eq!(all.as_array().unwrap().len(), 3);
    assert!(all
        .as_array()
        .unwrap()
        .iter()
        .all(|l| l["id"].is_null() && l["is_default"] == true));

    let body = json!({ "kind": "profit_loss", "name": "Short", "is_default": true, "lines": [
        { "code": "services", "label": "Services", "label_translations": { "nl": "Diensten" },
          "line_type": "accounts", "sign": "credit", "accounts": [{ "from": "41", "to": "41" }] },
        { "code": "sum", "label": "Sum", "line_type": "total", "sign": "credit", "add": ["services"] },
    ] });
    let made = b
        .post(
            "/accounting/report-layouts",
            body.clone(),
            StatusCode::CREATED,
        )
        .await;
    let id = made["id"].as_str().unwrap();
    // The default is used without asking, and what it leaves out is said.
    let s = b.statement("profit_loss", "").await;
    assert_eq!(s["layout_name"], "Short");
    assert_eq!(amounts(line(&s, "sum")), ds(&["300"]));
    let left: Vec<&str> = s["unassigned"]
        .as_array()
        .unwrap()
        .iter()
        .map(|a| a["code"].as_str().unwrap())
        .collect();
    assert_eq!(left, ["4000", "4950", "5000", "6000"]);
    assert_eq!(dec(&s["result"][0]), d("595"));
    // It is no layout for a balance sheet.
    b.refused(&format!(
        "/accounting/reports/statement?kind=balance_sheet&layout_id={id}"
    ))
    .await;

    b.post(
        "/accounting/report-layouts",
        body.clone(),
        StatusCode::CONFLICT,
    )
    .await;
    let mut second = body.clone();
    second["name"] = json!("Second");
    b.post("/accounting/report-layouts", second, StatusCode::CREATED)
        .await;
    let all = b.get("/accounting/report-layouts").await;
    let defaults: Vec<&str> = all
        .as_array()
        .unwrap()
        .iter()
        .filter(|l| l["kind"] == "profit_loss" && l["is_default"] == true)
        .map(|l| l["name"].as_str().unwrap())
        .collect();
    assert_eq!(defaults, ["Second"]);

    let mut bad = body.clone();
    bad["name"] = json!("Bad");
    bad["lines"][1]["add"] = json!(["nothing"]);
    b.post(
        "/accounting/report-layouts",
        bad,
        StatusCode::UNPROCESSABLE_ENTITY,
    )
    .await;

    // The change of the default made a new version.
    let uri = format!("/accounting/report-layouts/{id}");
    let mut change = body.clone();
    change["version"] = made["version"].clone();
    let (s, _) = b.req(ADMIN, Method::PUT, &uri, Some(change.clone())).await;
    assert_eq!(s, StatusCode::CONFLICT);
    change["version"] = json!(made["version"].as_i64().unwrap() + 1);
    change["name"] = json!("Renamed");
    let (s, changed) = b.req(ADMIN, Method::PUT, &uri, Some(change)).await;
    assert_eq!(s, StatusCode::OK, "{changed}");
    assert_eq!(
        (&changed["name"], &changed["is_default"]),
        (&json!("Renamed"), &json!(true))
    );

    for (method, uri, body) in [
        (Method::GET, "/accounting/report-layouts", None),
        (Method::POST, "/accounting/report-layouts", Some(body)),
        (Method::DELETE, uri.as_str(), None),
    ] {
        let (s, _) = b.req(SALES, method, uri, body).await;
        assert_eq!(s, StatusCode::FORBIDDEN);
    }
    // Two deletions wait for a change that is not committed yet: one deletes the layout as
    // changed, the other finds nothing.
    let mut change = b.db.begin().await.unwrap();
    sqlx::query("UPDATE accounting.report_layouts SET name = 'Last' WHERE id::text = $1")
        .bind(id)
        .execute(&mut *change)
        .await
        .unwrap();
    let commit = async {
        let waiting = "SELECT count(*) FROM pg_stat_activity
                        WHERE datname = current_database() AND wait_event_type = 'Lock'";
        for _ in 0..200 {
            let n: i64 = sqlx::query_scalar(waiting).fetch_one(&b.db).await.unwrap();
            if n == 2 {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(25)).await;
        }
        change.commit().await.unwrap();
    };
    let ((one, _), (two, _), ()) = tokio::join!(
        b.req(ADMIN, Method::DELETE, &uri, None),
        b.req(ADMIN, Method::DELETE, &uri, None),
        commit
    );
    let mut statuses = [one, two];
    statuses.sort();
    assert_eq!(statuses, [StatusCode::NO_CONTENT, StatusCode::NOT_FOUND]);
    let deleted: Value = sqlx::query_scalar(
        "SELECT data FROM audit.events WHERE entity_id::text = $1 AND action = 'deleted'",
    )
    .bind(id)
    .fetch_one(&b.db)
    .await
    .unwrap();
    assert_eq!(deleted["name"], "Last");
    assert_eq!(
        b.statement("profit_loss", "").await["layout_name"],
        "Generic"
    );
    let audited: Vec<String> = sqlx::query_scalar(
        "SELECT action FROM audit.events WHERE entity = 'report_layout' AND entity_id::text = $1 ORDER BY id",
    )
    .bind(id)
    .fetch_all(&b.db)
    .await
    .unwrap();
    // Losing its place as the default to the second one is in its history too.
    assert_eq!(audited, ["created", "updated", "updated", "deleted"]);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn vat_is_added_up_by_grid(db: PgPool) {
    let b = Books::new(db).await;
    let y = b.year;
    let invoice = b
        .draft(
            "SAL",
            &format!("{y}-01-15"),
            &[
                ("1100", "121", None),
                ("4000", "-100", None),
                ("2100", "-21", None),
            ],
        )
        .await;
    let credit = b
        .draft(
            "SAL",
            &format!("{y}-02-15"),
            &[
                ("4000", "10", None),
                ("2100", "2.10", None),
                ("1100", "-12.10", None),
            ],
        )
        .await;
    // What the posting of invoices does with the tags of the VAT mappings.
    for (entry, account, tags) in [
        (&invoice, "4000", vec!["03", "SUM"]),
        (&invoice, "2100", vec!["54"]),
        (&credit, "4000", vec!["49"]),
        (&credit, "2100", vec!["64"]),
    ] {
        sqlx::query("UPDATE accounting.journal_lines SET tax_tags = $3, tax_code = 'S21' WHERE entry_id = $1::uuid AND account_id = $2::uuid")
            .bind(entry)
            .bind(&b.accounts[account])
            .bind(tags)
            .execute(&b.db)
            .await
            .unwrap();
        // Not posted yet, so not in the report.
    }
    let uri = format!("/accounting/reports/vat?fiscal_year_id={}", b.year_id);
    assert!(b.get(&uri).await["grids"].as_array().unwrap().is_empty());
    for e in [&invoice, &credit] {
        b.post(
            &format!("/accounting/entries/{e}/post"),
            json!({}),
            StatusCode::OK,
        )
        .await;
    }
    b.book(
        "BNK",
        &format!("{y}-02-20"),
        &[("2100", "18.90", None), ("1000", "-18.90", None)],
    )
    .await;

    let r = b.get(&uri).await;
    let grids: Vec<(&str, Decimal)> = r["grids"]
        .as_array()
        .unwrap()
        .iter()
        .map(|g| (g["tag"].as_str().unwrap(), dec(&g["balance"])))
        .collect();
    assert_eq!(
        grids,
        [
            ("03", d("-100")),
            ("49", d("10")),
            ("54", d("-21")),
            ("64", d("2.10")),
            ("SUM", d("-100"))
        ]
    );
    let untagged = r["untagged"].as_array().unwrap();
    assert_eq!(untagged.len(), 1);
    assert_eq!(
        (untagged[0]["code"].as_str(), dec(&untagged[0]["balance"])),
        (Some("2100"), d("18.90"))
    );
    let january = b.get(&format!("{uri}&to_period=1")).await;
    assert_eq!(january["grids"].as_array().unwrap().len(), 3);

    let lines = format!("/accounting/reports/vat/lines?fiscal_year_id={}", b.year_id);
    let of_grid = b.get(&format!("{lines}&tag=54")).await;
    assert_eq!(of_grid["lines"].as_array().unwrap().len(), 1);
    assert_eq!(of_grid["lines"][0]["entry_id"], json!(invoice));
    assert_eq!(of_grid["lines"][0]["tax_code"], "S21");
    let without = b
        .get(&format!(
            "{lines}&account_id={}",
            untagged[0]["account_id"].as_str().unwrap()
        ))
        .await;
    assert_eq!(dec(&without["lines"][0]["debit"]), d("18.90"));
    b.refused(&lines).await;

    let rows = b.csv("vat", "&language=en").await;
    assert_eq!(rows[0], ["Grid", "Name", "Debit", "Credit", "Balance"]);
    assert_eq!(rows[1], ["03", "", "0", "100", "-100"]);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_reports_are_files(db: PgPool) {
    let b = Books::new(db).await;
    b.trade().await;

    let ledger = b
        .csv(
            "general_ledger",
            "&from_period=2&to_period=2&from_account=10&to_account=11&language=en",
        )
        .await;
    let of = |code: &str| -> Vec<&Vec<String>> { ledger.iter().filter(|r| r[0] == code).collect() };
    // 1000 opens with what the first month and the year before left.
    let bank = of("1000");
    assert_eq!(bank.len(), 3, "{ledger:?}");
    assert_eq!(bank[0][8], "4100");
    assert_eq!(
        (
            bank[1][5].as_str(),
            bank[1][7].as_str(),
            bank[1][8].as_str()
        ),
        ("Line 1000", "120", "3980")
    );
    assert_eq!(bank[2][8], "3980");
    assert_eq!(of("1100").last().unwrap()[8], "2150");
    assert!(of("1200").is_empty() && of("4100").is_empty());

    let journals = b
        .csv("journals", &format!("&journal_id={}", b.journals["SAL"]))
        .await;
    let total = journals.last().unwrap();
    assert_eq!((total[7].as_str(), total[8].as_str()), ("1300", "1300"));

    let trial = b.csv("trial_balance", "").await;
    let total = trial.last().unwrap();
    assert_eq!((total[2].as_str(), total[5].as_str()), ("0", "0"));
    assert_eq!(total[3], total[4]);

    let with = b.csv("profit_loss", "&language=nl").await;
    let without = b.csv("profit_loss", "&language=nl&lines_only=true").await;
    let ledger_result = with.last().unwrap();
    assert_eq!(ledger_result[1..], ["Resultaat in de boekhouding", "595"]);
    assert_eq!(with[0][..2], ["Rekening", "Naam"]);
    assert!(with.iter().any(|r| r[0] == "4000"));
    assert!(without
        .iter()
        .all(|r| r[0] == "Rekening" || r[0].is_empty()));

    let export = |report: &str, format: &str| {
        format!(
            "/accounting/reports/{report}/export?format={format}&fiscal_year_id={}",
            b.year_id
        )
    };
    let reports = [
        "trial_balance",
        "profit_loss",
        "balance_sheet",
        "cash_flow",
        "vat",
        "general_ledger",
        "journals",
        "fixed_assets",
    ];
    for report in reports {
        let (kind, bytes) = b.file(&export(report, "xlsx")).await;
        assert!(
            kind.contains("spreadsheetml") && bytes.starts_with(b"PK"),
            "{report}"
        );
        if typst_available() {
            let (kind, bytes) = b.file(&export(report, "pdf")).await;
            assert_eq!(kind, "application/pdf");
            assert!(bytes.starts_with(b"%PDF"), "{report}");
        }
    }
    let (s, _) = b
        .req(ADMIN, Method::GET, &export("forecast", "csv"), None)
        .await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_reports_stay_inside_the_company_and_need_the_permission(db: PgPool) {
    let b = Books::new(db).await;
    b.trade().await;
    let layout = b
        .post(
            "/accounting/report-layouts",
            json!({ "kind": "profit_loss", "name": "Ours", "lines": [
                { "code": "all", "label": "All", "line_type": "accounts", "sign": "credit",
                  "accounts": [{ "kind": "income" }] }] }),
            StatusCode::CREATED,
        )
        .await;
    let id = layout["id"].as_str().unwrap().to_string();
    for uri in [
        "/accounting/reports/statement?kind=profit_loss",
        "/accounting/reports/vat",
        "/accounting/reports/vat/lines?tag=54",
        "/accounting/reports/journals/export?format=csv",
    ] {
        let (s, _) = b.req(SALES, Method::GET, uri, None).await;
        assert_eq!(s, StatusCode::FORBIDDEN, "{uri}");
    }

    let as_b =
        |method: Method, uri: String, body: Option<Value>| as_company_b(&b, method, uri, body);
    let (s, _) = as_b(Method::POST, "/accounting/setup".into(), Some(json!({}))).await;
    assert_eq!(s, StatusCode::OK);
    let (s, r) = as_b(
        Method::GET,
        "/accounting/reports/statement?kind=profit_loss".into(),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{r}");
    assert_eq!(amounts(line(&r, "result")), ds(&["0"]));
    let year = format!("fiscal_year_id={}", b.year_id);
    for uri in [
        format!("/accounting/reports/statement?kind=profit_loss&{year}"),
        format!("/accounting/reports/statement?kind=profit_loss&layout_id={id}"),
        format!("/accounting/reports/vat?{year}"),
    ] {
        let (s, _) = as_b(Method::GET, uri.clone(), None).await;
        assert_eq!(s, StatusCode::NOT_FOUND, "{uri}");
    }
    let (s, _) = as_b(
        Method::DELETE,
        format!("/accounting/report-layouts/{id}"),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    let (_, all) = as_b(Method::GET, "/accounting/report-layouts".into(), None).await;
    assert_eq!(all.as_array().unwrap().len(), 3);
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
