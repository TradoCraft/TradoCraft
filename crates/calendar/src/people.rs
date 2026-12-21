//! The people a meeting reaches: their language, zone, rights and calendar preferences.

use chrono_tz::Tz;
use sqlx::{FromRow, PgConnection};
use tradocraft_core::{modules, AppResult, CurrentUser};
use uuid::Uuid;

use crate::tz;

/// Reminder lead time of someone who never opened their settings.
pub const DEFAULT_REMINDER_MINUTES: i32 = 15;

#[derive(Debug, Clone, FromRow)]
pub struct Person {
    pub user_id: Uuid,
    pub company_id: Uuid,
    pub display_name: String,
    pub email: String,
    pub language: String,
    pub time_zone: Option<String>,
    pub company_zone: String,
    pub roles: Vec<String>,
    pub user_disabled: Vec<String>,
    pub company_disabled: Vec<String>,
    pub email_notifications: bool,
    /// Wants an invitation with an iCalendar file instead of the plain notice (ADR 0126).
    pub invite_mails: bool,
    pub reminder_minutes: Option<i32>,
}

impl Person {
    pub fn tz(&self) -> Tz {
        tz::effective(self.time_zone.as_deref(), &self.company_zone)
    }

    /// The person as the rights check sees them, for what they may read.
    pub fn as_user(&self) -> CurrentUser {
        CurrentUser {
            user_id: self.user_id,
            email: self.email.clone(),
            display_name: self.display_name.clone(),
            company_id: self.company_id,
            roles: self.roles.clone(),
            disabled_modules: modules::effective_disabled(
                &self.company_disabled,
                &self.user_disabled,
            ),
            machine: false,
        }
    }
}

pub(crate) const SELECT: &str = "SELECT u.id AS user_id, uc.company_id, u.display_name, u.email,
        coalesce(u.language, c.default_language)::text AS language, u.time_zone,
        c.time_zone AS company_zone, uc.roles, uc.disabled_modules AS user_disabled,
        c.disabled_modules AS company_disabled,
        coalesce(s.email_notifications, true) AS email_notifications,
        coalesce(s.invite_mails, false) AS invite_mails,
        CASE WHEN s.user_id IS NULL THEN 15 ELSE s.reminder_minutes END AS reminder_minutes,
        coalesce(s.activity_reminders, true) AS activity_reminders
    FROM core.users u
    JOIN core.user_companies uc ON uc.user_id = u.id AND uc.active
    JOIN core.companies c ON c.id = uc.company_id
    LEFT JOIN calendar.user_settings s ON s.user_id = u.id AND s.company_id = uc.company_id";

/// [`load`] for mailing about a meeting: the people's rows stay locked (shared) until the
/// transaction ends. The plain notice ([`crate::notify`]) and the invitation with the file
/// ([`crate::invites`]) both read the `invite_mails` setting; a change of settings, which locks
/// the person's row first, lands before both reads or after both, so nobody gets both mails or
/// neither.
///
/// The lock is taken by a statement of its own: a statement that waits for a lock sees the
/// locked row as it is once it gets it, but the rows it joins (the settings) as they were when
/// it started, so the settings are read by the next statement, after the lock.
pub(crate) async fn load_for_mail(
    conn: &mut PgConnection,
    company_id: Uuid,
    ids: &[Uuid],
) -> AppResult<Vec<Person>> {
    sqlx::query(
        "SELECT u.id FROM core.users u
         JOIN core.user_companies uc ON uc.user_id = u.id AND uc.active
         WHERE uc.company_id = $1 AND u.id = ANY($2)
         ORDER BY u.id
         FOR SHARE OF u",
    )
    .bind(company_id)
    .bind(ids)
    .execute(&mut *conn)
    .await?;
    load(conn, company_id, ids).await
}

/// The active, non-service members of the company among `ids`.
pub async fn load(
    conn: &mut PgConnection,
    company_id: Uuid,
    ids: &[Uuid],
) -> AppResult<Vec<Person>> {
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{SELECT} WHERE uc.company_id = $1 AND u.id = ANY($2) AND u.active AND NOT u.is_service
         ORDER BY u.display_name, u.id"
    )))
    .bind(company_id)
    .bind(ids)
    .fetch_all(&mut *conn)
    .await?)
}
