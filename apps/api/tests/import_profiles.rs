//! Portable import profiles (ADR 0122): the saved mappings of a migration and the custom fields
//! they use as one document, exported from one company and imported into another.

mod common;

use axum::http::{Method, StatusCode};
use common::Who;
use common::{call, raw, setup};
use serde_json::{json, Value};
use sqlx::PgPool;
use uuid::Uuid;

const ADMIN: &str = "admin@example.com";
const SALES: &str = "sales@example.com";
const OTHER_ADMIN: &str = "admin@other.example";
const DEPLOYER: &str = "deployer@example.com";
const COMPANY: &str = "00000000-0000-7000-8000-000000000001";
const OTHER_COMPANY: &str = "00000000-0000-7000-8000-0000000fff01";
const DEFS: &str = "/api/v1/custom-field-definitions";
const MAPPINGS: &str = "/api/v1/imports/mappings";
const EXPORT: &str = "/api/v1/imports/profiles/export";
const IMPORT: &str = "/api/v1/imports/profiles/import";

async fn add_user(db: &PgPool, email: &str, company: &str, role: &str, default: bool) {
    let user = Uuid::now_v7();
    sqlx::query("INSERT INTO core.users (id, email, display_name) VALUES ($1, $2, $2)")
        .bind(user)
        .bind(email)
        .execute(db)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO core.user_companies (user_id, company_id, roles, is_default)
         VALUES ($1, $2::uuid, ARRAY[$3], $4)",
    )
    .bind(user)
    .bind(company)
    .bind(role)
    .bind(default)
    .execute(db)
    .await
    .unwrap();
}

async fn second_company(db: &PgPool) {
    sqlx::query("INSERT INTO core.companies (id, name) VALUES ($1::uuid, 'Other BV')")
        .bind(OTHER_COMPANY)
        .execute(db)
        .await
        .unwrap();
    add_user(db, OTHER_ADMIN, OTHER_COMPANY, "admin", true).await;
}

fn field(entity: &str, key: &str, kind: &str) -> Value {
    json!({
        "entity": entity, "key": key, "kind": kind,
        "labels": {"en": format!("Label of {key}"), "nl": format!("Label {key}")},
    })
}

fn choice(entity: &str, key: &str, options: &[&str]) -> Value {
    let mut b = field(entity, key, "choice");
    b["options"] = options
        .iter()
        .map(|o| json!({"value": o, "labels": {"en": o.to_uppercase()}}))
        .collect();
    b
}

async fn define(app: &axum::Router, user: &str, body: Value) -> Value {
    let (status, d) = call(app, user, Method::POST, DEFS, Some(body)).await;
    assert_eq!(status, StatusCode::CREATED, "{d}");
    d
}

/// Saves a mapping and returns its id.
async fn save(app: &axum::Router, user: &str, entity: &str, name: &str, columns: Value) -> String {
    let (status, m) = call(
        app,
        user,
        Method::PUT,
        MAPPINGS,
        Some(json!({"entity": entity, "name": name, "columns": columns})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{m}");
    m["id"].as_str().unwrap().to_string()
}

fn region_codes() -> Value {
    json!({"values": [{"from": "N", "to": "north"}, {"from": "S", "to": "south"}],
           "otherwise": "error"})
}

/// A customers mapping with a translated custom field, a custom field with a fixed value, the
/// other system's id as external reference, a row rule and a duplicate rule.
fn customer_columns() -> Value {
    json!([
        {"column": "Number", "field": "code"},
        {"column": "Region code", "field": "cf_service_region", "translate": region_codes()},
        {"value": "yes", "field": "cf_vip"},
        {"column": "Old id", "field": "external_id"},
        {"value": "legacy", "field": "external_source"}
    ])
}

/// The set-up of a migration in the main company: four definitions, of which the profile needs
/// three, and four mappings, of which two are exported.
struct Source {
    customers: String,
    products: String,
    unrelated: String,
    stale: String,
}

async fn source(app: &axum::Router) -> Source {
    define(
        app,
        ADMIN,
        choice("customer", "service_region", &["north", "south"]),
    )
    .await;
    define(app, ADMIN, field("customer", "vip", "boolean")).await;
    define(app, ADMIN, field("customer", "remark", "text")).await;
    define(app, ADMIN, field("product", "max_weight", "number")).await;
    let (status, m) = call(
        app,
        ADMIN,
        Method::PUT,
        MAPPINGS,
        Some(json!({
            "entity": "customers", "name": "Legacy customers", "columns": customer_columns(),
            "filters": [{"column": "Archived", "op": "equals", "value": "yes"}],
            "on_duplicate": "last", "match_on": "external_id",
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{m}");
    Source {
        customers: m["id"].as_str().unwrap().to_string(),
        products: save(
            app,
            ADMIN,
            "products",
            "Legacy products",
            json!([
                {"column": "Article", "field": "code"},
                {"column": "Weight", "field": "cf_max_weight"}
            ]),
        )
        .await,
        unrelated: save(
            app,
            ADMIN,
            "customers",
            "Remarks only",
            json!([
                {"column": "Number", "field": "code"},
                {"column": "Remark", "field": "cf_remark"}
            ]),
        )
        .await,
        stale: save(
            app,
            ADMIN,
            "customers",
            "Stale",
            json!([
                {"column": "Number", "field": "code"},
                {"column": "Ghost", "field": "cf_ghost"}
            ]),
        )
        .await,
    }
}

async fn export(app: &axum::Router, user: &str, ids: &[&str], name: Option<&str>) -> Value {
    let mut body = json!({"mapping_ids": ids});
    if let Some(name) = name {
        body["name"] = json!(name);
    }
    let (status, profile) = call(app, user, Method::POST, EXPORT, Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{profile}");
    profile
}

async fn import(
    app: &axum::Router,
    user: &str,
    profile: &Value,
    dry_run: bool,
    on_existing: Option<&str>,
) -> (StatusCode, Value) {
    let mut body = json!({"profile": profile, "dry_run": dry_run});
    if let Some(on_existing) = on_existing {
        body["on_existing_mapping"] = json!(on_existing);
    }
    call(app, user, Method::POST, IMPORT, Some(body)).await
}

async fn imported(
    app: &axum::Router,
    user: &str,
    profile: &Value,
    dry_run: bool,
    on_existing: Option<&str>,
) -> Value {
    let (status, report) = import(app, user, profile, dry_run, on_existing).await;
    assert_eq!(status, StatusCode::OK, "{report}");
    report
}

/// `entity/key action` of the custom fields, or `entity/name action` of the mappings.
fn actions(report: &Value, section: &str) -> Vec<String> {
    let id = if section == "mappings" { "name" } else { "key" };
    report[section]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| {
            format!(
                "{}/{} {}",
                e["entity"].as_str().unwrap(),
                e[id].as_str().unwrap(),
                e["action"].as_str().unwrap()
            )
        })
        .collect()
}

async fn count(db: &PgPool, table: &str, company: &str) -> i64 {
    sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "SELECT count(*) FROM {table} WHERE company_id = $1::uuid"
    )))
    .bind(company)
    .fetch_one(db)
    .await
    .unwrap()
}

/// `(definitions, mappings, audit events)` of a company.
async fn state(db: &PgPool, company: &str) -> (i64, i64, i64) {
    (
        count(db, "core.custom_field_definitions", company).await,
        count(db, "core.import_mappings", company).await,
        count(db, "audit.events", company).await,
    )
}

/// A small profile written by hand, as an integrator could keep it with a project.
fn small_profile() -> Value {
    json!({
        "format": "tradocraft-import-profile",
        "version": 1,
        "name": "Legacy migration",
        "mappings": [{
            "entity": "customers", "name": "Legacy customers",
            "columns": [
                {"column": "Number", "field": "code"},
                {"column": "Region", "field": "cf_service_region"}
            ]
        }],
        "custom_fields": [choice("customer", "service_region", &["north", "south", "east"])]
    })
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn an_export_holds_the_chosen_mappings_and_the_fields_they_use_and_nothing_else(db: PgPool) {
    let app = setup(db.clone()).await;
    let s = source(&app).await;
    let (status, headers, body) = raw(
        &app,
        Who::Staff(ADMIN),
        Method::POST,
        EXPORT,
        Some((
            "application/json",
            json!({"mapping_ids": [s.products, s.customers, s.customers], "name": " Legacy 2027 "})
                .to_string()
                .into_bytes(),
        )),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(headers["content-type"], "application/json");
    assert_eq!(
        headers["content-disposition"],
        "attachment; filename=\"Legacy-2027.import-profile.json\""
    );
    let text = String::from_utf8(body).unwrap();
    // Indented, so the file can be read and compared.
    assert!(text.starts_with("{\n  \"format\""), "{text}");
    let profile: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(profile["format"], "tradocraft-import-profile");
    assert_eq!(profile["version"], 1);
    assert_eq!(profile["name"], "Legacy 2027");
    assert!(profile["exported_at"].is_string());
    assert!(profile.get("warnings").is_none(), "{profile}");

    // The mappings by entity and name, each stated in full.
    let mappings = profile["mappings"].as_array().unwrap();
    assert_eq!(mappings.len(), 2);
    assert_eq!(
        mappings[0],
        json!({
            "entity": "customers", "name": "Legacy customers", "columns": customer_columns(),
            "filters": [{"column": "Archived", "op": "equals", "value": "yes"}],
            "on_duplicate": "last", "match_on": "external_id",
        })
    );
    assert_eq!(mappings[1]["entity"], "products");
    assert_eq!(mappings[1]["on_duplicate"], "error");

    // Exactly the fields the columns name: through a file column and through a fixed value.
    // `remark` is defined but used by no chosen mapping.
    let fields: Vec<String> = profile["custom_fields"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| {
            format!(
                "{}/{}",
                f["entity"].as_str().unwrap(),
                f["key"].as_str().unwrap()
            )
        })
        .collect();
    assert_eq!(
        fields,
        [
            "customer/service_region",
            "customer/vip",
            "product/max_weight"
        ]
    );
    let region = &profile["custom_fields"][0];
    let mut wanted = choice("customer", "service_region", &["north", "south"]);
    wanted["sort_order"] = json!(0);
    wanted["active"] = json!(true);
    assert_eq!(region, &wanted);

    // No ids, no company, no user.
    for part in [
        "\"id\"", "company", "created_", "updated_", COMPANY, "admin@",
    ] {
        assert!(!text.contains(part), "{part} in {text}");
    }
    let user: String = sqlx::query_scalar("SELECT id::text FROM core.users WHERE email = $1")
        .bind(ADMIN)
        .fetch_one(&db)
        .await
        .unwrap();
    for id in [&s.customers, &s.products, &user] {
        assert!(!text.contains(id.as_str()));
    }
    // An export changes nothing and leaves no trace of its own.
    let events: i64 =
        sqlx::query_scalar("SELECT count(*) FROM audit.events WHERE entity = 'import_profile'")
            .fetch_one(&db)
            .await
            .unwrap();
    assert_eq!(events, 0);

    // Without a name the profile has the default one.
    let unnamed = export(&app, ADMIN, &[&s.unrelated], None).await;
    assert_eq!(unnamed["name"], "Import profile");
    assert_eq!(unnamed["custom_fields"].as_array().unwrap().len(), 1);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn an_export_warns_about_fields_without_a_usable_definition(db: PgPool) {
    let app = setup(db.clone()).await;
    let s = source(&app).await;
    // A column whose custom field was never defined (or was deleted since).
    let profile = export(&app, ADMIN, &[&s.stale], Some("Stale")).await;
    assert_eq!(profile["custom_fields"], json!([]));
    let warnings = profile["warnings"].as_array().unwrap();
    assert_eq!(warnings.len(), 1);
    let warning = warnings[0].as_str().unwrap();
    assert!(
        warning.contains("cf_ghost") && warning.contains("\"Stale\""),
        "{warning}"
    );
    // The file with its warnings is still a profile; the import repeats the warning.
    second_company(&db).await;
    let report = imported(&app, OTHER_ADMIN, &profile, true, None).await;
    assert_eq!(report["conflicts"], 0);
    assert!(report["warnings"][0].as_str().unwrap().contains("cf_ghost"));

    // An inactive definition travels as it is, with a warning.
    let id: String = sqlx::query_scalar(
        "SELECT id::text FROM core.custom_field_definitions WHERE key = 'remark'",
    )
    .fetch_one(&db)
    .await
    .unwrap();
    let mut retired = field("customer", "remark", "text");
    retired["active"] = json!(false);
    let (status, d) = call(
        &app,
        ADMIN,
        Method::PUT,
        &format!("{DEFS}/{id}"),
        Some(retired),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{d}");
    let profile = export(&app, ADMIN, &[&s.unrelated], None).await;
    assert_eq!(profile["custom_fields"][0]["active"], false);
    assert!(profile["warnings"][0]
        .as_str()
        .unwrap()
        .contains("inactive"));
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn an_export_is_refused_without_mappings_or_with_those_of_another_company(db: PgPool) {
    let app = setup(db.clone()).await;
    let s = source(&app).await;
    second_company(&db).await;
    let post = |user: &'static str, body: Value| {
        let app = app.clone();
        async move { call(&app, user, Method::POST, EXPORT, Some(body)).await }
    };
    let (status, e) = post(ADMIN, json!({"mapping_ids": []})).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{e}");
    assert!(e["message"].as_str().unwrap().contains("at least one"));
    let (status, _) = post(ADMIN, json!({"mapping_ids": [s.customers, Uuid::now_v7()]})).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    // Another company's mapping does not exist for this one.
    let (status, _) = post(OTHER_ADMIN, json!({"mapping_ids": [s.customers]})).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let many: Vec<Uuid> = (0..101).map(|_| Uuid::now_v7()).collect();
    let (status, e) = post(ADMIN, json!({"mapping_ids": many})).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{e}");
    assert!(e["message"].as_str().unwrap().contains("at most 100"));
    let (status, e) = post(
        ADMIN,
        json!({"mapping_ids": [s.customers], "name": "n".repeat(101)}),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{e}");
    // A key the endpoint does not know is refused, not ignored.
    let (status, _) = post(
        ADMIN,
        json!({"mapping_ids": [s.customers], "entity": "customers"}),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
}

async fn upload(app: &axum::Router, user: &str, csv: &str) -> String {
    let (status, _, body) = raw(
        app,
        Who::Staff(user),
        Method::POST,
        "/api/v1/imports/files?filename=f.csv",
        Some(("application/octet-stream", csv.as_bytes().to_vec())),
    )
    .await;
    let f: Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(status, StatusCode::CREATED, "{f}");
    f["id"].as_str().unwrap().to_string()
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_profile_carries_a_migration_to_another_company_where_it_runs(db: PgPool) {
    let app = setup(db.clone()).await;
    let s = source(&app).await;
    second_company(&db).await;
    let profile = export(&app, ADMIN, &[&s.customers, &s.products], Some("Legacy")).await;
    assert_eq!(state(&db, OTHER_COMPANY).await, (0, 0, 0));

    // The dry run says what an import would do and writes nothing.
    let dry = imported(&app, OTHER_ADMIN, &profile, true, None).await;
    assert_eq!(dry["name"], "Legacy");
    assert_eq!(
        (&dry["dry_run"], &dry["applied"]),
        (&json!(true), &json!(false))
    );
    assert_eq!(dry["conflicts"], 0);
    assert_eq!(
        actions(&dry, "custom_fields"),
        [
            "customer/service_region would_create",
            "customer/vip would_create",
            "product/max_weight would_create"
        ]
    );
    assert_eq!(
        actions(&dry, "mappings"),
        [
            "customers/Legacy customers would_create",
            "products/Legacy products would_create"
        ]
    );
    assert_eq!(dry["mappings"][0]["exists"], false);
    assert_eq!(dry["warnings"], json!([]));
    assert_eq!(state(&db, OTHER_COMPANY).await, (0, 0, 0));

    // The import does the same, now for real.
    let report = imported(&app, OTHER_ADMIN, &profile, false, None).await;
    assert_eq!(
        (&report["dry_run"], &report["applied"]),
        (&json!(false), &json!(true))
    );
    assert_eq!(
        actions(&report, "custom_fields"),
        [
            "customer/service_region created",
            "customer/vip created",
            "product/max_weight created"
        ]
    );
    assert_eq!(
        actions(&report, "mappings"),
        [
            "customers/Legacy customers created",
            "products/Legacy products created"
        ]
    );
    // One audit event per definition and mapping, and one for the profile.
    assert_eq!(state(&db, OTHER_COMPANY).await, (3, 2, 6));
    let (data,): (Value,) = sqlx::query_as(
        "SELECT data FROM audit.events
         WHERE company_id = $1::uuid AND entity = 'import_profile' AND action = 'imported'",
    )
    .bind(OTHER_COMPANY)
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(data["name"], "Legacy");
    assert_eq!(data["custom_fields_created"], 3);
    assert_eq!(data["mappings_created"], 2);
    assert_eq!(data["mappings_replaced"], 0);
    // The main company is as it was.
    assert_eq!(
        count(&db, "core.custom_field_definitions", COMPANY).await,
        4
    );
    assert_eq!(count(&db, "core.import_mappings", COMPANY).await, 4);

    // The definitions and the mapping arrived whole.
    let (_, defs) = call(&app, OTHER_ADMIN, Method::GET, DEFS, None).await;
    let region = defs
        .as_array()
        .unwrap()
        .iter()
        .find(|d| d["key"] == "service_region")
        .unwrap();
    assert_eq!(region["kind"], "choice");
    assert_eq!(region["options"][1]["value"], "south");
    assert_eq!(region["labels"]["nl"], "Label service_region");
    let (_, stored) = call(
        &app,
        OTHER_ADMIN,
        Method::GET,
        &format!("{MAPPINGS}?entity=customers"),
        None,
    )
    .await;
    let stored = &stored[0];
    assert_eq!(stored["name"], "Legacy customers");
    assert_eq!(stored["columns"], customer_columns());
    assert_eq!(stored["filters"][0]["column"], "Archived");
    assert_eq!(stored["on_duplicate"], "last");
    assert_eq!(stored["match_on"], "external_id");

    // A file of the other system runs with the imported mapping: the code of the region is
    // translated, the fixed value is set, the archived row is left out.
    let file = upload(
        &app,
        OTHER_ADMIN,
        "Number,Region code,Old id,Archived\n\
         C0001,S,L-1,no\n\
         C0002,N,L-2,yes\n",
    )
    .await;
    let (status, job) = call(
        &app,
        OTHER_ADMIN,
        Method::POST,
        "/api/v1/imports/jobs",
        Some(json!({
            "file_id": file, "entity": "customers", "dry_run": false,
            "columns": stored["columns"], "filters": stored["filters"],
            "on_duplicate": stored["on_duplicate"],
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{job}");
    assert_eq!(job["status"], "done", "{job}");
    assert_eq!(job["errors"], json!([]), "{job}");
    assert_eq!(job["skipped"], 1, "{job}");
    let values: Value = sqlx::query_scalar(
        "SELECT v.\"values\" FROM core.custom_field_values v
         JOIN crm.customers c ON c.id = v.record_id
         WHERE v.company_id = $1::uuid AND v.entity = 'customer' AND c.code = 'C0001'",
    )
    .bind(OTHER_COMPANY)
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(values, json!({"service_region": "south", "vip": true}));
    let reference: String = sqlx::query_scalar(
        "SELECT external_id FROM core.external_refs
         WHERE company_id = $1::uuid AND entity = 'customers' AND source = 'legacy'",
    )
    .bind(OTHER_COMPANY)
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(reference, "L-1");
    assert_eq!(count(&db, "core.custom_field_values", COMPANY).await, 0);
}

/// Contacts attached to their customer by the customer's id in the other system (ADR 0119).
fn contact_columns() -> Value {
    json!([
        {"column": "Mail", "field": "email"},
        {"column": "Customer id", "field": "customer_code",
         "lookup": {"entity": "customers", "source": "legacy"}},
        {"column": "Name", "field": "last_name"}
    ])
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_translation_and_a_lookup_travel_with_the_profile_and_run_in_the_other_company(
    db: PgPool,
) {
    let app = setup(db.clone()).await;
    let s = source(&app).await;
    let contacts = save(
        &app,
        ADMIN,
        "contacts",
        "Legacy contacts",
        contact_columns(),
    )
    .await;
    second_company(&db).await;
    let profile = export(&app, ADMIN, &[&s.customers, &contacts], None).await;
    // The pairs travel in the shape of a saved mapping, transform keys included.
    let mappings = profile["mappings"].as_array().unwrap();
    assert_eq!(mappings[0]["entity"], "contacts");
    assert_eq!(mappings[0]["columns"], contact_columns());
    assert_eq!(mappings[1]["columns"][1]["translate"], region_codes());

    let report = imported(&app, OTHER_ADMIN, &profile, false, None).await;
    assert_eq!(report["conflicts"], 0, "{report}");
    assert_eq!(
        actions(&report, "mappings"),
        [
            "contacts/Legacy contacts created",
            "customers/Legacy customers created"
        ]
    );
    let stored = |entity: &'static str| {
        let app = app.clone();
        async move {
            let (status, m) = call(
                &app,
                OTHER_ADMIN,
                Method::GET,
                &format!("{MAPPINGS}?entity={entity}"),
                None,
            )
            .await;
            assert_eq!(status, StatusCode::OK, "{m}");
            m[0].clone()
        }
    };
    let customers = stored("customers").await;
    let contacts = stored("contacts").await;
    assert_eq!(contacts["columns"], contact_columns());

    // Run both in the other company: the customers first, with the translated region and the
    // id of the other system, then the contacts, which find their customer by that id.
    let run = |entity: &'static str, mapping: Value, csv: &'static str| {
        let app = app.clone();
        async move {
            let file = upload(&app, OTHER_ADMIN, csv).await;
            let (status, job) = call(
                &app,
                OTHER_ADMIN,
                Method::POST,
                "/api/v1/imports/jobs",
                Some(json!({
                    "file_id": file, "entity": entity, "dry_run": false,
                    "columns": mapping["columns"], "filters": mapping["filters"],
                    "on_duplicate": mapping["on_duplicate"],
                })),
            )
            .await;
            assert_eq!(status, StatusCode::OK, "{job}");
            assert_eq!(job["status"], "done", "{job}");
            assert_eq!(job["errors"], json!([]), "{job}");
            job
        }
    };
    run(
        "customers",
        customers,
        "Number,Region code,Old id,Archived\nC0001,N,L-1,no\nC0002,S,L-2,no\n",
    )
    .await;
    let job = run(
        "contacts",
        contacts,
        "Mail,Customer id,Name\na@example.com,L-2,Person 1\nb@example.com,L-1,Person 2\n",
    )
    .await;
    assert_eq!(job["created"], 2, "{job}");
    let attached: Vec<(String, String)> = sqlx::query_as(
        "SELECT c.last_name, cu.code FROM crm.contacts c
         JOIN crm.customers cu ON cu.id = c.customer_id
         WHERE c.last_name LIKE 'Person%' ORDER BY c.last_name",
    )
    .fetch_all(&db)
    .await
    .unwrap();
    assert_eq!(
        attached,
        [
            ("Person 1".to_string(), "C0002".to_string()),
            ("Person 2".to_string(), "C0001".to_string()),
        ]
    );
    let region: Value = sqlx::query_scalar(
        "SELECT v.\"values\"->'service_region' FROM core.custom_field_values v
         JOIN crm.customers c ON c.id = v.record_id
         WHERE v.company_id = $1::uuid AND v.entity = 'customer' AND c.code = 'C0001'",
    )
    .bind(OTHER_COMPANY)
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(region, "north");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_second_import_changes_nothing_and_a_changed_mapping_follows_the_choice(db: PgPool) {
    let app = setup(db.clone()).await;
    let s = source(&app).await;
    second_company(&db).await;
    let profile = export(&app, ADMIN, &[&s.customers, &s.products], None).await;
    imported(&app, OTHER_ADMIN, &profile, false, None).await;
    let before = state(&db, OTHER_COMPANY).await;

    // The same profile again, whatever the choice: everything is there already.
    for on_existing in [None, Some("replace"), Some("skip"), Some("error")] {
        let again = imported(&app, OTHER_ADMIN, &profile, false, on_existing).await;
        assert_eq!(again["applied"], true);
        assert_eq!(again["conflicts"], 0);
        assert_eq!(
            actions(&again, "custom_fields"),
            [
                "customer/service_region unchanged",
                "customer/vip unchanged",
                "product/max_weight unchanged"
            ]
        );
        assert_eq!(
            actions(&again, "mappings"),
            [
                "customers/Legacy customers unchanged",
                "products/Legacy products unchanged"
            ]
        );
        assert_eq!(again["mappings"][0]["exists"], true);
        assert_eq!(again["custom_fields"][0]["detail"], Value::Null);
    }
    // Only the summary events were added.
    let after = state(&db, OTHER_COMPANY).await;
    assert_eq!(
        (after.0, after.1, after.2),
        (before.0, before.1, before.2 + 4)
    );

    // The integrator changed one mapping since.
    let mut changed = profile.clone();
    changed["mappings"][1]["columns"][0]["column"] = json!("Article number");
    let columns = || async {
        sqlx::query_scalar::<_, Value>(
            "SELECT columns FROM core.import_mappings
             WHERE company_id = $1::uuid AND entity = 'products'",
        )
        .bind(OTHER_COMPANY)
        .fetch_one(&db)
        .await
        .unwrap()
    };
    // By default that is a conflict, and nothing of the profile is applied.
    let refused = imported(&app, OTHER_ADMIN, &changed, false, None).await;
    assert_eq!(refused["applied"], false);
    assert_eq!(refused["conflicts"], 1);
    assert_eq!(
        actions(&refused, "mappings"),
        [
            "customers/Legacy customers unchanged",
            "products/Legacy products conflict"
        ]
    );
    assert_eq!(refused["mappings"][1]["exists"], true);
    assert!(refused["mappings"][1]["problems"][0]
        .as_str()
        .unwrap()
        .contains("replace it or to skip it"));
    assert_eq!(columns().await[0]["column"], "Article");
    // Skip keeps the stored mapping.
    let dry = imported(&app, OTHER_ADMIN, &changed, true, Some("skip")).await;
    assert_eq!(
        actions(&dry, "mappings")[1],
        "products/Legacy products skipped"
    );
    let skipped = imported(&app, OTHER_ADMIN, &changed, false, Some("skip")).await;
    assert_eq!(skipped["applied"], true);
    assert_eq!(
        actions(&skipped, "mappings")[1],
        "products/Legacy products skipped"
    );
    assert_eq!(columns().await[0]["column"], "Article");
    // Replace takes the profile's.
    let dry = imported(&app, OTHER_ADMIN, &changed, true, Some("replace")).await;
    assert_eq!(
        actions(&dry, "mappings")[1],
        "products/Legacy products would_replace"
    );
    assert_eq!(columns().await[0]["column"], "Article");
    let replaced = imported(&app, OTHER_ADMIN, &changed, false, Some("replace")).await;
    assert_eq!(
        actions(&replaced, "mappings"),
        [
            "customers/Legacy customers unchanged",
            "products/Legacy products replaced"
        ]
    );
    assert_eq!(columns().await[0]["column"], "Article number");
    assert_eq!(count(&db, "core.import_mappings", OTHER_COMPANY).await, 2);
    let (data,): (Value,) = sqlx::query_as(
        "SELECT data FROM audit.events
         WHERE company_id = $1::uuid AND entity = 'import_profile' ORDER BY id DESC LIMIT 1",
    )
    .bind(OTHER_COMPANY)
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(data["mappings_replaced"], 1);
    assert_eq!(data["mappings_unchanged"], 1);
    assert_eq!(data["custom_fields_created"], 0);

    // A stored mapping with transforms is replaced as well: the profile carries them.
    let mut retranslated = changed.clone();
    let translate = &mut retranslated["mappings"][0]["columns"][1]["translate"];
    assert_eq!(translate["values"][0]["to"], "north");
    translate["values"][0]["to"] = json!("south");
    let replaced = imported(&app, OTHER_ADMIN, &retranslated, false, Some("replace")).await;
    assert_eq!(replaced["applied"], true, "{replaced}");
    assert_eq!(
        actions(&replaced, "mappings")[0],
        "customers/Legacy customers replaced"
    );
    let (stored,): (Value,) = sqlx::query_as(
        "SELECT columns FROM core.import_mappings
         WHERE company_id = $1::uuid AND entity = 'customers'",
    )
    .bind(OTHER_COMPANY)
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(stored[1]["translate"]["values"][0]["to"], "south");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_field_of_another_kind_blocks_the_whole_profile(db: PgPool) {
    let app = setup(db.clone()).await;
    let s = source(&app).await;
    second_company(&db).await;
    let profile = export(&app, ADMIN, &[&s.customers, &s.products], None).await;
    // The target company has a field with the same key that holds something else.
    define(&app, OTHER_ADMIN, field("customer", "vip", "text")).await;
    let before = state(&db, OTHER_COMPANY).await;
    for dry_run in [true, false] {
        let report = imported(&app, OTHER_ADMIN, &profile, dry_run, Some("replace")).await;
        assert_eq!(report["applied"], false);
        assert_eq!(report["conflicts"], 1);
        // What would be fine is still only a "would": nothing was stored.
        assert_eq!(
            actions(&report, "custom_fields"),
            [
                "customer/service_region would_create",
                "customer/vip conflict",
                "product/max_weight would_create"
            ]
        );
        assert_eq!(
            actions(&report, "mappings"),
            [
                "customers/Legacy customers would_create",
                "products/Legacy products would_create"
            ]
        );
        let detail = report["custom_fields"][1]["detail"].as_str().unwrap();
        assert!(
            detail.contains("kind text") && detail.contains("kind boolean"),
            "{detail}"
        );
        assert_eq!(state(&db, OTHER_COMPANY).await, before);
    }
    // The existing field was not touched.
    let kind: String = sqlx::query_scalar(
        "SELECT kind FROM core.custom_field_definitions
         WHERE company_id = $1::uuid AND key = 'vip'",
    )
    .bind(OTHER_COMPANY)
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(kind, "text");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn an_inactive_field_that_a_mapping_uses_is_a_conflict(db: PgPool) {
    let app = setup(db.clone()).await;
    second_company(&db).await;
    let mut retired = choice("customer", "service_region", &["north", "south", "east"]);
    retired["active"] = json!(false);
    define(&app, OTHER_ADMIN, retired).await;
    let before = state(&db, OTHER_COMPANY).await;
    let profile = small_profile();
    let report = imported(&app, OTHER_ADMIN, &profile, false, None).await;
    assert_eq!(report["applied"], false);
    assert_eq!(report["conflicts"], 1);
    assert_eq!(
        actions(&report, "custom_fields"),
        ["customer/service_region conflict"]
    );
    let detail = report["custom_fields"][0]["detail"].as_str().unwrap();
    assert!(
        detail.contains("inactive") && detail.contains("\"Legacy customers\""),
        "{detail}"
    );
    assert_eq!(state(&db, OTHER_COMPANY).await, before);

    // The same when the profile does not list the field: the mapping says so.
    let mut bare = profile.clone();
    bare["custom_fields"] = json!([]);
    let report = imported(&app, OTHER_ADMIN, &bare, false, None).await;
    assert_eq!(report["applied"], false);
    assert_eq!(
        actions(&report, "mappings"),
        ["customers/Legacy customers conflict"]
    );
    assert!(report["mappings"][0]["problems"][0]
        .as_str()
        .unwrap()
        .contains("cf_service_region"));
    assert_eq!(state(&db, OTHER_COMPANY).await, before);

    // A field no mapping uses may be inactive: it is kept, and the difference is noted.
    let mut unused = profile.clone();
    unused["mappings"] = json!([]);
    let report = imported(&app, OTHER_ADMIN, &unused, false, None).await;
    assert_eq!(report["applied"], true);
    assert_eq!(
        actions(&report, "custom_fields"),
        ["customer/service_region unchanged"]
    );
    assert!(report["custom_fields"][0]["detail"]
        .as_str()
        .unwrap()
        .contains("active"));
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn an_existing_field_is_kept_and_its_missing_options_are_a_warning(db: PgPool) {
    let app = setup(db.clone()).await;
    second_company(&db).await;
    let mut existing = choice("customer", "service_region", &["south", "west"]);
    existing["labels"] = json!({"en": "Region"});
    existing["sort_order"] = json!(4);
    define(&app, OTHER_ADMIN, existing).await;
    let report = imported(&app, OTHER_ADMIN, &small_profile(), false, None).await;
    assert_eq!(report["applied"], true, "{report}");
    assert_eq!(report["conflicts"], 0);
    assert_eq!(
        actions(&report, "custom_fields"),
        ["customer/service_region unchanged"]
    );
    let detail = report["custom_fields"][0]["detail"].as_str().unwrap();
    for part in ["labels", "sort order", "options"] {
        assert!(detail.contains(part), "{detail}");
    }
    let warnings = report["warnings"].as_array().unwrap();
    assert_eq!(warnings.len(), 1, "{report}");
    let warning = warnings[0].as_str().unwrap();
    assert!(warning.contains("north, east"), "{warning}");
    assert!(!warning.contains("south"), "{warning}");
    assert_eq!(
        actions(&report, "mappings"),
        ["customers/Legacy customers created"]
    );
    // The definition is as the company made it.
    let (labels, options, sort_order): (Value, Value, i32) = sqlx::query_as(
        "SELECT labels, options, sort_order FROM core.custom_field_definitions
         WHERE company_id = $1::uuid AND key = 'service_region'",
    )
    .bind(OTHER_COMPANY)
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(labels, json!({"en": "Region"}));
    assert_eq!(options.as_array().unwrap().len(), 2);
    assert_eq!(sort_order, 4);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_mapping_that_does_not_fit_this_installation_blocks_the_profile(db: PgPool) {
    let app = setup(db.clone()).await;
    second_company(&db).await;
    let mut profile = small_profile();
    profile["mappings"] = json!([
        {"entity": "customers", "name": "Good",
         "columns": [{"column": "Number", "field": "code"}]},
        {"entity": "customers", "name": "Unknown field",
         "columns": [{"column": "Number", "field": "code"}, {"column": "X", "field": "nope"}]},
        {"entity": "customers", "name": "Bad transform",
         "columns": [{"column": "Since", "field": "code", "date_format": "dd/mm"}],
         "filters": [{"column": " ", "op": "empty"}]},
        {"entity": "contacts", "name": "Bad lookup",
         "columns": [{"column": "Customer", "field": "customer_code",
                      "lookup": {"entity": "zone_prices", "source": "legacy"}}]},
        {"entity": "widgets", "name": "Unknown entity",
         "columns": [{"column": "Number", "field": "code"}]},
        {"entity": "zone_prices", "name": "Bad matching", "match_on": "external_id",
         "columns": [{"column": "Article", "field": "product_code"}]}
    ]);
    // A mapping that does not pass the checks is still reported as existing.
    save(
        &app,
        OTHER_ADMIN,
        "customers",
        "Unknown field",
        json!([{"column": "Number", "field": "code"}]),
    )
    .await;
    let before = state(&db, OTHER_COMPANY).await;
    for dry_run in [true, false] {
        let report = imported(&app, OTHER_ADMIN, &profile, dry_run, None).await;
        assert_eq!(report["applied"], false);
        assert_eq!(report["conflicts"], 5, "{report}");
        let mappings = report["mappings"].as_array().unwrap();
        assert_eq!(mappings[0]["exists"], false);
        assert_eq!(mappings[1]["exists"], true);
        assert_eq!(mappings[0]["action"], "would_create");
        assert_eq!(mappings[0]["problems"], json!([]));
        let problem = |i: usize| {
            assert_eq!(mappings[i]["action"], "conflict", "{}", mappings[i]);
            mappings[i]["problems"]
                .as_array()
                .unwrap()
                .iter()
                .map(|p| p.as_str().unwrap())
                .collect::<Vec<_>>()
                .join(" | ")
        };
        assert!(
            problem(1).contains("'nope' is not a field"),
            "{}",
            problem(1)
        );
        // Every problem of a mapping is listed, not only the first.
        assert!(problem(2).contains("date format"), "{}", problem(2));
        assert_eq!(mappings[2]["problems"].as_array().unwrap().len(), 2);
        assert!(
            problem(3).contains("does not keep external references"),
            "{}",
            problem(3)
        );
        assert!(
            problem(4).contains("not an importable entity"),
            "{}",
            problem(4)
        );
        assert!(problem(5).contains("cannot be matched"), "{}", problem(5));
        // The field of the profile would have been fine.
        assert_eq!(
            actions(&report, "custom_fields"),
            ["customer/service_region would_create"]
        );
        assert_eq!(state(&db, OTHER_COMPANY).await, before);
    }

    // A definition that is not valid is a conflict of that field.
    let mut profile = small_profile();
    profile["custom_fields"][0]["options"] = json!([]);
    let report = imported(&app, OTHER_ADMIN, &profile, false, None).await;
    assert_eq!(report["applied"], false);
    assert_eq!(
        actions(&report, "custom_fields"),
        ["customer/service_region conflict"]
    );
    assert!(report["custom_fields"][0]["detail"]
        .as_str()
        .unwrap()
        .contains("options"));
    assert_eq!(state(&db, OTHER_COMPANY).await, before);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_mapping_for_a_module_that_is_off_is_a_problem(db: PgPool) {
    let app = setup(db.clone()).await;
    second_company(&db).await;
    sqlx::query("UPDATE core.companies SET disabled_modules = '{customers}' WHERE id = $1::uuid")
        .bind(OTHER_COMPANY)
        .execute(&db)
        .await
        .unwrap();
    let mut profile = small_profile();
    profile["mappings"]
        .as_array_mut()
        .unwrap()
        .push(json!({"entity": "products", "name": "Products",
                     "columns": [{"column": "Article", "field": "code"}]}));
    let report = imported(&app, OTHER_ADMIN, &profile, false, None).await;
    assert_eq!(report["applied"], false, "{report}");
    assert_eq!(
        actions(&report, "mappings"),
        [
            "customers/Legacy customers conflict",
            "products/Products would_create"
        ]
    );
    let problem = report["mappings"][0]["problems"][0].as_str().unwrap();
    assert!(
        problem.contains("module customers is switched off"),
        "{problem}"
    );
    assert_eq!(count(&db, "core.import_mappings", OTHER_COMPANY).await, 0);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_document_that_is_not_a_profile_of_this_version_is_refused(db: PgPool) {
    let app = setup(db.clone()).await;
    let refused = |profile: Value| {
        let app = app.clone();
        async move {
            let (status, e) = import(&app, ADMIN, &profile, false, Some("replace")).await;
            assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{e}");
            e["message"].as_str().unwrap().to_string()
        }
    };
    let mut unknown = small_profile();
    unknown["company_id"] = json!(COMPANY);
    let message = refused(unknown).await;
    assert!(message.contains("unknown field `company_id`"), "{message}");

    // A newer profile is refused by its version, whatever else it holds.
    let mut newer = small_profile();
    newer["version"] = json!(2);
    newer["reference_data"] = json!([]);
    let message = refused(newer).await;
    assert!(
        message.contains("version 2") && message.contains("newer"),
        "{message}"
    );

    let mut other = small_profile();
    other["format"] = json!("tradocraft.pack");
    assert!(refused(other).await.contains("not an import profile"));
    assert!(refused(json!(["a list"])).await.contains("one JSON object"));

    let mut nested = small_profile();
    nested["mappings"][0]["columns"][0]["translte"] = json!({});
    assert!(refused(nested).await.contains("translte"));
    let mut id = small_profile();
    id["custom_fields"][0]["id"] = json!(Uuid::now_v7());
    assert!(refused(id).await.contains("unknown field `id`"));

    // Limits: at most 100 mappings and 500 custom fields.
    let mut many = small_profile();
    many["mappings"] = (0..101)
        .map(|i| {
            json!({"entity": "customers", "name": format!("m{i}"),
                   "columns": [{"column": "Number", "field": "code"}]})
        })
        .collect();
    assert!(refused(many).await.contains("at most 100"));
    let mut many = small_profile();
    many["custom_fields"] = (0..501)
        .map(|i| field("customer", &format!("k{i}"), "text"))
        .collect();
    assert!(refused(many).await.contains("at most 500"));
    let mut twice = small_profile();
    let again = twice["mappings"][0].clone();
    twice["mappings"].as_array_mut().unwrap().push(again);
    assert!(refused(twice).await.contains("twice"));

    // The request itself: an unknown key, a missing dry_run, an unknown choice.
    for body in [
        json!({"profile": small_profile(), "dry_run": true, "force": true}),
        json!({"profile": small_profile()}),
        json!({"profile": small_profile(), "dry_run": true, "on_existing_mapping": "merge"}),
    ] {
        let (status, _) = call(&app, ADMIN, Method::POST, IMPORT, Some(body)).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    }
    // A document over the size limit is not read.
    let mut large = small_profile();
    large["name"] = json!("n".repeat(9 * 1024 * 1024));
    let (status, _) = import(&app, ADMIN, &large, true, None).await;
    assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);

    // Nothing of all this was stored.
    assert_eq!(count(&db, "core.import_mappings", COMPANY).await, 0);
    assert_eq!(
        count(&db, "core.custom_field_definitions", COMPANY).await,
        0
    );
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn profiles_need_the_import_permission_and_the_one_of_the_fields_they_create(db: PgPool) {
    let app = setup(db.clone()).await;
    let s = source(&app).await;
    // Sales reads customers but does not administer imports.
    let (status, e) = call(
        &app,
        SALES,
        Method::POST,
        EXPORT,
        Some(json!({"mapping_ids": [s.customers]})),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{e}");
    assert!(e["message"].as_str().unwrap().contains("imports.admin"));
    for dry_run in [true, false] {
        let (status, e) = import(&app, SALES, &small_profile(), dry_run, None).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{e}");
        assert!(e["message"].as_str().unwrap().contains("imports.admin"));
    }

    // The deployer administers imports and custom fields without reading customers: it exports
    // the definitions of customers and imports a profile that creates one.
    add_user(&db, DEPLOYER, COMPANY, "deployer", true).await;
    let profile = export(&app, DEPLOYER, &[&s.customers], None).await;
    assert_eq!(profile["custom_fields"].as_array().unwrap().len(), 2);
    let mut new = small_profile();
    new["mappings"][0]["name"] = json!("From the deployer");
    new["mappings"][0]["columns"][1]["field"] = json!("cf_delivery_window");
    new["custom_fields"] = json!([field("customer", "delivery_window", "text")]);
    let report = imported(&app, DEPLOYER, &new, false, None).await;
    assert_eq!(report["applied"], true, "{report}");
    assert_eq!(
        actions(&report, "custom_fields"),
        ["customer/delivery_window created"]
    );
    let by: String = sqlx::query_scalar(
        "SELECT u.email FROM audit.events e JOIN core.users u ON u.id = e.user_id
         WHERE e.entity = 'import_profile'",
    )
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(by, DEPLOYER);
}
