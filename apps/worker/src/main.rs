//! Background worker.
//!
//! * Writes a heartbeat at the start of every pass (ADR 0052). When the previous beat is too old,
//!   the gap is recorded and the companies' administrators get a "worker was down" mail.
//! * Fetches the mail of every active helpdesk mailbox (Microsoft Graph or IMAP, ADR 0054) and of
//!   the single mailbox from the IMAP_* variables (when IMAP_HOST is set), and turns mails into
//!   tickets.
//! * `tradocraft-worker check-mailbox <name>` runs a real round trip with a Microsoft 365 mailbox
//!   (sign in, the unread query, send to itself, compare the Message-ID) and exits.
//! * Escalates tickets whose SLA ran out (one internal e-mail per ticket and kind of breach) and,
//!   when configured, tells the customer that the first response time has run out (ADR 0067).
//! * Generates the planned jobs of active maintenance contracts before their visits are due.
//! * Recomputes the "often bought together" table from confirmed installation orders (hourly, or
//!   every COOCCURRENCE_SECONDS).
//! * Runs the scheduled report mails that are due (saved reports and helpdesk reports, as CSV or
//!   PDF, ADR 0065).
//! * Posts the monthly depreciation of fixed assets for the companies that switched it on (ADR
//!   0143).
//! * Makes the planned stock counts of the day, one per warehouse with a count plan (ADR 0157).
//! * Queues one digest e-mail per user for to-do items that are due or overdue (once per item).
//! * Queues meeting reminders and one digest e-mail per user for activities that are due (ADR 0124).
//! * Writes meetings to the organizers' Microsoft 365 and Google calendars and reads the answers and
//!   the organizers' own changes back (ADR 0128, 0130, 0138), in a live environment only.
//! * Runs queued data imports, requeues the ones whose worker died and removes old uploaded files
//!   (ADR 0067), in a task of its own so a long import does not delay the steps below.
//! * Sends queued outgoing e-mails (ticket replies and system mail such as portal login links)
//!   through the helpdesk mailbox they belong to, else over SMTP, or writes them as .eml files
//!   when MAIL_TRANSPORT=files (development) and always outside a live environment.
//!
//! Several workers may run at once: outbox rows are locked while sent, and IMAP messages are only
//! marked read after they are stored.

use std::path::PathBuf;
use std::time::Duration;

use anyhow::Context;
use sqlx::postgres::PgPoolOptions;
use tracing_subscriber::EnvFilter;
use tradocraft_finance::einvoice_sending;
use tradocraft_helpdesk::graph::GraphClient;
use tradocraft_helpdesk::imap::{poll, ImapConfig};
use tradocraft_helpdesk::mailboxes;
use tradocraft_helpdesk::mailboxes::check_cleartext_password;
use tradocraft_helpdesk::mailer::{
    process_outbox_with, process_system_mail_with, Mailer, SmtpSecurity, Transports,
};
use uuid::Uuid;

fn env(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|v| !v.trim().is_empty())
}

fn mailer(transport: &str) -> anyhow::Result<Mailer> {
    match transport {
        "smtp" => {
            let host = env("SMTP_HOST").context("SMTP_HOST is required for MAIL_TRANSPORT=smtp")?;
            let port = env("SMTP_PORT")
                .map(|p| p.parse())
                .transpose()?
                .unwrap_or(587);
            let (user, password) = (env("SMTP_USER"), env("SMTP_PASSWORD"));
            let security = match env("SMTP_SECURITY").as_deref().unwrap_or("starttls") {
                "starttls" => SmtpSecurity::StartTls,
                "tls" => SmtpSecurity::Tls,
                "none" => {
                    // A relay without a login has no password to protect.
                    if user.is_some() && password.is_some() {
                        check_cleartext_password("SMTP_SECURITY=none", &host)
                            .map_err(anyhow::Error::msg)?;
                    }
                    SmtpSecurity::None
                }
                other => anyhow::bail!("unknown SMTP_SECURITY {other} (starttls, tls or none)"),
            };
            Mailer::smtp(&host, port, user, password, security)
        }
        "files" => {
            let dir = PathBuf::from(env("MAIL_FILES_DIR").unwrap_or_else(|| "outbox".into()));
            tracing::warn!(dir = %dir.display(), "MAIL_TRANSPORT=files: e-mails are written to disk, not sent");
            Ok(Mailer::Files(dir))
        }
        other => anyhow::bail!("unknown MAIL_TRANSPORT {other} (expected smtp or files)"),
    }
}

/// The secret of an access point account, bound to company and server as for a mailbox but under
/// names of its own.
fn access_point_secret(company_id: Uuid, reference: &str, host: &str) -> Option<String> {
    mailboxes::env_secret_from(
        einvoice_sending::SECRET_ENV_PREFIX,
        einvoice_sending::BIND_ENV_PREFIX,
        &mailboxes::SecretRequest {
            reference,
            company_id,
            hosts: vec![host],
        },
    )
}

/// The pause between passes (`POLL_SECONDS`, default 30). Zero is refused: the import task and
/// the main loop would then run their database work back to back.
fn poll_interval(value: Option<&str>) -> anyhow::Result<Duration> {
    let seconds: u64 = value
        .map(str::parse)
        .transpose()
        .context("POLL_SECONDS must be a whole number of seconds")?
        .unwrap_or(30);
    anyhow::ensure!(seconds >= 1, "POLL_SECONDS must be at least 1");
    Ok(Duration::from_secs(seconds))
}

/// Whether the single `IMAP_*` mailbox is polled: it is the fallback of one company, so only that
/// company's own active mailboxes replace it (they would fetch the same mail a second time).
fn fallback_due(company_id: Uuid, active: &[mailboxes::ActiveMailbox]) -> bool {
    !active.iter().any(|m| m.company_id == company_id)
}

async fn company_id(db: &sqlx::PgPool) -> anyhow::Result<Uuid> {
    if let Some(id) = env("HELPDESK_COMPANY_ID") {
        return Ok(Uuid::parse_str(&id)?);
    }
    let ids: Vec<Uuid> = sqlx::query_scalar("SELECT id FROM core.companies LIMIT 2")
        .fetch_all(db)
        .await?;
    match ids.as_slice() {
        [one] => Ok(*one),
        _ => anyhow::bail!("set HELPDESK_COMPANY_ID: there is not exactly one company"),
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| "info,sqlx=warn".into()),
        )
        .init();
    // Answers to meeting invitations in the polled mailboxes go to the calendar (ADR 0126).
    tradocraft_calendar::install_reply_handler();
    let db = PgPoolOptions::new()
        .max_connections(5)
        .connect(&env("DATABASE_URL").context("DATABASE_URL is required")?)
        .await?;
    // One policy for everything that reaches the outside world (ADR 0048): outside live, e-mail is
    // forced to files and the mailbox is not polled unless explicitly opted in.
    let environment = tradocraft_core::environment::EnvironmentConfig::from_env()
        .map_err(|e| anyhow::anyhow!(e))?;
    let requested_transport = env("MAIL_TRANSPORT").unwrap_or_else(|| "files".into());
    let policy = environment.outbound_policy(&requested_transport);
    policy.log_warnings(&requested_transport);
    tracing::info!(
        kind = environment.kind.as_str(),
        name = environment.name.as_deref().unwrap_or("(database name)"),
        "environment"
    );
    // `tradocraft-worker check-mailbox <name>`: a real round trip with a Microsoft 365 mailbox,
    // for an administrator to run once after setting it up. It sends one message, to the mailbox
    // itself, so it runs only in a live environment: the opt-in that allows fetching in a test environment does not cover sending (ADR 0048).
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).map(String::as_str) == Some("check-mailbox") {
        let name = args
            .get(2)
            .context("usage: tradocraft-worker check-mailbox <mailbox name>")?;
        anyhow::ensure!(
            policy.is_unrestricted(),
            "check-mailbox sends a real message, so it runs only in a live environment (ADR 0048: outside one, a mailbox is never used for sending)"
        );
        let report = mailboxes::check_graph_mailbox(
            &db,
            name,
            &GraphClient::new(),
            &mailboxes::env_secret,
            &Default::default(),
        )
        .await?;
        for line in report.lines() {
            println!("{line}");
        }
        anyhow::ensure!(report.ok(), "the check found a problem");
        println!("all steps worked");
        return Ok(());
    }
    let mailer = mailer(&policy.mail_transport)?;
    // PDF reports are rendered with Typst, like in the API.
    let documents = tradocraft_core::DocumentConfig {
        typst_bin: PathBuf::from(env("TYPST_BIN").unwrap_or_else(|| "typst".into())),
        template_dir: PathBuf::from(env("TEMPLATE_DIR").unwrap_or_else(|| "templates".into())),
    };
    let interval = poll_interval(env("POLL_SECONDS").as_deref())?;
    let imap = match env("IMAP_HOST") {
        Some(_) if !policy.inbound_allowed => {
            tracing::warn!(
                "IMAP_HOST ignored: not a live environment, incoming e-mail is not fetched"
            );
            None
        }
        Some(host) => {
            let tls = env("IMAP_TLS").as_deref() != Some("false");
            if !tls {
                check_cleartext_password("IMAP_TLS=false", &host).map_err(anyhow::Error::msg)?;
            }
            Some(ImapConfig {
                host,
                port: env("IMAP_PORT")
                    .map(|p| p.parse())
                    .transpose()?
                    .unwrap_or(993),
                user: env("IMAP_USER").context("IMAP_USER is required")?,
                password: env("IMAP_PASSWORD").context("IMAP_PASSWORD is required")?,
                mailbox: env("IMAP_MAILBOX").unwrap_or_else(|| "INBOX".into()),
                tls,
                company_id: company_id(&db).await?,
                source: None,
            })
        }
        None => {
            tracing::warn!("IMAP_HOST not set: incoming e-mail is not fetched");
            None
        }
    };
    let cooccurrence_every = Duration::from_secs(
        env("COOCCURRENCE_SECONDS")
            .map(|s| s.parse())
            .transpose()?
            .unwrap_or(3600),
    );
    let mut last_cooccurrence: Option<std::time::Instant> = None;
    let heartbeat = tradocraft_core::worker::WorkerInfo {
        started_at: chrono::Utc::now(),
        interval_seconds: i32::try_from(interval.as_secs().max(1)).unwrap_or(i32::MAX),
        version: env!("CARGO_PKG_VERSION").to_string(),
        host: env("HOSTNAME").unwrap_or_else(|| "unknown".into()),
    };
    // Helpdesk mailboxes are only used for sending in a live environment: everywhere else the
    // policy forces files. Fetching follows the same opt-in as IMAP_HOST.
    let live = environment.kind == tradocraft_core::environment::EnvKind::Live;
    let graph = GraphClient::new();
    let calendar_graph = tradocraft_calendar::microsoft::CalendarClient::new();
    let calendar_google = tradocraft_calendar::google::GoogleClient::new();
    // Electronic invoices (ADR 0134): real accounts in a live environment only, and elsewhere the
    // provider's test accounts, when that is switched on.
    let access_point = tradocraft_finance::access_point::Recommand::default();
    let allow_test = tradocraft_core::environment::OutboundPolicy::parse_opt_in(
        env(einvoice_sending::ALLOW_TEST_VAR).as_deref(),
    );
    let einvoice_accounts = einvoice_sending::Accounts::of(environment.kind, allow_test);
    if einvoice_accounts == Some(einvoice_sending::Accounts::Test) {
        tracing::warn!(
            "{} is set: electronic invoices go to the provider's test accounts",
            einvoice_sending::ALLOW_TEST_VAR
        );
    }
    let mut einvoice_verified = einvoice_sending::Verified::default();
    let blobs = tradocraft_core::BlobStore::from_env();
    let mut last_gc: Option<std::time::Instant> = None;
    let gc_every = Duration::from_secs(3600);
    // Imports run in a task of their own (ADR 0067): a 200 000-row import takes minutes and would
    // hold up the mail and the SLA escalation below. The task awaits each pass before it sleeps,
    // so this process never runs two import passes at once. It does not beat: the heartbeat
    // above stays the sign that the main loop is alive. When the process stops, an import that is
    // running is cut off, its transaction rolls back and the job is queued again after five
    // minutes.
    tokio::spawn({
        let db = db.clone();
        let blobs = blobs.clone();
        async move {
            loop {
                let r = tradocraft_imports::run_pending(&db, &blobs).await;
                if r.ran > 0 || r.requeued > 0 || r.abandoned > 0 || r.files_removed > 0 {
                    tracing::info!(
                        ran = r.ran,
                        requeued = r.requeued,
                        abandoned = r.abandoned,
                        files_removed = r.files_removed,
                        "import pass"
                    );
                }
                tokio::time::sleep(interval).await;
            }
        }
    });
    // So do the planning runs (ADR 0108), which take a while in a company with many products. One that
    // is cut off when the process stops rolls back and is done again after ten minutes.
    tokio::spawn({
        let db = db.clone();
        async move {
            loop {
                if let Err(e) = tradocraft_mrp::schedule::run_due(&db).await {
                    tracing::error!(error = ?e, "planning the requirements failed");
                }
                tokio::time::sleep(interval).await;
            }
        }
    });
    tracing::info!(seconds = interval.as_secs(), "worker started");
    let shutdown = tradocraft_core::environment::shutdown_signal();
    tokio::pin!(shutdown);
    loop {
        // First, so that a pass that hangs (a stuck IMAP or SMTP server) stops the beat.
        match tradocraft_core::worker::beat(&db, &heartbeat).await {
            Ok(None) => {}
            Ok(Some(o)) => tracing::warn!(
                from = %o.down_from,
                until = %o.down_until,
                "no worker ran for a while; administrators are notified"
            ),
            Err(e) => tracing::error!(error = ?e, "writing the heartbeat failed"),
        }
        if last_cooccurrence.is_none_or(|t| t.elapsed() >= cooccurrence_every) {
            last_cooccurrence = Some(std::time::Instant::now());
            match tradocraft_sales::cooccurrence::recompute(&db).await {
                Ok(n) => tracing::info!(pairs = n, "product co-occurrence recomputed"),
                Err(e) => tracing::error!(error = ?e, "recomputing product co-occurrence failed"),
            }
        }
        // Read every pass, so a mailbox added or changed in the app is picked up without a restart.
        // `None` when that failed: what depends on the mailboxes then waits for the next pass.
        let active = if live || policy.inbound_allowed {
            match mailboxes::load_active(&db).await {
                Ok(a) => Some(a),
                Err(e) => {
                    tracing::error!(error = ?e, "loading the helpdesk mailboxes failed");
                    None
                }
            }
        } else {
            Some(Vec::new())
        };
        // The single IMAP_* mailbox is the fallback of a company that has no mailbox of its own.
        if let (Some(cfg), Some(active)) = (&imap, &active)
            && fallback_due(cfg.company_id, active)
        {
            match tokio::time::timeout(mailboxes::POLL_TIMEOUT, poll(&db, &blobs, cfg)).await {
                Ok(Ok(polled)) => {
                    for problem in &polled.problems {
                        tracing::warn!(%problem, "fetching mail");
                    }
                    if polled.ingested > 0 {
                        tracing::info!(n = polled.ingested, "e-mails fetched");
                    }
                }
                Ok(Err(e)) => tracing::error!(error = ?e, "IMAP poll failed"),
                Err(_) => tracing::error!("IMAP poll took too long"),
            }
        }
        let active_list = active.as_deref().unwrap_or_default();
        if policy.inbound_allowed && !active_list.is_empty() {
            match mailboxes::poll_all(&db, &blobs, active_list, &graph, &mailboxes::env_secret)
                .await
            {
                0 => {}
                n => tracing::info!(n, "e-mails fetched from helpdesk mailboxes"),
            }
        }
        let by_mailbox =
            live.then(|| mailboxes::transports(active_list, &graph, &mailboxes::env_secret));
        let transports = Transports {
            fallback: &mailer,
            mailboxes: by_mailbox.as_ref(),
        };
        match tradocraft_helpdesk::sla::escalate(&db).await {
            Ok(0) => {}
            Ok(n) => tracing::info!(n, "SLA breaches escalated"),
            Err(e) => tracing::error!(error = ?e, "SLA escalation failed"),
        }
        match tradocraft_helpdesk::sla_notice::send_breach_notices(&db).await {
            Ok(0) => {}
            Ok(n) => tracing::info!(n, "SLA breach notices queued for customers"),
            Err(e) => tracing::error!(error = ?e, "SLA breach notices failed"),
        }
        if let Err(e) = tradocraft_helpdesk::collab::cleanup_presence(&db).await {
            tracing::error!(error = ?e, "presence cleanup failed");
        }
        match tradocraft_fieldservice::contracts::generate_due_visits(&db, tradocraft_core::today())
            .await
        {
            Ok(g) if g.jobs == 0 && g.renewed == 0 => {}
            Ok(g) => tracing::info!(
                jobs = g.jobs,
                renewed = g.renewed,
                "maintenance contracts processed"
            ),
            Err(e) => tracing::error!(error = ?e, "generating contract visits failed"),
        }
        // The depreciation of the months that have ended (ADR 0143), for the companies that have
        // it automatic; each is tried once a day.
        match tradocraft_accounting::assets::run_due(&db, tradocraft_core::today()).await {
            Ok(0) => {}
            Ok(n) => tracing::info!(n, "depreciation posted"),
            Err(e) => tracing::error!(error = ?e, "posting depreciation failed"),
        }
        // The planned stock counts of the day (ADR 0157), one per warehouse with an active plan.
        match tradocraft_inventory::count_plans::run_due(&db, tradocraft_core::today()).await {
            Ok(0) => {}
            Ok(n) => tracing::info!(n, "stock counts planned"),
            Err(e) => tracing::error!(error = ?e, "planning stock counts failed"),
        }
        // One digest mail per recipient for to-dos that are due (ADR 0061). Only queues mail: the
        // outbox below applies the outbound policy (files outside a live environment).
        match tradocraft_todo::send_due_reminders(&db).await {
            Ok(0) => {}
            Ok(n) => tracing::info!(n, "to-do reminders queued"),
            Err(e) => tracing::error!(error = ?e, "queuing to-do reminders failed"),
        }
        // Meeting reminders and the mail for activities that are due (ADR 0124); only queues mail.
        match tradocraft_calendar::send_due_reminders(&db).await {
            Ok(0) => {}
            Ok(n) => tracing::info!(n, "calendar reminders queued"),
            Err(e) => tracing::error!(error = ?e, "queuing calendar reminders failed"),
        }
        // Meetings in the organizers' Microsoft 365 calendars (ADR 0128). Like sending mail, only
        // in a live environment: a test environment must not write to real calendars.
        if live {
            match tradocraft_calendar::microsoft::sync_microsoft(
                &db,
                &calendar_graph,
                &mailboxes::env_secret,
            )
            .await
            {
                Ok(r) if r == Default::default() => {}
                Ok(r) => tracing::info!(
                    written = r.written,
                    answers = r.answers,
                    taken = r.taken,
                    failed = r.failed,
                    "Microsoft 365 calendars synced"
                ),
                Err(e) => tracing::error!(error = ?e, "syncing Microsoft 365 calendars failed"),
            }
            // The same for Google calendars (ADR 0130).
            match tradocraft_calendar::google::sync_google(
                &db,
                &calendar_google,
                &mailboxes::env_secret,
            )
            .await
            {
                Ok(r) if r == Default::default() => {}
                Ok(r) => tracing::info!(
                    written = r.written,
                    answers = r.answers,
                    taken = r.taken,
                    failed = r.failed,
                    "Google calendars synced"
                ),
                Err(e) => tracing::error!(error = ?e, "syncing Google calendars failed"),
            }
        }
        // Electronic invoices to the Peppol access point, and the mail about those that did not
        // arrive (only queued: the outbox below sends it).
        if let Some(accounts) = einvoice_accounts {
            match einvoice_sending::run_due(
                &db,
                &access_point,
                &access_point_secret,
                accounts,
                &mut einvoice_verified,
            )
            .await
            {
                Ok(r) if r == Default::default() => {}
                Ok(r) => tracing::info!(
                    accepted = r.accepted,
                    delivered = r.delivered,
                    failed = r.failed,
                    unknown = r.unknown,
                    accounts_failed = r.accounts_failed,
                    "electronic invoices processed"
                ),
                Err(e) => tracing::error!(error = ?e, "sending electronic invoices failed"),
            }
            if let Err(e) = einvoice_sending::notify(&db, accounts).await {
                tracing::error!(error = ?e, "reporting failed electronic invoices failed");
            }
        }
        // Scheduled report mails (ADR 0065): builds the files and queues the mail; the outbox below
        // sends it, or writes it to a file outside a live environment.
        match tradocraft_reports::schedule::run_due(&db, &blobs, &documents).await {
            Ok(0) => {}
            Ok(n) => tracing::info!(n, "scheduled reports run"),
            Err(e) => tracing::error!(error = ?e, "running scheduled reports failed"),
        }
        // Without the mailbox list every queued mail would look as if its mailbox is gone and be
        // charged an attempt: wait for the next pass.
        if active.is_some() {
            match process_outbox_with(&db, &blobs, &transports, 50).await {
                Ok(0) => {}
                Ok(n) => tracing::info!(n, "e-mails sent"),
                Err(e) => tracing::error!(error = ?e, "sending the outbox failed"),
            }
            match process_system_mail_with(&db, &blobs, &transports, 50).await {
                Ok(0) => {}
                Ok(n) => tracing::info!(n, "system e-mails sent"),
                Err(e) => tracing::error!(error = ?e, "sending system e-mail failed"),
            }
        } else {
            tracing::warn!("outgoing e-mail skipped this pass: the mailboxes are unknown");
        }
        if last_gc.is_none_or(|t| t.elapsed() >= gc_every) {
            last_gc = Some(std::time::Instant::now());
            match tradocraft_helpdesk::portal::remove_unsent_uploads(&db).await {
                Ok(0) => {}
                Ok(n) => tracing::info!(removed = n, "unsent portal uploads removed"),
                Err(e) => tracing::error!(error = ?e, "removing unsent portal uploads failed"),
            }
            match blobs
                .sweep_orphans(&db, Duration::from_secs(24 * 3600))
                .await
            {
                Ok(0) => {}
                Ok(n) => tracing::info!(removed = n, "orphan blob files swept"),
                Err(e) => tracing::error!(error = ?e, "sweeping orphan blob files failed"),
            }
            match tradocraft_chatter::remove_orphans(&db).await {
                Ok(0) => {}
                Ok(n) => tracing::info!(removed = n, "orphan chatter rows removed"),
                Err(e) => tracing::error!(error = ?e, "removing orphan chatter rows failed"),
            }
        }
        tokio::select! {
            _ = tokio::time::sleep(interval) => {}
            _ = &mut shutdown => {
                tracing::info!("stopping");
                return Ok(());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Runs itself again in a process that has the variables, as the real worker does.
    #[test]
    fn a_peppol_key_is_not_a_mailbox_secret() {
        const COMPANY: Uuid = Uuid::from_u128(1);
        const HOST: &str = "app.recommand.eu";
        const INSIDE: &str = "TEST_PEPPOL_KEY_PROCESS";
        if std::env::var_os(INSIDE).is_none() {
            let run = std::process::Command::new(std::env::current_exe().unwrap())
                .args(["--exact", "tests::a_peppol_key_is_not_a_mailbox_secret"])
                .env(INSIDE, "1")
                // Those that must be missing, whatever this process was started with.
                .env_remove("MAILBOX_SECRET_PEPPOL")
                .env_remove("MAILBOX_BIND_PEPPOL")
                .env_remove("EINVOICE_SECRET_SUPPORT")
                .env_remove("EINVOICE_BIND_SUPPORT")
                .env_remove("EINVOICE_BIND_UNBOUND")
                .env("EINVOICE_SECRET_PEPPOL", "key:hush")
                .env("EINVOICE_BIND_PEPPOL", format!("{COMPANY}:{HOST}"))
                .env("EINVOICE_SECRET_UNBOUND", "key:hush")
                .env("MAILBOX_SECRET_SUPPORT", "password")
                .env("MAILBOX_BIND_SUPPORT", format!("{COMPANY}:{HOST}"))
                .output()
                .unwrap();
            let said = String::from_utf8_lossy(&run.stdout);
            assert!(run.status.success() && said.contains("1 passed"), "{said}");
            return;
        }
        // No server, as a calendar or a Graph mailbox asks.
        let mailbox = |reference| {
            mailboxes::env_secret(&mailboxes::SecretRequest {
                reference,
                company_id: COMPANY,
                hosts: vec![],
            })
        };
        let peppol = access_point_secret(COMPANY, "PEPPOL", HOST);
        assert_eq!(peppol.as_deref(), Some("key:hush"));
        assert_eq!(mailbox("PEPPOL"), None);
        // Nor the other way round.
        assert_eq!(mailbox("SUPPORT").as_deref(), Some("password"));
        assert_eq!(access_point_secret(COMPANY, "SUPPORT", HOST), None);
        // Bound to the company and the server.
        assert_eq!(
            access_point_secret(Uuid::from_u128(2), "PEPPOL", HOST),
            None
        );
        assert_eq!(access_point_secret(COMPANY, "PEPPOL", "example.com"), None);
        assert_eq!(access_point_secret(COMPANY, "UNBOUND", HOST), None);
    }

    fn mailbox(company_id: Uuid) -> mailboxes::ActiveMailbox {
        mailboxes::ActiveMailbox {
            id: Uuid::new_v4(),
            company_id,
            name: "Support".into(),
            address: "support@example.test".into(),
            kind: "imap".into(),
            team_id: None,
            inbound_enabled: true,
            secret_ref: "SUPPORT".into(),
            tenant_id: None,
            client_id: None,
            username: Some("support".into()),
            imap_host: Some("imap.example.test".into()),
            imap_port: None,
            imap_tls: true,
            imap_folder: "INBOX".into(),
            smtp_host: None,
            smtp_port: None,
            smtp_security: "starttls".into(),
        }
    }

    #[test]
    fn fallback_mailbox_ignores_other_companies() {
        let own = Uuid::new_v4();
        let other = Uuid::new_v4();
        assert!(fallback_due(own, &[]));
        assert!(fallback_due(own, &[mailbox(other)]));
        assert!(!fallback_due(own, &[mailbox(other), mailbox(own)]));
    }

    #[test]
    fn poll_interval_is_at_least_one_second() {
        assert_eq!(poll_interval(None).unwrap(), Duration::from_secs(30));
        assert_eq!(poll_interval(Some("15")).unwrap(), Duration::from_secs(15));
        assert!(poll_interval(Some("0")).is_err());
        assert!(poll_interval(Some("-1")).is_err());
        assert!(poll_interval(Some("soon")).is_err());
    }
}
