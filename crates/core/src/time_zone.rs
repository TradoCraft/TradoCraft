//! Where people work: the time zone of a company and, optionally, of a user (ADR 0123). A
//! user without their own zone works in the company's. Other modules read and set it only here.

use sqlx::PgConnection;
use uuid::Uuid;

use crate::{AppError, AppResult};

/// The zone of a company (`Europe/Brussels` until an administrator changes it).
pub async fn company_zone(conn: &mut PgConnection, company_id: Uuid) -> AppResult<String> {
    Ok(
        sqlx::query_scalar("SELECT time_zone FROM core.companies WHERE id = $1")
            .bind(company_id)
            .fetch_one(&mut *conn)
            .await?,
    )
}

/// The user's own zone, `None` when they follow the company's.
pub async fn user_zone(conn: &mut PgConnection, user_id: Uuid) -> AppResult<Option<String>> {
    Ok(
        sqlx::query_scalar("SELECT time_zone FROM core.users WHERE id = $1")
            .bind(user_id)
            .fetch_one(&mut *conn)
            .await?,
    )
}

/// Sets (or, with `None`, clears) the user's own zone. The caller validates the name.
pub async fn set_user_zone(
    conn: &mut PgConnection,
    user_id: Uuid,
    zone: Option<&str>,
) -> AppResult<()> {
    sqlx::query("UPDATE core.users SET time_zone = $2 WHERE id = $1")
        .bind(user_id)
        .bind(zone)
        .execute(&mut *conn)
        .await?;
    Ok(())
}

/// Sets the zone of a company. The caller validates the name.
pub async fn set_company_zone(
    conn: &mut PgConnection,
    company_id: Uuid,
    zone: &str,
) -> AppResult<()> {
    let n = sqlx::query("UPDATE core.companies SET time_zone = $2 WHERE id = $1")
        .bind(company_id)
        .bind(zone)
        .execute(&mut *conn)
        .await?
        .rows_affected();
    if n == 0 {
        return Err(AppError::NotFound("company"));
    }
    Ok(())
}
