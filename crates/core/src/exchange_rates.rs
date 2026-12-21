//! Exchange rates (ADR 0123): how many units of the company currency one unit of another
//! currency is worth on a date. The rates live in `core.exchange_rates`; the inventory crate
//! owns the screen and import that maintain them, and every module reads them through here.

use chrono::NaiveDate;
use rust_decimal::Decimal;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::{AppError, AppResult};

/// The currency the company keeps its books in.
pub async fn company_currency(conn: &mut PgConnection, company_id: Uuid) -> AppResult<String> {
    Ok(
        sqlx::query_scalar("SELECT currency::text FROM core.companies WHERE id = $1")
            .bind(company_id)
            .fetch_one(conn)
            .await?,
    )
}

/// The rate of `currency` on `date` (in units of the company currency per unit): the latest rate
/// dated on or before it. 1 for the company currency. A missing rate is a 422 that names it.
pub async fn rate_on(
    conn: &mut PgConnection,
    company_id: Uuid,
    currency: &str,
    date: NaiveDate,
) -> AppResult<Decimal> {
    if currency == company_currency(&mut *conn, company_id).await? {
        return Ok(Decimal::ONE);
    }
    let rate: Option<Decimal> = sqlx::query_scalar(
        "SELECT rate FROM core.exchange_rates
         WHERE company_id = $1 AND currency = $2 AND rate_date <= $3
         ORDER BY rate_date DESC LIMIT 1",
    )
    .bind(company_id)
    .bind(currency)
    .bind(date)
    .fetch_optional(conn)
    .await?;
    rate.ok_or_else(|| {
        AppError::Validation(format!(
            "no exchange rate for {currency} on {date}: enter the rate of {currency} for that date first"
        ))
    })
}
