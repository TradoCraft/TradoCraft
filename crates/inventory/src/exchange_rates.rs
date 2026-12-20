//! Exchange rates (ADR 0123): how many units of the company currency one unit of another
//! currency is worth, per date. A rate holds from its date until the next rate of that currency.
//! A receipt at a cost in another currency is converted at the rate of its date
//! ([`crate::costing::rate_on`]); without one it is refused. Rates are entered by hand or
//! imported (entity `exchange_rates`). A move keeps the rate it used, so correcting a rate later
//! does not change what was booked.

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::Json;
use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgConnection, PgPool};
use tradocraft_core::import::{
    self, AuditEvent, Cell, CellValue, Cells, Column, ColumnKind, ExportTable, ImportEntity,
    Importable, Row, Table,
};
use tradocraft_core::{audit, AppError, AppResult, AppState, CurrentUser, Permission};
use utoipa::{IntoParams, ToSchema};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use uuid::Uuid;

use crate::costing::company_currency;

type ErrorBody = tradocraft_core::error::ErrorBody;

#[derive(Debug, Clone, Serialize, FromRow, ToSchema)]
pub struct ExchangeRate {
    pub id: Uuid,
    /// The other currency, such as USD.
    pub currency: String,
    /// The rate holds from this date until the next rate of the currency.
    pub rate_date: NaiveDate,
    /// Units of the company currency for one unit of `currency`.
    #[schema(value_type = String, example = "0.92")]
    pub rate: Decimal,
    /// manual | import
    pub source: String,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ExchangeRateList {
    /// The company currency, which the rates convert to.
    pub company_currency: String,
    pub items: Vec<ExchangeRate>,
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct ExchangeRateParams {
    /// Only this currency.
    pub currency: Option<String>,
    /// Only rates from this date on.
    pub from: Option<NaiveDate>,
    /// Only rates up to this date.
    pub to: Option<NaiveDate>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ExchangeRateInput {
    pub currency: String,
    pub rate_date: NaiveDate,
    #[schema(value_type = String, example = "0.92")]
    pub rate: Decimal,
}

/// Largest rate `numeric(18,8)` holds.
fn max_rate() -> Decimal {
    Decimal::new(9_999_999_999_999_999, 6) // 9999999999.999999
}

fn check_rate(rate: Decimal) -> Result<(), String> {
    if rate <= Decimal::ZERO {
        return Err("the rate must be more than 0".into());
    }
    if rate.normalize().scale() > 8 {
        return Err("the rate has at most 8 decimals".into());
    }
    if rate > max_rate() {
        return Err(format!("the rate must be at most {}", max_rate()));
    }
    Ok(())
}

fn normalize_currency(currency: &str) -> Result<String, String> {
    let c = currency.trim().to_uppercase();
    if c.len() != 3 || !c.chars().all(|ch| ch.is_ascii_uppercase()) {
        return Err("currency must be a three-letter code such as USD".into());
    }
    Ok(c)
}

const SELECT_RATE: &str =
    "SELECT id, currency::text AS currency, rate_date, rate, source, updated_at FROM core.exchange_rates";

/// Rates of the company, newest first.
#[utoipa::path(get, path = "/exchange-rates", tag = "inventory", params(ExchangeRateParams),
    responses((status = 200, body = ExchangeRateList), (status = 403, body = ErrorBody)))]
async fn list_rates(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(p): Query<ExchangeRateParams>,
) -> AppResult<Json<ExchangeRateList>> {
    user.require(Permission::InventoryCost)?;
    let mut conn = state.db.acquire().await?;
    let currency = p
        .currency
        .as_deref()
        .filter(|c| !c.trim().is_empty())
        .map(|c| c.trim().to_uppercase());
    let items = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{SELECT_RATE} WHERE company_id = $1 AND ($2::text IS NULL OR currency = $2)
           AND ($3::date IS NULL OR rate_date >= $3) AND ($4::date IS NULL OR rate_date <= $4)
         ORDER BY rate_date DESC, currency LIMIT 1000"
    )))
    .bind(user.company_id)
    .bind(currency)
    .bind(p.from)
    .bind(p.to)
    .fetch_all(&mut *conn)
    .await?;
    Ok(Json(ExchangeRateList {
        company_currency: company_currency(&mut conn, user.company_id).await?,
        items,
    }))
}

/// Writes the rate of a currency on a date, replacing the rate already there (audited).
async fn put_rate(
    conn: &mut PgConnection,
    user: &CurrentUser,
    id: Uuid,
    currency: &str,
    rate_date: NaiveDate,
    rate: Decimal,
    source: &str,
) -> AppResult<(ExchangeRate, bool)> {
    let old: Option<(Uuid, Decimal)> = sqlx::query_as(
        "SELECT id, rate FROM core.exchange_rates
         WHERE company_id = $1 AND currency = $2 AND rate_date = $3 FOR UPDATE",
    )
    .bind(user.company_id)
    .bind(currency)
    .bind(rate_date)
    .fetch_optional(&mut *conn)
    .await?;
    let id = match old {
        Some((existing, _)) => {
            sqlx::query(
                "UPDATE core.exchange_rates SET rate = $2, source = $3, updated_at = now()
                 WHERE id = $1 AND company_id = $4",
            )
            .bind(existing)
            .bind(rate)
            .bind(source)
            .bind(user.company_id)
            .execute(&mut *conn)
            .await?;
            existing
        }
        None => {
            sqlx::query(
                "INSERT INTO core.exchange_rates (id, company_id, currency, rate_date, rate, source, created_by)
                 VALUES ($1, $2, $3, $4, $5, $6, $7)",
            )
            .bind(id)
            .bind(user.company_id)
            .bind(currency)
            .bind(rate_date)
            .bind(rate)
            .bind(source)
            .bind(user.user_id)
            .execute(&mut *conn)
            .await?;
            id
        }
    };
    audit::record(
        &mut *conn,
        user,
        "exchange_rate",
        id,
        if old.is_some() { "updated" } else { "created" },
        serde_json::json!({
            "currency": currency, "rate_date": rate_date, "rate": rate.to_string(),
            "old_rate": old.map(|o| o.1.to_string()), "source": source,
        }),
    )
    .await?;
    let saved = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{SELECT_RATE} WHERE id = $1 AND company_id = $2"
    )))
    .bind(id)
    .bind(user.company_id)
    .fetch_one(conn)
    .await?;
    Ok((saved, old.is_none()))
}

/// Enters the rate of a currency on a date; a rate already on that date is replaced.
#[utoipa::path(post, path = "/exchange-rates", tag = "inventory", request_body = ExchangeRateInput,
    responses((status = 201, body = ExchangeRate), (status = 200, body = ExchangeRate, description = "The rate on that date was replaced"),
              (status = 403, body = ErrorBody), (status = 422, body = ErrorBody)))]
async fn put_rate_route(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(input): Json<ExchangeRateInput>,
) -> AppResult<(StatusCode, Json<ExchangeRate>)> {
    user.require(Permission::InventoryCost)?;
    user.require(Permission::InventoryAdmin)?;
    let currency = normalize_currency(&input.currency).map_err(AppError::Validation)?;
    check_rate(input.rate).map_err(AppError::Validation)?;
    let mut tx = state.db.begin().await?;
    if currency == company_currency(&mut tx, user.company_id).await? {
        return Err(AppError::Validation(format!(
            "{currency} is the company currency; it needs no rate"
        )));
    }
    let (rate, created) = put_rate(
        &mut tx,
        &user,
        tradocraft_core::new_id(),
        &currency,
        input.rate_date,
        input.rate,
        "manual",
    )
    .await?;
    tx.commit().await?;
    Ok((
        if created {
            StatusCode::CREATED
        } else {
            StatusCode::OK
        },
        Json(rate),
    ))
}

/// Deletes a rate (audited). Moves that used it keep the rate they booked.
#[utoipa::path(delete, path = "/exchange-rates/{id}", tag = "inventory", params(("id" = Uuid, Path)),
    responses((status = 204), (status = 403, body = ErrorBody), (status = 404, body = ErrorBody)))]
async fn delete_rate(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> AppResult<StatusCode> {
    user.require(Permission::InventoryCost)?;
    user.require(Permission::InventoryAdmin)?;
    let mut tx = state.db.begin().await?;
    let gone: Option<(String, NaiveDate, Decimal)> = sqlx::query_as(
        "DELETE FROM core.exchange_rates WHERE id = $1 AND company_id = $2
         RETURNING currency::text, rate_date, rate",
    )
    .bind(id)
    .bind(user.company_id)
    .fetch_optional(&mut *tx)
    .await?;
    let (currency, rate_date, rate) = gone.ok_or(AppError::NotFound("exchange rate"))?;
    audit::record(
        &mut tx,
        &user,
        "exchange_rate",
        id,
        "deleted",
        serde_json::json!({ "currency": currency, "rate_date": rate_date, "rate": rate.to_string() }),
    )
    .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(list_rates, put_rate_route))
        .routes(routes!(delete_rate))
}

// -------------------------------------------------------------------------------------------
// Import
// -------------------------------------------------------------------------------------------

const COLUMNS: [Column; 3] = [
    Column::new("currency", ColumnKind::Code, true),
    Column::new("rate_date", ColumnKind::Date, true),
    Column::new("rate", ColumnKind::Decimal, true),
];

#[derive(Debug, Clone, FromRow)]
pub struct StoredRate {
    id: Uuid,
    rate: Decimal,
}

pub struct RateChange {
    currency: String,
    rate_date: NaiveDate,
    rate: Decimal,
}

fn parse_date(value: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(value, "%Y-%m-%d")
        .ok()
        .filter(|d| d.format("%Y-%m-%d").to_string() == value)
}

fn rate_key(currency: &str, date: NaiveDate) -> String {
    import::composite_key(&[currency, &date.to_string()])
}

/// Exchange rates, keyed by currency and date: a file of daily rates (from a bank or a central
/// bank) adds the new dates and corrects the ones already there.
pub struct ExchangeRates;

impl Importable for ExchangeRates {
    type Stored = StoredRate;
    type Change = RateChange;
    /// The company currency.
    type Context = String;

    const KEY: &'static str = "exchange_rates";
    const AUDIT_ENTITY: &'static str = "exchange_rate";
    const READ: Permission = Permission::InventoryCost;
    const WRITE: Permission = Permission::InventoryAdmin;
    const FILE_STEM: &'static str = "exchange_rates";
    const COLUMNS: &'static [Column] = &COLUMNS;
    const KEY_COLUMN: &'static str = "currency";
    const KEY_COLUMNS: &'static [&'static str] = &["currency", "rate_date"];

    fn normalize_key(key: String) -> String {
        match import::key_parts(&key, 2) {
            Some(parts) => import::composite_key(&[&parts[0].to_uppercase(), &parts[1]]),
            None => key,
        }
    }

    async fn context(conn: &mut PgConnection, user: &CurrentUser, _: &Table) -> AppResult<String> {
        company_currency(conn, user.company_id).await
    }

    async fn load(
        conn: &mut PgConnection,
        user: &CurrentUser,
        keys: &[String],
    ) -> AppResult<Vec<(String, StoredRate)>> {
        let (mut currencies, mut dates) = (Vec::new(), Vec::new());
        for parts in keys.iter().filter_map(|k| import::key_parts(k, 2)) {
            if let Some(d) = parse_date(&parts[1]) {
                currencies.push(parts[0].clone());
                dates.push(d);
            }
        }
        let found: Vec<(Uuid, Decimal, String, NaiveDate)> = sqlx::query_as(
            "SELECT id, rate, currency::text, rate_date FROM core.exchange_rates
             WHERE company_id = $1
               AND (currency::text, rate_date) IN (SELECT * FROM unnest($2::text[], $3::date[]))
             ORDER BY id FOR UPDATE",
        )
        .bind(user.company_id)
        .bind(&currencies)
        .bind(&dates)
        .fetch_all(conn)
        .await?;
        Ok(found
            .into_iter()
            .map(|(id, rate, currency, date)| (rate_key(&currency, date), StoredRate { id, rate }))
            .collect())
    }

    fn stored_id(stored: &StoredRate) -> Uuid {
        stored.id
    }

    async fn plan_row(
        _: &mut PgConnection,
        user: &CurrentUser,
        company_currency: &mut String,
        key: &str,
        _: Option<&StoredRate>,
        _: &Row,
        cells: &mut Cells<'_>,
    ) -> AppResult<RateChange> {
        let parts = import::key_parts(key, 2).unwrap_or_default();
        let (currency, date) = (
            parts.first().cloned().unwrap_or_default(),
            parts.get(1).cloned().unwrap_or_default(),
        );
        if !user.can(Permission::InventoryCost) {
            cells.error(
                None,
                "Importing exchange rates needs the inventory.cost permission.",
            );
        }
        let currency = match normalize_currency(&currency) {
            Ok(c) if c == *company_currency => {
                cells.error(
                    Some("currency"),
                    format!("{c} is the company currency; it needs no rate"),
                );
                c
            }
            Ok(c) => c,
            Err(e) => {
                cells.error(Some("currency"), e);
                currency
            }
        };
        let rate_date = parse_date(&date);
        if rate_date.is_none() {
            cells.error(
                Some("rate_date"),
                format!("{date:?} is not a date written as YYYY-MM-DD"),
            );
        }
        let rate = match cells.decimal("rate") {
            Cell::Value(r) => {
                if let Err(e) = check_rate(r) {
                    cells.error(Some("rate"), e);
                }
                r
            }
            Cell::Blank | Cell::Absent => {
                cells.error(Some("rate"), "rate is required");
                Decimal::ZERO
            }
        };
        Ok(RateChange {
            currency,
            rate_date: rate_date.unwrap_or_default(),
            rate,
        })
    }

    fn unchanged(stored: &StoredRate, change: &RateChange) -> bool {
        stored.rate == change.rate
    }

    async fn create(
        conn: &mut PgConnection,
        user: &CurrentUser,
        id: Uuid,
        change: &RateChange,
    ) -> AppResult<()> {
        sqlx::query(
            "INSERT INTO core.exchange_rates (id, company_id, currency, rate_date, rate, source, created_by)
             VALUES ($1, $2, $3, $4, $5, 'import', $6)",
        )
        .bind(id)
        .bind(user.company_id)
        .bind(&change.currency)
        .bind(change.rate_date)
        .bind(change.rate)
        .bind(user.user_id)
        .execute(conn)
        .await?;
        Ok(())
    }

    async fn update(
        conn: &mut PgConnection,
        user: &CurrentUser,
        id: Uuid,
        change: &RateChange,
    ) -> AppResult<()> {
        sqlx::query(
            "UPDATE core.exchange_rates SET rate = $2, source = 'import', updated_at = now()
             WHERE id = $1 AND company_id = $3",
        )
        .bind(id)
        .bind(change.rate)
        .bind(user.company_id)
        .execute(conn)
        .await?;
        Ok(())
    }

    fn audit_event(id: Uuid, _: &str, change: &RateChange, created: bool) -> AuditEvent {
        AuditEvent {
            entity: Self::AUDIT_ENTITY,
            id,
            action: if created { "created" } else { "updated" },
            data: [
                ("currency".into(), change.currency.clone().into()),
                ("rate_date".into(), change.rate_date.to_string().into()),
                ("rate".into(), change.rate.to_string().into()),
                ("source".into(), "import".into()),
            ]
            .into_iter()
            .collect(),
        }
    }

    async fn export(pool: &PgPool, user: &CurrentUser) -> AppResult<ExportTable> {
        let rows: Vec<(String, NaiveDate, Decimal)> = sqlx::query_as(
            "SELECT currency::text, rate_date, rate FROM core.exchange_rates
             WHERE company_id = $1 ORDER BY currency, rate_date",
        )
        .bind(user.company_id)
        .fetch_all(pool)
        .await?;
        Ok(ExportTable::fixed::<Self>(
            rows.into_iter()
                .map(|(currency, date, rate)| {
                    vec![
                        CellValue::text(currency),
                        CellValue::Date(date),
                        CellValue::Number(rate.normalize()),
                    ]
                })
                .collect(),
        ))
    }
}

/// The exchange rates' handle for the import registry.
pub fn exchange_rates_import() -> ImportEntity {
    ImportEntity::of::<ExchangeRates>()
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    #[test]
    fn rates_are_positive_with_at_most_eight_decimals() {
        assert!(check_rate(dec!(0.92)).is_ok());
        assert!(check_rate(dec!(1.12345678)).is_ok());
        assert!(check_rate(dec!(0)).is_err());
        assert!(check_rate(dec!(-1)).is_err());
        assert!(check_rate(dec!(1.123456789)).is_err());
        assert!(check_rate(dec!(10000000000)).is_err());
    }

    #[test]
    fn currencies_are_three_letters() {
        assert_eq!(normalize_currency(" usd ").unwrap(), "USD");
        assert!(normalize_currency("US").is_err());
        assert!(normalize_currency("U5D").is_err());
    }

    #[test]
    fn keys_are_upper_case_currency_and_date() {
        let k = ExchangeRates::normalize_key(import::composite_key(&["usd", "2027-01-04"]));
        assert_eq!(import::key_parts(&k, 2).unwrap(), ["USD", "2027-01-04"]);
    }
}
