import 'package:decimal/decimal.dart';
import 'package:dio/dio.dart';
import 'package:file_selector/file_selector.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';

import '../../app/api.dart';
import '../../l10n/l10n.dart';
import '../../shared/actions.dart';
import '../../shared/csv_transfer.dart';
import '../../shared/format.dart' as fmt;
import '../field/offline/kv_store.dart';
import '../tutorial/targets.dart';
import 'bank_accounts_dialog.dart';
import 'bank_match_dialog.dart';

/// Picks a bank statement file. Banks give CODA files all kinds of extensions, so any file can be
/// chosen; the server says what is wrong with another one.
final bankFilePickerProvider = Provider<CsvPicker>(
  (ref) =>
      () => pickFileWithRememberedDirectory(const [
        XTypeGroup(label: 'CODA, CAMT.053'),
      ], store: ref.read(kvStoreProvider)),
);

final bankStatementsProvider = FutureProvider.autoDispose<List<BankStatement>>(
  (ref) => ref.watch(apiProvider).accounting.listBankStatements(),
);

final bankStatementProvider = FutureProvider.autoDispose
    .family<BankStatementDetail, String>(
      (ref, id) => ref.watch(apiProvider).accounting.getBankStatement(id: id),
    );

/// The bank statements (ADR 0139): import a file, and open a statement to say what each of its
/// movements is.
class BankPage extends ConsumerStatefulWidget {
  const BankPage({super.key});

  @override
  ConsumerState<BankPage> createState() => _BankPageState();
}

class _BankPageState extends ConsumerState<BankPage> {
  String? _open;
  bool _busy = false;

  Future<void> _import() async {
    final l = context.l10n;
    final messenger = ScaffoldMessenger.of(context);
    var made = const <BankStatement>[];
    setState(() => _busy = true);
    final ok = await runAction(context, () async {
      final file = await ref.read(bankFilePickerProvider)();
      if (file == null) return;
      // The generated client sends text only, and the file has to arrive as it is.
      final r = await ref
          .read(dioProvider)
          .post<List<dynamic>>(
            '/api/v1/accounting/bank-statements',
            data: file.bytes,
            queryParameters: {'filename': file.name},
            options: Options(
              contentType: 'application/octet-stream',
              headers: {Headers.contentLengthHeader: file.bytes.length},
            ),
          );
      made = [
        for (final s in r.data ?? const [])
          BankStatement.fromJson(s as Map<String, dynamic>),
      ];
    });
    if (!mounted) return;
    setState(() {
      _busy = false;
      // Somebody who opened a statement meanwhile stays there.
      if (made.length == 1) _open ??= made.single.id;
    });
    if (!ok || made.isEmpty) return;
    ref.invalidate(bankStatementsProvider);
    ref.invalidate(bankAccountsProvider);
    messenger.showSnackBar(
      SnackBar(content: Text(l.accBankImported(made.length))),
    );
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final open = _open;
    if (open != null) {
      return _StatementView(
        key: ValueKey(open),
        id: open,
        onBack: () {
          ref.invalidate(bankStatementsProvider);
          setState(() => _open = null);
        },
      );
    }
    final permissions = ref.watch(meProvider).value?.permissions ?? const [];
    final accounts = ref.watch(bankAccountsProvider).value;
    final statements = ref.watch(bankStatementsProvider);
    final noAccount = accounts != null && !accounts.any((a) => a.active);
    return ListView(
      padding: const EdgeInsets.all(16),
      children: [
        Text(noAccount ? l.accBankNoAccounts : l.accBankHint),
        const SizedBox(height: 12),
        Wrap(
          spacing: 8,
          runSpacing: 8,
          children: [
            if (permissions.contains('accounting.post'))
              FilledButton.icon(
                key: const ValueKey('acc-bank-import'),
                icon: const Icon(Icons.upload_file, size: 18),
                label: Text(l.accBankImport),
                onPressed: _busy || noAccount ? null : _import,
              ),
            TutorialTarget(
              id: 'acc-bank-accounts',
              child: OutlinedButton(
                key: const ValueKey('acc-bank-accounts'),
                onPressed: () => showDialog<void>(
                  context: context,
                  builder: (_) => BankAccountsDialog(
                    readOnly: !permissions.contains('accounting.admin'),
                  ),
                ),
                child: Text(l.accBankAccounts),
              ),
            ),
          ],
        ),
        const SizedBox(height: 8),
        statements.when(
          data: (list) => Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              if (list.isEmpty)
                Padding(
                  padding: const EdgeInsets.symmetric(vertical: 12),
                  child: Text(l.accBankNone),
                ),
              for (final (i, s) in list.indexed)
                TutorialTarget(
                  id: i == 0 ? 'acc-bank-statement' : 'acc-bank-statement-$i',
                  child: ListTile(
                    key: ValueKey('acc-bank-statement-${s.id}'),
                    contentPadding: EdgeInsets.zero,
                    title: Text(_statementTitle(s)),
                    subtitle: Text(
                      [
                        _statementBalance(l, s),
                        if (s.gap) l.accBankGap,
                        if (s.duplicateLines > 0)
                          l.accBankDuplicates(s.duplicateLines),
                      ].join(' · '),
                    ),
                    trailing: Text(
                      s.openLines == 0
                          ? l.accBankDone
                          : l.accBankToDo(s.openLines, s.lines),
                    ),
                    onTap: () => setState(() => _open = s.id),
                  ),
                ),
            ],
          ),
          loading: _loading,
          error: (e, _) => Text(errorMessage(e)),
        ),
      ],
    );
  }
}

Widget _loading() => const Padding(
  padding: EdgeInsets.all(16),
  child: Center(child: CircularProgressIndicator()),
);

String _statementTitle(BankStatement s) => [
  fmt.date(s.statementDate),
  if (s.accountName.isNotEmpty) s.accountName,
  s.iban,
  if (s.number.isNotEmpty) s.number,
].join(' · ');

String _statementBalance(AppLocalizations l, BankStatement s) =>
    '${l.accBankBalance(fmt.number(s.openingBalance), fmt.number(s.closingBalance))}'
    ' ${s.currency}';

/// One statement: its movements in the order of the bank, with what they probably are.
class _StatementView extends ConsumerStatefulWidget {
  const _StatementView({super.key, required this.id, required this.onBack});

  final String id;
  final VoidCallback onBack;

  @override
  ConsumerState<_StatementView> createState() => _StatementViewState();
}

class _StatementViewState extends ConsumerState<_StatementView> {
  bool _busy = false;

  Future<bool> _run(Future<void> Function() action) async {
    setState(() => _busy = true);
    final ok = await runAction(context, action);
    if (!mounted) return ok;
    ref.invalidate(bankStatementProvider);
    setState(() => _busy = false);
    return ok;
  }

  Future<bool> _ask(String question, String yes) async =>
      await showDialog<bool>(
        context: context,
        builder: (context) => AlertDialog(
          content: Text(question),
          actions: [
            TextButton(
              onPressed: () => Navigator.pop(context, false),
              child: Text(context.l10n.cancel),
            ),
            FilledButton(
              key: const ValueKey('acc-bank-yes'),
              onPressed: () => Navigator.pop(context, true),
              child: Text(yes),
            ),
          ],
        ),
      ) ??
      false;

  Future<void> _confirm(BankLine line) async {
    final proposal = line.proposal!;
    final api = ref.read(apiProvider).accounting;
    final linked = proposal.ledgerLineId;
    final run = proposal.paymentRun;
    await _run(
      () => run != null
          ? api.bookBankLine(
              id: line.id,
              body: BookBankLine(parts: const [], paymentRunId: run.id),
            )
          : linked != null
          ? api.linkBankLine(
              id: line.id,
              body: LinkBankLine(ledgerLineId: linked),
            )
          : api.bookBankLine(
              id: line.id,
              body: BookBankLine(
                parts: [
                  for (final p in proposal.parts)
                    BankLinePart(
                      amount: p.amount,
                      partnerType: p.partnerType,
                      partnerId: p.partnerId,
                      lineIds: p.lineIds,
                      currency: p.currency,
                      amountCurrency: p.amountCurrency,
                    ),
                ],
              ),
            ),
    );
  }

  Future<void> _match(BankStatement statement, BankLine line) async {
    final done = await showDialog<bool>(
      context: context,
      builder: (_) => BankMatchDialog(currency: statement.currency, line: line),
    );
    if (done == true && mounted) ref.invalidate(bankStatementProvider);
  }

  Future<void> _undo(BankLine line) async {
    final l = context.l10n;
    if (line.status == 'booked' && !await _ask(l.accBankUndoAsk, l.accUndo)) {
      return;
    }
    if (!mounted) return;
    await _run(
      () => ref
          .read(apiProvider)
          .accounting
          .undoBankLine(
            id: line.id,
            body: UndoBankLine(entryId: line.entryId!),
          ),
    );
  }

  Future<void> _delete() async {
    final l = context.l10n;
    // The statement that is asked about, whatever is on the screen by then.
    final id = widget.id;
    if (!await _ask(l.accBankDeleteAsk, l.delete) || !mounted) return;
    final ok = await runAction(
      context,
      () => ref.read(apiProvider).accounting.deleteBankStatement(id: id),
    );
    if (ok && mounted) widget.onBack();
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final detail = ref.watch(bankStatementProvider(widget.id));
    final permissions = ref.watch(meProvider).value?.permissions ?? const [];
    final canPost = permissions.contains('accounting.post');
    final d = detail.value;
    final lines = d?.lines ?? const <BankLine>[];
    final certain = lines
        .where((x) => x.proposal?.confidence == 'certain')
        .length;
    final untouched = lines.every(
      (x) => const {'open', 'none', 'duplicate'}.contains(x.status),
    );
    return ListView(
      padding: const EdgeInsets.all(16),
      children: [
        Wrap(
          spacing: 8,
          runSpacing: 8,
          children: [
            TextButton.icon(
              key: const ValueKey('acc-bank-back'),
              icon: const Icon(Icons.arrow_back, size: 18),
              label: Text(l.accBankAll),
              onPressed: widget.onBack,
            ),
            if (canPost && certain > 0)
              TutorialTarget(
                id: 'acc-bank-confirm-all',
                child: FilledButton(
                  key: const ValueKey('acc-bank-confirm-all'),
                  onPressed: _busy
                      ? null
                      : () => _run(
                          () => ref
                              .read(apiProvider)
                              .accounting
                              .confirmBankStatement(
                                id: widget.id,
                                // What is on the screen, and nothing that became certain since.
                                body: ConfirmBankStatement(
                                  lines: [
                                    for (final x in lines)
                                      if (x.proposal?.confidence == 'certain')
                                        ConfirmedLine(
                                          id: x.id,
                                          lineIds: [
                                            for (final p in x.proposal!.parts)
                                              ...p.lineIds,
                                          ],
                                          paymentRunId:
                                              x.proposal!.paymentRun?.id,
                                        ),
                                  ],
                                ),
                              ),
                        ),
                  child: Text(l.accBankConfirmCertain(certain)),
                ),
              ),
            if (canPost && d != null && untouched)
              TextButton(
                key: const ValueKey('acc-bank-delete'),
                onPressed: _busy ? null : _delete,
                child: Text(l.accBankDelete),
              ),
          ],
        ),
        const SizedBox(height: 8),
        if (detail.hasError)
          Text(errorMessage(detail.error!))
        else if (d == null)
          _loading()
        else ...[
          Text(
            _statementTitle(d.statement),
            style: Theme.of(context).textTheme.titleMedium,
          ),
          Text(_statementBalance(l, d.statement)),
          if (d.statement.gap)
            Text(
              l.accBankGap,
              style: TextStyle(color: Theme.of(context).colorScheme.error),
            ),
          const SizedBox(height: 8),
          for (final line in lines)
            _LineCard(
              line: line,
              currency: d.statement.currency,
              onConfirm: canPost && !_busy && line.proposal != null
                  ? () => _confirm(line)
                  : null,
              onMatch:
                  canPost &&
                      !_busy &&
                      (line.status == 'open' || line.status == 'duplicate')
                  ? () => _match(d.statement, line)
                  : null,
              onSame: canPost && !_busy && line.possibleDuplicateOf != null
                  ? () => _run(
                      () => ref
                          .read(apiProvider)
                          .accounting
                          .markBankLineDuplicate(
                            id: line.id,
                            body: SameBankLine(
                              duplicateOf: line.possibleDuplicateOf!,
                            ),
                          ),
                    )
                  : null,
              onUndo:
                  canPost &&
                      !_busy &&
                      (line.status == 'booked' || line.status == 'linked')
                  ? () => _undo(line)
                  : null,
            ),
        ],
      ],
    );
  }
}

class _LineCard extends StatelessWidget {
  const _LineCard({
    required this.line,
    required this.currency,
    this.onConfirm,
    this.onMatch,
    this.onSame,
    this.onUndo,
  });

  final BankLine line;
  final String currency;
  final VoidCallback? onConfirm;
  final VoidCallback? onMatch;
  final VoidCallback? onSame;
  final VoidCallback? onUndo;

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final theme = Theme.of(context);
    final p = line.proposal;
    final entry = line.entryId;
    final communication = [
      line.reference,
      line.communication,
    ].where((s) => s.isNotEmpty).join(' · ');
    return Card(
      key: ValueKey('acc-bank-line-${line.id}'),
      child: Padding(
        padding: const EdgeInsets.all(12),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Row(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Expanded(
                  child: Text(
                    [
                      fmt.date(line.bookingDate),
                      line.counterpartyName,
                      line.counterpartyAccount,
                    ].where((s) => s.isNotEmpty).join(' · '),
                  ),
                ),
                const SizedBox(width: 12),
                Text(
                  '${fmt.number(line.amount)} $currency',
                  style: theme.textTheme.titleSmall,
                ),
              ],
            ),
            if (communication.isNotEmpty) Text(communication),
            if (line.status == 'duplicate')
              Text(
                l.accBankDuplicate(fmt.date(line.duplicateDate)),
                style: theme.textTheme.labelLarge,
              ),
            if (line.possibleDuplicateDate != null)
              Text(
                l.accBankMaybeDuplicate(fmt.date(line.possibleDuplicateDate)),
                style: theme.textTheme.labelLarge?.copyWith(
                  color: theme.colorScheme.tertiary,
                ),
              ),
            if (line.details.isNotEmpty)
              ExpansionTile(
                tilePadding: EdgeInsets.zero,
                dense: true,
                title: Text(l.accBankBatch(line.details.length)),
                children: [
                  for (final d in line.details)
                    ListTile(
                      dense: true,
                      title: Text(
                        [
                          d.name,
                          d.reference,
                          d.communication,
                        ].where((s) => s.isNotEmpty).join(' · '),
                      ),
                      // Without an amount in the currency of the account.
                      trailing: bankAmount(d.amount) == Decimal.zero
                          ? null
                          : Text(fmt.number(d.amount)),
                    ),
                ],
              ),
            if (p != null) ...[
              const SizedBox(height: 8),
              Text(
                '${p.confidence == 'certain' ? l.accBankCertain : l.accBankLikely}'
                ' (${_why(l, p)})',
                style: theme.textTheme.labelLarge?.copyWith(
                  color: p.confidence == 'certain'
                      ? theme.colorScheme.primary
                      : theme.colorScheme.tertiary,
                ),
              ),
              for (final part in p.parts)
                Text(
                  [
                    part.partnerName,
                    part.documents.join(', '),
                    fmt.number(part.amount),
                    if (part.amountCurrency != null)
                      '${part.currency} ${fmt.number(part.amountCurrency!)}',
                  ].where((s) => s.isNotEmpty).join(' · '),
                ),
            ],
            Wrap(
              spacing: 8,
              crossAxisAlignment: WrapCrossAlignment.center,
              children: [
                if (entry != null)
                  TextButton(
                    onPressed: () => context.push('/accounting/entries/$entry'),
                    child: Text(
                      line.status == 'linked'
                          ? l.accBankLinked(line.entryNumber ?? '')
                          : l.accBankBooked(line.entryNumber ?? ''),
                    ),
                  ),
                if (onConfirm != null)
                  TutorialTarget(
                    id: 'acc-bank-confirm',
                    child: FilledButton.tonal(
                      key: ValueKey('acc-bank-confirm-${line.id}'),
                      onPressed: onConfirm,
                      child: Text(l.accBankConfirm),
                    ),
                  ),
                if (onMatch != null)
                  TextButton(
                    key: ValueKey('acc-bank-match-${line.id}'),
                    onPressed: onMatch,
                    child: Text(l.accBankMatch),
                  ),
                if (onSame != null)
                  TextButton(
                    key: ValueKey('acc-bank-same-${line.id}'),
                    onPressed: onSame,
                    child: Text(l.accBankSamePayment),
                  ),
                if (onUndo != null)
                  TextButton(
                    key: ValueKey('acc-bank-undo-${line.id}'),
                    onPressed: onUndo,
                    child: Text(l.accUndo),
                  ),
              ],
            ),
          ],
        ),
      ),
    );
  }
}

String _why(AppLocalizations l, BankLineProposal p) => switch (p.reason) {
  'reference' => l.accBankWhyReference,
  'batch' => l.accBankWhyBatch,
  'registered' => l.accBankWhyRegistered(p.entryNumber ?? ''),
  'invoice_number' => l.accBankWhyNumber,
  'known_account' => l.accBankWhyAccount,
  'payment_run' => l.accBankWhyRun(
    p.paymentRun?.number ?? '',
    p.paymentRun?.paymentCount ?? 0,
  ),
  _ => p.reason,
};

/// Zero for text that is no amount.
Decimal bankAmount(String? text) =>
    Decimal.tryParse((text ?? '').trim().replaceAll(',', '.')) ?? Decimal.zero;
