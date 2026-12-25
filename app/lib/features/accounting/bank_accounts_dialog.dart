import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../app/api.dart';
import '../../l10n/l10n.dart';
import '../../shared/actions.dart';
import '../../shared/format.dart' as fmt;
import '../tutorial/targets.dart';
import 'accounting_repository.dart';

final bankAccountsProvider = FutureProvider.autoDispose<List<BankAccount>>(
  (ref) => ref.watch(apiProvider).accounting.listBankAccounts(),
);

final _bankJournalsProvider = FutureProvider.autoDispose<List<Journal>>(
  (ref) async => (await ref.watch(journalRepositoryProvider).all())
      .where((j) => j.active && j.kind == 'bank' && j.defaultAccountId != null)
      .toList(),
);

/// The bank accounts of the company, each with the journal its movements are booked in.
class BankAccountsDialog extends ConsumerWidget {
  const BankAccountsDialog({super.key, required this.readOnly});

  final bool readOnly;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final l = context.l10n;
    final accounts = ref.watch(bankAccountsProvider);
    void edit(BankAccount? account) => showDialog<void>(
      context: context,
      builder: (_) => _BankAccountForm(account: account),
    );
    return AlertDialog(
      scrollable: true,
      title: Text(l.accBankAccounts),
      content: SizedBox(
        width: 480,
        child: accounts.when(
          data: (list) => Column(
            mainAxisSize: MainAxisSize.min,
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              if (list.isEmpty) Text(l.accBankNoAccounts),
              for (final a in list)
                ListTile(
                  key: ValueKey('acc-bank-account-${a.id}'),
                  contentPadding: EdgeInsets.zero,
                  title: Text(
                    [
                      a.iban,
                      a.currency,
                      if (a.name.isNotEmpty) a.name,
                    ].join(' · '),
                  ),
                  subtitle: Text(
                    [
                      a.journalCode,
                      if (a.lastStatementDate != null)
                        '${fmt.date(a.lastStatementDate!)}: '
                            '${fmt.number(a.lastBalance ?? '0')}',
                      if (!a.active) l.inactive,
                    ].join(' · '),
                  ),
                  onTap: readOnly ? null : () => edit(a),
                ),
            ],
          ),
          loading: () => const Center(child: CircularProgressIndicator()),
          error: (e, _) => Text(errorMessage(e)),
        ),
      ),
      actions: [
        TextButton(
          onPressed: () => Navigator.of(context).pop(),
          child: Text(l.close),
        ),
        if (!readOnly)
          TutorialTarget(
            id: 'acc-bank-account-new',
            child: FilledButton(
              key: const ValueKey('acc-bank-account-new'),
              onPressed: () => edit(null),
              child: Text(l.accBankNewAccount),
            ),
          ),
      ],
    );
  }
}

class _BankAccountForm extends ConsumerStatefulWidget {
  const _BankAccountForm({this.account});

  final BankAccount? account;

  @override
  ConsumerState<_BankAccountForm> createState() => _BankAccountFormState();
}

class _BankAccountFormState extends ConsumerState<_BankAccountForm> {
  late final _iban = TextEditingController(text: widget.account?.iban ?? '');
  late final _name = TextEditingController(text: widget.account?.name ?? '');
  late final _currency = TextEditingController(
    text: widget.account?.currency ?? 'EUR',
  );
  late String? _journal = widget.account?.journalId;
  late bool _active = widget.account?.active ?? true;
  bool _busy = false;

  @override
  void dispose() {
    _iban.dispose();
    _name.dispose();
    _currency.dispose();
    super.dispose();
  }

  Future<void> _save(String journal) async {
    final api = ref.read(apiProvider).accounting;
    final a = widget.account;
    final body = BankAccountInput(
      iban: _iban.text.trim(),
      currency: _currency.text.trim(),
      name: _name.text.trim(),
      journalId: journal,
      active: _active,
      version: a?.version,
    );
    setState(() => _busy = true);
    final ok = await runAction(
      context,
      () => a == null
          ? api.createBankAccount(body: body)
          : api.updateBankAccount(id: a.id, body: body),
    );
    if (!mounted) return;
    ref.invalidate(bankAccountsProvider);
    if (!ok && a != null) {
      // When somebody else changed it, this form would be refused each time: what it is now is
      // in the list.
      final now = await ref
          .read(bankAccountsProvider.future)
          .then<List<BankAccount>?>((list) => list, onError: (_) => null);
      if (!mounted) return;
      final changed =
          now != null &&
          !now.any((x) => x.id == a.id && x.version == a.version);
      if (changed) return Navigator.of(context).pop();
    }
    setState(() => _busy = false);
    if (ok) Navigator.of(context).pop();
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final loaded = ref.watch(_bankJournalsProvider);
    final journals = loaded.value;
    final old = widget.account;
    final journal =
        _journal ?? (journals?.length == 1 ? journals!.single.id : null);
    // A journal that is switched off is not in the list any more. The account can be switched off
    // too, or get another journal.
    final known = journals?.any((j) => j.id == journal) ?? false;
    final gone = journals != null && journal != null && !known;
    final ready =
        journal != null && (known || !_active && journal == old?.journalId);
    return AlertDialog(
      scrollable: true,
      title: Text(widget.account?.iban ?? l.accBankNewAccount),
      content: SizedBox(
        width: 420,
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            TextField(
              key: const ValueKey('acc-bank-iban'),
              controller: _iban,
              autofocus: true,
              decoration: const InputDecoration(labelText: 'IBAN'),
              onChanged: (_) => setState(() {}),
            ),
            TextField(
              controller: _currency,
              decoration: InputDecoration(labelText: l.currency),
            ),
            TextField(
              controller: _name,
              decoration: InputDecoration(labelText: l.name),
            ),
            if (loaded.hasError)
              Text(errorMessage(loaded.error!))
            else if (journals != null && journals.isEmpty && !gone)
              Padding(
                padding: const EdgeInsets.only(top: 12),
                child: Text(
                  l.accBankNoJournal,
                  style: TextStyle(color: Theme.of(context).colorScheme.error),
                ),
              )
            else if (journals != null)
              DropdownButtonFormField<String>(
                key: const ValueKey('acc-bank-journal'),
                initialValue: journal,
                decoration: InputDecoration(
                  labelText: l.accBankJournalNeeded,
                  errorText: gone && _active ? l.accBankJournalOff : null,
                  errorMaxLines: 3,
                ),
                items: [
                  if (gone)
                    DropdownMenuItem(
                      value: journal,
                      child: Text(old?.journalCode ?? ''),
                    ),
                  for (final j in journals)
                    DropdownMenuItem(
                      value: j.id,
                      child: Text('${j.code} · ${j.name}'),
                    ),
                ],
                onChanged: (v) => setState(() => _journal = v),
              ),
            SwitchListTile(
              contentPadding: EdgeInsets.zero,
              key: const ValueKey('acc-bank-account-active'),
              title: Text(l.active),
              value: _active,
              onChanged: (v) => setState(() => _active = v),
            ),
          ],
        ),
      ),
      actions: [
        TextButton(
          onPressed: () => Navigator.of(context).pop(),
          child: Text(l.cancel),
        ),
        TutorialTarget(
          id: 'acc-bank-account-save',
          child: FilledButton(
            key: const ValueKey('acc-bank-account-save'),
            onPressed: _busy || !ready || _iban.text.trim().isEmpty
                ? null
                : () => _save(journal),
            child: Text(l.save),
          ),
        ),
      ],
    );
  }
}
