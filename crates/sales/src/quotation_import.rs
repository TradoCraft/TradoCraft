//! Open quotations imported at cutover. The original source rows remain available for retries.
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::{types::Json, PgConnection, PgPool};
use tradocraft_core::{
    import::{
        composite_key, key_parts, AuditEvent, CellValue, Cells, Column, ColumnKind, ExportTable,
        ImportEntity, Importable, Row, Table,
    },
    AppError, AppResult, CurrentUser, Permission,
};
use tradocraft_crm::{get_customer_for_quoting, QuotingCustomer};
use tradocraft_pricing::{price_line, LineInput};
use uuid::Uuid;

use crate::{
    commercial_import::{
        amount, currency_cell, date_cell, positive_position, required_text, vat_rate_cell,
        vat_regime_cell, RunningTotals, MONEY_LIMIT, UNIT_LIMIT,
    },
    model::{QuotationLine, QuotationStatus},
    service::{self, NewQuotation, Priced},
};

const COLUMNS: &[Column] = &[
    Column::new("source_quotation_number", ColumnKind::Code, true),
    Column::new("line_number", ColumnKind::Integer, true),
    Column::new("customer_code", ColumnKind::Code, true),
    Column::new("quote_date", ColumnKind::Date, true),
    Column::new("valid_until", ColumnKind::Date, true),
    Column::new("status", ColumnKind::Code, true),
    Column::new("currency", ColumnKind::Code, true),
    Column::new("vat_regime", ColumnKind::Code, false),
    Column::new("notes", ColumnKind::Text, false),
    Column::new("product_code", ColumnKind::Code, true),
    Column::new("quantity", ColumnKind::Decimal, true),
    Column::new("unit_price", ColumnKind::Decimal, true),
    Column::new("vat_rate", ColumnKind::Decimal, true),
];

struct OpenQuotations;

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Header {
    number: String,
    customer_code: String,
    quote_date: NaiveDate,
    valid_until: NaiveDate,
    status: QuotationStatus,
    currency: String,
    vat_regime: String,
    notes: String,
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
struct SourceLine {
    number: i32,
    product_code: String,
    quantity: Decimal,
    unit_price: Decimal,
    vat_rate: Decimal,
}

#[derive(Serialize, Deserialize)]
struct Snapshot {
    header: Header,
    lines: Vec<SourceLine>,
}

struct Stored {
    id: Uuid,
    header: Header,
    line: SourceLine,
}

struct Group {
    id: Option<Uuid>,
    header: Header,
    customer: QuotingCustomer,
    lines: Vec<(SourceLine, QuotationLine)>,
    totals: RunningTotals,
}

struct Change {
    header: Header,
    line: SourceLine,
    group: Option<Arc<Mutex<Group>>>,
    first: bool,
}

impl Importable for OpenQuotations {
    type Stored = Stored;
    type Change = Change;
    type Context = HashMap<String, Arc<Mutex<Group>>>;

    const KEY: &'static str = "open_quotations";
    const AUDIT_ENTITY: &'static str = "quotation";
    const READ: Permission = Permission::QuotationsRead;
    const WRITE: Permission = Permission::QuotationsWrite;
    const FILE_STEM: &'static str = Self::KEY;
    const COLUMNS: &'static [Column] = COLUMNS;
    const KEY_COLUMNS: &'static [&'static str] = &["source_quotation_number", "line_number"];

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
        // Keep overlapping imports serialized before planning, including retries of a new source.
        sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1, 0))")
            .bind(format!("open-quotations:{}", user.company_id))
            .execute(&mut *conn)
            .await?;
        let numbers: Vec<_> = keys
            .iter()
            .filter_map(|key| key_parts(key, 2))
            .map(|mut parts| parts.remove(0))
            .collect();
        let snapshots: Vec<(Uuid, Json<Snapshot>)> = sqlx::query_as(
            "SELECT id, imported_source FROM sales.quotations
             WHERE company_id = $1 AND source_quotation_number = ANY($2) FOR UPDATE",
        )
        .bind(user.company_id)
        .bind(numbers)
        .fetch_all(conn)
        .await?;
        Ok(snapshots
            .into_iter()
            .flat_map(|(id, Json(s))| {
                s.lines.into_iter().map(move |line| {
                    let key = composite_key(&[&s.header.number, &line.number.to_string()]);
                    (
                        key,
                        Stored {
                            id,
                            header: s.header.clone(),
                            line,
                        },
                    )
                })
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
            .ok_or_else(|| AppError::Validation("Invalid quotation line key".into()))?;
        let line_number = positive_position(&parts[1]).unwrap_or_else(|| {
            cells.error(Some("line_number"), "Use a positive whole number.");
            0
        });
        let quote_date = date_cell(row, cells, "quote_date");
        let valid_until = date_cell(row, cells, "valid_until");
        if valid_until < quote_date {
            cells.error(
                Some("valid_until"),
                "Validity must end on or after the quotation date.",
            );
        }
        let status = required_text(cells, "status");
        let status = match QuotationStatus::parse(&status) {
            Some(status @ (QuotationStatus::Draft | QuotationStatus::Sent)) => status,
            _ => {
                cells.error(Some("status"), "Use draft or sent.");
                QuotationStatus::Draft
            }
        };
        let vat_regime = vat_regime_cell(cells);
        let vat_rate = vat_rate_cell(cells, &vat_regime);
        let quantity = amount(cells, "quantity", 4, Decimal::from(UNIT_LIMIT));
        if quantity <= Decimal::ZERO {
            cells.error(Some("quantity"), "Quantity must be positive.");
        }
        let mut change = Change {
            header: Header {
                number: parts[0].clone(),
                customer_code: required_text(cells, "customer_code"),
                quote_date,
                valid_until,
                status,
                currency: currency_cell(cells),
                vat_regime,
                notes: cells.text("notes").value().unwrap_or_default(),
            },
            line: SourceLine {
                number: line_number,
                product_code: required_text(cells, "product_code"),
                quantity,
                unit_price: amount(cells, "unit_price", 4, Decimal::from(UNIT_LIMIT)),
                vat_rate,
            },
            group: None,
            first: false,
        };
        if cells.error_count() != before {
            return Ok(change);
        }
        if let Some(current) = current {
            if !Self::unchanged(current, &change) {
                cells.error(None, "This quotation line was already imported with different values. Correct it in Sales.");
            }
            return Ok(change);
        }

        let header = &change.header;
        let group = if let Some(group) = groups.get(&header.number) {
            if group.lock().expect("import group lock").header != *header {
                cells.error(
                    None,
                    "All lines of a quotation must have identical quotation details.",
                );
                return Ok(change);
            }
            group.clone()
        } else {
            let exists: bool = sqlx::query_scalar(
                "SELECT EXISTS(SELECT 1 FROM sales.quotations
                    WHERE company_id = $1 AND source_quotation_number = $2)",
            )
            .bind(user.company_id)
            .bind(&header.number)
            .fetch_one(&mut *conn)
            .await?;
            if exists {
                cells.error(Some("line_number"), "This quotation was already imported. Include all its lines in the first import.");
                return Ok(change);
            }
            let customer_id: Option<Uuid> = sqlx::query_scalar(
                "SELECT id FROM crm.customers WHERE code = $1 AND active FOR SHARE",
            )
            .bind(&header.customer_code)
            .fetch_optional(&mut *conn)
            .await?;
            let Some(customer_id) = customer_id else {
                cells.error(Some("customer_code"), "Use an active customer code.");
                return Ok(change);
            };
            let mut customer =
                match get_customer_for_quoting(&mut *conn, user.company_id, customer_id).await {
                    Ok(customer) => customer,
                    Err(AppError::Validation(message)) => {
                        cells.error(Some("customer_code"), message);
                        return Ok(change);
                    }
                    Err(error) => return Err(error),
                };
            // Source unit prices are already net, so no current rebate is applied.
            customer.discount_percent = Decimal::ZERO;
            change.first = true;
            Arc::new(Mutex::new(Group {
                id: None,
                header: header.clone(),
                customer,
                lines: Vec::new(),
                totals: RunningTotals::default(),
            }))
        };

        let product: Option<(Uuid, String, String)> = sqlx::query_as(
            "SELECT id, name, unit FROM products.products WHERE code = $1 AND active FOR SHARE",
        )
        .bind(&change.line.product_code)
        .fetch_optional(&mut *conn)
        .await?;
        let Some((product_id, description, unit)) = product else {
            cells.error(Some("product_code"), "Use an active product code.");
            return Ok(change);
        };
        let price = price_line(&LineInput {
            list_unit_price: change.line.unit_price,
            quantity,
            vat_rate,
            customer_discount_percent: Decimal::ZERO,
            line_discount_percent: Decimal::ZERO,
        })
        .map_err(|error| AppError::Validation(error.to_string()))?;
        if price.line_total.abs() >= Decimal::from(MONEY_LIMIT) {
            cells.error(Some("unit_price"), "The line amount is out of range.");
            return Ok(change);
        }
        {
            let mut state = group.lock().expect("import group lock");
            state.totals.add_line(&price);
            let subtotal = state.totals.subtotal;
            let vat = state.totals.vat_total;
            if [subtotal, vat, subtotal + vat]
                .iter()
                .any(|total| total.abs() >= Decimal::from(MONEY_LIMIT))
            {
                cells.error(None, "The quotation amount is out of range.");
            }
            state.lines.push((
                change.line.clone(),
                QuotationLine {
                    position: line_number,
                    product_id: Some(product_id),
                    product_code: change.line.product_code.clone(),
                    description,
                    unit,
                    quantity,
                    list_unit_price: price.list_unit_price,
                    net_unit_price: price.net_unit_price,
                    line_total: price.line_total,
                    vat_rate,
                    price_confirmed: true,
                    non_discountable: false,
                    price_on_request: false,
                    price_is_indicative: false,
                    rebate_percent: Decimal::ZERO,
                    rebate_source: "net".into(),
                    line_discount_percent: Decimal::ZERO,
                    parent_position: None,
                    section: None,
                    comment: None,
                    percent_of_parent: None,
                    percent_base: None,
                    production_remark: String::new(),
                    customer_remark: String::new(),
                    customer_remark_language: None,
                    favorite_item_id: None,
                    delivery_date: None,
                },
            ));
        }
        if change.first {
            groups.insert(header.number.clone(), group.clone());
        }
        change.group = Some(group);
        Ok(change)
    }

    fn unchanged(stored: &Stored, change: &Change) -> bool {
        stored.header == change.header && stored.line == change.line
    }

    async fn create(
        conn: &mut PgConnection,
        user: &CurrentUser,
        _: Uuid,
        change: &Change,
    ) -> AppResult<()> {
        // Planning collects all lines before any write. The first action writes the whole quotation.
        if !change.first {
            return Ok(());
        }
        let group = change.group.as_ref().expect("validated quotation group");
        let (customer, source_lines, lines) = {
            let mut state = group.lock().expect("import group lock");
            state.lines.sort_unstable_by_key(|(line, _)| line.number);
            let (source, priced): (Vec<_>, Vec<_>) =
                std::mem::take(&mut state.lines).into_iter().unzip();
            (state.customer.clone(), source, priced)
        };
        let h = &change.header;
        let priced = Priced {
            totals: service::stored_totals(&lines),
            customer,
            price_date: h.quote_date,
            vat_regime: h.vat_regime.clone(),
            building_construction_year: None,
            lines,
        };
        let number = service::allocate_number(conn, user.company_id, service::today()).await?;
        let id = service::insert_quotation(
            conn,
            user,
            NewQuotation {
                number: &number,
                revision: 1,
                priced: &priced,
                quote_date: h.quote_date,
                valid_until: h.valid_until,
                notes: &h.notes,
                currency: &h.currency,
                supersedes_id: None,
                opportunity_id: None,
                purpose: "installation",
                delivery_country_code: Some(priced.customer.customer.shipping_address().3),
                power_grid_id: None,
                vat_regime_override: Some(&h.vat_regime),
                building_construction_year: None,
            },
        )
        .await?;
        sqlx::query(
            "UPDATE sales.quotations SET status = $3, source_quotation_number = $4, imported_source = $5
             WHERE id = $1 AND company_id = $2",
        ).bind(id).bind(user.company_id).bind(h.status.as_str()).bind(&h.number)
         .bind(Json(Snapshot { header: h.clone(), lines: source_lines })).execute(conn).await?;
        group.lock().expect("import group lock").id = Some(id);
        Ok(())
    }

    async fn update(_: &mut PgConnection, _: &CurrentUser, _: Uuid, _: &Change) -> AppResult<()> {
        Err(AppError::Conflict(
            "Imported quotations cannot be overwritten.".into(),
        ))
    }

    fn audit_event(_: Uuid, _: &str, change: &Change, _: bool) -> AuditEvent {
        let id = change
            .group
            .as_ref()
            .expect("validated quotation group")
            .lock()
            .expect("import group lock")
            .id
            .expect("quotation created by first row");
        AuditEvent {
            entity: Self::AUDIT_ENTITY,
            id,
            action: if change.first {
                "created"
            } else {
                "line_imported"
            },
            data: [
                (
                    "source_quotation_number".to_owned(),
                    change.header.number.clone().into(),
                ),
                ("line_number".to_owned(), change.line.number.into()),
            ]
            .into_iter()
            .collect(),
        }
    }

    async fn export(pool: &PgPool, user: &CurrentUser) -> AppResult<ExportTable> {
        let snapshots: Vec<Json<Snapshot>> = sqlx::query_scalar(
            "SELECT imported_source FROM sales.quotations
             WHERE company_id = $1 AND source_quotation_number IS NOT NULL ORDER BY source_quotation_number",
        ).bind(user.company_id).fetch_all(pool).await?;
        Ok(ExportTable::fixed::<Self>(
            snapshots
                .into_iter()
                .flat_map(|Json(s)| {
                    s.lines.into_iter().map(move |l| {
                        vec![
                            CellValue::text(&s.header.number),
                            CellValue::int(i64::from(l.number)),
                            CellValue::text(&s.header.customer_code),
                            CellValue::Date(s.header.quote_date),
                            CellValue::Date(s.header.valid_until),
                            CellValue::text(s.header.status.as_str()),
                            CellValue::text(&s.header.currency),
                            CellValue::text(&s.header.vat_regime),
                            CellValue::text(&s.header.notes),
                            CellValue::text(l.product_code),
                            CellValue::Number(l.quantity),
                            CellValue::Number(l.unit_price),
                            CellValue::Number(l.vat_rate),
                        ]
                    })
                })
                .collect(),
        ))
    }
}

pub fn open_quotations_import() -> ImportEntity {
    ImportEntity::of::<OpenQuotations>()
}
