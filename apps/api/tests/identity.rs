//! Configurable identity providers (ADR 0055): the registry and hardened verifier against a mock
//! identity provider, the e-mail policies, and the admin API.

mod common;

use std::sync::Arc;
use std::time::Duration;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use base64::Engine;
use common::call;
use common::idp::{self, MockIdp};
use http_body_util::BodyExt;
use jsonwebtoken::{Algorithm, EncodingKey};
use serde_json::{json, Map, Value};
use sqlx::PgPool;
use tower::ServiceExt;
use tradocraft_core::auth::{bind_oidc_user, AuthConfig, MfaPolicy};
use tradocraft_core::companies::BootstrapConfig;
use tradocraft_core::environment::EnvironmentConfig;
use tradocraft_core::identity::{
    Claims, EmailPolicy, IdentityProviders, IdpSettings, ProviderConfig, ProviderSource,
};
use tradocraft_core::{AppState, DocumentConfig};

const BASE: &str = "/api/v1/admin/identity-providers";

fn settings() -> IdpSettings {
    IdpSettings {
        allow_insecure_urls: true,
        jwks_ttl: Duration::from_secs(3600),
        refresh_throttle: Duration::from_secs(3),
        ..IdpSettings::default()
    }
}

fn state_with(db: PgPool, auth: AuthConfig) -> AppState {
    AppState {
        db,
        auth: Arc::new(auth),
        documents: Arc::new(DocumentConfig {
            typst_bin: "typst".into(),
            template_dir: "templates".into(),
        }),
        live_events: tradocraft_core::live_events::LiveEvents::new(),
        blobs: Arc::new(tradocraft_core::BlobStore::temp_for_tests()),
    }
}

/// An OIDC-mode app on the dev seed with the given registry settings and environment provider.
async fn oidc_app(
    db: PgPool,
    settings: IdpSettings,
    env: Option<ProviderConfig>,
) -> (axum::Router, AppState) {
    sqlx::raw_sql(tradocraft_api::DEV_SEED_SQL)
        .execute(&db)
        .await
        .unwrap();
    let providers = IdentityProviders::new(settings.clone(), env);
    providers.reload(&db).await.unwrap();
    let state = state_with(db, AuthConfig::Oidc(providers));
    let app = tradocraft_api::app_with_identity(
        state.clone(),
        EnvironmentConfig::default(),
        BootstrapConfig::default(),
        &tradocraft_core::cors::CorsConfig::Any,
        settings,
    );
    (app, state)
}

async fn reload(state: &AppState) {
    if let AuthConfig::Oidc(p) = state.auth.as_ref() {
        p.reload(&state.db).await.unwrap();
    }
}

async fn bcall(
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

async fn me(app: &axum::Router, token: &str) -> (StatusCode, Value) {
    bcall(app, Some(token), Method::GET, "/api/v1/me", None).await
}

async fn insert_provider(db: &PgPool, idp: &MockIdp, name: &str, aud: &str) -> uuid::Uuid {
    let id = uuid::Uuid::now_v7();
    sqlx::query(
        "INSERT INTO core.identity_providers (id, name, issuer, audience) VALUES ($1,$2,$3,$4)",
    )
    .bind(id)
    .bind(name)
    .bind(&idp.issuer)
    .bind(aud)
    .execute(db)
    .await
    .unwrap();
    id
}

/// Valid claims of `idp` for a user with a verified e-mail address.
fn user_claims(idp: &MockIdp, aud: &str, sub: &str, email: &str) -> Value {
    let mut c = idp.claims(aud, sub);
    c["email"] = json!(email);
    c["email_verified"] = json!(true);
    c
}

fn b64(v: &Value) -> String {
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(v.to_string())
}

async fn subject_of(db: &PgPool, email: &str) -> Option<String> {
    sqlx::query_scalar("SELECT oidc_subject FROM core.users WHERE email = $1")
        .bind(email)
        .fetch_one(db)
        .await
        .unwrap()
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn mfa_is_required_for_configured_roles_in_the_requested_company(db: PgPool) {
    let provider = MockIdp::start("mfa", "key", 0).await;
    let (app, _) = oidc_app(
        db.clone(),
        IdpSettings {
            mfa: MfaPolicy::from_config(Some("admin"), None).unwrap(),
            ..settings()
        },
        Some(ProviderConfig::from_env(&provider.issuer, "staff")),
    )
    .await;
    let mut admin = user_claims(&provider, "staff", "admin-sub", "admin@example.com");
    admin["amr"] = json!(["pwd"]);
    let weak_admin = provider.token("key", 0, &admin);
    let (status, error) = me(&app, &weak_admin).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{error}");
    assert!(error["message"].as_str().unwrap().contains("Multi-factor"));
    assert_eq!(subject_of(&db, "admin@example.com").await, None);

    let mut strong_admin = admin.clone();
    strong_admin["amr"] = json!(["pwd", "mfa"]);
    let token = provider.token("key", 0, &strong_admin);
    assert_eq!(me(&app, &token).await.0, StatusCode::OK);
    assert_eq!(me(&app, &weak_admin).await.0, StatusCode::FORBIDDEN);

    let viewer = user_claims(&provider, "staff", "viewer-sub", "viewer@example.com");
    let viewer_token = provider.token("key", 0, &viewer);
    assert_eq!(me(&app, &viewer_token).await.0, StatusCode::OK);
    let company = uuid::Uuid::now_v7();
    sqlx::query("INSERT INTO core.companies (id, name) VALUES ($1, 'Second company')")
        .bind(company)
        .execute(&db)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO core.user_companies (user_id, company_id, roles)
         SELECT id, $1, '{admin}' FROM core.users WHERE email = 'viewer@example.com'",
    )
    .bind(company)
    .execute(&db)
    .await
    .unwrap();
    let request = Request::builder()
        .uri("/api/v1/me")
        .header("authorization", format!("Bearer {viewer_token}"))
        .header("x-company-id", company.to_string())
        .body(Body::empty())
        .unwrap();
    assert_eq!(
        app.oneshot(request).await.unwrap().status(),
        StatusCode::FORBIDDEN
    );
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn picks_the_provider_by_issuer_and_rejects_bad_tokens(db: PgPool) {
    let a = MockIdp::start("a", "ka", 0).await;
    let b = MockIdp::start("b", "kb", 1).await;
    let (app, state) = oidc_app(db.clone(), settings(), None).await;
    insert_provider(&db, &a, "A", "aud-a").await;
    insert_provider(&db, &b, "B", "aud-b").await;
    reload(&state).await;

    // Two providers at once; the same `sub` at two issuers is two identities.
    let ta = a.token(
        "ka",
        0,
        &user_claims(&a, "aud-a", "same", "admin@example.com"),
    );
    let tb = b.token(
        "kb",
        1,
        &user_claims(&b, "aud-b", "same", "sales@example.com"),
    );
    assert_eq!(me(&app, &ta).await.0, StatusCode::OK);
    let (st, who) = me(&app, &tb).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(who["email"], "sales@example.com");
    assert_eq!(
        subject_of(&db, "admin@example.com").await,
        Some(format!("{}|same", a.issuer))
    );
    assert_eq!(
        subject_of(&db, "sales@example.com").await,
        Some(format!("{}|same", b.issuer))
    );
    // B's "same" is not A's "same": it never resolves to the admin, whatever e-mail it claims.
    let tb2 = b.token(
        "kb",
        1,
        &user_claims(&b, "aud-b", "same", "admin@example.com"),
    );
    assert_eq!(me(&app, &tb2).await.1["email"], "sales@example.com");

    // Rejections.
    let good = user_claims(&a, "aud-a", "same", "admin@example.com");
    let with = |k: &str, v: Value| {
        let mut c = good.clone();
        c[k] = v;
        c
    };
    let key0 = EncodingKey::from_rsa_pem(include_bytes!("common/keys/test_rsa_1.pem")).unwrap();
    let mut bad: Vec<(&str, String)> = vec![
        (
            "wrong audience",
            a.token("ka", 0, &with("aud", json!("aud-b"))),
        ),
        (
            "expired",
            a.token("ka", 0, &with("exp", json!(idp::now() - 3600))),
        ),
        (
            "not yet valid",
            a.token("ka", 0, &with("nbf", json!(idp::now() + 3600))),
        ),
        (
            "no exp",
            a.token("ka", 0, &{
                let mut c = good.clone();
                c.as_object_mut().unwrap().remove("exp");
                c
            }),
        ),
        (
            "unknown issuer",
            a.token("ka", 0, &with("iss", json!("http://127.0.0.1:1/x"))),
        ),
        ("wrong key", a.token("ka", 1, &good)),
        (
            "hs256",
            idp::sign(
                Algorithm::HS256,
                Some("ka"),
                &EncodingKey::from_secret(b"secret").unwrap(),
                &good,
            ),
        ),
        (
            "alg none",
            format!(
                "{}.{}.",
                b64(&json!({"alg": "none", "typ": "JWT", "kid": "ka"})),
                b64(&good)
            ),
        ),
        ("no kid", idp::sign(Algorithm::RS256, None, &key0, &good)),
        ("garbage", "not.a.token".to_string()),
    ];
    // An algorithm the provider does not list is refused even with a valid signature.
    sqlx::query("UPDATE core.identity_providers SET algorithms = ARRAY['ES256'] WHERE issuer = $1")
        .bind(&a.issuer)
        .execute(&db)
        .await
        .unwrap();
    reload(&state).await;
    bad.push(("algorithm not listed", ta.clone()));
    for (what, t) in &bad {
        assert_eq!(me(&app, t).await.0, StatusCode::UNAUTHORIZED, "{what}");
    }
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn unknown_kid_refreshes_once_and_throttled_and_keys_expire(db: PgPool) {
    let a = MockIdp::start("a", "k1", 0).await;
    let (app, state) = oidc_app(db.clone(), settings(), None).await;
    insert_provider(&db, &a, "A", "aud-a").await;
    reload(&state).await;
    let claims = user_claims(&a, "aud-a", "s", "admin@example.com");

    assert_eq!(me(&app, &a.token("k1", 0, &claims)).await.0, StatusCode::OK);
    assert_eq!(a.jwks_hits(), 1);
    assert_eq!(me(&app, &a.token("k1", 0, &claims)).await.0, StatusCode::OK);
    assert_eq!(a.jwks_hits(), 1, "known keys are cached");

    // The provider rotates; an unknown kid inside the throttle window does not fetch.
    a.set_keys(vec![("k1", 0), ("k2", 1)]);
    let t2 = a.token("k2", 1, &claims);
    for _ in 0..3 {
        assert_eq!(me(&app, &t2).await.0, StatusCode::UNAUTHORIZED);
    }
    assert_eq!(a.jwks_hits(), 1);
    // After the window exactly one refresh happens, however many bad kids arrive.
    tokio::time::sleep(Duration::from_millis(3300)).await;
    assert_eq!(me(&app, &t2).await.0, StatusCode::OK);
    assert_eq!(a.jwks_hits(), 2);
    for _ in 0..3 {
        assert_eq!(
            me(&app, &a.token("zz", 0, &claims)).await.0,
            StatusCode::UNAUTHORIZED
        );
    }
    assert_eq!(a.jwks_hits(), 2);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn cached_keys_expire_after_the_ttl(db: PgPool) {
    let a = MockIdp::start("a", "k1", 0).await;
    let s = IdpSettings {
        jwks_ttl: Duration::from_secs(3),
        refresh_throttle: Duration::from_millis(10),
        ..settings()
    };
    let (app, state) = oidc_app(db.clone(), s, None).await;
    insert_provider(&db, &a, "A", "aud-a").await;
    reload(&state).await;
    let t = a.token("k1", 0, &user_claims(&a, "aud-a", "s", "admin@example.com"));
    assert_eq!(me(&app, &t).await.0, StatusCode::OK);
    assert_eq!(me(&app, &t).await.0, StatusCode::OK);
    assert_eq!(a.jwks_hits(), 1);
    tokio::time::sleep(Duration::from_millis(3300)).await;
    assert_eq!(me(&app, &t).await.0, StatusCode::OK);
    assert_eq!(a.jwks_hits(), 2);
    // A key the provider withdrew stops working once the cache expired.
    a.set_keys(vec![("other", 1)]);
    tokio::time::sleep(Duration::from_millis(3300)).await;
    assert_eq!(me(&app, &t).await.0, StatusCode::UNAUTHORIZED);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn token_use_default_validation_persistence_and_public_list(db: PgPool) {
    let a = MockIdp::start("a", "ka", 0).await;
    let b = MockIdp::start("b", "kb", 1).await;
    let (app, state) = oidc_app(db.clone(), settings(), None).await;
    insert_provider(&db, &a, "A", "aud-a").await;
    reload(&state).await;
    let admin = a.token(
        "ka",
        0,
        &user_claims(&a, "aud-a", "root", "admin@example.com"),
    );
    // Existing rows (and the model's default) are id_token.
    let stored: String = sqlx::query_scalar("SELECT token_use FROM core.identity_providers")
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(stored, "id_token");
    // The database refuses other values.
    assert!(
        sqlx::query("UPDATE core.identity_providers SET token_use = 'refresh_token'")
            .execute(&db)
            .await
            .is_err()
    );

    // Create: default, then invalid, then explicit access_token.
    let mut draft = json!({"name": "B", "issuer": b.issuer, "audience": "aud-b"});
    let (st, created) = bcall(&app, Some(&admin), Method::POST, BASE, Some(draft.clone())).await;
    assert_eq!(st, StatusCode::CREATED, "{created}");
    assert_eq!(created["token_use"], "id_token");
    let b_id = created["id"].as_str().unwrap().to_string();
    let put = format!("{BASE}/{b_id}");

    draft["token_use"] = json!("bearer");
    let (st, r) = bcall(&app, Some(&admin), Method::PUT, &put, Some(draft.clone())).await;
    assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY, "{r}");
    assert!(r.to_string().contains("token_use"), "{r}");
    let (st, _) = bcall(&app, Some(&admin), Method::POST, BASE, Some(draft.clone())).await;
    assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY);
    let still: String =
        sqlx::query_scalar("SELECT token_use FROM core.identity_providers WHERE id = $1")
            .bind(uuid::Uuid::parse_str(&b_id).unwrap())
            .fetch_one(&db)
            .await
            .unwrap();
    assert_eq!(still, "id_token", "a rejected update changes nothing");

    // Update persists, shows in the admin read model and in the public list.
    draft["token_use"] = json!("access_token");
    let (st, r) = bcall(&app, Some(&admin), Method::PUT, &put, Some(draft.clone())).await;
    assert_eq!(st, StatusCode::OK, "{r}");
    assert_eq!(r["token_use"], "access_token");
    let (_, got) = bcall(&app, Some(&admin), Method::GET, BASE, None).await;
    let b_row = got
        .as_array()
        .unwrap()
        .iter()
        .find(|x| x["id"] == b_id.as_str())
        .unwrap();
    assert_eq!(b_row["token_use"], "access_token");
    let (st, p) = bcall(&app, None, Method::GET, "/api/v1/auth/providers", None).await;
    assert_eq!(st, StatusCode::OK);
    let uses: Vec<(String, String)> = p
        .as_array()
        .unwrap()
        .iter()
        .map(|x| {
            (
                x["name"].as_str().unwrap().to_string(),
                x["token_use"].as_str().unwrap().to_string(),
            )
        })
        .collect();
    assert!(uses.contains(&("A".into(), "id_token".into())), "{uses:?}");
    assert!(
        uses.contains(&("B".into(), "access_token".into())),
        "{uses:?}"
    );

    // Omitting the field on update resets it to the default (like the other optional fields).
    draft.as_object_mut().unwrap().remove("token_use");
    let (st, r) = bcall(&app, Some(&admin), Method::PUT, &put, Some(draft)).await;
    assert_eq!(st, StatusCode::OK, "{r}");
    assert_eq!(r["token_use"], "id_token");
}

fn provider(policy: EmailPolicy) -> ProviderConfig {
    let mut p = ProviderConfig::from_env("https://idp.example", "aud");
    p.source = ProviderSource::Database;
    p.email_policy = policy;
    p
}

fn claims(sub: &str, email_claim: &str, email: &str, extra: Option<(&str, Value)>) -> Claims {
    let mut raw = Map::new();
    raw.insert("sub".into(), json!(sub));
    raw.insert(email_claim.into(), json!(email));
    if let Some((k, v)) = extra {
        raw.insert(k.into(), v);
    }
    Claims::from_map(raw).unwrap()
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn email_policies(db: PgPool) {
    sqlx::raw_sql(tradocraft_api::DEV_SEED_SQL)
        .execute(&db)
        .await
        .unwrap();
    for e in [
        "a@corp.example",
        "b@corp.example",
        "c@elsewhere.example",
        "d@corp.example",
    ] {
        sqlx::query("INSERT INTO core.users (id, email, display_name) VALUES ($1, $2, $2)")
            .bind(uuid::Uuid::now_v7())
            .bind(e)
            .execute(&db)
            .await
            .unwrap();
    }
    let state = state_with(
        db.clone(),
        AuthConfig::Dev {
            default_email: None,
        },
    );
    let try_bind = |p: &ProviderConfig, c: Claims| {
        let state = state.clone();
        let p = p.clone();
        async move { bind_oidc_user(&state, &p, &c).await.is_ok() }
    };

    // require_verified_claim with a custom claim name (Entra: xms_edov), in every accepted form.
    let mut v = provider(EmailPolicy::RequireVerifiedClaim);
    v.verified_claim = "xms_edov".into();
    let em = "sales@example.com";
    assert!(
        !try_bind(
            &v,
            claims("s1", "email", em, Some(("xms_edov", json!(false))))
        )
        .await
    );
    assert!(!try_bind(&v, claims("s1", "email", em, None)).await);
    assert!(
        !try_bind(
            &v,
            claims("s1", "email", em, Some(("email_verified", json!(true))))
        )
        .await
    );
    assert!(
        !try_bind(
            &v,
            claims("s1", "email", em, Some(("xms_edov", json!("no"))))
        )
        .await
    );
    assert_eq!(subject_of(&db, em).await, None);
    assert!(
        try_bind(
            &v,
            claims(
                "s-bool",
                "email",
                "admin@example.com",
                Some(("xms_edov", json!(true)))
            )
        )
        .await
    );
    assert!(
        try_bind(
            &v,
            claims("s-str", "email", em, Some(("xms_edov", json!("1"))))
        )
        .await
    );
    assert!(
        try_bind(
            &v,
            claims(
                "s-num",
                "email",
                "viewer@example.com",
                Some(("xms_edov", json!(1)))
            )
        )
        .await
    );
    assert_eq!(
        subject_of(&db, em).await.as_deref(),
        Some("https://idp.example|s-str")
    );
    // Bound to another identity: refused.
    assert!(
        !try_bind(
            &v,
            claims("other", "email", em, Some(("xms_edov", json!(true))))
        )
        .await
    );

    // trust_provider_email: no verification claim; a custom e-mail claim; the domain list.
    let mut t = provider(EmailPolicy::TrustProviderEmail);
    t.email_claim = "preferred_username".into();
    assert!(
        try_bind(
            &t,
            claims("t1", "preferred_username", "A@Corp.example", None)
        )
        .await
    );
    t.allowed_email_domains = vec!["corp.example".into()];
    assert!(
        !try_bind(
            &t,
            claims("t2", "preferred_username", "c@elsewhere.example", None)
        )
        .await
    );
    assert!(!try_bind(&t, claims("t2", "email", "b@corp.example", None)).await);
    assert!(
        try_bind(
            &t,
            claims("t2", "preferred_username", "b@corp.example", None)
        )
        .await
    );

    // subject_only never binds by e-mail; a pre-set subject signs in.
    let so = provider(EmailPolicy::SubjectOnly);
    let mut c = claims(
        "so1",
        "email",
        "d@corp.example",
        Some(("email_verified", json!(true))),
    );
    assert!(!try_bind(&so, c.clone()).await);
    assert_eq!(subject_of(&db, "d@corp.example").await, None);
    sqlx::query("UPDATE core.users SET oidc_subject = 'https://idp.example|so1' WHERE email = 'd@corp.example'")
        .execute(&db)
        .await
        .unwrap();
    c.raw.remove("email");
    assert!(try_bind(&so, c).await);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn legacy_env_provider_keeps_unqualified_subjects_and_is_read_only(db: PgPool) {
    let env_idp = MockIdp::start("env", "ke", 2).await;
    let env = ProviderConfig::from_env(&format!("{}/", env_idp.issuer), "aud-env");
    let (app, _state) = oidc_app(db.clone(), settings(), Some(env)).await;
    let t = env_idp.token(
        "ke",
        2,
        &user_claims(&env_idp, "aud-env", "legacy-sub", "admin@example.com"),
    );
    assert_eq!(me(&app, &t).await.0, StatusCode::OK);
    assert_eq!(
        subject_of(&db, "admin@example.com").await.as_deref(),
        Some("legacy-sub")
    );

    // Listed read-only; it has no id, so it cannot be deleted.
    let (st, list) = bcall(&app, Some(&t), Method::GET, BASE, None).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(list.as_array().unwrap().len(), 1);
    assert_eq!(list[0]["source"], "env");
    assert_eq!(list[0]["read_only"], true);
    assert!(list[0]["id"].is_null());
    let uri = format!("{BASE}/{}", uuid::Uuid::now_v7());
    assert_eq!(
        bcall(&app, Some(&t), Method::DELETE, &uri, None).await.0,
        StatusCode::NOT_FOUND
    );
    // The environment's issuer cannot be added as a second provider.
    let (st, _) = bcall(
        &app,
        Some(&t),
        Method::POST,
        BASE,
        Some(json!({"name": "dup", "issuer": env_idp.issuer, "audience": "x"})),
    )
    .await;
    assert_eq!(st, StatusCode::CONFLICT);

    // With the fallback present the last database provider can be disabled without confirmation;
    // a subject_only provider signs in people whose subject the administrator set.
    let b = MockIdp::start("b", "kb", 1).await;
    let (st, created) = bcall(
        &app,
        Some(&t),
        Method::POST,
        BASE,
        Some(json!({
            "name": "B", "issuer": b.issuer, "audience": "aud-b", "email_policy": "subject_only"
        })),
    )
    .await;
    assert_eq!(st, StatusCode::CREATED, "{created}");
    let sales: uuid::Uuid =
        sqlx::query_scalar("SELECT id FROM core.users WHERE email = 'sales@example.com'")
            .fetch_one(&db)
            .await
            .unwrap();
    let tb = b.token(
        "kb",
        1,
        &user_claims(&b, "aud-b", "s1", "sales@example.com"),
    );
    assert_eq!(
        me(&app, &tb).await.0,
        StatusCode::UNAUTHORIZED,
        "nothing bound by e-mail"
    );
    let uri = format!("/api/v1/admin/users/{sales}/oidc-subject");
    let (st, _) = bcall(
        &app,
        Some(&t),
        Method::PUT,
        &uri,
        Some(json!({"issuer": b.issuer, "subject": "s1"})),
    )
    .await;
    assert_eq!(st, StatusCode::NO_CONTENT);
    assert_eq!(me(&app, &tb).await.1["email"], "sales@example.com");
    let (st, _) = bcall(
        &app,
        Some(&t),
        Method::PUT,
        &uri,
        Some(json!({"issuer": "https://nope.example", "subject": "s1"})),
    )
    .await;
    assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY);
    let (st, _) = bcall(&app, Some(&t), Method::PUT, &uri, Some(json!({}))).await;
    assert_eq!(st, StatusCode::NO_CONTENT);
    assert_eq!(subject_of(&db, "sales@example.com").await, None);
    let n: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM audit.events WHERE entity = 'user' AND action LIKE 'oidc_subject_%'",
    )
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(n, 2);

    let id = created["id"].as_str().unwrap();
    let mut body = json!({"name": "B", "issuer": b.issuer, "audience": "aud-b", "enabled": false});
    let (st, _) = bcall(
        &app,
        Some(&t),
        Method::PUT,
        &format!("{BASE}/{id}"),
        Some(body.clone()),
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    body["enabled"] = json!(true);
    let (st, _) = bcall(
        &app,
        Some(&t),
        Method::PUT,
        &format!("{BASE}/{id}"),
        Some(body),
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    let (st, _) = bcall(
        &app,
        Some(&t),
        Method::DELETE,
        &format!("{BASE}/{id}"),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::NO_CONTENT);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn only_the_first_companys_admin_manages_providers_and_input_is_validated(db: PgPool) {
    let app = common::setup(db.clone()).await;
    // A later company with its own administrator.
    let (co, boss) = (uuid::Uuid::now_v7(), uuid::Uuid::now_v7());
    sqlx::query("INSERT INTO core.companies (id, name) VALUES ($1, 'Second BV')")
        .bind(co)
        .execute(&db)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO core.users (id, email, display_name) VALUES ($1, 'boss2@example.com', 'Boss')",
    )
    .bind(boss)
    .execute(&db)
    .await
    .unwrap();
    sqlx::query("INSERT INTO core.user_companies (user_id, company_id, roles, is_default) VALUES ($1, $2, '{admin}', true)")
        .bind(boss).bind(co).execute(&db).await.unwrap();

    for u in [
        "sales@example.com",
        "viewer@example.com",
        "boss2@example.com",
    ] {
        let (st, _) = call(&app, u, Method::GET, BASE, None).await;
        assert_eq!(st, StatusCode::FORBIDDEN, "{u}");
        let (st, _) = call(
            &app,
            u,
            Method::POST,
            BASE,
            Some(json!({"name": "x", "issuer": "https://x.example", "audience": "a"})),
        )
        .await;
        assert_eq!(st, StatusCode::FORBIDDEN, "{u}");
    }
    let (st, list) = call(&app, "admin@example.com", Method::GET, BASE, None).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(list, json!([]));
    // Public list: empty in dev mode, no sign-in needed.
    let (st, p) =
        common::call_portal(&app, None, Method::GET, "/api/v1/auth/providers", None).await;
    assert_eq!((st, p), (StatusCode::OK, json!([])));

    let base = json!({"name": "X", "issuer": "https://login.example.com", "audience": "a"});
    let with = |k: &str, v: Value| {
        let mut b = base.clone();
        b[k] = v;
        b
    };
    for (what, body) in [
        (
            "http issuer",
            with("issuer", json!("http://login.example.com")),
        ),
        ("loopback", with("issuer", json!("https://127.0.0.1/realm"))),
        (
            "metadata address",
            with("issuer", json!("https://169.254.169.254")),
        ),
        ("private", with("issuer", json!("https://10.0.0.5"))),
        (
            "credentials",
            with("issuer", json!("https://u:p@login.example.com")),
        ),
        ("empty audience", with("audience", json!("  "))),
        ("empty name", with("name", json!(""))),
        ("HS256", with("algorithms", json!(["HS256"]))),
        ("none", with("algorithms", json!(["none"]))),
        ("policy", with("email_policy", json!("always"))),
        ("domain", with("allowed_email_domains", json!(["a b"]))),
    ] {
        let (st, res) = call(&app, "admin@example.com", Method::POST, BASE, Some(body)).await;
        assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY, "{what}: {res}");
    }
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM core.identity_providers")
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(n, 0);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn admin_api_hot_reload_test_endpoint_and_lockout_guards(db: PgPool) {
    let a = MockIdp::start("a", "ka", 0).await;
    let b = MockIdp::start("b", "kb", 1).await;
    let (app, state) = oidc_app(db.clone(), settings(), None).await;
    let a_id = insert_provider(&db, &a, "A", "aud-a").await;
    reload(&state).await;
    let admin = a.token(
        "ka",
        0,
        &user_claims(&a, "aud-a", "root", "admin@example.com"),
    );

    // Public list: only the four fields, no sign-in.
    sqlx::query("UPDATE core.identity_providers SET client_id = 'cid-a'")
        .execute(&db)
        .await
        .unwrap();
    reload(&state).await;
    let (st, p) = bcall(&app, None, Method::GET, "/api/v1/auth/providers", None).await;
    assert_eq!(st, StatusCode::OK);
    let mut keys: Vec<&String> = p[0].as_object().unwrap().keys().collect();
    keys.sort();
    assert_eq!(
        keys,
        [
            "client_id",
            "issuer",
            "name",
            "scopes",
            "source",
            "token_use"
        ]
    );
    assert_eq!(p[0]["token_use"], "id_token", "default");
    assert_eq!(p[0]["source"], "database");
    assert_eq!(p[0]["client_id"], "cid-a");

    // A token for a provider that does not exist yet is refused; create it through the API.
    let tb = b.token(
        "kb",
        1,
        &user_claims(&b, "aud-b", "bee", "sales@example.com"),
    );
    assert_eq!(me(&app, &tb).await.0, StatusCode::UNAUTHORIZED);
    let draft = json!({"name": "B", "issuer": format!("{}/", b.issuer), "audience": "aud-b",
                       "client_id": "cid-b", "email_policy": "trust_provider_email"});
    b.set_discovery_issuer("https://somewhere.else");
    let (st, res) = bcall(&app, Some(&admin), Method::POST, BASE, Some(draft.clone())).await;
    assert_eq!(
        st,
        StatusCode::UNPROCESSABLE_ENTITY,
        "mismatching discovery issuer: {res}"
    );
    b.set_discovery_issuer(&b.issuer);
    let (st, created) = bcall(&app, Some(&admin), Method::POST, BASE, Some(draft.clone())).await;
    assert_eq!(st, StatusCode::CREATED, "{created}");
    assert_eq!(created["issuer"], b.issuer, "stored normalised");
    let b_id = created["id"].as_str().unwrap().to_string();
    // Hot reload: no restart needed.
    assert_eq!(me(&app, &tb).await.0, StatusCode::OK);

    // The test endpoint binds and stores nothing.
    let tv = b.token(
        "kb",
        1,
        &user_claims(&b, "aud-b", "vee", "viewer@example.com"),
    );
    let (st, r) = bcall(
        &app,
        Some(&admin),
        Method::POST,
        &format!("{BASE}/test"),
        Some(json!({
        "config": draft, "sample_token": tv })),
    )
    .await;
    assert_eq!(st, StatusCode::OK, "{r}");
    assert_eq!(r["discovery_reachable"], true);
    assert_eq!(r["issuer_match"], true);
    assert_eq!(r["key_count"], 1);
    assert_eq!(r["key_algorithms"], json!(["RS256"]));
    assert!(r["claims_supported"]
        .as_array()
        .unwrap()
        .contains(&json!("email")));
    assert_eq!(r["token"]["valid"], true);
    assert_eq!(r["token"]["binding"]["outcome"], "would_bind");
    assert_eq!(r["token"]["binding"]["user_email"], "viewer@example.com");
    assert_eq!(r["token"]["email"], "viewer@example.com");
    assert_eq!(subject_of(&db, "viewer@example.com").await, None);
    // Test an existing provider by id with a wrong-audience token.
    let tw = b.token(
        "kb",
        1,
        &user_claims(&b, "wrong", "vee", "viewer@example.com"),
    );
    let (_, r) = bcall(
        &app,
        Some(&admin),
        Method::POST,
        &format!("{BASE}/test"),
        Some(json!({
        "id": b_id, "sample_token": tw })),
    )
    .await;
    assert_eq!(r["token"]["valid"], false);
    assert_eq!(r["token"]["signature_ok"], true);
    assert_eq!(r["token"]["audience_ok"], false);
    assert!(r["token"]["binding"].is_null());
    // An unreachable or mismatching provider is reported, not an error.
    b.set_discovery_issuer("https://somewhere.else");
    let (st, r) = bcall(
        &app,
        Some(&admin),
        Method::POST,
        &format!("{BASE}/test"),
        Some(json!({"id": b_id})),
    )
    .await;
    assert_eq!((st, &r["issuer_match"]), (StatusCode::OK, &json!(false)));
    b.set_discovery_issuer(&b.issuer);

    // Disabling B (not the last, not the caller's) takes effect at once; enabling too.
    let mut body = json!({"name": "B", "issuer": b.issuer, "audience": "aud-b", "enabled": false});
    let put = format!("{BASE}/{b_id}");
    assert_eq!(
        bcall(&app, Some(&admin), Method::PUT, &put, Some(body.clone()))
            .await
            .0,
        StatusCode::OK
    );
    assert_eq!(me(&app, &tb).await.0, StatusCode::UNAUTHORIZED);
    body["enabled"] = json!(true);
    assert_eq!(
        bcall(&app, Some(&admin), Method::PUT, &put, Some(body.clone()))
            .await
            .0,
        StatusCode::OK
    );
    assert_eq!(me(&app, &tb).await.0, StatusCode::OK);

    // Guards: A is the caller's own provider.
    let del_a = format!("{BASE}/{a_id}");
    let (st, r) = bcall(&app, Some(&admin), Method::DELETE, &del_a, None).await;
    assert_eq!(
        (st, &r["code"]),
        (StatusCode::CONFLICT, &json!("own_identity_provider"))
    );
    let mut off = json!({"name": "A", "issuer": a.issuer, "audience": "aud-a", "enabled": false});
    let (st, _) = bcall(&app, Some(&admin), Method::PUT, &del_a, Some(off.clone())).await;
    assert_eq!(st, StatusCode::CONFLICT);
    // Disabling B leaves A as the only one; disabling A too would be the last.
    body["enabled"] = json!(false);
    let (st, _) = bcall(&app, Some(&admin), Method::PUT, &put, Some(body.clone())).await;
    assert_eq!(st, StatusCode::OK);
    let (st, r) = bcall(&app, Some(&admin), Method::PUT, &del_a, Some(off.clone())).await;
    assert_eq!(
        (st, &r["code"]),
        (StatusCode::CONFLICT, &json!("last_identity_provider"))
    );
    // The last provider cannot be deleted by a caller of another provider either.
    off["confirm_lockout"] = json!(true);
    body["enabled"] = json!(true);
    assert_eq!(
        bcall(&app, Some(&admin), Method::PUT, &put, Some(body))
            .await
            .0,
        StatusCode::OK
    );
    // With confirmation the caller's own provider goes; the caller is locked out at once.
    let (st, _) = bcall(
        &app,
        Some(&admin),
        Method::DELETE,
        &format!("{del_a}?confirm_lockout=true"),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::NO_CONTENT);
    assert_eq!(me(&app, &admin).await.0, StatusCode::UNAUTHORIZED);

    // Everything was audited.
    let actions: Vec<(String, String)> = sqlx::query_as(
        "SELECT action, entity FROM audit.events WHERE entity = 'identity_provider' ORDER BY id",
    )
    .fetch_all(&db)
    .await
    .unwrap();
    let names: Vec<&str> = actions.iter().map(|a| a.0.as_str()).collect();
    assert_eq!(
        names,
        ["created", "updated", "updated", "updated", "updated", "deleted"]
    );
}

async fn add_company_with_admin(db: &PgPool, name: &str, email: &str) -> (uuid::Uuid, uuid::Uuid) {
    let (co, boss) = (uuid::Uuid::now_v7(), uuid::Uuid::now_v7());
    sqlx::query("INSERT INTO core.companies (id, name) VALUES ($1, $2)")
        .bind(co)
        .bind(name)
        .execute(db)
        .await
        .unwrap();
    sqlx::query("INSERT INTO core.users (id, email, display_name) VALUES ($1, $2, 'Boss')")
        .bind(boss)
        .bind(email)
        .execute(db)
        .await
        .unwrap();
    sqlx::query("INSERT INTO core.user_companies (user_id, company_id, roles, is_default) VALUES ($1, $2, '{admin}', true)")
        .bind(boss).bind(co).execute(db).await.unwrap();
    (co, boss)
}

async fn primary_ids(db: &PgPool) -> Vec<uuid::Uuid> {
    sqlx::query_scalar("SELECT id FROM core.companies WHERE is_primary")
        .fetch_all(db)
        .await
        .unwrap()
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_migration_backfill_flags_the_oldest_company(db: PgPool) {
    // Re-run the backfill on data as an older installation would have it: two companies, none flagged.
    sqlx::query("DROP INDEX core.companies_one_primary")
        .execute(&db)
        .await
        .unwrap();
    let (old, new) = (uuid::Uuid::now_v7(), uuid::Uuid::now_v7());
    for (id, name, ts) in [(new, "Newer", "2026-02-01"), (old, "Older", "2026-01-01")] {
        sqlx::query(
            "INSERT INTO core.companies (id, name, created_at) VALUES ($1, $2, $3::timestamptz)",
        )
        .bind(id)
        .bind(name)
        .bind(ts)
        .execute(&db)
        .await
        .unwrap();
    }
    let sql = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../migrations/20270127000001_primary_company.sql"),
    )
    .unwrap();
    let backfill = sql.split("-- Existing installations").nth(1).unwrap();
    let update = &backfill[backfill.find("UPDATE").unwrap()..];
    sqlx::raw_sql(sqlx::AssertSqlSafe(update))
        .execute(&db)
        .await
        .unwrap();
    assert_eq!(primary_ids(&db).await, vec![old]);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn only_an_admin_of_the_primary_company_uses_the_identity_api(db: PgPool) {
    let app = common::setup(db.clone()).await;
    add_company_with_admin(&db, "Second BV", "boss2@example.com").await;
    // The seed company is primary: its admin may, the other company's admin may not.
    let (st, _) = call(&app, "admin@example.com", Method::GET, BASE, None).await;
    assert_eq!(st, StatusCode::OK);
    let (st, body) = call(&app, "boss2@example.com", Method::GET, BASE, None).await;
    assert_eq!(st, StatusCode::FORBIDDEN);
    assert!(body.to_string().contains("primary company"), "{body}");
    // If no company is flagged the oldest one is used.
    sqlx::query("UPDATE core.companies SET is_primary = false")
        .execute(&db)
        .await
        .unwrap();
    let (st, _) = call(&app, "admin@example.com", Method::GET, BASE, None).await;
    assert_eq!(st, StatusCode::OK);
    let (st, _) = call(&app, "boss2@example.com", Method::GET, BASE, None).await;
    assert_eq!(st, StatusCode::FORBIDDEN);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn make_primary_swaps_the_flag_and_is_guarded(db: PgPool) {
    let app = common::setup(db.clone()).await;
    let seed: uuid::Uuid = "00000000-0000-7000-8000-000000000001".parse().unwrap();
    let (second, _) = add_company_with_admin(&db, "Second BV", "boss2@example.com").await;
    let url = |id: uuid::Uuid| format!("/api/v1/admin/companies/{id}/make-primary");
    let (_, me) = call(&app, "admin@example.com", Method::GET, "/api/v1/me", None).await;
    assert_eq!(me["company"]["is_primary"], true);

    // Not an administrator of the primary company, or not an administrator at all.
    for u in ["boss2@example.com", "sales@example.com"] {
        let (st, _) = call(&app, u, Method::POST, &url(second), None).await;
        assert_eq!(st, StatusCode::FORBIDDEN, "{u}");
    }
    assert_eq!(primary_ids(&db).await, vec![seed]);
    // Unknown target is 404; the current primary company is 409.
    let (st, _) = call(
        &app,
        "admin@example.com",
        Method::POST,
        &url(uuid::Uuid::now_v7()),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::NOT_FOUND);
    let (st, _) = call(&app, "admin@example.com", Method::POST, &url(seed), None).await;
    assert_eq!(st, StatusCode::CONFLICT);

    let (st, res) = call(&app, "admin@example.com", Method::POST, &url(second), None).await;
    assert_eq!(st, StatusCode::OK, "{res}");
    assert_eq!(res["name"], "Second BV");
    assert_eq!(primary_ids(&db).await, vec![second]);
    let audited: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM audit.events WHERE entity = 'company' AND action = 'made_primary' AND entity_id = $1",
    )
    .bind(second)
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(audited, 1);

    // The roles swapped: the former admin is refused, the new primary admin works.
    let (st, _) = call(&app, "admin@example.com", Method::GET, BASE, None).await;
    assert_eq!(st, StatusCode::FORBIDDEN);
    let (st, _) = call(&app, "boss2@example.com", Method::GET, BASE, None).await;
    assert_eq!(st, StatusCode::OK);
    let (st, _) = call(&app, "admin@example.com", Method::POST, &url(seed), None).await;
    assert_eq!(st, StatusCode::FORBIDDEN);

    // The database refuses a second primary company.
    let err = sqlx::query("UPDATE core.companies SET is_primary = true WHERE id = $1")
        .bind(seed)
        .execute(&db)
        .await
        .unwrap_err();
    assert!(err.to_string().contains("companies_one_primary"), "{err}");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_public_list_shows_the_env_provider_with_client_settings(db: PgPool) {
    let env = ProviderConfig::from_env("https://env.example/", "aud-env")
        .with_client(Some(" env-client "), Some("openid email offline_access"));
    let (app, _state) = oidc_app(db.clone(), settings(), Some(env)).await;
    let (st, p) = bcall(&app, None, Method::GET, "/api/v1/auth/providers", None).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(p.as_array().unwrap().len(), 1);
    assert_eq!(p[0]["source"], "env");
    assert_eq!(p[0]["client_id"], "env-client");
    assert_eq!(p[0]["scopes"], "openid email offline_access");
    assert_eq!(p[0]["issuer"], "https://env.example");

    // Blank settings keep the defaults.
    let blank =
        ProviderConfig::from_env("https://env.example", "a").with_client(Some(" "), Some(""));
    assert_eq!(blank.client_id, None);
    assert_eq!(blank.scopes, "openid profile email");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn concurrent_make_primary_calls_cannot_both_win(db: PgPool) {
    let app = common::setup(db.clone()).await;
    let seed: uuid::Uuid = "00000000-0000-7000-8000-000000000001".parse().unwrap();
    let (b, _) = add_company_with_admin(&db, "B BV", "boss-b@example.com").await;
    let (c, _) = add_company_with_admin(&db, "C BV", "boss-c@example.com").await;
    let url = |id: uuid::Uuid| format!("/api/v1/admin/companies/{id}/make-primary");
    let (ub, uc) = (url(b), url(c));
    // The primary admin moves the flag to B while the admin of C (not primary) tries too, and
    // the seed admin races to move it to C.
    let (r1, r2, r3) = tokio::join!(
        call(&app, "admin@example.com", Method::POST, &ub, None),
        call(&app, "admin@example.com", Method::POST, &uc, None),
        call(&app, "boss-c@example.com", Method::POST, &uc, None),
    );
    assert!(
        r3.0 == StatusCode::FORBIDDEN || (r2.0 == StatusCode::OK && r3.0 == StatusCode::CONFLICT),
        "unexpected r3: {r3:?} (r1: {r1:?}, r2: {r2:?})"
    );
    let ok = [r1.0, r2.0]
        .iter()
        .filter(|s| **s == StatusCode::OK)
        .count();
    assert_eq!(ok, 1, "{r1:?} {r2:?}");
    let loser = if r1.0 == StatusCode::OK { r2.0 } else { r1.0 };
    assert!(
        loser == StatusCode::FORBIDDEN || loser == StatusCode::CONFLICT,
        "{loser}"
    );
    let primaries = primary_ids(&db).await;
    assert_eq!(primaries.len(), 1);
    assert_ne!(primaries[0], seed);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn moving_the_primary_flag_does_not_wait_for_a_new_membership(db: PgPool) {
    let app = common::setup(db.clone()).await;
    let (b, _) = add_company_with_admin(&db, "B BV", "boss-b@example.com").await;
    let person = uuid::Uuid::now_v7();
    sqlx::query(
        "INSERT INTO core.users (id, email, display_name) VALUES ($1, 'new@example.com', 'New')",
    )
    .bind(person)
    .execute(&db)
    .await
    .unwrap();
    // An enrolment into B, not yet committed: its foreign key holds a KEY SHARE lock on B.
    let mut enrol = db.begin().await.unwrap();
    sqlx::query("INSERT INTO core.user_companies (user_id, company_id, roles, is_default) VALUES ($1, $2, '{}', true)")
        .bind(person)
        .bind(b)
        .execute(&mut *enrol)
        .await
        .unwrap();
    let url = format!("/api/v1/admin/companies/{b}/make-primary");
    let moved = tokio::time::timeout(
        Duration::from_secs(10),
        call(&app, "admin@example.com", Method::POST, &url, None),
    )
    .await
    .expect("the primary switch must not wait for the enrolment");
    assert_eq!(moved.0, StatusCode::OK, "{moved:?}");
    enrol.commit().await.unwrap();
    assert_eq!(primary_ids(&db).await, vec![b]);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn concurrent_disables_of_the_last_two_providers_cannot_both_win(db: PgPool) {
    let a = MockIdp::start("a", "ka", 0).await;
    let b = MockIdp::start("b", "kb", 1).await;
    let (app, _state) = oidc_app(db.clone(), settings(), None).await;
    let a_id = insert_provider(&db, &a, "A", "aud-a").await;
    let b_id = insert_provider(&db, &b, "B", "aud-b").await;
    // A second administrator of the primary company who signs in through B.
    let boss = uuid::Uuid::now_v7();
    sqlx::query("INSERT INTO core.users (id, email, display_name) VALUES ($1, 'admin2@example.com', 'Admin 2')")
        .bind(boss).execute(&db).await.unwrap();
    sqlx::query("INSERT INTO core.user_companies (user_id, company_id, roles, is_default) VALUES ($1, '00000000-0000-7000-8000-000000000001', '{admin}', true)")
        .bind(boss).execute(&db).await.unwrap();
    reload(&_state).await;
    let ta = a.token(
        "ka",
        0,
        &user_claims(&a, "aud-a", "s1", "admin@example.com"),
    );
    let tb = b.token(
        "kb",
        1,
        &user_claims(&b, "aud-b", "s2", "admin2@example.com"),
    );
    let off = |idp: &MockIdp, name: &str, aud: &str| json!({"name": name, "issuer": idp.issuer, "audience": aud, "enabled": false});
    // Each administrator disables the other one's provider (not their own); disabled providers
    // are not probed, so only the last-provider rule decides.
    let (ua, ub) = (format!("{BASE}/{a_id}"), format!("{BASE}/{b_id}"));
    let (r1, r2) = tokio::join!(
        bcall(
            &app,
            Some(&tb),
            Method::PUT,
            &ua,
            Some(off(&a, "A", "aud-a"))
        ),
        bcall(
            &app,
            Some(&ta),
            Method::PUT,
            &ub,
            Some(off(&b, "B", "aud-b"))
        ),
    );
    let mut codes = [r1.0.as_u16(), r2.0.as_u16()];
    codes.sort();
    assert_eq!(codes, [200, 409], "{r1:?} {r2:?}");
    let loser = if r1.0 == StatusCode::CONFLICT {
        &r1.1
    } else {
        &r2.1
    };
    assert_eq!(loser["code"], "last_identity_provider");
    let enabled: i64 =
        sqlx::query_scalar("SELECT count(*) FROM core.identity_providers WHERE enabled")
            .fetch_one(&db)
            .await
            .unwrap();
    assert_eq!(enabled, 1);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_lost_binding_race_does_not_authenticate_the_second_identity(db: PgPool) {
    sqlx::raw_sql(tradocraft_api::DEV_SEED_SQL)
        .execute(&db)
        .await
        .unwrap();
    let state = state_with(
        db.clone(),
        AuthConfig::Oidc(IdentityProviders::new(settings(), None)),
    );
    let cfg = provider(EmailPolicy::TrustProviderEmail);
    let first = claims("sub-1", "email", "sales@example.com", None);
    let second = claims("sub-2", "email", "sales@example.com", None);
    let (r1, r2) = tokio::join!(
        bind_oidc_user(&state, &cfg, &first),
        bind_oidc_user(&state, &cfg, &second),
    );
    // Whichever bound first wins; the other identity must not be let in as the same user.
    assert!(r1.is_ok() ^ r2.is_ok(), "{r1:?} {r2:?}");
    let stored = subject_of(&db, "sales@example.com").await.unwrap();
    let winner = if r1.is_ok() { "sub-1" } else { "sub-2" };
    assert!(stored.ends_with(winner), "{stored}");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn provider_writes_recheck_primary_authority_under_the_lock(db: PgPool) {
    sqlx::raw_sql(tradocraft_api::DEV_SEED_SQL)
        .execute(&db)
        .await
        .unwrap();
    let state = state_with(
        db.clone(),
        AuthConfig::Dev {
            default_email: None,
        },
    );
    let app = tradocraft_api::app_with_identity(
        state,
        EnvironmentConfig::default(),
        BootstrapConfig::default(),
        &tradocraft_core::cors::CorsConfig::Any,
        settings(),
    );
    let idp = MockIdp::start("create", "kc", 0).await;
    let provider = uuid::Uuid::now_v7();
    sqlx::query("INSERT INTO core.identity_providers (id, name, issuer, audience, enabled) VALUES ($1,'P','https://p.example','aud',false)")
        .bind(provider).execute(&db).await.unwrap();
    let url = format!("{BASE}/{provider}");
    let put = json!({"name": "Renamed", "issuer": "https://p.example", "audience": "aud", "enabled": false});
    let post = json!({"name": "New", "issuer": idp.issuer, "audience": "aud"});
    let lock_key = 0x1D3_0052_i64;
    for (method, path, body) in [
        (Method::POST, BASE, Some(post)),
        (Method::PUT, url.as_str(), Some(put)),
        (Method::DELETE, url.as_str(), None),
    ] {
        // Hold the provider lock so the request passes its early guard and then waits; strip the
        // caller's admin role meanwhile. The recheck on the transaction connection must refuse.
        let mut holder = db.begin().await.unwrap();
        sqlx::query("SELECT pg_advisory_xact_lock($1)")
            .bind(lock_key)
            .execute(&mut *holder)
            .await
            .unwrap();
        let (res, _) = tokio::join!(
            call(&app, "admin@example.com", method.clone(), path, body),
            async {
                tokio::time::timeout(Duration::from_secs(10), async {
                    loop {
                        let waiting: bool = sqlx::query_scalar(
                            "SELECT EXISTS (SELECT 1 FROM pg_locks
                             WHERE locktype = 'advisory' AND NOT granted
                               AND database = (SELECT oid FROM pg_database WHERE datname = current_database())
                               AND classid = 0 AND objid::bigint = $1 AND objsubid = 1)",
                        )
                        .bind(lock_key)
                        .fetch_one(&db)
                        .await
                        .unwrap();
                        if waiting {
                            break;
                        }
                        tokio::time::sleep(Duration::from_millis(10)).await;
                    }
                })
                .await
                .expect("provider write should wait for the advisory lock");
                sqlx::query("UPDATE core.user_companies SET roles = '{}' WHERE user_id = (SELECT id FROM core.users WHERE email = 'admin@example.com')")
                    .execute(&db).await.unwrap();
                holder.commit().await.unwrap();
            }
        );
        assert_eq!(res.0, StatusCode::FORBIDDEN, "{method}: {res:?}");
        assert!(res.1.to_string().contains("primary company"), "{res:?}");
        let (name, n): (String, i64) = sqlx::query_as(
            "SELECT (SELECT name FROM core.identity_providers WHERE id = $1),
                    (SELECT count(*) FROM core.identity_providers)",
        )
        .bind(provider)
        .fetch_one(&db)
        .await
        .unwrap();
        assert_eq!((name.as_str(), n), ("P", 1), "{method}");
        // Restore the role for the next round.
        sqlx::query("UPDATE core.user_companies SET roles = '{admin}' WHERE user_id = (SELECT id FROM core.users WHERE email = 'admin@example.com')")
            .execute(&db).await.unwrap();
    }
}

/// Security finding #2: the first sign-in binds a subject to a user by e-mail only when the
/// provider says the address is verified. This holds for the environment provider
/// (`OIDC_ISSUER`) and for the database default policy, which both require `email_verified`.
#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn first_sign_in_never_binds_by_an_unverified_email(db: PgPool) {
    sqlx::raw_sql(tradocraft_api::DEV_SEED_SQL)
        .execute(&db)
        .await
        .unwrap();
    let state = state_with(
        db.clone(),
        AuthConfig::Dev {
            default_email: None,
        },
    );
    let env = ProviderConfig::from_env("https://idp.example", "aud");
    assert_eq!(env.email_policy, EmailPolicy::RequireVerifiedClaim);
    let em = "sales@example.com";
    for unverified in [
        None,
        Some(json!(false)),
        Some(json!("false")),
        Some(json!("yes")),
        Some(json!(0)),
        Some(Value::Null),
    ] {
        let c = claims(
            "attacker",
            "email",
            em,
            unverified.clone().map(|v| ("email_verified", v)),
        );
        assert!(
            bind_oidc_user(&state, &env, &c).await.is_err(),
            "{unverified:?}"
        );
    }
    assert_eq!(subject_of(&db, em).await, None);

    // A provider stored without a policy gets require_verified_claim.
    let default_policy: String = sqlx::query_scalar(
        "INSERT INTO core.identity_providers (id, name, issuer, audience)
         VALUES ($1, 'Default', 'https://default.example', 'aud') RETURNING email_policy",
    )
    .bind(uuid::Uuid::now_v7())
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(default_policy, "require_verified_claim");

    let ok = claims("owner", "email", em, Some(("email_verified", json!(true))));
    assert!(bind_oidc_user(&state, &env, &ok).await.is_ok());
    assert_eq!(subject_of(&db, em).await.as_deref(), Some("owner"));
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn an_expired_key_is_not_served_while_the_refresh_is_throttled(db: PgPool) {
    let a = MockIdp::start("a", "k1", 0).await;
    let s = IdpSettings {
        jwks_ttl: Duration::from_secs(2),
        refresh_throttle: Duration::from_secs(600),
        ..settings()
    };
    let (app, state) = oidc_app(db.clone(), s, None).await;
    insert_provider(&db, &a, "A", "aud-a").await;
    reload(&state).await;
    let t = a.token("k1", 0, &user_claims(&a, "aud-a", "s", "admin@example.com"));
    assert_eq!(me(&app, &t).await.0, StatusCode::OK);
    tokio::time::sleep(Duration::from_millis(2300)).await;
    // Not a 401: nothing shows that the token is invalid, and clients end the session on that.
    let (status, error) = me(&app, &t).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE, "{error}");
    assert_eq!(error["error"], "unavailable");
    assert_eq!(a.jwks_hits(), 1, "the throttle held");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn audience_and_algorithm_changes_of_the_last_or_own_provider_need_confirmation(db: PgPool) {
    let a = MockIdp::start("a", "ka", 0).await;
    let (app, state) = oidc_app(db.clone(), settings(), None).await;
    let a_id = insert_provider(&db, &a, "A", "aud-a").await;
    reload(&state).await;
    let admin = a.token(
        "ka",
        0,
        &user_claims(&a, "aud-a", "root", "admin@example.com"),
    );
    let put = format!("{BASE}/{a_id}");
    let body = json!({"name": "A", "issuer": a.issuer, "audience": "aud-a"});
    let with = |k: &str, v: Value| {
        let mut b = body.clone();
        b[k] = v;
        b
    };
    let refused = [
        with("audience", json!("aud-typo")),
        with("algorithms", json!(["ES256"])),
    ];
    for change in &refused {
        let (st, r) = bcall(&app, Some(&admin), Method::PUT, &put, Some(change.clone())).await;
        assert_eq!(
            (st, &r["code"]),
            (StatusCode::CONFLICT, &json!("last_identity_provider")),
            "{change}"
        );
    }
    // With a second provider it is still the caller's own.
    let b = MockIdp::start("b", "kb", 1).await;
    insert_provider(&db, &b, "B", "aud-b").await;
    for change in &refused {
        let (st, r) = bcall(&app, Some(&admin), Method::PUT, &put, Some(change.clone())).await;
        assert_eq!(
            (st, &r["code"]),
            (StatusCode::CONFLICT, &json!("own_identity_provider")),
            "{change}"
        );
    }
    // A change that no token depends on needs no confirmation.
    let renamed = with("name", json!("Renamed"));
    let (st, r) = bcall(&app, Some(&admin), Method::PUT, &put, Some(renamed)).await;
    assert_eq!(st, StatusCode::OK, "{r}");
    let mut confirmed = refused[0].clone();
    confirmed["confirm_lockout"] = json!(true);
    let (st, r) = bcall(&app, Some(&admin), Method::PUT, &put, Some(confirmed)).await;
    assert_eq!(st, StatusCode::OK, "{r}");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn an_oidc_subject_waits_for_a_provider_change_in_flight(db: PgPool) {
    let env_idp = MockIdp::start("env", "ke", 2).await;
    let env = ProviderConfig::from_env(&format!("{}/", env_idp.issuer), "aud-env");
    let (app, _state) = oidc_app(db.clone(), settings(), Some(env)).await;
    let t = env_idp.token(
        "ke",
        2,
        &user_claims(&env_idp, "aud-env", "legacy-sub", "admin@example.com"),
    );
    let b = MockIdp::start("b", "kb", 1).await;
    insert_provider(&db, &b, "B", "aud-b").await;
    let sales: uuid::Uuid =
        sqlx::query_scalar("SELECT id FROM core.users WHERE email = 'sales@example.com'")
            .fetch_one(&db)
            .await
            .unwrap();
    // A provider change in flight holds the provider lock and deletes the issuer.
    let mut tx = db.begin().await.unwrap();
    sqlx::query("SELECT pg_advisory_xact_lock($1)")
        .bind(0x1D3_0052_i64)
        .execute(&mut *tx)
        .await
        .unwrap();
    sqlx::query("DELETE FROM core.identity_providers WHERE issuer = $1")
        .bind(&b.issuer)
        .execute(&mut *tx)
        .await
        .unwrap();
    let uri = format!("/api/v1/admin/users/{sales}/oidc-subject");
    let body = json!({"issuer": b.issuer, "subject": "s1"});
    let request = bcall(&app, Some(&t), Method::PUT, &uri, Some(body));
    tokio::pin!(request);
    tokio::select! {
        _ = &mut request => panic!("the request must wait for the provider lock"),
        _ = common::wait_for_blocked(&db, 1) => {}
    }
    tx.commit().await.unwrap();
    let (st, _) = request.await;
    assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(subject_of(&db, "sales@example.com").await, None);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn signing_out_revokes_that_token_until_it_expires(db: PgPool) {
    let provider = MockIdp::start("out", "key", 0).await;
    let (app, _) = oidc_app(
        db.clone(),
        settings(),
        Some(ProviderConfig::from_env(&provider.issuer, "staff")),
    )
    .await;
    let claims = user_claims(&provider, "staff", "viewer-sub", "viewer@example.com");
    let mut laptop = claims.clone();
    laptop["jti"] = json!("laptop");
    let mut phone = claims.clone();
    phone["jti"] = json!("phone");
    let (laptop, phone) = (
        provider.token("key", 0, &laptop),
        provider.token("key", 0, &phone),
    );
    assert_eq!(me(&app, &laptop).await.0, StatusCode::OK);
    assert_eq!(me(&app, &phone).await.0, StatusCode::OK);
    // An entry long past its token's expiry, which the next sign-out clears away.
    sqlx::query(
        "INSERT INTO core.revoked_tokens (token_hash, user_id, expires_at)
         SELECT sha256('old'), id, now() - interval '2 days' FROM core.users
          WHERE email = 'viewer@example.com'",
    )
    .execute(&db)
    .await
    .unwrap();

    let sign_out = |token: String| {
        let app = app.clone();
        async move {
            bcall(
                &app,
                Some(&token),
                Method::DELETE,
                "/api/v1/me/session",
                None,
            )
            .await
            .0
        }
    };
    assert_eq!(sign_out(laptop.clone()).await, StatusCode::NO_CONTENT);
    assert_eq!(me(&app, &laptop).await.0, StatusCode::UNAUTHORIZED);
    assert_eq!(
        me(&app, &phone).await.0,
        StatusCode::OK,
        "another device keeps its own sign-in"
    );
    assert_eq!(sign_out(laptop).await, StatusCode::UNAUTHORIZED);

    let kept: Vec<(i64, bool)> = sqlx::query_as(
        "SELECT extract(epoch FROM expires_at)::bigint, token_hash = sha256('old')
           FROM core.revoked_tokens",
    )
    .fetch_all(&db)
    .await
    .unwrap();
    assert_eq!(
        kept,
        [(claims["exp"].as_i64().unwrap(), false)],
        "kept until the token expires; the old entry is gone"
    );
    let logged: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM audit.events e JOIN core.users u ON u.id = e.user_id
          WHERE e.action = 'sign_out' AND e.entity_id = u.id AND u.email = 'viewer@example.com'",
    )
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(logged, 1);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn signing_out_with_development_sign_in_has_nothing_to_revoke(db: PgPool) {
    let app = common::setup(db.clone()).await;
    let (status, _) = call(
        &app,
        "admin@example.com",
        Method::DELETE,
        "/api/v1/me/session",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let stored: i64 = sqlx::query_scalar("SELECT count(*) FROM core.revoked_tokens")
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(stored, 0);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn signing_out_a_token_that_expires_in_the_far_future(db: PgPool) {
    let provider = MockIdp::start("far", "key", 0).await;
    let (app, _) = oidc_app(
        db.clone(),
        settings(),
        Some(ProviderConfig::from_env(&provider.issuer, "staff")),
    )
    .await;
    let mut claims = user_claims(&provider, "staff", "viewer-sub", "viewer@example.com");
    // The verifier takes any `exp` in the future, also one past what a date can hold.
    claims["exp"] = json!(1e15);
    let token = provider.token("key", 0, &claims);
    assert_eq!(me(&app, &token).await.0, StatusCode::OK);
    let (status, _) = bcall(
        &app,
        Some(&token),
        Method::DELETE,
        "/api/v1/me/session",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(me(&app, &token).await.0, StatusCode::UNAUTHORIZED);
    let kept: i64 = sqlx::query_scalar(
        "SELECT extract(epoch FROM expires_at)::bigint FROM core.revoked_tokens",
    )
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(kept, 253_402_300_799, "kept until 9999-12-31");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn signing_out_an_es256_token_also_refuses_its_mirror_signature(db: PgPool) {
    let provider = MockIdp::start("ec", "key", 0).await;
    provider.add_ec_key("ec-key");
    let (app, _) = oidc_app(
        db.clone(),
        settings(),
        Some(ProviderConfig::from_env(&provider.issuer, "staff")),
    )
    .await;
    let claims = user_claims(&provider, "staff", "viewer-sub", "viewer@example.com");
    let token = provider.es256_token("ec-key", &claims);
    let mirror = idp::mirror_es256(&token);
    assert_ne!(token, mirror);
    // Both signatures verify: anyone holding a copy of the token can make the other one.
    assert_eq!(me(&app, &token).await.0, StatusCode::OK);
    assert_eq!(me(&app, &mirror).await.0, StatusCode::OK);

    let (status, _) = bcall(
        &app,
        Some(&token),
        Method::DELETE,
        "/api/v1/me/session",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(me(&app, &token).await.0, StatusCode::UNAUTHORIZED);
    assert_eq!(
        me(&app, &mirror).await.0,
        StatusCode::UNAUTHORIZED,
        "the mirror signature is the same token, signed out too"
    );
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn signing_out_works_whatever_the_memberships_and_a_fractional_expiry(db: PgPool) {
    let provider = MockIdp::start("out2", "key", 0).await;
    let (app, _) = oidc_app(
        db.clone(),
        settings(),
        Some(ProviderConfig::from_env(&provider.issuer, "staff")),
    )
    .await;
    let mut claims = user_claims(&provider, "staff", "viewer-sub", "viewer@example.com");
    // A NumericDate may have a fraction; the entry must last until the token expires.
    let exp = claims["exp"].as_i64().unwrap() as f64 + 0.5;
    claims["exp"] = json!(exp);
    let token = provider.token("key", 0, &claims);
    assert_eq!(me(&app, &token).await.0, StatusCode::OK);

    // A second company, then the membership the app pinned is switched off.
    let pinned: uuid::Uuid = sqlx::query_scalar(
        "SELECT uc.company_id FROM core.user_companies uc JOIN core.users u ON u.id = uc.user_id
          WHERE u.email = 'viewer@example.com' LIMIT 1",
    )
    .fetch_one(&db)
    .await
    .unwrap();
    let other = uuid::Uuid::now_v7();
    sqlx::query("INSERT INTO core.companies (id, name) VALUES ($1, 'Second company')")
        .bind(other)
        .execute(&db)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO core.user_companies (user_id, company_id, roles)
         SELECT id, $1, '{viewer}' FROM core.users WHERE email = 'viewer@example.com'",
    )
    .bind(other)
    .execute(&db)
    .await
    .unwrap();
    sqlx::query("UPDATE core.user_companies SET active = false WHERE company_id = $1")
        .bind(pinned)
        .execute(&db)
        .await
        .unwrap();
    let with_company = |method: Method, uri: &str, company: uuid::Uuid| {
        Request::builder()
            .method(method)
            .uri(uri)
            .header("authorization", format!("Bearer {token}"))
            .header("x-company-id", company.to_string())
            .body(Body::empty())
            .unwrap()
    };
    let status = |req: Request<Body>| {
        let app = app.clone();
        async move { app.oneshot(req).await.unwrap().status() }
    };
    assert_eq!(
        status(with_company(Method::GET, "/api/v1/me", pinned)).await,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        status(with_company(Method::GET, "/api/v1/me", other)).await,
        StatusCode::OK
    );

    assert_eq!(
        status(with_company(Method::DELETE, "/api/v1/me/session", pinned)).await,
        StatusCode::NO_CONTENT,
        "signing out does not depend on the company it names"
    );
    assert_eq!(
        status(with_company(Method::GET, "/api/v1/me", other)).await,
        StatusCode::UNAUTHORIZED
    );
    let stored: i64 = sqlx::query_scalar(
        "SELECT extract(epoch FROM expires_at)::bigint FROM core.revoked_tokens",
    )
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(stored, exp.ceil() as i64);
    let company: Option<uuid::Uuid> =
        sqlx::query_scalar("SELECT company_id FROM audit.events WHERE action = 'sign_out'")
            .fetch_one(&db)
            .await
            .unwrap();
    assert_eq!(
        company,
        Some(other),
        "recorded under a company still active"
    );
}

/// Claims of the seed viewer, issued `ago` seconds ago (or later, for a negative `ago`).
fn viewer_issued(idp: &MockIdp, ago: i64, device: &str) -> Value {
    let mut c = user_claims(idp, "staff", "viewer-sub", "viewer@example.com");
    c["iat"] = json!(chrono::Utc::now().timestamp() - ago);
    c["jti"] = json!(device);
    c
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn signing_out_everywhere_ends_every_token_issued_until_then(db: PgPool) {
    let provider = MockIdp::start("all", "key", 0).await;
    let (app, _) = oidc_app(
        db.clone(),
        settings(),
        Some(ProviderConfig::from_env(&provider.issuer, "staff")),
    )
    .await;
    let laptop = provider.token("key", 0, &viewer_issued(&provider, 60, "laptop"));
    let phone = provider.token("key", 0, &viewer_issued(&provider, 30, "phone"));
    let tablet = provider.token("key", 0, &viewer_issued(&provider, 20, "tablet"));
    for t in [&laptop, &phone, &tablet] {
        assert_eq!(me(&app, t).await.0, StatusCode::OK);
    }
    // A watch whose clock runs ahead: its token says it was issued after the sign-out below.
    let watch = provider.token("key", 0, &viewer_issued(&provider, -30, "watch"));
    assert_eq!(me(&app, &watch).await.0, StatusCode::OK);
    // The tablet and the watch were signed out on their own before.
    for t in [&tablet, &watch] {
        let (status, _) = bcall(&app, Some(t), Method::DELETE, "/api/v1/me/session", None).await;
        assert_eq!(status, StatusCode::NO_CONTENT);
    }

    let everywhere = |token: String| {
        let app = app.clone();
        async move {
            bcall(
                &app,
                Some(&token),
                Method::DELETE,
                "/api/v1/me/sessions",
                None,
            )
            .await
            .0
        }
    };
    assert_eq!(everywhere(phone.clone()).await, StatusCode::NO_CONTENT);
    assert_eq!(me(&app, &phone).await.0, StatusCode::UNAUTHORIZED);
    assert_eq!(
        me(&app, &laptop).await.0,
        StatusCode::UNAUTHORIZED,
        "another device is signed out too"
    );
    assert_eq!(everywhere(laptop).await, StatusCode::UNAUTHORIZED);
    assert_eq!(
        me(&app, &watch).await.0,
        StatusCode::UNAUTHORIZED,
        "a token signed out on its own stays signed out, whatever it says about its issue time"
    );

    // A sign-in after it works; a token that does not say when it was issued does not.
    let later = provider.token("key", 0, &viewer_issued(&provider, -2, "new"));
    assert_eq!(me(&app, &later).await.0, StatusCode::OK);
    let mut undated = user_claims(&provider, "staff", "viewer-sub", "viewer@example.com");
    undated["jti"] = json!("undated");
    let undated = provider.token("key", 0, &undated);
    assert_eq!(me(&app, &undated).await.0, StatusCode::UNAUTHORIZED);

    // Other people are not affected.
    let other = user_claims(&provider, "staff", "admin-sub", "admin@example.com");
    assert_eq!(
        me(&app, &provider.token("key", 0, &other)).await.0,
        StatusCode::OK
    );

    let kept: i64 = sqlx::query_scalar("SELECT count(*) FROM core.revoked_tokens")
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(
        kept, 2,
        "entries of tokens signed out on their own are kept until they expire"
    );
    let logged: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM audit.events e JOIN core.users u ON u.id = e.user_id
          WHERE e.action = 'sign_out_everywhere' AND e.entity_id = u.id
            AND u.email = 'viewer@example.com'",
    )
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(logged, 1);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn signing_out_everywhere_with_development_sign_in_has_nothing_to_end(db: PgPool) {
    let app = common::setup(db.clone()).await;
    let (status, _) = call(
        &app,
        "admin@example.com",
        Method::DELETE,
        "/api/v1/me/sessions",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let set: i64 =
        sqlx::query_scalar("SELECT count(*) FROM core.users WHERE tokens_valid_after IS NOT NULL")
            .fetch_one(&db)
            .await
            .unwrap();
    assert_eq!(set, 0);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn signing_out_everywhere_ends_an_open_event_stream(db: PgPool) {
    let provider = MockIdp::start("live", "key", 0).await;
    let (app, state) = oidc_app(
        db.clone(),
        settings(),
        Some(ProviderConfig::from_env(&provider.issuer, "staff")),
    )
    .await;
    let laptop = provider.token("key", 0, &viewer_issued(&provider, 60, "laptop"));
    let phone = provider.token("key", 0, &viewer_issued(&provider, 30, "phone"));
    let (company_id, user_id): (uuid::Uuid, uuid::Uuid) = sqlx::query_as(
        "SELECT uc.company_id, u.id FROM core.user_companies uc JOIN core.users u ON u.id = uc.user_id
          WHERE u.email = 'viewer@example.com' AND uc.active
          ORDER BY uc.is_default DESC, uc.company_id LIMIT 1",
    )
    .fetch_one(&db)
    .await
    .unwrap();
    let record_id = uuid::Uuid::now_v7();
    let publish = || {
        state
            .live_events
            .publish(tradocraft_core::live_events::RecordEvent {
                company_id,
                shared: false,
                entity_type: "customer".into(),
                record_id,
                version: 1,
                changed_by_id: user_id,
                changed_by_name: "Someone".into(),
                kind: "updated".into(),
                summary: None,
                at: chrono::Utc::now(),
            })
    };
    // Next change frame, skipping keep-alives; None once the stream has ended.
    async fn next_event(body: &mut Body) -> Option<String> {
        loop {
            let frame = tokio::time::timeout(Duration::from_secs(3), body.frame())
                .await
                .expect("the stream answers in time")?
                .expect("valid frame");
            if let Ok(data) = frame.into_data() {
                let text = String::from_utf8(data.to_vec()).unwrap();
                if text.contains("record_changed") {
                    return Some(text);
                }
            }
        }
    }
    let req = Request::builder()
        .uri(format!(
            "/api/v1/events/records?entity_type=customer&record_id={record_id}"
        ))
        .header("authorization", format!("Bearer {laptop}"))
        .body(Body::empty())
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let mut live = res.into_body();
    // Let the stream subscribe before the first change.
    tokio::time::sleep(Duration::from_millis(100)).await;
    publish();
    assert!(next_event(&mut live).await.is_some());

    let (status, _) = bcall(
        &app,
        Some(&phone),
        Method::DELETE,
        "/api/v1/me/sessions",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    publish();
    assert_eq!(
        next_event(&mut live).await,
        None,
        "the laptop's stream ends with its token"
    );
}
