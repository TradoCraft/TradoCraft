import 'package:material_ui/material_ui.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';

import '../../app/api.dart';
import '../../l10n/l10n.dart';
import '../../shared/format.dart' as fmt;
import 'accounting_repository.dart';
import 'entry_screen.dart';

final _ledgerProvider = FutureProvider.autoDispose
    .family<AccountLedger, String>(
      (ref, id) => ref.watch(accountRepositoryProvider).ledger(id),
    );

/// The posted lines of one account in date order with the running balance. A line opens its
/// entry; a line with a source document that has a screen also leads there.
class AccountLedgerPage extends ConsumerWidget {
  const AccountLedgerPage({super.key, required this.accountId});
  final String accountId;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final l = context.l10n;
    final ledger = ref.watch(_ledgerProvider(accountId));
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
            onPressed: () => ref.invalidate(_ledgerProvider(accountId)),
          ),
        ],
      ),
      body: ledger.when(
        loading: () => const Center(child: CircularProgressIndicator()),
        error: (e, _) => Center(
          child: Column(
            mainAxisSize: MainAxisSize.min,
            children: [
              Text(errorMessage(e)),
              TextButton(
                onPressed: () => ref.invalidate(_ledgerProvider(accountId)),
                child: Text(l.retry),
              ),
            ],
          ),
        ),
        data: (data) => _LedgerTable(ledger: data),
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
                    child: switch (sourceLocation(
                      line.sourceType,
                      line.sourceId,
                    )) {
                      null => null,
                      final source => IconButton(
                        tooltip: l.accSourceDocument,
                        icon: const Icon(Icons.open_in_new, size: 18),
                        onPressed: () => context.push(source),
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
