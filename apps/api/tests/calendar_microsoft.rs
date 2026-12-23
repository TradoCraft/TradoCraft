//! Meetings in the organizer's Microsoft 365 calendar (ADR 0128), against a stand-in for
//! Microsoft Graph's calendar and sign-in services that records every call: the connection and
//! the person's switch, what is written for a meeting, a series and its occurrences, the answers
//! read back, the iCalendar mail that stays quiet (or does not), and failures.

mod common;

use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, Mutex, MutexGuard};

use axum::body::Bytes;
use axum::extract::State as AxumState;
use axum::http::{HeaderMap, Method, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use common::{call, setup};
use serde_json::{json, Value};
use sqlx::PgPool;
use tradocraft_calendar::microsoft::{sync_microsoft, CalendarClient, SyncReport};
use tradocraft_helpdesk::mailboxes::SecretRequest;
use uuid::Uuid;

const ADMIN: &str = "admin@example.com";
const SALES: &str = "sales@example.com";
const SALES_ID: &str = "00000000-0000-7000-8000-000000000102";
const JAN: &str = "00000000-0000-7000-8000-000000000601"; // contact of Alpha
const JAN_MAIL: &str = "jan.peeters@alpha.example";
const GUEST: &str = "guest@free.example";
const TENANT: &str = "contoso.onmicrosoft.com";
const OTHER_TENANT: &str = "fabrikam.onmicrosoft.com";
const CLIENT_ID: &str = "11111111-2222-3333-4444-555555555555";
const SECRET: &str = "s3cret-value";
const TOKEN: &str = "calendar-token";

// ---------------------------------------------------------------------------------------------
// The stand-in
// ---------------------------------------------------------------------------------------------

#[derive(Debug, Clone)]
struct Event {
    mailbox: String,
    body: Value,
    cancelled: bool,
}

#[derive(Debug, Clone)]
struct Instance {
    master: String,
    original_start: String,
    cancelled: bool,
    changes: Option<Value>,
}

#[derive(Default)]
struct State {
    events: BTreeMap<String, Event>,
    instances: BTreeMap<String, Instance>,
    by_transaction: HashMap<String, String>,
    /// Answers per event: (address, response, time).
    answers: HashMap<String, Vec<(String, String, String)>>,
    /// Every call to Graph: method and path.
    log: Vec<(String, String)>,
    /// The status the next Graph call (not sign-in) fails with.
    fail_next: Option<u16>,
    /// The status the next PATCH fails with.
    fail_patch: Option<u16>,
    sign_ins: usize,
}

type Shared = Arc<Mutex<State>>;

struct Standin {
    shared: Shared,
    base: String,
}

fn reply(status: StatusCode, body: Value) -> Response {
    (status, axum::Json(body)).into_response()
}

fn graph_error(status: StatusCode, message: &str) -> Response {
    reply(status, json!({"error": {"code": "x", "message": message}}))
}

fn decode(s: &str) -> String {
    let mut out = Vec::new();
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%'
            && i + 2 < b.len()
            && let Ok(v) = u8::from_str_radix(&s[i + 1..i + 3], 16)
        {
            out.push(v);
            i += 3;
            continue;
        }
        out.push(if b[i] == b'+' { b' ' } else { b[i] });
        i += 1;
    }
    String::from_utf8_lossy(&out).to_string()
}

fn query(uri: &Uri) -> HashMap<String, String> {
    uri.query()
        .unwrap_or("")
        .split('&')
        .filter(|p| !p.is_empty())
        .map(|p| {
            let (k, v) = p.split_once('=').unwrap_or((p, ""));
            (decode(k), decode(v))
        })
        .collect()
}

async fn handle(
    AxumState(shared): AxumState<Shared>,
    method: Method,
    uri: Uri,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    let mut s = shared.lock().unwrap();
    let parts: Vec<String> = uri
        .path()
        .trim_start_matches('/')
        .split('/')
        .map(decode)
        .collect();
    let parts: Vec<&str> = parts.iter().map(String::as_str).collect();
    // Sign-in: /login/{tenant}/oauth2/v2.0/token
    if parts.first() == Some(&"login") {
        let form: HashMap<String, String> = String::from_utf8_lossy(&body)
            .split('&')
            .filter_map(|p| p.split_once('='))
            .map(|(k, v)| (decode(k), decode(v)))
            .collect();
        s.sign_ins += 1;
        if !matches!(parts.get(1), Some(&TENANT | &OTHER_TENANT))
            || form.get("client_id").map(String::as_str) != Some(CLIENT_ID)
            || form.get("client_secret").map(String::as_str) != Some(SECRET)
        {
            return reply(
                StatusCode::UNAUTHORIZED,
                json!({"error": "invalid_client", "error_description": "AADSTS7000215: Invalid client secret."}),
            );
        }
        return reply(
            StatusCode::OK,
            json!({"access_token": TOKEN, "expires_in": 3600, "token_type": "Bearer"}),
        );
    }
    if headers.get("authorization").and_then(|h| h.to_str().ok())
        != Some(&format!("Bearer {TOKEN}"))
    {
        return graph_error(StatusCode::UNAUTHORIZED, "no token");
    }
    // /v1.0/users/{mailbox}/events[/{id}[/{action}]]
    let path = parts[1..].join("/");
    s.log.push((method.to_string(), path));
    if let Some(code) = s.fail_next.take() {
        return graph_error(
            StatusCode::from_u16(code).unwrap(),
            "the stand-in was told to fail",
        );
    }
    if method == Method::PATCH
        && let Some(code) = s.fail_patch.take()
    {
        return graph_error(
            StatusCode::from_u16(code).unwrap(),
            "the stand-in was told to fail",
        );
    }
    let (Some(&"users"), Some(mailbox), Some(&"events")) =
        (parts.get(1), parts.get(2), parts.get(3))
    else {
        return graph_error(StatusCode::NOT_FOUND, "no such path");
    };
    let mailbox = mailbox.to_string();
    let json_body: Value = serde_json::from_slice(&body).unwrap_or(Value::Null);
    match (
        method.as_str(),
        parts.get(4).copied(),
        parts.get(5).copied(),
    ) {
        ("POST", None, None) => {
            let tx = json_body["transactionId"]
                .as_str()
                .unwrap_or("")
                .to_string();
            if let Some(id) = s.by_transaction.get(&tx) {
                return reply(StatusCode::CREATED, json!({"id": id}));
            }
            let id = format!("ev-{}", s.by_transaction.len() + 1);
            s.by_transaction.insert(tx, id.clone());
            s.events.insert(
                id.clone(),
                Event {
                    mailbox,
                    body: json_body,
                    cancelled: false,
                },
            );
            reply(StatusCode::CREATED, json!({"id": id}))
        }
        ("PATCH", Some(id), None) => {
            if let Some(e) = s.events.get_mut(id) {
                // A new time starts the answers over, as in Exchange.
                let moved = e.body["start"] != json_body["start"];
                e.body = json_body;
                if moved {
                    s.answers.remove(id);
                }
            } else if let Some(i) = s.instances.get(id).cloned() {
                // As Exchange: no move onto or past the day of the occurrence before or after
                // (of those this stand-in knows), where that one is now.
                let day = |i: &Instance| {
                    i.changes
                        .as_ref()
                        .and_then(|c| c["start"]["dateTime"].as_str())
                        .unwrap_or(&i.original_start)[..10]
                        .to_string()
                };
                let to = json_body["start"]["dateTime"]
                    .as_str()
                    .map(|t| t[..10].to_string());
                let others = s
                    .instances
                    .iter()
                    .filter(|(k, o)| *k != id && o.master == i.master && !o.cancelled);
                let before = others
                    .clone()
                    .filter(|(_, o)| o.original_start < i.original_start)
                    .max_by_key(|(_, o)| o.original_start.clone());
                let after = others
                    .filter(|(_, o)| o.original_start > i.original_start)
                    .min_by_key(|(_, o)| o.original_start.clone());
                if let Some(to) = to
                    && (before.is_some_and(|(_, o)| to <= day(o))
                        || after.is_some_and(|(_, o)| to >= day(o)))
                {
                    return reply(
                        StatusCode::BAD_REQUEST,
                        json!({"error": {"code": "ErrorOccurrenceCrossingBoundary",
                                          "message": "crossing boundary"}}),
                    );
                }
                s.instances.get_mut(id).unwrap().changes = Some(json_body);
            } else {
                return graph_error(StatusCode::NOT_FOUND, "no such event");
            }
            reply(StatusCode::OK, json!({"id": id}))
        }
        ("POST", Some(id), Some("cancel")) => {
            if let Some(e) = s.events.get_mut(id).filter(|e| !e.cancelled) {
                e.cancelled = true;
            } else if let Some(i) = s.instances.get_mut(id).filter(|i| !i.cancelled) {
                i.cancelled = true;
            } else {
                return graph_error(StatusCode::NOT_FOUND, "no such event");
            }
            StatusCode::ACCEPTED.into_response()
        }
        ("GET", Some(id), Some("instances")) => {
            if !s.events.contains_key(id) {
                return graph_error(StatusCode::NOT_FOUND, "no such event");
            }
            let q = query(&uri);
            let (from, to) = (q["startDateTime"].clone(), q["endDateTime"].clone());
            let list: Vec<Value> = s
                .instances
                .iter()
                .filter(|(_, i)| {
                    i.master == id
                        && !i.cancelled
                        && i.original_start.as_str() >= from.as_str()
                        && i.original_start.as_str() <= to.as_str()
                })
                .map(|(k, i)| json!({"id": k, "originalStart": i.original_start}))
                .collect();
            reply(StatusCode::OK, json!({"value": list}))
        }
        ("GET", Some(id), None) => {
            let Some(e) = s.events.get(id).filter(|e| !e.cancelled) else {
                return reply(
                    StatusCode::NOT_FOUND,
                    json!({"error": {"code": "ErrorItemNotFound",
                                      "message": "The specified object was not found in the store."}}),
                );
            };
            let given = s.answers.get(id).cloned().unwrap_or_default();
            let attendees: Vec<Value> = e.body["attendees"]
                .as_array()
                .cloned()
                .unwrap_or_default()
                .into_iter()
                .map(|a| {
                    let address = a["emailAddress"]["address"].as_str().unwrap().to_string();
                    let (response, time) = given
                        .iter()
                        .find(|(m, _, _)| m.eq_ignore_ascii_case(&address))
                        .map(|(_, r, t)| (r.clone(), t.clone()))
                        .unwrap_or(("none".into(), "0001-01-01T00:00:00Z".into()));
                    json!({
                        "emailAddress": a["emailAddress"],
                        "type": a["type"],
                        "status": {"response": response, "time": time},
                    })
                })
                .collect();
            // The fields as written, or as the organizer changed them in Outlook.
            reply(
                StatusCode::OK,
                json!({
                    "attendees": attendees,
                    "subject": e.body["subject"], "body": e.body["body"],
                    "location": e.body["location"], "start": e.body["start"],
                    "end": e.body["end"], "isAllDay": e.body["isAllDay"],
                    "sensitivity": e.body["sensitivity"], "isCancelled": e.body["isCancelled"],
                }),
            )
        }
        _ => graph_error(StatusCode::NOT_FOUND, "no such path"),
    }
}

impl Standin {
    async fn start() -> Standin {
        let shared: Shared = Arc::default();
        let app = axum::Router::new()
            .fallback(handle)
            .with_state(shared.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        Standin { shared, base }
    }

    fn client(&self) -> CalendarClient {
        CalendarClient::with_urls(
            &format!("{}/v1.0", self.base),
            &format!("{}/login", self.base),
        )
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.shared.lock().unwrap()
    }

    /// The Graph calls since the last look, as "METHOD path" with the mailbox left out.
    fn calls(&self) -> Vec<String> {
        let mut s = self.state();
        std::mem::take(&mut s.log)
            .into_iter()
            .map(|(m, p)| {
                let rest: Vec<&str> = p.split('/').skip(2).collect();
                format!("{m} {}", rest.join("/")).trim_end().to_string()
            })
            .collect()
    }

    fn event(&self, id: &str) -> Event {
        self.state().events[id].clone()
    }

    /// An occurrence of the series `master` that Exchange made, starting at `start` (UTC).
    fn add_instance(&self, master: &str, start: &str) -> String {
        let id = format!("{master}/{start}");
        self.state().instances.insert(
            id.clone(),
            Instance {
                master: master.into(),
                original_start: start.into(),
                cancelled: false,
                changes: None,
            },
        );
        id
    }

    fn instance(&self, id: &str) -> Instance {
        self.state().instances[id].clone()
    }

    fn answer(&self, event: &str, address: &str, response: &str, time: &str) {
        self.state().answers.entry(event.into()).or_default().push((
            address.into(),
            response.into(),
            time.into(),
        ));
    }
}

// ---------------------------------------------------------------------------------------------
// The world
// ---------------------------------------------------------------------------------------------

fn secrets(req: &SecretRequest<'_>) -> Option<String> {
    (req.reference == "CALENDAR" && req.hosts.is_empty()).then(|| SECRET.to_string())
}

fn wrong_secret(req: &SecretRequest<'_>) -> Option<String> {
    (req.reference == "CALENDAR").then(|| "wrong".to_string())
}

fn no_secrets(_: &SecretRequest<'_>) -> Option<String> {
    None
}

struct World {
    app: axum::Router,
    db: PgPool,
    standin: Standin,
    client: CalendarClient,
}

async fn send(
    app: &axum::Router,
    user: &str,
    method: Method,
    uri: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    call(app, user, method, &format!("/api/v1{uri}"), body).await
}

/// A company connected to the stand-in, with the administrator's sync switched on.
async fn world(db: PgPool) -> World {
    let app = setup(db.clone()).await;
    let standin = Standin::start().await;
    let client = standin.client();
    let w = World {
        app,
        db,
        standin,
        client,
    };
    w.connect(true).await;
    w.switch(ADMIN, true).await;
    w
}

impl World {
    async fn connect(&self, active: bool) {
        let (s, v) = send(
            &self.app,
            ADMIN,
            Method::PUT,
            "/calendar/microsoft-connection",
            Some(json!({"tenant_id": TENANT, "client_id": CLIENT_ID, "secret_ref": "CALENDAR", "active": active})),
        )
        .await;
        assert_eq!(s, StatusCode::OK, "{v}");
    }

    async fn switch(&self, user: &str, on: bool) {
        let (s, v) = send(
            &self.app,
            user,
            Method::PUT,
            "/calendar/settings",
            Some(json!({
                "reminder_minutes": 15, "email_notifications": true, "activity_reminders": true,
                "microsoft_sync": on,
            })),
        )
        .await;
        assert_eq!(s, StatusCode::OK, "{v}");
    }

    async fn pass(&self) -> SyncReport {
        sync_microsoft(&self.db, &self.client, &secrets)
            .await
            .unwrap()
    }

    async fn create(&self, extra: Value) -> String {
        let mut b = json!({
            "title": "Review", "starts_at": "2027-04-06T08:00:00Z", "ends_at": "2027-04-06T09:00:00Z",
            "time_zone": "Europe/Brussels",
            "attendees": [{"contact_id": JAN}, {"email": GUEST, "role": "optional"}],
        });
        b.as_object_mut()
            .unwrap()
            .extend(extra.as_object().unwrap().clone());
        let (s, v) = send(&self.app, ADMIN, Method::POST, "/calendar/events", Some(b)).await;
        assert_eq!(s, StatusCode::CREATED, "{v}");
        v["id"].as_str().unwrap().to_string()
    }

    async fn patch(&self, uri: &str, body: Value) -> (StatusCode, Value) {
        send(&self.app, ADMIN, Method::PATCH, uri, Some(body)).await
    }

    /// iCalendar mails queued since the start.
    async fn invitations(&self) -> i64 {
        sqlx::query_scalar("SELECT count(*) FROM core.mail_outbox WHERE calendar_part IS NOT NULL")
            .fetch_one(&self.db)
            .await
            .unwrap()
    }

    async fn synced_to(&self, id: &str) -> Option<String> {
        sqlx::query_scalar("SELECT synced_to FROM calendar.events WHERE id = $1")
            .bind(Uuid::parse_str(id).unwrap())
            .fetch_one(&self.db)
            .await
            .unwrap()
    }

    /// Makes the answers of every meeting due to be read again.
    async fn answers_due(&self) {
        sqlx::query("UPDATE calendar.microsoft_events SET answers_read_at = NULL")
            .execute(&self.db)
            .await
            .unwrap();
    }

    async fn connection(&self) -> Value {
        let (s, v) = send(
            &self.app,
            ADMIN,
            Method::GET,
            "/calendar/microsoft-connection",
            None,
        )
        .await;
        assert_eq!(s, StatusCode::OK, "{v}");
        v["connection"].clone()
    }
}

// ---------------------------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------------------------

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn an_administrator_connects_the_company_and_a_person_switches_the_sync_on(db: PgPool) {
    let app = setup(db.clone()).await;
    let (s, v) = send(
        &app,
        ADMIN,
        Method::GET,
        "/calendar/microsoft-connection",
        None,
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert!(v["connection"].is_null());
    // Nobody can switch the sync on before the company is connected.
    let (s, v) = send(&app, SALES, Method::GET, "/calendar/settings", None).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(v["microsoft_available"], false);
    assert_eq!(v["microsoft_sync"], false);
    let on = json!({"reminder_minutes": 15, "email_notifications": true, "activity_reminders": true,
                    "microsoft_sync": true});
    let (s, _) = send(
        &app,
        SALES,
        Method::PUT,
        "/calendar/settings",
        Some(on.clone()),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);

    // Only an administrator sees or changes the connection.
    let good = json!({"tenant_id": TENANT, "client_id": CLIENT_ID, "secret_ref": "CALENDAR", "active": true});
    let (s, _) = send(
        &app,
        SALES,
        Method::PUT,
        "/calendar/microsoft-connection",
        Some(good.clone()),
    )
    .await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    let (s, _) = send(
        &app,
        SALES,
        Method::GET,
        "/calendar/microsoft-connection",
        None,
    )
    .await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    for (field, bad) in [
        ("tenant_id", "../evil"),
        ("client_id", "not-a-guid"),
        ("secret_ref", "lower_case"),
    ] {
        let mut b = good.clone();
        b[field] = json!(bad);
        let (s, _) = send(
            &app,
            ADMIN,
            Method::PUT,
            "/calendar/microsoft-connection",
            Some(b),
        )
        .await;
        assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{field}");
    }
    let (s, v) = send(
        &app,
        ADMIN,
        Method::PUT,
        "/calendar/microsoft-connection",
        Some(good),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["connection"]["tenant_id"], TENANT);
    assert_eq!(v["connection"]["active"], true);

    let (s, v) = send(&app, SALES, Method::PUT, "/calendar/settings", Some(on)).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["microsoft_sync"], true);
    assert_eq!(v["microsoft_available"], true);
    // Saving without the field keeps the choice.
    let (_, v) = send(
        &app,
        SALES,
        Method::PUT,
        "/calendar/settings",
        Some(json!({"reminder_minutes": 15, "email_notifications": true, "activity_reminders": true})),
    )
    .await;
    assert_eq!(v["microsoft_sync"], true);

    let (s, _) = send(
        &app,
        ADMIN,
        Method::DELETE,
        "/calendar/microsoft-connection",
        None,
    )
    .await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    let (_, v) = send(&app, SALES, Method::GET, "/calendar/settings", None).await;
    assert_eq!(v["microsoft_available"], false);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_meeting_goes_to_the_organizers_calendar_and_exchange_invites(db: PgPool) {
    let w = world(db).await;
    let id = w
        .create(json!({"location": "Room 1", "attendees": [
            {"contact_id": JAN}, {"email": GUEST, "role": "optional"}, {"user_id": SALES_ID}
        ]}))
        .await;
    assert_eq!(w.synced_to(&id).await.as_deref(), Some("microsoft"));
    // Exchange sends the invitations: no iCalendar mail.
    assert_eq!(w.invitations().await, 0);

    let r = w.pass().await;
    assert_eq!(r.written, 1, "{r:?}");
    assert_eq!(w.standin.calls(), ["POST events"]);
    let e = w.standin.event("ev-1");
    assert_eq!(e.mailbox, ADMIN);
    assert_eq!(e.body["subject"], "Review");
    assert_eq!(e.body["transactionId"], id);
    assert_eq!(
        e.body["start"],
        json!({"dateTime": "2027-04-06T10:00:00", "timeZone": "Europe/Brussels"})
    );
    assert_eq!(e.body["location"]["displayName"], "Room 1");
    let mut who: Vec<(String, String)> = e.body["attendees"]
        .as_array()
        .unwrap()
        .iter()
        .map(|a| {
            (
                a["emailAddress"]["address"].as_str().unwrap().to_string(),
                a["type"].as_str().unwrap().to_string(),
            )
        })
        .collect();
    who.sort();
    assert_eq!(
        who,
        [
            (GUEST.to_string(), "optional".to_string()),
            (JAN_MAIL.to_string(), "required".to_string()),
            (SALES.to_string(), "required".to_string()),
        ]
    );

    // Nothing changed: nothing written, and the answers are not due for ten minutes. Then they
    // are read once, and again ten minutes later.
    let r = w.pass().await;
    assert_eq!(r.written, 0);
    assert!(w.standin.calls().is_empty());
    w.answers_due().await;
    w.pass().await;
    assert_eq!(w.standin.calls(), ["GET events/ev-1"]);
    w.pass().await;
    assert!(w.standin.calls().is_empty());

    // A change is written over the event, and Exchange sends the update.
    let (s, v) = w
        .patch(
            &format!("/calendar/events/{id}"),
            json!({"title": "Review Q2"}),
        )
        .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    w.pass().await;
    assert_eq!(w.standin.calls(), ["PATCH events/ev-1"]);
    assert_eq!(w.standin.event("ev-1").body["subject"], "Review Q2");

    // Cancelled: Exchange tells the attendees.
    let (s, _) = send(
        &w.app,
        ADMIN,
        Method::DELETE,
        &format!("/calendar/events/{id}"),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    w.pass().await;
    assert_eq!(w.standin.calls(), ["POST events/ev-1/cancel"]);
    assert!(w.standin.event("ev-1").cancelled);
    w.answers_due().await;
    w.pass().await;
    assert!(w.standin.calls().is_empty());
    assert_eq!(w.invitations().await, 0);
    assert!(w.connection().await["last_ok_at"].is_string());
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn answers_collected_by_exchange_are_recorded_newest_first(db: PgPool) {
    let w = world(db).await;
    let id = w.create(json!({})).await;
    w.pass().await;
    w.standin.calls();
    w.standin.answer(
        "ev-1",
        "Jan.Peeters@alpha.example",
        "accepted",
        "2027-04-02T09:00:00.0000000",
    );
    w.standin
        .answer("ev-1", GUEST, "tentativelyAccepted", "2027-04-02T09:05:00Z");
    w.answers_due().await;
    let r = w.pass().await;
    assert_eq!(r.answers, 2, "{r:?}");
    let answers: Vec<(String, String)> = sqlx::query_as(
        "SELECT coalesce(a.email, 'contact'), a.response FROM calendar.attendees a
         WHERE a.event_id = $1 AND a.user_id IS NULL ORDER BY 1",
    )
    .bind(Uuid::parse_str(&id).unwrap())
    .fetch_all(&w.db)
    .await
    .unwrap();
    assert_eq!(
        answers,
        [
            ("contact".to_string(), "accepted".to_string()),
            (GUEST.to_string(), "tentative".to_string()),
        ]
    );
    let by: Vec<String> = sqlx::query_scalar(
        "SELECT data->>'by' FROM audit.events WHERE entity = 'calendar_event' AND action = 'responded'",
    )
    .fetch_all(&w.db)
    .await
    .unwrap();
    assert_eq!(by, ["microsoft", "microsoft"]);

    // Read again: the same answers change nothing.
    w.answers_due().await;
    assert_eq!(w.pass().await.answers, 0);
    // An answer given in TradoCraft after the one in Exchange stands.
    sqlx::query("UPDATE calendar.attendees SET response = 'declined', responded_at = '2027-04-02T10:00:00Z' WHERE event_id = $1 AND email = $2")
        .bind(Uuid::parse_str(&id).unwrap())
        .bind(GUEST)
        .execute(&w.db)
        .await
        .unwrap();
    w.answers_due().await;
    assert_eq!(w.pass().await.answers, 0);

    // The same answer given again later: no new message, but its time moves on, so an older
    // answer that arrives late (by mail) does not count as newer. (Times ahead of the clock
    // count as now.)
    let jan_at = || async {
        sqlx::query_scalar::<_, chrono::DateTime<chrono::Utc>>(
            "SELECT responded_at FROM calendar.attendees
             WHERE event_id = $1 AND contact_id IS NOT NULL",
        )
        .bind(Uuid::parse_str(&id).unwrap())
        .fetch_one(&w.db)
        .await
        .unwrap()
    };
    let before = jan_at().await;
    w.standin.state().answers.insert(
        "ev-1".into(),
        vec![(
            JAN_MAIL.into(),
            "accepted".into(),
            "2027-04-02T11:00:00Z".into(),
        )],
    );
    w.answers_due().await;
    assert_eq!(w.pass().await.answers, 0);
    assert!(jan_at().await > before);
    let audits: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM audit.events WHERE entity = 'calendar_event' AND action = 'responded'",
    )
    .fetch_one(&w.db)
    .await
    .unwrap();
    assert_eq!(audits, 2);

    // A mailbox that refuses: the meeting is tried again later, not first in every pass.
    w.standin.calls();
    w.answers_due().await;
    w.standin.state().fail_next = Some(403);
    assert_eq!(w.pass().await.failed, 1);
    let tried: bool = sqlx::query_scalar(
        "SELECT answers_read_at IS NOT NULL FROM calendar.microsoft_events WHERE event_id = $1",
    )
    .bind(Uuid::parse_str(&id).unwrap())
    .fetch_one(&w.db)
    .await
    .unwrap();
    assert!(tried);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn answers_to_the_version_before_a_change_are_not_taken(db: PgPool) {
    let w = world(db).await;
    let id = w.create(json!({})).await;
    w.pass().await;
    w.standin
        .answer("ev-1", JAN_MAIL, "accepted", "2027-04-02T09:00:00Z");
    // A new time starts the answers over; writing it fails, so Exchange still has the old
    // time and Jan's answer to it.
    let (s, _) = w
        .patch(
            &format!("/calendar/events/{id}"),
            json!({"starts_at": "2027-04-07T08:00:00Z", "ends_at": "2027-04-07T09:00:00Z"}),
        )
        .await;
    assert_eq!(s, StatusCode::OK);
    w.standin.calls();
    w.standin.state().fail_next = Some(503);
    w.answers_due().await;
    let r = w.pass().await;
    assert_eq!((r.written, r.answers), (0, 0), "{r:?}");
    // Not read while the change waits.
    assert_eq!(w.standin.calls(), ["PATCH events/ev-1"]);
    let answer: String = sqlx::query_scalar(
        "SELECT response FROM calendar.attendees WHERE event_id = $1 AND contact_id IS NOT NULL",
    )
    .bind(Uuid::parse_str(&id).unwrap())
    .fetch_one(&w.db)
    .await
    .unwrap();
    assert_eq!(answer, "needs_action");
    // Written: Exchange starts over too, and nothing old comes back.
    sqlx::query("UPDATE calendar.microsoft_events SET next_try_at = NULL")
        .execute(&w.db)
        .await
        .unwrap();
    w.pass().await;
    w.answers_due().await;
    assert_eq!(w.pass().await.answers, 0);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_meeting_deleted_in_outlook_is_made_again_by_the_next_change(db: PgPool) {
    let w = world(db).await;
    let id = w.create(json!({})).await;
    w.pass().await;
    assert_eq!(w.standin.calls(), ["POST events"]);
    // The organizer deletes it in Outlook.
    w.standin.state().events.remove("ev-1");
    let (s, _) = w
        .patch(
            &format!("/calendar/events/{id}"),
            json!({"title": "Review again"}),
        )
        .await;
    assert_eq!(s, StatusCode::OK);
    let r = w.pass().await;
    assert_eq!((r.written, r.failed), (1, 0), "{r:?}");
    assert_eq!(w.standin.calls(), ["PATCH events/ev-1", "POST events"]);
    let again = w.standin.event("ev-2");
    assert_eq!(again.body["subject"], "Review again");
    assert_eq!(again.body["transactionId"], format!("{id}-2"));
    // From then on the new one is changed.
    w.patch(&format!("/calendar/events/{id}"), json!({"title": "Third"}))
        .await;
    w.pass().await;
    assert_eq!(w.standin.calls(), ["PATCH events/ev-2"]);
    assert_eq!(w.invitations().await, 0);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_series_deleted_in_outlook_is_made_again_when_only_an_occurrence_changes(db: PgPool) {
    let w = world(db).await;
    let id = w
        .create(json!({"rrule": "FREQ=WEEKLY;BYDAY=TU;COUNT=6"}))
        .await;
    w.pass().await;
    let second = w.standin.add_instance("ev-1", "2027-04-13T08:00:00Z");
    let uri = format!("/calendar/events/{id}?scope=this&occurrence=2027-04-13T08:00:00Z");
    w.patch(&uri, json!({"title": "Second"})).await;
    w.pass().await;
    assert!(
        w.standin
            .calls()
            .contains(&format!("PATCH events/{second}")),
        "the occurrence is written"
    );
    // The organizer deletes the series in Outlook, its occurrences with it.
    {
        let mut s = w.standin.state();
        s.events.remove("ev-1");
        s.instances.clear();
    }
    // Only the occurrence changes again: the remembered occurrence is gone, and so is the series.
    w.standin.add_instance("ev-2", "2027-04-13T08:00:00Z");
    let (s, v) = w.patch(&uri, json!({"title": "Second, again"})).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let r = w.pass().await;
    assert_eq!((r.written, r.failed), (1, 0), "{r:?}");
    let calls = w.standin.calls();
    assert!(calls.contains(&"POST events".to_string()), "{calls:?}");
    assert_eq!(
        w.standin.event("ev-2").body["transactionId"],
        format!("{id}-2")
    );
    let again = w.standin.instance("ev-2/2027-04-13T08:00:00Z");
    assert_eq!(again.changes.unwrap()["subject"], "Second, again");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_series_deleted_in_outlook_is_made_again_when_an_occurrence_is_cancelled(db: PgPool) {
    let w = world(db).await;
    let id = w
        .create(json!({"rrule": "FREQ=WEEKLY;BYDAY=TU;COUNT=6"}))
        .await;
    w.pass().await;
    w.standin.add_instance("ev-1", "2027-04-13T08:00:00Z");
    let uri = format!("/calendar/events/{id}?scope=this&occurrence=2027-04-13T08:00:00Z");
    w.patch(&uri, json!({"title": "Second"})).await;
    w.pass().await;
    {
        let mut s = w.standin.state();
        s.events.remove("ev-1");
        s.instances.clear();
        s.log.clear();
    }
    // The occurrence remembered is cancelled: its series is gone, so it is made again first.
    w.standin.add_instance("ev-2", "2027-04-13T08:00:00Z");
    let (s, _) = send(&w.app, ADMIN, Method::DELETE, &uri, None).await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    let r = w.pass().await;
    assert_eq!((r.written, r.failed), (1, 0), "{r:?}");
    let calls = w.standin.calls();
    assert!(calls.contains(&"POST events".to_string()), "{calls:?}");
    assert!(
        w.standin.instance("ev-2/2027-04-13T08:00:00Z").cancelled,
        "{calls:?}"
    );
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn an_occurrence_outlook_holds_under_another_id_is_written_there(db: PgPool) {
    let w = world(db).await;
    let id = w
        .create(json!({"rrule": "FREQ=WEEKLY;BYDAY=TU;COUNT=6"}))
        .await;
    w.pass().await;
    let second = w.standin.add_instance("ev-1", "2027-04-13T08:00:00Z");
    let uri = format!("/calendar/events/{id}?scope=this&occurrence=2027-04-13T08:00:00Z");
    w.patch(&uri, json!({"title": "Second"})).await;
    w.pass().await;
    // Outlook now holds the occurrence at that start under another id.
    let other = format!("{second}-b");
    {
        let mut s = w.standin.state();
        let i = s.instances.remove(&second).unwrap();
        s.instances.insert(other.clone(), i);
        s.log.clear();
    }
    let (s, v) = w.patch(&uri, json!({"title": "Second, again"})).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let r = w.pass().await;
    assert_eq!((r.written, r.failed), (1, 0), "{r:?}");
    assert_eq!(
        w.standin.instance(&other).changes.unwrap()["subject"],
        "Second, again"
    );
    assert!(
        !w.standin.calls().contains(&"POST events".to_string()),
        "the series is not made again"
    );
    // The new id is remembered: the next change goes to it straight away.
    w.standin.state().log.clear();
    w.patch(&uri, json!({"title": "Second, third time"})).await;
    w.pass().await;
    assert_eq!(
        w.standin
            .calls()
            .iter()
            .filter(|c| c.starts_with("PATCH"))
            .cloned()
            .collect::<Vec<_>>(),
        [format!("PATCH events/{other}")]
    );
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_meeting_that_is_over_leaves_the_sync_when_the_tenant_changes(db: PgPool) {
    let w = world(db).await;
    let id = w.create(json!({})).await;
    let kept = w.create(json!({"title": "Kept"})).await;
    w.pass().await;
    assert_eq!(w.standin.calls(), ["POST events", "POST events"]);
    // Both are over now.
    sqlx::query(
        "UPDATE calendar.events SET starts_at = now() - interval '2 days',
                                     ends_at = now() - interval '2 days' + interval '1 hour'",
    )
    .execute(&w.db)
    .await
    .unwrap();
    let (s, v) = send(
        &w.app,
        ADMIN,
        Method::PUT,
        "/calendar/microsoft-connection",
        Some(
            json!({"tenant_id": "fabrikam.onmicrosoft.com", "client_id": CLIENT_ID,
                    "secret_ref": "CALENDAR", "active": true}),
        ),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(w.synced_to(&id).await, None);
    // Moved to next week: the new tenant cannot reach the old invitation, so the change goes out
    // as iCalendar mail, and nothing is written to Microsoft 365.
    let (s, v) = w
        .patch(
            &format!("/calendar/events/{id}"),
            json!({"starts_at": "2027-05-04T08:00:00Z", "ends_at": "2027-05-04T09:00:00Z"}),
        )
        .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(w.invitations().await, 2);
    w.pass().await;
    assert!(w.standin.calls().is_empty());

    // A meeting still in the old tenant's calendars (moved back while the tenant changed) is
    // not written through the new one.
    sqlx::query(
        "INSERT INTO calendar.microsoft_events (event_id, company_id, mailbox, submitted_at,
                                                creates, tenant_id, graph_id)
         SELECT id, company_id, 'admin@example.com', now(), 1, 'contoso.onmicrosoft.com', 'ev-2'
         FROM calendar.events WHERE id = $1",
    )
    .bind(Uuid::parse_str(&kept).unwrap())
    .execute(&w.db)
    .await
    .unwrap();
    sqlx::query("UPDATE calendar.events SET synced_to = 'microsoft' WHERE id = $1")
        .bind(Uuid::parse_str(&kept).unwrap())
        .execute(&w.db)
        .await
        .unwrap();
    let (s, v) = w
        .patch(
            &format!("/calendar/events/{kept}"),
            json!({"starts_at": "2027-05-04T10:00:00Z", "ends_at": "2027-05-04T11:00:00Z"}),
        )
        .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let r = w.pass().await;
    assert_eq!(r.failed, 1, "{r:?}");
    assert!(w.standin.calls().is_empty());
    let c = w.connection().await;
    assert!(
        c["last_error"]
            .as_str()
            .unwrap()
            .contains("contoso.onmicrosoft.com"),
        "{c}"
    );

    // That meeting keeps the connection from moving to a third tenant, but not from going back
    // to the one it is in; then its change is written there.
    let put = |tenant: &'static str| {
        let app = w.app.clone();
        async move {
            send(
                &app,
                ADMIN,
                Method::PUT,
                "/calendar/microsoft-connection",
                Some(json!({"tenant_id": tenant, "client_id": CLIENT_ID,
                            "secret_ref": "CALENDAR", "active": true})),
            )
            .await
        }
    };
    let (s, v) = put("northwind.onmicrosoft.com").await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{v}");
    let (s, v) = put("contoso.onmicrosoft.com").await;
    assert_eq!(s, StatusCode::OK, "{v}");
    sqlx::query("UPDATE calendar.microsoft_events SET next_try_at = NULL")
        .execute(&w.db)
        .await
        .unwrap();
    let r = w.pass().await;
    assert_eq!((r.written, r.failed), (1, 0), "{r:?}");
    assert_eq!(w.standin.calls(), ["PATCH events/ev-2"]);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_create_whose_answer_was_lost_is_found_before_it_is_cancelled(db: PgPool) {
    let w = world(db).await;
    let id = w.create(json!({})).await;
    // The create fails as far as the worker knows; Exchange made the meeting all the same.
    w.standin.state().fail_next = Some(504);
    assert_eq!(w.pass().await.failed, 1);
    {
        let mut s = w.standin.state();
        s.events.insert(
            "ev-9".into(),
            Event {
                mailbox: ADMIN.into(),
                body: json!({"subject": "Review"}),
                cancelled: false,
            },
        );
        s.by_transaction.insert(id.clone(), "ev-9".into());
        s.log.clear();
    }
    // Cancelled now: still Exchange's (it may have invited), so no iCalendar mail.
    let (s, _) = send(
        &w.app,
        ADMIN,
        Method::DELETE,
        &format!("/calendar/events/{id}"),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    assert_eq!(w.invitations().await, 0);
    sqlx::query("UPDATE calendar.microsoft_events SET next_try_at = NULL")
        .execute(&w.db)
        .await
        .unwrap();
    w.pass().await;
    assert_eq!(
        w.standin.calls(),
        ["POST events", "POST events/ev-9/cancel"]
    );
    assert!(w.standin.event("ev-9").cancelled);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_series_and_its_changed_occurrences_are_written_once(db: PgPool) {
    let w = world(db).await;
    let id = w
        .create(json!({"rrule": "FREQ=WEEKLY;BYDAY=TU;COUNT=6"}))
        .await;
    w.pass().await;
    assert_eq!(w.standin.calls(), ["POST events"]);
    assert_eq!(
        w.standin.event("ev-1").body["recurrence"],
        json!({
            "pattern": {"type": "weekly", "interval": 1, "firstDayOfWeek": "monday", "daysOfWeek": ["tuesday"]},
            "range": {"type": "numbered", "startDate": "2027-04-06", "numberOfOccurrences": 6,
                      "recurrenceTimeZone": "Europe/Brussels"},
        })
    );
    let second = w.standin.add_instance("ev-1", "2027-04-13T08:00:00Z");
    let third = w.standin.add_instance("ev-1", "2027-04-20T08:00:00Z");
    let uri = format!("/calendar/events/{id}");

    // Exchange cannot move an occurrence onto or past the day of the next or previous one.
    for to in [
        "2027-04-20T07:00:00Z",
        "2027-04-21T08:00:00Z",
        "2027-04-06T12:00:00Z",
    ] {
        let end = to
            .replace("T07:", "T08:")
            .replace("T08:00", "T09:00")
            .replace("T12:", "T13:");
        let (s, v) = w
            .patch(
                &format!("{uri}?scope=this&occurrence=2027-04-13T08:00:00Z"),
                json!({"starts_at": to, "ends_at": end}),
            )
            .await;
        assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{to}: {v}");
        assert!(v.to_string().contains("Microsoft 365"), "{v}");
    }

    // Move the second occurrence and cancel the third.
    let (s, v) = w
        .patch(
            &format!("{uri}?scope=this&occurrence=2027-04-13T08:00:00Z"),
            json!({"starts_at": "2027-04-13T12:00:00Z", "ends_at": "2027-04-13T13:00:00Z"}),
        )
        .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let (s, _) = send(
        &w.app,
        ADMIN,
        Method::DELETE,
        &format!("{uri}?scope=this&occurrence=2027-04-20T08:00:00Z"),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    w.pass().await;
    let calls = w.standin.calls();
    assert_eq!(
        calls
            .iter()
            .filter(|c| c.starts_with("GET events/ev-1/instances"))
            .count(),
        2,
        "{calls:?}"
    );
    assert!(
        calls.contains(&format!("PATCH events/{second}")),
        "{calls:?}"
    );
    assert!(
        calls.contains(&format!("POST events/{third}/cancel")),
        "{calls:?}"
    );
    // The series itself did not change.
    assert!(
        !calls.contains(&"PATCH events/ev-1".to_string()),
        "{calls:?}"
    );
    let moved = w.standin.instance(&second);
    assert_eq!(
        moved.changes.unwrap()["start"]["dateTime"],
        "2027-04-13T14:00:00"
    );
    assert!(w.standin.instance(&third).cancelled);

    // A change of the series' text: the series is written; the occurrences are not again.
    let (s, _) = w.patch(&uri, json!({"location": "Room 9"})).await;
    assert_eq!(s, StatusCode::OK);
    w.pass().await;
    assert_eq!(w.standin.calls(), ["PATCH events/ev-1"]);

    // Moving the moved occurrence again goes to the occurrence found before, without a search.
    let (s, v) = w
        .patch(
            &format!("{uri}?scope=this&occurrence=2027-04-13T08:00:00Z"),
            json!({"starts_at": "2027-04-13T14:00:00Z", "ends_at": "2027-04-13T15:00:00Z"}),
        )
        .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    w.pass().await;
    assert_eq!(w.standin.calls(), [format!("PATCH events/{second}")]);
    assert_eq!(
        w.standin.instance(&second).changes.unwrap()["start"]["dateTime"],
        "2027-04-13T16:00:00"
    );
    assert_eq!(w.invitations().await, 0);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn what_exchange_cannot_repeat_stays_with_icalendar_mail(db: PgPool) {
    let w = world(db).await;
    // Exchange moves the 31st to the end of shorter months; RRULE skips them.
    let id = w
        .create(json!({"rrule": "FREQ=MONTHLY;BYMONTHDAY=31"}))
        .await;
    assert_eq!(w.synced_to(&id).await, None);
    assert_eq!(w.invitations().await, 2);
    assert_eq!(w.pass().await, SyncReport::default());
    assert!(w.standin.calls().is_empty());

    // A synced series cannot be changed into one Exchange cannot hold.
    let id = w
        .create(json!({"rrule": "FREQ=MONTHLY;BYMONTHDAY=6"}))
        .await;
    assert_eq!(w.synced_to(&id).await.as_deref(), Some("microsoft"));
    let (s, v) = w
        .patch(
            &format!("/calendar/events/{id}"),
            json!({"rrule": "FREQ=MONTHLY;BYMONTHDAY=31"}),
        )
        .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{v}");
    assert!(v.to_string().contains("Microsoft 365"), "{v}");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_choice_is_made_when_the_meeting_is_made(db: PgPool) {
    let w = world(db).await;
    // Made before the organizer switched on: iCalendar mail for its whole life.
    w.switch(ADMIN, false).await;
    let before = w.create(json!({})).await;
    assert_eq!(w.invitations().await, 2);
    w.switch(ADMIN, true).await;
    let (s, _) = w
        .patch(
            &format!("/calendar/events/{before}"),
            json!({"title": "Moved"}),
        )
        .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(w.invitations().await, 4);
    w.pass().await;
    assert!(w.standin.calls().is_empty());

    // Made while synced and written; another one made but not written yet. Then the company
    // switches the connection off.
    let synced = w.create(json!({})).await;
    assert_eq!(w.invitations().await, 4);
    w.pass().await;
    assert_eq!(w.standin.calls(), ["POST events"]);
    let unsent = w.create(json!({"title": "Unsent"})).await;
    assert_eq!(w.invitations().await, 4);
    w.connect(false).await;
    // The one Exchange never had goes back to iCalendar mail, and its invitations go out now.
    assert_eq!(w.synced_to(&unsent).await, None);
    assert_eq!(w.invitations().await, 6);
    // The one Exchange invited for stays Exchange's: iCalendar mail could not update the
    // invitation its attendees have. Its change waits for the connection.
    let (s, _) = w
        .patch(
            &format!("/calendar/events/{synced}"),
            json!({"title": "Later"}),
        )
        .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(w.invitations().await, 6);
    w.pass().await;
    assert!(w.standin.calls().is_empty());
    // The tenant cannot change, nor the connection go, while it is still to come; another
    // secret of the same tenant can be used.
    let (s, v) = send(
        &w.app,
        ADMIN,
        Method::PUT,
        "/calendar/microsoft-connection",
        Some(
            json!({"tenant_id": "fabrikam.onmicrosoft.com", "client_id": CLIENT_ID,
                    "secret_ref": "CALENDAR", "active": false}),
        ),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{v}");
    assert!(v.to_string().contains("1 meeting(s)"), "{v}");
    let (s, v) = send(
        &w.app,
        ADMIN,
        Method::DELETE,
        "/calendar/microsoft-connection",
        None,
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{v}");
    // Switched on again: the change that waited is written.
    w.connect(true).await;
    w.pass().await;
    assert_eq!(w.standin.calls(), ["PATCH events/ev-1"]);
    assert_eq!(w.standin.event("ev-1").body["subject"], "Later");
    assert_eq!(w.invitations().await, 6);
    // Cancelled and written: the connection can go.
    send(
        &w.app,
        ADMIN,
        Method::DELETE,
        &format!("/calendar/events/{synced}"),
        None,
    )
    .await;
    w.pass().await;
    assert_eq!(w.standin.calls(), ["POST events/ev-1/cancel"]);
    let (s, v) = send(
        &w.app,
        ADMIN,
        Method::DELETE,
        "/calendar/microsoft-connection",
        None,
    )
    .await;
    assert_eq!(s, StatusCode::NO_CONTENT, "{v}");
    // A colleague's switch cannot be turned on any more.
    let (s, _) = send(
        &w.app,
        SALES,
        Method::PUT,
        "/calendar/settings",
        Some(
            json!({"reminder_minutes": 15, "email_notifications": true, "activity_reminders": true,
                    "microsoft_sync": true}),
        ),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn failures_are_shown_and_tried_again_later(db: PgPool) {
    let w = world(db).await;
    let id = w.create(json!({})).await;

    // No secret for the connection: nothing is asked, and the administrator sees why.
    let r = sync_microsoft(&w.db, &w.client, &no_secrets).await.unwrap();
    assert_eq!(r, SyncReport::default());
    let c = w.connection().await;
    assert!(
        c["last_error"]
            .as_str()
            .unwrap()
            .contains("MAILBOX_SECRET_CALENDAR"),
        "{c}"
    );
    assert!(c["last_ok_at"].is_null());
    // A wrong secret: the sign-in's answer is shown.
    sync_microsoft(&w.db, &w.client, &wrong_secret)
        .await
        .unwrap();
    let c = w.connection().await;
    assert!(
        c["last_error"]
            .as_str()
            .unwrap()
            .contains("Invalid client secret"),
        "{c}"
    );
    assert!(w.standin.calls().is_empty());

    // Graph fails: the meeting waits before it is tried again.
    w.standin.state().fail_next = Some(503);
    let r = w.pass().await;
    assert_eq!((r.written, r.failed), (0, 1), "{r:?}");
    assert_eq!(w.standin.calls(), ["POST events"]);
    let (attempts, waits, error): (i32, bool, String) = sqlx::query_as(
        "SELECT attempts, next_try_at > now(), last_error FROM calendar.microsoft_events WHERE event_id = $1",
    )
    .bind(Uuid::parse_str(&id).unwrap())
    .fetch_one(&w.db)
    .await
    .unwrap();
    assert_eq!((attempts, waits), (1, true));
    assert!(error.contains("503"), "{error}");
    assert!(w.connection().await["last_error"]
        .as_str()
        .unwrap()
        .contains("503"));
    // A pass that does not try it yet still shows that it waits.
    w.pass().await;
    assert!(w.standin.calls().is_empty());
    let c = w.connection().await;
    let error = c["last_error"].as_str().unwrap();
    assert!(
        error.contains("1 meeting(s) wait") && error.contains("503"),
        "{c}"
    );
    assert!(c["last_ok_at"].is_null(), "{c}");

    // Due again: written, and the status is clear.
    sqlx::query("UPDATE calendar.microsoft_events SET next_try_at = now() - interval '1 minute'")
        .execute(&w.db)
        .await
        .unwrap();
    assert_eq!(w.pass().await.written, 1);
    let c = w.connection().await;
    assert!(c["last_error"].is_null(), "{c}");
    assert!(c["last_ok_at"].is_string());
    // A create whose answer was lost and that is tried again finds the first (transaction id).
    assert_eq!(w.standin.state().events.len(), 1);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_series_is_not_dragged_past_a_meeting_moved_on_its_own(db: PgPool) {
    let w = world(db).await;
    let id = w
        .create(json!({"rrule": "FREQ=WEEKLY;BYDAY=TU;COUNT=4"}))
        .await;
    let uri = format!("/calendar/events/{id}");
    // The third Tuesday is moved to the Thursday before it.
    let (s, v) = w
        .patch(
            &format!("{uri}?scope=this&occurrence=2027-04-20T08:00:00Z"),
            json!({"starts_at": "2027-04-15T08:00:00Z", "ends_at": "2027-04-15T09:00:00Z"}),
        )
        .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    // Dragged to the Fridays, the second meeting would be after it: Exchange cannot hold that.
    let (s, v) = w
        .patch(
            &format!("{uri}?scope=all&occurrence=2027-04-06T08:00:00Z"),
            json!({"starts_at": "2027-04-09T08:00:00Z", "ends_at": "2027-04-09T09:00:00Z"}),
        )
        .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{v}");
    assert!(v.to_string().contains("Microsoft 365"), "{v}");
    let rule: Option<String> =
        sqlx::query_scalar("SELECT rrule FROM calendar.events WHERE id = $1")
            .bind(Uuid::parse_str(&id).unwrap())
            .fetch_one(&w.db)
            .await
            .unwrap();
    assert_eq!(rule.as_deref(), Some("FREQ=WEEKLY;BYDAY=TU;COUNT=4"));
    // A day later is still fine: the moved meeting stays between its neighbours.
    let (s, v) = w
        .patch(
            &format!("{uri}?scope=all&occurrence=2027-04-06T08:00:00Z"),
            json!({"starts_at": "2027-04-07T08:00:00Z", "ends_at": "2027-04-07T09:00:00Z"}),
        )
        .await;
    assert_eq!(s, StatusCode::OK, "{v}");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_meeting_is_not_moved_past_a_neighbour_moved_far_away(db: PgPool) {
    let w = world(db).await;
    let id = w
        .create(json!({"rrule": "FREQ=WEEKLY;BYDAY=TU;COUNT=2"}))
        .await;
    let uri = format!("/calendar/events/{id}");
    // The second meeting is moved five years on,
    let (s, v) = w
        .patch(
            &format!("{uri}?scope=this&occurrence=2027-04-13T08:00:00Z"),
            json!({"starts_at": "2032-04-13T08:00:00Z", "ends_at": "2032-04-13T09:00:00Z"}),
        )
        .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    // so the first cannot go past it, however far from its own place that is.
    let (s, v) = w
        .patch(
            &format!("{uri}?scope=this&occurrence=2027-04-06T08:00:00Z"),
            json!({"starts_at": "2032-04-14T08:00:00Z", "ends_at": "2032-04-14T09:00:00Z"}),
        )
        .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{v}");
    assert!(v.to_string().contains("next"), "{v}");
    let (s, v) = w
        .patch(
            &format!("{uri}?scope=this&occurrence=2027-04-06T08:00:00Z"),
            json!({"starts_at": "2032-04-12T08:00:00Z", "ends_at": "2032-04-12T09:00:00Z"}),
        )
        .await;
    assert_eq!(s, StatusCode::OK, "{v}");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_meeting_is_not_moved_past_a_neighbour_years_away(db: PgPool) {
    let w = world(db).await;
    let id = w
        .create(json!({"rrule": "FREQ=YEARLY;INTERVAL=5;COUNT=2"}))
        .await;
    let uri = format!("/calendar/events/{id}?scope=this&occurrence=2027-04-06T08:00:00Z");
    let (s, v) = w
        .patch(
            &uri,
            json!({"starts_at": "2032-04-07T08:00:00Z", "ends_at": "2032-04-07T09:00:00Z"}),
        )
        .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{v}");
    assert!(v.to_string().contains("next"), "{v}");
    let (s, v) = w
        .patch(
            &uri,
            json!({"starts_at": "2032-04-05T08:00:00Z", "ends_at": "2032-04-05T09:00:00Z"}),
        )
        .await;
    assert_eq!(s, StatusCode::OK, "{v}");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn moves_that_depend_on_a_later_one_are_written_after_it(db: PgPool) {
    let w = world(db).await;
    let id = w
        .create(json!({"rrule": "FREQ=WEEKLY;BYDAY=TU;COUNT=3"}))
        .await;
    w.pass().await;
    let second = w.standin.add_instance("ev-1", "2027-04-13T08:00:00Z");
    let third = w.standin.add_instance("ev-1", "2027-04-20T08:00:00Z");
    let uri = format!("/calendar/events/{id}");
    // The third meeting goes to the Friday, then the second to the day the third left: in the
    // series' order, Exchange would refuse the second while the third is still on its day.
    for (from, to) in [
        ("2027-04-20T08:00:00Z", "2027-04-23T08:00:00Z"),
        ("2027-04-13T08:00:00Z", "2027-04-21T08:00:00Z"),
    ] {
        let (s, v) = w
            .patch(
                &format!("{uri}?scope=this&occurrence={from}"),
                json!({"starts_at": to, "ends_at": to.replace("T08:", "T09:")}),
            )
            .await;
        assert_eq!(s, StatusCode::OK, "{v}");
    }
    w.pass().await;
    let calls = w.standin.calls();
    let patches: Vec<&String> = calls.iter().filter(|c| c.starts_with("PATCH")).collect();
    assert_eq!(
        patches,
        [
            &format!("PATCH events/{second}"),
            &format!("PATCH events/{third}"),
            &format!("PATCH events/{second}"),
        ],
        "{calls:?}"
    );
    let day = |id: &str| {
        w.standin.instance(id).changes.unwrap()["start"]["dateTime"]
            .as_str()
            .unwrap()[..10]
            .to_string()
    };
    assert_eq!(day(&second), "2027-04-21");
    assert_eq!(day(&third), "2027-04-23");
    // Done: the next pass writes nothing.
    w.pass().await;
    assert!(
        !w.standin.calls().iter().any(|c| c.starts_with("PATCH")),
        "{:?}",
        w.standin.calls()
    );
}

// ---------------------------------------------------------------------------------------------
// Changes made in Outlook (ADR 0138)
// ---------------------------------------------------------------------------------------------

impl World {
    async fn get(&self, id: &str) -> Value {
        let (s, v) = send(
            &self.app,
            ADMIN,
            Method::GET,
            &format!("/calendar/events/{id}"),
            None,
        )
        .await;
        assert_eq!(s, StatusCode::OK, "{v}");
        v
    }

    /// The organizer changes the meeting in Outlook.
    fn edit_in_outlook(&self, gid: &str, change: Value) {
        let mut s = self.standin.state();
        let e = s.events.get_mut(gid).unwrap();
        for (k, v) in change.as_object().unwrap() {
            e.body[k] = v.clone();
        }
    }

    async fn audit(&self, action: &str) -> Vec<Value> {
        sqlx::query_scalar(
            "SELECT data FROM audit.events WHERE entity = 'calendar_event' AND action = $1
             ORDER BY id",
        )
        .bind(action)
        .fetch_all(&self.db)
        .await
        .unwrap()
    }
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_change_made_in_outlook_is_taken_into_the_meeting(db: PgPool) {
    let w = world(db).await;
    let id = w
        .create(
            json!({"description": "Agenda", "online_url": "https://meet.example/abc",
                       "attendees": [{"contact_id": JAN}, {"user_id": SALES_ID}]}),
        )
        .await;
    w.pass().await;
    w.standin.calls();
    // The organizer moves it in Outlook, renames it and gives it a place; the text is shown back
    // with other line ends, which is no change.
    w.edit_in_outlook(
        "ev-1",
        json!({
            "subject": "Review (moved)",
            "start": {"dateTime": "2027-04-07T14:00:00.0000000", "timeZone": "UTC"},
            "end": {"dateTime": "2027-04-07T15:30:00.0000000", "timeZone": "UTC"},
            "location": {"displayName": "Room 2"},
            "body": {"contentType": "text", "content": "Agenda\r\n\r\nhttps://meet.example/abc\r\n"},
        }),
    );
    w.standin
        .answer("ev-1", JAN_MAIL, "accepted", "2027-04-02T09:00:00Z");
    w.answers_due().await;
    let r = w.pass().await;
    assert_eq!(
        (r.taken, r.answers, r.written, r.failed),
        (1, 1, 0, 0),
        "{r:?}"
    );
    let ev = w.get(&id).await;
    assert_eq!(ev["title"], "Review (moved)");
    assert_eq!(ev["starts_at"], "2027-04-07T14:00:00Z");
    assert_eq!(ev["ends_at"], "2027-04-07T15:30:00Z");
    assert_eq!(ev["location"], "Room 2");
    assert_eq!(ev["description"], "Agenda");
    assert_eq!(ev["online_url"], "https://meet.example/abc");
    // The answer read with it is for the new time.
    let jan = ev["attendees"]
        .as_array()
        .unwrap()
        .iter()
        .find(|a| a["contact_id"] == JAN)
        .unwrap()
        .clone();
    assert_eq!(jan["response"], "accepted");
    let data = w.audit("updated").await;
    assert_eq!(data.last().unwrap()["by"], "microsoft");
    assert_eq!(
        data.last().unwrap()["fields"],
        json!(["title", "location", "times"])
    );
    // The colleague hears of the new time, as for a change made in TradoCraft.
    let notices: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM core.mail_outbox WHERE to_address = $1 AND calendar_part IS NULL",
    )
    .bind(SALES)
    .fetch_one(&w.db)
    .await
    .unwrap();
    assert!(notices >= 2, "{notices}");
    // Nothing is written back, and the same read takes nothing again.
    w.standin.calls();
    w.answers_due().await;
    let r = w.pass().await;
    assert_eq!((r.taken, r.written), (0, 0), "{r:?}");
    assert_eq!(w.standin.calls(), ["GET events/ev-1"]);
    // The next change in TradoCraft writes the meeting whole, with what Outlook changed.
    w.patch(
        &format!("/calendar/events/{id}"),
        json!({"description": "New agenda"}),
    )
    .await;
    w.pass().await;
    assert_eq!(w.standin.calls(), ["PATCH events/ev-1"]);
    let e = w.standin.event("ev-1");
    assert_eq!(e.body["subject"], "Review (moved)");
    assert_eq!(e.body["location"]["displayName"], "Room 2");
    assert_eq!(
        e.body["body"]["content"],
        "New agenda\n\nhttps://meet.example/abc"
    );
    assert_eq!(w.invitations().await, 0);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_change_made_in_tradocraft_wins_over_one_in_outlook(db: PgPool) {
    let w = world(db).await;
    let id = w.create(json!({})).await;
    w.pass().await;
    w.edit_in_outlook("ev-1", json!({"subject": "Theirs"}));
    // Changed in TradoCraft before Outlook's change was read: written over it.
    w.patch(&format!("/calendar/events/{id}"), json!({"title": "Ours"}))
        .await;
    w.answers_due().await;
    let r = w.pass().await;
    assert_eq!((r.written, r.taken), (1, 0), "{r:?}");
    assert_eq!(w.standin.event("ev-1").body["subject"], "Ours");
    assert_eq!(w.get(&id).await["title"], "Ours");
    // A field changed in Outlook while another changes in TradoCraft: each keeps its own.
    w.edit_in_outlook("ev-1", json!({"location": {"displayName": "Room 3"}}));
    w.answers_due().await;
    assert_eq!(w.pass().await.taken, 1);
    let ev = w.get(&id).await;
    assert_eq!(
        (ev["title"].clone(), ev["location"].clone()),
        (json!("Ours"), json!("Room 3"))
    );
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_meeting_deleted_in_outlook_is_cancelled(db: PgPool) {
    let w = world(db).await;
    let id = w
        .create(json!({"attendees": [{"user_id": SALES_ID}]}))
        .await;
    w.pass().await;
    w.standin.calls();
    // The organizer deletes it in Outlook; Exchange tells the attendees.
    w.standin.state().events.remove("ev-1");
    w.answers_due().await;
    let r = w.pass().await;
    assert_eq!((r.taken, r.failed), (1, 0), "{r:?}");
    assert_eq!(w.get(&id).await["status"], "cancelled");
    assert_eq!(
        w.audit("cancelled").await.last().unwrap()["by"],
        "microsoft"
    );
    // Nothing is written: no cancel of what is gone, no iCalendar mail.
    w.standin.calls();
    w.answers_due().await;
    let r = w.pass().await;
    assert_eq!((r.written, r.taken), (0, 0), "{r:?}");
    assert!(w.standin.calls().is_empty());
    assert_eq!(w.invitations().await, 0);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_mailbox_that_does_not_answer_cancels_nothing(db: PgPool) {
    let w = world(db).await;
    let id = w.create(json!({})).await;
    w.pass().await;
    // Not "item not found" but another 404 (the mailbox is not there): nothing is taken.
    w.standin.state().fail_next = Some(404);
    w.answers_due().await;
    let r = w.pass().await;
    assert_eq!(r.taken, 0, "{r:?}");
    assert_eq!(w.get(&id).await["status"], "confirmed");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_meeting_written_before_is_read_from_its_first_read_on(db: PgPool) {
    let w = world(db).await;
    let id = w.create(json!({})).await;
    w.pass().await;
    // Written before what Outlook shows was kept: the first read only notes it.
    sqlx::query("UPDATE calendar.microsoft_events SET seen = NULL")
        .execute(&w.db)
        .await
        .unwrap();
    w.edit_in_outlook("ev-1", json!({"subject": "Renamed earlier"}));
    w.answers_due().await;
    assert_eq!(w.pass().await.taken, 0);
    assert_eq!(w.get(&id).await["title"], "Review");
    w.edit_in_outlook("ev-1", json!({"subject": "Renamed now"}));
    w.answers_due().await;
    assert_eq!(w.pass().await.taken, 1);
    assert_eq!(w.get(&id).await["title"], "Renamed now");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_series_takes_its_title_but_not_its_times_from_outlook(db: PgPool) {
    let w = world(db).await;
    let id = w.create(json!({"rrule": "FREQ=WEEKLY;COUNT=4"})).await;
    w.pass().await;
    w.edit_in_outlook(
        "ev-1",
        json!({
            "subject": "Weekly review",
            "start": {"dateTime": "2027-04-06T12:00:00", "timeZone": "Europe/Brussels"},
            "end": {"dateTime": "2027-04-06T13:00:00", "timeZone": "Europe/Brussels"},
        }),
    );
    w.answers_due().await;
    assert_eq!(w.pass().await.taken, 1);
    let ev = w.get(&id).await;
    assert_eq!(ev["title"], "Weekly review");
    assert_eq!(ev["starts_at"], "2027-04-06T08:00:00Z");
    assert_eq!(ev["ends_at"], "2027-04-06T09:00:00Z");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_new_time_from_outlook_that_double_books_a_room_is_not_taken(db: PgPool) {
    let w = world(db).await;
    let (s, room) = send(
        &w.app,
        ADMIN,
        Method::POST,
        "/calendar/resources",
        Some(json!({"name": "Board room", "capacity": 8})),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{room}");
    let room = room["id"].as_str().unwrap().to_string();
    // The room is booked on the 7th at 14:00 by a meeting made before the sync was on.
    w.switch(ADMIN, false).await;
    w.create(
        json!({"title": "Board", "starts_at": "2027-04-07T14:00:00Z",
                    "ends_at": "2027-04-07T15:00:00Z", "resource_ids": [room]}),
    )
    .await;
    w.switch(ADMIN, true).await;
    let id = w.create(json!({"resource_ids": [room]})).await;
    w.pass().await;
    w.standin.calls();
    // Moved onto the booking in Outlook, and renamed: the name is taken, the time is not.
    w.edit_in_outlook(
        "ev-1",
        json!({
            "subject": "Review (moved)",
            "start": {"dateTime": "2027-04-07T14:30:00", "timeZone": "UTC"},
            "end": {"dateTime": "2027-04-07T15:30:00", "timeZone": "UTC"},
        }),
    );
    // A guest accepts the new time in Outlook: an answer to a time the meeting does not have.
    w.standin
        .answer("ev-1", GUEST, "accepted", "2027-04-02T09:00:00Z");
    w.answers_due().await;
    let r = w.pass().await;
    assert_eq!((r.failed, r.answers), (0, 0), "{r:?}");
    let ev = w.get(&id).await;
    assert_eq!(ev["title"], "Review (moved)");
    assert_eq!(ev["starts_at"], "2027-04-06T08:00:00Z");
    let refused = w.audit("change_refused").await;
    assert_eq!(refused.len(), 1);
    assert!(
        refused[0]["reason"]
            .as_str()
            .unwrap()
            .contains("Board room"),
        "{refused:?}"
    );
    // TradoCraft's time is written back over Outlook's.
    w.standin.calls();
    let r = w.pass().await;
    assert_eq!(r.written, 1, "{r:?}");
    assert_eq!(w.standin.calls(), ["PATCH events/ev-1"]);
    let e = w.standin.event("ev-1");
    assert_eq!(e.body["start"]["dateTime"], "2027-04-06T10:00:00");
    assert_eq!(e.body["subject"], "Review (moved)");
    // Read again: nothing more to take or refuse.
    w.answers_due().await;
    let r = w.pass().await;
    assert_eq!((r.taken, r.written), (0, 0), "{r:?}");
    assert_eq!(w.audit("change_refused").await.len(), 1);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_create_found_again_is_written_with_the_meeting_as_it_is_now(db: PgPool) {
    let w = world(db).await;
    let id = w.create(json!({})).await;
    // The create fails as far as the worker knows; Exchange made the meeting all the same.
    w.standin.state().fail_next = Some(504);
    assert_eq!(w.pass().await.failed, 1);
    {
        let mut s = w.standin.state();
        s.events.insert(
            "ev-9".into(),
            Event {
                mailbox: ADMIN.into(),
                body: json!({"subject": "Review"}),
                cancelled: false,
            },
        );
        s.by_transaction.insert(id.clone(), "ev-9".into());
        s.log.clear();
    }
    // Renamed in TradoCraft before the create is tried again: the one found is written over.
    w.patch(
        &format!("/calendar/events/{id}"),
        json!({"title": "Renamed"}),
    )
    .await;
    sqlx::query("UPDATE calendar.microsoft_events SET next_try_at = NULL")
        .execute(&w.db)
        .await
        .unwrap();
    // The write over it fails: the one found is known all the same, and not made again.
    w.standin.state().fail_patch = Some(503);
    assert_eq!(w.pass().await.failed, 1);
    assert_eq!(w.standin.calls(), ["POST events", "PATCH events/ev-9"]);
    let gid: Option<String> =
        sqlx::query_scalar("SELECT graph_id FROM calendar.microsoft_events WHERE event_id = $1")
            .bind(Uuid::parse_str(&id).unwrap())
            .fetch_one(&w.db)
            .await
            .unwrap();
    assert_eq!(gid.as_deref(), Some("ev-9"));
    sqlx::query("UPDATE calendar.microsoft_events SET next_try_at = NULL")
        .execute(&w.db)
        .await
        .unwrap();
    let r = w.pass().await;
    assert_eq!((r.written, r.failed), (1, 0), "{r:?}");
    assert_eq!(w.standin.calls(), ["PATCH events/ev-9"]);
    assert_eq!(w.standin.event("ev-9").body["subject"], "Renamed");
    // Read back: nothing older comes back.
    w.answers_due().await;
    assert_eq!(w.pass().await.taken, 0);
    assert_eq!(w.get(&id).await["title"], "Renamed");
}

impl World {
    /// The administrator keeps only the viewer's role (no `calendar.write`), or gets theirs back.
    async fn may_write(&self, may: bool) {
        let roles: &[&str] = if may { &["admin"] } else { &["viewer"] };
        sqlx::query(
            "UPDATE core.user_companies SET roles = $1
             WHERE user_id = (SELECT id FROM core.users WHERE email = $2)",
        )
        .bind(roles)
        .bind(ADMIN)
        .execute(&self.db)
        .await
        .unwrap();
    }
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn an_organizer_who_may_no_longer_change_meetings_changes_nothing_from_outlook(db: PgPool) {
    let w = world(db).await;
    let id = w.create(json!({})).await;
    w.pass().await;
    w.may_write(false).await;
    w.edit_in_outlook("ev-1", json!({"subject": "Renamed in Outlook"}));
    w.answers_due().await;
    let r = w.pass().await;
    assert_eq!((r.taken, r.failed), (0, 0), "{r:?}");
    assert_eq!(w.get(&id).await["title"], "Review");
    // Deleted there: not cancelled here.
    let kept = w.standin.state().events.remove("ev-1").unwrap();
    w.answers_due().await;
    let r = w.pass().await;
    assert_eq!((r.taken, r.failed), (0, 0), "{r:?}");
    assert_eq!(w.get(&id).await["status"], "confirmed");
    // Back again, with the right to change it: the change made there is taken now.
    w.standin.state().events.insert("ev-1".into(), kept);
    w.may_write(true).await;
    w.answers_due().await;
    assert_eq!(w.pass().await.taken, 1);
    assert_eq!(w.get(&id).await["title"], "Renamed in Outlook");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn what_is_written_in_a_meeting_made_private_in_outlook_stays_there(db: PgPool) {
    let w = world(db).await;
    let id = w.create(json!({})).await;
    w.pass().await;
    // Made private there, renamed and moved: the time is taken, the name is not.
    w.edit_in_outlook(
        "ev-1",
        json!({
            "sensitivity": "private",
            "subject": "Talk about Jan's salary",
            "start": {"dateTime": "2027-04-06T09:00:00", "timeZone": "UTC"},
            "end": {"dateTime": "2027-04-06T10:00:00", "timeZone": "UTC"},
        }),
    );
    w.answers_due().await;
    assert_eq!(w.pass().await.taken, 1);
    let ev = w.get(&id).await;
    assert_eq!(ev["title"], "Review");
    assert_eq!(ev["starts_at"], "2027-04-06T09:00:00Z");
    // Made private here as well: the name is taken.
    let (s, v) = w
        .patch(
            &format!("/calendar/events/{id}"),
            json!({"visibility": "private"}),
        )
        .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    w.standin.calls();
    w.pass().await;
    // Written there whole, as private, over its name; renamed there again: taken now.
    w.edit_in_outlook("ev-1", json!({"subject": "Talk about Jan's salary"}));
    w.answers_due().await;
    assert_eq!(w.pass().await.taken, 1);
    assert_eq!(w.get(&id).await["title"], "Talk about Jan's salary");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_meeting_cancelled_in_outlook_and_still_there_is_cancelled(db: PgPool) {
    let w = world(db).await;
    let id = w.create(json!({})).await;
    w.pass().await;
    w.edit_in_outlook("ev-1", json!({"isCancelled": true}));
    w.answers_due().await;
    let r = w.pass().await;
    assert_eq!((r.taken, r.failed), (1, 0), "{r:?}");
    assert_eq!(w.get(&id).await["status"], "cancelled");
}
