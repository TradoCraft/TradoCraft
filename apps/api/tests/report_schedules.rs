//! Scheduled report mails (ADR 0065).

mod common;

use std::path::PathBuf;

use axum::http::{Method, StatusCode};
use common::{call, setup};
use serde_json::{json, Value};
use sqlx::PgPool;
use tradocraft_core::DocumentConfig;

const ADMIN: &str = "admin@example.com";
const ADMIN_ID: &str = "00000000-0000-7000-8000-000000000101";
const SALES: &str = "sales@example.com";
const SUPPORT: &str = "support@example.com";
const SUPPORT_ID: &str = "00000000-0000-7000-8000-000000000105";

async fn api(
    app: &axum::Router,
    user: &str,
    method: Method,
    uri: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    call(app, user, method, &format!("/api/v1{uri}"), body).await
}
async fn post(app: &axum::Router, user: &str, uri: &str, body: Value) -> (StatusCode, Value) {
    api(app, user, Method::POST, uri, Some(body)).await
}
async fn put(app: &axum::Router, user: &str, uri: &str, body: Value) -> (StatusCode, Value) {
    api(app, user, Method::PUT, uri, Some(body)).await
}

fn docs() -> DocumentConfig {
    DocumentConfig {
        typst_bin: std::env::var("TYPST_BIN")
            .unwrap_or_else(|_| "typst".into())
            .into(),
        template_dir: PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../templates"),
    }
}

/// A saved report of the customers, shared with the company.
async fn saved_report(app: &axum::Router, user: &str, shared: bool) -> String {
    let (status, r) = post(
        app,
        user,
        "/custom-reports",
        json!({ "name": "Customers", "description": "", "shared": shared,
            "definition": { "object": "customer", "columns": [{ "field": "customer.name" }],
                            "sort": [{ "column": "customer.name", "dir": "asc" }] } }),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{r}");
    r["id"].as_str().unwrap().to_string()
}

fn custom(report: &str, format: &str) -> Value {
    json!({ "name": "Customer list", "source": "custom", "report_id": report, "frequency": "weekly",
        "weekday": 1, "send_time": "07:30", "format": format,
        "user_ids": [SUPPORT_ID], "addresses": ["Boss@Example.com"] })
}

fn helpdesk(table: &str) -> Value {
    json!({ "name": "Weekly volume", "source": "helpdesk", "frequency": "daily", "format": "csv",
        "helpdesk": { "table": table, "period": "last_7_days" },
        "user_ids": [], "addresses": ["ops@example.com"] })
}

/// (to, subject, attachment name, attachment type, attachment bytes) of the queued mails.
async fn outbox(
    db: &PgPool,
    blobs: &tradocraft_core::BlobStore,
) -> Vec<(String, String, String, String, Vec<u8>)> {
    let rows: Vec<(String, String, String, String, String)> = sqlx::query_as(
        "SELECT to_address, subject, attachment_name, attachment_type, attachment_storage_key
         FROM core.mail_outbox WHERE delivery = 'queued' AND attachment_name IS NOT NULL
         ORDER BY to_address",
    )
    .fetch_all(db)
    .await
    .unwrap();
    let mut out = Vec::with_capacity(rows.len());
    for (to, subject, name, kind, key) in rows {
        let bytes = blobs.get(&key).await.unwrap();
        out.push((to, subject, name, kind, bytes));
    }
    out
}

async fn schedule(app: &axum::Router, body: Value) -> Value {
    let (status, s) = post(app, ADMIN, "/report-schedules", body).await;
    assert_eq!(status, StatusCode::CREATED, "{s}");
    s
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_saved_report_is_mailed_as_csv_to_users_and_addresses(db: PgPool) {
    let (app, blobs) = common::setup_with_blobs(db.clone()).await;
    let report = saved_report(&app, ADMIN, true).await;
    let s = schedule(&app, custom(&report, "csv")).await;
    assert_eq!(s["send_time"], "07:30");
    assert_eq!(s["addresses"], json!(["boss@example.com"]));
    assert_eq!(s["report_name"], "Customers");
    assert!(s["next_run_at"].is_string());
    let id = s["id"].as_str().unwrap();
    let (status, r) = post(
        &app,
        ADMIN,
        &format!("/report-schedules/{id}/send"),
        json!({}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{r}");
    assert_eq!(r["mails"], 2);
    let mails = outbox(&db, &blobs).await;
    assert_eq!(mails.len(), 2);
    assert_eq!(mails[0].0, "boss@example.com");
    assert_eq!(mails[1].0, SUPPORT);
    assert!(mails[0].1.contains("Customer list"), "{}", mails[0].1);
    assert!(mails[0].2.ends_with(".csv"), "{}", mails[0].2);
    assert_eq!(mails[0].3, "text/csv");
    let csv = String::from_utf8(mails[0].4.clone()).unwrap();
    // The heading is in the language of the company, as the PDF is.
    assert!(csv.starts_with("Naam\r\n"), "{csv}");
    assert!(csv.contains("Alpha Installaties NV"), "{csv}");
    // Audited, with counts only.
    let n: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM audit.events WHERE entity = 'report_schedule' AND action = 'run' AND data->>'status' = 'sent'",
    )
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(n, 1);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_saved_report_can_be_mailed_as_pdf(db: PgPool) {
    let (app, blobs) = common::setup_with_blobs(db.clone()).await;
    let report = saved_report(&app, ADMIN, false).await;
    let s = schedule(&app, custom(&report, "pdf")).await;
    let id = s["id"].as_str().unwrap();
    let (status, r) = post(
        &app,
        ADMIN,
        &format!("/report-schedules/{id}/send"),
        json!({}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{r}");
    let mails = outbox(&db, &blobs).await;
    assert_eq!(mails[0].3, "application/pdf");
    assert!(mails[0].4.starts_with(b"%PDF-"));
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_helpdesk_report_is_mailed_as_csv_and_as_pdf(db: PgPool) {
    let (app, blobs) = common::setup_with_blobs(db.clone()).await;
    let s = schedule(&app, helpdesk("volume")).await;
    let id = s["id"].as_str().unwrap();
    assert_eq!(s["helpdesk"]["period"], "last_7_days");
    let (status, r) = post(
        &app,
        ADMIN,
        &format!("/report-schedules/{id}/send"),
        json!({}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{r}");
    let mails = outbox(&db, &blobs).await;
    assert_eq!(mails.len(), 1);
    let csv = String::from_utf8(mails[0].4.clone()).unwrap();
    assert!(csv.starts_with("period,created,closed\r\n"), "{csv}");
    // Seven days, one row each (empty days are listed).
    assert_eq!(csv.lines().count(), 8, "{csv}");
    let mut as_pdf = helpdesk("sla");
    as_pdf["format"] = json!("pdf");
    let s = schedule(&app, as_pdf).await;
    let id = s["id"].as_str().unwrap();
    let (status, r) = post(
        &app,
        ADMIN,
        &format!("/report-schedules/{id}/send"),
        json!({}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{r}");
    let pdfs: Vec<_> = outbox(&db, &blobs)
        .await
        .into_iter()
        .filter(|m| m.3 == "application/pdf")
        .collect();
    assert_eq!(pdfs.len(), 1);
    assert!(pdfs[0].4.starts_with(b"%PDF-"));
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_worker_pass_runs_due_schedules_once_and_sets_the_next_run(db: PgPool) {
    let (app, blobs) = common::setup_with_blobs(db.clone()).await;
    let s = schedule(&app, helpdesk("volume")).await;
    let id = s["id"].as_str().unwrap().to_string();
    // Not due yet.
    assert_eq!(
        tradocraft_reports::schedule::run_due(&db, &blobs, &docs())
            .await
            .unwrap(),
        0
    );
    sqlx::query("UPDATE reports.schedules SET next_run_at = now() - interval '3 days'")
        .execute(&db)
        .await
        .unwrap();
    assert_eq!(
        tradocraft_reports::schedule::run_due(&db, &blobs, &docs())
            .await
            .unwrap(),
        1
    );
    assert_eq!(outbox(&db, &blobs).await.len(), 1);
    // One run for the missed days, and the next one is in the future.
    assert_eq!(
        tradocraft_reports::schedule::run_due(&db, &blobs, &docs())
            .await
            .unwrap(),
        0
    );
    let (next_ok, status): (bool, String) = sqlx::query_as(
        "SELECT next_run_at > now(), last_status FROM reports.schedules WHERE id = $1::uuid",
    )
    .bind(&id)
    .fetch_one(&db)
    .await
    .unwrap();
    assert!(next_ok);
    assert_eq!(status, "sent");
    // A paused schedule is left alone.
    sqlx::query(
        "UPDATE reports.schedules SET next_run_at = now() - interval '1 hour', active = false",
    )
    .execute(&db)
    .await
    .unwrap();
    assert_eq!(
        tradocraft_reports::schedule::run_due(&db, &blobs, &docs())
            .await
            .unwrap(),
        0
    );
    assert_eq!(outbox(&db, &blobs).await.len(), 1);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_run_is_refused_when_the_owner_lost_access_and_the_reason_is_kept(db: PgPool) {
    let (app, blobs) = common::setup_with_blobs(db.clone()).await;
    let s = schedule(&app, helpdesk("volume")).await;
    let id = s["id"].as_str().unwrap().to_string();
    sqlx::query("UPDATE core.user_companies SET roles = '{viewer}' WHERE user_id = $1::uuid")
        .bind(ADMIN_ID)
        .execute(&db)
        .await
        .unwrap();
    sqlx::query("UPDATE reports.schedules SET next_run_at = now() - interval '1 hour'")
        .execute(&db)
        .await
        .unwrap();
    assert_eq!(
        tradocraft_reports::schedule::run_due(&db, &blobs, &docs())
            .await
            .unwrap(),
        1
    );
    assert!(outbox(&db, &blobs).await.is_empty());
    let (status, error, moved): (String, String, bool) = sqlx::query_as(
        "SELECT last_status, last_error, next_run_at > now() FROM reports.schedules WHERE id = $1::uuid",
    )
    .bind(&id)
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(status, "failed");
    assert!(!error.is_empty());
    assert!(moved, "a refused schedule is not retried every pass");
    // The manager sees the reason in the list.
    sqlx::query("UPDATE core.user_companies SET roles = '{admin}' WHERE user_id = $1::uuid")
        .bind(ADMIN_ID)
        .execute(&db)
        .await
        .unwrap();
    let (_, list) = api(&app, ADMIN, Method::GET, "/report-schedules", None).await;
    assert_eq!(list[0]["last_status"], "failed");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_deleted_report_stops_its_schedule_and_a_private_one_cannot_be_scheduled_by_others(
    db: PgPool,
) {
    let app = setup(db.clone()).await;
    // A manager who may schedule but is not the author of a private report.
    let private = saved_report(&app, SALES, false).await;
    let (status, _) = post(
        &app,
        "manager@example.com",
        "/report-schedules",
        custom(&private, "csv"),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    // The author without the schedule permission cannot schedule it either.
    let (status, _) = post(&app, SALES, "/report-schedules", custom(&private, "csv")).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    // Deleting the report removes its schedules.
    let shared = saved_report(&app, ADMIN, true).await;
    let s = schedule(&app, custom(&shared, "csv")).await;
    let (status, _) = api(
        &app,
        ADMIN,
        Method::DELETE,
        &format!("/custom-reports/{shared}"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM reports.schedules WHERE id = $1::uuid")
        .bind(s["id"].as_str().unwrap())
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(n, 0);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn schedules_are_validated_audited_and_for_the_people_who_may_send_data_out(db: PgPool) {
    let app = setup(db.clone()).await;
    let report = saved_report(&app, ADMIN, true).await;
    // Support may read reports but not mail them.
    let (status, _) = post(&app, SUPPORT, "/report-schedules", custom(&report, "csv")).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, _) = api(&app, SUPPORT, Method::GET, "/report-schedules", None).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let with = |k: &str, v: Value| {
        let mut b = custom(&report, "csv");
        b[k] = v;
        b
    };
    for (what, body) in [
        ("frequency", with("frequency", json!("hourly"))),
        ("weekday needed", with("weekday", json!(null))),
        ("weekday range", with("weekday", json!(8))),
        ("monthly needs a day", with("frequency", json!("monthly"))),
        ("time", with("send_time", json!("25:00"))),
        ("zone", with("time_zone", json!("Mars/Base"))),
        ("format", with("format", json!("xlsx"))),
        ("address", with("addresses", json!(["nobody"]))),
        ("no recipient", with("user_ids", json!([])).tap_addresses()),
        (
            "not a member",
            with("user_ids", json!(["00000000-0000-7000-8000-0000000000ff"])),
        ),
        ("name", with("name", json!("  "))),
        (
            "both sources",
            with(
                "helpdesk",
                json!({ "table": "volume", "period": "yesterday" }),
            ),
        ),
    ] {
        let (status, r) = post(&app, ADMIN, "/report-schedules", body).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{what}: {r}");
    }
    for spec in [
        json!({ "table": "nope", "period": "yesterday" }),
        json!({ "table": "volume", "period": "forever" }),
        json!({ "table": "volume", "period": "yesterday", "group": "year" }),
        json!({ "table": "volume", "period": "yesterday", "category": "nope" }),
    ] {
        let mut b = helpdesk("volume");
        b["helpdesk"] = spec.clone();
        let (status, r) = post(&app, ADMIN, "/report-schedules", b).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{spec}: {r}");
    }
    let mut b = helpdesk("volume");
    b["helpdesk"]["team_id"] = json!("00000000-0000-7000-8000-00000000dead");
    assert_eq!(
        post(&app, ADMIN, "/report-schedules", b).await.0,
        StatusCode::NOT_FOUND
    );

    // Update, pause and delete are audited.
    let s = schedule(&app, helpdesk("volume")).await;
    let id = s["id"].as_str().unwrap();
    let mut changed = helpdesk("times");
    changed["active"] = json!(false);
    let (status, u) = put(&app, ADMIN, &format!("/report-schedules/{id}"), changed).await;
    assert_eq!(status, StatusCode::OK, "{u}");
    assert_eq!(u["active"], false);
    assert_eq!(u["helpdesk"]["table"], "times");
    let (status, _) = api(
        &app,
        ADMIN,
        Method::DELETE,
        &format!("/report-schedules/{id}"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let actions: Vec<String> = sqlx::query_scalar(
        "SELECT action FROM audit.events WHERE entity = 'report_schedule' AND user_id IS NOT NULL ORDER BY id",
    )
    .fetch_all(&db)
    .await
    .unwrap();
    assert_eq!(actions, ["created", "updated", "deleted"]);
    let (status, _) = api(
        &app,
        ADMIN,
        Method::DELETE,
        &format!("/report-schedules/{id}"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

trait TapAddresses {
    fn tap_addresses(self) -> Self;
}
impl TapAddresses for Value {
    fn tap_addresses(mut self) -> Self {
        self["addresses"] = json!([]);
        self
    }
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn schedules_of_another_company_are_invisible_and_only_the_owner_or_an_admin_changes_one(
    db: PgPool,
) {
    let app = setup(db.clone()).await;
    // The manager owns a schedule; the admin may change it, a second manager may not.
    let (status, mine) = post(
        &app,
        "manager@example.com",
        "/report-schedules",
        helpdesk("volume"),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{mine}");
    let id = mine["id"].as_str().unwrap();
    sqlx::query("INSERT INTO core.users (id, email, display_name) VALUES (gen_random_uuid(), 'manager2@example.com', 'Manager Two')")
        .execute(&db)
        .await
        .unwrap();
    sqlx::query("INSERT INTO core.user_companies (user_id, company_id, roles, is_default) SELECT id, '00000000-0000-7000-8000-000000000001', '{sales_manager}', true FROM core.users WHERE email = 'manager2@example.com'")
        .execute(&db)
        .await
        .unwrap();
    let (status, _) = put(
        &app,
        "manager2@example.com",
        &format!("/report-schedules/{id}"),
        helpdesk("times"),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, _) = post(
        &app,
        "manager2@example.com",
        &format!("/report-schedules/{id}/send"),
        json!({}),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, _) = put(
        &app,
        ADMIN,
        &format!("/report-schedules/{id}"),
        helpdesk("times"),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    // Another company sees none of them and cannot reach them by id.
    sqlx::query("INSERT INTO core.companies (id, name) VALUES ('00000000-0000-7000-8000-0000000000b1', 'Other BV')")
        .execute(&db)
        .await
        .unwrap();
    sqlx::query("INSERT INTO core.users (id, email, display_name) VALUES (gen_random_uuid(), 'other@example.com', 'Other Admin')")
        .execute(&db)
        .await
        .unwrap();
    sqlx::query("INSERT INTO core.user_companies (user_id, company_id, roles, is_default) SELECT id, '00000000-0000-7000-8000-0000000000b1', '{admin}', true FROM core.users WHERE email = 'other@example.com'")
        .execute(&db)
        .await
        .unwrap();
    let (status, list) = api(
        &app,
        "other@example.com",
        Method::GET,
        "/report-schedules",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(list, json!([]));
    let (status, _) = api(
        &app,
        "other@example.com",
        Method::DELETE,
        &format!("/report-schedules/{id}"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_owner_can_pause_a_schedule_whose_recipient_left(db: PgPool) {
    let app = setup(db.clone()).await;
    let mut body = helpdesk("volume");
    body["user_ids"] = json!([SUPPORT_ID]);
    let s = schedule(&app, body.clone()).await;
    let id = s["id"].as_str().unwrap().to_string();
    sqlx::query("UPDATE core.user_companies SET active = false WHERE user_id = $1::uuid")
        .bind(SUPPORT_ID)
        .execute(&db)
        .await
        .unwrap();
    // A full edit is still validated.
    let (status, _) = put(
        &app,
        ADMIN,
        &format!("/report-schedules/{id}"),
        body.clone(),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    body["active"] = json!(false);
    let (status, r) = put(&app, ADMIN, &format!("/report-schedules/{id}"), body).await;
    assert_eq!(status, StatusCode::OK, "{r}");
    assert_eq!(r["active"], false);
    assert_eq!(r["user_ids"], s["user_ids"]);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn pausing_with_other_changes_saves_them_and_a_pure_pause_only_pauses(db: PgPool) {
    let app = setup(db.clone()).await;
    let s = schedule(&app, helpdesk("volume")).await;
    let id = s["id"].as_str().unwrap().to_string();
    let mut body = helpdesk("volume");
    body["active"] = json!(false);
    body["name"] = json!("Renamed volume");
    body["send_time"] = json!("08:15");
    body["format"] = json!("pdf");
    let (status, r) = put(&app, ADMIN, &format!("/report-schedules/{id}"), body).await;
    assert_eq!(status, StatusCode::OK, "{r}");
    assert_eq!(r["active"], false);
    assert_eq!(r["name"], "Renamed volume");
    assert_eq!(r["send_time"], "08:15");
    assert_eq!(r["format"], "pdf");
    // The changes are stored, not only echoed.
    let (name, format, active): (String, String, bool) =
        sqlx::query_as("SELECT name, format, active FROM reports.schedules WHERE id = $1::uuid")
            .bind(&id)
            .fetch_one(&db)
            .await
            .unwrap();
    assert_eq!(
        (name.as_str(), format.as_str(), active),
        ("Renamed volume", "pdf", false)
    );
    // Other changes are validated like any edit.
    let mut bad = helpdesk("volume");
    bad["active"] = json!(false);
    bad["send_time"] = json!("25:99");
    let (status, _) = put(&app, ADMIN, &format!("/report-schedules/{id}"), bad).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    // A pure pause of an active schedule still only pauses.
    let s2 = schedule(&app, helpdesk("volume")).await;
    let id2 = s2["id"].as_str().unwrap().to_string();
    let mut pause = helpdesk("volume");
    pause["active"] = json!(false);
    let (status, r) = put(&app, ADMIN, &format!("/report-schedules/{id2}"), pause).await;
    assert_eq!(status, StatusCode::OK, "{r}");
    assert_eq!(r["active"], false);
    assert_eq!(r["name"], "Weekly volume");
}

/// An admin taking a schedule over while its former owner deletes it: the delete waits for the
/// takeover and is then refused, because the owner check runs on the locked row.
#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_former_owner_loses_a_schedule_an_admin_takes_over_meanwhile(db: PgPool) {
    let app = setup(db.clone()).await;
    let (status, s) = post(
        &app,
        "manager@example.com",
        "/report-schedules",
        helpdesk("volume"),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{s}");
    let id = s["id"].as_str().unwrap().to_string();
    // The admin's takeover holds the row.
    let mut holder = db.begin().await.unwrap();
    sqlx::query("UPDATE reports.schedules SET owner_id = $2::uuid WHERE id = $1::uuid")
        .bind(&id)
        .bind(ADMIN_ID)
        .execute(&mut *holder)
        .await
        .unwrap();
    let delete = tokio::spawn({
        let app = app.clone();
        let uri = format!("/report-schedules/{id}");
        async move { api(&app, "manager@example.com", Method::DELETE, &uri, None).await }
    });
    common::wait_for_blocked(&db, 1).await;
    holder.commit().await.unwrap();
    let (status, body) = delete.await.unwrap();
    assert_eq!(status, StatusCode::FORBIDDEN, "{body}");
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM reports.schedules WHERE id = $1::uuid")
        .bind(&id)
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(n, 1);
}

/// The schedule list only names reports the caller may see: a private report scheduled by its
/// author shows no name to a colleague.
#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn schedules_do_not_name_private_reports_of_others(db: PgPool) {
    let app = setup(db.clone()).await;
    let private = saved_report(&app, ADMIN, false).await;
    let s = schedule(&app, custom(&private, "csv")).await;
    assert_eq!(s["report_name"], "Customers");
    let (status, list) = api(
        &app,
        "manager@example.com",
        Method::GET,
        "/report-schedules",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{list}");
    assert_eq!(list[0]["id"], s["id"]);
    assert_eq!(list[0]["report_name"], Value::Null);
    let (_, mine) = api(&app, ADMIN, Method::GET, "/report-schedules", None).await;
    assert_eq!(mine[0]["report_name"], "Customers");
}

/// A run that fails with an unexpected error (here the outbox refuses one address) is recorded and
/// moves to its next time; the schedules due after it are still sent in the same pass.
#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn one_schedule_failing_unexpectedly_does_not_stall_the_others(db: PgPool) {
    let (app, blobs) = common::setup_with_blobs(db.clone()).await;
    let mut broken = helpdesk("volume");
    broken["addresses"] = json!(["boom@example.com"]);
    let broken = schedule(&app, broken).await["id"]
        .as_str()
        .unwrap()
        .to_string();
    let fine = schedule(&app, helpdesk("volume")).await["id"]
        .as_str()
        .unwrap()
        .to_string();
    sqlx::raw_sql(
        "CREATE FUNCTION public.refuse_boom() RETURNS trigger LANGUAGE plpgsql AS $$
         BEGIN
             IF NEW.to_address = 'boom@example.com' THEN RAISE EXCEPTION 'outbox unavailable'; END IF;
             RETURN NEW;
         END $$;
         CREATE TRIGGER refuse_boom BEFORE INSERT ON core.mail_outbox
             FOR EACH ROW EXECUTE FUNCTION public.refuse_boom();",
    )
    .execute(&db)
    .await
    .unwrap();
    // The broken one is due first.
    sqlx::query(
        "UPDATE reports.schedules
         SET next_run_at = now() - CASE WHEN id = $1::uuid THEN interval '2 hours' ELSE interval '1 hour' END",
    )
    .bind(&broken)
    .execute(&db)
    .await
    .unwrap();
    assert_eq!(
        tradocraft_reports::schedule::run_due(&db, &blobs, &docs())
            .await
            .unwrap(),
        2
    );
    let mails = outbox(&db, &blobs).await;
    assert_eq!(mails.len(), 1);
    assert_eq!(mails[0].0, "ops@example.com");
    let state = |id: String| {
        let db = db.clone();
        async move {
            sqlx::query_as::<_, (String, Option<String>, bool)>(
                "SELECT last_status, last_error, next_run_at > now() FROM reports.schedules
                 WHERE id = $1::uuid",
            )
            .bind(id)
            .fetch_one(&db)
            .await
            .unwrap()
        }
    };
    let (status, error, moved) = state(broken).await;
    assert_eq!(status, "failed");
    assert_eq!(
        error.as_deref(),
        Some(tradocraft_reports::schedule::UNEXPECTED_ERROR)
    );
    assert!(moved, "a failed run is not retried every pass");
    let (status, _, moved) = state(fine).await;
    assert_eq!(status, "sent");
    assert!(moved);
}

/// The books of this year and the one before, with a sale of 700 on the last day of the last month.
async fn books(app: &axum::Router) -> chrono::NaiveDate {
    use chrono::Datelike;
    let (status, r) = post(app, ADMIN, "/accounting/setup", json!({})).await;
    assert_eq!(status, StatusCode::OK, "{r}");
    let today = tradocraft_core::today();
    // The setup makes this year.
    let (status, r) = post(
        app,
        ADMIN,
        "/accounting/fiscal-years",
        json!({ "start_date": format!("{}-01-01", today.year() - 1) }),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{r}");
    let id = |list: Value, code: &str| {
        let mut rows = list.as_array().unwrap().iter();
        rows.find(|x| x["code"] == code).unwrap()["id"].clone()
    };
    let (_, accounts) = api(app, ADMIN, Method::GET, "/accounting/accounts", None).await;
    let (_, journals) = api(app, ADMIN, Method::GET, "/accounting/journals", None).await;
    let day = today.with_day(1).unwrap().pred_opt().unwrap();
    let (status, e) = post(
        app,
        ADMIN,
        "/accounting/entries",
        json!({ "journal_id": id(journals, "SAL"), "entry_date": day, "reference": "R", "lines": [
            { "account_id": id(accounts.clone(), "1100"), "debit": "700", "label": "Sale" },
            { "account_id": id(accounts, "4000"), "credit": "700", "label": "Sale" },
        ] }),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{e}");
    let uri = format!("/accounting/entries/{}/post", e["id"].as_str().unwrap());
    let (status, e) = post(app, ADMIN, &uri, json!({})).await;
    assert_eq!(status, StatusCode::OK, "{e}");
    day
}

/// An approved budget of the year of `day`: 1,000 of sales a month.
async fn budget(app: &axum::Router, day: chrono::NaiveDate) {
    let find = |list: Value, key: &str, value: String| {
        let mut rows = list.as_array().unwrap().iter();
        rows.find(|x| x[key] == value).unwrap()["id"].clone()
    };
    let (_, years) = api(app, ADMIN, Method::GET, "/accounting/fiscal-years", None).await;
    let year = find(years, "name", day.format("%Y").to_string());
    let input = json!({ "fiscal_year_id": year, "name": "First" });
    let (status, r) = post(app, ADMIN, "/accounting/budgets", input).await;
    assert_eq!(status, StatusCode::CREATED, "{r}");
    let uri = format!(
        "/accounting/budgets/{}",
        r["budget"]["id"].as_str().unwrap()
    );
    let (_, accounts) = api(app, ADMIN, Method::GET, "/accounting/accounts", None).await;
    let line = json!({ "account_id": find(accounts, "code", "4000".into()),
                       "year_amount": "12000" });
    let (status, r) = post(app, ADMIN, &format!("{uri}/lines"), line).await;
    assert_eq!(status, StatusCode::CREATED, "{r}");
    let (_, read) = api(app, ADMIN, Method::GET, &uri, None).await;
    let version = json!({ "version": read["budget"]["version"] });
    let (status, r) = post(app, ADMIN, &format!("{uri}/approve"), version).await;
    assert_eq!(status, StatusCode::OK, "{r}");
}

fn financial(report: &str, period: &str, format: &str) -> Value {
    json!({ "name": "Month", "source": "financial", "frequency": "monthly", "day_of_month": 5,
        // As the days of `books`.
        "time_zone": "UTC", "format": format, "financial": { "report": report, "period": period },
        "user_ids": [], "addresses": ["boss@example.com"] })
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn financial_reports_are_mailed_over_the_last_periods(db: PgPool) {
    use chrono::Datelike;
    let (app, blobs) = common::setup_with_blobs(db.clone()).await;
    let last = books(&app).await;
    let first = last.with_day(1).unwrap();
    let year = last.with_month(1).unwrap().with_day(1).unwrap();
    let mut body = financial("profit_loss", "last_period", "csv");
    body["financial"]["compare"] = json!("previous_period");
    let s = schedule(&app, body).await;
    assert_eq!(s["financial"]["report"], "profit_loss");
    schedule(&app, financial("balance_sheet", "year_to_date", "xlsx")).await;
    schedule(&app, financial("cash_flow", "year_to_date", "pdf")).await;
    budget(&app, last).await;
    schedule(&app, financial("budget", "last_period", "csv")).await;
    sqlx::query("UPDATE reports.schedules SET next_run_at = now() - interval '1 hour'")
        .execute(&db)
        .await
        .unwrap();
    let runs = tradocraft_reports::schedule::run_due(&db, &blobs, &docs())
        .await
        .unwrap();
    assert_eq!(runs, 4);
    let (_, list) = api(&app, ADMIN, Method::GET, "/report-schedules", None).await;
    for s in list.as_array().unwrap() {
        assert_eq!(s["last_status"], "sent", "{s}");
    }
    let mails = outbox(&db, &blobs).await;
    let of = |name: String| {
        let found = mails.iter().find(|m| m.2 == name);
        found.unwrap_or_else(|| {
            panic!(
                "{name}: {:?}",
                mails.iter().map(|m| &m.2).collect::<Vec<_>>()
            )
        })
    };
    let csv = of(format!("profit-loss-{first}-{last}.csv"));
    assert_eq!(csv.3, "text/csv");
    let text = String::from_utf8(csv.4.clone()).unwrap();
    // In the language of the company, with the month before next to it.
    assert!(text.starts_with("Rekening,Naam,"), "{text}");
    assert!(text.contains(",Omzet,700,0\r\n"), "{text}");
    let budget = String::from_utf8(of(format!("budget-{first}-{last}.csv")).4.clone()).unwrap();
    assert!(
        budget.contains(",Sales of goods,1000,700,-300,70\r\n"),
        "{budget}"
    );
    assert!(of(format!("balance-sheet-{last}.xlsx"))
        .4
        .starts_with(b"PK"));
    assert!(of(format!("cash-flow-{year}-{last}.pdf"))
        .4
        .starts_with(b"%PDF"));
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_financial_schedule_is_checked_and_needs_the_permission(db: PgPool) {
    let (app, blobs) = common::setup_with_blobs(db.clone()).await;
    let with = |report: &str, key: &str, value: Value| {
        let mut b = financial(report, "last_period", "csv");
        b["financial"][key] = value;
        b
    };
    let nil = json!(uuid::Uuid::nil());
    let mut helpdesk_too = financial("vat", "last_period", "csv");
    helpdesk_too["helpdesk"] = helpdesk("volume")["helpdesk"].clone();
    let mut excel = helpdesk("volume");
    excel["format"] = json!("xlsx");
    let mut missing = financial("vat", "last_period", "csv");
    missing["financial"] = json!(null);
    for (what, body, expected) in [
        ("period", financial("vat", "tomorrow", "csv"), 422),
        ("report", financial("forecast", "last_year", "csv"), 422),
        ("no choices", missing, 422),
        ("two sources", helpdesk_too, 422),
        ("helpdesk as Excel", excel, 422),
        ("comparison", with("vat", "compare", json!("periods")), 422),
        (
            "comparison of a budget",
            with("budget", "compare", json!("periods")),
            422,
        ),
        (
            "unknown dimension of a budget",
            with("budget", "dimension_id", nil.clone()),
            404,
        ),
        (
            "comparison",
            with("profit_loss", "compare", json!("budget")),
            422,
        ),
        (
            "dimension",
            with("cash_flow", "dimension_id", nil.clone()),
            422,
        ),
        (
            "unknown dimension",
            with("profit_loss", "dimension_id", nil.clone()),
            404,
        ),
        ("unknown layout", with("profit_loss", "layout_id", nil), 404),
    ] {
        let (status, r) = post(&app, ADMIN, "/report-schedules", body).await;
        assert_eq!(status.as_u16(), expected, "{what}: {r}");
    }
    // A sales manager may mail reports, but not read the books.
    let set_roles = |user: &'static str, role: &'static str| {
        sqlx::query(
            "UPDATE core.user_companies SET roles = ARRAY[$2]
              WHERE user_id = (SELECT id FROM core.users WHERE email = $1)",
        )
        .bind(user)
        .bind(role)
        .execute(&db)
    };
    set_roles(SUPPORT, "sales_manager").await.unwrap();
    let body = financial("vat", "last_period", "csv");
    let (status, _) = post(&app, SUPPORT, "/report-schedules", body.clone()).await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    // Without fiscal periods there is nothing to send, and the schedule says so.
    let s = schedule(&app, body).await;
    let id = s["id"].as_str().unwrap();
    let uri = format!("/report-schedules/{id}/send");
    let (status, r) = post(&app, ADMIN, &uri, json!({})).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{r}");
    // An owner who may not read the books any more sends nothing.
    books(&app).await;
    set_roles(ADMIN, "sales_manager").await.unwrap();
    sqlx::query("UPDATE reports.schedules SET next_run_at = now() - interval '1 hour'")
        .execute(&db)
        .await
        .unwrap();
    tradocraft_reports::schedule::run_due(&db, &blobs, &docs())
        .await
        .unwrap();
    let status: String = sqlx::query_scalar("SELECT last_status FROM reports.schedules")
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(status, "failed");
    assert!(outbox(&db, &blobs).await.is_empty());
}
