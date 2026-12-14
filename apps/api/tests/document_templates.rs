//! A company's own document templates (ADR 0116): stored in the database, used by the renderer
//! instead of the shipped file, carried by packs and removed to go back to the shipped template.

mod common;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use common::{call, setup};
use http_body_util::BodyExt;
use serde_json::{json, Value};
use sqlx::PgPool;
use tower::ServiceExt;

const ADMIN: &str = "admin@example.com";
const SALES: &str = "sales@example.com";
const ALPHA: &str = "00000000-0000-7000-8000-000000000401";
const UNIT_100: &str = "00000000-0000-7000-8000-000000000301";

/// A template that marks the PDF where a test can read it: the title is not compressed.
fn own_lines(mark: &str) -> Value {
    json!([
        format!("#set document(title: \"{mark}\")"),
        "#let d = json(\"data.json\")",
        "#let l = json(\"labels.json\")",
        "",
        "= #l.title #d.number"
    ])
}

fn template_pack(version: &str, mark: &str) -> Value {
    json!({
        "format": "tradocraft.pack",
        "format_version": 1,
        "pack": { "code": "acme-layout", "name": "Acme layout", "version": version },
        "document_templates": [ { "name": "quotation", "lines": own_lines(mark) } ]
    })
}

async fn api(
    app: &axum::Router,
    user: &str,
    method: Method,
    uri: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    call(app, user, method, &format!("/api/v1{uri}"), body).await
}

async fn quotation_pdf(app: &axum::Router, id: &str) -> (StatusCode, Vec<u8>) {
    let req = Request::builder()
        .uri(format!("/api/v1/quotations/{id}/pdf"))
        .header("x-dev-user", SALES)
        .body(Body::empty())
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    (
        status,
        res.into_body().collect().await.unwrap().to_bytes().to_vec(),
    )
}

fn contains(haystack: &[u8], needle: &str) -> bool {
    haystack
        .windows(needle.len())
        .any(|w| w == needle.as_bytes())
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_company_gets_its_own_template_and_gives_it_up_again(db: PgPool) {
    let app = setup(db).await;
    let (status, body) = api(&app, SALES, Method::GET, "/document-templates", None).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{body}");

    let (status, list) = api(&app, ADMIN, Method::GET, "/document-templates", None).await;
    assert_eq!(status, StatusCode::OK, "{list}");
    let names: Vec<&str> = list
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap())
        .collect();
    assert!(
        names.contains(&"quotation") && names.contains(&"delivery_note"),
        "{names:?}"
    );
    assert!(list
        .as_array()
        .unwrap()
        .iter()
        .all(|t| t["custom"] == false));

    // Without an own source the shipped file is shown: the place to start from.
    let (status, shipped) = api(
        &app,
        ADMIN,
        Method::GET,
        "/document-templates/quotation",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{shipped}");
    assert_eq!(shipped["custom"], false);
    assert!(shipped["source"].as_str().unwrap().contains("data.json"));

    let (status, body) = api(
        &app,
        ADMIN,
        Method::PUT,
        "/document-templates/invoice",
        Some(json!({ "source": "x" })),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{body}");
    let (status, body) = api(
        &app,
        ADMIN,
        Method::PUT,
        "/document-templates/quotation",
        Some(json!({ "source": "  " })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");

    let own = "#set document(title: \"BY-HAND\")\n#let d = json(\"data.json\")\n= #d.number\n";
    let (status, saved) = api(
        &app,
        ADMIN,
        Method::PUT,
        "/document-templates/quotation",
        Some(json!({ "source": own })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    assert_eq!(saved["custom"], true);
    let (_, shown) = api(
        &app,
        ADMIN,
        Method::GET,
        "/document-templates/quotation",
        None,
    )
    .await;
    assert_eq!(shown["source"], own);
    let (_, list) = api(&app, ADMIN, Method::GET, "/document-templates", None).await;
    let quotation = list
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["name"] == "quotation")
        .unwrap();
    assert_eq!(quotation["custom"], true);
    assert!(quotation["updated_at"].is_string(), "{quotation}");

    let (status, _) = api(
        &app,
        ADMIN,
        Method::DELETE,
        "/document-templates/quotation",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (_, back) = api(
        &app,
        ADMIN,
        Method::GET,
        "/document-templates/quotation",
        None,
    )
    .await;
    assert_eq!(back["custom"], false);
    assert_eq!(back["source"], shipped["source"]);
    // There is nothing left to remove.
    let (status, _) = api(
        &app,
        ADMIN,
        Method::DELETE,
        "/document-templates/quotation",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_pack_brings_a_template_and_documents_are_made_with_it(db: PgPool) {
    let app = setup(db).await;
    let (status, report) = api(
        &app,
        ADMIN,
        Method::POST,
        "/packs/load",
        Some(template_pack("1", "ACME-LAYOUT-ONE")),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{report}");
    assert_eq!(report["created"], 1, "{report}");
    assert_eq!(report["items"][0]["kind"], "document_template");
    assert_eq!(report["items"][0]["key"], "quotation");

    let (_, again) = api(
        &app,
        ADMIN,
        Method::POST,
        "/packs/load",
        Some(template_pack("1", "ACME-LAYOUT-ONE")),
    )
    .await;
    assert_eq!(again["unchanged"], 1, "{again}");
    let (_, next) = api(
        &app,
        ADMIN,
        Method::POST,
        "/packs/load?dry_run=true",
        Some(template_pack("2", "ACME-LAYOUT-TWO")),
    )
    .await;
    assert_eq!(next["updated"], 1, "{next}");

    // A name that is no template is a problem of the pack, not a new file on the server.
    let mut stray = template_pack("3", "X");
    stray["document_templates"][0]["name"] = json!("../quotation");
    let (status, body) = api(&app, ADMIN, Method::POST, "/packs/load", Some(stray)).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    assert!(
        body.to_string().contains("not a document template"),
        "{body}"
    );

    // The export writes the template out line by line, and loads back unchanged.
    let (status, exported) = api(&app, ADMIN, Method::GET, "/packs/export?code=site", None).await;
    assert_eq!(status, StatusCode::OK, "{exported}");
    assert_eq!(
        exported["document_templates"],
        json!([{ "name": "quotation", "lines": own_lines("ACME-LAYOUT-ONE") }])
    );
    let (_, back) = api(
        &app,
        ADMIN,
        Method::POST,
        "/packs/load?dry_run=true",
        Some(exported),
    )
    .await;
    assert_eq!(
        (&back["created"], &back["updated"], &back["errors"]),
        (&json!(0), &json!(0), &json!(0)),
        "{back}"
    );

    if !common::typst_available() {
        eprintln!("typst not installed; skipping the PDF part");
        return;
    }
    let (status, q) = api(
        &app,
        SALES,
        Method::POST,
        "/quotations",
        Some(json!({
            "customer_id": ALPHA,
            "quote_date": "2026-11-05",
            "vat_regime_override": "domestic",
            "lines": [ { "product_id": UNIT_100, "quantity": "2" } ]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{q}");
    let id = q["id"].as_str().unwrap();
    let (status, pdf) = quotation_pdf(&app, id).await;
    assert_eq!(status, StatusCode::OK);
    assert!(pdf.starts_with(b"%PDF"));
    assert!(
        contains(&pdf, "ACME-LAYOUT-ONE"),
        "the company's template was not used"
    );

    // A mistake in the company's template is told to whoever makes the document.
    let (status, _) = api(
        &app,
        ADMIN,
        Method::PUT,
        "/document-templates/quotation",
        Some(json!({ "source": "#let d = json(\"data.json\")\n#nonsense(" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (status, body) = quotation_pdf(&app, id).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let body = String::from_utf8(body).unwrap();
    assert!(body.contains("own document template `quotation`"), "{body}");
    assert!(body.contains("Typst says: error"), "{body}");
    assert!(body.contains("main.typ:2"), "{body}");
    assert!(!body.contains("/tmp"), "{body}");

    // Back to the shipped template.
    let (status, _) = api(
        &app,
        ADMIN,
        Method::DELETE,
        "/document-templates/quotation",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, pdf) = quotation_pdf(&app, id).await;
    assert_eq!(status, StatusCode::OK);
    assert!(!contains(&pdf, "ACME-LAYOUT-ONE"));
}
