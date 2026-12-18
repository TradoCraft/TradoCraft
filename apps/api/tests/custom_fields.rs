//! Integrator-defined custom fields (ADR 0118): definitions, values, company isolation, and the
//! `cf_<key>` columns of the generic importer and exporter.

mod common;

use axum::http::{Method, StatusCode};
use common::{call, raw, setup, Who};
use serde_json::{json, Value};
use sqlx::PgPool;
use uuid::Uuid;

const ADMIN: &str = "admin@example.com";
const SALES: &str = "sales@example.com";
const VIEWER: &str = "viewer@example.com";
const OTHER_ADMIN: &str = "admin@other.example";
const OTHER_COMPANY: &str = "00000000-0000-7000-8000-0000000fff01";
const DEFS: &str = "/api/v1/custom-field-definitions";

/// Seeded customers (shared between companies).
const ALPHA: &str = "00000000-0000-7000-8000-000000000401";

fn values_url(entity: &str, id: impl std::fmt::Display) -> String {
    format!("/api/v1/custom-fields/{entity}/{id}")
}

fn def_body(entity: &str, key: &str, kind: &str) -> Value {
    json!({
        "entity": entity, "key": key, "kind": kind,
        "labels": {"en": format!("Label of {key}"), "nl": format!("Label {key}")},
    })
}

fn choice_body(entity: &str, key: &str, options: &[&str]) -> Value {
    let mut b = def_body(entity, key, "choice");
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

/// The definitions the customer, product, contact and supplier forms of the main company need.
async fn define_standard(app: &axum::Router) {
    define(
        app,
        ADMIN,
        choice_body("customer", "service_region", &["north", "south"]),
    )
    .await;
    define(app, ADMIN, def_body("customer", "credit_limit", "number")).await;
    define(app, ADMIN, def_body("customer", "vip", "boolean")).await;
    define(app, ADMIN, def_body("customer", "contract_start", "date")).await;
    define(app, ADMIN, def_body("customer", "remark", "text")).await;
    define(app, ADMIN, def_body("product", "max_weight", "number")).await;
    define(
        app,
        ADMIN,
        def_body("product", "price_on_request", "boolean"),
    )
    .await;
    define(app, ADMIN, def_body("contact", "badge", "text")).await;
    define(app, ADMIN, def_body("supplier", "rating", "number")).await;
}

async fn second_company(db: &PgPool) {
    sqlx::query("INSERT INTO core.companies (id, name) VALUES ($1::uuid, 'Other BV')")
        .bind(OTHER_COMPANY)
        .execute(db)
        .await
        .unwrap();
    let user = Uuid::now_v7();
    sqlx::query("INSERT INTO core.users (id, email, display_name) VALUES ($1, $2, 'Other admin')")
        .bind(user)
        .bind(OTHER_ADMIN)
        .execute(db)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO core.user_companies (user_id, company_id, roles, is_default)
         VALUES ($1, $2::uuid, '{admin}', true)",
    )
    .bind(user)
    .bind(OTHER_COMPANY)
    .execute(db)
    .await
    .unwrap();
}

async fn put_values(
    app: &axum::Router,
    user: &str,
    entity: &str,
    id: impl std::fmt::Display,
    body: Value,
) -> (StatusCode, Value) {
    call(app, user, Method::PUT, &values_url(entity, id), Some(body)).await
}

async fn get_values(
    app: &axum::Router,
    user: &str,
    entity: &str,
    id: impl std::fmt::Display,
) -> Value {
    let (status, v) = call(app, user, Method::GET, &values_url(entity, id), None).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    v
}

// ---------------------------------------------------------------------------------------------
// Definitions
// ---------------------------------------------------------------------------------------------

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn definitions_are_created_listed_changed_and_deleted_by_an_administrator(db: PgPool) {
    let app = setup(db.clone()).await;
    let d = define(
        &app,
        ADMIN,
        choice_body("customer", "service_region", &["north", " south "]),
    )
    .await;
    assert_eq!(d["entity"], "customer");
    assert_eq!(d["kind"], "choice");
    assert_eq!(d["active"], true);
    assert_eq!(d["sort_order"], 0);
    assert_eq!(d["options"][1]["value"], "south");
    assert_eq!(d["options"][0]["labels"]["en"], "NORTH");
    let id = d["id"].as_str().unwrap().to_string();
    define(&app, ADMIN, def_body("customer", "credit_limit", "number")).await;
    define(&app, ADMIN, def_body("product", "max_weight", "number")).await;

    // Listed by entity, in display order; without an entity: those the caller may read.
    let (status, list) = call(
        &app,
        SALES,
        Method::GET,
        &format!("{DEFS}?entity=customer"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{list}");
    let keys: Vec<&str> = list
        .as_array()
        .unwrap()
        .iter()
        .map(|d| d["key"].as_str().unwrap())
        .collect();
    assert_eq!(keys, ["credit_limit", "service_region"]);
    let (_, all) = call(&app, ADMIN, Method::GET, DEFS, None).await;
    assert_eq!(all.as_array().unwrap().len(), 3);

    // Change: labels, order and the retirement are free; the id and key stay.
    let mut body = choice_body("customer", "service_region", &["north", "south", "east"]);
    body["sort_order"] = json!(-1);
    body["active"] = json!(false);
    let (status, u) = call(
        &app,
        ADMIN,
        Method::PUT,
        &format!("{DEFS}/{id}"),
        Some(body),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{u}");
    assert_eq!(u["id"], id.as_str());
    assert_eq!(u["active"], false);
    assert_eq!(u["options"].as_array().unwrap().len(), 3);
    // A retired definition is still listed, so a record keeps showing its stored value.
    let (_, list) = call(
        &app,
        ADMIN,
        Method::GET,
        &format!("{DEFS}?entity=customer"),
        None,
    )
    .await;
    assert_eq!(list[0]["key"], "service_region");
    assert_eq!(list[0]["active"], false);

    let (status, _) = call(&app, ADMIN, Method::DELETE, &format!("{DEFS}/{id}"), None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _) = call(&app, ADMIN, Method::DELETE, &format!("{DEFS}/{id}"), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let events: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM audit.events WHERE entity = 'custom_field_definition'",
    )
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(events, 5); // three created, one updated, one deleted
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn only_administrators_define_and_readers_of_the_entity_list(db: PgPool) {
    let app = setup(db.clone()).await;
    let body = def_body("customer", "remark", "text");
    for user in [SALES, VIEWER, "support@example.com"] {
        let (status, _) = call(&app, user, Method::POST, DEFS, Some(body.clone())).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{user}");
    }
    let d = define(&app, ADMIN, body.clone()).await;
    let url = format!("{DEFS}/{}", d["id"].as_str().unwrap());
    for user in [SALES, VIEWER] {
        let (status, _) = call(&app, user, Method::PUT, &url, Some(body.clone())).await;
        assert_eq!(status, StatusCode::FORBIDDEN);
        let (status, _) = call(&app, user, Method::DELETE, &url, None).await;
        assert_eq!(status, StatusCode::FORBIDDEN);
        // Reading is for whoever reads the entity.
        let (status, list) = call(
            &app,
            user,
            Method::GET,
            &format!("{DEFS}?entity=customer"),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{list}");
        assert_eq!(list.as_array().unwrap().len(), 1);
    }
    // An active supplier definition: the administrator sees it unfiltered, support (no
    // purchasing access) does not.
    define(&app, ADMIN, def_body("supplier", "rating", "number")).await;
    let (status, _) = call(
        &app,
        "support@example.com",
        Method::GET,
        &format!("{DEFS}?entity=supplier"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, list) = call(&app, "support@example.com", Method::GET, DEFS, None).await;
    assert_eq!(status, StatusCode::OK);
    assert!(list
        .as_array()
        .unwrap()
        .iter()
        .all(|d| d["entity"] != "supplier"));
    let (status, list) = call(&app, ADMIN, Method::GET, DEFS, None).await;
    assert_eq!(status, StatusCode::OK);
    assert!(
        list.as_array()
            .unwrap()
            .iter()
            .any(|d| d["entity"] == "supplier" && d["key"] == "rating" && d["active"] == true),
        "{list}"
    );
    let perms = call(&app, ADMIN, Method::GET, "/api/v1/me", None).await.1;
    assert!(perms["permissions"]
        .as_array()
        .unwrap()
        .iter()
        .any(|p| p == "custom_fields.admin"));
    let perms = call(&app, SALES, Method::GET, "/api/v1/me", None).await.1;
    assert!(!perms["permissions"]
        .as_array()
        .unwrap()
        .iter()
        .any(|p| p == "custom_fields.admin"));
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_definition_is_checked(db: PgPool) {
    let app = setup(db).await;
    let post = |body: Value| {
        let app = app.clone();
        async move { call(&app, ADMIN, Method::POST, DEFS, Some(body)).await }
    };
    let mut bad = vec![];
    for key in ["", "Region", "1x", "a-b", "a b", &"k".repeat(65)] {
        bad.push(def_body("customer", key, "text"));
    }
    let mut no_labels = def_body("customer", "ok", "text");
    no_labels["labels"] = json!({});
    bad.push(no_labels);
    let mut bad_language = def_body("customer", "ok", "text");
    bad_language["labels"] = json!({"xx": "Label"});
    bad.push(bad_language);
    let mut blank_label = def_body("customer", "ok", "text");
    blank_label["labels"] = json!({"en": "  "});
    bad.push(blank_label);
    bad.push(def_body("customer", "ok", "choice")); // a choice without options
    let mut text_with_options = def_body("customer", "ok", "text");
    text_with_options["options"] = json!([{"value": "a"}]);
    bad.push(text_with_options);
    bad.push(choice_body("customer", "ok", &["a", "a"]));
    bad.push(choice_body("customer", "ok", &[""]));
    let mut option_language = choice_body("customer", "ok", &["a"]);
    option_language["options"][0]["labels"] = json!({"zz": "A"});
    bad.push(option_language);
    for body in bad {
        let (status, e) = post(body.clone()).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body} {e}");
    }
    let (status, _) = post(def_body("order", "ok", "text")).await;
    assert!(status.is_client_error());
    let (status, _) = post(def_body("customer", "ok", "color")).await;
    assert!(status.is_client_error());

    // Options may have no labels (the value is shown), and the key is unique per entity.
    let mut plain = choice_body("customer", "ok", &["a"]);
    plain["options"][0]["labels"] = json!({});
    assert_eq!(post(plain).await.0, StatusCode::CREATED);
    let (status, e) = post(def_body("customer", "ok", "text")).await;
    assert_eq!(status, StatusCode::CONFLICT, "{e}");
    assert_eq!(
        post(def_body("product", "ok", "text")).await.0,
        StatusCode::CREATED
    );
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn entity_key_and_kind_are_fixed_once_values_exist_and_used_options_stay(db: PgPool) {
    let app = setup(db.clone()).await;
    let region = define(
        &app,
        ADMIN,
        choice_body("customer", "service_region", &["north", "south"]),
    )
    .await;
    let url = format!("{DEFS}/{}", region["id"].as_str().unwrap());
    // Unused: everything may change.
    let (status, moved) = call(
        &app,
        ADMIN,
        Method::PUT,
        &url,
        Some(def_body("customer", "zone", "text")),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{moved}");
    let (status, _) = call(
        &app,
        ADMIN,
        Method::PUT,
        &url,
        Some(choice_body(
            "customer",
            "service_region",
            &["north", "south"],
        )),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let (status, v) = put_values(
        &app,
        ADMIN,
        "customer",
        ALPHA,
        json!({"values": {"service_region": "north"}}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{v}");

    for body in [
        choice_body("customer", "region", &["north", "south"]),
        def_body("customer", "service_region", "text"),
        choice_body("product", "service_region", &["north", "south"]),
    ] {
        let (status, e) = call(&app, ADMIN, Method::PUT, &url, Some(body.clone())).await;
        assert_eq!(status, StatusCode::CONFLICT, "{body} {e}");
    }
    // Labels, order and activity still change; an option nobody uses can go, a used one cannot.
    let mut body = choice_body("customer", "service_region", &["north"]);
    body["sort_order"] = json!(4);
    let (status, u) = call(&app, ADMIN, Method::PUT, &url, Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{u}");
    let (status, e) = call(
        &app,
        ADMIN,
        Method::PUT,
        &url,
        Some(choice_body("customer", "service_region", &["south"])),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{e}");
    assert!(e["message"].as_str().unwrap().contains("north"), "{e}");

    // Delete is refused while a record holds a value; deactivating keeps the value readable but
    // takes no new ones.
    let (status, e) = call(&app, ADMIN, Method::DELETE, &url, None).await;
    assert_eq!(status, StatusCode::CONFLICT, "{e}");
    let mut retired = choice_body("customer", "service_region", &["north"]);
    retired["active"] = json!(false);
    let (status, _) = call(&app, ADMIN, Method::PUT, &url, Some(retired)).await;
    assert_eq!(status, StatusCode::OK);
    let v = get_values(&app, ADMIN, "customer", ALPHA).await;
    assert_eq!(v["values"]["service_region"], "north");
    let (status, e) = put_values(
        &app,
        ADMIN,
        "customer",
        ALPHA,
        json!({"values": {"service_region": "north"}}),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{e}");

    // Once the value is cleared the definition can go (clearing a retired key is refused too, so
    // reactivate, clear, delete).
    let (status, _) = call(
        &app,
        ADMIN,
        Method::PUT,
        &url,
        Some(choice_body("customer", "service_region", &["north"])),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (status, v) = put_values(
        &app,
        ADMIN,
        "customer",
        ALPHA,
        json!({"values": {"service_region": null}}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    let (status, _) = call(&app, ADMIN, Method::DELETE, &url, None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
}

// ---------------------------------------------------------------------------------------------
// Values
// ---------------------------------------------------------------------------------------------

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn values_are_validated_by_kind_stored_and_merged(db: PgPool) {
    let app = setup(db.clone()).await;
    define_standard(&app).await;

    let empty = get_values(&app, ADMIN, "customer", ALPHA).await;
    assert_eq!(empty["values"], json!({}));
    assert_eq!(empty["version"], 0);
    assert_eq!(empty["entity"], "customer");
    assert_eq!(empty["record_id"], ALPHA);

    let (status, v) = put_values(
        &app,
        SALES,
        "customer",
        ALPHA,
        json!({"values": {
            "service_region": "north", "credit_limit": "1500,50", "vip": "yes",
            "contract_start": "2027-03-01", "remark": "  call first "
        }}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(
        v["values"],
        json!({"service_region": "north", "credit_limit": "1500.5", "vip": true,
               "contract_start": "2027-03-01", "remark": "call first"})
    );
    assert_eq!(v["version"], 1);

    // Typed JSON in: a number, a boolean.
    let (status, v) = put_values(
        &app,
        SALES,
        "customer",
        ALPHA,
        json!({"values": {"credit_limit": 20, "vip": false}}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["values"]["credit_limit"], "20");
    assert_eq!(v["values"]["vip"], false);
    assert_eq!(
        v["values"]["service_region"], "north",
        "keys not named keep their value"
    );
    assert_eq!(v["version"], 2);

    // The same values again change nothing, not even the version.
    let (_, same) = put_values(
        &app,
        SALES,
        "customer",
        ALPHA,
        json!({"values": {"credit_limit": "20.0"}}),
    )
    .await;
    assert_eq!(same["version"], 2);

    // Null and the empty string clear a key.
    let (status, v) = put_values(
        &app,
        SALES,
        "customer",
        ALPHA,
        json!({"values": {"remark": null, "vip": ""}}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert!(
        v["values"].get("remark").is_none() && v["values"].get("vip").is_none(),
        "{v}"
    );
    assert_eq!(
        get_values(&app, VIEWER, "customer", ALPHA).await["values"],
        v["values"]
    );

    // Bad values are refused together, naming the keys; nothing is written.
    let before = get_values(&app, ADMIN, "customer", ALPHA).await;
    for body in [
        json!({"values": {"credit_limit": "abc"}}),
        json!({"values": {"vip": "maybe"}}),
        json!({"values": {"contract_start": "01/03/2027"}}),
        json!({"values": {"service_region": "east"}}),
        json!({"values": {"remark": 5}}),
        json!({"values": {"remark": "a\u{0}b"}}),
        json!({"values": {"credit_limit": 0.12345678901234568}}),
        json!({"values": {"nope": "x"}}),
        json!({"values": {"remark": "ok", "credit_limit": "x", "nope": 1}}),
    ] {
        let (status, e) = put_values(&app, ADMIN, "customer", ALPHA, body.clone()).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body} {e}");
    }
    let (_, e) = put_values(
        &app,
        ADMIN,
        "customer",
        ALPHA,
        json!({"values": {"remark": "ok", "credit_limit": "x", "nope": 1}}),
    )
    .await;
    let message = e["message"].as_str().unwrap();
    assert!(
        message.contains("credit_limit") && message.contains("nope"),
        "{e}"
    );
    assert_eq!(get_values(&app, ADMIN, "customer", ALPHA).await, before);

    // A number token that JSON parsing would round to a shorter one is refused, not stored
    // rounded (the body is sent as written: `json!` would already have rounded it).
    let (status, _, body) = raw(
        &app,
        Who::Staff(ADMIN),
        Method::PUT,
        &values_url("customer", ALPHA),
        Some((
            "application/json",
            br#"{"values": {"credit_limit": 0.1000000000000000055511151231257827}}"#.to_vec(),
        )),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::UNPROCESSABLE_ENTITY,
        "{}",
        String::from_utf8_lossy(&body)
    );
    assert!(String::from_utf8_lossy(&body).contains("send it as a string"));
    assert_eq!(get_values(&app, ADMIN, "customer", ALPHA).await, before);

    // The audit trail names the entity and the keys, not the values.
    let (data,): (Value,) = sqlx::query_as(
        "SELECT data FROM audit.events WHERE entity = 'custom_field_values' ORDER BY id LIMIT 1",
    )
    .fetch_one(&db)
    .await
    .unwrap();
    // Exactly the metadata and the sorted key names: a payload holding the values object (or
    // any other key) would differ.
    assert_eq!(
        data,
        json!({
            "entity": "customer",
            "source": "api",
            "keys": ["contract_start", "credit_limit", "remark", "service_region", "vip"],
        })
    );
    assert!(!data.to_string().contains("call first"), "{data}");
    let events: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM audit.events WHERE entity = 'custom_field_values'",
    )
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(events, 3);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn values_need_the_permission_of_the_record_and_an_existing_record(db: PgPool) {
    let app = setup(db.clone()).await;
    define_standard(&app).await;
    let body = json!({"values": {"remark": "x"}});
    let (status, _) = put_values(&app, VIEWER, "customer", ALPHA, body.clone()).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, _) = call(
        &app,
        "technician@example.com",
        Method::GET,
        &values_url("customer", ALPHA),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, _) = put_values(&app, ADMIN, "customer", Uuid::now_v7(), body.clone()).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _) = call(
        &app,
        ADMIN,
        Method::GET,
        &values_url("supplier", Uuid::now_v7()),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _) = call(&app, ADMIN, Method::GET, &values_url("order", ALPHA), None).await;
    assert!(status.is_client_error());
    // A key of another entity's definition is unknown here.
    let (status, _) = put_values(
        &app,
        ADMIN,
        "customer",
        ALPHA,
        json!({"values": {"max_weight": "5"}}),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_save_from_an_old_version_is_a_conflict(db: PgPool) {
    let app = setup(db).await;
    define_standard(&app).await;
    let first = get_values(&app, ADMIN, "customer", ALPHA).await;
    assert_eq!(first["version"], 0);
    // A record without values is version 0.
    let (status, v) = put_values(
        &app,
        ADMIN,
        "customer",
        ALPHA,
        json!({"values": {"remark": "a"}, "expected_version": 0}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    let version = v["version"].as_i64().unwrap();
    // Someone else saves; the first editor still holds the old version.
    let (status, _) = put_values(
        &app,
        SALES,
        "customer",
        ALPHA,
        json!({"values": {"remark": "b"}, "expected_version": version}),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (status, e) = put_values(
        &app,
        ADMIN,
        "customer",
        ALPHA,
        json!({"values": {"remark": "c"}, "expected_version": version}),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{e}");
    assert_eq!(e["code"], "record_changed");
    assert_eq!(
        get_values(&app, ADMIN, "customer", ALPHA).await["values"]["remark"],
        "b"
    );
    // Without the version the last write wins.
    let (status, _) = put_values(
        &app,
        ADMIN,
        "customer",
        ALPHA,
        json!({"values": {"remark": "c"}}),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn every_entity_keeps_its_values_and_a_supplier_belongs_to_one_company(db: PgPool) {
    let app = setup(db.clone()).await;
    second_company(&db).await;
    define_standard(&app).await;
    let contact = "00000000-0000-7000-8000-000000000601";
    let product: Uuid =
        sqlx::query_scalar("SELECT id FROM products.products ORDER BY code LIMIT 1")
            .fetch_one(&db)
            .await
            .unwrap();
    let (status, v) = put_values(
        &app,
        ADMIN,
        "contact",
        contact,
        json!({"values": {"badge": "B-7"}}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    let (status, v) = put_values(
        &app,
        ADMIN,
        "product",
        product,
        json!({"values": {"max_weight": "12,5", "price_on_request": "no"}}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(
        v["values"],
        json!({"max_weight": "12.5", "price_on_request": false})
    );

    let supplier = Uuid::now_v7();
    sqlx::query("INSERT INTO purchasing.suppliers (id, company_id, name, code, country) VALUES ($1, $2::uuid, 'Sup', 'S1', 'BE')")
        .bind(supplier)
        .bind("00000000-0000-7000-8000-000000000001")
        .execute(&db)
        .await
        .unwrap();
    let (status, v) = put_values(
        &app,
        ADMIN,
        "supplier",
        supplier,
        json!({"values": {"rating": 4}}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["values"]["rating"], "4");
    // A supplier of the first company does not exist for the other one (and the other company
    // defines its own field to try).
    define(&app, OTHER_ADMIN, def_body("supplier", "rating", "number")).await;
    let (status, _) = put_values(
        &app,
        OTHER_ADMIN,
        "supplier",
        supplier,
        json!({"values": {"rating": 1}}),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _) = call(
        &app,
        OTHER_ADMIN,
        Method::GET,
        &values_url("supplier", supplier),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(
        get_values(&app, ADMIN, "supplier", supplier).await["values"]["rating"],
        "4"
    );
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn two_companies_define_the_same_key_on_the_same_customer_and_never_see_each_other(
    db: PgPool,
) {
    let app = setup(db.clone()).await;
    second_company(&db).await;
    let ours = define(&app, ADMIN, def_body("customer", "service_region", "text")).await;
    let theirs = define(
        &app,
        OTHER_ADMIN,
        choice_body("customer", "service_region", &["red", "blue"]),
    )
    .await;
    assert_ne!(ours["id"], theirs["id"]);

    let (status, _) = put_values(
        &app,
        ADMIN,
        "customer",
        ALPHA,
        json!({"values": {"service_region": "north"}}),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    // The other company has a choice with other options and sees no value.
    assert_eq!(
        get_values(&app, OTHER_ADMIN, "customer", ALPHA).await["values"],
        json!({})
    );
    let (status, _) = put_values(
        &app,
        OTHER_ADMIN,
        "customer",
        ALPHA,
        json!({"values": {"service_region": "north"}}),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let (status, v) = put_values(
        &app,
        OTHER_ADMIN,
        "customer",
        ALPHA,
        json!({"values": {"service_region": "red"}}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(
        get_values(&app, ADMIN, "customer", ALPHA).await["values"]["service_region"],
        "north"
    );
    assert_eq!(
        get_values(&app, OTHER_ADMIN, "customer", ALPHA).await["values"]["service_region"],
        "red"
    );

    // Definitions: each list holds its own, and the other's id is neither readable nor changeable.
    let (_, list) = call(
        &app,
        OTHER_ADMIN,
        Method::GET,
        &format!("{DEFS}?entity=customer"),
        None,
    )
    .await;
    assert_eq!(list.as_array().unwrap().len(), 1);
    assert_eq!(list[0]["id"], theirs["id"]);
    let url = format!("{DEFS}/{}", ours["id"].as_str().unwrap());
    let (status, _) = call(
        &app,
        OTHER_ADMIN,
        Method::PUT,
        &url,
        Some(def_body("customer", "service_region", "text")),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _) = call(&app, OTHER_ADMIN, Method::DELETE, &url, None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    // The other company's value does not make our definition "in use", and vice versa.
    let (status, _) = call(
        &app,
        ADMIN,
        Method::PUT,
        &url,
        Some(def_body("customer", "service_region", "number")),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::CONFLICT,
        "ours is in use by our own value"
    );
    let (status, _) = put_values(
        &app,
        ADMIN,
        "customer",
        ALPHA,
        json!({"values": {"service_region": null}}),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (status, _) = call(
        &app,
        ADMIN,
        Method::PUT,
        &url,
        Some(def_body("customer", "service_region", "number")),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::OK,
        "their value on the same key does not count"
    );
}

// ---------------------------------------------------------------------------------------------
// Import
// ---------------------------------------------------------------------------------------------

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

/// Runs `csv` through a mapping as `entity` and returns the finished job.
async fn run(app: &axum::Router, entity: &str, csv: &str, columns: Value, dry_run: bool) -> Value {
    let file = upload(app, csv).await;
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

fn has_error(job: &Value, row: i64, column: &str, part: &str) -> bool {
    job["errors"].as_array().unwrap().iter().any(|e| {
        e["row"].as_i64() == Some(row)
            && e["column"].as_str().unwrap_or("") == column
            && e["message"].as_str().unwrap().contains(part)
    })
}

fn customer_mapping() -> Value {
    json!([
        {"column": "Klantnr", "field": "code"},
        {"column": "Regio", "field": "cf_service_region"},
        {"column": "Kredietlimiet", "field": "cf_credit_limit"},
        {"column": "VIP", "field": "cf_vip"},
        {"column": "Sinds", "field": "cf_contract_start"},
        {"column": "Opmerking", "field": "cf_remark"}
    ])
}

async fn customer_id(db: &PgPool, code: &str) -> Uuid {
    sqlx::query_scalar("SELECT id FROM crm.customers WHERE code = $1")
        .bind(code)
        .fetch_one(db)
        .await
        .unwrap()
}

async fn stored_values(db: &PgPool, entity: &str, id: Uuid) -> Option<Value> {
    sqlx::query_scalar(
        "SELECT \"values\" FROM core.custom_field_values
         WHERE company_id = '00000000-0000-7000-8000-000000000001' AND entity = $1 AND record_id = $2",
    )
    .bind(entity)
    .bind(id)
    .fetch_optional(db)
    .await
    .unwrap()
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_mapped_import_sets_validates_clears_and_counts_custom_values(db: PgPool) {
    let app = setup(db.clone()).await;
    define_standard(&app).await;
    let alpha = customer_id(&db, "C0001").await;
    let beta = customer_id(&db, "C0002").await;

    let file = "Klantnr,Regio,Kredietlimiet,VIP,Sinds,Opmerking\n\
        C0001,north,\"1.500,5\",Y,2027-03-01,first\n\
        C0002,south,200,no,,\n\
        C0003,,,,,\n";
    // The same grouping of "1.500,5" is ambiguous: a row error attributed to its column.
    let job = run(&app, "customers", file, customer_mapping(), true).await;
    assert!(has_error(&job, 2, "cf_credit_limit", "ambiguous"), "{job}");
    assert_eq!(counts(&job), (0, 0, 0));
    assert!(stored_values(&db, "customer", alpha).await.is_none());

    let file = "Klantnr,Regio,Kredietlimiet,VIP,Sinds,Opmerking\n\
        C0001,north,\"1500,5\",Y,2027-03-01,first\n\
        C0002,south,200,no,,\n\
        C0003,,,,,\n";
    // A dry run reports the counts of the real run and writes nothing: two customers change
    // only in their custom values, the third has nothing to set.
    let dry = run(&app, "customers", file, customer_mapping(), true).await;
    assert_eq!(counts(&dry), (0, 2, 1), "{dry}");
    assert!(stored_values(&db, "customer", alpha).await.is_none());
    let events = |db: &PgPool| {
        let db = db.clone();
        async move {
            sqlx::query_scalar::<_, i64>(
                "SELECT count(*) FROM audit.events WHERE entity = 'custom_field_values'",
            )
            .fetch_one(&db)
            .await
            .unwrap()
        }
    };
    assert_eq!(events(&db).await, 0);

    let job = run(&app, "customers", file, customer_mapping(), false).await;
    assert_eq!(counts(&job), (0, 2, 1), "{job}");
    assert_eq!(
        stored_values(&db, "customer", alpha).await.unwrap(),
        json!({"service_region": "north", "credit_limit": "1500.5", "vip": true,
               "contract_start": "2027-03-01", "remark": "first"})
    );
    assert_eq!(
        stored_values(&db, "customer", beta).await.unwrap(),
        json!({"service_region": "south", "credit_limit": "200", "vip": false})
    );
    assert!(
        stored_values(&db, "customer", customer_id(&db, "C0003").await)
            .await
            .is_none()
    );
    assert_eq!(events(&db).await, 2);
    let (data,): (Value,) = sqlx::query_as(
        "SELECT data FROM audit.events WHERE entity = 'custom_field_values' AND entity_id = $1",
    )
    .bind(alpha)
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(data["source"], "csv_import");
    assert_eq!(data["import_job"], job["id"]);
    assert_eq!(data["keys"].as_array().unwrap().len(), 5);
    // The customer itself was not rewritten.
    let customer_events: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM audit.events WHERE entity = 'customer' AND action = 'updated'",
    )
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(customer_events, 0);
    // The API reads what the import stored.
    assert_eq!(
        get_values(&app, ADMIN, "customer", alpha).await["values"]["credit_limit"],
        "1500.5"
    );

    // The same file again: nothing differs, so everything is unchanged and nothing is written.
    let again = run(&app, "customers", file, customer_mapping(), false).await;
    assert_eq!(counts(&again), (0, 0, 3), "{again}");
    assert_eq!(events(&db).await, 2);

    // Only a custom value differs: updated, and only that value is written.
    let one = "Klantnr,Regio,Kredietlimiet,VIP,Sinds,Opmerking\n\
        C0001,north,\"1500,5\",Y,2027-03-01,second\n\
        C0002,south,200.00,0,,\n";
    let job = run(&app, "customers", one, customer_mapping(), false).await;
    assert_eq!(counts(&job), (0, 1, 1), "{job}");
    let v = stored_values(&db, "customer", alpha).await.unwrap();
    assert_eq!(v["remark"], "second");
    assert_eq!(v["service_region"], "north");

    // An empty cell clears the value; a column the file does not have leaves values alone.
    let clear = "Klantnr,Opmerking,VIP\nC0001,,\n";
    let mapping = json!([
        {"column": "Klantnr", "field": "code"},
        {"column": "Opmerking", "field": "cf_remark"},
        {"column": "VIP", "field": "cf_vip"}
    ]);
    let job = run(&app, "customers", clear, mapping, false).await;
    assert_eq!(counts(&job), (0, 1, 0), "{job}");
    let v = stored_values(&db, "customer", alpha).await.unwrap();
    assert!(v.get("remark").is_none() && v.get("vip").is_none(), "{v}");
    assert_eq!(v["credit_limit"], "1500.5");
    assert_eq!(v["service_region"], "north");

    // A fixed value feeds a custom field in every row, like any other field.
    let fixed = json!([
        {"column": "Klantnr", "field": "code"},
        {"value": "south", "field": "cf_service_region"}
    ]);
    let job = run(&app, "customers", "Klantnr\nC0001\nC0003\n", fixed, false).await;
    assert_eq!(counts(&job), (0, 2, 0), "{job}");
    assert_eq!(
        stored_values(&db, "customer", alpha).await.unwrap()["service_region"],
        "south"
    );
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_bad_custom_cell_is_a_row_error_and_an_unknown_key_a_header_error(db: PgPool) {
    let app = setup(db.clone()).await;
    define_standard(&app).await;
    let retired = define(&app, ADMIN, def_body("customer", "old_flag", "text")).await;
    let (status, _) = call(
        &app,
        ADMIN,
        Method::PUT,
        &format!("{DEFS}/{}", retired["id"].as_str().unwrap()),
        Some({
            let mut b = def_body("customer", "old_flag", "text");
            b["active"] = json!(false);
            b
        }),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let file = "Klantnr,Regio,Kredietlimiet,VIP,Sinds,Opmerking\n\
        C0001,west,10,maybe,2027-13-01,fine\n\
        C0002,north,x,y,2027-01-01,fine\n";
    let job = run(&app, "customers", file, customer_mapping(), false).await;
    assert_eq!(counts(&job), (0, 0, 0));
    assert!(
        has_error(&job, 2, "cf_service_region", "not one of the options"),
        "{job}"
    );
    assert!(has_error(&job, 2, "cf_vip", "true or false"), "{job}");
    assert!(
        has_error(&job, 2, "cf_contract_start", "not a date"),
        "{job}"
    );
    assert!(
        has_error(&job, 3, "cf_credit_limit", "not a number"),
        "{job}"
    );
    assert_eq!(job["errors"].as_array().unwrap().len(), 4, "{job}");
    let stored: i64 = sqlx::query_scalar("SELECT count(*) FROM core.custom_field_values")
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(stored, 0, "all or nothing");

    // A field that is not defined, or retired, is refused before any row is read.
    for key in ["missing", "old_flag", "max_weight"] {
        let mapping = json!([
            {"column": "Klantnr", "field": "code"},
            {"column": "X", "field": format!("cf_{key}")}
        ]);
        let job = run(
            &app,
            "customers",
            "Klantnr,X\nC0001,a\nC0002,b\n",
            mapping,
            false,
        )
        .await;
        assert_eq!(counts(&job), (0, 0, 0));
        let errors = job["errors"].as_array().unwrap();
        assert_eq!(errors.len(), 1, "{job}");
        assert_eq!(errors[0]["column"], format!("cf_{key}"));
        assert_eq!(errors[0]["row"], 1, "the header row");
        assert!(
            errors[0]["message"].as_str().unwrap().contains(key),
            "{job}"
        );
    }
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_mapping_names_custom_fields_only_for_entities_that_have_them(db: PgPool) {
    let app = setup(db.clone()).await;
    define_standard(&app).await;
    // Saved mappings are checked against the fields of the entity.
    let save = |entity: &str, field: &str| {
        let app = app.clone();
        let key = if entity == "contacts" {
            "email"
        } else {
            "code"
        };
        let body = json!({"entity": entity, "name": format!("{entity} {field}"),
            "columns": [{"column": "A", "field": key}, {"column": "B", "field": field}]});
        async move {
            call(
                &app,
                ADMIN,
                Method::PUT,
                "/api/v1/imports/mappings",
                Some(body),
            )
            .await
        }
    };
    for entity in ["customers", "contacts", "suppliers", "products"] {
        let (status, m) = save(entity, "cf_remark").await;
        assert_eq!(status, StatusCode::OK, "{entity} {m}");
    }
    for entity in ["zone_prices", "stock_opening_balances", "supplier_products"] {
        let (status, e) = save(entity, "cf_remark").await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{entity} {e}");
    }
    // Keys have the shape of a key.
    for field in ["cf_", "cf_Remark", "cf_1a", "cf", "cfremark"] {
        let (status, e) = save("customers", field).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{field} {e}");
    }

    // The header-named import of an entity without custom fields refuses the column too.
    let file = upload(
        &app,
        "product_code,zone,valid_from,cf_remark\nP,Z1,2027-01-01,x\n",
    )
    .await;
    let (status, job) = call(
        &app,
        ADMIN,
        Method::POST,
        "/api/v1/imports/jobs",
        Some(json!({"file_id": file, "entity": "zone_prices", "dry_run": true})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{job}");
    assert!(has_error(&job, 1, "cf_remark", "unknown column"), "{job}");

    // The listing of entities tells which ones have custom fields.
    let (status, list) = call(&app, ADMIN, Method::GET, "/api/v1/imports/entities", None).await;
    assert_eq!(status, StatusCode::OK);
    let custom: Vec<(String, Option<String>)> = list
        .as_array()
        .unwrap()
        .iter()
        .map(|e| {
            (
                e["key"].as_str().unwrap().to_string(),
                e["custom_fields"].as_str().map(str::to_string),
            )
        })
        .collect();
    for (key, entity) in [
        ("customers", "customer"),
        ("contacts", "contact"),
        ("suppliers", "supplier"),
        ("products", "product"),
    ] {
        assert!(
            custom.contains(&(key.to_string(), Some(entity.to_string()))),
            "{custom:?}"
        );
    }
    assert_eq!(
        custom.iter().filter(|(_, c)| c.is_some()).count(),
        4,
        "{custom:?}"
    );
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn products_contacts_and_suppliers_import_custom_values(db: PgPool) {
    let app = setup(db.clone()).await;
    define_standard(&app).await;

    // Products: new and existing rows.
    let mapping = json!([
        {"column": "Article", "field": "code"},
        {"column": "Name", "field": "name"},
        {"value": "21", "field": "vat_rate"},
        {"column": "Max kg", "field": "cf_max_weight"},
        {"column": "On request", "field": "cf_price_on_request"}
    ]);
    let file = "Article,Name,Max kg,On request\nNEW-1,New product,\"12,5\",yes\nUNIT-100,Process unit 100,40,\n";
    let dry = run(&app, "products", file, mapping.clone(), true).await;
    assert_eq!(counts(&dry), (1, 1, 0), "{dry}");
    let job = run(&app, "products", file, mapping.clone(), false).await;
    assert_eq!(counts(&job), (1, 1, 0), "{job}");
    let new: Uuid = sqlx::query_scalar("SELECT id FROM products.products WHERE code = 'NEW-1'")
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(
        stored_values(&db, "product", new).await.unwrap(),
        json!({"max_weight": "12.5", "price_on_request": true})
    );
    // A product's own column and the custom field of the same name are different things.
    let own: bool =
        sqlx::query_scalar("SELECT price_on_request FROM products.products WHERE id = $1")
            .bind(new)
            .fetch_one(&db)
            .await
            .unwrap();
    assert!(!own);
    let again = run(&app, "products", file, mapping, false).await;
    assert_eq!(counts(&again), (0, 0, 2), "{again}");

    // Contacts, keyed by e-mail.
    let mapping = json!([
        {"column": "Mail", "field": "email"},
        {"column": "Customer", "field": "customer_code"},
        {"column": "Last", "field": "last_name"},
        {"column": "Badge", "field": "cf_badge"}
    ]);
    let file = "Mail,Customer,Last,Badge\nnew.person@example.com,C0001,Person,B-1\n";
    let job = run(&app, "contacts", file, mapping.clone(), false).await;
    assert_eq!(counts(&job), (1, 0, 0), "{job}");
    let contact: Uuid = sqlx::query_scalar(
        "SELECT contact_id FROM crm.contact_emails WHERE email = 'new.person@example.com'",
    )
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(
        stored_values(&db, "contact", contact).await.unwrap(),
        json!({"badge": "B-1"})
    );
    let job = run(
        &app,
        "contacts",
        "Mail,Customer,Last,Badge\nnew.person@example.com,C0001,Person,B-2\n",
        mapping,
        false,
    )
    .await;
    assert_eq!(counts(&job), (0, 1, 0), "{job}");

    // Suppliers, keyed by code, of this company only.
    let mapping = json!([
        {"column": "Code", "field": "code"},
        {"column": "Name", "field": "name"},
        {"column": "Country", "field": "country"},
        {"column": "Rating", "field": "cf_rating"}
    ]);
    let file = "Code,Name,Country,Rating\nSUP-1,Supplier one,BE,4.5\n";
    let job = run(&app, "suppliers", file, mapping.clone(), false).await;
    assert_eq!(counts(&job), (1, 0, 0), "{job}");
    let supplier: Uuid =
        sqlx::query_scalar("SELECT id FROM purchasing.suppliers WHERE code = 'SUP-1'")
            .fetch_one(&db)
            .await
            .unwrap();
    assert_eq!(
        stored_values(&db, "supplier", supplier).await.unwrap(),
        json!({"rating": "4.5"})
    );
    let job = run(&app, "suppliers", file, mapping, false).await;
    assert_eq!(counts(&job), (0, 0, 1), "{job}");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_import_of_one_company_never_touches_the_values_of_another(db: PgPool) {
    let app = setup(db.clone()).await;
    second_company(&db).await;
    define_standard(&app).await;
    define(&app, OTHER_ADMIN, def_body("customer", "remark", "text")).await;
    let (status, _) = put_values(
        &app,
        OTHER_ADMIN,
        "customer",
        ALPHA,
        json!({"values": {"remark": "theirs"}}),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let job = run(
        &app,
        "customers",
        "Klantnr,Opmerking\nC0001,ours\n",
        json!([
            {"column": "Klantnr", "field": "code"}, {"column": "Opmerking", "field": "cf_remark"}
        ]),
        false,
    )
    .await;
    assert_eq!(counts(&job), (0, 1, 0), "{job}");
    assert_eq!(
        get_values(&app, ADMIN, "customer", ALPHA).await["values"]["remark"],
        "ours"
    );
    assert_eq!(
        get_values(&app, OTHER_ADMIN, "customer", ALPHA).await["values"]["remark"],
        "theirs"
    );
}

async fn csv_post(app: &axum::Router, path: &str, csv: &str) -> (StatusCode, Value) {
    let (status, _, body) = raw(
        app,
        Who::Staff(ADMIN),
        Method::POST,
        path,
        Some(("text/csv", csv.as_bytes().to_vec())),
    )
    .await;
    (status, serde_json::from_slice(&body).unwrap_or(Value::Null))
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_file_with_cf_headers_imports_by_header_name(db: PgPool) {
    let app = setup(db.clone()).await;
    define_standard(&app).await;
    let alpha = customer_id(&db, "C0001").await;
    let file = "code,cf_service_region,cf_credit_limit\nC0001,south,\"99,9\"\nC0002,north,5\n";
    let (status, r) = csv_post(&app, "/api/v1/customers/import?dry_run=true", file).await;
    assert_eq!(status, StatusCode::OK, "{r}");
    assert_eq!(
        (
            r["created"].as_i64(),
            r["updated"].as_i64(),
            r["unchanged"].as_i64()
        ),
        (Some(0), Some(2), Some(0))
    );
    assert!(stored_values(&db, "customer", alpha).await.is_none());
    let (status, r) = csv_post(&app, "/api/v1/customers/import", file).await;
    assert_eq!(status, StatusCode::OK, "{r}");
    assert_eq!(
        stored_values(&db, "customer", alpha).await.unwrap(),
        json!({"service_region": "south", "credit_limit": "99.9"})
    );
    let (status, r) = csv_post(&app, "/api/v1/customers/import", file).await;
    assert_eq!(status, StatusCode::OK, "{r}");
    assert_eq!(r["unchanged"], 2, "{r}");

    let (status, r) = csv_post(
        &app,
        "/api/v1/customers/import",
        "code,cf_service_region\nC0001,west\n",
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{r}");
    assert!(
        has_error(&r, 2, "cf_service_region", "not one of the options"),
        "{r}"
    );
    let (status, r) = csv_post(&app, "/api/v1/customers/import", "code,cf_nope\nC0001,x\n").await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{r}");
    assert!(has_error(&r, 1, "cf_nope", "nope"), "{r}");
    // The case of a header does not matter, a duplicate does.
    let (status, r) = csv_post(
        &app,
        "/api/v1/customers/import",
        "code,CF_Remark,cf_remark\nC0001,a,b\n",
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{r}");
    let (status, r) = csv_post(
        &app,
        "/api/v1/products/import",
        "code,cf_max_weight\nUNIT-100,3\n",
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{r}");
    assert_eq!(r["updated"], 1, "{r}");
    // A header-named job of another entity takes the column as well.
    let file = upload(&app, "code,name,country,cf_rating\nSUP-9,Nine,BE,3\n").await;
    let (status, job) = call(
        &app,
        ADMIN,
        Method::POST,
        "/api/v1/imports/jobs",
        Some(json!({"file_id": file, "entity": "suppliers", "dry_run": false})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{job}");
    assert_eq!(counts(&job), (1, 0, 0), "{job}");
}

// ---------------------------------------------------------------------------------------------
// Export
// ---------------------------------------------------------------------------------------------

async fn export_csv(app: &axum::Router, user: &str, path: &str) -> String {
    let (status, _, body) = raw(app, Who::Staff(user), Method::GET, path, None).await;
    assert_eq!(status, StatusCode::OK, "{}", String::from_utf8_lossy(&body));
    String::from_utf8(body).unwrap()
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn an_export_has_a_column_per_active_definition_and_imports_back_unchanged(db: PgPool) {
    let app = setup(db.clone()).await;
    second_company(&db).await;
    define_standard(&app).await;
    // Retired definitions and those of another company are not exported.
    let retired = define(&app, ADMIN, def_body("customer", "old_flag", "text")).await;
    let mut body = def_body("customer", "old_flag", "text");
    body["active"] = json!(false);
    call(
        &app,
        ADMIN,
        Method::PUT,
        &format!("{DEFS}/{}", retired["id"].as_str().unwrap()),
        Some(body),
    )
    .await;
    define(
        &app,
        OTHER_ADMIN,
        def_body("customer", "theirs_only", "text"),
    )
    .await;
    let mut late = def_body("customer", "aaa_first", "text");
    late["sort_order"] = json!(-5);
    define(&app, ADMIN, late).await;

    let job = run(
        &app,
        "customers",
        "Klantnr,Regio,Kredietlimiet,VIP,Sinds,Opmerking\n\
        C0001,north,\"1500,5\",Y,2027-03-01,\"with, comma\"\nC0002,south,200,no,,\n",
        customer_mapping(),
        false,
    )
    .await;
    assert_eq!(counts(&job), (0, 2, 0), "{job}");

    let csv = export_csv(
        &app,
        ADMIN,
        "/api/v1/imports/entities/customers/export?format=csv",
    )
    .await;
    let header = csv.lines().next().unwrap();
    assert!(
        header.ends_with(
            ",cf_aaa_first,cf_contract_start,cf_credit_limit,cf_remark,cf_service_region,cf_vip"
        ) || header.contains("cf_aaa_first"),
        "{header}"
    );
    let columns: Vec<&str> = header.split(',').filter(|c| c.starts_with("cf_")).collect();
    // Display order: sort_order first, then the key.
    assert_eq!(
        columns,
        [
            "cf_aaa_first",
            "cf_contract_start",
            "cf_credit_limit",
            "cf_remark",
            "cf_service_region",
            "cf_vip"
        ]
    );
    assert!(!csv.contains("old_flag") && !csv.contains("theirs_only"));
    let row = csv.lines().find(|l| l.starts_with("C0001,")).unwrap();
    assert!(
        row.ends_with(",,2027-03-01,1500.5,\"with, comma\",north,true"),
        "{row}"
    );
    // The other company has its own columns, and none of our values.
    let theirs = export_csv(
        &app,
        OTHER_ADMIN,
        "/api/v1/imports/entities/customers/export?format=csv",
    )
    .await;
    assert!(
        theirs.lines().next().unwrap().ends_with(",cf_theirs_only"),
        "{theirs}"
    );
    assert!(!theirs.contains("1500.5"));
    // The legacy per-entity export has them too.
    let legacy = export_csv(&app, ADMIN, "/api/v1/customers/export").await;
    assert_eq!(legacy, csv);
    // A viewer can export what they read.
    assert_eq!(
        export_csv(&app, VIEWER, "/api/v1/customers/export").await,
        csv
    );

    // Re-importing the export changes nothing, by header name and through the entity route.
    let (status, r) = csv_post(&app, "/api/v1/customers/import", &csv).await;
    assert_eq!(status, StatusCode::OK, "{r}");
    assert_eq!(
        (r["created"].as_i64(), r["updated"].as_i64()),
        (Some(0), Some(0)),
        "{r}"
    );
    let events: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM audit.events WHERE entity = 'custom_field_values'",
    )
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(events, 2);

    // An xlsx export keeps numbers and booleans as typed cells and also reads back unchanged.
    let (status, _, xlsx) = raw(
        &app,
        Who::Staff(ADMIN),
        Method::GET,
        "/api/v1/imports/entities/customers/export?format=xlsx",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (status, _, body) = raw(
        &app,
        Who::Staff(ADMIN),
        Method::POST,
        "/api/v1/customers/import",
        Some(("application/octet-stream", xlsx)),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{}", String::from_utf8_lossy(&body));
    let r: Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(
        (r["created"].as_i64(), r["updated"].as_i64()),
        (Some(0), Some(0)),
        "{r}"
    );

    // Products, contacts and suppliers export their columns, too.
    run(
        &app,
        "products",
        "Article,Name,Max kg\nUNIT-100,Process unit 100,40\n",
        json!([
            {"column": "Article", "field": "code"}, {"column": "Max kg", "field": "cf_max_weight"}
        ]),
        false,
    )
    .await;
    let products = export_csv(&app, ADMIN, "/api/v1/products/export").await;
    let header = products.lines().next().unwrap();
    assert!(
        header.ends_with(",cf_max_weight,cf_price_on_request"),
        "{header}"
    );
    assert!(
        products
            .lines()
            .any(|l| l.starts_with("UNIT-100,") && l.ends_with(",40,")),
        "{products}"
    );
    let (status, r) = csv_post(&app, "/api/v1/products/import", &products).await;
    assert_eq!(status, StatusCode::OK, "{r}");
    assert_eq!(
        (r["created"].as_i64(), r["updated"].as_i64()),
        (Some(0), Some(0)),
        "{r}"
    );
    assert!(
        export_csv(&app, ADMIN, "/api/v1/imports/entities/contacts/export")
            .await
            .lines()
            .next()
            .unwrap()
            .ends_with(",cf_badge")
    );
    assert!(
        export_csv(&app, ADMIN, "/api/v1/imports/entities/suppliers/export")
            .await
            .lines()
            .next()
            .unwrap()
            .ends_with(",cf_rating")
    );
    // An entity without custom fields exports as before.
    let zone_prices = export_csv(&app, ADMIN, "/api/v1/imports/entities/zone_prices/export").await;
    assert!(!zone_prices.contains("cf_"));
}

/// A user of the main company with only the `deployer` role: `custom_fields.admin` but no read
/// permission of customers or suppliers.
async fn deployer(db: &PgPool) -> &'static str {
    let user = Uuid::now_v7();
    sqlx::query("INSERT INTO core.users (id, email, display_name) VALUES ($1, 'deployer@example.com', 'Deployer')")
        .bind(user)
        .execute(db)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO core.user_companies (user_id, company_id, roles, is_default)
         VALUES ($1, $2::uuid, '{deployer}', true)",
    )
    .bind(user)
    .bind(MAIN_COMPANY)
    .execute(db)
    .await
    .unwrap();
    "deployer@example.com"
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn an_administrator_without_entity_read_lists_the_definitions(db: PgPool) {
    let app = setup(db.clone()).await;
    let who = deployer(&db).await;
    define(&app, ADMIN, def_body("customer", "remark", "text")).await;
    define(&app, ADMIN, def_body("supplier", "rating", "number")).await;
    let (status, list) = call(&app, who, Method::GET, DEFS, None).await;
    assert_eq!(status, StatusCode::OK, "{list}");
    assert_eq!(list.as_array().unwrap().len(), 2, "{list}");
    for entity in ["customer", "supplier"] {
        let (status, list) = call(
            &app,
            who,
            Method::GET,
            &format!("{DEFS}?entity={entity}"),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{list}");
        assert_eq!(list.as_array().unwrap().len(), 1, "{list}");
    }
    // Neither administrator nor reader of the entity: refused.
    let (status, _) = call(
        &app,
        "support@example.com",
        Method::GET,
        &format!("{DEFS}?entity=supplier"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
}

// ---------------------------------------------------------------------------------------------
// Locking between value writes and definition changes
// ---------------------------------------------------------------------------------------------

const MAIN_COMPANY: &str = "00000000-0000-7000-8000-000000000001";

fn main_company() -> Uuid {
    MAIN_COMPANY.parse().unwrap()
}

/// Whether a spawned request is still waiting: it must be blocked on the lock the test holds.
async fn still_waiting<T>(task: &tokio::task::JoinHandle<T>) -> bool {
    tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    !task.is_finished()
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_writer_that_commits_first_makes_the_definition_change_see_the_field_in_use(db: PgPool) {
    let app = setup(db.clone()).await;
    let d = define(&app, ADMIN, def_body("customer", "remark", "text")).await;
    let id = d["id"].as_str().unwrap().to_string();
    let record = customer_id(&db, "C0001").await;

    // The writer validated against the definition and stored its value, not committed yet.
    let mut writer = db.begin().await.unwrap();
    let defs = tradocraft_core::custom_fields::definitions_for_write(
        &mut writer,
        main_company(),
        tradocraft_core::custom_fields::Entity::Customer,
    )
    .await
    .unwrap();
    assert_eq!(defs.len(), 1);
    sqlx::query(
        "INSERT INTO core.custom_field_values (company_id, entity, record_id, \"values\")
         VALUES ($1, 'customer', $2, '{\"remark\": \"x\"}')",
    )
    .bind(main_company())
    .bind(record)
    .execute(&mut *writer)
    .await
    .unwrap();

    // The administrator changes the kind meanwhile: it waits for the writer ...
    let admin = {
        let app = app.clone();
        let url = format!("{DEFS}/{id}");
        tokio::spawn(async move {
            call(
                &app,
                ADMIN,
                Method::PUT,
                &url,
                Some(def_body("customer", "remark", "number")),
            )
            .await
        })
    };
    common::wait_for_blocked(&db, 1).await;
    assert!(still_waiting(&admin).await);
    writer.commit().await.unwrap();
    // ... and then finds the field in use.
    let (status, e) = admin.await.unwrap();
    assert_eq!(status, StatusCode::CONFLICT, "{e}");
    assert!(e["message"].as_str().unwrap().contains("in use"), "{e}");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn an_administrator_that_commits_first_makes_the_writer_validate_against_the_new_definition(
    db: PgPool,
) {
    let app = setup(db.clone()).await;
    let d = define(&app, ADMIN, def_body("customer", "remark", "text")).await;
    let id: Uuid = d["id"].as_str().unwrap().parse().unwrap();

    // The administrator holds the exclusive lock and has changed the kind, not committed yet.
    let mut admin = db.begin().await.unwrap();
    tradocraft_core::custom_fields::lock_definitions(&mut admin, main_company(), true)
        .await
        .unwrap();
    sqlx::query("UPDATE core.custom_field_definitions SET kind = 'number' WHERE id = $1")
        .bind(id)
        .execute(&mut *admin)
        .await
        .unwrap();

    // A text value was valid before; the writer waits and then meets a number field.
    let writer = {
        let app = app.clone();
        tokio::spawn(async move {
            put_values(
                &app,
                ADMIN,
                "customer",
                ALPHA,
                json!({"values": {"remark": "not a number"}}),
            )
            .await
        })
    };
    common::wait_for_blocked(&db, 1).await;
    assert!(still_waiting(&writer).await);
    admin.commit().await.unwrap();
    let (status, e) = writer.await.unwrap();
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{e}");
    assert!(stored_values(&db, "customer", ALPHA.parse().unwrap())
        .await
        .is_none());
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_lost_race_for_the_first_values_is_record_changed_with_a_version_and_retry_without(
    db: PgPool,
) {
    let app = setup(db.clone()).await;
    define(&app, ADMIN, def_body("customer", "remark", "text")).await;
    for (record, body, code) in [
        (
            ALPHA.parse::<Uuid>().unwrap(),
            json!({"values": {"remark": "late"}, "expected_version": 0}),
            "record_changed",
        ),
        (
            customer_id(&db, "C0002").await,
            json!({"values": {"remark": "late"}}),
            "retry",
        ),
    ] {
        // The winner inserts the first row and has not committed when the loser starts.
        let mut winner = db.begin().await.unwrap();
        sqlx::query(
            "INSERT INTO core.custom_field_values (company_id, entity, record_id, \"values\")
             VALUES ($1, 'customer', $2, '{\"remark\": \"first\"}')",
        )
        .bind(main_company())
        .bind(record)
        .execute(&mut *winner)
        .await
        .unwrap();
        let loser = {
            let app = app.clone();
            tokio::spawn(async move { put_values(&app, ADMIN, "customer", record, body).await })
        };
        common::wait_for_blocked(&db, 1).await;
        winner.commit().await.unwrap();
        let (status, e) = loser.await.unwrap();
        assert_eq!(status, StatusCode::CONFLICT, "{e}");
        assert_eq!(e["code"], code, "{e}");
        // The winner's value was not overwritten.
        assert_eq!(
            stored_values(&db, "customer", record).await.unwrap(),
            json!({"remark": "first"})
        );
    }
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn an_import_checks_the_merged_value_count_and_a_replacement_at_the_limit_is_valid(
    db: PgPool,
) {
    let app = setup(db.clone()).await;
    define_standard(&app).await;
    let record = customer_id(&db, "C0001").await;
    // The record holds the maximum: `remark` and 199 values of keys without a definition.
    let mut full = serde_json::Map::new();
    full.insert("remark".into(), json!("old"));
    for i in 0..199 {
        full.insert(format!("legacy_{i}"), json!("v"));
    }
    sqlx::query(
        "INSERT INTO core.custom_field_values (company_id, entity, record_id, \"values\")
         VALUES ($1, 'customer', $2, $3)",
    )
    .bind(main_company())
    .bind(record)
    .bind(Value::Object(full))
    .execute(&db)
    .await
    .unwrap();
    let mapping = json!([
        {"column": "Klantnr", "field": "code"},
        {"column": "R", "field": "cf_remark"},
        {"column": "V", "field": "cf_vip"}
    ]);
    // A new key on top of the maximum is a row error at plan time.
    let job = run(
        &app,
        "customers",
        "Klantnr,R,V\nC0001,old,yes\n",
        mapping.clone(),
        false,
    )
    .await;
    assert_eq!(counts(&job), (0, 0, 0));
    assert!(has_error(&job, 2, "", "at most 200"), "{job}");
    // Replacing a value is fine, and so is a new key that takes the place of a cleared one.
    let job = run(
        &app,
        "customers",
        "Klantnr,R,V\nC0001,new,\n",
        mapping.clone(),
        false,
    )
    .await;
    assert_eq!(counts(&job), (0, 1, 0), "{job}");
    let job = run(
        &app,
        "customers",
        "Klantnr,R,V\nC0001,,yes\n",
        mapping,
        false,
    )
    .await;
    assert_eq!(counts(&job), (0, 1, 0), "{job}");
    let stored = stored_values(&db, "customer", record).await.unwrap();
    assert_eq!(stored.as_object().unwrap().len(), 200);
    assert_eq!(stored["vip"], true);
    assert!(stored.get("remark").is_none());
}
