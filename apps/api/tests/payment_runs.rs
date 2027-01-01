//! Payment runs (ADR 0135, decision 14): supplier bank accounts confirmed by a second person,
//! runs that pay approved invoices less credit notes with one SEPA credit transfer file, and the
//! bank statement line of the batch that executes them.

mod common;

use axum::http::{Method, StatusCode};
use common::{call, raw, setup, setup_test_environment, Who};
use serde_json::{json, Value};
use sqlx::PgPool;
use uuid::Uuid;

const ADMIN: &str = "admin@example.com";
const ACCOUNTANT: &str = "accountant@example.com";
const STORES: &str = "stores@example.com";
const COMPANY: &str = "00000000-0000-7000-8000-000000000001";
const FRAME: &str = "00000000-0000-7000-8000-000000000307"; // 21% VAT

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

struct Env {
    app: axum::Router,
    db: PgPool,
    main: String,
    bank_account: String,
}

impl Env {
    /// A company with automatic posting, a warehouse, a bank account and two more users: a
    /// warehouse clerk and an accountant (the second person).
    async fn new(db: PgPool, live: bool) -> Env {
        let app = if live {
            setup(db.clone()).await
        } else {
            setup_test_environment(db.clone()).await
        };
        for (email, role) in [(STORES, "warehouse"), (ACCOUNTANT, "accountant")] {
            let uid = Uuid::now_v7();
            sqlx::query("INSERT INTO core.users (id, email, display_name) VALUES ($1, $2, $2)")
                .bind(uid)
                .bind(email)
                .execute(&db)
                .await
                .unwrap();
            sqlx::query(
                "INSERT INTO core.user_companies (user_id, company_id, roles, is_default)
                 VALUES ($1, $2::uuid, ARRAY[$3], true)",
            )
            .bind(uid)
            .bind(COMPANY)
            .bind(role)
            .execute(&db)
            .await
            .unwrap();
        }
        let (s, w) = post(
            &app,
            ADMIN,
            "/inventory/warehouses",
            json!({ "code": "WH1", "name": "Main warehouse" }),
        )
        .await;
        assert_eq!(s, StatusCode::CREATED, "{w}");
        let (s, done) = post(&app, ADMIN, "/accounting/setup", json!({})).await;
        assert_eq!(s, StatusCode::OK, "{done}");
        let (s, on) = put(
            &app,
            ADMIN,
            "/accounting/settings",
            json!({ "mode": "export", "automatic_posting": true }),
        )
        .await;
        assert_eq!(s, StatusCode::OK, "{on}");
        let journal: Uuid = sqlx::query_scalar(
            "SELECT id FROM accounting.journals WHERE company_id = $1::uuid AND code = 'BNK'",
        )
        .bind(COMPANY)
        .fetch_one(&db)
        .await
        .unwrap();
        let (s, bank) = post(
            &app,
            ADMIN,
            "/accounting/bank-accounts",
            json!({ "journal_id": journal, "iban": "BE68539007547034", "name": "Main" }),
        )
        .await;
        assert_eq!(s, StatusCode::CREATED, "{bank}");
        Env {
            app,
            db,
            main: w["locations"][0]["id"].as_str().unwrap().into(),
            bank_account: id(&bank),
        }
    }

    /// A supplier with an approved order of `quantity` frames at `price`, received.
    async fn received_order(&self, code: &str, quantity: &str, price: &str) -> (String, Value) {
        let (s, supplier) = post(
            &self.app,
            ADMIN,
            "/suppliers",
            json!({ "name": format!("Supplier {code}"), "code": code, "country": "be",
                    "currency": "EUR" }),
        )
        .await;
        assert_eq!(s, StatusCode::CREATED, "{supplier}");
        let po = self.order(&id(&supplier), quantity, price).await;
        (id(&supplier), po)
    }

    /// An approved order of the supplier, received.
    async fn order(&self, supplier: &str, quantity: &str, price: &str) -> Value {
        let (s, po) = post(
            &self.app,
            ADMIN,
            "/purchase-orders",
            json!({ "supplier_id": supplier, "lines": [
                { "product_id": FRAME, "quantity": quantity, "unit_price": price,
                  "vat_rate": "21" }] }),
        )
        .await;
        assert_eq!(s, StatusCode::CREATED, "{po}");
        let (s, po) = post(
            &self.app,
            ADMIN,
            &format!("/purchase-orders/{}/approve", id(&po)),
            json!({}),
        )
        .await;
        assert_eq!(s, StatusCode::OK, "{po}");
        let warehouse: Uuid =
            sqlx::query_scalar("SELECT warehouse_id FROM inventory.locations WHERE id = $1::uuid")
                .bind(&self.main)
                .fetch_one(&self.db)
                .await
                .unwrap();
        let (s, gr) = post(
            &self.app,
            STORES,
            &format!("/purchase-orders/{}/receipts", id(&po)),
            json!({ "id": Uuid::now_v7(), "warehouse_id": warehouse, "location_id": self.main,
                    "lines": [{ "po_line_id": po["lines"][0]["id"], "quantity": quantity }] }),
        )
        .await;
        assert_eq!(s, StatusCode::CREATED, "{gr}");
        po
    }

    /// Invoices the whole order, due today, and approves it.
    async fn approved_invoice(&self, po: &Value, number: &str, reference: &str) -> Value {
        let line = &po["lines"][0];
        let (s, inv) = post(
            &self.app,
            ADMIN,
            "/supplier-invoices",
            json!({ "purchase_order_id": id(po), "invoice_number": number,
                    "invoice_date": tradocraft_core::today(),
                    "due_date": tradocraft_core::today(),
                    "remittance_reference": reference,
                    "lines": [{ "purchase_order_line_id": line["id"],
                                "quantity": line["quantity"], "unit_price": line["unit_price"],
                                "vat_rate": "21" }] }),
        )
        .await;
        assert_eq!(s, StatusCode::CREATED, "{inv}");
        let (s, approved) = post(
            &self.app,
            ADMIN,
            &format!("/supplier-invoices/{}/approve", id(&inv)),
            json!({ "override_reason": "agreed" }),
        )
        .await;
        assert_eq!(s, StatusCode::OK, "{approved}");
        approved
    }

    async fn invoice(&self, id: &str) -> Value {
        let (s, inv) = get(&self.app, ADMIN, &format!("/supplier-invoices/{id}")).await;
        assert_eq!(s, StatusCode::OK, "{inv}");
        inv
    }

    /// Sets a supplier's account as the admin and confirms it as the accountant.
    async fn confirmed_account(&self, supplier: &str, iban: &str) {
        let (s, a) = put(
            &self.app,
            ADMIN,
            &format!("/finance/suppliers/{supplier}/bank-account"),
            json!({ "iban": iban }),
        )
        .await;
        assert_eq!(s, StatusCode::OK, "{a}");
        let (s, a) = post(
            &self.app,
            ACCOUNTANT,
            &format!("/finance/suppliers/{supplier}/bank-account/confirm"),
            json!({ "iban": iban }),
        )
        .await;
        assert_eq!(s, StatusCode::OK, "{a}");
    }

    async fn new_run(&self) -> (StatusCode, Value) {
        let today = tradocraft_core::today();
        post(
            &self.app,
            ADMIN,
            "/finance/payment-runs",
            json!({ "bank_account_id": self.bank_account, "due_by": today,
                    "execution_date": today }),
        )
        .await
    }
}

/// A CAMT.053 statement of the bank account with one batch of `amount` paid out, booked today,
/// that names `batch` as its payment information id.
fn statement(batch: &str, amount: &str) -> String {
    let day = tradocraft_core::today();
    let opening: rust_decimal::Decimal = "1000.00".parse().unwrap();
    let closing = opening - amount.parse::<rust_decimal::Decimal>().unwrap();
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<Document xmlns="urn:iso:std:iso:20022:tech:xsd:camt.053.001.02">
 <BkToCstmrStmt><GrpHdr><MsgId>M</MsgId><CreDtTm>{day}T06:00:00</CreDtTm></GrpHdr>
  <Stmt><Id>2027-100</Id>
   <Acct><Id><IBAN>BE68539007547034</IBAN></Id><Ccy>EUR</Ccy></Acct>
   <Bal><Tp><CdOrPrtry><Cd>OPBD</Cd></CdOrPrtry></Tp><Amt Ccy="EUR">{opening}</Amt>
    <CdtDbtInd>CRDT</CdtDbtInd><Dt><Dt>{day}</Dt></Dt></Bal>
   <Bal><Tp><CdOrPrtry><Cd>CLBD</Cd></CdOrPrtry></Tp><Amt Ccy="EUR">{closing}</Amt>
    <CdtDbtInd>CRDT</CdtDbtInd><Dt><Dt>{day}</Dt></Dt></Bal>
   <Ntry><Amt Ccy="EUR">{amount}</Amt><CdtDbtInd>DBIT</CdtDbtInd><Sts><Cd>BOOK</Cd></Sts>
    <BookgDt><Dt>{day}</Dt></BookgDt>
    <NtryDtls><Btch><PmtInfId>{batch}</PmtInfId><NbOfTxs>2</NbOfTxs></Btch>
     <TxDtls><Refs><EndToEndId>{batch}-1</EndToEndId></Refs></TxDtls>
     <TxDtls><Refs><EndToEndId>{batch}-2</EndToEndId></Refs></TxDtls></NtryDtls></Ntry>
  </Stmt>
 </BkToCstmrStmt>
</Document>"#
    )
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn supplier_bank_accounts_need_a_second_person(db: PgPool) {
    let e = Env::new(db, false).await;
    let (supplier, _) = e.received_order("SB1", "1", "10").await;
    let uri = format!("/finance/suppliers/{supplier}/bank-account");
    let (s, refused) = put(&e.app, ADMIN, &uri, json!({ "iban": "BE68539007547035" })).await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{refused}");
    let (s, a) = put(
        &e.app,
        ADMIN,
        &uri,
        json!({ "iban": "be71 0961 2345 6769", "bic": "gkccbebb" }),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{a}");
    assert_eq!(a["iban"], "BE71096123456769");
    assert_eq!(a["bic"], "GKCCBEBB");
    assert_eq!(a["confirmed_by"], Value::Null);
    let (_, waiting) = get(
        &e.app,
        ADMIN,
        "/finance/supplier-bank-accounts?unconfirmed=true",
    )
    .await;
    assert_eq!(waiting.as_array().unwrap().len(), 1, "{waiting}");

    // Who entered it cannot confirm it; the accountant can, for the account they saw.
    let confirm = format!("{uri}/confirm");
    let body = json!({ "iban": "BE71096123456769", "bic": "GKCCBEBB" });
    let (s, refused) = post(&e.app, ADMIN, &confirm, body.clone()).await;
    assert_eq!(s, StatusCode::FORBIDDEN, "{refused}");
    let (s, refused) = post(
        &e.app,
        ACCOUNTANT,
        &confirm,
        json!({ "iban": "BE68539007547034" }),
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT, "{refused}");
    let (s, a) = post(&e.app, ACCOUNTANT, &confirm, body.clone()).await;
    assert_eq!(s, StatusCode::OK, "{a}");
    assert!(a["confirmed_by"].is_string(), "{a}");

    // Saving the same account keeps the confirmation; a change waits for a new one.
    let (_, same) = put(
        &e.app,
        ADMIN,
        &uri,
        json!({ "iban": "BE71096123456769", "bic": "GKCCBEBB" }),
    )
    .await;
    assert!(same["confirmed_by"].is_string(), "{same}");
    let (_, changed) = put(&e.app, ADMIN, &uri, json!({ "iban": "BE68539007547034" })).await;
    assert_eq!(changed["confirmed_by"], Value::Null, "{changed}");
    // A holder changed after the account was looked at is not confirmed unseen.
    let (_, _) = put(
        &e.app,
        ADMIN,
        &uri,
        json!({ "iban": "BE68539007547034", "holder": "Someone Else" }),
    )
    .await;
    let seen = json!({ "iban": "BE68539007547034" });
    let (s, refused) = post(&e.app, ACCOUNTANT, &confirm, seen).await;
    assert_eq!(s, StatusCode::CONFLICT, "{refused}");
    // An account outside the euro payment area cannot be paid by a run.
    let (s, refused) = put(
        &e.app,
        ADMIN,
        &uri,
        json!({ "iban": "US64SVBKUS6S3300958879" }),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{refused}");

    // A company with one user lets that person confirm alone; only a second person may switch
    // that on.
    let (s, refused) = put(
        &e.app,
        STORES,
        "/finance/settings",
        json!({ "payments_one_person": true }),
    )
    .await;
    assert_eq!(s, StatusCode::FORBIDDEN, "{refused}");
    let (s, settings) = put(
        &e.app,
        ADMIN,
        "/finance/settings",
        json!({ "payments_one_person": true }),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{settings}");
    assert_eq!(settings["payments_one_person"], true);
    let (s, a) = post(
        &e.app,
        ADMIN,
        &confirm,
        json!({ "iban": "BE68539007547034", "holder": "Someone Else" }),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{a}");

    // The warehouse clerk cannot see or change bank accounts.
    let (s, _) = get(&e.app, STORES, &uri).await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    let audit: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM audit.events WHERE entity_id = $1::uuid
            AND action IN ('bank_account_changed', 'bank_account_confirmed')",
    )
    .bind(&supplier)
    .fetch_one(&e.db)
    .await
    .unwrap();
    // Saving the same account again changes nothing and records nothing.
    assert_eq!(audit, 5);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_run_pays_invoices_less_credit_notes_and_its_statement_line_executes_it(db: PgPool) {
    let e = Env::new(db, true).await;
    // Supplier A: 4 frames at 25 (121.00 with VAT), with a structured reference.
    let (a, po_a) = e.received_order("PA", "4", "25").await;
    let inv_a = e
        .approved_invoice(&po_a, "A-1", "+++090/9337/55493+++")
        .await;
    assert_eq!(inv_a["remittance_reference"], "+++090/9337/55493+++");
    // Supplier B: 2 frames at 50 (121.00), one credited (60.50).
    let (b, po_b) = e.received_order("PB", "2", "50").await;
    let inv_b = e.approved_invoice(&po_b, "B-1", "").await;
    let detail = e.invoice(&id(&inv_b)).await;
    let (s, note) = post(
        &e.app,
        ADMIN,
        &format!("/supplier-invoices/{}/credit-notes", id(&inv_b)),
        json!({ "invoice_number": "B-CN", "invoice_date": tradocraft_core::today(),
                "lines": [{ "credited_line_id": detail["lines"][0]["id"], "quantity": "1" }] }),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{note}");
    let (s, note) = post(
        &e.app,
        ADMIN,
        &format!("/supplier-invoices/{}/approve", id(&note)),
        json!({}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{note}");
    // A bad reference is refused.
    let (s, refused) = post(
        &e.app,
        ADMIN,
        "/supplier-invoices",
        json!({ "purchase_order_id": id(&po_a), "invoice_number": "A-2",
                "invoice_date": tradocraft_core::today(),
                "remittance_reference": "+++090/9337/55494+++" }),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{refused}");

    // The accounts a run can pay from, for those who prepare runs.
    let (s, accounts) = get(&e.app, ADMIN, "/finance/payment-runs/bank-accounts").await;
    assert_eq!(s, StatusCode::OK, "{accounts}");
    assert_eq!(accounts[0]["id"], e.bank_account.as_str(), "{accounts}");
    assert_eq!(accounts[0]["journal_code"], "BNK");
    let (s, _) = get(&e.app, STORES, "/finance/payment-runs/bank-accounts").await;
    assert_eq!(s, StatusCode::FORBIDDEN);

    // Without confirmed accounts there is nothing to pay.
    let (s, refused) = e.new_run().await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{refused}");
    assert!(
        refused["message"]
            .as_str()
            .unwrap_or_default()
            .contains("Supplier PA: no bank account"),
        "{refused}"
    );
    e.confirmed_account(&a, "BE71096123456769").await;
    e.confirmed_account(&b, "FR1420041010050500013M02606").await;

    let (s, created) = e.new_run().await;
    assert_eq!(s, StatusCode::CREATED, "{created}");
    let run = &created["run"];
    let run_id = id(run);
    let number = run["number"].as_str().unwrap().to_string();
    assert_eq!(run["status"], "draft");
    assert_eq!(run["total"], "181.50");
    let payments = run["payments"].as_array().unwrap();
    assert_eq!(payments.len(), 2);
    assert_eq!(payments[0]["supplier_name"], "Supplier PA");
    assert_eq!(payments[0]["amount"], "121.00");
    assert_eq!(payments[0]["structured"], "BBA");
    assert_eq!(payments[0]["remittance"], "090933755493");
    assert_eq!(payments[0]["end_to_end_id"], format!("{number}-1"));
    assert_eq!(payments[1]["amount"], "60.50");
    // The approved credit note was matched with its invoice: what is left of it is paid.
    assert_eq!(payments[1]["remittance"], "B-1");
    assert_eq!(payments[1]["items"].as_array().unwrap().len(), 1);

    // The invoices are in payment, in one run only, and cannot be disputed meanwhile.
    assert_eq!(e.invoice(&id(&inv_a)).await["payment_state"], "in_payment");
    let (_, listed) = get(
        &e.app,
        ADMIN,
        "/supplier-invoices?payment_state=in_payment&kind=invoice",
    )
    .await;
    assert_eq!(listed["total"], 2, "{listed}");
    let (_, open) = get(&e.app, ADMIN, "/supplier-invoices?payment_state=not_paid").await;
    assert_eq!(open["total"], 0, "{open}");
    let (s, refused) = post(
        &e.app,
        ADMIN,
        &format!("/supplier-invoices/{}/dispute", id(&inv_a)),
        json!({ "reason": "wrong" }),
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT, "{refused}");
    let (s, refused) = e.new_run().await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{refused}");

    // A second person approves, and the file is made once.
    let run_uri = format!("/finance/payment-runs/{run_id}");
    let (s, refused) = post(&e.app, ADMIN, &format!("{run_uri}/export"), json!({})).await;
    assert_eq!(s, StatusCode::CONFLICT, "{refused}");
    let (s, refused) = post(&e.app, ADMIN, &format!("{run_uri}/approve"), json!({})).await;
    assert_eq!(s, StatusCode::FORBIDDEN, "{refused}");
    let (s, approved) = post(&e.app, ACCOUNTANT, &format!("{run_uri}/approve"), json!({})).await;
    assert_eq!(s, StatusCode::OK, "{approved}");
    assert_eq!(approved["status"], "approved");
    let (s, exported) = post(&e.app, ADMIN, &format!("{run_uri}/export"), json!({})).await;
    assert_eq!(s, StatusCode::OK, "{exported}");
    assert_eq!(exported["status"], "exported");
    let file_uri = format!("/api/v1{run_uri}/file");
    let (s, headers, first) = raw(&e.app, Who::Staff(ADMIN), Method::GET, &file_uri, None).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(headers["content-type"], "application/xml");
    let (_, again) = post(&e.app, ADMIN, &format!("{run_uri}/export"), json!({})).await;
    assert_eq!(again["exported_at"], exported["exported_at"]);
    let (_, _, second) = raw(&e.app, Who::Staff(ADMIN), Method::GET, &file_uri, None).await;
    assert_eq!(first, second, "a second download gives the same bytes");
    // The file is indented; the checks read it without the indentation.
    let xml: String = String::from_utf8(first)
        .unwrap()
        .lines()
        .map(str::trim)
        .collect();
    assert!(xml.contains("<CtgyPurp><Cd>SUPP</Cd></CtgyPurp>"), "{xml}");
    assert!(xml.contains(&format!("<MsgId>{number}</MsgId>")), "{xml}");
    assert!(
        xml.contains("<NbOfTxs>2</NbOfTxs><CtrlSum>181.50</CtrlSum>"),
        "{xml}"
    );
    assert!(
        xml.contains("<DbtrAcct><Id><IBAN>BE68539007547034</IBAN>"),
        "{xml}"
    );
    assert!(
        xml.contains("<Issr>BBA</Issr></Tp><Ref>090933755493</Ref>"),
        "{xml}"
    );
    assert!(
        xml.contains("<IBAN>FR1420041010050500013M02606</IBAN>"),
        "{xml}"
    );
    let (s, _, _) = raw(&e.app, Who::Staff(STORES), Method::GET, &file_uri, None).await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    // Once exported, cancelling needs the confirmation that the file was not uploaded.
    let (s, refused) = post(&e.app, ADMIN, &format!("{run_uri}/cancel"), json!({})).await;
    assert_eq!(s, StatusCode::CONFLICT, "{refused}");

    // The statement line of the batch executes the run.
    let content = statement(&number, "181.50");
    let (s, _, bytes) = raw(
        &e.app,
        Who::Staff(ADMIN),
        Method::POST,
        "/api/v1/accounting/bank-statements?filename=s.xml",
        Some(("application/octet-stream", content.into_bytes())),
    )
    .await;
    let imported: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(s, StatusCode::CREATED, "{imported}");
    let statement_id = id(&imported[0]);
    let statement_uri = format!("/accounting/bank-statements/{statement_id}");
    let (_, detail) = get(&e.app, ADMIN, &statement_uri).await;
    let line = &detail["lines"][0];
    let line_id = id(line);
    let proposal = &line["proposal"];
    assert_eq!(proposal["reason"], "payment_run", "{detail}");
    assert_eq!(proposal["confidence"], "certain", "{detail}");
    assert_eq!(proposal["payment_run"]["id"], run_id.as_str(), "{detail}");
    assert_eq!(proposal["payment_run"]["payment_count"], 2, "{detail}");
    // The confirmation names the run that was looked at.
    let (s, confirmed) = post(
        &e.app,
        ADMIN,
        &format!("{statement_uri}/confirm"),
        json!({ "lines": [{ "id": line_id, "line_ids": [] }] }),
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT, "{confirmed}");
    let (s, confirmed) = post(
        &e.app,
        ADMIN,
        &format!("{statement_uri}/confirm"),
        json!({ "lines": [{ "id": line_id, "line_ids": [], "payment_run_id": run_id }] }),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{confirmed}");
    assert_eq!(confirmed["lines"][0]["status"], "booked", "{confirmed}");
    let (_, executed) = get(&e.app, ADMIN, &run_uri).await;
    assert_eq!(executed["status"], "executed", "{executed}");
    assert_eq!(executed["entry_id"], confirmed["lines"][0]["entry_id"]);
    for inv in [&inv_a, &inv_b] {
        let i = e.invoice(&id(inv)).await;
        assert_eq!(i["payment_state"], "paid", "{i}");
    }
    let note = e.invoice(&id(&note)).await;
    assert_eq!(note["payment_state"], "paid", "{note}");

    // It is on a statement, so it is undone there.
    let (s, refused) = post(
        &e.app,
        ADMIN,
        &format!("{run_uri}/undo-execution"),
        json!({}),
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT, "{refused}");
    assert!(message(&refused).contains("bank statement"), "{refused}");

    // Undoing the movement takes the run back to exported, and its invoices into payment.
    let (s, undone) = post(
        &e.app,
        ADMIN,
        &format!("/accounting/bank-lines/{line_id}/undo"),
        json!({ "entry_id": confirmed["lines"][0]["entry_id"] }),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{undone}");
    assert_eq!(undone["lines"][0]["status"], "open", "{undone}");
    let (_, back) = get(&e.app, ADMIN, &run_uri).await;
    assert_eq!(back["status"], "exported", "{back}");
    assert_eq!(e.invoice(&id(&inv_a)).await["payment_state"], "in_payment");
    // The file pays the invoice in full: it is not credited while it is in the run.
    let detail = e.invoice(&id(&inv_a)).await;
    let (s, early) = post(
        &e.app,
        ADMIN,
        &format!("/supplier-invoices/{}/credit-notes", id(&inv_a)),
        json!({ "invoice_number": "A-CN-0", "invoice_date": tradocraft_core::today(),
                "lines": [{ "credited_line_id": detail["lines"][0]["id"], "quantity": "1" }] }),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{early}");
    let (s, refused) = post(
        &e.app,
        ADMIN,
        &format!("/supplier-invoices/{}/approve", id(&early)),
        json!({}),
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT, "{refused}");

    // Booked by hand with the run, the movement executes it again; a run of another amount is
    // refused.
    let book = format!("/accounting/bank-lines/{line_id}/book");
    let (s, refused) = post(
        &e.app,
        ADMIN,
        &book,
        json!({ "payment_run_id": Uuid::now_v7() }),
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT, "{refused}");
    let (s, booked) = post(&e.app, ADMIN, &book, json!({ "payment_run_id": run_id })).await;
    assert_eq!(s, StatusCode::OK, "{booked}");
    assert_eq!(e.invoice(&id(&inv_a)).await["payment_state"], "paid");
    let (s, undone) = post(
        &e.app,
        ADMIN,
        &format!("/accounting/bank-lines/{line_id}/undo"),
        json!({ "entry_id": booked["lines"][0]["entry_id"] }),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{undone}");

    // Without statements, a person enters the date.
    let (s, executed) = post(
        &e.app,
        ADMIN,
        &format!("{run_uri}/execute"),
        json!({ "date": tradocraft_core::today() }),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{executed}");
    assert_eq!(executed["status"], "executed");
    assert_eq!(e.invoice(&id(&inv_a)).await["payment_state"], "paid");

    // A credit note of a paid invoice is netted with the supplier's next invoice.
    let detail = e.invoice(&id(&inv_a)).await;
    let (s, credit) = post(
        &e.app,
        ADMIN,
        &format!("/supplier-invoices/{}/credit-notes", id(&inv_a)),
        json!({ "invoice_number": "A-CN", "invoice_date": tradocraft_core::today(),
                "lines": [{ "credited_line_id": detail["lines"][0]["id"], "quantity": "1" }] }),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{credit}");
    let (s, credit) = post(
        &e.app,
        ADMIN,
        &format!("/supplier-invoices/{}/approve", id(&credit)),
        json!({}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{credit}");
    let po = e.order(&a, "2", "25").await;
    e.approved_invoice(&po, "A-2", "").await;
    let (s, created) = e.new_run().await;
    assert_eq!(s, StatusCode::CREATED, "{created}");
    let payment = &created["run"]["payments"][0];
    assert_eq!(payment["amount"], "30.25", "{created}");
    assert_eq!(payment["remittance"], "Invoices A-2 less credit notes A-CN");
    assert_eq!(payment["items"].as_array().unwrap().len(), 2);
    let run_id = id(&created["run"]);

    // Another company sees none of it.
    let other = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO core.companies (id, name, country_code, currency)
         VALUES ($1, 'Other BV', 'BE', 'EUR')",
    )
    .bind(other)
    .execute(&e.db)
    .await
    .unwrap();
    let uid = Uuid::now_v7();
    sqlx::query("INSERT INTO core.users (id, email, display_name) VALUES ($1, 'other@example.com', 'Other')")
        .bind(uid)
        .execute(&e.db)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO core.user_companies (user_id, company_id, roles, is_default)
         VALUES ($1, $2, '{accountant}', true)",
    )
    .bind(uid)
    .bind(other)
    .execute(&e.db)
    .await
    .unwrap();
    let outsider = "other@example.com";
    let (s, _) = get(&e.app, outsider, &format!("/finance/payment-runs/{run_id}")).await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    let (s, refused) = post(
        &e.app,
        outsider,
        &format!("/finance/payment-runs/{run_id}/approve"),
        json!({}),
    )
    .await;
    assert_eq!(s, StatusCode::NOT_FOUND, "{refused}");
    let (_, runs) = get(&e.app, outsider, "/finance/payment-runs").await;
    assert_eq!(runs.as_array().unwrap().len(), 0, "{runs}");
    let (s, _) = get(
        &e.app,
        outsider,
        &format!("/finance/suppliers/{a}/bank-account"),
    )
    .await;
    assert_eq!(s, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_run_outside_a_live_environment_makes_no_file(db: PgPool) {
    let e = Env::new(db, false).await;
    let (a, po_a) = e.received_order("PA", "4", "25").await;
    let inv = e.approved_invoice(&po_a, "A-1", "Order 4711").await;
    let (b, po_b) = e.received_order("PB", "2", "50").await;
    e.approved_invoice(&po_b, "B-1", "").await;
    e.confirmed_account(&a, "BE71096123456769").await;
    e.confirmed_account(&b, "BE68539007547034").await;
    let (s, created) = e.new_run().await;
    assert_eq!(s, StatusCode::CREATED, "{created}");
    let run = &created["run"];
    let run_uri = format!("/finance/payment-runs/{}", id(run));
    assert_eq!(run["payments"][0]["remittance"], "Order 4711");
    assert_eq!(run["payments"][0]["structured"], "");

    // A transfer taken out of a draft frees its invoice.
    let b_payment = id(&run["payments"][1]);
    let (s, removed) = post(
        &e.app,
        ADMIN,
        &format!("{run_uri}/payments/{b_payment}/remove"),
        json!({}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{removed}");
    assert_eq!(removed["total"], "121.00");
    assert_eq!(removed["payment_count"], 1);

    // A changed supplier account stops the approval.
    let (s, _) = put(
        &e.app,
        ADMIN,
        &format!("/finance/suppliers/{a}/bank-account"),
        json!({ "iban": "BE68539007547034" }),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let (s, refused) = post(&e.app, ACCOUNTANT, &format!("{run_uri}/approve"), json!({})).await;
    assert_eq!(s, StatusCode::CONFLICT, "{refused}");
    e.confirmed_account(&a, "BE71096123456769").await;
    let (s, approved) = post(&e.app, ACCOUNTANT, &format!("{run_uri}/approve"), json!({})).await;
    assert_eq!(s, StatusCode::OK, "{approved}");

    // No file outside a live environment.
    let (s, refused) = post(&e.app, ADMIN, &format!("{run_uri}/export"), json!({})).await;
    assert_eq!(s, StatusCode::FORBIDDEN, "{refused}");
    assert!(
        refused["message"]
            .as_str()
            .unwrap_or_default()
            .contains("ALLOW_PAYMENT_FILES_IN_NON_LIVE"),
        "{refused}"
    );
    // Nor is a file copied with live data given out.
    let run_id: uuid::Uuid = id(run).parse().unwrap();
    sqlx::query("UPDATE finance.payment_runs SET status = 'exported', file = '<Document/>'::bytea WHERE id = $1")
        .bind(run_id)
        .execute(&e.db)
        .await
        .unwrap();
    let (s, refused) = get(&e.app, ADMIN, &format!("{run_uri}/file")).await;
    assert_eq!(s, StatusCode::FORBIDDEN, "{refused}");
    sqlx::query("UPDATE finance.payment_runs SET status = 'approved', file = NULL WHERE id = $1")
        .bind(run_id)
        .execute(&e.db)
        .await
        .unwrap();

    // Cancelling frees the invoice for the next run.
    let (s, cancelled) = post(&e.app, ADMIN, &format!("{run_uri}/cancel"), json!({})).await;
    assert_eq!(s, StatusCode::OK, "{cancelled}");
    assert_eq!(cancelled["status"], "cancelled");
    assert_eq!(e.invoice(&id(&inv)).await["payment_state"], "not_paid");
    let (s, again) = e.new_run().await;
    assert_eq!(s, StatusCode::CREATED, "{again}");
    assert_eq!(again["run"]["total"], "242.00");
    let (_, list) = get(&e.app, ADMIN, "/finance/payment-runs?status=draft").await;
    assert_eq!(list.as_array().unwrap().len(), 1, "{list}");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn items_that_cancel_out_on_an_account_are_settled_by_the_run(db: PgPool) {
    let e = Env::new(db, true).await;
    // An invoice of 121.00 and a credit note of all of it on the payables account.
    let (sup, po) = e.received_order("PZ", "1", "100").await;
    let first = e.approved_invoice(&po, "Z-1", "").await;
    let detail = e.invoice(&id(&first)).await;
    let (s, note) = post(
        &e.app,
        ADMIN,
        &format!("/supplier-invoices/{}/credit-notes", id(&first)),
        json!({ "invoice_number": "Z-CN", "invoice_date": tradocraft_core::today(),
                "lines": [{ "credited_line_id": detail["lines"][0]["id"], "quantity": "1" }] }),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{note}");
    let (s, note) = post(
        &e.app,
        ADMIN,
        &format!("/supplier-invoices/{}/approve", id(&note)),
        json!({}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{note}");
    // Somebody undoes the match of the two by hand.
    let matched: Uuid = sqlx::query_scalar(
        "SELECT DISTINCT r.reconciliation_id FROM accounting.reconciliation_lines r
           JOIN accounting.journal_lines l ON l.company_id = r.company_id AND l.id = r.line_id
           JOIN accounting.journal_entries j ON j.company_id = l.company_id AND j.id = l.entry_id
          WHERE j.company_id = $1::uuid AND j.source_id = $2::uuid",
    )
    .bind(COMPANY)
    .bind(id(&note))
    .fetch_one(&e.db)
    .await
    .unwrap();
    let (s, _) = req(
        &e.app,
        ADMIN,
        Method::DELETE,
        &format!("/accounting/reconciliations/{matched}"),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    // The next invoice goes to another payables account.
    let (s, other) = post(
        &e.app,
        ADMIN,
        "/accounting/accounts",
        json!({ "code": "2010", "name": "Other payables", "kind": "liability",
                "subkind": "payable", "reconcilable": true }),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{other}");
    let (_, mappings) = get(&e.app, ADMIN, "/accounting/account-mappings").await;
    let payable = mappings
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["role"] == "payable")
        .unwrap();
    let (s, changed) = put(
        &e.app,
        ADMIN,
        &format!("/accounting/account-mappings/{}", id(payable)),
        json!({ "role": "payable", "account_id": other["id"], "version": payable["version"] }),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{changed}");
    let po = e.order(&sup, "1", "50").await;
    let second = e.approved_invoice(&po, "Z-2", "").await;
    e.confirmed_account(&sup, "BE71096123456769").await;

    let (s, created) = e.new_run().await;
    assert_eq!(s, StatusCode::CREATED, "{created}");
    let run = &created["run"];
    assert_eq!(run["total"], "60.50", "{run}");
    assert_eq!(
        run["payments"][0]["items"].as_array().unwrap().len(),
        3,
        "{run}"
    );
    let run_uri = format!("/finance/payment-runs/{}", id(run));
    let (s, approved) = post(&e.app, ACCOUNTANT, &format!("{run_uri}/approve"), json!({})).await;
    assert_eq!(s, StatusCode::OK, "{approved}");
    let (s, exported) = post(&e.app, ADMIN, &format!("{run_uri}/export"), json!({})).await;
    assert_eq!(s, StatusCode::OK, "{exported}");
    let (s, executed) = post(
        &e.app,
        ADMIN,
        &format!("{run_uri}/execute"),
        json!({ "date": tradocraft_core::today() }),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{executed}");
    // The invoice and the credit note that cancel out are settled with the one paid.
    for doc in [&first, &note, &second] {
        let i = e.invoice(&id(doc)).await;
        assert_eq!(i["payment_state"], "paid", "{i}");
    }
    let open: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM accounting.line_residuals r
           JOIN accounting.journal_lines l ON l.company_id = r.company_id AND l.id = r.line_id
           JOIN accounting.accounts a ON a.id = l.account_id
          WHERE r.company_id = $1::uuid AND l.partner_id = $2::uuid AND r.residual <> 0
            AND a.code IN ('2000', '2010')",
    )
    .bind(COMPANY)
    .bind(&sup)
    .fetch_one(&e.db)
    .await
    .unwrap();
    assert_eq!(open, 0);
    // Two opposite lines carry the items that cancel out, so undoing the entry opens them again.
    let lines: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM accounting.journal_lines
          WHERE company_id = $1::uuid AND entry_id = $2::uuid",
    )
    .bind(COMPANY)
    .bind(executed["entry_id"].as_str().unwrap())
    .fetch_one(&e.db)
    .await
    .unwrap();
    assert_eq!(lines, 4);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_credit_note_approved_again_off_the_ledger_holds_its_supplier_back(db: PgPool) {
    let e = Env::new(db, true).await;
    let (sup, po) = e.received_order("PN", "2", "50").await;
    let inv = e.approved_invoice(&po, "N-1", "").await;
    let detail = e.invoice(&id(&inv)).await;
    let (s, note) = post(
        &e.app,
        ADMIN,
        &format!("/supplier-invoices/{}/credit-notes", id(&inv)),
        json!({ "invoice_number": "N-CN", "invoice_date": tradocraft_core::today(),
                "lines": [{ "credited_line_id": detail["lines"][0]["id"], "quantity": "1" }] }),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{note}");
    let note_uri = format!("/supplier-invoices/{}", id(&note));
    let (s, approved) = post(&e.app, ADMIN, &format!("{note_uri}/approve"), json!({})).await;
    assert_eq!(s, StatusCode::OK, "{approved}");
    // The note is withdrawn, then approved again while automatic posting is off: its first
    // approval and withdrawal stay in the ledger, the new approval is not there.
    let (s, disputed) = post(
        &e.app,
        ADMIN,
        &format!("{note_uri}/dispute"),
        json!({ "reason": "checking" }),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{disputed}");
    let (s, reopened) = post(&e.app, ADMIN, &format!("{note_uri}/reopen"), json!({})).await;
    assert_eq!(s, StatusCode::OK, "{reopened}");
    let (s, off) = put(
        &e.app,
        ADMIN,
        "/accounting/settings",
        json!({ "automatic_posting": false }),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{off}");
    let (s, approved) = post(&e.app, ADMIN, &format!("{note_uri}/approve"), json!({})).await;
    assert_eq!(s, StatusCode::OK, "{approved}");
    e.confirmed_account(&sup, "BE71096123456769").await;

    let (s, refused) = e.new_run().await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{refused}");
    assert!(
        refused["message"]
            .as_str()
            .unwrap_or_default()
            .contains("credit note N-CN is not in the ledger yet"),
        "{refused}"
    );
}

impl Env {
    /// One supplier with a confirmed account and an approved invoice of 121.00 due today.
    async fn payable_supplier(&self, code: &str, iban: &str) -> (String, Value) {
        let (supplier, po) = self.received_order(code, "4", "25").await;
        let invoice = self.approved_invoice(&po, &format!("{code}-1"), "").await;
        self.confirmed_account(&supplier, iban).await;
        (supplier, invoice)
    }

    /// Prepares and approves a run, and returns its path and what it holds.
    async fn approved_run(&self) -> (String, Value) {
        let (s, created) = self.new_run().await;
        assert_eq!(s, StatusCode::CREATED, "{created}");
        let uri = format!("/finance/payment-runs/{}", id(&created["run"]));
        let (s, run) = post(&self.app, ACCOUNTANT, &format!("{uri}/approve"), json!({})).await;
        assert_eq!(s, StatusCode::OK, "{run}");
        (uri, run)
    }

    async fn exported_run(&self) -> (String, Value) {
        let (uri, _) = self.approved_run().await;
        let (s, run) = post(&self.app, ADMIN, &format!("{uri}/export"), json!({})).await;
        assert_eq!(s, StatusCode::OK, "{run}");
        (uri, run)
    }

    async fn file(&self, run_uri: &str) -> StatusCode {
        let uri = format!("/api/v1{run_uri}/file");
        raw(&self.app, Who::Staff(ADMIN), Method::GET, &uri, None)
            .await
            .0
    }

    /// Registers a payment of 121.00 to the supplier by hand.
    async fn pay(&self, supplier: &str, line_ids: &[&str]) -> Value {
        let journal: Uuid = sqlx::query_scalar(
            "SELECT id FROM accounting.journals WHERE company_id = $1::uuid AND code = 'BNK'",
        )
        .bind(COMPANY)
        .fetch_one(&self.db)
        .await
        .unwrap();
        let (s, paid) = post(
            &self.app,
            ADMIN,
            "/accounting/payments",
            json!({ "partner_type": "supplier", "partner_id": supplier, "journal_id": journal,
                    "date": tradocraft_core::today(), "amount": "121.00", "line_ids": line_ids }),
        )
        .await;
        assert_eq!(s, StatusCode::CREATED, "{paid}");
        paid
    }
}

fn message(v: &Value) -> &str {
    v["message"].as_str().unwrap_or_default()
}

/// A payment booked on the supplier without its invoice leaves the invoice open: a run would pay
/// it a second time.
#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_supplier_paid_without_naming_the_invoice_is_not_paid_again(db: PgPool) {
    let e = Env::new(db, true).await;
    let (a, _) = e.payable_supplier("PA", "BE71096123456769").await;
    e.payable_supplier("PB", "FR1420041010050500013M02606")
        .await;
    let (run_uri, run) = e.approved_run().await;
    assert_eq!(run["payment_count"], 2, "{run}");
    let invoice_line = run["payments"][0]["items"][0]["line_id"].as_str().unwrap();

    // Paid after the approval: no file is made.
    let paid = e.pay(&a, &[]).await;
    let (s, refused) = post(&e.app, ADMIN, &format!("{run_uri}/export"), json!({})).await;
    assert_eq!(s, StatusCode::CONFLICT, "{refused}");
    assert!(
        message(&refused).contains("Supplier PA: a payment of 121.00 EUR is not matched"),
        "{refused}"
    );
    let (s, _) = post(&e.app, ADMIN, &format!("{run_uri}/cancel"), json!({})).await;
    assert_eq!(s, StatusCode::OK);

    // The next run leaves that supplier out, says why, and pays the other one.
    let (s, next) = e.new_run().await;
    assert_eq!(s, StatusCode::CREATED, "{next}");
    assert_eq!(next["run"]["payment_count"], 1, "{next}");
    assert_eq!(next["run"]["payments"][0]["supplier_name"], "Supplier PB");
    assert!(
        next["skipped"][0]
            .as_str()
            .unwrap()
            .starts_with("Supplier PA: a payment of 121.00 EUR"),
        "{next}"
    );

    // Once the payment is matched with its invoice, the supplier is paid again as before.
    let payment_line: Uuid = sqlx::query_scalar(
        "SELECT id FROM accounting.journal_lines WHERE entry_id = $1::uuid AND partner_id IS NOT NULL",
    )
    .bind(paid["entry_id"].as_str().unwrap())
    .fetch_one(&e.db)
    .await
    .unwrap();
    let (s, matched) = post(
        &e.app,
        ADMIN,
        "/accounting/reconciliations",
        json!({ "line_ids": [invoice_line, payment_line] }),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{matched}");
    let po = e.order(&a, "2", "25").await;
    e.approved_invoice(&po, "PA-2", "").await;
    let (s, last) = e.new_run().await;
    assert_eq!(s, StatusCode::CREATED, "{last}");
    assert_eq!(last["run"]["total"], "60.50", "{last}");
    assert_eq!(last["skipped"], json!([]), "{last}");
}

/// Goods sent back leave an open amount of the supplier too, but that is not a payment.
#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_receipt_taken_back_does_not_hold_its_supplier_back(db: PgPool) {
    let e = Env::new(db, true).await;
    let (supplier, _) = e.payable_supplier("PA", "BE71096123456769").await;
    let order = e.order(&supplier, "2", "10").await;
    let receipt: Uuid = sqlx::query_scalar(
        "SELECT m.id FROM inventory.stock_moves m
           JOIN purchasing.goods_receipts g ON g.id = m.reference_id
          WHERE m.reference_type = 'goods_receipt' AND g.purchase_order_id = $1::uuid",
    )
    .bind(id(&order))
    .fetch_one(&e.db)
    .await
    .unwrap();
    let uri = format!("/inventory/moves/{receipt}/reverse");
    let (s, r) = post(&e.app, ADMIN, &uri, json!({ "id": Uuid::now_v7() })).await;
    assert_eq!(s, StatusCode::CREATED, "{r}");
    let open: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM accounting.line_residuals r
           JOIN accounting.journal_lines l ON l.id = r.line_id
          WHERE l.partner_id = $1::uuid AND r.residual = 20",
    )
    .bind(&supplier)
    .fetch_one(&e.db)
    .await
    .unwrap();
    assert_eq!(open, 1);

    let (s, run) = e.new_run().await;
    assert_eq!(s, StatusCode::CREATED, "{run}");
    assert_eq!(run["run"]["total"], "121.00");
    assert_eq!(run["skipped"], json!([]));
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn an_invoice_paid_by_hand_since_the_export_stops_the_download(db: PgPool) {
    let e = Env::new(db, true).await;
    let (supplier, _) = e.payable_supplier("PA", "BE71096123456769").await;
    let (run_uri, run) = e.exported_run().await;
    assert_eq!(e.file(&run_uri).await, StatusCode::OK);
    let line = run["payments"][0]["items"][0]["line_id"].as_str().unwrap();
    e.pay(&supplier, &[line]).await;
    assert_eq!(e.file(&run_uri).await, StatusCode::CONFLICT);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn an_invoice_paid_by_hand_since_the_approval_stops_the_file(db: PgPool) {
    let e = Env::new(db, true).await;
    let (a, _) = e.payable_supplier("PA", "BE71096123456769").await;
    let (run_uri, run) = e.approved_run().await;
    let line = run["payments"][0]["items"][0]["line_id"].as_str().unwrap();
    e.pay(&a, &[line]).await;
    let (s, refused) = post(&e.app, ADMIN, &format!("{run_uri}/export"), json!({})).await;
    assert_eq!(s, StatusCode::CONFLICT, "{refused}");
    assert!(
        message(&refused).contains("was paid or matched since"),
        "{refused}"
    );
}

/// An account that turns out to be false after the approval is not paid.
#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_supplier_account_changed_since_the_approval_stops_the_file(db: PgPool) {
    let e = Env::new(db, true).await;
    let (a, _) = e.payable_supplier("PA", "BE71096123456769").await;
    let (run_uri, _) = e.approved_run().await;
    e.confirmed_account(&a, "BE68539007547034").await;
    let export = format!("{run_uri}/export");
    let (s, refused) = post(&e.app, ADMIN, &export, json!({})).await;
    assert_eq!(s, StatusCode::CONFLICT, "{refused}");
    assert!(
        message(&refused).contains("bank account of Supplier PA changed"),
        "{refused}"
    );

    e.confirmed_account(&a, "BE71096123456769").await;
    let (s, exported) = post(&e.app, ADMIN, &export, json!({})).await;
    assert_eq!(s, StatusCode::OK, "{exported}");
    assert_eq!(e.file(&run_uri).await, StatusCode::OK);
    // Nor is the file given out when the account changes before the bank paid.
    e.confirmed_account(&a, "BE68539007547034").await;
    assert_eq!(e.file(&run_uri).await, StatusCode::CONFLICT);
    // Once the bank paid, the file is only a record.
    let today = json!({ "date": tradocraft_core::today() });
    let (s, executed) = post(&e.app, ADMIN, &format!("{run_uri}/execute"), today).await;
    assert_eq!(s, StatusCode::OK, "{executed}");
    assert_eq!(e.file(&run_uri).await, StatusCode::OK);
}

/// The file of a run still pays what was taken out of it or what a cancelled run freed.
#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_file_whose_invoices_are_open_again_is_not_given_out(db: PgPool) {
    let e = Env::new(db, true).await;
    e.payable_supplier("PA", "BE71096123456769").await;
    e.payable_supplier("PB", "FR1420041010050500013M02606")
        .await;
    let (run_uri, run) = e.exported_run().await;
    assert_eq!(e.file(&run_uri).await, StatusCode::OK);
    let (s, cancelled) = post(
        &e.app,
        ADMIN,
        &format!("{run_uri}/cancel"),
        json!({ "not_uploaded": true }),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{cancelled}");
    assert_eq!(run["payment_count"], 2);
    assert_eq!(e.file(&run_uri).await, StatusCode::CONFLICT);

    let (run_uri, run) = e.exported_run().await;
    let remove = format!("{run_uri}/payments/{}/remove", id(&run["payments"][0]));
    let (s, refused) = post(&e.app, ADMIN, &remove, json!({})).await;
    assert_eq!(s, StatusCode::CONFLICT, "{refused}");
    assert_eq!(e.file(&run_uri).await, StatusCode::OK);
    let (s, removed) = post(&e.app, ADMIN, &remove, json!({ "bank_rejected": true })).await;
    assert_eq!(s, StatusCode::OK, "{removed}");
    assert_eq!(removed["total"], "121.00");
    assert_eq!(removed["payments"][0]["rejected"], true);
    assert_eq!(removed["payments"][1]["rejected"], false);
    assert_eq!(e.file(&run_uri).await, StatusCode::CONFLICT);

    // The bank paid the other transfer; the rejected one goes in a new run with its own file.
    let today = json!({ "date": tradocraft_core::today() });
    let (s, executed) = post(&e.app, ADMIN, &format!("{run_uri}/execute"), today).await;
    assert_eq!(s, StatusCode::OK, "{executed}");
    let (next_uri, next) = e.exported_run().await;
    assert_eq!(next["payment_count"], 1, "{next}");
    assert_eq!(next["payments"][0]["supplier_name"], "Supplier PA");
    assert_eq!(e.file(&next_uri).await, StatusCode::OK);

    // A transfer taken out of a draft was never in the file.
    let (s, _) = post(
        &e.app,
        ADMIN,
        &format!("{next_uri}/cancel"),
        json!({ "not_uploaded": true }),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let po = e.received_order("PC", "1", "10").await;
    e.approved_invoice(&po.1, "PC-1", "").await;
    e.confirmed_account(&po.0, "BE68539007547034").await;
    let (_, created) = e.new_run().await;
    let uri = format!("/finance/payment-runs/{}", id(&created["run"]));
    let out = id(&created["run"]["payments"][0]);
    let (s, _) = post(
        &e.app,
        ADMIN,
        &format!("{uri}/payments/{out}/remove"),
        json!({}),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    for (user, step) in [(ACCOUNTANT, "approve"), (ADMIN, "export")] {
        let (s, v) = post(&e.app, user, &format!("{uri}/{step}"), json!({})).await;
        assert_eq!(s, StatusCode::OK, "{v}");
    }
    assert_eq!(e.file(&uri).await, StatusCode::OK);
}

/// A run booked on a wrong day is undone in the run: a reversal in the ledger alone would leave it
/// executed while its invoices can be paid again.
/// Before the ledger refused it, the entry of a run was reversed there, and its reversal too.
#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn an_undo_follows_the_reversals_made_in_the_ledger_before(db: PgPool) {
    let e = Env::new(db, true).await;
    e.payable_supplier("PA", "BE71096123456769").await;
    let (run_uri, _) = e.exported_run().await;
    for (reversals, entries) in [(1, 2), (2, 4)] {
        let today = json!({ "date": tradocraft_core::today() });
        let (s, executed) = post(&e.app, ADMIN, &format!("{run_uri}/execute"), today).await;
        assert_eq!(s, StatusCode::OK, "{executed}");
        let first: Uuid = executed["entry_id"].as_str().unwrap().parse().unwrap();
        // Hides from the ledger that the entry is of a run, as it did not look at that.
        let source = async |name: &str| {
            let mut tx = e.db.begin().await.unwrap();
            for sql in [
                "ALTER TABLE accounting.journal_entries DISABLE TRIGGER USER",
                "UPDATE accounting.journal_entries SET source_type = $2 WHERE id = $1",
                "ALTER TABLE accounting.journal_entries ENABLE TRIGGER USER",
            ] {
                let q = sqlx::query(sql);
                let q = if sql.starts_with("UPDATE") {
                    q.bind(first).bind(name)
                } else {
                    q
                };
                q.execute(&mut *tx).await.unwrap();
            }
            tx.commit().await.unwrap();
        };
        source("before").await;
        let mut last = first;
        for _ in 0..reversals {
            let matches: Vec<Uuid> = sqlx::query_scalar(
                "SELECT DISTINCT r.reconciliation_id FROM accounting.reconciliation_lines r
                   JOIN accounting.journal_lines l ON l.id = r.line_id WHERE l.entry_id = $1",
            )
            .bind(last)
            .fetch_all(&e.db)
            .await
            .unwrap();
            for m in matches {
                let uri = format!("/accounting/reconciliations/{m}");
                let (s, _) = req(&e.app, ADMIN, Method::DELETE, &uri, None).await;
                assert_eq!(s, StatusCode::NO_CONTENT);
            }
            let uri = format!("/accounting/entries/{last}/reverse");
            let (s, r) = post(&e.app, ADMIN, &uri, json!({})).await;
            assert_eq!(s, StatusCode::CREATED, "{r}");
            last = id(&r).parse().unwrap();
        }
        source("payment_run").await;

        let (s, back) = post(
            &e.app,
            ADMIN,
            &format!("{run_uri}/undo-execution"),
            json!({}),
        )
        .await;
        assert_eq!(s, StatusCode::OK, "{back}");
        assert_eq!(back["status"], "exported");
        // Each entry has its reversal: the payment is not in the books any more.
        let chain: i64 = sqlx::query_scalar(
            "WITH RECURSIVE chain (id) AS (
                 SELECT $1 UNION ALL
                 SELECT v.id FROM chain c
                   JOIN accounting.journal_entries v ON v.reversed_of = c.id)
             SELECT count(*) FROM chain",
        )
        .bind(first)
        .fetch_one(&e.db)
        .await
        .unwrap();
        assert_eq!(chain, entries, "after {reversals} reversals");
    }
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_run_booked_by_hand_is_undone_in_the_run_and_not_in_the_ledger(db: PgPool) {
    let e = Env::new(db, true).await;
    let (_, invoice) = e.payable_supplier("PA", "BE71096123456769").await;
    let (run_uri, run) = e.exported_run().await;
    let undo = format!("{run_uri}/undo-execution");
    let (s, refused) = post(&e.app, ADMIN, &undo, json!({})).await;
    assert_eq!(s, StatusCode::CONFLICT, "{refused}");
    let today = json!({ "date": tradocraft_core::today() });
    let execute = format!("{run_uri}/execute");
    let (s, executed) = post(&e.app, ADMIN, &execute, today.clone()).await;
    assert_eq!(s, StatusCode::OK, "{executed}");
    assert_eq!(e.invoice(&id(&invoice)).await["payment_state"], "paid");

    let entry = executed["entry_id"].as_str().unwrap().to_string();
    let line = run["payments"][0]["items"][0]["line_id"].as_str().unwrap();
    let (_, matches) = get(
        &e.app,
        ADMIN,
        &format!("/accounting/reconciliations?line_id={line}"),
    )
    .await;
    let (s, _) = req(
        &e.app,
        ADMIN,
        Method::DELETE,
        &format!("/accounting/reconciliations/{}", id(&matches[0])),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    let reverse = |entry: &str| format!("/accounting/entries/{entry}/reverse");
    let (s, refused) = post(&e.app, ADMIN, &reverse(&entry), json!({})).await;
    assert_eq!(s, StatusCode::CONFLICT, "{refused}");
    assert!(
        message(&refused).contains(run["number"].as_str().unwrap()),
        "{refused}"
    );
    // Its payment is not matched any more, so the invoice is not paid again meanwhile.
    let (s, refused) = e.new_run().await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{refused}");
    assert!(message(&refused).contains("is not matched"), "{refused}");

    let (s, _) = post(&e.app, STORES, &undo, json!({})).await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    let (s, back) = post(&e.app, ADMIN, &undo, json!({})).await;
    assert_eq!(s, StatusCode::OK, "{back}");
    assert_eq!(back["status"], "exported");
    assert_eq!(back["entry_id"], Value::Null);
    assert_eq!(
        e.invoice(&id(&invoice)).await["payment_state"],
        "in_payment"
    );
    // The reversal is not reversed by hand either: that would book the payment again.
    let reversal: Uuid = sqlx::query_scalar(
        "SELECT id FROM accounting.journal_entries WHERE reversed_of = $1::uuid",
    )
    .bind(&entry)
    .fetch_one(&e.db)
    .await
    .unwrap();
    let (s, refused) = post(&e.app, ADMIN, &reverse(&reversal.to_string()), json!({})).await;
    assert_eq!(s, StatusCode::CONFLICT, "{refused}");

    let (s, again) = post(&e.app, ADMIN, &execute, today).await;
    assert_eq!(s, StatusCode::OK, "{again}");
    assert_eq!(e.invoice(&id(&invoice)).await["payment_state"], "paid");
}
