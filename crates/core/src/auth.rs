//! Authentication (who are you) and authorisation (what may you do).
//!
//! Production uses OpenID Connect: clients send an access token issued by the
//! identity provider (e.g. Microsoft Entra ID or Keycloak) and the API verifies
//! its signature against the provider's JWKS. Development mode trusts an
//! `X-Dev-User` header and must never be enabled on a reachable server.
//!
//! The active legal entity is chosen with the `X-Company-Id` header and
//! defaults to the user's default membership.

use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use uuid::Uuid;

pub use crate::identity::Claims;
use crate::identity::{
    normalize_issuer, peek_issuer, EmailPolicy, IdentityProviders, ProviderConfig, ProviderSource,
};

use crate::modules::{effective_disabled, permission_module, Module};
use crate::{AppError, AppState};

pub const DEV_USER_HEADER: &str = "x-dev-user";
pub const COMPANY_HEADER: &str = "x-company-id";

#[allow(clippy::large_enum_variant)]
pub enum AuthConfig {
    Dev {
        default_email: Option<String>,
    },
    /// OpenID Connect against the configured identity providers (ADR 0055).
    Oidc(IdentityProviders),
    /// No staff sign-in at all: every staff route answers 401. Used by the customer-facing
    /// portal server, which serves no staff routes (ADR 0050).
    Disabled,
}

/// Staff roles that require MFA evidence from the configured OIDC provider.
#[derive(Debug, Clone, Default)]
pub struct MfaPolicy {
    all_roles: bool,
    roles: Vec<String>,
    acr: Option<String>,
}

impl MfaPolicy {
    /// An empty role list leaves enforcement to the provider. `*` requires MFA for all staff.
    pub fn from_config(roles: Option<&str>, acr: Option<&str>) -> Result<Self, &'static str> {
        let roles = roles.unwrap_or_default().trim();
        let all_roles = roles == "*";
        let roles = if roles.is_empty() || all_roles {
            Vec::new()
        } else {
            let roles: Vec<_> = roles.split(',').map(str::trim).collect();
            if roles.iter().any(|role| !ROLES.contains(role)) {
                return Err("OIDC_MFA_ROLES must contain known staff roles or *");
            }
            roles.into_iter().map(str::to_owned).collect()
        };
        let acr = acr.map(str::trim).filter(|acr| !acr.is_empty());
        if !all_roles && roles.is_empty() && acr.is_some() {
            return Err("OIDC_MFA_ACR requires OIDC_MFA_ROLES");
        }
        Ok(Self {
            all_roles,
            roles,
            acr: acr.map(str::to_owned),
        })
    }

    /// Read the shared staff API and MCP deployment settings.
    pub fn from_env() -> anyhow::Result<Self> {
        fn setting(name: &str) -> anyhow::Result<Option<String>> {
            match std::env::var(name) {
                Ok(value) => Ok(Some(value)),
                Err(std::env::VarError::NotPresent) => Ok(None),
                Err(std::env::VarError::NotUnicode(_)) => anyhow::bail!("{name} must be UTF-8"),
            }
        }
        Self::from_config(
            setting("OIDC_MFA_ROLES")?.as_deref(),
            setting("OIDC_MFA_ACR")?.as_deref(),
        )
        .map_err(anyhow::Error::msg)
    }

    /// Check the roles of the active company against claims from a verified token.
    pub fn require(&self, roles: &[String], claims: &Claims) -> Result<(), AppError> {
        if !self.all_roles && !roles.iter().any(|role| self.roles.contains(role)) {
            return Ok(());
        }
        let claim_contains = |name, expected| {
            claims
                .raw
                .get(name)
                .and_then(serde_json::Value::as_array)
                .is_some_and(|values| values.iter().any(|value| value.as_str() == Some(expected)))
        };
        let has_mfa = match self.acr.as_deref() {
            Some(expected) => {
                claims.raw.get("acr").and_then(serde_json::Value::as_str) == Some(expected)
                    || claim_contains("acrs", expected)
            }
            None => claim_contains("amr", "mfa"),
        };
        if !has_mfa {
            return Err(AppError::Forbidden(
                "Multi-factor authentication is required for your role. Sign in with MFA at your identity provider, then sign in again.".into(),
            ));
        }
        Ok(())
    }
}

/// Whether `AUTH_MODE=dev` may start listening on `bind` (ADR 0070, ADR 0092). Dev authentication
/// trusts a client-supplied header, so it only runs where nobody else can reach it: on loopback,
/// or on another address when `ALLOW_INSECURE_DEV_AUTH=true` acknowledges that the port is not
/// reachable from other machines (a container whose published port is bound to the host's
/// loopback). Returns the warnings to log; refuses a non-loopback address without the
/// acknowledgement. The binary's own default is `AUTH_MODE=oidc`.
pub fn dev_auth_startup(
    bind: std::net::SocketAddr,
    acknowledged: bool,
) -> Result<Vec<String>, String> {
    let mut warnings = vec![
        "AUTH_MODE=dev: the X-Dev-User header is trusted, anybody who reaches this API can act \
         as any user. Never use this on a reachable server; use AUTH_MODE=oidc."
            .to_string(),
    ];
    if !bind.ip().is_loopback() {
        if !acknowledged {
            return Err(format!(
                "AUTH_MODE=dev refuses to listen on {bind}: it trusts the X-Dev-User header. \
                 Bind to 127.0.0.1, use AUTH_MODE=oidc, or set ALLOW_INSECURE_DEV_AUTH=true \
                 if the port is not reachable from other machines."
            ));
        }
        warnings.push(format!(
            "ALLOW_INSECURE_DEV_AUTH=true: dev authentication listens on {bind}, not loopback. \
             This is only safe while the port is published on the host's loopback (as in \
             docker-compose.yml); any other machine that reaches it signs in as any user."
        ));
    }
    Ok(warnings)
}

/// Permissions are checked in code; roles are granted per company and map to permissions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Permission {
    CustomersRead,
    CustomersWrite,
    MailMergeSend,
    ProductsRead,
    ProductsWrite,
    PricesWrite,
    QuotationsRead,
    QuotationsWrite,
    /// Import configured quotations from an external configurator
    /// (`POST /quotations/configured`, ADR 0033).
    QuotationsImport,
    OpportunitiesRead,
    OpportunitiesWrite,
    BomRead,
    BomWrite,
    SerialsRead,
    SerialsWrite,
    /// Create and change customer rebates.
    RebatesWrite,
    /// Record the periods in which a customer is closed and cannot receive deliveries.
    ClosuresWrite,
    /// Price a quotation on an earlier price list than its quote date.
    PricesBackdate,
    /// See the printable price lists (ADR 0074) and render them as PDF or Excel.
    PriceListsRead,
    /// Design price lists: groups, item order and flags (ADR 0074).
    PriceListsWrite,
    HelpdeskRead,
    /// Create tickets, write internal notes, change status and links.
    HelpdeskWrite,
    /// Send e-mails to customers.
    HelpdeskReply,
    /// Manage SLA policies, teams and helpdesk settings.
    HelpdeskAdmin,
    /// Manage prepared answers.
    AnswersWrite,
    /// Read the knowledge base, including internal and draft entries.
    KbRead,
    /// Write knowledge base entries (drafts, edits, images, versions).
    KbWrite,
    /// Manage knowledge base categories and publish, unpublish or archive entries.
    KbAdmin,
    OrdersRead,
    OrdersWrite,
    /// Create and change the people at customers (contacts) and their portal access.
    ContactsWrite,
    /// See repairs and their photos.
    RepairsRead,
    /// Register repairs, change their status, add notes and photos (in one's own departments).
    RepairsWrite,
    /// Route a repair to a department, and work on repairs of any department.
    RepairsRoute,
    /// Match a parcel with an announced repair, or create a repair from a parcel (intake).
    RepairsIntake,
    /// Mark a repair's warranty void (misuse) and remove that override.
    RepairsWarrantyVoid,
    /// See incoming parcels and their photos.
    PackagesRead,
    /// Register incoming parcels, edit and photograph them, and refuse one unopened.
    PackagesWrite,
    /// Open a parcel and decide what it is: a repair, something else, or to be returned.
    PackagesOpen,
    /// Create and change the workshop departments and who belongs to them (site admin).
    DepartmentsWrite,
    /// See field jobs: one's own as a technician, all as a planner or read-only role.
    FieldRead,
    /// Work on one's own jobs: start, complete, tick tasks, log work, add photos.
    FieldWork,
    /// Plan jobs and assign technicians.
    FieldPlan,
    /// See stock, moves and availability.
    InventoryRead,
    /// Receive, issue, transfer, reserve and count stock.
    InventoryWrite,
    /// Warehouses, locations, units of measure, reversals, posting counts and adjustments.
    InventoryAdmin,
    /// See and change standard cost (and anything derived from it).
    InventoryCost,
    /// Handle shipping requests: ask carriers, enter the quoted cost, and send a quotation
    /// before its shipping cost is known.
    ShippingManage,
    /// Administer the company's users (invite, roles, deactivate) and which modules are on.
    UsersAdmin,
    /// See the planning board: technicians, their calendars and the jobs on them.
    PlanningRead,
    /// Schedule and assign jobs on the board, record absences, set the skills a job needs.
    PlanningWrite,
    /// Manage working hours, the skills catalogue, technicians' skills and planning settings.
    PlanningAdmin,
    /// See suppliers, price lists and purchase orders.
    PurchasingRead,
    /// Create and edit suppliers, price lists and purchase orders.
    PurchasingWrite,
    /// Approve purchase orders.
    PurchasingApprove,
    /// Receive goods against purchase orders.
    GoodsReceipt,
    /// See supplier invoices, their match report and the finance settings (ADR 0046).
    FinanceRead,
    /// Register, edit, match, dispute and delete supplier invoices.
    FinanceWrite,
    /// Approve supplier invoices (also against a failed match, with a reason), record payment
    /// and change the match tolerances.
    FinanceApprove,
    /// View customer invoices and credit notes.
    CustomerBillingRead,
    /// Draft customer invoices and credit notes.
    CustomerBillingWrite,
    /// Post customer invoices and credit notes.
    CustomerBillingPost,
    /// Set up electronic invoicing: the Peppol address, VAT treatment and unit codes (ADR 0133).
    EinvoicingAdmin,
    /// Manage annual customer rebate schedules, settings, imports and approvals.
    CustomerRebateAdmin,
    /// Build configurators: models, revisions, tables, formulas, activation (ADR 0034).
    ConfiguratorDesign,
    /// Run configurators, save configurations and turn them into quotations (ADR 0034).
    ConfiguratorUse,
    /// See delivery notes, their lines and the delivery settings.
    DeliveryRead,
    /// Plan deliveries for orders: create and edit delivery notes (planned date, carrier, picking), cancel them.
    DeliveryWrite,
    /// Ship a delivery note: takes the stock out and records the tracking reference.
    DeliveryShip,
    /// Plan a delivery on a day the customer is closed when the company's closure policy requires an override.
    DeliveryOverrideClosure,
    /// Change the delivery settings, such as what happens when a delivery is planned on a closure.
    DeliveryAdmin,
    /// See production orders, their components and the production queues.
    ProductionRead,
    /// Release orders to production, create production orders, change dates and divisions, cancel them.
    ProductionWrite,
    /// Start and complete production orders: consume components, record output and scrap.
    ProductionRun,
    /// Manage the production divisions and which division makes which product.
    ProductionAdmin,
    /// Run the company's shared reports and one's own (ADR 0042). A report only shows the
    /// objects the user may read.
    ReportsRead,
    /// Create, change and delete one's own reports and share them with the company.
    ReportsWrite,
    /// Mail reports on a schedule to colleagues and outside addresses (ADR 0065). Separate from
    /// `ReportsRead` because it sends company data out of the application.
    ReportsSchedule,
    /// Configure the identity providers of the installation (ADR 0055). Also requires the admin
    /// role in the installation's primary company.
    IdentityAdmin,
    /// See the audit trail of the company: the history of a record and the company-wide view
    /// (ADR 0059). The trail holds what every module recorded, so it is for administrators. Named
    /// `.view` and not `.read` on purpose: every `.read` permission belongs to the read-only
    /// viewer role (see `viewer_is_read_only`), and the viewer must not see the trail.
    AuditView,
    /// Use the to-do list: create, change, complete and delete one's own items and the ones handed
    /// over to oneself (ADR 0061). Not a `.read` permission, so the read-only viewer role has none.
    TodoUse,
    /// See the shared calendar: colleagues' agendas (private meetings only as busy blocks), the
    /// meetings one is invited to and free/busy (ADR 0124).
    CalendarRead,
    /// Create, change and cancel meetings one organizes, and answer invitations (ADR 0124).
    CalendarWrite,
    /// See the general ledger: chart of accounts, journals, entries, balances and analytics (ADR 0123).
    AccountingRead,
    /// Create and change draft journal entries (ADR 0123).
    AccountingWrite,
    /// Post and reverse journal entries (ADR 0123).
    AccountingPost,
    /// Keep the chart of accounts, journals, fiscal years and periods, analytic dimensions and the
    /// ledger settings; reopen closed periods and rebuild the balances (ADR 0123).
    AccountingAdmin,
    /// Prepare payments: keep supplier bank accounts, prepare payment runs and make their files
    /// (ADR 0135).
    PaymentsWrite,
    /// Approve payment runs and confirm supplier bank accounts, as a second person (ADR 0135).
    PaymentsApprove,
    /// Use the data import screen: upload files, map their columns, run and read import jobs
    /// (ADR 0067). Running an import also needs the write permission of the entity.
    ImportsAdmin,
    /// Define the custom fields of customers, contacts, suppliers and products (ADR 0118).
    /// Reading and changing the values needs the permissions of the record itself.
    CustomFieldsAdmin,
}

impl Permission {
    pub const ALL: [Permission; 91] = [
        Permission::CustomersRead,
        Permission::CustomersWrite,
        Permission::MailMergeSend,
        Permission::ProductsRead,
        Permission::ProductsWrite,
        Permission::PricesWrite,
        Permission::QuotationsRead,
        Permission::QuotationsWrite,
        Permission::QuotationsImport,
        Permission::OpportunitiesRead,
        Permission::OpportunitiesWrite,
        Permission::BomRead,
        Permission::BomWrite,
        Permission::SerialsRead,
        Permission::SerialsWrite,
        Permission::RebatesWrite,
        Permission::ClosuresWrite,
        Permission::PricesBackdate,
        Permission::PriceListsRead,
        Permission::PriceListsWrite,
        Permission::HelpdeskRead,
        Permission::HelpdeskWrite,
        Permission::HelpdeskReply,
        Permission::HelpdeskAdmin,
        Permission::AnswersWrite,
        Permission::KbRead,
        Permission::KbWrite,
        Permission::KbAdmin,
        Permission::OrdersRead,
        Permission::OrdersWrite,
        Permission::ContactsWrite,
        Permission::RepairsRead,
        Permission::RepairsWrite,
        Permission::RepairsRoute,
        Permission::RepairsIntake,
        Permission::RepairsWarrantyVoid,
        Permission::PackagesRead,
        Permission::PackagesWrite,
        Permission::PackagesOpen,
        Permission::DepartmentsWrite,
        Permission::FieldRead,
        Permission::FieldWork,
        Permission::FieldPlan,
        Permission::InventoryRead,
        Permission::InventoryWrite,
        Permission::InventoryAdmin,
        Permission::InventoryCost,
        Permission::ShippingManage,
        Permission::UsersAdmin,
        Permission::PlanningRead,
        Permission::PlanningWrite,
        Permission::PlanningAdmin,
        Permission::PurchasingRead,
        Permission::PurchasingWrite,
        Permission::PurchasingApprove,
        Permission::GoodsReceipt,
        Permission::FinanceRead,
        Permission::FinanceWrite,
        Permission::FinanceApprove,
        Permission::CustomerBillingRead,
        Permission::CustomerBillingWrite,
        Permission::CustomerBillingPost,
        Permission::EinvoicingAdmin,
        Permission::CustomerRebateAdmin,
        Permission::ConfiguratorDesign,
        Permission::ConfiguratorUse,
        Permission::DeliveryRead,
        Permission::DeliveryWrite,
        Permission::DeliveryShip,
        Permission::DeliveryOverrideClosure,
        Permission::DeliveryAdmin,
        Permission::ProductionRead,
        Permission::ProductionWrite,
        Permission::ProductionRun,
        Permission::ProductionAdmin,
        Permission::ReportsRead,
        Permission::ReportsWrite,
        Permission::ReportsSchedule,
        Permission::IdentityAdmin,
        Permission::AuditView,
        Permission::TodoUse,
        Permission::CalendarRead,
        Permission::CalendarWrite,
        Permission::AccountingRead,
        Permission::AccountingWrite,
        Permission::AccountingPost,
        Permission::AccountingAdmin,
        Permission::PaymentsWrite,
        Permission::PaymentsApprove,
        Permission::ImportsAdmin,
        Permission::CustomFieldsAdmin,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Permission::CustomersRead => "customers.read",
            Permission::CustomersWrite => "customers.write",
            Permission::MailMergeSend => "mail_merge.send",
            Permission::ProductsRead => "products.read",
            Permission::ProductsWrite => "products.write",
            Permission::PricesWrite => "prices.write",
            Permission::QuotationsRead => "quotations.read",
            Permission::QuotationsWrite => "quotations.write",
            Permission::QuotationsImport => "quotations.import",
            Permission::OpportunitiesRead => "opportunities.read",
            Permission::OpportunitiesWrite => "opportunities.write",
            Permission::BomRead => "bom.read",
            Permission::BomWrite => "bom.write",
            Permission::SerialsRead => "serials.read",
            Permission::SerialsWrite => "serials.write",
            Permission::RebatesWrite => "rebates.write",
            Permission::ClosuresWrite => "closures.write",
            Permission::PricesBackdate => "prices.backdate",
            Permission::PriceListsRead => "price_lists.read",
            Permission::PriceListsWrite => "price_lists.write",
            Permission::HelpdeskRead => "helpdesk.read",
            Permission::HelpdeskWrite => "helpdesk.write",
            Permission::HelpdeskReply => "helpdesk.reply",
            Permission::HelpdeskAdmin => "helpdesk.admin",
            Permission::AnswersWrite => "answers.write",
            Permission::KbRead => "kb.read",
            Permission::KbWrite => "kb.write",
            Permission::KbAdmin => "kb.admin",
            Permission::OrdersRead => "orders.read",
            Permission::OrdersWrite => "orders.write",
            Permission::ContactsWrite => "contacts.write",
            Permission::RepairsRead => "repairs.read",
            Permission::RepairsWrite => "repairs.write",
            Permission::RepairsRoute => "repairs.route",
            Permission::RepairsIntake => "repairs.intake",
            Permission::RepairsWarrantyVoid => "repairs.warranty_void",
            Permission::PackagesRead => "packages.read",
            Permission::PackagesWrite => "packages.write",
            Permission::PackagesOpen => "packages.open",
            Permission::DepartmentsWrite => "departments.write",
            Permission::FieldRead => "field.read",
            Permission::FieldWork => "field.work",
            Permission::FieldPlan => "field.plan",
            Permission::InventoryRead => "inventory.read",
            Permission::InventoryWrite => "inventory.write",
            Permission::InventoryAdmin => "inventory.admin",
            Permission::InventoryCost => "inventory.cost",
            Permission::ShippingManage => "shipping.manage",
            Permission::UsersAdmin => "users.admin",
            Permission::PlanningRead => "planning.read",
            Permission::PlanningWrite => "planning.write",
            Permission::PlanningAdmin => "planning.admin",
            Permission::PurchasingRead => "purchasing.read",
            Permission::PurchasingWrite => "purchasing.write",
            Permission::PurchasingApprove => "purchasing.approve",
            Permission::GoodsReceipt => "purchasing.receipt",
            Permission::FinanceRead => "finance.read",
            Permission::FinanceWrite => "finance.write",
            Permission::FinanceApprove => "finance.approve",
            Permission::CustomerBillingRead => "billing.read",
            Permission::CustomerBillingWrite => "billing.write",
            Permission::CustomerBillingPost => "billing.post",
            Permission::EinvoicingAdmin => "einvoicing.admin",
            Permission::CustomerRebateAdmin => "rebates.admin",
            Permission::ConfiguratorDesign => "configurator.design",
            Permission::ConfiguratorUse => "configurator.use",
            Permission::DeliveryRead => "delivery.read",
            Permission::DeliveryWrite => "delivery.write",
            Permission::DeliveryShip => "delivery.ship",
            Permission::DeliveryOverrideClosure => "delivery.override_closure",
            Permission::DeliveryAdmin => "delivery.admin",
            Permission::ProductionRead => "production.read",
            Permission::ProductionWrite => "production.write",
            Permission::ProductionRun => "production.run",
            Permission::ProductionAdmin => "production.admin",
            Permission::ReportsRead => "reports.read",
            Permission::ReportsWrite => "reports.write",
            Permission::ReportsSchedule => "reports.schedule",
            Permission::IdentityAdmin => "identity.admin",
            Permission::AuditView => "audit.view",
            Permission::TodoUse => "todo.use",
            Permission::CalendarRead => "calendar.read",
            Permission::CalendarWrite => "calendar.write",
            Permission::AccountingRead => "accounting.read",
            Permission::AccountingWrite => "accounting.write",
            Permission::AccountingPost => "accounting.post",
            Permission::AccountingAdmin => "accounting.admin",
            Permission::PaymentsWrite => "payments.write",
            Permission::PaymentsApprove => "payments.approve",
            Permission::ImportsAdmin => "imports.admin",
            Permission::CustomFieldsAdmin => "custom_fields.admin",
        }
    }
}

/// The roles that exist. Roles are fixed in code (ADR 0004); the user administration picks from
/// this list.
pub const ROLES: [&str; 19] = [
    "admin",
    "sales_manager",
    "sales",
    "support",
    "production",
    "warehouse",
    "product_manager",
    "workshop",
    "technician",
    "dispatcher",
    "logistics",
    "viewer",
    "purchaser",
    // Accounts payable: supplier invoices and the three-way match (ADR 0046).
    "finance",
    // The general ledger: keeps the books, posts and closes periods (ADR 0123).
    "accountant",
    // Incoming parcels and the repair hand-over (ADR 0030).
    "goods_in",
    "repair_intake",
    // A service account for systems that push data in, e.g. a product configurator (ADR 0033).
    "integration",
    // A service account that brings an installation's configuration in: packs, catalogue imports
    // and configurator definitions (ADR 0114, 0115).
    "deployer",
];

/// Role → permission mapping. Kept in code (reviewed, tested) rather than data for now.
pub fn role_grants(role: &str, p: Permission) -> bool {
    use Permission::*;
    // Everyone who works in the company has a to-do list, except the read-only viewer and the
    // service accounts for machines (ADR 0061).
    if p == TodoUse {
        return ROLES
            .iter()
            .any(|r| *r == role && !matches!(role, "viewer" | "integration" | "deployer"));
    }
    // Everyone who works in the company has a calendar; the read-only viewer may look (ADR 0124).
    // The service accounts for machines have none.
    if matches!(p, CalendarRead | CalendarWrite) {
        return ROLES.iter().any(|r| {
            *r == role
                && !matches!(role, "integration" | "deployer")
                && (p == CalendarRead || role != "viewer")
        });
    }
    match role {
        "admin" => true,
        "sales_manager" => {
            role_grants("sales", p)
                || matches!(
                    p,
                    RebatesWrite
                        | PricesBackdate
                        | QuotationsImport
                        | ConfiguratorDesign
                        | AnswersWrite
                        | RepairsRoute
                        | RepairsIntake
                        | RepairsWarrantyVoid
                        | PackagesOpen
                        | FieldPlan
                        | PlanningRead
                        | PlanningWrite
                        | DeliveryOverrideClosure
                        | ProductionWrite
                        | ReportsSchedule
                )
        }
        "sales" => matches!(
            p,
            PriceListsRead
                | CustomersRead
                | ClosuresWrite
                | CustomersWrite
                | ProductsRead
                | QuotationsRead
                | QuotationsWrite
                | OpportunitiesRead
                | OpportunitiesWrite
                | BomRead
                | SerialsRead
                | HelpdeskRead
                | HelpdeskWrite
                | HelpdeskReply
                | KbRead
                | OrdersRead
                | OrdersWrite
                | ContactsWrite
                | RepairsRead
                | RepairsWrite
                | PackagesRead
                | FieldRead
                | InventoryRead
                | ConfiguratorUse
                | DeliveryRead
                | DeliveryWrite
                | ProductionRead
                | ReportsRead
                | ReportsWrite
        ),
        // First-line customer service: answers e-mails, maintains prepared answers.
        "support" => matches!(
            p,
            CustomersRead
                | ClosuresWrite
                | ProductsRead
                | QuotationsRead
                | OpportunitiesRead
                | OpportunitiesWrite
                | BomRead
                | SerialsRead
                | HelpdeskRead
                | HelpdeskWrite
                | HelpdeskReply
                | AnswersWrite
                | KbRead
                | KbWrite
                | ContactsWrite
                | RepairsRead
                | RepairsWrite
                | RepairsRoute
                | RepairsIntake
                | PackagesRead
                | PackagesOpen
                | OrdersRead
                | InventoryRead
                | DeliveryRead
                | ProductionRead
                | ReportsRead
        ),
        // Production asks questions through internal notes; sales talks to the customer.
        "production" => matches!(
            p,
            CustomersRead
                | ProductsRead
                | BomRead
                | SerialsRead
                | SerialsWrite
                | OrdersRead
                | HelpdeskRead
                | HelpdeskWrite
                | KbRead
                | InventoryRead
                | InventoryWrite
                | PurchasingRead
                | DeliveryRead
                | ProductionRead
                | ProductionWrite
                | ProductionRun
        ),
        // Stores: receives, issues, transfers and counts stock; never sees cost.
        "warehouse" => matches!(
            p,
            ProductsRead
                | BomRead
                | SerialsRead
                | OrdersRead
                | InventoryRead
                | InventoryWrite
                | PurchasingRead
                | GoodsReceipt
                | DeliveryRead
                | DeliveryWrite
                | DeliveryShip
                | ProductionRead
                | ProductionRun
        ),
        "product_manager" => matches!(
            p,
            PriceListsRead
                | PriceListsWrite
                | CustomersRead
                | ProductsRead
                | ProductsWrite
                | PricesWrite
                | QuotationsRead
                | OpportunitiesRead
                | BomRead
                | BomWrite
                | SerialsRead
                | SerialsWrite
                | OrdersRead
                | HelpdeskRead
                | KbRead
                | KbWrite
                | InventoryRead
                | InventoryCost
                | ConfiguratorDesign
                | ProductionRead
        ),
        // The workshop: works on repairs routed to the departments one belongs to.
        "workshop" => matches!(
            p,
            CustomersRead
                | ProductsRead
                | RepairsRead
                | RepairsWrite
                | RepairsWarrantyVoid
                | BomRead
                | SerialsRead
                | InventoryRead
        ),
        // Field technician: sees and works on their own jobs only.
        "technician" => matches!(p, FieldRead | FieldWork),
        "dispatcher" => matches!(
            p,
            CustomersRead
                | ClosuresWrite
                | FieldRead
                | FieldPlan
                | RepairsRead
                | PackagesRead
                | HelpdeskRead
                | ContactsWrite
                | PlanningRead
                | PlanningWrite
                | DeliveryRead
        ),
        // Logistics: asks carriers for quotes and enters the shipping cost on quotations.
        "logistics" => matches!(
            p,
            CustomersRead
                | ClosuresWrite
                | ProductsRead
                | QuotationsRead
                | OrdersRead
                | InventoryRead
                | ShippingManage
                | PurchasingRead
                | PackagesRead
                | PackagesWrite
                | DeliveryRead
                | DeliveryWrite
                | DeliveryShip
                | DeliveryOverrideClosure
        ),
        "viewer" => matches!(
            p,
            PriceListsRead
                | RepairsRead
                | PackagesRead
                | FieldRead
                | PlanningRead
                | CustomersRead
                | ProductsRead
                | QuotationsRead
                | OpportunitiesRead
                | BomRead
                | SerialsRead
                | HelpdeskRead
                | KbRead
                | OrdersRead
                | InventoryRead
                | PurchasingRead
                | FinanceRead
                | CustomerBillingRead
                | DeliveryRead
                | ProductionRead
                | ReportsRead
                | AccountingRead
        ),
        // Purchasing: manages suppliers, price lists, purchase orders and goods receipt.
        "purchaser" => matches!(
            p,
            CustomersRead
                | ProductsRead
                | InventoryRead
                | InventoryCost
                | BomRead
                | KbRead
                | PurchasingRead
                | PurchasingWrite
                | PurchasingApprove
                | GoodsReceipt
                | FinanceRead
        ),
        // Accounts payable: registers, matches, approves and pays supplier invoices (ADR 0046).
        "finance" => matches!(
            p,
            CustomersRead
                | AccountingRead
                | ProductsRead
                | InventoryRead
                | PurchasingRead
                | FinanceRead
                | FinanceWrite
                | FinanceApprove
                | CustomerBillingRead
                | CustomerBillingWrite
                | CustomerBillingPost
                | DeliveryRead
                | ReportsRead
                | PaymentsWrite
        ),
        // The general ledger (ADR 0123): keeps the books and reads the documents behind them.
        "accountant" => matches!(
            p,
            AccountingRead
                | AccountingWrite
                | AccountingPost
                | AccountingAdmin
                | PaymentsWrite
                | PaymentsApprove
                | EinvoicingAdmin
                | CustomersRead
                | ProductsRead
                | InventoryRead
                | InventoryCost
                | PurchasingRead
                | FinanceRead
                | CustomerBillingRead
                | DeliveryRead
                | ProductionRead
                | ReportsRead
        ),
        // The receiving dock: registers and photographs incoming parcels (ADR 0030, step 1).
        "goods_in" => matches!(
            p,
            CustomersRead | PackagesRead | PackagesWrite | RepairsRead
        ),
        // Repair intake: opens parcels, checks and photographs, matches announced repairs,
        // routes to a department (ADR 0030, steps 2 to 4).
        "repair_intake" => matches!(
            p,
            CustomersRead
                | ProductsRead
                | SerialsRead
                | PackagesRead
                | PackagesWrite
                | PackagesOpen
                | RepairsRead
                | RepairsWrite
                | RepairsIntake
                | RepairsRoute
                | HelpdeskRead
                | HelpdeskWrite
        ),
        // A system account (e.g. an external product configurator): imports configured quotations
        // and reads back what it created. It cannot send, accept or edit quotations by hand.
        "integration" => matches!(
            p,
            QuotationsImport | QuotationsRead | CustomersRead | ProductsRead
        ),
        // A system account that deploys an integrator's configuration: it loads packs and runs
        // imports of the product catalogue, and installs configurator definitions, including ones
        // that read purchase prices (hence purchasing.read). No customers, documents, stock or
        // sales prices, and nothing of the administration but the import screen's endpoints.
        "deployer" => matches!(
            p,
            ImportsAdmin
                | CustomFieldsAdmin
                | ProductsRead
                | ProductsWrite
                | PricesWrite
                | ConfiguratorDesign
                | ConfiguratorUse
                | PurchasingRead
        ),
        _ => false,
    }
}

#[derive(Debug, Clone)]
pub struct CurrentUser {
    pub user_id: Uuid,
    pub email: String,
    pub display_name: String,
    pub company_id: Uuid,
    pub roles: Vec<String>,
    /// Modules switched off for this user in this company (the company's plus their own).
    pub disabled_modules: Vec<Module>,
    /// A service account signed in with an access key (ADR 0115), not a person. Whatever its
    /// roles, it never administers users or sign-in: see [`CurrentUser::can`].
    pub machine: bool,
}

impl CurrentUser {
    /// The module that switches this permission off for the user, if any.
    fn disabling_module(&self, p: Permission) -> Option<Module> {
        permission_module(p).filter(|m| self.disabled_modules.contains(m))
    }

    /// Whether the user's modules are enabled for this module.
    pub fn module_enabled(&self, m: Module) -> bool {
        !self.disabled_modules.contains(&m)
    }

    pub fn can(&self, p: Permission) -> bool {
        // A machine must not be able to create accounts or access keys, or change who may sign in.
        if self.machine && matches!(p, Permission::UsersAdmin | Permission::IdentityAdmin) {
            return false;
        }
        self.disabling_module(p).is_none() && self.roles.iter().any(|r| role_grants(r, p))
    }

    pub fn require(&self, p: Permission) -> Result<(), AppError> {
        if self.can(p) {
            return Ok(());
        }
        match self.disabling_module(p) {
            Some(m) if self.roles.iter().any(|r| role_grants(r, p)) => Err(AppError::Forbidden(
                format!("module {} is disabled ({})", m.code(), p.as_str()),
            )),
            _ => Err(AppError::Forbidden(format!(
                "missing permission {}",
                p.as_str()
            ))),
        }
    }

    /// Passes when the user holds at least one of the permissions; otherwise the error of the
    /// first one.
    pub fn require_any(&self, ps: &[Permission]) -> Result<(), AppError> {
        if ps.iter().any(|p| self.can(*p)) {
            return Ok(());
        }
        match ps.first() {
            Some(p) => self.require(*p),
            None => Err(AppError::Forbidden("missing permission".into())),
        }
    }

    pub fn permissions(&self) -> Vec<Permission> {
        Permission::ALL
            .into_iter()
            .filter(|p| self.can(*p))
            .collect()
    }
}

#[derive(sqlx::FromRow)]
struct UserRow {
    id: Uuid,
    email: String,
    display_name: String,
    oidc_subject: Option<String>,
    is_service: bool,
}

#[derive(sqlx::FromRow)]
struct MembershipRow {
    company_id: Uuid,
    roles: Vec<String>,
    disabled_modules: Vec<String>,
    user_disabled_modules: Vec<String>,
    active: bool,
}

/// The membership of a user in a company: the requested one, or when `company_id` is None the
/// default one, falling back to another active one if the default is deactivated. The one place that reads roles and disabled modules, for a request and for a stored
/// user alike.
async fn find_membership(
    db: &sqlx::PgPool,
    user_id: Uuid,
    company_id: Option<Uuid>,
) -> Result<MembershipRow, AppError> {
    let membership: Option<MembershipRow> = sqlx::query_as(
        "SELECT uc.company_id, uc.roles, c.disabled_modules,
                uc.disabled_modules AS user_disabled_modules, uc.active
         FROM core.user_companies uc JOIN core.companies c ON c.id = uc.company_id
         WHERE uc.user_id = $1 AND (uc.company_id = $2 OR $2 IS NULL)
         ORDER BY uc.active DESC, uc.is_default DESC, uc.company_id
         LIMIT 1",
    )
    .bind(user_id)
    .bind(company_id)
    .fetch_optional(db)
    .await?;
    membership.ok_or_else(|| AppError::Forbidden("no access to the requested company".into()))
}

impl CurrentUser {
    fn assemble(
        user_id: Uuid,
        email: String,
        display_name: String,
        machine: bool,
        membership: MembershipRow,
    ) -> Result<CurrentUser, AppError> {
        if !membership.active {
            return Err(AppError::Forbidden(
                "your access to this company has been deactivated".into(),
            ));
        }
        Ok(CurrentUser {
            user_id,
            email,
            display_name,
            company_id: membership.company_id,
            roles: membership.roles,
            disabled_modules: effective_disabled(
                &membership.disabled_modules,
                &membership.user_disabled_modules,
            ),
            machine,
        })
    }

    /// The user `user_id` as they act in `company_id` right now, for work done on their behalf
    /// outside a request (a background import job): the same roles and disabled modules a request
    /// of theirs would see. Fails with `Forbidden` when the user no longer exists or is
    /// deactivated, is not a member of the company, or their membership is deactivated.
    pub async fn for_member(
        db: &sqlx::PgPool,
        user_id: Uuid,
        company_id: Uuid,
    ) -> Result<CurrentUser, AppError> {
        let user: UserRow = sqlx::query_as(
            "SELECT id, email, display_name, oidc_subject, is_service FROM core.users
             WHERE id = $1 AND active",
        )
        .bind(user_id)
        .fetch_optional(db)
        .await?
        .ok_or_else(|| AppError::Forbidden("the user no longer exists or is deactivated".into()))?;
        let membership = find_membership(db, user_id, Some(company_id)).await?;
        CurrentUser::assemble(
            user.id,
            user.email,
            user.display_name,
            user.is_service,
            membership,
        )
    }
}

impl FromRequestParts<AppState> for CurrentUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let requested_company = match header(parts, COMPANY_HEADER) {
            Some(v) => Some(
                Uuid::parse_str(v)
                    .map_err(|_| AppError::Validation("invalid X-Company-Id".into()))?,
            ),
            None => None,
        };
        // An access key of a service account (ADR 0115) works in every mode that has staff
        // sign-in at all; the prefix tells it apart from a token of the identity provider.
        if !matches!(state.auth.as_ref(), AuthConfig::Disabled)
            && let Some(token) = header(parts, "authorization")
                .and_then(|h| h.strip_prefix("Bearer "))
                .filter(|t| t.starts_with(ACCESS_KEY_PREFIX))
        {
            return service_account(state, token, requested_company).await;
        }
        let (user, oidc) = match state.auth.as_ref() {
            AuthConfig::Dev { default_email } => {
                let email = header(parts, DEV_USER_HEADER)
                    .map(str::to_string)
                    .or_else(|| default_email.clone())
                    .ok_or(AppError::Unauthorized)?;
                let user = find_user_by_email(state, &email)
                    .await?
                    .ok_or(AppError::Unauthorized)?;
                (user, None)
            }
            AuthConfig::Oidc(verifier) => {
                let token = bearer_token(parts).ok_or(AppError::Unauthorized)?;
                let (user, claims, binding) = token_user(state, verifier, token).await?;
                (user, Some((&verifier.settings().mfa, claims, binding)))
            }
            AuthConfig::Disabled => return Err(AppError::Unauthorized),
        };

        let membership = find_membership(&state.db, user.id, requested_company).await?;
        let current = CurrentUser::assemble(
            user.id,
            user.email,
            user.display_name,
            user.is_service,
            membership,
        )?;
        if let Some((policy, claims, binding)) = oidc {
            policy.require(&current.roles, &claims)?;
            if let Some(subject) = binding {
                bind_subject(state, current.user_id, &subject).await?;
            }
        }
        Ok(current)
    }
}

/// The bearer token of a request, if it sends one.
pub fn bearer_token(parts: &Parts) -> Option<&str> {
    header(parts, "authorization")
        .and_then(|h| h.strip_prefix("Bearer "))
        .map(str::trim)
}

/// The person a verified, not revoked token belongs to, with its claims and the subject to bind
/// on a first sign-in. No company, role or MFA check: those come after, per request.
async fn token_user(
    state: &AppState,
    verifier: &crate::identity::IdentityProviders,
    token: &str,
) -> Result<(UserRow, Claims, Option<String>), AppError> {
    let verified = verifier.verify(token).await?;
    let decision = decide(state, &verified.provider, &verified.claims).await?;
    let user = decision.user.ok_or(AppError::Unauthorized)?;
    // Signed out, by itself or everywhere (ADRs 0111 and 0117).
    if crate::staff_session::token_ended(&state.db, user.id, token).await? {
        return Err(AppError::Unauthorized);
    }
    let binding = decision.bind.then_some(decision.subject);
    Ok((user, verified.claims, binding))
}

/// The id of the person a bearer token belongs to, for a request that must work whatever the
/// company memberships and roles are (signing out). `None` without OIDC sign-in.
pub async fn token_user_id(state: &AppState, token: &str) -> Result<Option<Uuid>, AppError> {
    match state.auth.as_ref() {
        AuthConfig::Oidc(verifier) => Ok(Some(token_user(state, verifier, token).await?.0.id)),
        _ => Ok(None),
    }
}

/// The first characters of every access key of a service account.
pub const ACCESS_KEY_PREFIX: &str = "tcs_";

/// What is stored of an access key.
pub fn hash_access_key(key: &str) -> Vec<u8> {
    use sha2::{Digest, Sha256};
    Sha256::digest(key.as_bytes()).to_vec()
}

/// The stored form of the access key a request signs in with, if it signs in with one.
pub fn request_access_key(headers: &axum::http::HeaderMap) -> Option<Vec<u8>> {
    headers
        .get("authorization")?
        .to_str()
        .ok()?
        .trim()
        .strip_prefix("Bearer ")
        .map(str::trim)
        .filter(|t| t.starts_with(ACCESS_KEY_PREFIX))
        .map(hash_access_key)
}

/// Whether an access key (by its stored hash) still signs in to the company: not revoked and not
/// expired. For work that outlives the request the key came with, such as an event stream.
pub async fn access_key_valid(
    db: &sqlx::PgPool,
    company_id: Uuid,
    key_hash: &[u8],
) -> Result<bool, AppError> {
    Ok(sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM core.access_keys
                         WHERE company_id = $1 AND key_hash = $2
                           AND revoked_at IS NULL AND expires_at > now())",
    )
    .bind(company_id)
    .bind(key_hash)
    .fetch_one(db)
    .await?)
}

/// The service account behind an access key (ADR 0115). The key decides the company; an
/// `X-Company-Id` naming another one is refused. 401 for a key that is unknown, revoked or
/// expired, or whose account is gone; 403 when the account is deactivated in the company.
async fn service_account(
    state: &AppState,
    key: &str,
    requested_company: Option<Uuid>,
) -> Result<CurrentUser, AppError> {
    let found: Option<(Uuid, Uuid, Uuid)> = sqlx::query_as(
        "SELECT id, user_id, company_id FROM core.access_keys
         WHERE key_hash = $1 AND revoked_at IS NULL AND expires_at > now()",
    )
    .bind(hash_access_key(key))
    .fetch_optional(&state.db)
    .await?;
    let (key_id, user_id, company_id) = found.ok_or(AppError::Unauthorized)?;
    if requested_company.is_some_and(|c| c != company_id) {
        return Err(AppError::Forbidden(
            "this key belongs to another company".into(),
        ));
    }
    let user: UserRow = sqlx::query_as(
        "SELECT id, email, display_name, oidc_subject, is_service FROM core.users
         WHERE id = $1 AND active AND is_service",
    )
    .bind(user_id)
    .fetch_optional(&state.db)
    .await?
    .ok_or(AppError::Unauthorized)?;
    let membership = find_membership(&state.db, user.id, Some(company_id)).await?;
    let current = CurrentUser::assemble(
        user.id,
        user.email,
        user.display_name,
        user.is_service,
        membership,
    )?;
    // Good enough to see whether a key is still in use; not a write per request.
    sqlx::query(
        "UPDATE core.access_keys SET last_used_at = now()
         WHERE id = $1 AND company_id = $2
           AND (last_used_at IS NULL OR last_used_at < now() - interval '1 minute')",
    )
    .bind(key_id)
    .bind(company_id)
    .execute(&state.db)
    .await?;
    Ok(current)
}

fn header<'a>(parts: &'a Parts, name: &str) -> Option<&'a str> {
    parts
        .headers
        .get(name)
        .and_then(|v| v.to_str().ok())
        .map(str::trim)
        .filter(|v| !v.is_empty())
}

async fn find_user_by_email(state: &AppState, email: &str) -> Result<Option<UserRow>, AppError> {
    Ok(sqlx::query_as(
        "SELECT id, email, display_name, oidc_subject, is_service FROM core.users
         WHERE lower(email) = lower($1) AND active AND NOT is_service",
    )
    .bind(email)
    .fetch_optional(&state.db)
    .await?)
}

/// What signing in with a verified identity would do, without doing it.
#[derive(Debug, Clone)]
pub struct BindingPreview {
    /// `existing_subject` (already bound), `would_bind` (first sign-in binds by e-mail) or `refused`.
    pub outcome: &'static str,
    /// The user it resolves to.
    pub user_id: Option<Uuid>,
    /// That user's e-mail address.
    pub user_email: Option<String>,
    /// Why it is refused.
    pub reason: Option<String>,
}

struct Decision {
    preview: BindingPreview,
    user: Option<UserRow>,
    bind: bool,
    subject: String,
}

/// The value stored in `core.users.oidc_subject`: issuer-qualified (`<issuer>|<sub>`) for database
/// providers, because the same `sub` can repeat across issuers; legacy unqualified for the
/// environment provider (ADR 0055).
pub fn stored_subject(cfg: &ProviderConfig, sub: &str) -> String {
    match cfg.source {
        ProviderSource::Env => sub.to_string(),
        ProviderSource::Database => format!("{}|{}", cfg.issuer, sub),
    }
}

fn refused(reason: &str, subject: String) -> Decision {
    Decision {
        preview: BindingPreview {
            outcome: "refused",
            user_id: None,
            user_email: None,
            reason: Some(reason.into()),
        },
        user: None,
        bind: false,
        subject,
    }
}

async fn decide(
    state: &AppState,
    cfg: &ProviderConfig,
    claims: &Claims,
) -> Result<Decision, AppError> {
    let subject = stored_subject(cfg, &claims.sub);
    let by_subject: Option<UserRow> = sqlx::query_as(
        "SELECT id, email, display_name, oidc_subject, is_service FROM core.users WHERE oidc_subject = $1 AND active AND NOT is_service",
    )
    .bind(&subject)
    .fetch_optional(&state.db)
    .await?;
    if let Some(u) = by_subject {
        return Ok(Decision {
            preview: BindingPreview {
                outcome: "existing_subject",
                user_id: Some(u.id),
                user_email: Some(u.email.clone()),
                reason: None,
            },
            user: Some(u),
            bind: false,
            subject,
        });
    }
    // The first sign-in binds the account by e-mail, as the provider's policy allows (ADR 0047:
    // the bootstrap admin is pre-provisioned by e-mail).
    match cfg.email_policy {
        EmailPolicy::SubjectOnly => {
            return Ok(refused(
                "policy subject_only: no user has this subject set",
                subject,
            ))
        }
        EmailPolicy::RequireVerifiedClaim => {
            if claims.verified(cfg) != Some(true) {
                return Ok(refused(
                    &format!(
                        "the claim {} does not confirm the e-mail address",
                        cfg.verified_claim
                    ),
                    subject,
                ));
            }
        }
        EmailPolicy::TrustProviderEmail => {}
    }
    let Some(email) = claims.email(cfg) else {
        return Ok(refused(
            &format!("the token has no {} claim", cfg.email_claim),
            subject,
        ));
    };
    if !cfg.allowed_email_domains.is_empty() {
        let domain = email.rsplit_once('@').map(|(_, d)| d.to_lowercase());
        if !domain.is_some_and(|d| cfg.allowed_email_domains.contains(&d)) {
            return Ok(refused("the e-mail domain is not allowed", subject));
        }
    }
    let Some(user) = find_user_by_email(state, &email).await? else {
        return Ok(refused("no active user has this e-mail address", subject));
    };
    if user.oidc_subject.is_some() {
        // Bound to a different identity: refuse rather than silently re-bind.
        return Ok(refused(
            "the user is bound to a different identity",
            subject,
        ));
    }
    Ok(Decision {
        preview: BindingPreview {
            outcome: "would_bind",
            user_id: Some(user.id),
            user_email: Some(user.email.clone()),
            reason: None,
        },
        user: Some(user),
        bind: true,
        subject,
    })
}

/// What a verified identity would resolve to, without binding anything.
pub async fn preview_binding(
    state: &AppState,
    cfg: &ProviderConfig,
    claims: &Claims,
) -> Result<BindingPreview, AppError> {
    Ok(decide(state, cfg, claims).await?.preview)
}

/// Persist the subject only after the caller has passed the request's authentication policy.
async fn bind_subject(state: &AppState, user_id: Uuid, subject: &str) -> Result<(), AppError> {
    let done = sqlx::query(
        "UPDATE core.users SET oidc_subject = $1 WHERE id = $2 AND oidc_subject IS NULL",
    )
    .bind(subject)
    .bind(user_id)
    .execute(&state.db)
    .await?;
    if done.rows_affected() != 1 {
        // Another sign-in bound the user first: only the same identity may continue.
        let now: Option<String> =
            sqlx::query_scalar("SELECT oidc_subject FROM core.users WHERE id = $1")
                .bind(user_id)
                .fetch_optional(&state.db)
                .await?
                .flatten();
        if now.as_deref() != Some(subject) {
            return Err(AppError::Unauthorized);
        }
    }
    Ok(())
}

/// Resolves (and on first sign-in binds) the user a verified identity of `cfg` belongs to;
/// returns the user id. Public so the binding can be tested without minting a signed token.
pub async fn bind_oidc_user(
    state: &AppState,
    cfg: &ProviderConfig,
    claims: &Claims,
) -> Result<Uuid, AppError> {
    let decision = decide(state, cfg, claims).await?;
    let user = decision.user.ok_or(AppError::Unauthorized)?;
    if decision.bind {
        bind_subject(state, user.id, &decision.subject).await?;
    }
    Ok(user.id)
}

/// The issuer of the caller's bearer token (unverified; use only after [`CurrentUser`] succeeded
/// in the same handler). None in dev mode.
#[derive(Debug, Clone)]
pub struct CallerIssuer(pub Option<String>);

impl FromRequestParts<AppState> for CallerIssuer {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        Ok(CallerIssuer(match state.auth.as_ref() {
            AuthConfig::Dev { .. } | AuthConfig::Disabled => None,
            AuthConfig::Oidc(_) => header(parts, "authorization")
                .and_then(|h| h.strip_prefix("Bearer "))
                .and_then(peek_issuer)
                .map(|i| normalize_issuer(&i)),
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mfa_policy_checks_exact_signed_claim_shapes_and_configuration() {
        let roles = vec!["admin".to_string()];
        let claims = |evidence: serde_json::Value| {
            let mut raw = evidence.as_object().unwrap().clone();
            raw.insert("sub".into(), serde_json::json!("subject"));
            Claims::from_map(raw).unwrap()
        };
        let policy = MfaPolicy::from_config(Some("admin, viewer"), None).unwrap();
        for rejected in [
            serde_json::json!({}),
            serde_json::json!({"amr": "mfa"}),
            serde_json::json!({"amr": ["pwd", "otp"]}),
            serde_json::json!({"amr": ["MFA"]}),
        ] {
            assert!(policy.require(&roles, &claims(rejected)).is_err());
        }
        let mfa = claims(serde_json::json!({"amr": ["mfa"]}));
        assert!(policy.require(&roles, &mfa).is_ok());

        let context = MfaPolicy::from_config(Some("*"), Some("require-mfa")).unwrap();
        assert!(context.require(&roles, &mfa).is_err());
        assert!(context
            .require(&[], &claims(serde_json::json!({})))
            .is_err());
        for accepted in [
            serde_json::json!({"acr": "require-mfa"}),
            serde_json::json!({"acrs": ["other", "require-mfa"]}),
        ] {
            assert!(context.require(&roles, &claims(accepted)).is_ok());
        }
        assert!(MfaPolicy::from_config(Some("admin, typo"), None).is_err());
        assert!(MfaPolicy::from_config(None, Some("require-mfa")).is_err());
    }

    #[test]
    fn dev_auth_starts_on_loopback_and_elsewhere_only_when_acknowledged_loudly() {
        for ok in ["127.0.0.1:8080", "[::1]:8080", "127.0.0.1:0"] {
            let w = dev_auth_startup(ok.parse().unwrap(), false).unwrap();
            assert_eq!(w.len(), 1, "{ok}");
            assert!(w[0].contains("X-Dev-User"));
        }
        for open in ["0.0.0.0:8080", "[::]:8080", "192.168.1.5:8080"] {
            let e = dev_auth_startup(open.parse().unwrap(), false).unwrap_err();
            assert!(e.contains("refuses to listen"), "{e}");
            let w = dev_auth_startup(open.parse().unwrap(), true).unwrap();
            assert_eq!(w.len(), 2, "{open}");
            assert!(w[1].contains("ALLOW_INSECURE_DEV_AUTH"), "{}", w[1]);
        }
    }

    #[test]
    fn sales_cannot_change_prices_or_products() {
        assert!(role_grants("sales", Permission::QuotationsWrite));
        assert!(!role_grants("sales", Permission::PricesWrite));
        assert!(!role_grants("sales", Permission::ProductsWrite));
    }

    #[test]
    fn viewer_is_read_only() {
        for p in Permission::ALL {
            assert_eq!(role_grants("viewer", p), p.as_str().ends_with(".read"));
        }
    }

    #[test]
    fn only_managers_change_rebates_or_backdate_prices() {
        for p in [Permission::RebatesWrite, Permission::PricesBackdate] {
            assert!(role_grants("sales_manager", p));
            assert!(role_grants("admin", p));
            assert!(!role_grants("sales", p));
        }
        assert!(role_grants("sales_manager", Permission::QuotationsWrite));
    }

    #[test]
    fn production_cannot_email_customers() {
        assert!(role_grants("production", Permission::HelpdeskWrite));
        assert!(!role_grants("production", Permission::HelpdeskReply));
        assert!(role_grants("sales", Permission::HelpdeskReply));
    }

    #[test]
    fn only_admins_manage_sla_policies_and_teams() {
        assert!(role_grants("admin", Permission::HelpdeskAdmin));
        for r in ["sales", "sales_manager", "support", "production", "viewer"] {
            assert!(!role_grants(r, Permission::HelpdeskAdmin), "{r}");
        }
    }

    #[test]
    fn knowledge_base_rights_follow_the_roles() {
        for p in [Permission::KbRead, Permission::KbWrite, Permission::KbAdmin] {
            assert!(role_grants("admin", p));
        }
        for r in ["support", "product_manager"] {
            assert!(role_grants(r, Permission::KbRead) && role_grants(r, Permission::KbWrite));
            assert!(!role_grants(r, Permission::KbAdmin), "{r}");
        }
        for r in ["sales", "sales_manager", "production", "viewer"] {
            assert!(role_grants(r, Permission::KbRead), "{r}");
            assert!(!role_grants(r, Permission::KbWrite), "{r}");
        }
        for r in ["technician", "workshop", "dispatcher"] {
            assert!(!role_grants(r, Permission::KbRead), "{r}");
        }
    }

    #[test]
    fn contacts_are_maintained_by_sales_and_support_only() {
        for r in ["admin", "sales", "sales_manager", "support"] {
            assert!(role_grants(r, Permission::ContactsWrite), "{r}");
        }
        for r in ["production", "product_manager", "viewer"] {
            assert!(!role_grants(r, Permission::ContactsWrite), "{r}");
        }
    }

    #[test]
    fn only_admins_create_departments() {
        for r in [
            "sales",
            "sales_manager",
            "support",
            "workshop",
            "dispatcher",
            "technician",
            "viewer",
        ] {
            assert!(!role_grants(r, Permission::DepartmentsWrite), "{r}");
        }
        assert!(role_grants("admin", Permission::DepartmentsWrite));
    }

    #[test]
    fn workshop_and_field_roles_are_narrow() {
        // The workshop works on repairs but does not route them; technicians cannot plan.
        assert!(role_grants("workshop", Permission::RepairsWrite));
        assert!(!role_grants("workshop", Permission::RepairsRoute));
        assert!(role_grants("support", Permission::RepairsRoute));
        // Only the workshop and the escalation owner may declare a warranty void.
        for r in ["workshop", "sales_manager", "admin"] {
            assert!(role_grants(r, Permission::RepairsWarrantyVoid), "{r}");
        }
        for r in [
            "support",
            "sales",
            "repair_intake",
            "goods_in",
            "viewer",
            "dispatcher",
        ] {
            assert!(!role_grants(r, Permission::RepairsWarrantyVoid), "{r}");
        }
        assert!(role_grants("technician", Permission::FieldWork));
        assert!(!role_grants("technician", Permission::FieldPlan));
        assert!(!role_grants("technician", Permission::RepairsRead));
        assert!(!role_grants("technician", Permission::CustomersRead));
        assert!(role_grants("dispatcher", Permission::FieldPlan));
        assert!(!role_grants("dispatcher", Permission::FieldWork));
    }

    #[test]
    fn package_rights_follow_the_hand_over_steps() {
        // Step 1: the dock registers and photographs, but cannot open, match or route.
        for p in [Permission::PackagesRead, Permission::PackagesWrite] {
            assert!(role_grants("goods_in", p), "{}", p.as_str());
        }
        for p in [
            Permission::PackagesOpen,
            Permission::RepairsIntake,
            Permission::RepairsRoute,
            Permission::RepairsWrite,
        ] {
            assert!(!role_grants("goods_in", p), "{}", p.as_str());
        }
        assert!(role_grants("goods_in", Permission::RepairsRead));
        // Steps 2 to 4.
        for p in [
            Permission::PackagesRead,
            Permission::PackagesWrite,
            Permission::PackagesOpen,
            Permission::RepairsIntake,
            Permission::RepairsRoute,
            Permission::RepairsWrite,
        ] {
            assert!(role_grants("repair_intake", p), "{}", p.as_str());
        }
        assert!(!role_grants("repair_intake", Permission::UsersAdmin));
        // Triage roles that exist already.
        for r in ["support", "sales_manager"] {
            for p in [
                Permission::RepairsIntake,
                Permission::PackagesRead,
                Permission::PackagesOpen,
            ] {
                assert!(role_grants(r, p), "{r} {}", p.as_str());
            }
            assert!(!role_grants(r, Permission::PackagesWrite), "{r}");
        }
        assert!(role_grants("sales", Permission::PackagesRead));
        assert!(!role_grants("sales", Permission::PackagesOpen));
        assert!(!role_grants("sales", Permission::RepairsIntake));
        for r in ["dispatcher", "viewer"] {
            assert!(role_grants(r, Permission::PackagesRead), "{r}");
            assert!(!role_grants(r, Permission::PackagesWrite), "{r}");
        }
        assert!(role_grants("logistics", Permission::PackagesRead));
        assert!(role_grants("logistics", Permission::PackagesWrite));
        assert!(!role_grants("logistics", Permission::PackagesOpen));
        // The workshop and field roles are unchanged in this phase.
        for r in ["workshop", "technician", "warehouse", "production"] {
            assert!(!role_grants(r, Permission::PackagesWrite), "{r}");
            assert!(!role_grants(r, Permission::PackagesOpen), "{r}");
            assert!(!role_grants(r, Permission::RepairsIntake), "{r}");
        }
    }

    #[test]
    fn configured_quotation_import() {
        assert!(ROLES.contains(&"integration"));
        let granted: Vec<Permission> = Permission::ALL
            .into_iter()
            .filter(|p| role_grants("integration", *p))
            .collect();
        assert_eq!(
            granted,
            [
                Permission::CustomersRead,
                Permission::ProductsRead,
                Permission::QuotationsRead,
                Permission::QuotationsImport,
            ]
        );
        for r in ["admin", "sales_manager"] {
            assert!(role_grants(r, Permission::QuotationsImport), "{r}");
        }
        for r in ["sales", "support", "viewer", "logistics", "product_manager"] {
            assert!(!role_grants(r, Permission::QuotationsImport), "{r}");
        }
    }

    #[test]
    fn production_rights_follow_the_roles() {
        use Permission::*;
        let who = |p: Permission| -> Vec<&str> {
            ROLES
                .iter()
                .copied()
                .filter(|r| role_grants(r, p))
                .collect()
        };
        // Planning and running are separate; only the administrator keeps the divisions.
        assert_eq!(who(ProductionAdmin), vec!["admin"]);
        assert_eq!(
            who(ProductionWrite),
            vec!["admin", "sales_manager", "production"]
        );
        assert_eq!(who(ProductionRun), vec!["admin", "production", "warehouse"]);
        for r in ["sales", "support", "product_manager", "viewer"] {
            assert!(role_grants(r, ProductionRead), "{r}");
            assert!(!role_grants(r, ProductionWrite), "{r}");
        }
        for r in ["technician", "logistics", "goods_in", "integration"] {
            assert!(!role_grants(r, ProductionRead), "{r}");
        }
    }

    #[test]
    fn delivery_rights_follow_the_roles() {
        use Permission::*;
        let who = |p: Permission| -> Vec<&str> {
            ROLES
                .iter()
                .copied()
                .filter(|r| role_grants(r, p))
                .collect()
        };
        // Planning and shipping are separate; only the administrator changes the settings.
        assert_eq!(who(DeliveryAdmin), vec!["admin"]);
        assert_eq!(who(DeliveryShip), vec!["admin", "warehouse", "logistics"]);
        assert_eq!(
            who(DeliveryWrite),
            vec!["admin", "sales_manager", "sales", "warehouse", "logistics"]
        );
        assert_eq!(
            who(DeliveryOverrideClosure),
            vec!["admin", "sales_manager", "logistics"]
        );
        for r in ["support", "viewer", "dispatcher", "production"] {
            assert!(role_grants(r, DeliveryRead), "{r}");
            assert!(!role_grants(r, DeliveryWrite), "{r}");
        }
        for r in ["technician", "goods_in", "integration"] {
            assert!(!role_grants(r, DeliveryRead), "{r}");
        }
    }

    #[test]
    fn configurator_rights_follow_the_roles() {
        for r in ["admin", "product_manager", "sales_manager"] {
            assert!(role_grants(r, Permission::ConfiguratorDesign), "{r}");
        }
        for r in ["admin", "sales", "sales_manager"] {
            assert!(role_grants(r, Permission::ConfiguratorUse), "{r}");
        }
        for r in ROLES
            .iter()
            .filter(|r| !["admin", "product_manager", "sales_manager", "deployer"].contains(r))
        {
            assert!(!role_grants(r, Permission::ConfiguratorDesign), "{r}");
        }
        for r in [
            "viewer",
            "support",
            "integration",
            "product_manager",
            "logistics",
        ] {
            assert!(!role_grants(r, Permission::ConfiguratorUse), "{r}");
        }
    }

    #[test]
    fn inventory_rights_follow_the_roles() {
        for p in [
            Permission::InventoryRead,
            Permission::InventoryWrite,
            Permission::InventoryAdmin,
            Permission::InventoryCost,
        ] {
            assert!(role_grants("admin", p));
        }
        for r in ["sales", "sales_manager", "support", "viewer", "workshop"] {
            assert!(role_grants(r, Permission::InventoryRead), "{r}");
            assert!(!role_grants(r, Permission::InventoryWrite), "{r}");
        }
        for r in ["production", "warehouse"] {
            assert!(role_grants(r, Permission::InventoryWrite), "{r}");
            assert!(!role_grants(r, Permission::InventoryAdmin), "{r}");
        }
        // Cost is not for sales, the warehouse or production.
        for r in [
            "sales",
            "sales_manager",
            "support",
            "production",
            "warehouse",
            "viewer",
        ] {
            assert!(!role_grants(r, Permission::InventoryCost), "{r}");
        }
        assert!(role_grants("product_manager", Permission::InventoryCost));
        assert!(!role_grants("technician", Permission::InventoryRead));
    }

    #[test]
    fn shipping_is_for_logistics_and_admins_only() {
        for r in ["admin", "logistics"] {
            assert!(role_grants(r, Permission::ShippingManage), "{r}");
        }
        for r in [
            "sales",
            "sales_manager",
            "support",
            "production",
            "warehouse",
            "product_manager",
            "viewer",
            "technician",
            "purchaser",
        ] {
            assert!(!role_grants(r, Permission::ShippingManage), "{r}");
        }
        assert!(role_grants("logistics", Permission::QuotationsRead));
        assert!(!role_grants("logistics", Permission::QuotationsWrite));
    }

    #[test]
    fn purchasing_rights_follow_the_roles() {
        for p in [
            Permission::PurchasingRead,
            Permission::PurchasingWrite,
            Permission::PurchasingApprove,
            Permission::GoodsReceipt,
        ] {
            assert!(role_grants("admin", p));
            assert!(role_grants("purchaser", p));
        }
        // Warehouse can read purchasing and receive goods.
        assert!(role_grants("warehouse", Permission::PurchasingRead));
        assert!(role_grants("warehouse", Permission::GoodsReceipt));
        assert!(!role_grants("warehouse", Permission::PurchasingWrite));
        assert!(!role_grants("warehouse", Permission::PurchasingApprove));

        // Logistics, production, and viewer can read purchasing only.
        for r in ["logistics", "production", "viewer"] {
            assert!(role_grants(r, Permission::PurchasingRead), "{r}");
            assert!(!role_grants(r, Permission::PurchasingWrite), "{r}");
            assert!(!role_grants(r, Permission::PurchasingApprove), "{r}");
            assert!(!role_grants(r, Permission::GoodsReceipt), "{r}");
        }
    }

    #[test]
    fn finance_rights_follow_the_roles() {
        for p in [
            Permission::FinanceRead,
            Permission::FinanceWrite,
            Permission::FinanceApprove,
        ] {
            assert!(role_grants("admin", p));
            assert!(role_grants("finance", p));
            assert_eq!(p.as_str().split('.').next(), Some("finance"));
        }
        // The purchaser sees invoices but cannot register or approve them.
        assert!(role_grants("purchaser", Permission::FinanceRead));
        assert!(!role_grants("purchaser", Permission::FinanceWrite));
        assert!(!role_grants("purchaser", Permission::FinanceApprove));
        // The viewer reads everything (every `.read` permission), but cannot write or approve.
        assert!(role_grants("viewer", Permission::FinanceRead));
        assert!(!role_grants("viewer", Permission::FinanceWrite));
        for r in ["sales", "warehouse", "logistics", "production"] {
            assert!(!role_grants(r, Permission::FinanceRead), "{r}");
        }
    }

    #[test]
    fn accounting_rights_follow_the_roles() {
        let all = [
            Permission::AccountingRead,
            Permission::AccountingWrite,
            Permission::AccountingPost,
            Permission::AccountingAdmin,
        ];
        for p in all {
            assert!(role_grants("admin", p));
            assert!(role_grants("accountant", p));
            assert_eq!(p.as_str().split('.').next(), Some("accounting"));
        }
        // Accounts payable and the viewer read the ledger; neither writes or posts.
        for r in ["finance", "viewer"] {
            assert!(role_grants(r, Permission::AccountingRead), "{r}");
            for p in &all[1..] {
                assert!(!role_grants(r, *p), "{r}");
            }
        }
        for r in [
            "sales",
            "warehouse",
            "purchaser",
            "production",
            "integration",
        ] {
            assert!(!role_grants(r, Permission::AccountingRead), "{r}");
        }
        // The accountant does not write the documents behind the entries.
        assert!(!role_grants("accountant", Permission::FinanceWrite));
        assert!(!role_grants("accountant", Permission::CustomerBillingPost));
    }

    #[test]
    fn only_admins_administer_users() {
        assert!(role_grants("admin", Permission::UsersAdmin));
        for r in ROLES.iter().filter(|r| **r != "admin") {
            assert!(!role_grants(r, Permission::UsersAdmin), "{r}");
        }
    }

    #[test]
    fn only_admins_administer_identity() {
        for r in ROLES {
            assert_eq!(
                role_grants(r, Permission::IdentityAdmin),
                r == "admin",
                "{r}"
            );
        }
    }

    #[test]
    fn everyone_but_the_viewer_and_the_machine_accounts_has_a_to_do_list() {
        for r in ROLES {
            assert_eq!(
                role_grants(r, Permission::TodoUse),
                !matches!(r, "viewer" | "integration" | "deployer"),
                "{r}"
            );
        }
        assert_eq!(Permission::TodoUse.as_str(), "todo.use");
        assert!(!role_grants("nobody", Permission::TodoUse));
    }

    #[test]
    fn everyone_but_the_machine_accounts_has_a_calendar_and_the_viewer_only_reads_it() {
        for r in ROLES {
            let machine = matches!(r, "integration" | "deployer");
            assert_eq!(role_grants(r, Permission::CalendarRead), !machine, "{r}");
            assert_eq!(
                role_grants(r, Permission::CalendarWrite),
                !machine && r != "viewer",
                "{r}"
            );
        }
        assert_eq!(Permission::CalendarRead.as_str(), "calendar.read");
        assert_eq!(Permission::CalendarWrite.as_str(), "calendar.write");
        assert!(!role_grants("nobody", Permission::CalendarRead));
    }

    #[test]
    fn only_admins_and_the_deployer_define_custom_fields() {
        for r in ROLES {
            assert_eq!(
                role_grants(r, Permission::CustomFieldsAdmin),
                matches!(r, "admin" | "deployer"),
                "{r}"
            );
        }
        assert_eq!(
            Permission::CustomFieldsAdmin.as_str(),
            "custom_fields.admin"
        );
    }

    #[test]
    fn only_admins_and_the_deployer_administer_imports() {
        for r in ROLES {
            assert_eq!(
                role_grants(r, Permission::ImportsAdmin),
                matches!(r, "admin" | "deployer"),
                "{r}"
            );
        }
        assert_eq!(Permission::ImportsAdmin.as_str(), "imports.admin");
    }

    #[test]
    fn the_deployer_brings_configuration_in_and_nothing_else() {
        let granted: Vec<&str> = Permission::ALL
            .into_iter()
            .filter(|p| role_grants("deployer", *p))
            .map(Permission::as_str)
            .collect();
        assert_eq!(
            granted,
            [
                "products.read",
                "products.write",
                "prices.write",
                "purchasing.read",
                "configurator.design",
                "configurator.use",
                "imports.admin",
                "custom_fields.admin",
            ]
        );
    }

    #[test]
    fn only_admins_view_the_audit_trail() {
        for r in ROLES {
            assert_eq!(role_grants(r, Permission::AuditView), r == "admin", "{r}");
        }
        assert_eq!(Permission::AuditView.as_str(), "audit.view");
    }

    #[test]
    fn every_listed_role_grants_something_and_the_list_has_no_duplicates() {
        for r in ROLES {
            assert!(Permission::ALL.iter().any(|p| role_grants(r, *p)), "{r}");
        }
        let mut sorted = ROLES.to_vec();
        sorted.sort();
        sorted.dedup();
        assert_eq!(sorted.len(), ROLES.len());
    }

    fn user(roles: &[&str], disabled: &[Module]) -> CurrentUser {
        CurrentUser {
            user_id: Uuid::nil(),
            email: "a@example.com".into(),
            display_name: "A".into(),
            company_id: Uuid::nil(),
            roles: roles.iter().map(|r| r.to_string()).collect(),
            disabled_modules: disabled.to_vec(),
            machine: false,
        }
    }

    #[test]
    fn a_disabled_module_removes_its_permissions_and_says_why() {
        let u = user(&["admin"], &[Module::Kb]);
        assert!(!u.can(Permission::KbRead));
        assert!(u.can(Permission::QuotationsRead));
        assert!(u.can(Permission::UsersAdmin));
        let msg = u.require(Permission::KbWrite).unwrap_err().to_string();
        assert!(msg.contains("module kb is disabled"), "{msg}");
        assert!(!u.permissions().contains(&Permission::KbRead));
        // Not granted by the role at all: the plain message.
        let v = user(&["viewer"], &[Module::Kb]);
        let msg = v
            .require(Permission::ProductsWrite)
            .unwrap_err()
            .to_string();
        assert!(msg.contains("missing permission"), "{msg}");
    }

    #[test]
    fn unknown_role_grants_nothing() {
        assert!(Permission::ALL.iter().all(|p| !role_grants("intern", *p)));
    }
}
