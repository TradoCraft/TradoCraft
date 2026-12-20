//! What the shared calendar and the reminder pass read from the activities (ADR 0124): the open
//! activities of some people, by due date. Only this module reads the activity table.

use chrono::NaiveDate;
use sqlx::{FromRow, PgConnection};
use uuid::Uuid;

use tradocraft_core::AppResult;

/// An open (not done) activity.
#[derive(Debug, Clone, FromRow)]
pub struct OpenActivity {
    pub id: Uuid,
    pub company_id: Uuid,
    /// `customer`, `quotation`, `order` or `opportunity`: see [`crate::RecordKind::parse`].
    pub record_kind: String,
    pub record_id: Uuid,
    /// `todo`, `call`, `email` or `meeting`.
    pub kind: String,
    pub summary: String,
    pub assignee_id: Uuid,
    pub due_date: NaiveDate,
}

/// The most rows [`open_activities`] returns (see its `LIMIT`).
pub const OPEN_ACTIVITIES_LIMIT: usize = 2000;

/// The open activities of `assignees` in `company_id` due from `from` (`None`: no lower bound,
/// i.e. overdue ones too) up to and including `to`. The caller checks the read permission of the
/// record kinds. At most 2000 rows, oldest due date first.
pub async fn open_activities(
    conn: &mut PgConnection,
    company_id: Uuid,
    assignees: &[Uuid],
    from: Option<NaiveDate>,
    to: NaiveDate,
) -> AppResult<Vec<OpenActivity>> {
    Ok(sqlx::query_as(
        "SELECT id, company_id, record_kind, record_id, kind, summary, assignee_id, due_date
         FROM chatter.activities
         WHERE company_id = $1 AND assignee_id = ANY($2) AND done_at IS NULL
           AND ($3::date IS NULL OR due_date >= $3) AND due_date <= $4
         ORDER BY due_date, id LIMIT 2000",
    )
    .bind(company_id)
    .bind(assignees)
    .bind(from)
    .bind(to)
    .fetch_all(&mut *conn)
    .await?)
}

/// Marks the open activities of `assignee` on records of `record_kinds` that are due on or
/// before `to` and were not reminded yet as reminded, and returns them: the reminder pass mails
/// each one once. Changing an activity's due date or assignee clears the mark. Activities on
/// other kinds of record (the ones the assignee may not read) stay unmarked and never take a
/// place in the batch. At most 2000 rows per call, the rest follow in the next pass.
pub async fn claim_activities_to_remind(
    conn: &mut PgConnection,
    company_id: Uuid,
    assignee: Uuid,
    record_kinds: &[&str],
    to: NaiveDate,
) -> AppResult<Vec<OpenActivity>> {
    Ok(sqlx::query_as(
        "UPDATE chatter.activities SET reminded_at = now()
         WHERE id IN (SELECT id FROM chatter.activities
                      WHERE company_id = $1 AND assignee_id = $2 AND done_at IS NULL
                        AND reminded_at IS NULL AND due_date <= $3
                        AND record_kind = ANY($4)
                      ORDER BY due_date, id LIMIT 2000 FOR UPDATE SKIP LOCKED)
         RETURNING id, company_id, record_kind, record_id, kind, summary, assignee_id, due_date",
    )
    .bind(company_id)
    .bind(assignee)
    .bind(to)
    .bind(record_kinds)
    .fetch_all(&mut *conn)
    .await?)
}
