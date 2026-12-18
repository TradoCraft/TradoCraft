//! Cutover imports of the remaining lines of confirmed sales orders.
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

use chrono::{Datelike, NaiveDate};
use rust_decimal::Decimal;
use serde_json::{json, Value};
use sqlx::{FromRow, PgConnection, PgPool};
use tradocraft_core::{
    import::{
        composite_key, key_parts, AuditEvent, CellValue, Cells, Column, ColumnKind, ExportTable,
        ImportEntity, Importable, Row, Table,
    },
    new_id, numbering, AppError, AppResult, CurrentUser, Permission,
};
use tradocraft_pricing::{price_line, LineInput};
use uuid::Uuid;

const COLUMNS: &[Column] = &[
    Column::new("source_order_number", ColumnKind::Code, true),
    Column::new("line_number", ColumnKind::Integer, true),
    Column::new("customer_code", ColumnKind::Code, true),
    Column::new("order_date", ColumnKind::Date, true),
    Column::new("currency", ColumnKind::Code, true),
    Column::new("customer_reference", ColumnKind::Text, false),
    Column::new("vat_regime", ColumnKind::Code, false),
    Column::new("product_code", ColumnKind::Code, true),
    Column::new("quantity", ColumnKind::Decimal, true),
    Column::new("unit_price", ColumnKind::Decimal, true),
    Column::new("vat_rate", ColumnKind::Decimal, true),
];
use crate::commercial_import::{
    amount, currency_cell, date_cell, positive_position, required_text, vat_rate_cell,
    vat_regime_cell, RunningTotals, MONEY_LIMIT, UNIT_LIMIT,
};

struct OpenOrders;

#[derive(Clone, PartialEq, Eq, FromRow)]
struct Header {
    source_order_number: String,
    customer_code: String,
    order_date: NaiveDate,
    currency: String,
    customer_reference: String,
    vat_regime: String,
}

#[derive(FromRow)]
struct Stored {
    id: Uuid,
    #[sqlx(flatten)]
    header: Header,
    line_number: i32,
    product_code: String,
    quantity: Decimal,
    unit_price: Decimal,
    vat_rate: Decimal,
}

const SELECT: &str = "SELECT l.id, o.source_order_number, o.imported_customer->>'code' AS customer_code,
    o.order_date, o.currency::text AS currency, o.customer_reference, o.vat_regime,
    l.position AS line_number, l.product_code, l.quantity, l.net_unit_price AS unit_price, l.vat_rate
    FROM sales.orders o JOIN sales.order_lines l ON l.order_id = o.id AND l.revision = 1
    WHERE o.company_id = $1 AND o.source_order_number IS NOT NULL";

struct Group {
    id: Uuid,
    header: Header,
    customer_id: Uuid,
    customer_name: String,
    snapshot: Value,
    totals: RunningTotals,
}

struct Change {
    input: Stored,
    group: Option<Arc<Mutex<Group>>>,
    first: bool,
    product_id: Uuid,
    description: String,
    unit: String,
    line_total: Decimal,
}

impl Importable for OpenOrders {
    type Stored = Stored;
    type Change = Change;
    type Context = HashMap<String, Arc<Mutex<Group>>>;

    const KEY: &'static str = "open_sales_orders";
    const AUDIT_ENTITY: &'static str = "order";
    const READ: Permission = Permission::OrdersRead;
    const WRITE: Permission = Permission::OrdersWrite;
    const FILE_STEM: &'static str = Self::KEY;
    const COLUMNS: &'static [Column] = COLUMNS;
    const KEY_COLUMNS: &'static [&'static str] = &["source_order_number", "line_number"];

    fn normalize_key(key: String) -> String {
        if let Some(parts) = key_parts(&key, 2)
            && let Some(number) = positive_position(&parts[1])
        {
            return composite_key(&[&parts[0], &number.to_string()]);
        }
        key
    }

    async fn context(_: &mut PgConnection, _: &CurrentUser, _: &Table) -> AppResult<Self::Context> {
        Ok(HashMap::new())
    }

    async fn load(
        conn: &mut PgConnection,
        user: &CurrentUser,
        keys: &[String],
    ) -> AppResult<Vec<(String, Stored)>> {
        // Serialize retries and overlapping imports for this company before checking existing orders.
        sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1, 0))")
            .bind(format!("open-sales-orders:{}", user.company_id))
            .execute(&mut *conn)
            .await?;
        let numbers: Vec<_> = keys
            .iter()
            .filter_map(|k| key_parts(k, 2))
            .map(|mut parts| parts.remove(0))
            .collect();
        let rows: Vec<Stored> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
            "{SELECT} AND o.source_order_number = ANY($2) FOR UPDATE OF o"
        )))
        .bind(user.company_id)
        .bind(numbers)
        .fetch_all(conn)
        .await?;
        Ok(rows
            .into_iter()
            .map(|line| {
                let key = composite_key(&[
                    &line.header.source_order_number,
                    &line.line_number.to_string(),
                ]);
                (key, line)
            })
            .collect())
    }

    fn stored_id(stored: &Stored) -> Uuid {
        stored.id
    }

    async fn plan_row(
        conn: &mut PgConnection,
        user: &CurrentUser,
        groups: &mut Self::Context,
        key: &str,
        current: Option<&Stored>,
        row: &Row,
        cells: &mut Cells<'_>,
    ) -> AppResult<Change> {
        let before = cells.error_count();
        let parts = key_parts(key, 2)
            .ok_or_else(|| AppError::Validation("Invalid order line key".into()))?;
        let line_number = positive_position(&parts[1]).unwrap_or_else(|| {
            cells.error(Some("line_number"), "Use a positive whole number.");
            0
        });
        let order_date = date_cell(row, cells, "order_date");
        let currency = currency_cell(cells);
        let vat_regime = vat_regime_cell(cells);
        let quantity = amount(cells, "quantity", 4, Decimal::from(UNIT_LIMIT));
        let unit_price = amount(cells, "unit_price", 4, Decimal::from(UNIT_LIMIT));
        let vat_rate = vat_rate_cell(cells, &vat_regime);
        if quantity <= Decimal::ZERO {
            cells.error(Some("quantity"), "Remaining quantity must be positive.");
        }
        let header = Header {
            source_order_number: parts[0].clone(),
            customer_code: required_text(cells, "customer_code"),
            order_date,
            currency,
            customer_reference: cells.text("customer_reference").value().unwrap_or_default(),
            vat_regime,
        };
        let mut change = Change {
            input: Stored {
                id: Uuid::nil(),
                header,
                line_number,
                quantity,
                unit_price,
                vat_rate,
                product_code: required_text(cells, "product_code"),
            },
            group: None,
            first: false,
            product_id: Uuid::nil(),
            description: String::new(),
            unit: String::new(),
            line_total: Decimal::ZERO,
        };
        if cells.error_count() != before {
            return Ok(change);
        }
        if let Some(current) = current {
            if !Self::unchanged(current, &change) {
                cells.error(None, "This order line was already imported with different values. Correct it in Sales.");
            }
            return Ok(change);
        }

        let header = &change.input.header;
        let number = &header.source_order_number;
        let group = if let Some(group) = groups.get(number) {
            if group.lock().expect("import group lock").header != *header {
                cells.error(
                    None,
                    "All lines of an order must have identical order details.",
                );
                return Ok(change);
            }
            group.clone()
        } else {
            let exists: bool = sqlx::query_scalar(
                "SELECT EXISTS(SELECT 1 FROM sales.orders WHERE company_id = $1 AND source_order_number = $2)",
            )
            .bind(user.company_id).bind(number).fetch_one(&mut *conn).await?;
            if exists {
                cells.error(
                    Some("line_number"),
                    "This order was already imported. Import all lines of an order together.",
                );
                return Ok(change);
            }
            let customer: Option<(Uuid, String, Value, bool, String)> = sqlx::query_as(
                "SELECT id, name, jsonb_build_object('code', code, 'vat_number', vat_number,
                    'street', street, 'postal_code', postal_code, 'city', city,
                    'country_code', country_code, 'language', language),
                    blocked, blocked_reason
                 FROM crm.customers WHERE code = $1 AND active FOR SHARE",
            )
            .bind(&header.customer_code)
            .fetch_optional(&mut *conn)
            .await?;
            let Some((customer_id, customer_name, snapshot, blocked, blocked_reason)) = customer
            else {
                cells.error(Some("customer_code"), "Use an active customer code.");
                return Ok(change);
            };
            if blocked {
                let reason = blocked_reason.trim();
                cells.error(
                    Some("customer_code"),
                    if reason.is_empty() {
                        "The customer is blocked: no new orders.".to_string()
                    } else {
                        format!("The customer is blocked: no new orders ({reason}).")
                    },
                );
                return Ok(change);
            }
            // Only register a new group when this row has passed all remaining checks.
            change.first = true;
            Arc::new(Mutex::new(Group {
                id: new_id(),
                header: header.clone(),
                customer_id,
                customer_name,
                snapshot,
                totals: RunningTotals::default(),
            }))
        };

        let product: Option<(Uuid, String, String)> = sqlx::query_as(
            "SELECT id, name, unit FROM products.products WHERE code = $1 AND active FOR SHARE",
        )
        .bind(&change.input.product_code)
        .fetch_optional(&mut *conn)
        .await?;
        let Some((id, description, unit)) = product else {
            cells.error(Some("product_code"), "Use an active product code.");
            return Ok(change);
        };
        let priced = price_line(&LineInput {
            list_unit_price: unit_price,
            quantity,
            vat_rate,
            customer_discount_percent: Decimal::ZERO,
            line_discount_percent: Decimal::ZERO,
        })
        .map_err(|error| AppError::Validation(error.to_string()))?;
        if priced.line_total.abs() >= Decimal::from(MONEY_LIMIT) {
            cells.error(Some("unit_price"), "The line amount is out of range.");
            return Ok(change);
        }
        {
            let mut group = group.lock().expect("import group lock");
            group.totals.add_line(&priced);
            if [
                group.totals.subtotal,
                group.totals.vat_total,
                group.totals.subtotal + group.totals.vat_total,
            ]
            .iter()
            .any(|total| total.abs() >= Decimal::from(MONEY_LIMIT))
            {
                cells.error(None, "The order amount is out of range.");
            }
        }
        if change.first {
            groups.insert(number.clone(), group.clone());
        }
        change.group = Some(group);
        change.product_id = id;
        change.description = description;
        change.unit = unit;
        change.line_total = priced.line_total;
        Ok(change)
    }

    fn unchanged(stored: &Stored, change: &Change) -> bool {
        let line = &change.input;
        stored.header == line.header
            && stored.product_code == line.product_code
            && stored.quantity == line.quantity
            && stored.unit_price == line.unit_price
            && stored.vat_rate == line.vat_rate
    }

    async fn create(
        conn: &mut PgConnection,
        user: &CurrentUser,
        id: Uuid,
        change: &Change,
    ) -> AppResult<()> {
        let group = change.group.as_ref().expect("validated import group");
        let (order, customer, name, snapshot, subtotal, vat) = {
            let group = group.lock().expect("import group lock");
            (
                group.id,
                group.customer_id,
                group.customer_name.clone(),
                group.snapshot.clone(),
                group.totals.subtotal,
                group.totals.vat_total,
            )
        };
        let line = &change.input;
        let h = &line.header;
        if change.first {
            let year = tradocraft_core::today().year();
            let sequence = numbering::next_number(conn, user.company_id, "order", year).await?;
            let number = format!("SO{year}-{sequence:05}");
            // The country is that of `Customer::delivery_country`: a delivery country without
            // delivery lines is no delivery address, so the main country applies (ADR 0120).
            sqlx::query(
                "INSERT INTO sales.orders (id, company_id, number, status, customer_id, customer_name,
                    customer_reference, order_date, currency, subtotal, vat_total, total, salesperson_id,
                    created_by, confirmed_at, confirmed_by, confirmed_via, confirmed_revision,
                    source_order_number, imported_customer, vat_regime, delivery_country_code)
                 VALUES ($1,$2,$3,'confirmed',$4,$5,$6,$7,$8,$9,$10,$11,$12,$12,now(),$12,'staff',1,$13,$14,$15,
                     (SELECT CASE WHEN delivery_street <> '' OR delivery_postal_code <> '' OR delivery_city <> ''
                                  THEN COALESCE(delivery_country_code, country_code) ELSE country_code END
                      FROM crm.customers WHERE id = $4))",
            )
            .bind(order).bind(user.company_id).bind(number).bind(customer).bind(name)
            .bind(&h.customer_reference).bind(h.order_date).bind(&h.currency).bind(subtotal).bind(vat)
            .bind(subtotal + vat).bind(user.user_id).bind(&h.source_order_number).bind(snapshot)
            .bind(&h.vat_regime).execute(&mut *conn).await?;
            sqlx::query(
                "INSERT INTO sales.order_revisions (id, order_id, revision, status, subtotal, vat_total, total, created_by)
                 VALUES ($1,$2,1,'confirmed',$3,$4,$5,$6)",
            ).bind(new_id()).bind(order).bind(subtotal).bind(vat).bind(subtotal+vat)
             .bind(user.user_id).execute(&mut *conn).await?;
        }

        sqlx::query(
            "INSERT INTO sales.order_lines (id, order_id, revision, position, product_id, product_code,
                description, unit, quantity, list_unit_price, rebate_percent, line_discount_percent,
                net_unit_price, line_total, vat_rate)
             VALUES ($1,$2,1,$3,$4,$5,$6,$7,$8,$9,0,0,$9,$10,$11)",
        ).bind(id).bind(order).bind(line.line_number).bind(change.product_id).bind(&line.product_code)
         .bind(&change.description).bind(&change.unit).bind(line.quantity).bind(line.unit_price)
         .bind(change.line_total).bind(line.vat_rate).execute(conn).await?;
        Ok(())
    }

    async fn update(_: &mut PgConnection, _: &CurrentUser, _: Uuid, _: &Change) -> AppResult<()> {
        Err(AppError::Conflict(
            "Imported orders cannot be overwritten.".into(),
        ))
    }

    fn audit_event(_: Uuid, _: &str, change: &Change, _: bool) -> AuditEvent {
        let order = change
            .group
            .as_ref()
            .expect("validated import group")
            .lock()
            .expect("import group lock")
            .id;
        AuditEvent {
            entity: Self::AUDIT_ENTITY,
            id: order,
            action: if change.first {
                "created"
            } else {
                "line_imported"
            },
            data: json!({
                "source_order_number": change.input.header.source_order_number,
                "line_number": change.input.line_number,
            })
            .as_object()
            .cloned()
            .unwrap_or_default(),
        }
    }

    async fn export(pool: &PgPool, user: &CurrentUser) -> AppResult<ExportTable> {
        let rows: Vec<Stored> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
            "{SELECT} ORDER BY o.source_order_number, l.position"
        )))
        .bind(user.company_id)
        .fetch_all(pool)
        .await?;
        Ok(ExportTable::fixed::<Self>(
            rows.into_iter()
                .map(|l| {
                    vec![
                        CellValue::text(l.header.source_order_number),
                        CellValue::int(i64::from(l.line_number)),
                        CellValue::text(l.header.customer_code),
                        CellValue::Date(l.header.order_date),
                        CellValue::text(l.header.currency),
                        CellValue::text(l.header.customer_reference),
                        CellValue::text(l.header.vat_regime),
                        CellValue::text(l.product_code),
                        CellValue::Number(l.quantity),
                        CellValue::Number(l.unit_price),
                        CellValue::Number(l.vat_rate),
                    ]
                })
                .collect(),
        ))
    }
}

pub fn open_sales_orders_import() -> ImportEntity {
    ImportEntity::of::<OpenOrders>()
}
