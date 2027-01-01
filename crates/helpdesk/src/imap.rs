//! Polling a mailbox over IMAP (TLS) and turning unread messages into tickets.

use std::cmp::Reverse;
use std::collections::{HashMap, HashSet};
use std::future::Future;
use std::sync::{Arc, LazyLock, Mutex, MutexGuard};
use std::time::Duration;

use anyhow::Context;
use futures::TryStreamExt;
use sqlx::PgPool;
use tokio::net::TcpStream;
use tokio_rustls::rustls::pki_types::ServerName;
use tokio_rustls::rustls::{ClientConfig, RootCertStore};
use tokio_rustls::TlsConnector;
use uuid::Uuid;

use crate::graph::Polled;
use crate::ingest;

/// Per mailbox: how often a message (its UID) that is still unread could not be dealt with. Those
/// are tried after the others, so one bad mail cannot hold up the rest of every pass.
static FAILURES: LazyLock<Mutex<HashMap<String, HashMap<u32, u32>>>> =
    LazyLock::new(Mutex::default);

fn failures() -> MutexGuard<'static, HashMap<String, HashMap<u32, u32>>> {
    FAILURES.lock().unwrap_or_else(|e| e.into_inner())
}

/// Timeout for TCP connection and TLS handshake to an IMAP server.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(30);
/// Timeout for each individual IMAP command (greeting, login, select, search, fetch, store).
const COMMAND_TIMEOUT: Duration = Duration::from_secs(60);
/// Timeout for graceful IMAP logout.
const LOGOUT_TIMEOUT: Duration = Duration::from_secs(10);
/// Maximum unread messages ingested from one mailbox in one pass; the rest follow next pass.
pub const MAX_PER_POLL: usize = 200;
/// Maximum unread UIDs inspected in one pass so oversized/failing messages cannot hide later ones
/// while still bounding per-pass work.
const MAX_LISTED: usize = 1_000;
/// Largest message downloaded over IMAP (matches Microsoft Graph's 35 MiB cap).
pub const MAX_MESSAGE_BYTES: usize = 35 * 1024 * 1024;

#[derive(Debug, Clone, Copy)]
struct ImapLimits {
    connect_timeout: Duration,
    command_timeout: Duration,
    max_per_poll: usize,
    max_listed: usize,
    max_message_bytes: usize,
}

impl Default for ImapLimits {
    fn default() -> Self {
        Self {
            connect_timeout: CONNECT_TIMEOUT,
            command_timeout: COMMAND_TIMEOUT,
            max_per_poll: MAX_PER_POLL,
            max_listed: MAX_LISTED,
            max_message_bytes: MAX_MESSAGE_BYTES,
        }
    }
}

async fn timed<T, F>(limit: Duration, what: &str, fut: F) -> anyhow::Result<T>
where
    F: Future<Output = T>,
{
    tokio::time::timeout(limit, fut)
        .await
        .with_context(|| format!("{what} timed out after {}s", limit.as_secs_f32()))
}

#[derive(Debug, Clone)]
pub struct ImapConfig {
    pub host: String,
    pub port: u16,
    pub user: String,
    pub password: String,
    pub mailbox: String,
    /// TLS (IMAPS). Only disable for a local test server.
    pub tls: bool,
    /// The company whose helpdesk receives the mails.
    pub company_id: Uuid,
    /// The helpdesk mailbox this is (ADR 0054); empty for the worker's `IMAP_*` variables.
    pub source: Option<ingest::Source>,
}

/// Fetches unread messages, ingests each one and marks it as read. Returns the number processed
/// and what had to be skipped.
/// A message is only marked read after it has been stored, so nothing is lost if this fails.
pub async fn poll(
    db: &PgPool,
    blobs: &tradocraft_core::BlobStore,
    cfg: &ImapConfig,
) -> anyhow::Result<Polled> {
    poll_with_limits(db, blobs, cfg, ImapLimits::default()).await
}

async fn poll_with_limits(
    db: &PgPool,
    blobs: &tradocraft_core::BlobStore,
    cfg: &ImapConfig,
    limits: ImapLimits,
) -> anyhow::Result<Polled> {
    let tcp = timed(
        limits.connect_timeout,
        "connecting to IMAP server",
        TcpStream::connect((cfg.host.as_str(), cfg.port)),
    )
    .await?
    .context("connecting to IMAP server")?;
    if !cfg.tls {
        return fetch_unseen(db, blobs, cfg, async_imap::Client::new(tcp), limits).await;
    }
    let mut roots = RootCertStore::empty();
    roots.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
    // Named explicitly: aws-lc-rs offers post-quantum key exchange.
    let provider = tokio_rustls::rustls::crypto::aws_lc_rs::default_provider();
    let config = ClientConfig::builder_with_provider(Arc::new(provider))
        .with_safe_default_protocol_versions()
        .context("setting up TLS")?
        .with_root_certificates(roots)
        .with_no_client_auth();
    let tls = TlsConnector::from(Arc::new(config));
    let stream = timed(
        limits.connect_timeout,
        "TLS handshake with IMAP server",
        tls.connect(ServerName::try_from(cfg.host.clone())?, tcp),
    )
    .await?
    .context("TLS handshake with IMAP server")?;
    fetch_unseen(db, blobs, cfg, async_imap::Client::new(stream), limits).await
}

async fn fetch_unseen<T>(
    db: &PgPool,
    blobs: &tradocraft_core::BlobStore,
    cfg: &ImapConfig,
    mut client: async_imap::Client<T>,
    limits: ImapLimits,
) -> anyhow::Result<Polled>
where
    T: tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin + std::fmt::Debug + Send,
{
    timed(
        limits.command_timeout,
        "reading IMAP greeting",
        client.read_response(),
    )
    .await?
    .context("no IMAP greeting")?
    .context("reading IMAP greeting")?;
    let mut session = timed(
        limits.command_timeout,
        "IMAP login",
        client.login(&cfg.user, &cfg.password),
    )
    .await?
    .map_err(|(e, _)| e)
    .context("IMAP login")?;
    timed(
        limits.command_timeout,
        "IMAP select",
        session.select(&cfg.mailbox),
    )
    .await??;

    let mut uids: Vec<u32> = timed(
        limits.command_timeout,
        "IMAP UID SEARCH",
        session.uid_search("UNSEEN"),
    )
    .await??
    .into_iter()
    .collect();
    // Inspect the newest unread UIDs first so old oversized/failing unread
    // messages cannot starve newly arriving mail when capping per-pass work. Messages that
    // failed before go last.
    let mailbox = format!("{}:{}/{}/{}", cfg.host, cfg.port, cfg.user, cfg.mailbox);
    {
        let mut all = failures();
        let failed = all.entry(mailbox.clone()).or_default();
        let unread: HashSet<u32> = uids.iter().copied().collect();
        failed.retain(|uid, _| unread.contains(uid));
        uids.sort_unstable_by_key(|uid| (failed.get(uid).copied().unwrap_or(0), Reverse(*uid)));
    }
    if uids.len() > limits.max_listed {
        tracing::info!(
            total = uids.len(),
            cap = limits.max_listed,
            "capping inspected IMAP unread UIDs for this pass"
        );
        uids.truncate(limits.max_listed);
    }

    let mut out = Polled {
        complete: true,
        ..Polled::default()
    };
    let too_large = format!(
        "an e-mail is larger than {} MB and was left unread",
        limits.max_message_bytes / 1024 / 1024
    );
    for uid in uids {
        if out.ingested >= limits.max_per_poll {
            tracing::info!(
                cap = limits.max_per_poll,
                "reached IMAP per-pass message cap; remaining messages follow next pass"
            );
            break;
        }
        // Counted before it is tried: an error or a stalled download ends the pass here.
        *failures()
            .entry(mailbox.clone())
            .or_default()
            .entry(uid)
            .or_default() += 1;
        let uid_str = uid.to_string();
        // Check RFC822.SIZE before downloading the body so oversized messages cannot OOM the worker.
        let size_fetches: Vec<_> = timed(
            limits.command_timeout,
            "IMAP UID FETCH RFC822.SIZE",
            async {
                let stream = session.uid_fetch(&uid_str, "RFC822.SIZE").await?;
                stream.try_collect().await
            },
        )
        .await??;
        let reported_size = size_fetches.iter().filter_map(|f| f.size).max();
        if let Some(size) = reported_size
            && size as usize > limits.max_message_bytes
        {
            tracing::warn!(
                uid,
                size,
                limit = limits.max_message_bytes,
                "skipping oversized IMAP e-mail; it stays unread"
            );
            out.problems.push(too_large.clone());
            continue;
        }

        // Request at most `max_message_bytes + 1` bytes via RFC 3501 partial fetch so even a
        // server that omits or understates RFC822.SIZE cannot cause unbounded memory allocation.
        let body_query = format!(
            "BODY.PEEK[]<0.{}>",
            limits.max_message_bytes.saturating_add(1)
        );
        let fetched: Vec<_> = timed(limits.command_timeout, "IMAP UID FETCH BODY", async {
            let stream = session.uid_fetch(&uid_str, &body_query).await?;
            stream.try_collect().await
        })
        .await??;
        for f in &fetched {
            let Some(raw) = f.body() else { continue };
            if raw.len() > limits.max_message_bytes {
                tracing::warn!(
                    uid,
                    size = raw.len(),
                    limit = limits.max_message_bytes,
                    "skipping oversized IMAP e-mail body; it stays unread"
                );
                out.problems.push(too_large.clone());
                continue;
            }
            match ingest::ingest_from(db, blobs, cfg.company_id, raw, cfg.source).await {
                Ok(ingest::Ingested::Ticket(r)) => {
                    tracing::info!(ticket = %r.ticket_number, new = r.new_ticket, "e-mail ingested")
                }
                Ok(ingest::Ingested::CalendarReply(outcome)) => {
                    tracing::info!(?outcome, "answer to a meeting invitation read")
                }
                Err(e) => {
                    tracing::error!(uid, error = ?e, "could not ingest e-mail; it stays unread");
                    out.problems.push(
                        "an e-mail could not be turned into a ticket (see the worker log)".into(),
                    );
                    continue;
                }
            }
            let _: Vec<_> = timed(limits.command_timeout, "IMAP UID STORE", async {
                let stream = session.uid_store(&uid_str, "+FLAGS (\\Seen)").await?;
                stream.try_collect().await
            })
            .await??;
            out.ingested += 1;
            if let Some(failed) = failures().get_mut(&mailbox) {
                failed.remove(&uid);
            }
        }
    }
    let _ = tokio::time::timeout(LOGOUT_TIMEOUT, session.logout()).await;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Mutex;
    use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
    use tokio::net::TcpListener;

    fn dummy_pool() -> PgPool {
        sqlx::postgres::PgPoolOptions::new()
            .connect_lazy("postgres://tradocraft:tradocraft@127.0.0.1:1/tradocraft")
            .unwrap()
    }

    fn test_cfg(port: u16) -> ImapConfig {
        ImapConfig {
            host: "127.0.0.1".into(),
            port,
            user: "u".into(),
            password: "p".into(),
            mailbox: "INBOX".into(),
            tls: false,
            company_id: Uuid::now_v7(),
            source: None,
        }
    }

    #[tokio::test]
    async fn stalled_imap_server_times_out_during_greeting() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let server = tokio::spawn(async move {
            let (_socket, _) = listener.accept().await.unwrap();
            tokio::time::sleep(Duration::from_secs(10)).await;
        });

        let limits = ImapLimits {
            connect_timeout: Duration::from_secs(1),
            command_timeout: Duration::from_millis(150),
            ..ImapLimits::default()
        };
        let blobs = tradocraft_core::BlobStore::temp_for_tests();
        let started = std::time::Instant::now();
        let err = poll_with_limits(&dummy_pool(), &blobs, &test_cfg(port), limits)
            .await
            .unwrap_err();
        assert!(
            format!("{err:#}").contains("timed out"),
            "expected timeout error, got: {err:#}"
        );
        assert!(started.elapsed() < Duration::from_secs(2));
        server.abort();
    }

    #[tokio::test]
    async fn oversized_message_is_skipped_without_fetching_body_and_list_is_capped() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let body_requested = Arc::new(AtomicBool::new(false));
        let checked_uids = Arc::new(Mutex::new(Vec::<u32>::new()));
        let body_flag = body_requested.clone();
        let uids_log = checked_uids.clone();

        let server = tokio::spawn(async move {
            for _pass in 0..2 {
                let (socket, _) = listener.accept().await.unwrap();
                let (reader, mut writer) = socket.into_split();
                let mut lines = BufReader::new(reader).lines();
                writer.write_all(b"* OK mock IMAP ready\r\n").await.unwrap();
                while let Ok(Some(line)) = lines.next_line().await {
                    let mut parts = line.splitn(2, ' ');
                    let tag = parts.next().unwrap_or("A0");
                    let rest = parts.next().unwrap_or("");
                    let upper = rest.to_ascii_uppercase();
                    if upper.starts_with("LOGIN ") {
                        writer
                            .write_all(format!("{tag} OK LOGIN completed\r\n").as_bytes())
                            .await
                            .unwrap();
                    } else if upper.starts_with("SELECT ") {
                        writer
                            .write_all(
                                format!("* 5 EXISTS\r\n{tag} OK [READ-WRITE] SELECT completed\r\n")
                                    .as_bytes(),
                            )
                            .await
                            .unwrap();
                    } else if upper.starts_with("UID SEARCH") {
                        writer
                            .write_all(
                                format!("* SEARCH 10 20 30 40 50\r\n{tag} OK SEARCH completed\r\n")
                                    .as_bytes(),
                            )
                            .await
                            .unwrap();
                    } else if upper.contains("BODY.PEEK") {
                        body_flag.store(true, Ordering::SeqCst);
                        writer
                            .write_all(format!("{tag} NO should not fetch body\r\n").as_bytes())
                            .await
                            .unwrap();
                    } else if upper.contains("RFC822.SIZE") {
                        if let Some(uid) = rest
                            .split_whitespace()
                            .nth(2)
                            .and_then(|s| s.parse::<u32>().ok())
                        {
                            uids_log.lock().unwrap().push(uid);
                        }
                        writer
                            .write_all(
                                format!(
                                    "* 1 FETCH (RFC822.SIZE 9999)\r\n{tag} OK FETCH completed\r\n"
                                )
                                .as_bytes(),
                            )
                            .await
                            .unwrap();
                    } else if upper.starts_with("LOGOUT") {
                        writer
                            .write_all(format!("* BYE\r\n{tag} OK LOGOUT completed\r\n").as_bytes())
                            .await
                            .unwrap();
                        break;
                    } else {
                        writer
                            .write_all(format!("{tag} OK\r\n").as_bytes())
                            .await
                            .unwrap();
                    }
                }
            }
        });

        let limits = ImapLimits {
            connect_timeout: Duration::from_secs(2),
            command_timeout: Duration::from_secs(2),
            max_per_poll: 200,
            max_listed: 3,
            max_message_bytes: 128,
        };
        let blobs = tradocraft_core::BlobStore::temp_for_tests();
        let cfg = test_cfg(port);
        let polled = poll_with_limits(&dummy_pool(), &blobs, &cfg, limits)
            .await
            .unwrap();
        assert_eq!(polled.ingested, 0);
        assert_eq!(polled.problems.len(), 3, "the mailbox page shows them");
        assert!(
            !body_requested.load(Ordering::SeqCst),
            "BODY.PEEK[] must not be fetched for oversized messages"
        );
        assert_eq!(
            *checked_uids.lock().unwrap(),
            vec![50, 40, 30],
            "should inspect the newest max_listed (3) UIDs so old oversized mail cannot starve new mail"
        );
        poll_with_limits(&dummy_pool(), &blobs, &cfg, limits)
            .await
            .unwrap();
        assert_eq!(
            checked_uids.lock().unwrap()[3..],
            [20, 10, 50],
            "mail that failed before goes last"
        );
        server.await.unwrap();
    }

    #[tokio::test]
    async fn understated_size_uses_bounded_partial_fetch_and_skips_oversized_body() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let saw_bounded_fetch = Arc::new(AtomicBool::new(false));
        let saw_store = Arc::new(AtomicBool::new(false));
        let bounded_flag = saw_bounded_fetch.clone();
        let store_flag = saw_store.clone();

        let server = tokio::spawn(async move {
            let (socket, _) = listener.accept().await.unwrap();
            let (reader, mut writer) = socket.into_split();
            let mut lines = BufReader::new(reader).lines();
            writer.write_all(b"* OK mock IMAP ready\r\n").await.unwrap();
            while let Ok(Some(line)) = lines.next_line().await {
                let mut parts = line.splitn(2, ' ');
                let tag = parts.next().unwrap_or("A0");
                let rest = parts.next().unwrap_or("");
                let upper = rest.to_ascii_uppercase();
                if upper.starts_with("LOGIN ") {
                    writer
                        .write_all(format!("{tag} OK LOGIN completed\r\n").as_bytes())
                        .await
                        .unwrap();
                } else if upper.starts_with("SELECT ") {
                    writer
                        .write_all(
                            format!("* 1 EXISTS\r\n{tag} OK [READ-WRITE] SELECT completed\r\n")
                                .as_bytes(),
                        )
                        .await
                        .unwrap();
                } else if upper.starts_with("UID SEARCH") {
                    writer
                        .write_all(
                            format!("* SEARCH 100\r\n{tag} OK SEARCH completed\r\n").as_bytes(),
                        )
                        .await
                        .unwrap();
                } else if upper.contains("RFC822.SIZE") {
                    // Server understates size as 10 bytes even though actual body exceeds 128 bytes.
                    writer
                        .write_all(
                            format!("* 1 FETCH (RFC822.SIZE 10)\r\n{tag} OK FETCH completed\r\n")
                                .as_bytes(),
                        )
                        .await
                        .unwrap();
                } else if upper.contains("BODY.PEEK[]<0.129>") {
                    bounded_flag.store(true, Ordering::SeqCst);
                    let payload = "x".repeat(129);
                    writer
                        .write_all(
                            format!(
                                "* 1 FETCH (BODY[]<0> {{129}}\r\n{payload})\r\n{tag} OK FETCH completed\r\n"
                            )
                            .as_bytes(),
                        )
                        .await
                        .unwrap();
                } else if upper.starts_with("UID STORE") {
                    store_flag.store(true, Ordering::SeqCst);
                    writer
                        .write_all(format!("{tag} OK STORE completed\r\n").as_bytes())
                        .await
                        .unwrap();
                } else if upper.starts_with("LOGOUT") {
                    writer
                        .write_all(format!("* BYE\r\n{tag} OK LOGOUT completed\r\n").as_bytes())
                        .await
                        .unwrap();
                    break;
                } else {
                    writer
                        .write_all(format!("{tag} OK\r\n").as_bytes())
                        .await
                        .unwrap();
                }
            }
        });

        let limits = ImapLimits {
            connect_timeout: Duration::from_secs(2),
            command_timeout: Duration::from_secs(2),
            max_per_poll: 200,
            max_listed: 10,
            max_message_bytes: 128,
        };
        let blobs = tradocraft_core::BlobStore::temp_for_tests();
        let polled = poll_with_limits(&dummy_pool(), &blobs, &test_cfg(port), limits)
            .await
            .unwrap();
        assert_eq!((polled.ingested, polled.problems.len()), (0, 1));
        assert!(
            saw_bounded_fetch.load(Ordering::SeqCst),
            "expected RFC 3501 partial fetch BODY.PEEK[]<0.129>"
        );
        assert!(
            !saw_store.load(Ordering::SeqCst),
            "oversized message must not be marked \\Seen"
        );
        server.await.unwrap();
    }

    #[tokio::test]
    async fn partial_fetch_response_exposes_body_bytes() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let server = tokio::spawn(async move {
            let (socket, _) = listener.accept().await.unwrap();
            let (reader, mut writer) = socket.into_split();
            let mut lines = BufReader::new(reader).lines();
            writer.write_all(b"* OK mock IMAP ready\r\n").await.unwrap();
            while let Ok(Some(line)) = lines.next_line().await {
                let mut parts = line.splitn(2, ' ');
                let tag = parts.next().unwrap_or("A0");
                let rest = parts.next().unwrap_or("");
                let upper = rest.to_ascii_uppercase();
                if upper.starts_with("LOGIN ") {
                    writer
                        .write_all(format!("{tag} OK LOGIN completed\r\n").as_bytes())
                        .await
                        .unwrap();
                } else if upper.contains("BODY.PEEK[]<0.129>") {
                    writer
                        .write_all(
                            format!(
                                "* 1 FETCH (BODY[]<0> {{5}}\r\nhello)\r\n{tag} OK FETCH completed\r\n"
                            )
                            .as_bytes(),
                        )
                        .await
                        .unwrap();
                } else if upper.starts_with("LOGOUT") {
                    writer
                        .write_all(format!("* BYE\r\n{tag} OK LOGOUT completed\r\n").as_bytes())
                        .await
                        .unwrap();
                    break;
                } else {
                    writer
                        .write_all(format!("{tag} OK\r\n").as_bytes())
                        .await
                        .unwrap();
                }
            }
        });

        let tcp = TcpStream::connect(("127.0.0.1", port)).await.unwrap();
        let mut client = async_imap::Client::new(tcp);
        client.read_response().await.unwrap().unwrap();
        let mut session = client.login("u", "p").await.map_err(|(e, _)| e).unwrap();
        let fetched: Vec<_> = session
            .uid_fetch("100", "BODY.PEEK[]<0.129>")
            .await
            .unwrap()
            .try_collect()
            .await
            .unwrap();
        assert_eq!(fetched.len(), 1);
        assert_eq!(fetched[0].body(), Some(b"hello".as_slice()));
        let _ = session.logout().await;
        server.await.unwrap();
    }
}
