import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:intl/intl.dart';
import 'package:material_ui/material_ui.dart';

import '../../app/api.dart';
import '../../l10n/l10n.dart';
import '../../shared/actions.dart';
import '../../shared/format.dart' as fmt;
import '../tutorial/targets.dart';
import 'accounting_repository.dart';
import 'budget_line_form.dart';
import 'budgets_page.dart';

final _budgetProvider = FutureProvider.autoDispose.family<BudgetDetail, String>(
  (ref, id) => ref.watch(budgetRepositoryProvider).get(id),
);

/// A budget with its lines per period (ADR 0146). The lines of a draft can be changed.
class BudgetScreen extends ConsumerStatefulWidget {
  const BudgetScreen({super.key, required this.id});
  final String id;

  @override
  ConsumerState<BudgetScreen> createState() => _BudgetScreenState();
}

class _BudgetScreenState extends ConsumerState<BudgetScreen> {
  bool _busy = false;

  Future<bool> _run(Future<void> Function(BudgetRepository) action) async {
    setState(() => _busy = true);
    final ok = await runAction(
      context,
      () => action(ref.read(budgetRepositoryProvider)),
    );
    if (!mounted) return false;
    setState(() => _busy = false);
    return ok;
  }

  Future<bool> _ask(String text, String action) async {
    final l = context.l10n;
    final yes = await showDialog<bool>(
      context: context,
      builder: (context) => AlertDialog(
        content: Text(text),
        actions: [
          TextButton(
            onPressed: () => Navigator.of(context).pop(),
            child: Text(l.cancel),
          ),
          TutorialTarget(
            id: 'acc-budget-ask-yes',
            child: FilledButton(
              key: const ValueKey('acc-budget-ask-yes'),
              onPressed: () => Navigator.of(context).pop(true),
              child: Text(action),
            ),
          ),
        ],
      ),
    );
    return yes == true && mounted;
  }

  Future<void> _change(
    String question,
    String action,
    Future<void> Function(BudgetRepository) change,
  ) async {
    if (!await _ask(question, action)) return;
    await _run(change);
    // Also after a refusal: somebody else may have changed it.
    if (mounted) ref.invalidate(_budgetProvider(widget.id));
  }

  Future<void> _delete(Budget b) async {
    final l = context.l10n;
    if (!await _ask(l.accBudgetDeleteAsk(b.name), l.delete)) return;
    final ok = await _run((repo) => repo.delete(b.id));
    if (!ok || !mounted) return;
    context.canPop() ? context.pop() : context.go('/accounting');
  }

  Future<void> _copy(Budget b) async {
    final made = await showDialog<BudgetDetail>(
      context: context,
      builder: (_) => NewBudgetDialog(copyFrom: b),
    );
    if (made != null && mounted) {
      await context.push('/accounting/budgets/${made.budget.id}');
    }
  }

  Future<void> _open(Widget dialog) async {
    await showDialog<bool>(context: context, builder: (_) => dialog);
    // Also when it was cancelled after a refusal: somebody else may have changed it.
    if (mounted) ref.invalidate(_budgetProvider(widget.id));
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final budget = ref.watch(_budgetProvider(widget.id));
    return Scaffold(
      appBar: AppBar(title: Text(l.accBudgets)),
      body: budget.when(
        // While it is read again after a change, the version shown is the old one: an action
        // on it would be refused.
        data: (d) => _body(d, busy: _busy || budget.isLoading),
        loading: () => const Center(child: CircularProgressIndicator()),
        error: (e, _) => Center(
          child: Column(
            mainAxisSize: MainAxisSize.min,
            children: [
              Text(errorMessage(e)),
              OutlinedButton(
                onPressed: () => ref.invalidate(_budgetProvider(widget.id)),
                child: Text(l.retry),
              ),
            ],
          ),
        ),
      ),
    );
  }

  Widget _body(BudgetDetail d, {required bool busy}) {
    final l = context.l10n;
    final b = d.budget;
    final permissions = ref.watch(meProvider).value?.permissions ?? const [];
    final canWrite = permissions.contains('accounting.write');
    final canApprove = permissions.contains('accounting.admin');
    final draft = b.status == 'draft';
    Widget button(String key, String label, VoidCallback onPressed) =>
        TutorialTarget(
          id: 'acc-budget-$key',
          child: OutlinedButton(
            key: ValueKey('acc-budget-$key'),
            onPressed: busy ? null : onPressed,
            child: Text(label),
          ),
        );
    return ListView(
      padding: const EdgeInsets.all(16),
      children: [
        Text(
          '${b.fiscalYearName}  ${b.name}',
          style: Theme.of(context).textTheme.titleLarge,
        ),
        const SizedBox(height: 8),
        Wrap(
          spacing: 8,
          runSpacing: 8,
          crossAxisAlignment: WrapCrossAlignment.center,
          children: [
            Chip(
              key: const ValueKey('acc-budget-status'),
              label: Text(budgetStatusLabel(l, b.status)),
            ),
            if (draft && canWrite)
              TutorialTarget(
                id: 'acc-budget-add-line',
                child: FilledButton(
                  key: const ValueKey('acc-budget-add-line'),
                  onPressed: busy
                      ? null
                      : () => _open(BudgetLineForm(budget: d)),
                  child: Text(l.accBudgetAddLine),
                ),
              ),
            if (draft && canApprove)
              button(
                'approve',
                l.accBudgetApprove,
                () => _change(
                  l.accBudgetApproveAsk(b.name),
                  l.accBudgetApprove,
                  (repo) => repo.approve(b.id, b.version),
                ),
              ),
            if (!draft && canApprove)
              button(
                'to-draft',
                l.accBudgetToDraft,
                () => _change(
                  l.accBudgetToDraftAsk(b.name),
                  l.accBudgetToDraft,
                  (repo) => repo.toDraft(b.id, b.version),
                ),
              ),
            if (canWrite) button('copy', l.accBudgetCopy, () => _copy(b)),
            if (draft && canWrite) ...[
              button('edit', l.edit, () => _open(_EditDialog(budget: b))),
              button('delete', l.delete, () => _delete(b)),
            ],
          ],
        ),
        if (b.notes.isNotEmpty) ...[const SizedBox(height: 8), Text(b.notes)],
        const SizedBox(height: 12),
        Wrap(
          spacing: 24,
          children: [
            Text('${l.accBudgetIncome}: ${fmt.number(b.income)}'),
            Text('${l.accBudgetExpense}: ${fmt.number(b.expense)}'),
          ],
        ),
        const SizedBox(height: 12),
        if (d.lines.isEmpty)
          Text(l.accBudgetNoLines)
        else
          _lines(d, editable: draft && canWrite && !busy),
      ],
    );
  }

  Widget _lines(BudgetDetail d, {required bool editable}) {
    final l = context.l10n;
    final month = DateFormat.yMMM(
      Localizations.localeOf(context).toLanguageTag(),
    );
    return SingleChildScrollView(
      scrollDirection: Axis.horizontal,
      child: DataTable(
        key: const ValueKey('acc-budget-lines'),
        showCheckboxColumn: false,
        columnSpacing: 24,
        columns: [
          DataColumn(label: Text(l.accAccount)),
          DataColumn(label: Text(l.accBudgetAnalytics)),
          DataColumn(label: Text(l.total), numeric: true),
          for (final p in d.periods)
            DataColumn(label: Text(month.format(p.startDate)), numeric: true),
        ],
        rows: [
          for (final x in d.lines)
            DataRow(
              key: ValueKey('acc-budget-line-${x.id}'),
              onSelectChanged: editable
                  ? (_) => _open(BudgetLineForm(budget: d, line: x))
                  : null,
              cells: [
                DataCell(
                  Tooltip(
                    message: x.notes,
                    child: Text('${x.accountCode}  ${x.accountName}'),
                  ),
                ),
                DataCell(
                  TutorialTarget(
                    id: 'acc-budget-line-${x.analytics.firstOrNull?.code ?? x.id}',
                    child: Text(
                      [for (final a in x.analytics) a.name].join(' · '),
                    ),
                  ),
                ),
                DataCell(
                  Text(
                    fmt.number(x.total),
                    style: const TextStyle(fontWeight: FontWeight.bold),
                  ),
                ),
                for (final a in x.amounts) DataCell(Text(fmt.number(a))),
              ],
            ),
        ],
      ),
    );
  }
}

/// The name and notes of a draft.
class _EditDialog extends ConsumerStatefulWidget {
  const _EditDialog({required this.budget});
  final Budget budget;

  @override
  ConsumerState<_EditDialog> createState() => _EditDialogState();
}

class _EditDialogState extends ConsumerState<_EditDialog> {
  late final _name = TextEditingController(text: widget.budget.name);
  late final _notes = TextEditingController(text: widget.budget.notes);
  bool _saving = false;

  @override
  void dispose() {
    _name.dispose();
    _notes.dispose();
    super.dispose();
  }

  Future<void> _save() async {
    setState(() => _saving = true);
    final b = widget.budget;
    final ok = await runAction(
      context,
      () => ref
          .read(budgetRepositoryProvider)
          .update(
            b.id,
            BudgetInput(
              name: _name.text.trim(),
              notes: _notes.text.trim(),
              version: b.version,
            ),
          ),
    );
    if (!mounted) return;
    setState(() => _saving = false);
    if (ok) Navigator.of(context).pop(true);
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    return AlertDialog(
      scrollable: true,
      title: Text(widget.budget.name),
      content: SizedBox(
        width: 420,
        child: Column(
          children: [
            TextField(
              key: const ValueKey('acc-budget-name'),
              controller: _name,
              decoration: InputDecoration(labelText: l.name),
              onChanged: (_) => setState(() {}),
            ),
            TextField(
              key: const ValueKey('acc-budget-notes'),
              controller: _notes,
              maxLines: null,
              decoration: InputDecoration(labelText: l.notes),
            ),
          ],
        ),
      ),
      actions: [
        TextButton(
          onPressed: _saving ? null : () => Navigator.of(context).pop(),
          child: Text(l.cancel),
        ),
        FilledButton(
          key: const ValueKey('acc-budget-save'),
          onPressed: _saving || _name.text.trim().isEmpty ? null : _save,
          child: Text(l.save),
        ),
      ],
    );
  }
}
