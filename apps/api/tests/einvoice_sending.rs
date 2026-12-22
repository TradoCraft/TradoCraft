//! Sending electronic invoices (ADR 0134) through the real Recommand adapter to a server that
//! behaves like it. Whatever goes wrong on the way, the provider must end up with one invoice.

mod common;

use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, Method, StatusCode};
use axum::response::IntoResponse;
use axum::{Json, Router};
use common::invoicing::{text, Env, ADMIN, ALPHA, COMPANY, SALES, VIEWER};
use serde_json::{json, Value};
use sqlx::PgPool;
use tradocraft_finance::access_point::Recommand;
use tradocraft_finance::einvoice_sending::{notify, run_due, Accounts, Report, Verified};
use uuid::Uuid;

/// How the provider answers one send.
enum Answer {
    /// Takes the invoice, but the answer comes too late.
    TooLate,
    /// Does nothing with it.
    Status(u16, Value),
}

#[derive(Default)]
struct Provider {
    /// What it took: id, number, recipient, XML.
    documents: Vec<(String, String, String, String)>,
    /// What it answered under a key, and to which request.
    keys: HashMap<String, (Value, Value)>,
    /// What to answer to the next sends; nothing means taking them.
    answers: VecDeque<Answer>,
    /// The list does not show what it took.
    hides: bool,
    /// The key belongs to a real account instead of a playground.
    real: bool,
    delivery: Option<Value>,
    calls: usize,
    sends: usize,
}

#[derive(Clone, Default)]
struct Fake(Arc<Mutex<Provider>>);

const AUTH: &str = "Basic a2V5Omh1c2g="; // key:hush

impl Fake {
    fn with<T>(&self, f: impl FnOnce(&mut Provider) -> T) -> T {
        f(&mut self.0.lock().unwrap())
    }

    fn next(&self, answer: Answer) {
        self.with(|p| p.answers.push_back(answer));
    }

    fn count(&self) -> usize {
        self.with(|p| p.documents.len())
    }

    async fn start(&self) -> Recommand {
        use axum::routing::{get, post};
        let app = Router::new()
            .route("/api/v1/companies/{id}", get(company))
            .route("/api/v1/companies/{id}/identifiers", get(identifiers))
            .route("/api/v1/playgrounds/current", get(playground))
            .route("/api/v1/{company}/send", post(send))
            .route("/api/v1/documents", get(list))
            .route("/api/v1/documents/{id}", get(document))
            .with_state(self.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}/api/v1", listener.local_addr().unwrap());
        tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        Recommand::with_url(&url, Duration::from_millis(700))
    }
}

fn allowed(headers: &HeaderMap) -> bool {
    headers
        .get("authorization")
        .is_some_and(|v| v.as_bytes() == AUTH.as_bytes())
}

fn describe(p: &Provider, d: &(String, String, String, String)) -> Value {
    let delivery = p.delivery.clone().unwrap_or(json!({ "status": "pending" }));
    let mut peppol = json!({ "channel": "peppol" });
    for (k, v) in delivery.as_object().unwrap() {
        peppol[k] = v.clone();
    }
    json!({ "id": d.0, "receiverId": d.2, "parsed": { "invoiceNumber": d.1 },
            "deliveryStatus": delivery["status"], "deliveries": [peppol] })
}

async fn company(
    State(fake): State<Fake>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> (StatusCode, Json<Value>) {
    fake.with(|p| p.calls += 1);
    if !allowed(&headers) {
        let errors = json!({ "success": false, "errors": { "root": ["Unauthorized"] } });
        return (StatusCode::UNAUTHORIZED, Json(errors));
    }
    let number = if id == "c_ours" {
        "0123456749"
    } else {
        "0403170701"
    };
    let company =
        json!({ "id": id, "name": "Somebody", "enterpriseNumber": number, "vatNumber": null });
    (
        StatusCode::OK,
        Json(json!({ "success": true, "company": company })),
    )
}

async fn identifiers(headers: HeaderMap) -> Json<Value> {
    assert!(allowed(&headers));
    Json(json!({ "success": true,
                 "identifiers": [{ "scheme": "0088", "identifier": "5412345000013" }] }))
}

async fn playground(State(fake): State<Fake>, headers: HeaderMap) -> (StatusCode, Json<Value>) {
    assert!(allowed(&headers));
    if fake.with(|p| p.real) {
        let errors = json!({ "success": false, "errors": { "root": ["Playground not found"] } });
        return (StatusCode::NOT_FOUND, Json(errors));
    }
    let playground = json!({ "id": "team_1", "isPlayground": true, "useTestNetwork": false });
    (
        StatusCode::OK,
        Json(json!({ "success": true, "playground": playground })),
    )
}

async fn send(
    State(fake): State<Fake>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> axum::response::Response {
    assert!(allowed(&headers));
    let key = headers["idempotency-key"].to_str().unwrap().to_string();
    let (reply, late) = fake.with(|p| {
        p.calls += 1;
        p.sends += 1;
        if let Some((before, answer)) = p.keys.get(&key) {
            assert_eq!(before, &body, "a repeated attempt sends the same bytes");
            return ((StatusCode::OK, answer.clone()), false);
        }
        let late = match p.answers.pop_front() {
            Some(Answer::Status(status, body)) => {
                return ((StatusCode::from_u16(status).unwrap(), body), false)
            }
            Some(Answer::TooLate) => true,
            None => false,
        };
        let xml = text(&body["document"]);
        let number = xml.split("<cbc:ID>").nth(1).unwrap();
        let number = number.split('<').next().unwrap().to_string();
        let id = format!("doc_{}", p.documents.len() + 1);
        let d = (id, number, text(&body["recipient"]), xml);
        let mut answer = describe(p, &d);
        answer["success"] = json!(true);
        p.documents.push(d);
        p.keys.insert(key, (body, answer.clone()));
        ((StatusCode::OK, answer), late)
    });
    if late {
        tokio::time::sleep(Duration::from_secs(3)).await;
    }
    (reply.0, Json(reply.1)).into_response()
}

async fn list(
    State(fake): State<Fake>,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
) -> Json<Value> {
    assert!(allowed(&headers));
    assert_eq!(query["companyId"], "c_ours");
    assert_eq!(query["direction"], "outgoing");
    fake.with(|p| {
        p.calls += 1;
        let found: Vec<Value> = p
            .documents
            .iter()
            .filter(|d| !p.hides && d.1.contains(&query["search"]))
            .map(|d| describe(p, d))
            .collect();
        Json(json!({ "success": true, "documents": found }))
    })
}

async fn document(
    State(fake): State<Fake>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Json<Value> {
    assert!(allowed(&headers));
    fake.with(|p| {
        p.calls += 1;
        let d = p.documents.iter().find(|d| d.0 == id).unwrap();
        Json(json!({ "success": true, "document": describe(p, d) }))
    })
}

fn secret(company: Uuid, reference: &str, host: &str) -> Option<String> {
    assert_eq!(host, "127.0.0.1");
    (company.to_string() == COMPANY && reference == "PEPPOL").then(|| "key:hush".into())
}

struct Sending {
    e: Env,
    fake: Fake,
    access: Recommand,
    /// What the running worker has checked.
    verified: tokio::sync::Mutex<Verified>,
}

impl Sending {
    async fn new(db: PgPool) -> Self {
        let fake = Fake::default();
        let access = fake.start().await;
        let s = Self {
            e: Env::new(db).await,
            fake,
            access,
            verified: Default::default(),
        };
        let saved = s.connect(json!({})).await;
        assert_eq!(saved["needs_test_account"], true);
        s
    }

    async fn connect(&self, change: Value) -> Value {
        let mut input = json!({ "provider_company_id": "c_ours", "secret_ref": "PEPPOL",
                                "test_account": true, "active": true });
        for (k, v) in change.as_object().unwrap() {
            input[k] = v.clone();
        }
        self.e
            .ok(Method::PUT, "/finance/einvoice-settings/connection", input)
            .await
    }

    async fn connection(&self) -> Value {
        self.e
            .ok(
                Method::GET,
                "/finance/einvoice-settings/connection",
                json!({}),
            )
            .await
    }

    /// Settles the transmission the invoice shows now.
    async fn resolve(&self, id: &str, outcome: &str) -> (StatusCode, Value) {
        let shown = self.e.state(id).await["transmission"]["id"].clone();
        let body = json!({ "outcome": outcome, "transmission_id": shown });
        self.act(id, "resolve", body).await
    }

    /// Sends it to the address the invoice shows now.
    async fn send(&self, id: &str) -> (StatusCode, Value) {
        let shown = self.e.state(id).await["recipient_id"].clone();
        let body = json!({ "recipient_id": shown.as_str().unwrap_or_default() });
        self.act(id, "send", body).await
    }

    async fn act(&self, id: &str, action: &str, body: Value) -> (StatusCode, Value) {
        let uri = format!("/customer-invoices/{id}/einvoice/{action}");
        self.e.call(ADMIN, Method::POST, &uri, body).await
    }

    /// A posted invoice.
    async fn posted(&self) -> String {
        let id = self.e.draft().await;
        let (status, posted) = self.e.post(&id).await;
        assert_eq!(status, StatusCode::OK, "{posted}");
        id
    }

    /// A posted invoice in the queue.
    async fn queued(&self) -> String {
        let id = self.posted().await;
        let (status, state) = self.send(&id).await;
        assert_eq!(status, StatusCode::OK, "{state}");
        assert_eq!(state["transmission"]["status"], "queued");
        id
    }

    async fn pass(&self) -> Report {
        self.pass_with("key:hush").await
    }

    /// A pass of a worker that has this secret.
    async fn pass_with(&self, key: &'static str) -> Report {
        let find = move |c: Uuid, r: &str, h: &str| secret(c, r, h).map(|_| key.to_string());
        let mut verified = self.verified.lock().await;
        run_due(
            &self.e.db,
            &self.access,
            &find,
            Accounts::Test,
            &mut verified,
        )
        .await
        .unwrap()
    }

    async fn live_pass(&self) -> Report {
        let mut verified = Verified::default();
        run_due(
            &self.e.db,
            &self.access,
            &secret,
            Accounts::Live,
            &mut verified,
        )
        .await
        .unwrap()
    }

    /// The worker stops and starts.
    async fn restart(&self) {
        *self.verified.lock().await = Verified::default();
    }

    /// Lets time go by for everything that waits.
    async fn due(&self) {
        self.e
            .sql(
                "UPDATE finance.einvoice_transmissions SET next_try_at = now() WHERE next_try_at IS NOT NULL",
            )
            .await;
    }

    async fn status(&self, id: &str) -> String {
        text(&self.e.state(id).await["transmission"]["status"])
    }

    async fn listed(&self, query: &str) -> Vec<Value> {
        let uri = format!("/customer-invoices{query}");
        let list = self.e.ok(Method::GET, &uri, json!({})).await;
        list.as_array().unwrap().clone()
    }
}

fn history(state: &Value) -> Vec<String> {
    let events = state["history"].as_array().unwrap();
    events.iter().map(|e| text(&e["status"])).collect()
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn an_invoice_is_sent_once_and_followed_until_it_arrives(db: PgPool) {
    let s = Sending::new(db).await;
    let id = s.posted().await;
    let state = s.e.state(&id).await;
    assert_eq!(state["connected"], true);
    assert_eq!(state["can_send"], true, "{state}");
    let listed = s.listed("?einvoice_attention=true").await;
    assert_eq!(listed[0]["einvoice_status"], "not_sent");

    for user in [SALES, VIEWER] {
        let uri = format!("/customer-invoices/{id}/einvoice/send");
        let body = json!({ "recipient_id": "0208:0000000097" });
        let (status, _) = s.e.call(user, Method::POST, &uri, body).await;
        assert_eq!(status, StatusCode::FORBIDDEN);
    }
    // A double click.
    let (a, b) = tokio::join!(s.send(&id), s.send(&id));
    let mut statuses = [a.0, b.0];
    statuses.sort();
    assert_eq!(statuses, [StatusCode::OK, StatusCode::CONFLICT]);
    assert!(s.listed("?einvoice_attention=true").await.is_empty());

    // Two workers at once.
    let (mut one, mut two) = (Verified::default(), Verified::default());
    let (a, b) = tokio::join!(
        run_due(&s.e.db, &s.access, &secret, Accounts::Test, &mut one),
        run_due(&s.e.db, &s.access, &secret, Accounts::Test, &mut two),
    );
    let (a, b) = (a.unwrap(), b.unwrap());
    assert_eq!(a.accepted + b.accepted, 1, "{a:?} {b:?}");
    let state = s.e.state(&id).await;
    assert_eq!(state["transmission"]["status"], "accepted", "{state}");
    assert_eq!(state["transmission"]["provider_document_id"], "doc_1");
    assert_eq!(state["can_send"], false);
    let xml = s.e.xml("sent", &id).await;
    s.fake.with(|p| {
        assert_eq!(p.sends, 1);
        assert_eq!(p.documents[0].2, "0208:0000000097");
        assert_eq!(p.documents[0].3, xml, "what is stored is what was sent");
    });

    s.due().await;
    assert_eq!(s.pass().await.delivered, 0, "still on its way");
    s.fake
        .with(|p| p.delivery = Some(json!({ "status": "delivered" })));
    let (status, _) = s.act(&id, "retry", json!({})).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(s.pass().await.delivered, 1);
    let state = s.e.state(&id).await;
    assert_eq!(
        history(&state),
        ["queued", "sending", "accepted", "delivered"]
    );
    assert!(state["history"][0]["user_name"].is_string());
    assert!(state["history"][1]["user_name"].is_null());
    assert!(state["transmission"]["next_try_at"].is_null());

    // Finished: nothing more is asked, and it cannot be sent again.
    let calls = s.fake.with(|p| p.calls);
    s.pass().await;
    assert_eq!(s.fake.with(|p| p.calls), calls);
    assert_eq!(s.send(&id).await.0, StatusCode::CONFLICT);
    let other = json!({ "method": "email", "delivered_on": "2026-01-01" });
    assert_eq!(
        s.act(&id, "record-delivery", other).await.0,
        StatusCode::CONFLICT
    );
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_lost_answer_never_sends_twice(db: PgPool) {
    let s = Sending::new(db).await;
    // The provider took it, and says so when it is looked up.
    let id = s.queued().await;
    s.fake.next(Answer::TooLate);
    assert_eq!(s.pass().await.unknown, 1);
    assert_eq!(s.status(&id).await, "unknown");
    s.due().await;
    assert_eq!(s.pass().await.accepted, 1);
    assert_eq!(s.fake.with(|p| (p.documents.len(), p.sends)), (1, 1));

    // It took it but does not list it yet: the same key gives the first answer.
    let id = s.queued().await;
    s.fake.next(Answer::TooLate);
    s.fake.with(|p| p.hides = true);
    s.pass().await;
    assert_eq!(s.status(&id).await, "unknown");
    s.due().await;
    s.pass().await;
    assert_eq!(s.status(&id).await, "accepted");
    assert_eq!(s.fake.with(|p| (p.documents.len(), p.sends)), (2, 3));

    // A gateway in between fails, and the invoice never got there: it is sent under the same key.
    let id = s.queued().await;
    s.fake.next(Answer::Status(502, json!("bad gateway")));
    s.pass().await;
    assert_eq!(s.status(&id).await, "unknown");
    // A refusal now says nothing about the first attempt.
    s.fake
        .next(Answer::Status(400, json!({ "success": false })));
    s.due().await;
    s.pass().await;
    assert_eq!(s.status(&id).await, "unknown");
    s.due().await;
    s.pass().await;
    assert_eq!(s.status(&id).await, "accepted");
    assert_eq!(s.fake.count(), 3);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_worker_that_dies_while_sending_leaves_no_doubt_behind(db: PgPool) {
    let s = Sending::new(db).await;
    // Died after the provider took it.
    let id = s.queued().await;
    s.pass().await;
    let died = "UPDATE finance.einvoice_transmissions SET status = 'sending', provider_document_id = NULL,
                    next_try_at = now() - interval '6 minutes', busy_until = now() + interval '1 minute'
                WHERE status = 'accepted'";
    s.e.sql(died).await;
    s.e.sql("DELETE FROM finance.einvoice_events WHERE status = 'accepted'")
        .await;
    // Not while that worker may still be busy.
    assert_eq!(s.pass().await, Report::default());
    assert_eq!(s.resolve(&id, "delivered").await.0, StatusCode::CONFLICT);
    s.e.sql("UPDATE finance.einvoice_transmissions SET busy_until = now()")
        .await;
    assert_eq!(s.pass().await.accepted, 1);
    assert_eq!(s.fake.count(), 1);
    assert_eq!(
        history(&s.e.state(&id).await),
        ["queued", "sending", "unknown", "accepted"]
    );

    // Died before it sent anything.
    let id = s.queued().await;
    s.e.sql(
        "UPDATE finance.einvoice_transmissions SET status = 'sending', attempts = 1, first_attempt_at = now(),
             busy_until = now() WHERE status = 'queued'",
    )
    .await;
    assert_eq!(s.pass().await.accepted, 1);
    assert_eq!(s.status(&id).await, "accepted");
    assert_eq!(s.fake.count(), 2);

    // Died, and the account stopped working too: a person can still settle it.
    let id = s.queued().await;
    s.e.sql(
        "UPDATE finance.einvoice_transmissions SET status = 'sending', attempts = 1, first_attempt_at = now(),
             busy_until = now() WHERE status = 'queued'",
    )
    .await;
    s.e.sql("UPDATE finance.einvoice_connections SET secret_ref = 'GONE', checked_at = NULL")
        .await;
    assert_eq!(s.pass().await.accounts_failed, 1);
    assert_eq!(s.status(&id).await, "unknown");
    assert_eq!(s.resolve(&id, "delivered").await.0, StatusCode::OK);
    assert_eq!(s.status(&id).await, "delivered");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn once_the_key_has_expired_a_person_decides(db: PgPool) {
    let s = Sending::new(db).await;
    let id = s.queued().await;
    s.fake.next(Answer::Status(504, Value::Null));
    s.pass().await;
    let age = |hours: u32| {
        format!(
            "UPDATE finance.einvoice_transmissions
             SET first_attempt_at = now() - interval '{hours} hours', next_try_at = now()"
        )
    };
    s.e.sql(&age(2)).await;
    s.pass().await;
    assert_eq!(s.fake.with(|p| p.sends), 1, "only looked up");
    let state = s.e.state(&id).await;
    assert_eq!(state["transmission"]["status"], "unknown");
    assert!(state["transmission"]["next_try_at"].is_string());
    assert_eq!(s.listed("?einvoice_attention=true").await.len(), 1);
    assert_eq!(notify(&s.e.db, Accounts::Test).await.unwrap(), 0);

    s.e.sql(&age(30)).await;
    s.pass().await;
    let state = s.e.state(&id).await;
    assert!(state["transmission"]["next_try_at"].is_null(), "{state}");
    assert_eq!(notify(&s.e.db, Accounts::Live).await.unwrap(), 0);
    assert_eq!(notify(&s.e.db, Accounts::Test).await.unwrap(), 1);
    assert_eq!(notify(&s.e.db, Accounts::Test).await.unwrap(), 0, "once");
    let mail: String = sqlx::query_scalar(
        "SELECT body FROM core.mail_outbox WHERE to_address = $1 ORDER BY created_at DESC LIMIT 1",
    )
    .bind(ADMIN)
    .fetch_one(&s.e.db)
    .await
    .unwrap();
    assert!(mail.contains("-000001"), "{mail}");

    // It cannot be sent before somebody says that it did not go out.
    assert_eq!(s.send(&id).await.0, StatusCode::CONFLICT);
    let (status, state) = s.resolve(&id, "not_sent").await;
    assert_eq!(status, StatusCode::OK, "{state}");
    assert_eq!(state["transmission"]["status"], "failed");
    assert_eq!(s.send(&id).await.0, StatusCode::OK);
    // Somebody who still looks at the first attempt does not settle the second.
    let stale = json!({ "outcome": "not_sent", "transmission_id": state["transmission"]["id"] });
    assert_eq!(s.act(&id, "resolve", stale).await.0, StatusCode::CONFLICT);
    assert_eq!(s.status(&id).await, "queued");
    s.pass().await;
    assert_eq!(s.status(&id).await, "accepted");
    assert_eq!(s.fake.count(), 1);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_busy_provider_is_tried_later_and_a_refusal_waits_for_a_person(db: PgPool) {
    let s = Sending::new(db).await;
    let id = s.queued().await;
    for answer in [
        Answer::Status(429, Value::Null),
        Answer::Status(
            500,
            json!({ "success": false, "errors": { "root": ["oops"] } }),
        ),
    ] {
        s.fake.next(answer);
        s.due().await;
        s.pass().await;
        assert_eq!(s.status(&id).await, "queued");
        assert_eq!(s.pass().await, Report::default(), "not yet");
    }
    s.due().await;
    s.pass().await;
    assert_eq!(s.status(&id).await, "accepted");
    assert_eq!(s.fake.count(), 1);

    // The recipient is not on Peppol.
    let id = s.queued().await;
    s.fake.next(Answer::Status(
        422,
        json!({ "success": false, "errors": { "root": ["Not registered."] }, "outcomeUnknown": false,
                "deliveryFailure": { "channel": "peppol", "category": "recipient_not_found" } }),
    ));
    assert_eq!(s.pass().await.failed, 1);
    let state = s.e.state(&id).await;
    assert_eq!(state["transmission"]["status"], "failed");
    assert_eq!(state["transmission"]["error_code"], "recipient_not_found");
    assert_eq!(state["can_send"], true);
    assert_eq!(s.listed("?einvoice_attention=true").await.len(), 1);

    let post = json!({ "method": "post", "delivered_on": "2026-01-05T00:00:00.000", "note": "Registered letter" });
    let (status, state) = s.act(&id, "record-delivery", post).await;
    assert_eq!(status, StatusCode::OK, "{state}");
    assert_eq!(state["other_delivery"]["note"], "Registered letter");
    // The app sends a day with a time.
    assert_eq!(state["other_delivery"]["delivered_on"], "2026-01-05");
    assert!(s.listed("?einvoice_attention=true").await.is_empty());
    let bad = json!({ "method": "pigeon", "delivered_on": "2026-01-05" });
    assert_eq!(
        s.act(&id, "record-delivery", bad).await.0,
        StatusCode::UNPROCESSABLE_ENTITY
    );

    // The address was wrong: corrected, it goes out as a new version with the same number.
    s.e.sql(&format!(
        "UPDATE crm.customers SET peppol_id = '0208:0403170701' WHERE id = '{ALPHA}'"
    ))
    .await;
    assert_eq!(s.send(&id).await.0, StatusCode::OK);
    s.fake.with(|p| {
        p.delivery = Some(
            json!({ "status": "failed", "failure": { "category": "transport", "message": "gone" } }),
        )
    });
    assert_eq!(s.pass().await.failed, 1);
    let state = s.e.state(&id).await;
    assert_eq!(state["transmission"]["status"], "rejected");
    assert_eq!(s.fake.with(|p| p.documents[1].2.clone()), "0208:0403170701");

    // Sent again after the rejection, and the answer is lost: the rejected one is not taken for it.
    s.fake.with(|p| p.delivery = None);
    assert_eq!(s.send(&id).await.0, StatusCode::OK);
    s.fake.next(Answer::Status(502, Value::Null));
    s.pass().await;
    s.due().await;
    s.pass().await;
    let state = s.e.state(&id).await;
    assert_eq!(state["transmission"]["provider_document_id"], "doc_3");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn posting_queues_when_the_company_wants_that(db: PgPool) {
    let s = Sending::new(db).await;
    s.connect(json!({ "auto_send": true })).await;
    let id = s.posted().await;
    assert_eq!(s.status(&id).await, "queued");
    // A person can still take it back.
    let (status, state) = s.resolve(&id, "not_sent").await;
    assert_eq!(status, StatusCode::OK, "{state}");
    assert_eq!(s.pass().await, Report::default());
    assert_eq!(s.fake.with(|p| p.sends), 0);

    // An incomplete invoice is posted all the same without the switch, and listed.
    s.e.sql("UPDATE inventory.uoms SET unece_code = NULL").await;
    let id = s.posted().await;
    let state = s.e.state(&id).await;
    assert!(state["transmission"].is_null(), "{state}");
    assert_eq!(state["can_send"], false);
    let attention = s.listed("?einvoice_attention=true").await;
    assert!(attention
        .iter()
        .any(|d| d["id"] == json!(id) && d["einvoice_status"] == "not_sent"));
    assert_eq!(s.send(&id).await.0, StatusCode::UNPROCESSABLE_ENTITY);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn an_account_that_does_not_work_holds_everything_back(db: PgPool) {
    let s = Sending::new(db).await;
    let id = s.queued().await;
    let uri = "/finance/einvoice-settings/connection";
    for user in [SALES, VIEWER] {
        assert_eq!(
            s.e.call(user, Method::GET, uri, json!({})).await.0,
            StatusCode::FORBIDDEN
        );
    }
    for (change, problem) in [
        (json!({ "secret_ref": "OTHER" }), "EINVOICE_SECRET_OTHER"),
        (json!({ "provider_company_id": "c_theirs" }), "Somebody"),
    ] {
        assert!(s.connect(change).await["checked_at"].is_null());
        assert_eq!(s.pass().await.accounts_failed, 1);
        let shown = text(&s.connection().await["last_error"]);
        assert!(shown.contains(problem), "{shown}");
        assert_eq!(s.status(&id).await, "queued");
    }
    assert_eq!(s.fake.with(|p| p.sends), 0);

    // A real account that is saved as a test account.
    s.fake.with(|p| p.real = true);
    s.connect(json!({})).await;
    assert_eq!(s.pass().await.accounts_failed, 1);
    let shown = text(&s.connection().await["last_error"]);
    assert!(shown.contains("real account"), "{shown}");
    assert_eq!(s.fake.with(|p| p.sends), 0);
    // And a test account that is saved as a real one, in a live environment.
    s.fake.with(|p| p.real = false);
    s.e.sql("UPDATE finance.einvoice_connections SET test_account = false, checked_at = NULL")
        .await;
    let live = s.live_pass().await;
    assert_eq!(live.accounts_failed, 1);
    assert_eq!(s.fake.with(|p| p.sends), 0);

    s.connect(json!({})).await;
    // The key is withdrawn just when it is used: the invoice waits, and the account is reported.
    s.fake.next(Answer::Status(401, Value::Null));
    let report = s.pass().await;
    assert_eq!((report.accounts_failed, report.failed), (1, 0));
    assert_eq!(s.status(&id).await, "queued");
    assert!(s.connection().await["last_error"].is_string());
    s.connect(json!({})).await;
    s.due().await;
    assert_eq!(s.pass().await.accepted, 1);
    assert!(s.connection().await["last_ok_at"].is_string());

    // What is under way belongs to this account.
    let other = json!({ "provider_company_id": "c_new", "secret_ref": "PEPPOL", "test_account": true, "active": true });
    let (status, v) = s.e.call(ADMIN, Method::PUT, uri, other).await;
    assert_eq!(status, StatusCode::CONFLICT, "{v}");
    for bad in [
        json!({ "provider_company_id": "../teams", "secret_ref": "PEPPOL" }),
        json!({ "provider_company_id": "c_ours", "secret_ref": "peppol" }),
        json!({ "provider_company_id": "c_ours", "secret_ref": "PEPPOL", "active": true }),
    ] {
        let (status, v) = s.e.call(ADMIN, Method::PUT, uri, bad).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{v}");
    }
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_copy_of_the_database_sends_nothing(db: PgPool) {
    let s = Sending::new(db).await;
    let id = s.queued().await;
    // A live worker leaves test accounts alone, and the other way round.
    let live = s.live_pass().await;
    assert_eq!(live, Report::default());
    s.e.sql("UPDATE finance.einvoice_connections SET test_account = false")
        .await;
    assert_eq!(s.pass().await, Report::default());
    assert_eq!(s.fake.with(|p| p.calls), 0);

    s.e.sql(include_str!(
        "../../../scripts/envctl.d/scrub_credentials.sql"
    ))
    .await;
    assert_eq!(s.connection().await["provider_company_id"], "");
    let state = s.e.state(&id).await;
    assert_eq!(state["connected"], false);
    assert_eq!(state["transmission"]["status"], "failed");
    // Even with an account of its own.
    s.connect(json!({})).await;
    assert_eq!(s.pass().await, Report::default());
    assert_eq!(s.fake.with(|p| p.sends), 0);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_queued_invoice_from_a_restored_backup_is_looked_up_first(db: PgPool) {
    let s = Sending::new(db).await;
    let id = s.queued().await;
    s.pass().await;
    // The backup was made before it was sent, hours ago.
    s.e.sql(
        "UPDATE finance.einvoice_transmissions SET status = 'queued', provider_document_id = NULL, attempts = 0,
             first_attempt_at = NULL, next_try_at = now(), created_at = now() - interval '9 hours'",
    )
    .await;
    s.fake.with(|p| p.keys.clear());
    s.pass().await;
    assert_eq!(s.status(&id).await, "accepted");
    assert_eq!(s.fake.with(|p| (p.documents.len(), p.sends)), (1, 1));
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn another_kind_of_address_has_to_be_registered_at_the_provider(db: PgPool) {
    let s = Sending::new(db).await;
    s.e.settings(json!({ "peppol_id": "0088:4006381333931" }))
        .await;
    let id = s.queued().await;
    assert_eq!(s.pass().await.accounts_failed, 1);
    assert_eq!(s.status(&id).await, "queued");

    s.e.settings(json!({ "peppol_id": "0088:5412345000013" }))
        .await;
    s.connect(json!({})).await;
    // The account is right now, but this invoice still has the old address of the sender.
    assert_eq!(s.pass().await.failed, 1);
    assert_eq!(s.fake.with(|p| p.sends), 0);
    let state = s.e.state(&id).await;
    assert_eq!(state["transmission"]["error_code"], "sender_not_registered");
    assert_eq!(s.send(&id).await.0, StatusCode::OK);
    assert_eq!(s.pass().await.accepted, 1);
    s.fake
        .with(|p| assert!(p.documents[0].3.contains("5412345000013")));

    // An older address that is the company's too is fine.
    s.queued().await;
    s.e.settings(json!({ "peppol_id": "0208:0123456749" }))
        .await;
    s.restart().await;
    assert_eq!(s.pass().await.accepted, 1);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn an_invoice_goes_only_to_the_address_that_was_seen(db: PgPool) {
    let s = Sending::new(db).await;
    // Nothing is stored yet, so it is written when it is sent.
    let id = s.posted().await;
    let seen = json!({ "recipient_id": s.e.state(&id).await["recipient_id"] });
    s.e.sql(&format!(
        "UPDATE crm.customers SET peppol_id = '0088:5412345000013' WHERE id = '{ALPHA}'"
    ))
    .await;
    let (status, answer) = s.act(&id, "send", seen).await;
    assert_eq!(status, StatusCode::CONFLICT, "{answer}");
    let state = s.e.state(&id).await;
    assert!(state["transmission"].is_null() && state["written_at"].is_null());
    assert_eq!(state["recipient_id"], "0088:5412345000013");
    assert_eq!(s.send(&id).await.0, StatusCode::OK);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_address_shown_is_the_one_it_goes_to(db: PgPool) {
    let s = Sending::new(db).await;
    s.e.settings(json!({ "required_to_post": true })).await;
    let id = s.posted().await;
    let shown = s.e.state(&id).await["recipient_id"].clone();
    s.e.sql(&format!(
        "UPDATE crm.customers SET peppol_id = '0088:5412345000013' WHERE id = '{ALPHA}'"
    ))
    .await;
    assert_eq!(s.e.state(&id).await["recipient_id"], shown);
    s.fake.next(Answer::Status(400, Value::Null));
    assert_eq!(s.send(&id).await.0, StatusCode::OK);
    assert_eq!(s.pass().await.failed, 1);

    // After the refusal it is written again, for the new address.
    let state = s.e.state(&id).await;
    assert_eq!(state["recipient_id"], "0088:5412345000013");
    assert_eq!(s.send(&id).await.0, StatusCode::OK);
    assert_eq!(s.pass().await.accepted, 1);
    assert_eq!(
        s.fake.with(|p| p.documents[0].2.clone()),
        "0088:5412345000013"
    );
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_worker_trusts_only_its_own_check_of_the_key_it_has(db: PgPool) {
    let s = Sending::new(db).await;
    s.queued().await;
    assert_eq!(s.pass().await.accepted, 1);
    let calls = s.fake.with(|p| p.calls);
    assert_eq!(s.pass().await, Report::default());
    assert_eq!(s.fake.with(|p| p.calls), calls, "checked once");

    // The same name now stands for the key of a real account; the check of today is still there.
    let id = s.queued().await;
    s.fake.with(|p| p.real = true);
    s.restart().await;
    assert_eq!(s.pass().await.accounts_failed, 1);
    let shown = text(&s.connection().await["last_error"]);
    assert!(shown.contains("real account"), "{shown}");
    assert_eq!(s.status(&id).await, "queued");
    assert_eq!(s.fake.with(|p| p.sends), 1);

    // Another key without a restart is checked as well.
    s.fake.with(|p| p.real = false);
    s.connect(json!({})).await;
    assert_eq!(s.pass().await.accepted, 1);
    let id = s.queued().await;
    assert_eq!(s.pass_with("key:other").await.accounts_failed, 1);
    assert_eq!(s.status(&id).await, "queued");
    assert_eq!(s.fake.with(|p| p.sends), 2);
}
