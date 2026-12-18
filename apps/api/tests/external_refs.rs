//! External references (ADR 0103): an import stores the ids records had in another system, finds
//! records again by them, and the record screens list and remove them.

mod common;

use axum::http::{Method, StatusCode};
use common::{call, raw, setup, Who};
use serde_json::{json, Value};
use sqlx::PgPool;
use uuid::Uuid;

const ADMIN: &str = "admin@example.com";
const VIEWER: &str = "viewer@example.com";
const TECHNICIAN: &str = "technician@example.com";
const COMPANY: &str = "00000000-0000-7000-8000-000000000001";
const OTHER_COMPANY: &str = "00000000-0000-7000-8000-0000000fff01";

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

/// Starts a job of `entity` for `csv` with `columns` and `match_on`; returns the status and body.
async fn start(
    app: &axum::Router,
    entity: &str,
    csv: &str,
    columns: Value,
    match_on: &str,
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
            "match_on": match_on,
        })),
    )
    .await
}

/// Runs `csv` as products and expects a finished job.
async fn run(app: &axum::Router, csv: &str, match_on: &str, dry_run: bool) -> Value {
    let (status, job) = start(app, "products", csv, product_mapping(), match_on, dry_run).await;
    assert_eq!(status, StatusCode::OK, "{job}");
    assert_eq!(job["status"], "done", "{job}");
    job
}

/// The products file of the other system: its id in `Old id`, the source as a fixed value.
fn product_mapping() -> Value {
    json!([
        {"column": "Article", "field": "code"},
        {"column": "Name", "field": "name"},
        {"column": "VAT", "field": "vat_rate"},
        {"column": "Old id", "field": "external_id"},
        {"value": "legacy", "field": "external_source"}
    ])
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

async fn product(db: &PgPool, code: &str) -> Option<(Uuid, String)> {
    sqlx::query_as("SELECT id, name FROM products.products WHERE code = $1")
        .bind(code)
        .fetch_optional(db)
        .await
        .unwrap()
}

async fn product_id(db: &PgPool, code: &str) -> Uuid {
    product(db, code).await.unwrap().0
}

/// `(source, external_id)` of the references of a record, as the API lists them.
async fn refs(app: &axum::Router, user: &str, entity: &str, id: Uuid) -> Vec<(String, String)> {
    let (status, list) = call(
        app,
        user,
        Method::GET,
        &format!("/api/v1/external-refs?entity={entity}&record_id={id}"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{list}");
    list.as_array()
        .unwrap()
        .iter()
        .map(|r| {
            assert_eq!(r["entity"], entity);
            assert_eq!(r["record_id"], id.to_string());
            (
                r["source"].as_str().unwrap().to_string(),
                r["external_id"].as_str().unwrap().to_string(),
            )
        })
        .collect()
}

fn pair(source: &str, id: &str) -> (String, String) {
    (source.to_string(), id.to_string())
}

async fn audit_count(db: &PgPool, action: &str) -> i64 {
    sqlx::query_scalar(
        "SELECT count(*) FROM audit.events WHERE entity = 'external_ref' AND action = $1",
    )
    .bind(action)
    .fetch_one(db)
    .await
    .unwrap()
}

const FIRST: &str = "Article,Name,VAT,Old id\n\
    NEW-1,New product,21,X-1\n\
    UNIT-100,Process unit 100 renamed,21,X-2\n\
    PUMP-05,Pump 0.5 kW,21,X-3\n\
    BOLT-M8,Bolt M8x30,21,\n";

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn references_are_stored_on_create_update_and_unchanged_rows(db: PgPool) {
    let app = setup(db.clone()).await;
    // A check stores nothing.
    let dry = run(&app, FIRST, "key", true).await;
    assert_eq!(counts(&dry), (1, 1, 2));
    assert!(product(&db, "NEW-1").await.is_none());
    assert_eq!(audit_count(&db, "created").await, 0);

    let job = run(&app, FIRST, "key", false).await;
    assert_eq!(counts(&job), (1, 1, 2));
    assert_eq!(job["match_on"], "key");
    let new = product_id(&db, "NEW-1").await;
    let unit = product_id(&db, "UNIT-100").await;
    let pump = product_id(&db, "PUMP-05").await;
    let bolt = product_id(&db, "BOLT-M8").await;
    assert_eq!(
        refs(&app, ADMIN, "products", new).await,
        [pair("legacy", "X-1")]
    );
    assert_eq!(
        refs(&app, ADMIN, "products", unit).await,
        [pair("legacy", "X-2")]
    );
    // An unchanged record gets its reference all the same; a row without an id gets none.
    assert_eq!(
        refs(&app, ADMIN, "products", pump).await,
        [pair("legacy", "X-3")]
    );
    assert!(refs(&app, ADMIN, "products", bolt).await.is_empty());
    assert_eq!(audit_count(&db, "created").await, 3);
    let (data,): (Value,) = sqlx::query_as(
        "SELECT data FROM audit.events WHERE entity = 'external_ref' AND data->>'external_id' = 'X-1'",
    )
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(data["entity"], "products");
    assert_eq!(data["record_id"], new.to_string());
    assert_eq!(data["external_source"], "legacy");
    assert_eq!(data["source"], "csv_import");
    assert_eq!(data["import_job"], job["id"]);

    // The same file again: every reference is known and names its row's record.
    let again = run(&app, FIRST, "key", false).await;
    assert_eq!(counts(&again), (0, 0, 4));
    assert_eq!(audit_count(&db, "created").await, 3);

    // One record may hold several ids, also of several sources.
    let more = "Article,Name,VAT,Old id\nUNIT-100,Process unit 100 renamed,21,X-2B\n";
    run(&app, more, "key", false).await;
    assert_eq!(
        refs(&app, ADMIN, "products", unit).await,
        [pair("legacy", "X-2"), pair("legacy", "X-2B")]
    );
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn an_id_that_names_another_record_is_an_error_of_the_row(db: PgPool) {
    let app = setup(db.clone()).await;
    run(&app, FIRST, "key", false).await;
    // X-1 belongs to NEW-1: neither another existing product nor a new one may take it.
    let csv = "Article,Name,VAT,Old id\n\
        UNIT-200,Process unit 200,21,X-1\n\
        NEW-2,Another new one,21,X-2\n";
    for dry_run in [true, false] {
        let job = run(&app, csv, "key", dry_run).await;
        assert!(
            has_error(
                &job,
                2,
                "external_id",
                "already belongs to another product (NEW-1)"
            ),
            "{job}"
        );
        assert!(
            has_error(
                &job,
                3,
                "external_id",
                "already belongs to another product (UNIT-100)"
            ),
            "{job}"
        );
        assert_eq!(counts(&job), (0, 0, 0));
    }
    assert!(product(&db, "NEW-2").await.is_none());
    let unit_200 = product_id(&db, "UNIT-200").await;
    assert!(refs(&app, ADMIN, "products", unit_200).await.is_empty());

    // An id twice in one file, and an id without a source.
    let twice = "Article,Name,VAT,Old id\nNEW-3,A,21,X-9\nNEW-4,B,21,X-9\n";
    let job = run(&app, twice, "key", true).await;
    assert!(
        has_error(&job, 3, "external_id", "appears twice (first on line 2)"),
        "{job}"
    );
    let columns = json!([
        {"column": "Article", "field": "code"},
        {"column": "Name", "field": "name"},
        {"column": "VAT", "field": "vat_rate"},
        {"column": "Old id", "field": "external_id"},
        {"column": "System", "field": "external_source"}
    ]);
    let csv = "Article,Name,VAT,Old id,System\nNEW-5,A,21,X-5, \nNEW-6,B,21,X-6,legacy\n";
    let (status, job) = start(&app, "products", csv, columns, "key", true).await;
    assert_eq!(status, StatusCode::OK, "{job}");
    assert!(
        has_error(&job, 2, "external_source", "is required"),
        "{job}"
    );
    assert_eq!(job["error_count"], 1, "{job}");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn matching_on_external_ids_updates_the_record_the_id_names(db: PgPool) {
    let app = setup(db.clone()).await;
    run(&app, FIRST, "key", false).await;
    let unit = product_id(&db, "UNIT-100").await;
    // The other system knows UNIT-100 as X-2 under another code. HOSE-25 has no known id yet and
    // is found by its code; CTRL-01 has no id at all.
    let csv = "Article,Name,VAT,Old id\n\
        OLD-100,Unit from the old system,21,X-2\n\
        HOSE-25,Hose from the old system,21,X-7\n\
        CTRL-01,Controller from the old system,21,\n";
    let dry = run(&app, csv, "external_id", true).await;
    assert_eq!(counts(&dry), (0, 3, 0), "{dry}");
    let job = run(&app, csv, "external_id", false).await;
    assert_eq!(counts(&job), (0, 3, 0), "{job}");
    assert_eq!(job["match_on"], "external_id");
    // The record keeps its own code; the code in the file is not written.
    assert_eq!(
        product(&db, "UNIT-100").await,
        Some((unit, "Unit from the old system".to_string()))
    );
    assert!(product(&db, "OLD-100").await.is_none());
    // The fallback to the key attached the new id.
    let hose = product_id(&db, "HOSE-25").await;
    assert_eq!(
        product(&db, "HOSE-25").await.unwrap().1,
        "Hose from the old system"
    );
    assert_eq!(
        refs(&app, ADMIN, "products", hose).await,
        [pair("legacy", "X-7")]
    );
    assert_eq!(
        product(&db, "CTRL-01").await.unwrap().1,
        "Controller from the old system"
    );

    // Matching on the key, the same row is a new product whose id belongs to UNIT-100.
    let job = run(&app, csv, "key", true).await;
    assert!(
        has_error(
            &job,
            2,
            "external_id",
            "already belongs to another product (UNIT-100)"
        ),
        "{job}"
    );

    // A row found by its id and another row with the record's own code name one record.
    let both = "Article,Name,VAT,Old id\nOLD-100,A,21,X-2\nUNIT-100,B,21,\n";
    let job = run(&app, both, "external_id", true).await;
    assert!(
        has_error(&job, 3, "code", "appears twice (first on line 2)"),
        "{job}"
    );
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn contact_reference_updates_contact_without_primary_email(db: PgPool) {
    let app = setup(db.clone()).await;
    let columns = json!([
        {"column": "Email", "field": "email"},
        {"column": "Customer", "field": "customer_code"},
        {"column": "Name", "field": "last_name"},
        {"column": "Old id", "field": "external_id"},
        {"value": "legacy", "field": "external_source"}
    ]);
    let (status, job) = start(
        &app,
        "contacts",
        "Email,Customer,Name,Old id\noriginal-i1@example.com,C0001,Original,I1-1\n",
        columns.clone(),
        "key",
        false,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{job}");
    assert_eq!(counts(&job), (1, 0, 0), "{job}");

    let (reference_id, contact_id): (Uuid, Uuid) = sqlx::query_as(
        "SELECT id, record_id FROM core.external_refs
         WHERE entity = 'contacts' AND source = 'legacy' AND external_id = 'I1-1'",
    )
    .fetch_one(&db)
    .await
    .unwrap();
    sqlx::query("DELETE FROM crm.contact_emails WHERE contact_id = $1")
        .bind(contact_id)
        .execute(&db)
        .await
        .unwrap();

    let csv = "Email,Customer,Name,Old id\nreplacement-i1@example.com,C0001,Updated,I1-1\n";
    for dry_run in [true, false] {
        let (status, job) = start(
            &app,
            "contacts",
            csv,
            columns.clone(),
            "external_id",
            dry_run,
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{job}");
        assert_eq!(counts(&job), (0, 1, 0), "{job}");
        assert_eq!(job["error_count"], 0, "{job}");
        let (last_name, email_count): (String, i64) = sqlx::query_as(
            "SELECT last_name, (SELECT count(*) FROM crm.contact_emails WHERE contact_id = c.id)
             FROM crm.contacts c WHERE id = $1",
        )
        .bind(contact_id)
        .fetch_one(&db)
        .await
        .unwrap();
        assert_eq!(last_name, if dry_run { "Original" } else { "Updated" });
        // A contact without an address takes the one of the file (ADR 0121).
        assert_eq!(email_count, if dry_run { 0 } else { 1 });
    }
    let email: String =
        sqlx::query_scalar("SELECT email FROM crm.contact_emails WHERE contact_id = $1")
            .bind(contact_id)
            .fetch_one(&db)
            .await
            .unwrap();
    assert_eq!(email, "replacement-i1@example.com");
    let reference: (Uuid, Uuid) = sqlx::query_as(
        "SELECT id, record_id FROM core.external_refs
         WHERE entity = 'contacts' AND source = 'legacy' AND external_id = 'I1-1'",
    )
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(reference, (reference_id, contact_id));
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn conditions_and_the_duplicate_rule_apply_before_rows_are_matched_on_their_ids(db: PgPool) {
    let app = setup(db.clone()).await;
    run(&app, FIRST, "key", false).await;
    let unit = product_id(&db, "UNIT-100").await;
    // UNIT-100 is X-2 in the other system. Line 2 and 3 share the code OLD-100 (the last one is
    // used); the archived rows are skipped, so X-2 on line 5 is not a second use of the id.
    let csv = "Article,Name,VAT,Old id,Status\n\
        OLD-100,Unit first version,21,X-2,active\n\
        OLD-100,Unit from the old system,21,X-2,active\n\
        OLD-200,Archived product,21,X-9,archived\n\
        OLD-300,Archived copy of the unit,21,X-2,archived\n";
    let job = |filters: Value, on_duplicate: &str, dry_run: bool| {
        let app = app.clone();
        let on_duplicate = on_duplicate.to_string();
        async move {
            let file = upload(&app, csv).await;
            let (status, job) = call(
                &app,
                ADMIN,
                Method::POST,
                "/api/v1/imports/jobs",
                Some(json!({
                    "file_id": file, "entity": "products", "columns": product_mapping(),
                    "dry_run": dry_run, "match_on": "external_id", "filters": filters,
                    "on_duplicate": on_duplicate,
                })),
            )
            .await;
            assert_eq!(status, StatusCode::OK, "{job}");
            assert_eq!(job["status"], "done", "{job}");
            job
        }
    };
    let archived = json!([{"column": "Status", "op": "equals", "value": "archived"}]);

    // Without the conditions the archived copy names X-2 a second time.
    let unfiltered = job(json!([]), "last", true).await;
    assert!(
        has_error(&unfiltered, 5, "external_id", "appears twice"),
        "{unfiltered}"
    );
    // Without the duplicate rule both OLD-100 rows reach the matching and X-2 is named twice.
    let strict = job(archived.clone(), "error", true).await;
    assert!(
        has_error(&strict, 3, "external_id", "appears twice"),
        "{strict}"
    );

    let dry = job(archived.clone(), "last", true).await;
    assert_eq!(counts(&dry), (0, 1, 0), "{dry}");
    assert_eq!(dry["skipped"], 3, "{dry}");
    let done = job(archived, "last", false).await;
    assert_eq!(counts(&done), (0, 1, 0), "{done}");
    assert_eq!(done["skipped"], 3);
    assert_eq!(done["error_count"], 0, "{done}");
    // The last OLD-100 row updated the record X-2 names; it keeps its code.
    assert_eq!(
        product(&db, "UNIT-100").await,
        Some((unit, "Unit from the old system".to_string()))
    );
    for code in ["OLD-100", "OLD-200", "OLD-300"] {
        assert!(product(&db, code).await.is_none(), "{code}");
    }
    let (n,): (i64,) = sqlx::query_as(
        "SELECT count(*) FROM core.external_refs WHERE source = 'legacy' AND external_id = 'X-9'",
    )
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(n, 0);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn customers_keep_references_too(db: PgPool) {
    let app = setup(db.clone()).await;
    let columns = json!([
        {"column": "Nr", "field": "code"},
        {"column": "Name", "field": "name"},
        {"column": "Old id", "field": "external_id"},
        {"value": "legacy", "field": "external_source"},
        {"value": "Z1", "field": "price_zone_code"}
    ]);
    let csv = "Nr,Name,Old id\nC-NEW,New customer,X-1\n";
    let (status, job) = start(&app, "customers", csv, columns.clone(), "key", false).await;
    assert_eq!(status, StatusCode::OK, "{job}");
    assert_eq!(counts(&job), (1, 0, 0), "{job}");
    let (id,): (Uuid,) = sqlx::query_as("SELECT id FROM crm.customers WHERE code = 'C-NEW'")
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(
        refs(&app, ADMIN, "customers", id).await,
        [pair("legacy", "X-1")]
    );
    let csv = "Nr,Name,Old id\nC-OLD,Renamed customer,X-1\n";
    let (_, job) = start(&app, "customers", csv, columns, "external_id", false).await;
    assert_eq!(counts(&job), (0, 1, 0), "{job}");
    let (code, name): (String, String) =
        sqlx::query_as("SELECT code, name FROM crm.customers WHERE id = $1")
            .bind(id)
            .fetch_one(&db)
            .await
            .unwrap();
    assert_eq!(
        (code.as_str(), name.as_str()),
        ("C-NEW", "Renamed customer")
    );
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn mappings_and_jobs_check_the_reserved_fields(db: PgPool) {
    let app = setup(db.clone()).await;
    let csv = "Article,Name,VAT,Old id\nNEW-1,A,21,X-1\n";
    let no_source = json!([
        {"column": "Article", "field": "code"},
        {"column": "Old id", "field": "external_id"}
    ]);
    let (status, body) = start(&app, "products", csv, no_source.clone(), "key", true).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    assert!(body.to_string().contains("external_source"), "{body}");
    let no_id = json!([
        {"column": "Article", "field": "code"},
        {"value": "legacy", "field": "external_source"}
    ]);
    let (status, _) = start(&app, "products", csv, no_id, "key", true).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    // Matching on external ids needs the field.
    let plain =
        json!([{"column": "Article", "field": "code"}, {"column": "Name", "field": "name"}]);
    let (status, body) = start(&app, "products", csv, plain, "external_id", true).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    let (status, _) = start(&app, "products", csv, json!(null), "nonsense", true).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    // An entity without references knows neither the fields nor the matching.
    let prices = "Article,Zone,From,Price,Old id\nUNIT-100,Z1,2027-01-01,10,X-1\n";
    let price_columns = json!([
        {"column": "Article", "field": "product_code"},
        {"column": "Zone", "field": "zone"},
        {"column": "From", "field": "valid_from"},
        {"column": "Price", "field": "unit_price"},
        {"column": "Old id", "field": "external_id"},
        {"value": "legacy", "field": "external_source"}
    ]);
    let (status, body) = start(&app, "zone_prices", prices, price_columns, "key", true).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    assert!(body.to_string().contains("not a field"), "{body}");
    let (status, _) = start(
        &app,
        "zone_prices",
        prices,
        json!(null),
        "external_id",
        true,
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    // A saved mapping keeps how it matches; an entity says whether it keeps references.
    let (status, saved) = call(
        &app,
        ADMIN,
        Method::PUT,
        "/api/v1/imports/mappings",
        Some(json!({
            "entity": "products", "name": "Old system", "columns": product_mapping(),
            "match_on": "external_id",
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    assert_eq!(saved["match_on"], "external_id");
    let (_, list) = call(
        &app,
        ADMIN,
        Method::GET,
        "/api/v1/imports/mappings?entity=products",
        None,
    )
    .await;
    assert_eq!(list[0]["match_on"], "external_id");
    let (status, _) = call(
        &app,
        ADMIN,
        Method::PUT,
        "/api/v1/imports/mappings",
        Some(json!({
            "entity": "products", "name": "Bad", "columns": no_source, "match_on": "key",
        })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let (_, entities) = call(&app, ADMIN, Method::GET, "/api/v1/imports/entities", None).await;
    let keeps = |key: &str| {
        entities
            .as_array()
            .unwrap()
            .iter()
            .find(|e| e["key"] == key)
            .unwrap()["external_refs"]
            .clone()
    };
    assert_eq!(keeps("products"), json!(true));
    assert_eq!(keeps("customers"), json!(true));
    assert_eq!(keeps("zone_prices"), json!(false));
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn saving_a_mapping_without_the_newer_settings_keeps_them(db: PgPool) {
    let app = setup(db.clone()).await;
    let put = |body: Value| {
        let app = app.clone();
        async move {
            let (status, m) = call(
                &app,
                ADMIN,
                Method::PUT,
                "/api/v1/imports/mappings",
                Some(body),
            )
            .await;
            assert_eq!(status, StatusCode::OK, "{m}");
            m
        }
    };
    let filters = json!([{"column": "Name", "op": "empty"}]);
    let m = put(json!({
        "entity": "products", "name": "Old system", "columns": product_mapping(),
        "filters": filters, "on_duplicate": "first", "match_on": "external_id",
    }))
    .await;
    assert_eq!(m["match_on"], "external_id");

    // What the web UI sends: the columns only. Everything else stays.
    let m = put(json!({
        "entity": "products", "name": "Old system", "columns": product_mapping(),
    }))
    .await;
    assert_eq!(m["filters"], filters);
    assert_eq!(m["on_duplicate"], "first");
    assert_eq!(m["match_on"], "external_id");
    let (_, list) = call(
        &app,
        ADMIN,
        Method::GET,
        "/api/v1/imports/mappings?entity=products",
        None,
    )
    .await;
    assert_eq!(list[0]["match_on"], "external_id");
    assert_eq!(list[0]["filters"], filters);
    assert_eq!(list[0]["on_duplicate"], "first");

    // Columns without external_id cannot match on it: the kept setting falls back to the key.
    let by_code = json!([
        {"column": "Article", "field": "code"},
        {"column": "Name", "field": "name"}
    ]);
    let m = put(json!({"entity": "products", "name": "Old system", "columns": by_code})).await;
    assert_eq!(m["match_on"], "key");
    assert_eq!(m["filters"], filters);
    assert_eq!(m["on_duplicate"], "first");

    // Explicit values replace the stored ones, an empty list included.
    let m = put(json!({
        "entity": "products", "name": "Old system", "columns": product_mapping(),
        "filters": [], "on_duplicate": "error", "match_on": "external_id",
    }))
    .await;
    assert_eq!(m["filters"], json!([]));
    assert_eq!(m["on_duplicate"], "error");
    assert_eq!(m["match_on"], "external_id");
    let m = put(json!({
        "entity": "products", "name": "Old system", "columns": product_mapping(),
        "match_on": "key",
    }))
    .await;
    assert_eq!(m["match_on"], "key");

    // An explicit external_id is still checked against the columns.
    let (status, _) = call(
        &app,
        ADMIN,
        Method::PUT,
        "/api/v1/imports/mappings",
        Some(json!({
            "entity": "products", "name": "Old system", "columns": by_code,
            "match_on": "external_id",
        })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn references_are_read_and_removed_with_the_entity_permissions(db: PgPool) {
    let app = setup(db.clone()).await;
    run(&app, FIRST, "key", false).await;
    let unit = product_id(&db, "UNIT-100").await;
    let url = format!("/api/v1/external-refs?entity=products&record_id={unit}");
    let (status, list) = call(&app, ADMIN, Method::GET, &url, None).await;
    assert_eq!(status, StatusCode::OK);
    let ref_id = list[0]["id"].as_str().unwrap().to_string();

    // Reading needs products.read; removing products.write.
    assert_eq!(refs(&app, VIEWER, "products", unit).await.len(), 1);
    let (status, _) = call(&app, TECHNICIAN, Method::GET, &url, None).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let delete = format!("/api/v1/external-refs/{ref_id}");
    let (status, _) = call(&app, VIEWER, Method::DELETE, &delete, None).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, _) = call(
        &app,
        ADMIN,
        Method::GET,
        &format!("/api/v1/external-refs?entity=zone_prices&record_id={unit}"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    // Another company's references are neither listed nor removable.
    sqlx::query("INSERT INTO core.companies (id, name) VALUES ($1::uuid, 'Other BV')")
        .bind(OTHER_COMPANY)
        .execute(&db)
        .await
        .unwrap();
    let theirs = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO core.external_refs (id, company_id, entity, record_id, source, external_id)
         VALUES ($1, $2::uuid, 'products', $3, 'legacy', 'X-2')",
    )
    .bind(theirs)
    .bind(OTHER_COMPANY)
    .bind(unit)
    .execute(&db)
    .await
    .unwrap();
    assert_eq!(
        refs(&app, ADMIN, "products", unit).await,
        [pair("legacy", "X-2")]
    );
    let (status, _) = call(
        &app,
        ADMIN,
        Method::DELETE,
        &format!("/api/v1/external-refs/{theirs}"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (status, _) = call(&app, ADMIN, Method::DELETE, &delete, None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert!(refs(&app, ADMIN, "products", unit).await.is_empty());
    assert_eq!(audit_count(&db, "deleted").await, 1);
    let (status, _) = call(&app, ADMIN, Method::DELETE, &delete, None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    // The id is free again: an import may give it to another record.
    let csv = "Article,Name,VAT,Old id\nUNIT-200,Process unit 200,21,X-2\n";
    run(&app, csv, "key", false).await;
    let unit_200 = product_id(&db, "UNIT-200").await;
    assert_eq!(
        refs(&app, ADMIN, "products", unit_200).await,
        [pair("legacy", "X-2")]
    );
}

/// `(source, count)` of the sources of an entity, as the API lists them.
async fn sources(app: &axum::Router, user: &str, entity: &str) -> Vec<(String, i64)> {
    let (status, list) = call(
        app,
        user,
        Method::GET,
        &format!("/api/v1/external-refs/sources?entity={entity}"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{list}");
    list.as_array()
        .unwrap()
        .iter()
        .map(|s| {
            (
                s["source"].as_str().unwrap().to_string(),
                s["count"].as_i64().unwrap(),
            )
        })
        .collect()
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_sources_of_an_entity_are_listed_with_their_counts(db: PgPool) {
    let app = setup(db.clone()).await;
    // Nothing imported with an id yet: an empty list, not an error.
    assert!(sources(&app, ADMIN, "products").await.is_empty());

    // Three ids under "legacy" (the row without an id stores none), one under "Webshop"; the
    // order does not look at capitals.
    run(&app, FIRST, "key", false).await;
    let webshop = json!([
        {"column": "Article", "field": "code"},
        {"column": "Name", "field": "name"},
        {"column": "VAT", "field": "vat_rate"},
        {"column": "Old id", "field": "external_id"},
        {"value": "Webshop", "field": "external_source"}
    ]);
    let csv = "Article,Name,VAT,Old id\nBOLT-M8,Bolt M8x30,21,W-9\n";
    let (status, job) = start(&app, "products", csv, webshop, "key", false).await;
    assert_eq!(status, StatusCode::OK, "{job}");
    assert_eq!(job["status"], "done", "{job}");
    assert_eq!(
        sources(&app, ADMIN, "products").await,
        [("legacy".to_string(), 3), ("Webshop".to_string(), 1)]
    );
    // The sources of one entity say nothing about another; the key is trimmed like elsewhere.
    assert!(sources(&app, ADMIN, "customers").await.is_empty());
    assert_eq!(sources(&app, ADMIN, "%20products%20").await.len(), 2);

    // Another company's sources and references are not counted.
    sqlx::query("INSERT INTO core.companies (id, name) VALUES ($1::uuid, 'Other BV')")
        .bind(OTHER_COMPANY)
        .execute(&db)
        .await
        .unwrap();
    for (source, id) in [("legacy", "X-900"), ("theirs", "T-1")] {
        sqlx::query(
            "INSERT INTO core.external_refs (id, company_id, entity, record_id, source, external_id)
             VALUES ($1, $2::uuid, 'products', $3, $4, $5)",
        )
        .bind(Uuid::now_v7())
        .bind(OTHER_COMPANY)
        .bind(Uuid::now_v7())
        .bind(source)
        .bind(id)
        .execute(&db)
        .await
        .unwrap();
    }
    assert_eq!(
        sources(&app, ADMIN, "products").await,
        [("legacy".to_string(), 3), ("Webshop".to_string(), 1)]
    );

    // Reading needs the entity's read permission; an entity without references is refused.
    assert_eq!(sources(&app, VIEWER, "products").await.len(), 2);
    let url = "/api/v1/external-refs/sources?entity=products";
    let (status, _) = call(&app, TECHNICIAN, Method::GET, url, None).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    for (query, expected) in [
        ("?entity=zone_prices", StatusCode::UNPROCESSABLE_ENTITY),
        ("?entity=nothing", StatusCode::UNPROCESSABLE_ENTITY),
        ("", StatusCode::BAD_REQUEST),
    ] {
        let url = format!("/api/v1/external-refs/sources{query}");
        let (status, body) = call(&app, ADMIN, Method::GET, &url, None).await;
        assert_eq!(status, expected, "{query}: {body}");
    }
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn at_most_two_hundred_sources_are_listed(db: PgPool) {
    let app = setup(db.clone()).await;
    sqlx::query(
        "INSERT INTO core.external_refs (id, company_id, entity, record_id, source, external_id)
         SELECT gen_random_uuid(), $1::uuid, 'customers', gen_random_uuid(),
                'system-' || lpad(n::text, 3, '0'), 'A-1'
         FROM generate_series(1, 205) AS n",
    )
    .bind(COMPANY)
    .execute(&db)
    .await
    .unwrap();
    let list = sources(&app, ADMIN, "customers").await;
    assert_eq!(list.len(), 200);
    assert_eq!(list[0], ("system-001".to_string(), 1));
    assert_eq!(list[199], ("system-200".to_string(), 1));
}
