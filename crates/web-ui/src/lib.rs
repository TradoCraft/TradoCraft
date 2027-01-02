pub mod api;
pub mod components;
pub mod i18n;
pub mod pages;
pub mod return_to;
pub mod session_store;
pub mod state;
pub mod tutorial;

use leptos::prelude::*;
use leptos_router::components::{Redirect, Route, Router, Routes};
use leptos_router::path;

use crate::components::banners::{setup_worker_probe, spawn_environment_probe};
use crate::components::chatter::setup_inbox_probe;
use crate::components::portal_shell::{PortalShell, PublicShell};
use crate::components::shell::AppShell;
use crate::components::todo_widgets::setup_todo_counts_probe;
use crate::pages::admin::AdminPage;
use crate::pages::answers::AnswersPage;
use crate::pages::customers::CustomersPage;
use crate::pages::delivery::detail::DeliveryDetailPage;
use crate::pages::delivery::pack::PackPage;
use crate::pages::delivery::pick::PickPage;
use crate::pages::delivery::pick_lists::{PickListsPage, PlanPickingPage};
use crate::pages::delivery::settings::DeliverySettingsPage;
use crate::pages::delivery::DeliveriesPage;
use crate::pages::field::contracts::{FieldContractDetailPage, FieldContractsPage};
use crate::pages::field::equipment::CustomerEquipmentPage;
use crate::pages::field::job_detail::FieldJobDetailPage;
use crate::pages::field::FieldJobsPage;
use crate::pages::finance::supplier_invoice_detail::SupplierInvoiceDetailPage;
use crate::pages::finance::FinancePage;
use crate::pages::helpdesk::HelpdeskPage;
use crate::pages::home::HomePage;
use crate::pages::inventory::count_accuracy::CountAccuracyPage;
use crate::pages::inventory::count_plan::CountPlanPage;
use crate::pages::inventory::counts::{StockCountDetailPage, StockCountsPage};
use crate::pages::inventory::lot::LotPage;
use crate::pages::inventory::lot_rules::LotRulesPage;
use crate::pages::inventory::lots::LotsPage;
use crate::pages::inventory::product_stock::ProductStockPage;
use crate::pages::inventory::put_away::PutAwayPage;
use crate::pages::inventory::put_away_rules::PutAwayRulesPage;
use crate::pages::inventory::recall::RecallPage;
use crate::pages::inventory::recall_mail::RecallMailPage;
use crate::pages::inventory::recalls::RecallsPage;
use crate::pages::inventory::replenishment::ReplenishmentPage;
use crate::pages::inventory::replenishment_levels::ReplenishmentLevelsPage;
use crate::pages::inventory::serial_count::SerialCountPage;
use crate::pages::inventory::serial_counts::SerialCountsPage;
use crate::pages::inventory::trace::TracePage;
use crate::pages::inventory::transfer::TransferPage;
use crate::pages::inventory::transfers::TransfersPage;
use crate::pages::inventory::warehouses::WarehousesPage;
use crate::pages::inventory::InventoryPage;
use crate::pages::kb::KbPage;
use crate::pages::login::LoginPage;
use crate::pages::orders::OrdersPage;
use crate::pages::packages::intake::RepairIntakePage;
use crate::pages::packages::PackagesPage;
use crate::pages::placeholder::PlaceholderPage;
use crate::pages::planning::settings::PlanningSettingsPage;
use crate::pages::planning::PlanningPage;
use crate::pages::portal::PortalPage;
use crate::pages::price_lists::editor::PriceListEditorPage;
use crate::pages::price_lists::PriceListsPage;
use crate::pages::products::ProductsPage;
use crate::pages::purchasing::order_detail::PurchaseOrderDetailPage;
use crate::pages::purchasing::receipt_detail::GoodsReceiptDetailPage;
use crate::pages::purchasing::PurchasingPage;
use crate::pages::quotations::QuotationsPage;
use crate::pages::record_detail::{DetailKind, RecordDetailPage};
use crate::pages::repairs::departments::RepairDepartmentsPage;
use crate::pages::repairs::detail::RepairDetailPage;
use crate::pages::repairs::RepairsPage;
use crate::pages::setup::SetupPage;
use crate::pages::shipping::ShippingPage;
use crate::pages::todo::TodoPage;
use crate::state::{apply_theme_to_dom, AppContext};

#[component]
pub fn App() -> impl IntoView {
    let ctx = AppContext::new();
    provide_context(ctx);
    crate::pages::inventory::provide_unanswered();
    let initial_portal_base = ctx.draft_connection.with_untracked(|c| match c {
        crate::api::ConnectionMode::Live(s) => s.base_url.clone(),
        crate::api::ConnectionMode::MockDemo => String::new(),
    });
    provide_context(crate::components::portal_shell::PortalContext::new(
        initial_portal_base,
    ));
    // Interface texts at runtime (ADR 0101): load the chosen language, and the company's own
    // texts once signed in.
    let i18n = crate::i18n::I18n::new();
    i18n.install();
    let signed_in = Memo::new(move |_| ctx.session.with(Option::is_some));
    Effect::new(move |_| {
        i18n.language.track();
        // Read, not only tracked: a memo that was never read does not notice the session.
        signed_in.get();
        crate::i18n::load_catalogue(ctx, i18n);
    });

    // A remembered session (see `session_store`): confirm it with the server once at start, so a
    // link opened from another application does not begin signed out.
    // A sign-in or sign-out while the check runs wins: the late answer then changes nothing, so it
    // can neither forget the new remembered login nor bring back the one just signed out.
    if let Some(stored) = crate::session_store::load() {
        let epoch = ctx.session_epoch.get_untracked();
        leptos::task::spawn_local(async move {
            use crate::api::{ApiClient, ConnectionMode, WebApiClient};
            let connection = ConnectionMode::Live(stored);
            let result = WebApiClient.get_me(&connection).await;
            if ctx.session_epoch.try_get_untracked() != Some(epoch) {
                let _ = ctx.session_restoring.try_set(false);
                return;
            }
            match result {
                Ok(me) => {
                    if ctx.session.get_untracked().is_none() {
                        ctx.start_session(connection, me);
                    }
                }
                // The server no longer accepts it (expired or revoked): forget it. A network
                // failure keeps it, so a brief outage does not sign everyone out.
                Err(err) if matches!(err.status(), Some(401 | 403)) => {
                    crate::session_store::clear();
                }
                Err(_) => {}
            }
            ctx.session_restoring.set(false);
        });
    }

    spawn_environment_probe(ctx);
    setup_worker_probe(ctx);
    setup_inbox_probe(ctx);
    setup_todo_counts_probe(ctx);

    Effect::new(move |_| {
        apply_theme_to_dom(ctx.theme.get());
    });

    view! {
        <Router base="/app">
            <Routes fallback=|| view! {
                <AppShell>
                    <PlaceholderPage title="Not found" route="404" />
                </AppShell>
            }>
                <Route path=path!("") view=|| view! { <Redirect path="/home" /> } />
                <Route path=path!("/login") view=LoginPage />
                <Route path=path!("/setup") view=SetupPage />
                <Route
                    path=path!("/home")
                    view=|| view! {
                        <AppShell>
                            <HomePage />
                        </AppShell>
                    }
                />
                <Route
                    path=path!("/products")
                    view=|| view! {
                        <AppShell>
                            <ProductsPage />
                        </AppShell>
                    }
                />
                <Route
                    path=path!("/products/:id")
                    view=|| view! {
                        <AppShell>
                            <RecordDetailPage kind=DetailKind::Product />
                        </AppShell>
                    }
                />
                <Route
                    path=path!("/customers")
                    view=|| view! {
                        <AppShell>
                            <CustomersPage />
                        </AppShell>
                    }
                />
                <Route
                    path=path!("/customers/mail-merge")
                    view=|| view! {
                        <AppShell>
                            <crate::pages::mail_merge::MailMergePage />
                        </AppShell>
                    }
                />
                <Route
                    path=path!("/customers/:id")
                    view=|| view! {
                        <AppShell>
                            <RecordDetailPage kind=DetailKind::Customer />
                        </AppShell>
                    }
                />
                <Route
                    path=path!("/price-lists")
                    view=|| view! {
                        <AppShell>
                            <PriceListsPage />
                        </AppShell>
                    }
                />
                <Route
                    path=path!("/price-lists/:id")
                    view=|| view! {
                        <AppShell>
                            <PriceListEditorPage />
                        </AppShell>
                    }
                />
                <Route
                    path=path!("/opportunities")
                    view=|| view! {
                        <AppShell>
                            <pages::opportunities::OpportunitiesPage />
                        </AppShell>
                    }
                />
                <Route
                    path=path!("/opportunities/:id")
                    view=|| view! {
                        <AppShell><pages::opportunities::OpportunityDetailPage /></AppShell>
                    }
                />
                <Route
                    path=path!("/quotations")
                    view=|| view! {
                        <AppShell>
                            <QuotationsPage />
                        </AppShell>
                    }
                />
                <Route
                    path=path!("/favorites")
                    view=|| view! {
                        <AppShell>
                            <crate::pages::favorites::FavoritesPage />
                        </AppShell>
                    }
                />
                <Route
                    path=path!("/quotations/:id")
                    view=|| view! {
                        <AppShell>
                            <RecordDetailPage kind=DetailKind::Quotation />
                        </AppShell>
                    }
                />
                <Route path=path!("/configurator/configurations/:id") view=|| view! {
                    <AppShell><pages::configurator::SavedConfiguration /></AppShell>
                } />
                <Route path=path!("/configurator/builder") view=|| view! {
                    <AppShell><pages::configurator::ConfiguratorBuilder /></AppShell>
                } />
                <Route path=path!("/configurator/builder/models/:id") view=|| view! {
                    <AppShell><pages::configurator::ConfiguratorModel /></AppShell>
                } />
                <Route path=path!("/configurator/builder/revisions/:id") view=|| view! {
                    <AppShell><pages::configurator::ConfiguratorRevision /></AppShell>
                } />
                <Route
                    path=path!("/configurator")
                    view=|| view! {
                        <AppShell>
                            <pages::configurator::ConfiguratorPage />
                        </AppShell>
                    }
                />
                <Route
                    path=path!("/orders")
                    view=|| view! {
                        <AppShell>
                            <OrdersPage />
                        </AppShell>
                    }
                />
                <Route
                    path=path!("/orders/:id")
                    view=|| view! {
                        <AppShell>
                            <RecordDetailPage kind=DetailKind::Order />
                        </AppShell>
                    }
                />
                <Route
                    path=path!("/delivery")
                    view=|| view! {
                        <AppShell>
                            <DeliveriesPage />
                        </AppShell>
                    }
                />
                <Route
                    path=path!("/delivery/settings")
                    view=|| view! {
                        <AppShell>
                            <DeliverySettingsPage />
                        </AppShell>
                    }
                />
                <Route
                    path=path!("/delivery/pick-lists")
                    view=|| view! {
                        <AppShell>
                            <PickListsPage />
                        </AppShell>
                    }
                />
                <Route
                    path=path!("/delivery/pick-lists/new")
                    view=|| view! {
                        <AppShell>
                            <PlanPickingPage />
                        </AppShell>
                    }
                />
                <Route
                    path=path!("/delivery/pick-lists/:id")
                    view=|| view! {
                        <AppShell>
                            <PickPage />
                        </AppShell>
                    }
                />
                <Route
                    path=path!("/delivery/:id/pack")
                    view=|| view! {
                        <AppShell>
                            <PackPage />
                        </AppShell>
                    }
                />
                <Route
                    path=path!("/delivery/:id")
                    view=|| view! {
                        <AppShell>
                            <DeliveryDetailPage />
                        </AppShell>
                    }
                />
                <Route
                    path=path!("/shipping")
                    view=|| view! {
                        <AppShell>
                            <ShippingPage />
                        </AppShell>
                    }
                />
                <Route
                    path=path!("/kb")
                    view=|| view! {
                        <AppShell>
                            <KbPage />
                        </AppShell>
                    }
                />
                <Route
                    path=path!("/kb/documents")
                    view=|| view! {
                        <AppShell>
                            <crate::pages::kb_extras::KbDocumentsPage />
                        </AppShell>
                    }
                />
                <Route
                    path=path!("/kb/categories")
                    view=|| view! {
                        <AppShell>
                            <crate::pages::kb_extras::KbCategoriesPage />
                        </AppShell>
                    }
                />
                <Route
                    path=path!("/kb/:id")
                    view=|| view! {
                        <AppShell>
                            <RecordDetailPage kind=DetailKind::KbEntry />
                        </AppShell>
                    }
                />
                <Route
                    path=path!("/portal")
                    view=|| view! {
                        <PortalShell>
                            <PortalPage />
                        </PortalShell>
                    }
                />
                <Route
                    path=path!("/portal/repairs")
                    view=|| view! {
                        <PortalShell>
                            <crate::pages::portal_extras::PortalRepairsPage />
                        </PortalShell>
                    }
                />
                <Route
                    path=path!("/portal/help")
                    view=|| view! {
                        <PortalShell>
                            <crate::pages::portal_extras::PortalHelpPage />
                        </PortalShell>
                    }
                />
                <Route
                    path=path!("/portal/profile")
                    view=|| view! {
                        <PortalShell>
                            <crate::pages::portal_extras::PortalProfilePage />
                        </PortalShell>
                    }
                />
                <Route
                    path=path!("/csat")
                    view=|| view! {
                        <PublicShell>
                            <crate::pages::portal_extras::PublicCsatPage />
                        </PublicShell>
                    }
                />
                <Route
                    path=path!("/csat/:token")
                    view=|| view! {
                        <PublicShell>
                            <crate::pages::portal_extras::PublicCsatPage />
                        </PublicShell>
                    }
                />
                <Route
                    path=path!("/unsubscribe")
                    view=|| view! {
                        <PublicShell>
                            <crate::pages::portal_extras::PublicUnsubscribePage />
                        </PublicShell>
                    }
                />
                <Route
                    path=path!("/helpdesk")
                    view=|| view! {
                        <AppShell>
                            <HelpdeskPage />
                        </AppShell>
                    }
                />
                <Route
                    path=path!("/helpdesk/incoming-call")
                    view=|| view! {
                        <AppShell>
                            <crate::pages::incoming_call::IncomingCallPage />
                        </AppShell>
                    }
                />
                <Route
                    path=path!("/helpdesk/answers")
                    view=|| view! {
                        <AppShell>
                            <AnswersPage />
                        </AppShell>
                    }
                />
                <Route
                    path=path!("/helpdesk/settings")
                    view=|| view! {
                        <AppShell>
                            <crate::pages::helpdesk_admin::HelpdeskSettingsPage />
                        </AppShell>
                    }
                />
                <Route
                    path=path!("/helpdesk/calendar")
                    view=|| view! {
                        <AppShell>
                            <crate::pages::helpdesk_admin::HelpdeskCalendarPage />
                        </AppShell>
                    }
                />
                <Route
                    path=path!("/helpdesk/automation")
                    view=|| view! {
                        <AppShell>
                            <crate::pages::helpdesk_admin::HelpdeskAutomationPage />
                        </AppShell>
                    }
                />
                <Route
                    path=path!("/helpdesk/reports")
                    view=|| view! {
                        <AppShell>
                            <crate::pages::helpdesk_admin::HelpdeskReportsPage />
                        </AppShell>
                    }
                />
                <Route
                    path=path!("/helpdesk/:id")
                    view=|| view! {
                        <AppShell>
                            <RecordDetailPage kind=DetailKind::Ticket />
                        </AppShell>
                    }
                />
                <Route
                    path=path!("/todo")
                    view=|| view! {
                        <AppShell>
                            <TodoPage />
                        </AppShell>
                    }
                />
                <Route
                    path=path!("/repairs")
                    view=|| view! {
                        <AppShell>
                            <RepairsPage />
                        </AppShell>
                    }
                />
                <Route
                    path=path!("/repairs/departments")
                    view=|| view! {
                        <AppShell>
                            <RepairDepartmentsPage />
                        </AppShell>
                    }
                />
                <Route
                    path=path!("/repairs/:id")
                    view=|| view! {
                        <AppShell>
                            <RepairDetailPage />
                        </AppShell>
                    }
                />
                <Route
                    path=path!("/packages")
                    view=|| view! {
                        <AppShell>
                            <PackagesPage />
                        </AppShell>
                    }
                />
                <Route
                    path=path!("/intake")
                    view=|| view! {
                        <AppShell>
                            <RepairIntakePage />
                        </AppShell>
                    }
                />
                <Route
                    path=path!("/jobs")
                    view=|| view! {
                        <AppShell>
                            <FieldJobsPage />
                        </AppShell>
                    }
                />
                <Route
                    path=path!("/jobs/contracts")
                    view=|| view! {
                        <AppShell>
                            <FieldContractsPage />
                        </AppShell>
                    }
                />
                <Route
                    path=path!("/jobs/contracts/:id")
                    view=|| view! {
                        <AppShell>
                            <FieldContractDetailPage />
                        </AppShell>
                    }
                />
                <Route
                    path=path!("/jobs/equipment/:customerId")
                    view=|| view! {
                        <AppShell>
                            <CustomerEquipmentPage />
                        </AppShell>
                    }
                />
                <Route
                    path=path!("/jobs/:id")
                    view=|| view! {
                        <AppShell>
                            <FieldJobDetailPage />
                        </AppShell>
                    }
                />
                <Route
                    path=path!("/calendar")
                    view=|| view! {
                        <AppShell>
                            <pages::calendar::CalendarPage />
                        </AppShell>
                    }
                />
                <Route
                    path=path!("/planning/settings")
                    view=|| view! {
                        <AppShell>
                            <PlanningSettingsPage />
                        </AppShell>
                    }
                />
                <Route
                    path=path!("/planning")
                    view=|| view! {
                        <AppShell>
                            <PlanningPage />
                        </AppShell>
                    }
                />
                <Route
                    path=path!("/production")
                    view=|| view! {
                        <AppShell>
                            <pages::production::ProductionPage />
                        </AppShell>
                    }
                />
                <Route
                    path=path!("/production/release")
                    view=|| view! {
                        <AppShell><pages::production::ProductionReleasePage /></AppShell>
                    }
                />
                <Route
                    path=path!("/production/divisions")
                    view=|| view! {
                        <AppShell><pages::production::ProductionDivisionsPage /></AppShell>
                    }
                />
                <Route
                    path=path!("/production/work-centres")
                    view=|| view! {
                        <AppShell><pages::production::ProductionWorkCentresPage /></AppShell>
                    }
                />
                <Route
                    path=path!("/production/capacity")
                    view=|| view! {
                        <AppShell><pages::production_board::ProductionCapacityPage /></AppShell>
                    }
                />
                <Route
                    path=path!("/production/board")
                    view=|| view! {
                        <AppShell><pages::production_board::ProductionBoardPage /></AppShell>
                    }
                />
                <Route
                    path=path!("/production/:id")
                    view=|| view! {
                        <AppShell><pages::production_detail::ProductionDetailPage /></AppShell>
                    }
                />
                <Route
                    path=path!("/mrp/forecasts")
                    view=|| view! {
                        <AppShell><pages::mrp_forecasts::MrpForecastsPage /></AppShell>
                    }
                />
                <Route
                    path=path!("/mrp")
                    view=|| view! {
                        <AppShell>
                            <pages::mrp::MrpPage />
                        </AppShell>
                    }
                />
                <Route
                    path=path!("/stock")
                    view=|| view! {
                        <AppShell>
                            <InventoryPage />
                        </AppShell>
                    }
                />
                <Route
                    path=path!("/stock/warehouses")
                    view=|| view! {
                        <AppShell>
                            <WarehousesPage />
                        </AppShell>
                    }
                />
                <Route
                    path=path!("/stock/put-away")
                    view=|| view! {
                        <AppShell>
                            <PutAwayPage />
                        </AppShell>
                    }
                />
                <Route
                    path=path!("/stock/put-away/rules")
                    view=|| view! {
                        <AppShell>
                            <PutAwayRulesPage />
                        </AppShell>
                    }
                />
                <Route
                    path=path!("/stock/replenishment")
                    view=|| view! {
                        <AppShell>
                            <ReplenishmentPage />
                        </AppShell>
                    }
                />
                <Route
                    path=path!("/stock/replenishment/levels")
                    view=|| view! {
                        <AppShell>
                            <ReplenishmentLevelsPage />
                        </AppShell>
                    }
                />
                <Route
                    path=path!("/stock/transfers")
                    view=|| view! {
                        <AppShell>
                            <TransfersPage />
                        </AppShell>
                    }
                />
                <Route
                    path=path!("/stock/transfers/:id")
                    view=|| view! {
                        <AppShell>
                            <TransferPage />
                        </AppShell>
                    }
                />
                <Route
                    path=path!("/stock/lots")
                    view=|| view! {
                        <AppShell>
                            <LotsPage />
                        </AppShell>
                    }
                />
                <Route
                    path=path!("/stock/lots/:id")
                    view=|| view! {
                        <AppShell>
                            <LotPage />
                        </AppShell>
                    }
                />
                <Route
                    path=path!("/stock/lots/:id/trace")
                    view=|| view! {
                        <AppShell>
                            <TracePage serial=false />
                        </AppShell>
                    }
                />
                <Route
                    path=path!("/stock/serials/:id/trace")
                    view=|| view! {
                        <AppShell>
                            <TracePage serial=true />
                        </AppShell>
                    }
                />
                <Route
                    path=path!("/stock/serial-counts")
                    view=|| view! {
                        <AppShell>
                            <SerialCountsPage />
                        </AppShell>
                    }
                />
                <Route
                    path=path!("/stock/serial-counts/:id")
                    view=|| view! {
                        <AppShell>
                            <SerialCountPage />
                        </AppShell>
                    }
                />
                <Route
                    path=path!("/stock/recalls")
                    view=|| view! {
                        <AppShell>
                            <RecallsPage />
                        </AppShell>
                    }
                />
                <Route
                    path=path!("/stock/recalls/:id")
                    view=|| view! {
                        <AppShell>
                            <RecallPage />
                        </AppShell>
                    }
                />
                <Route
                    path=path!("/stock/recalls/:id/mail")
                    view=|| view! {
                        <AppShell>
                            <RecallMailPage />
                        </AppShell>
                    }
                />
                <Route
                    path=path!("/stock/lot-rules")
                    view=|| view! {
                        <AppShell>
                            <LotRulesPage />
                        </AppShell>
                    }
                />
                <Route
                    path=path!("/stock/counts")
                    view=|| view! {
                        <AppShell>
                            <StockCountsPage />
                        </AppShell>
                    }
                />
                <Route
                    path=path!("/stock/counts/accuracy")
                    view=|| view! {
                        <AppShell>
                            <CountAccuracyPage />
                        </AppShell>
                    }
                />
                <Route
                    path=path!("/stock/counts/plan")
                    view=|| view! {
                        <AppShell>
                            <CountPlanPage />
                        </AppShell>
                    }
                />
                <Route
                    path=path!("/stock/counts/:id")
                    view=|| view! {
                        <AppShell>
                            <StockCountDetailPage />
                        </AppShell>
                    }
                />
                <Route
                    path=path!("/stock/products/:id")
                    view=|| view! {
                        <AppShell>
                            <ProductStockPage />
                        </AppShell>
                    }
                />
                <Route
                    path=path!("/purchasing")
                    view=|| view! {
                        <AppShell>
                            <PurchasingPage />
                        </AppShell>
                    }
                />
                <Route
                    path=path!("/purchase-orders/:id")
                    view=|| view! {
                        <AppShell>
                            <PurchaseOrderDetailPage />
                        </AppShell>
                    }
                />
                <Route
                    path=path!("/goods-receipts/:id")
                    view=|| view! {
                        <AppShell>
                            <GoodsReceiptDetailPage />
                        </AppShell>
                    }
                />
                <Route
                    path=path!("/suppliers/:id")
                    view=|| view! {
                        <AppShell>
                            <RecordDetailPage kind=DetailKind::Supplier />
                        </AppShell>
                    }
                />
                <Route
                    path=path!("/finance")
                    view=|| view! {
                        <AppShell>
                            <FinancePage />
                        </AppShell>
                    }
                />
                <Route
                    path=path!("/supplier-invoices/:id")
                    view=|| view! {
                        <AppShell>
                            <SupplierInvoiceDetailPage />
                        </AppShell>
                    }
                />
                <Route path=path!("/reports/new") view=|| view! {
                    <AppShell><pages::reports::NewReport /></AppShell>
                } />
                <Route path=path!("/reports/schedules") view=|| view! {
                    <AppShell><pages::reports::ReportSchedules /></AppShell>
                } />
                <Route path=path!("/reports/:id") view=|| view! {
                    <AppShell><pages::reports::ReportDetail /></AppShell>
                } />
                <Route path=path!("/reports/:id/edit") view=|| view! {
                    <AppShell><pages::reports::EditReport /></AppShell>
                } />
                <Route
                    path=path!("/reports")
                    view=|| view! {
                        <AppShell>
                            <pages::reports::ReportsPage />
                        </AppShell>
                    }
                />
                <Route
                    path=path!("/admin")
                    view=|| view! {
                        <AppShell>
                            <AdminPage />
                        </AppShell>
                    }
                />
                <Route
                    path=path!("/admin/:section")
                    view=|| view! {
                        <AppShell>
                            <AdminPage />
                        </AppShell>
                    }
                />
            </Routes>
        </Router>
    }
}

#[cfg(target_arch = "wasm32")]
pub fn mount_app() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(App);
}
