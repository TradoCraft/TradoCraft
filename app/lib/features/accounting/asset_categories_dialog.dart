import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../app/api.dart';
import '../../l10n/l10n.dart';
import '../../shared/actions.dart';
import '../tutorial/targets.dart';
import 'account_field.dart';
import 'accounting_repository.dart';
import 'asset_terms.dart';

/// The categories of fixed assets: which accounts they use and how they are depreciated.
class AssetCategoriesDialog extends ConsumerStatefulWidget {
  const AssetCategoriesDialog({super.key});

  @override
  ConsumerState<AssetCategoriesDialog> createState() =>
      _AssetCategoriesDialogState();
}

class _AssetCategoriesDialogState extends ConsumerState<AssetCategoriesDialog> {
  bool _busy = false;

  Future<void> _edit(AssetCategory? category) async {
    final accounts = ref.read(accountRepositoryProvider);
    List<Account>? all;
    setState(() => _busy = true);
    await runAction(context, () async => all = await accounts.all());
    if (!mounted) return;
    setState(() => _busy = false);
    if (all == null) return;
    final saved = await showDialog<bool>(
      context: context,
      builder: (_) => _CategoryForm(category: category, accounts: all!),
    );
    if (saved == true && mounted) ref.invalidate(assetCategoriesProvider);
  }

  Future<void> _delete(AssetCategory c) async {
    setState(() => _busy = true);
    await runAction(
      context,
      () => ref.read(assetCategoryRepositoryProvider).delete(c.id),
    );
    if (!mounted) return;
    ref.invalidate(assetCategoriesProvider);
    setState(() => _busy = false);
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final admin = (ref.watch(meProvider).value?.permissions ?? const [])
        .contains('accounting.admin');
    return AlertDialog(
      scrollable: true,
      title: Text(l.accAssetCategories),
      content: SizedBox(
        width: 520,
        child: ref
            .watch(assetCategoriesProvider)
            .when(
              data: (categories) => Column(
                children: [
                  if (categories.isEmpty) Text(l.accAssetNoCategory),
                  for (final c in categories)
                    ListTile(
                      key: ValueKey('acc-asset-category-${c.id}'),
                      contentPadding: EdgeInsets.zero,
                      title: Text(
                        c.active ? c.name : '${c.name} (${l.inactive})',
                      ),
                      subtitle: Text(
                        '${depreciationMethodLabel(l, c.method)} · '
                        '${l.accLifeMonths}: ${c.lifeMonths}',
                      ),
                      onTap: admin && !_busy ? () => _edit(c) : null,
                      trailing: admin
                          ? IconButton(
                              key: ValueKey(
                                'acc-asset-category-delete-${c.id}',
                              ),
                              tooltip: l.delete,
                              icon: const Icon(Icons.delete_outline),
                              onPressed: _busy ? null : () => _delete(c),
                            )
                          : null,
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
        if (admin)
          TutorialTarget(
            id: 'acc-asset-category-new',
            child: FilledButton(
              key: const ValueKey('acc-asset-category-new'),
              onPressed: _busy ? null : () => _edit(null),
              child: Text(l.accNewAssetCategory),
            ),
          ),
      ],
    );
  }
}

class _CategoryForm extends ConsumerStatefulWidget {
  const _CategoryForm({this.category, required this.accounts});
  final AssetCategory? category;
  final List<Account> accounts;

  @override
  ConsumerState<_CategoryForm> createState() => _CategoryFormState();
}

class _CategoryFormState extends ConsumerState<_CategoryForm> {
  late final _name = TextEditingController(text: widget.category?.name ?? '');
  late final _terms = widget.category == null
      ? AssetTerms()
      : (AssetTerms()..take(widget.category!));
  late Account? _asset = _find(widget.category?.assetAccountId);
  late Account? _depreciation = _find(widget.category?.depreciationAccountId);
  late Account? _expense = _find(widget.category?.expenseAccountId);
  late Account? _gain = _find(widget.category?.gainAccountId);
  late Account? _loss = _find(widget.category?.lossAccountId);
  late bool _active = widget.category?.active ?? true;
  final _nodes = List.generate(5, (_) => FocusNode());
  bool _saving = false;

  Account? _find(String? id) =>
      widget.accounts.where((a) => a.id == id).firstOrNull;

  bool get _complete =>
      _name.text.trim().isNotEmpty &&
      _asset != null &&
      _depreciation != null &&
      _expense != null &&
      _terms.valid;

  @override
  void dispose() {
    _name.dispose();
    _terms.dispose();
    for (final n in _nodes) {
      n.dispose();
    }
    super.dispose();
  }

  Future<void> _save() async {
    setState(() => _saving = true);
    final repo = ref.read(assetCategoryRepositoryProvider);
    final c = widget.category;
    final input = AssetCategoryInput(
      name: _name.text.trim(),
      assetAccountId: _asset!.id,
      depreciationAccountId: _depreciation!.id,
      expenseAccountId: _expense!.id,
      gainAccountId: _gain?.id,
      lossAccountId: _loss?.id,
      method: _terms.method,
      lifeMonths: _terms.lifeMonths!,
      decliningRate: _terms.decliningRate,
      proration: _terms.proration,
      active: _active,
      version: c?.version,
    );
    final ok = await runAction(
      context,
      () => c == null ? repo.create(input) : repo.update(c.id, input),
    );
    if (!mounted) return;
    setState(() => _saving = false);
    if (ok) Navigator.of(context).pop(true);
  }

  Widget _account(
    int n,
    String key,
    String label,
    String kind,
    Account? initial,
    ValueChanged<Account?> onSelected,
  ) => Padding(
    padding: const EdgeInsets.only(top: 12),
    child: AccountField(
      key: ValueKey(key),
      accounts: [
        for (final a in widget.accounts)
          if (a.kind == kind && a.active) a,
      ],
      initial: initial,
      focusNode: _nodes[n],
      label: label,
      onSelected: (a) => setState(() => onSelected(a)),
    ),
  );

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    return AlertDialog(
      scrollable: true,
      title: Text(widget.category?.name ?? l.accNewAssetCategory),
      content: SizedBox(
        width: 420,
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            TextField(
              key: const ValueKey('acc-asset-category-name'),
              controller: _name,
              autofocus: true,
              decoration: InputDecoration(labelText: l.name),
              onChanged: (_) => setState(() {}),
            ),
            _account(
              0,
              'acc-asset-account',
              l.accAssetAccount,
              'asset',
              _asset,
              (a) => _asset = a,
            ),
            _account(
              1,
              'acc-asset-depreciation-account',
              l.accDepreciationAccount,
              'asset',
              _depreciation,
              (a) => _depreciation = a,
            ),
            _account(
              2,
              'acc-asset-expense-account',
              l.accDepreciationExpense,
              'expense',
              _expense,
              (a) => _expense = a,
            ),
            _account(
              3,
              'acc-asset-gain-account',
              l.accAssetGainAccount,
              'income',
              _gain,
              (a) => _gain = a,
            ),
            _account(
              4,
              'acc-asset-loss-account',
              l.accAssetLossAccount,
              'expense',
              _loss,
              (a) => _loss = a,
            ),
            const SizedBox(height: 12),
            AssetTermsFields(terms: _terms, onChanged: () => setState(() {})),
            SwitchListTile(
              contentPadding: EdgeInsets.zero,
              title: Text(l.active),
              value: _active,
              onChanged: (v) => setState(() => _active = v),
            ),
          ],
        ),
      ),
      actions: [
        TextButton(
          onPressed: _saving ? null : () => Navigator.of(context).pop(false),
          child: Text(l.cancel),
        ),
        TutorialTarget(
          id: 'acc-asset-category-save',
          child: FilledButton(
            key: const ValueKey('acc-asset-category-save'),
            onPressed: _saving || !_complete ? null : _save,
            child: Text(l.save),
          ),
        ),
      ],
    );
  }
}
