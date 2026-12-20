//! System e-mail that is not part of a ticket (e.g. portal login links). Rows are queued in the
//! same transaction as the business operation and sent by the worker.

use sqlx::PgConnection;
use uuid::Uuid;

use crate::{AppResult, BlobStore};

/// Queues a plain-text e-mail from the company's address.
pub async fn enqueue(
    conn: &mut PgConnection,
    company_id: Uuid,
    to_address: &str,
    subject: &str,
    body: &str,
) -> Result<(), sqlx::Error> {
    enqueue_text(conn, company_id, to_address, subject, body, false).await
}

/// Queues a helpdesk notice or rule-generated e-mail with automatic-response suppression.
pub async fn enqueue_automatic(
    conn: &mut PgConnection,
    company_id: Uuid,
    to_address: &str,
    subject: &str,
    body: &str,
) -> Result<(), sqlx::Error> {
    enqueue_text(conn, company_id, to_address, subject, body, true).await
}

async fn enqueue_text(
    conn: &mut PgConnection,
    company_id: Uuid,
    to_address: &str,
    subject: &str,
    body: &str,
    auto_generated: bool,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO core.mail_outbox (id, company_id, to_address, subject, body, auto_generated)
         VALUES ($1, $2, $3, $4, $5, $6)",
    )
    .bind(crate::new_id())
    .bind(company_id)
    .bind(to_address)
    .bind(subject)
    .bind(body)
    .bind(auto_generated)
    .execute(conn)
    .await?;
    Ok(())
}

/// The iTIP method of a calendar invitation (RFC 5546).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CalendarMethod {
    Request,
    Cancel,
}

impl CalendarMethod {
    pub fn as_str(self) -> &'static str {
        match self {
            CalendarMethod::Request => "REQUEST",
            CalendarMethod::Cancel => "CANCEL",
        }
    }
}

/// Queues a meeting invitation or cancellation: the text, and the iCalendar file `ics` that the
/// mailer sends both inline (`text/calendar; method=...`, which calendar programs act on) and as
/// `invite.ics`.
pub async fn enqueue_invite(
    conn: &mut PgConnection,
    company_id: Uuid,
    to_address: &str,
    subject: &str,
    body: &str,
    method: CalendarMethod,
    ics: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO core.mail_outbox (id, company_id, to_address, subject, body, calendar_part,
                                       calendar_method)
         VALUES ($1, $2, $3, $4, $5, $6, $7)",
    )
    .bind(crate::new_id())
    .bind(company_id)
    .bind(to_address)
    .bind(subject)
    .bind(body)
    .bind(ics)
    .bind(method.as_str())
    .execute(conn)
    .await?;
    Ok(())
}

/// The address system mail of the company leaves from: its default helpdesk mailbox when it has
/// an active one, else the company's own address (the mailer's rule). Invitations name it as
/// the organizer's address so that answers come back to an inbox the system reads.
pub async fn system_sender(
    conn: &mut PgConnection,
    company_id: Uuid,
) -> Result<Option<String>, sqlx::Error> {
    let address: Option<String> = sqlx::query_scalar(
        "SELECT coalesce(
                    (SELECT d.address FROM helpdesk.mailboxes d
                      WHERE d.company_id = c.id AND d.is_default AND d.active LIMIT 1),
                    c.email)
         FROM core.companies c WHERE c.id = $1",
    )
    .bind(company_id)
    .fetch_optional(conn)
    .await?
    .flatten();
    Ok(address.filter(|a| a.contains('@')))
}

/// Queues a plain-text e-mail with one attachment (e.g. a PDF document).
pub async fn enqueue_with_attachment(
    conn: &mut PgConnection,
    blobs: &BlobStore,
    company_id: Uuid,
    to_address: &str,
    subject: &str,
    body: &str,
    attachment: Attachment<'_>,
) -> AppResult<()> {
    crate::blob_store::lock_pending_reference(&mut *conn).await?;
    let storage_key = blobs.put(attachment.data).await?;
    let res = sqlx::query(
        "INSERT INTO core.mail_outbox (id, company_id, to_address, subject, body,
                                       attachment_name, attachment_type, attachment_storage_key)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
    )
    .bind(crate::new_id())
    .bind(company_id)
    .bind(to_address)
    .bind(subject)
    .bind(body)
    .bind(attachment.filename)
    .bind(attachment.content_type)
    .bind(&storage_key)
    .execute(conn)
    .await;
    if let Err(e) = res {
        let _ = blobs.delete(&storage_key).await;
        return Err(e.into());
    }
    Ok(())
}

/// A file sent along with a system e-mail.
pub struct Attachment<'a> {
    pub filename: &'a str,
    pub content_type: &'a str,
    pub data: &'a [u8],
}
