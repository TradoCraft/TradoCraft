//! Turning an incoming e-mail into a ticket article.
//!
//! Threading (like Zammad): a reply is attached to its ticket through the In-Reply-To /
//! References headers, or through the `[Ticket#T2026-00012]` tag in the subject when the sender
//! already takes part in that ticket. Anything else
//! opens a new ticket. The sender is matched to a person (contact) by e-mail address, which also
//! gives the customer and the language to answer in; failing that to a customer by e-mail
//! address, then by company domain; quotation numbers in the text are linked; the language and a category are suggested.
//!
//! An answer to a meeting invitation (a `text/calendar` part with `METHOD:REPLY`, ADR 0126) is
//! not a ticket: it goes to the calendar's handler, registered with
//! [`set_calendar_reply_handler`] (the calendar module depends on this one, not the other way).

use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, OnceLock};

use chrono::Datelike;
use sqlx::{FromRow, PgConnection, PgPool};
use uuid::Uuid;

use crate::classify::{
    find_quotation_numbers, find_ticket_numbers, strip_quoted, suggest_category,
};
use crate::email::{parse, InboundEmail};
use crate::language::detect_language;

#[derive(Debug, Clone)]
pub struct IngestResult {
    pub ticket_id: Uuid,
    pub ticket_number: String,
    pub article_id: Uuid,
    pub new_ticket: bool,
    /// The message was already stored (same Message-ID); nothing changed.
    pub duplicate: bool,
}

/// What became of an incoming e-mail.
#[derive(Debug, Clone)]
pub enum Ingested {
    /// A new ticket or an article on an existing one.
    Ticket(IngestResult),
    /// An answer to a meeting invitation, handed to the calendar; no ticket.
    CalendarReply(CalendarReplyOutcome),
}

impl Ingested {
    /// The ticket, when the mail became one.
    pub fn ticket(self) -> Option<IngestResult> {
        match self {
            Ingested::Ticket(t) => Some(t),
            Ingested::CalendarReply(_) => None,
        }
    }
}

/// What the calendar did with an answer to an invitation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CalendarReplyOutcome {
    /// The attendee's answer was recorded.
    Recorded,
    /// The meeting (UID) is not known in the company.
    UnknownMeeting,
    /// Known meeting, but nothing was changed; the reason is for the log.
    Ignored(String),
}

pub type CalendarReplyFuture<'a> =
    Pin<Box<dyn Future<Output = anyhow::Result<CalendarReplyOutcome>> + Send + 'a>>;

/// Records answers to invitations. `ics` is the calendar text, `from` the sender's address
/// (lower case); runs in the ingest's transaction.
pub trait CalendarReplyHandler: Send + Sync {
    fn apply<'a>(
        &'a self,
        conn: &'a mut PgConnection,
        company_id: Uuid,
        from: &'a str,
        ics: &'a str,
    ) -> CalendarReplyFuture<'a>;
}

static CALENDAR_REPLIES: OnceLock<Arc<dyn CalendarReplyHandler>> = OnceLock::new();

/// Registers the handler for answers to invitations (once per process; later calls are
/// ignored). Without one, such a mail becomes a ticket like any other.
pub fn set_calendar_reply_handler(handler: Arc<dyn CalendarReplyHandler>) {
    let _ = CALENDAR_REPLIES.set(handler);
}

/// Free mail providers: a shared domain says nothing about which customer wrote.
const PUBLIC_DOMAINS: [&str; 14] = [
    "gmail.com",
    "googlemail.com",
    "outlook.com",
    "hotmail.com",
    "live.com",
    "yahoo.com",
    "icloud.com",
    "telenet.be",
    "skynet.be",
    "proximus.be",
    "gmx.de",
    "web.de",
    "orange.fr",
    "free.fr",
];

#[derive(FromRow)]
struct CustomerMatch {
    id: Uuid,
    language: String,
}

async fn match_customer(
    conn: &mut PgConnection,
    from: &str,
) -> anyhow::Result<Option<CustomerMatch>> {
    let exact: Option<CustomerMatch> = sqlx::query_as(
        "SELECT id, language::text AS language FROM crm.customers WHERE lower(email) = $1 AND active LIMIT 1",
    )
    .bind(from)
    .fetch_optional(&mut *conn)
    .await?;
    if exact.is_some() {
        return Ok(exact);
    }
    let Some(domain) = from.rsplit_once('@').map(|(_, d)| d.to_string()) else {
        return Ok(None);
    };
    if PUBLIC_DOMAINS.contains(&domain.as_str()) {
        return Ok(None);
    }
    let by_domain: Vec<CustomerMatch> = sqlx::query_as(
        "SELECT id, language::text AS language FROM crm.customers WHERE right(lower(email), length($1) + 1) = '@' || $1 AND active LIMIT 2",
    )
    .bind(&domain)
    .fetch_all(&mut *conn)
    .await?;
    // Only an unambiguous domain match counts.
    Ok(if by_domain.len() == 1 {
        by_domain.into_iter().next()
    } else {
        None
    })
}

#[derive(FromRow)]
struct TicketRef {
    id: Uuid,
    number: String,
    /// The address the ticket is with: only a reply from it may fill in the customer.
    contact_email: String,
}

async fn find_ticket(
    conn: &mut PgConnection,
    company_id: Uuid,
    mail: &InboundEmail,
    customer_id: Option<Uuid>,
) -> anyhow::Result<Option<TicketRef>> {
    if !mail.references.is_empty() {
        let t: Option<TicketRef> = sqlx::query_as(
            "SELECT t.id, t.number, t.contact_email FROM helpdesk.articles a JOIN helpdesk.tickets t ON t.id = a.ticket_id
             WHERE t.company_id = $1 AND a.message_id = ANY($2)
             ORDER BY a.created_at DESC LIMIT 1",
        )
        .bind(company_id)
        .bind(&mail.references)
        .fetch_optional(&mut *conn)
        .await?;
        if t.is_some() {
            return Ok(t);
        }
    }
    let numbers = find_ticket_numbers(&mail.subject);
    if numbers.is_empty() {
        return Ok(None);
    }
    // Every company that uses this program has the same ticket numbers, and anyone can guess one.
    // So the tag only counts from someone who has to do with the ticket: its contact, its
    // customer, an earlier sender or recipient, or a colleague. The customer reads the messages
    // of their ticket in the portal, so a mail of somebody else must not end up there.
    // A merged ticket's number leads to the ticket it was merged into.
    Ok(sqlx::query_as(
        "SELECT t2.id, t2.number, t2.contact_email FROM helpdesk.tickets t
         JOIN helpdesk.tickets t2 ON t2.id = coalesce(t.merged_into_id, t.id)
         WHERE t.company_id = $1 AND t.number = ANY($2)
           AND (lower(btrim(t2.contact_email)) = $3
                OR t2.customer_id = $4
                OR EXISTS (SELECT 1 FROM helpdesk.articles a
                           WHERE a.ticket_id = t2.id
                             AND (lower(a.from_address) = $3
                                  OR $3 = ANY(lower(a.to_addresses::text)::text[])
                                  OR $3 = ANY(lower(a.cc_addresses::text)::text[])))
                OR EXISTS (SELECT 1 FROM core.users u
                           JOIN core.user_companies uc ON uc.user_id = u.id
                           WHERE lower(u.email) = $3 AND u.active
                             AND uc.company_id = $1 AND uc.active))
         ORDER BY array_position($2, t.number) LIMIT 1",
    )
    .bind(company_id)
    .bind(numbers)
    .bind(&mail.from_address)
    .bind(customer_id)
    .fetch_optional(&mut *conn)
    .await?)
}

#[derive(FromRow)]
struct QuoteMatch {
    id: Uuid,
    created_by: Uuid,
}

/// The latest revision of the first quotation number mentioned (of this customer, if known).
async fn find_quotation(
    conn: &mut PgConnection,
    company_id: Uuid,
    customer_id: Option<Uuid>,
    numbers: &[String],
) -> anyhow::Result<Option<QuoteMatch>> {
    for n in numbers {
        let q: Option<QuoteMatch> = sqlx::query_as(
            "SELECT id, created_by FROM sales.quotations
             WHERE company_id = $1 AND number = $2 AND ($3::uuid IS NULL OR customer_id = $3)
             ORDER BY revision DESC LIMIT 1",
        )
        .bind(company_id)
        .bind(n)
        .bind(customer_id)
        .fetch_optional(&mut *conn)
        .await?;
        if q.is_some() {
            return Ok(q);
        }
    }
    Ok(None)
}

/// The helpdesk mailbox an e-mail was fetched from (ADR 0054).
#[derive(Debug, Clone, Copy)]
pub struct Source {
    pub mailbox_id: Uuid,
    /// New tickets from this mailbox start in this team.
    pub team_id: Option<Uuid>,
}

/// Ingests an e-mail that did not come from a helpdesk mailbox: the worker's single mailbox
/// from the `IMAP_*` variables.
pub async fn ingest(
    db: &PgPool,
    blobs: &tradocraft_core::BlobStore,
    company_id: Uuid,
    raw: &[u8],
) -> anyhow::Result<Ingested> {
    ingest_from(db, blobs, company_id, raw, None).await
}

/// Ingests an e-mail file someone uploaded ("import e-mail"). It becomes a ticket like any
/// mail, but an answer to a meeting invitation in it is not recorded: anyone who may import
/// can write such a file, with any sender and any check results in its headers. Answers count
/// only from mail the worker fetched from the mail server.
pub async fn import_file(
    db: &PgPool,
    blobs: &tradocraft_core::BlobStore,
    company_id: Uuid,
    raw: &[u8],
) -> anyhow::Result<Ingested> {
    let mail = parse(raw).ok_or_else(|| anyhow::anyhow!("not a valid e-mail message"))?;
    if mail.calendar_reply().is_some() && CALENDAR_REPLIES.get().is_some() {
        tracing::info!("answer to a meeting invitation in an imported file not recorded");
        return Ok(Ingested::CalendarReply(CalendarReplyOutcome::Ignored(
            "answers to invitations are only taken from mail fetched from the mail server".into(),
        )));
    }
    let tx = db.begin().await?;
    ingest_ticket(tx, blobs, company_id, raw, None, mail)
        .await
        .map(Ingested::Ticket)
}

/// Turns a raw e-mail into a new ticket or an article on an existing one, or hands an answer to
/// a meeting invitation to the calendar. With a `source`, a new ticket remembers the mailbox
/// (replies leave through it) and starts in the mailbox's team.
pub async fn ingest_from(
    db: &PgPool,
    blobs: &tradocraft_core::BlobStore,
    company_id: Uuid,
    raw: &[u8],
    source: Option<Source>,
) -> anyhow::Result<Ingested> {
    let mail = parse(raw).ok_or_else(|| anyhow::anyhow!("not a valid e-mail message"))?;
    let mut tx = db.begin().await?;

    if let (Some(ics), Some(handler)) = (mail.calendar_reply(), CALENDAR_REPLIES.get()) {
        // An answer counts only from the attendee's own address; one whose sender the
        // receiving server could not confirm is not taken (and makes no ticket either).
        if mail.sender_failed_check {
            tracing::warn!("calendar answer from an address that failed the mail checks ignored");
            return Ok(Ingested::CalendarReply(CalendarReplyOutcome::Ignored(
                "the sender's address failed the mail server's checks".into(),
            )));
        }
        let outcome = handler
            .apply(&mut tx, company_id, &mail.from_address, ics)
            .await?;
        tx.commit().await?;
        return Ok(Ingested::CalendarReply(outcome));
    }
    ingest_ticket(tx, blobs, company_id, raw, source, mail)
        .await
        .map(Ingested::Ticket)
}

async fn ingest_ticket(
    mut tx: sqlx::Transaction<'_, sqlx::Postgres>,
    blobs: &tradocraft_core::BlobStore,
    company_id: Uuid,
    raw: &[u8],
    source: Option<Source>,
    mail: InboundEmail,
) -> anyhow::Result<IngestResult> {
    if let Some(mid) = &mail.message_id {
        let existing: Option<(Uuid, Uuid, String)> = sqlx::query_as(
            "SELECT a.id, t.id, t.number FROM helpdesk.articles a JOIN helpdesk.tickets t ON t.id = a.ticket_id
             WHERE a.message_id = $1 AND t.company_id = $2",
        )
        .bind(mid)
        .bind(company_id)
        .fetch_optional(&mut *tx)
        .await?;
        if let Some((article_id, ticket_id, ticket_number)) = existing {
            return Ok(IngestResult {
                ticket_id,
                ticket_number,
                article_id,
                new_ticket: false,
                duplicate: true,
            });
        }
    }

    let new_text = strip_quoted(&mail.body);
    let body = if new_text.trim().is_empty() {
        mail.body.clone()
    } else {
        new_text
    };
    let contact = tradocraft_crm::contacts::find_by_email(&mut tx, &mail.from_address)
        .await
        .map_err(|e| anyhow::anyhow!("contact lookup failed: {e}"))?;
    let customer = match &contact {
        Some(c) => Some(CustomerMatch {
            id: c.customer_id,
            // The person's own language wins over the customer's.
            language: c.effective_language.clone(),
        }),
        None => match_customer(&mut tx, &mail.from_address).await?,
    };
    let quotation_numbers = find_quotation_numbers(&format!("{}\n{}", mail.subject, body));
    let quotation = find_quotation(
        &mut tx,
        company_id,
        customer.as_ref().map(|c| c.id),
        &quotation_numbers,
    )
    .await?;
    let suggestion = suggest_category(&mail.subject, &body, quotation.is_some());
    // A stranger can guess a quotation number: it only routes their mail to the salesperson. A
    // link would let a reply template fill in the prices of another customer.
    let quotation_id = quotation
        .as_ref()
        .filter(|_| customer.is_some())
        .map(|q| q.id);
    let detected = detect_language(&body);

    let existing = find_ticket(&mut tx, company_id, &mail, customer.as_ref().map(|c| c.id)).await?;
    let new_ticket = existing.is_none();
    let (ticket_id, ticket_number) = match existing {
        Some(t) => {
            crate::checklists::lock_ticket(&mut tx, company_id, t.id).await?;
            // Others than the ticket's contact can reply onto it (ADR 0013), so only a reply
            // from the ticket's own address may fill in its customer, contact or quotation:
            // another sender would otherwise claim the ticket and see its history in the portal.
            let own_sender = t
                .contact_email
                .trim()
                .eq_ignore_ascii_case(&mail.from_address);
            let (quotation, customer, contact) = if own_sender {
                (
                    quotation_id,
                    customer.as_ref().map(|c| c.id),
                    contact.as_ref().map(|c| c.id),
                )
            } else {
                (None, None, None)
            };
            let before = crate::collab::ticket_status(&mut tx, company_id, t.id).await?;
            // A customer reply reopens the ticket, but an out-of-office answer to the closing
            // e-mail does not; links found now are added if still empty.
            sqlx::query(
                "UPDATE helpdesk.tickets SET
                    status = CASE WHEN status = 'pending_customer' OR (status = 'closed' AND NOT $7) THEN 'open' ELSE status END,
                    closed_at = CASE WHEN $7 THEN closed_at END,
                    quotation_id = coalesce(quotation_id, $2),
                    customer_id = coalesce(customer_id, $3),
                    contact_id = coalesce(contact_id, $5),
                    mailbox_id = coalesce(mailbox_id, $6),
                    suggested_category = $4,
                    updated_at = now()
                 WHERE id = $1",
            )
            .bind(t.id)
            .bind(quotation)
            .bind(customer)
            .bind(suggestion)
            .bind(contact)
            .bind(source.map(|s| s.mailbox_id))
            .bind(mail.auto_submitted)
            .execute(&mut *tx)
            .await?;
            crate::collab::record_status_change(&mut tx, company_id, t.id, None, &before).await?;
            crate::sla::sync(&mut tx, t.id).await?;
            if !mail.auto_submitted {
                crate::collab::notify_watchers(
                    &mut tx,
                    company_id,
                    t.id,
                    None,
                    &[],
                    crate::collab::Change::CustomerReply,
                )
                .await?;
            }
            (t.id, t.number)
        }
        None => {
            let default_language: String = sqlx::query_scalar(
                "SELECT default_language::text FROM core.companies WHERE id = $1",
            )
            .bind(company_id)
            .fetch_one(&mut *tx)
            .await?;
            let language = customer
                .as_ref()
                .map(|c| c.language.clone())
                .or(detected.map(str::to_string))
                .unwrap_or(default_language);
            let language_source = if customer.is_none() && detected.is_some() {
                "detected"
            } else {
                "record"
            };
            let year = chrono::Utc::now().year();
            let n = tradocraft_core::numbering::next_number(&mut tx, company_id, "ticket", year)
                .await?;
            let number = format!("T{year}-{n:05}");
            let id = tradocraft_core::new_id();
            // A reply about a quotation goes to the salesperson who made it, if they still work
            // here.
            let salesperson: Option<Uuid> = sqlx::query_scalar(
                "SELECT u.id FROM core.users u JOIN core.user_companies uc ON uc.user_id = u.id
                 WHERE u.id = $1 AND uc.company_id = $2 AND uc.active AND u.active",
            )
            .bind(quotation.as_ref().map(|q| q.created_by))
            .bind(company_id)
            .fetch_optional(&mut *tx)
            .await?;
            sqlx::query(
                "INSERT INTO helpdesk.tickets (id, company_id, number, subject, category, suggested_category, language,
                                               customer_id, contact_name, contact_email, owner_user_id, quotation_id, contact_id, channel,
                                               mailbox_id, team_id, language_source)
                 VALUES ($1, $2, $3, $4, $5, $5, $6, $7, $8, $9, $10, $11, $12, 'email', $13,
                         (SELECT id FROM helpdesk.teams WHERE id = $14 AND company_id = $2 AND active), $15)",
            )
            .bind(id)
            .bind(company_id)
            .bind(&number)
            .bind(if mail.subject.is_empty() { "(no subject)" } else { mail.subject.as_str() })
            .bind(suggestion)
            .bind(&language)
            .bind(customer.as_ref().map(|c| c.id))
            .bind(
                contact
                    .as_ref()
                    .map(|c| c.full_name.as_str())
                    .unwrap_or(&mail.from_name),
            )
            .bind(&mail.from_address)
            .bind(salesperson)
            .bind(quotation_id)
            .bind(contact.as_ref().map(|c| c.id))
            .bind(source.map(|s| s.mailbox_id))
            .bind(source.and_then(|s| s.team_id))
            .bind(language_source)
            .execute(&mut *tx)
            .await?;
            crate::teams::assign_default_team(&mut tx, company_id, id).await?;
            crate::collab::record_event(
                &mut tx,
                company_id,
                id,
                "created",
                None,
                Default::default(),
            )
            .await?;
            if let Some(owner) = salesperson {
                crate::collab::add_watcher(&mut tx, company_id, id, owner).await?;
            }
            crate::sla::sync(&mut tx, id).await?;
            (id, number)
        }
    };

    // Coordinate pending raw-message and attachment references with the orphan sweep.
    sqlx::query("SELECT pg_advisory_xact_lock_shared(743902104)")
        .execute(&mut *tx)
        .await?;
    let raw_key = blobs.put(raw).await?;
    let article_id = tradocraft_core::new_id();
    let insert_article = sqlx::query(
        "INSERT INTO helpdesk.articles (id, ticket_id, kind, from_address, from_name, to_addresses, cc_addresses,
                                        subject, body, raw_message_storage_key, language, message_id, in_reply_to,
                                        contact_id, mailbox_id, auto_submitted)
         VALUES ($1, $2, 'email_in', $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15)",
    )
    .bind(article_id)
    .bind(ticket_id)
    .bind(&mail.from_address)
    .bind(&mail.from_name)
    .bind(&mail.to)
    .bind(&mail.cc)
    .bind(&mail.subject)
    .bind(&body)
    .bind(&raw_key)
    .bind(detected)
    .bind(&mail.message_id)
    .bind(mail.references.last())
    .bind(contact.as_ref().map(|c| c.id))
    .bind(source.map(|s| s.mailbox_id))
    .bind(mail.auto_submitted)
    .execute(&mut *tx)
    .await;
    if let Err(e) = insert_article {
        let _ = blobs.delete(&raw_key).await;
        return Err(e.into());
    }
    store_attachments(&mut tx, blobs, company_id, ticket_id, article_id, &mail).await?;
    crate::automation::run_with_mail_policy(
        &mut tx,
        company_id,
        ticket_id,
        if new_ticket {
            "created"
        } else {
            "customer_replied"
        },
        !mail.auto_submitted,
    )
    .await?;
    if !new_ticket {
        // PostgreSQL delivers the event only once the article and ticket changes commit.
        crate::inbound_events::notify(&mut tx, company_id, ticket_id, &mail.from_name).await?;
    }
    tx.commit().await?;
    Ok(IngestResult {
        ticket_id,
        ticket_number,
        article_id,
        new_ticket,
        duplicate: false,
    })
}

/// Stores the files of an incoming mail on the ticket, linked to its article. Files that are not
/// JPEG, PNG, WebP or PDF, empty or too large are left out (the original mail is kept in full in
/// `raw_message`); the same rules as for uploads apply.
async fn store_attachments(
    conn: &mut PgConnection,
    blobs: &tradocraft_core::BlobStore,
    company_id: Uuid,
    ticket_id: Uuid,
    article_id: Uuid,
    mail: &InboundEmail,
) -> anyhow::Result<()> {
    let sender = if mail.from_name.is_empty() {
        mail.from_address.as_str()
    } else {
        mail.from_name.as_str()
    };
    for a in mail
        .attachments
        .iter()
        .take(crate::attachments::MAX_PER_ARTICLE)
    {
        match tradocraft_core::files::store_document(
            conn,
            blobs,
            company_id,
            None,
            &a.filename,
            &a.data,
            None,
            sender,
        )
        .await
        {
            Ok((file, _)) => {
                sqlx::query(
                    "INSERT INTO helpdesk.ticket_attachments (file_id, ticket_id, article_id) VALUES ($1, $2, $3)",
                )
                .bind(file.id)
                .bind(ticket_id)
                .bind(article_id)
                .execute(&mut *conn)
                .await?;
            }
            Err(tradocraft_core::AppError::Validation(reason)) => {
                tracing::info!(file = %a.filename, %reason, "attachment of an incoming e-mail skipped");
            }
            Err(e) => anyhow::bail!("storing an attachment failed: {e}"),
        }
    }
    Ok(())
}
