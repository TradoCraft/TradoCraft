//! Product pictures and videos: the default item, listing, documents and permissions.

mod common;

use axum::http::{Method, StatusCode};
use common::{call, jpeg, raw, setup, Who};
use serde_json::{json, Value};
use sqlx::PgPool;

const UNIT_100: &str = "00000000-0000-7000-8000-000000000301";
const HOSE_25: &str = "00000000-0000-7000-8000-000000000304";
const ALPHA: &str = "00000000-0000-7000-8000-000000000401";
const SALES: &str = "admin@example.com"; // may change products and quote
const VIEWER: &str = "viewer@example.com";

/// A valid 1x1 PNG (a document renderer has to be able to decode it).
const PNG: &[u8] = &[
    0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44, 0x52,
    0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x02, 0x00, 0x00, 0x00, 0x90, 0x77, 0x53,
    0xde, 0x00, 0x00, 0x00, 0x0c, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9c, 0x63, 0xf8, 0xcf, 0xc0, 0x00,
    0x00, 0x03, 0x01, 0x01, 0x00, 0xc9, 0xfe, 0x92, 0xef, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4e,
    0x44, 0xae, 0x42, 0x60, 0x82,
];

fn mp4() -> Vec<u8> {
    let mut v = b"\0\0\0\x18ftypmp42\0\0\0\0mp42isom".to_vec();
    v.extend([0u8; 32]);
    v
}

async fn upload(
    app: &axum::Router,
    user: &str,
    product: &str,
    body: Vec<u8>,
    q: &str,
) -> (StatusCode, Value) {
    let (status, _, bytes) = raw(
        app,
        Who::Staff(user),
        Method::POST,
        &format!("/api/v1/products/{product}/media{q}"),
        Some(("application/octet-stream", body)),
    )
    .await;
    let v = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    (status, v)
}

async fn list(app: &axum::Router, product: &str) -> Vec<Value> {
    let (status, v) = call(
        app,
        SALES,
        Method::GET,
        &format!("/api/v1/products/{product}/media"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    v.as_array().unwrap().clone()
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_first_upload_is_the_default_and_the_default_can_be_changed(db: PgPool) {
    let app = setup(db).await;
    assert!(list(&app, UNIT_100).await.is_empty());
    let (status, _, _) = raw(
        &app,
        Who::Staff(SALES),
        Method::GET,
        &format!("/api/v1/products/{UNIT_100}/media/default"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (s, first) = upload(
        &app,
        SALES,
        UNIT_100,
        PNG.to_vec(),
        "?filename=front.png&caption=Front",
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{first}");
    assert_eq!(first["is_default"], true);
    assert_eq!(first["kind"], "image");
    assert_eq!(first["caption"], "Front");

    let (s, clip) = upload(&app, SALES, UNIT_100, mp4(), "?filename=demo.mp4").await;
    assert_eq!(s, StatusCode::CREATED, "{clip}");
    assert_eq!(clip["kind"], "video");
    assert_eq!(clip["content_type"], "video/mp4");
    assert_eq!(clip["is_default"], false);

    let (s, second) = upload(&app, SALES, UNIT_100, jpeg(7), "").await;
    assert_eq!(s, StatusCode::CREATED);
    assert_eq!(second["is_default"], false);

    // the default is served and shown on the product, in the list and on the detail
    let (s, headers, bytes) = raw(
        &app,
        Who::Staff(SALES),
        Method::GET,
        &format!("/api/v1/products/{UNIT_100}/media/default"),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(headers["content-type"], "image/png");
    assert_eq!(bytes, PNG);
    let (_, p) = call(
        &app,
        SALES,
        Method::GET,
        &format!("/api/v1/products/{UNIT_100}"),
        None,
    )
    .await;
    assert_eq!(p["default_media_id"], first["id"]);
    assert_eq!(p["default_media_kind"], "image");
    let (_, products) = call(&app, SALES, Method::GET, "/api/v1/products?limit=200", None).await;
    let items = products
        .as_array()
        .cloned()
        .unwrap_or_else(|| products["items"].as_array().unwrap().clone());
    let listed = items.iter().find(|p| p["id"] == UNIT_100).unwrap();
    assert_eq!(listed["default_media_id"], first["id"]);
    assert!(items.iter().find(|p| p["id"] == HOSE_25).unwrap()["default_media_id"].is_null());

    // choosing another default moves it; the default is listed first
    let (s, m) = call(
        &app,
        SALES,
        Method::PATCH,
        &format!(
            "/api/v1/products/{UNIT_100}/media/{}",
            second["id"].as_str().unwrap()
        ),
        Some(json!({ "is_default": true })),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{m}");
    assert_eq!(m["is_default"], true);
    let l = list(&app, UNIT_100).await;
    assert_eq!(l.len(), 3);
    assert_eq!(l[0]["id"], second["id"]);
    assert_eq!(l.iter().filter(|m| m["is_default"] == true).count(), 1);

    // the default cannot be unset, only replaced
    let (s, _) = call(
        &app,
        SALES,
        Method::PATCH,
        &format!(
            "/api/v1/products/{UNIT_100}/media/{}",
            second["id"].as_str().unwrap()
        ),
        Some(json!({ "is_default": false })),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);

    // captions can be edited
    let (s, m) = call(
        &app,
        SALES,
        Method::PATCH,
        &format!(
            "/api/v1/products/{UNIT_100}/media/{}",
            clip["id"].as_str().unwrap()
        ),
        Some(json!({ "caption": " Demo " })),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(m["caption"], "Demo");

    // deleting the default promotes the oldest remaining item
    let (s, _) = call(
        &app,
        SALES,
        Method::DELETE,
        &format!(
            "/api/v1/products/{UNIT_100}/media/{}",
            second["id"].as_str().unwrap()
        ),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    let l = list(&app, UNIT_100).await;
    assert_eq!(l.len(), 2);
    assert_eq!(l[0]["id"], first["id"]);
    assert_eq!(l[0]["is_default"], true);
    // deleting the last ones leaves the product without a default
    for m in &l {
        let (s, _) = call(
            &app,
            SALES,
            Method::DELETE,
            &format!(
                "/api/v1/products/{UNIT_100}/media/{}",
                m["id"].as_str().unwrap()
            ),
            None,
        )
        .await;
        assert_eq!(s, StatusCode::NO_CONTENT);
    }
    assert!(list(&app, UNIT_100).await.is_empty());
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn deleting_an_item_frees_its_file_and_blob(db: PgPool) {
    let (app, blobs) = common::setup_with_blobs(db.clone()).await;
    let (s, m) = upload(&app, SALES, UNIT_100, PNG.to_vec(), "?filename=a.png").await;
    assert_eq!(s, StatusCode::CREATED, "{m}");
    let id: uuid::Uuid = m["id"].as_str().unwrap().parse().unwrap();
    let key: String = sqlx::query_scalar("SELECT storage_key FROM core.files WHERE id = $1")
        .bind(id)
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(blobs.get(&key).await.unwrap(), PNG);

    let (s, _) = call(
        &app,
        SALES,
        Method::DELETE,
        &format!("/api/v1/products/{UNIT_100}/media/{id}"),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    let left: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM core.files WHERE id = $1)")
        .bind(id)
        .fetch_one(&db)
        .await
        .unwrap();
    assert!(!left, "the file record outlives the media item");
    assert!(
        blobs.get(&key).await.is_ok(),
        "a running backup may still need the blob"
    );
    assert_eq!(
        blobs
            .sweep_orphans(&db, std::time::Duration::ZERO)
            .await
            .unwrap(),
        1
    );
    assert!(
        blobs.get(&key).await.is_err(),
        "the blob outlives the media item"
    );
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn uploads_are_checked_and_scoped_to_their_product(db: PgPool) {
    let app = setup(db.clone()).await;
    let (s, _) = upload(
        &app,
        SALES,
        UNIT_100,
        b"<svg onload=alert(1)></svg>".to_vec(),
        "",
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    let (s, _) = upload(&app, SALES, UNIT_100, b"%PDF-1.7 hello".to_vec(), "").await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    let (s, _) = upload(&app, SALES, UNIT_100, vec![], "").await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);

    // a file id created outside product media (e.g. a ticket/chatter/repair file) cannot be adopted
    let foreign_file_id = "00000000-0000-7000-8000-0000000000e0";
    sqlx::query(
        "INSERT INTO core.files (id, company_id, filename, content_type, size_bytes, uploader_name, storage_key)
         VALUES ($1::uuid, '00000000-0000-7000-8000-000000000001', 'other.png', 'image/png', 67, 'x', '00000000-0000-7000-8000-0000000000e0')",
    )
    .bind(foreign_file_id)
    .execute(&db)
    .await
    .unwrap();
    let (s, _) = upload(
        &app,
        SALES,
        UNIT_100,
        PNG.to_vec(),
        &format!("?client_id={foreign_file_id}"),
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT);

    // a retried upload is the same item; the same id on another product is refused
    let id = "00000000-0000-7000-8000-0000000000e1";
    let (s, a) = upload(
        &app,
        SALES,
        UNIT_100,
        PNG.to_vec(),
        &format!("?client_id={id}"),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED);
    let (s, b) = upload(
        &app,
        SALES,
        UNIT_100,
        PNG.to_vec(),
        &format!("?client_id={id}"),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED);
    assert_eq!(a["id"], b["id"]);
    assert_eq!(list(&app, UNIT_100).await.len(), 1);
    let (s, _) = upload(
        &app,
        SALES,
        HOSE_25,
        PNG.to_vec(),
        &format!("?client_id={id}"),
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT);
    // the file is not reachable through another product
    let (s, _, _) = raw(
        &app,
        Who::Staff(SALES),
        Method::GET,
        &format!("/api/v1/products/{HOSE_25}/media/{id}"),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    let (s, _) = call(
        &app,
        SALES,
        Method::DELETE,
        &format!("/api/v1/products/{HOSE_25}/media/{id}"),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    let (s, _, _) = raw(
        &app,
        Who::Staff(SALES),
        Method::POST,
        "/api/v1/products/00000000-0000-7000-8000-0000000000ff/media",
        Some(("application/octet-stream", PNG.to_vec())),
    )
    .await;
    assert_eq!(s, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn reading_needs_read_and_changing_needs_write(db: PgPool) {
    let app = setup(db).await;
    let (s, m) = upload(&app, SALES, UNIT_100, PNG.to_vec(), "").await;
    assert_eq!(s, StatusCode::CREATED);
    let uri = format!("/api/v1/products/{UNIT_100}/media");
    let (s, _, _) = raw(
        &app,
        Who::Staff("nobody@example.com"),
        Method::GET,
        &uri,
        None,
    )
    .await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);
    let (s, _) = upload(&app, VIEWER, UNIT_100, PNG.to_vec(), "").await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    let (s, _) = call(
        &app,
        VIEWER,
        Method::DELETE,
        &format!("{uri}/{}", m["id"].as_str().unwrap()),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    let (s, _) = call(&app, VIEWER, Method::GET, &uri, None).await;
    assert_eq!(s, StatusCode::OK);
}

/// Whether the PDF contains an embedded image object.
fn has_image(pdf: &[u8]) -> bool {
    let path = std::env::temp_dir().join(format!("pm-{}.pdf", uuid::Uuid::now_v7()));
    if std::fs::write(&path, pdf).is_ok() {
        let out = std::process::Command::new("pdfimages")
            .arg("-list")
            .arg(&path)
            .output();
        let _ = std::fs::remove_file(&path);
        if let Ok(out) = out
            && out.status.success()
        {
            return String::from_utf8_lossy(&out.stdout)
                .lines()
                .any(|l| l.contains(" image "));
        }
    }
    pdf.windows(15).any(|w| w == b"/Subtype /Image")
}

async fn quotation_pdf(app: &axum::Router) -> Vec<u8> {
    let (s, q) = call(app, SALES, Method::POST, "/api/v1/quotations", Some(json!({
        "customer_id": ALPHA, "quote_date": "2026-11-05", "vat_regime_override": "domestic",
        "lines": [{ "product_id": UNIT_100, "quantity": "2" }, { "product_id": HOSE_25, "quantity": "1" }]
    }))).await;
    assert_eq!(s, StatusCode::CREATED, "{q}");
    let (s, _, pdf) = raw(
        app,
        Who::Staff(SALES),
        Method::GET,
        &format!("/api/v1/quotations/{}/pdf", q["id"].as_str().unwrap()),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert!(pdf.starts_with(b"%PDF"));
    pdf
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_default_picture_is_printed_on_the_quotation(db: PgPool) {
    if !common::typst_available() {
        eprintln!("typst not installed; skipping PDF test");
        return;
    }
    let app = setup(db).await;
    assert!(!has_image(&quotation_pdf(&app).await));
    // a video as the default prints nothing
    let (s, _) = upload(&app, SALES, UNIT_100, mp4(), "").await;
    assert_eq!(s, StatusCode::CREATED);
    assert!(!has_image(&quotation_pdf(&app).await));
    // a picture as the default is embedded
    let (s, png) = upload(&app, SALES, UNIT_100, PNG.to_vec(), "").await;
    assert_eq!(s, StatusCode::CREATED);
    let (s, _) = call(
        &app,
        SALES,
        Method::PATCH,
        &format!(
            "/api/v1/products/{UNIT_100}/media/{}",
            png["id"].as_str().unwrap()
        ),
        Some(json!({ "is_default": true })),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert!(has_image(&quotation_pdf(&app).await), "no image in the PDF");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn svg_pictures_are_accepted_when_safe_and_rejected_when_unsafe(db: PgPool) {
    let app = setup(db).await;
    let svg =
        b"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 10 10\"><rect width=\"10\" height=\"10\"/></svg>";

    let (s, item) = upload(&app, SALES, UNIT_100, svg.to_vec(), "?filename=diagram.svg").await;
    assert_eq!(s, StatusCode::CREATED, "{item}");
    assert_eq!(item["kind"], "image");
    assert_eq!(item["content_type"], "image/svg+xml");
    assert_eq!(item["filename"], "diagram.svg");

    let media_id = item["id"].as_str().unwrap();
    let (s, headers, body) = raw(
        &app,
        Who::Staff(SALES),
        Method::GET,
        &format!("/api/v1/products/{UNIT_100}/media/{media_id}"),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(headers["content-type"], "image/svg+xml");
    assert_eq!(headers["x-content-type-options"], "nosniff");
    assert_eq!(
        headers["content-security-policy"],
        "default-src 'none'; style-src 'unsafe-inline'; sandbox"
    );
    assert_eq!(body.as_slice(), svg);

    let unsafe_svg = b"<svg xmlns=\"http://www.w3.org/2000/svg\"><script>alert(1)</script></svg>";
    let (s, _) = upload(
        &app,
        SALES,
        UNIT_100,
        unsafe_svg.to_vec(),
        "?filename=bad.svg",
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
}

const COMPANY_B: &str = "00000000-0000-7000-8000-000000000002";

/// `admin@example.com` also works for a second company, which shares the products.
async fn add_company_b(db: &PgPool) {
    sqlx::query(
        "INSERT INTO core.companies (id, name, legal_name, country_code, currency, default_language)
         VALUES ($1::uuid, 'Company B', 'Company B NV', 'BE', 'EUR', 'en')",
    )
    .bind(COMPANY_B)
    .execute(db)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO core.user_companies (user_id, company_id, roles)
         SELECT id, $1::uuid, ARRAY['admin'] FROM core.users WHERE email = $2",
    )
    .bind(COMPANY_B)
    .bind(SALES)
    .execute(db)
    .await
    .unwrap();
}

/// A request as `admin@example.com` working for company B.
async fn as_b(
    app: &axum::Router,
    method: Method,
    uri: &str,
    body: Option<(&str, Vec<u8>)>,
) -> (StatusCode, Value) {
    use http_body_util::BodyExt;
    let mut req = axum::http::Request::builder()
        .method(method)
        .uri(uri)
        .header("x-dev-user", SALES)
        .header("x-company-id", COMPANY_B);
    let body = match body {
        Some((ct, b)) => {
            req = req.header("content-type", ct);
            axum::body::Body::from(b)
        }
        None => axum::body::Body::empty(),
    };
    let res = tower::ServiceExt::oneshot(app.clone(), req.body(body).unwrap())
        .await
        .unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn only_the_uploading_company_renames_or_removes_an_item(db: PgPool) {
    let app = setup(db.clone()).await;
    add_company_b(&db).await;
    let (s, a) = upload(&app, SALES, UNIT_100, PNG.to_vec(), "").await;
    assert_eq!(s, StatusCode::CREATED, "{a}");
    let a_id = a["id"].as_str().unwrap().to_string();
    let item = format!("/api/v1/products/{UNIT_100}/media/{a_id}");

    // Company B sees the item of the shared product, but may not rename or remove it.
    let (s, v) = as_b(
        &app,
        Method::PATCH,
        &item,
        Some((
            "application/json",
            json!({ "caption": "B's name" }).to_string().into_bytes(),
        )),
    )
    .await;
    assert_eq!(s, StatusCode::FORBIDDEN, "{v}");
    let (s, v) = as_b(&app, Method::DELETE, &item, None).await;
    assert_eq!(s, StatusCode::FORBIDDEN, "{v}");
    // The web form sends the unchanged caption with the default: that is no caption change.
    let (s, v) = as_b(
        &app,
        Method::PATCH,
        &item,
        Some((
            "application/json",
            json!({ "caption": "", "is_default": true })
                .to_string()
                .into_bytes(),
        )),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let (s, _, _) = raw(&app, Who::Staff(SALES), Method::GET, &item, None).await;
    assert_eq!(s, StatusCode::OK, "the file of company A is still there");
    assert_eq!(list(&app, UNIT_100).await[0]["caption"], "");

    // Company B adds its own item and picks it as the default: the default is the product's.
    let (s, b) = as_b(
        &app,
        Method::POST,
        &format!("/api/v1/products/{UNIT_100}/media"),
        Some(("application/octet-stream", PNG.to_vec())),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{b}");
    let b_item = format!(
        "/api/v1/products/{UNIT_100}/media/{}",
        b["id"].as_str().unwrap()
    );
    let (s, v) = as_b(
        &app,
        Method::PATCH,
        &b_item,
        Some((
            "application/json",
            json!({ "is_default": true }).to_string().into_bytes(),
        )),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    // Company A may set its own item back as the default, and company B removes its own.
    let (s, v) = call(
        &app,
        SALES,
        Method::PATCH,
        &item,
        Some(json!({ "is_default": true })),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let (s, v) = as_b(&app, Method::DELETE, &b_item, None).await;
    assert_eq!(s, StatusCode::NO_CONTENT, "{v}");
    let left = list(&app, UNIT_100).await;
    assert_eq!(left.len(), 1);
    assert_eq!(left[0]["id"], a_id.as_str());
}
