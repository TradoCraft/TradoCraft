import 'package:material_ui/material_ui.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';

import '../../app/api.dart';
import '../../l10n/l10n.dart';
import '../../shared/format.dart' as fmt;
import 'accounting_repository.dart';
import 'entry_screen.dart';

typedef _LedgerKey = ({
  String id,
  DateTime? from,
  DateTime? to,
  String? analytic,
  String? without,
  bool noClosing,
});

final _ledgerProvider = FutureProvider.autoDispose
    .family<AccountLedger, _LedgerKey>(
      (ref, key) => ref
          .watch(accountRepositoryProvider)
          .ledger(
            key.id,
            from: key.from,
            to: key.to,
            analytic: key.analytic,
            withoutDimension: key.without,
            withoutClosing: key.noClosing,
          ),
    );

/// The posted lines of one account in date order with the running balance. A line opens its
/// entry; a line with a source document that has a screen also leads there.
class AccountLedgerPage extends ConsumerStatefulWidget {
  const AccountLedgerPage({
    super.key,
    required this.accountId,
    this.from,
    this.to,
    this.analytic,
    this.withoutDimension,
    this.withoutClosing = false,
  });
  final String accountId;

  /// The period it opens with (a report passes its own).
  final DateTime? from;
  final DateTime? to;

  /// Only the entries on this analytic account, or without a value of this dimension.
  final String? analytic;
  final String? withoutDimension;

  /// Leaves out closing entries, for a report that does not count them.
  final bool withoutClosing;

  @override
  ConsumerState<AccountLedgerPage> createState() => _AccountLedgerPageState();
}

class _AccountLedgerPageState extends ConsumerState<AccountLedgerPage> {
  /// The period shown; open ends show everything before or after.
  late DateTime? _from = widget.from;
  late DateTime? _to = widget.to;
  late String? _analytic = widget.analytic;
  late String? _without = widget.withoutDimension;
  late bool _noClosing = widget.withoutClosing;

  _LedgerKey get _key => (
    id: widget.accountId,
    from: _from,
    to: _to,
    analytic: _analytic,
    without: _without,
    noClosing: _noClosing,
  );

  Future<void> _pick({required bool from}) async {
    final current = from ? _from : _to;
    final picked = await showDatePicker(
      context: context,
      initialDate: current ?? fmt.businessToday(),
      firstDate: DateTime(2000),
      lastDate: DateTime(2100),
    );
    if (picked == null || !mounted) return;
    setState(() => from ? _from = picked : _to = picked);
  }

  Widget _periodBar(BuildContext context) {
    final l = context.l10n;
    String show(DateTime? d) => d == null ? '…' : fmt.date(d);
    return Padding(
      padding: const EdgeInsets.fromLTRB(16, 8, 16, 0),
      child: Wrap(
        spacing: 8,
        runSpacing: 8,
        crossAxisAlignment: WrapCrossAlignment.center,
        children: [
          OutlinedButton.icon(
            key: const ValueKey('acc-ledger-from'),
            icon: const Icon(Icons.event, size: 18),
            label: Text('${l.from}: ${show(_from)}'),
            onPressed: () => _pick(from: true),
          ),
          OutlinedButton.icon(
            key: const ValueKey('acc-ledger-to'),
            icon: const Icon(Icons.event, size: 18),
            label: Text('${l.to}: ${show(_to)}'),
            onPressed: () => _pick(from: false),
          ),
          if (_from != null || _to != null)
            TextButton(
              key: const ValueKey('acc-ledger-clear-period'),
              onPressed: () => setState(() {
                _from = null;
                _to = null;
              }),
              child: Text(l.clear),
            ),
          if (_noClosing)
            InputChip(
              key: const ValueKey('acc-ledger-no-closing'),
              label: Text(l.accLedgerNoClosing),
              onDeleted: () => setState(() => _noClosing = false),
            ),
          if (_analytic != null || _without != null)
            InputChip(
              key: const ValueKey('acc-ledger-analytic'),
              label: Text(
                _analytic != null
                    ? l.accLedgerAnalyticOnly
                    : l.accLedgerWithoutOnly,
              ),
              onDeleted: () => setState(() {
                _analytic = null;
                _without = null;
              }),
            ),
        ],
      ),
    );
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final ledger = ref.watch(_ledgerProvider(_key));
    return Scaffold(
      appBar: AppBar(
        title: Text(
          ledger.value == null
              ? l.accLedger
              : '${l.accLedger}: ${ledger.value!.code}  ${ledger.value!.name}',
        ),
        actions: [
          IconButton(
            tooltip: l.reloadRecord,
            icon: const Icon(Icons.refresh),
            onPressed: () => ref.invalidate(_ledgerProvider(_key)),
          ),
        ],
      ),
      body: Column(
        children: [
          _periodBar(context),
          Expanded(
            child: ledger.when(
              loading: () => const Center(child: CircularProgressIndicator()),
              error: (e, _) => Center(
                child: Column(
                  mainAxisSize: MainAxisSize.min,
                  children: [
                    Text(errorMessage(e)),
                    TextButton(
                      onPressed: () => ref.invalidate(_ledgerProvider(_key)),
                      child: Text(l.retry),
                    ),
                  ],
                ),
              ),
              data: (data) => _LedgerTable(ledger: data),
            ),
          ),
        ],
      ),
    );
  }
}

class _LedgerTable extends StatelessWidget {
  const _LedgerTable({required this.ledger});
  final AccountLedger ledger;

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final header = Theme.of(context).textTheme.labelLarge;
    final strong = Theme.of(context).textTheme.titleSmall;
    Widget amount(String text, {TextStyle? style, Key? key}) => Expanded(
      flex: 2,
      child: Text(text, key: key, style: style, textAlign: TextAlign.end),
    );
    return ListView(
      padding: const EdgeInsets.all(16),
      children: [
        if (ledger.truncated)
          MaterialBanner(
            content: Text(l.accLedgerTruncated),
            actions: const [SizedBox.shrink()],
          ),
        Row(
          children: [
            Expanded(flex: 2, child: Text(l.date, style: header)),
            Expanded(flex: 2, child: Text(l.accNumber, style: header)),
            Expanded(flex: 4, child: Text(l.accLabel, style: header)),
            amount(l.accDebit, style: header),
            amount(l.accCredit, style: header),
            amount(l.accBalance, style: header),
            const SizedBox(width: 48),
          ],
        ),
        const Divider(),
        Row(
          children: [
            Expanded(flex: 8, child: Text(l.accOpening, style: strong)),
            amount(''),
            amount(''),
            amount(
              fmt.number(ledger.opening),
              style: strong,
              key: const ValueKey('acc-ledger-opening'),
            ),
            const SizedBox(width: 48),
          ],
        ),
        for (final line in ledger.lines)
          InkWell(
            key: ValueKey('acc-ledger-line-${line.lineId}'),
            onTap: () => context.push('/accounting/entries/${line.entryId}'),
            child: Padding(
              padding: const EdgeInsets.symmetric(vertical: 6),
              child: Row(
                children: [
                  Expanded(flex: 2, child: Text(fmt.date(line.entryDate))),
                  Expanded(
                    flex: 2,
                    child: Text('${line.journalCode} ${line.number}'),
                  ),
                  Expanded(
                    flex: 4,
                    child: Text(
                      [
                        line.label,
                        line.reference,
                      ].where((s) => s.isNotEmpty).join(' · '),
                    ),
                  ),
                  amount(fmt.number(line.debit)),
                  amount(fmt.number(line.credit)),
                  amount(fmt.number(line.balance)),
                  SizedBox(
                    width: 48,
                    child: switch (sourceOpener(
                      context,
                      line.sourceType,
                      line.sourceId,
                    )) {
                      null => null,
                      final source => IconButton(
                        tooltip: l.accSourceDocument,
                        icon: const Icon(Icons.open_in_new, size: 18),
                        onPressed: source,
                      ),
                    },
                  ),
                ],
              ),
            ),
          ),
        const Divider(),
        Row(
          children: [
            Expanded(flex: 8, child: Text(l.accClosing, style: strong)),
            amount(''),
            amount(''),
            amount(
              fmt.number(ledger.closing),
              style: strong,
              key: const ValueKey('acc-ledger-closing'),
            ),
            const SizedBox(width: 48),
          ],
        ),
        if (ledger.lines.isEmpty)
          Padding(
            padding: const EdgeInsets.only(top: 24),
            child: Center(child: Text(l.accLedgerEmpty)),
          ),
      ],
    );
  }
}
