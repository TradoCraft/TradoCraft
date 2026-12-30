mod import;
pub use import::suppliers_import;

use chrono::{DateTime, Datelike, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgConnection};
use tradocraft_core::vat_check::{Assessment, VatDuplicate};
use tradocraft_core::{audit, new_id, search, vat, AppError, AppResult, CurrentUser};
use utoipa::ToSchema;
use uuid::Uuid;

const DEFAULT_ORDER_WEEKDAYS: [i16; 5] = [1, 2, 3, 4, 5];

/// A supplier of the company.
#[derive(Debug, Clone, Serialize, FromRow, ToSchema)]
pub struct Supplier {
    pub id: Uuid,
    pub company_id: Uuid,
    pub name: String,
    pub code: String,
    pub country: String,
    pub currency: String,
    pub email: String,
    pub phone: String,
    pub contact_person: String,
    pub payment_terms_days: i32,
    pub tax_id: String,
    pub active: bool,
    pub notes: String,
    /// The discount the company receives on this supplier's list prices (ADR 0112).
    #[schema(value_type = String)]
    pub discount_percent: Decimal,
    /// ISO weekdays (1 = Monday .. 7 = Sunday) on which orders can be placed.
    pub order_weekdays: Vec<i16>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    #[schema(required = false)]
    pub version: i64,
}

/// Payload to create a supplier.
#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct NewSupplierInput {
    pub name: String,
    pub code: Option<String>,
    pub country: String,
    pub currency: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub contact_person: Option<String>,
    pub payment_terms_days: Option<i32>,
    pub tax_id: Option<String>,
    pub notes: Option<String>,
    #[schema(value_type = Option<String>)]
    pub discount_percent: Option<Decimal>,
    pub order_weekdays: Option<Vec<i16>>,
}

/// Partial supplier update; omitted fields keep their value.
#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct UpdateSupplierInput {
    pub name: Option<String>,
    pub code: Option<String>,
    pub country: Option<String>,
    pub currency: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub contact_person: Option<String>,
    pub payment_terms_days: Option<i32>,
    pub tax_id: Option<String>,
    pub active: Option<bool>,
    pub notes: Option<String>,
    #[schema(value_type = Option<String>)]
    pub discount_percent: Option<Decimal>,
    pub order_weekdays: Option<Vec<i16>>,
    pub expected_version: Option<i64>,
}

/// Validates and normalizes ISO weekdays (1..=7), sorted and deduplicated.
pub fn normalize_order_weekdays(days: &[i16]) -> AppResult<Vec<i16>> {
    let mut out: Vec<i16> = days.to_vec();
    for &d in &out {
        if !(1..=7).contains(&d) {
            return Err(AppError::Validation(
                "order weekdays must be between 1 (Monday) and 7 (Sunday)".into(),
            ));
        }
    }
    out.sort_unstable();
    out.dedup();
    if out.is_empty() {
        return Err(AppError::Validation(
            "at least one order weekday is required".into(),
        ));
    }
    Ok(out)
}

/// Checks a supplier discount: 0 to 100 with at most two decimals.
pub fn check_discount_percent(discount: Decimal) -> AppResult<Decimal> {
    if discount < Decimal::ZERO
        || discount > Decimal::ONE_HUNDRED
        || discount.normalize().scale() > 2
    {
        return Err(AppError::Validation(
            "discount_percent must be between 0 and 100 with at most 2 decimals".into(),
        ));
    }
    Ok(discount)
}

/// Normalizes a currency code to upper case and requires exactly 3 ASCII letters.
pub fn normalize_currency(raw: &str) -> AppResult<String> {
    let c = raw.trim().to_uppercase();
    if c.len() != 3 || !c.chars().all(|ch| ch.is_ascii_alphabetic()) {
        return Err(AppError::Validation(
            "currency must be a 3-letter code".into(),
        ));
    }
    Ok(c)
}

/// A supplier country: two letters, upper-cased, as everywhere else a country code is stored. Its
/// comparison with the company's country decides domestic VAT on purchase orders, so anything else
/// (digits, a blank) is refused rather than silently treated as a foreign country.
pub fn normalize_country(raw: &str) -> AppResult<String> {
    tradocraft_core::filter::country_code(raw.trim())
        .ok_or_else(|| AppError::Validation("country must be a 2-letter ISO code".into()))
}

/// Loads a supplier of the company.
pub async fn load(conn: &mut PgConnection, company_id: Uuid, id: Uuid) -> AppResult<Supplier> {
    sqlx::query_as::<_, Supplier>(
        "SELECT id, company_id, name, code, country, currency, email, phone, contact_person,
                payment_terms_days, tax_id, active, notes, discount_percent, order_weekdays, created_at, updated_at, version
         FROM purchasing.suppliers
         WHERE company_id = $1 AND id = $2",
    )
    .bind(company_id)
    .bind(id)
    .fetch_optional(conn)
    .await?
    .ok_or(AppError::NotFound("supplier"))
}

/// Lists suppliers of the company, optionally only active ones and only those whose name, code,
/// e-mail address or contact person contains `q`, ignoring case and accents (ADR 0057). `limit`
/// caps the number of rows (all of them when `None`).
pub async fn list(
    conn: &mut PgConnection,
    company_id: Uuid,
    active_only: bool,
    q: Option<&str>,
    limit: Option<i64>,
) -> AppResult<Vec<Supplier>> {
    let filter = format!(
        "($3::text IS NULL OR {} OR {} OR {} OR {})",
        search::matches("name", "$3"),
        search::matches("code", "$3"),
        search::matches("email", "$3"),
        search::matches("contact_person", "$3"),
    );
    sqlx::query_as::<_, Supplier>(sqlx::AssertSqlSafe(format!(
        "SELECT id, company_id, name, code, country, currency, email, phone, contact_person,
                payment_terms_days, tax_id, active, notes, discount_percent, order_weekdays, created_at, updated_at, version
         FROM purchasing.suppliers
         WHERE company_id = $1 AND ($2 = false OR active = true) AND {filter}
         ORDER BY name ASC
         LIMIT $4"
    )))
    .bind(company_id)
    .bind(active_only)
    .bind(search::pattern(q))
    .bind(limit)
    .fetch_all(conn)
    .await
    .map_err(Into::into)
}

/// Creates a supplier; a duplicate code yields a conflict.
pub async fn create(
    conn: &mut PgConnection,
    user: &CurrentUser,
    input: NewSupplierInput,
) -> AppResult<Supplier> {
    let name = input.name.trim();
    if name.is_empty() {
        return Err(AppError::Validation("supplier name cannot be empty".into()));
    }
    let country = normalize_country(&input.country)?;
    let code = input.code.unwrap_or_default().trim().to_uppercase();
    let currency = normalize_currency(input.currency.as_deref().unwrap_or("EUR"))?;
    let tax_id = input.tax_id.unwrap_or_default().trim().to_string();
    if let Some(m) = vat::problem(&tax_id, Some(&country)) {
        return Err(AppError::Validation(m));
    }
    let order_weekdays = match input.order_weekdays.as_deref() {
        Some(days) => normalize_order_weekdays(days)?,
        None => DEFAULT_ORDER_WEEKDAYS.to_vec(),
    };
    let discount_percent = check_discount_percent(input.discount_percent.unwrap_or(Decimal::ZERO))?;
    let id = new_id();

    let res = sqlx::query_as::<_, Supplier>(
        "INSERT INTO purchasing.suppliers (
            id, company_id, name, code, country, currency, email, phone, contact_person,
            payment_terms_days, tax_id, active, notes, order_weekdays, discount_percent, created_at, updated_at
         )
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, true, $12, $13, $14, now(), now())
         RETURNING id, company_id, name, code, country, currency, email, phone, contact_person,
                   payment_terms_days, tax_id, active, notes, discount_percent, order_weekdays, created_at, updated_at, version",
    )
    .bind(id)
    .bind(user.company_id)
    .bind(name)
    .bind(&code)
    .bind(&country)
    .bind(&currency)
    .bind(input.email.unwrap_or_default().trim())
    .bind(input.phone.unwrap_or_default().trim())
    .bind(input.contact_person.unwrap_or_default().trim())
    .bind(input.payment_terms_days.unwrap_or(30))
    .bind(&tax_id)
    .bind(input.notes.unwrap_or_default().trim())
    .bind(&order_weekdays)
    .bind(discount_percent)
    .fetch_one(&mut *conn)
    .await;

    let s = match res {
        Ok(s) => s,
        Err(sqlx::Error::Database(e)) if e.is_unique_violation() => {
            return Err(AppError::Conflict("supplier code already exists".into()));
        }
        Err(e) => return Err(e.into()),
    };

    audit::record(
        conn,
        user,
        "supplier",
        id,
        "created",
        serde_json::json!({ "name": name, "code": code }),
    )
    .await?;

    Ok(s)
}

/// Updates a supplier (row-locked read-merge-write) and records an audit event.
pub async fn update(
    conn: &mut PgConnection,
    user: &CurrentUser,
    id: Uuid,
    input: UpdateSupplierInput,
) -> AppResult<Supplier> {
    let version: i64 = sqlx::query_scalar(
        "SELECT version FROM purchasing.suppliers WHERE company_id = $1 AND id = $2 FOR UPDATE",
    )
    .bind(user.company_id)
    .bind(id)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or(AppError::NotFound("supplier"))?;
    tradocraft_core::concurrency::check_version(
        input.expected_version,
        version,
        &format!("supplier {id}"),
    )?;
    let current = load(conn, user.company_id, id).await?;
    let before = current.clone();
    let previous_tax_id = current.tax_id.clone();
    let name = input
        .name
        .map(|n| n.trim().to_string())
        .unwrap_or(current.name);
    if name.is_empty() {
        return Err(AppError::Validation("supplier name cannot be empty".into()));
    }
    let country = match input.country {
        Some(c) => normalize_country(&c)?,
        None => current.country,
    };
    let code = input
        .code
        .map(|c| c.trim().to_uppercase())
        .unwrap_or(current.code);
    let currency = normalize_currency(input.currency.as_deref().unwrap_or(&current.currency))?;
    let email = input
        .email
        .map(|e| e.trim().to_string())
        .unwrap_or(current.email);
    let phone = input
        .phone
        .map(|p| p.trim().to_string())
        .unwrap_or(current.phone);
    let contact_person = input
        .contact_person
        .map(|p| p.trim().to_string())
        .unwrap_or(current.contact_person);
    let payment_terms_days = input
        .payment_terms_days
        .unwrap_or(current.payment_terms_days);
    let tax_id = input
        .tax_id
        .map(|t| t.trim().to_string())
        .unwrap_or(current.tax_id);
    // A number entered before numbers were checked stays editable around: only a new or changed
    // number has to pass (ADR 0058).
    if !vat::same_number(&tax_id, &previous_tax_id, Some(&country))
        && let Some(m) = vat::problem(&tax_id, Some(&country))
    {
        return Err(AppError::Validation(m));
    }
    let active = input.active.unwrap_or(current.active);
    let notes = input
        .notes
        .map(|n| n.trim().to_string())
        .unwrap_or(current.notes);
    let order_weekdays = match input.order_weekdays.as_deref() {
        Some(days) => normalize_order_weekdays(days)?,
        None => current.order_weekdays,
    };
    let discount_percent =
        check_discount_percent(input.discount_percent.unwrap_or(current.discount_percent))?;

    let res = sqlx::query_as::<_, Supplier>(
        "UPDATE purchasing.suppliers
         SET name = $3, code = $4, country = $5, currency = $6, email = $7, phone = $8,
             contact_person = $9, payment_terms_days = $10, tax_id = $11, active = $12,
             notes = $13, order_weekdays = $14, discount_percent = $15, updated_at = now()
         WHERE company_id = $1 AND id = $2
         RETURNING id, company_id, name, code, country, currency, email, phone, contact_person,
                   payment_terms_days, tax_id, active, notes, discount_percent, order_weekdays, created_at, updated_at, version",
    )
    .bind(user.company_id)
    .bind(id)
    .bind(&name)
    .bind(&code)
    .bind(&country)
    .bind(&currency)
    .bind(&email)
    .bind(&phone)
    .bind(&contact_person)
    .bind(payment_terms_days)
    .bind(&tax_id)
    .bind(active)
    .bind(&notes)
    .bind(&order_weekdays)
    .bind(discount_percent)
    .fetch_one(&mut *conn)
    .await;

    let s = match res {
        Ok(s) => s,
        Err(sqlx::Error::Database(e)) if e.is_unique_violation() => {
            return Err(AppError::Conflict("supplier code already exists".into()));
        }
        Err(e) => return Err(e.into()),
    };

    // What changed, field by field, next to the identifying keys, for the audit viewer (ADR 0059).
    let changes = audit::Changes::new()
        .field("name", &before.name, &name)
        .field("code", &before.code, &code)
        .field("country", &before.country, &country)
        .field("currency", &before.currency, &currency)
        .field("email", &before.email, &email)
        .field("phone", &before.phone, &phone)
        .field("contact_person", &before.contact_person, &contact_person)
        .field(
            "payment_terms_days",
            &before.payment_terms_days,
            &payment_terms_days,
        )
        .field("tax_id", &before.tax_id, &tax_id)
        .field("active", &before.active, &active)
        .field("notes", &before.notes, &notes)
        .field("order_weekdays", &before.order_weekdays, &order_weekdays)
        .field(
            "discount_percent",
            &before.discount_percent.normalize().to_string(),
            &discount_percent.normalize().to_string(),
        );
    audit::record(
        conn,
        user,
        "supplier",
        id,
        "updated",
        changes.into_data_with(serde_json::json!({ "name": name, "code": code, "active": active })),
    )
    .await?;

    Ok(s)
}

/// Suppliers of the company with the same VAT number (ADR 0058): the number's key, or the bare
/// national part for a supplier in the number's country. Other companies' suppliers are not looked
/// at.
pub async fn vat_duplicates(
    conn: &mut PgConnection,
    company_id: Uuid,
    a: &Assessment,
    exclude: Option<Uuid>,
) -> AppResult<Vec<VatDuplicate>> {
    let (bare, countries) = a.bare.clone().unwrap_or_default();
    sqlx::query_as::<_, VatDuplicate>(
        "SELECT id, code, name, active FROM purchasing.suppliers
         WHERE company_id = $1 AND tax_id <> ''
           AND (core.vat_key(tax_id) = ANY($2)
                OR (core.vat_key(tax_id) = ANY($3) AND upper(country) = ANY($4)))
           AND ($5::uuid IS NULL OR id <> $5)
         ORDER BY active DESC, name LIMIT 10",
    )
    .bind(company_id)
    .bind(&a.keys)
    .bind(bare)
    .bind(countries)
    .bind(exclude)
    .fetch_all(conn)
    .await
    .map_err(Into::into)
}

/// Looks up supplier names by id (for modules that only hold the id, such as finance). Unknown
/// or foreign ids are simply absent from the result.
pub async fn names_by_id(
    conn: &mut PgConnection,
    company_id: Uuid,
    ids: &[Uuid],
) -> AppResult<Vec<(Uuid, String)>> {
    sqlx::query_as::<_, (Uuid, String)>(
        "SELECT id, name FROM purchasing.suppliers WHERE company_id = $1 AND id = ANY($2)",
    )
    .bind(company_id)
    .bind(ids)
    .fetch_all(conn)
    .await
    .map_err(Into::into)
}

/// A closure period during which a supplier cannot accept or ship orders (ADR 0105).
#[derive(Debug, Clone, Serialize, FromRow, ToSchema)]
pub struct SupplierClosure {
    pub id: Uuid,
    pub company_id: Uuid,
    pub supplier_id: Uuid,
    pub starts_on: NaiveDate,
    pub ends_on: NaiveDate,
    pub reason: String,
    pub created_at: DateTime<Utc>,
}

/// Payload to add a closure range to a supplier.
#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct NewSupplierClosureInput {
    #[serde(deserialize_with = "tradocraft_core::serde_util::date")]
    pub starts_on: NaiveDate,
    #[serde(deserialize_with = "tradocraft_core::serde_util::date")]
    pub ends_on: NaiveDate,
    pub reason: Option<String>,
}

/// Lists closures of a supplier for the company, newest first.
pub async fn list_closures(
    conn: &mut PgConnection,
    company_id: Uuid,
    supplier_id: Uuid,
) -> AppResult<Vec<SupplierClosure>> {
    let _ = load(conn, company_id, supplier_id).await?;
    sqlx::query_as::<_, SupplierClosure>(
        "SELECT id, company_id, supplier_id, starts_on, ends_on, reason, created_at
         FROM purchasing.supplier_closures
         WHERE company_id = $1 AND supplier_id = $2
         ORDER BY starts_on DESC, id DESC",
    )
    .bind(company_id)
    .bind(supplier_id)
    .fetch_all(conn)
    .await
    .map_err(Into::into)
}

/// Adds a closure range to a supplier and records an audit event.
pub async fn add_closure(
    conn: &mut PgConnection,
    user: &CurrentUser,
    supplier_id: Uuid,
    input: NewSupplierClosureInput,
) -> AppResult<SupplierClosure> {
    if input.ends_on < input.starts_on {
        return Err(AppError::Validation(
            "closure end date cannot be before start date".into(),
        ));
    }
    let _ = load(conn, user.company_id, supplier_id).await?;
    let id = new_id();
    let reason = input.reason.unwrap_or_default().trim().to_string();
    let row = sqlx::query_as::<_, SupplierClosure>(
        "INSERT INTO purchasing.supplier_closures
            (id, company_id, supplier_id, starts_on, ends_on, reason)
         VALUES ($1, $2, $3, $4, $5, $6)
         RETURNING id, company_id, supplier_id, starts_on, ends_on, reason, created_at",
    )
    .bind(id)
    .bind(user.company_id)
    .bind(supplier_id)
    .bind(input.starts_on)
    .bind(input.ends_on)
    .bind(&reason)
    .fetch_one(&mut *conn)
    .await?;

    audit::record(
        conn,
        user,
        "supplier",
        supplier_id,
        "closure_added",
        serde_json::json!({
            "closure_id": id,
            "starts_on": input.starts_on,
            "ends_on": input.ends_on,
            "reason": reason,
        }),
    )
    .await?;

    Ok(row)
}

/// Removes a closure range from a supplier and records an audit event.
pub async fn delete_closure(
    conn: &mut PgConnection,
    user: &CurrentUser,
    supplier_id: Uuid,
    closure_id: Uuid,
) -> AppResult<()> {
    let deleted = sqlx::query_scalar::<_, Uuid>(
        "DELETE FROM purchasing.supplier_closures
         WHERE company_id = $1 AND supplier_id = $2 AND id = $3
         RETURNING id",
    )
    .bind(user.company_id)
    .bind(supplier_id)
    .bind(closure_id)
    .fetch_optional(&mut *conn)
    .await?;
    if deleted.is_none() {
        return Err(AppError::NotFound("supplier closure"));
    }

    audit::record(
        conn,
        user,
        "supplier",
        supplier_id,
        "closure_removed",
        serde_json::json!({ "closure_id": closure_id }),
    )
    .await?;

    Ok(())
}

/// A supplier calendar found no working day within [`MAX_CALENDAR_WALK`] days (for example,
/// a supplier closed for longer than two years).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CalendarExhausted;

/// Pure calendar for a supplier: valid order weekdays (1..=7) and inclusive closure ranges.
#[derive(Debug, Clone)]
pub struct SupplierCalendar {
    order_weekdays: Vec<i16>,
    closures: Vec<(NaiveDate, NaiveDate)>,
}

const MAX_CALENDAR_WALK: i64 = 730;

impl SupplierCalendar {
    /// Empty `order_weekdays` defaults to Monday–Friday (`1..=5`).
    pub fn new(order_weekdays: Vec<i16>, closures: Vec<(NaiveDate, NaiveDate)>) -> Self {
        Self {
            order_weekdays: if order_weekdays.is_empty() {
                DEFAULT_ORDER_WEEKDAYS.to_vec()
            } else {
                order_weekdays
            },
            closures,
        }
    }

    /// Whether a closure covers `day`.
    pub fn is_closed(&self, day: NaiveDate) -> bool {
        self.closures
            .iter()
            .any(|(from, to)| *from <= day && day <= *to)
    }

    /// Whether `day` is an open order/working weekday for the supplier.
    pub fn is_working_day(&self, day: NaiveDate) -> bool {
        if self.is_closed(day) {
            return false;
        }
        let weekday = day.weekday().number_from_monday() as i16;
        self.order_weekdays.contains(&weekday)
    }

    /// Snaps `day` backwards to the nearest working day on or before `day`.
    pub fn snap_backward(&self, day: NaiveDate) -> Result<NaiveDate, CalendarExhausted> {
        let mut cur = day;
        for _ in 0..MAX_CALENDAR_WALK {
            if self.is_working_day(cur) {
                return Ok(cur);
            }
            cur = cur.pred_opt().ok_or(CalendarExhausted)?;
        }
        Err(CalendarExhausted)
    }

    /// Snaps `day` forwards to the nearest working day on or after `day`.
    pub fn snap_forward(&self, day: NaiveDate) -> Result<NaiveDate, CalendarExhausted> {
        let mut cur = day;
        for _ in 0..MAX_CALENDAR_WALK {
            if self.is_working_day(cur) {
                return Ok(cur);
            }
            cur = cur.succ_opt().ok_or(CalendarExhausted)?;
        }
        Err(CalendarExhausted)
    }

    /// Computes `(order_date, snapped_need_date)` by snapping `need_date` backwards onto a working
    /// day and subtracting `lead_days` working days.
    pub fn schedule_backward(
        &self,
        need_date: NaiveDate,
        lead_days: i64,
    ) -> Result<(NaiveDate, NaiveDate), CalendarExhausted> {
        let delivery = self.snap_backward(need_date)?;
        let mut cur = delivery;
        let mut left = lead_days.max(0);
        for _ in 0..MAX_CALENDAR_WALK {
            if left == 0 {
                return Ok((cur, delivery));
            }
            cur = cur.pred_opt().ok_or(CalendarExhausted)?;
            if self.is_working_day(cur) {
                left -= 1;
            }
        }
        if left == 0 {
            Ok((cur, delivery))
        } else {
            Err(CalendarExhausted)
        }
    }
}

/// Loads [`SupplierCalendar`]s for the given suppliers, including closures ending on or after
/// `from`. Unknown or foreign supplier ids are absent from the returned map.
pub async fn load_calendars(
    conn: &mut PgConnection,
    company_id: Uuid,
    supplier_ids: &[Uuid],
    from: NaiveDate,
) -> AppResult<std::collections::HashMap<Uuid, SupplierCalendar>> {
    if supplier_ids.is_empty() {
        return Ok(std::collections::HashMap::new());
    }
    let rows: Vec<(Uuid, Vec<i16>)> = sqlx::query_as(
        "SELECT id, order_weekdays FROM purchasing.suppliers
         WHERE company_id = $1 AND id = ANY($2)",
    )
    .bind(company_id)
    .bind(supplier_ids)
    .fetch_all(&mut *conn)
    .await?;
    let found: Vec<Uuid> = rows.iter().map(|(id, _)| *id).collect();
    let closures: Vec<(Uuid, NaiveDate, NaiveDate)> = if found.is_empty() {
        Vec::new()
    } else {
        sqlx::query_as(
            "SELECT supplier_id, starts_on, ends_on
             FROM purchasing.supplier_closures
             WHERE company_id = $1 AND supplier_id = ANY($2) AND ends_on >= $3",
        )
        .bind(company_id)
        .bind(&found)
        .bind(from)
        .fetch_all(conn)
        .await?
    };
    Ok(rows
        .into_iter()
        .map(|(id, weekdays)| {
            let own = closures
                .iter()
                .filter(|(s, ..)| *s == id)
                .map(|(_, f, t)| (*f, *t))
                .collect();
            (id, SupplierCalendar::new(weekdays, own))
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }

    #[test]
    fn supplier_calendar_snaps_and_subtracts_working_days() {
        // 2027-02-01 is Monday.
        let cal = SupplierCalendar::new(vec![1, 2, 3, 4, 5], vec![(d(2027, 2, 4), d(2027, 2, 5))]);
        // Need date Sunday 2027-02-07 -> snaps past Sat 6, closed Fri 5, closed Thu 4 -> Wed 3.
        assert_eq!(cal.snap_backward(d(2027, 2, 7)).unwrap(), d(2027, 2, 3));
        // Forward snap from Thu 4 -> skips Fri 5, Sat 6, Sun 7 -> Mon 8.
        assert_eq!(cal.snap_forward(d(2027, 2, 4)).unwrap(), d(2027, 2, 8));
        // Subtract 2 working days from Wed 3 -> Tue 2, Mon 1.
        assert_eq!(
            cal.schedule_backward(d(2027, 2, 7), 2).unwrap(),
            (d(2027, 2, 1), d(2027, 2, 3))
        );
    }

    #[test]
    fn supplier_calendar_returns_exhausted_when_closed_beyond_walk() {
        let closed =
            SupplierCalendar::new(vec![1, 2, 3, 4, 5], vec![(d(2020, 1, 1), d(2035, 12, 31))]);
        assert_eq!(closed.snap_backward(d(2027, 2, 7)), Err(CalendarExhausted));
        assert_eq!(closed.snap_forward(d(2027, 2, 7)), Err(CalendarExhausted));
        assert_eq!(
            closed.schedule_backward(d(2027, 2, 7), 1),
            Err(CalendarExhausted)
        );
    }

    #[test]
    fn normalize_order_weekdays_validates_and_sorts() {
        assert_eq!(normalize_order_weekdays(&[5, 1, 5]).unwrap(), vec![1, 5]);
        assert!(normalize_order_weekdays(&[]).is_err());
        assert!(normalize_order_weekdays(&[0, 1]).is_err());
        assert!(normalize_order_weekdays(&[8]).is_err());
    }
}
