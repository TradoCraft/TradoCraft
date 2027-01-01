use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use anyhow::Context;
use sqlx::postgres::PgPoolOptions;
use tracing_subscriber::EnvFilter;
use tradocraft_api::ApiGuardConfig;
use tradocraft_core::auth::AuthConfig;
use tradocraft_core::cors::CorsConfig;
use tradocraft_core::environment::EnvKind;
use tradocraft_core::identity::{IdentityProviders, IdpSettings, ProviderConfig};
use tradocraft_core::rate_limit::parse_trusted_proxies;
use tradocraft_core::{AppState, DocumentConfig};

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

/// Give the portal server's database role its rights, after the migrations made its tables.
async fn grant_portal_role(db: &sqlx::PgPool) -> anyhow::Result<()> {
    use tradocraft_core::portal_role::{apply_if_present, Outcome, DEFAULT_ROLE};
    let configured = env("PORTAL_DB_ROLE");
    let role = configured.as_deref().unwrap_or(DEFAULT_ROLE);
    match apply_if_present(db, role)
        .await
        .with_context(|| format!("granting the portal database role {role}"))?
    {
        Outcome::Granted => tracing::info!(role, "portal database role granted its rights"),
        Outcome::NoSuchRole if configured.is_some() => {
            tracing::warn!(role, "PORTAL_DB_ROLE names a role that does not exist")
        }
        Outcome::NoSuchRole => {}
    }
    Ok(())
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // `tradocraft-api openapi` prints the OpenAPI document (used to generate the Dart client).
    if std::env::args().nth(1).as_deref() == Some("openapi") {
        println!(
            "{}",
            serde_json::to_string_pretty(&tradocraft_api::openapi())?
        );
        return Ok(());
    }

    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| "info,sqlx=warn".into()),
        )
        .init();

    // `tradocraft-api migrate` applies the pending migrations and exits (used by `envctl clone`
    // so a clone is brought to this binary's schema before it is scrubbed and before any listener
    // starts).
    if std::env::args().nth(1).as_deref() == Some("migrate") {
        let url = env("DATABASE_URL").context("DATABASE_URL is required")?;
        let db = PgPoolOptions::new()
            .max_connections(2)
            .connect(&url)
            .await?;
        tradocraft_api::run_migrations(&db)
            .await
            .context("running migrations")?;
        grant_portal_role(&db).await?;
        tracing::info!("migrations applied");
        return Ok(());
    }

    // Fail fast on a bad APP_ENV_KIND, before touching the database.
    let environment = tradocraft_core::environment::EnvironmentConfig::from_env()
        .map_err(|e| anyhow::anyhow!(e))?;

    // The API only queues e-mail (the worker sends it) and never polls a mailbox; the banner makes
    // the policy visible for this instance too (ADR 0048).
    let requested_transport = env("MAIL_TRANSPORT").unwrap_or_else(|| "files".into());
    environment
        .outbound_policy(&requested_transport)
        .log_warnings(&requested_transport);

    let database_url = env("DATABASE_URL").context("DATABASE_URL is required")?;
    let db = PgPoolOptions::new()
        .max_connections(20)
        .connect(&database_url)
        .await?;
    tradocraft_api::run_migrations(&db)
        .await
        .context("running migrations")?;
    grant_portal_role(&db).await?;

    let auth_mode = env("AUTH_MODE").unwrap_or_else(|| "oidc".into());
    let addr: SocketAddr = env("BIND_ADDR")
        .unwrap_or_else(|| "127.0.0.1:8080".into())
        .parse()
        .context("BIND_ADDR must look like 127.0.0.1:8080")?;

    // Development authentication trusts a client-supplied header, so it may only run where
    // nobody else can reach it: on loopback, or when explicitly acknowledged (e.g. a container
    // whose published port is bound to the host's loopback).
    if auth_mode == "dev" {
        let acknowledged = env("ALLOW_INSECURE_DEV_AUTH").as_deref() == Some("true");
        for w in tradocraft_core::auth::dev_auth_startup(addr, acknowledged)
            .map_err(|e| anyhow::anyhow!(e))?
        {
            tracing::warn!("{w}");
        }
    }

    if env("SEED_DEV_DATA").as_deref() == Some("true") {
        anyhow::ensure!(
            auth_mode == "dev",
            "SEED_DEV_DATA=true creates well-known demo users and requires AUTH_MODE=dev"
        );
    }
    if env("SEED_DEV_DATA").as_deref() == Some("true") {
        let created = tradocraft_api::seed_if_empty(&db).await?;
        if created {
            tracing::info!("development seed data loaded");
        }
        // Extra demo data kept outside the repository; only together with the development seed.
        // Every start runs the files that have not run yet, so a failed one is retried.
        if let Some(dir) = env("EXTRA_SEED_DIR") {
            let ran =
                tradocraft_api::load_extra_seed(&db, std::path::Path::new(&dir), !created).await?;
            tracing::info!(files = ?ran, "extra seed data loaded from {dir}");
        }
    }

    // Plain-http and internal identity provider URLs are for local development and tests only.
    let allow_insecure_idp = env("ALLOW_INSECURE_IDP_URLS").as_deref() == Some("true");
    if let Some(warning) = tradocraft_core::identity::insecure_idp_urls_startup(
        allow_insecure_idp,
        &auth_mode,
        addr,
        environment.kind,
    )
    .map_err(|e| anyhow::anyhow!(e))?
    {
        tracing::warn!("{warning}");
    }
    let mfa = tradocraft_core::auth::MfaPolicy::from_env()?;
    let idp_settings = IdpSettings {
        mfa,
        allow_insecure_urls: allow_insecure_idp,
        ..IdpSettings::default()
    };

    let auth = match auth_mode.as_str() {
        "dev" => {
            // Warned above (dev_auth_startup).
            AuthConfig::Dev {
                default_email: env("DEV_DEFAULT_USER"),
            }
        }
        "oidc" => {
            // OIDC_ISSUER/OIDC_AUDIENCE are the optional read-only fallback provider (ADR 0055);
            // more providers come from the database.
            let env_provider = match (env("OIDC_ISSUER"), env("OIDC_AUDIENCE")) {
                (Some(i), Some(a)) => Some(ProviderConfig::from_env(&i, &a).with_client(
                    env("OIDC_CLIENT_ID").as_deref(),
                    env("OIDC_SCOPES").as_deref(),
                )),
                (None, None) => None,
                _ => anyhow::bail!("OIDC_ISSUER and OIDC_AUDIENCE must be set together"),
            };
            let providers = IdentityProviders::new(idp_settings.clone(), env_provider);
            providers
                .reload(&db)
                .await
                .context("loading identity providers")?;
            if providers.enabled().is_empty() {
                tracing::warn!(
                    "no identity provider is configured: every request answers 401 \
                     (bootstrap still works with BOOTSTRAP_TOKEN)"
                );
            }
            AuthConfig::Oidc(providers)
        }
        other => anyhow::bail!("unknown AUTH_MODE {other} (expected oidc or dev)"),
    };

    // Browser origins that may call the API (ADR 0050, ADR 0092). Development answers pages served
    // from this machine only (a page on the internet must not reach a developer's local API with
    // the trusted X-Dev-User header); with real sign-in only the listed ones are answered. Every
    // origin is refused with dev authentication and in a live environment. Native clients send no
    // Origin header.
    let cors = CorsConfig::for_api(
        env("CORS_ALLOWED_ORIGINS").as_deref(),
        auth_mode == "dev",
        environment.kind == tradocraft_core::environment::EnvKind::Live,
    )
    .map_err(|e| anyhow::anyhow!("CORS_ALLOWED_ORIGINS: {e}"))?;
    match &cors {
        CorsConfig::Any => tracing::warn!(
            "CORS: every browser origin is answered (CORS_ALLOWED_ORIGINS=*); \
             for test and tutorial environments only"
        ),
        CorsConfig::Loopback => tracing::info!(
            "CORS: browser pages served from this machine are answered; set CORS_ALLOWED_ORIGINS for others"
        ),
        CorsConfig::Origins(o) if o.is_empty() => tracing::info!(
            "CORS: no browser origin is answered; set CORS_ALLOWED_ORIGINS for the web app"
        ),
        CorsConfig::Origins(o) => tracing::info!(origins = ?o, "CORS: allowed browser origins"),
    }

    let documents = DocumentConfig {
        typst_bin: PathBuf::from(env("TYPST_BIN").unwrap_or_else(|| "typst".into())),
        template_dir: PathBuf::from(env("TEMPLATE_DIR").unwrap_or_else(|| "templates".into())),
    };

    let auth = Arc::new(auth);
    // Other instances follow admin changes of the identity providers within a minute.
    tradocraft_core::identity::spawn_reload(
        auth.clone(),
        db.clone(),
        std::time::Duration::from_secs(60),
    );
    let live_events = tradocraft_core::live_events::LiveEvents::new();
    let _inbound_events = tradocraft_helpdesk::inbound_events::start(&db, live_events.clone())
        .await
        .context("subscribing to Helpdesk inbound events")?;
    let state = AppState {
        db,
        auth,
        documents: Arc::new(documents),
        live_events: live_events.clone(),
        blobs: Arc::new(tradocraft_core::BlobStore::from_env()),
    };
    let listener = tokio::net::TcpListener::bind(addr).await?;
    tracing::info!(
        kind = environment.kind.as_str(),
        name = environment.name.as_deref().unwrap_or("(database name)"),
        "environment"
    );
    let bound_addr = listener.local_addr()?;
    if let Some(path) = env("TRADOCRAFT_READY_FILE") {
        use std::io::Write;

        let path = std::path::absolute(path).context("resolving launcher address path")?;
        let parent = path
            .parent()
            .context("launcher address path needs a parent")?;
        let mut temporary = tempfile::NamedTempFile::new_in(parent)?;
        write!(temporary, "{bound_addr}").context("writing launcher address")?;
        // Close the writer before publishing the address on Windows.
        let temporary = temporary.into_temp_path();
        temporary
            .persist(path)
            .context("publishing launcher address")?;
    }
    let trusted_proxies = parse_trusted_proxies(&env("API_TRUSTED_PROXIES").unwrap_or_default())
        .map_err(|e| anyhow::anyhow!("API_TRUSTED_PROXIES: {e}"))?;
    let api_guard = ApiGuardConfig {
        public_per_minute: env_number("API_PUBLIC_RATE_PER_MINUTE", 300)?,
        auth_per_minute: env_number("API_AUTH_RATE_PER_MINUTE", 10)?,
        trusted_proxies,
        request_timeout: Duration::from_secs(env_number("API_REQUEST_TIMEOUT_SECONDS", 60)?),
        enable_docs: env("API_ENABLE_DOCS").as_deref() == Some("true"),
    };
    if environment.kind != EnvKind::Live || api_guard.enable_docs {
        tracing::info!("listening on http://{bound_addr} (API docs at /docs)");
    } else {
        tracing::info!("listening on http://{bound_addr}");
    }
    // The VIES lookup is an outbound call: live environments only (ADR 0048, ADR 0058).
    let vies = tradocraft_core::vies::ViesConfig::for_environment(&environment);
    axum::serve(
        listener,
        tradocraft_api::app_with_guard(
            state,
            environment,
            tradocraft_core::companies::BootstrapConfig::from_env(),
            &cors,
            idp_settings,
            vies,
            api_guard,
        )
        .into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(async move {
        tradocraft_core::environment::shutdown_signal().await;
        // The server waits for open connections, and a live-update stream never ends by itself.
        live_events.close();
    })
    .await?;
    Ok(())
}
