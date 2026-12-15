//! Machine sign-in (ADR 0115): an administrator creates a service account with roles and gives
//! it an access key; a tool that sends the key acts with those roles in that company until the
//! key expires, is revoked, or the account is deactivated.

mod common;

use axum::http::{Method, StatusCode};
use common::{call, raw, setup, Who};
use serde_json::{json, Value};
use sqlx::PgPool;

const ADMIN: &str = "admin@example.com";
const MANAGER: &str = "manager@example.com";

async fn admin(
    app: &axum::Router,
    method: Method,
    uri: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    call(app, ADMIN, method, &format!("/api/v1{uri}"), body).await
}

/// A request that signs in with nothing but the key.
async fn machine(
    app: &axum::Router,
    key: &str,
    method: Method,
    uri: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let body = body.map(|b| ("application/json", b.to_string().into_bytes()));
    let (status, _, bytes) = raw(
        app,
        Who::Portal(key),
        method,
        &format!("/api/v1{uri}"),
        body,
    )
    .await;
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

async fn account_with_key(app: &axum::Router, roles: Value) -> (String, String, String) {
    let (status, account) = admin(
        app,
        Method::POST,
        "/admin/service-accounts",
        Some(json!({ "name": "Pack deployer", "roles": roles })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let id = account["id"].as_str().unwrap().to_string();
    let (status, created) = admin(
        app,
        Method::POST,
        &format!("/admin/service-accounts/{id}/keys"),
        Some(json!({ "label": "CI", "expires_in_days": 30 })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    (
        id,
        created["info"]["id"].as_str().unwrap().to_string(),
        created["key"].as_str().unwrap().to_string(),
    )
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_key_signs_in_with_the_roles_of_its_account(db: PgPool) {
    let app = setup(db.clone()).await;
    let (id, key_id, key) = account_with_key(&app, json!(["viewer"])).await;
    assert!(key.starts_with("tcs_"));

    // The key is the whole sign-in: no other header.
    let (status, me) = machine(&app, &key, Method::GET, "/me", None).await;
    assert_eq!(status, StatusCode::OK, "{me}");
    assert!(me.to_string().contains("Pack deployer"), "{me}");
    let (status, _) = machine(&app, &key, Method::GET, "/products", None).await;
    assert_eq!(status, StatusCode::OK);
    // A viewer may not write.
    let (status, _) = machine(
        &app,
        &key,
        Method::POST,
        "/product-families",
        Some(json!({ "code": "M", "name": "Machine" })),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, _) = machine(&app, &key, Method::GET, "/admin/service-accounts", None).await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    // The key is stored as a hash and listed without its value.
    let (status, list) = admin(&app, Method::GET, "/admin/service-accounts", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(list[0]["keys"][0]["label"], "CI");
    assert!(list[0]["keys"][0]["last_used_at"].is_string(), "{list}");
    assert!(!list.to_string().contains(&key));
    let stored: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM core.access_keys WHERE company_id IS NOT NULL AND length(key_hash) = 32",
    )
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(stored, 1);

    // New roles count from the next request.
    let (status, _) = admin(
        &app,
        Method::PUT,
        &format!("/admin/service-accounts/{id}"),
        Some(json!({ "name": "Pack deployer", "roles": ["product_manager"] })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (status, body) = machine(
        &app,
        &key,
        Method::POST,
        "/product-families",
        Some(json!({ "code": "M", "name": "Machine" })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    // The audit trail names the account.
    let by: Option<String> = sqlx::query_scalar(
        "SELECT u.display_name FROM audit.events e JOIN core.users u ON u.id = e.user_id
         WHERE e.entity = 'product_family' AND e.company_id IS NOT NULL
         ORDER BY e.id DESC LIMIT 1",
    )
    .fetch_optional(&db)
    .await
    .unwrap();
    assert_eq!(by.as_deref(), Some("Pack deployer"));

    // Deactivated: refused. Active again: works. Revoked: gone for good.
    let off = json!({ "name": "Pack deployer", "roles": ["product_manager"], "active": false });
    admin(
        &app,
        Method::PUT,
        &format!("/admin/service-accounts/{id}"),
        Some(off),
    )
    .await;
    let (status, _) = machine(&app, &key, Method::GET, "/me", None).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let on = json!({ "name": "Pack deployer", "roles": ["product_manager"] });
    admin(
        &app,
        Method::PUT,
        &format!("/admin/service-accounts/{id}"),
        Some(on),
    )
    .await;
    let (status, _) = machine(&app, &key, Method::GET, "/me", None).await;
    assert_eq!(status, StatusCode::OK);
    let uri = format!("/admin/service-accounts/{id}/keys/{key_id}");
    let (status, _) = admin(&app, Method::DELETE, &uri, None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _) = admin(&app, Method::DELETE, &uri, None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _) = machine(&app, &key, Method::GET, "/me", None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn keys_expire_and_stay_in_their_company(db: PgPool) {
    let app = setup(db.clone()).await;
    let (_, key_id, key) = account_with_key(&app, json!(["viewer"])).await;

    let (status, _) = machine(&app, "tcs_0000", Method::GET, "/me", None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let (status, _) = machine(&app, &key[4..], Method::GET, "/me", None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    // Naming the key's own company is fine, another one is refused.
    let company: uuid::Uuid = sqlx::query_scalar(
        "SELECT company_id FROM core.access_keys WHERE id = $1 AND company_id IS NOT NULL",
    )
    .bind(uuid::Uuid::parse_str(&key_id).unwrap())
    .fetch_one(&db)
    .await
    .unwrap();
    let request = |company: String| {
        let app = app.clone();
        let key = key.clone();
        async move {
            use tower::ServiceExt;
            let req = axum::http::Request::builder()
                .uri("/api/v1/me")
                .header("authorization", format!("Bearer {key}"))
                .header("x-company-id", company)
                .body(axum::body::Body::empty())
                .unwrap();
            app.oneshot(req).await.unwrap().status()
        }
    };
    assert_eq!(request(company.to_string()).await, StatusCode::OK);
    assert_eq!(
        request(uuid::Uuid::now_v7().to_string()).await,
        StatusCode::FORBIDDEN
    );

    sqlx::query(
        "UPDATE core.access_keys SET expires_at = now() - interval '1 second' WHERE company_id = $1",
    )
    .bind(company)
    .execute(&db)
    .await
    .unwrap();
    let (status, _) = machine(&app, &key, Method::GET, "/me", None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

/// An event stream opened with a key ends once the key is revoked, before it delivers anything
/// more: the account and its membership are still fine, the key is not.
#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_revoked_key_ends_its_event_stream(db: PgPool) {
    use http_body_util::BodyExt;
    use tower::ServiceExt;
    const ALPHA: &str = "00000000-0000-7000-8000-000000000401";
    const ZONE_Z2: &str = "00000000-0000-7000-8000-000000000202";
    let app = setup(db.clone()).await;
    let (id, key_id, key) = account_with_key(&app, json!(["viewer"])).await;
    let open = || {
        let app = app.clone();
        let key = key.clone();
        async move {
            let req = axum::http::Request::builder()
                .uri(format!(
                    "/api/v1/events/records?entity_type=customer&record_id={ALPHA}"
                ))
                .header("authorization", format!("Bearer {key}"))
                .body(axum::body::Body::empty())
                .unwrap();
            let res = app.oneshot(req).await.unwrap();
            assert_eq!(res.status(), StatusCode::OK);
            res.into_body()
        }
    };
    let rename = |name: &'static str| {
        let app = app.clone();
        async move {
            let (status, body) = admin(
                &app,
                Method::PUT,
                &format!("/customers/{ALPHA}"),
                Some(json!({ "code": "C0001", "name": name, "price_zone_id": ZONE_Z2 })),
            )
            .await;
            assert_eq!(status, StatusCode::OK, "{body}");
        }
    };
    // Next frame, skipping keep-alives; None once the stream has ended.
    async fn next_event(body: &mut axum::body::Body) -> Option<String> {
        loop {
            let frame = tokio::time::timeout(std::time::Duration::from_secs(3), body.frame())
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

    // While the key is valid, changes arrive.
    let mut live = open().await;
    rename("Alpha one").await;
    assert!(next_event(&mut live).await.is_some());

    let uri = format!("/admin/service-accounts/{id}/keys/{key_id}");
    let (status, _) = admin(&app, Method::DELETE, &uri, None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    rename("Alpha two").await;
    assert_eq!(
        next_event(&mut live).await,
        None,
        "the stream ends with its key"
    );
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_clone_revokes_every_access_key(db: PgPool) {
    let app = setup(db.clone()).await;
    let (id, _, key) = account_with_key(&app, json!(["viewer"])).await;
    let (status, _) = machine(&app, &key, Method::GET, "/me", None).await;
    assert_eq!(status, StatusCode::OK);

    let scrub = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../scripts/envctl.d/scrub_credentials.sql"),
    )
    .unwrap();
    sqlx::raw_sql(sqlx::AssertSqlSafe(scrub))
        .execute(&db)
        .await
        .unwrap();
    let (status, _) = machine(&app, &key, Method::GET, "/me", None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    // The clone shows the key as revoked, and a new one works there.
    let (_, list) = admin(&app, Method::GET, "/admin/service-accounts", None).await;
    assert!(!list[0]["keys"][0]["revoked_at"].is_null(), "{list}");
    let (status, created) = admin(
        &app,
        Method::POST,
        &format!("/admin/service-accounts/{id}/keys"),
        Some(json!({ "label": "Test", "expires_in_days": 30 })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let fresh = created["key"].as_str().unwrap();
    let (status, _) = machine(&app, fresh, Method::GET, "/me", None).await;
    assert_eq!(status, StatusCode::OK);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn service_accounts_are_for_administrators_and_are_not_people(db: PgPool) {
    let app = setup(db).await;
    let body = json!({ "name": "Tool", "roles": ["viewer"] });
    let (status, _) = call(
        &app,
        MANAGER,
        Method::POST,
        "/api/v1/admin/service-accounts",
        Some(body),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, body) = admin(
        &app,
        Method::POST,
        "/admin/service-accounts",
        Some(json!({ "name": "Tool", "roles": ["nobody"] })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");

    // Even with the admin role a machine does not administer users, keys or sign-in.
    let (status, root) = admin(
        &app,
        Method::POST,
        "/admin/service-accounts",
        Some(json!({ "name": "Deployer", "roles": ["admin"] })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{root}");
    let root_id = root["id"].as_str().unwrap();
    let (status, created) = admin(
        &app,
        Method::POST,
        &format!("/admin/service-accounts/{root_id}/keys"),
        Some(json!({})),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let key = created["key"].as_str().unwrap();
    for uri in ["/admin/users", "/admin/service-accounts"] {
        let (status, _) = machine(&app, key, Method::GET, uri, None).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{uri}");
    }
    let (status, _) = machine(
        &app,
        key,
        Method::POST,
        &format!("/admin/service-accounts/{root_id}/keys"),
        Some(json!({})),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, me) = machine(&app, key, Method::GET, "/me", None).await;
    assert_eq!(status, StatusCode::OK);
    assert!(!me.to_string().contains("users.admin"), "{me}");
    // What the role is for works: an administrator's import settings, a pack.
    let (status, packs) = machine(&app, key, Method::GET, "/packs", None).await;
    assert_eq!(status, StatusCode::OK, "{packs}");

    let (id, ..) = account_with_key(&app, json!(["technician"])).await;
    let (status, body) = admin(
        &app,
        Method::POST,
        &format!("/admin/service-accounts/{id}/keys"),
        Some(json!({ "expires_in_days": 5000 })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    for _ in 0..4 {
        let (status, _) = admin(
            &app,
            Method::POST,
            &format!("/admin/service-accounts/{id}/keys"),
            Some(json!({})),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED);
    }
    let (status, body) = admin(
        &app,
        Method::POST,
        &format!("/admin/service-accounts/{id}/keys"),
        Some(json!({})),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");

    // Not among the people of the company: not a member to administer, not someone to assign.
    let (_, users) = admin(&app, Method::GET, "/admin/users", None).await;
    assert!(!users.to_string().contains("Pack deployer"), "{users}");
    let (_, users) = admin(&app, Method::GET, "/users", None).await;
    assert!(!users.to_string().contains("Pack deployer"), "{users}");
    let (status, _) = admin(
        &app,
        Method::PUT,
        &format!("/admin/users/{id}"),
        Some(json!({ "display_name": "X", "roles": ["admin"], "disabled_modules": [], "active": true })),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    // Nobody signs in as the account by its address.
    let email: String = sqlx_email(&app, &id).await;
    let (status, _) = call(&app, &email, Method::GET, "/api/v1/me", None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

async fn sqlx_email(_app: &axum::Router, id: &str) -> String {
    format!("service-{}@service.invalid", id.replace('-', ""))
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_deployer_loads_a_pack_without_being_an_administrator(db: PgPool) {
    let app = setup(db).await;
    let (_, _, key) = account_with_key(&app, json!(["deployer"])).await;
    let pack = json!({
        "format": "tradocraft.pack",
        "format_version": 1,
        "pack": { "code": "acme", "name": "Acme", "version": "1" },
        "product_families": [ { "code": "ACME", "name": "Acme" } ],
        "attribute_definitions": [ { "key": "acme_size", "label": "Size", "kind": "number" } ],
        "import_mappings": [ { "entity": "products", "name": "Acme",
                               "columns": [ { "column": "Article", "field": "code" } ] } ],
        "configurators": [ {
            "format": "tradocraft.configurator",
            "format_version": 1,
            "model": { "code": "ACME", "name": "Acme" },
            "definition": { "name": "Acme", "catalog": { "purchase_prices": true } }
        } ]
    });
    let (status, report) = machine(&app, &key, Method::POST, "/packs/load", Some(pack)).await;
    assert_eq!(status, StatusCode::OK, "{report}");
    assert_eq!(
        (&report["applied"], &report["created"]),
        (&json!(true), &json!(4)),
        "{report}"
    );
    let (status, packs) = machine(&app, &key, Method::GET, "/packs", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(packs[0]["code"], "acme");

    // It is not an administrator and has no business with customers, sales or the audit trail.
    for uri in [
        "/customers",
        "/quotations",
        "/admin/users",
        "/admin/modules",
        "/audit/events",
    ] {
        let (status, _) = machine(&app, &key, Method::GET, uri, None).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{uri}");
    }
}

/// A deployer has the import screen for the product catalogue only: the runs of other entities,
/// with the rows and errors they show, stay out of its reach.
#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_deployer_sees_only_the_import_runs_of_what_it_may_read(db: PgPool) {
    let app = setup(db.clone()).await;
    let (_, _, key) = account_with_key(&app, json!(["deployer"])).await;
    let (company_id, user_id): (uuid::Uuid, uuid::Uuid) =
        sqlx::query_as("SELECT company_id, user_id FROM core.access_keys")
            .fetch_one(&db)
            .await
            .unwrap();
    let mut jobs = Vec::new();
    for entity in ["products", "customers"] {
        let id = uuid::Uuid::now_v7();
        sqlx::query(
            "INSERT INTO core.import_jobs (id, company_id, entity, filename, format, dry_run,
                                           requested_by)
             VALUES ($1, $2, $3, 'f.csv', 'csv', false, $4)",
        )
        .bind(id)
        .bind(company_id)
        .bind(entity)
        .bind(user_id)
        .execute(&db)
        .await
        .unwrap();
        jobs.push(id);
    }
    let (products, customers) = (jobs[0], jobs[1]);

    let (status, page) = machine(&app, &key, Method::GET, "/imports/jobs", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(page["total"], 1);
    assert_eq!(page["items"][0]["id"], products.to_string());
    for uri in [
        format!("/imports/jobs/{products}"),
        format!("/imports/jobs/{products}/errors"),
    ] {
        let (status, _, _) = raw(
            &app,
            Who::Portal(&key),
            Method::GET,
            &format!("/api/v1{uri}"),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{uri}");
    }
    for (method, uri) in [
        (Method::GET, format!("/imports/jobs/{customers}")),
        (Method::GET, format!("/imports/jobs/{customers}/errors")),
        (Method::POST, format!("/imports/jobs/{customers}/cancel")),
    ] {
        let (status, _, _) = raw(
            &app,
            Who::Portal(&key),
            method,
            &format!("/api/v1{uri}"),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{uri}");
    }

    // An administrator sees both.
    let (status, page) = admin(&app, Method::GET, "/imports/jobs", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(page["total"], 2);
}
