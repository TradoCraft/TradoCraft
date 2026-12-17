use rust_decimal::Decimal;
use sqlx::{PgConnection, PgPool};
use tradocraft_core::import::{
    Cell, CellValue, Cells, Column, ColumnKind, ExportTable, ImportEntity, Importable, Row, Table,
};
use tradocraft_core::{vat, AppError, AppResult, CurrentUser, Permission};
use uuid::Uuid;

use super::{normalize_currency, Supplier};

const COLUMNS: &[Column] = &[
    Column::new("code", ColumnKind::Code, true),
    Column::new("name", ColumnKind::Text, true),
    Column::new("country", ColumnKind::Code, true),
    Column::new("currency", ColumnKind::Code, false),
    Column::new("email", ColumnKind::Text, false),
    Column::new("phone", ColumnKind::Text, false),
    Column::new("contact_person", ColumnKind::Text, false),
    Column::new("payment_terms_days", ColumnKind::Integer, false),
    Column::new("tax_id", ColumnKind::Text, false),
    Column::new("active", ColumnKind::Boolean, false),
    Column::new("notes", ColumnKind::Text, false),
    Column::new("discount_percent", ColumnKind::Decimal, false),
];

struct Suppliers;

#[derive(PartialEq, Eq)]
struct Change {
    code: String,
    name: String,
    country: String,
    currency: String,
    email: String,
    phone: String,
    contact_person: String,
    payment_terms_days: i32,
    tax_id: String,
    active: bool,
    notes: String,
    discount_percent: Decimal,
}

impl From<&Supplier> for Change {
    fn from(s: &Supplier) -> Self {
        Self {
            code: s.code.clone(),
            name: s.name.clone(),
            country: s.country.clone(),
            currency: s.currency.clone(),
            email: s.email.clone(),
            phone: s.phone.clone(),
            contact_person: s.contact_person.clone(),
            payment_terms_days: s.payment_terms_days,
            tax_id: s.tax_id.clone(),
            active: s.active,
            notes: s.notes.clone(),
            discount_percent: s.discount_percent,
        }
    }
}

fn overlay_optional(cell: Cell<String>, field: &mut String) {
    match cell {
        Cell::Absent => {}
        Cell::Blank => field.clear(),
        Cell::Value(value) => *field = value,
    }
}

impl Importable for Suppliers {
    type Stored = Supplier;
    type Change = Change;
    type Context = ();

    const KEY: &'static str = "suppliers";
    const AUDIT_ENTITY: &'static str = "supplier";
    const READ: Permission = Permission::PurchasingRead;
    const WRITE: Permission = Permission::PurchasingWrite;
    const FILE_STEM: &'static str = "suppliers";
    const COLUMNS: &'static [Column] = COLUMNS;
    const EXTERNAL_REFS: bool = true;
    const CUSTOM_FIELDS: Option<&'static str> = Some("supplier");

    fn normalize_key(key: String) -> String {
        key.to_uppercase()
    }

    async fn keys_of(
        conn: &mut PgConnection,
        user: &CurrentUser,
        ids: &[Uuid],
    ) -> AppResult<Option<Vec<(Uuid, String)>>> {
        Ok(Some(
            sqlx::query_as(
                "SELECT id, code FROM purchasing.suppliers WHERE company_id = $1 AND id = ANY($2)",
            )
            .bind(user.company_id)
            .bind(ids)
            .fetch_all(conn)
            .await?,
        ))
    }

    async fn context(
        _conn: &mut PgConnection,
        _user: &CurrentUser,
        _table: &Table,
    ) -> AppResult<()> {
        Ok(())
    }

    async fn load(
        conn: &mut PgConnection,
        user: &CurrentUser,
        keys: &[String],
    ) -> AppResult<Vec<(String, Supplier)>> {
        Ok(sqlx::query_as::<_, Supplier>(
            "SELECT id, company_id, name, code, country, currency, email, phone, contact_person,
                    payment_terms_days, tax_id, active, notes, discount_percent, order_weekdays, created_at, updated_at, version
             FROM purchasing.suppliers
             WHERE company_id = $1 AND code <> '' AND code = ANY($2) ORDER BY id FOR UPDATE",
        )
        .bind(user.company_id)
        .bind(keys)
        .fetch_all(conn)
        .await?
        .into_iter()
        .map(|s| (s.code.clone(), s))
        .collect())
    }

    fn stored_id(supplier: &Supplier) -> Uuid {
        supplier.id
    }

    async fn plan_row(
        _conn: &mut PgConnection,
        _user: &CurrentUser,
        _context: &mut (),
        key: &str,
        current: Option<&Supplier>,
        _row: &Row,
        cells: &mut Cells<'_>,
    ) -> AppResult<Change> {
        let mut change = current.map(Change::from).unwrap_or_else(|| Change {
            code: key.to_string(),
            name: String::new(),
            country: String::new(),
            currency: "EUR".into(),
            email: String::new(),
            phone: String::new(),
            contact_person: String::new(),
            payment_terms_days: 30,
            tax_id: String::new(),
            active: true,
            notes: String::new(),
            discount_percent: Decimal::ZERO,
        });
        cells.trimmed("name").apply(&mut change.name);
        if change.name.is_empty() {
            cells.error(Some("name"), "supplier name is required");
        }
        if let Some(country) = cells.trimmed("country").value() {
            change.country = country.to_uppercase();
        }
        if change.country.len() != 2 || !change.country.bytes().all(|c| c.is_ascii_alphabetic()) {
            cells.error(Some("country"), "country must be a 2-letter ISO code");
        }
        if let Some(currency) = cells.trimmed("currency").value() {
            match normalize_currency(&currency) {
                Ok(currency) => change.currency = currency,
                Err(AppError::Validation(message)) => cells.error(Some("currency"), message),
                Err(error) => return Err(error),
            }
        }
        overlay_optional(cells.trimmed("email"), &mut change.email);
        overlay_optional(cells.trimmed("phone"), &mut change.phone);
        overlay_optional(cells.trimmed("contact_person"), &mut change.contact_person);
        overlay_optional(cells.trimmed("tax_id"), &mut change.tax_id);
        overlay_optional(cells.trimmed("notes"), &mut change.notes);
        cells
            .int("payment_terms_days")
            .apply(&mut change.payment_terms_days);
        if change.payment_terms_days < 0 {
            cells.error(
                Some("payment_terms_days"),
                "payment terms cannot be negative",
            );
        }
        cells.boolean("active").apply(&mut change.active);
        match cells.decimal("discount_percent") {
            Cell::Value(discount) => match super::check_discount_percent(discount) {
                Ok(discount) => change.discount_percent = discount,
                Err(AppError::Validation(message)) => {
                    cells.error(Some("discount_percent"), message)
                }
                Err(error) => return Err(error),
            },
            Cell::Blank => change.discount_percent = Decimal::ZERO,
            Cell::Absent => {}
        }
        let country = Some(change.country.as_str());
        if !current.is_some_and(|s| vat::same_number(&change.tax_id, &s.tax_id, country))
            && let Some(message) = vat::problem(&change.tax_id, country)
        {
            cells.error(Some("tax_id"), message);
        }
        Ok(change)
    }

    fn unchanged(stored: &Supplier, change: &Change) -> bool {
        Change::from(stored) == *change
    }

    async fn create(
        conn: &mut PgConnection,
        user: &CurrentUser,
        id: Uuid,
        change: &Change,
    ) -> AppResult<()> {
        sqlx::query(
            "INSERT INTO purchasing.suppliers
                (id, company_id, name, code, country, currency, email, phone, contact_person,
                 payment_terms_days, tax_id, active, notes, discount_percent)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14)",
        )
        .bind(id)
        .bind(user.company_id)
        .bind(&change.name)
        .bind(&change.code)
        .bind(&change.country)
        .bind(&change.currency)
        .bind(&change.email)
        .bind(&change.phone)
        .bind(&change.contact_person)
        .bind(change.payment_terms_days)
        .bind(&change.tax_id)
        .bind(change.active)
        .bind(&change.notes)
        .bind(change.discount_percent)
        .execute(conn)
        .await?;
        Ok(())
    }

    async fn update(
        conn: &mut PgConnection,
        user: &CurrentUser,
        id: Uuid,
        change: &Change,
    ) -> AppResult<()> {
        sqlx::query(
            "UPDATE purchasing.suppliers
             SET name = $3, country = $4, currency = $5, email = $6, phone = $7,
                 contact_person = $8, payment_terms_days = $9, tax_id = $10, active = $11,
                 notes = $12, discount_percent = $13, updated_at = now()
             WHERE company_id = $1 AND id = $2",
        )
        .bind(user.company_id)
        .bind(id)
        .bind(&change.name)
        .bind(&change.country)
        .bind(&change.currency)
        .bind(&change.email)
        .bind(&change.phone)
        .bind(&change.contact_person)
        .bind(change.payment_terms_days)
        .bind(&change.tax_id)
        .bind(change.active)
        .bind(&change.notes)
        .bind(change.discount_percent)
        .execute(conn)
        .await?;
        Ok(())
    }

    async fn export(pool: &PgPool, user: &CurrentUser) -> AppResult<ExportTable> {
        let suppliers = sqlx::query_as::<_, Supplier>(
            "SELECT id, company_id, name, code, country, currency, email, phone, contact_person,
                    payment_terms_days, tax_id, active, notes, discount_percent, order_weekdays, created_at, updated_at, version
             FROM purchasing.suppliers
             WHERE company_id = $1 AND code <> '' ORDER BY code",
        )
        .bind(user.company_id)
        .fetch_all(pool)
        .await?;
        Ok(ExportTable::fixed::<Self>(
            suppliers
                .iter()
                .map(|s| {
                    vec![
                        CellValue::text(&s.code),
                        CellValue::text(&s.name),
                        CellValue::text(&s.country),
                        CellValue::text(&s.currency),
                        CellValue::text(&s.email),
                        CellValue::text(&s.phone),
                        CellValue::text(&s.contact_person),
                        CellValue::int(s.payment_terms_days.into()),
                        CellValue::text(&s.tax_id),
                        CellValue::Bool(s.active),
                        CellValue::text(&s.notes),
                        CellValue::Number(s.discount_percent.normalize()),
                    ]
                })
                .collect(),
        )
        .with_record_ids(suppliers.iter().map(|s| s.id).collect()))
    }
}

pub fn suppliers_import() -> ImportEntity {
    ImportEntity::of::<Suppliers>()
}
