use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use anyhow::Context;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use tracing_subscriber::EnvFilter;
use tradocraft_core::auth::AuthConfig;
use tradocraft_core::cors::{origin_of, CorsConfig};
use tradocraft_core::environment::{EnvKind, EnvironmentConfig};
use tradocraft_core::{AppState, DocumentConfig};
use tradocraft_portal_api::limit::IpNet;
use tradocraft_portal_api::PortalConfig;

fn env(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|v| !v.trim().is_empty())
}

fn env_number<T: std::str::FromStr>(name: &str, default: T) -> anyhow::Result<T> {
    match env(name) {
        Some(v) => v
            .trim()
            .parse()
            .map_err(|_| anyhow::anyhow!("{name} must be a whole number, got {v}")),
        None => Ok(default),
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| "info,sqlx=warn".into()),
        )
        .init();

    let environment = EnvironmentConfig::from_env().map_err(|e| anyhow::anyhow!(e))?;

    // Its own connection string, so this server can use a database role with fewer rights than
    // the staff API; and its own small pool, so a flood here cannot take the office's connections.
    let database_url = match env("PORTAL_DATABASE_URL") {
        Some(url) => url,
        None => {
            let url =
                env("DATABASE_URL").context("PORTAL_DATABASE_URL or DATABASE_URL is required")?;
            tracing::warn!(
                "PORTAL_DATABASE_URL is not set; falling back to DATABASE_URL \
                 (configure a least-privilege portal database role in production, ADR 0050)"
            );
            url
        }
    };
    let request_timeout_seconds: u64 = env_number("PORTAL_REQUEST_TIMEOUT_SECONDS", 30)?;
    // The database stops a statement when its request has timed out: nobody waits for the answer,
    // and it would keep one of the few connections. 0 would mean no limit.
    let options: PgConnectOptions = database_url.parse()?;
    let db = PgPoolOptions::new()
        .max_connections(env_number("PORTAL_DB_MAX_CONNECTIONS", 5)?)
        .acquire_timeout(Duration::from_secs(5))
        .connect_with(options.options([(
            "statement_timeout",
            format!("{}s", request_timeout_seconds.max(1)),
        )]))
        .await?;
    // No migrations here: the staff API owns the schema and must have started first. It also
    // grants the portal's own database role its rights.
    use tradocraft_core::portal_role::{rights_of_current_role, Rights};
    match rights_of_current_role(&db).await? {
        Rights::Granted => {}
        Rights::Full => tracing::warn!(
            "the portal server's database role owns the tables: a flaw in a customer-facing route \
             could reach staff data (create a portal role, ADR 0050)"
        ),
        Rights::Missing { role } => anyhow::bail!(
            "database role {role} has no rights on the portal tables: start the staff API (or run \
             `tradocraft-api migrate`) with PORTAL_DB_ROLE={role}, then start this server again"
        ),
    }

    let addr: SocketAddr = env("PORTAL_BIND_ADDR")
        .unwrap_or_else(|| "127.0.0.1:8090".into())
        .parse()
        .context("PORTAL_BIND_ADDR must look like 127.0.0.1:8090")?;

    // The portal's own origin(s): as configured, else where the companies say their portal is
    // (the address the login e-mail links to).
    let cors = match env("PORTAL_ALLOWED_ORIGINS") {
        Some(list) => {
            CorsConfig::parse(&list).map_err(|e| anyhow::anyhow!("PORTAL_ALLOWED_ORIGINS: {e}"))?
        }
        None => {
            let urls: Vec<String> = sqlx::query_scalar(
                "SELECT portal_url FROM core.companies WHERE coalesce(portal_url, '') <> ''",
            )
            .fetch_all(&db)
            .await
            .context(
                "reading the companies' portal_url (has the staff API migrated this database?)",
            )?;
            let mut origins: Vec<String> = Vec::new();
            for url in &urls {
                match origin_of(url) {
                    Some(o) if !origins.contains(&o) => origins.push(o),
                    Some(_) => {}
                    None => tracing::warn!("ignoring portal_url {url}: not an http(s) address"),
                }
            }
            CorsConfig::Origins(origins)
        }
    };
    match &cors {
        CorsConfig::Any if environment.kind == EnvKind::Live => anyhow::bail!(
            "PORTAL_ALLOWED_ORIGINS=* is refused in a live environment; \
             list the portal origin(s) explicitly"
        ),
        CorsConfig::Any => tracing::warn!(
            "CORS: any browser origin is answered (PORTAL_ALLOWED_ORIGINS=*); \
             for test and tutorial environments only"
        ),
        // Only the staff API's development default; the portal builds its list from origins.
        CorsConfig::Loopback => tracing::info!("CORS: browser pages of this machine are answered"),
        CorsConfig::Origins(o) if o.is_empty() => anyhow::bail!(
            "no portal origin is known: set portal_url on the company (Settings) or \
             PORTAL_ALLOWED_ORIGINS, e.g. https://portal.example.com"
        ),
        CorsConfig::Origins(o) => tracing::info!(origins = ?o, "CORS: allowed browser origins"),
    }

    let trusted_proxies = env("PORTAL_TRUSTED_PROXIES")
        .unwrap_or_default()
        .split(',')
        .filter(|s| !s.trim().is_empty())
        .map(IpNet::parse)
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| anyhow::anyhow!("PORTAL_TRUSTED_PROXIES: {e}"))?;
    if trusted_proxies.is_empty() {
        tracing::info!(
            "no PORTAL_TRUSTED_PROXIES: X-Forwarded-For is ignored and limits count per \
             connecting address (behind a reverse proxy that is the proxy itself)"
        );
    }

    let config = PortalConfig {
        cors,
        per_minute: env_number("PORTAL_RATE_PER_MINUTE", 300)?,
        login_per_minute: env_number("PORTAL_LOGIN_RATE_PER_MINUTE", 10)?,
        trusted_proxies,
        request_timeout: Duration::from_secs(request_timeout_seconds),
    };

    let state = AppState {
        db,
        // Staff cannot sign in through this server, however it is configured.
        auth: Arc::new(AuthConfig::Disabled),
        documents: Arc::new(DocumentConfig {
            typst_bin: PathBuf::from(env("TYPST_BIN").unwrap_or_else(|| "typst".into())),
            template_dir: PathBuf::from(env("TEMPLATE_DIR").unwrap_or_else(|| "templates".into())),
        }),
        live_events: tradocraft_core::live_events::LiveEvents::new(),
        blobs: Arc::new(tradocraft_core::BlobStore::from_env()),
    };
    let listener = tokio::net::TcpListener::bind(addr).await?;
    tracing::info!(
        per_minute = config.per_minute,
        login_per_minute = config.login_per_minute,
        "customer portal server listening on http://{addr}"
    );
    axum::serve(
        listener,
        tradocraft_portal_api::app(state, config)
            .into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(tradocraft_core::environment::shutdown_signal())
    .await?;
    Ok(())
}
