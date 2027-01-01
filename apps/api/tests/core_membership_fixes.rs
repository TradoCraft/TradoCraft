//! Membership edge cases found in the 2026-12-09 QA review of crates/core.

mod common;

use axum::http::{Method, StatusCode};
use common::{call, setup};
use serde_json::json;
use sqlx::PgPool;

const ADMIN: &str = "admin@example.com";
const SALES: &str = "sales@example.com";
const SALES_ID: &str = "00000000-0000-7000-8000-000000000102";
const COMPANY2: &str = "00000000-0000-7000-8000-0000000000c2";

async fn second_company(db: &PgPool) {
    sqlx::query("INSERT INTO core.companies (id, name) VALUES ($1::uuid, 'Second BV')")
        .bind(COMPANY2)
        .execute(db)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO core.user_companies (user_id, company_id, roles, is_default)
         VALUES ($1::uuid, $2::uuid, '{sales}', false)",
    )
    .bind(SALES_ID)
    .bind(COMPANY2)
    .execute(db)
    .await
    .unwrap();
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_name_shared_across_companies_is_not_renamed_by_one_admin(db: PgPool) {
    let app = setup(db.clone()).await;
    second_company(&db).await;
    let uri = format!("/api/v1/admin/users/{SALES_ID}");
    let body = |name: &str| json!({ "display_name": name, "roles": ["sales"], "disabled_modules": [], "active": true });
    let (status, _) = call(&app, ADMIN, Method::PUT, &uri, Some(body("Renamed"))).await;
    assert_eq!(status, StatusCode::CONFLICT);
    // An unchanged name still lets the roles be edited.
    let (status, _) = call(&app, ADMIN, Method::PUT, &uri, Some(body("Sales User"))).await;
    assert_eq!(status, StatusCode::OK);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_rename_waits_for_an_enrolment_in_flight(db: PgPool) {
    let app = setup(db.clone()).await;
    sqlx::query("INSERT INTO core.companies (id, name) VALUES ($1::uuid, 'Second BV')")
        .bind(COMPANY2)
        .execute(&db)
        .await
        .unwrap();
    // Another company enrols the account: it holds the account row until it commits.
    let mut tx = db.begin().await.unwrap();
    sqlx::query("SELECT 1 FROM core.users WHERE id = $1::uuid FOR NO KEY UPDATE")
        .bind(SALES_ID)
        .execute(&mut *tx)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO core.user_companies (user_id, company_id, roles, is_default)
         VALUES ($1::uuid, $2::uuid, '{sales}', false)",
    )
    .bind(SALES_ID)
    .bind(COMPANY2)
    .execute(&mut *tx)
    .await
    .unwrap();
    let uri = format!("/api/v1/admin/users/{SALES_ID}");
    let body = json!({ "display_name": "Renamed", "roles": ["sales"], "disabled_modules": [], "active": true });
    let request = call(&app, ADMIN, Method::PUT, &uri, Some(body));
    tokio::pin!(request);
    tokio::select! {
        _ = &mut request => panic!("the rename must wait for the enrolment"),
        _ = common::wait_for_blocked(&db, 1) => {}
    }
    tx.commit().await.unwrap();
    let (status, _) = request.await;
    assert_eq!(status, StatusCode::CONFLICT);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_deactivated_default_membership_falls_back_to_another_active_company(db: PgPool) {
    let app = setup(db.clone()).await;
    second_company(&db).await;
    sqlx::query(
        "UPDATE core.user_companies SET active = false
         WHERE user_id = $1::uuid AND is_default",
    )
    .bind(SALES_ID)
    .execute(&db)
    .await
    .unwrap();
    let (status, me) = call(&app, SALES, Method::GET, "/api/v1/me", None).await;
    assert_eq!(status, StatusCode::OK, "{me}");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn two_admins_cannot_demote_each_other_at_once(db: PgPool) {
    let app = setup(db.clone()).await;
    sqlx::query(
        "UPDATE core.user_companies SET roles = '{admin}'
         WHERE user_id = $1::uuid AND is_default",
    )
    .bind(SALES_ID)
    .execute(&db)
    .await
    .unwrap();
    // A service account with the admin role cannot manage users, so it is not the last admin.
    let (status, service) = call(
        &app,
        ADMIN,
        Method::POST,
        "/api/v1/admin/service-accounts",
        Some(json!({ "name": "Robot", "roles": ["admin"] })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{service}");
    let admin_id: String = sqlx::query_scalar("SELECT id::text FROM core.users WHERE email = $1")
        .bind(ADMIN)
        .fetch_one(&db)
        .await
        .unwrap();
    let body =
        json!({ "display_name": "X", "roles": ["viewer"], "disabled_modules": [], "active": true });
    for _ in 0..5 {
        sqlx::query(
            "UPDATE core.user_companies SET roles = CASE WHEN user_id IN ($1::uuid, $2::uuid)
             THEN '{admin}'::text[] ELSE '{viewer}'::text[] END
             WHERE company_id = '00000000-0000-7000-8000-000000000001'
               AND user_id <> $3::uuid",
        )
        .bind(SALES_ID)
        .bind(&admin_id)
        .bind(service["id"].as_str().unwrap())
        .execute(&db)
        .await
        .unwrap();
        // Names stay as they are in the seed; use them so the rename guard does not interfere.
        let names: Vec<(String, String)> =
            sqlx::query_as("SELECT id::text, display_name FROM core.users")
                .fetch_all(&db)
                .await
                .unwrap();
        let name = |id: &str| names.iter().find(|n| n.0 == id).unwrap().1.clone();
        let mut b1 = body.clone();
        b1["display_name"] = json!(name(SALES_ID));
        let mut b2 = body.clone();
        b2["display_name"] = json!(name(&admin_id));
        let (u1, u2) = (
            format!("/api/v1/admin/users/{SALES_ID}"),
            format!("/api/v1/admin/users/{admin_id}"),
        );
        // Both pass the permission check before either one commits.
        let mut hold = db.begin().await.unwrap();
        sqlx::query(
            "SELECT 1 FROM core.companies
             WHERE id = '00000000-0000-7000-8000-000000000001' FOR UPDATE",
        )
        .execute(&mut *hold)
        .await
        .unwrap();
        let (r1, r2, _) = tokio::join!(
            call(&app, ADMIN, Method::PUT, &u1, Some(b1)),
            call(&app, SALES, Method::PUT, &u2, Some(b2)),
            async {
                common::wait_for_blocked(&db, 2).await;
                hold.rollback().await.unwrap();
            },
        );
        assert!(
            !(r1.0 == StatusCode::OK && r2.0 == StatusCode::OK),
            "both demotions passed"
        );
        let admins: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM core.user_companies WHERE 'admin' = ANY(roles) AND active
             AND company_id = '00000000-0000-7000-8000-000000000001' AND user_id <> $1::uuid",
        )
        .bind(service["id"].as_str().unwrap())
        .fetch_one(&db)
        .await
        .unwrap();
        assert!(admins >= 1);
    }
}
