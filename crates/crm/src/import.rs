//! Customers as an importable entity (ADR 0029, ADR 0067): an export and an all-or-nothing
//! upsert-by-`code` import in CSV, XLSX or ODS. The commercial terms (price zone, discount, payment
//! terms) are those of the active company. Everything shared lives in `tradocraft_core::import`;
//! this file holds only what is the customers'.

use std::collections::HashMap;

use axum::body::Bytes;
use axum::extract::{DefaultBodyLimit, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::Json;
use rust_decimal::Decimal;
use sqlx::{PgConnection, PgPool};
use tradocraft_core::csv_io::{self, ImportParams, ImportReport};
use tradocraft_core::error::ErrorBody;
use tradocraft_core::import::{
    self, AuditEvent, BinaryFile, Cell, CellValue, Cells, Column, ColumnKind, ExportParams,
    ExportTable, ImportEntity, Importable, Row, Table,
};
use tradocraft_core::{AppResult, AppState, CurrentUser, Permission};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use uuid::Uuid;

use crate::{
    insert_customer, resolve_customer_vat_regime, update_customer_row, upsert_terms, Customer,
    CustomerInput, CustomerRow, SELECT_CUSTOMER,
};

/// The columns, in export order. `code` is the key; the others are optional in an import file.
/// `required` means a new customer needs a value.
const COLUMNS: [Column; 26] = [
    Column::new("code", ColumnKind::Code, true),
    Column::new("name", ColumnKind::Text, true),
    Column::new("vat_number", ColumnKind::Text, false),
    Column::new("email", ColumnKind::Text, false),
    Column::new("phone", ColumnKind::Text, false),
    Column::new("street", ColumnKind::Text, false),
    Column::new("postal_code", ColumnKind::Text, false),
    Column::new("city", ColumnKind::Text, false),
    Column::new("country_code", ColumnKind::Code, false),
    Column::new("language", ColumnKind::Code, false),
    Column::new("active", ColumnKind::Boolean, false),
    Column::new("price_zone_code", ColumnKind::Code, true),
    Column::new("discount_percent", ColumnKind::Decimal, false),
    Column::new("payment_terms_days", ColumnKind::Integer, false),
    Column::new("vat_regime", ColumnKind::Code, false),
    Column::new("delivery_street", ColumnKind::Text, false),
    Column::new("delivery_postal_code", ColumnKind::Text, false),
    Column::new("delivery_city", ColumnKind::Text, false),
    Column::new("delivery_country_code", ColumnKind::Code, false),
    Column::new("blocked", ColumnKind::Boolean, false),
    Column::new("blocked_reason", ColumnKind::Text, false),
    Column::new("website", ColumnKind::Text, false),
    Column::new("mobile", ColumnKind::Text, false),
    Column::new("fax", ColumnKind::Text, false),
    Column::new("peppol_id", ColumnKind::Text, false),
    Column::new("invoice_reference", ColumnKind::Text, false),
];

/// One customer as the cells of an export row, in [`COLUMNS`] order.
fn export_row(c: &Customer) -> Vec<CellValue> {
    let opt = |v: &Option<String>| CellValue::text(v.clone().unwrap_or_default());
    vec![
        CellValue::text(&c.code),
        CellValue::text(&c.name),
        opt(&c.vat_number),
        opt(&c.email),
        opt(&c.phone),
        CellValue::text(&c.street),
        CellValue::text(&c.postal_code),
        CellValue::text(&c.city),
        CellValue::text(&c.country_code),
        CellValue::text(&c.language),
        CellValue::Bool(c.active),
        opt(&c.price_zone_code),
        c.discount_percent
            .map_or(CellValue::Empty, |d| CellValue::Number(d.normalize())),
        c.payment_terms_days
            .map_or(CellValue::Empty, |d| CellValue::int(d.into())),
        CellValue::text(&c.vat_regime),
        CellValue::text(&c.delivery_street),
        CellValue::text(&c.delivery_postal_code),
        CellValue::text(&c.delivery_city),
        CellValue::text(c.delivery_country_code.clone().unwrap_or_default()),
        CellValue::Bool(c.blocked),
        CellValue::text(&c.blocked_reason),
        CellValue::text(&c.website),
        CellValue::text(&c.mobile),
        CellValue::text(&c.fax),
        CellValue::text(&c.peppol_id),
        CellValue::text(&c.invoice_reference),
    ]
}

/// What a valid row would write: the customer and the zone its terms belong to.
pub struct CustomerChange {
    before: Option<crate::GeneralFields>,
    input: CustomerInput,
    /// The price zone of the terms; none means the customer has no terms here.
    zone: Option<Uuid>,
}

pub struct CustomerContext {
    zones: HashMap<String, Uuid>,
    company_country: String,
}

/// Whether the stored customer already equals what the row would write (so nothing is written).
fn same(existing: &Customer, i: &CustomerInput, zone: Option<Uuid>) -> bool {
    let target_regime = i.vat_regime.as_deref().unwrap_or(&existing.vat_regime);
    existing.name == i.name
        && existing.vat_number == i.vat_number
        && existing.vat_regime == target_regime
        && existing.email == i.email
        && existing.phone == i.phone
        && existing.street == i.street
        && existing.postal_code == i.postal_code
        && existing.city == i.city
        && existing.country_code == i.country_code
        && existing.language == i.language
        && existing.active == i.active
        && existing.general() == i.general()
        && existing.price_zone_id == zone
        && (zone.is_none()
            || (existing.discount_percent == Some(i.discount_percent)
                && existing.payment_terms_days == Some(i.payment_terms_days)))
}

/// Overlays the general columns of the file on the input. A value sets the field, a blank cell
/// clears it and a missing column keeps it.
fn apply_general(cells: &mut Cells<'_>, input: &mut CustomerInput) {
    fn text(cells: &mut Cells<'_>, column: &str, target: &mut Option<String>) {
        match cells.text(column) {
            Cell::Value(v) => *target = Some(v),
            Cell::Blank => *target = Some(String::new()),
            Cell::Absent => {}
        }
    }
    text(cells, "delivery_street", &mut input.delivery_street);
    text(
        cells,
        "delivery_postal_code",
        &mut input.delivery_postal_code,
    );
    text(cells, "delivery_city", &mut input.delivery_city);
    match cells.trimmed("delivery_country_code") {
        Cell::Value(v) => input.delivery_country_code = Some(v),
        Cell::Blank => input.delivery_country_code = Some(String::new()),
        Cell::Absent => {}
    }
    match cells.boolean("blocked") {
        Cell::Blank => input.blocked = Some(false),
        Cell::Value(value) => input.blocked = Some(value),
        Cell::Absent => {}
    }
    text(cells, "blocked_reason", &mut input.blocked_reason);
    text(cells, "website", &mut input.website);
    text(cells, "mobile", &mut input.mobile);
    text(cells, "fax", &mut input.fax);
    text(cells, "peppol_id", &mut input.peppol_id);
    text(cells, "invoice_reference", &mut input.invoice_reference);
}

/// The customers as an importable entity.
pub struct Customers;

impl Importable for Customers {
    type Stored = Customer;
    type Change = CustomerChange;
    /// The price zones and country of the active company.
    type Context = CustomerContext;

    const KEY: &'static str = "customers";
    const AUDIT_ENTITY: &'static str = "customer";
    const READ: Permission = Permission::CustomersRead;
    const WRITE: Permission = Permission::CustomersWrite;
    const FILE_STEM: &'static str = "customers";
    const COLUMNS: &'static [Column] = &COLUMNS;
    const EXTERNAL_REFS: bool = true;
    const CUSTOM_FIELDS: Option<&'static str> = Some("customer");

    fn audit_event(id: Uuid, key: &str, change: &CustomerChange, created: bool) -> AuditEvent {
        let mut data = serde_json::Map::new();
        if created {
            data.insert(Self::KEY_COLUMN.into(), key.into());
        } else if let Some(before) = &change.before {
            let changes = change
                .input
                .general()
                .audit_changes(tradocraft_core::audit::Changes::new(), before);
            if let serde_json::Value::Object(fields) = changes.into_data() {
                data.extend(fields);
            }
        }
        AuditEvent {
            entity: Self::AUDIT_ENTITY,
            id,
            action: if created { "created" } else { "updated" },
            data,
        }
    }

    async fn keys_of(
        conn: &mut PgConnection,
        _user: &CurrentUser,
        ids: &[Uuid],
    ) -> AppResult<Option<Vec<(Uuid, String)>>> {
        // Customers are shared between the companies (their terms are not); the references are
        // kept per company (ADR 0103).
        Ok(Some(
            sqlx::query_as("SELECT id, code FROM crm.customers WHERE id = ANY($1)")
                .bind(ids)
                .fetch_all(conn)
                .await?,
        ))
    }

    async fn context(
        conn: &mut PgConnection,
        user: &CurrentUser,
        _table: &Table,
    ) -> AppResult<Self::Context> {
        let zones = sqlx::query_as::<_, (String, Uuid)>(
            "SELECT code, id FROM pricing.price_zones WHERE company_id = $1",
        )
        .bind(user.company_id)
        .fetch_all(&mut *conn)
        .await?
        .into_iter()
        .collect();
        let company = tradocraft_core::company::get_company(conn, user.company_id).await?;
        Ok(CustomerContext {
            zones,
            company_country: company.country_code,
        })
    }

    async fn load(
        conn: &mut PgConnection,
        user: &CurrentUser,
        keys: &[String],
    ) -> AppResult<Vec<(String, Customer)>> {
        // Read and lock the rows we are going to change in one statement, so a concurrent edit
        // cannot slip in between the read and the lock (a row changed meanwhile is returned as
        // committed).
        Ok(
            sqlx::query_as::<_, CustomerRow>(sqlx::AssertSqlSafe(format!(
                "{SELECT_CUSTOMER} WHERE c.code = ANY($2) ORDER BY c.id FOR UPDATE OF c"
            )))
            .bind(user.company_id)
            .bind(keys)
            .fetch_all(conn)
            .await?
            .into_iter()
            .map(Customer::from)
            .map(|c| (c.code.clone(), c))
            .collect(),
        )
    }

    fn stored_id(stored: &Customer) -> Uuid {
        stored.id
    }

    async fn plan_row(
        _conn: &mut PgConnection,
        _user: &CurrentUser,
        ctx: &mut Self::Context,
        key: &str,
        current: Option<&Customer>,
        _row: &Row,
        cells: &mut Cells<'_>,
    ) -> AppResult<CustomerChange> {
        let CustomerContext {
            zones,
            company_country,
        } = ctx;
        // Start from the stored values (or the API defaults) and overlay the columns of the file.
        let mut input = match current {
            Some(c) => CustomerInput {
                code: c.code.clone(),
                name: c.name.clone(),
                vat_number: c.vat_number.clone(),
                // customer_terms.price_zone_id is NOT NULL: None means no active-company terms.
                vat_regime: c.price_zone_id.map(|_| c.vat_regime.clone()),
                email: c.email.clone(),
                phone: c.phone.clone(),
                street: c.street.clone(),
                postal_code: c.postal_code.clone(),
                city: c.city.clone(),
                country_code: c.country_code.clone(),
                language: c.language.clone(),
                active: c.active,
                price_zone_id: c.price_zone_id.unwrap_or_default(),
                discount_percent: c.discount_percent.unwrap_or_default(),
                payment_terms_days: c.payment_terms_days.unwrap_or(30),
                expected_version: None,
                delivery_street: Some(c.delivery_street.clone()),
                delivery_postal_code: Some(c.delivery_postal_code.clone()),
                delivery_city: Some(c.delivery_city.clone()),
                delivery_country_code: c.delivery_country_code.clone(),
                blocked: Some(c.blocked),
                blocked_reason: Some(c.blocked_reason.clone()),
                website: Some(c.website.clone()),
                mobile: Some(c.mobile.clone()),
                fax: Some(c.fax.clone()),
                peppol_id: Some(c.peppol_id.clone()),
                invoice_reference: Some(c.invoice_reference.clone()),
            },
            None => CustomerInput {
                code: key.to_string(),
                name: String::new(),
                vat_number: None,
                vat_regime: None,
                email: None,
                phone: None,
                street: String::new(),
                postal_code: String::new(),
                city: String::new(),
                country_code: company_country.clone(),
                language: "nl".into(),
                active: true,
                price_zone_id: Uuid::nil(),
                discount_percent: Decimal::ZERO,
                payment_terms_days: 30,
                expected_version: None,
                delivery_street: None,
                delivery_postal_code: None,
                delivery_city: None,
                delivery_country_code: None,
                blocked: None,
                blocked_reason: None,
                website: None,
                mobile: None,
                fax: None,
                peppol_id: None,
                invoice_reference: None,
            },
        };
        cells.text("name").apply(&mut input.name);
        cells.text("vat_number").apply_opt(&mut input.vat_number);
        if let Cell::Value(v) = cells.trimmed("vat_regime") {
            input.vat_regime = Some(v);
        }
        cells.text("email").apply_opt(&mut input.email);
        cells.text("phone").apply_opt(&mut input.phone);
        cells.text("street").apply(&mut input.street);
        cells.text("postal_code").apply(&mut input.postal_code);
        cells.text("city").apply(&mut input.city);
        cells.trimmed("country_code").apply(&mut input.country_code);
        cells.language("language").apply(&mut input.language);
        cells.boolean("active").apply(&mut input.active);
        apply_general(cells, &mut input);
        let terms = cells.int("payment_terms_days");
        // Normalised first (7,500 is 7.5), so that only real excess decimals are an error.
        let discount = match cells.decimal("discount_percent") {
            Cell::Value(d) if d.normalize().scale() > 2 => {
                cells.error(Some("discount_percent"), "at most 2 decimals are allowed");
                Cell::Absent
            }
            Cell::Value(d) => Cell::Value(d.normalize()),
            other => other,
        };
        let mut zone = current.and_then(|c| c.price_zone_id);
        if let Cell::Value(z) = cells.trimmed("price_zone_code") {
            match zones.get(&z) {
                Some(id) => zone = Some(*id),
                None => cells.error(
                    Some("price_zone_code"),
                    format!("unknown price zone {z:?} in the active company"),
                ),
            }
        }
        // Terms live with a price zone: a value for them needs one (blank is fine without).
        if zone.is_none() {
            for (column, given) in [
                ("discount_percent", matches!(discount, Cell::Value(_))),
                ("payment_terms_days", matches!(terms, Cell::Value(_))),
            ] {
                if given {
                    cells.error(
                        Some(column),
                        format!("{column} needs a price zone: the customer has none, give price_zone_code"),
                    );
                }
            }
        }
        discount.apply(&mut input.discount_percent);
        terms.apply(&mut input.payment_terms_days);
        // Normalise like the API does before storing, so that "unchanged" is exact.
        input.code = input.code.trim().to_string();
        input.name = input.name.trim().to_string();
        input.country_code = input.country_code.to_uppercase();
        input.language = input.language.to_lowercase();
        let default_regime = tradocraft_core::vat::default_vat_regime(
            company_country,
            &input.country_code,
            input.vat_number.as_deref(),
        );
        let regime = input
            .vat_regime
            .get_or_insert_with(|| default_regime.to_string());
        // Another regime than the default is a term too; the default is what an export wrote.
        if current.is_some() && zone.is_none() && regime.as_str() != default_regime {
            cells.error(
                Some("vat_regime"),
                "vat_regime needs a price zone: the customer has none, give price_zone_code",
            );
        }
        input.price_zone_id = zone.unwrap_or_default();
        input.resolve_general(current);

        if input.name.is_empty() {
            let message = if current.is_none() {
                "name is required for a new customer"
            } else {
                "name cannot be empty"
            };
            cells.error(Some("name"), message);
        }
        if current.is_none() && zone.is_none() {
            cells.error(
                Some("price_zone_code"),
                "price_zone_code is required for a new customer",
            );
        }
        // Same rules as the API, all of them; each message names the field it is about.
        let name_missing = input.name.is_empty();
        cells.problems(
            input
                .problems()
                .into_iter()
                .filter(|m| !(name_missing && m.starts_with("code and name"))),
            &Self::COLUMNS.iter().map(|c| c.name).collect::<Vec<_>>(),
        );
        // The VAT rule (ADR 0058) applies to a number the file adds or changes, so that an
        // untouched legacy number does not stop a re-import of an export.
        if let Some(m) = input.vat_problem(current.and_then(|c| c.vat_number.as_deref())) {
            cells.error(Some("vat_number"), m);
        }
        Ok(CustomerChange {
            input,
            zone,
            before: current.map(Customer::general),
        })
    }

    fn unchanged(stored: &Customer, change: &CustomerChange) -> bool {
        same(stored, &change.input, change.zone)
    }

    async fn create(
        conn: &mut PgConnection,
        user: &CurrentUser,
        id: Uuid,
        change: &CustomerChange,
    ) -> AppResult<()> {
        let (vat_regime, _) =
            resolve_customer_vat_regime(conn, user.company_id, &change.input, None).await?;
        insert_customer(conn, id, &change.input, &vat_regime).await?;
        upsert_terms(conn, user.company_id, id, &change.input, &vat_regime).await
    }

    async fn update(
        conn: &mut PgConnection,
        user: &CurrentUser,
        id: Uuid,
        change: &CustomerChange,
    ) -> AppResult<()> {
        let (vat_regime, is_primary) =
            resolve_customer_vat_regime(conn, user.company_id, &change.input, None).await?;
        let global = (is_primary || change.zone.is_none()).then_some(vat_regime.as_str());
        update_customer_row(conn, id, &change.input, global).await?;
        // Terms are written only when the customer has a zone (the file gave one or it had one).
        if change.zone.is_some() {
            upsert_terms(conn, user.company_id, id, &change.input, &vat_regime).await?;
        }
        Ok(())
    }

    async fn export(pool: &PgPool, user: &CurrentUser) -> AppResult<ExportTable> {
        let customers: Vec<CustomerRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
            "{SELECT_CUSTOMER} ORDER BY c.code"
        )))
        .bind(user.company_id)
        .fetch_all(pool)
        .await?;
        let customers: Vec<Customer> = customers.into_iter().map(Customer::from).collect();
        Ok(
            ExportTable::fixed::<Self>(customers.iter().map(export_row).collect())
                .with_record_ids(customers.iter().map(|c| c.id).collect()),
        )
    }
}

/// The customers' handle for the import registry and the background worker.
pub fn customers_import() -> ImportEntity {
    ImportEntity::of::<Customers>()
}

/// All customers (with the terms in the active company) as CSV, XLSX or ODS, ordered by code.
#[utoipa::path(get, path = "/customers/export", tag = "crm", operation_id = "export_customers",
    params(ExportParams),
    responses((status = 200, content(
            (String = "text/csv"),
            (inline(BinaryFile) = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"),
            (inline(BinaryFile) = "application/vnd.oasis.opendocument.spreadsheet"))),
        (status = 403, body = ErrorBody)))]
async fn export_customers(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(p): Query<ExportParams>,
) -> AppResult<(HeaderMap, Vec<u8>)> {
    import::export_request::<Customers>(&state.db, &user, &p).await
}

/// Creates or updates customers from a CSV, XLSX or ODS file (detected from the content), keyed by
/// `code`. All-or-nothing: with any row error nothing is written (422 with every error);
/// `dry_run=true` only reports. `sheet` picks the sheet of a spreadsheet.
#[utoipa::path(post, path = "/customers/import", tag = "crm", operation_id = "import_customers",
    params(ImportParams),
    request_body(content(
        (inline(BinaryFile) = "application/octet-stream"),
        (String = "text/csv"))),
    responses((status = 200, body = ImportReport), (status = 403, body = ErrorBody),
        (status = 413, description = "Body larger than 5 MB"), (status = 422, body = ImportReport)))]
async fn import_customers(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(p): Query<ImportParams>,
    body: Bytes,
) -> AppResult<(StatusCode, Json<ImportReport>)> {
    import::import_request::<Customers>(&state.db, &user, &p, &body).await
}

/// The routes of the customer export and import (the import with its own body limit).
pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(export_customers))
        .merge(
            OpenApiRouter::new()
                .routes(routes!(import_customers))
                .layer(DefaultBodyLimit::max(csv_io::MAX_BODY_BYTES)),
        )
}
