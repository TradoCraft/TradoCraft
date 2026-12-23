//! Bank statements (ADR 0136, phase L3): CAMT.053 and CODA files imported into a bank journal,
//! their movements booked against open items or another account, on import when the amount and
//! reference single one out.

mod common;

use std::collections::HashMap;

use axum::http::{Method, StatusCode};
use base64::Engine as _;
use common::{call, dec, setup_test_environment};
use rust_decimal::Decimal;
use serde_json::{json, Value};
use sqlx::PgPool;

const ADMIN: &str = "admin@example.com";
const COMPANY: &str = "00000000-0000-7000-8000-000000000001";
const ALPHA: &str = "00000000-0000-7000-8000-000000000401";

async fn req(app: &axum::Router, m: Method, uri: &str, body: Option<Value>) -> (StatusCode, Value) {
    call(app, ADMIN, m, &format!("/api/v1{uri}"), body).await
}

async fn get(app: &axum::Router, uri: &str) -> (StatusCode, Value) {
    req(app, Method::GET, uri, None).await
}

async fn post(app: &axum::Router, uri: &str, body: Value) -> (StatusCode, Value) {
    req(app, Method::POST, uri, Some(body)).await
}

fn q(s: &str) -> Decimal {
    s.parse().unwrap()
}

struct Ledger {
    app: axum::Router,
    db: PgPool,
    accounts: HashMap<String, String>,
    journals: HashMap<String, String>,
    today: chrono::NaiveDate,
    supplier: String,
}

impl Ledger {
    async fn new(db: PgPool) -> Self {
        let app = setup_test_environment(db.clone()).await;
        let (s, body) = post(&app, "/accounting/setup", json!({})).await;
        assert_eq!(s, StatusCode::OK, "{body}");
        let (_, accounts) = get(&app, "/accounting/accounts").await;
        let (_, journals) = get(&app, "/accounting/journals").await;
        let by_code = |v: &Value| -> HashMap<String, String> {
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
        let (s, supplier) = post(
            &app,
            "/suppliers",
            json!({ "name": "Frame Supplier", "code": "FS1", "country": "be", "currency": "EUR" }),
        )
        .await;
        assert_eq!(s, StatusCode::CREATED, "{supplier}");
        let (s, bank) = post(
            &app,
            "/accounting/bank-accounts",
            json!({ "journal_id": by_code(&journals)["BNK"], "iban": "BE68 5390 0754 7034",
                    "bic": "TRIOBEBB" }),
        )
        .await;
        assert_eq!(s, StatusCode::CREATED, "{bank}");
        assert_eq!(bank["iban"], "BE68539007547034");
        assert_eq!(bank["currency"], "EUR");
        Ledger {
            accounts: by_code(&accounts),
            journals: by_code(&journals),
            app,
            db,
            today: tradocraft_core::today(),
            supplier: supplier["id"].as_str().unwrap().to_string(),
        }
    }

    fn a(&self, code: &str) -> &str {
        &self.accounts[code]
    }

    async fn book(&self, journal: &str, reference: &str, lines: Value) -> Value {
        let (s, draft) = post(
            &self.app,
            "/accounting/entries",
            json!({ "journal_id": self.journals[journal], "entry_date": self.today,
                    "reference": reference, "lines": lines }),
        )
        .await;
        assert_eq!(s, StatusCode::CREATED, "{draft}");
        let (s, entry) = post(
            &self.app,
            &format!("/accounting/entries/{}/post", draft["id"].as_str().unwrap()),
            json!({}),
        )
        .await;
        assert_eq!(s, StatusCode::OK, "{entry}");
        entry
    }

    /// A customer invoice INV-0001 of 121.00 to Alpha and a supplier bill FS-77 of 37.50.
    async fn documents(&self) {
        self.book(
            "SAL",
            "INV-0001",
            json!([
                { "account_id": self.a("1100"), "debit": "121.00", "label": "INV-0001",
                  "partner_type": "customer", "partner_id": ALPHA },
                { "account_id": self.a("4000"), "credit": "121.00" },
            ]),
        )
        .await;
        self.book(
            "PUR",
            "SI2027-00009",
            json!([
                { "account_id": self.a("6000"), "debit": "37.50" },
                { "account_id": self.a("2000"), "credit": "37.50", "label": "FS-77",
                  "partner_type": "supplier", "partner_id": self.supplier },
            ]),
        )
        .await;
    }

    async fn import(&self, content: &str) -> (StatusCode, Value) {
        let body = json!({
            "file_name": "statement.xml",
            "content_base64": base64::engine::general_purpose::STANDARD.encode(content),
        });
        post(&self.app, "/accounting/bank-statements", body).await
    }

    async fn open_items(&self, query: &str) -> Vec<Value> {
        let (s, items) = get(&self.app, &format!("/accounting/open-items?{query}")).await;
        assert_eq!(s, StatusCode::OK, "{items}");
        items.as_array().unwrap().clone()
    }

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

/// A CAMT.053 statement of BE68 5390 0754 7034 dated `day`: in 121.00 for INV-0001, out 37.50
/// for FS-77 and a fee of 2.00, from `opening`.
fn camt(id: &str, day: chrono::NaiveDate, opening: &str) -> String {
    let opening = q(opening);
    let closing = opening + q("81.50");
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<Document xmlns="urn:iso:std:iso:20022:tech:xsd:camt.053.001.08">
 <BkToCstmrStmt><GrpHdr><MsgId>M</MsgId><CreDtTm>{day}T06:00:00</CreDtTm></GrpHdr>
  <Stmt><Id>{id}</Id>
   <Acct><Id><IBAN>BE68539007547034</IBAN></Id><Ccy>EUR</Ccy></Acct>
   <Bal><Tp><CdOrPrtry><Cd>OPBD</Cd></CdOrPrtry></Tp><Amt Ccy="EUR">{opening}</Amt>
    <CdtDbtInd>CRDT</CdtDbtInd><Dt><Dt>{day}</Dt></Dt></Bal>
   <Bal><Tp><CdOrPrtry><Cd>CLBD</Cd></CdOrPrtry></Tp><Amt Ccy="EUR">{closing}</Amt>
    <CdtDbtInd>CRDT</CdtDbtInd><Dt><Dt>{day}</Dt></Dt></Bal>
   <Ntry><Amt Ccy="EUR">121.00</Amt><CdtDbtInd>CRDT</CdtDbtInd><Sts><Cd>BOOK</Cd></Sts>
    <BookgDt><Dt>{day}</Dt></BookgDt><AcctSvcrRef>B1</AcctSvcrRef>
    <NtryDtls><TxDtls><RltdPties><Dbtr><Pty><Nm>Alpha</Nm></Pty></Dbtr></RltdPties>
     <RmtInf><Ustrd>Payment inv-0001 thanks</Ustrd></RmtInf></TxDtls></NtryDtls></Ntry>
   <Ntry><Amt Ccy="EUR">37.50</Amt><CdtDbtInd>DBIT</CdtDbtInd><Sts><Cd>BOOK</Cd></Sts>
    <BookgDt><Dt>{day}</Dt></BookgDt><AcctSvcrRef>B2</AcctSvcrRef>
    <NtryDtls><TxDtls><RltdPties><Cdtr><Pty><Nm>Frame Supplier</Nm></Pty></Cdtr></RltdPties>
     <RmtInf><Ustrd>FS-77</Ustrd></RmtInf></TxDtls></NtryDtls></Ntry>
   <Ntry><Amt Ccy="EUR">2.00</Amt><CdtDbtInd>DBIT</CdtDbtInd><Sts><Cd>BOOK</Cd></Sts>
    <BookgDt><Dt>{day}</Dt></BookgDt><AddtlNtryInf>Account fee</AddtlNtryInf></Ntry>
  </Stmt>
 </BkToCstmrStmt>
</Document>"#
    )
}

fn lines_of(statement: &Value) -> Vec<Value> {
    statement["lines"].as_array().unwrap().clone()
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_statement_books_what_its_references_single_out(db: PgPool) {
    let l = Ledger::new(db).await;
    l.documents().await;

    let (s, result) = l.import(&camt("2027-061", l.today, "1000.00")).await;
    assert_eq!(s, StatusCode::CREATED, "{result}");
    // Nothing is booked on import: the receipt and the payment have certain proposals.
    assert_eq!(result["certain"], 2, "{result}");
    assert_eq!(result["statements"][0]["line_count"], 3);
    assert_eq!(result["statements"][0]["open_count"], 3);
    let id = result["statements"][0]["id"].as_str().unwrap().to_string();
    assert_eq!(l.balance("1000").await, Decimal::ZERO);

    // Confirmed, the receipt and the payment settle the invoice and the bill.
    let (s, confirmed) = post(
        &l.app,
        &format!("/accounting/bank-statements/{id}/confirm"),
        json!({}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{confirmed}");
    assert_eq!(confirmed["booked"], 2, "{confirmed}");
    assert!(l.open_items("partner_type=customer").await.is_empty());
    assert!(l.open_items("partner_type=supplier").await.is_empty());
    assert_eq!(l.balance("1000").await, q("83.50"));

    // The fee is booked against an account.
    let (_, statement) = get(&l.app, &format!("/accounting/bank-statements/{id}")).await;
    let lines = lines_of(&statement);
    assert!(lines[0]["entry_number"].is_string());
    let fee = lines[2]["id"].as_str().unwrap().to_string();
    assert_eq!(lines[2]["entry_id"], Value::Null);
    let (s, suggestions) = get(
        &l.app,
        &format!("/accounting/bank-statement-lines/{fee}/suggestions"),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{suggestions}");
    let (s, booked) = post(
        &l.app,
        &format!("/accounting/bank-statement-lines/{fee}/reconcile"),
        json!({ "account_id": l.a("6000") }),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{booked}");
    assert!(booked["entry_id"].is_string());
    assert_eq!(l.balance("1000").await, q("81.50"));
    let (s, again) = post(
        &l.app,
        &format!("/accounting/bank-statement-lines/{fee}/reconcile"),
        json!({ "account_id": l.a("6000") }),
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT, "{again}");

    // The same file again takes nothing; the next statement finds its journal by the account and
    // says when it does not follow on.
    let (s, result) = l.import(&camt("2027-061", l.today, "1000.00")).await;
    assert_eq!(s, StatusCode::CREATED, "{result}");
    assert_eq!(result["skipped"], json!(["2027-061"]));
    assert!(result["statements"].as_array().unwrap().is_empty());
    let (s, result) = l.import(&camt("2027-062", l.today, "1100.00")).await;
    assert_eq!(s, StatusCode::CREATED, "{result}");
    assert_eq!(result["warnings"].as_array().unwrap().len(), 1, "{result}");
    // Nothing is left to settle, so nothing is proposed.
    assert_eq!(result["certain"], 0);

    let (_, page) = get(&l.app, "/accounting/bank-statements").await;
    assert_eq!(page["total"], 2);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_booking_is_undone_and_done_again_by_hand(db: PgPool) {
    let l = Ledger::new(db).await;
    l.documents().await;
    let file = camt("2027-070", l.today, "0");
    let (s, result) = post(
        &l.app,
        "/accounting/bank-statements",
        json!({ "content_base64": base64::engine::general_purpose::STANDARD.encode(&file) }),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{result}");
    let id = result["statements"][0]["id"].as_str().unwrap().to_string();
    let (_, statement) = get(&l.app, &format!("/accounting/bank-statements/{id}")).await;
    let receipt = lines_of(&statement)[0]["id"].as_str().unwrap().to_string();

    // The invoice comes first, named by the reference and matching the amount.
    let (s, suggestions) = get(
        &l.app,
        &format!("/accounting/bank-statement-lines/{receipt}/suggestions"),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{suggestions}");
    let first = &suggestions["items"][0];
    assert_eq!(first["partner_id"], ALPHA);
    assert_eq!(first["reasons"], json!(["reference", "amount", "name"]));
    assert_eq!(first["certain"], true);
    assert!(suggestions["payments"].as_array().unwrap().is_empty());
    // The bill is money out: it is not offered for money in.
    assert!(suggestions["items"]
        .as_array()
        .unwrap()
        .iter()
        .all(|s| s["partner_type"] == "customer"));

    // Booked against the invoice, the partner comes from it.
    let (s, booked) = post(
        &l.app,
        &format!("/accounting/bank-statement-lines/{receipt}/reconcile"),
        json!({ "line_ids": [first["line_id"]] }),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{booked}");
    assert!(l.open_items("partner_type=customer").await.is_empty());

    // A statement with booked movements is not deleted.
    let (s, refused) = req(
        &l.app,
        Method::DELETE,
        &format!("/accounting/bank-statements/{id}"),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT, "{refused}");

    // Undoing reverses the entry and opens the invoice again.
    let (s, undone) = post(
        &l.app,
        &format!("/accounting/bank-statement-lines/{receipt}/undo"),
        json!({}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{undone}");
    assert_eq!(undone["entry_id"], Value::Null);
    let open = l.open_items("partner_type=customer").await;
    assert_eq!(open.len(), 1);
    assert_eq!(dec(&open[0]["residual"]), q("121.00"));
    assert_eq!(l.balance("1000").await, Decimal::ZERO);
    let (s, again) = post(
        &l.app,
        &format!("/accounting/bank-statement-lines/{receipt}/undo"),
        json!({}),
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT, "{again}");

    // Booked again, against the partner without items it stays open on the account.
    let (s, booked) = post(
        &l.app,
        &format!("/accounting/bank-statement-lines/{receipt}/reconcile"),
        json!({ "partner_type": "customer", "partner_id": ALPHA }),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{booked}");
    assert_eq!(l.open_items("partner_type=customer").await.len(), 2);
    let (s, _) = post(
        &l.app,
        &format!("/accounting/bank-statement-lines/{receipt}/undo"),
        json!({}),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let (s, _) = req(
        &l.app,
        Method::DELETE,
        &format!("/accounting/bank-statements/{id}"),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::NO_CONTENT);
}

/// Puts each (position, text) of a CODA record in place in 128 blanks.
fn record(fields: &[(usize, &str)]) -> String {
    let mut chars = vec![' '; 128];
    for (at, text) in fields {
        for (i, c) in text.chars().enumerate() {
            chars[at - 1 + i] = c;
        }
    }
    chars.into_iter().collect()
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_coda_file_is_read_and_checked(db: PgPool) {
    let l = Ledger::new(db).await;
    l.documents().await;
    let day = l.today.format("%d%m%y").to_string();
    let coda = |account: &str, closing: &str| {
        [
            record(&[(1, "00000"), (6, &day), (12, "539"), (15, "05"), (128, "2")]),
            record(&[
                (1, "12001"),
                (6, account),
                (40, "EUR"),
                (43, "0"),
                (44, "000000000000000"),
                (59, &day),
                (126, "001"),
            ]),
            record(&[
                (1, "21"),
                (3, "0001"),
                (7, "0000"),
                (11, "REF1"),
                (32, "0"),
                (33, "000000000121000"),
                (48, &day),
                (62, "0"),
                (63, "INV-0001"),
                (116, &day),
                (122, "001"),
            ]),
            record(&[
                (1, "8001"),
                (5, account),
                (39, "EUR"),
                (42, "0"),
                (43, closing),
                (58, &day),
            ]),
            record(&[(1, "9"), (128, "2")]),
        ]
        .join("\n")
    };
    let (s, result) = l.import(&coda("BE68539007547034", "000000000121000")).await;
    assert_eq!(s, StatusCode::CREATED, "{result}");
    assert_eq!(result["statements"][0]["format"], "coda");
    assert_eq!(result["certain"], 1);
    let id = result["statements"][0]["id"].as_str().unwrap();
    let (s, confirmed) = post(
        &l.app,
        &format!("/accounting/bank-statements/{id}/confirm"),
        json!({}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{confirmed}");
    assert_eq!(confirmed["booked"], 1);
    assert!(l.open_items("partner_type=customer").await.is_empty());

    // Movements that do not give the closing balance, or an account the company has not
    // recorded, are refused.
    let (s, refused) = l.import(&coda("BE68539007547034", "000000000999000")).await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{refused}");
    let (s, refused) = l.import(&coda("BE71096123456769", "000000000121000")).await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{refused}");
    assert!(
        refused
            .to_string()
            .contains("no bank account has IBAN BE71096123456769"),
        "{refused}"
    );
    let (s, refused) = l.import("hello").await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{refused}");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_movement_is_linked_to_a_payment_registered_by_hand(db: PgPool) {
    let l = Ledger::new(db).await;
    l.documents().await;
    let invoice = l.open_items("partner_type=customer").await[0]["line_id"].clone();
    let (s, payment) = post(
        &l.app,
        "/accounting/payments",
        json!({ "partner_type": "customer", "partner_id": ALPHA, "amount": "121.00",
                "line_ids": [invoice], "date": l.today, "journal_id": l.journals["BNK"] }),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{payment}");
    assert_eq!(l.balance("1000").await, q("121.00"));

    let (s, result) = l.import(&camt("2027-080", l.today, "0")).await;
    assert_eq!(s, StatusCode::CREATED, "{result}");
    // The invoice is paid: only the bill is certain.
    assert_eq!(result["certain"], 1, "{result}");
    let id = result["statements"][0]["id"].as_str().unwrap().to_string();
    let (_, statement) = get(&l.app, &format!("/accounting/bank-statements/{id}")).await;
    let receipt = lines_of(&statement)[0]["id"].as_str().unwrap().to_string();
    let (_, suggestions) = get(
        &l.app,
        &format!("/accounting/bank-statement-lines/{receipt}/suggestions"),
    )
    .await;
    assert!(suggestions["items"].as_array().unwrap().is_empty());
    assert_eq!(suggestions["payments"][0]["entry_id"], payment["entry_id"]);

    // Linking books nothing.
    let (s, linked) = post(
        &l.app,
        &format!("/accounting/bank-statement-lines/{receipt}/reconcile"),
        json!({ "entry_id": payment["entry_id"] }),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{linked}");
    assert_eq!(linked["linked"], true);
    assert_eq!(linked["entry_id"], payment["entry_id"]);
    assert_eq!(l.balance("1000").await, q("121.00"));
    // Nor is it linked to a movement of another amount.
    let fee = lines_of(&statement)[2]["id"].as_str().unwrap().to_string();
    let (s, refused) = post(
        &l.app,
        &format!("/accounting/bank-statement-lines/{fee}/reconcile"),
        json!({ "entry_id": payment["entry_id"] }),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{refused}");

    // Undoing the link leaves the payment.
    let (s, undone) = post(
        &l.app,
        &format!("/accounting/bank-statement-lines/{receipt}/undo"),
        json!({}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{undone}");
    assert_eq!(undone["linked"], false);
    assert_eq!(l.balance("1000").await, q("121.00"));
    assert!(l.open_items("partner_type=customer").await.is_empty());
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn bank_accounts_are_checked_and_kept_while_they_have_statements(db: PgPool) {
    let l = Ledger::new(db).await;
    let (_, accounts) = get(&l.app, "/accounting/bank-accounts").await;
    let bank = accounts[0].clone();
    let id = bank["id"].as_str().unwrap().to_string();
    assert_eq!(bank["journal_code"], "BNK");
    assert_eq!(bank["statement_count"], 0);

    // A wrong check digit, a taken IBAN, a journal that has one, and a journal that is not a
    // bank journal are refused.
    let add =
        |iban: &str, journal: &str| json!({ "journal_id": l.journals[journal], "iban": iban });
    for (body, status) in [
        (
            add("BE69539007547034", "BNK"),
            StatusCode::UNPROCESSABLE_ENTITY,
        ),
        (
            add("BE68539007547034", "CSH"),
            StatusCode::UNPROCESSABLE_ENTITY,
        ),
        (add("BE71096123456769", "BNK"), StatusCode::CONFLICT),
        (
            add("BE71096123456769", "SAL"),
            StatusCode::UNPROCESSABLE_ENTITY,
        ),
    ] {
        let (s, refused) = post(&l.app, "/accounting/bank-accounts", body).await;
        assert_eq!(s, status, "{refused}");
    }

    // A statement in another currency than the account's is refused.
    let usd = camt("2027-090", l.today, "0").replace("EUR", "USD");
    let (s, refused) = l.import(&usd).await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{refused}");

    let (s, _) = l.import(&camt("2027-090", l.today, "0")).await;
    assert_eq!(s, StatusCode::CREATED);
    // With statements, the BIC changes, the IBAN does not, and the account stays.
    let change = |iban: &str, bic: &str| json!({ "journal_id": l.journals["BNK"], "iban": iban, "bic": bic });
    let (s, changed) = req(
        &l.app,
        Method::PUT,
        &format!("/accounting/bank-accounts/{id}"),
        Some(change("BE68539007547034", "GEBABEBB")),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{changed}");
    assert_eq!(changed["bic"], "GEBABEBB");
    assert_eq!(changed["statement_count"], 1);
    let (s, refused) = req(
        &l.app,
        Method::PUT,
        &format!("/accounting/bank-accounts/{id}"),
        Some(change("BE71096123456769", "GEBABEBB")),
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT, "{refused}");
    let (s, refused) = req(
        &l.app,
        Method::DELETE,
        &format!("/accounting/bank-accounts/{id}"),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT, "{refused}");

    // Once its statements are gone, so can it be.
    let (_, page) = get(&l.app, "/accounting/bank-statements").await;
    let statement = page["items"][0]["id"].as_str().unwrap();
    let (s, _) = req(
        &l.app,
        Method::DELETE,
        &format!("/accounting/bank-statements/{statement}"),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    let (s, _) = req(
        &l.app,
        Method::DELETE,
        &format!("/accounting/bank-accounts/{id}"),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::NO_CONTENT);
}
