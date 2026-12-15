//! A supplier's catalogue as two importable entities (ADR 0112): `supplier_products` (which
//! product a supplier offers, under which code and on which terms) and `supplier_prices` (its
//! dated list prices with quantity breaks). Both run in the shared engine of ADR 0067.
//!
//! A row names its product in `product_code`. That is our own code unless `product_code_type` is
//! `supplier`: then it is the code the supplier uses, and the product is the one that supplier
//! already sells under it, or the one that carries it as an external reference (ADR 0103) whose
//! source is the supplier's code. A supplier's own file can so be loaded without our codes in it.
//!
//! Prices follow the rules of the price endpoints ([`crate::supplier_prices`]): a new price set
//! can start on any date, a set that is or was in effect is history, a set that has not started
//! can gain and correct breaks. An import never deletes a break.

use std::collections::{HashMap, HashSet};

use chrono::NaiveDate;
use rust_decimal::Decimal;
use sqlx::{PgConnection, PgPool};
use tradocraft_core::import::{
    self, AuditEvent, Cell, CellValue, Cells, Column, ColumnKind, ExportTable, ImportEntity,
    Importable, Row, Table,
};
use tradocraft_core::{AppError, AppResult, CurrentUser, Permission};
use uuid::Uuid;

use crate::supplier_prices::{price_problem, quantity_problem};
use crate::supplier_products::{lock_product, normalize_url, unset_preferred};
use crate::suppliers::normalize_currency;

/// `product_code_type`: the code is the supplier's.
const TYPE_SUPPLIER: &str = "supplier";
/// `product_code_type`: the code is ours (also the meaning of an empty cell).
const TYPE_OWN: &str = "own";
/// Longest supplier product code and name.
const MAX_CODE: usize = 100;
const MAX_NAME: usize = 300;

/// Which product a row names: a supplier, a code and whose code it is.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct ProductRef {
    supplier_code: String,
    code: String,
    /// The value of `product_code_type` as written (lower case; `own` is the empty text).
    kind: String,
}

impl ProductRef {
    fn by_supplier_code(&self) -> bool {
        self.kind == TYPE_SUPPLIER
    }
}

/// The canonical form of `product_code_type` for a key: lower case, `own` as the empty text.
fn normalize_kind(kind: &str) -> String {
    let kind = kind.trim().to_lowercase();
    if kind == TYPE_OWN {
        String::new()
    } else {
        kind
    }
}

/// What a [`ProductRef`] stands for.
#[derive(Debug, Clone)]
enum Resolved {
    Found {
        supplier_id: Uuid,
        supplier_currency: String,
        product_id: Uuid,
    },
    /// The column at fault and what is wrong with it.
    Problem(&'static str, String),
    /// No product has this code: the job may skip such rows.
    UnknownProduct,
}

/// Looks up the suppliers and products `refs` name, in a fixed number of statements.
async fn resolve(
    conn: &mut PgConnection,
    company_id: Uuid,
    refs: &[ProductRef],
) -> AppResult<HashMap<ProductRef, Resolved>> {
    let supplier_codes: Vec<&str> = refs.iter().map(|r| r.supplier_code.as_str()).collect();
    let suppliers: HashMap<String, (Uuid, String)> = sqlx::query_as::<_, (String, Uuid, String)>(
        "SELECT code, id, currency FROM purchasing.suppliers
         WHERE company_id = $1 AND code <> '' AND code = ANY($2)",
    )
    .bind(company_id)
    .bind(&supplier_codes)
    .fetch_all(&mut *conn)
    .await?
    .into_iter()
    .map(|(code, id, currency)| (code, (id, currency)))
    .collect();

    let own_codes: Vec<&str> = refs
        .iter()
        .filter(|r| !r.by_supplier_code())
        .map(|r| r.code.as_str())
        .collect();
    let own: HashMap<String, Uuid> = sqlx::query_as::<_, (String, Uuid)>(
        "SELECT code, id FROM products.products WHERE code = ANY($1)",
    )
    .bind(&own_codes)
    .fetch_all(&mut *conn)
    .await?
    .into_iter()
    .collect();

    // The products a supplier's code may stand for: what the supplier already sells under it,
    // and what carries it as an external reference of that supplier.
    let theirs: Vec<&ProductRef> = refs.iter().filter(|r| r.by_supplier_code()).collect();
    let mut candidates: HashMap<(Uuid, String), HashSet<Uuid>> = HashMap::new();
    if !theirs.is_empty() {
        let ids: Vec<Uuid> = suppliers.values().map(|(id, _)| *id).collect();
        let codes: Vec<&str> = theirs.iter().map(|r| r.code.as_str()).collect();
        let sold: Vec<(Uuid, String, Uuid)> = sqlx::query_as(
            "SELECT supplier_id, supplier_product_code, product_id
             FROM purchasing.supplier_products
             WHERE company_id = $1 AND supplier_id = ANY($2) AND supplier_product_code = ANY($3)",
        )
        .bind(company_id)
        .bind(&ids)
        .bind(&codes)
        .fetch_all(&mut *conn)
        .await?;
        for (supplier, code, product) in sold {
            candidates
                .entry((supplier, code))
                .or_default()
                .insert(product);
        }
        let sources: Vec<&str> = suppliers.keys().map(String::as_str).collect();
        let referenced: Vec<(String, String, Uuid)> = sqlx::query_as(
            "SELECT r.source, r.external_id, r.record_id
             FROM core.external_refs r
             JOIN products.products p ON p.id = r.record_id
             WHERE r.company_id = $1 AND r.entity = 'products'
               AND r.source = ANY($2) AND r.external_id = ANY($3)",
        )
        .bind(company_id)
        .bind(&sources)
        .bind(&codes)
        .fetch_all(&mut *conn)
        .await?;
        for (source, code, product) in referenced {
            if let Some((supplier, _)) = suppliers.get(&source) {
                candidates
                    .entry((*supplier, code))
                    .or_default()
                    .insert(product);
            }
        }
    }

    let mut resolved = HashMap::with_capacity(refs.len());
    for r in refs {
        let outcome = if !r.kind.is_empty() && !r.by_supplier_code() {
            Resolved::Problem(
                "product_code_type",
                format!("{:?} is not {TYPE_OWN:?} or {TYPE_SUPPLIER:?}", r.kind),
            )
        } else {
            match suppliers.get(&r.supplier_code) {
                None => Resolved::Problem(
                    "supplier_code",
                    format!("unknown supplier {:?}", r.supplier_code),
                ),
                Some((supplier_id, currency)) => {
                    let product = if r.by_supplier_code() {
                        match candidates.get(&(*supplier_id, r.code.clone())) {
                            Some(found) if found.len() == 1 => Ok(found.iter().next().copied()),
                            Some(found) if found.len() > 1 => Err(format!(
                                "{:?} is the code of {} products at supplier {}",
                                r.code,
                                found.len(),
                                r.supplier_code
                            )),
                            _ => Ok(None),
                        }
                    } else {
                        Ok(own.get(&r.code).copied())
                    };
                    match product {
                        Ok(Some(product_id)) => Resolved::Found {
                            supplier_id: *supplier_id,
                            supplier_currency: currency.clone(),
                            product_id,
                        },
                        Ok(None) => Resolved::UnknownProduct,
                        Err(message) => Resolved::Problem("product_code", message),
                    }
                }
            }
        };
        resolved.insert(r.clone(), outcome);
    }
    Ok(resolved)
}

/// Records why a row's product reference did not resolve; the ids when it did.
fn found(
    cells: &mut Cells<'_>,
    reference: &ProductRef,
    resolved: Option<&Resolved>,
) -> Option<(Uuid, String, Uuid)> {
    match resolved {
        Some(Resolved::Found {
            supplier_id,
            supplier_currency,
            product_id,
        }) => Some((*supplier_id, supplier_currency.clone(), *product_id)),
        Some(Resolved::Problem(column, message)) => {
            cells.error(Some(column), message.clone());
            None
        }
        Some(Resolved::UnknownProduct) | None => {
            cells.unmatched_product("product_code", &reference.code);
            None
        }
    }
}

/// A date of a key: `YYYY-MM-DD` exactly, so that one date is always one key.
fn parse_date(value: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(value, "%Y-%m-%d")
        .ok()
        .filter(|d| d.format("%Y-%m-%d").to_string() == value)
}

// ---------------------------------------------------------------------------------------------
// Supplier products
// ---------------------------------------------------------------------------------------------

const PRODUCT_COLUMNS: [Column; 14] = [
    Column::new("supplier_code", ColumnKind::Code, true),
    Column::new("product_code", ColumnKind::Code, true),
    Column::new("product_code_type", ColumnKind::Code, false),
    Column::new("supplier_product_code", ColumnKind::Code, false),
    Column::new("supplier_product_name", ColumnKind::Text, false),
    Column::new("currency", ColumnKind::Code, false),
    Column::new("moq", ColumnKind::Decimal, false),
    Column::new("order_multiple", ColumnKind::Decimal, false),
    Column::new("lead_time_days", ColumnKind::Integer, false),
    Column::new("is_preferred", ColumnKind::Boolean, false),
    Column::new("price_on_request", ColumnKind::Boolean, false),
    Column::new("price_is_indicative", ColumnKind::Boolean, false),
    Column::new("non_discountable", ColumnKind::Boolean, false),
    Column::new("url", ColumnKind::Text, false),
];

/// The fields an import writes.
#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct Terms {
    supplier_product_code: String,
    supplier_product_name: String,
    currency: String,
    moq: Decimal,
    order_multiple: Option<Decimal>,
    lead_time_days: i32,
    is_preferred: bool,
    price_on_request: bool,
    price_is_indicative: bool,
    non_discountable: bool,
    url: String,
}

/// A stored supplier product.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct StoredSupplierProduct {
    id: Uuid,
    supplier_id: Uuid,
    product_id: Uuid,
    #[sqlx(flatten)]
    terms: Terms,
}

/// What one row writes.
pub struct SupplierProductChange {
    supplier_id: Uuid,
    product_id: Uuid,
    terms: Terms,
    /// What the row itself says about being the preferred supplier. A row that says nothing
    /// leaves the mark as it is when written, so a row that takes the mark over wins whatever
    /// the order of the rows.
    preferred: Option<bool>,
}

/// The lookups and cross-row state of one run.
pub struct SupplierProductContext {
    resolved: HashMap<ProductRef, Resolved>,
    /// The (supplier, product) pairs the rows so far write, with their line.
    seen: HashMap<(Uuid, Uuid), usize>,
    /// The products a row so far gives a preferred supplier, with its line.
    preferred: HashMap<Uuid, usize>,
}

fn product_ref(key: &str) -> Option<ProductRef> {
    let mut parts = import::key_parts(key, 3)?.into_iter();
    Some(ProductRef {
        supplier_code: parts.next()?,
        code: parts.next()?,
        kind: parts.next()?,
    })
}

/// The product references of the rows of a file, as their keys hold them.
fn table_refs<E: Importable>(table: &Table, kind_at: usize) -> Vec<ProductRef> {
    let mut refs: Vec<ProductRef> = table
        .rows
        .iter()
        .filter_map(|row| {
            let mut parts: Vec<&str> = E::KEY_COLUMNS
                .iter()
                .map(|c| row.get_trimmed(c))
                .collect::<Option<_>>()?;
            parts.extend(
                E::OPTIONAL_KEY_COLUMNS
                    .iter()
                    .map(|c| row.get_trimmed(c).unwrap_or_default()),
            );
            let key = E::normalize_key(import::composite_key(&parts));
            let parts = import::key_parts(&key, import::key_width::<E>())?;
            Some(ProductRef {
                supplier_code: parts.first()?.clone(),
                code: parts.get(1)?.clone(),
                kind: parts.get(kind_at)?.clone(),
            })
        })
        .collect();
    refs.sort_by(|a, b| {
        (&a.supplier_code, &a.code, &a.kind).cmp(&(&b.supplier_code, &b.code, &b.kind))
    });
    refs.dedup();
    refs
}

const TERMS_SELECT: &str = "sp.supplier_product_code, sp.supplier_product_name, sp.currency,
    sp.moq, sp.order_multiple, sp.lead_time_days, sp.is_preferred, sp.price_on_request,
    sp.price_is_indicative, sp.non_discountable, sp.url";

/// Supplier products, keyed by supplier and product.
pub struct SupplierProducts;

impl Importable for SupplierProducts {
    type Stored = StoredSupplierProduct;
    type Change = SupplierProductChange;
    type Context = SupplierProductContext;

    const KEY: &'static str = "supplier_products";
    const AUDIT_ENTITY: &'static str = "supplier_product";
    const READ: Permission = Permission::PurchasingRead;
    const WRITE: Permission = Permission::PurchasingWrite;
    const FILE_STEM: &'static str = "supplier_products";
    const COLUMNS: &'static [Column] = &PRODUCT_COLUMNS;
    const KEY_COLUMN: &'static str = "supplier_code";
    const KEY_COLUMNS: &'static [&'static str] = &["supplier_code", "product_code"];
    const OPTIONAL_KEY_COLUMNS: &'static [&'static str] = &["product_code_type"];

    fn normalize_key(key: String) -> String {
        match product_ref(&key) {
            Some(r) => import::composite_key(&[
                &r.supplier_code.to_uppercase(),
                &r.code,
                &normalize_kind(&r.kind),
            ]),
            None => key,
        }
    }

    async fn context(
        conn: &mut PgConnection,
        user: &CurrentUser,
        table: &Table,
    ) -> AppResult<SupplierProductContext> {
        let refs = table_refs::<Self>(table, 2);
        Ok(SupplierProductContext {
            resolved: resolve(conn, user.company_id, &refs).await?,
            seen: HashMap::new(),
            preferred: HashMap::new(),
        })
    }

    async fn load(
        conn: &mut PgConnection,
        user: &CurrentUser,
        keys: &[String],
    ) -> AppResult<Vec<(String, StoredSupplierProduct)>> {
        let refs: Vec<(String, ProductRef)> = keys
            .iter()
            .filter_map(|k| Some((k.clone(), product_ref(k)?)))
            .collect();
        let named: Vec<ProductRef> = refs.iter().map(|(_, r)| r.clone()).collect();
        let resolved = resolve(conn, user.company_id, &named).await?;
        let (mut suppliers, mut products) = (Vec::new(), Vec::new());
        let mut wanted: HashMap<(Uuid, Uuid), Vec<String>> = HashMap::new();
        for (key, r) in refs {
            if let Some(Resolved::Found {
                supplier_id,
                product_id,
                ..
            }) = resolved.get(&r)
            {
                suppliers.push(*supplier_id);
                products.push(*product_id);
                wanted
                    .entry((*supplier_id, *product_id))
                    .or_default()
                    .push(key);
            }
        }
        let stored: Vec<StoredSupplierProduct> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
            "SELECT sp.id, sp.supplier_id, sp.product_id, {TERMS_SELECT}
             FROM purchasing.supplier_products sp
             WHERE sp.company_id = $1
               AND (sp.supplier_id, sp.product_id) IN (SELECT * FROM unnest($2::uuid[], $3::uuid[]))
             ORDER BY sp.id
             FOR UPDATE OF sp"
        )))
        .bind(user.company_id)
        .bind(&suppliers)
        .bind(&products)
        .fetch_all(conn)
        .await?;
        Ok(stored
            .into_iter()
            .flat_map(|s| {
                let keys = wanted
                    .get(&(s.supplier_id, s.product_id))
                    .cloned()
                    .unwrap_or_default();
                keys.into_iter().map(move |k| (k, s.clone()))
            })
            .collect())
    }

    fn stored_id(stored: &StoredSupplierProduct) -> Uuid {
        stored.id
    }

    async fn plan_row(
        _conn: &mut PgConnection,
        _user: &CurrentUser,
        context: &mut SupplierProductContext,
        key: &str,
        current: Option<&StoredSupplierProduct>,
        row: &Row,
        cells: &mut Cells<'_>,
    ) -> AppResult<SupplierProductChange> {
        let reference = product_ref(key).unwrap_or(ProductRef {
            supplier_code: String::new(),
            code: String::new(),
            kind: String::new(),
        });
        let ids = found(cells, &reference, context.resolved.get(&reference));
        let known = ids.is_some();
        let (supplier_id, supplier_currency, product_id) = ids.unwrap_or_default();
        if known && let Some(first) = context.seen.insert((supplier_id, product_id), row.line) {
            cells.error(
                Some("product_code"),
                format!("the product appears twice for this supplier (first on line {first})"),
            );
        }

        let mut terms = current.map(|c| c.terms.clone()).unwrap_or_else(|| Terms {
            // A product found by the supplier's code is sold under that code.
            supplier_product_code: if reference.by_supplier_code() {
                reference.code.clone()
            } else {
                String::new()
            },
            supplier_product_name: String::new(),
            currency: supplier_currency,
            moq: Decimal::ONE,
            order_multiple: None,
            lead_time_days: 0,
            is_preferred: false,
            price_on_request: false,
            price_is_indicative: false,
            non_discountable: false,
            url: String::new(),
        });

        match cells.trimmed("supplier_product_code") {
            Cell::Value(code) => terms.supplier_product_code = code,
            Cell::Blank => terms.supplier_product_code.clear(),
            Cell::Absent => {}
        }
        if terms.supplier_product_code.chars().count() > MAX_CODE {
            cells.error(
                Some("supplier_product_code"),
                format!("at most {MAX_CODE} characters are allowed"),
            );
        }
        match cells.trimmed("supplier_product_name") {
            Cell::Value(name) => terms.supplier_product_name = name,
            Cell::Blank => terms.supplier_product_name.clear(),
            Cell::Absent => {}
        }
        if terms.supplier_product_name.chars().count() > MAX_NAME {
            cells.error(
                Some("supplier_product_name"),
                format!("at most {MAX_NAME} characters are allowed"),
            );
        }
        if let Some(currency) = cells.trimmed("currency").value() {
            match normalize_currency(&currency) {
                Ok(currency) => terms.currency = currency,
                Err(AppError::Validation(message)) => cells.error(Some("currency"), message),
                Err(error) => return Err(error),
            }
        }
        if let Some(moq) = cells.decimal("moq").value() {
            match quantity_problem(moq) {
                Some(problem) => cells.error(Some("moq"), format!("moq {problem}")),
                None => terms.moq = moq,
            }
        }
        match cells.decimal("order_multiple") {
            Cell::Value(multiple) => match quantity_problem(multiple) {
                Some(problem) => {
                    cells.error(Some("order_multiple"), format!("order_multiple {problem}"))
                }
                None => terms.order_multiple = Some(multiple),
            },
            Cell::Blank => terms.order_multiple = None,
            Cell::Absent => {}
        }
        cells.int("lead_time_days").apply(&mut terms.lead_time_days);
        if terms.lead_time_days < 0 {
            cells.error(Some("lead_time_days"), "lead time cannot be negative");
        }
        let preferred = cells.boolean("is_preferred").value();
        if let Some(preferred) = preferred {
            terms.is_preferred = preferred;
        }
        cells
            .boolean("price_on_request")
            .apply(&mut terms.price_on_request);
        cells
            .boolean("price_is_indicative")
            .apply(&mut terms.price_is_indicative);
        cells
            .boolean("non_discountable")
            .apply(&mut terms.non_discountable);
        match cells.trimmed("url") {
            Cell::Value(url) => match normalize_url(&url) {
                Ok(url) => terms.url = url,
                Err(AppError::Validation(message)) => cells.error(Some("url"), message),
                Err(error) => return Err(error),
            },
            Cell::Blank => terms.url.clear(),
            Cell::Absent => {}
        }

        // One preferred supplier per product: a file cannot name two.
        if preferred == Some(true)
            && known
            && let Some(first) = context.preferred.insert(product_id, row.line)
        {
            cells.error(
                Some("is_preferred"),
                format!("the product already has a preferred supplier on line {first}"),
            );
        }
        Ok(SupplierProductChange {
            supplier_id,
            product_id,
            terms,
            preferred,
        })
    }

    fn unchanged(stored: &StoredSupplierProduct, change: &SupplierProductChange) -> bool {
        stored.terms == change.terms
    }

    async fn create(
        conn: &mut PgConnection,
        user: &CurrentUser,
        id: Uuid,
        change: &SupplierProductChange,
    ) -> AppResult<()> {
        lock_product(conn, user.company_id, change.product_id).await?;
        if change.terms.is_preferred {
            unset_preferred(conn, user.company_id, change.product_id).await?;
        }
        let t = &change.terms;
        sqlx::query(
            "INSERT INTO purchasing.supplier_products
                (id, company_id, supplier_id, product_id, supplier_product_code,
                 supplier_product_name, currency, moq, order_multiple, lead_time_days,
                 is_preferred, price_on_request, price_is_indicative, non_discountable, url)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15)",
        )
        .bind(id)
        .bind(user.company_id)
        .bind(change.supplier_id)
        .bind(change.product_id)
        .bind(&t.supplier_product_code)
        .bind(&t.supplier_product_name)
        .bind(&t.currency)
        .bind(t.moq)
        .bind(t.order_multiple)
        .bind(t.lead_time_days)
        .bind(t.is_preferred)
        .bind(t.price_on_request)
        .bind(t.price_is_indicative)
        .bind(t.non_discountable)
        .bind(&t.url)
        .execute(conn)
        .await?;
        Ok(())
    }

    async fn update(
        conn: &mut PgConnection,
        user: &CurrentUser,
        id: Uuid,
        change: &SupplierProductChange,
    ) -> AppResult<()> {
        lock_product(conn, user.company_id, change.product_id).await?;
        if change.preferred == Some(true) {
            unset_preferred(conn, user.company_id, change.product_id).await?;
        }
        let t = &change.terms;
        sqlx::query(
            "UPDATE purchasing.supplier_products
             SET supplier_product_code = $3, supplier_product_name = $4, currency = $5, moq = $6,
                 order_multiple = $7, lead_time_days = $8,
                 is_preferred = COALESCE($9, is_preferred),
                 price_on_request = $10, price_is_indicative = $11, non_discountable = $12,
                 url = $13, updated_at = now()
             WHERE company_id = $1 AND id = $2",
        )
        .bind(user.company_id)
        .bind(id)
        .bind(&t.supplier_product_code)
        .bind(&t.supplier_product_name)
        .bind(&t.currency)
        .bind(t.moq)
        .bind(t.order_multiple)
        .bind(t.lead_time_days)
        .bind(change.preferred)
        .bind(t.price_on_request)
        .bind(t.price_is_indicative)
        .bind(t.non_discountable)
        .bind(&t.url)
        .execute(conn)
        .await?;
        Ok(())
    }

    fn audit_event(
        id: Uuid,
        _key: &str,
        change: &SupplierProductChange,
        created: bool,
    ) -> AuditEvent {
        let mut data = serde_json::Map::new();
        data.insert("supplier_id".into(), change.supplier_id.to_string().into());
        data.insert("product_id".into(), change.product_id.to_string().into());
        AuditEvent {
            entity: Self::AUDIT_ENTITY,
            id,
            action: if created { "created" } else { "updated" },
            data,
        }
    }

    /// Every supplier product of the suppliers that have a code, by supplier and product.
    async fn export(pool: &PgPool, user: &CurrentUser) -> AppResult<ExportTable> {
        #[derive(sqlx::FromRow)]
        struct Exported {
            supplier_code: String,
            product_code: String,
            #[sqlx(flatten)]
            terms: Terms,
        }
        let rows: Vec<Exported> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
            "SELECT s.code AS supplier_code, p.code AS product_code, {TERMS_SELECT}
             FROM purchasing.supplier_products sp
             JOIN purchasing.suppliers s ON s.id = sp.supplier_id
             JOIN products.products p ON p.id = sp.product_id
             WHERE sp.company_id = $1 AND s.code <> ''
             ORDER BY s.code, p.code"
        )))
        .bind(user.company_id)
        .fetch_all(pool)
        .await?;
        Ok(ExportTable::fixed::<Self>(
            rows.into_iter()
                .map(|r| {
                    let t = r.terms;
                    vec![
                        CellValue::text(r.supplier_code),
                        CellValue::text(r.product_code),
                        CellValue::Empty,
                        CellValue::text(t.supplier_product_code),
                        CellValue::text(t.supplier_product_name),
                        CellValue::text(t.currency),
                        CellValue::Number(t.moq.normalize()),
                        t.order_multiple
                            .map(|m| CellValue::Number(m.normalize()))
                            .unwrap_or(CellValue::Empty),
                        CellValue::int(t.lead_time_days.into()),
                        CellValue::Bool(t.is_preferred),
                        CellValue::Bool(t.price_on_request),
                        CellValue::Bool(t.price_is_indicative),
                        CellValue::Bool(t.non_discountable),
                        CellValue::text(t.url),
                    ]
                })
                .collect(),
        ))
    }
}

/// The supplier products' handle for the import registry and the background worker.
pub fn supplier_products_import() -> ImportEntity {
    ImportEntity::of::<SupplierProducts>()
}

// ---------------------------------------------------------------------------------------------
// Supplier prices
// ---------------------------------------------------------------------------------------------

const PRICE_COLUMNS: [Column; 6] = [
    Column::new("supplier_code", ColumnKind::Code, true),
    Column::new("product_code", ColumnKind::Code, true),
    Column::new("product_code_type", ColumnKind::Code, false),
    Column::new("valid_from", ColumnKind::Date, true),
    Column::new("min_quantity", ColumnKind::Decimal, false),
    Column::new("unit_price", ColumnKind::Decimal, true),
];

/// A stored price row.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct StoredSupplierPrice {
    id: Uuid,
    unit_price: Decimal,
}

/// What one row writes.
pub struct SupplierPriceChange {
    supplier_product_id: Uuid,
    supplier_id: Uuid,
    product_id: Uuid,
    valid_from: NaiveDate,
    min_quantity: Decimal,
    unit_price: Decimal,
    /// The stored price an update replaces.
    old_price: Option<Decimal>,
}

/// A supplier product as the price rows need it.
#[derive(Debug, Clone, Copy)]
struct Offer {
    id: Uuid,
    moq: Decimal,
}

/// The lookups and cross-row state of one run.
pub struct SupplierPriceContext {
    resolved: HashMap<ProductRef, Resolved>,
    /// The supplier products by (supplier, product).
    offers: HashMap<(Uuid, Uuid), Offer>,
    /// The price sets that existed before the run.
    stored_sets: HashSet<(Uuid, NaiveDate)>,
    /// The price rows the rows so far write, with their line.
    seen: HashMap<(Uuid, NaiveDate, Decimal), usize>,
    today: NaiveDate,
}

/// The parts of a price key: the product reference, the start date and the quantity as written.
fn price_key(key: &str) -> Option<(ProductRef, String, String)> {
    let mut parts = import::key_parts(key, 5)?.into_iter();
    let (supplier_code, code, valid_from, min_quantity, kind) = (
        parts.next()?,
        parts.next()?,
        parts.next()?,
        parts.next()?,
        parts.next()?,
    );
    Some((
        ProductRef {
            supplier_code,
            code,
            kind,
        },
        valid_from,
        min_quantity,
    ))
}

/// A quantity as a key holds it: the number without trailing zeros (`10.0` is `10`), so one
/// quantity is one key; text that is no number stays as it is and is reported by the row.
fn normalize_quantity(value: &str) -> String {
    match tradocraft_core::csv_io::parse_decimal(value) {
        Ok(quantity) => quantity.normalize().to_string(),
        Err(_) => value.to_string(),
    }
}

/// The supplier products of the resolved references.
async fn offers(
    conn: &mut PgConnection,
    company_id: Uuid,
    resolved: &HashMap<ProductRef, Resolved>,
) -> AppResult<HashMap<(Uuid, Uuid), Offer>> {
    let (mut suppliers, mut products) = (Vec::new(), Vec::new());
    for r in resolved.values() {
        if let Resolved::Found {
            supplier_id,
            product_id,
            ..
        } = r
        {
            suppliers.push(*supplier_id);
            products.push(*product_id);
        }
    }
    Ok(sqlx::query_as::<_, (Uuid, Uuid, Uuid, Decimal)>(
        "SELECT supplier_id, product_id, id, moq FROM purchasing.supplier_products
         WHERE company_id = $1
           AND (supplier_id, product_id) IN (SELECT * FROM unnest($2::uuid[], $3::uuid[]))",
    )
    .bind(company_id)
    .bind(&suppliers)
    .bind(&products)
    .fetch_all(conn)
    .await?
    .into_iter()
    .map(|(supplier, product, id, moq)| ((supplier, product), Offer { id, moq }))
    .collect())
}

/// Supplier prices, keyed by supplier, product, start date and quantity.
pub struct SupplierPrices;

impl Importable for SupplierPrices {
    type Stored = StoredSupplierPrice;
    type Change = SupplierPriceChange;
    type Context = SupplierPriceContext;

    const KEY: &'static str = "supplier_prices";
    const AUDIT_ENTITY: &'static str = "supplier_product";
    const READ: Permission = Permission::PurchasingRead;
    const WRITE: Permission = Permission::PurchasingWrite;
    const FILE_STEM: &'static str = "supplier_prices";
    const COLUMNS: &'static [Column] = &PRICE_COLUMNS;
    const KEY_COLUMN: &'static str = "supplier_code";
    const KEY_COLUMNS: &'static [&'static str] = &["supplier_code", "product_code", "valid_from"];
    const OPTIONAL_KEY_COLUMNS: &'static [&'static str] = &["min_quantity", "product_code_type"];

    fn normalize_key(key: String) -> String {
        match price_key(&key) {
            Some((r, valid_from, min_quantity)) => import::composite_key(&[
                &r.supplier_code.to_uppercase(),
                &r.code,
                &valid_from,
                &normalize_quantity(&min_quantity),
                &normalize_kind(&r.kind),
            ]),
            None => key,
        }
    }

    async fn context(
        conn: &mut PgConnection,
        user: &CurrentUser,
        table: &Table,
    ) -> AppResult<SupplierPriceContext> {
        let refs = table_refs::<Self>(table, 4);
        let resolved = resolve(conn, user.company_id, &refs).await?;
        let offers = offers(conn, user.company_id, &resolved).await?;
        let ids: Vec<Uuid> = offers.values().map(|o| o.id).collect();
        let stored_sets = sqlx::query_as::<_, (Uuid, NaiveDate)>(
            "SELECT DISTINCT supplier_product_id, valid_from FROM purchasing.supplier_prices
             WHERE company_id = $1 AND supplier_product_id = ANY($2)",
        )
        .bind(user.company_id)
        .bind(&ids)
        .fetch_all(conn)
        .await?
        .into_iter()
        .collect();
        Ok(SupplierPriceContext {
            resolved,
            offers,
            stored_sets,
            seen: HashMap::new(),
            today: tradocraft_core::today(),
        })
    }

    async fn load(
        conn: &mut PgConnection,
        user: &CurrentUser,
        keys: &[String],
    ) -> AppResult<Vec<(String, StoredSupplierPrice)>> {
        let parsed: Vec<(String, ProductRef, String, String)> = keys
            .iter()
            .filter_map(|k| {
                let (r, valid_from, min_quantity) = price_key(k)?;
                Some((k.clone(), r, valid_from, min_quantity))
            })
            .collect();
        let named: Vec<ProductRef> = parsed.iter().map(|(_, r, _, _)| r.clone()).collect();
        let resolved = resolve(conn, user.company_id, &named).await?;
        let offers = offers(conn, user.company_id, &resolved).await?;
        let (mut ids, mut dates, mut quantities) = (Vec::new(), Vec::new(), Vec::new());
        let mut wanted: HashMap<(Uuid, NaiveDate, Decimal), Vec<String>> = HashMap::new();
        for (key, r, valid_from, min_quantity) in parsed {
            let Some(Resolved::Found {
                supplier_id,
                product_id,
                ..
            }) = resolved.get(&r)
            else {
                continue;
            };
            let Some(offer) = offers.get(&(*supplier_id, *product_id)) else {
                continue;
            };
            let Some(valid_from) = parse_date(&valid_from) else {
                continue;
            };
            let quantity = if min_quantity.is_empty() {
                offer.moq
            } else {
                match tradocraft_core::csv_io::parse_decimal(&min_quantity) {
                    Ok(quantity) => quantity,
                    Err(_) => continue,
                }
            }
            .normalize();
            ids.push(offer.id);
            dates.push(valid_from);
            quantities.push(quantity);
            wanted
                .entry((offer.id, valid_from, quantity))
                .or_default()
                .push(key);
        }
        #[derive(sqlx::FromRow)]
        struct Found {
            #[sqlx(flatten)]
            price: StoredSupplierPrice,
            supplier_product_id: Uuid,
            valid_from: NaiveDate,
            min_quantity: Decimal,
        }
        let stored: Vec<Found> = sqlx::query_as(
            "SELECT pr.id, pr.unit_price, pr.supplier_product_id, pr.valid_from, pr.min_quantity
             FROM purchasing.supplier_prices pr
             WHERE pr.company_id = $1
               AND (pr.supplier_product_id, pr.valid_from, pr.min_quantity) IN
                   (SELECT * FROM unnest($2::uuid[], $3::date[], $4::numeric[]))
             ORDER BY pr.id
             FOR UPDATE OF pr",
        )
        .bind(user.company_id)
        .bind(&ids)
        .bind(&dates)
        .bind(&quantities)
        .fetch_all(conn)
        .await?;
        Ok(stored
            .into_iter()
            .flat_map(|f| {
                let keys = wanted
                    .get(&(
                        f.supplier_product_id,
                        f.valid_from,
                        f.min_quantity.normalize(),
                    ))
                    .cloned()
                    .unwrap_or_default();
                keys.into_iter().map(move |k| (k, f.price.clone()))
            })
            .collect())
    }

    fn stored_id(stored: &StoredSupplierPrice) -> Uuid {
        stored.id
    }

    async fn plan_row(
        _conn: &mut PgConnection,
        _user: &CurrentUser,
        context: &mut SupplierPriceContext,
        key: &str,
        current: Option<&StoredSupplierPrice>,
        row: &Row,
        cells: &mut Cells<'_>,
    ) -> AppResult<SupplierPriceChange> {
        let (reference, date, _) = price_key(key).unwrap_or((
            ProductRef {
                supplier_code: String::new(),
                code: String::new(),
                kind: String::new(),
            },
            String::new(),
            String::new(),
        ));
        let ids = found(cells, &reference, context.resolved.get(&reference));
        let known = ids.is_some();
        let (supplier_id, _, product_id) = ids.unwrap_or_default();
        let offer = context.offers.get(&(supplier_id, product_id)).copied();
        if known && offer.is_none() {
            cells.error(
                Some("product_code"),
                format!(
                    "supplier {} does not offer product {:?}: import it as a supplier product first",
                    reference.supplier_code, reference.code
                ),
            );
        }
        let valid_from = parse_date(&date);
        if valid_from.is_none() {
            cells.error(
                Some("valid_from"),
                format!("{date:?} is not a date written as YYYY-MM-DD"),
            );
        }
        let min_quantity = match cells.decimal("min_quantity") {
            Cell::Value(quantity) => match quantity_problem(quantity) {
                Some(problem) => {
                    cells.error(Some("min_quantity"), format!("min_quantity {problem}"));
                    None
                }
                None => Some(quantity.normalize()),
            },
            // The price of the smallest order.
            Cell::Blank | Cell::Absent => offer.map(|o| o.moq.normalize()),
        };
        let unit_price = match cells.decimal("unit_price") {
            Cell::Value(price) => match price_problem(price) {
                Some(problem) => {
                    cells.error(Some("unit_price"), format!("unit_price {problem}"));
                    None
                }
                None => Some(price),
            },
            Cell::Blank | Cell::Absent => {
                cells.error(Some("unit_price"), "unit_price is required");
                None
            }
        };
        if let (Some(offer), Some(from), Some(quantity)) = (offer, valid_from, min_quantity) {
            if let Some(first) = context.seen.insert((offer.id, from, quantity), row.line) {
                cells.error(
                    Some("min_quantity"),
                    format!(
                        "the price of {} from {from} appears twice (first on line {first})",
                        quantity
                    ),
                );
            }
            // A set in effect is history (ADR 0112): it gains no break and no price changes.
            if let Some(price) = unit_price
                && from <= context.today
                && context.stored_sets.contains(&(offer.id, from))
                && current.is_none_or(|c| c.unit_price != price)
            {
                cells.error(
                    Some("unit_price"),
                    format!(
                        "the prices of {from} are or were in effect; \
                         add a set with a new start date instead"
                    ),
                );
            }
        }
        Ok(SupplierPriceChange {
            supplier_product_id: offer.map(|o| o.id).unwrap_or_default(),
            supplier_id,
            product_id,
            valid_from: valid_from.unwrap_or_default(),
            min_quantity: min_quantity.unwrap_or_default(),
            unit_price: unit_price.unwrap_or_default(),
            old_price: current.map(|c| c.unit_price),
        })
    }

    fn unchanged(stored: &StoredSupplierPrice, change: &SupplierPriceChange) -> bool {
        stored.unit_price == change.unit_price
    }

    async fn create(
        conn: &mut PgConnection,
        user: &CurrentUser,
        id: Uuid,
        change: &SupplierPriceChange,
    ) -> AppResult<()> {
        sqlx::query(
            "INSERT INTO purchasing.supplier_prices
                (id, company_id, supplier_product_id, valid_from, min_quantity, unit_price,
                 created_by)
             VALUES ($1, $2, $3, $4, $5, $6, $7)",
        )
        .bind(id)
        .bind(user.company_id)
        .bind(change.supplier_product_id)
        .bind(change.valid_from)
        .bind(change.min_quantity)
        .bind(change.unit_price)
        .bind(user.user_id)
        .execute(conn)
        .await?;
        Ok(())
    }

    async fn update(
        conn: &mut PgConnection,
        user: &CurrentUser,
        id: Uuid,
        change: &SupplierPriceChange,
    ) -> AppResult<()> {
        sqlx::query(
            "UPDATE purchasing.supplier_prices SET unit_price = $3
             WHERE company_id = $1 AND id = $2",
        )
        .bind(user.company_id)
        .bind(id)
        .bind(change.unit_price)
        .execute(conn)
        .await?;
        Ok(())
    }

    /// The events of the price endpoints, on the supplier product.
    fn audit_event(
        id: Uuid,
        _key: &str,
        change: &SupplierPriceChange,
        created: bool,
    ) -> AuditEvent {
        let mut data = serde_json::json!({
            "price_id": id,
            "supplier_id": change.supplier_id,
            "product_id": change.product_id,
            "valid_from": change.valid_from,
            "min_quantity": change.min_quantity,
            "unit_price": change.unit_price,
        });
        if !created {
            data["old_unit_price"] = serde_json::json!(change.old_price);
        }
        AuditEvent {
            entity: Self::AUDIT_ENTITY,
            id: change.supplier_product_id,
            action: if created {
                "price_added"
            } else {
                "price_corrected"
            },
            data: match data {
                serde_json::Value::Object(map) => map,
                _ => serde_json::Map::new(),
            },
        }
    }

    /// Every price of the suppliers that have a code (the whole history).
    async fn export(pool: &PgPool, user: &CurrentUser) -> AppResult<ExportTable> {
        let rows: Vec<(String, String, NaiveDate, Decimal, Decimal)> = sqlx::query_as(
            "SELECT s.code, p.code, pr.valid_from, pr.min_quantity, pr.unit_price
             FROM purchasing.supplier_prices pr
             JOIN purchasing.supplier_products sp ON sp.id = pr.supplier_product_id
             JOIN purchasing.suppliers s ON s.id = sp.supplier_id
             JOIN products.products p ON p.id = sp.product_id
             WHERE pr.company_id = $1 AND s.code <> ''
             ORDER BY s.code, p.code, pr.valid_from, pr.min_quantity",
        )
        .bind(user.company_id)
        .fetch_all(pool)
        .await?;
        Ok(ExportTable::fixed::<Self>(
            rows.into_iter()
                .map(|(supplier, product, from, quantity, price)| {
                    vec![
                        CellValue::text(supplier),
                        CellValue::text(product),
                        CellValue::Empty,
                        CellValue::Date(from),
                        CellValue::Number(quantity.normalize()),
                        CellValue::Number(price.normalize()),
                    ]
                })
                .collect(),
        ))
    }
}

/// The supplier prices' handle for the import registry and the background worker.
pub fn supplier_prices_import() -> ImportEntity {
    ImportEntity::of::<SupplierPrices>()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_are_canonical() {
        let key = |parts: &[&str]| import::composite_key(parts);
        assert_eq!(
            SupplierProducts::normalize_key(key(&["acme", "P-1", "OWN"])),
            key(&["ACME", "P-1", ""])
        );
        assert_eq!(
            SupplierProducts::normalize_key(key(&["acme", "x-9", "Supplier"])),
            key(&["ACME", "x-9", "supplier"])
        );
        // One quantity is one key, however it is written.
        for written in ["10", "10.0", "10,00"] {
            assert_eq!(
                SupplierPrices::normalize_key(key(&["acme", "P-1", "2027-01-01", written, ""])),
                key(&["ACME", "P-1", "2027-01-01", "10", ""]),
                "{written}"
            );
        }
        assert_eq!(
            SupplierPrices::normalize_key(key(&["acme", "P-1", "2027-01-01", "", "own"])),
            key(&["ACME", "P-1", "2027-01-01", "", ""])
        );
        // What is no number is left for the row to report.
        assert_eq!(
            SupplierPrices::normalize_key(key(&["A", "P", "2027-01-01", "ten", ""])),
            key(&["A", "P", "2027-01-01", "ten", ""])
        );
    }

    #[test]
    fn the_keys_name_their_optional_parts() {
        assert_eq!(import::key_width::<SupplierProducts>(), 3);
        assert_eq!(import::key_width::<SupplierPrices>(), 5);
        let (reference, from, quantity) = price_key(&import::composite_key(&[
            "S",
            "P",
            "2027-01-01",
            "5",
            "supplier",
        ]))
        .unwrap();
        assert!(reference.by_supplier_code());
        assert_eq!((from.as_str(), quantity.as_str()), ("2027-01-01", "5"));
        assert!(price_key("S").is_none());
        assert!(product_ref(&import::composite_key(&["S", "P"])).is_none());
    }

    #[test]
    fn a_start_date_is_one_way_of_writing_a_day() {
        assert!(parse_date("2027-01-01").is_some());
        for bad in ["2027-1-1", "01/01/2027", "2027-02-30", ""] {
            assert_eq!(parse_date(bad), None, "{bad}");
        }
    }
}
