//! The database role the customer-facing server signs in with (ADR 0050).
//!
//! `apps/portal-api` should not connect as the owner of the database: a flaw in a customer-facing
//! route would then reach staff data. Operators create a login role for it and point
//! `PORTAL_DATABASE_URL` at that role; the staff API grants the role what the portal needs, after
//! every migration run, so a table added by a migration is covered as soon as the portal uses it.

use sqlx::PgPool;

/// The role the grants go to unless `PORTAL_DB_ROLE` names another.
pub const DEFAULT_ROLE: &str = "tradocraft_portal";

const GRANTS_SQL: &str = include_str!("../sql/portal_grants.sql");

/// What [`apply_if_present`] did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Granted,
    /// No role by that name exists: the portal connects some other way.
    NoSuchRole,
}

/// Whether `name` can be used as a role name without quoting surprises.
pub fn valid_role_name(name: &str) -> bool {
    let mut chars = name.chars();
    matches!(chars.next(), Some(c) if c.is_ascii_lowercase() || c == '_')
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
        && name.len() <= 63
}

/// The grants file for `role`, ready to run.
pub fn grants_sql(role: &str) -> anyhow::Result<String> {
    anyhow::ensure!(
        valid_role_name(role),
        "portal database role {role:?} must be lowercase letters, digits and underscores"
    );
    Ok(GRANTS_SQL.replace("{role}", &format!("\"{role}\"")))
}

/// Give `role` exactly the rights the portal needs, taking away any others, if the role exists.
///
/// Several staff API instances may start at once, so the work runs under a lock in one
/// transaction.
pub async fn apply_if_present(db: &PgPool, role: &str) -> anyhow::Result<Outcome> {
    let sql = grants_sql(role)?;
    let mut tx = db.begin().await?;
    sqlx::query("SELECT pg_advisory_xact_lock(hashtext('tradocraft.portal_role'))")
        .execute(&mut *tx)
        .await?;
    let exists: bool =
        sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = $1)")
            .bind(role)
            .fetch_one(&mut *tx)
            .await?;
    if !exists {
        return Ok(Outcome::NoSuchRole);
    }
    // The role name was checked by `grants_sql`: only lowercase letters, digits and underscores.
    sqlx::raw_sql(sqlx::AssertSqlSafe(sql))
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(Outcome::Granted)
}

/// What the role a portal server signed in with may do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Rights {
    /// A superuser or the owner of the tables: everything, staff data included.
    Full,
    /// The grants are in place.
    Granted,
    /// A restricted role that was not granted anything (yet).
    Missing { role: String },
}

/// Check the role of the connection, so the portal server can refuse to start without rights
/// and warn when it runs with all of them.
pub async fn rights_of_current_role(db: &PgPool) -> anyhow::Result<Rights> {
    let (role, full, granted): (String, bool, bool) = sqlx::query_as(
        // Found by name in the catalog: `to_regclass` fails for a role without USAGE on the
        // schema, which is exactly the role this check must explain.
        "SELECT current_user::text,
                r.rolsuper OR coalesce(pg_has_role(current_user, c.relowner, 'USAGE'), false),
                c.oid IS NOT NULL AND has_schema_privilege(c.relnamespace, 'USAGE')
                    AND has_table_privilege(c.oid, 'INSERT')
         FROM pg_roles r
         LEFT JOIN (pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace)
                ON n.nspname = 'portal' AND c.relname = 'sessions'
         WHERE r.rolname = current_user",
    )
    .fetch_one(db)
    .await?;
    Ok(if full {
        Rights::Full
    } else if granted {
        Rights::Granted
    } else {
        Rights::Missing { role }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_plain_role_names_are_accepted() {
        assert!(valid_role_name("tradocraft_portal"));
        assert!(valid_role_name("portal2"));
        assert!(!valid_role_name(""));
        assert!(!valid_role_name("2portal"));
        assert!(!valid_role_name("Portal"));
        assert!(!valid_role_name("portal\"; DROP ROLE x; --"));
        assert!(!valid_role_name(&"a".repeat(64)));
        assert!(grants_sql("bad name").is_err());
        let sql = grants_sql("tradocraft_portal").unwrap();
        assert!(sql.contains("TO \"tradocraft_portal\""));
        assert!(!sql.contains("{role}"));
    }
}
