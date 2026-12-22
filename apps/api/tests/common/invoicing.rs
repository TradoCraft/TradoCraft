//! A company that can invoice: a customer document from order to delivery, and calls as its users.

use axum::http::{Method, StatusCode};
use serde_json::{json, Value};
use sqlx::PgPool;
use uuid::Uuid;

use super::{call, raw, setup_test_environment};

pub const ADMIN: &str = "admin@example.com";
pub const SALES: &str = "sales@example.com";
pub const VIEWER: &str = "viewer@example.com";
pub const COMPANY: &str = "00000000-0000-7000-8000-000000000001";
pub const ALPHA: &str = "00000000-0000-7000-8000-000000000401";
pub const FRAME: &str = "00000000-0000-7000-8000-000000000307";

pub struct Env {
    pub app: axum::Router,
    pub db: PgPool,
}

pub fn text(v: &Value) -> String {
    v.as_str().unwrap_or_else(|| panic!("{v}")).to_string()
}

pub fn codes(state: &Value) -> Vec<String> {
    state["problems"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| text(&p["code"]))
        .collect()
}

impl Env {
    pub async fn new(db: PgPool) -> Self {
        let app = setup_test_environment(db.clone()).await;
        let e = Env { app, db };
        e.sql("UPDATE products.products SET included_in_turnover = true")
            .await;
        e
    }

    pub async fn sql(&self, sql: &str) {
        sqlx::raw_sql(sqlx::AssertSqlSafe(sql.to_string()))
            .execute(&self.db)
            .await
            .unwrap();
    }

    pub async fn call(
        &self,
        user: &str,
        method: Method,
        uri: &str,
        body: Value,
    ) -> (StatusCode, Value) {
        let body = (method != Method::GET).then_some(body);
        call(&self.app, user, method, &format!("/api/v1{uri}"), body).await
    }

    pub async fn ok(&self, method: Method, uri: &str, body: Value) -> Value {
        let (status, v) = self.call(ADMIN, method.clone(), uri, body).await;
        assert!(status.is_success(), "{method} {uri}: {status} {v}");
        v
    }

    pub async fn state(&self, id: &str) -> Value {
        self.ok(
            Method::GET,
            &format!("/customer-invoices/{id}/einvoice"),
            json!({}),
        )
        .await
    }

    pub async fn settings(&self, body: Value) -> Value {
        self.ok(Method::PUT, "/finance/einvoice-settings", body)
            .await
    }

    pub async fn post(&self, id: &str) -> (StatusCode, Value) {
        self.call(
            ADMIN,
            Method::POST,
            &format!("/customer-invoices/{id}/post"),
            json!({}),
        )
        .await
    }

    pub async fn xml(&self, name: &str, id: &str) -> String {
        let (status, headers, bytes) = raw(
            &self.app,
            super::Who::Staff(ADMIN),
            Method::GET,
            &format!("/api/v1/customer-invoices/{id}/einvoice/xml"),
            None,
        )
        .await;
        let xml = String::from_utf8(bytes).unwrap();
        assert_eq!(status, StatusCode::OK, "{xml}");
        assert_eq!(headers["content-type"], "application/xml");
        assert_eq!(headers["cache-control"], "private, no-store");
        if let Ok(folder) = std::env::var("EINVOICE_OUT") {
            std::fs::create_dir_all(&folder).unwrap();
            std::fs::write(format!("{folder}/{name}.xml"), &xml).unwrap();
        }
        xml
    }

    /// A draft invoice for three frames that were ordered, picked and shipped.
    pub async fn draft(&self) -> String {
        let p = Method::POST;
        let code = Uuid::now_v7().simple().to_string();
        let wh = self
            .ok(
                p.clone(),
                "/inventory/warehouses",
                json!({ "code": &code[20..], "name": code }),
            )
            .await;
        let at = text(&wh["locations"][0]["id"]);
        self.ok(
            p.clone(),
            "/inventory/receipts",
            json!({ "id": Uuid::now_v7(), "location_id": at, "product_id": FRAME, "quantity": "3" }),
        )
        .await;
        let quote = self
            .ok(
                p.clone(),
                "/quotations",
                json!({ "customer_id": ALPHA, "purpose": "stock", "lines": [{ "product_id": FRAME, "quantity": "3" }] }),
            )
            .await;
        let quote = text(&quote["id"]);
        self.ok(p.clone(), &format!("/quotations/{quote}/send"), json!({}))
            .await;
        let order = self
            .ok(
                p.clone(),
                &format!("/quotations/{quote}/convert"),
                json!({ "customer_reference": "PO-778" }),
            )
            .await;
        let line = text(&order["lines"][0]["id"]);
        let order = text(&order["order"]["id"]);
        self.ok(p.clone(), &format!("/orders/{order}/send"), json!({}))
            .await;
        self.ok(p.clone(), &format!("/orders/{order}/confirm"), json!({}))
            .await;
        self.ok(
            Method::PUT,
            &format!("/inventory/order-lines/{line}/reservation"),
            json!({ "quantity": "3" }),
        )
        .await;
        let note = self
            .ok(p.clone(), &format!("/orders/{order}/deliveries"), json!({}))
            .await;
        let shipped = self
            .ok(
                p.clone(),
                &format!("/deliveries/{}/ship", text(&note["id"])),
                json!({}),
            )
            .await;
        let draft = self
            .ok(
                p,
                "/customer-invoices",
                json!({
                    "delivery_note_id": shipped["id"],
                    "document_date": chrono::Utc::now().date_naive(),
                    "lines": [{ "delivery_line_id": shipped["lines"][0]["id"], "quantity": "3" }],
                }),
            )
            .await;
        text(&draft["document"]["id"])
    }
}
