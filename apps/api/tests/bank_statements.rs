//! Bank accounts, statement import, proposals and booking (ADR 0139, phase L3d).

mod common;

use std::collections::HashMap;

use axum::http::{Method, StatusCode};
use common::invoicing::{text, Env, ADMIN, ALPHA, COMPANY, SALES};
use common::{dec, raw, Who};
use rust_decimal::Decimal;
use serde_json::{json, Value};
use sqlx::PgPool;

const IBAN: &str = "BE68539007547034";
const PAYER: &str = "NL91ABNA0417164300";

fn q(s: &str) -> Decimal {
    s.parse().unwrap()
}

/// One movement of a statement: the amount, the payment reference and the free text.
struct Entry<'a>(&'a str, &'a str, &'a str);

/// A CAMT.053 statement of `entries` that starts at `opening`.
fn camt(currency: &str, date: &str, opening: &str, entries: &[Entry]) -> String {
    let closing = entries.iter().fold(q(opening), |sum, e| sum + q(e.0));
    let amount = |value: Decimal| {
        format!(
            "<Amt Ccy=\"{currency}\">{}</Amt><CdtDbtInd>{}</CdtDbtInd>",
            value.abs(),
            if value.is_sign_negative() {
                "DBIT"
            } else {
                "CRDT"
            }
        )
    };
    let balance = |code: &str, value: Decimal| {
        format!(
            "<Bal><Tp><CdOrPrtry><Cd>{code}</Cd></CdOrPrtry></Tp>{}<Dt><Dt>{date}</Dt></Dt></Bal>",
            amount(value)
        )
    };
    let lines: String = entries
        .iter()
        .enumerate()
        .map(|(i, Entry(value, reference, words))| {
            let side = if q(value).is_sign_negative() {
                "Cdtr"
            } else {
                "Dbtr"
            };
            format!(
                "<Ntry>{}<Sts><Cd>BOOK</Cd></Sts><BookgDt><Dt>{date}</Dt></BookgDt>\
                 <AcctSvcrRef>BANK-{i}</AcctSvcrRef><NtryDtls><TxDtls><RltdPties>\
                 <{side}><Pty><Nm>Payer</Nm></Pty></{side}>\
                 <{side}Acct><Id><IBAN>{PAYER}</IBAN></Id></{side}Acct></RltdPties><RmtInf>\
                 <Ustrd>{words}</Ustrd><Strd><CdtrRefInf><Ref>{reference}</Ref></CdtrRefInf></Strd>\
                 </RmtInf></TxDtls></NtryDtls></Ntry>",
                amount(q(value))
            )
        })
        .collect();
    format!(
        "<Document xmlns=\"urn:iso:std:iso:20022:tech:xsd:camt.053.001.08\"><BkToCstmrStmt><Stmt>\
         <Id>S1</Id><Acct><Id><IBAN>{IBAN}</IBAN></Id><Ccy>{currency}</Ccy></Acct>{}{}{lines}</Stmt>\
         </BkToCstmrStmt></Document>",
        balance("OPBD", q(opening)),
        balance("CLBD", closing)
    )
}

struct Bank {
    e: Env,
    accounts: HashMap<String, String>,
    journals: HashMap<String, String>,
    today: String,
}

impl Bank {
    /// A company with the ledger set up and one bank account in euros.
    async fn new(db: PgPool) -> Self {
        let e = Env::new(db).await;
        e.ok(Method::POST, "/accounting/setup", json!({})).await;
        // The setup makes the fiscal year of today; the statements with fixed dates are of 2026.
        let today = tradocraft_core::today().to_string();
        if !today.starts_with("2026") {
            let (s, v) = e
                .call(
                    ADMIN,
                    Method::POST,
                    "/accounting/fiscal-years",
                    json!({ "start_date": "2026-01-01" }),
                )
                .await;
            assert_eq!(s, StatusCode::CREATED, "{v}");
        }
        let mut codes = Vec::new();
        for list in ["accounts", "journals"] {
            let all = e
                .ok(Method::GET, &format!("/accounting/{list}"), json!({}))
                .await;
            codes.push(
                all.as_array()
                    .unwrap()
                    .iter()
                    .map(|a| (text(&a["code"]), text(&a["id"])))
                    .collect::<HashMap<_, _>>(),
            );
        }
        let journals = codes.pop().unwrap();
        let b = Bank {
            e,
            accounts: codes.pop().unwrap(),
            journals,
            today,
        };
        b.e.ok(
            Method::POST,
            "/accounting/bank-accounts",
            json!({ "iban": "BE68 5390 0754 7034", "name": "Main", "journal_id": b.journals["BNK"] }),
        )
        .await;
        b
    }

    async fn upload(&self, user: &str, file: &str) -> (StatusCode, Value) {
        let (status, _, bytes) = raw(
            &self.e.app,
            Who::Staff(user),
            Method::POST,
            "/api/v1/accounting/bank-statements?filename=april.xml",
            Some(("application/octet-stream", file.as_bytes().to_vec())),
        )
        .await;
        (status, serde_json::from_slice(&bytes).unwrap())
    }

    /// Imports a statement of today and returns it with its movements.
    async fn import(&self, opening: &str, entries: &[Entry<'_>]) -> Value {
        let (s, v) = self
            .upload(ADMIN, &camt("EUR", &self.today, opening, entries))
            .await;
        assert_eq!(s, StatusCode::CREATED, "{v}");
        self.statement(&text(&v[0]["id"])).await
    }

    async fn statement(&self, id: &str) -> Value {
        self.e
            .ok(
                Method::GET,
                &format!("/accounting/bank-statements/{id}"),
                json!({}),
            )
            .await
    }

    async fn act(&self, line: &Value, action: &str, body: Value) -> (StatusCode, Value) {
        self.e
            .call(
                ADMIN,
                Method::POST,
                &format!("/accounting/bank-lines/{}/{action}", text(&line["id"])),
                body,
            )
            .await
    }

    /// Undoes what the movement is booked or linked to now.
    async fn undo(&self, line: &Value) -> (StatusCode, Value) {
        let body = self.undo_body(line).await;
        self.act(line, "undo", body).await
    }

    async fn undo_body(&self, line: &Value) -> Value {
        let entry: Option<String> = sqlx::query_scalar(
            "SELECT g.entry_id::text FROM finance.bank_statement_lines l
               JOIN accounting.journal_lines g ON g.id = l.ledger_line_id WHERE l.id = $1::uuid",
        )
        .bind(text(&line["id"]))
        .fetch_optional(&self.e.db)
        .await
        .unwrap();
        json!({ "entry_id": entry.unwrap_or_else(|| COMPANY.to_string()) })
    }

    /// Confirms the certain movements of a statement as it was loaded.
    async fn confirm(&self, seen: &Value) -> (StatusCode, Value) {
        let lines: Vec<Value> = seen["lines"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|l| l["proposal"]["confidence"] == "certain")
            .map(|l| {
                let parts = l["proposal"]["parts"].as_array().unwrap();
                let items: Vec<&Value> = parts
                    .iter()
                    .flat_map(|p| p["line_ids"].as_array().unwrap())
                    .collect();
                json!({ "id": l["id"], "line_ids": items })
            })
            .collect();
        let id = text(&seen["statement"]["id"]);
        let uri = format!("/accounting/bank-statements/{id}/confirm");
        self.e
            .call(ADMIN, Method::POST, &uri, json!({ "lines": lines }))
            .await
    }

    /// Reverses an entry in the ledger; returns the id of the reversal.
    async fn reverse(&self, entry: &str) -> String {
        let uri = format!("/accounting/entries/{entry}/reverse");
        let body = json!({ "date": self.today, "entry_date": self.today, "reason": "wrong" });
        self.e.ok(Method::POST, &uri, body).await;
        sqlx::query_scalar(
            "SELECT id::text FROM accounting.journal_entries WHERE reversed_of = $1::uuid",
        )
        .bind(entry)
        .fetch_one(&self.e.db)
        .await
        .unwrap()
    }

    /// Posts an entry of today; returns the ids of its lines.
    async fn book(&self, journal: &str, lines: Value) -> Vec<String> {
        let draft = self
            .e
            .ok(
                Method::POST,
                "/accounting/entries",
                json!({ "journal_id": self.journals[journal], "entry_date": self.today,
                        "reference": "INV-2027-000077", "lines": lines }),
            )
            .await;
        let entry = self
            .e
            .ok(
                Method::POST,
                &format!("/accounting/entries/{}/post", text(&draft["id"])),
                json!({}),
            )
            .await;
        let lines = entry["lines"].as_array().unwrap();
        lines.iter().map(|l| text(&l["id"])).collect()
    }

    /// What Alpha owes for an invoice of `gross`; returns its receivable line.
    async fn receivable(&self, gross: &str) -> String {
        self.book(
            "SAL",
            json!([
                { "account_id": self.accounts["1100"], "debit": gross,
                  "partner_type": "customer", "partner_id": ALPHA },
                { "account_id": self.accounts["4000"], "credit": gross },
            ]),
        )
        .await
        .remove(0)
    }

    async fn open_items(&self) -> Vec<Decimal> {
        let items = self
            .e
            .ok(
                Method::GET,
                "/accounting/open-items?partner_type=customer",
                json!({}),
            )
            .await;
        let items = items.as_array().unwrap();
        items.iter().map(|i| dec(&i["residual"])).collect()
    }

    async fn balance(&self, code: &str) -> Decimal {
        sqlx::query_scalar(
            "SELECT COALESCE(sum(l.debit - l.credit), 0) FROM accounting.journal_lines l
               JOIN accounting.journal_entries e ON e.id = l.entry_id
              WHERE l.company_id = $1::uuid AND l.account_id = $2::uuid AND e.status = 'posted'",
        )
        .bind(COMPANY)
        .bind(&self.accounts[code])
        .fetch_one(&self.e.db)
        .await
        .unwrap()
    }
}

/// Alpha paid `amount` for `items`.
fn from_alpha(amount: &str, items: &[&String]) -> Value {
    json!({ "amount": amount, "partner_type": "customer", "partner_id": ALPHA, "line_ids": items })
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_statement_pays_the_invoice_whose_reference_it_has(db: PgPool) {
    let b = Bank::new(db).await;
    b.e.ok(
        Method::PUT,
        "/accounting/settings",
        json!({ "mode": "export", "automatic_posting": true }),
    )
    .await;
    let invoice = b.e.draft().await;
    let (s, posted) = b.e.post(&invoice).await;
    assert_eq!(s, StatusCode::OK, "{posted}");
    let document = &posted["document"];
    let (reference, gross) = (
        text(&posted["payment_reference"]),
        text(&document["gross_total"]),
    );
    let open = b.open_items().await;
    assert_eq!(open, [q(&gross)]);

    let v = b
        .import(
            "1000.00",
            &[
                Entry("5.00", "", "Interest"),
                Entry(&gross, &reference, ""),
                Entry("-3.50", "", "Costs"),
            ],
        )
        .await;
    assert_eq!(v["statement"]["open_lines"], 3);
    assert_eq!(v["statement"]["gap"], false);
    assert_eq!(v["lines"][0]["proposal"], Value::Null);
    let proposal = &v["lines"][1]["proposal"];
    assert_eq!(proposal["confidence"], "certain", "{v}");
    assert_eq!(proposal["reason"], "reference");
    assert_eq!(
        proposal["parts"][0]["partner_name"],
        "Alpha Installaties NV"
    );
    assert_eq!(proposal["parts"][0]["documents"][0], document["number"]);

    let seen = v;
    let (s, v) = b.confirm(&seen).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["statement"]["open_lines"], 2, "{v}");
    assert_eq!(v["lines"][1]["status"], "booked");
    assert!(text(&v["lines"][1]["entry_number"]).starts_with("BNK/"));
    assert!(b.open_items().await.is_empty());
    assert_eq!(b.balance("1000").await, q(&gross));
    let paid =
        b.e.ok(
            Method::GET,
            &format!("/customer-invoices/{invoice}"),
            json!({}),
        )
        .await;
    assert_eq!(paid["document"]["payment_state"], "paid", "{paid}");

    // What was seen before is refused now; costs go to an account.
    let (s, r) = b.confirm(&seen).await;
    assert_eq!(s, StatusCode::CONFLICT, "{r}");
    assert_eq!(b.balance("1000").await, q(&gross));
    let costs = json!({ "parts": [{ "amount": "-3.50", "account_id": b.accounts["6900"], "label": "Costs" }] });
    let (s, v) = b.act(&v["lines"][2], "book", costs).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(b.balance("6900").await, q("3.50"));
    assert_eq!(b.balance("1000").await, q(&gross) - q("3.50"));

    // Undone, the invoice is open again and its movement is proposed again; it can be booked anew.
    for _ in 0..2 {
        let (s, v) = b.undo(&v["lines"][1]).await;
        assert_eq!(s, StatusCode::OK, "{v}");
        assert_eq!(v["lines"][1]["status"], "open");
        assert_eq!(v["lines"][1]["proposal"]["confidence"], "certain");
        assert_eq!(b.open_items().await, open);
        assert_eq!(b.balance("1000").await, q("-3.50"));
        let (s, v) = b.confirm(&v).await;
        assert_eq!(s, StatusCode::OK, "{v}");
        assert!(b.open_items().await.is_empty());
    }
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_file_is_imported_once_and_only_when_it_is_right(db: PgPool) {
    let b = Bank::new(db).await;
    let file = camt("EUR", "2026-04-01", "10.00", &[Entry("5.00", "", "x")]);
    assert_eq!(b.upload(SALES, &file).await.0, StatusCode::FORBIDDEN);
    let (s, v) = b.upload(ADMIN, "Date;Amount").await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{v}");
    // An account of somebody else, or in another currency, is named.
    for other in [
        file.replace(IBAN, "DE89370400440532013000"),
        file.replace("EUR", "USD"),
    ] {
        let (s, v) = b.upload(ADMIN, &other).await;
        assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{v}");
        assert!(text(&v["message"]).contains("add it first"), "{v}");
    }
    // The second statement of the file is wrong, so the first is not kept either.
    let statement = &file[file.find("<Stmt>").unwrap()..file.find("</BkToCstmrStmt>").unwrap()];
    let twice = file.replace("</Stmt>", &format!("</Stmt>{statement}"));
    let (s, v) = b.upload(ADMIN, &twice).await;
    assert_eq!(s, StatusCode::CONFLICT, "{v}");
    let list = "/accounting/bank-statements";
    let all = b.e.ok(Method::GET, list, json!({})).await;
    assert_eq!(all, json!([]));

    let (s, v) = b.upload(ADMIN, &file).await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let id = text(&v[0]["id"]);
    let (s, v) = b.upload(ADMIN, &file).await;
    assert_eq!(s, StatusCode::CONFLICT, "{v}");
    assert!(text(&v["message"]).contains("imported before"));
    // Under another number it is another statement, whose movements are here already.
    let (s, v) = b.upload(ADMIN, &file.replace("S1", "S2")).await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    assert_eq!(
        (&v[0]["duplicate_lines"], &v[0]["open_lines"]),
        (&json!(1), &json!(0))
    );
    let uri = format!("{list}/{}", text(&v[0]["id"]));
    b.e.ok(Method::DELETE, &uri, json!({})).await;

    // A statement that does not start where the last one ended is imported with a warning.
    let later = camt("EUR", "2026-04-03", "20.00", &[Entry("1.00", "", "y")]);
    let (_, v) = b.upload(ADMIN, &later).await;
    assert_eq!(v[0]["gap"], true, "{v}");
    let missing = camt("EUR", "2026-04-02", "15.00", &[Entry("5.00", "", "z")]);
    let (_, v) = b.upload(ADMIN, &missing).await;
    assert_eq!(v[0]["gap"], false, "{v}");
    let all = b.e.ok(Method::GET, list, json!({})).await;
    let gaps: Vec<&Value> = all.as_array().unwrap().iter().map(|s| &s["gap"]).collect();
    assert_eq!(gaps, [false, false, false]);

    // It can be deleted while nothing of it is booked, and then imported again.
    let line = b.statement(&id).await["lines"][0].clone();
    let costs = json!({ "parts": [{ "amount": "5.00", "account_id": b.accounts["4000"] }] });
    let (s, v) = b.act(&line, "book", costs).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let uri = format!("{list}/{id}");
    let (s, v) = b.e.call(ADMIN, Method::DELETE, &uri, json!({})).await;
    assert_eq!(s, StatusCode::CONFLICT, "{v}");
    b.undo(&line).await;
    b.e.ok(Method::DELETE, &uri, json!({})).await;
    assert_eq!(b.upload(ADMIN, &file).await.0, StatusCode::CREATED);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_movement_is_split_and_its_parts_are_checked(db: PgPool) {
    let b = Bank::new(db).await;
    let (first, second) = (b.receivable("100.00").await, b.receivable("50.00").await);
    let v = b
        .import(
            "0.00",
            &[Entry("146.00", "", "two invoices"), Entry("30.00", "", "")],
        )
        .await;
    let line = &v["lines"][0];

    let revenue = json!({ "amount": "146.00", "account_id": b.accounts["4000"] });
    let mut nobody = from_alpha("146.00", &[&first]);
    nobody["partner_id"] = json!(COMPANY);
    let mut both = from_alpha("146.00", &[&first]);
    both["account_id"] = json!(b.accounts["4000"]);
    let mut discount = from_alpha("146.00", &[&first, &second]);
    discount["discount"] = json!("5");
    let mut supplier = from_alpha("146.00", &[&first]);
    supplier["partner_type"] = json!("supplier");
    for (parts, status) in [
        (json!([]), StatusCode::UNPROCESSABLE_ENTITY),
        (
            json!([from_alpha("145.00", &[&first])]),
            StatusCode::UNPROCESSABLE_ENTITY,
        ),
        (json!([both]), StatusCode::UNPROCESSABLE_ENTITY),
        (json!([discount]), StatusCode::UNPROCESSABLE_ENTITY),
        (json!([nobody]), StatusCode::NOT_FOUND),
        (json!([supplier]), StatusCode::NOT_FOUND),
        (
            json!([from_alpha("146.00", &[&ALPHA.to_string()])]),
            StatusCode::NOT_FOUND,
        ),
    ] {
        let (s, v) = b.act(line, "book", json!({ "parts": parts })).await;
        assert_eq!(s, status, "{parts}: {v}");
    }
    assert_eq!(b.balance("1000").await, Decimal::ZERO);
    let uri = format!("/accounting/bank-lines/{}/book", text(&line["id"]));
    let body = json!({ "parts": [revenue] });
    let (s, _) = b.e.call(SALES, Method::POST, &uri, body.clone()).await;
    assert_eq!(s, StatusCode::FORBIDDEN);

    // One invoice with a discount, one with bank costs that were kept back.
    let mut with_discount = from_alpha("98.00", &[&first]);
    with_discount["discount"] = json!("2.00");
    let parts = json!([
        with_discount,
        from_alpha("50.00", &[&second]),
        { "amount": "-2.00", "account_id": b.accounts["6900"], "label": "Bank costs" },
    ]);
    let (s, v) = b.act(line, "book", json!({ "parts": parts })).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert!(b.open_items().await.is_empty());
    assert_eq!(b.balance("1000").await, q("146"));
    assert_eq!(b.balance("1100").await, Decimal::ZERO);
    assert_eq!(b.balance("6050").await, q("2"));
    assert_eq!(b.balance("6900").await, q("2"));
    let (s, again) = b.act(line, "book", body).await;
    assert_eq!(s, StatusCode::CONFLICT, "{again}");

    // The account is known now: an invoice with the amount is proposed, but not as certain.
    let third = b.receivable("30.00").await;
    let v = b.statement(&text(&v["statement"]["id"])).await;
    let proposal = &v["lines"][1]["proposal"];
    assert_eq!(proposal["reason"], "known_account", "{v}");
    assert_eq!(proposal["confidence"], "likely");
    assert_eq!(proposal["parts"][0]["line_ids"], json!([third]));
    // Without items it stays open on the account of the customer.
    let (s, v) = b
        .act(
            &v["lines"][1],
            "book",
            json!({ "parts": [from_alpha("30.00", &[])] }),
        )
        .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let mut open = b.open_items().await;
    open.sort();
    assert_eq!(open, [q("-30"), q("30")]);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_payment_registered_by_hand_is_linked(db: PgPool) {
    let b = Bank::new(db).await;
    let item = b.receivable("80.00").await;
    let paid =
        b.e.ok(
            Method::POST,
            "/accounting/payments",
            json!({ "partner_type": "customer", "partner_id": ALPHA, "amount": "80.00",
                    "journal_id": b.journals["BNK"], "date": b.today, "line_ids": [item] }),
        )
        .await;
    let v = b
        .import(
            "0.00",
            &[
                Entry("80.00", "", ""),
                Entry("80.00", "", ""),
                Entry("7.00", "", ""),
            ],
        )
        .await;
    let proposal = &v["lines"][0]["proposal"];
    assert_eq!(proposal["reason"], "registered", "{v}");
    assert_eq!(proposal["entry_number"], paid["entry_number"]);
    // There is one payment, so the second movement gets no proposal.
    assert_eq!(v["lines"][1]["proposal"], Value::Null);
    let link = json!({ "ledger_line_id": proposal["ledger_line_id"] });
    let (s, r) = b.act(&v["lines"][2], "link", link.clone()).await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{r}");
    let (s, r) = b
        .act(&v["lines"][0], "link", json!({ "ledger_line_id": item }))
        .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{r}");
    let (s, r) = b.act(&v["lines"][0], "link", link.clone()).await;
    assert_eq!(s, StatusCode::OK, "{r}");
    assert_eq!(r["lines"][0]["status"], "linked");
    assert_eq!(b.balance("1000").await, q("80"));
    let (s, r) = b.act(&v["lines"][1], "link", link).await;
    assert_eq!(s, StatusCode::CONFLICT, "{r}");
    // Undoing the link leaves the payment alone.
    let (s, r) = b.undo(&v["lines"][0]).await;
    assert_eq!(s, StatusCode::OK, "{r}");
    assert_eq!(r["lines"][0]["proposal"]["reason"], "registered");
    assert_eq!(b.balance("1000").await, q("80"));
    assert!(b.open_items().await.is_empty());
    let (s, _) = b.undo(&v["lines"][0]).await;
    assert_eq!(s, StatusCode::CONFLICT);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn an_invoice_in_dollars_is_paid_on_an_account_in_euros(db: PgPool) {
    let b = Bank::new(db).await;
    let item = b
        .book(
            "SAL",
            json!([
                { "account_id": b.accounts["1100"], "currency": "USD", "amount_currency": "100",
                  "rate": "0.90", "partner_type": "customer", "partner_id": ALPHA },
                { "account_id": b.accounts["4000"], "credit": "90" },
            ]),
        )
        .await
        .remove(0);
    let v = b
        .import("0.00", &[Entry("93.37", "", "inv 2027/000077")])
        .await;
    let part = &v["lines"][0]["proposal"]["parts"][0];
    assert_eq!(v["lines"][0]["proposal"]["confidence"], "likely", "{v}");
    assert_eq!(
        (&part["currency"], dec(&part["amount_currency"])),
        (&json!("USD"), q("100"))
    );
    let mut body = from_alpha("93.37", &[&item]);
    body["currency"] = json!("USD");
    let (s, r) = b
        .act(&v["lines"][0], "book", json!({ "parts": [body] }))
        .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{r}");
    body["amount_currency"] = json!("100");
    let (s, r) = b
        .act(&v["lines"][0], "book", json!({ "parts": [body] }))
        .await;
    assert_eq!(s, StatusCode::OK, "{r}");
    // Both currencies are settled, and the better rate is a gain.
    assert!(b.open_items().await.is_empty());
    assert_eq!(b.balance("1000").await, q("93.37"));
    assert_eq!(b.balance("1100").await, Decimal::ZERO);
    assert_eq!(b.balance("4950").await, q("-3.37"));
    let (s, r) = b.undo(&v["lines"][0]).await;
    assert_eq!(s, StatusCode::OK, "{r}");
    assert_eq!(b.balance("4950").await, Decimal::ZERO);
    assert_eq!(b.open_items().await, [q("90")]);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn an_account_in_dollars_books_at_the_rate_of_the_day(db: PgPool) {
    let b = Bank::new(db).await;
    let ledger =
        b.e.ok(
            Method::POST,
            "/accounting/accounts",
            json!({ "code": "1009", "name": "Bank USD", "kind": "asset" }),
        )
        .await;
    let journal =
        b.e.ok(
            Method::POST,
            "/accounting/journals",
            json!({ "code": "BUSD", "name": "Bank USD", "kind": "bank", "default_account_id": ledger["id"] }),
        )
        .await;
    b.e.ok(
        Method::POST,
        "/accounting/bank-accounts",
        json!({ "iban": IBAN, "currency": "usd", "journal_id": journal["id"] }),
    )
    .await;
    b.e.ok(
        Method::POST,
        "/exchange-rates",
        json!({ "currency": "USD", "rate_date": b.today, "rate": "0.93337" }),
    )
    .await;
    let (_, v) = b
        .upload(
            ADMIN,
            &camt("USD", &b.today, "0.00", &[Entry("100.01", "", "")]),
        )
        .await;
    let v = b.statement(&text(&v[0]["id"])).await;
    let parts = json!([
        { "amount": "33.34", "account_id": b.accounts["4000"] },
        { "amount": "33.34", "account_id": b.accounts["4000"] },
        { "amount": "33.33", "account_id": b.accounts["4000"] },
    ]);
    let (s, r) = b
        .act(&v["lines"][0], "book", json!({ "parts": parts }))
        .await;
    assert_eq!(s, StatusCode::OK, "{r}");
    // 100.01 at 0.93337, with the rest of a cent on the last part.
    assert_eq!(b.balance("4000").await, q("-93.35"));
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_bank_account_is_checked_and_belongs_to_its_company(db: PgPool) {
    let b = Bank::new(db).await;
    let uri = "/accounting/bank-accounts";
    let input =
        |iban: &str, journal: &str| json!({ "iban": iban, "journal_id": b.journals[journal] });
    for (body, status) in [
        (
            input("BE68539007547035", "BNK"),
            StatusCode::UNPROCESSABLE_ENTITY,
        ),
        (input(PAYER, "SAL"), StatusCode::UNPROCESSABLE_ENTITY),
        // The journal has an account already.
        (input(PAYER, "BNK"), StatusCode::CONFLICT),
    ] {
        let (s, v) = b.e.call(ADMIN, Method::POST, uri, body).await;
        assert_eq!(s, status, "{v}");
    }
    let (s, _) =
        b.e.call(SALES, Method::POST, uri, input(PAYER, "BNK"))
            .await;
    assert_eq!(s, StatusCode::FORBIDDEN);

    let list = b.e.ok(Method::GET, uri, json!({})).await;
    let main = list[0].clone();
    assert_eq!(main["currency"], "EUR");
    let v = b.import("0.00", &[Entry("5.00", "", "")]).await;
    let one = format!("{uri}/{}", text(&main["id"]));
    let mut change = input(PAYER, "BNK");
    change["version"] = main["version"].clone();
    let (s, r) = b.e.call(ADMIN, Method::PUT, &one, change.clone()).await;
    assert_eq!(s, StatusCode::CONFLICT, "{r}");
    change["iban"] = json!(IBAN);
    change["active"] = json!(false);
    let r = b.e.ok(Method::PUT, &one, change.clone()).await;
    assert_eq!(
        (&r["active"], dec(&r["last_balance"])),
        (&json!(false), q("5"))
    );
    let (s, r) = b.e.call(ADMIN, Method::PUT, &one, change).await;
    assert_eq!(s, StatusCode::CONFLICT, "an older version: {r}");
    let other = camt("EUR", &b.today, "5.00", &[Entry("1.00", "", "")]);
    assert_eq!(
        b.upload(ADMIN, &other).await.0,
        StatusCode::UNPROCESSABLE_ENTITY
    );

    // Moved to another company, nothing of it can be reached.
    let (statement, line) = (text(&v["statement"]["id"]), text(&v["lines"][0]["id"]));
    b.e.sql(
        "INSERT INTO core.companies (id, name, country_code, currency)
         VALUES ('00000000-0000-7000-8000-0000000000ff', 'Other', 'BE', 'EUR');
         UPDATE core.user_companies SET company_id = '00000000-0000-7000-8000-0000000000ff'
          WHERE user_id = (SELECT id FROM core.users WHERE email = 'admin@example.com')",
    )
    .await;
    for list in [uri, "/accounting/bank-statements"] {
        assert_eq!(b.e.ok(Method::GET, list, json!({})).await, json!([]));
    }
    let undo = format!("/accounting/bank-lines/{line}/undo");
    let book = format!("/accounting/bank-lines/{line}/book");
    let of = format!("/accounting/bank-statements/{statement}");
    for (method, uri, body) in [
        (Method::GET, of.clone(), json!({})),
        (Method::DELETE, of.clone(), json!({})),
        (
            Method::POST,
            format!("{of}/confirm"),
            json!({ "lines": [] }),
        ),
        (Method::POST, undo, json!({ "entry_id": COMPANY })),
        (Method::POST, book, json!({ "parts": [] })),
    ] {
        let (s, r) = b.e.call(ADMIN, method, &uri, body).await;
        assert_eq!(s, StatusCode::NOT_FOUND, "{uri}: {r}");
    }
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_batch_is_certain_when_every_detail_is(db: PgPool) {
    let b = Bank::new(db).await;
    b.e.ok(
        Method::PUT,
        "/accounting/settings",
        json!({ "mode": "export", "automatic_posting": true }),
    )
    .await;
    let mut details = String::new();
    let mut total = Decimal::ZERO;
    for _ in 0..2 {
        let (s, posted) = b.e.post(&b.e.draft().await).await;
        assert_eq!(s, StatusCode::OK, "{posted}");
        let gross = text(&posted["document"]["gross_total"]);
        total += q(&gross);
        details += &format!(
            "<TxDtls><AmtDtls><TxAmt><Amt Ccy=\"EUR\">{gross}</Amt></TxAmt></AmtDtls><RmtInf><Strd>\
             <CdtrRefInf><Ref>{}</Ref></CdtrRefInf></Strd></RmtInf></TxDtls>",
            text(&posted["payment_reference"])
        );
    }
    let file = camt(
        "EUR",
        &b.today,
        "0.00",
        &[Entry(&total.to_string(), "", "")],
    );
    let (from, to) = (
        file.find("<TxDtls>").unwrap(),
        file.find("</NtryDtls>").unwrap(),
    );
    let file = format!("{}{details}{}", &file[..from], &file[to..]);
    let (s, v) = b.upload(ADMIN, &file).await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let id = text(&v[0]["id"]);
    let v = b.statement(&id).await;
    let proposal = &v["lines"][0]["proposal"];
    assert_eq!(proposal["reason"], "batch", "{v}");
    assert_eq!(proposal["confidence"], "certain");
    let (s, v) = b.confirm(&v).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["statement"]["open_lines"], 0, "{v}");
    assert!(b.open_items().await.is_empty());
    assert_eq!(b.balance("1000").await, total);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_movement_whose_entry_is_reversed_in_the_ledger_is_open_again(db: PgPool) {
    let b = Bank::new(db).await;
    let v = b.import("0.00", &[Entry("5.00", "", "")]).await;
    let line = &v["lines"][0];
    let parts = json!({ "parts": [{ "amount": "5.00", "account_id": b.accounts["4000"] }] });
    let (s, r) = b.act(line, "book", parts.clone()).await;
    assert_eq!(s, StatusCode::OK, "{r}");
    let entry = text(&r["lines"][0]["entry_id"]);
    b.reverse(&entry).await;
    let id = text(&v["statement"]["id"]);
    let r = b.statement(&id).await;
    assert_eq!(r["lines"][0]["status"], "open", "{r}");
    assert_eq!(r["statement"]["open_lines"], 1);
    let (s, r) = b.act(line, "book", parts).await;
    assert_eq!(s, StatusCode::OK, "{r}");
    assert_eq!(r["lines"][0]["status"], "booked");
    assert_eq!(b.balance("1000").await, q("5"));
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn two_people_at_once_import_and_book_only_once(db: PgPool) {
    let b = Bank::new(db).await;
    let file = camt("EUR", &b.today, "0.00", &[Entry("5.00", "", "")]);
    let (one, two) = tokio::join!(b.upload(ADMIN, &file), b.upload(ADMIN, &file));
    let mut statuses = [one.0, two.0];
    statuses.sort();
    assert_eq!(statuses, [StatusCode::CREATED, StatusCode::CONFLICT]);
    let made = if one.0 == StatusCode::CREATED {
        one.1
    } else {
        two.1
    };
    let v = b.statement(&text(&made[0]["id"])).await;
    let line = &v["lines"][0];
    let parts = json!({ "parts": [{ "amount": "5.00", "account_id": b.accounts["4000"] }] });
    let (one, two) = tokio::join!(
        b.act(line, "book", parts.clone()),
        b.act(line, "book", parts.clone())
    );
    let mut statuses = [one.0, two.0];
    statuses.sort();
    assert_eq!(
        statuses,
        [StatusCode::OK, StatusCode::CONFLICT],
        "{} {}",
        one.1,
        two.1
    );
    let body = b.undo_body(line).await;
    let (one, two) = tokio::join!(
        b.act(line, "undo", body.clone()),
        b.act(line, "undo", body.clone())
    );
    let mut statuses = [one.0, two.0];
    statuses.sort();
    assert_eq!(
        statuses,
        [StatusCode::OK, StatusCode::CONFLICT],
        "{} {}",
        one.1,
        two.1
    );
    assert_eq!(b.balance("1000").await, Decimal::ZERO);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn movements_on_two_statements_are_booked_once(db: PgPool) {
    let b = Bank::new(db).await;
    let import = |file: String| {
        let b = &b;
        async move {
            let (s, v) = b.upload(ADMIN, &file).await;
            assert_eq!(s, StatusCode::CREATED, "{v}");
            v[0].clone()
        }
    };
    // The bank gives other references in the statement of the month than in that of a day.
    let month = |entries: &[(&str, &str)]| {
        let all: Vec<Entry> = entries.iter().map(|(_, a)| Entry(a, "", "")).collect();
        let mut file = camt("EUR", "2026-04-30", "0.00", &all).replacen(
            "2026-04-30</Dt></Dt></Bal>",
            "2026-04-01</Dt></Dt></Bal>",
            1,
        );
        for (i, (date, _)) in entries.iter().enumerate() {
            file = file
                .replacen(
                    "<BookgDt><Dt>2026-04-30",
                    &format!("<BookgDt><Dt>{date}"),
                    1,
                )
                .replace(&format!("BANK-{i}<"), &format!("MONTH-{i}<"));
        }
        file
    };
    let second = import(camt(
        "EUR",
        "2026-04-02",
        "0.00",
        &[Entry("5.00", "", ""), Entry("5.00", "", "")],
    ))
    .await;
    let third = import(camt(
        "EUR",
        "2026-04-03",
        "10.00",
        &[Entry("-3.50", "", "")],
    ))
    .await;
    let line = b.statement(&text(&third["id"])).await["lines"][0].clone();
    let costs = json!({ "parts": [{ "amount": "-3.50", "account_id": b.accounts["6900"] }] });
    let (s, v) = b.act(&line, "book", costs.clone()).await;
    assert_eq!(s, StatusCode::OK, "{v}");

    // Three payments of 5.00 on a day of which two are known, and one of a later day.
    let entries = [
        ("2026-04-02", "5.00"),
        ("2026-04-02", "5.00"),
        ("2026-04-02", "5.00"),
        ("2026-04-03", "-3.50"),
        ("2026-04-20", "5.00"),
    ];
    let whole = import(month(&entries)).await;
    assert_eq!(whole["duplicate_lines"], 3, "{whole}");
    assert_eq!(whole["open_lines"], 2);
    assert_eq!(whole["gap"], false);
    let id = text(&whole["id"]);
    let statuses = |v: &Value| -> Vec<String> {
        let lines = v["lines"].as_array().unwrap();
        lines.iter().map(|l| text(&l["status"])).collect()
    };
    let v = b.statement(&id).await;
    assert_eq!(
        statuses(&v),
        ["duplicate", "duplicate", "open", "duplicate", "open"]
    );
    assert_eq!(v["lines"][3]["duplicate_date"], "2026-04-03");

    // A person who knows better books it, and undoing that leaves it open.
    let (s, r) = b.act(&v["lines"][3], "book", costs).await;
    assert_eq!(s, StatusCode::OK, "{r}");
    assert_eq!(r["lines"][3]["status"], "booked");
    let (s, r) = b.undo(&v["lines"][3]).await;
    assert_eq!(s, StatusCode::OK, "{r}");
    assert_eq!(r["lines"][3]["status"], "open");

    // Without the statement of the day its movements are open here, but on one statement only.
    // The costs are still on the third.
    let quarter = month(&entries).replace("2026-04-30", "2026-06-30");
    let quarter = import(quarter).await;
    assert_eq!(quarter["duplicate_lines"], 5, "{quarter}");
    let uri = format!("/accounting/bank-statements/{}", text(&second["id"]));
    b.e.ok(Method::DELETE, &uri, json!({})).await;
    let v = b.statement(&id).await;
    assert_eq!(statuses(&v), ["open", "open", "open", "duplicate", "open"]);
    let v = b.statement(&text(&quarter["id"])).await;
    assert_eq!(statuses(&v), ["duplicate"; 5]);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_part_payment_in_euros_leaves_the_rest_of_a_dollar_invoice_open(db: PgPool) {
    let b = Bank::new(db).await;
    b.book(
        "SAL",
        json!([
            { "account_id": b.accounts["1100"], "currency": "USD", "amount_currency": "1000",
              "rate": "0.90", "partner_type": "customer", "partner_id": ALPHA },
            { "account_id": b.accounts["4000"], "credit": "900" },
        ]),
    )
    .await;
    b.e.ok(
        Method::POST,
        "/exchange-rates",
        json!({ "currency": "USD", "rate_date": b.today, "rate": "0.90" }),
    )
    .await;
    let v = b
        .import("0.00", &[Entry("450.00", "", "inv 2027/000077")])
        .await;
    let part = v["lines"][0]["proposal"]["parts"][0].clone();
    assert_eq!(dec(&part["amount_currency"]), q("500"), "{v}");
    // As the app confirms it.
    let (s, r) = b
        .act(&v["lines"][0], "book", json!({ "parts": [part] }))
        .await;
    assert_eq!(s, StatusCode::OK, "{r}");
    assert_eq!(b.open_items().await, [q("450")]);
    assert_eq!(b.balance("4950").await, Decimal::ZERO);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_required_cost_centre_is_given_with_the_account(db: PgPool) {
    let b = Bank::new(db).await;
    let dimension =
        b.e.ok(
            Method::POST,
            "/accounting/analytic-dimensions",
            json!({ "code": "centre", "name": "Cost centre" }),
        )
        .await;
    let centre =
        b.e.ok(
            Method::POST,
            "/accounting/analytic-accounts",
            json!({ "dimension_id": dimension["id"], "code": "ADM", "name": "Administration" }),
        )
        .await;
    b.e.ok(
        Method::POST,
        "/accounting/analytic-requirements",
        json!({ "dimension_id": dimension["id"], "account_id": b.accounts["6900"] }),
    )
    .await;
    let v = b.import("0.00", &[Entry("-3.50", "", "Costs")]).await;
    let line = &v["lines"][0];
    let mut part = json!({ "amount": "-3.50", "account_id": b.accounts["6900"] });
    let (s, r) = b.act(line, "book", json!({ "parts": [part] })).await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{r}");
    part["analytics"] = json!([centre["id"]]);
    let (s, r) = b.act(line, "book", json!({ "parts": [part] })).await;
    assert_eq!(s, StatusCode::OK, "{r}");
    let entry =
        b.e.ok(
            Method::GET,
            &format!("/accounting/entries/{}", text(&r["lines"][0]["entry_id"])),
            json!({}),
        )
        .await;
    assert_eq!(
        entry["lines"][1]["analytics"][0]["analytic_account_id"], centre["id"],
        "{entry}"
    );
    // The account of a partner takes none.
    let mut partner = from_alpha("-3.50", &[]);
    partner["analytics"] = json!([centre["id"]]);
    b.undo(line).await;
    let (s, r) = b.act(line, "book", json!({ "parts": [partner] })).await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{r}");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn statements_of_one_day_are_told_apart(db: PgPool) {
    let b = Bank::new(db).await;
    let day = |number: &str, opening: &str, amounts: [&str; 2]| {
        let entries = amounts.map(|a| Entry(a, "", ""));
        camt("EUR", "2026-04-01", opening, &entries)
            .replace("S1", number)
            .replace("BANK-", &format!("{number}-"))
    };
    // Both begin and end with 100.
    for (number, amounts) in [("A", ["50.00", "-50.00"]), ("B", ["5.00", "-5.00"])] {
        let (s, v) = b.upload(ADMIN, &day(number, "100.00", amounts)).await;
        assert_eq!(s, StatusCode::CREATED, "{v}");
        assert_eq!(
            (&v[0]["open_lines"], &v[0]["gap"]),
            (&json!(2), &json!(false))
        );
    }
    // The next one follows, and the one after that does not.
    let (_, v) = b.upload(ADMIN, &day("C", "100.00", ["5.00", "5.00"])).await;
    assert_eq!(v[0]["gap"], false, "{v}");
    let (_, v) = b.upload(ADMIN, &day("D", "120.00", ["1.00", "1.00"])).await;
    assert_eq!(v[0]["gap"], true, "{v}");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_person_says_which_payment_is_the_same(db: PgPool) {
    let b = Bank::new(db).await;
    let day = camt("EUR", "2026-04-02", "0.00", &[Entry("5.00", "", "one")]);
    assert_eq!(b.upload(ADMIN, &day).await.0, StatusCode::CREATED);
    // The month has two of them, under other references and with other words.
    let month = camt(
        "EUR",
        "2026-04-02",
        "0.00",
        &[Entry("5.00", "", "first"), Entry("5.00", "", "second")],
    )
    .replacen(
        "2026-04-02</Dt></Dt></Bal>",
        "2026-04-01</Dt></Dt></Bal>",
        1,
    )
    .replacen(
        "2026-04-02</Dt></Dt></Bal>",
        "2026-04-30</Dt></Dt></Bal>",
        1,
    )
    .replace("BANK-", "MONTH-");
    let (s, v) = b.upload(ADMIN, &month).await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let id = text(&v[0]["id"]);
    let v = b.statement(&id).await;
    let doubts = |v: &Value| -> Vec<(String, bool)> {
        let lines = v["lines"].as_array().unwrap();
        lines
            .iter()
            .map(|l| (text(&l["status"]), !l["possible_duplicate_date"].is_null()))
            .collect()
    };
    let open = |doubt| ("open".to_string(), doubt);
    assert_eq!(doubts(&v), [open(true), open(true)], "{v}");
    assert_eq!(v["lines"][0]["possible_duplicate_date"], "2026-04-02");

    // One is the same, so the other is new.
    let other = json!({ "duplicate_of": v["lines"][0]["id"] });
    let (s, r) = b.act(&v["lines"][1], "duplicate", other).await;
    assert_eq!(s, StatusCode::CONFLICT, "{r}");
    let same = json!({ "duplicate_of": v["lines"][1]["possible_duplicate_of"] });
    let (s, r) = b.act(&v["lines"][1], "duplicate", same.clone()).await;
    assert_eq!(s, StatusCode::OK, "{r}");
    assert_eq!(doubts(&r), [open(false), ("duplicate".into(), false)]);
    let (s, r) = b.act(&v["lines"][0], "duplicate", same).await;
    assert_eq!(s, StatusCode::CONFLICT, "{r}");

    // Or one is booked as new, so the other is the same.
    let uri = format!("/accounting/bank-statements/{id}");
    b.e.ok(Method::DELETE, &uri, json!({})).await;
    let (_, v) = b.upload(ADMIN, &month).await;
    let v = b.statement(&text(&v[0]["id"])).await;
    let costs = json!({ "parts": [{ "amount": "5.00", "account_id": b.accounts["4000"] }] });
    let (s, r) = b.act(&v["lines"][0], "book", costs).await;
    assert_eq!(s, StatusCode::OK, "{r}");
    assert_eq!(
        doubts(&r),
        [("booked".into(), false), ("duplicate".into(), false)]
    );
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_part_payment_has_the_rate_of_its_own_day(db: PgPool) {
    let b = Bank::new(db).await;
    b.book(
        "SAL",
        json!([
            { "account_id": b.accounts["1100"], "currency": "USD", "amount_currency": "100",
              "rate": "0.90", "partner_type": "customer", "partner_id": ALPHA },
            { "account_id": b.accounts["4000"], "credit": "90" },
        ]),
    )
    .await;
    for (date, rate) in [("2026-04-01", "0.80"), ("2026-04-20", "0.50")] {
        let body = json!({ "currency": "USD", "rate_date": date, "rate": rate });
        b.e.ok(Method::POST, "/exchange-rates", body).await;
    }
    let words = "inv 2027/000077";
    let file = camt(
        "EUR",
        "2026-04-30",
        "0.00",
        &[Entry("40.00", "", words), Entry("10.00", "", "")],
    )
    .replacen("<BookgDt><Dt>2026-04-30", "<BookgDt><Dt>2026-04-02", 1);
    let (_, v) = b.upload(ADMIN, &file).await;
    let v = b.statement(&text(&v[0]["id"])).await;
    // The first is of the 2nd, when a dollar was worth 0.80, and not of the last day.
    let part = &v["lines"][0]["proposal"]["parts"][0];
    assert_eq!(dec(&part["amount_currency"]), q("50"), "{v}");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn an_account_is_switched_off_after_its_journal(db: PgPool) {
    let b = Bank::new(db).await;
    let list = "/accounting/bank-accounts";
    let a = b.e.ok(Method::GET, list, json!({})).await[0].clone();
    sqlx::query("UPDATE accounting.journals SET active = false WHERE id = $1::uuid")
        .bind(text(&a["journal_id"]))
        .execute(&b.e.db)
        .await
        .unwrap();
    let uri = format!("{list}/{}", text(&a["id"]));
    let mut body = json!({ "iban": a["iban"], "currency": "EUR", "name": "Main",
        "journal_id": a["journal_id"], "active": true, "version": a["version"] });
    let (s, v) = b.e.call(ADMIN, Method::PUT, &uri, body.clone()).await;
    assert!(s.is_client_error(), "{v}");
    body["active"] = json!(false);
    let (s, v) = b.e.call(ADMIN, Method::PUT, &uri, body).await;
    assert_eq!((s, &v["active"]), (StatusCode::OK, &json!(false)), "{v}");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_booking_that_is_restored_in_the_ledger_is_not_booked_again(db: PgPool) {
    let b = Bank::new(db).await;
    let item = b.receivable("5.00").await;
    let v = b.import("0.00", &[Entry("5.00", "", "")]).await;
    let line = &v["lines"][0];
    let parts = json!({ "parts": [from_alpha("5.00", &[&item])] });
    let (s, r) = b.act(line, "book", parts.clone()).await;
    assert_eq!(s, StatusCode::OK, "{r}");
    let entry = text(&r["lines"][0]["entry_id"]);
    let unmatch = |entry: String| {
        let b = &b;
        async move {
            let matches: Vec<String> = sqlx::query_scalar(
                "SELECT DISTINCT r.reconciliation_id::text FROM accounting.reconciliation_lines r
                   JOIN accounting.journal_lines l ON l.id = r.line_id WHERE l.entry_id = $1::uuid",
            )
            .bind(entry)
            .fetch_all(&b.e.db)
            .await
            .unwrap();
            for m in matches {
                let uri = format!("/accounting/reconciliations/{m}");
                b.e.ok(Method::DELETE, &uri, json!({})).await;
            }
        }
    };
    unmatch(entry.clone()).await;
    let reversal = b.reverse(&entry).await;
    let id = text(&v["statement"]["id"]);
    assert_eq!(b.statement(&id).await["lines"][0]["status"], "open");
    unmatch(reversal.clone()).await;
    b.reverse(&reversal).await;
    assert_eq!(b.balance("1000").await, q("5"));

    let r = b.statement(&id).await;
    assert_eq!(r["lines"][0]["status"], "booked", "{r}");
    assert_eq!(r["statement"]["open_lines"], 0);
    let (s, r) = b.act(line, "book", parts.clone()).await;
    assert_eq!(s, StatusCode::CONFLICT, "{r}");
    // Undoing it reverses what is in force, and only the invoice is open then.
    let (s, r) = b.undo(line).await;
    assert_eq!(s, StatusCode::OK, "{r}");
    assert_eq!(b.balance("1000").await, Decimal::ZERO);
    assert_eq!(b.open_items().await, [q("5")]);
    let (s, r) = b.act(line, "book", parts).await;
    assert_eq!(s, StatusCode::OK, "{r}");
    assert!(b.open_items().await.is_empty());
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn an_undo_is_of_the_entry_that_was_looked_at(db: PgPool) {
    let b = Bank::new(db).await;
    let v = b.import("0.00", &[Entry("5.00", "", "")]).await;
    let line = &v["lines"][0];
    let parts = json!({ "parts": [{ "amount": "5.00", "account_id": b.accounts["4000"] }] });
    assert_eq!(b.act(line, "book", parts.clone()).await.0, StatusCode::OK);
    let seen = b.undo_body(line).await;
    assert_eq!(b.undo(line).await.0, StatusCode::OK);
    assert_eq!(b.act(line, "book", parts).await.0, StatusCode::OK);
    let (s, r) = b.act(line, "undo", seen).await;
    assert_eq!(s, StatusCode::CONFLICT, "{r}");
    assert_eq!(b.balance("1000").await, q("5"));
}
