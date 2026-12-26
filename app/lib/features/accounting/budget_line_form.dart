import 'package:decimal/decimal.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../app/api.dart';
import '../../l10n/l10n.dart';
import '../../shared/actions.dart';
import '../../shared/decimal_field.dart';
import '../../shared/format.dart' as fmt;
import '../tutorial/targets.dart';
import 'account_field.dart';
import 'accounting_repository.dart';

typedef _Options = ({
  List<Account> accounts,
  List<AnalyticDimension> dimensions,
  List<AnalyticAccount> analytics,
});

final _optionsProvider = FutureProvider.autoDispose<_Options>((ref) async {
  final api = ref.watch(apiProvider).accounting;
  final all = (
    api.listAccounts(),
    api.listDimensions(),
    api.listAnalyticAccounts(),
  );
  // Listens to all of them, so that a second failure is not left unhandled.
  await Future.wait<Object>([all.$1, all.$2, all.$3]);
  return (
    accounts: await all.$1,
    dimensions: await all.$2,
    analytics: await all.$3,
  );
});

/// The amount of a year in [parts] that differ at most a cent and add up to it.
List<Decimal> spreadYear(Decimal amount, int parts) {
  final cents = (amount * Decimal.fromInt(100)).round().toBigInt();
  // Rounded as the server does it: half to the even cent.
  Decimal until(int i) {
    final whole = cents * BigInt.from(i);
    final by = BigInt.from(parts);
    var part = whole ~/ by;
    final twice = whole.remainder(by).abs() * BigInt.two;
    if (twice > by || (twice == by && part.isOdd)) {
      part += BigInt.from(whole.sign);
    }
    return Decimal.fromBigInt(part).shift(-2);
  }

  return [for (var i = 1; i <= parts; i++) until(i) - until(i - 1)];
}

/// Adds a line to a draft budget, or changes [line]: an account with its analytic accounts, and
/// the amount of the year or those of the periods. Returns true when something was saved.
class BudgetLineForm extends ConsumerWidget {
  const BudgetLineForm({super.key, required this.budget, this.line});
  final BudgetDetail budget;
  final BudgetLine? line;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final l = context.l10n;
    return ref
        .watch(_optionsProvider)
        .when(
          // The form keeps what is typed when the choices are read again.
          skipLoadingOnReload: true,
          data: (options) =>
              _Form(budget: budget, line: line, options: options),
          loading: () => const Center(child: CircularProgressIndicator()),
          error: (e, _) => AlertDialog(
            content: Text(errorMessage(e)),
            actions: [
              TextButton(
                onPressed: () => Navigator.of(context).pop(),
                child: Text(l.close),
              ),
            ],
          ),
        );
  }
}

class _Form extends ConsumerStatefulWidget {
  const _Form({required this.budget, this.line, required this.options});
  final BudgetDetail budget;
  final BudgetLine? line;
  final _Options options;

  @override
  ConsumerState<_Form> createState() => _FormState();
}

class _FormState extends ConsumerState<_Form> {
  late final BudgetLine? _old = widget.line;
  late Account? _account = widget.options.accounts
      .where((a) => a.id == _old?.accountId)
      .firstOrNull;
  late final Map<String, String?> _analytics = {
    for (final a in _old?.analytics ?? const <BudgetAnalytic>[])
      a.dimensionId: a.analyticAccountId,
  };
  late final _notes = TextEditingController(text: _old?.notes ?? '');
  late final _year = _money(_old?.total);
  late final List<DecimalInputController> _amounts = [
    for (var i = 0; i < widget.budget.periods.length; i++)
      _money(_old?.amounts[i]),
  ];

  /// The amounts per period, which an existing line opens with.
  late bool _perPeriod = _old != null;
  final _accountFocus = FocusNode();
  bool _saving = false;

  static DecimalInputController _money(String? v) => DecimalInputController(
    text: v == null ? '' : fmt.editableDecimal(v),
    scale: 2,
  );

  /// A blank amount is nothing; a text that is no amount is refused.
  static Decimal? _read(DecimalInputController c) =>
      c.text.trim().isEmpty ? Decimal.zero : Decimal.tryParse(c.decimal ?? '');

  /// The amounts per period added up; null when one cannot be read.
  Decimal? get _sum {
    var sum = Decimal.zero;
    for (final c in _amounts) {
      final v = _read(c);
      if (v == null) return null;
      sum += v;
    }
    return sum;
  }

  bool get _complete =>
      _account != null && (_perPeriod ? _sum != null : _year.decimal != null);

  @override
  void dispose() {
    _notes.dispose();
    _year.dispose();
    for (final c in _amounts) {
      c.dispose();
    }
    _accountFocus.dispose();
    super.dispose();
  }

  /// Goes to the other way of filling in, with the amounts taken along.
  void _switch(bool perPeriod) => setState(() {
    if (perPeriod) {
      final year = _read(_year);
      if (year != null && year != _sum) {
        final parts = spreadYear(year, _amounts.length);
        for (final (i, c) in _amounts.indexed) {
          c.text = fmt.editableDecimal('${parts[i]}');
        }
      }
    } else {
      final sum = _sum;
      if (sum != null) _year.text = fmt.editableDecimal('$sum');
    }
    _perPeriod = perPeriod;
  });

  Future<void> _run(Future<void> Function(BudgetRepository) action) async {
    setState(() => _saving = true);
    final ok = await runAction(
      context,
      () => action(ref.read(budgetRepositoryProvider)),
    );
    if (!mounted) return;
    setState(() => _saving = false);
    if (ok) Navigator.of(context).pop(true);
  }

  Future<void> _save() => _run((repo) async {
    final input = BudgetLineInput(
      accountId: _account!.id,
      analytics: [..._analytics.values.nonNulls],
      notes: _notes.text.trim(),
      yearAmount: _perPeriod ? null : _year.decimal,
      amounts: _perPeriod ? [for (final c in _amounts) '${_read(c)}'] : null,
      version: _old?.version,
    );
    final budget = widget.budget.budget.id;
    _old == null
        ? await repo.addLine(budget, input)
        : await repo.updateLine(budget, _old.id, input);
  });

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final o = widget.options;
    final sum = _sum;
    return AlertDialog(
      scrollable: true,
      title: Text(_old == null ? l.accBudgetAddLine : l.accBudgetLine),
      content: SizedBox(
        width: 520,
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            AccountField(
              key: const ValueKey('acc-budget-account'),
              accounts: [
                for (final a in o.accounts)
                  if (const {'income', 'expense'}.contains(a.kind)) a,
              ],
              initial: _account,
              focusNode: _accountFocus,
              label: l.accAccount,
              onSelected: (a) => setState(() => _account = a),
            ),
            for (final d in o.dimensions)
              if (d.active || _analytics[d.id] != null)
                DropdownButtonFormField<String?>(
                  key: ValueKey('acc-budget-dimension-${d.code}'),
                  initialValue: _analytics[d.id],
                  isExpanded: true,
                  decoration: InputDecoration(labelText: d.name),
                  items: [
                    const DropdownMenuItem(value: null, child: Text('')),
                    for (final a in o.analytics)
                      if (a.dimensionId == d.id &&
                          (a.active || a.id == _analytics[d.id]))
                        DropdownMenuItem(
                          value: a.id,
                          child: Text(
                            '${a.code} ${a.name}',
                            overflow: TextOverflow.ellipsis,
                          ),
                        ),
                  ],
                  onChanged: (v) => setState(() => _analytics[d.id] = v),
                ),
            const SizedBox(height: 16),
            SegmentedButton<bool>(
              key: const ValueKey('acc-budget-mode'),
              showSelectedIcon: false,
              segments: [
                ButtonSegment(
                  value: false,
                  label: TutorialTarget(
                    // Pointed at until it is chosen.
                    id: _perPeriod
                        ? 'acc-budget-per-year'
                        : 'acc-budget-per-year-chosen',
                    child: Text(l.accBudgetPerYear),
                  ),
                ),
                ButtonSegment(value: true, label: Text(l.accBudgetPerPeriod)),
              ],
              selected: {_perPeriod},
              onSelectionChanged: (v) => _switch(v.first),
            ),
            const SizedBox(height: 8),
            if (_perPeriod) ...[
              Wrap(
                spacing: 12,
                runSpacing: 4,
                children: [
                  for (final (i, c) in _amounts.indexed)
                    SizedBox(
                      width: 120,
                      child: TextField(
                        key: ValueKey('acc-budget-amount-${i + 1}'),
                        controller: c,
                        focusNode: c.focusNode,
                        textAlign: TextAlign.end,
                        decoration: InputDecoration(
                          labelText: fmt.date(
                            widget.budget.periods[i].startDate,
                          ),
                        ),
                        onChanged: (_) => setState(() {}),
                      ),
                    ),
                ],
              ),
              const SizedBox(height: 8),
              Text(
                '${l.total}: ${sum == null ? '…' : fmt.number('$sum')}',
                key: const ValueKey('acc-budget-sum'),
              ),
            ] else
              TextField(
                key: const ValueKey('acc-budget-year-amount'),
                controller: _year,
                focusNode: _year.focusNode,
                decoration: InputDecoration(
                  labelText: l.accBudgetYearAmount,
                  helperText: l.accBudgetYearHint,
                ),
                onChanged: (_) => setState(() {}),
              ),
            TextField(
              key: const ValueKey('acc-budget-line-notes'),
              controller: _notes,
              maxLines: null,
              decoration: InputDecoration(labelText: l.notes),
            ),
          ],
        ),
      ),
      actions: [
        if (_old != null)
          TextButton(
            key: const ValueKey('acc-budget-line-delete'),
            onPressed: _saving
                ? null
                : () => _run(
                    (repo) => repo.deleteLine(widget.budget.budget.id, _old.id),
                  ),
            child: Text(l.delete),
          ),
        TextButton(
          onPressed: _saving ? null : () => Navigator.of(context).pop(),
          child: Text(l.cancel),
        ),
        TutorialTarget(
          id: 'acc-budget-line-save',
          child: FilledButton(
            key: const ValueKey('acc-budget-line-save'),
            onPressed: _saving || !_complete ? null : _save,
            child: Text(l.save),
          ),
        ),
      ],
    );
  }
}
