//! Shared helpers for API integration tests.
#![allow(dead_code)]

pub mod e2e;
pub mod graph;
pub mod idp;
pub mod invoicing;

use std::path::PathBuf;
use std::sync::Arc;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use http_body_util::BodyExt;
use rust_decimal::Decimal;
use serde_json::Value;
use sqlx::PgPool;
use tower::ServiceExt;
use tradocraft_core::auth::AuthConfig;
use tradocraft_core::{AppState, DocumentConfig};

/// The staff API under test. Customer-facing routes are served by a second copy of the app that
/// signs in as the restricted portal database role, like `apps/portal-api` in production, so
/// every portal test here also proves the role's grants are enough (ADR 0050).
pub async fn setup(db: PgPool) -> axum::Router {
    let state = seeded_state(db).await;
    let portal_db = as_portal_role(&state.db).await;
    let staff = tradocraft_api::app(state.clone());
    let portal = tradocraft_api::app(AppState {
        db: portal_db,
        ..state
    });
    axum::Router::new().fallback_service(tower::service_fn(move |req: Request<Body>| {
        let path = req.uri().path();
        let app = if CUSTOMER_ROUTES.iter().any(|p| path.starts_with(p)) {
            &portal
        } else {
            &staff
        };
        app.clone().oneshot(req)
    }))
}

/// What `apps/portal-api` serves.
const CUSTOMER_ROUTES: [&str; 4] = [
    "/api/v1/portal",
    "/api/v1/public/",
    "/api/v1/csat/",
    "/api/v1/mailing-unsubscribe/",
];

const PORTAL_ROLE: &str = tradocraft_core::portal_role::DEFAULT_ROLE;
const PORTAL_ROLE_PASSWORD: &str = "portal-role-for-tests";

/// A pool on the same database that signs in as the portal role, with the rights the staff API
/// grants it. The role belongs to the whole cluster, so tests running at once may race to create
/// it. The pool connects only when a customer route is called.
pub async fn as_portal_role(db: &PgPool) -> PgPool {
    sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
        "DO $$ BEGIN
             CREATE ROLE {PORTAL_ROLE} LOGIN PASSWORD '{PORTAL_ROLE_PASSWORD}';
         EXCEPTION WHEN duplicate_object OR unique_violation THEN NULL;
         END $$"
    )))
    .execute(db)
    .await
    .unwrap();
    let outcome = tradocraft_core::portal_role::apply_if_present(db, PORTAL_ROLE)
        .await
        .unwrap();
    assert_eq!(outcome, tradocraft_core::portal_role::Outcome::Granted);
    let options = (*db.connect_options())
        .clone()
        .username(PORTAL_ROLE)
        .password(PORTAL_ROLE_PASSWORD);
    sqlx::postgres::PgPoolOptions::new()
        .max_connections(5)
        .connect_lazy_with(options)
}

pub async fn setup_test_environment(db: PgPool) -> axum::Router {
    use tradocraft_core::environment::{EnvKind, EnvironmentConfig};

    let state = seeded_state(db).await;
    tradocraft_api::app_with_environment(
        state,
        EnvironmentConfig {
            name: None,
            kind: EnvKind::Test,
        },
    )
}

pub async fn setup_with_blobs(db: PgPool) -> (axum::Router, tradocraft_core::BlobStore) {
    let state = seeded_state(db).await;
    let blobs = (*state.blobs).clone();
    (tradocraft_api::app(state), blobs)
}

/// Like [`setup`], with the VIES lookup (ADR 0058) pointed at `vies`, e.g. a local stand-in.
pub async fn setup_with_vies(db: PgPool, vies: tradocraft_core::vies::ViesConfig) -> axum::Router {
    let state = seeded_state(db).await;
    tradocraft_api::app_with_vies(
        state,
        Default::default(),
        Default::default(),
        &tradocraft_core::cors::CorsConfig::Any,
        Default::default(),
        vies,
    )
}

pub async fn seeded_state(db: PgPool) -> AppState {
    let _ = tracing_subscriber::fmt()
        .with_test_writer()
        .with_env_filter("error")
        .try_init();
    sqlx::raw_sql(tradocraft_api::DEV_SEED_SQL)
        .execute(&db)
        .await
        .unwrap();
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    AppState {
        db,
        auth: Arc::new(AuthConfig::Dev {
            default_email: None,
        }),
        documents: Arc::new(DocumentConfig {
            typst_bin: std::env::var("TYPST_BIN")
                .unwrap_or_else(|_| "typst".into())
                .into(),
            template_dir: root.join("templates"),
        }),
        live_events: tradocraft_core::live_events::LiveEvents::new(),
        blobs: Arc::new(tradocraft_core::BlobStore::temp_for_tests()),
    }
}

pub async fn call(
    app: &axum::Router,
    user: &str,
    method: Method,
    uri: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let mut req = Request::builder()
        .method(method)
        .uri(uri)
        .header("x-dev-user", user);
    let body = match body {
        Some(b) => {
            req = req.header("content-type", "application/json");
            Body::from(b.to_string())
        }
        None => Body::empty(),
    };
    let res = app.clone().oneshot(req.body(body).unwrap()).await.unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

/// Waits until `waiting` backends of this test's database are blocked on a lock (row, unique
/// key or advisory), so a test knows its request has reached the lock it holds before it lets
/// go. A fixed sleep proves nothing: a request that starts late never waits.
pub async fn wait_for_blocked(db: &PgPool, waiting: i64) {
    for _ in 0..1000 {
        let n: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM pg_stat_activity
             WHERE datname = current_database() AND wait_event_type = 'Lock'",
        )
        .fetch_one(db)
        .await
        .unwrap();
        if n >= waiting {
            return;
        }
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    }
    panic!("{waiting} request(s) never blocked on the lock");
}

/// Whether `typst` can run. A runner without it skips the PDF checks locally; in CI (`CI` set)
/// a missing renderer is a failure, so those tests cannot pass without rendering.
pub fn typst_available() -> bool {
    let found =
        std::process::Command::new(std::env::var("TYPST_BIN").unwrap_or_else(|_| "typst".into()))
            .arg("--version")
            .output()
            .is_ok_and(|o| o.status.success());
    assert!(
        found || std::env::var_os("CI").is_none(),
        "typst is not installed: set TYPST_BIN"
    );
    found
}

pub fn dec(v: &Value) -> Decimal {
    v.as_str().expect("decimal as string").parse().unwrap()
}

/// Sends a raw (non-JSON) body, e.g. an e-mail to the import endpoint.
pub async fn call_raw(
    app: &axum::Router,
    user: &str,
    uri: &str,
    content_type: &str,
    body: Vec<u8>,
) -> (StatusCode, Value) {
    let req = Request::builder()
        .method(Method::POST)
        .uri(uri)
        .header("x-dev-user", user)
        .header("content-type", content_type)
        .body(Body::from(body))
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

/// A request without the staff header, optionally with a bearer token (the customer portal).
pub async fn call_portal(
    app: &axum::Router,
    token: Option<&str>,
    method: Method,
    uri: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let mut req = Request::builder().method(method).uri(uri);
    if let Some(t) = token {
        req = req.header("authorization", format!("Bearer {t}"));
    }
    let body = match body {
        Some(b) => {
            req = req.header("content-type", "application/json");
            Body::from(b.to_string())
        }
        None => Body::empty(),
    };
    let res = app.clone().oneshot(req.body(body).unwrap()).await.unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

/// Who makes a request: a staff user (dev header) or a portal session (bearer token).
pub enum Who<'a> {
    Staff(&'a str),
    Portal(&'a str),
}

/// A request with a raw body (e.g. a photo) that returns the raw response too.
pub async fn raw(
    app: &axum::Router,
    who: Who<'_>,
    method: Method,
    uri: &str,
    body: Option<(&str, Vec<u8>)>,
) -> (StatusCode, axum::http::HeaderMap, Vec<u8>) {
    let mut req = Request::builder().method(method).uri(uri);
    req = match who {
        Who::Staff(u) => req.header("x-dev-user", u),
        Who::Portal(t) => req.header("authorization", format!("Bearer {t}")),
    };
    let body = match body {
        Some((ct, b)) => {
            req = req.header("content-type", ct);
            Body::from(b)
        }
        None => Body::empty(),
    };
    let res = app.clone().oneshot(req.body(body).unwrap()).await.unwrap();
    let status = res.status();
    let headers = res.headers().clone();
    let bytes = res.into_body().collect().await.unwrap().to_bytes().to_vec();
    (status, headers, bytes)
}

/// A tiny but valid-looking JPEG (the API checks the signature, not the picture).
pub fn jpeg(tag: u8) -> Vec<u8> {
    let mut v = vec![
        0xFF, 0xD8, 0xFF, 0xE0, 0x00, 0x10, b'J', b'F', b'I', b'F', 0x00, tag,
    ];
    v.extend((0..64).map(|i| i as u8));
    v.extend([0xFF, 0xD9]);
    v
}

/// Signs a portal user in through the real login-link flow; returns the session token.
pub async fn portal_login(app: &axum::Router, db: &PgPool, email: &str) -> String {
    let company = "00000000-0000-7000-8000-000000000001";
    let (status, _) = call_portal(
        app,
        None,
        Method::POST,
        "/api/v1/portal/login-links",
        Some(serde_json::json!({ "company_id": company, "email": email })),
    )
    .await;
    assert_eq!(status, StatusCode::ACCEPTED);
    let body: String = sqlx::query_scalar(
        "SELECT body FROM core.mail_outbox WHERE to_address = $1 ORDER BY created_at DESC LIMIT 1",
    )
    .bind(email)
    .fetch_one(db)
    .await
    .unwrap();
    let start = body.find("#token=").unwrap() + "#token=".len();
    let link: String = body[start..]
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
        .collect();
    let (status, s) = call_portal(
        app,
        None,
        Method::POST,
        "/api/v1/portal/sessions",
        Some(serde_json::json!({ "token": link })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{s}");
    s["token"].as_str().unwrap().to_string()
}
