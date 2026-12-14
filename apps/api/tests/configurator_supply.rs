//! Supply terms in the configurator catalogue (ADR 0110, section 4): formulas read who supplies a
//! product and on which terms; purchase prices only in a definition that asks for them, which
//! takes the right to read purchasing to save, import or activate.

mod common;

use axum::http::{Method, StatusCode};
use chrono::{Days, Utc};
use common::{call, setup};
use serde_json::{json, Value};
use sqlx::PgPool;

const ADMIN: &str = "admin@example.com";
/// A sales manager designs configurators and does not read purchasing.
const MANAGER: &str = "manager@example.com";
const SALES: &str = "sales@example.com";
const BOLT: &str = "00000000-0000-7000-8000-000000000309"; // BOLT-M8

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

async fn put(app: &axum::Router, user: &str, uri: &str, body: Value) -> (StatusCode, Value) {
    call(app, user, Method::PUT, &format!("/api/v1{uri}"), Some(body)).await
}

/// A supplier with BOLT-M8 on its price list, priced since last month.
#[allow(clippy::too_many_arguments)]
async fn supplies_bolt(
    app: &axum::Router,
    code: &str,
    discount: &str,
    preferred: bool,
    lead: i32,
    moq: &str,
    prices: Value,
) {
    let (status, s) = post(
        app,
        ADMIN,
        "/suppliers",
        json!({ "name": format!("{code} GmbH"), "code": code, "country": "de", "discount_percent": discount }),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{s}");
    let base = format!("/suppliers/{}/products/{BOLT}", s["id"].as_str().unwrap());
    let (status, sp) = post(
        app,
        ADMIN,
        &base,
        json!({ "supplier_product_code": format!("{code}-M8"), "moq": moq, "lead_time_days": lead,
                "is_preferred": preferred }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{sp}");
    let from = Utc::now()
        .date_naive()
        .checked_sub_days(Days::new(30))
        .unwrap();
    let (status, r) = put(
        app,
        ADMIN,
        &format!("{base}/prices"),
        json!({ "valid_from": from, "breaks": prices }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{r}");
}

fn export(code: &str, purchase_prices: bool, computed: Value) -> Value {
    let mut definition = json!({ "name": code, "project": { "computed": computed } });
    if purchase_prices {
        definition["catalog"] = json!({ "purchase_prices": true });
    }
    json!({
        "format": "tradocraft.configurator",
        "format_version": 1,
        "model": { "code": code, "name": code },
        "definition": definition
    })
}

fn value(e: &Value, name: &str) -> Value {
    e["project"]
        .as_array()
        .unwrap()
        .iter()
        .find(|v| v["name"] == name)
        .unwrap_or_else(|| panic!("no value {name} in {e}"))["value"]
        .clone()
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn formulas_read_supply_terms_and_prices_only_on_request(db: PgPool) {
    let app = setup(db).await;
    // The second supplier is the preferred one; the first sorts first by code.
    supplies_bolt(
        &app,
        "AAA",
        "0",
        false,
        20,
        "100",
        json!([{ "min_quantity": "100", "unit_price": "0.60" }]),
    )
    .await;
    supplies_bolt(
        &app,
        "ZED",
        "10",
        true,
        7,
        "10",
        json!([{ "min_quantity": "10", "unit_price": "1.00" },
               { "min_quantity": "500", "unit_price": "0.50" }]),
    )
    .await;

    // Terms: any designer may use them, and every user sees the same values.
    let terms = export(
        "TERMS",
        false,
        json!([
            { "name": "lead", "expr": "product('BOLT-M8').supply.lead_time_days" },
            { "name": "supplier", "expr": "product('BOLT-M8').supply.supplier" },
            { "name": "their_code", "expr": "product('BOLT-M8').supply.supplier_code" },
            { "name": "moq", "expr": "product('BOLT-M8').supply.moq" },
            { "name": "all", "expr": "map(product('BOLT-M8').suppliers, s => s.supplier)" },
            { "name": "made", "expr": "product('FRAME-A').supply" }
        ]),
    );
    let (status, rev) = post(&app, MANAGER, "/configurator/models/import", terms.clone()).await;
    assert_eq!(status, StatusCode::CREATED, "{rev}");
    assert_eq!(rev["errors"], json!([]), "{rev}");
    let terms_rev = rev["id"].as_str().unwrap().to_string();
    let (status, r) = post(
        &app,
        MANAGER,
        &format!("/configurator/revisions/{terms_rev}/activate"),
        json!({}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{r}");
    let (status, e) = post(
        &app,
        SALES,
        &format!("/configurator/revisions/{terms_rev}/evaluate"),
        json!({}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{e}");
    assert_eq!(e["issues"], json!([]), "{e}");
    assert_eq!(value(&e, "lead"), json!(7));
    assert_eq!(value(&e, "supplier"), json!("ZED"));
    assert_eq!(value(&e, "their_code"), json!("ZED-M8"));
    assert_eq!(value(&e, "moq"), json!("10"));
    assert_eq!(value(&e, "all"), json!(["ZED", "AAA"]));
    assert_eq!(value(&e, "made"), Value::Null);

    // A formula of that definition cannot read a price: the definition has errors, the editor's
    // check says why, and the draft cannot be activated.
    let price = json!([{ "name": "cost", "expr": "product('BOLT-M8').supply.net_price" }]);
    let (status, rev) = post(
        &app,
        MANAGER,
        "/configurator/models/import",
        export("SNEAKY", false, price.clone()),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{rev}");
    assert!(
        rev["errors"][0]["message"]
            .as_str()
            .unwrap()
            .contains("catalog.purchase_prices"),
        "{rev}"
    );
    let sneaky = rev["id"].as_str().unwrap().to_string();
    let (status, _) = post(
        &app,
        MANAGER,
        &format!("/configurator/revisions/{sneaky}/activate"),
        json!({}),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let (status, r) = post(
        &app,
        MANAGER,
        "/configurator/expressions/check",
        json!({ "source": "product('BOLT-M8').supply.net_price", "definition": terms["definition"] }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{r}");
    assert_eq!(r["ok"], false, "{r}");

    // Opting in takes the right to read purchasing: to save, to import and to activate.
    let priced = export(
        "PRICED",
        true,
        json!([
            { "name": "net", "expr": "product('BOLT-M8').supply.net_price" },
            { "name": "list", "expr": "product('BOLT-M8').supply.list_price" },
            { "name": "currency", "expr": "product('BOLT-M8').supply.currency" },
            { "name": "cheapest", "expr": "min(map(product('BOLT-M8').suppliers, s => s.net_price))" }
        ]),
    );
    let (status, r) = put(
        &app,
        MANAGER,
        &format!("/configurator/revisions/{sneaky}"),
        json!({ "definition": priced["definition"] }),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{r}");
    let (status, r) = post(&app, MANAGER, "/configurator/models/import", priced.clone()).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{r}");
    let (status, r) = post(
        &app,
        MANAGER,
        "/configurator/models",
        json!({ "code": "NEW", "name": "New", "definition": priced["definition"] }),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{r}");
    let (status, rev) = post(&app, ADMIN, "/configurator/models/import", priced).await;
    assert_eq!(status, StatusCode::CREATED, "{rev}");
    assert_eq!(rev["errors"], json!([]), "{rev}");
    assert_eq!(rev["definition"]["catalog"]["purchase_prices"], true);
    let priced_rev = rev["id"].as_str().unwrap().to_string();
    let activate = format!("/configurator/revisions/{priced_rev}/activate");
    let (status, r) = post(&app, MANAGER, &activate, json!({})).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{r}");
    let (status, r) = post(&app, ADMIN, &activate, json!({})).await;
    assert_eq!(status, StatusCode::OK, "{r}");

    // What the revision reads does not depend on who runs it: the price of the minimum order
    // quantity today, less the supplier's discount.
    for user in [SALES, ADMIN] {
        let (status, e) = post(
            &app,
            user,
            &format!("/configurator/revisions/{priced_rev}/evaluate"),
            json!({}),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{e}");
        assert_eq!(e["issues"], json!([]), "{e}");
        assert_eq!(value(&e, "list"), json!("1"));
        assert_eq!(value(&e, "net"), json!("0.9"));
        assert_eq!(value(&e, "currency"), json!("EUR"));
        assert_eq!(value(&e, "cheapest"), json!("0.6"));
    }
}
