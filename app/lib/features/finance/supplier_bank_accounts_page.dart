import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../app/api.dart';
import '../../l10n/l10n.dart';
import '../../shared/actions.dart';
import '../../shared/format.dart' as fmt;
import '../../shared/search_picker.dart';
import '../tutorial/targets.dart';

/// The suppliers' bank accounts; with [unconfirmed] only those that wait for a second person.
final supplierBankAccountsProvider = FutureProvider.autoDispose
    .family<List<SupplierBankAccount>, bool>(
      (ref, unconfirmed) => ref
          .watch(apiProvider)
          .finance
          .listSupplierBankAccounts(unconfirmed: unconfirmed ? true : null),
    );

/// The bank accounts payment runs pay suppliers on (ADR 0135). A changed account is paid only
/// once a second person confirmed it, against a source other than the one who entered it.
class SupplierBankAccountsPage extends ConsumerStatefulWidget {
  const SupplierBankAccountsPage({super.key});

  @override
  ConsumerState<SupplierBankAccountsPage> createState() =>
      _SupplierBankAccountsPageState();
}

class _SupplierBankAccountsPageState
    extends ConsumerState<SupplierBankAccountsPage> {
  bool _unconfirmed = false;

  bool _can(String permission) =>
      (ref.read(meProvider).value?.permissions ?? const []).contains(
        permission,
      );

  Future<void> _edit({
    SupplierBankAccount? account,
    (String, String)? supplier,
  }) async {
    final saved = await showDialog<bool>(
      context: context,
      builder: (_) =>
          _SupplierAccountDialog(account: account, supplier: supplier),
    );
    if (saved == true && mounted) ref.invalidate(supplierBankAccountsProvider);
  }

  Future<void> _add() async {
    final supplier = await showDialog<(String, String)>(
      context: context,
      builder: (_) => const _SupplierPickDialog(),
    );
    if (supplier == null || !mounted) return;
    await _edit(supplier: supplier);
  }

  Future<void> _confirm(SupplierBankAccount a) async {
    final l = context.l10n;
    final sure = await showDialog<bool>(
      context: context,
      builder: (c) => AlertDialog(
        title: Text(l.sbaConfirmTitle(a.supplierName)),
        content: Text(l.sbaConfirmBody(a.iban)),
        actions: [
          TextButton(
            onPressed: () => Navigator.of(c).pop(false),
            child: Text(l.cancel),
          ),
          FilledButton(
            key: const ValueKey('sba-confirm-ok'),
            onPressed: () => Navigator.of(c).pop(true),
            child: Text(l.sbaConfirm),
          ),
        ],
      ),
    );
    if (sure != true || !mounted) return;
    await runAction(context, () async {
      await ref
          .read(apiProvider)
          .finance
          .confirmSupplierBankAccount(
            id: a.supplierId,
            // The account as it is shown, so a change made meanwhile is not confirmed.
            body: ConfirmBankAccountInput(
              iban: a.iban,
              bic: a.bic,
              holder: a.holder,
            ),
          );
    });
    if (mounted) ref.invalidate(supplierBankAccountsProvider);
  }

  Future<void> _delete(SupplierBankAccount a) async {
    final l = context.l10n;
    final sure = await showDialog<bool>(
      context: context,
      builder: (c) => AlertDialog(
        content: Text(l.sbaDeleteConfirm(a.supplierName)),
        actions: [
          TextButton(
            onPressed: () => Navigator.of(c).pop(false),
            child: Text(l.cancel),
          ),
          FilledButton(
            key: const ValueKey('sba-delete-ok'),
            onPressed: () => Navigator.of(c).pop(true),
            child: Text(l.delete),
          ),
        ],
      ),
    );
    if (sure != true || !mounted) return;
    await runAction(context, () async {
      await ref
          .read(apiProvider)
          .finance
          .deleteSupplierBankAccount(id: a.supplierId);
    });
    if (mounted) ref.invalidate(supplierBankAccountsProvider);
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    // The buttons follow the permissions, which may arrive after the first frame.
    ref.watch(meProvider);
    final write = _can('payments.write');
    final approve = _can('payments.approve');
    final accounts = ref.watch(supplierBankAccountsProvider(_unconfirmed));
    return ListView(
      padding: const EdgeInsets.all(16),
      children: [
        Text(l.sbaHint),
        const SizedBox(height: 12),
        Wrap(
          spacing: 8,
          runSpacing: 8,
          crossAxisAlignment: WrapCrossAlignment.center,
          children: [
            FilledButton.icon(
              key: const ValueKey('sba-add'),
              icon: const Icon(Icons.add),
              label: TutorialTarget(id: 'sba-add', child: Text(l.sbaAdd)),
              onPressed: write ? _add : null,
            ),
            FilterChip(
              key: const ValueKey('sba-unconfirmed'),
              label: Text(l.sbaUnconfirmedOnly),
              selected: _unconfirmed,
              onSelected: (v) => setState(() => _unconfirmed = v),
            ),
          ],
        ),
        const SizedBox(height: 8),
        accounts.when(
          data: (list) => list.isEmpty
              ? Padding(
                  padding: const EdgeInsets.symmetric(vertical: 12),
                  child: Text(l.sbaNone),
                )
              : Column(
                  children: [
                    for (final a in list)
                      ListTile(
                        key: ValueKey('sba-${a.supplierId}'),
                        contentPadding: EdgeInsets.zero,
                        leading: a.confirmedAt == null
                            ? Tooltip(
                                message: l.sbaUnconfirmed,
                                child: const Icon(
                                  Icons.gpp_maybe_outlined,
                                  color: Colors.orange,
                                ),
                              )
                            : Tooltip(
                                message: l.sbaConfirmed,
                                child: const Icon(
                                  Icons.verified_user_outlined,
                                  color: Colors.green,
                                ),
                              ),
                        title: Text(a.supplierName),
                        subtitle: Text(
                          [
                            a.iban,
                            if (a.bic.isNotEmpty) a.bic,
                            if (a.holder.isNotEmpty) a.holder,
                            a.confirmedAt == null
                                ? l.sbaChangedOn(fmt.date(a.changedAt))
                                : l.sbaConfirmedOn(fmt.date(a.confirmedAt)),
                          ].join(' · '),
                        ),
                        onTap: write ? () => _edit(account: a) : null,
                        trailing: Row(
                          mainAxisSize: MainAxisSize.min,
                          children: [
                            if (a.confirmedAt == null && approve)
                              TextButton(
                                key: ValueKey('sba-confirm-${a.supplierId}'),
                                onPressed: () => _confirm(a),
                                child: TutorialTarget(
                                  id: 'sba-confirm',
                                  child: Text(l.sbaConfirm),
                                ),
                              ),
                            if (write)
                              IconButton(
                                key: ValueKey('sba-delete-${a.supplierId}'),
                                icon: const Icon(Icons.delete_outline),
                                tooltip: l.delete,
                                onPressed: () => _delete(a),
                              ),
                          ],
                        ),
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

/// Picks the supplier whose bank account is to be entered.
class _SupplierPickDialog extends ConsumerWidget {
  const _SupplierPickDialog();

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final l = context.l10n;
    return AlertDialog(
      title: Text(l.sbaAdd),
      content: SizedBox(
        width: 420,
        child: SearchPicker<(String, String)>(
          key: const ValueKey('sba-supplier'),
          label: l.purchSupplier,
          display: (s) => s.$2,
          search: (q) async {
            final all = await ref
                .read(apiProvider)
                .purchasing
                .listSuppliers(activeOnly: true);
            final n = q.toLowerCase();
            return [
              for (final s in all)
                if ('${s.code} ${s.name}'.toLowerCase().contains(n))
                  (s.id, s.name),
            ];
          },
          onSelected: (s) => Navigator.of(context).pop(s),
        ),
      ),
      actions: [
        TextButton(
          onPressed: () => Navigator.of(context).pop(),
          child: Text(l.cancel),
        ),
      ],
    );
  }
}

/// Enters or changes a supplier's IBAN, BIC and account holder. A change waits for confirmation.
class _SupplierAccountDialog extends ConsumerStatefulWidget {
  const _SupplierAccountDialog({this.account, this.supplier});

  final SupplierBankAccount? account;
  final (String, String)? supplier;

  @override
  ConsumerState<_SupplierAccountDialog> createState() =>
      _SupplierAccountDialogState();
}

class _SupplierAccountDialogState
    extends ConsumerState<_SupplierAccountDialog> {
  late final _iban = TextEditingController(text: widget.account?.iban ?? '');
  late final _bic = TextEditingController(text: widget.account?.bic ?? '');
  late final _holder = TextEditingController(
    text: widget.account?.holder ?? '',
  );
  bool _busy = false;

  String get _supplierId => widget.account?.supplierId ?? widget.supplier!.$1;

  String get _supplierName =>
      widget.account?.supplierName ?? widget.supplier!.$2;

  @override
  void dispose() {
    _iban.dispose();
    _bic.dispose();
    _holder.dispose();
    super.dispose();
  }

  Future<void> _save() async {
    setState(() => _busy = true);
    final ok = await runAction(context, () async {
      await ref
          .read(apiProvider)
          .finance
          .setSupplierBankAccount(
            id: _supplierId,
            body: SupplierBankAccountInput(
              iban: _iban.text.trim(),
              bic: _bic.text.trim(),
              holder: _holder.text.trim(),
            ),
          );
    });
    if (!mounted) return;
    setState(() => _busy = false);
    if (ok) Navigator.of(context).pop(true);
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    return AlertDialog(
      title: Text(_supplierName),
      content: SizedBox(
        width: 420,
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            TextField(
              key: const ValueKey('sba-iban'),
              controller: _iban,
              autofocus: true,
              decoration: InputDecoration(labelText: l.sbaIban),
            ),
            const SizedBox(height: 8),
            TextField(
              key: const ValueKey('sba-bic'),
              controller: _bic,
              decoration: InputDecoration(labelText: l.sbaBic),
            ),
            const SizedBox(height: 8),
            TextField(
              key: const ValueKey('sba-holder'),
              controller: _holder,
              decoration: InputDecoration(
                labelText: l.sbaHolder,
                helperText: l.sbaHolderHelp,
              ),
            ),
            const SizedBox(height: 12),
            Text(
              l.sbaNeedsConfirmation,
              style: Theme.of(context).textTheme.bodySmall,
            ),
          ],
        ),
      ),
      actions: [
        TextButton(
          onPressed: _busy ? null : () => Navigator.of(context).pop(),
          child: Text(l.cancel),
        ),
        FilledButton(
          key: const ValueKey('sba-save'),
          onPressed: _busy ? null : _save,
          child: TutorialTarget(id: 'sba-save', child: Text(l.save)),
        ),
      ],
    );
  }
}
