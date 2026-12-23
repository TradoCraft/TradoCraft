//! Meetings in the organizer's Google calendar (ADR 0130), against a stand-in for the Google
//! Calendar API and its token endpoint that records every call. The stand-in checks the signed
//! sign-in of the service account and that each token is used only for the calendar of the person
//! it was issued for.

mod common;

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::{Arc, Mutex, MutexGuard};

use axum::body::Bytes;
use axum::extract::State as AxumState;
use axum::http::{HeaderMap, Method, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use common::{call, setup};
use serde_json::{json, Value};
use sqlx::PgPool;
use tradocraft_calendar::google::{sync_google, GoogleClient, SyncReport};
use tradocraft_helpdesk::mailboxes::SecretRequest;
use uuid::Uuid;

const ADMIN: &str = "admin@example.com";
const SALES: &str = "sales@example.com";
const JAN: &str = "00000000-0000-7000-8000-000000000601"; // contact of Alpha
const JAN_MAIL: &str = "jan.peeters@alpha.example";
const GUEST: &str = "guest@free.example";
const ACCOUNT: &str = "sync@tradocraft-test.iam.gserviceaccount.com";

// The third RSA key of the tests' identity provider (common/idp.rs), made for the tests only,
// and its public modulus.
const PRIVATE_KEY: &str = include_str!("common/keys/test_rsa_3.pem");
const MODULUS: &str = "3wqIHZXEw6pC5dAH_a4VWjJyDbFg3NlkSX5oemxybjaYYpB8P0RJaAwiyv8Wz2W9h43K5YUM-jxMf6b97PZgbhU2G1Qbg9WLef0bQUhoxN5YUIP2GCTZrWgMD6OfgSWPYx6Ftg9ibBHGd33Y_7SsYTCNBU_eDj4J1JuCHxjAkmQsQDcPeFkOZgIqmmO2CfueU99ph3JLSleyOAQ2YpSAYKglY8FW9YvcRD7sd361CcTJmczMumPtNKmVvxHhMXjsrxD7vharII4SMidki3k1bi6aLhG5MvYYMxp3fgjcgriPE756LGzlyRvzWvbWUyKbQ661CHZiVVwy4oIpWWVwvw";

// ---------------------------------------------------------------------------------------------
// The stand-in
// ---------------------------------------------------------------------------------------------

#[derive(Debug, Clone)]
struct Event {
    calendar: String,
    body: Value,
    /// "confirmed", or "cancelled" once deleted (Google keeps it).
    status: String,
}

#[derive(Debug, Clone)]
struct Instance {
    master: String,
    original_start: String,
    deleted: bool,
    changes: Option<Value>,
}

#[derive(Default)]
struct State {
    events: BTreeMap<String, Event>,
    /// Ids ever used: Google refuses them for a new event (409), even once the event is gone.
    used: BTreeSet<String>,
    instances: BTreeMap<String, Instance>,
    /// Answers per event: (address, responseStatus), and the event's `updated` time.
    answers: HashMap<String, Vec<(String, String)>>,
    updated: HashMap<String, String>,
    /// Every API call: method and path after the calendar.
    log: Vec<(String, String)>,
    /// The status the next API call (not sign-in) fails with.
    fail_next: Option<u16>,
    /// The people tokens were issued for.
    subjects: Vec<String>,
}

type Shared = Arc<Mutex<State>>;

struct Standin {
    shared: Shared,
    base: String,
}

fn reply(status: StatusCode, body: Value) -> Response {
    (status, axum::Json(body)).into_response()
}

fn api_error(status: StatusCode, message: &str) -> Response {
    reply(
        status,
        json!({"error": {"code": status.as_u16(), "message": message}}),
    )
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

fn form(s: &str) -> HashMap<String, String> {
    s.split('&')
        .filter(|p| !p.is_empty())
        .map(|p| {
            let (k, v) = p.split_once('=').unwrap_or((p, ""));
            (decode(k), decode(v))
        })
        .collect()
}

#[derive(serde::Deserialize)]
struct Claims {
    iss: String,
    sub: String,
    scope: String,
}

async fn handle(
    AxumState(shared): AxumState<Shared>,
    method: Method,
    uri: Uri,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    let mut s = shared.lock().unwrap();
    // Sign-in: /token with a JWT signed by the service account's key.
    if uri.path() == "/token" {
        let f = form(&String::from_utf8_lossy(&body));
        if f.get("grant_type").map(String::as_str)
            != Some("urn:ietf:params:oauth:grant-type:jwt-bearer")
        {
            return reply(
                StatusCode::BAD_REQUEST,
                json!({"error": "unsupported_grant_type"}),
            );
        }
        let mut v = jsonwebtoken::Validation::new(jsonwebtoken::Algorithm::RS256);
        v.set_audience(&["https://oauth2.googleapis.com/token"]);
        let key = jsonwebtoken::DecodingKey::from_rsa_components(MODULUS, "AQAB").unwrap();
        let Ok(t) = jsonwebtoken::decode::<Claims>(
            f.get("assertion").map(String::as_str).unwrap_or(""),
            &key,
            &v,
        ) else {
            return reply(
                StatusCode::BAD_REQUEST,
                json!({"error": "invalid_grant", "error_description": "Invalid JWT Signature."}),
            );
        };
        if t.claims.iss != ACCOUNT
            || t.claims.scope != "https://www.googleapis.com/auth/calendar.events"
        {
            return reply(
                StatusCode::UNAUTHORIZED,
                json!({"error": "unauthorized_client", "error_description": "Client is unauthorized to retrieve access tokens using this method."}),
            );
        }
        s.subjects.push(t.claims.sub.clone());
        return reply(
            StatusCode::OK,
            json!({"access_token": format!("tok:{}", t.claims.sub), "expires_in": 3600}),
        );
    }
    // /calendar/v3/calendars/{calendar}/events[/{id}[/instances]]
    let parts: Vec<String> = uri
        .path()
        .trim_start_matches('/')
        .split('/')
        .map(decode)
        .collect();
    let parts: Vec<&str> = parts.iter().map(String::as_str).collect();
    let (Some(&"calendars"), Some(calendar), Some(&"events")) =
        (parts.get(2), parts.get(3), parts.get(4))
    else {
        return api_error(StatusCode::NOT_FOUND, "no such path");
    };
    let calendar = calendar.to_string();
    // A token acts as one person: it opens their calendar only.
    if headers.get("authorization").and_then(|h| h.to_str().ok())
        != Some(&format!("Bearer tok:{calendar}"))
    {
        return api_error(StatusCode::FORBIDDEN, "not this person's calendar");
    }
    let q = form(uri.query().unwrap_or(""));
    if method != Method::GET && q.get("sendUpdates").map(String::as_str) != Some("all") {
        return api_error(
            StatusCode::BAD_REQUEST,
            "the stand-in wants sendUpdates=all",
        );
    }
    s.log.push((method.to_string(), parts[4..].join("/")));
    if let Some(code) = s.fail_next.take() {
        return api_error(
            StatusCode::from_u16(code).unwrap(),
            "the stand-in was told to fail",
        );
    }
    let json_body: Value = serde_json::from_slice(&body).unwrap_or(Value::Null);
    match (
        method.as_str(),
        parts.get(5).copied(),
        parts.get(6).copied(),
    ) {
        ("POST", None, None) => {
            let id = json_body["id"].as_str().unwrap_or("").to_string();
            let ok = (5..=1024).contains(&id.len())
                && id
                    .chars()
                    .all(|c| c.is_ascii_digit() || ('a'..='v').contains(&c));
            if !ok {
                return api_error(StatusCode::BAD_REQUEST, "Invalid resource id value.");
            }
            if !s.used.insert(id.clone()) {
                return api_error(
                    StatusCode::CONFLICT,
                    "The requested identifier already exists.",
                );
            }
            s.events.insert(
                id.clone(),
                Event {
                    calendar,
                    body: json_body,
                    status: "confirmed".into(),
                },
            );
            reply(StatusCode::OK, json!({"id": id}))
        }
        ("PATCH", Some(id), None) => {
            if let Some(e) = s.events.get_mut(id) {
                let moved = json_body
                    .get("start")
                    .is_some_and(|v| *v != e.body["start"]);
                for (k, v) in json_body.as_object().unwrap() {
                    e.body[k] = v.clone();
                }
                if json_body["status"] == "confirmed" {
                    e.status = "confirmed".into();
                }
                if moved {
                    s.answers.remove(id);
                }
            } else if let Some(i) = s.instances.get_mut(id) {
                i.changes = Some(json_body);
                i.deleted = false;
            } else {
                return api_error(StatusCode::NOT_FOUND, "Not Found");
            }
            reply(StatusCode::OK, json!({"id": id}))
        }
        ("DELETE", Some(id), None) => {
            if let Some(e) = s.events.get_mut(id) {
                if e.status == "cancelled" {
                    return api_error(StatusCode::GONE, "Resource has been deleted");
                }
                e.status = "cancelled".into();
            } else if let Some(i) = s.instances.get_mut(id) {
                if i.deleted {
                    return api_error(StatusCode::GONE, "Resource has been deleted");
                }
                i.deleted = true;
            } else {
                return api_error(StatusCode::NOT_FOUND, "Not Found");
            }
            StatusCode::NO_CONTENT.into_response()
        }
        ("GET", Some(id), Some("instances")) => {
            match s.events.get(id) {
                None => return api_error(StatusCode::NOT_FOUND, "Not Found"),
                Some(e) if e.status == "cancelled" => {
                    return api_error(StatusCode::GONE, "Resource has been deleted");
                }
                Some(_) => {}
            }
            let start = q.get("originalStart").cloned().unwrap_or_default();
            let items: Vec<Value> = s
                .instances
                .iter()
                .filter(|(_, i)| i.master == id && i.original_start == start)
                .map(|(k, _)| json!({"id": k}))
                .collect();
            reply(StatusCode::OK, json!({"items": items}))
        }
        ("GET", Some(id), None) => {
            let Some(e) = s.events.get(id) else {
                return api_error(StatusCode::NOT_FOUND, "Not Found");
            };
            let given = s.answers.get(id).cloned().unwrap_or_default();
            let mut attendees: Vec<Value> = e.body["attendees"]
                .as_array()
                .cloned()
                .unwrap_or_default()
                .into_iter()
                .map(|a| {
                    let address = a["email"].as_str().unwrap().to_string();
                    let status = given
                        .iter()
                        .find(|(m, _)| m.eq_ignore_ascii_case(&address))
                        .map(|(_, r)| r.clone())
                        .unwrap_or("needsAction".into());
                    json!({"email": address, "responseStatus": status})
                })
                .collect();
            attendees.push(
                json!({"email": e.calendar, "organizer": true, "responseStatus": "accepted"}),
            );
            let updated = s
                .updated
                .get(id)
                .cloned()
                .unwrap_or("2026-01-01T00:00:00.000Z".into());
            reply(
                StatusCode::OK,
                json!({
                    "id": id, "status": e.status, "attendees": attendees, "updated": updated,
                    // As written, or as the organizer changed it in Google.
                    "summary": e.body["summary"], "description": e.body["description"],
                    "location": e.body["location"], "start": e.body["start"],
                    "end": e.body["end"], "visibility": e.body["visibility"],
                }),
            )
        }
        _ => api_error(StatusCode::NOT_FOUND, "no such path"),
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

    fn client(&self) -> GoogleClient {
        GoogleClient::with_urls(
            &format!("{}/calendar/v3", self.base),
            &format!("{}/token", self.base),
        )
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.shared.lock().unwrap()
    }

    /// The API calls since the last look, as "METHOD path" after the calendar.
    fn calls(&self) -> Vec<String> {
        std::mem::take(&mut self.state().log)
            .into_iter()
            .map(|(m, p)| format!("{m} {p}"))
            .collect()
    }

    fn event(&self, id: &str) -> Event {
        self.state().events[id].clone()
    }

    /// An occurrence of the series `master` that Google made, at `start`.
    fn add_instance(&self, master: &str, start: &str) -> String {
        let id = format!("{master}_{}", start.replace(['-', ':'], ""));
        self.state().instances.insert(
            id.clone(),
            Instance {
                master: master.into(),
                original_start: start.into(),
                deleted: false,
                changes: None,
            },
        );
        id
    }

    fn instance(&self, id: &str) -> Instance {
        self.state().instances[id].clone()
    }

    fn answer(&self, event: &str, address: &str, response: &str, updated: &str) {
        let mut s = self.state();
        let list = s.answers.entry(event.into()).or_default();
        list.retain(|(m, _)| m != address);
        list.push((address.into(), response.into()));
        s.updated.insert(event.into(), updated.into());
    }
}

// ---------------------------------------------------------------------------------------------
// The world
// ---------------------------------------------------------------------------------------------

fn secrets(req: &SecretRequest<'_>) -> Option<String> {
    // The JSON key file as Google gives it.
    (req.reference == "CALENDAR").then(|| {
        json!({"type": "service_account", "client_email": ACCOUNT, "private_key": PRIVATE_KEY})
            .to_string()
    })
}

fn no_secrets(_: &SecretRequest<'_>) -> Option<String> {
    None
}

fn broken_key(req: &SecretRequest<'_>) -> Option<String> {
    (req.reference == "CALENDAR").then(|| "-----BEGIN PRIVATE KEY-----\nAAAA\n".to_string())
}

/// The meeting's event id in Google.
fn gid(id: &str) -> String {
    Uuid::parse_str(id).unwrap().simple().to_string()
}

struct World {
    app: axum::Router,
    db: PgPool,
    standin: Standin,
    client: GoogleClient,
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
    w.switch(ADMIN, json!({"google_sync": true})).await;
    w
}

impl World {
    async fn connect(&self, active: bool) {
        let (s, v) = send(
            &self.app,
            ADMIN,
            Method::PUT,
            "/calendar/google-connection",
            Some(json!({"client_email": ACCOUNT, "secret_ref": "CALENDAR", "active": active})),
        )
        .await;
        assert_eq!(s, StatusCode::OK, "{v}");
    }

    async fn settings(&self, user: &str, sync: Value) -> (StatusCode, Value) {
        let mut b = json!({"reminder_minutes": 15, "email_notifications": true,
                           "activity_reminders": true});
        b.as_object_mut()
            .unwrap()
            .extend(sync.as_object().unwrap().clone());
        send(&self.app, user, Method::PUT, "/calendar/settings", Some(b)).await
    }

    async fn switch(&self, user: &str, sync: Value) {
        let (s, v) = self.settings(user, sync).await;
        assert_eq!(s, StatusCode::OK, "{v}");
    }

    async fn pass_with(
        &self,
        secrets: tradocraft_helpdesk::mailboxes::SecretLookup<'_>,
    ) -> SyncReport {
        sync_google(&self.db, &self.client, secrets).await.unwrap()
    }

    async fn pass(&self) -> SyncReport {
        self.pass_with(&secrets).await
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

    async fn cancel(&self, uri: &str) {
        let (s, v) = send(&self.app, ADMIN, Method::DELETE, uri, None).await;
        assert_eq!(s, StatusCode::NO_CONTENT, "{v}");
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

    /// Makes every meeting due again: answers to read, and failed writes to try.
    async fn due(&self) {
        sqlx::query("UPDATE calendar.google_events SET answers_read_at = NULL, next_try_at = NULL")
            .execute(&self.db)
            .await
            .unwrap();
    }

    async fn connection(&self) -> Value {
        let (s, v) = send(
            &self.app,
            ADMIN,
            Method::GET,
            "/calendar/google-connection",
            None,
        )
        .await;
        assert_eq!(s, StatusCode::OK, "{v}");
        v["connection"].clone()
    }

    async fn jan_answer(&self, id: &str) -> String {
        sqlx::query_scalar(
            "SELECT response FROM calendar.attendees WHERE event_id = $1 AND contact_id IS NOT NULL",
        )
        .bind(Uuid::parse_str(id).unwrap())
        .fetch_one(&self.db)
        .await
        .unwrap()
    }

    /// Who recorded each answer, oldest first.
    async fn answered_by(&self) -> Vec<String> {
        sqlx::query_scalar(
            "SELECT data->>'by' FROM audit.events
             WHERE entity = 'calendar_event' AND action = 'responded'",
        )
        .fetch_all(&self.db)
        .await
        .unwrap()
    }
}

// ---------------------------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------------------------

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn an_administrator_connects_the_company_and_a_person_chooses_one_calendar(db: PgPool) {
    let app = setup(db.clone()).await;
    let standin = Standin::start().await;
    let w = World {
        client: standin.client(),
        app,
        db,
        standin,
    };
    assert!(w.connection().await.is_null());
    let (s, v) = send(&w.app, SALES, Method::GET, "/calendar/settings", None).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(
        (v["google_available"].clone(), v["google_sync"].clone()),
        (json!(false), json!(false))
    );
    // Not before the company is connected.
    let (s, v) = w.settings(SALES, json!({"google_sync": true})).await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{v}");
    // Only an administrator connects, with a usable address and secret name.
    let good = json!({"client_email": ACCOUNT, "secret_ref": "CALENDAR", "active": true});
    let (s, _) = send(
        &w.app,
        SALES,
        Method::PUT,
        "/calendar/google-connection",
        Some(good.clone()),
    )
    .await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    for bad in [
        json!({"client_email": "no address", "secret_ref": "CALENDAR", "active": true}),
        json!({"client_email": ACCOUNT, "secret_ref": "calendar", "active": true}),
    ] {
        let (s, v) = send(
            &w.app,
            ADMIN,
            Method::PUT,
            "/calendar/google-connection",
            Some(bad),
        )
        .await;
        assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{v}");
    }
    w.connect(true).await;
    assert_eq!(w.connection().await["client_email"], ACCOUNT);
    w.switch(SALES, json!({"google_sync": true})).await;
    let (_, v) = send(&w.app, SALES, Method::GET, "/calendar/settings", None).await;
    assert_eq!(
        (v["google_available"].clone(), v["google_sync"].clone()),
        (json!(true), json!(true))
    );
    // One calendar per person: Microsoft 365 too is refused.
    let (s, v) = send(
        &w.app,
        ADMIN,
        Method::PUT,
        "/calendar/microsoft-connection",
        Some(json!({"tenant_id": "contoso.onmicrosoft.com", "client_id": "11111111-2222-3333-4444-555555555555",
                    "secret_ref": "CALENDAR", "active": true})),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let (s, v) = w.settings(SALES, json!({"microsoft_sync": true})).await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{v}");
    assert!(v.to_string().contains("one calendar"), "{v}");
    w.switch(SALES, json!({"microsoft_sync": true, "google_sync": false}))
        .await;
    let (_, v) = send(&w.app, SALES, Method::GET, "/calendar/settings", None).await;
    assert_eq!(
        (v["microsoft_sync"].clone(), v["google_sync"].clone()),
        (json!(true), json!(false))
    );

    // A missing or unreadable key is shown on the connection.
    w.pass_with(&no_secrets).await;
    let e = w.connection().await["last_error"]
        .as_str()
        .unwrap()
        .to_string();
    assert!(e.contains("MAILBOX_SECRET_CALENDAR"), "{e}");
    w.pass_with(&broken_key).await;
    let e = w.connection().await["last_error"]
        .as_str()
        .unwrap()
        .to_string();
    assert!(e.contains("cannot be read"), "{e}");
    // Fixed: the error goes, but nothing was asked of Google yet, so nothing shows as synced.
    w.pass().await;
    let c = w.connection().await;
    assert!(
        c["last_error"].is_null() && c["last_ok_at"].is_null(),
        "{c}"
    );
    // The first meeting written shows the delegation works.
    w.switch(ADMIN, json!({"google_sync": true})).await;
    w.create(json!({})).await;
    let r = w.pass().await;
    assert_eq!(r.written, 1, "{r:?}");
    let c = w.connection().await;
    assert!(
        c["last_error"].is_null() && !c["last_ok_at"].is_null(),
        "{c}"
    );
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_meeting_goes_to_the_organizers_calendar_and_google_invites(db: PgPool) {
    let w = world(db).await;
    let id = w.create(json!({})).await;
    assert_eq!(w.synced_to(&id).await.as_deref(), Some("google"));
    // No iCalendar mail: Google invites.
    assert_eq!(w.invitations().await, 0);
    let r = w.pass().await;
    assert_eq!((r.written, r.failed), (1, 0), "{r:?}");
    let g = gid(&id);
    assert_eq!(w.standin.calls(), ["POST events"]);
    // As the organizer, in their calendar.
    assert_eq!(w.standin.state().subjects, [ADMIN]);
    let e = w.standin.event(&g);
    assert_eq!(e.calendar, ADMIN);
    assert_eq!(e.body["id"], g);
    assert_eq!(
        e.body["start"],
        json!({"dateTime": "2027-04-06T10:00:00+02:00", "timeZone": "Europe/Brussels"})
    );
    assert_eq!(e.body["summary"], "Review");
    let mut people: Vec<(String, bool)> = e.body["attendees"]
        .as_array()
        .unwrap()
        .iter()
        .map(|a| {
            (
                a["email"].as_str().unwrap().to_string(),
                a["optional"].as_bool().unwrap(),
            )
        })
        .collect();
    people.sort();
    assert_eq!(
        people,
        [(GUEST.to_string(), true), (JAN_MAIL.to_string(), false)]
    );
    // Nothing changed: nothing written.
    w.pass().await;
    assert!(w.standin.calls().is_empty());
    // A change, then the cancellation.
    let (s, _) = w
        .patch(
            &format!("/calendar/events/{id}"),
            json!({"title": "Review, again"}),
        )
        .await;
    assert_eq!(s, StatusCode::OK);
    w.pass().await;
    assert_eq!(w.standin.calls(), [format!("PATCH events/{g}")]);
    assert_eq!(w.standin.event(&g).body["summary"], "Review, again");
    w.cancel(&format!("/calendar/events/{id}")).await;
    w.pass().await;
    assert_eq!(w.standin.calls(), [format!("DELETE events/{g}")]);
    assert_eq!(w.standin.event(&g).status, "cancelled");
    assert_eq!(w.invitations().await, 0);
    // The token was asked for once.
    assert_eq!(w.standin.state().subjects.len(), 1);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_series_and_its_changed_occurrences_are_written_once(db: PgPool) {
    let w = world(db).await;
    // Google repeats what Exchange cannot (the 31st): synced all the same.
    let monthly = w
        .create(json!({"rrule": "FREQ=MONTHLY;BYMONTHDAY=31;COUNT=3"}))
        .await;
    assert_eq!(w.synced_to(&monthly).await.as_deref(), Some("google"));
    let id = w
        .create(json!({"rrule": "FREQ=WEEKLY;BYDAY=TU;COUNT=6"}))
        .await;
    w.pass().await;
    assert_eq!(w.standin.calls(), ["POST events", "POST events"]);
    let g = gid(&id);
    assert_eq!(
        w.standin.event(&g).body["recurrence"],
        json!(["RRULE:FREQ=WEEKLY;BYDAY=TU;COUNT=6"])
    );
    assert_eq!(
        w.standin.event(&gid(&monthly)).body["recurrence"],
        json!(["RRULE:FREQ=MONTHLY;BYMONTHDAY=31;COUNT=3"])
    );
    let second = w.standin.add_instance(&g, "2027-04-13T08:00:00Z");
    let third = w.standin.add_instance(&g, "2027-04-20T08:00:00Z");
    let uri = format!("/calendar/events/{id}");
    // Moved past the next occurrence's day: Google allows it.
    let (s, v) = w
        .patch(
            &format!("{uri}?scope=this&occurrence=2027-04-13T08:00:00Z"),
            json!({"starts_at": "2027-04-21T12:00:00Z", "ends_at": "2027-04-21T13:00:00Z"}),
        )
        .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    w.cancel(&format!("{uri}?scope=this&occurrence=2027-04-20T08:00:00Z"))
        .await;
    w.pass().await;
    let mut calls = w.standin.calls();
    calls.sort();
    assert_eq!(
        calls,
        [
            format!("DELETE events/{third}"),
            format!("GET events/{g}/instances"),
            format!("GET events/{g}/instances"),
            format!("PATCH events/{second}"),
        ]
    );
    let moved = w.standin.instance(&second).changes.unwrap();
    assert_eq!(
        moved["start"],
        json!({"dateTime": "2027-04-21T14:00:00+02:00", "timeZone": "Europe/Brussels"})
    );
    assert!(w.standin.instance(&third).deleted);
    // Written once: the next change of the series alone writes the series alone.
    w.patch(&uri, json!({"title": "Weekly"})).await;
    w.pass().await;
    assert_eq!(w.standin.calls(), [format!("PATCH events/{g}")]);
    assert_eq!(w.invitations().await, 0);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn answers_that_changed_in_google_are_recorded(db: PgPool) {
    let w = world(db).await;
    let id = w.create(json!({})).await;
    let g = gid(&id);
    w.pass().await;
    // Nobody answered yet.
    assert_eq!(w.pass().await.answers, 0);
    w.standin
        .answer(&g, JAN_MAIL, "accepted", "2026-03-01T09:00:00.000Z");
    w.standin
        .answer(&g, GUEST, "tentative", "2026-03-01T09:00:00.000Z");
    w.due().await;
    assert_eq!(w.pass().await.answers, 2);
    assert_eq!(w.jan_answer(&id).await, "accepted");
    assert_eq!(w.answered_by().await, ["google", "google"]);
    // Read again: the same answers change nothing.
    w.due().await;
    assert_eq!(w.pass().await.answers, 0);
    // An answer given in TradoCraft after that stands while Google says the same as before.
    sqlx::query(
        "UPDATE calendar.attendees SET response = 'declined', responded_at = '2026-03-01T10:00:00Z'
         WHERE event_id = $1 AND contact_id IS NOT NULL",
    )
    .bind(Uuid::parse_str(&id).unwrap())
    .execute(&w.db)
    .await
    .unwrap();
    w.due().await;
    assert_eq!(w.pass().await.answers, 0);
    assert_eq!(w.jan_answer(&id).await, "declined");
    // Jan changes the answer in Google later: it counts.
    w.standin
        .answer(&g, JAN_MAIL, "tentative", "2026-03-01T11:00:00.000Z");
    w.due().await;
    assert_eq!(w.pass().await.answers, 1);
    assert_eq!(w.jan_answer(&id).await, "tentative");
    // A change in Google before the answer on record does not.
    sqlx::query(
        "UPDATE calendar.attendees SET response = 'declined', responded_at = '2026-03-01T12:00:00Z'
         WHERE event_id = $1 AND contact_id IS NOT NULL",
    )
    .bind(Uuid::parse_str(&id).unwrap())
    .execute(&w.db)
    .await
    .unwrap();
    w.standin
        .answer(&g, JAN_MAIL, "accepted", "2026-03-01T11:30:00.000Z");
    w.due().await;
    assert_eq!(w.pass().await.answers, 0);
    assert_eq!(w.jan_answer(&id).await, "declined");
    // Not read while a change waits to be written.
    w.patch(&format!("/calendar/events/{id}"), json!({"title": "Later"}))
        .await;
    w.standin.calls();
    w.standin.state().fail_next = Some(503);
    w.due().await;
    let r = w.pass().await;
    assert_eq!((r.written, r.answers, r.failed), (0, 0, 1), "{r:?}");
    assert_eq!(w.standin.calls(), [format!("PATCH events/{g}")]);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_new_time_asks_again_and_the_same_answer_counts(db: PgPool) {
    let w = world(db).await;
    let id = w.create(json!({})).await;
    let g = gid(&id);
    w.pass().await;
    w.standin
        .answer(&g, JAN_MAIL, "accepted", "2026-03-01T09:00:00.000Z");
    w.due().await;
    assert_eq!(w.pass().await.answers, 1);
    assert_eq!(w.jan_answer(&id).await, "accepted");
    // A new time asks everyone again, in TradoCraft and in Google.
    let (s, v) = w
        .patch(
            &format!("/calendar/events/{id}"),
            json!({"starts_at": "2027-04-07T08:00:00Z", "ends_at": "2027-04-07T09:00:00Z"}),
        )
        .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(w.jan_answer(&id).await, "needs_action");
    assert_eq!(w.pass().await.written, 1);
    // Jan accepts the new time, as before: that is a new answer.
    w.standin
        .answer(&g, JAN_MAIL, "accepted", "2030-01-01T09:00:00.000Z");
    w.due().await;
    assert_eq!(w.pass().await.answers, 1);
    assert_eq!(w.jan_answer(&id).await, "accepted");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn answers_that_could_not_be_read_are_shown_until_they_are(db: PgPool) {
    let w = world(db).await;
    w.create(json!({})).await;
    w.pass().await;
    w.due().await;
    w.standin.state().fail_next = Some(503);
    let r = w.pass().await;
    assert_eq!(r.failed, 1, "{r:?}");
    let c = w.connection().await;
    assert!(c["last_error"].as_str().is_some(), "{c}");
    // A pass with nothing to do keeps showing it.
    let r = w.pass().await;
    assert_eq!((r.written, r.answers, r.failed), (0, 0, 0), "{r:?}");
    let c = w.connection().await;
    assert!(c["last_error"].as_str().unwrap().contains("answers"), "{c}");
    // Read again: gone.
    w.due().await;
    w.pass().await;
    assert!(w.connection().await["last_error"].is_null());
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_meeting_deleted_in_google_comes_back_with_the_next_change(db: PgPool) {
    let w = world(db).await;
    let id = w.create(json!({})).await;
    let g = gid(&id);
    w.pass().await;
    w.standin.calls();
    // Deleted in Google: kept there as cancelled, and brought back by the next change.
    w.standin.state().events.get_mut(&g).unwrap().status = "cancelled".into();
    w.patch(&format!("/calendar/events/{id}"), json!({"title": "Back"}))
        .await;
    let r = w.pass().await;
    assert_eq!((r.written, r.failed), (1, 0), "{r:?}");
    assert_eq!(w.standin.calls(), [format!("PATCH events/{g}")]);
    assert_eq!(w.standin.event(&g).status, "confirmed");
    // Gone for good: made again under the next id.
    w.standin.state().events.remove(&g);
    w.patch(&format!("/calendar/events/{id}"), json!({"title": "Again"}))
        .await;
    let r = w.pass().await;
    assert_eq!((r.written, r.failed), (1, 0), "{r:?}");
    let again = format!("{g}v2");
    assert_eq!(
        w.standin.calls(),
        [format!("PATCH events/{g}"), "POST events".to_string()]
    );
    assert_eq!(w.standin.event(&again).body["summary"], "Again");
    w.patch(&format!("/calendar/events/{id}"), json!({"title": "Third"}))
        .await;
    w.pass().await;
    assert_eq!(w.standin.calls(), [format!("PATCH events/{again}")]);

    // A series deleted in Google, and only an occurrence changes: brought back first.
    let series = w
        .create(json!({"rrule": "FREQ=WEEKLY;BYDAY=TU;COUNT=6"}))
        .await;
    let sg = gid(&series);
    w.pass().await;
    w.standin.calls();
    let second = w.standin.add_instance(&sg, "2027-04-13T08:00:00Z");
    w.standin.state().events.get_mut(&sg).unwrap().status = "cancelled".into();
    let (s, v) = w
        .patch(
            &format!("/calendar/events/{series}?scope=this&occurrence=2027-04-13T08:00:00Z"),
            json!({"title": "Second"}),
        )
        .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let r = w.pass().await;
    assert_eq!((r.written, r.failed), (1, 0), "{r:?}");
    assert_eq!(
        w.standin.calls(),
        [
            format!("GET events/{sg}/instances"),
            format!("PATCH events/{sg}"),
            format!("GET events/{sg}/instances"),
            format!("PATCH events/{second}"),
        ]
    );
    assert_eq!(w.standin.event(&sg).status, "confirmed");
    assert_eq!(
        w.standin.instance(&second).changes.unwrap()["summary"],
        "Second"
    );
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_series_gone_from_google_is_made_again_when_an_occurrence_is_cancelled(db: PgPool) {
    let w = world(db).await;
    let series = w
        .create(json!({"rrule": "FREQ=WEEKLY;BYDAY=TU;COUNT=6"}))
        .await;
    let sg = gid(&series);
    w.pass().await;
    w.standin.add_instance(&sg, "2027-04-13T08:00:00Z");
    let uri = format!("/calendar/events/{series}?scope=this&occurrence=2027-04-13T08:00:00Z");
    w.patch(&uri, json!({"title": "Second"})).await;
    w.pass().await;
    // Gone for good, with its occurrences; the remembered occurrence is then cancelled.
    {
        let mut s = w.standin.state();
        s.events.remove(&sg);
        s.instances.clear();
    }
    w.standin.calls();
    let again = format!("{sg}v2");
    let second = w.standin.add_instance(&again, "2027-04-13T08:00:00Z");
    let (s, _) = send(&w.app, ADMIN, Method::DELETE, &uri, None).await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    let r = w.pass().await;
    assert_eq!((r.written, r.failed), (1, 0), "{r:?}");
    let calls = w.standin.calls();
    assert!(calls.contains(&"POST events".to_string()), "{calls:?}");
    assert!(w.standin.instance(&second).deleted, "{calls:?}");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_create_whose_answer_was_lost_is_not_made_twice(db: PgPool) {
    let w = world(db).await;
    let id = w.create(json!({})).await;
    let g = gid(&id);
    // Google made it, but the answer never came: the create is sent again and finds it (409),
    // and what it holds is written over.
    w.standin.state().used.insert(g.clone());
    w.standin.state().events.insert(
        g.clone(),
        Event {
            calendar: ADMIN.into(),
            body: json!({"id": g, "summary": "Old"}),
            status: "confirmed".into(),
        },
    );
    let r = w.pass().await;
    assert_eq!((r.written, r.failed), (1, 0), "{r:?}");
    assert_eq!(
        w.standin.calls(),
        ["POST events".to_string(), format!("PATCH events/{g}")]
    );
    assert_eq!(w.standin.event(&g).body["summary"], "Review");

    // A create that failed, then the cancellation: Google may hold it, so it is deleted by its
    // id (gone already counts as deleted), and no iCalendar mail goes out.
    let other = w.create(json!({"title": "Other"})).await;
    w.standin.state().fail_next = Some(504);
    assert_eq!(w.pass().await.failed, 1);
    w.standin.calls();
    w.cancel(&format!("/calendar/events/{other}")).await;
    w.due().await;
    let r = w.pass().await;
    assert_eq!((r.written, r.failed), (1, 0), "{r:?}");
    // (The first meeting's answers are read as well.)
    let other_calls: Vec<String> = w
        .standin
        .calls()
        .into_iter()
        .filter(|c| !c.starts_with("GET"))
        .collect();
    assert_eq!(other_calls, [format!("DELETE events/{}", gid(&other))]);
    assert_eq!(w.invitations().await, 0);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn switched_off_the_changes_wait_and_what_google_never_had_goes_by_mail(db: PgPool) {
    let w = world(db).await;
    let written = w.create(json!({})).await;
    w.pass().await;
    w.standin.calls();
    let unsent = w.create(json!({"title": "Unsent"})).await;
    assert_eq!(w.invitations().await, 0);
    w.connect(false).await;
    // Google never had it: its invitations go out by mail now.
    assert_eq!(w.synced_to(&unsent).await, None);
    assert_eq!(w.invitations().await, 2);
    // Google invited for this one: its change waits.
    w.patch(
        &format!("/calendar/events/{written}"),
        json!({"title": "Later"}),
    )
    .await;
    assert_eq!(w.invitations().await, 2);
    w.pass().await;
    assert!(w.standin.calls().is_empty());
    // It cannot go while that meeting is to come.
    let (s, v) = send(
        &w.app,
        ADMIN,
        Method::DELETE,
        "/calendar/google-connection",
        None,
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{v}");
    w.connect(true).await;
    w.pass().await;
    assert_eq!(
        w.standin.calls(),
        [format!("PATCH events/{}", gid(&written))]
    );
    // Cancelled and written: now it can.
    w.cancel(&format!("/calendar/events/{written}")).await;
    w.pass().await;
    let (s, v) = send(
        &w.app,
        ADMIN,
        Method::DELETE,
        "/calendar/google-connection",
        None,
    )
    .await;
    assert_eq!(s, StatusCode::NO_CONTENT, "{v}");
    assert_eq!(w.synced_to(&written).await, None);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn failures_are_shown_and_tried_again_later(db: PgPool) {
    let w = world(db).await;
    w.create(json!({})).await;
    w.standin.state().fail_next = Some(503);
    let r = w.pass().await;
    assert_eq!((r.written, r.failed), (0, 1), "{r:?}");
    let e = w.connection().await["last_error"]
        .as_str()
        .unwrap()
        .to_string();
    assert!(e.contains("503"), "{e}");
    // Not tried again at once, and still shown.
    w.pass().await;
    assert_eq!(w.standin.calls(), ["POST events"]);
    let e = w.connection().await["last_error"]
        .as_str()
        .unwrap()
        .to_string();
    assert!(e.contains("1 meeting(s) wait") && e.contains("503"), "{e}");
    w.due().await;
    let r = w.pass().await;
    assert_eq!((r.written, r.failed), (1, 0), "{r:?}");
    assert!(w.connection().await["last_error"].is_null());
}

// ---------------------------------------------------------------------------------------------
// Changes made in Google (ADR 0138)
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

    /// The organizer changes the meeting in Google.
    fn edit_in_google(&self, g: &str, change: Value) {
        let mut s = self.standin.state();
        let e = s.events.get_mut(g).unwrap();
        for (k, v) in change.as_object().unwrap() {
            e.body[k] = v.clone();
        }
    }
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_change_made_in_google_is_taken_into_the_meeting(db: PgPool) {
    let w = world(db).await;
    let id = w.create(json!({"description": "Agenda"})).await;
    let g = gid(&id);
    w.pass().await;
    w.edit_in_google(
        &g,
        json!({
            "summary": "Review (moved)", "location": "Room 2",
            "description": "Agenda, with notes",
            "start": {"dateTime": "2027-04-07T16:00:00+02:00", "timeZone": "Europe/Brussels"},
            "end": {"dateTime": "2027-04-07T17:00:00+02:00", "timeZone": "Europe/Brussels"},
        }),
    );
    w.due().await;
    let r = w.pass().await;
    assert_eq!((r.taken, r.written, r.failed), (1, 0, 0), "{r:?}");
    let ev = w.get(&id).await;
    assert_eq!(ev["title"], "Review (moved)");
    assert_eq!(ev["description"], "Agenda, with notes");
    assert_eq!(ev["location"], "Room 2");
    assert_eq!(ev["starts_at"], "2027-04-07T14:00:00Z");
    assert_eq!(ev["ends_at"], "2027-04-07T15:00:00Z");
    // Nothing is written back; the next change here writes the meeting whole.
    w.standin.calls();
    w.due().await;
    let r = w.pass().await;
    assert_eq!((r.taken, r.written), (0, 0), "{r:?}");
    assert_eq!(w.standin.calls(), [format!("GET events/{g}")]);
    w.patch(&format!("/calendar/events/{id}"), json!({"title": "Final"}))
        .await;
    w.pass().await;
    let e = w.standin.event(&g);
    assert_eq!(e.body["summary"], "Final");
    assert_eq!(e.body["location"], "Room 2");
    assert_eq!(w.invitations().await, 0);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_meeting_deleted_in_google_is_cancelled(db: PgPool) {
    let w = world(db).await;
    let id = w.create(json!({})).await;
    let g = gid(&id);
    w.pass().await;
    // Deleted in Google, which keeps it as cancelled.
    w.standin.state().events.get_mut(&g).unwrap().status = "cancelled".into();
    w.due().await;
    let r = w.pass().await;
    assert_eq!((r.taken, r.failed), (1, 0), "{r:?}");
    assert_eq!(w.get(&id).await["status"], "cancelled");
    // Nothing more is asked of Google for it.
    w.standin.calls();
    w.due().await;
    let r = w.pass().await;
    assert_eq!((r.written, r.taken), (0, 0), "{r:?}");
    assert!(w.standin.calls().is_empty());

    // Not found (404): the calendar may not be reachable, so nothing is cancelled.
    let other = w.create(json!({})).await;
    w.pass().await;
    w.standin.state().events.remove(&gid(&other));
    w.due().await;
    assert_eq!(w.pass().await.taken, 0);
    assert_eq!(w.get(&other).await["status"], "confirmed");
    assert_eq!(w.invitations().await, 0);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn what_is_written_in_a_meeting_made_private_in_google_stays_there(db: PgPool) {
    let w = world(db).await;
    let id = w.create(json!({})).await;
    let g = gid(&id);
    w.pass().await;
    // Made private there and renamed, with a place: neither is taken into a public meeting.
    w.edit_in_google(
        &g,
        json!({"visibility": "private", "summary": "Talk about Jan's salary", "location": "Home"}),
    );
    w.due().await;
    let r = w.pass().await;
    assert_eq!((r.taken, r.failed), (0, 0), "{r:?}");
    let ev = w.get(&id).await;
    assert_eq!(ev["title"], "Review");
    assert_eq!(ev["location"], "");
    // Public again there: the change is taken.
    w.edit_in_google(&g, json!({"visibility": "default"}));
    w.due().await;
    assert_eq!(w.pass().await.taken, 1);
    assert_eq!(w.get(&id).await["title"], "Talk about Jan's salary");
}
