//! Alternative solutions in a configurator (ADR 0113): every solution is evaluated with the same
//! inputs, the best applicable one is recommended, the user may choose another, and the
//! quotation gets the lines of the chosen one.

mod common;

use axum::http::{Method, StatusCode};
use common::{call, setup};
use serde_json::{json, Value};
use sqlx::PgPool;

const ADMIN: &str = "admin@example.com";
const SALES: &str = "sales@example.com";
const ALPHA: &str = "00000000-0000-7000-8000-000000000401";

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

fn export() -> Value {
    json!({
        "format": "tradocraft.configurator",
        "format_version": 1,
        "model": { "code": "ALT", "name": "Alternatives" },
        "definition": {
            "name": "Alternatives",
            "project": { "fields": [ { "name": "count", "type": "integer", "default": 2 } ] },
            "solutions": [
                { "id": "frames", "label": "Frames", "score": "10 - count" },
                { "id": "profiles", "label": "Profiles", "when": "count <= 20", "score": "count" }
            ],
            "outputs": [
                { "id": "frame", "code": "'FRAME-A'", "quantity": "count",
                  "when": "solution == 'frames'" },
                { "id": "profile", "code": "'PROFILE-40'", "quantity": "count * 4",
                  "when": "solution == 'profiles'" },
                { "id": "bolts", "code": "'BOLT-M8'",
                  "quantity": "solution == 'frames' ? count * 8 : count * 16" }
            ]
        }
    })
}

fn codes(lines: &Value) -> Vec<String> {
    lines
        .as_array()
        .unwrap()
        .iter()
        .map(|l| {
            format!(
                "{} x{}",
                l["code"].as_str().or(l["product_code"].as_str()).unwrap(),
                l["quantity"].as_str().unwrap().trim_end_matches(".0000")
            )
        })
        .collect()
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn solutions_are_offered_chosen_and_quoted(db: PgPool) {
    let app = setup(db).await;
    let (status, rev) = post(&app, ADMIN, "/configurator/models/import", export()).await;
    assert_eq!(status, StatusCode::CREATED, "{rev}");
    assert_eq!(rev["errors"], json!([]), "{rev}");
    let model = rev["model_id"].as_str().unwrap().to_string();
    let rev = rev["id"].as_str().unwrap().to_string();
    let (status, r) = post(
        &app,
        ADMIN,
        &format!("/configurator/revisions/{rev}/activate"),
        json!({}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{r}");

    // With two pieces the frames score 8, the profiles 2.
    let evaluate = format!("/configurator/revisions/{rev}/evaluate");
    let (status, e) = post(&app, SALES, &evaluate, json!({})).await;
    assert_eq!(status, StatusCode::OK, "{e}");
    assert_eq!(e["solution"], "frames");
    assert_eq!(codes(&e["lines"]), ["FRAME-A x2", "BOLT-M8 x16"]);
    let offered = e["solutions"].as_array().unwrap();
    assert_eq!(offered.len(), 2);
    assert_eq!(offered[0]["recommended"], true);
    assert_eq!(offered[0]["score"], "8");
    assert_eq!(offered[1]["label"], "Profiles");
    assert_eq!(
        codes(&offered[1]["lines"]),
        ["PROFILE-40 x8", "BOLT-M8 x32"]
    );
    // The lines of every solution name their products.
    assert!(offered[1]["lines"][0]["product_name"].is_string(), "{e}");

    // With eight pieces the profiles are recommended; the editor knows `solution`.
    let (_, e) = post(&app, SALES, &evaluate, json!({ "project": { "count": 8 } })).await;
    assert_eq!(e["solution"], "profiles");
    let (_, r) = post(
        &app,
        ADMIN,
        "/configurator/expressions/check",
        json!({ "source": "solution == 'frames'", "definition": export()["definition"] }),
    )
    .await;
    assert_eq!(r["ok"], true, "{r}");

    // The user's choice is saved with the configuration and decides the quotation.
    let inputs = json!({ "project": { "count": 8 }, "solution": "frames" });
    let (status, cfg) = post(
        &app,
        SALES,
        "/configurator/configurations",
        json!({ "model_id": model, "customer_id": ALPHA, "name": "Rack", "inputs": inputs }),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{cfg}");
    assert_eq!(cfg["inputs"]["solution"], "frames");
    assert_eq!(cfg["result"]["solution"], "frames");
    assert_eq!(cfg["result"]["solutions"][1]["recommended"], true);
    let id = cfg["id"].as_str().unwrap();
    let (status, q) = post(
        &app,
        SALES,
        &format!("/configurator/configurations/{id}/quote"),
        json!({}),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{q}");
    assert_eq!(
        codes(&q["quotation"]["lines"]),
        ["FRAME-A x8", "BOLT-M8 x64"]
    );

    // A choice that no longer fits is an error; it is not replaced silently.
    let (_, e) = post(
        &app,
        SALES,
        &evaluate,
        json!({ "project": { "count": 30 }, "solution": "profiles" }),
    )
    .await;
    assert_eq!(e["solution"], "profiles");
    assert!(
        e["issues"]
            .as_array()
            .unwrap()
            .iter()
            .any(|i| i["code"] == "solution_not_applicable" && i["severity"] == "error"),
        "{e}"
    );
}
