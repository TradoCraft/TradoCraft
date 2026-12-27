import 'package:decimal/decimal.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';

import '../../app/api.dart';
import '../../l10n/l10n.dart';
import '../../shared/actions.dart';
import '../../shared/format.dart' as fmt;
import '../tutorial/targets.dart';

typedef _Years = ({AccountingSettings settings, List<FiscalYear> years});

final _yearsProvider = FutureProvider.autoDispose<_Years>((ref) async {
  final client = ref.watch(apiProvider).accounting;
  final (settings, years) = await (
    client.getSettings(),
    client.listYears(),
  ).wait;
  return (settings: settings, years: years);
});

/// What the server found before a year is closed, in the language of the user.
String yearCloseIssueLabel(AppLocalizations l, YearCloseIssue i) =>
    switch (i.code) {
      'export_mode' => l.accYearIssueExportMode,
      'not_ended' => l.accYearIssueNotEnded,
      'earlier_year_open' => l.accYearIssueEarlier,
      'drafts' => l.accYearIssueDrafts,
      'ledger_differs' => l.accYearIssueLedger,
      'account' => l.accYearIssueAccount,
      'journal' => l.accYearIssueJournal,
      'depreciation_due' => l.accYearIssueDepreciation,
      'posting_off' => l.accYearIssuePostingOff,
      'no_next_year' => l.accYearIssueNextYear,
      _ => i.message,
    };

/// The fiscal years with their months (ADR 0149): adds a year, closes and reopens months, and
/// closes, reopens and locks a year. Changes need `accounting.admin`.
class FiscalYearsPage extends ConsumerStatefulWidget {
  const FiscalYearsPage({super.key});

  @override
  ConsumerState<FiscalYearsPage> createState() => _FiscalYearsPageState();
}

class _FiscalYearsPageState extends ConsumerState<FiscalYearsPage> {
  bool _busy = false;

  AccountingClient get _client => ref.read(apiProvider).accounting;

  Future<void> _run(Future<void> Function() action) async {
    setState(() => _busy = true);
    await runAction(context, action);
    if (!mounted) return;
    setState(() => _busy = false);
    // Also after a refusal: somebody else may have changed it.
    ref.invalidate(_yearsProvider);
  }

  Future<void> _ask(
    String question,
    String action,
    Future<void> Function() change,
  ) async {
    final yes = await showDialog<bool>(
      context: context,
      builder: (context) => AlertDialog(
        content: Text(question),
        actions: [
          TextButton(
            onPressed: () => Navigator.of(context).pop(false),
            child: Text(context.l10n.cancel),
          ),
          FilledButton(
            key: const ValueKey('acc-year-ask-yes'),
            onPressed: () => Navigator.of(context).pop(true),
            child: Text(action),
          ),
        ],
      ),
    );
    if (yes == true && mounted) await _run(change);
  }

  Future<void> _add(List<FiscalYear> years) async {
    // The day after the last year, or the first of January.
    final start = years.isEmpty
        ? DateTime.utc(fmt.businessToday().year)
        : years.first.endDate.add(const Duration(days: 1));
    final picked = await showDatePicker(
      context: context,
      helpText: context.l10n.accYearStart,
      initialDate: start,
      firstDate: DateTime(2000),
      lastDate: DateTime(2100),
    );
    if (picked == null || !mounted) return;
    await _run(
      () => _client.createYear(body: FiscalYearInput(startDate: picked)),
    );
  }

  Future<void> _close(FiscalYear year) async {
    await showDialog<void>(
      context: context,
      builder: (_) => _CloseYearDialog(year: year),
    );
    if (mounted) ref.invalidate(_yearsProvider);
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    return ref
        .watch(_yearsProvider)
        .when(
          data: _body,
          loading: () => const Center(child: CircularProgressIndicator()),
          error: (e, _) => Center(
            child: Column(
              mainAxisSize: MainAxisSize.min,
              children: [
                Text(errorMessage(e)),
                OutlinedButton(
                  onPressed: () => ref.invalidate(_yearsProvider),
                  child: Text(l.retry),
                ),
              ],
            ),
          ),
        );
  }

  Widget _body(_Years data) {
    final l = context.l10n;
    final permissions = ref.watch(meProvider).value?.permissions ?? const [];
    final canAdmin = permissions.contains('accounting.admin');
    final canClose = canAdmin && permissions.contains('accounting.post');
    final official = data.settings.mode == 'book_of_record';
    return ListView(
      padding: const EdgeInsets.all(16),
      children: [
        SwitchListTile(
          key: const ValueKey('acc-book-of-record'),
          contentPadding: EdgeInsets.zero,
          title: TutorialTarget(
            id: 'acc-book-of-record',
            child: Text(l.accBookOfRecord),
          ),
          subtitle: Text(l.accBookOfRecordHint),
          value: official,
          onChanged: !canAdmin || _busy
              ? null
              : (on) => _ask(
                  on ? l.accBookOfRecordOnAsk : l.accBookOfRecordOffAsk,
                  l.save,
                  () => _client.putSettings(
                    body: AccountingSettingsInput(
                      mode: on ? 'book_of_record' : 'export',
                    ),
                  ),
                ),
        ),
        const SizedBox(height: 8),
        if (canAdmin)
          Align(
            alignment: AlignmentDirectional.centerStart,
            child: TutorialTarget(
              id: 'acc-year-create',
              child: OutlinedButton.icon(
                key: const ValueKey('acc-year-create'),
                icon: const Icon(Icons.add, size: 18),
                label: Text(l.accYearNew),
                onPressed: _busy ? null : () => _add(data.years),
              ),
            ),
          ),
        const SizedBox(height: 8),
        if (data.years.isEmpty) Text(l.accYearNone),
        for (final y in data.years) _year(y, canAdmin, canClose),
      ],
    );
  }

  Widget _year(FiscalYear y, bool canAdmin, bool canClose) {
    final l = context.l10n;
    final closed = y.closedAt != null;
    final locked = closed && y.periods.every((p) => p.status == 'locked');
    // The closing entry can be reversed as long as its own month is not locked.
    final canReopen = closed && y.periods.lastOrNull?.status != 'locked';
    final status = locked
        ? l.accYearLocked
        : closed
        ? l.accYearClosed
        : l.accYearOpen;
    return Card(
      key: ValueKey('acc-year-${y.id}'),
      child: ExpansionTile(
        title: Text('${y.name} · $status'),
        subtitle: Text(
          [
            '${fmt.date(y.startDate)} – ${fmt.date(y.endDate)}',
            if (y.result != null) l.accYearResult(fmt.number(y.result!)),
          ].join(' · '),
        ),
        childrenPadding: const EdgeInsets.fromLTRB(16, 0, 16, 16),
        expandedCrossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Wrap(
            spacing: 8,
            runSpacing: 8,
            children: [
              if (!closed && canClose)
                FilledButton(
                  key: ValueKey('acc-year-close-${y.id}'),
                  onPressed: _busy ? null : () => _close(y),
                  child: TutorialTarget(
                    id: 'acc-year-close',
                    child: Text(l.accYearClose),
                  ),
                ),
              if (y.closingEntryId != null)
                OutlinedButton(
                  key: ValueKey('acc-year-entry-${y.id}'),
                  onPressed: () =>
                      context.push('/accounting/entries/${y.closingEntryId}'),
                  child: Text(l.accYearEntry(y.closingEntryNumber ?? '')),
                ),
              if (canReopen && canClose)
                OutlinedButton(
                  key: ValueKey('acc-year-reopen-${y.id}'),
                  onPressed: _busy
                      ? null
                      : () => _ask(
                          l.accYearReopenAsk(y.name),
                          l.accYearReopen,
                          () => _client.reopenYear(id: y.id),
                        ),
                  child: Text(l.accYearReopen),
                ),
              if (closed && !locked && canAdmin)
                OutlinedButton(
                  key: ValueKey('acc-year-lock-${y.id}'),
                  onPressed: _busy
                      ? null
                      : () => _ask(
                          l.accYearLockAsk(y.name),
                          l.accYearLock,
                          () => _client.lockYear(id: y.id),
                        ),
                  child: Text(l.accYearLock),
                ),
            ],
          ),
          const SizedBox(height: 8),
          for (final p in y.periods)
            ListTile(
              key: ValueKey('acc-period-${p.id}'),
              dense: true,
              contentPadding: EdgeInsets.zero,
              title: Text(
                '${p.number}. ${fmt.date(p.startDate)} – ${fmt.date(p.endDate)}',
              ),
              subtitle: Text(switch (p.status) {
                'open' => l.accYearOpen,
                'closed' => l.accYearClosed,
                'locked' => l.accYearLocked,
                _ => p.status,
              }),
              trailing: !canAdmin
                  ? null
                  : switch (p.status) {
                      'open' => TextButton(
                        key: ValueKey('acc-period-close-${p.id}'),
                        onPressed: _busy
                            ? null
                            : () => _run(() => _client.closePeriod(id: p.id)),
                        child: Text(l.accPeriodClose),
                      ),
                      // The months of a closed year open again with the year.
                      'closed' when !closed => TextButton(
                        key: ValueKey('acc-period-reopen-${p.id}'),
                        onPressed: _busy
                            ? null
                            : () => _run(() => _client.reopenPeriod(id: p.id)),
                        child: Text(l.accPeriodReopen),
                      ),
                      _ => null,
                    },
            ),
        ],
      ),
    );
  }
}

/// Shows what closing a year books and what stands in its way, and closes it.
class _CloseYearDialog extends ConsumerStatefulWidget {
  const _CloseYearDialog({required this.year});
  final FiscalYear year;

  @override
  ConsumerState<_CloseYearDialog> createState() => _CloseYearDialogState();
}

class _CloseYearDialogState extends ConsumerState<_CloseYearDialog> {
  late Future<YearClosePreview> _preview = _load();
  bool _busy = false;

  Future<YearClosePreview> _load() =>
      ref.read(apiProvider).accounting.previewYearClose(id: widget.year.id);

  Future<void> _close(YearClosePreview p) async {
    setState(() => _busy = true);
    final ok = await runAction(
      context,
      () => ref
          .read(apiProvider)
          .accounting
          .closeYear(
            id: widget.year.id,
            body: YearCloseInput(result: p.result),
          ),
    );
    if (!mounted) return;
    if (ok) return Navigator.of(context).pop();
    // Something changed since the preview was read.
    setState(() {
      _busy = false;
      _preview = _load();
    });
  }

  Widget _issues(IconData icon, List<YearCloseIssue> issues) => Column(
    children: [
      for (final i in issues)
        ListTile(
          key: ValueKey('acc-year-issue-${i.code}'),
          dense: true,
          contentPadding: EdgeInsets.zero,
          leading: Icon(icon),
          title: Text(yearCloseIssueLabel(context.l10n, i)),
        ),
    ],
  );

  Widget _content(YearClosePreview p) {
    final l = context.l10n;
    String money(String amount) => fmt.money(amount, currency: p.currency);
    final loss = Decimal.parse(p.result) < Decimal.zero;
    final account = [p.accountCode, p.accountName].nonNulls.join(' ');
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Text(l.accYearCloseHint),
        const SizedBox(height: 12),
        Text('${l.accYearIncome}: ${money(p.income)}'),
        Text('${l.accYearExpenses}: ${money(p.expenses)}'),
        Text(
          loss
              ? l.accYearLoss(money(p.result.replaceFirst('-', '')), account)
              : l.accYearProfit(money(p.result), account),
          key: const ValueKey('acc-year-close-result'),
          style: Theme.of(context).textTheme.titleSmall,
        ),
        if (p.problems.isNotEmpty) ...[
          const SizedBox(height: 12),
          Text(l.accYearProblems),
          _issues(Icons.block, p.problems),
        ],
        if (p.warnings.isNotEmpty) ...[
          const SizedBox(height: 12),
          Text(l.accYearWarnings),
          _issues(Icons.warning_amber, p.warnings),
        ],
      ],
    );
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    return PopScope(
      canPop: !_busy,
      child: FutureBuilder<YearClosePreview>(
        future: _preview,
        builder: (context, loaded) {
          final done = loaded.connectionState == ConnectionState.done;
          final p = done ? loaded.data : null;
          return AlertDialog(
            scrollable: true,
            title: Text('${l.accYearClose} ${widget.year.name}'),
            content: SizedBox(
              width: 520,
              child: p != null
                  ? _content(p)
                  : done
                  ? Text(errorMessage(loaded.error!))
                  : const Center(child: CircularProgressIndicator()),
            ),
            actions: [
              TextButton(
                onPressed: _busy ? null : () => Navigator.of(context).pop(),
                child: Text(l.cancel),
              ),
              FilledButton(
                key: const ValueKey('acc-year-close-yes'),
                onPressed: _busy || p == null || p.problems.isNotEmpty
                    ? null
                    : () => _close(p),
                child: Text(l.accYearClose),
              ),
            ],
          );
        },
      ),
    );
  }
}
