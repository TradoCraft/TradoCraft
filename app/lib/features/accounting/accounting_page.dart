import 'package:material_ui/material_ui.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';

import '../../app/api.dart';
import '../../framework/search/filter_model.dart';
import '../../l10n/l10n.dart';
import '../../shared/entity_list.dart';
import '../../shared/format.dart' as fmt;
import '../tutorial/targets.dart';
import 'accounting_repository.dart';
import 'accounts_page.dart';
import 'aged_page.dart';
import 'analytic_accounts_page.dart';
import 'assets_page.dart';
import 'bank_page.dart';
import 'budgets_page.dart';
import 'exports_page.dart';
import 'financial_reports_page.dart';
import 'fiscal_years_page.dart';
import 'open_items_page.dart';
import 'journals_page.dart';
import 'posting_page.dart';

/// The localized status of a journal entry.
String entryStatusLabel(AppLocalizations l, String status) => switch (status) {
  'draft' => l.accDraft,
  'posted' => l.accPosted,
  _ => status,
};

/// The Accounting section (ADR 0127): journal entries, the chart of accounts, the journals and
/// the automatic posting settings (ADR 0129).
class AccountingPage extends ConsumerStatefulWidget {
  const AccountingPage({super.key});

  @override
  ConsumerState<AccountingPage> createState() => _AccountingPageState();
}

class _AccountingPageState extends ConsumerState<AccountingPage> {
  String _selected = 'entries';

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final segments = <(String, String, WidgetBuilder)>[
      ('entries', l.accEntries, (_) => const JournalEntriesList()),
      ('accounts', l.accChart, (_) => const AccountsList()),
      ('journals', l.accJournals, (_) => const JournalsList()),
      ('analytic', l.accCostCentres, (_) => const AnalyticAccountsPage()),
      ('posting', l.accPosting, (_) => const PostingPage()),
      ('bank', l.accBank, (_) => const BankPage()),
      ('open', l.accOpenItems, (_) => const OpenItemsPage()),
      ('aged', l.accAged, (_) => const AgedPage()),
      ('assets', l.accAssets, (_) => const AssetsPage()),
      ('budgets', l.accBudgets, (_) => const BudgetsPage()),
      ('reports', l.accReports, (_) => const FinancialReportsPage()),
      ('years', l.accYears, (_) => const FiscalYearsPage()),
      ('exports', l.accExports, (_) => const ExportsPage()),
    ];
    final current = segments.firstWhere((s) => s.$1 == _selected);
    return Column(
      children: [
        Padding(
          padding: const EdgeInsets.fromLTRB(16, 16, 16, 0),
          child: SegmentedButton<String>(
            key: const ValueKey('accounting-segments'),
            showSelectedIcon: false,
            segments: [
              for (final s in segments)
                ButtonSegment(
                  value: s.$1,
                  label: TutorialTarget(
                    id: 'accounting-segment-${s.$1}',
                    child: Text(s.$2),
                  ),
                ),
            ],
            selected: {current.$1},
            onSelectionChanged: (v) => setState(() => _selected = v.first),
          ),
        ),
        Expanded(
          child: KeyedSubtree(
            key: ValueKey('accounting-${current.$1}'),
            child: current.$3(context),
          ),
        ),
      ],
    );
  }
}

/// Journal entries, newest first, filtered by status and journal. A row opens the entry.
class JournalEntriesList extends ConsumerWidget {
  const JournalEntriesList({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final l = context.l10n;
    final repo = ref.watch(journalEntryRepositoryProvider);
    final journals = ref.watch(_journalsProvider).value ?? const <Journal>[];
    final permissions = ref.watch(meProvider).value?.permissions ?? const [];
    return EntityList<JournalEntrySummary>(
      title: l.accEntries,
      loadQuery: (query) async => (await repo.list(query)).asLoaderResult,
      prefsKey: 'accounting-entries',
      filterDefs: [
        FilterDef(
          key: 'status',
          label: l.status,
          options: [('draft', l.accDraft), ('posted', l.accPosted)],
        ),
        if (journals.isNotEmpty)
          FilterDef(
            key: 'journal_id',
            label: l.accJournal,
            options: [for (final j in journals) (j.id, '${j.code} ${j.name}')],
          ),
      ],
      columns: [
        EntityColumn(l.date, (e) => fmt.date(e.entryDate)),
        EntityColumn(l.accJournal, (e) => e.journalCode),
        EntityColumn(l.accNumber, (e) => e.number ?? '', flex: 2),
        EntityColumn(l.accReference, (e) => e.reference, flex: 2),
        EntityColumn(l.accMemo, (e) => e.memo, flex: 3),
        EntityColumn(
          l.accDebit,
          (e) => fmt.number(e.totalDebit),
          numeric: true,
        ),
        EntityColumn(l.status, (e) => entryStatusLabel(l, e.status)),
      ],
      locationOf: (e) => '/accounting/entries/${e.id}',
      createTargetId: 'acc-entry-create',
      createLabel: l.accNewEntry,
      onCreate: permissions.contains('accounting.write')
          ? () => context.push('/accounting/entries/new')
          : null,
      onOpen: (e) => context.push('/accounting/entries/${e.id}'),
    );
  }
}

final _journalsProvider = FutureProvider.autoDispose<List<Journal>>(
  (ref) => ref.watch(journalRepositoryProvider).all(),
);
