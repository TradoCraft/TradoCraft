import 'package:material_ui/material_ui.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';

import '../../app/api.dart';
import '../../framework/search/filter_model.dart';
import '../../l10n/l10n.dart';
import '../../shared/actions.dart';
import '../../shared/entity_list.dart';
import 'accounting_repository.dart';

/// The kinds of account, in the order of the balance sheet and the income statement.
const accountKinds = ['asset', 'liability', 'equity', 'income', 'expense'];

/// The localized name of an account kind.
String accountKindLabel(AppLocalizations l, String kind) => switch (kind) {
  'asset' => l.accKindAsset,
  'liability' => l.accKindLiability,
  'equity' => l.accKindEquity,
  'income' => l.accKindIncome,
  'expense' => l.accKindExpense,
  _ => kind,
};

/// The chart of accounts: search, filters by kind and status, and the account form. A row opens
/// the account, whose form leads to its ledger.
class AccountsList extends ConsumerStatefulWidget {
  const AccountsList({super.key});

  @override
  ConsumerState<AccountsList> createState() => _AccountsListState();
}

class _AccountsListState extends ConsumerState<AccountsList> {
  final _list = GlobalKey<EntityListState<Account>>();

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final repo = ref.watch(accountRepositoryProvider);
    final permissions = ref.watch(meProvider).value?.permissions ?? const [];
    final canAdmin = permissions.contains('accounting.admin');
    Future<bool> open(Account? account) =>
        showAccountForm(context, account: account, readOnly: !canAdmin);

    return EntityList<Account>(
      key: _list,
      title: l.accChart,
      loadQuery: (query) async => (await repo.list(query)).asLoaderResult,
      prefsKey: 'accounting-accounts',
      filterDefs: [
        FilterDef(
          key: 'kind',
          label: l.accKind,
          options: [for (final k in accountKinds) (k, accountKindLabel(l, k))],
        ),
        FilterDef(
          key: 'active',
          label: l.status,
          options: [('true', l.active), ('false', l.inactive)],
        ),
      ],
      columnMenu: true,
      columns: [
        EntityColumn(l.code, (a) => a.code),
        EntityColumn(l.name, (a) => a.name, flex: 3),
        EntityColumn(l.accKind, (a) => accountKindLabel(l, a.kind), flex: 2),
        EntityColumn(l.accSubkind, (a) => a.subkind, flex: 2),
        EntityColumn(
          l.accReconcilable,
          (a) => a.reconcilable ? l.yes : '',
          defaultVisible: false,
        ),
        EntityColumn(l.status, (a) => a.active ? '' : l.inactive),
      ],
      createTargetId: 'acc-account-create',
      createLabel: l.accNewAccount,
      onCreate: canAdmin ? () => open(null) : null,
      onOpen: open,
    );
  }
}

/// Adds an account, or shows [account] (editable unless [readOnly]). Returns true when it was
/// saved.
Future<bool> showAccountForm(
  BuildContext context, {
  Account? account,
  bool readOnly = false,
}) async {
  final saved = await showDialog<bool>(
    context: context,
    builder: (_) => _AccountForm(account: account, readOnly: readOnly),
  );
  return saved ?? false;
}

class _AccountForm extends ConsumerStatefulWidget {
  const _AccountForm({this.account, this.readOnly = false});
  final Account? account;
  final bool readOnly;

  @override
  ConsumerState<_AccountForm> createState() => _AccountFormState();
}

class _AccountFormState extends ConsumerState<_AccountForm> {
  late final _code = TextEditingController(text: widget.account?.code ?? '');
  late final _name = TextEditingController(text: widget.account?.name ?? '');
  late final _subkind = TextEditingController(
    text: widget.account?.subkind ?? '',
  );
  late String _kind = widget.account?.kind ?? 'asset';
  late bool _reconcilable = widget.account?.reconcilable ?? false;
  late bool _active = widget.account?.active ?? true;
  bool _saving = false;

  @override
  void dispose() {
    _code.dispose();
    _name.dispose();
    _subkind.dispose();
    super.dispose();
  }

  Future<void> _save() async {
    if (_code.text.trim().isEmpty || _name.text.trim().isEmpty) return;
    setState(() => _saving = true);
    final repo = ref.read(accountRepositoryProvider);
    final a = widget.account;
    final input = AccountInput(
      code: _code.text.trim(),
      name: _name.text.trim(),
      kind: _kind,
      subkind: _subkind.text.trim(),
      reconcilable: _reconcilable,
      active: _active,
      parentId: a?.parentId,
      nameTranslations: a == null
          ? null
          : {
              for (final e in (a.nameTranslations as Map? ?? const {}).entries)
                e.key as String: e.value as String,
            },
      version: a?.version,
    );
    final ok = await runAction(
      context,
      () => a == null ? repo.create(input) : repo.update(a.id, input),
    );
    if (!mounted) return;
    setState(() => _saving = false);
    if (ok) Navigator.of(context).pop(true);
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final account = widget.account;
    final editable = !widget.readOnly;
    final used = account?.used ?? false;
    return AlertDialog(
      title: Text(
        account == null ? l.accNewAccount : '${account.code}  ${account.name}',
      ),
      content: SizedBox(
        width: 420,
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            TextField(
              key: const ValueKey('acc-account-code'),
              controller: _code,
              enabled: editable,
              autofocus: editable,
              decoration: InputDecoration(labelText: l.code),
            ),
            TextField(
              key: const ValueKey('acc-account-name'),
              controller: _name,
              enabled: editable,
              decoration: InputDecoration(labelText: l.name),
            ),
            DropdownButtonFormField<String>(
              key: const ValueKey('acc-account-kind'),
              initialValue: _kind,
              decoration: InputDecoration(
                labelText: l.accKind,
                helperText: used && editable ? l.accKindFixedWhenUsed : null,
              ),
              items: [
                for (final k in accountKinds)
                  DropdownMenuItem(
                    value: k,
                    child: Text(accountKindLabel(l, k)),
                  ),
              ],
              onChanged: used || !editable
                  ? null
                  : (v) => setState(() => _kind = v!),
            ),
            TextField(
              key: const ValueKey('acc-account-subkind'),
              controller: _subkind,
              enabled: editable,
              decoration: InputDecoration(
                labelText: l.accSubkind,
                helperText: editable ? l.accSubkindHint : null,
              ),
            ),
            SwitchListTile(
              key: const ValueKey('acc-account-reconcilable'),
              contentPadding: EdgeInsets.zero,
              title: Text(l.accReconcilable),
              value: _reconcilable,
              onChanged: editable
                  ? (v) => setState(() => _reconcilable = v)
                  : null,
            ),
            SwitchListTile(
              key: const ValueKey('acc-account-active'),
              contentPadding: EdgeInsets.zero,
              title: Text(l.active),
              value: _active,
              onChanged: editable ? (v) => setState(() => _active = v) : null,
            ),
          ],
        ),
      ),
      actions: [
        if (account != null)
          TextButton(
            key: const ValueKey('acc-account-ledger'),
            onPressed: () {
              final router = GoRouter.of(context);
              Navigator.of(context).pop(false);
              router.push('/accounting/accounts/${account.id}/ledger');
            },
            child: Text(l.accLedger),
          ),
        TextButton(
          onPressed: _saving ? null : () => Navigator.of(context).pop(false),
          child: Text(editable ? l.cancel : l.close),
        ),
        if (editable)
          FilledButton(
            key: const ValueKey('acc-account-save'),
            onPressed: _saving ? null : _save,
            child: Text(l.save),
          ),
      ],
    );
  }
}
