import 'dart:convert';

import 'package:file_selector/file_selector.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../app/api.dart';
import '../../features/field/offline/kv_store.dart';
import '../../l10n/l10n.dart';
import '../../shared/actions.dart';
import '../../shared/csv_transfer.dart';
import '../../shared/format.dart' as fmt;
import 'account_field.dart';
import 'accounting_repository.dart';

/// CAMT.053 (XML) and CODA (text) statement files.
const _statementTypes = XTypeGroup(
  label: 'CAMT.053 / CODA',
  extensions: ['xml', 'cod', 'coda', 'txt'],
  mimeTypes: ['application/xml', 'text/xml', 'text/plain'],
  uniformTypeIdentifiers: ['public.xml', 'public.plain-text'],
);

/// Picks a statement file; replaced in tests.
final statementPickerProvider = Provider<CsvPicker>(
  (ref) =>
      () => pickFileWithRememberedDirectory(const [
        _statementTypes,
      ], store: ref.read(kvStoreProvider)),
);

/// The imported statements, newest first.
final bankStatementsProvider = FutureProvider.autoDispose<StatementPage>(
  (ref) => ref.watch(apiProvider).accounting.listStatements(limit: 100),
);

/// A statement with its movements.
final bankStatementProvider = FutureProvider.autoDispose
    .family<StatementDetail, String>(
      (ref, id) => ref.watch(apiProvider).accounting.getStatement(id: id),
    );

/// The company's bank accounts.
final bankAccountsProvider = FutureProvider.autoDispose<List<BankAccount>>(
  (ref) => ref.watch(apiProvider).accounting.listBankAccounts(),
);

final _bankJournalsProvider = FutureProvider.autoDispose<List<Journal>>(
  (ref) async => (await ref.watch(journalRepositoryProvider).all())
      .where((j) => j.active && j.kind == 'bank' && j.defaultAccountId != null)
      .toList(),
);

/// The localized reason a suggestion is offered.
String _reason(AppLocalizations l, String reason) => switch (reason) {
  'reference' => l.accBankReasonReference,
  'amount' => l.accBankReasonAmount,
  'name' => l.accBankReasonName,
  _ => reason,
};

/// Bank statements (ADR 0136): import CAMT.053 and CODA files, then book each movement against
/// the open items it settles or against an account.
class BankStatementsPage extends ConsumerStatefulWidget {
  const BankStatementsPage({super.key});

  @override
  ConsumerState<BankStatementsPage> createState() => _BankStatementsPageState();
}

class _BankStatementsPageState extends ConsumerState<BankStatementsPage> {
  String? _open;

  bool get _canPost => (ref.read(meProvider).value?.permissions ?? const [])
      .contains('accounting.post');

  bool get _canAdmin => (ref.read(meProvider).value?.permissions ?? const [])
      .contains('accounting.admin');

  Future<void> _import() async {
    final l = context.l10n;
    final messenger = ScaffoldMessenger.of(context);
    final file = await ref.read(statementPickerProvider)();
    if (file == null || !mounted) return;
    ImportResult? result;
    await runAction(context, () async {
      result = await ref
          .read(apiProvider)
          .accounting
          .importStatements(
            body: ImportInput(
              fileName: file.name,
              contentBase64: base64Encode(file.bytes),
            ),
          );
    });
    if (!mounted) return;
    ref.invalidate(bankStatementsProvider);
    ref.invalidate(bankAccountsProvider);
    final r = result;
    if (r == null) return;
    final notes = [
      l.accBankImported(r.statements.length, r.certain),
      if (r.skipped.isNotEmpty) l.accBankSkipped(r.skipped.join(', ')),
      ...r.warnings,
    ];
    messenger.showSnackBar(
      SnackBar(
        key: const ValueKey('acc-bank-import-result'),
        content: Text(notes.join('\n')),
        duration: Duration(seconds: r.warnings.isEmpty ? 4 : 10),
      ),
    );
    if (r.statements.length == 1) setState(() => _open = r.statements.first.id);
  }

  /// Adds a bank account, or changes [account].
  Future<void> _editAccount(BankAccount? account) async {
    var journals = const <Journal>[];
    final loaded = await runAction(context, () async {
      journals = await ref.read(_bankJournalsProvider.future);
    });
    if (!loaded || !mounted) return;
    final saved = await showDialog<BankAccount>(
      context: context,
      builder: (_) => _BankAccountDialog(account: account, journals: journals),
    );
    if (saved != null) ref.invalidate(bankAccountsProvider);
  }

  Future<void> _deleteAccount(BankAccount account) async {
    final l = context.l10n;
    final sure = await showDialog<bool>(
      context: context,
      builder: (c) => AlertDialog(
        content: Text(l.accBankAccountDeleteConfirm(account.iban)),
        actions: [
          TextButton(
            onPressed: () => Navigator.of(c).pop(false),
            child: Text(l.cancel),
          ),
          FilledButton(
            key: const ValueKey('acc-bank-account-delete-confirm'),
            onPressed: () => Navigator.of(c).pop(true),
            child: Text(l.delete),
          ),
        ],
      ),
    );
    if (sure != true || !mounted) return;
    final ok = await runAction(
      context,
      () => ref.read(apiProvider).accounting.deleteBankAccount(id: account.id),
    );
    if (ok) ref.invalidate(bankAccountsProvider);
  }

  Widget _accounts(BuildContext context) {
    final l = context.l10n;
    final accounts = ref.watch(bankAccountsProvider);
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Row(
          children: [
            Expanded(
              child: Text(
                l.accBankAccounts,
                style: Theme.of(context).textTheme.titleMedium,
              ),
            ),
            if (_canAdmin)
              TextButton.icon(
                key: const ValueKey('acc-bank-account-add'),
                icon: const Icon(Icons.add),
                label: Text(l.accBankAccountAdd),
                onPressed: () => _editAccount(null),
              ),
          ],
        ),
        accounts.when(
          data: (list) => list.isEmpty
              ? Text(l.accBankAccountsNone)
              : Column(
                  children: [
                    for (final a in list)
                      ListTile(
                        key: ValueKey('acc-bank-account-${a.id}'),
                        contentPadding: EdgeInsets.zero,
                        title: Text(
                          [
                            a.iban,
                            if (a.bic.isNotEmpty) a.bic,
                            a.currency,
                          ].join(' · '),
                        ),
                        subtitle: Text('${a.journalCode} · ${a.journalName}'),
                        onTap: _canAdmin ? () => _editAccount(a) : null,
                        trailing: _canAdmin && a.statementCount == 0
                            ? IconButton(
                                key: ValueKey(
                                  'acc-bank-account-delete-${a.id}',
                                ),
                                icon: const Icon(Icons.delete_outline),
                                tooltip: l.delete,
                                onPressed: () => _deleteAccount(a),
                              )
                            : null,
                      ),
                  ],
                ),
          loading: () => const LinearProgressIndicator(),
          error: (e, _) => Text(errorMessage(e)),
        ),
      ],
    );
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final page = ref.watch(bankStatementsProvider);
    final hasAccounts =
        ref.watch(bankAccountsProvider).value?.isNotEmpty ?? false;
    final open = _open;
    if (open != null) {
      return _StatementView(
        id: open,
        canPost: _canPost,
        onBack: () => setState(() => _open = null),
      );
    }
    return ListView(
      padding: const EdgeInsets.all(16),
      children: [
        Text(l.accBankHint),
        const SizedBox(height: 12),
        _accounts(context),
        const SizedBox(height: 16),
        Align(
          alignment: AlignmentDirectional.centerStart,
          child: FilledButton.icon(
            key: const ValueKey('acc-bank-import'),
            icon: const Icon(Icons.upload_file),
            label: Text(l.accBankImport),
            onPressed: _canPost && hasAccounts ? _import : null,
          ),
        ),
        const SizedBox(height: 8),
        page.when(
          data: (p) => p.items.isEmpty
              ? Padding(
                  padding: const EdgeInsets.symmetric(vertical: 12),
                  child: Text(l.accBankNone),
                )
              : Column(
                  children: [
                    for (final s in p.items)
                      ListTile(
                        key: ValueKey('acc-bank-statement-${s.id}'),
                        contentPadding: EdgeInsets.zero,
                        title: Text(
                          '${s.journalCode} · ${s.reference} · ${s.account}',
                        ),
                        subtitle: Text(
                          [
                            fmt.date(s.statementDate),
                            l.accBankBalances(
                              fmt.number(s.openingBalance),
                              fmt.number(s.closingBalance),
                            ),
                            l.accBankOpenCount(s.openCount, s.lineCount),
                          ].join(' · '),
                        ),
                        trailing: s.openCount > 0
                            ? const Icon(Icons.pending_actions)
                            : const Icon(Icons.check_circle_outline),
                        onTap: () => setState(() => _open = s.id),
                      ),
                  ],
                ),
          loading: () => const Padding(
            padding: EdgeInsets.all(16),
            child: Center(child: CircularProgressIndicator()),
          ),
          error: (e, _) => Text(errorMessage(e)),
        ),
      ],
    );
  }
}

/// Records a bank account with its bank journal, or changes one. Once it has statements, only
/// its BIC can change.
class _BankAccountDialog extends ConsumerStatefulWidget {
  const _BankAccountDialog({required this.account, required this.journals});

  final BankAccount? account;
  final List<Journal> journals;

  @override
  ConsumerState<_BankAccountDialog> createState() => _BankAccountDialogState();
}

class _BankAccountDialogState extends ConsumerState<_BankAccountDialog> {
  late final _iban = TextEditingController(text: widget.account?.iban ?? '');
  late final _bic = TextEditingController(text: widget.account?.bic ?? '');
  late final _currency = TextEditingController(
    text: widget.account?.currency ?? '',
  );
  late String? _journal =
      widget.account?.journalId ??
      (widget.journals.isEmpty ? null : widget.journals.first.id);
  bool _busy = false;

  bool get _fixed => (widget.account?.statementCount ?? 0) > 0;

  @override
  void dispose() {
    _iban.dispose();
    _bic.dispose();
    _currency.dispose();
    super.dispose();
  }

  Future<void> _save() async {
    setState(() => _busy = true);
    final api = ref.read(apiProvider).accounting;
    final input = BankAccountInput(
      journalId: _journal!,
      iban: _iban.text.trim(),
      bic: _bic.text.trim(),
      currency: _currency.text.trim().isEmpty ? null : _currency.text.trim(),
    );
    final account = widget.account;
    BankAccount? saved;
    final ok = await runAction(context, () async {
      saved = account == null
          ? await api.createBankAccount(body: input)
          : await api.updateBankAccount(id: account.id, body: input);
    });
    if (!mounted) return;
    setState(() => _busy = false);
    if (ok) Navigator.of(context).pop(saved);
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    return AlertDialog(
      scrollable: true,
      title: Text(
        widget.account == null ? l.accBankAccountAdd : l.accBankAccount,
      ),
      content: SizedBox(
        width: 420,
        child: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            DropdownButtonFormField<String>(
              key: const ValueKey('acc-bank-account-journal'),
              initialValue: _journal,
              decoration: InputDecoration(labelText: l.accJournal),
              items: [
                for (final j in widget.journals)
                  DropdownMenuItem(
                    value: j.id,
                    child: Text('${j.code} · ${j.name}'),
                  ),
              ],
              onChanged: _fixed ? null : (v) => setState(() => _journal = v),
            ),
            TextField(
              key: const ValueKey('acc-bank-account-iban'),
              controller: _iban,
              enabled: !_fixed,
              decoration: const InputDecoration(labelText: 'IBAN'),
            ),
            TextField(
              key: const ValueKey('acc-bank-account-bic'),
              controller: _bic,
              decoration: const InputDecoration(labelText: 'BIC'),
            ),
            TextField(
              key: const ValueKey('acc-bank-account-currency'),
              controller: _currency,
              enabled: !_fixed,
              decoration: InputDecoration(labelText: l.accBankAccountCurrency),
            ),
            if (_fixed) ...[
              const SizedBox(height: 8),
              Text(l.accBankAccountFixed),
            ],
          ],
        ),
      ),
      actions: [
        TextButton(
          onPressed: () => Navigator.of(context).pop(),
          child: Text(l.cancel),
        ),
        FilledButton(
          key: const ValueKey('acc-bank-account-save'),
          onPressed: _busy || _journal == null ? null : _save,
          child: Text(l.save),
        ),
      ],
    );
  }
}

/// A statement's movements: book the open ones, undo the booked ones.
class _StatementView extends ConsumerWidget {
  const _StatementView({
    required this.id,
    required this.canPost,
    required this.onBack,
  });

  final String id;
  final bool canPost;
  final VoidCallback onBack;

  void _refresh(WidgetRef ref) {
    ref.invalidate(bankStatementProvider(id));
    ref.invalidate(bankStatementsProvider);
  }

  Future<void> _book(
    BuildContext context,
    WidgetRef ref,
    StatementLine line,
    String currency,
  ) async {
    final done = await showDialog<StatementLine>(
      context: context,
      builder: (_) => _BookDialog(line: line, currency: currency),
    );
    if (done != null) _refresh(ref);
  }

  Future<void> _undo(
    BuildContext context,
    WidgetRef ref,
    StatementLine line,
  ) async {
    final ok = await runAction(
      context,
      () => ref.read(apiProvider).accounting.undoLine(id: line.id),
    );
    if (ok) _refresh(ref);
  }

  /// Books every movement against its certain proposal.
  Future<void> _confirm(BuildContext context, WidgetRef ref) async {
    final l = context.l10n;
    final messenger = ScaffoldMessenger.of(context);
    ConfirmResult? done;
    await runAction(context, () async {
      done = await ref.read(apiProvider).accounting.confirmStatement(id: id);
    });
    _refresh(ref);
    final r = done;
    if (r == null) return;
    messenger.showSnackBar(
      SnackBar(
        content: Text([l.accBankConfirmed(r.booked), ...r.warnings].join('\n')),
        duration: Duration(seconds: r.warnings.isEmpty ? 4 : 10),
      ),
    );
  }

  Future<void> _delete(
    BuildContext context,
    WidgetRef ref,
    StatementDetail s,
  ) async {
    final l = context.l10n;
    final sure = await showDialog<bool>(
      context: context,
      builder: (c) => AlertDialog(
        content: Text(l.accBankDeleteConfirm(s.reference)),
        actions: [
          TextButton(
            onPressed: () => Navigator.of(c).pop(false),
            child: Text(l.cancel),
          ),
          FilledButton(
            key: const ValueKey('acc-bank-delete-confirm'),
            onPressed: () => Navigator.of(c).pop(true),
            child: Text(l.delete),
          ),
        ],
      ),
    );
    if (sure != true || !context.mounted) return;
    final ok = await runAction(
      context,
      () => ref.read(apiProvider).accounting.deleteStatement(id: s.id),
    );
    if (!ok) return;
    ref.invalidate(bankStatementsProvider);
    onBack();
  }

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final l = context.l10n;
    final statement = ref.watch(bankStatementProvider(id));
    return statement.when(
      loading: () => const Center(child: CircularProgressIndicator()),
      error: (e, _) => Center(child: Text(errorMessage(e))),
      data: (s) => ListView(
        padding: const EdgeInsets.all(16),
        children: [
          Row(
            children: [
              IconButton(
                key: const ValueKey('acc-bank-back'),
                icon: const Icon(Icons.arrow_back),
                tooltip: l.close,
                onPressed: onBack,
              ),
              Expanded(
                child: Text(
                  '${s.journalCode} · ${s.reference} · ${s.account}',
                  style: Theme.of(context).textTheme.titleMedium,
                ),
              ),
              if (canPost && s.openCount > 0)
                FilledButton.tonalIcon(
                  key: const ValueKey('acc-bank-confirm'),
                  icon: const Icon(Icons.done_all),
                  label: Text(l.accBankConfirm),
                  onPressed: () => _confirm(context, ref),
                ),
              if (canPost && s.lines.every((x) => x.entryId == null))
                TextButton.icon(
                  key: const ValueKey('acc-bank-delete'),
                  icon: const Icon(Icons.delete_outline),
                  label: Text(l.delete),
                  onPressed: () => _delete(context, ref, s),
                ),
            ],
          ),
          Text(
            [
              fmt.date(s.statementDate),
              s.currency,
              l.accBankBalances(
                fmt.number(s.openingBalance),
                fmt.number(s.closingBalance),
              ),
              l.accBankOpenCount(s.openCount, s.lineCount),
            ].join(' · '),
          ),
          const SizedBox(height: 8),
          for (final line in s.lines)
            ListTile(
              key: ValueKey('acc-bank-line-${line.seq}'),
              contentPadding: EdgeInsets.zero,
              title: Text(
                [
                  fmt.date(line.bookingDate),
                  if (line.counterpartyName.isNotEmpty) line.counterpartyName,
                  if (line.structuredReference.isNotEmpty)
                    line.structuredReference,
                  if (line.communication.isNotEmpty) line.communication,
                ].join(' · '),
              ),
              subtitle: line.entryId == null
                  ? Text(l.accBankUnbooked)
                  : Text(
                      line.linked
                          ? l.accBankLinked(line.entryNumber ?? '')
                          : l.accBankBooked(line.entryNumber ?? ''),
                    ),
              trailing: Row(
                mainAxisSize: MainAxisSize.min,
                children: [
                  Text(
                    fmt.number(line.amount),
                    style: TextStyle(
                      color: line.amount.startsWith('-')
                          ? Theme.of(context).colorScheme.error
                          : null,
                    ),
                  ),
                  const SizedBox(width: 8),
                  if (canPost && line.entryId == null)
                    FilledButton.tonal(
                      key: ValueKey('acc-bank-book-${line.seq}'),
                      onPressed: () => _book(context, ref, line, s.currency),
                      child: Text(l.accBankBook),
                    ),
                  if (canPost && line.entryId != null)
                    TextButton(
                      key: ValueKey('acc-bank-undo-${line.seq}'),
                      onPressed: () => _undo(context, ref, line),
                      child: Text(l.accUndo),
                    ),
                ],
              ),
            ),
        ],
      ),
    );
  }
}

/// Books a movement against open items of one partner (from the suggestions), a payment run whose
/// batch it is (ADR 0135) or an account.
class _BookDialog extends ConsumerStatefulWidget {
  const _BookDialog({required this.line, required this.currency});

  final StatementLine line;
  final String currency;

  @override
  ConsumerState<_BookDialog> createState() => _BookDialogState();
}

class _BookDialogState extends ConsumerState<_BookDialog> {
  bool _toAccount = false;
  final Set<String> _items = {};
  List<LineSuggestion>? _suggestions;
  List<RegisteredPayment> _payments = const [];
  List<RunSuggestion> _runs = const [];
  List<Account> _accounts = const [];
  Account? _account;
  final _accountFocus = FocusNode();
  bool _busy = false;

  @override
  void initState() {
    super.initState();
    WidgetsBinding.instance.addPostFrameCallback((_) => _load());
  }

  @override
  void dispose() {
    _accountFocus.dispose();
    super.dispose();
  }

  Future<void> _load() async {
    if (!mounted) return;
    final api = ref.read(apiProvider).accounting;
    var found = const LineSuggestions(items: [], payments: [], runs: []);
    var accounts = const <Account>[];
    final ok = await runAction(context, () async {
      found = await api.lineSuggestions(id: widget.line.id);
      accounts = await ref.read(accountRepositoryProvider).all(active: true);
    });
    if (!mounted) return;
    setState(() {
      _suggestions = found.items;
      _payments = found.payments;
      _runs = found.runs;
      _accounts = accounts;
      // The certain one: both the reference and the amount point at it.
      for (final s in found.items.where((s) => s.certain)) {
        _items.add(s.lineId);
      }
      _toAccount =
          ok &&
          found.items.isEmpty &&
          found.payments.isEmpty &&
          found.runs.isEmpty;
    });
  }

  /// The partner of the chosen items, when they are of one.
  LineSuggestion? get _partner {
    final chosen = (_suggestions ?? const <LineSuggestion>[])
        .where((s) => _items.contains(s.lineId))
        .toList();
    if (chosen.isEmpty) return null;
    final first = chosen.first;
    return chosen.every(
          (s) =>
              s.partnerId == first.partnerId &&
              s.partnerType == first.partnerType,
        )
        ? first
        : null;
  }

  bool get _ready => _toAccount ? _account != null : _partner != null;

  Future<void> _save({String? payment, String? run}) async {
    final partner = _partner;
    setState(() => _busy = true);
    StatementLine? done;
    final ok = await runAction(context, () async {
      done = await ref
          .read(apiProvider)
          .accounting
          .reconcileLine(
            id: widget.line.id,
            body: run != null
                ? BookLineInput(paymentRunId: run)
                : payment != null
                ? BookLineInput(entryId: payment)
                : _toAccount
                ? BookLineInput(accountId: _account!.id)
                : BookLineInput(
                    partnerType: partner!.partnerType,
                    partnerId: partner.partnerId,
                    lineIds: _items.toList(),
                  ),
          );
    });
    if (!mounted) return;
    setState(() => _busy = false);
    if (ok) Navigator.of(context).pop(done);
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final line = widget.line;
    final suggestions = _suggestions;
    return AlertDialog(
      scrollable: true,
      title: Text(l.accBankBookTitle),
      content: SizedBox(
        width: 520,
        child: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text(
              '${widget.currency} ${fmt.number(line.amount)} · '
              '${[line.counterpartyName, line.counterpartyAccount, line.structuredReference, line.communication].where((s) => s.isNotEmpty).join(' · ')}',
            ),
            const SizedBox(height: 12),
            SegmentedButton<bool>(
              key: const ValueKey('acc-bank-mode'),
              showSelectedIcon: false,
              segments: [
                ButtonSegment(value: false, label: Text(l.accBankAgainstItems)),
                ButtonSegment(
                  value: true,
                  label: Text(l.accBankAgainstAccount),
                ),
              ],
              selected: {_toAccount},
              onSelectionChanged: (v) => setState(() => _toAccount = v.first),
            ),
            const SizedBox(height: 8),
            if (suggestions == null)
              const Center(child: CircularProgressIndicator())
            else if (_toAccount)
              AccountField(
                key: const ValueKey('acc-bank-account'),
                accounts: _accounts,
                initial: _account,
                focusNode: _accountFocus,
                label: l.accAccount,
                onSelected: (a) => setState(() => _account = a),
              )
            else ...[
              if (_runs.isNotEmpty) ...[
                Text(
                  l.accBankRuns,
                  style: Theme.of(context).textTheme.titleSmall,
                ),
                for (final r in _runs)
                  ListTile(
                    key: ValueKey('acc-bank-run-${r.id}'),
                    contentPadding: EdgeInsets.zero,
                    leading: r.certain
                        ? const Icon(Icons.check_circle_outline)
                        : null,
                    title: Text('${r.number} · ${fmt.number(r.total)}'),
                    subtitle: Text(l.accBankRunTransfers(r.paymentCount)),
                    trailing: OutlinedButton(
                      key: ValueKey('acc-bank-run-book-${r.id}'),
                      onPressed: _busy ? null : () => _save(run: r.id),
                      child: Text(l.accBankRunExecute),
                    ),
                  ),
                const Divider(),
              ],
              if (_payments.isNotEmpty) ...[
                Text(
                  l.accBankPayments,
                  style: Theme.of(context).textTheme.titleSmall,
                ),
                for (final p in _payments)
                  ListTile(
                    key: ValueKey('acc-bank-payment-${p.entryId}'),
                    contentPadding: EdgeInsets.zero,
                    title: Text(
                      [
                        p.entryNumber ?? '',
                        if (p.reference.isNotEmpty) p.reference,
                        if (p.memo.isNotEmpty) p.memo,
                      ].where((x) => x.isNotEmpty).join(' · '),
                    ),
                    subtitle: Text(fmt.date(p.entryDate)),
                    trailing: OutlinedButton(
                      key: ValueKey('acc-bank-link-${p.entryId}'),
                      onPressed: _busy ? null : () => _save(payment: p.entryId),
                      child: Text(l.accBankLink),
                    ),
                  ),
                const Divider(),
              ],
              if (suggestions.isEmpty) Text(l.accBankNoSuggestions),
              for (final s in suggestions)
                CheckboxListTile(
                  key: ValueKey('acc-bank-item-${s.lineId}'),
                  contentPadding: EdgeInsets.zero,
                  controlAffinity: ListTileControlAffinity.leading,
                  value: _items.contains(s.lineId),
                  onChanged: (on) => setState(
                    () => on == true
                        ? _items.add(s.lineId)
                        : _items.remove(s.lineId),
                  ),
                  title: Text(
                    [
                      s.partnerName ?? '',
                      s.entryNumber ?? '',
                      if (s.reference.isNotEmpty) s.reference,
                    ].where((x) => x.isNotEmpty).join(' · '),
                  ),
                  subtitle: Text(
                    [
                      fmt.date(s.entryDate),
                      fmt.number(s.residualCurrency ?? s.residual),
                      s.reasons.map((r) => _reason(l, r)).join(', '),
                    ].join(' · '),
                  ),
                ),
              if (_items.isNotEmpty && _partner == null) Text(l.accOnePartner),
            ],
          ],
        ),
      ),
      actions: [
        TextButton(
          onPressed: () => Navigator.of(context).pop(),
          child: Text(l.cancel),
        ),
        FilledButton(
          key: const ValueKey('acc-bank-book-save'),
          onPressed: _busy || !_ready ? null : _save,
          child: Text(l.accBankBook),
        ),
      ],
    );
  }
}
