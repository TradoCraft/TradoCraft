import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../app/api.dart';
import '../../l10n/l10n.dart';
import '../../shared/format.dart';

/// Spreads a line of a supplier invoice, such as freight, over goods receipt lines (ADR 0148):
/// choose the lines, look at the shares, then book them. Pops with the landed cost.
class LandedCostDialog extends ConsumerStatefulWidget {
  const LandedCostDialog({
    super.key,
    required this.invoiceId,
    required this.line,
    this.orderNumber,
  });
  final String invoiceId;
  final InvoiceLine line;

  /// The purchase order of the invoice, whose receipts are offered first.
  final String? orderNumber;

  @override
  ConsumerState<LandedCostDialog> createState() => _LandedCostDialogState();
}

class _LandedCostDialogState extends ConsumerState<LandedCostDialog> {
  late final _search = TextEditingController(text: widget.orderNumber ?? '');
  LandedCostBasis _basis = LandedCostBasis.value;
  List<ReceiptLineOption>? _options;
  final _chosen = <String>{};
  LandedCost? _preview;
  String? _error;
  bool _busy = false;

  /// Answers of an earlier search are ignored.
  int _searches = 0;

  FinanceClient get _api => ref.read(apiProvider).finance;

  LandedCostInput get _input =>
      LandedCostInput(basis: _basis, goodsReceiptLineIds: _chosen.toList());

  @override
  void initState() {
    super.initState();
    _find();
  }

  @override
  void dispose() {
    _search.dispose();
    super.dispose();
  }

  Future<void> _find() async {
    final search = ++_searches;
    try {
      final found = await _api.listLandedCostReceiptLines(
        q: _search.text.trim(),
      );
      if (!mounted || search != _searches) return;
      setState(() {
        _options = found;
        _error = null;
      });
    } catch (e) {
      if (!mounted || search != _searches) return;
      setState(() {
        _options ??= const [];
        _error = errorMessage(e);
      });
    }
  }

  void _choose(Iterable<String> ids, bool on) => setState(() {
    on ? _chosen.addAll(ids) : _chosen.removeAll(ids);
    _error = null;
  });

  Future<void> _run(Future<void> Function() call) async {
    setState(() {
      _busy = true;
      _error = null;
    });
    try {
      await call();
    } catch (e) {
      if (mounted) setState(() => _error = errorMessage(e));
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  Future<void> _showShares() => _run(() async {
    final preview = await _api.previewLandedCost(
      id: widget.invoiceId,
      lineId: widget.line.id,
      body: _input,
    );
    if (mounted) setState(() => _preview = preview);
  });

  Future<void> _book() => _run(() async {
    final made = await _api.createLandedCost(
      id: widget.invoiceId,
      lineId: widget.line.id,
      body: _input,
    );
    if (mounted) Navigator.of(context).pop(made);
  });

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final preview = _preview;
    return PopScope(
      canPop: !_busy,
      child: AlertDialog(
        title: Text(l.finLandedSpread),
        content: SizedBox(
          width: 720,
          child: Column(
            mainAxisSize: MainAxisSize.min,
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Text(widget.line.description),
              if (_error != null)
                Padding(
                  padding: const EdgeInsets.only(top: 8),
                  child: Text(
                    _error!,
                    key: const ValueKey('landed-error'),
                    style: TextStyle(
                      color: Theme.of(context).colorScheme.error,
                    ),
                  ),
                ),
              const SizedBox(height: 8),
              if (preview != null)
                Flexible(
                  child: SingleChildScrollView(
                    child: LandedCostShares(cost: preview),
                  ),
                )
              else
                Flexible(child: _choice(context)),
            ],
          ),
        ),
        actions: preview != null
            ? [
                TextButton(
                  key: const ValueKey('landed-back'),
                  onPressed: _busy
                      ? null
                      : () => setState(() {
                          _preview = null;
                          _error = null;
                        }),
                  child: Text(
                    MaterialLocalizations.of(context).backButtonTooltip,
                  ),
                ),
                FilledButton(
                  key: const ValueKey('landed-book'),
                  onPressed: _busy ? null : _book,
                  child: Text(l.finLandedSpread),
                ),
              ]
            : [
                TextButton(
                  onPressed: _busy ? null : () => Navigator.of(context).pop(),
                  child: Text(l.cancel),
                ),
                FilledButton(
                  key: const ValueKey('landed-preview'),
                  onPressed: _busy || _chosen.isEmpty ? null : _showShares,
                  child: Text(l.finLandedPreview),
                ),
              ],
      ),
    );
  }

  Widget _choice(BuildContext context) {
    final l = context.l10n;
    final options = _options;
    // The lines of each receipt together, in the order the server gives.
    final receipts = <String, List<ReceiptLineOption>>{};
    for (final o in options ?? const <ReceiptLineOption>[]) {
      receipts.putIfAbsent(o.goodsReceiptId, () => []).add(o);
    }
    return SingleChildScrollView(
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text(l.finLandedHelp, style: Theme.of(context).textTheme.bodySmall),
          const SizedBox(height: 12),
          Wrap(
            spacing: 12,
            runSpacing: 8,
            crossAxisAlignment: WrapCrossAlignment.center,
            children: [
              Text(l.finLandedBasis),
              for (final b in LandedCostBasis.$valuesDefined)
                ChoiceChip(
                  key: ValueKey('landed-basis-${b.json}'),
                  label: Text(basisLabel(l, b)),
                  selected: _basis == b,
                  onSelected: _busy ? null : (_) => setState(() => _basis = b),
                ),
            ],
          ),
          const SizedBox(height: 12),
          TextField(
            key: const ValueKey('landed-search'),
            controller: _search,
            decoration: InputDecoration(
              labelText: l.finLandedSearch,
              prefixIcon: const Icon(Icons.search),
            ),
            onChanged: (_) => _find(),
          ),
          const SizedBox(height: 8),
          Text(
            l.finLandedChosen(_chosen.length),
            key: const ValueKey('landed-chosen'),
          ),
          if (options == null)
            const Center(child: CircularProgressIndicator())
          else if (receipts.isEmpty)
            Padding(
              padding: const EdgeInsets.symmetric(vertical: 16),
              child: Text(l.finLandedNone),
            )
          else
            for (final lines in receipts.values) ..._receipt(l, lines),
        ],
      ),
    );
  }

  /// A receipt with a box for all its lines, and its lines below when there are more.
  List<Widget> _receipt(AppLocalizations l, List<ReceiptLineOption> lines) {
    final r = lines.first;
    final ids = [for (final o in lines) o.id];
    final on = ids.where(_chosen.contains).length;
    return [
      CheckboxListTile(
        key: ValueKey('landed-receipt-${r.goodsReceiptNumber}'),
        contentPadding: EdgeInsets.zero,
        controlAffinity: ListTileControlAffinity.leading,
        tristate: true,
        value: on == 0 ? false : (on == ids.length ? true : null),
        title: Text('${r.goodsReceiptNumber} · ${date(r.receivedDate)}'),
        subtitle: Text('${r.purchaseOrderNumber} · ${r.supplierName}'),
        onChanged: _busy ? null : (_) => _choose(ids, on < ids.length),
      ),
      for (final o in lines)
        CheckboxListTile(
          key: ValueKey('landed-line-${o.id}'),
          contentPadding: const EdgeInsets.only(left: 32),
          controlAffinity: ListTileControlAffinity.leading,
          dense: true,
          value: _chosen.contains(o.id),
          title: Text('${o.productCode} ${o.productName}'),
          subtitle: Text(
            [
              '${l.quantity} ${number(o.quantity)}',
              '${l.finLandedByValue} ${number(o.value)}',
              if (_basis == LandedCostBasis.weight)
                o.weightG == null
                    ? l.finLandedNoWeight
                    : '${l.finLandedByWeight} ${_kilos(o.weightG!)} kg',
              if (_isAmount(o.landedCosts))
                l.finLandedEarlier(number(o.landedCosts)),
            ].join(' · '),
          ),
          onChanged: _busy ? null : (v) => _choose([o.id], v ?? false),
        ),
    ];
  }

  static bool _isAmount(String v) => (double.tryParse(v) ?? 0) != 0;

  static String _kilos(String grams) =>
      number('${(double.tryParse(grams) ?? 0) / 1000}');
}

/// The name of a way to spread a cost.
String basisLabel(AppLocalizations l, LandedCostBasis basis) => switch (basis) {
  LandedCostBasis.quantity => l.finLandedByQuantity,
  LandedCostBasis.weight => l.finLandedByWeight,
  _ => l.finLandedByValue,
};

/// The share of each goods receipt line in a landed cost.
class LandedCostShares extends StatelessWidget {
  const LandedCostShares({super.key, required this.cost});
  final LandedCost cost;

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    String amount(String v) => money(v, currency: cost.currency);
    return SingleChildScrollView(
      scrollDirection: Axis.horizontal,
      child: DataTable(
        columns: [
          DataColumn(label: Text(l.product)),
          DataColumn(label: Text(l.quantity), numeric: true),
          DataColumn(label: Text(l.finLandedShare), numeric: true),
          DataColumn(label: Text(l.finLandedInStock), numeric: true),
          DataColumn(label: Text(l.finLandedIssued), numeric: true),
        ],
        rows: [
          for (final x in cost.lines)
            DataRow(
              cells: [
                DataCell(Text('${x.goodsReceiptNumber} · ${x.productCode}')),
                DataCell(Text(number(x.quantity))),
                DataCell(Text(amount(x.amount))),
                DataCell(Text(amount(x.inStock))),
                DataCell(Text(amount(x.priceDifference))),
              ],
            ),
        ],
      ),
    );
  }
}

/// The landed costs of an invoice; [onTakeBack] is null for who may not take them back.
class LandedCostsSection extends StatelessWidget {
  const LandedCostsSection({super.key, required this.costs, this.onTakeBack});
  final List<LandedCost> costs;
  final void Function(LandedCost)? onTakeBack;

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Text(l.finLandedCosts, style: Theme.of(context).textTheme.titleLarge),
        for (final c in costs)
          ExpansionTile(
            key: ValueKey('landed-cost-${c.id}'),
            tilePadding: EdgeInsets.zero,
            initiallyExpanded: c.cancelledAt == null,
            expandedCrossAxisAlignment: CrossAxisAlignment.start,
            title: Text(
              '${c.description} · ${money(c.amount, currency: c.currency)}',
              style: c.cancelledAt == null
                  ? null
                  : const TextStyle(decoration: TextDecoration.lineThrough),
            ),
            subtitle: Text(
              [
                '${l.finLandedBasis}: ${basisLabel(l, c.basis)}',
                '${c.createdByName}, ${date(c.createdAt.toLocal())}',
                if (c.cancelledAt != null)
                  l.finLandedTakenBack(date(c.cancelledAt!.toLocal())),
              ].join(' · '),
            ),
            children: [
              LandedCostShares(cost: c),
              if (c.cancelledAt == null && onTakeBack != null)
                Padding(
                  padding: const EdgeInsets.symmetric(vertical: 8),
                  child: OutlinedButton.icon(
                    key: ValueKey('landed-take-back-${c.id}'),
                    onPressed: () => onTakeBack!(c),
                    icon: const Icon(Icons.undo),
                    label: Text(l.finLandedTakeBack),
                  ),
                ),
            ],
          ),
      ],
    );
  }
}
