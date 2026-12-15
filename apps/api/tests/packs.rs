//! Integrator packs (ADR 0114): one document with product families, attribute definitions, import
//! mappings and configurators; loading it twice changes nothing, a changed pack updates only what
//! differs, and one refused item stops the whole load.

mod common;

use axum::http::{Method, StatusCode};
use common::{call, setup};
use serde_json::{json, Value};
use sqlx::PgPool;

const ADMIN: &str = "admin@example.com";
const SALES: &str = "sales@example.com";

async fn post(app: &axum::Router, user: &str, uri: &str, body: Value) -> (StatusCode, Value) {
    call(
        app,
        user,
        Method::POST,
        &format!("/api/v1{uri}"),
        Some(body),
    )
    .await
}

async fn get(app: &axum::Router, uri: &str) -> Value {
    let (status, body) = call(app, ADMIN, Method::GET, &format!("/api/v1{uri}"), None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    body
}

fn pack(version: &str, shaft_label: &str, bolts_per_frame: u32) -> Value {
    json!({
        "format": "tradocraft.pack",
        "format_version": 1,
        "pack": { "code": "acme-drives", "name": "Acme drives", "version": version },
        "product_families": [ { "code": "ACME-DRIVES", "name": "Drives" } ],
        "attribute_definitions": [
            { "key": "acme_shaft_mm", "label": shaft_label, "kind": "number", "unit": "mm" },
            { "key": "acme_mounting", "label": "Mounting", "kind": "select",
              "options": [ { "value": "foot", "label": "Foot" },
                           { "value": "flange", "label": "Flange" } ] }
        ],
        "import_mappings": [
            { "entity": "products", "name": "Acme catalogue",
              "columns": [ { "column": "Article", "field": "code" },
                           { "column": "Description", "field": "name" } ],
              "on_duplicate": "last" }
        ],
        "configurators": [ {
            "format": "tradocraft.configurator",
            "format_version": 1,
            "model": { "code": "ACME-FRAME", "name": "Acme frame" },
            "definition": {
                "name": "Acme frame",
                "project": { "fields": [ { "name": "count", "type": "integer", "default": 2 } ] },
                "outputs": [
                    { "id": "frame", "code": "'FRAME-A'", "quantity": "count" },
                    { "id": "bolts", "code": "'BOLT-M8'",
                      "quantity": format!("count * {bolts_per_frame}") }
                ]
            }
        } ]
    })
}

fn outcomes(report: &Value) -> Vec<String> {
    report["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| {
            format!(
                "{} {}: {}",
                i["kind"].as_str().unwrap(),
                i["key"].as_str().unwrap(),
                i["outcome"].as_str().unwrap()
            )
        })
        .collect()
}

async fn revisions(app: &axum::Router) -> Vec<(i64, String)> {
    let models = get(app, "/configurator/models").await;
    let id = models
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["code"] == "ACME-FRAME")
        .unwrap_or_else(|| panic!("no ACME-FRAME in {models}"))["id"]
        .as_str()
        .unwrap()
        .to_string();
    let model = get(app, &format!("/configurator/models/{id}")).await;
    let mut revs: Vec<(i64, String)> = model["revisions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| {
            (
                r["revision"].as_i64().unwrap(),
                r["status"].as_str().unwrap().to_string(),
            )
        })
        .collect();
    revs.sort();
    revs
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_pack_loads_once_and_then_only_what_changed(db: PgPool) {
    let app = setup(db.clone()).await;

    // A dry run reports everything as new and stores nothing.
    let (status, dry) = post(
        &app,
        ADMIN,
        "/packs/load?dry_run=true",
        pack("1", "Shaft", 8),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{dry}");
    assert_eq!(dry["dry_run"], true);
    assert_eq!(dry["applied"], false);
    assert_eq!(dry["created"], 5, "{dry}");
    assert_eq!(get(&app, "/packs").await, json!([]));
    let defs = get(&app, "/attribute-definitions?scope=product").await;
    assert!(!defs.to_string().contains("acme_shaft_mm"));

    let (status, first) = post(&app, ADMIN, "/packs/load", pack("1", "Shaft", 8)).await;
    assert_eq!(status, StatusCode::OK, "{first}");
    assert_eq!(first["applied"], true);
    assert_eq!(
        outcomes(&first),
        [
            "product_family ACME-DRIVES: created",
            "attribute_definition acme_shaft_mm: created",
            "attribute_definition acme_mounting: created",
            "import_mapping products/Acme catalogue: created",
            "configurator ACME-FRAME: created",
        ]
    );
    assert_eq!(revisions(&app).await, [(1, "active".to_string())]);
    let mappings = get(&app, "/imports/mappings?entity=products").await;
    assert_eq!(mappings[0]["name"], "Acme catalogue");
    assert_eq!(mappings[0]["on_duplicate"], "last");

    // The same pack again: nothing to do, and no new revision.
    let (status, again) = post(&app, ADMIN, "/packs/load", pack("1", "Shaft", 8)).await;
    assert_eq!(status, StatusCode::OK, "{again}");
    assert_eq!(
        (&again["created"], &again["updated"], &again["unchanged"]),
        (&json!(0), &json!(0), &json!(5)),
        "{again}"
    );
    assert_eq!(revisions(&app).await, [(1, "active".to_string())]);

    // A new version changes one label and the definition of the configurator.
    let (status, next) = post(&app, ADMIN, "/packs/load", pack("2", "Shaft diameter", 12)).await;
    assert_eq!(status, StatusCode::OK, "{next}");
    assert_eq!(
        outcomes(&next),
        [
            "product_family ACME-DRIVES: unchanged",
            "attribute_definition acme_shaft_mm: updated",
            "attribute_definition acme_mounting: unchanged",
            "import_mapping products/Acme catalogue: unchanged",
            "configurator ACME-FRAME: updated",
        ]
    );
    assert_eq!(
        revisions(&app).await,
        [(1, "obsolete".to_string()), (2, "active".to_string())]
    );
    let packs = get(&app, "/packs").await;
    assert_eq!(packs.as_array().unwrap().len(), 1, "{packs}");
    assert_eq!(packs[0]["code"], "acme-drives");
    assert_eq!(packs[0]["version"], "2");
    assert_eq!(packs[0]["updated"], 2);
    assert_eq!(packs[0]["unchanged"], 3);
    let loads: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM audit.events WHERE entity = 'pack' AND action = 'loaded'",
    )
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(loads, 3);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn one_refused_item_stops_the_load(db: PgPool) {
    let app = setup(db).await;
    let mut bad = pack("1", "Shaft", 8);
    bad["import_mappings"][0]["columns"][1]["field"] = json!("no_such_field");
    bad["configurators"][0]["definition"]["outputs"][0]["quantity"] = json!("cuont");
    bad["attribute_definitions"]
        .as_array_mut()
        .unwrap()
        .push(json!({ "key": "acme_shaft_mm", "label": "Again", "kind": "text" }));

    let (status, dry) = post(&app, ADMIN, "/packs/load?dry_run=true", bad.clone()).await;
    assert_eq!(status, StatusCode::OK, "{dry}");
    assert_eq!(dry["errors"], 3, "{dry}");
    assert_eq!(
        outcomes(&dry),
        [
            "product_family ACME-DRIVES: created",
            "attribute_definition acme_shaft_mm: created",
            "attribute_definition acme_mounting: created",
            "attribute_definition acme_shaft_mm: error",
            "import_mapping products/Acme catalogue: error",
            "configurator ACME-FRAME: error",
        ]
    );
    assert!(
        dry["items"][4]["message"]
            .as_str()
            .unwrap()
            .contains("no_such_field"),
        "{dry}"
    );

    let (status, body) = post(&app, ADMIN, "/packs/load", bad).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    assert!(body.to_string().contains("3 problem(s)"), "{body}");
    // Nothing of the pack is there, also not the items that were fine.
    let defs = get(&app, "/attribute-definitions?scope=product").await;
    assert!(!defs.to_string().contains("acme_mounting"), "{defs}");
    assert!(!get(&app, "/product-families")
        .await
        .to_string()
        .contains("ACME-DRIVES"));
    assert_eq!(get(&app, "/packs").await, json!([]));
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_refused_item_leaves_no_trace_of_the_valid_ones(db: PgPool) {
    let app = setup(db.clone()).await;
    let count = |sql: &'static str| {
        let db = db.clone();
        async move {
            sqlx::query_scalar::<_, i64>(sql)
                .fetch_one(&db)
                .await
                .unwrap()
        }
    };
    let audit_before = count("SELECT count(*) FROM audit.events").await;
    // Every section is valid; one extra family is not.
    let mut bad = pack("1", "Shaft", 8);
    bad["product_families"]
        .as_array_mut()
        .unwrap()
        .push(json!({ "code": "ACME-EMPTY", "name": "" }));
    let (status, body) = post(&app, ADMIN, "/packs/load", bad).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    assert!(body.to_string().contains("1 problem(s)"), "{body}");
    for sql in [
        "SELECT count(*) FROM products.product_families WHERE code LIKE 'ACME-%'",
        "SELECT count(*) FROM products.attribute_definitions WHERE key LIKE 'acme_%'",
        "SELECT count(*) FROM core.import_mappings WHERE name = 'Acme catalogue'",
        "SELECT count(*) FROM configurator.models WHERE code = 'ACME-FRAME'",
    ] {
        assert_eq!(count(sql).await, 0, "{sql}");
    }
    assert_eq!(
        count("SELECT count(*) FROM audit.events").await,
        audit_before
    );

    // The corrected pack loads in full.
    let (status, body) = post(&app, ADMIN, "/packs/load", pack("1", "Shaft", 8)).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["created"], 5, "{body}");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_pack_respects_drafts_headers_and_permissions(db: PgPool) {
    let app = setup(db).await;
    let (status, body) = post(&app, SALES, "/packs/load", pack("1", "Shaft", 8)).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{body}");

    let mut other = pack("1", "Shaft", 8);
    other["format"] = json!("tradocraft.configurator");
    let (status, body) = post(&app, ADMIN, "/packs/load", other).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");

    // A file that is not a pack is refused with a sentence, in a dry run too.
    let mut stray = pack("1", "Shaft", 8);
    stray["price_lists"] = json!([]);
    let (status, body) = post(&app, ADMIN, "/packs/load?dry_run=true", stray).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    let message = body["message"].as_str().unwrap_or_default();
    assert!(
        message.starts_with("this is not a pack") && message.contains("price_lists"),
        "{body}"
    );

    // The smallest pack: a header and a configurator with nothing but a name.
    let small = json!({
        "format": "tradocraft.pack",
        "format_version": 1,
        "pack": { "code": "small", "name": "Small", "version": "1" },
        "configurators": [ { "format": "tradocraft.configurator", "format_version": 1,
                             "model": { "code": "SMALL", "name": "Small" },
                             "definition": { "name": "Small" } } ]
    });
    let (status, body) = post(&app, ADMIN, "/packs/load?dry_run=true", small).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(
        (&body["created"], &body["errors"]),
        (&json!(1), &json!(0)),
        "{body}"
    );

    let (status, body) = post(&app, ADMIN, "/packs/load", pack("1", "Shaft", 8)).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    // Someone is working on a draft of the configurator: a pack does not overwrite it.
    let draft = pack("2", "Shaft", 12)["configurators"][0].clone();
    let (status, body) = post(&app, ADMIN, "/configurator/models/import", draft).await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    let (status, body) = post(&app, ADMIN, "/packs/load", pack("2", "Shaft", 12)).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    assert!(body.to_string().contains("draft"), "{body}");
    // Also when the pack would change nothing.
    let (status, body) = post(&app, ADMIN, "/packs/load", pack("1", "Shaft", 8)).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    assert!(body.to_string().contains("draft"), "{body}");
    assert_eq!(get(&app, "/packs").await[0]["version"], "1");
}

async fn export(app: &axum::Router, user: &str, query: &str) -> (StatusCode, Value) {
    call(
        app,
        user,
        Method::GET,
        &format!("/api/v1/packs/export?{query}"),
        None,
    )
    .await
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn an_installation_is_exported_as_a_pack_that_loads_back_unchanged(db: PgPool) {
    let app = setup(db).await;
    let (status, body) = post(&app, ADMIN, "/packs/load", pack("1", "Shaft", 8)).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    // Something made by hand, not by a pack, is exported too.
    let (status, body) = post(
        &app,
        ADMIN,
        "/attribute-definitions",
        json!({ "key": "by_hand", "label": "By hand", "kind": "text", "active": false }),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{body}");

    let (status, body) = export(&app, SALES, "code=site").await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{body}");
    let (status, body) = export(&app, ADMIN, "code=Not%20A%20Code").await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");

    let (status, exported) = export(&app, ADMIN, "code=site&name=Our%20site&version=7").await;
    assert_eq!(status, StatusCode::OK, "{exported}");
    assert_eq!(exported["format"], "tradocraft.pack");
    assert_eq!(
        exported["pack"],
        json!({ "code": "site", "name": "Our site", "version": "7" })
    );
    let keys = |section: &str, field: &str| -> Vec<String> {
        exported[section]
            .as_array()
            .unwrap()
            .iter()
            .map(|i| i[field].as_str().unwrap().to_string())
            .collect()
    };
    assert!(keys("product_families", "code").contains(&"ACME-DRIVES".to_string()));
    let attributes = keys("attribute_definitions", "key");
    for key in ["acme_mounting", "acme_shaft_mm", "by_hand"] {
        assert!(attributes.contains(&key.to_string()), "{attributes:?}");
    }
    assert!(attributes.is_sorted(), "{attributes:?}");
    let by_hand = exported["attribute_definitions"]
        .as_array()
        .unwrap()
        .iter()
        .find(|d| d["key"] == "by_hand")
        .unwrap();
    assert_eq!(by_hand["active"], false, "{by_hand}");
    assert!(keys("import_mappings", "name").contains(&"Acme catalogue".to_string()));
    let frame = exported["configurators"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["model"]["code"] == "ACME-FRAME")
        .expect("the configurator of the pack");
    assert_eq!(frame["format"], "tradocraft.configurator");

    // The export is a pack: loading it into the company it came from changes nothing.
    let (status, report) = post(&app, ADMIN, "/packs/load?dry_run=true", exported.clone()).await;
    assert_eq!(status, StatusCode::OK, "{report}");
    assert_eq!(
        (&report["created"], &report["updated"], &report["errors"]),
        (&json!(0), &json!(0), &json!(0)),
        "{report}"
    );
    assert!(report["unchanged"].as_u64().unwrap() >= 5, "{report}");

    // Name and version have defaults: the code and the day.
    let (status, plain) = export(&app, ADMIN, "code=site").await;
    assert_eq!(status, StatusCode::OK, "{plain}");
    assert_eq!(plain["pack"]["name"], "site");
    assert_eq!(plain["pack"]["version"].as_str().unwrap().len(), 10);
    assert_eq!(plain["configurators"], exported["configurators"]);
}

/// A pack with the kinds beyond the first four: zones with markups, baseline types that name
/// each other, their attributes and a match rule.
fn site_pack(version: &str, default_percent: &str, tower_name: &str) -> Value {
    json!({
        "format": "tradocraft.pack",
        "format_version": 1,
        "pack": { "code": "acme-site", "name": "Acme site", "version": version },
        "product_families": [ { "code": "ACME-DRIVES", "name": "Drives" } ],
        "price_zones": [
            { "code": "ACME-EU", "name": "Acme Europe", "default_rounding": "0.05" },
            { "code": "ACME-US", "name": "Acme US", "default_multiplier": "1.15" }
        ],
        // The frame is listed before the tower it stands in.
        "baseline_item_types": [
            { "code": "acme_frame", "name": "Frame", "allowed_parent_codes": ["acme_tower"],
              "allow_top_level": false },
            { "code": "acme_tower", "name": tower_name }
        ],
        "attribute_definitions": [
            { "key": "acme_frame_load_kg", "label": "Load", "kind": "number", "unit": "kg",
              "scope": "acme_frame" },
            { "key": "acme_max_load_kg", "label": "Maximum load", "kind": "number", "unit": "kg" }
        ],
        "match_rules": [
            { "name": "Acme load fits", "baseline_type_code": "acme_frame",
              "baseline_attribute_key": "acme_frame_load_kg",
              "product_attribute_key": "acme_max_load_kg", "operator": "at_most" }
        ],
        "zone_markups": [
            { "zone": "ACME-EU", "default_percent": default_percent,
              "suppliers": [ { "supplier": "NORDIC", "markup_percent": "35" } ],
              "families": [ { "family": "ACME-DRIVES", "markup_percent": "60" },
                            { "family": "ACME-DRIVES", "supplier": "NORDIC",
                              "markup_percent": "55.5" } ] }
        ]
    })
}

fn outcome<'a>(report: &'a Value, kind: &str, key: &str) -> &'a Value {
    report["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|i| i["kind"] == kind && i["key"] == key)
        .unwrap_or_else(|| panic!("no item {kind} {key} in {report}"))
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_pack_carries_zones_markups_baseline_types_and_match_rules(db: PgPool) {
    let app = setup(db).await;

    // Suppliers are data: without the supplier the markups are refused, and with them the load.
    let (status, dry) = post(
        &app,
        ADMIN,
        "/packs/load?dry_run=true",
        site_pack("1", "40", "Tower"),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{dry}");
    assert_eq!(dry["errors"], 1, "{dry}");
    let refused = outcome(&dry, "zone_markups", "ACME-EU");
    assert_eq!(refused["outcome"], "error");
    assert!(
        refused["message"].as_str().unwrap().contains("NORDIC"),
        "{refused}"
    );
    for (kind, key) in [
        ("price_zone", "ACME-EU"),
        ("baseline_item_type", "acme_frame"),
        ("baseline_item_type", "acme_tower"),
        ("match_rule", "Acme load fits"),
    ] {
        assert_eq!(outcome(&dry, kind, key)["outcome"], "created", "{dry}");
    }

    let (status, body) = post(
        &app,
        ADMIN,
        "/suppliers",
        json!({ "name": "Nordic Motors", "code": "NORDIC", "country": "se" }),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    let supplier = body["id"].as_str().unwrap().to_string();

    let (status, report) = post(&app, ADMIN, "/packs/load", site_pack("1", "40", "Tower")).await;
    assert_eq!(status, StatusCode::OK, "{report}");
    assert_eq!(report["errors"], 0, "{report}");
    assert_eq!(
        outcome(&report, "zone_markups", "ACME-EU")["outcome"],
        "created"
    );

    // It is all there, through the endpoints of each kind.
    let zones = get(&app, "/price-zones").await;
    let zone = zones
        .as_array()
        .unwrap()
        .iter()
        .find(|z| z["code"] == "ACME-EU")
        .expect("the zone");
    assert_eq!(zone["default_rounding"], "0.05");
    let markups = get(
        &app,
        &format!(
            "/price-zones/{}/supplier-markups",
            zone["id"].as_str().unwrap()
        ),
    )
    .await;
    assert_eq!(markups["default_percent"], "40", "{markups}");
    assert_eq!(markups["suppliers"][0]["supplier_id"], supplier.as_str());
    assert_eq!(
        markups["families"].as_array().unwrap().len(),
        2,
        "{markups}"
    );
    let types = get(&app, "/baseline-item-types").await;
    let frame = types
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["code"] == "acme_frame")
        .expect("the type");
    assert_eq!(frame["allowed_parent_codes"], json!(["acme_tower"]));
    let rules = get(&app, "/match-rules").await;
    assert!(rules
        .as_array()
        .unwrap()
        .iter()
        .any(|r| r["name"] == "Acme load fits" && r["operator"] == "at_most"));

    // The same pack again: nothing to do.
    let (status, again) = post(&app, ADMIN, "/packs/load", site_pack("1", "40", "Tower")).await;
    assert_eq!(status, StatusCode::OK, "{again}");
    assert_eq!(
        (&again["created"], &again["updated"], &again["errors"]),
        (&json!(0), &json!(0), &json!(0)),
        "{again}"
    );

    // A new version changes only what differs.
    let (status, next) = post(
        &app,
        ADMIN,
        "/packs/load",
        site_pack("2", "42.5", "Bell tower"),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{next}");
    assert_eq!(next["updated"], 2, "{next}");
    assert_eq!(
        outcome(&next, "zone_markups", "ACME-EU")["outcome"],
        "updated"
    );
    assert_eq!(
        outcome(&next, "baseline_item_type", "acme_tower")["outcome"],
        "updated"
    );
    assert_eq!(
        outcome(&next, "price_zone", "ACME-EU")["outcome"],
        "unchanged"
    );

    // The export holds them, by code, and loads back unchanged.
    let (status, exported) = export(&app, ADMIN, "code=site").await;
    assert_eq!(status, StatusCode::OK, "{exported}");
    let eu = exported["zone_markups"]
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["zone"] == "ACME-EU")
        .expect("the markups of the zone");
    assert_eq!(eu["default_percent"], "42.5", "{eu}");
    assert_eq!(
        eu["suppliers"],
        json!([{ "supplier": "NORDIC", "markup_percent": "35" }])
    );
    assert_eq!(
        eu["families"],
        json!([
            { "family": "ACME-DRIVES", "markup_percent": "60" },
            { "family": "ACME-DRIVES", "supplier": "NORDIC", "markup_percent": "55.5" }
        ])
    );
    assert!(exported["match_rules"]
        .as_array()
        .unwrap()
        .iter()
        .any(|r| r["name"] == "Acme load fits"));
    let (status, back) = post(&app, ADMIN, "/packs/load?dry_run=true", exported).await;
    assert_eq!(status, StatusCode::OK, "{back}");
    assert_eq!(
        (&back["created"], &back["updated"], &back["errors"]),
        (&json!(0), &json!(0), &json!(0)),
        "{back}"
    );

    // An export keeps a rule whose attribute was retired after it was made; loading it where the
    // rule is new (another installation) restores both as they were.
    let mut retired = site_pack("3", "42.5", "Bell tower");
    retired["attribute_definitions"][1]["active"] = json!(false);
    retired["match_rules"][0]["name"] = json!("Acme load fits, retired");
    retired["match_rules"][0]["active"] = json!(false);
    let (status, body) = post(&app, ADMIN, "/packs/load", retired).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(
        outcome(&body, "match_rule", "Acme load fits, retired")["outcome"],
        "created",
        "{body}"
    );

    // A rule that names an attribute which is not there is refused, and with it the load.
    let mut broken = site_pack("3", "42.5", "Bell tower");
    broken["match_rules"][0]["product_attribute_key"] = json!("acme_missing");
    let (status, body) = post(&app, ADMIN, "/packs/load", broken).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    assert!(body.to_string().contains("acme_missing"), "{body}");
}
