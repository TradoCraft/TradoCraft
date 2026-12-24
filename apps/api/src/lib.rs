//! HTTP application: wires the business modules into one API.

use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use axum::extract::{ConnectInfo, Request, State};
use axum::http::header::{HeaderValue, RETRY_AFTER};
use axum::http::{Method, StatusCode};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use axum::{Json, Router};
use tower_http::services::{ServeDir, ServeFile};
use tradocraft_core::companies::BootstrapConfig;
use tradocraft_core::cors::CorsConfig;
use tradocraft_core::environment::{EnvKind, EnvironmentConfig};
use tradocraft_core::error::ErrorBody;
use tradocraft_core::identity::IdpSettings;
use tradocraft_core::rate_limit::{client_ip, IpNet, Limiter};
use tradocraft_core::vies::ViesConfig;
use tradocraft_core::AppState;
use utoipa::openapi::security::{HttpAuthScheme, HttpBuilder, SecurityScheme};
use utoipa::openapi::OpenApi as OpenApiDoc;
use utoipa::{Modify, OpenApi};
use utoipa_axum::router::OpenApiRouter;
use utoipa_scalar::{Scalar, Servable};

pub static MIGRATOR: sqlx::migrate::Migrator = sqlx::migrate!("../../migrations");

/// Apply migrations, refusing to run the historical filesystem cutover on affected legacy data.
pub async fn run_migrations(db: &sqlx::PgPool) -> anyhow::Result<()> {
    // The cutover shipped in v0.2.0. Its SQLx checksum must stay valid for existing installs.
    sqlx::raw_sql(
        r#"
        DO $$
        DECLARE
            affected record;
            has_data boolean;
        BEGIN
            IF EXISTS (
                SELECT 1 FROM pg_attribute
                WHERE attrelid = to_regclass('core.files') AND attname = 'storage_key'
                  AND NOT attisdropped
            ) THEN
                RETURN;
            END IF;

            -- File references imply a file exists, except for refusals and import history.
            FOR affected IN
                SELECT * FROM (VALUES
                    ('core.files', NULL),
                    ('field.job_signatures', NULL),
                    ('core.import_files', NULL),
                    ('core.import_jobs', NULL),
                    ('core.mail_outbox', 'attachment_data'),
                    ('helpdesk.articles', 'raw_message')
                ) AS checks(table_name, payload_column)
            LOOP
                IF to_regclass(affected.table_name) IS NULL THEN
                    CONTINUE;
                END IF;

                IF affected.payload_column IS NULL THEN
                    EXECUTE format('SELECT EXISTS (SELECT 1 FROM %s)', to_regclass(affected.table_name))
                    INTO has_data;
                ELSIF EXISTS (
                    SELECT 1 FROM pg_attribute
                    WHERE attrelid = to_regclass(affected.table_name)
                      AND attname = affected.payload_column AND NOT attisdropped
                ) THEN
                    EXECUTE format('SELECT EXISTS (SELECT 1 FROM %s WHERE %I IS NOT NULL)',
                                   to_regclass(affected.table_name), affected.payload_column)
                    INTO has_data;
                ELSE
                    CONTINUE;
                END IF;

                IF has_data THEN
                    RAISE EXCEPTION 'File-storage migration 20270220000001 would remove data from %. Back up the legacy database and arrange a data-preserving cutover before upgrading.',
                        affected.table_name;
                END IF;
            END LOOP;
        END
        $$;
        "#,
    )
    .execute(db)
    .await?;
    MIGRATOR.run(db).await?;
    Ok(())
}

/// Development seed data: one company, five price zones, users, customers and products.
pub const DEV_SEED_SQL: &str = include_str!("../../../seed/dev_seed.sql");

#[derive(OpenApi)]
#[openapi(
    info(title = "tradocraft API", description = "Business platform API (CRM, products, pricing, sales, engineering, helpdesk, customer portal)."),
    // Query parameters are not collected from the routes: list the enums they use.
    components(schemas(tradocraft_todo::TodoScope, tradocraft_calendar::RecurrenceScope, tradocraft_products::price_list_plan::RenderFormat,
        tradocraft_accounting::report_export::FinancialReportName, tradocraft_accounting::report_export::FinancialReportFormat)),
    modifiers(&Security),
    security(("bearer" = [])),
    tags(
        (name = "core", description = "Users and companies"),
        (name = "admin", description = "Installation administration: identity providers and who may sign in"),
        (name = "audit", description = "The audit trail: the history of a record and the company-wide view, for administrators"),
        (name = "crm", description = "Customers and opportunities"),
        (name = "products", description = "Products, price zones and price lists"),
        (name = "sales", description = "Quotations, pricing and orders"),
        (name = "favorites", description = "Company-wide favorites for sales lines: a main product with its options and comments, no prices"),
        (name = "engineering", description = "Bills of materials and serial numbers"),
        (name = "helpdesk", description = "Tickets, e-mail and prepared answers"),
        (name = "reports", description = "User-defined reports: build, save, share, run and export"),
        (name = "custom_fields", description = "Integrator-defined custom fields: definitions per company and the values of customers, contacts, suppliers and products"),
        (name = "imports", description = "Data import: upload spreadsheets and CSV files, map their columns, dry-run and apply, with a history of the runs"),
        (name = "todo", description = "To-do items: private checklists with sub-items, hand-over to a colleague and links to records"),
        (name = "calendar", description = "Shared calendar: meetings with attendees and recurrence, the agenda with field jobs, activities and absences, free/busy, reminders"),
        (name = "accounting", description = "General ledger: chart of accounts, fiscal years and periods, journals, journal entries, analytic dimensions, balances"),
        (name = "kb", description = "Knowledge base: entries in five languages, search, versions, public reading"),
        (name = "repairs", description = "Repairs, workshop departments and photos"),
        (name = "field", description = "Field jobs for technicians: tasks, work logs and photos"),
        (name = "inventory", description = "Warehouses, stock moves, lots, reservations and counts"),
        (name = "planning", description = "Planning board: technician calendars, absences, skills, conflicts and suggestions"),
        (name = "purchasing", description = "Suppliers, price lists, purchase orders and goods receipts"),
        (name = "finance", description = "Supplier invoices (AP register), the three-way match, approval and payment status"),
        (name = "customer_billing", description = "Customer invoices, correction credits, and annual rebates"),
        (name = "einvoicing", description = "Customer invoices as Peppol electronic invoices: checks, XML and settings"),
        (name = "delivery", description = "Delivery notes for sales orders: planning, picking, shipping and the closure policy"),
        (name = "production", description = "Production orders from the BOM: divisions, release, component reservation, completion and output"),
        (name = "configurator", description = "Admin-defined product configurators: models, revisions, formulas, evaluation and saved configurations"),
        (name = "portal", description = "Customer portal: login for contacts, their tickets and profile"),
    )
)]
struct ApiDoc;

struct Security;

impl Modify for Security {
    fn modify(&self, openapi: &mut OpenApiDoc) {
        let components = openapi.components.get_or_insert_with(Default::default);
        components.add_security_scheme(
            "bearer",
            SecurityScheme::Http(
                HttpBuilder::new()
                    .scheme(HttpAuthScheme::Bearer)
                    .bearer_format("JWT")
                    .build(),
            ),
        );
    }
}

fn api() -> (Router<AppState>, OpenApiDoc) {
    let v1 = OpenApiRouter::new()
        .merge(tradocraft_core::company::router())
        .merge(tradocraft_core::environment::router())
        .merge(tradocraft_core::companies::router())
        .merge(tradocraft_core::identity_admin::router())
        .merge(tradocraft_core::audit_log::router())
        .merge(tradocraft_core::live_events::router())
        .merge(tradocraft_core::editor_drafts::router())
        .merge(tradocraft_crm::router())
        .merge(tradocraft_products::router())
        .merge(tradocraft_sales::router())
        .merge(tradocraft_engineering::router())
        .merge(tradocraft_helpdesk::router())
        .merge(tradocraft_kb::router())
        .merge(tradocraft_repairs::router())
        .merge(tradocraft_fieldservice::router())
        .merge(tradocraft_inventory::router())
        .merge(tradocraft_planning::router())
        .merge(tradocraft_purchasing::router())
        .merge(tradocraft_finance::router())
        .merge(tradocraft_delivery::router())
        .merge(tradocraft_production::router())
        .merge(tradocraft_configurator::router())
        .merge(tradocraft_reports::router())
        .merge(tradocraft_mrp::router())
        .merge(tradocraft_todo::router())
        .merge(tradocraft_chatter::router())
        .merge(tradocraft_calendar::router())
        .merge(tradocraft_accounting::router())
        .merge(tradocraft_imports::router())
        .merge(tradocraft_portal::router());
    let (router, mut doc) = OpenApiRouter::with_openapi(ApiDoc::openapi())
        .nest("/api/v1", v1)
        .split_for_parts();
    // Utoipa's object builder does not expose JSON Schema's "not" keyword.
    // Null optionals have the same meaning as omitted fields in ColumnPair.
    if let Some(utoipa::openapi::RefOr::T(utoipa::openapi::schema::Schema::Object(pair))) = doc
        .components
        .as_mut()
        .and_then(|c| c.schemas.get_mut("ColumnPair"))
    {
        let present = |name: &str| serde_json::json!({"required":[name],"properties":{(name):{"not":{"type":"null"}}}});
        let mut invalid =
            vec![serde_json::json!({"not":{"anyOf":[present("column"),present("value")]}})];
        for (a, b) in [
            ("column", "value"),
            ("value", "translate"),
            ("value", "date_format"),
            ("value", "lookup"),
            ("translate", "date_format"),
            ("translate", "lookup"),
            ("date_format", "lookup"),
        ] {
            invalid.push(serde_json::json!({"allOf":[present(a),present(b)]}));
        }
        pair.extensions
            .get_or_insert_with(Default::default)
            .insert("not".into(), serde_json::json!({"anyOf":invalid}));
    }
    // OpenAPI 3.1 requires response descriptions. Utoipa 6 omits empty strings.
    for path in doc.paths.paths.values_mut() {
        let operations = [
            &mut path.get,
            &mut path.put,
            &mut path.post,
            &mut path.delete,
            &mut path.options,
            &mut path.head,
            &mut path.patch,
            &mut path.trace,
        ];
        for operation in operations.into_iter().filter_map(Option::as_mut) {
            for (status, response) in &mut operation.responses.responses {
                let utoipa::openapi::RefOr::T(response) = response else {
                    continue;
                };
                if response.description.is_empty() {
                    response.description = status
                        .parse::<axum::http::StatusCode>()
                        .ok()
                        .and_then(|code| code.canonical_reason())
                        .unwrap_or("Response")
                        .into();
                }
            }
        }
    }
    (router, doc)
}

pub fn openapi() -> OpenApiDoc {
    api().1
}

/// The application as a live environment (what tests use).
pub fn app(state: AppState) -> Router {
    app_with_environment(state, EnvironmentConfig::default())
}

/// The application, reporting itself as `environment` on `GET /api/v1/meta/environment`.
pub fn app_with_environment(state: AppState, environment: EnvironmentConfig) -> Router {
    app_with_options(state, environment, BootstrapConfig::default())
}

/// The application with an environment and the bootstrap secret (`BOOTSTRAP_TOKEN`, ADR 0047).
pub fn app_with_options(
    state: AppState,
    environment: EnvironmentConfig,
    bootstrap: BootstrapConfig,
) -> Router {
    app_with_cors(state, environment, bootstrap, &CorsConfig::Any)
}

/// The application answering only the browser origins of `cors` (`CORS_ALLOWED_ORIGINS`,
/// ADR 0050).
pub fn app_with_cors(
    state: AppState,
    environment: EnvironmentConfig,
    bootstrap: BootstrapConfig,
    cors: &CorsConfig,
) -> Router {
    app_with_identity(state, environment, bootstrap, cors, IdpSettings::default())
}

/// The application with the identity provider settings (ADR 0055) the admin API validates and
/// tests providers with; the same settings the registry in `state.auth` runs with.
pub fn app_with_identity(
    state: AppState,
    environment: EnvironmentConfig,
    bootstrap: BootstrapConfig,
    cors: &CorsConfig,
    identity: IdpSettings,
) -> Router {
    // Without a say in the matter the VIES lookup is off: a test must not call the Commission.
    app_with_vies(
        state,
        environment,
        bootstrap,
        cors,
        identity,
        ViesConfig::disabled(),
    )
}

/// Per-client rate limits, request timeout, and docs exposure for `apps/api`.
#[derive(Debug, Clone)]
pub struct ApiGuardConfig {
    /// Requests per minute per client IP on public/portal routes mounted on `apps/api`
    /// (`/api/v1/portal/*`, `/api/v1/public/*`, `/api/v1/csat/*`, `/api/v1/mailing-unsubscribe/*`,
    /// `/api/v1/calendar/feed/*`);
    /// 0 = no limit.
    pub public_per_minute: u32,
    /// Requests per minute per client IP on sensitive auth/bootstrap endpoints
    /// (`POST /api/v1/portal/login-links`, `POST /api/v1/portal/sessions`,
    /// `POST /api/v1/setup/bootstrap`); 0 = no limit.
    pub auth_per_minute: u32,
    /// Trusted reverse proxies whose `X-Forwarded-For` header is honoured.
    pub trusted_proxies: Vec<IpNet>,
    /// Maximum duration for non-streaming requests; `Duration::ZERO` disables the timeout.
    pub request_timeout: Duration,
    /// Whether `/docs` and `/api-docs/openapi.json` are exposed even when `APP_ENV_KIND=live`.
    pub enable_docs: bool,
}

impl Default for ApiGuardConfig {
    fn default() -> Self {
        Self {
            public_per_minute: 300,
            auth_per_minute: 10,
            trusted_proxies: Vec::new(),
            request_timeout: Duration::from_secs(60),
            enable_docs: false,
        }
    }
}

struct ApiGuard {
    public: Limiter,
    auth: Limiter,
    trusted_proxies: Vec<IpNet>,
    request_timeout: Duration,
}

fn is_public_or_portal(path: &str) -> bool {
    path == "/api/v1/portal"
        || path.starts_with("/api/v1/portal/")
        || path.starts_with("/api/v1/public/")
        || path.starts_with("/api/v1/csat/")
        || path.starts_with("/api/v1/mailing-unsubscribe/")
        || path.starts_with("/api/v1/calendar/feed/")
}

fn is_auth_sensitive(method: &Method, path: &str) -> bool {
    method == Method::POST
        && matches!(
            path.trim_end_matches('/'),
            "/api/v1/portal/login-links" | "/api/v1/portal/sessions" | "/api/v1/setup/bootstrap"
        )
}

fn is_exempt_from_timeout(path: &str) -> bool {
    let trimmed = path.trim_end_matches('/');
    trimmed == "/api/v1/events/records"
        || (trimmed.starts_with("/api/v1/tickets/") && trimmed.ends_with("/bundle/update"))
}

async fn protect_api(State(guard): State<Arc<ApiGuard>>, request: Request, next: Next) -> Response {
    let path = request.uri().path().to_string();
    let method = request.method().clone();
    let peer = request
        .extensions()
        .get::<ConnectInfo<SocketAddr>>()
        .map(|c| c.0.ip())
        .unwrap_or(IpAddr::V4(Ipv4Addr::UNSPECIFIED));
    let forwarded: Vec<&str> = request
        .headers()
        .get_all("x-forwarded-for")
        .iter()
        .filter_map(|v| v.to_str().ok())
        .collect();
    let ip = client_ip(peer, &forwarded, &guard.trusted_proxies);
    let now = Instant::now();

    let mut refused = if is_public_or_portal(&path) {
        guard.public.check(ip, now).err()
    } else {
        None
    };
    if refused.is_none() && is_auth_sensitive(&method, &path) {
        refused = guard.auth.check(ip, now).err();
    }

    let mut response = match refused {
        Some(wait) => {
            tracing::warn!(client = %ip, "API rate limit reached");
            let seconds = wait.as_secs_f64().ceil().max(1.0) as u64;
            let mut res = (
                StatusCode::TOO_MANY_REQUESTS,
                Json(ErrorBody {
                    error: "rate_limited",
                    code: None,
                    message: "too many requests; try again in a moment".to_string(),
                }),
            )
                .into_response();
            res.headers_mut()
                .insert(RETRY_AFTER, HeaderValue::from(seconds));
            res
        }
        None if guard.request_timeout.is_zero() || is_exempt_from_timeout(&path) => {
            next.run(request).await
        }
        None => match tokio::time::timeout(guard.request_timeout, next.run(request)).await {
            Ok(response) => response,
            Err(_) => (
                StatusCode::SERVICE_UNAVAILABLE,
                Json(ErrorBody {
                    error: "timeout",
                    code: None,
                    message: "the request took too long".to_string(),
                }),
            )
                .into_response(),
        },
    };
    tradocraft_core::http_security::apply_security_headers(response.headers_mut(), &path);
    response
}

/// The application with the VIES lookup (ADR 0058) pointed at `vies`: the server passes
/// `ViesConfig::from_env()` (`VIES_URL`), a test passes a local stand-in.
pub fn app_with_vies(
    state: AppState,
    environment: EnvironmentConfig,
    bootstrap: BootstrapConfig,
    cors: &CorsConfig,
    identity: IdpSettings,
    vies: ViesConfig,
) -> Router {
    app_with_guard(
        state,
        environment,
        bootstrap,
        cors,
        identity,
        vies,
        ApiGuardConfig::default(),
    )
}

/// The application with explicit rate-limit, timeout, and docs-exposure settings.
pub fn app_with_guard(
    state: AppState,
    environment: EnvironmentConfig,
    bootstrap: BootstrapConfig,
    cors: &CorsConfig,
    identity: IdpSettings,
    vies: ViesConfig,
    guard_config: ApiGuardConfig,
) -> Router {
    let (router, doc) = api();
    // Answers to meeting invitations that arrive by mail (also through `/helpdesk/inbound`) go to
    // the calendar, not into a ticket (ADR 0126).
    tradocraft_calendar::install_reply_handler();
    // Bell motors for the product matching of the CRM come from the configurator tables.
    let motors: tradocraft_crm::product_matches::BellMotors =
        std::sync::Arc::new(tradocraft_configurator::motor::ConfiguratorMotors);
    let router = router.route("/health", axum::routing::get(|| async { "ok" }));
    let router = if environment.kind != EnvKind::Live || guard_config.enable_docs {
        router
            .merge(Scalar::with_url(
                "/docs",
                serde_json::to_value(&doc).expect("OpenAPI document serializes"),
            ))
            .route(
                "/api-docs/openapi.json",
                axum::routing::get(move || async move { axum::Json(doc) }),
            )
    } else {
        router
    };
    let guard = Arc::new(ApiGuard {
        public: Limiter::new(guard_config.public_per_minute),
        auth: Limiter::new(guard_config.auth_per_minute),
        trusted_proxies: guard_config.trusted_proxies,
        request_timeout: guard_config.request_timeout,
    });
    mount_web_ui(router, None)
        .layer(axum::Extension(environment))
        .layer(axum::Extension(bootstrap))
        .layer(axum::Extension(identity))
        .layer(axum::Extension(vies))
        .layer(axum::Extension(motors))
        .layer(axum::middleware::from_fn_with_state(guard, protect_api))
        .layer(tradocraft_core::http_trace::layer())
        .layer(cors.layer())
        .with_state(state)
}

fn default_web_ui_dir() -> PathBuf {
    std::env::var("WEB_UI_DIR")
        .ok()
        .filter(|v| !v.trim().is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("crates/web-ui/dist"))
}

/// Mounts the built Leptos web UI at `/app` when `dir` (or `WEB_UI_DIR`, defaulting to
/// `crates/web-ui/dist`) exists on disk.
pub fn mount_web_ui<S>(router: Router<S>, dir: Option<&Path>) -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    let resolved = dir.map(PathBuf::from).unwrap_or_else(default_web_ui_dir);
    if !resolved.is_dir() {
        return router;
    }
    let csp = tradocraft_core::http_security::web_ui_csp_for_dir(&resolved);
    let service = ServeDir::new(&resolved).fallback(ServeFile::new(resolved.join("index.html")));
    let web_ui = Router::new()
        .fallback_service(service)
        .layer(axum::middleware::map_response(move |mut res: Response| {
            let csp = csp.clone();
            async move {
                res.headers_mut()
                    .entry(axum::http::header::CONTENT_SECURITY_POLICY)
                    .or_insert(csp);
                res
            }
        }));
    router
        .route(
            "/app",
            axum::routing::get(|| async { axum::response::Redirect::permanent("/app/") }),
        )
        .nest_service("/app/", web_ui)
}

/// Takes the development-seed advisory lock for the life of the returned transaction, so two
/// servers starting against the same database seed one after the other.
async fn seed_lock(
    db: &sqlx::PgPool,
) -> anyhow::Result<sqlx::Transaction<'static, sqlx::Postgres>> {
    let mut guard = db.begin().await?;
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended('tradocraft.dev_seed', 0))")
        .execute(&mut *guard)
        .await?;
    Ok(guard)
}

/// Loads development seed data if the database has no company yet. Returns whether it created
/// the company. When the company already exists the demo configurators are still topped up
/// (idempotent), so a start that failed after the company was committed is repaired by the next.
pub async fn seed_if_empty(db: &sqlx::PgPool) -> anyhow::Result<bool> {
    let _guard = seed_lock(db).await?;
    let companies: i64 = sqlx::query_scalar("SELECT count(*) FROM core.companies")
        .fetch_one(db)
        .await?;
    if companies > 0 {
        let dev: bool =
            sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM core.companies WHERE id = $1::uuid)")
                .bind(DEV_COMPANY_ID)
                .fetch_one(db)
                .await?;
        if dev {
            seed_configurators(db).await?;
        }
        return Ok(false);
    }
    // One transaction: a failing baseline-defaults step must not leave a company behind that
    // would stop the next start from seeding.
    let mut tx = db.begin().await?;
    sqlx::raw_sql(DEV_SEED_SQL).execute(&mut *tx).await?;
    // Companies created by provisioning get these themselves; the dev seed inserts its company
    // directly.
    sqlx::query("SELECT crm.seed_baseline_defaults(id) FROM core.companies")
        .execute(&mut *tx)
        .await?;
    // A fresh database has run no extra seed file: mark the ledger as considered with the
    // company, so a crash before `load_extra_seed` cannot make the next start adopt them unrun.
    sqlx::query(
        "INSERT INTO core.extra_seed_adopted (adopted) VALUES (true) ON CONFLICT DO NOTHING",
    )
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    seed_configurators(db).await?;
    Ok(true)
}

/// The id of the development company.
pub const DEV_COMPANY_ID: &str = "00000000-0000-7000-8000-000000000001";

/// Loads the public demo configurator (`seed/configurators/conveyor_line.json`) into the
/// development company.
pub async fn seed_configurators(db: &sqlx::PgPool) -> anyhow::Result<()> {
    let company: uuid::Uuid = DEV_COMPANY_ID.parse()?;
    tradocraft_configurator::seed_demo(db, company)
        .await
        .map_err(|e| anyhow::anyhow!("loading the demo configurator: {e}"))?;
    Ok(())
}

/// Runs every `*.sql` file of `dir` that has not run yet, in file-name order, each in its own
/// transaction together with its record in `core.extra_seed_files`, after the development seed
/// (`EXTRA_SEED_DIR`). Meant for demo data that is kept outside this repository. Returns the
/// file names that ran now; stops at the first failing file, which the next start retries.
///
/// `existing` is true when the development company was there before this start. The first time
/// the ledger is considered, the files then present are recorded without running: an existing
/// database already ran them before the ledger existed. A fresh database, and files added later,
/// run.
pub async fn load_extra_seed(
    db: &sqlx::PgPool,
    dir: &std::path::Path,
    existing: bool,
) -> anyhow::Result<Vec<String>> {
    use anyhow::Context;
    let mut files: Vec<std::path::PathBuf> = Vec::new();
    for entry in std::fs::read_dir(dir)
        .with_context(|| format!("reading EXTRA_SEED_DIR {}", dir.display()))?
    {
        let path = entry
            .with_context(|| format!("listing EXTRA_SEED_DIR {}", dir.display()))?
            .path();
        if path.extension().is_some_and(|x| x == "sql")
            && std::fs::metadata(&path)
                .with_context(|| format!("inspecting {}", path.display()))?
                .is_file()
        {
            files.push(path);
        }
    }
    files.sort();
    let _guard = seed_lock(db).await?;
    // The marker and the records of the adopted files are written in one transaction, so an
    // interrupted adoption leaves neither behind and the next start adopts again.
    let mut adoption = db.begin().await?;
    let first = sqlx::query(
        "INSERT INTO core.extra_seed_adopted (adopted) VALUES (true) ON CONFLICT DO NOTHING",
    )
    .execute(&mut *adoption)
    .await?
    .rows_affected()
        == 1;
    if first && existing {
        let names: Vec<String> = files
            .iter()
            .map(|f| {
                f.file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default()
            })
            .collect();
        sqlx::query(
            "INSERT INTO core.extra_seed_files (file_name) SELECT unnest($1::text[]) \
             ON CONFLICT DO NOTHING",
        )
        .bind(&names)
        .execute(&mut *adoption)
        .await?;
        adoption.commit().await?;
        return Ok(Vec::new());
    }
    adoption.commit().await?;
    let mut ran = Vec::new();
    for f in files {
        let name = f
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let done: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM core.extra_seed_files WHERE file_name = $1)",
        )
        .bind(&name)
        .fetch_one(db)
        .await?;
        if done {
            continue;
        }
        let sql =
            std::fs::read_to_string(&f).with_context(|| format!("reading {}", f.display()))?;
        let mut tx = db.begin().await?;
        sqlx::raw_sql(sqlx::AssertSqlSafe(sql))
            .execute(&mut *tx)
            .await
            .with_context(|| format!("running {}", f.display()))?;
        sqlx::query("INSERT INTO core.extra_seed_files (file_name) VALUES ($1)")
            .bind(&name)
            .execute(&mut *tx)
            .await?;
        tx.commit().await?;
        ran.push(name);
    }
    Ok(ran)
}

#[cfg(test)]
mod tests {
    use super::mount_web_ui;
    use axum::body::Body;
    use axum::http::{header, Request, StatusCode};
    use axum::Router;
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    #[tokio::test]
    async fn web_ui_mounts_when_dir_exists_and_falls_back_to_index() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("index.html"),
            "<html><script type=\"module\">init();</script>web-ui</html>",
        )
        .unwrap();
        std::fs::write(dir.path().join("app.js"), "console.log('ok');").unwrap();

        let app = mount_web_ui(Router::new(), Some(dir.path()));

        let res = app
            .clone()
            .oneshot(Request::builder().uri("/app").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::PERMANENT_REDIRECT);
        assert_eq!(res.headers()[header::LOCATION], "/app/");

        let res = app
            .clone()
            .oneshot(Request::builder().uri("/app/").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let csp = res.headers()[header::CONTENT_SECURITY_POLICY]
            .to_str()
            .unwrap();
        assert!(csp.contains("'sha256-"));
        assert!(csp.contains("connect-src 'self' blob:"));
        let body = res.into_body().collect().await.unwrap().to_bytes();
        assert_eq!(
            &body[..],
            b"<html><script type=\"module\">init();</script>web-ui</html>"
        );

        let res = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/app/app.js")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let body = res.into_body().collect().await.unwrap().to_bytes();
        assert_eq!(&body[..], b"console.log('ok');");

        let res = app
            .oneshot(
                Request::builder()
                    .uri("/app/products")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let body = res.into_body().collect().await.unwrap().to_bytes();
        assert_eq!(
            &body[..],
            b"<html><script type=\"module\">init();</script>web-ui</html>"
        );
    }

    #[tokio::test]
    async fn web_ui_is_skipped_when_dir_is_missing() {
        let missing = tempfile::tempdir().unwrap().path().join("nonexistent");
        let app = mount_web_ui(Router::new(), Some(&missing));
        let res = app
            .oneshot(Request::builder().uri("/app/").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::NOT_FOUND);
    }

    fn dummy_state() -> super::AppState {
        let db = sqlx::postgres::PgPoolOptions::new()
            .connect_lazy("postgres://tradocraft:tradocraft@127.0.0.1:1/tradocraft")
            .unwrap();
        super::AppState {
            db,
            auth: std::sync::Arc::new(tradocraft_core::auth::AuthConfig::Disabled),
            documents: std::sync::Arc::new(tradocraft_core::DocumentConfig {
                typst_bin: "typst".into(),
                template_dir: "templates".into(),
            }),
            live_events: tradocraft_core::live_events::LiveEvents::new(),
            blobs: std::sync::Arc::new(tradocraft_core::BlobStore::temp_for_tests()),
        }
    }

    #[tokio::test]
    async fn api_guard_sets_security_headers_and_hides_docs_in_live() {
        let app = super::app(dummy_state());
        let res = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/health")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        assert_eq!(res.headers()["x-content-type-options"], "nosniff");
        assert_eq!(res.headers()["referrer-policy"], "no-referrer");
        assert_eq!(res.headers()["x-frame-options"], "DENY");

        // Live mode hides /docs and /api-docs/openapi.json by default.
        for path in ["/docs", "/api-docs/openapi.json"] {
            let res = app
                .clone()
                .oneshot(Request::builder().uri(path).body(Body::empty()).unwrap())
                .await
                .unwrap();
            assert_eq!(
                res.status(),
                StatusCode::NOT_FOUND,
                "{path} must be hidden in live"
            );
        }

        // Non-live mode exposes them.
        let tutorial = super::app_with_environment(
            dummy_state(),
            super::EnvironmentConfig::from_values(Some("Tut"), Some("tutorial")).unwrap(),
        );
        let res = tutorial
            .oneshot(
                Request::builder()
                    .uri("/api-docs/openapi.json")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
    }

    #[test]
    fn the_calendar_feed_counts_as_a_public_route() {
        assert!(super::is_public_or_portal(
            "/api/v1/calendar/feed/tcf_abc.ics"
        ));
        assert!(!super::is_public_or_portal("/api/v1/calendar/feed-token"));
        assert!(!super::is_public_or_portal("/api/v1/calendar/events"));
    }

    #[tokio::test]
    async fn api_guard_rate_limits_portal_and_bootstrap_routes() {
        let guard = super::ApiGuardConfig {
            public_per_minute: 2,
            auth_per_minute: 1,
            trusted_proxies: Vec::new(),
            request_timeout: std::time::Duration::from_secs(5),
            enable_docs: false,
        };
        let app = super::app_with_guard(
            dummy_state(),
            super::EnvironmentConfig::default(),
            super::BootstrapConfig::default(),
            &super::CorsConfig::Any,
            super::IdpSettings::default(),
            super::ViesConfig::disabled(),
            guard,
        );

        // First POST /api/v1/setup/bootstrap passes the auth limiter (1/min); second is 429.
        let r1 = app
            .clone()
            .oneshot(
                Request::builder()
                    .method(axum::http::Method::POST)
                    .uri("/api/v1/setup/bootstrap")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_ne!(r1.status(), StatusCode::TOO_MANY_REQUESTS);

        let r2 = app
            .clone()
            .oneshot(
                Request::builder()
                    .method(axum::http::Method::POST)
                    .uri("/api/v1/setup/bootstrap")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(r2.status(), StatusCode::TOO_MANY_REQUESTS);
        assert!(r2.headers().contains_key(header::RETRY_AFTER));
        assert_eq!(r2.headers()["x-content-type-options"], "nosniff");

        // Public/portal routes are capped at public_per_minute = 2.
        for _ in 0..2 {
            let r = app
                .clone()
                .oneshot(
                    Request::builder()
                        .uri("/api/v1/portal/me")
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(r.status(), StatusCode::UNAUTHORIZED);
        }
        let r3 = app
            .oneshot(
                Request::builder()
                    .uri("/api/v1/portal/me")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(r3.status(), StatusCode::TOO_MANY_REQUESTS);
    }
}
