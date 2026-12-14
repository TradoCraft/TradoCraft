//! Setting up the portal server and calling it, shared by the test binaries.
// Each test binary uses only part of this.
#![allow(dead_code)]

use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;

use axum::body::Body;
use axum::extract::ConnectInfo;
use axum::http::{HeaderMap, Method, Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::Value;
use sqlx::PgPool;
use tower::ServiceExt;
use tradocraft_core::auth::AuthConfig;
use tradocraft_core::cors::CorsConfig;
use tradocraft_core::{AppState, DocumentConfig};
use tradocraft_portal_api::PortalConfig;

const DEV_SEED_SQL: &str = include_str!("../../../../seed/dev_seed.sql");
pub const PORTAL_ORIGIN: &str = "http://localhost:8081";

/// The portal server under test, signed in as the restricted portal role like in production.
pub async fn setup(db: PgPool, config: PortalConfig) -> axum::Router {
    sqlx::raw_sql(DEV_SEED_SQL).execute(&db).await.unwrap();
    let db = as_portal_role(&db).await;
    tradocraft_portal_api::app(
        AppState {
            db,
            auth: Arc::new(AuthConfig::Disabled),
            documents: Arc::new(DocumentConfig {
                typst_bin: PathBuf::from("typst"),
                template_dir: PathBuf::from("templates"),
            }),
            live_events: tradocraft_core::live_events::LiveEvents::new(),
            blobs: Arc::new(tradocraft_core::BlobStore::temp_for_tests()),
        },
        config,
    )
}

pub const PORTAL_ROLE: &str = tradocraft_core::portal_role::DEFAULT_ROLE;
const PORTAL_ROLE_PASSWORD: &str = "portal-role-for-tests";

/// A pool on the same database that signs in as the portal role, which gets the rights the staff
/// API grants it. The role belongs to the whole cluster, so tests running at once may race to
/// create it.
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
        .connect_with(options)
        .await
        .unwrap()
}

pub fn config() -> PortalConfig {
    PortalConfig {
        cors: CorsConfig::Origins(vec![PORTAL_ORIGIN.into()]),
        ..PortalConfig::default()
    }
}

pub struct Call<'a> {
    method: Method,
    uri: &'a str,
    /// The other end of the connection.
    peer: &'a str,
    headers: Vec<(&'a str, &'a str)>,
    body: Option<Value>,
}

impl<'a> Call<'a> {
    pub fn new(method: Method, uri: &'a str) -> Self {
        Call {
            method,
            uri,
            peer: "203.0.113.7",
            headers: Vec::new(),
            body: None,
        }
    }
    pub fn peer(mut self, peer: &'a str) -> Self {
        self.peer = peer;
        self
    }
    pub fn header(mut self, name: &'a str, value: &'a str) -> Self {
        self.headers.push((name, value));
        self
    }
    pub fn json(mut self, body: Value) -> Self {
        self.body = Some(body);
        self
    }
    pub async fn send(self, app: &axum::Router) -> (StatusCode, HeaderMap, Value) {
        let mut req = Request::builder().method(self.method).uri(self.uri);
        for (n, v) in &self.headers {
            req = req.header(*n, *v);
        }
        let body = match self.body {
            Some(b) => {
                req = req.header("content-type", "application/json");
                Body::from(b.to_string())
            }
            None => Body::empty(),
        };
        let mut req = req.body(body).unwrap();
        let peer: SocketAddr = format!("{}:40000", self.peer).parse().unwrap();
        req.extensions_mut().insert(ConnectInfo(peer));
        let res = app.clone().oneshot(req).await.unwrap();
        let status = res.status();
        let headers = res.headers().clone();
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        (
            status,
            headers,
            serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        )
    }
}
