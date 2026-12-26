import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';

import '../../app/api.dart';
import '../../framework/search/filter_model.dart';
import '../../l10n/l10n.dart';
import '../../shared/actions.dart';
import '../../shared/decimal_field.dart';
import '../../shared/entity_list.dart';
import '../../shared/format.dart' as fmt;
import '../tutorial/targets.dart';
import 'accounting_repository.dart';

/// The localized status of a budget.
String budgetStatusLabel(AppLocalizations l, String status) => switch (status) {
  'draft' => l.accDraft,
  'approved' => l.accBudgetApproved,
  _ => status,
};

/// The budgets of every fiscal year (ADR 0146). A row opens the budget.
class BudgetsPage extends ConsumerStatefulWidget {
  const BudgetsPage({super.key});

  @override
  ConsumerState<BudgetsPage> createState() => _BudgetsPageState();
}

class _BudgetsPageState extends ConsumerState<BudgetsPage> {
  /// Whether a budget was added; it is opened first.
  Future<bool> _create() async {
    final made = await showDialog<BudgetDetail>(
      context: context,
      builder: (_) => const NewBudgetDialog(),
    );
    if (made != null && mounted) {
      await context.push('/accounting/budgets/${made.budget.id}');
    }
    return made != null;
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final repo = ref.watch(budgetRepositoryProvider);
    final permissions = ref.watch(meProvider).value?.permissions ?? const [];
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        if (permissions.contains('imports.admin'))
          Padding(
            padding: const EdgeInsets.fromLTRB(16, 12, 16, 0),
            child: OutlinedButton(
              key: const ValueKey('acc-budget-import'),
              onPressed: () =>
                  context.push('/admin?tab=import&entity=budget_lines'),
              child: Text(l.accBudgetImport),
            ),
          ),
        Expanded(
          child: EntityList<Budget>(
            title: l.accBudgets,
            loadQuery: (query) async => (await repo.list(query)).asLoaderResult,
            prefsKey: 'accounting-budgets',
            filterDefs: [
              FilterDef(
                key: 'status',
                label: l.status,
                options: [
                  for (final s in const ['draft', 'approved'])
                    (s, budgetStatusLabel(l, s)),
                ],
              ),
            ],
            columns: [
              EntityColumn(l.accReportYear, (b) => b.fiscalYearName),
              EntityColumn(l.name, (b) => b.name, flex: 3),
              EntityColumn(
                l.accBudgetIncome,
                (b) => fmt.number(b.income),
                numeric: true,
              ),
              EntityColumn(
                l.accBudgetExpense,
                (b) => fmt.number(b.expense),
                numeric: true,
              ),
              EntityColumn(l.status, (b) => budgetStatusLabel(l, b.status)),
            ],
            locationOf: (b) => '/accounting/budgets/${b.id}',
            createTargetId: 'acc-budget-create',
            createLabel: l.accNewBudget,
            onCreate: permissions.contains('accounting.write') ? _create : null,
            // It may have been changed or deleted there.
            onOpen: (b) async {
              await context.push('/accounting/budgets/${b.id}');
              return true;
            },
          ),
        ),
      ],
    );
  }
}

typedef _Options = ({List<FiscalYear> years, List<Budget> budgets});

final _optionsProvider = FutureProvider.autoDispose<_Options>((ref) async {
  final api = ref.watch(apiProvider).accounting;
  final all = (api.listYears(), api.listBudgets());
  // Listens to both, so that a second failure is not left unhandled.
  await Future.wait<Object>([all.$1, all.$2]);
  return (years: await all.$1, budgets: await all.$2);
});

/// Adds a budget, empty or as a copy; with [copyFrom] that one is chosen already. Returns the
/// new budget.
class NewBudgetDialog extends ConsumerStatefulWidget {
  const NewBudgetDialog({super.key, this.copyFrom});
  final Budget? copyFrom;

  @override
  ConsumerState<NewBudgetDialog> createState() => _NewBudgetDialogState();
}

class _NewBudgetDialogState extends ConsumerState<NewBudgetDialog> {
  final _name = TextEditingController();
  final _percentage = DecimalInputController(scale: 2);
  late String? _from = widget.copyFrom?.id;
  String? _year;
  bool _saving = false;

  @override
  void dispose() {
    _name.dispose();
    _percentage.dispose();
    super.dispose();
  }

  Future<void> _save(String year) async {
    setState(() => _saving = true);
    BudgetDetail? made;
    await runAction(context, () async {
      made = await ref
          .read(budgetRepositoryProvider)
          .create(
            NewBudgetInput(
              fiscalYearId: year,
              name: _name.text.trim(),
              copyFromId: _from,
              percentage: _from == null ? null : _percentage.decimal,
            ),
          );
    });
    if (!mounted) return;
    setState(() => _saving = false);
    if (made != null) Navigator.of(context).pop(made);
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final options = ref.watch(_optionsProvider);
    final years = options.value?.years ?? const <FiscalYear>[];
    final today = fmt.businessToday();
    final current = years.where(
      (y) => !y.startDate.isAfter(today) && !y.endDate.isBefore(today),
    );
    final year =
        _year ??
        widget.copyFrom?.fiscalYearId ??
        current.firstOrNull?.id ??
        years.firstOrNull?.id;
    final complete =
        year != null &&
        _name.text.trim().isNotEmpty &&
        (_from == null ||
            _percentage.text.trim().isEmpty ||
            _percentage.decimal != null);
    return AlertDialog(
      scrollable: true,
      title: Text(l.accNewBudget),
      content: SizedBox(
        width: 420,
        child: options.when(
          skipLoadingOnReload: true,
          loading: () => const Center(child: CircularProgressIndicator()),
          error: (e, _) => Text(errorMessage(e)),
          data: (o) => Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              TextField(
                key: const ValueKey('acc-budget-name'),
                controller: _name,
                autofocus: true,
                decoration: InputDecoration(labelText: l.name),
                onChanged: (_) => setState(() {}),
              ),
              DropdownButtonFormField<String>(
                key: const ValueKey('acc-budget-year'),
                initialValue: year,
                isExpanded: true,
                decoration: InputDecoration(labelText: l.accReportYear),
                items: [
                  for (final y in o.years)
                    DropdownMenuItem(value: y.id, child: Text(y.name)),
                ],
                onChanged: (v) => setState(() => _year = v),
              ),
              DropdownButtonFormField<String?>(
                key: const ValueKey('acc-budget-copy-from'),
                initialValue: _from,
                isExpanded: true,
                decoration: InputDecoration(labelText: l.accBudgetCopyFrom),
                items: [
                  const DropdownMenuItem(value: null, child: Text('')),
                  for (final b in o.budgets)
                    DropdownMenuItem(
                      value: b.id,
                      child: Text(
                        '${b.fiscalYearName} · ${b.name}',
                        overflow: TextOverflow.ellipsis,
                      ),
                    ),
                ],
                onChanged: (v) => setState(() => _from = v),
              ),
              if (_from != null)
                TextField(
                  key: const ValueKey('acc-budget-percentage'),
                  controller: _percentage,
                  focusNode: _percentage.focusNode,
                  decoration: InputDecoration(
                    labelText: l.accBudgetRaise,
                    helperText: l.accBudgetRaiseHint,
                    suffixText: '%',
                  ),
                  onChanged: (_) => setState(() {}),
                ),
            ],
          ),
        ),
      ),
      actions: [
        TextButton(
          onPressed: _saving ? null : () => Navigator.of(context).pop(),
          child: Text(l.cancel),
        ),
        TutorialTarget(
          id: 'acc-budget-save',
          child: FilledButton(
            key: const ValueKey('acc-budget-save'),
            onPressed: _saving || !complete ? null : () => _save(year),
            child: Text(l.save),
          ),
        ),
      ],
    );
  }
}
