//! The importable entities of ADR 0100: product translations in the products file, zone prices,
//! price list items, and fixed values in a column mapping.

mod common;

use axum::http::{Method, StatusCode};
use common::{call, raw, setup, Who};
use serde_json::{json, Value};
use sqlx::PgPool;

const ADMIN: &str = "admin@example.com";
const UNIT_200: &str = "00000000-0000-7000-8000-000000000302";

async fn upload(app: &axum::Router, name: &str, body: &str) -> String {
    let (status, _, body) = raw(
        app,
        Who::Staff(ADMIN),
        Method::POST,
        &format!("/api/v1/imports/files?filename={name}"),
        Some(("application/octet-stream", body.as_bytes().to_vec())),
    )
    .await;
    let f: Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(status, StatusCode::CREATED, "{f}");
    f["id"].as_str().unwrap().to_string()
}

/// Uploads `csv` and runs it inline as `entity` with the mapping `columns` (null: header names).
async fn run(app: &axum::Router, entity: &str, csv: &str, columns: Value, dry_run: bool) -> Value {
    let file = upload(app, "f.csv", csv).await;
    let (status, job) = call(
        app,
        ADMIN,
        Method::POST,
        "/api/v1/imports/jobs",
        Some(json!({"file_id": file, "entity": entity, "columns": columns, "dry_run": dry_run})),
    )
    .await;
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

async fn export(app: &axum::Router, entity: &str) -> String {
    let (status, _, body) = raw(
        app,
        Who::Staff(ADMIN),
        Method::GET,
        &format!("/api/v1/imports/entities/{entity}/export"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    String::from_utf8(body).unwrap()
}

async fn translations(db: &PgPool, product: &str) -> Vec<(String, String, String)> {
    sqlx::query_as(
        "SELECT language::text, t.name, t.description FROM products.product_translations t
         JOIN products.products p ON p.id = t.product_id WHERE p.code = $1 ORDER BY language",
    )
    .bind(product)
    .fetch_all(db)
    .await
    .unwrap()
}

fn tr(l: &str, n: &str, d: &str) -> (String, String, String) {
    (l.into(), n.into(), d.into())
}

// ---------------------------------------------------------------------------------------------
// Product translations
// ---------------------------------------------------------------------------------------------

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn product_translations_are_upserted_per_language(db: PgPool) {
    let app = setup(db.clone()).await;
    let before = translations(&db, "UNIT-200").await;
    assert!(before.iter().any(|t| t.0 == "nl"));
    let nl_name = before.iter().find(|t| t.0 == "nl").unwrap().1.clone();

    // fr: a new name; nl: only a description (the stored name stays); it: a new language;
    // de: both cells empty (unchanged, never deleted). P-100 is new: its pl translation has only
    // a description and takes the product's own name.
    let csv = "code,name,vat_rate,name_fr,description_fr,description_nl,name_it,name_de,description_de,description_pl\n\
               UNIT-200,,,Unité 200 bis,,Nieuwe tekst,Unità 200,,,\n\
               P-100,Spare parts,21,,,,,,,Części\n";
    let job = run(&app, "products", csv, Value::Null, false).await;
    assert_eq!(errors(&job), vec![]);
    assert_eq!(counts(&job), (1, 1, 0));
    let after = translations(&db, "UNIT-200").await;
    assert!(after.contains(&tr("fr", "Unité 200 bis", "")));
    assert!(after.contains(&tr("nl", &nl_name, "Nieuwe tekst")));
    assert!(after.contains(&tr("it", "Unità 200", "")));
    assert_eq!(
        after.iter().find(|t| t.0 == "de"),
        before.iter().find(|t| t.0 == "de")
    );
    assert_eq!(
        translations(&db, "P-100").await,
        [tr("pl", "Spare parts", "Części")]
    );

    // The same file again changes nothing; so does the export.
    let job = run(&app, "products", csv, Value::Null, false).await;
    assert_eq!(counts(&job), (0, 0, 2));
    let exported = export(&app, "products").await;
    let header = exported.lines().next().unwrap();
    assert!(header.ends_with(
        "name_de,description_de,name_fr,description_fr,name_it,description_it,\
         name_nl,description_nl,name_pl,description_pl"
    ));
    let job = run(&app, "products", &exported, Value::Null, false).await;
    assert_eq!(errors(&job), vec![]);
    assert_eq!(job["created"], 0);
    assert_eq!(job["updated"], 0);

    // A column for a code that is not ISO 639-1 is unknown.
    let job = run(
        &app,
        "products",
        "code,name_xx\nUNIT-200,x\n",
        Value::Null,
        true,
    )
    .await;
    assert!(has_error(&job, 1, "name_xx", "unknown column"), "{job}");
}

// ---------------------------------------------------------------------------------------------
// Product attributes (ADR 0112)
// ---------------------------------------------------------------------------------------------

/// `(key, kind, value, unit)` of the attributes of a product, by key.
async fn attributes(app: &axum::Router, id: &str) -> Vec<(String, String, String, String)> {
    let (status, list) = call(
        app,
        ADMIN,
        Method::GET,
        &format!("/api/v1/products/{id}/attributes"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{list}");
    list.as_array()
        .unwrap()
        .iter()
        .map(|a| {
            let s = |k: &str| a[k].as_str().unwrap_or("").to_string();
            (s("key"), s("kind"), s("value"), s("unit"))
        })
        .collect()
}

async fn define(app: &axum::Router, body: Value) {
    let (status, d) = call(
        app,
        ADMIN,
        Method::POST,
        "/api/v1/attribute-definitions",
        Some(body),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{d}");
}

fn attr(k: &str, kind: &str, v: &str, u: &str) -> (String, String, String, String) {
    (k.into(), kind.into(), v.into(), u.into())
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn product_attributes_are_columns_of_the_products_file(db: PgPool) {
    let app = setup(db.clone()).await;
    define(
        &app,
        json!({"key": "t_power", "label": "Power", "kind": "number", "unit": "kW"}),
    )
    .await;
    define(
        &app,
        json!({"key": "t_dial", "label": "Dial size", "kind": "range", "unit": "mm"}),
    )
    .await;
    define(
        &app,
        json!({"key": "t_outdoor", "label": "Outdoor", "kind": "boolean"}),
    )
    .await;
    define(
        &app,
        json!({"key": "t_note", "label": "Note", "kind": "text"}),
    )
    .await;
    define(
        &app,
        json!({"key": "t_mount", "label": "Mounting", "kind": "select",
               "options": [{"value": "wall", "label": "Wall"}, {"value": "floor", "label": "Floor"}]}),
    )
    .await;
    // An attribute the file has no column for stays as it is.
    sqlx::query(
        "INSERT INTO products.product_attributes (product_id, key, kind, value_text)
         VALUES ($1::uuid, 'kept', 'text', 'as it was')",
    )
    .bind(UNIT_200)
    .execute(&db)
    .await
    .unwrap();

    // The entity listing tells a mapping screen which attribute columns exist.
    let (_, entities) = call(&app, ADMIN, Method::GET, "/api/v1/imports/entities", None).await;
    let products = entities
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["key"] == "products")
        .unwrap();
    let column = products["columns"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["name"] == "attr")
        .unwrap();
    assert_eq!(column["per_key"], true);
    let members = products["families"][0]["members"].as_array().unwrap();
    assert_eq!(products["families"][0]["prefix"], "attr");
    let member = |key: &str| members.iter().find(|m| m["key"] == key).unwrap().clone();
    assert_eq!(member("t_power")["hint"], "number (kW)");
    assert_eq!(member("t_dial")["hint"], "min..max (mm)");
    assert_eq!(member("t_mount")["hint"], "wall | floor");
    assert_eq!(member("t_power")["label"], "Power");

    // A technical sheet: one column per specification. A new product gets its attributes too.
    let csv =
        "code,name,vat_rate,attr_t_power,attr_t_dial,attr_t_outdoor,attr_t_note,attr_t_mount\n\
               UNIT-200,,,\"0,55\",300..600,yes, IP65 housing ,wall\n\
               P-ATTR,Attributed,21,1.5,,false,,\n";
    let dry = run(&app, "products", csv, Value::Null, true).await;
    assert_eq!(errors(&dry), vec![]);
    assert!(!attributes(&app, UNIT_200)
        .await
        .iter()
        .any(|a| a.0 == "t_power"));
    let job = run(&app, "products", csv, Value::Null, false).await;
    assert_eq!(errors(&job), vec![]);
    assert_eq!(counts(&job), (1, 1, 0));
    assert_eq!(
        attributes(&app, UNIT_200).await,
        [
            attr("kept", "text", "as it was", ""),
            attr("t_dial", "range", "300..600", "mm"),
            attr("t_mount", "text", "wall", ""),
            attr("t_note", "text", "IP65 housing", ""),
            attr("t_outdoor", "boolean", "true", ""),
            attr("t_power", "number", "0.55", "kW"),
        ]
    );
    let new_id: String =
        sqlx::query_scalar("SELECT id::text FROM products.products WHERE code = 'P-ATTR'")
            .fetch_one(&db)
            .await
            .unwrap();
    assert_eq!(
        attributes(&app, &new_id).await,
        [
            attr("t_outdoor", "boolean", "false", ""),
            attr("t_power", "number", "1.5", "kW"),
        ]
    );

    // The same file again changes nothing, and neither does the export, which has one column
    // per defined key that occurs.
    let job = run(&app, "products", csv, Value::Null, false).await;
    assert_eq!(counts(&job), (0, 0, 2));
    let exported = export(&app, "products").await;
    let header = exported.lines().next().unwrap();
    assert!(
        header.ends_with("attr_t_dial,attr_t_mount,attr_t_note,attr_t_outdoor,attr_t_power"),
        "{header}"
    );
    assert!(!header.contains("attr_kept"), "no definition, no column");
    let job = run(&app, "products", &exported, Value::Null, false).await;
    assert_eq!(errors(&job), vec![]);
    assert_eq!(
        (job["created"].as_i64(), job["updated"].as_i64()),
        (Some(0), Some(0))
    );

    // A blank cell removes the attribute; a column that is not in the file leaves it.
    let job = run(
        &app,
        "products",
        "code,attr_t_power,attr_t_note\nUNIT-200,0.75,\n",
        Value::Null,
        false,
    )
    .await;
    assert_eq!(errors(&job), vec![]);
    assert_eq!(counts(&job), (0, 1, 0));
    let after = attributes(&app, UNIT_200).await;
    assert!(after.contains(&attr("t_power", "number", "0.75", "kW")));
    assert!(!after.iter().any(|a| a.0 == "t_note"));
    assert!(after.contains(&attr("t_dial", "range", "300..600", "mm")));
    assert!(after.contains(&attr("kept", "text", "as it was", "")));

    // A mapping names the attribute fields for a supplier's own column names.
    let job = run(
        &app,
        "products",
        "Art,Leistung\nUNIT-200,2.2\n",
        json!([{"column": "Art", "field": "code"}, {"column": "Leistung", "field": "attr_t_power"}]),
        false,
    )
    .await;
    assert_eq!(errors(&job), vec![]);
    assert!(attributes(&app, UNIT_200)
        .await
        .contains(&attr("t_power", "number", "2.2", "kW")));

    // Values are checked as the definition says.
    let job = run(
        &app,
        "products",
        "code,attr_t_power,attr_t_dial,attr_t_outdoor,attr_t_mount\n\
         UNIT-200,strong,600..300,maybe,ceiling\n",
        Value::Null,
        true,
    )
    .await;
    assert!(has_error(&job, 2, "attr_t_power", "not a number"), "{job}");
    assert!(has_error(&job, 2, "attr_t_dial", "lower bound"), "{job}");
    assert!(has_error(&job, 2, "attr_t_outdoor", ""), "{job}");
    assert!(
        has_error(&job, 2, "attr_t_mount", "not one of the options"),
        "{job}"
    );
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn an_attribute_column_needs_a_definition(db: PgPool) {
    let app = setup(db).await;
    let file = upload(&app, "f.csv", "code,attr_t_undefined\nUNIT-200,1\n").await;
    let (status, job) = call(
        &app,
        ADMIN,
        Method::POST,
        "/api/v1/imports/jobs",
        Some(json!({"file_id": file, "entity": "products", "columns": null, "dry_run": true})),
    )
    .await;
    let text = job.to_string();
    assert!(
        text.contains("no active product attribute is defined for attr_t_undefined"),
        "{status}: {text}"
    );
    assert_ne!(job["status"], "done", "{job}");

    // Not a key at all: an unknown column, as any other.
    let job = run(
        &app,
        "products",
        "code,attr_Bad-Key\nUNIT-200,1\n",
        Value::Null,
        true,
    )
    .await;
    assert!(
        has_error(&job, 1, "attr_bad-key", "unknown column"),
        "{job}"
    );
}

// ---------------------------------------------------------------------------------------------
// Zone prices
// ---------------------------------------------------------------------------------------------

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn zone_prices_create_update_and_keep_history(db: PgPool) {
    let app = setup(db.clone()).await;
    let future = (tradocraft_core::today() + chrono::Days::new(30)).to_string();
    let csv = format!(
        "product_code,zone,valid_from,unit_price\n\
         UNIT-200,Z1,{future},1200.50\n\
         UNIT-200,Z2,{future},1300\n"
    );
    let job = run(&app, "zone_prices", &csv, Value::Null, false).await;
    assert_eq!(errors(&job), vec![]);
    assert_eq!(counts(&job), (2, 0, 0));
    let price: rust_decimal::Decimal = sqlx::query_scalar(
        "SELECT unit_price FROM pricing.zone_prices zp JOIN pricing.price_zones z ON z.id = zp.zone_id
         WHERE zp.product_id = $1 AND z.code = 'Z1' AND valid_from = $2::date",
    )
    .bind(uuid::Uuid::parse_str(UNIT_200).unwrap())
    .bind(&future)
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(price.to_string(), "1200.5000");
    // The audit events are those of the price endpoints, on the product.
    let actions: Vec<String> = sqlx::query_scalar(
        "SELECT action FROM audit.events WHERE entity = 'product' AND entity_id = $1
         AND data->>'source' = 'csv_import' ORDER BY action",
    )
    .bind(uuid::Uuid::parse_str(UNIT_200).unwrap())
    .fetch_all(&db)
    .await
    .unwrap();
    assert_eq!(actions, ["price_added", "price_added"]);

    // A planned price can be corrected; the export imports back unchanged.
    let csv = format!("product_code,zone,valid_from,unit_price\nUNIT-200,Z1,{future},1250\n");
    let job = run(&app, "zone_prices", &csv, Value::Null, false).await;
    assert_eq!(counts(&job), (0, 1, 0));
    let exported = export(&app, "zone_prices").await;
    assert_eq!(
        exported.lines().next().unwrap(),
        "product_code,zone,valid_from,unit_price"
    );
    assert!(exported.contains(&format!("UNIT-200,Z1,{future},1250")));
    let job = run(&app, "zone_prices", &exported, Value::Null, false).await;
    assert_eq!(errors(&job), vec![]);
    assert_eq!(
        (job["created"].as_i64(), job["updated"].as_i64()),
        (Some(0), Some(0))
    );

    // A price in effect is history; unknown codes and bad dates are row errors.
    let (code, zone, from, old): (String, String, chrono::NaiveDate, rust_decimal::Decimal) =
        sqlx::query_as(
            "SELECT p.code, z.code, zp.valid_from, zp.unit_price FROM pricing.zone_prices zp
             JOIN products.products p ON p.id = zp.product_id
             JOIN pricing.price_zones z ON z.id = zp.zone_id
             WHERE zp.valid_from <= current_date LIMIT 1",
        )
        .fetch_one(&db)
        .await
        .unwrap();
    let csv = format!(
        "product_code,zone,valid_from,unit_price\n\
         {code},{zone},{from},{}\n\
         NOPE,Z1,{future},1\n\
         UNIT-200,ZX,{future},1\n\
         UNIT-200,Z3,2027-1-1,1\n\
         UNIT-200,Z3,{future},\n",
        old + rust_decimal::Decimal::ONE
    );
    let job = run(&app, "zone_prices", &csv, Value::Null, false).await;
    assert!(has_error(&job, 2, "unit_price", "in effect since"), "{job}");
    assert!(has_error(&job, 3, "product_code", "unknown product"));
    assert!(has_error(&job, 4, "zone", "unknown price zone"));
    assert!(has_error(&job, 5, "valid_from", "YYYY-MM-DD"));
    assert!(has_error(&job, 6, "unit_price", "required"));
    assert_eq!(counts(&job), (0, 0, 0));
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn zone_prices_can_skip_unmatched_products_without_hiding_other_errors(db: PgPool) {
    let (app, blobs) = common::setup_with_blobs(db.clone()).await;
    let future = (tradocraft_core::today() + chrono::Days::new(30)).to_string();
    let csv = format!(
        "product_code,zone,valid_from,unit_price\nUNIT-200,Z1,{future},1200\nNOPE,Z1,{future},1\n"
    );
    let strict = run(&app, "zone_prices", &csv, Value::Null, true).await;
    assert!(has_error(&strict, 3, "product_code", "unknown product"));
    assert_eq!(strict["skipped"], 0);

    let file = upload(&app, "zone-prices.csv", &csv).await;
    for dry_run in [true, false] {
        let (status, job) = call(
            &app,
            ADMIN,
            Method::POST,
            "/api/v1/imports/jobs",
            Some(json!({
                "file_id": file, "entity": "zone_prices", "dry_run": dry_run,
                "skip_unmatched_products": true
            })),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{job}");
        assert_eq!(job["error_count"], 0, "{job}");
        assert_eq!(job["skipped"], 1, "{job}");
        assert_eq!(job["total_rows"], 1, "{job}");
        assert_eq!(counts(&job), (1, 0, 0));
    }
    let audited: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM audit.events
         WHERE entity = 'product' AND action = 'price_added' AND data->>'source' = 'csv_import'",
    )
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(audited, 1);

    let malformed =
        format!("product_code,zone,valid_from,unit_price\nNOPE,ZX,bad-date,\n,Z1,{future},1\n");
    let file = upload(&app, "malformed.csv", &malformed).await;
    let (status, job) = call(
        &app,
        ADMIN,
        Method::POST,
        "/api/v1/imports/jobs",
        Some(json!({
            "file_id": file, "entity": "zone_prices", "dry_run": true,
            "skip_unmatched_products": true
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{job}");
    assert!(has_error(&job, 2, "zone", "unknown price zone"));
    assert!(has_error(&job, 2, "valid_from", "YYYY-MM-DD"));
    assert!(has_error(&job, 2, "unit_price", "required"));
    assert!(has_error(&job, 3, "product_code", "required"));
    assert!(!has_error(&job, 2, "product_code", "unknown product"));
    assert_eq!(job["skipped"], 0);

    let mut big = csv;
    use std::fmt::Write;
    for index in 0..20_001 {
        writeln!(&mut big, "NOPE-{index},Z1,{future},1").unwrap();
    }
    let file = upload(&app, "queued-zone-prices.csv", &big).await;
    let (status, job) = call(
        &app,
        ADMIN,
        Method::POST,
        "/api/v1/imports/jobs",
        Some(json!({
            "file_id": file, "entity": "zone_prices", "dry_run": true,
            "skip_unmatched_products": true
        })),
    )
    .await;
    assert_eq!(status, StatusCode::ACCEPTED, "{job}");
    let id = uuid::Uuid::parse_str(job["id"].as_str().unwrap()).unwrap();
    let claimed = tradocraft_imports::claim_next(&db).await.unwrap().unwrap();
    assert_eq!(claimed.id, id);
    tradocraft_imports::run_claimed(
        &db,
        &blobs,
        &claimed,
        &tradocraft_core::import::Limits::job(),
    )
    .await
    .unwrap();
    let (_, job) = call(
        &app,
        ADMIN,
        Method::GET,
        &format!("/api/v1/imports/jobs/{id}"),
        None,
    )
    .await;
    assert_eq!(job["status"], "done", "{job}");
    assert_eq!(job["error_count"], 0, "{job}");
    assert_eq!(job["skipped"], 20_002, "{job}");
    assert_eq!(counts(&job), (0, 0, 1));
}

// ---------------------------------------------------------------------------------------------
// Fixed values
// ---------------------------------------------------------------------------------------------

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_mapping_can_give_a_field_a_fixed_value(db: PgPool) {
    let app = setup(db.clone()).await;
    let future = (tradocraft_core::today() + chrono::Days::new(60)).to_string();
    let csv = "Article;Price\nUNIT-200;10,5\nPUMP-05;20\n";
    let columns = json!([
        {"column": "Article", "field": "product_code"},
        {"column": "Price", "field": "unit_price"},
        {"value": "Z2", "field": "zone"},
        {"value": future, "field": "valid_from"},
    ]);
    let job = run(&app, "zone_prices", csv, columns.clone(), false).await;
    assert_eq!(errors(&job), vec![]);
    assert_eq!(counts(&job), (2, 0, 0));
    let n: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM pricing.zone_prices zp JOIN pricing.price_zones z ON z.id = zp.zone_id
         WHERE z.code = 'Z2' AND zp.valid_from = $1::date",
    )
    .bind(&future)
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(n, 2);

    // A saved mapping keeps its fixed values; the old shape is unchanged.
    let (status, saved) = call(
        &app,
        ADMIN,
        Method::PUT,
        "/api/v1/imports/mappings",
        Some(json!({"entity": "zone_prices", "name": "Planned", "columns": columns})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    assert_eq!(saved["columns"][2], json!({"value": "Z2", "field": "zone"}));
    assert_eq!(
        saved["columns"][0],
        json!({"column": "Article", "field": "product_code"})
    );

    // Exactly one of column and value; a fixed field may not also be a file column.
    for bad in [
        json!([{"field": "zone"}]),
        json!([{"column": "A", "value": "Z1", "field": "zone"}]),
        json!([{"value": " ", "field": "zone"}]),
        json!([{"column": "Zone", "field": "zone"}, {"value": "Z1", "field": "zone"}]),
    ] {
        let file = upload(&app, "f.csv", csv).await;
        let (status, body) = call(
            &app,
            ADMIN,
            Method::POST,
            "/api/v1/imports/jobs",
            Some(
                json!({"file_id": file, "entity": "zone_prices", "columns": bad, "dry_run": true}),
            ),
        )
        .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{bad}: {body}");
    }
    // A fixed value that does not parse is a row error on every row, like a bad cell.
    let columns = json!([
        {"column": "Article", "field": "product_code"},
        {"value": "ten", "field": "unit_price"},
        {"value": "Z2", "field": "zone"},
        {"value": future, "field": "valid_from"},
    ]);
    let job = run(&app, "zone_prices", csv, columns, true).await;
    assert!(has_error(&job, 2, "unit_price", "not a number"), "{job}");
    assert!(has_error(&job, 3, "unit_price", "not a number"));
}

// ---------------------------------------------------------------------------------------------
// Price list items
// ---------------------------------------------------------------------------------------------

async fn create_list(app: &axum::Router, code: &str, settings: Value) -> String {
    let (status, list) = call(
        app,
        ADMIN,
        Method::POST,
        "/api/v1/price-lists",
        Some(
            json!({"code": code, "name": "Import test", "valid_from": "2027-01-01",
                    "settings": settings}),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{list}");
    list["id"].as_str().unwrap().to_string()
}

async fn groups(app: &axum::Router, list: &str) -> Vec<Value> {
    let (status, groups) = call(
        app,
        ADMIN,
        Method::GET,
        &format!("/api/v1/price-lists/{list}/groups"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    groups.as_array().unwrap().clone()
}

async fn items(app: &axum::Router, list: &str) -> Vec<Value> {
    let (status, items) = call(
        app,
        ADMIN,
        Method::GET,
        &format!("/api/v1/price-lists/{list}/items"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    items.as_array().unwrap().clone()
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn price_list_items_build_the_group_tree_from_positions(db: PgPool) {
    let app = setup(db.clone()).await;
    let list = create_list(&app, "PL-A", json!({})).await;

    // Two group levels (the default). Group 1.1 has two titles in nl: the lower position wins.
    // Group 2 is named by a short position. Group 1.2 has no title at all.
    let csv = "price_list,product_code,position,group_title_nl,group_title_fr,net,hidden\n\
               PL-A,UNIT-100,1.1.10,Late title,,false,\n\
               PL-A,UNIT-200,1.1.2.,Early title,Titre,,\n\
               PL-A,PUMP-05,1.2.1,,,true,\n\
               PL-A,BOLT-M8,2,Position,,,true\n";
    let job = run(&app, "price_list_items", csv, Value::Null, false).await;
    assert_eq!(errors(&job), vec![]);
    assert_eq!(counts(&job), (4, 0, 0));
    let g = groups(&app, &list).await;
    assert_eq!(g.len(), 4, "groups 1, 1.1, 1.2 and 2: {g:?}");
    let top1 = g
        .iter()
        .find(|g| g["parent_id"].is_null() && g["sort_order"] == 1)
        .unwrap();
    let g11 = g
        .iter()
        .find(|x| x["parent_id"] == top1["id"] && x["sort_order"] == 1)
        .unwrap();
    assert_eq!(g11["title"], json!({"nl": "Early title", "fr": "Titre"}));
    assert_eq!(g11["show_title"], true);
    let g12 = g
        .iter()
        .find(|x| x["parent_id"] == top1["id"] && x["sort_order"] == 2)
        .unwrap();
    assert_eq!(g12["title"], json!({}));
    assert_eq!(
        g12["show_title"], false,
        "an untitled new group prints no title"
    );
    assert_eq!(top1["show_title"], false);
    let top2 = g
        .iter()
        .find(|g| g["parent_id"].is_null() && g["sort_order"] == 2)
        .unwrap();
    assert_eq!(top2["title"], json!({"nl": "Position"}));
    let it = items(&app, &list).await;
    let item = |code: &str| {
        it.iter()
            .find(|i| i["product_code"] == code)
            .unwrap()
            .clone()
    };
    assert_eq!(item("UNIT-200")["sort_key"], "2");
    assert_eq!(item("UNIT-200")["group_id"], g11["id"]);
    assert_eq!(item("PUMP-05")["net"], true);
    assert_eq!(item("BOLT-M8")["sort_key"], "");
    assert_eq!(item("BOLT-M8")["hidden"], true);
    assert_eq!(item("BOLT-M8")["group_id"], top2["id"]);

    // Its own export imports back unchanged; the same file too.
    let exported = export(&app, "price_list_items").await;
    assert_eq!(
        exported.lines().next().unwrap(),
        "price_list,product_code,position,group_title_fr,group_title_nl,price_on_request,net,indicative,hidden"
    );
    assert!(exported.contains("PL-A,UNIT-200,1.1.2,Titre,Early title,false,false,false,false"));
    let job = run(&app, "price_list_items", &exported, Value::Null, false).await;
    assert_eq!(errors(&job), vec![]);
    assert_eq!(counts(&job), (0, 0, 4));
    let job = run(&app, "price_list_items", csv, Value::Null, false).await;
    assert_eq!(counts(&job), (0, 0, 4));

    // Moving an item and retitling a group are updates; nothing is deleted.
    let csv = "price_list,product_code,position,group_title_nl\n\
               PL-A,UNIT-100,1.2.5,Second\n";
    let job = run(&app, "price_list_items", csv, Value::Null, false).await;
    assert_eq!(counts(&job), (0, 1, 0));
    assert_eq!(items(&app, &list).await.len(), 4);
    let g = groups(&app, &list).await;
    assert_eq!(g.len(), 4);
    assert!(g.iter().any(|x| x["title"] == json!({"nl": "Second"})));

    // Unknown list or product, bad positions, a new item without a position.
    let csv = "price_list,product_code,position\n\
               NOPE,UNIT-100,1.1\n\
               PL-A,NOPE,1.1\n\
               PL-A,PUMP-05,A.1\n\
               PL-A,FRAME-A,\n\
               PL-A,PROFILE-40,1..2\n";
    let job = run(&app, "price_list_items", csv, Value::Null, true).await;
    assert!(
        has_error(&job, 2, "price_list", "unknown price list"),
        "{job}"
    );
    assert!(has_error(&job, 3, "product_code", "unknown product"));
    assert!(has_error(&job, 4, "position", "not a whole number"));
    assert!(has_error(&job, 5, "position", "required for a new item"));
    assert!(has_error(&job, 6, "position", "empty segment"));
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_list_settings_decide_how_positions_and_titles_are_read(db: PgPool) {
    let app = setup(db.clone()).await;
    // The settings are validated by the API.
    let (status, _) = call(
        &app,
        ADMIN,
        Method::POST,
        "/api/v1/price-lists",
        Some(
            json!({"code": "BAD", "name": "x", "valid_from": "2027-01-01",
                    "settings": {"import_group_levels": 5}}),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    let list = create_list(
        &app,
        "PL-B",
        json!({"import_group_levels": 1, "import_title_conflict": "first_row",
               "import_short_position": "error"}),
    )
    .await;
    let csv = "price_list,product_code,position,group_title_en\n\
               PL-B,UNIT-100,3.10,First\n\
               PL-B,UNIT-200,3.2,Second\n";
    let job = run(&app, "price_list_items", csv, Value::Null, false).await;
    assert_eq!(errors(&job), vec![]);
    let g = groups(&app, &list).await;
    assert_eq!(g.len(), 1);
    assert_eq!(g[0]["title"], json!({"en": "First"}));
    let it = items(&app, &list).await;
    assert!(it.iter().any(|i| i["sort_key"] == "10"));

    create_list(
        &app,
        "PL-C",
        json!({"import_group_levels": 2, "import_title_conflict": "error",
               "import_short_position": "error"}),
    )
    .await;
    let csv = "price_list,product_code,position,group_title_en\n\
               PL-C,UNIT-100,1.1.1,One\n\
               PL-C,UNIT-200,1.1.2,Two\n\
               PL-C,PUMP-05,4,Short\n";
    let job = run(&app, "price_list_items", csv, Value::Null, true).await;
    assert!(
        has_error(&job, 3, "position", "differs from line 2"),
        "{job}"
    );
    assert!(has_error(&job, 4, "position", "at least 2 segments"));
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn contact_import_matches_email_and_validates_customer(db: PgPool) {
    let app = setup(db.clone()).await;
    let csv = "email,customer_code,first_name,last_name,phone\n\
               NEW-PERSON@example.com,C0001,Marie,Peeters,+32 475 12 34 56\n";
    let preview = run(&app, "contacts", csv, Value::Null, true).await;
    assert_eq!(errors(&preview), vec![]);
    assert_eq!(counts(&preview), (1, 0, 0));
    let created = run(&app, "contacts", csv, Value::Null, false).await;
    assert_eq!(counts(&created), (1, 0, 0));
    let repeated = run(&app, "contacts", csv, Value::Null, false).await;
    assert_eq!(counts(&repeated), (0, 0, 1));
    let updated = run(
        &app,
        "contacts",
        "email,first_name\nnew-person@example.com,Maria\n",
        Value::Null,
        false,
    )
    .await;
    assert_eq!(counts(&updated), (0, 1, 0));
    let invalid = run(
        &app,
        "contacts",
        "email,customer_code,last_name\nnew-person@example.com,C0002,Changed\nother@example.com,UNKNOWN,Other\n",
        Value::Null,
        false,
    )
    .await;
    assert!(has_error(&invalid, 2, "customer_code", "another customer"));
    assert!(has_error(&invalid, 3, "customer_code", "unknown"));
    assert!(export(&app, "contacts")
        .await
        .contains("new-person@example.com,C0001,Maria,Peeters"));
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn supplier_import_matches_code_and_checks_terms(db: PgPool) {
    let app = setup(db.clone()).await;
    let csv = "code,name,country,currency,payment_terms_days\nnew-supplier,Parts BV,be,eur,45\n";
    let created = run(&app, "suppliers", csv, Value::Null, false).await;
    assert_eq!(errors(&created), vec![]);
    assert_eq!(counts(&created), (1, 0, 0));
    let repeated = run(&app, "suppliers", csv, Value::Null, false).await;
    assert_eq!(counts(&repeated), (0, 0, 1));
    let updated = run(
        &app,
        "suppliers",
        "code,payment_terms_days\nNEW-SUPPLIER,60\n",
        Value::Null,
        false,
    )
    .await;
    assert_eq!(counts(&updated), (0, 1, 0));
    let invalid = run(
        &app,
        "suppliers",
        "code,payment_terms_days\nNEW-SUPPLIER,-1\n",
        Value::Null,
        false,
    )
    .await;
    assert!(has_error(&invalid, 2, "payment_terms_days", "negative"));
    let stored: i32 =
        sqlx::query_scalar("SELECT payment_terms_days FROM purchasing.suppliers WHERE company_id = '00000000-0000-7000-8000-000000000001' AND code = 'NEW-SUPPLIER'")
            .fetch_one(&db)
            .await
            .unwrap();
    assert_eq!(stored, 60);
}

async fn opening_stock_report(app: &axum::Router, warehouse: &str) -> Value {
    let (status, report) = call(
        app,
        ADMIN,
        Method::POST,
        "/api/v1/custom-reports/run",
        Some(json!({"definition": {
            "object": "stock",
            "columns": [
                {"field": "stock.product_code"},
                {"field": "stock.location"},
                {"field": "stock.on_hand"}
            ],
            "filters": [{"field": "stock.warehouse", "op": "eq", "value": warehouse}],
            "sort": [{"column": "stock.location", "dir": "asc"}]
        }})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{report}");
    report["rows"].clone()
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn stock_opening_balances_reconcile_with_current_stock_report(db: PgPool) {
    let app = setup(db.clone()).await;
    let (status, warehouse) = call(
        &app,
        ADMIN,
        Method::POST,
        "/api/v1/inventory/warehouses",
        Some(json!({"code": "WH1", "name": "Opening stock warehouse"})),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{warehouse}");
    let location = warehouse["locations"][0]["id"].as_str().unwrap();
    let location = uuid::Uuid::parse_str(location).unwrap();
    let (status, shelf) = call(
        &app,
        ADMIN,
        Method::POST,
        "/api/v1/inventory/locations",
        Some(json!({"warehouse_id": warehouse["id"], "code": "SHELF"})),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{shelf}");
    let shelf = uuid::Uuid::parse_str(shelf["id"].as_str().unwrap()).unwrap();
    let product: String = sqlx::query_scalar(
        "SELECT code FROM products.products WHERE id = '00000000-0000-7000-8000-000000000307'",
    )
    .fetch_one(&db)
    .await
    .unwrap();
    let entity = "stock_opening_balances";
    let header = "product_code,warehouse_code,location_code,quantity";
    let csv = format!("{header}\n{product},WH1,MAIN,12.5\n{product},WH1,SHELF,3.0625\n");
    let invalid = format!("{csv}{product},WH1,MISSING,1\n");

    let preview = run(&app, entity, &csv, Value::Null, true).await;
    assert_eq!(counts(&preview), (2, 0, 0));
    assert!(errors(&preview).is_empty());
    assert_eq!(opening_stock_report(&app, "WH1").await, json!([]));
    let rejected = run(&app, entity, &invalid, Value::Null, false).await;
    assert!(has_error(&rejected, 4, "location_code", "active internal"));
    let before: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM inventory.stock_moves WHERE to_location_id IN ($1, $2)",
    )
    .bind(location)
    .bind(shelf)
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(before, 0);

    let applied = run(&app, entity, &csv, Value::Null, false).await;
    assert!(errors(&applied).is_empty());
    assert_eq!(counts(&applied), (2, 0, 0));
    let expected = json!([[product, "WH1/MAIN", 12.5], [product, "WH1/SHELF", 3.0625]]);
    assert_eq!(opening_stock_report(&app, "WH1").await, expected);

    let repeated = run(&app, entity, &csv, Value::Null, false).await;
    assert_eq!(counts(&repeated), (0, 0, 2));
    assert!(errors(&repeated).is_empty());
    assert_eq!(opening_stock_report(&app, "WH1").await, expected);
    let changed = run(&app, entity, &csv.replace("12.5", "13"), Value::Null, false).await;
    assert!(has_error(&changed, 2, "quantity", "already been posted"));

    let moves: Vec<(String, String, String)> = sqlx::query_as(
        "SELECT kind, reason, quantity::text FROM inventory.stock_moves m WHERE to_location_id IN ($1, $2) ORDER BY m.quantity DESC",
    )
    .bind(location)
    .bind(shelf)
    .fetch_all(&db)
    .await
    .unwrap();
    assert_eq!(
        moves,
        vec![
            (
                "adjustment".into(),
                "opening_balance".into(),
                "12.5000".into()
            ),
            (
                "adjustment".into(),
                "opening_balance".into(),
                "3.0625".into()
            ),
        ]
    );
    let balance: String = sqlx::query_scalar(
        "SELECT quantity::text FROM inventory.stock_balances WHERE location_id = $1",
    )
    .bind(location)
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(balance, "12.5000");
    assert!(export(&app, entity)
        .await
        .contains(&format!("{product},WH1,MAIN,12.5")));
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn lot_opening_balances_post_distinct_lots_and_preserve_expiry(db: PgPool) {
    let app = setup(db.clone()).await;
    let (status, warehouse) = call(
        &app,
        ADMIN,
        Method::POST,
        "/api/v1/inventory/warehouses",
        Some(json!({"code": "WH1", "name": "Opening stock warehouse"})),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{warehouse}");
    let (status, shelf) = call(
        &app,
        ADMIN,
        Method::POST,
        "/api/v1/inventory/locations",
        Some(json!({"warehouse_id": warehouse["id"], "code": "SHELF"})),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{shelf}");
    let (product_id, product): (uuid::Uuid, String) = sqlx::query_as(
        "UPDATE products.products SET tracking = 'lot'
         WHERE id = '00000000-0000-7000-8000-000000000309' RETURNING id, code",
    )
    .fetch_one(&db)
    .await
    .unwrap();

    let entity = "lot_opening_balances";
    let header = "product_code,warehouse_code,location_code,lot_number,expiry_date,quantity";
    let csv = format!("{header}\n{product},WH1,MAIN,LOT-A,2028-08-31,12.5\n{product},WH1,MAIN,LOT-B,,3.0625\n{product},WH1,SHELF,LOT-A,,2\n");

    let preview = run(&app, entity, &csv, Value::Null, true).await;
    assert!(errors(&preview).is_empty());
    assert_eq!(counts(&preview), (3, 0, 0));
    let invalid_date = csv.replace("2028-08-31", "2028-02-31");
    let rejected = run(&app, entity, &invalid_date, Value::Null, true).await;
    assert!(has_error(&rejected, 2, "expiry_date", "YYYY-MM-DD"));
    let conflicting = csv.replace("SHELF,LOT-A,,", "SHELF,LOT-A,2028-09-01,");
    let rejected = run(&app, entity, &conflicting, Value::Null, false).await;
    assert!(has_error(&rejected, 4, "expiry_date", "conflicting"));
    assert_eq!(opening_stock_report(&app, "WH1").await, json!([]));
    let lot_count: i64 =
        sqlx::query_scalar("SELECT count(*) FROM inventory.lots WHERE product_id = $1")
            .bind(product_id)
            .fetch_one(&db)
            .await
            .unwrap();
    assert_eq!(lot_count, 0);

    let applied = run(&app, entity, &csv, Value::Null, false).await;
    assert!(errors(&applied).is_empty());
    assert_eq!(counts(&applied), (3, 0, 0));
    let report = opening_stock_report(&app, "WH1").await;
    assert_eq!(
        report,
        json!([[product, "WH1/MAIN", 15.5625], [product, "WH1/SHELF", 2.0]])
    );

    let retried = run(&app, entity, &csv, Value::Null, false).await;
    assert!(errors(&retried).is_empty());
    assert_eq!(counts(&retried), (0, 0, 3));
    assert_eq!(opening_stock_report(&app, "WH1").await, report);
    let differing_expiry = csv.replace("2028-08-31", "2028-09-01");
    let rejected = run(&app, entity, &differing_expiry, Value::Null, false).await;
    assert!(has_error(&rejected, 2, "expiry_date", "different"));

    let moves: Vec<(String, Option<String>, String)> = sqlx::query_as(
        "SELECT l.lot_number, l.expiry_date::text, m.quantity::text FROM inventory.stock_moves m
         JOIN inventory.lots l ON l.id = m.lot_id AND l.company_id = m.company_id
         WHERE m.product_id = $1 AND m.reason = 'opening_balance'
         ORDER BY l.lot_number, m.quantity DESC",
    )
    .bind(product_id)
    .fetch_all(&db)
    .await
    .unwrap();
    assert_eq!(
        moves,
        [
            ("LOT-A".into(), Some("2028-08-31".into()), "12.5000".into()),
            ("LOT-A".into(), Some("2028-08-31".into()), "2.0000".into()),
            ("LOT-B".into(), None, "3.0625".into()),
        ]
    );
    let exported = export(&app, entity).await;
    assert!(exported.contains(&format!("{product},WH1,MAIN,LOT-A,2028-08-31,12.5")));
    assert!(exported.contains(&format!("{product},WH1,MAIN,LOT-B,,3.0625")));
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn serial_opening_balances_register_reconcile_and_retry(db: PgPool) {
    let app = setup(db.clone()).await;
    let (status, warehouse) = call(
        &app,
        ADMIN,
        Method::POST,
        "/api/v1/inventory/warehouses",
        Some(json!({"code": "WH1", "name": "Opening stock warehouse"})),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{warehouse}");
    let main = &warehouse["locations"][0]["id"];
    let (status, shelf) = call(
        &app,
        ADMIN,
        Method::POST,
        "/api/v1/inventory/locations",
        Some(json!({"warehouse_id": warehouse["id"], "code": "SHELF"})),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{shelf}");
    let product_id = "00000000-0000-7000-8000-000000000303";
    let product: String =
        sqlx::query_scalar("SELECT code FROM products.products WHERE id = $1::uuid")
            .bind(product_id)
            .fetch_one(&db)
            .await
            .unwrap();
    let (status, registered) = call(
        &app,
        ADMIN,
        Method::POST,
        &format!("/api/v1/products/{product_id}/serials"),
        Some(json!({"serial_number": "OPEN-EXISTING"})),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{registered}");
    let (status, received) = call(
        &app,
        ADMIN,
        Method::POST,
        "/api/v1/inventory/receipts",
        Some(json!({"id": uuid::Uuid::now_v7(), "product_id": product_id,
                    "location_id": shelf["id"], "quantity": "1", "serial_number": "OPEN-STOCKED"})),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{received}");

    let entity = "serial_opening_balances";
    let header = "product_code,warehouse_code,location_code,serial_number";
    let csv = format!("{header}\n{product},WH1,MAIN,OPEN-NEW\n{product},WH1,SHELF,OPEN-EXISTING\n");
    let before = opening_stock_report(&app, "WH1").await;
    assert_eq!(before, json!([[product, "WH1/SHELF", 1.0]]));
    let preview = run(&app, entity, &csv, Value::Null, true).await;
    assert!(errors(&preview).is_empty());
    assert_eq!(counts(&preview), (2, 0, 0));

    let duplicate = format!("{csv}{product},WH1,SHELF,OPEN-NEW\n");
    let rejected = run(&app, entity, &duplicate, Value::Null, false).await;
    assert!(has_error(&rejected, 4, "product_code", "appears twice"));
    let occupied = format!("{csv}{product},WH1,MAIN,OPEN-STOCKED\n");
    let rejected = run(&app, entity, &occupied, Value::Null, false).await;
    assert!(has_error(&rejected, 4, "serial_number", "already stocked"));
    assert_eq!(opening_stock_report(&app, "WH1").await, before);
    let new_units: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM engineering.serial_units WHERE product_id = $1::uuid AND serial_number = 'OPEN-NEW'",
    )
    .bind(product_id)
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(new_units, 0);

    let applied = run(&app, entity, &csv, Value::Null, false).await;
    assert!(errors(&applied).is_empty());
    assert_eq!(counts(&applied), (2, 0, 0));
    let expected = json!([[product, "WH1/MAIN", 1.0], [product, "WH1/SHELF", 2.0]]);
    assert_eq!(opening_stock_report(&app, "WH1").await, expected);

    let retried = run(&app, entity, &csv, Value::Null, false).await;
    assert!(errors(&retried).is_empty());
    assert_eq!(counts(&retried), (0, 0, 2));
    assert_eq!(opening_stock_report(&app, "WH1").await, expected);
    let changed = csv.replace("MAIN,OPEN-NEW", "SHELF,OPEN-NEW");
    let rejected = run(&app, entity, &changed, Value::Null, false).await;
    assert!(has_error(
        &rejected,
        2,
        "location_code",
        "already been posted"
    ));

    let stock: Vec<(String, uuid::Uuid, uuid::Uuid, String)> = sqlx::query_as(
        "SELECT u.serial_number, u.id, s.location_id, m.quantity::text FROM inventory.stock_moves m
         JOIN engineering.serial_units u ON u.id = m.serial_unit_id AND u.company_id = m.company_id
         JOIN inventory.serial_stock s ON s.serial_unit_id = u.id AND s.company_id = u.company_id
         WHERE m.product_id = $1::uuid AND m.kind = 'receipt' AND m.reason = 'opening_balance'
         ORDER BY u.serial_number",
    )
    .bind(product_id)
    .fetch_all(&db)
    .await
    .unwrap();
    assert_eq!(stock.len(), 2);
    assert_eq!(stock[0].0, "OPEN-EXISTING");
    assert_eq!(stock[0].1.to_string(), registered["unit"]["id"]);
    assert_eq!(stock[0].2.to_string(), shelf["id"]);
    assert_eq!(stock[0].3, "1.0000");
    assert_eq!(stock[1].0, "OPEN-NEW");
    assert_eq!(stock[1].2.to_string(), *main);
    assert_eq!(stock[1].3, "1.0000");
    let exported = export(&app, entity).await;
    assert!(exported.contains(&format!("{product},WH1,MAIN,OPEN-NEW")));
    assert!(exported.contains(&format!("{product},WH1,SHELF,OPEN-EXISTING")));
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn open_sales_orders_group_lines_validate_and_retry(db: PgPool) {
    let app = setup(db.clone()).await;
    let entity = "open_sales_orders";
    let header = "source_order_number,line_number,customer_code,order_date,currency,customer_reference,vat_regime,product_code,quantity,unit_price,vat_rate";
    let line1 = "LEGACY-17,1,C0001,2026-12-01,EUR,PO-42,domestic,UNIT-100,2,12.34,21";
    let line2 = "LEGACY-17,2,C0001,2026-12-01,EUR,PO-42,domestic,UNIT-200,1,6.32,21";
    let file = format!("{header}\n{line1}\n{line2}\n");

    let malformed = file.replace("1,6.32,21", "1,6.32123,21");
    let rejected = run(&app, entity, &malformed, Value::Null, false).await;
    assert!(
        has_error(&rejected, 3, "unit_price", "decimal places"),
        "{rejected}"
    );

    let wrong_customer = file.replace("LEGACY-17,2,C0001", "LEGACY-17,2,C0002");
    let rejected = run(&app, entity, &wrong_customer, Value::Null, true).await;
    assert!(
        has_error(&rejected, 3, "", "identical order details"),
        "{rejected}"
    );

    let preview = run(&app, entity, &file, Value::Null, true).await;
    assert_eq!(counts(&preview), (2, 0, 0), "{preview}");
    let count: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM sales.orders WHERE source_order_number = 'LEGACY-17'",
    )
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(count, 0);

    let imported = run(&app, entity, &file, Value::Null, false).await;
    assert_eq!(counts(&imported), (2, 0, 0), "{imported}");
    let (status, list) = call(&app, ADMIN, Method::GET, "/api/v1/orders?q=LEGACY-17", None).await;
    assert_eq!(status, StatusCode::OK, "{list}");
    assert_eq!(list["total"], 1);
    let summary = &list["items"][0];
    assert_eq!(summary["status"], "confirmed");
    assert_eq!(summary["source_order_number"], "LEGACY-17");
    assert!(summary["quotation_id"].is_null());
    let id = summary["id"].as_str().unwrap();
    let (status, detail) = call(
        &app,
        ADMIN,
        Method::GET,
        &format!("/api/v1/orders/{id}"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{detail}");
    assert_eq!(detail["lines"].as_array().unwrap().len(), 2);
    assert_eq!(detail["order"]["subtotal"], "31.00");
    assert_eq!(detail["vat_total"], "6.51");
    assert_eq!(detail["order"]["total"], "37.51");

    sqlx::query("UPDATE crm.customers SET street = 'New Street' WHERE code = 'C0001'")
        .execute(&db)
        .await
        .unwrap();
    let street: String = sqlx::query_scalar(
        "SELECT street FROM sales.order_customer_snapshots WHERE order_id = $1::uuid",
    )
    .bind(id)
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(street, "Havenlaan 10");

    let retry = run(&app, entity, &file, Value::Null, false).await;
    assert_eq!(counts(&retry), (0, 0, 2), "{retry}");
    let changed = run(
        &app,
        entity,
        &file.replace("1,6.32,21", "1,7.00,21"),
        Value::Null,
        false,
    )
    .await;
    assert!(has_error(&changed, 3, "", "different values"), "{changed}");
    let added = run(
        &app,
        entity,
        &file.replace("LEGACY-17,2", "LEGACY-17,3"),
        Value::Null,
        false,
    )
    .await;
    assert!(
        has_error(&added, 3, "line_number", "already imported"),
        "{added}"
    );

    let exported = export(&app, entity).await;
    let retry = run(&app, entity, &exported, Value::Null, true).await;
    assert_eq!(counts(&retry), (0, 0, 2), "{retry}");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn open_quotations_are_searchable_convertible_and_retryable(db: PgPool) {
    let app = setup(db.clone()).await;
    let entity = "open_quotations";
    let header = "source_quotation_number,line_number,customer_code,quote_date,valid_until,status,currency,vat_regime,notes,product_code,quantity,unit_price,vat_rate";
    let first =
        "LEGACY-Q17,1,C0001,2026-12-01,2027-01-15,sent,EUR,domestic,Offer,UNIT-100,2,12.34,21";
    let second =
        "LEGACY-Q17,2,C0001,2026-12-01,2027-01-15,sent,EUR,domestic,Offer,UNIT-200,1,6.32,21";
    let draft = "LEGACY-Q18,1,C0001,2026-12-01,2027-01-15,draft,EUR,domestic,,UNIT-100,1,10,21";
    let file = format!("{header}\n{second}\n{draft}\n{first}\n");

    let invalid = file.replace("LEGACY-Q17,1,C0001", "LEGACY-Q17,1,C0002");
    let result = run(&app, entity, &invalid, Value::Null, false).await;
    assert!(
        has_error(&result, 4, "", "identical quotation details"),
        "{result}"
    );
    let invalid = file.replace(
        "LEGACY-Q18,1,C0001,2026-12-01,2027-01-15,draft",
        "LEGACY-Q18,1,C0001,2026-12-01,2026-11-01,accepted",
    );
    let result = run(&app, entity, &invalid, Value::Null, true).await;
    assert!(
        has_error(&result, 3, "valid_until", "on or after"),
        "{result}"
    );
    assert!(has_error(&result, 3, "status", "draft or sent"), "{result}");

    let preview = run(&app, entity, &file, Value::Null, true).await;
    assert_eq!(counts(&preview), (3, 0, 0), "{preview}");
    let count: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM sales.quotations WHERE source_quotation_number IS NOT NULL",
    )
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(count, 0);
    let imported = run(&app, entity, &file, Value::Null, false).await;
    assert_eq!(counts(&imported), (3, 0, 0), "{imported}");

    let (_, list) = call(
        &app,
        ADMIN,
        Method::GET,
        "/api/v1/quotations?q=LEGACY-Q17",
        None,
    )
    .await;
    assert_eq!(list["total"], 1, "{list}");
    let id = list["items"][0]["id"].as_str().unwrap();
    let (status, quote) = call(
        &app,
        ADMIN,
        Method::GET,
        &format!("/api/v1/quotations/{id}"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{quote}");
    assert_eq!(quote["status"], "sent");
    assert!(quote["sent_at"].is_null());
    assert_eq!(quote["subtotal"], "31.00");
    assert_eq!(quote["vat_total"], "6.51");
    assert_eq!(quote["total"], "37.51");
    assert_eq!(quote["lines"][0]["product_code"], "UNIT-100");
    assert_eq!(quote["lines"][1]["product_code"], "UNIT-200");

    let (_, list) = call(
        &app,
        ADMIN,
        Method::GET,
        "/api/v1/quotations?q=LEGACY-Q18",
        None,
    )
    .await;
    assert_eq!(list["items"][0]["status"], "draft", "{list}");
    let (status, converted) = call(
        &app,
        ADMIN,
        Method::POST,
        &format!("/api/v1/quotations/{id}/convert"),
        Some(json!({"customer_reference": "LEGACY-PO", "notes": ""})),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{converted}");
    assert_eq!(converted["order"]["quotation_id"], id);

    let exported = export(&app, entity).await;
    let retry = run(&app, entity, &exported, Value::Null, false).await;
    assert_eq!(counts(&retry), (0, 0, 3), "{retry}");
    let changed = run(
        &app,
        entity,
        &file.replace("1,6.32,21", "1,7,21"),
        Value::Null,
        false,
    )
    .await;
    assert!(has_error(&changed, 2, "", "different values"), "{changed}");
    let added = run(
        &app,
        entity,
        &file.replace("LEGACY-Q17,2", "LEGACY-Q17,3"),
        Value::Null,
        false,
    )
    .await;
    assert!(
        has_error(&added, 2, "line_number", "already imported"),
        "{added}"
    );
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn open_helpdesk_tickets_import_without_notifications_and_retry(db: PgPool) {
    let app = setup(db.clone()).await;
    let (status, rule) = call(
        &app, ADMIN, Method::POST, "/api/v1/helpdesk/automation/rules",
        Some(json!({
            "name": "Notify on creation", "trigger": "created", "conditions": {},
            "actions": [
                {"kind": "set_priority", "value": "urgent"},
                {"kind": "send_email", "recipient": "customer", "subject": "New ticket", "body": "Hello"}
            ]
        })),
    ).await;
    assert_eq!(status, StatusCode::CREATED, "{rule}");

    let entity = "open_helpdesk_tickets";
    let header = "source_ticket_number,subject,status,priority,customer_code,category,contact_name,contact_email,language,body";
    let row = "LEGACY-T17,Pump stops,pending_customer,high,C0001,service,Ada,ADA@example.com,,Awaiting diagnostic readings.";
    let file = format!("{header}\n{row}\n");
    let invalid = file.replace("pending_customer,high,C0001", "closed,high,C9999");
    let invalid = run(&app, entity, &invalid, Value::Null, false).await;
    assert!(
        has_error(&invalid, 2, "status", "pending_customer"),
        "{invalid}"
    );
    let missing_customer = run(
        &app,
        entity,
        &file.replace("C0001", "C9999"),
        Value::Null,
        false,
    )
    .await;
    assert!(
        has_error(&missing_customer, 2, "customer_code", "active customer"),
        "{missing_customer}"
    );

    let preview = run(&app, entity, &file, Value::Null, true).await;
    assert_eq!(counts(&preview), (1, 0, 0), "{preview}");
    let (status, list) = call(
        &app,
        ADMIN,
        Method::GET,
        "/api/v1/tickets?q=LEGACY-T17",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{list}");
    assert_eq!(list["total"], 0);

    let imported = run(&app, entity, &file, Value::Null, false).await;
    assert_eq!(counts(&imported), (1, 0, 0), "{imported}");
    let (_, list) = call(
        &app,
        ADMIN,
        Method::GET,
        "/api/v1/tickets?q=LEGACY-T17",
        None,
    )
    .await;
    assert_eq!(list["total"], 1, "{list}");
    let id = list["items"][0]["id"].as_str().unwrap();
    let (status, result) = call(
        &app,
        ADMIN,
        Method::GET,
        &format!("/api/v1/tickets/{id}"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{result}");
    let ticket = &result["ticket"];
    assert_eq!(ticket["subject"], "Pump stops");
    assert_eq!(ticket["status"], "pending_customer");
    assert_eq!(ticket["priority"], "high");
    assert_eq!(ticket["customer_name"], "Alpha Installaties NV");
    assert_eq!(ticket["contact_email"], "ada@example.com");
    assert_eq!(ticket["language"], "nl");
    assert!(ticket["sla"]["first_response"]["due_at"].is_null());
    assert!(ticket["sla"]["resolution"]["due_at"].is_null());
    assert_eq!(result["articles"].as_array().unwrap().len(), 1);
    assert_eq!(result["articles"][0]["kind"], "note");
    assert_eq!(
        result["articles"][0]["body"],
        "Awaiting diagnostic readings."
    );
    let outbox: i64 = sqlx::query_scalar("SELECT count(*) FROM core.mail_outbox")
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(outbox, 0);

    let (status, result) = call(
        &app,
        ADMIN,
        Method::POST,
        &format!("/api/v1/tickets/{id}/status"),
        Some(json!({"status": "open"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{result}");
    let exported = export(&app, entity).await;
    let retry = run(&app, entity, &exported, Value::Null, false).await;
    assert_eq!(counts(&retry), (0, 0, 1), "{retry}");
    let (_, detail) = call(
        &app,
        ADMIN,
        Method::GET,
        &format!("/api/v1/tickets/{id}"),
        None,
    )
    .await;
    assert_eq!(detail["ticket"]["status"], "open");
    assert!(detail["ticket"]["sla"]["resolution"]["due_at"].is_string());
    let changed = run(
        &app,
        entity,
        &file.replace("Pump stops", "Different subject"),
        Value::Null,
        false,
    )
    .await;
    assert!(has_error(&changed, 2, "", "different values"), "{changed}");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn open_sales_orders_of_a_blocked_customer_are_refused(db: PgPool) {
    let app = setup(db.clone()).await;
    let file = "source_order_number,line_number,customer_code,order_date,currency,customer_reference,vat_regime,product_code,quantity,unit_price,vat_rate\n\
                LEGACY-18,1,C0001,2026-12-01,EUR,PO-42,domestic,UNIT-100,2,12.34,21\n";
    sqlx::query("UPDATE crm.customers SET blocked = true, blocked_reason = 'Credit stop' WHERE code = 'C0001'")
        .execute(&db)
        .await
        .unwrap();
    let job = run(&app, "open_sales_orders", file, Value::Null, true).await;
    assert!(
        has_error(
            &job,
            2,
            "customer_code",
            "blocked: no new orders (Credit stop)"
        ),
        "{job}"
    );
    sqlx::query(
        "UPDATE crm.customers SET blocked = false, blocked_reason = '', delivery_country_code = 'NL' WHERE code = 'C0001'",
    )
    .execute(&db)
    .await
    .unwrap();
    let job = run(&app, "open_sales_orders", file, Value::Null, false).await;
    assert_eq!(counts(&job), (1, 0, 0), "{job}");
    let country: String = sqlx::query_scalar("SELECT delivery_country_code::text FROM sales.orders WHERE source_order_number = 'LEGACY-18'").fetch_one(&db).await.unwrap();
    // A delivery country without delivery lines is no delivery address (ADR 0120): the order
    // takes the main country, as its delivery note takes the main address.
    let main: String =
        sqlx::query_scalar("SELECT country_code::text FROM crm.customers WHERE code = 'C0001'")
            .fetch_one(&db)
            .await
            .unwrap();
    assert_ne!(main, "NL");
    assert_eq!(country, main);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn open_sales_orders_take_the_country_of_the_delivery_address(db: PgPool) {
    let app = setup(db.clone()).await;
    let file = "source_order_number,line_number,customer_code,order_date,currency,customer_reference,vat_regime,product_code,quantity,unit_price,vat_rate\n\
                LEGACY-19,1,C0001,2026-12-01,EUR,PO-43,domestic,UNIT-100,2,12.34,21\n";
    sqlx::query(
        "UPDATE crm.customers SET delivery_city = 'Utrecht', delivery_country_code = 'NL' WHERE code = 'C0001'",
    )
    .execute(&db)
    .await
    .unwrap();
    let job = run(&app, "open_sales_orders", file, Value::Null, false).await;
    assert_eq!(counts(&job), (1, 0, 0), "{job}");
    let country: String = sqlx::query_scalar("SELECT delivery_country_code::text FROM sales.orders WHERE source_order_number = 'LEGACY-19'").fetch_one(&db).await.unwrap();
    assert_eq!(country, "NL");
}
