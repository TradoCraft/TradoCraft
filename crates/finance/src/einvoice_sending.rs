//! Handing electronic invoices to the Peppol access point (ADR 0134).
//!
//! The API only writes a row with status `queued`; posting never waits for the network. The worker
//! takes rows up one at a time, and commits that it does before it calls the provider:
//!
//! ```text
//! queued -> sending -> accepted -> delivered
//!              |           `-----> rejected
//!              |-> queued     nothing went out, tried again later
//!              |-> failed     refused; needs a person
//!              `-> unknown    no clear answer, or the worker died
//! ```
//!
//! An `unknown` invoice is looked up at the provider first. Only when it is not there, and while the
//! provider still knows the key of the first attempt, are the same bytes sent under the same key.

use std::collections::{HashMap, HashSet};
use std::time::Duration;

use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgConnection, PgPool};
use tradocraft_core::environment::EnvKind;
use tradocraft_core::translations::{mail_texts, Catalogue};
use tradocraft_core::{audit, mail, new_id, AppError, AppResult, CurrentUser, Permission};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::access_point::{AccessPoint, Account, Handed, Parcel, Progress, Search, SendOutcome};
use crate::einvoice;

/// Longer than every call for one invoice together, so that a second worker never takes up what the
/// first still has in hand.
const BUSY: &str = "5 minutes";
/// An invoice that never got out is given up after this many attempts, most of a day.
const MAX_ATTEMPTS: i32 = 20;
/// How long a lost invoice is still looked for before a person has to decide.
const LOOK_FOR: chrono::Duration = chrono::Duration::hours(24);
/// A row that waited this long may come from a restored backup: it is looked up before it is sent.
const LOOK_FIRST_AFTER: chrono::Duration = chrono::Duration::hours(1);
/// Per pass, so that a slow provider does not hold up the mail.
const PASS_TIME: Duration = Duration::from_secs(45);
const PASS_ROWS: usize = 50;

// ---------------------------------------------------------------------------------------------
// The connection
// ---------------------------------------------------------------------------------------------

/// The company's account at the access point.
#[derive(Debug, Clone, Default, Serialize, FromRow, ToSchema)]
pub struct EinvoiceConnection {
    /// `recommand`.
    pub provider: String,
    /// The provider's own id of the company. Empty: there is no connection yet.
    pub provider_company_id: String,
    /// Names the worker variables `EINVOICE_SECRET_<ref>` (`<key>:<secret>`) and
    /// `EINVOICE_BIND_<ref>` (`<company id>:<server>`). The secret itself is not stored.
    pub secret_ref: String,
    /// A test account of the provider: the only kind that is used outside a live environment.
    pub test_account: bool,
    pub active: bool,
    /// Sends an invoice as soon as it is posted.
    pub auto_send: bool,
    /// When the worker last looked at the account; null after a change.
    pub checked_at: Option<DateTime<Utc>>,
    pub last_ok_at: Option<DateTime<Utc>>,
    pub last_error: Option<String>,
    /// Whether this environment only takes a test account.
    #[sqlx(skip)]
    pub needs_test_account: bool,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct EinvoiceConnectionInput {
    pub provider_company_id: String,
    pub secret_ref: String,
    #[serde(default)]
    pub test_account: bool,
    #[serde(default)]
    pub active: bool,
    #[serde(default)]
    pub auto_send: bool,
}

pub async fn connection(
    conn: &mut PgConnection,
    company_id: Uuid,
    kind: EnvKind,
) -> AppResult<EinvoiceConnection> {
    let mut found: EinvoiceConnection = sqlx::query_as(
        "SELECT provider, provider_company_id, secret_ref, test_account, active, auto_send,
                checked_at, last_ok_at, last_error
         FROM finance.einvoice_connections WHERE company_id = $1",
    )
    .bind(company_id)
    .fetch_optional(conn)
    .await?
    .unwrap_or_else(|| EinvoiceConnection {
        provider: "recommand".into(),
        ..Default::default()
    });
    found.needs_test_account = kind != EnvKind::Live;
    Ok(found)
}

pub async fn save_connection(
    pool: &PgPool,
    user: &CurrentUser,
    kind: EnvKind,
    input: EinvoiceConnectionInput,
) -> AppResult<EinvoiceConnection> {
    user.require(Permission::EinvoicingAdmin)?;
    let id = input.provider_company_id.trim();
    let secret_ref = input.secret_ref.trim();
    if id.is_empty()
        || id.len() > 100
        || !id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
    {
        return Err(AppError::Validation(
            "provider_company_id must be the company id the provider shows: letters, digits, _ and -".into(),
        ));
    }
    if !valid_secret_ref(secret_ref) {
        return Err(AppError::Validation(
            "secret_ref must start with a capital letter and hold at most 40 capitals, digits and _"
                .into(),
        ));
    }
    if input.active && input.test_account == (kind == EnvKind::Live) {
        return Err(AppError::Validation(
            if input.test_account {
                "a test account cannot be used in the live environment: invoices would not arrive"
            } else {
                "outside the live environment only a test account can be used"
            }
            .into(),
        ));
    }
    let mut tx = pool.begin().await?;
    // Against the worker taking up an invoice and against a second save.
    sqlx::query(
        "SELECT pg_advisory_xact_lock(hashtextextended('einvoice_connection' || $1::text, 0))",
    )
    .bind(user.company_id)
    .execute(&mut *tx)
    .await?;
    let before = connection(&mut tx, user.company_id, kind).await?;
    let moves = !before.provider_company_id.is_empty()
        && (before.provider_company_id != id || before.test_account != input.test_account);
    if moves {
        let open: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM finance.einvoice_transmissions
             WHERE company_id = $1 AND status IN ('sending', 'accepted', 'unknown')",
        )
        .bind(user.company_id)
        .fetch_one(&mut *tx)
        .await?;
        if open > 0 {
            return Err(AppError::Conflict(format!(
                "{open} invoices are still under way with this account; wait for them or settle them first"
            )));
        }
    }
    sqlx::query(
        "INSERT INTO finance.einvoice_connections
             (company_id, provider_company_id, secret_ref, test_account, active, auto_send,
              active_since, updated_by_user_id)
         VALUES ($1, $2, $3, $4, $5, $6, CASE WHEN $5 THEN now() END, $7)
         ON CONFLICT (company_id) DO UPDATE SET provider_company_id = $2, secret_ref = $3,
             test_account = $4, active = $5, auto_send = $6,
             active_since = COALESCE(einvoice_connections.active_since, CASE WHEN $5 THEN now() END),
             checked_at = NULL, last_error = NULL, updated_by_user_id = $7, updated_at = now()",
    )
    .bind(user.company_id)
    .bind(id)
    .bind(secret_ref)
    .bind(input.test_account)
    .bind(input.active)
    .bind(input.auto_send)
    .bind(user.user_id)
    .execute(&mut *tx)
    .await?;
    let changes = audit::Changes::new()
        .field(
            "provider_company_id",
            before.provider_company_id.as_str(),
            id,
        )
        .field("secret_ref", before.secret_ref.as_str(), secret_ref)
        .field("test_account", &before.test_account, &input.test_account)
        .field("active", &before.active, &input.active)
        .field("auto_send", &before.auto_send, &input.auto_send);
    audit::record(
        &mut tx,
        user,
        "einvoice_connection",
        user.company_id,
        "updated",
        changes.into_data(),
    )
    .await?;
    let saved = connection(&mut tx, user.company_id, kind).await?;
    tx.commit().await?;
    Ok(saved)
}

fn valid_secret_ref(s: &str) -> bool {
    s.len() <= 40
        && s.starts_with(|c: char| c.is_ascii_uppercase())
        && s.bytes()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_')
}

// ---------------------------------------------------------------------------------------------
// What a person sees and does
// ---------------------------------------------------------------------------------------------

/// The latest time an invoice was handed over.
#[derive(Debug, Clone, Serialize, FromRow, ToSchema)]
pub struct EinvoiceTransmission {
    pub id: Uuid,
    /// `queued`, `sending`, `accepted` (the provider has it), `delivered` (the customer's access
    /// point has it), `rejected` (it did not arrive), `failed` (it was not sent) or `unknown`.
    pub status: String,
    pub provider_document_id: Option<String>,
    /// How often the worker took it up, also to ask how far it is.
    pub attempts: i32,
    /// When the worker takes it up again; null when it is finished or waits for a person.
    pub next_try_at: Option<DateTime<Utc>>,
    /// Why it failed: `recipient_not_found`, `document_not_supported`, `validation`, …
    pub error_code: Option<String>,
    pub last_error: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// One step in the history of an electronic invoice.
#[derive(Debug, Clone, Serialize, FromRow, ToSchema)]
pub struct EinvoiceEvent {
    pub status: String,
    pub message: String,
    /// Who did it; null for the worker.
    pub user_name: Option<String>,
    pub created_at: DateTime<Utc>,
}

/// How an invoice reached the customer without Peppol.
#[derive(Debug, Clone, Serialize, FromRow, ToSchema)]
pub struct EinvoiceOtherDelivery {
    /// `email`, `post`, `portal` or `other`.
    pub method: String,
    pub delivered_on: NaiveDate,
    pub note: String,
    pub recorded_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct EinvoiceOtherDeliveryInput {
    /// `email`, `post`, `portal` or `other`.
    pub method: String,
    #[serde(deserialize_with = "tradocraft_core::serde_util::date")]
    pub delivered_on: NaiveDate,
    #[serde(default)]
    pub note: String,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct EinvoiceSendInput {
    /// The Peppol address the person saw. The invoice is not sent to another one.
    pub recipient_id: String,
}

/// What a person found out about an invoice nobody knows the fate of.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum EinvoiceOutcome {
    /// The provider or the customer has it.
    Delivered,
    /// It did not go out, so it may be sent again. Also withdraws one that is still queued.
    NotSent,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct EinvoiceResolveInput {
    /// The transmission that was looked into. A newer one is not touched.
    pub transmission_id: Uuid,
    pub outcome: EinvoiceOutcome,
}

pub(crate) struct Trail {
    pub active: bool,
    pub transmission: Option<EinvoiceTransmission>,
    pub history: Vec<EinvoiceEvent>,
    pub other_delivery: Option<EinvoiceOtherDelivery>,
}

const FIELDS: &str = "id, status, provider_document_id, attempts, next_try_at, error_code, last_error, created_at, updated_at";

async fn latest(
    conn: &mut PgConnection,
    company_id: Uuid,
    document_id: Uuid,
) -> AppResult<Option<EinvoiceTransmission>> {
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT {FIELDS} FROM finance.einvoice_transmissions
         WHERE company_id = $1 AND document_id = $2 ORDER BY created_at DESC, id DESC LIMIT 1"
    )))
    .bind(company_id)
    .bind(document_id)
    .fetch_optional(conn)
    .await?)
}

/// Everything that happened to the document so far.
pub(crate) async fn trail(
    conn: &mut PgConnection,
    company_id: Uuid,
    document_id: Uuid,
) -> AppResult<Trail> {
    let active = is_active(&mut *conn, company_id).await?.is_some();
    let transmission = latest(&mut *conn, company_id, document_id).await?;
    let history = sqlx::query_as(
        "SELECT e.status, e.message, u.display_name AS user_name, e.created_at
         FROM finance.einvoice_events e
         JOIN finance.einvoice_transmissions t ON t.id = e.transmission_id
         LEFT JOIN core.users u ON u.id = e.user_id
         WHERE t.company_id = $1 AND t.document_id = $2 ORDER BY e.created_at, e.id",
    )
    .bind(company_id)
    .bind(document_id)
    .fetch_all(&mut *conn)
    .await?;
    let other_delivery = sqlx::query_as(
        "SELECT method, delivered_on, note, recorded_at FROM finance.einvoice_other_deliveries
         WHERE company_id = $1 AND document_id = $2",
    )
    .bind(company_id)
    .bind(document_id)
    .fetch_optional(conn)
    .await?;
    Ok(Trail {
        active,
        transmission,
        history,
        other_delivery,
    })
}

/// Whether a transmission leaves room for another one.
pub(crate) fn is_over(status: &str) -> bool {
    matches!(status, "failed" | "rejected")
}

/// `auto_send` of the active connection, or none.
async fn is_active(conn: &mut PgConnection, company_id: Uuid) -> AppResult<Option<bool>> {
    Ok(sqlx::query_scalar(
        "SELECT auto_send FROM finance.einvoice_connections WHERE company_id = $1 AND active",
    )
    .bind(company_id)
    .fetch_optional(conn)
    .await?)
}

/// Whether posting a document sends it.
pub(crate) async fn sends_on_posting(conn: &mut PgConnection, company_id: Uuid) -> AppResult<bool> {
    Ok(is_active(conn, company_id).await? == Some(true))
}

/// Locks a posted document, so that two requests about it wait for each other.
async fn lock_posted(conn: &mut PgConnection, company_id: Uuid, id: Uuid) -> AppResult<()> {
    let found: Option<(String, bool)> = sqlx::query_as(
        "SELECT status, is_legacy FROM finance.customer_documents
         WHERE company_id = $1 AND id = $2 FOR UPDATE",
    )
    .bind(company_id)
    .bind(id)
    .fetch_optional(conn)
    .await?;
    match found {
        None => Err(AppError::NotFound("customer billing document")),
        Some((status, _)) if status != "posted" => {
            Err(AppError::Conflict("post the document first".into()))
        }
        Some((_, true)) => Err(AppError::Validation(
            "a registered historical invoice has no electronic invoice".into(),
        )),
        Some(_) => Ok(()),
    }
}

/// Puts a document in the queue. The worker sends it.
pub async fn send(
    pool: &PgPool,
    user: &CurrentUser,
    id: Uuid,
    input: EinvoiceSendInput,
) -> AppResult<()> {
    user.require(Permission::CustomerBillingPost)?;
    let mut tx = pool.begin().await?;
    lock_posted(&mut tx, user.company_id, id).await?;
    if is_active(&mut tx, user.company_id).await?.is_none() {
        return Err(AppError::Conflict(
            "there is no active connection to a Peppol access point".into(),
        ));
    }
    let earlier = latest(&mut tx, user.company_id, id).await?;
    if earlier.as_ref().is_some_and(|t| !is_over(&t.status)) {
        return Err(AppError::Conflict(
            "the electronic invoice was sent already, or is about to be".into(),
        ));
    }
    // After a refusal something was corrected, so it is written again.
    let Some(einvoice_id) = einvoice::ready(&mut tx, user, id, earlier.is_some()).await? else {
        return Err(AppError::Validation(
            "this customer gets no electronic invoice: it is a private person or has no Peppol address"
                .into(),
        ));
    };
    // The address may have been changed since it was shown.
    let recipient_id = einvoice::stored(&mut tx, user.company_id, id)
        .await?
        .map(|e| e.recipient_id)
        .unwrap_or_default();
    if recipient_id != input.recipient_id {
        return Err(AppError::Conflict(format!(
            "the Peppol address of the customer is now {recipient_id}: check it and send again"
        )));
    }
    enqueue(&mut tx, user, id, einvoice_id).await?;
    tx.commit().await?;
    Ok(())
}

/// Queues the stored XML of a document that has nothing under way.
pub(crate) async fn enqueue(
    conn: &mut PgConnection,
    user: &CurrentUser,
    document_id: Uuid,
    einvoice_id: Uuid,
) -> AppResult<()> {
    let id = new_id();
    sqlx::query(
        "INSERT INTO finance.einvoice_transmissions
             (id, company_id, document_id, einvoice_id, provider, requested_by)
         SELECT $1, $2, $3, $4, provider, $5 FROM finance.einvoice_connections WHERE company_id = $2",
    )
    .bind(id)
    .bind(user.company_id)
    .bind(document_id)
    .bind(einvoice_id)
    .bind(user.user_id)
    .execute(&mut *conn)
    .await?;
    event(
        &mut *conn,
        user.company_id,
        id,
        "queued",
        "",
        Some(user.user_id),
    )
    .await?;
    audit::record(
        conn,
        user,
        "customer_document",
        document_id,
        "einvoice_queued",
        serde_json::json!({ "transmission_id": id }),
    )
    .await?;
    Ok(())
}

/// Has the worker take the document up now instead of when it is due.
pub async fn retry(pool: &PgPool, user: &CurrentUser, id: Uuid) -> AppResult<()> {
    user.require(Permission::CustomerBillingPost)?;
    let mut tx = pool.begin().await?;
    lock_posted(&mut tx, user.company_id, id).await?;
    let found = sqlx::query(
        "UPDATE finance.einvoice_transmissions SET next_try_at = now(), updated_at = now()
         WHERE company_id = $1 AND document_id = $2 AND status IN ('queued', 'accepted', 'unknown')",
    )
    .bind(user.company_id)
    .bind(id)
    .execute(&mut *tx)
    .await?;
    if found.rows_affected() == 0 {
        return Err(AppError::Conflict(
            "there is nothing under way for this document".into(),
        ));
    }
    tx.commit().await?;
    Ok(())
}

/// Settles an invoice with what a person found out at the provider or the customer.
pub async fn resolve(
    pool: &PgPool,
    user: &CurrentUser,
    id: Uuid,
    input: EinvoiceResolveInput,
) -> AppResult<()> {
    user.require(Permission::CustomerBillingPost)?;
    let mut tx = pool.begin().await?;
    lock_posted(&mut tx, user.company_id, id).await?;
    let found: Option<(Uuid, String, bool)> = sqlx::query_as(
        "SELECT id, status, coalesce(busy_until > now(), false) FROM finance.einvoice_transmissions
         WHERE company_id = $1 AND document_id = $2 AND status NOT IN ('failed', 'rejected')
         FOR UPDATE",
    )
    .bind(user.company_id)
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?;
    let (transmission, status) = match found {
        Some((_, _, true)) => {
            return Err(AppError::Conflict(
                "the worker is busy with this invoice; try again in a few minutes".into(),
            ))
        }
        Some((t, status, false)) => (t, status),
        None => (Uuid::nil(), String::new()),
    };
    if transmission != input.transmission_id {
        return Err(AppError::Conflict(
            "this electronic invoice changed meanwhile; look at it again".into(),
        ));
    }
    let to = match (input.outcome, status.as_str()) {
        (EinvoiceOutcome::Delivered, "unknown" | "accepted") => "delivered",
        (EinvoiceOutcome::NotSent, "unknown" | "queued") => "failed",
        _ => {
            return Err(AppError::Conflict(
                "the state of this electronic invoice leaves nothing to decide".into(),
            ))
        }
    };
    sqlx::query(
        "UPDATE finance.einvoice_transmissions
         SET status = $2, next_try_at = NULL, busy_until = NULL, last_error = NULL,
             error_code = CASE WHEN $2 = 'failed' THEN 'withdrawn' END,
             notified_at = coalesce(notified_at, now()), updated_at = now()
         WHERE id = $1 AND company_id = $3",
    )
    .bind(transmission)
    .bind(to)
    .bind(user.company_id)
    .execute(&mut *tx)
    .await?;
    event(
        &mut tx,
        user.company_id,
        transmission,
        to,
        "",
        Some(user.user_id),
    )
    .await?;
    audit::record(
        &mut tx,
        user,
        "customer_document",
        id,
        "einvoice_resolved",
        serde_json::json!({ "from": status, "to": to }),
    )
    .await?;
    tx.commit().await?;
    Ok(())
}

/// Records that the customer got the invoice in another way.
pub async fn record_delivery(
    pool: &PgPool,
    user: &CurrentUser,
    id: Uuid,
    input: EinvoiceOtherDeliveryInput,
) -> AppResult<()> {
    user.require(Permission::CustomerBillingPost)?;
    let note = input.note.trim();
    if !matches!(input.method.as_str(), "email" | "post" | "portal" | "other") {
        return Err(AppError::Validation(
            "method must be email, post, portal or other".into(),
        ));
    }
    if note.chars().count() > 500 {
        return Err(AppError::Validation(
            "note can have at most 500 characters".into(),
        ));
    }
    if input.delivered_on > tradocraft_core::today() {
        return Err(AppError::Validation(
            "delivered_on cannot be in the future".into(),
        ));
    }
    let mut tx = pool.begin().await?;
    lock_posted(&mut tx, user.company_id, id).await?;
    if latest(&mut tx, user.company_id, id)
        .await?
        .is_some_and(|t| !is_over(&t.status))
    {
        return Err(AppError::Conflict(
            "the electronic invoice was sent already, or is about to be".into(),
        ));
    }
    sqlx::query(
        "INSERT INTO finance.einvoice_other_deliveries
             (document_id, company_id, method, delivered_on, note, recorded_by)
         VALUES ($1, $2, $3, $4, $5, $6)
         ON CONFLICT (document_id) DO UPDATE SET method = $3, delivered_on = $4, note = $5,
             recorded_by = $6, recorded_at = now()",
    )
    .bind(id)
    .bind(user.company_id)
    .bind(&input.method)
    .bind(input.delivered_on)
    .bind(note)
    .bind(user.user_id)
    .execute(&mut *tx)
    .await?;
    audit::record(
        &mut tx,
        user,
        "customer_document",
        id,
        "einvoice_delivery_recorded",
        serde_json::json!({ "method": input.method, "delivered_on": input.delivered_on, "note": note }),
    )
    .await?;
    tx.commit().await?;
    Ok(())
}

async fn event(
    conn: &mut PgConnection,
    company_id: Uuid,
    transmission_id: Uuid,
    status: &str,
    message: &str,
    user_id: Option<Uuid>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO finance.einvoice_events (id, company_id, transmission_id, status, message, user_id)
         VALUES ($1, $2, $3, $4, $5, $6)",
    )
    .bind(new_id())
    .bind(company_id)
    .bind(transmission_id)
    .bind(status)
    .bind(message)
    .bind(user_id)
    .execute(conn)
    .await?;
    Ok(())
}

// ---------------------------------------------------------------------------------------------
// The worker
// ---------------------------------------------------------------------------------------------

/// Lets a worker outside a live environment send to the provider's test account (`1` or `true`).
pub const ALLOW_TEST_VAR: &str = "ALLOW_EINVOICES_IN_NON_LIVE";

/// The worker variables with the secret of an account and who may use it where. Apart from those of
/// the mailboxes and calendars, so that nobody can choose this secret for one of them.
pub const SECRET_ENV_PREFIX: &str = "EINVOICE_SECRET_";
pub const BIND_ENV_PREFIX: &str = "EINVOICE_BIND_";

/// Which accounts this worker may use: the real ones in a live environment, and elsewhere test
/// accounts, only when that is switched on. Never both, so that a copy of live data cannot send.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Accounts {
    Live,
    Test,
}

impl Accounts {
    pub fn of(kind: EnvKind, allow_test: bool) -> Option<Self> {
        match kind {
            EnvKind::Live => Some(Self::Live),
            _ => allow_test.then_some(Self::Test),
        }
    }
}

/// Finds the secret with this name for a company, when the worker may send it to this server.
pub type SecretLookup<'a> = &'a (dyn Fn(Uuid, &str, &str) -> Option<String> + Send + Sync);

/// The accounts this worker has checked itself, with the secret it has now. The database only knows
/// that some worker checked the connection, perhaps with another key under the same name.
#[derive(Default)]
pub struct Verified(HashMap<Uuid, Checked>);

struct Checked {
    account: Account,
    /// The Peppol addresses that belong to the account's company.
    sellers: HashSet<String>,
}

/// What a pass did.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Report {
    /// Invoices the provider took.
    pub accepted: usize,
    /// Invoices that arrived.
    pub delivered: usize,
    /// Invoices that were refused, rejected or given up.
    pub failed: usize,
    /// Invoices nobody knows the fate of.
    pub unknown: usize,
    /// Companies whose account does not work.
    pub accounts_failed: usize,
}

#[derive(FromRow)]
struct Connection {
    company_id: Uuid,
    provider_company_id: String,
    secret_ref: String,
    last_error: Option<String>,
    checked_at: Option<DateTime<Utc>>,
    updated_at: DateTime<Utc>,
}

#[derive(FromRow)]
struct Row {
    id: Uuid,
    document_id: Uuid,
    /// The status it had when it was taken up.
    was: String,
    /// It was being sent by a worker that never came back.
    attempts: i32,
    created_at: DateTime<Utc>,
    first_attempt_at: DateTime<Utc>,
    number: String,
    seller_id: String,
    recipient_id: String,
    xml: String,
}

/// What becomes of a row.
struct Step {
    status: &'static str,
    provider_document_id: Option<String>,
    code: Option<String>,
    message: Option<String>,
    /// None: finished, or waiting for a person.
    again_in: Option<Duration>,
}

/// One pass: takes up what is due, for every company with an active connection.
pub async fn run_due(
    db: &PgPool,
    access: &impl AccessPoint,
    secrets: SecretLookup<'_>,
    accounts: Accounts,
    verified: &mut Verified,
) -> Result<Report, sqlx::Error> {
    release_abandoned(db).await?;
    let connections: Vec<Connection> = sqlx::query_as(
        "SELECT company_id, provider_company_id, secret_ref, last_error, checked_at, updated_at
         FROM finance.einvoice_connections WHERE active AND test_account = $1 ORDER BY random()",
    )
    .bind(accounts == Accounts::Test)
    .fetch_all(db)
    .await?;
    let mut report = Report::default();
    let started = std::time::Instant::now();
    // In any order: when the time is up before the last company, it is another one next time.
    for c in connections {
        if started.elapsed() > PASS_TIME {
            break;
        }
        let account = match usable(db, access, secrets, accounts, verified, &c).await? {
            Ok(a) => a,
            Err(_) => {
                report.accounts_failed += 1;
                continue;
            }
        };
        for _ in 0..PASS_ROWS {
            if started.elapsed() > PASS_TIME {
                break;
            }
            let Some(row) = take_up(db, &c).await? else {
                break;
            };
            let (step, account_problem) = handle(db, access, &account, verified, &c, &row).await?;
            finish(db, &c, &row, &step).await?;
            match step.status {
                "accepted" if row.was != "accepted" => report.accepted += 1,
                "delivered" => report.delivered += 1,
                "failed" | "rejected" => report.failed += 1,
                "unknown" => report.unknown += 1,
                _ => {}
            }
            if let Some(problem) = account_problem {
                verified.0.remove(&c.company_id);
                checked(db, &c, Err(&problem)).await?;
                report.accounts_failed += 1;
                break;
            }
        }
    }
    Ok(report)
}

/// What a dead worker left in `sending` becomes `unknown`, also when the account does not work any
/// more: the provider is asked as soon as it does, and a person can settle it meanwhile.
async fn release_abandoned(db: &PgPool) -> Result<(), sqlx::Error> {
    let mut tx = db.begin().await?;
    let rows: Vec<(Uuid, Uuid)> = sqlx::query_as(
        "UPDATE finance.einvoice_transmissions
         SET status = 'unknown', busy_until = NULL, updated_at = now()
         WHERE status = 'sending' AND busy_until <= now()
         RETURNING company_id, id",
    )
    .fetch_all(&mut *tx)
    .await?;
    for (company_id, id) in rows {
        let message = "the worker stopped while it was sending";
        event(&mut tx, company_id, id, "unknown", message, None).await?;
    }
    tx.commit().await
}

/// The account of a connection, after checking now and then that it works and is the company's own.
async fn usable(
    db: &PgPool,
    access: &impl AccessPoint,
    secrets: SecretLookup<'_>,
    accounts: Accounts,
    verified: &mut Verified,
    c: &Connection,
) -> Result<Result<Account, String>, sqlx::Error> {
    let Some(secret) = secrets(c.company_id, &c.secret_ref, access.host()) else {
        let problem = format!(
            "the worker has no {SECRET_ENV_PREFIX}{r} variable, or {BIND_ENV_PREFIX}{r} does not allow this company and {}",
            access.host(),
            r = c.secret_ref
        );
        checked(db, c, Err(&problem)).await?;
        return Ok(Err(problem));
    };
    let account = Account {
        company_id: c.provider_company_id.clone(),
        secret,
    };
    let age = c.checked_at.map(|at| Utc::now() - at);
    let due = match (&c.last_error, age) {
        (_, None) => true,
        (Some(_), Some(age)) => age > chrono::Duration::minutes(5),
        (None, Some(age)) => {
            age > chrono::Duration::days(1)
                || verified.0.get(&c.company_id).map(|v| &v.account) != Some(&account)
        }
    };
    if !due {
        return Ok(match &c.last_error {
            Some(e) => Err(e.clone()),
            None => Ok(account),
        });
    }
    verified.0.remove(&c.company_id);
    let mut conn = db.acquire().await?;
    let seller = einvoice::load_settings(&mut conn, c.company_id)
        .await
        .ok()
        .and_then(|s| s.effective_peppol_id);
    drop(conn);
    let result = match &seller {
        None => Err("the company has no Peppol address".to_string()),
        Some(seller) => access
            .check(&account, seller, accounts == Accounts::Test)
            .await
            .map_err(|e| format!("{e:#}")),
    };
    checked(db, c, result.as_ref().copied().map_err(String::as_str)).await?;
    if result.is_ok() {
        let checked = Checked {
            account: account.clone(),
            sellers: seller.into_iter().collect(),
        };
        verified.0.insert(c.company_id, checked);
    }
    Ok(result.map(|()| account))
}

/// Notes the state of the account, unless it was changed meanwhile.
async fn checked(db: &PgPool, c: &Connection, result: Result<(), &str>) -> Result<(), sqlx::Error> {
    if let Err(problem) = result
        && c.last_error.as_deref() != Some(problem)
    {
        tracing::warn!(company = %c.company_id, problem, "the access point account does not work");
    }
    sqlx::query(
        "UPDATE finance.einvoice_connections
         SET checked_at = now(), last_ok_at = CASE WHEN $3::text IS NULL THEN now() ELSE last_ok_at END,
             last_error = $3
         WHERE company_id = $1 AND updated_at = $2",
    )
    .bind(c.company_id)
    .bind(c.updated_at)
    .bind(result.err())
    .execute(db)
    .await?;
    Ok(())
}

/// Takes the next row in hand and commits that, before anything is sent.
async fn take_up(db: &PgPool, c: &Connection) -> Result<Option<Row>, sqlx::Error> {
    let mut tx = db.begin().await?;
    // The connection may have been switched off or changed since the pass began. The lock keeps it
    // as it is until the row says that it is being sent.
    sqlx::query(
        "SELECT pg_advisory_xact_lock(hashtextextended('einvoice_connection' || $1::text, 0))",
    )
    .bind(c.company_id)
    .execute(&mut *tx)
    .await?;
    let row: Option<Row> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "UPDATE finance.einvoice_transmissions t
         SET status = CASE due.status WHEN 'queued' THEN 'sending' ELSE due.status END,
             attempts = t.attempts + 1,
             first_attempt_at = coalesce(t.first_attempt_at, now()),
             busy_until = now() + interval '{BUSY}', updated_at = now()
         FROM (SELECT q.id, q.status FROM finance.einvoice_transmissions q
               JOIN finance.einvoice_connections k ON k.company_id = q.company_id
               WHERE q.company_id = $1 AND k.active AND k.updated_at = $2
                 AND q.status IN ('queued', 'accepted', 'unknown')
                 AND q.next_try_at <= now() AND coalesce(q.busy_until <= now(), true)
               ORDER BY q.status = 'accepted', q.next_try_at, q.id
               LIMIT 1 FOR UPDATE OF q SKIP LOCKED) due,
              finance.einvoices e, finance.customer_documents d
         WHERE t.id = due.id AND e.id = t.einvoice_id AND d.id = t.document_id
         RETURNING t.id, t.document_id,
                   due.status AS was,
                   t.attempts, t.created_at, t.first_attempt_at, coalesce(d.number, '') AS number,
                   e.seller_id, e.recipient_id, e.xml"
    )))
    .bind(c.company_id)
    .bind(c.updated_at)
    .fetch_optional(&mut *tx)
    .await?;
    if let Some(r) = row.as_ref().filter(|r| r.was == "queued") {
        event(&mut tx, c.company_id, r.id, "sending", "", None).await?;
    }
    tx.commit().await?;
    Ok(row)
}

/// Talks to the provider about a row. Also returns what is wrong with the account, if that is it.
async fn handle(
    db: &PgPool,
    access: &impl AccessPoint,
    account: &Account,
    verified: &mut Verified,
    c: &Connection,
    row: &Row,
) -> Result<(Step, Option<String>), sqlx::Error> {
    if row.was == "accepted" {
        return Ok((poll(db, access, account, c.company_id, row).await?, None));
    }
    let lost = row.was == "unknown";
    if lost || Utc::now() - row.created_at > LOOK_FIRST_AFTER {
        let known: Vec<String> = sqlx::query_scalar(
            "SELECT provider_document_id FROM finance.einvoice_transmissions
             WHERE company_id = $1 AND document_id = $2 AND id <> $3 AND provider_document_id IS NOT NULL",
        )
        .bind(c.company_id)
        .bind(row.document_id)
        .bind(row.id)
        .fetch_all(db)
        .await?;
        let search = Search {
            number: &row.number,
            recipient_id: &row.recipient_id,
            // The two clocks may differ.
            since: row.created_at - chrono::Duration::minutes(10),
            known: &known,
        };
        match access.find(account, search).await {
            Ok(Some(handed)) => return Ok((arrived(handed), None)),
            Ok(None) => {}
            Err(e) if lost => return Ok((still_unknown(row, format!("{e:#}")), None)),
            Err(e) => return Ok((not_sent(row, format!("{e:#}"), None), None)),
        }
    }
    let known_until = row.first_attempt_at
        + chrono::Duration::from_std(access.key_lifetime()).unwrap_or_default();
    if lost && Utc::now() >= known_until {
        return Ok((
            still_unknown(
                row,
                "the access point did not answer, and does not list the invoice".into(),
            ),
            None,
        ));
    }
    // The XML keeps the address of the company from when it was written, whatever the settings say now.
    let seen = verified.0.get_mut(&c.company_id).map(|v| &mut v.sellers);
    if !seen.as_ref().is_some_and(|s| s.contains(&row.seller_id)) {
        let problem = match access.has_address(account, &row.seller_id).await {
            Ok(true) => None,
            Ok(false) => Some((
                true,
                format!(
                    "the invoice has {} as address of the sender, which does not belong to the company at the access point",
                    row.seller_id
                ),
            )),
            Err(e) => Some((false, format!("{e:#}"))),
        };
        let step = match problem {
            None => None,
            Some((_, message)) if lost => Some(still_unknown(row, message)),
            Some((false, message)) => Some(not_sent(row, message, None)),
            // Sending it again writes it with the present address.
            Some((true, message)) => Some(Step {
                status: "failed",
                provider_document_id: None,
                code: Some("sender_not_registered".into()),
                message: Some(message),
                again_in: None,
            }),
        };
        if let Some(step) = step {
            return Ok((step, None));
        }
        if let Some(seen) = seen {
            seen.insert(row.seller_id.clone());
        }
    }
    let parcel = Parcel {
        key: row.id,
        recipient_id: &row.recipient_id,
        xml: &row.xml,
    };
    Ok(match access.send(account, parcel).await {
        SendOutcome::Accepted(handed) => (arrived(handed), None),
        SendOutcome::Unknown { message } => (still_unknown(row, message), None),
        // A refusal of a repeated attempt says nothing about the first one.
        SendOutcome::Refused { message, .. } if lost => (still_unknown(row, message), None),
        SendOutcome::NotSent {
            message, account, ..
        } if lost => (
            still_unknown(row, message.clone()),
            account.then_some(message),
        ),
        SendOutcome::Refused { code, message } => (
            Step {
                status: "failed",
                provider_document_id: None,
                code: Some(code),
                message: Some(message),
                again_in: None,
            },
            None,
        ),
        SendOutcome::NotSent {
            message,
            retry_after,
            account,
        } => (
            not_sent(row, message.clone(), retry_after),
            account.then_some(message),
        ),
    })
}

fn arrived(handed: Handed) -> Step {
    let (status, code, message) = match handed.progress {
        Progress::Pending => ("accepted", None, None),
        Progress::Delivered => ("delivered", None, None),
        Progress::Rejected { code, message } => ("rejected", Some(code), Some(message)),
    };
    Step {
        status,
        provider_document_id: Some(handed.id),
        code,
        message,
        again_in: (status == "accepted").then_some(Duration::from_secs(60)),
    }
}

fn not_sent(row: &Row, message: String, retry_after: Option<Duration>) -> Step {
    let give_up = row.attempts >= MAX_ATTEMPTS;
    // A provider that asks for days is not taken at its word.
    let wait = retry_after
        .unwrap_or_default()
        .clamp(backoff(row.attempts), Duration::from_secs(6 * 3600));
    Step {
        status: if give_up { "failed" } else { "queued" },
        provider_document_id: None,
        code: Some("not_sent".into()),
        message: Some(message),
        again_in: (!give_up).then_some(wait),
    }
}

fn still_unknown(row: &Row, message: String) -> Step {
    Step {
        status: "unknown",
        provider_document_id: None,
        code: None,
        message: Some(message),
        again_in: (Utc::now() - row.first_attempt_at < LOOK_FOR).then(|| backoff(row.attempts)),
    }
}

/// Asks how far an accepted invoice is, ever less often.
async fn poll(
    db: &PgPool,
    access: &impl AccessPoint,
    account: &Account,
    company_id: Uuid,
    row: &Row,
) -> Result<Step, sqlx::Error> {
    let id: Option<String> = sqlx::query_scalar(
        "SELECT provider_document_id FROM finance.einvoice_transmissions
         WHERE id = $1 AND company_id = $2",
    )
    .bind(row.id)
    .bind(company_id)
    .fetch_one(db)
    .await?;
    let id = id.unwrap_or_default();
    let mut step = match access.progress(account, &id).await {
        Ok(progress) => arrived(Handed { id, progress }),
        Err(e) => Step {
            message: Some(format!("{e:#}")),
            ..arrived(Handed {
                id,
                progress: Progress::Pending,
            })
        },
    };
    if step.status == "accepted" {
        let age = Utc::now() - row.first_attempt_at;
        step.again_in = Some(Duration::from_secs(match age.num_hours() {
            0 => 300,
            1..24 => 3600,
            _ => 6 * 3600,
        }));
    }
    Ok(step)
}

/// 1, 5 and 15 minutes, then every hour.
fn backoff(attempts: i32) -> Duration {
    Duration::from_secs(match attempts {
        ..=1 => 60,
        2 => 300,
        3 => 900,
        _ => 3600,
    })
}

async fn finish(db: &PgPool, c: &Connection, row: &Row, step: &Step) -> Result<(), sqlx::Error> {
    let mut tx = db.begin().await?;
    let changed = sqlx::query(
        "UPDATE finance.einvoice_transmissions
         SET status = $3, provider_document_id = coalesce($4, provider_document_id), error_code = $5,
             last_error = $6, next_try_at = now() + make_interval(secs => $7), busy_until = NULL,
             updated_at = now()
         WHERE id = $1 AND attempts = $2 AND busy_until IS NOT NULL AND company_id = $8",
    )
    .bind(row.id)
    .bind(row.attempts)
    .bind(step.status)
    .bind(&step.provider_document_id)
    .bind(&step.code)
    .bind(&step.message)
    .bind(step.again_in.map(|d| d.as_secs_f64()))
    .bind(c.company_id)
    .execute(&mut *tx)
    .await?
    .rows_affected();
    if changed == 0 {
        // Only when this pass took longer than `BUSY`: another one has the row, and will find the
        // invoice at the provider.
        tracing::warn!(transmission = %row.id, "another pass took this electronic invoice over");
        return Ok(());
    }
    if step.status != row.was {
        let message = step.message.as_deref().unwrap_or_default();
        event(&mut tx, c.company_id, row.id, step.status, message, None).await?;
    }
    tx.commit().await
}

#[derive(FromRow)]
struct Trouble {
    id: Uuid,
    company_id: Uuid,
    number: String,
    customer_name: String,
    last_error: Option<String>,
}

/// Mails the administrators once about every invoice that failed, was rejected, or whose fate is
/// still unknown after a day: one mail per company and pass. Returns the number of invoices.
pub async fn notify(db: &PgPool, accounts: Accounts) -> Result<usize, sqlx::Error> {
    let mut tx = db.begin().await?;
    let troubles: Vec<Trouble> = sqlx::query_as(
        "SELECT t.id, t.company_id, coalesce(d.number, '') AS number, d.customer_name, t.last_error
         FROM finance.einvoice_transmissions t
         JOIN finance.customer_documents d ON d.id = t.document_id
         JOIN finance.einvoice_connections c ON c.company_id = t.company_id
         WHERE t.notified_at IS NULL AND c.test_account = $1
           AND (t.status IN ('failed', 'rejected')
                OR t.status = 'unknown' AND t.first_attempt_at < now() - interval '1 day')
         ORDER BY t.company_id, t.updated_at, t.id LIMIT 500 FOR UPDATE OF t SKIP LOCKED",
    )
    .bind(accounts == Accounts::Test)
    .fetch_all(&mut *tx)
    .await?;
    for group in troubles.chunk_by(|a, b| a.company_id == b.company_id) {
        let company_id = group[0].company_id;
        let admins: Vec<(String, String)> = sqlx::query_as(
            "SELECT u.email, coalesce(u.language, c.default_language)::text
             FROM core.users u
             JOIN core.user_companies uc ON uc.user_id = u.id
             JOIN core.companies c ON c.id = uc.company_id
             WHERE u.active AND uc.active AND uc.company_id = $1 AND 'admin' = ANY(uc.roles)
             ORDER BY u.email",
        )
        .bind(company_id)
        .fetch_all(&mut *tx)
        .await?;
        for (email, language) in admins {
            let texts = mail_texts(&mut *tx, company_id, &language).await?;
            let (subject, body) = trouble_mail(&texts, group);
            mail::enqueue(&mut tx, company_id, &email, &subject, &body).await?;
        }
        let ids: Vec<Uuid> = group.iter().map(|t| t.id).collect();
        sqlx::query(
            "UPDATE finance.einvoice_transmissions SET notified_at = now()
             WHERE id = ANY($1) AND company_id = $2",
        )
        .bind(&ids)
        .bind(company_id)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    Ok(troubles.len())
}

fn trouble_mail(texts: &Catalogue, troubles: &[Trouble]) -> (String, String) {
    const LISTED: usize = 50;
    let mut list: Vec<String> = troubles
        .iter()
        .take(LISTED)
        .map(|t| {
            let line = format!("- {} ({})", t.number, t.customer_name);
            match &t.last_error {
                Some(e) => format!("{line}: {e}"),
                None => line,
            }
        })
        .collect();
    if troubles.len() > LISTED {
        list.push("- …".into());
    }
    let count = troubles.len().to_string();
    let list = list.join("\n");
    let args = [("count", count.as_str()), ("list", list.as_str())];
    (
        texts.format("mail.einvoice.subject", &args),
        texts.format("mail.einvoice.body", &args),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use tradocraft_core::translations::Domain;

    #[test]
    fn an_environment_uses_one_kind_of_account() {
        assert_eq!(Accounts::of(EnvKind::Live, false), Some(Accounts::Live));
        assert_eq!(Accounts::of(EnvKind::Live, true), Some(Accounts::Live));
        assert_eq!(Accounts::of(EnvKind::Test, false), None);
        assert_eq!(Accounts::of(EnvKind::Test, true), Some(Accounts::Test));
        assert_eq!(Accounts::of(EnvKind::Tutorial, false), None);
    }

    #[test]
    fn the_mail_lists_the_invoices_in_every_language() {
        let troubles = [Trouble {
            id: Uuid::nil(),
            company_id: Uuid::nil(),
            number: "INV-2027-000001".into(),
            customer_name: "Alpha".into(),
            last_error: Some("Not registered.".into()),
        }];
        let mut subjects = std::collections::HashSet::new();
        for lang in ["nl", "fr", "en", "de", "es"] {
            let (subject, body) = trouble_mail(&Catalogue::shipped(Domain::Mail, lang), &troubles);
            assert!(subjects.insert(subject), "{lang} reuses a subject");
            assert!(
                body.contains("- INV-2027-000001 (Alpha): Not registered."),
                "{lang}: {body}"
            );
            assert!(!body.contains('{'), "{lang}: {body}");
        }
    }
}
