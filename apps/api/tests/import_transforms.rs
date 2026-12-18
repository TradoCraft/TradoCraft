//! Value transforms and lookups of an import mapping (ADR 0119): translating codes, reading dates
//! of another format, and replacing the id another system gave a record by its key.

mod common;

use axum::http::{Method, StatusCode};
use common::Who;
use common::{call, raw, setup};
use serde_json::{json, Value};
use sqlx::PgPool;
use uuid::Uuid;

const ADMIN: &str = "admin@example.com";
const COMPANY: &str = "00000000-0000-7000-8000-000000000001";
const OTHER_COMPANY: &str = "00000000-0000-7000-8000-0000000fff01";
const UNIT_200: &str = "00000000-0000-7000-8000-000000000302";

async fn upload(app: &axum::Router, csv: &str) -> String {
    let (status, _, body) = raw(
        app,
        Who::Staff(ADMIN),
        Method::POST,
        "/api/v1/imports/files?filename=f.csv",
        Some(("application/octet-stream", csv.as_bytes().to_vec())),
    )
    .await;
    let f: Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(status, StatusCode::CREATED, "{f}");
    f["id"].as_str().unwrap().to_string()
}

/// The body of a job over `csv`; `extra` is merged in (rules of the run).
async fn start_with(
    app: &axum::Router,
    entity: &str,
    csv: &str,
    columns: Value,
    dry_run: bool,
    extra: Value,
) -> (StatusCode, Value) {
    let file = upload(app, csv).await;
    let mut body =
        json!({"file_id": file, "entity": entity, "columns": columns, "dry_run": dry_run});
    if let Some(extra) = extra.as_object() {
        for (k, v) in extra {
            body[k] = v.clone();
        }
    }
    call(app, ADMIN, Method::POST, "/api/v1/imports/jobs", Some(body)).await
}

async fn run(app: &axum::Router, entity: &str, csv: &str, columns: Value, dry_run: bool) -> Value {
    let (status, job) = start_with(app, entity, csv, columns, dry_run, Value::Null).await;
    assert_eq!(status, StatusCode::OK, "{job}");
    assert_eq!(job["status"], "done", "{job}");
    job
}

fn counts(job: &Value) -> (i64, i64, i64) {
    (
        job["created"].as_i64().unwrap(),
        job["updated"].as_i64().unwrap(),
        job["unchanged"].as_i64().unwrap(),
    )
}

/// `(row, column, message)` of the errors of a job.
fn errors(job: &Value) -> Vec<(i64, String, String)> {
    job["errors"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| {
            (
                e["row"].as_i64().unwrap(),
                e["column"].as_str().unwrap_or("").to_string(),
                e["message"].as_str().unwrap().to_string(),
            )
        })
        .collect()
}

fn has_error(job: &Value, row: i64, column: &str, part: &str) -> bool {
    errors(job)
        .iter()
        .any(|(r, c, m)| *r == row && c == column && m.contains(part))
}

fn translate_terms(otherwise: &str) -> Value {
    json!({"values": [
        {"from": "NET30", "to": "30"},
        {"from": "net60", "to": "60"},
        {"from": "", "to": "14"}
    ], "otherwise": otherwise})
}

fn customer_mapping(terms: Value) -> Value {
    json!([
        {"column": "Klantnr", "field": "code"},
        {"column": "Naam", "field": "name"},
        {"column": "Zone", "field": "price_zone_code"},
        {"column": "Betaling", "field": "payment_terms_days", "translate": terms}
    ])
}

async fn terms_of(db: &PgPool, code: &str) -> Option<i32> {
    sqlx::query_scalar(
        "SELECT t.payment_terms_days FROM crm.customer_terms t
         JOIN crm.customers c ON c.id = t.customer_id WHERE c.code = $1",
    )
    .bind(code)
    .fetch_optional(db)
    .await
    .unwrap()
    .flatten()
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_code_column_is_translated_to_payment_days_and_a_blank_gets_a_default(db: PgPool) {
    let app = setup(db.clone()).await;
    let csv = "Klantnr,Naam,Zone,Betaling\n\
               T-1,One,Z1, Net30 \n\
               T-2,Two,Z1,NET60\n\
               T-3,Three,Z1,\n";
    let mapping = customer_mapping(translate_terms("error"));
    let dry = run(&app, "customers", csv, mapping.clone(), true).await;
    assert_eq!(errors(&dry), vec![]);
    assert_eq!(counts(&dry), (3, 0, 0));
    assert_eq!(terms_of(&db, "T-1").await, None);
    let job = run(&app, "customers", csv, mapping, false).await;
    assert_eq!(counts(&job), (3, 0, 0));
    assert_eq!(terms_of(&db, "T-1").await, Some(30));
    assert_eq!(terms_of(&db, "T-2").await, Some(60));
    assert_eq!(terms_of(&db, "T-3").await, Some(14));
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_value_without_a_translation_follows_otherwise(db: PgPool) {
    let app = setup(db.clone()).await;
    let csv = "Klantnr,Naam,Zone,Betaling\n\
               T-1,One,Z1,NET30\n\
               T-2,Two,Z1,Weird\n";
    // error: the row is reported with the column and the value; nothing is written.
    let job = run(
        &app,
        "customers",
        csv,
        customer_mapping(translate_terms("error")),
        false,
    )
    .await;
    assert!(has_error(&job, 3, "Betaling", "\"Weird\""), "{job}");
    assert_eq!(job["created"], 0);
    // All or nothing: the valid first row is not written either.
    assert_eq!(terms_of(&db, "T-1").await, None);
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM crm.customers WHERE code LIKE 'T-%'")
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(n, 0);
    // keep: the cell stays, and "Weird" is then not a number: the entity says so.
    let job = run(
        &app,
        "customers",
        csv,
        customer_mapping(translate_terms("keep")),
        true,
    )
    .await;
    assert!(
        has_error(&job, 3, "payment_terms_days", "whole number"),
        "{job}"
    );
    // empty: the cell is cleared.
    let job = run(
        &app,
        "customers",
        csv,
        customer_mapping(translate_terms("empty")),
        false,
    )
    .await;
    assert_eq!(errors(&job), vec![]);
    assert_eq!(counts(&job), (2, 0, 0));
    assert_eq!(terms_of(&db, "T-1").await, Some(30));
}

fn price_mapping(date: Value) -> Value {
    let mut since = json!({"column": "Geldig vanaf", "field": "valid_from"});
    for (k, v) in date.as_object().unwrap() {
        since[k] = v.clone();
    }
    json!([
        {"column": "Artikel", "field": "product_code"},
        {"column": "Zone", "field": "zone"},
        since,
        {"column": "Prijs", "field": "unit_price"}
    ])
}

async fn price_dates(db: &PgPool) -> Vec<String> {
    sqlx::query_scalar(
        "SELECT valid_from::text FROM pricing.zone_prices WHERE valid_from > '2030-01-01'
         ORDER BY valid_from",
    )
    .fetch_all(db)
    .await
    .unwrap()
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn dates_of_another_format_are_read_and_invalid_ones_are_row_errors(db: PgPool) {
    let app = setup(db.clone()).await;
    let mapping = price_mapping(json!({"date_format": "DD/MM/YYYY[time]"}));
    let csv = "Artikel,Zone,Geldig vanaf,Prijs\n\
               UNIT-200,Z1,31/12/2030,10\n\
               UNIT-200,Z2,01/02/2031 00:00:00,11\n";
    let job = run(&app, "zone_prices", csv, mapping.clone(), true).await;
    assert_eq!(errors(&job), vec![]);
    assert_eq!(counts(&job), (2, 0, 0));
    assert!(price_dates(&db).await.is_empty());
    let job = run(&app, "zone_prices", csv, mapping.clone(), false).await;
    assert_eq!(counts(&job), (2, 0, 0));
    assert_eq!(price_dates(&db).await, ["2030-12-31", "2031-02-01"]);

    let bad = "Artikel,Zone,Geldig vanaf,Prijs\n\
               UNIT-200,Z1,31/02/2031,10\n\
               UNIT-200,Z1,2031-01-01,10\n";
    let job = run(&app, "zone_prices", bad, mapping, true).await;
    assert!(
        has_error(&job, 2, "Geldig vanaf", "does not exist"),
        "{job}"
    );
    assert!(has_error(&job, 3, "Geldig vanaf", "not a date"), "{job}");
    // Without the transform the same text is the entity's own date format error.
    let plain = price_mapping(json!({}));
    let job = run(
        &app,
        "zone_prices",
        "Artikel,Zone,Geldig vanaf,Prijs\nUNIT-200,Z1,31/12/2030,10\n",
        plain,
        true,
    )
    .await;
    assert_eq!(job["error_count"], 1, "{job}");
}

/// Customers `T-A` and `T-B` with the ids `X-100` and `X-200` of the other system.
async fn customers_with_external_ids(app: &axum::Router) {
    let csv = "Klantnr,Naam,Zone,Oud id\nT-A,Alpha,Z1,X-100\nT-B,Beta,Z1,X-200\n";
    let mapping = json!([
        {"column": "Klantnr", "field": "code"},
        {"column": "Naam", "field": "name"},
        {"column": "Zone", "field": "price_zone_code"},
        {"column": "Oud id", "field": "external_id"},
        {"value": "legacy", "field": "external_source"}
    ]);
    let job = run(app, "customers", csv, mapping, false).await;
    assert_eq!(counts(&job), (2, 0, 0), "{job}");
}

fn contact_mapping() -> Value {
    json!([
        {"column": "Mail", "field": "email"},
        {"column": "Klant", "field": "customer_code",
         "lookup": {"entity": "customers", "source": "legacy"}},
        {"column": "Naam", "field": "last_name"}
    ])
}

async fn contact_customers(db: &PgPool) -> Vec<(String, String)> {
    sqlx::query_as(
        "SELECT c.last_name, cu.code FROM crm.contacts c
         JOIN crm.customers cu ON cu.id = c.customer_id
         WHERE c.last_name LIKE 'Person%' ORDER BY c.last_name",
    )
    .fetch_all(db)
    .await
    .unwrap()
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn contacts_are_attached_to_customers_by_the_id_of_the_other_system(db: PgPool) {
    let app = setup(db.clone()).await;
    customers_with_external_ids(&app).await;
    let csv = "Mail,Klant,Naam\n\
               a@example.com, X-200 ,Person 1\n\
               b@example.com,X-100,Person 2\n\
               c@example.com,X-200,Person 3\n";
    let dry = run(&app, "contacts", csv, contact_mapping(), true).await;
    assert_eq!(errors(&dry), vec![]);
    assert_eq!(counts(&dry), (3, 0, 0));
    assert!(contact_customers(&db).await.is_empty());
    let job = run(&app, "contacts", csv, contact_mapping(), false).await;
    assert_eq!(counts(&job), (3, 0, 0));
    assert_eq!(
        contact_customers(&db).await,
        [
            ("Person 1".to_string(), "T-B".to_string()),
            ("Person 2".to_string(), "T-A".to_string()),
            ("Person 3".to_string(), "T-B".to_string()),
        ]
    );
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_code_reassigned_after_lookup_cannot_redirect_a_contact(db: PgPool) {
    let app = setup(db.clone()).await;
    customers_with_external_ids(&app).await;
    // The validating progress update separates binding from the engine transaction.
    sqlx::raw_sql(
        "CREATE FUNCTION reuse_code() RETURNS trigger LANGUAGE plpgsql AS $$
        BEGIN
            UPDATE crm.customers SET code = 'T-OLD' WHERE code = 'T-A';
            UPDATE crm.customers SET code = 'T-A' WHERE code = 'T-B';
            RETURN NEW;
        END $$;
        CREATE TRIGGER reuse_code AFTER UPDATE ON core.import_jobs FOR EACH ROW
        WHEN (NEW.phase = 'validating' AND OLD.phase = 'reading') EXECUTE FUNCTION reuse_code()",
    )
    .execute(&db)
    .await
    .unwrap();
    let (_, job) = start_with(
        &app,
        "contacts",
        "Mail,Klant,Naam\na@example.com,X-100,Person 1\n",
        contact_mapping(),
        false,
        Value::Null,
    )
    .await;
    assert_eq!(job["status"], "failed", "{job}");
    assert!(
        job["message"].as_str().unwrap().contains("lookup changed"),
        "{job}"
    );
    assert!(contact_customers(&db).await.is_empty());
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn an_unknown_id_is_a_row_error_naming_the_column_and_the_id(db: PgPool) {
    let app = setup(db.clone()).await;
    customers_with_external_ids(&app).await;
    let csv = "Mail,Klant,Naam\n\
               a@example.com,X-100,Person 1\n\
               b@example.com,X-999,Person 2\n\
               c@example.com,,Person 3\n";
    for dry_run in [true, false] {
        let job = run(&app, "contacts", csv, contact_mapping(), dry_run).await;
        assert!(has_error(&job, 3, "Klant", "\"X-999\""), "{job}");
        // An empty cell stays empty: the contact needs a customer, which the entity reports.
        assert!(has_error(&job, 4, "customer_code", "required"), "{job}");
        assert_eq!(job["created"], 0);
    }
    assert!(contact_customers(&db).await.is_empty());
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_references_of_another_company_are_not_visible_to_a_lookup(db: PgPool) {
    let app = setup(db.clone()).await;
    sqlx::query("INSERT INTO core.companies (id, name) VALUES ($1::uuid, 'Other BV')")
        .bind(OTHER_COMPANY)
        .execute(&db)
        .await
        .unwrap();
    let customer: Uuid = sqlx::query_scalar("SELECT id FROM crm.customers WHERE code = 'C0001'")
        .fetch_one(&db)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO core.external_refs (id, company_id, entity, record_id, source, external_id)
         VALUES ($1, $2::uuid, 'customers', $3, 'legacy', 'X-777')",
    )
    .bind(Uuid::now_v7())
    .bind(OTHER_COMPANY)
    .bind(customer)
    .execute(&db)
    .await
    .unwrap();
    let csv = "Mail,Klant,Naam\na@example.com,X-777,Person 1\n";
    let job = run(&app, "contacts", csv, contact_mapping(), true).await;
    assert!(has_error(&job, 2, "Klant", "\"X-777\""), "{job}");
    // The same reference in this company resolves.
    sqlx::query(
        "INSERT INTO core.external_refs (id, company_id, entity, record_id, source, external_id)
         VALUES ($1, $2::uuid, 'customers', $3, 'legacy', 'X-777')",
    )
    .bind(Uuid::now_v7())
    .bind(COMPANY)
    .bind(customer)
    .execute(&db)
    .await
    .unwrap();
    let job = run(&app, "contacts", csv, contact_mapping(), true).await;
    assert_eq!(errors(&job), vec![]);
    assert_eq!(counts(&job), (1, 0, 0));
    // Another source label is another system.
    let other = csv;
    let mut mapping = contact_mapping();
    mapping[1]["lookup"]["source"] = json!("elsewhere");
    let job = run(&app, "contacts", other, mapping, true).await;
    assert!(has_error(&job, 2, "Klant", "\"X-777\""), "{job}");
}

async fn product_ids(db: &PgPool) {
    for id in ["P-200", "P-200B"] {
        sqlx::query(
            "INSERT INTO core.external_refs (id, company_id, entity, record_id, source, external_id)
             VALUES ($1, $2::uuid, 'products', $3::uuid, 'legacy', $4)",
        )
        .bind(Uuid::now_v7())
        .bind(COMPANY)
        .bind(UNIT_200)
        .bind(id)
        .execute(db)
        .await
        .unwrap();
    }
}

fn zone_price_lookup_mapping() -> Value {
    json!([
        {"column": "Artikel", "field": "product_code",
         "lookup": {"entity": "products", "source": "legacy"}},
        {"column": "Zone", "field": "zone"},
        {"column": "Vanaf", "field": "valid_from", "date_format": "D-M-YYYY"},
        {"column": "Prijs", "field": "unit_price"}
    ])
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_looked_up_key_column_takes_part_in_the_duplicate_rule(db: PgPool) {
    let app = setup(db.clone()).await;
    product_ids(&db).await;
    // Two ids of the other system name one product: after the lookup the rows share a key.
    let csv = "Artikel,Zone,Vanaf,Prijs\n\
               P-200,Z1,5-1-2031,10\n\
               P-200B,Z1,05-01-2031,20\n\
               P-200,Z2,5-1-2031,30\n";
    let job = run(&app, "zone_prices", csv, zone_price_lookup_mapping(), true).await;
    assert_eq!(job["error_count"], 1, "{job}");
    assert!(
        has_error(&job, 3, "", "appears twice") || has_error(&job, 3, "product_code", "twice"),
        "{job}"
    );

    let (status, job) = start_with(
        &app,
        "zone_prices",
        csv,
        zone_price_lookup_mapping(),
        false,
        json!({"on_duplicate": "last"}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{job}");
    assert_eq!(errors(&job), vec![]);
    assert_eq!(counts(&job), (2, 0, 0));
    assert_eq!(job["skipped"], 1);
    let price: rust_decimal::Decimal = sqlx::query_scalar(
        "SELECT unit_price FROM pricing.zone_prices zp JOIN pricing.price_zones z ON z.id = zp.zone_id
         WHERE z.code = 'Z1' AND zp.valid_from = '2031-01-05' AND zp.product_id = $1::uuid",
    )
    .bind(UNIT_200)
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(price.to_string(), "20.0000");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_saved_mapping_and_a_job_keep_their_transforms(db: PgPool) {
    let app = setup(db.clone()).await;
    let columns = json!([
        {"column": "Mail", "field": "email"},
        {"column": "Klant", "field": "customer_code",
         "lookup": {"entity": " customers ", "source": " legacy "}},
        {"column": "Taal", "field": "language", "translate": {
            "values": [{"from": " Nederlands ", "to": "nl"}, {"from": "Frans", "to": "fr"}]}},
        {"column": "Naam", "field": "last_name"}
    ]);
    let (status, m) = call(
        &app,
        ADMIN,
        Method::PUT,
        "/api/v1/imports/mappings",
        Some(json!({"entity": "contacts", "name": "Old system", "columns": columns})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{m}");
    // Cleaned (trimmed), `otherwise` is left out of what was sent and read back as `keep`.
    assert_eq!(
        m["columns"][1]["lookup"],
        json!({"entity": "customers", "source": "legacy"})
    );
    assert_eq!(
        m["columns"][2]["translate"]["values"][0]["from"],
        "Nederlands"
    );
    assert_eq!(m["columns"][2]["translate"]["otherwise"], "keep");
    assert!(m["columns"][3].get("translate").is_none());
    let (_, list) = call(
        &app,
        ADMIN,
        Method::GET,
        "/api/v1/imports/mappings?entity=contacts",
        None,
    )
    .await;
    assert_eq!(list[0]["columns"], m["columns"]);

    // The columns of the saved mapping start a job, which keeps them.
    let (status, job) = start_with(
        &app,
        "contacts",
        "Mail,Klant,Taal,Naam\n",
        m["columns"].clone(),
        true,
        Value::Null,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{job}");
    let stored: Value =
        sqlx::query_scalar("SELECT columns FROM core.import_jobs WHERE id = $1::uuid")
            .bind(job["id"].as_str().unwrap())
            .fetch_one(&db)
            .await
            .unwrap();
    assert_eq!(stored[0], "transforms-v1");
    assert_eq!(
        &stored.as_array().unwrap()[1..],
        m["columns"].as_array().unwrap()
    );
    let (status, _) = call(
        &app,
        ADMIN,
        Method::PUT,
        "/api/v1/imports/mappings",
        Some(json!({
            "entity":"contacts","name":"Old system","columns":[{"column":"Mail","field":"email"}]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    let stored: Value = sqlx::query_scalar("SELECT columns FROM core.import_mappings LIMIT 1")
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(stored, m["columns"]);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn invalid_transforms_are_refused_when_saving_and_when_starting(db: PgPool) {
    let app = setup(db.clone()).await;
    let file = upload(&app, "Mail,Klant\n").await;
    let lookup = json!({"entity": "customers", "source": "legacy"});
    let translate = json!({"values": [{"from": "a", "to": "b"}]});
    let pair = |extra: Value| {
        let mut p = json!({"column": "Klant", "field": "customer_code"});
        for (k, v) in extra.as_object().unwrap() {
            p[k] = v.clone();
        }
        json!([{"column": "Mail", "field": "email"}, p])
    };
    let cases: Vec<(&str, Value)> = vec![
        (
            "both",
            pair(json!({"translate": translate, "lookup": lookup})),
        ),
        (
            "date and lookup",
            pair(json!({"date_format": "DD/MM/YYYY", "lookup": lookup})),
        ),
        (
            "an entity without references",
            pair(json!({"lookup": {"entity": "zone_prices", "source": "legacy"}})),
        ),
        (
            "an unknown entity",
            pair(json!({"lookup": {"entity": "nope", "source": "legacy"}})),
        ),
        (
            "a blank source",
            pair(json!({"lookup": {"entity": "customers", "source": " "}})),
        ),
        ("a bad pattern", pair(json!({"date_format": "dd/mm/yyyy"}))),
        ("no day", pair(json!({"date_format": "MM/YYYY"}))),
        (
            "an empty translation",
            pair(json!({"translate": {"values": []}})),
        ),
        (
            "a duplicate from",
            pair(json!({"translate": {"values": [
                {"from": "A", "to": "1"}, {"from": " a ", "to": "2"}]}})),
        ),
        (
            "a fixed value",
            json!([
                {"column": "Mail", "field": "email"},
                {"value": "x", "field": "customer_code", "translate": translate}
            ]),
        ),
        ("a mistyped key", pair(json!({"translte": translate}))),
    ];
    for (name, columns) in cases {
        let (status, err) = call(
            &app,
            ADMIN,
            Method::PUT,
            "/api/v1/imports/mappings",
            Some(json!({"entity": "contacts", "name": "Bad", "columns": columns})),
        )
        .await;
        assert_eq!(
            status,
            StatusCode::UNPROCESSABLE_ENTITY,
            "save: {name}: {err}"
        );
        let (status, err) = call(
            &app,
            ADMIN,
            Method::POST,
            "/api/v1/imports/jobs",
            Some(
                json!({"file_id": file, "entity": "contacts", "columns": columns,
                        "dry_run": true}),
            ),
        )
        .await;
        assert_eq!(
            status,
            StatusCode::UNPROCESSABLE_ENTITY,
            "job: {name}: {err}"
        );
    }
    let (_, list) = call(&app, ADMIN, Method::GET, "/api/v1/imports/mappings", None).await;
    assert_eq!(list, json!([]));
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_lookup_needs_the_read_permission_of_the_target_entity(db: PgPool) {
    let app = setup(db.clone()).await;
    let mapping = json!([
        {"column": "Mail", "field": "email"},
        {"column": "Klant", "field": "customer_code",
         "lookup": {"entity": "suppliers", "source": "legacy"}},
        {"column": "Naam", "field": "last_name"}
    ]);
    let csv = "Mail,Klant,Naam\na@example.com,S-1,Person 1\n";
    let original = run(&app, "contacts", csv, mapping.clone(), true).await;
    let id = original["id"].as_str().unwrap();
    // The administrator may import contacts but has the purchasing module switched off.
    sqlx::query(
        "UPDATE core.user_companies SET disabled_modules = '{purchasing}' WHERE user_id = $1",
    )
    .bind(uuid::Uuid::parse_str("00000000-0000-7000-8000-000000000101").unwrap())
    .execute(&db)
    .await
    .unwrap();
    for suffix in ["", "/errors"] {
        let (status, _, _) = raw(
            &app,
            Who::Staff(ADMIN),
            Method::GET,
            &format!("/api/v1/imports/jobs/{id}{suffix}"),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND);
    }
    let (_, page) = call(&app, ADMIN, Method::GET, "/api/v1/imports/jobs", None).await;
    assert_eq!(page["total"], 0, "{page}");
    let (status, job) = start_with(&app, "contacts", csv, mapping, true, Value::Null).await;
    let refused = status == StatusCode::FORBIDDEN
        || job["message"]
            .as_str()
            .is_some_and(|m| m.contains("not allowed"));
    assert!(refused, "{status} {job}");
}
