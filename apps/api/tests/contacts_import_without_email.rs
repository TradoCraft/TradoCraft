//! Contact persons without an e-mail address (ADR 0121): a run that matches on the external id
//! identifies such a person by the reference they have in the other system.

mod common;

use axum::http::{Method, StatusCode};
use common::{call, raw, setup, Who};
use serde_json::{json, Value};
use sqlx::PgPool;
use uuid::Uuid;

const ADMIN: &str = "admin@example.com";

async fn upload(app: &axum::Router, body: &str) -> String {
    let (status, _, body) = raw(
        app,
        Who::Staff(ADMIN),
        Method::POST,
        "/api/v1/imports/files?filename=f.csv",
        Some(("application/octet-stream", body.as_bytes().to_vec())),
    )
    .await;
    let f: Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(status, StatusCode::CREATED, "{f}");
    f["id"].as_str().unwrap().to_string()
}

/// Starts a job of `entity`; returns the status and body.
async fn start(
    app: &axum::Router,
    entity: &str,
    csv: &str,
    columns: Value,
    match_on: &str,
    on_duplicate: &str,
    dry_run: bool,
) -> (StatusCode, Value) {
    let file = upload(app, csv).await;
    call(
        app,
        ADMIN,
        Method::POST,
        "/api/v1/imports/jobs",
        Some(json!({
            "file_id": file, "entity": entity, "columns": columns, "dry_run": dry_run,
            "match_on": match_on, "on_duplicate": on_duplicate,
        })),
    )
    .await
}

/// Runs `csv` as contacts and expects a finished job.
async fn run_with(
    app: &axum::Router,
    csv: &str,
    columns: Value,
    match_on: &str,
    on_duplicate: &str,
    dry_run: bool,
) -> Value {
    let (status, job) = start(
        app,
        "contacts",
        csv,
        columns,
        match_on,
        on_duplicate,
        dry_run,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{job}");
    assert_eq!(job["status"], "done", "{job}");
    job
}

async fn run(app: &axum::Router, csv: &str, dry_run: bool) -> Value {
    run_with(app, csv, mapping(), "external_id", "error", dry_run).await
}

/// A contact file of the other system: its id in `Id`, the source as a fixed value; the e-mail
/// column is not mapped.
fn mapping() -> Value {
    json!([
        {"column": "Id", "field": "external_id"},
        {"value": "legacy", "field": "external_source"},
        {"column": "Customer", "field": "customer_code"},
        {"column": "First", "field": "first_name"},
        {"column": "Last", "field": "last_name"},
        {"column": "Phone", "field": "phone"},
        {"column": "Mobile", "field": "mobile"},
    ])
}

fn mapping_with_email() -> Value {
    let mut columns = mapping();
    columns
        .as_array_mut()
        .unwrap()
        .push(json!({"column": "Mail", "field": "email"}));
    columns
}

fn counts(job: &Value) -> (i64, i64, i64) {
    (
        job["created"].as_i64().unwrap(),
        job["updated"].as_i64().unwrap(),
        job["unchanged"].as_i64().unwrap(),
    )
}

fn has_error(job: &Value, row: i64, column: &str, part: &str) -> bool {
    job["errors"].as_array().unwrap().iter().any(|e| {
        e["row"].as_i64() == Some(row)
            && e["column"].as_str().unwrap_or("") == column
            && e["message"].as_str().unwrap().contains(part)
    })
}

async fn contact_count(db: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM crm.contacts")
        .fetch_one(db)
        .await
        .unwrap()
}

/// The contact the reference `legacy`/`id` names.
async fn by_ref(db: &PgPool, id: &str) -> Option<Uuid> {
    sqlx::query_scalar(
        "SELECT record_id FROM core.external_refs
         WHERE entity = 'contacts' AND source = 'legacy' AND external_id = $1",
    )
    .bind(id)
    .fetch_optional(db)
    .await
    .unwrap()
}

async fn last_name(db: &PgPool, id: Uuid) -> String {
    sqlx::query_scalar("SELECT last_name FROM crm.contacts WHERE id = $1")
        .bind(id)
        .fetch_one(db)
        .await
        .unwrap()
}

async fn emails(db: &PgPool, id: Uuid) -> Vec<(String, bool)> {
    sqlx::query_as(
        "SELECT email, is_primary FROM crm.contact_emails WHERE contact_id = $1 ORDER BY email",
    )
    .bind(id)
    .fetch_all(db)
    .await
    .unwrap()
}

async fn phones(db: &PgPool, id: Uuid) -> Vec<(String, String)> {
    sqlx::query_as(
        "SELECT label, number FROM crm.contact_phones WHERE contact_id = $1 ORDER BY label",
    )
    .bind(id)
    .fetch_all(db)
    .await
    .unwrap()
}

fn pair(a: &str, b: &str) -> (String, String) {
    (a.to_string(), b.to_string())
}

async fn export(app: &axum::Router) -> String {
    let (status, _, body) = raw(
        app,
        Who::Staff(ADMIN),
        Method::GET,
        "/api/v1/imports/entities/contacts/export",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    String::from_utf8(body).unwrap()
}

const FILE: &str = "Id,Customer,First,Last,Phone,Mobile\n\
    P-1,C0001,Ann,Janssens,+32 2 555 01 01,+32 470 11 22 33\n\
    P-2,C0001,Bob,Peeters,,+32 470 44 55 66\n";

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn keyless_contacts_are_created_found_again_and_kept_apart(db: PgPool) {
    let app = setup(db.clone()).await;
    let before = contact_count(&db).await;

    // A check reports the counts and writes nothing.
    let dry = run(&app, FILE, true).await;
    assert_eq!(counts(&dry), (2, 0, 0), "{dry}");
    assert_eq!(contact_count(&db).await, before);
    assert!(by_ref(&db, "P-1").await.is_none());

    // Two rows without an e-mail address are two people.
    let job = run(&app, FILE, false).await;
    assert_eq!(counts(&job), (2, 0, 0), "{job}");
    assert_eq!(contact_count(&db).await, before + 2);
    let ann = by_ref(&db, "P-1").await.unwrap();
    let bob = by_ref(&db, "P-2").await.unwrap();
    assert_ne!(ann, bob);
    // A worker crash after commit must leave no running job to replay. PostgreSQL's
    // xmin identifies the transaction that wrote each visible row version.
    let atomic: bool = sqlx::query_scalar(
        "SELECT j.xmin = c.xmin FROM core.import_jobs j CROSS JOIN crm.contacts c
         WHERE j.id = $1 AND c.id = $2 AND j.status = 'done'",
    )
    .bind(Uuid::parse_str(job["id"].as_str().unwrap()).unwrap())
    .bind(ann)
    .fetch_one(&db)
    .await
    .unwrap();
    assert!(atomic, "contact and job result must commit together");
    assert!(emails(&db, ann).await.is_empty());
    assert_eq!(
        phones(&db, ann).await,
        [
            pair("mobile", "+32 470 11 22 33"),
            pair("work", "+32 2 555 01 01")
        ]
    );
    assert_eq!(phones(&db, bob).await, [pair("mobile", "+32 470 44 55 66")]);
    // The audit event has no e-mail address to record.
    let data: Value = sqlx::query_scalar(
        "SELECT data FROM audit.events WHERE entity = 'contact' AND entity_id = $1
         AND action = 'created'",
    )
    .bind(ann)
    .fetch_one(&db)
    .await
    .unwrap();
    assert!(data.get("email").is_none(), "{data}");

    // The same file again changes nothing.
    let again = run(&app, FILE, false).await;
    assert_eq!(counts(&again), (0, 0, 2), "{again}");
    assert_eq!(contact_count(&db).await, before + 2);

    // A changed name and number update the contact the reference names.
    let changed = "Id,Customer,First,Last,Phone,Mobile\n\
        P-1,C0001,Ann,Janssens-Wuyts,+32 2 555 01 01,+32 470 99 99 99\n";
    let dry = run(&app, changed, true).await;
    assert_eq!(counts(&dry), (0, 1, 0), "{dry}");
    let job = run(&app, changed, false).await;
    assert_eq!(counts(&job), (0, 1, 0), "{job}");
    assert_eq!(contact_count(&db).await, before + 2);
    assert_eq!(by_ref(&db, "P-1").await, Some(ann));
    assert_eq!(last_name(&db, ann).await, "Janssens-Wuyts");
    assert_eq!(
        phones(&db, ann).await,
        [
            pair("mobile", "+32 470 99 99 99"),
            pair("work", "+32 2 555 01 01")
        ]
    );
    // An empty cell clears the number, like every other optional column.
    let cleared = "Id,Customer,First,Last,Phone,Mobile\n\
        P-1,C0001,Ann,Janssens-Wuyts,+32 2 555 01 01,\n";
    run(&app, cleared, false).await;
    assert_eq!(phones(&db, ann).await, [pair("work", "+32 2 555 01 01")]);
}

const TWICE: &str = "Id,Customer,First,Last,Phone,Mobile\n\
    P-1,C0001,Ann,First,,\n\
    P-2,C0001,Bob,Other,,\n\
    P-1,C0001,Ann,Last,,\n";

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_same_reference_twice_is_an_error_by_default(db: PgPool) {
    let app = setup(db.clone()).await;
    let before = contact_count(&db).await;
    let job = run_with(&app, TWICE, mapping(), "external_id", "error", false).await;
    assert!(has_error(&job, 4, "external_id", "appears twice"), "{job}");
    assert_eq!(contact_count(&db).await, before);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_same_reference_twice_keeps_the_first_row(db: PgPool) {
    let app = setup(db.clone()).await;
    let before = contact_count(&db).await;
    let job = run_with(&app, TWICE, mapping(), "external_id", "first", false).await;
    assert_eq!(counts(&job), (2, 0, 0), "{job}");
    assert_eq!(job["skipped"], 1, "{job}");
    assert_eq!(contact_count(&db).await, before + 2);
    assert_eq!(
        last_name(&db, by_ref(&db, "P-1").await.unwrap()).await,
        "First"
    );
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_same_reference_twice_keeps_the_last_row(db: PgPool) {
    let app = setup(db.clone()).await;
    let before = contact_count(&db).await;
    let job = run_with(&app, TWICE, mapping(), "external_id", "last", false).await;
    assert_eq!(counts(&job), (2, 0, 0), "{job}");
    assert_eq!(contact_count(&db).await, before + 2);
    assert_eq!(
        last_name(&db, by_ref(&db, "P-1").await.unwrap()).await,
        "Last"
    );
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_row_without_key_or_reference_keeps_the_key_error(db: PgPool) {
    let app = setup(db.clone()).await;
    // With the e-mail column mapped, a row that has neither e-mail nor id is refused.
    let csv = "Id,Customer,First,Last,Phone,Mobile,Mail\n\
        P-1,C0001,Ann,Janssens,,,\n\
        ,C0001,Bob,Peeters,,,\n\
        ,C0001,Cy,Claes,,,cy@example.com\n";
    let job = run_with(
        &app,
        csv,
        mapping_with_email(),
        "external_id",
        "error",
        false,
    )
    .await;
    assert!(
        has_error(
            &job,
            3,
            "email",
            "email is required unless the row is matched on an external id"
        ),
        "{job}"
    );
    assert_eq!(job["errors"].as_array().unwrap().len(), 1, "{job}");
    assert!(by_ref(&db, "P-1").await.is_none(), "nothing is written");

    // Matched on the key, an empty e-mail stays an error (and without the column it is a header
    // error), also when the row has an id.
    let job = run_with(&app, csv, mapping_with_email(), "key", "error", true).await;
    assert!(has_error(&job, 2, "email", "is required"), "{job}");
    assert!(has_error(&job, 3, "email", "is required"), "{job}");
    let (status, job) = start(&app, "contacts", FILE, mapping(), "key", "error", true).await;
    assert_eq!(status, StatusCode::OK, "{job}");
    assert!(
        has_error(&job, 1, "email", "required field is not mapped"),
        "{job}"
    );
    // Without any id there is nothing to identify the row by.
    let no_id = json!([
        {"column": "Customer", "field": "customer_code"},
        {"column": "Last", "field": "last_name"},
    ]);
    let (status, body) = start(
        &app,
        "contacts",
        "Customer,Last\nC0001,Janssens\n",
        no_id,
        "external_id",
        "error",
        true,
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn an_e_mail_arriving_later_is_added_and_never_removed(db: PgPool) {
    let app = setup(db.clone()).await;
    run(&app, FILE, false).await;
    let ann = by_ref(&db, "P-1").await.unwrap();
    let bob = by_ref(&db, "P-2").await.unwrap();

    let csv = "Id,Customer,First,Last,Phone,Mobile,Mail\n\
        P-1,C0001,Ann,Janssens,+32 2 555 01 01,+32 470 11 22 33,Ann@Example.com\n\
        P-2,C0001,Bob,Peeters,,+32 470 44 55 66,\n";
    let dry = run_with(
        &app,
        csv,
        mapping_with_email(),
        "external_id",
        "error",
        true,
    )
    .await;
    assert_eq!(counts(&dry), (0, 1, 1), "{dry}");
    assert!(emails(&db, ann).await.is_empty());
    let job = run_with(
        &app,
        csv,
        mapping_with_email(),
        "external_id",
        "error",
        false,
    )
    .await;
    assert_eq!(counts(&job), (0, 1, 1), "{job}");
    assert_eq!(
        emails(&db, ann).await,
        [("ann@example.com".to_string(), true)]
    );
    // Still the same contact, and the other person has none.
    assert_eq!(by_ref(&db, "P-1").await, Some(ann));
    assert!(emails(&db, bob).await.is_empty());

    // An empty cell, or another address in the file, never removes the one the contact has.
    let csv = "Id,Customer,First,Last,Phone,Mobile,Mail\n\
        P-1,C0001,Ann,Janssens,+32 2 555 01 01,+32 470 11 22 33,\n";
    let job = run_with(
        &app,
        csv,
        mapping_with_email(),
        "external_id",
        "error",
        false,
    )
    .await;
    assert_eq!(counts(&job), (0, 0, 1), "{job}");
    let csv = "Id,Customer,First,Last,Phone,Mobile,Mail\n\
        P-1,C0001,Ann,Janssens,+32 2 555 01 01,+32 470 11 22 33,other@example.com\n";
    let job = run_with(
        &app,
        csv,
        mapping_with_email(),
        "external_id",
        "error",
        false,
    )
    .await;
    assert_eq!(counts(&job), (0, 0, 1), "{job}");
    assert_eq!(
        emails(&db, ann).await,
        [("ann@example.com".to_string(), true)]
    );

    // An address that belongs to another contact is an error of the row.
    let csv = "Id,Customer,First,Last,Phone,Mobile,Mail\n\
        P-2,C0001,Bob,Peeters,,+32 470 44 55 66,ANN@example.com\n";
    let job = run_with(
        &app,
        csv,
        mapping_with_email(),
        "external_id",
        "error",
        false,
    )
    .await;
    assert!(
        has_error(&job, 2, "email", "ann@example.com already belongs to"),
        "{job}"
    );
    assert!(emails(&db, bob).await.is_empty());
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_file_may_mix_rows_with_and_without_an_e_mail(db: PgPool) {
    let app = setup(db.clone()).await;
    let csv = "Id,Customer,First,Last,Phone,Mobile,Mail\n\
        P-1,C0001,Ann,Janssens,,,ann@example.com\n\
        P-2,C0001,Bob,Peeters,,+32 470 44 55 66,\n\
        P-3,C0001,Cy,Claes,,,\n";
    let job = run_with(
        &app,
        csv,
        mapping_with_email(),
        "external_id",
        "error",
        false,
    )
    .await;
    assert_eq!(counts(&job), (3, 0, 0), "{job}");
    let ann = by_ref(&db, "P-1").await.unwrap();
    assert_eq!(
        emails(&db, ann).await,
        [("ann@example.com".to_string(), true)]
    );
    assert!(emails(&db, by_ref(&db, "P-2").await.unwrap())
        .await
        .is_empty());
    assert!(emails(&db, by_ref(&db, "P-3").await.unwrap())
        .await
        .is_empty());
    let again = run_with(
        &app,
        csv,
        mapping_with_email(),
        "external_id",
        "error",
        false,
    )
    .await;
    assert_eq!(counts(&again), (0, 0, 3), "{again}");

    // The same address on a row of another reference is the existing conflict: the e-mail names
    // the contact that has it, which is not the one the reference names.
    let csv = "Id,Customer,First,Last,Phone,Mobile,Mail\n\
        P-9,C0001,Dee,Dupont,,,ann@example.com\n";
    let job = run_with(
        &app,
        csv,
        mapping_with_email(),
        "external_id",
        "error",
        false,
    )
    .await;
    assert_eq!(counts(&job), (0, 1, 0), "{job}");
    assert_eq!(by_ref(&db, "P-9").await, Some(ann));
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_export_has_keyless_contacts_and_the_mobile_column(db: PgPool) {
    let app = setup(db.clone()).await;
    run(&app, FILE, false).await;
    let csv = export(&app).await;
    let header = csv.lines().next().unwrap();
    assert!(
        header.starts_with(
            "email,customer_code,first_name,last_name,job_title,title,address_form,language,phone,mobile,notes,active"
        ),
        "{header}"
    );
    let ann = csv.lines().find(|l| l.contains("Janssens")).unwrap();
    assert!(ann.starts_with(",C0001,Ann,Janssens,"), "{ann}");
    assert!(ann.contains("+32 470 11 22 33"), "{ann}");
    assert!(csv.contains("Peeters"));

    // Re-importing the export matches on the e-mail, which these rows lack: the error says what
    // to do.
    let job = run_with(&app, &csv, Value::Null, "key", "error", true).await;
    // (Other contacts without an address, the seeded ones, are in the export as well.)
    assert!(job["error_count"].as_i64().unwrap() >= 2, "{job}");
    assert!(
        job["errors"].as_array().unwrap().iter().all(
            |e| e["message"] == "email is required unless the row is matched on an external id"
        ),
        "{job}"
    );
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn custom_fields_work_on_a_keyless_contact(db: PgPool) {
    let app = setup(db.clone()).await;
    let (status, def) = call(
        &app,
        ADMIN,
        Method::POST,
        "/api/v1/custom-field-definitions",
        Some(json!({"entity": "contact", "key": "badge", "kind": "text",
                    "labels": {"en": "Badge"}})),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{def}");
    let mut columns = mapping();
    columns
        .as_array_mut()
        .unwrap()
        .push(json!({"column": "Badge", "field": "cf_badge"}));
    let csv = "Id,Customer,First,Last,Phone,Mobile,Badge\nP-1,C0001,Ann,Janssens,,,B-1\n";
    let job = run_with(&app, csv, columns.clone(), "external_id", "error", false).await;
    assert_eq!(counts(&job), (1, 0, 0), "{job}");
    let ann = by_ref(&db, "P-1").await.unwrap();
    let values: Value = sqlx::query_scalar(
        "SELECT \"values\" FROM core.custom_field_values WHERE entity = 'contact' AND record_id = $1",
    )
    .bind(ann)
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(values, json!({"badge": "B-1"}));
    // Only the custom value differs: still the same contact.
    let csv = "Id,Customer,First,Last,Phone,Mobile,Badge\nP-1,C0001,Ann,Janssens,,,B-2\n";
    let job = run_with(&app, csv, columns, "external_id", "error", false).await;
    assert_eq!(counts(&job), (0, 1, 0), "{job}");
    assert!(export(&app).await.contains("B-2"));
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn other_entities_still_require_their_key(db: PgPool) {
    let app = setup(db.clone()).await;
    let columns = json!([
        {"column": "Id", "field": "external_id"},
        {"value": "legacy", "field": "external_source"},
        {"column": "Name", "field": "name"},
    ]);
    let (status, job) = start(
        &app,
        "customers",
        "Id,Name\nX-1,Nobody\n",
        columns,
        "external_id",
        "error",
        true,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{job}");
    assert!(
        has_error(&job, 1, "code", "required field is not mapped"),
        "{job}"
    );
    let (status, list) = call(&app, ADMIN, Method::GET, "/api/v1/imports/entities", None).await;
    assert_eq!(status, StatusCode::OK, "{list}");
    for entity in list.as_array().unwrap() {
        assert_eq!(
            entity["key_optional_with_external_id"],
            json!(entity["key"] == "contacts"),
            "{entity}"
        );
    }
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn two_references_cannot_claim_the_same_new_email(db: PgPool) {
    let app = setup(db.clone()).await;
    run(&app, FILE, false).await;
    let csv = "Id,Customer,First,Last,Phone,Mobile,Mail\n\
        P-1,C0001,Ann,Janssens,,,Shared@example.com\n\
        P-2,C0001,Bob,Peeters,,,shared@example.com\n";
    for dry_run in [true, false] {
        let job = run_with(
            &app,
            csv,
            mapping_with_email(),
            "external_id",
            "error",
            dry_run,
        )
        .await;
        assert!(has_error(&job, 3, "email", "appears twice"), "{job}");
        for reference in ["P-1", "P-2"] {
            let id = by_ref(&db, reference).await.unwrap();
            assert!(emails(&db, id).await.is_empty());
        }
    }
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn mobile_errors_point_to_the_mobile_column(db: PgPool) {
    let app = setup(db).await;
    let csv = "Id,Customer,First,Last,Phone,Mobile\n\
        P-1,C0001,Ann,Janssens,,invalid\n\
        P-2,C0001,Bob,Peeters,+32 470 44 55 66,+32470445566\n";
    let job = run(&app, csv, true).await;
    assert!(has_error(&job, 2, "mobile", "not recognised"), "{job}");
    assert!(has_error(&job, 3, "mobile", "duplicates"), "{job}");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn lookup_never_copies_an_internal_contact_key_into_a_cell(db: PgPool) {
    let app = setup(db).await;
    let created = run(&app, FILE, false).await;
    assert_eq!(counts(&created), (2, 0, 0));
    let mut columns = mapping();
    columns.as_array_mut().unwrap().push(json!({
        "column": "Friend", "field": "notes",
        "lookup": {"entity":"contacts","source":"legacy"}
    }));
    let csv = "Id,Customer,First,Last,Phone,Mobile,Friend\nP-2,C0001,Bob,Peeters,,,P-1\n";
    for dry in [true, false] {
        let job = run_with(&app, csv, columns.clone(), "external_id", "error", dry).await;
        assert!(has_error(&job, 2, "Friend", "P-1"), "{job}");
        assert_eq!(counts(&job), (0, 0, 0));
    }
}
