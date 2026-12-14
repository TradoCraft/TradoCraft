//! A second company cannot reach the first company's records by their ids: the division delete,
//! the ticket merge and the serial-unit lock filter on the company of the request. The merge and
//! the serial units also lock only the company's own rows, so a request naming another company's
//! record never waits on that company's work.

mod common;

use axum::http::{Method, StatusCode};
use common::setup;
use http_body_util::BodyExt;
use serde_json::{json, Value};
use sqlx::PgPool;

const COMPANY_A: &str = "00000000-0000-7000-8000-000000000001";
const COMPANY_B: &str = "00000000-0000-7000-8000-000000000002";
const ADMIN: &str = "admin@example.com";
const ALPHA: &str = "00000000-0000-7000-8000-000000000401";
const UNIT_100: &str = "00000000-0000-7000-8000-000000000301";

/// The administrator of the demo company is also the administrator of company B.
async fn add_company_b(db: &PgPool) {
    sqlx::query(
        "INSERT INTO core.companies (id, name, legal_name, country_code, currency, default_language)
         VALUES ($1::uuid, 'Company B', 'Company B NV', 'BE', 'EUR', 'en')",
    )
    .bind(COMPANY_B)
    .execute(db)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO core.user_companies (user_id, company_id, roles)
         SELECT id, $1::uuid, ARRAY['admin'] FROM core.users WHERE email = $2",
    )
    .bind(COMPANY_B)
    .bind(ADMIN)
    .execute(db)
    .await
    .unwrap();
}

/// A request as the administrator, working for `company`.
async fn as_company(
    app: &axum::Router,
    company: &str,
    method: Method,
    uri: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let mut req = axum::http::Request::builder()
        .method(method)
        .uri(format!("/api/v1{uri}"))
        .header("x-dev-user", ADMIN)
        .header("x-company-id", company);
    let body = match body {
        Some(b) => {
            req = req.header("content-type", "application/json");
            axum::body::Body::from(b.to_string())
        }
        None => axum::body::Body::empty(),
    };
    let res = tower::ServiceExt::oneshot(app.clone(), req.body(body).unwrap())
        .await
        .unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn another_company_cannot_delete_a_division(db: PgPool) {
    let app = setup(db.clone()).await;
    add_company_b(&db).await;
    let (s, weld) = as_company(
        &app,
        COMPANY_A,
        Method::POST,
        "/production/divisions",
        Some(json!({ "code": "WELD", "name": "Welding", "sort_order": 1 })),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{weld}");
    let id = weld["id"].as_str().unwrap();

    let (s, v) = as_company(
        &app,
        COMPANY_B,
        Method::DELETE,
        &format!("/production/divisions/{id}"),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::NOT_FOUND, "{v}");
    let left: i64 =
        sqlx::query_scalar("SELECT count(*) FROM production.divisions WHERE id = $1::uuid")
            .bind(id)
            .fetch_one(&db)
            .await
            .unwrap();
    assert_eq!(left, 1, "company A's division is still there");
}

async fn ticket(app: &axum::Router, company: &str, subject: &str) -> String {
    let (s, t) = as_company(
        app,
        company,
        Method::POST,
        "/tickets",
        Some(json!({
            "subject": subject,
            "customer_id": ALPHA,
            "contact_email": "anna@alpha.example",
            "body": "Please help."
        })),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{t}");
    t["ticket"]["id"].as_str().unwrap().to_string()
}

async fn ticket_status(db: &PgPool, id: &str) -> String {
    sqlx::query_scalar("SELECT status FROM helpdesk.tickets WHERE id = $1::uuid")
        .bind(id)
        .fetch_one(db)
        .await
        .unwrap()
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn tickets_of_two_companies_cannot_be_merged(db: PgPool) {
    let app = setup(db.clone()).await;
    add_company_b(&db).await;
    let a = ticket(&app, COMPANY_A, "Company A").await;
    let b = ticket(&app, COMPANY_B, "Company B").await;
    let before = (ticket_status(&db, &a).await, ticket_status(&db, &b).await);

    // Neither way round: into the other company's ticket, nor the other company's ticket into one's own.
    let (s, v) = as_company(
        &app,
        COMPANY_B,
        Method::POST,
        &format!("/tickets/{b}/merge"),
        Some(json!({ "target_id": a })),
    )
    .await;
    assert_eq!(s, StatusCode::NOT_FOUND, "{v}");
    let (s, v) = as_company(
        &app,
        COMPANY_B,
        Method::POST,
        &format!("/tickets/{a}/merge"),
        Some(json!({ "target_id": b })),
    )
    .await;
    assert_eq!(s, StatusCode::NOT_FOUND, "{v}");
    assert_eq!(
        (ticket_status(&db, &a).await, ticket_status(&db, &b).await),
        before
    );
}

async fn unit(app: &axum::Router, company: &str, serial: &str) -> String {
    let (s, u) = as_company(
        app,
        company,
        Method::POST,
        &format!("/products/{UNIT_100}/serials"),
        Some(json!({ "serial_number": serial })),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{u}");
    u["unit"]["id"].as_str().unwrap().to_string()
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn another_company_cannot_build_in_or_change_a_serial_unit(db: PgPool) {
    let app = setup(db.clone()).await;
    add_company_b(&db).await;
    let a = unit(&app, COMPANY_A, "A-0001").await;
    let b = unit(&app, COMPANY_B, "B-0001").await;

    // Company B cannot build company A's unit into its own, nor its own into company A's.
    let (s, v) = as_company(
        &app,
        COMPANY_B,
        Method::POST,
        &format!("/serials/{b}/components"),
        Some(json!({ "child_id": a })),
    )
    .await;
    assert_eq!(s, StatusCode::NOT_FOUND, "{v}");
    let (s, v) = as_company(
        &app,
        COMPANY_B,
        Method::POST,
        &format!("/serials/{a}/components"),
        Some(json!({ "child_id": b })),
    )
    .await;
    assert_eq!(s, StatusCode::NOT_FOUND, "{v}");
    let (s, v) = as_company(&app, COMPANY_B, Method::GET, &format!("/serials/{a}"), None).await;
    assert_eq!(s, StatusCode::NOT_FOUND, "{v}");
    let links: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM engineering.serial_unit_components WHERE parent_id = ANY($1) OR child_id = ANY($1)",
    )
    .bind(vec![uuid::Uuid::parse_str(&a).unwrap(), uuid::Uuid::parse_str(&b).unwrap()])
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(links, 0);
}

/// Holds a row lock on `table` row `id` (as another request of company A would), runs `request`,
/// and returns its answer: it must come without waiting for the lock.
async fn while_locked<F>(db: &PgPool, table: &str, id: &str, request: F) -> (StatusCode, Value)
where
    F: std::future::Future<Output = (StatusCode, Value)>,
{
    let mut held = db.begin().await.unwrap();
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "SELECT 1 FROM {table} WHERE id = $1::uuid FOR UPDATE"
    )))
    .bind(id)
    .execute(&mut *held)
    .await
    .unwrap();
    let answer = tokio::time::timeout(std::time::Duration::from_secs(5), request)
        .await
        .expect("the request waited on the other company's row lock");
    held.rollback().await.unwrap();
    answer
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_merge_does_not_wait_on_another_companys_ticket(db: PgPool) {
    let app = setup(db.clone()).await;
    add_company_b(&db).await;
    let a = ticket(&app, COMPANY_A, "Company A").await;
    let b = ticket(&app, COMPANY_B, "Company B").await;
    let (s, v) = while_locked(
        &db,
        "helpdesk.tickets",
        &a,
        as_company(
            &app,
            COMPANY_B,
            Method::POST,
            &format!("/tickets/{b}/merge"),
            Some(json!({ "target_id": a })),
        ),
    )
    .await;
    assert_eq!(s, StatusCode::NOT_FOUND, "{v}");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_serial_change_does_not_wait_on_another_companys_unit(db: PgPool) {
    let app = setup(db.clone()).await;
    add_company_b(&db).await;
    let a = unit(&app, COMPANY_A, "A-0001").await;
    let b = unit(&app, COMPANY_B, "B-0001").await;
    let (s, v) = while_locked(
        &db,
        "engineering.serial_units",
        &a,
        as_company(
            &app,
            COMPANY_B,
            Method::POST,
            &format!("/serials/{b}/components"),
            Some(json!({ "child_id": a })),
        ),
    )
    .await;
    assert_eq!(s, StatusCode::NOT_FOUND, "{v}");
}
