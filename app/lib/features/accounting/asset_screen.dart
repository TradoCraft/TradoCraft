import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';

import '../../app/api.dart';
import '../../l10n/l10n.dart';
import '../../shared/actions.dart';
import '../../shared/format.dart' as fmt;
import '../finance/invoice_form.dart' show InvoiceDateField;
import '../tutorial/targets.dart';
import 'accounting_repository.dart';
import 'asset_disposal_dialog.dart';
import 'asset_form.dart';
import 'asset_terms.dart';
import 'assets_page.dart';
import 'entry_screen.dart';

final _assetProvider = FutureProvider.autoDispose.family<AssetDetail, String>(
  (ref, id) => ref.watch(assetRepositoryProvider).get(id),
);

/// A fixed asset with its depreciation per month, posted and still to come (ADR 0143).
class AssetScreen extends ConsumerStatefulWidget {
  const AssetScreen({super.key, required this.id});
  final String id;

  @override
  ConsumerState<AssetScreen> createState() => _AssetScreenState();
}

class _AssetScreenState extends ConsumerState<AssetScreen> {
  bool _busy = false;

  Future<bool> _run(Future<void> Function(AssetRepository) action) async {
    setState(() => _busy = true);
    final ok = await runAction(
      context,
      () => action(ref.read(assetRepositoryProvider)),
    );
    if (!mounted) return false;
    setState(() => _busy = false);
    return ok;
  }

  /// Asks for a go-ahead; [dated] when it posts an entry, which can get another date. Null when
  /// cancelled.
  Future<({DateTime? date})?> _ask(
    String text,
    String action, {
    bool dated = true,
  }) => showDialog<({DateTime? date})>(
    context: context,
    builder: (_) => _AskDialog(text: text, action: action, dated: dated),
  );

  Future<void> _change(
    String question,
    String action,
    Future<void> Function(AssetRepository, DateTime?) change, {
    bool dated = true,
  }) async {
    final go = await _ask(question, action, dated: dated);
    if (go == null || !mounted) return;
    await _run((repo) => change(repo, go.date));
    // Also after a refusal: somebody else may have changed it.
    if (mounted) ref.invalidate(_assetProvider(widget.id));
  }

  Future<void> _delete(AssetDetail a) async {
    final l = context.l10n;
    final go = await _ask(
      l.accAssetDeleteAsk(a.number),
      l.delete,
      dated: false,
    );
    if (go == null || !mounted) return;
    final ok = await _run((repo) => repo.delete(a.id));
    if (!ok || !mounted) return;
    context.canPop() ? context.pop() : context.go('/accounting');
  }

  Future<void> _edit(AssetDetail a) async {
    final saved = await showDialog<AssetDetail>(
      context: context,
      builder: (_) => AssetForm(asset: a),
    );
    if (saved != null && mounted) ref.invalidate(_assetProvider(widget.id));
  }

  Future<void> _dispose(AssetDetail a) async {
    final accounts = ref.read(accountRepositoryProvider);
    List<Account>? all;
    setState(() => _busy = true);
    await runAction(context, () async => all = await accounts.all());
    if (!mounted) return;
    setState(() => _busy = false);
    if (all == null) return;
    await showDialog<bool>(
      context: context,
      builder: (_) => AssetDisposalDialog(asset: a, accounts: all!),
    );
    // Also after a refusal: somebody else may have changed it.
    if (mounted) ref.invalidate(_assetProvider(widget.id));
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    return Scaffold(
      appBar: AppBar(title: Text(l.accAssets)),
      body: ref
          .watch(_assetProvider(widget.id))
          .when(
            data: _body,
            loading: () => const Center(child: CircularProgressIndicator()),
            error: (e, _) => Center(
              child: Column(
                mainAxisSize: MainAxisSize.min,
                children: [
                  Text(errorMessage(e)),
                  OutlinedButton(
                    onPressed: () => ref.invalidate(_assetProvider(widget.id)),
                    child: Text(l.retry),
                  ),
                ],
              ),
            ),
          ),
    );
  }

  Widget _body(AssetDetail a) {
    final l = context.l10n;
    final permissions = ref.watch(meProvider).value?.permissions ?? const [];
    final canPost = permissions.contains('accounting.post');
    final canWrite = permissions.contains('accounting.write');
    final draft = a.status == 'draft';
    final active = a.status == 'active';
    final disposal = a.disposal;
    final source = sourceOpener(context, a.sourceType, a.sourceId);
    final facts = <(String, String)>[
      (l.category, a.categoryName),
      (l.value, fmt.number(a.value)),
      (l.accSalvageValue, fmt.number(a.salvageValue)),
      (l.accAssetStart, fmt.date(a.startDate)),
      (l.accAssetMethod, depreciationMethodLabel(l, a.method)),
      (l.accLifeMonths, '${a.lifeMonths}'),
      if (a.decliningRate != null)
        (l.accDecliningRate, fmt.number(a.decliningRate)),
      (l.accDepreciated, fmt.number(a.depreciated)),
      (l.accBookValue, fmt.number(a.bookValue)),
      if (disposal != null) ...[
        (l.accAssetDisposedOn, fmt.date(disposal.disposedOn)),
        (l.accAssetProceeds, fmt.number(disposal.proceeds)),
        (l.accAssetResult, fmt.number(disposal.result)),
      ],
      for (final x in a.analytics) (x.code, x.name),
      if (a.notes.isNotEmpty) (l.notes, a.notes),
    ];
    return ListView(
      padding: const EdgeInsets.all(16),
      children: [
        Text(
          '${a.number}  ${a.name}',
          style: Theme.of(context).textTheme.titleLarge,
        ),
        const SizedBox(height: 8),
        Wrap(
          spacing: 8,
          runSpacing: 8,
          crossAxisAlignment: WrapCrossAlignment.center,
          children: [
            Chip(
              key: const ValueKey('acc-asset-status'),
              label: Text(assetStatusLabel(l, a.status)),
            ),
            if (source != null)
              ActionChip(
                key: const ValueKey('acc-asset-source'),
                avatar: const Icon(Icons.open_in_new, size: 18),
                label: Text(l.accSourceDocument),
                onPressed: source,
              ),
            if (a.acquisitionEntryId != null)
              ActionChip(
                key: const ValueKey('acc-asset-entry'),
                label: Text(l.accAssetEntry),
                onPressed: () =>
                    context.push('/accounting/entries/${a.acquisitionEntryId}'),
              ),
            if (draft && canPost)
              TutorialTarget(
                id: 'acc-asset-activate',
                child: FilledButton(
                  key: const ValueKey('acc-asset-activate'),
                  onPressed: _busy
                      ? null
                      : () => _change(
                          l.accAssetActivateAsk(a.number),
                          l.accAssetActivate,
                          (repo, date) =>
                              repo.activate(a.id, a.version, date: date),
                          dated: a.fromAccountId != null,
                        ),
                  child: Text(l.accAssetActivate),
                ),
              ),
            if (disposal != null)
              ActionChip(
                key: const ValueKey('acc-asset-disposal-entry'),
                label: Text(l.accAssetDisposalEntry),
                onPressed: () =>
                    context.push('/accounting/entries/${disposal.entryId}'),
              ),
            if (active && canPost)
              OutlinedButton(
                key: const ValueKey('acc-asset-dispose'),
                onPressed: _busy ? null : () => _dispose(a),
                child: Text(l.accAssetDispose),
              ),
            if (disposal != null && canPost)
              OutlinedButton(
                key: const ValueKey('acc-asset-undo-disposal'),
                onPressed: _busy
                    ? null
                    : () => _change(
                        l.accAssetDisposalUndoAsk(a.number),
                        l.accUndo,
                        (repo, date) => repo.undoDisposal(a.id, date: date),
                      ),
                child: Text(l.accAssetDisposalUndo),
              ),
            if (canWrite && (draft || (active && canPost)))
              OutlinedButton(
                key: const ValueKey('acc-asset-edit'),
                onPressed: _busy ? null : () => _edit(a),
                child: Text(l.edit),
              ),
            if (draft && canWrite)
              OutlinedButton(
                key: const ValueKey('acc-asset-delete'),
                onPressed: _busy ? null : () => _delete(a),
                child: Text(l.delete),
              ),
            if (active && canPost && a.posted.isEmpty)
              OutlinedButton(
                key: const ValueKey('acc-asset-to-draft'),
                onPressed: _busy
                    ? null
                    : () => _change(
                        l.accAssetToDraftAsk(a.number),
                        l.accAssetToDraft,
                        (repo, date) => repo.toDraft(a.id, date: date),
                        dated: a.acquisitionEntryId != null,
                      ),
                child: Text(l.accAssetToDraft),
              ),
            if (active && canPost && a.posted.isNotEmpty)
              OutlinedButton(
                key: const ValueKey('acc-asset-undo'),
                onPressed: _busy
                    ? null
                    : () => _change(
                        l.accAssetUndoAsk(fmt.date(a.posted.last.monthEnd)),
                        l.accUndo,
                        (repo, date) => repo.undoDepreciation(a.id, date: date),
                      ),
                child: Text(l.accAssetUndo),
              ),
          ],
        ),
        const SizedBox(height: 12),
        Wrap(
          spacing: 32,
          runSpacing: 12,
          children: [
            for (final (label, value) in facts)
              Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                mainAxisSize: MainAxisSize.min,
                children: [
                  Text(label, style: Theme.of(context).textTheme.bodySmall),
                  Text(value),
                ],
              ),
          ],
        ),
        const Divider(height: 32),
        Text(l.accDepreciation, style: Theme.of(context).textTheme.titleMedium),
        SingleChildScrollView(
          scrollDirection: Axis.horizontal,
          child: DataTable(
            showCheckboxColumn: false,
            columns: [
              DataColumn(label: Text(l.accDepreciationMonth)),
              DataColumn(label: Text(l.accDepreciation), numeric: true),
              DataColumn(label: Text(l.accBookValue), numeric: true),
              DataColumn(label: Text(l.accAssetEntry)),
            ],
            rows: [
              for (final p in a.posted)
                DataRow(
                  key: ValueKey('acc-asset-posted-${p.id}'),
                  onSelectChanged: (_) =>
                      context.push('/accounting/entries/${p.entryId}'),
                  cells: [
                    DataCell(Text(fmt.date(p.monthEnd))),
                    DataCell(Text(fmt.number(p.amount))),
                    const DataCell(Text('')),
                    DataCell(Text(p.entryNumber ?? '')),
                  ],
                ),
              for (final p in a.planned)
                DataRow(
                  cells: [
                    DataCell(Text(fmt.date(p.monthEnd))),
                    DataCell(Text(fmt.number(p.amount))),
                    DataCell(Text(fmt.number(p.bookValue))),
                    DataCell(Text(l.accDepreciationPlanned)),
                  ],
                ),
            ],
          ),
        ),
      ],
    );
  }
}

class _AskDialog extends StatefulWidget {
  const _AskDialog({
    required this.text,
    required this.action,
    required this.dated,
  });
  final String text;
  final String action;
  final bool dated;

  @override
  State<_AskDialog> createState() => _AskDialogState();
}

class _AskDialogState extends State<_AskDialog> {
  DateTime? _date;

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    return AlertDialog(
      content: Column(
        mainAxisSize: MainAxisSize.min,
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text(widget.text),
          if (widget.dated) ...[
            const SizedBox(height: 12),
            InvoiceDateField(
              key: const ValueKey('acc-asset-ask-date'),
              label: l.accAssetOtherDate,
              value: _date,
              clearable: true,
              onChanged: (d) => setState(() => _date = d),
            ),
          ],
        ],
      ),
      actions: [
        TextButton(
          onPressed: () => Navigator.of(context).pop(),
          child: Text(l.cancel),
        ),
        TutorialTarget(
          id: 'acc-asset-ask-yes',
          child: FilledButton(
            key: const ValueKey('acc-asset-ask-yes'),
            onPressed: () => Navigator.of(context).pop((date: _date)),
            child: Text(widget.action),
          ),
        ),
      ],
    );
  }
}
