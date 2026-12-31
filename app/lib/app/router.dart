import 'package:material_ui/material_ui.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';

import '../features/admin/admin_page.dart';
import '../features/configurator/builder/builder_pages.dart';
import '../features/configurator/builder/revision_editor.dart';
import '../features/configurator/configurator_page.dart';
import '../features/configurator/runner_screen.dart';
import '../features/customers/customers_page.dart';
import '../features/customers/mail_merge_page.dart';
import '../features/delivery/deliveries_page.dart';
import '../features/mrp/forecasts_page.dart';
import '../features/mrp/mrp_page.dart';
import '../features/production/capacity_page.dart';
import '../features/production/work_centre_board_page.dart';
import '../features/production/divisions_page.dart';
import '../features/production/production_page.dart';
import '../features/production/release_page.dart';
import '../features/production/work_centres_page.dart';
import '../features/delivery/delivery_settings_page.dart';
import '../features/delivery/pick_lists_page.dart';
import '../features/delivery/wave_page.dart';
import '../features/helpdesk/answers_page.dart';
import '../features/helpdesk/automation_page.dart';
import '../features/helpdesk/calendar_page.dart';
import '../features/helpdesk/helpdesk_settings_page.dart';
import '../features/helpdesk/incoming_call_page.dart';
import '../features/helpdesk/reports_page.dart';
import '../features/reports/report_builder_page.dart';
import '../features/reports/report_schedules_page.dart';
import '../features/reports/report_screen.dart';
import '../features/reports/reports_page.dart';
import '../features/todo/todo_page.dart';
import '../features/helpdesk/tickets_page.dart';
import '../features/home/home_page.dart';
import '../features/kb/kb_categories_page.dart';
import '../features/kb/document_library_page.dart';
import '../features/kb/kb_page.dart';
import '../features/field/contracts_page.dart';
import '../features/field/customer_equipment_page.dart';
import '../features/field/jobs_page.dart';
import '../features/inventory/count_accuracy_page.dart';
import '../features/inventory/count_plan_page.dart';
import '../features/inventory/counts_page.dart' show CountsPage;
import '../features/inventory/put_away_page.dart';
import '../features/inventory/put_away_rules_page.dart';
import '../features/inventory/replenishment_levels_page.dart';
import '../features/inventory/recalls_page.dart';
import '../features/inventory/replenishment_page.dart';
import '../features/inventory/lots_page.dart' show LotRulesPage, LotsPage;
import '../features/inventory/serial_counts_page.dart' show SerialCountsPage;
import '../features/inventory/stock_page.dart';
import '../features/inventory/stock_value_page.dart';
import '../features/inventory/transfers_page.dart' show WarehouseTransfersPage;
import '../features/inventory/warehouses_page.dart';
import '../features/calendar/calendar_page.dart' show MeetingCalendarPage;
import '../features/planning/planning_page.dart';
import '../features/planning/planning_settings_page.dart';
import '../features/orders/orders_page.dart';
import '../features/shipping/shipping_page.dart';
import '../features/login/login_page.dart';
import '../features/setup/setup_page.dart';
import '../features/opportunities/opportunities_page.dart';
import '../features/price_lists/price_list_editor_page.dart';
import '../features/price_lists/price_lists_page.dart';
import '../features/products/products_page.dart';
import '../features/accounting/accounting_page.dart';
import '../features/accounting/account_ledger_page.dart';
import '../features/accounting/asset_screen.dart';
import '../features/accounting/budget_screen.dart';
import '../features/accounting/entry_screen.dart';
import '../features/finance/finance_page.dart';
import '../features/purchasing/purchasing_page.dart';
import '../features/packages/intake_page.dart';
import '../features/packages/receiving_page.dart';
import '../features/repairs/departments_page.dart';
import '../features/repairs/repairs_page.dart';
import '../features/quotations/quotations_page.dart';
import '../features/tutorial/chapter_map_page.dart';
import 'return_to.dart';
import 'session.dart';
import '../features/field/offline/offline_ui.dart' show OfflineSyncHost;
import 'shell.dart';
import 'shortcuts/registry.dart'
    show ModalShortcutObserver, shortcutRegistryProvider;
import 'workspace.dart' show DetailPortal;

final routerProvider = Provider<GoRouter>((ref) {
  final signedIn = ValueNotifier(ref.read(sessionProvider).isSignedIn);
  ref.listen(sessionProvider, (_, s) => signedIn.value = s.isSignedIn);
  ref.onDispose(signedIn.dispose);

  return GoRouter(
    // Dialogs and popups are modal for keyboard shortcuts (see ModalShortcutObserver).
    observers: [ModalShortcutObserver(ref.read(shortcutRegistryProvider))],
    initialLocation: '/quotations',
    refreshListenable: signedIn,
    redirect: (context, state) {
      final atLogin = state.matchedLocation == '/login';
      final atSetup = state.matchedLocation == '/setup';
      // Signed out: sign in first and come back to where the link pointed (for example a call
      // pop opened by the phone system).
      if (!signedIn.value) {
        return atLogin || atSetup
            ? null
            : loginLocationReturningTo(state.uri.toString());
      }
      if (atLogin) {
        return safeNext(state.uri.queryParameters['next']) ?? defaultLocation;
      }
      return atSetup ? defaultLocation : null;
    },
    routes: [
      GoRoute(path: '/login', builder: (_, _) => const LoginPage()),
      // Company setup wizard (ADR 0047); `?server=` names the server to set up.
      GoRoute(
        path: '/setup',
        builder: (_, state) =>
            SetupPage(server: state.uri.queryParameters['server']),
      ),
      GoRoute(path: '/tutorial', builder: (_, _) => const TutorialMapPage()),
      ShellRoute(
        // Bottom sheets and menus opened from a shell page use this navigator, not the root.
        observers: [ModalShortcutObserver(ref.read(shortcutRegistryProvider))],
        builder: (context, state, child) => OfflineSyncHost(
          child: AppShell(location: state.matchedLocation, child: child),
        ),
        routes: [
          GoRoute(path: '/home', builder: (_, _) => const HomePage()),
          GoRoute(
            path: '/quotations',
            builder: (_, _) => const QuotationsPage(),
          ),
          GoRoute(
            path: '/quotations/new',
            builder: (_, s) => DetailPortal(location: s.uri.toString()),
          ),
          GoRoute(
            path: '/quotations/:id',
            builder: (_, s) => DetailPortal(location: s.uri.toString()),
          ),
          GoRoute(
            path: '/configurator',
            builder: (_, s) =>
                ConfiguratorPage(customerId: s.uri.queryParameters['customer']),
          ),
          GoRoute(
            path: '/configurator/builder',
            builder: (_, _) => const BuilderModelsPage(),
          ),
          GoRoute(
            path: '/configurator/builder/models/:id',
            builder: (_, s) => ModelPage(
              key: ValueKey(s.pathParameters['id']),
              id: s.pathParameters['id']!,
            ),
          ),
          GoRoute(
            path: '/configurator/builder/revisions/:id',
            builder: (_, s) => RevisionEditorScreen(
              key: ValueKey(s.pathParameters['id']),
              id: s.pathParameters['id']!,
            ),
          ),
          GoRoute(
            path: '/configurator/configurations/:id',
            builder: (_, s) => RunnerScreen(
              key: ValueKey(s.pathParameters['id']),
              id: s.pathParameters['id']!,
            ),
          ),
          GoRoute(path: '/helpdesk', builder: (_, _) => const TicketsPage()),
          // Opened by a phone system with the caller's number; before `/helpdesk/:id`.
          GoRoute(
            path: '/helpdesk/incoming-call',
            builder: (_, s) {
              final phone = callerNumber(s.uri.queryParameters['phoneNumber']);
              return IncomingCallPage(key: ValueKey(phone), phoneNumber: phone);
            },
          ),
          GoRoute(
            path: '/helpdesk/answers',
            builder: (_, _) => const AnswersPage(),
          ),
          GoRoute(
            path: '/helpdesk/settings',
            builder: (_, _) => const HelpdeskSettingsPage(),
          ),
          GoRoute(
            path: '/helpdesk/calendar',
            builder: (_, _) => const CalendarPage(),
          ),
          GoRoute(
            path: '/helpdesk/automation',
            builder: (_, _) => const AutomationPage(),
          ),
          GoRoute(
            path: '/helpdesk/reports',
            builder: (_, _) => const ReportsPage(),
          ),
          GoRoute(
            path: '/helpdesk/:id',
            builder: (_, s) => DetailPortal(location: s.uri.toString()),
          ),
          GoRoute(path: '/todo', builder: (_, _) => const TodoPage()),
          GoRoute(
            path: '/reports',
            builder: (_, _) => const SavedReportsPage(),
          ),
          GoRoute(
            path: '/reports/new',
            builder: (_, _) => const ReportBuilderPage(),
          ),
          GoRoute(
            path: '/reports/schedules',
            builder: (_, _) => const ReportSchedulesPage(),
          ),
          GoRoute(
            path: '/reports/:id',
            builder: (_, s) => SavedReportScreen(
              key: ValueKey(s.pathParameters['id']),
              id: s.pathParameters['id']!,
            ),
          ),
          GoRoute(
            path: '/reports/:id/edit',
            builder: (_, s) => ReportBuilderPage(
              key: ValueKey(s.pathParameters['id']),
              id: s.pathParameters['id'],
            ),
          ),
          GoRoute(path: '/kb', builder: (_, _) => const KbPage()),
          GoRoute(
            path: '/kb/documents',
            builder: (_, _) => const DocumentLibraryPage(),
          ),
          GoRoute(
            path: '/kb/categories',
            builder: (_, _) => const KbCategoriesPage(),
          ),
          GoRoute(
            path: '/kb/:id',
            builder: (_, s) => DetailPortal(location: s.uri.toString()),
          ),
          GoRoute(path: '/repairs', builder: (_, _) => const RepairsPage()),
          GoRoute(
            path: '/repairs/departments',
            builder: (_, _) => const DepartmentsPage(),
          ),
          GoRoute(
            path: '/repairs/:id',
            builder: (_, s) => DetailPortal(location: s.uri.toString()),
          ),
          GoRoute(path: '/packages', builder: (_, _) => const ReceivingPage()),
          GoRoute(path: '/intake', builder: (_, _) => const IntakePage()),
          GoRoute(path: '/jobs', builder: (_, _) => const JobsPage()),
          GoRoute(
            path: '/jobs/contracts',
            builder: (_, _) => const ContractsPage(),
          ),
          GoRoute(
            path: '/jobs/contracts/:id',
            builder: (_, s) => DetailPortal(location: s.uri.toString()),
          ),
          GoRoute(
            path: '/jobs/equipment/:customerId',
            builder: (_, s) => CustomerEquipmentPage(
              customerId: s.pathParameters['customerId']!,
            ),
          ),
          GoRoute(
            path: '/jobs/:id',
            builder: (_, s) => DetailPortal(location: s.uri.toString()),
          ),
          GoRoute(path: '/planning', builder: (_, _) => const PlanningPage()),
          GoRoute(
            path: '/calendar',
            builder: (_, _) => const MeetingCalendarPage(),
          ),
          GoRoute(
            path: '/planning/settings',
            builder: (_, _) => const PlanningSettingsPage(),
          ),
          GoRoute(path: '/orders', builder: (_, _) => const OrdersPage()),
          GoRoute(
            path: '/orders/:id',
            builder: (_, s) => DetailPortal(location: s.uri.toString()),
          ),
          GoRoute(
            path: '/production',
            builder: (_, _) => const ProductionQueuePage(),
          ),
          GoRoute(
            path: '/production/release',
            builder: (_, _) => const ReleasePage(),
          ),
          GoRoute(
            path: '/production/divisions',
            builder: (_, _) => const DivisionsPage(),
          ),
          GoRoute(
            path: '/production/work-centres',
            builder: (_, _) => const WorkCentresPage(),
          ),
          GoRoute(
            path: '/production/capacity',
            builder: (_, _) => const CapacityPage(),
          ),
          GoRoute(
            path: '/production/board',
            builder: (_, s) {
              final day = s.uri.queryParameters['day'];
              // The key: another day in the address opens that week.
              return WorkCentreBoardPage(
                key: ValueKey(day),
                initialDay: DateTime.tryParse(day ?? ''),
              );
            },
          ),
          GoRoute(path: '/mrp', builder: (_, _) => const MrpPage()),
          GoRoute(
            path: '/mrp/forecasts',
            builder: (_, _) => const ForecastsPage(),
          ),
          GoRoute(
            path: '/production/:id',
            builder: (_, s) => DetailPortal(location: s.uri.toString()),
          ),
          GoRoute(path: '/delivery', builder: (_, _) => const DeliveriesPage()),
          GoRoute(
            path: '/delivery/settings',
            builder: (_, _) => const DeliverySettingsPage(),
          ),
          GoRoute(
            path: '/delivery/pick-lists',
            builder: (_, _) => const PickListsPage(),
          ),
          GoRoute(
            path: '/delivery/pick-lists/new',
            builder: (_, _) => const WavePage(),
          ),
          GoRoute(
            path: '/delivery/pick-lists/:id',
            builder: (_, s) => DetailPortal(location: s.uri.toString()),
          ),
          GoRoute(
            path: '/delivery/:id',
            builder: (_, s) => DetailPortal(location: s.uri.toString()),
          ),
          GoRoute(
            path: '/delivery/:id/pack',
            builder: (_, s) => DetailPortal(location: s.uri.toString()),
          ),
          GoRoute(path: '/shipping', builder: (_, _) => const ShippingPage()),
          GoRoute(path: '/stock', builder: (_, _) => const StockPage()),
          GoRoute(
            path: '/stock/value',
            builder: (_, _) => const StockValuePage(),
          ),
          GoRoute(
            path: '/stock/warehouses',
            builder: (_, _) => const WarehousesPage(),
          ),
          GoRoute(
            path: '/stock/put-away',
            builder: (_, _) => const PutAwayPage(),
          ),
          GoRoute(
            path: '/stock/put-away/rules',
            builder: (_, s) =>
                PutAwayRulesPage(warehouse: s.uri.queryParameters['warehouse']),
          ),
          GoRoute(
            path: '/stock/replenishment',
            builder: (_, _) => const ReplenishmentPage(),
          ),
          GoRoute(
            path: '/stock/replenishment/levels',
            builder: (_, s) => ReplenishmentLevelsPage(
              warehouse: s.uri.queryParameters['warehouse'],
            ),
          ),
          GoRoute(
            path: '/stock/transfers',
            builder: (_, _) => const WarehouseTransfersPage(),
          ),
          GoRoute(
            path: '/stock/transfers/:id',
            builder: (_, s) => DetailPortal(location: s.uri.toString()),
          ),
          GoRoute(path: '/stock/lots', builder: (_, _) => const LotsPage()),
          GoRoute(
            path: '/stock/lots/:id',
            builder: (_, s) => DetailPortal(location: s.uri.toString()),
          ),
          GoRoute(
            path: '/stock/lots/:id/trace',
            builder: (_, s) => DetailPortal(location: s.uri.toString()),
          ),
          GoRoute(
            path: '/stock/serials/:id/trace',
            builder: (_, s) => DetailPortal(location: s.uri.toString()),
          ),
          GoRoute(
            path: '/stock/recalls',
            builder: (_, _) => const RecallsPage(),
          ),
          GoRoute(
            path: '/stock/recalls/:id',
            builder: (_, s) => DetailPortal(location: s.uri.toString()),
          ),
          GoRoute(
            path: '/stock/recalls/:id/mail',
            builder: (_, s) => DetailPortal(location: s.uri.toString()),
          ),
          GoRoute(
            path: '/stock/lot-rules',
            builder: (_, _) => const LotRulesPage(),
          ),
          GoRoute(
            path: '/stock/serial-counts',
            builder: (_, _) => const SerialCountsPage(),
          ),
          GoRoute(
            path: '/stock/serial-counts/:id',
            builder: (_, s) => DetailPortal(location: s.uri.toString()),
          ),
          GoRoute(
            path: '/stock/count-accuracy',
            builder: (_, _) => const CountAccuracyPage(),
          ),
          GoRoute(
            path: '/stock/count-plan',
            builder: (_, _) => const CountPlanPage(),
          ),
          GoRoute(path: '/stock/counts', builder: (_, _) => const CountsPage()),
          GoRoute(
            path: '/stock/counts/:id',
            builder: (_, s) => DetailPortal(location: s.uri.toString()),
          ),
          GoRoute(
            path: '/stock/products/:id',
            builder: (_, s) => DetailPortal(location: s.uri.toString()),
          ),
          GoRoute(path: '/customers', builder: (_, _) => const CustomersPage()),
          GoRoute(
            path: '/customers/mail-merge',
            builder: (_, _) => const MailMergePage(),
          ),
          GoRoute(
            path: '/customers/:id',
            builder: (_, s) => DetailPortal(location: s.uri.toString()),
          ),
          GoRoute(path: '/products', builder: (_, _) => const ProductsPage()),
          GoRoute(
            path: '/products/:id',
            builder: (_, s) => DetailPortal(location: s.uri.toString()),
          ),
          GoRoute(
            path: '/purchasing',
            builder: (_, _) => const PurchasingPage(),
          ),
          GoRoute(path: '/finance', builder: (_, _) => const FinancePage()),
          GoRoute(
            path: '/accounting',
            builder: (_, _) => const AccountingPage(),
          ),
          GoRoute(
            path: '/accounting/entries/new',
            builder: (_, _) => const EntryScreen(),
          ),
          GoRoute(
            path: '/accounting/entries/:id',
            builder: (_, s) => EntryScreen(id: s.pathParameters['id']),
          ),
          GoRoute(
            path: '/accounting/assets/:id',
            builder: (_, s) => AssetScreen(id: s.pathParameters['id']!),
          ),
          GoRoute(
            path: '/accounting/accounts/:id/ledger',
            builder: (_, s) => AccountLedgerPage(
              accountId: s.pathParameters['id']!,
              from: DateTime.tryParse(s.uri.queryParameters['from'] ?? ''),
              to: DateTime.tryParse(s.uri.queryParameters['to'] ?? ''),
              analytic: s.uri.queryParameters['analytic'],
              withoutDimension: s.uri.queryParameters['without'],
              withoutClosing: s.uri.queryParameters['closing'] == '0',
            ),
          ),
          GoRoute(
            path: '/accounting/budgets/:id',
            builder: (_, s) => BudgetScreen(
              key: ValueKey(s.pathParameters['id']),
              id: s.pathParameters['id']!,
            ),
          ),
          GoRoute(
            path: '/supplier-invoices/:id',
            builder: (_, s) => DetailPortal(location: s.uri.toString()),
          ),
          GoRoute(
            path: '/purchase-orders/:id',
            builder: (_, s) => DetailPortal(location: s.uri.toString()),
          ),
          GoRoute(
            path: '/goods-receipts/:id',
            builder: (_, s) => DetailPortal(location: s.uri.toString()),
          ),
          GoRoute(
            path: '/suppliers/:id',
            builder: (_, s) => DetailPortal(location: s.uri.toString()),
          ),
          GoRoute(
            path: '/price-lists',
            builder: (_, _) => const PriceListsPage(),
          ),
          GoRoute(
            path: '/price-lists/:id',
            builder: (_, s) => PriceListEditorPage(
              key: ValueKey(s.uri.toString()),
              id: s.pathParameters['id']!,
            ),
          ),
          GoRoute(
            path: '/admin',
            builder: (_, state) => AdminPage(
              key: ValueKey(state.uri.query),
              initialTab: state.uri.queryParameters['tab'],
              importEntity: state.uri.queryParameters['entity'],
            ),
          ),
          GoRoute(
            path: '/opportunities',
            builder: (_, _) => const OpportunitiesPage(),
          ),
          GoRoute(
            path: '/opportunities/:id',
            builder: (_, s) => DetailPortal(location: s.uri.toString()),
          ),
        ],
      ),
    ],
  );
});
