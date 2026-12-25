import 'package:decimal/decimal.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../app/api.dart';
import '../../l10n/l10n.dart';
import '../../shared/app_icons.dart';
import '../../shared/format.dart';
import '../tutorial/targets.dart';

/// Shows the dated price sets of [product] at a supplier: the list prices with their quantity
/// breaks and the set in effect. With [canWrite], new sets are added and planned ones corrected
/// or deleted. Returns true when something was stored.
Future<bool?> showSupplierPriceSetsDialog(
  BuildContext context, {
  required String supplierId,
  required SupplierProduct product,
  required bool canWrite,
}) => showDialog<bool>(
  context: context,
  builder: (_) => _PriceSetsDialog(
    supplierId: supplierId,
    product: product,
    canWrite: canWrite,
  ),
);

/// The breaks typed in the editor, checked: null with [problem] set when they cannot be stored.
/// Rows left entirely empty are ignored.
({List<PriceBreak>? breaks, PriceSetProblem? problem}) readPriceBreaks(
  List<(String, String)> rows,
) {
  final breaks = <PriceBreak>[];
  final seen = <Decimal>{};
  for (final (quantityText, priceText) in rows) {
    if (quantityText.trim().isEmpty && priceText.trim().isEmpty) continue;
    final quantity = parseDecimalInput(quantityText);
    final price = parseDecimalInput(priceText);
    if (quantity == null ||
        price == null ||
        Decimal.parse(quantity) <= Decimal.zero ||
        Decimal.parse(price) < Decimal.zero) {
      return (breaks: null, problem: PriceSetProblem.invalid);
    }
    if (!seen.add(Decimal.parse(quantity))) {
      return (breaks: null, problem: PriceSetProblem.duplicate);
    }
    breaks.add(PriceBreak(minQuantity: quantity, unitPrice: price));
  }
  if (breaks.isEmpty) return (breaks: null, problem: PriceSetProblem.invalid);
  return (breaks: breaks, problem: null);
}

enum PriceSetProblem { invalid, duplicate }

/// `2027-03-01`, as the API names a start date in a path.
String isoDay(DateTime d) =>
    '${d.year.toString().padLeft(4, '0')}-${d.month.toString().padLeft(2, '0')}-${d.day.toString().padLeft(2, '0')}';

class _PriceSetsDialog extends ConsumerStatefulWidget {
  const _PriceSetsDialog({
    required this.supplierId,
    required this.product,
    required this.canWrite,
  });
  final String supplierId;
  final SupplierProduct product;
  final bool canWrite;

  @override
  ConsumerState<_PriceSetsDialog> createState() => _PriceSetsDialogState();
}

class _Row {
  _Row([String quantity = '', String price = ''])
    : quantity = TextEditingController(text: quantity),
      price = TextEditingController(text: price);
  final TextEditingController quantity;
  final TextEditingController price;
  void dispose() {
    quantity.dispose();
    price.dispose();
  }
}

class _PriceSetsDialogState extends ConsumerState<_PriceSetsDialog> {
  List<PriceSet>? _sets;
  String? _error;
  bool _busy = false;
  bool _changed = false;

  // The editor; closed while [_rows] is null.
  List<_Row>? _rows;
  DateTime? _from;

  @override
  void initState() {
    super.initState();
    _load();
  }

  @override
  void dispose() {
    _closeEditor();
    super.dispose();
  }

  void _closeEditor() {
    for (final r in _rows ?? const <_Row>[]) {
      r.dispose();
    }
    _rows = null;
    _from = null;
  }

  Future<void> _run(Future<List<PriceSet>> Function() call) async {
    setState(() {
      _busy = true;
      _error = null;
    });
    try {
      final sets = await call();
      if (!mounted) return;
      setState(() {
        _sets = sets;
        _busy = false;
      });
    } catch (e) {
      if (!mounted) return;
      setState(() {
        _error = errorMessage(e);
        _busy = false;
      });
      rethrow;
    }
  }

  Future<void> _load() async {
    try {
      await _run(
        () => ref
            .read(apiProvider)
            .purchasing
            .listSupplierPrices(
              id: widget.supplierId,
              productId: widget.product.productId,
            ),
      );
    } catch (_) {
      // shown in the dialog
    }
  }

  void _open([PriceSet? set]) {
    setState(() {
      _closeEditor();
      _error = null;
      _from = set?.validFrom;
      _rows = set == null
          ? [_Row(editableDecimal(widget.product.moq))]
          : [
              for (final b in set.breaks)
                _Row(
                  editableDecimal(b.minQuantity),
                  editableDecimal(b.unitPrice),
                ),
            ];
    });
  }

  Future<void> _pickDate() async {
    final today = businessToday();
    final picked = await showDatePicker(
      context: context,
      initialDate: _from ?? today,
      firstDate: today,
      lastDate: DateTime(2100),
    );
    if (picked != null && mounted) {
      setState(
        () => _from = DateTime.utc(picked.year, picked.month, picked.day),
      );
    }
  }

  Future<void> _save() async {
    final l = context.l10n;
    final from = _from;
    final read = readPriceBreaks([
      for (final r in _rows!) (r.quantity.text, r.price.text),
    ]);
    final problem = from == null
        ? l.purchPickStartDate
        : switch (read.problem) {
            PriceSetProblem.invalid => l.purchBreakInvalid,
            PriceSetProblem.duplicate => l.purchBreakDuplicate,
            null => null,
          };
    if (problem != null) {
      setState(() => _error = problem);
      return;
    }
    try {
      await _run(
        () => ref
            .read(apiProvider)
            .purchasing
            .putSupplierPrices(
              id: widget.supplierId,
              productId: widget.product.productId,
              body: PriceSetInput(validFrom: from!, breaks: read.breaks!),
            ),
      );
      if (!mounted) return;
      setState(() {
        _changed = true;
        _closeEditor();
      });
    } catch (_) {
      // shown in the dialog
    }
  }

  Future<void> _delete(PriceSet set) async {
    final l = context.l10n;
    final ok = await showDialog<bool>(
      context: context,
      builder: (context) => AlertDialog(
        content: Text(l.purchDeletePriceSetConfirm(date(set.validFrom))),
        actions: [
          TextButton(
            onPressed: () => Navigator.pop(context, false),
            child: Text(l.cancel),
          ),
          FilledButton(
            key: const ValueKey('price-set-delete-confirm'),
            onPressed: () => Navigator.pop(context, true),
            child: Text(l.delete),
          ),
        ],
      ),
    );
    if (ok != true || !mounted) return;
    final api = ref.read(apiProvider).purchasing;
    try {
      await _run(() async {
        await api.deleteSupplierPrices(
          id: widget.supplierId,
          productId: widget.product.productId,
          validFrom: isoDay(set.validFrom),
        );
        return api.listSupplierPrices(
          id: widget.supplierId,
          productId: widget.product.productId,
        );
      });
      if (mounted) setState(() => _changed = true);
    } catch (_) {
      // shown in the dialog
    }
  }

  Widget _setCard(PriceSet set) {
    final l = context.l10n;
    final state = set.inEffect
        ? l.purchPriceInEffect
        : set.planned
        ? l.purchPricePlanned
        : l.purchPriceEarlier;
    return Card(
      key: ValueKey('price-set-${isoDay(set.validFrom)}'),
      child: Padding(
        padding: const EdgeInsets.all(12),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Row(
              children: [
                Expanded(
                  child: Text(
                    '${l.purchPriceSetFrom(date(set.validFrom))} · $state',
                    style: Theme.of(context).textTheme.titleSmall,
                  ),
                ),
                if (widget.canWrite && set.planned) ...[
                  IconButton(
                    key: ValueKey('price-set-edit-${isoDay(set.validFrom)}'),
                    tooltip: l.edit,
                    onPressed: _busy ? null : () => _open(set),
                    icon: const Icon(AppIcons.edit),
                  ),
                  IconButton(
                    key: ValueKey('price-set-delete-${isoDay(set.validFrom)}'),
                    tooltip: l.delete,
                    onPressed: _busy ? null : () => _delete(set),
                    icon: const Icon(AppIcons.delete),
                  ),
                ],
              ],
            ),
            for (final b in set.breaks)
              Padding(
                padding: const EdgeInsets.symmetric(vertical: 2),
                child: Row(
                  children: [
                    Expanded(
                      child: Text(
                        '${l.purchFromQuantity} ${number(b.minQuantity)}',
                      ),
                    ),
                    Text('${number(b.unitPrice)} ${widget.product.currency}'),
                  ],
                ),
              ),
          ],
        ),
      ),
    );
  }

  Widget _editor() {
    final l = context.l10n;
    final rows = _rows!;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        const Divider(height: 24),
        OutlinedButton.icon(
          key: const ValueKey('price-set-from'),
          onPressed: _busy ? null : _pickDate,
          icon: const Icon(AppIcons.editCalendar),
          label: Text(
            _from == null
                ? l.purchPricesStartOn
                : '${l.purchPricesStartOn} ${date(_from)}',
          ),
        ),
        for (var i = 0; i < rows.length; i++)
          Padding(
            padding: const EdgeInsets.only(top: 8),
            child: Row(
              children: [
                Expanded(
                  child: TextField(
                    key: ValueKey('price-set-quantity-$i'),
                    controller: rows[i].quantity,
                    enabled: !_busy,
                    keyboardType: const TextInputType.numberWithOptions(
                      decimal: true,
                    ),
                    decoration: InputDecoration(labelText: l.purchFromQuantity),
                  ),
                ),
                const SizedBox(width: 12),
                Expanded(
                  child: TextField(
                    key: ValueKey('price-set-price-$i'),
                    controller: rows[i].price,
                    enabled: !_busy,
                    keyboardType: const TextInputType.numberWithOptions(
                      decimal: true,
                    ),
                    decoration: InputDecoration(labelText: l.unitPrice),
                  ),
                ),
                IconButton(
                  tooltip: l.remove,
                  onPressed: _busy || rows.length == 1
                      ? null
                      : () => setState(() => rows.removeAt(i).dispose()),
                  icon: const Icon(AppIcons.delete),
                ),
              ],
            ),
          ),
        const SizedBox(height: 8),
        Wrap(
          spacing: 8,
          children: [
            TextButton.icon(
              key: const ValueKey('price-set-add-break'),
              onPressed: _busy ? null : () => setState(() => rows.add(_Row())),
              icon: const Icon(AppIcons.add),
              label: Text(l.purchAddBreak),
            ),
            TextButton(
              onPressed: _busy ? null : () => setState(_closeEditor),
              child: Text(l.cancel),
            ),
            TutorialTarget(
              id: 'price-set-save',
              child: FilledButton(
                key: const ValueKey('price-set-save'),
                onPressed: _busy ? null : _save,
                child: Text(l.save),
              ),
            ),
          ],
        ),
      ],
    );
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final sets = _sets;
    return AlertDialog(
      title: Text(l.purchPriceSetsTitle(widget.product.productCode)),
      content: SizedBox(
        width: 520,
        child: SingleChildScrollView(
          child: Column(
            mainAxisSize: MainAxisSize.min,
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              Text(
                l.purchPriceSetsHelp,
                style: Theme.of(context).textTheme.bodySmall,
              ),
              const SizedBox(height: 8),
              if (_busy) const LinearProgressIndicator(),
              if (sets != null && sets.isEmpty)
                Padding(
                  padding: const EdgeInsets.symmetric(vertical: 12),
                  child: Text(l.purchNoPriceSets),
                ),
              for (final set in sets ?? const <PriceSet>[]) _setCard(set),
              if (_rows != null) _editor(),
              if (_error != null)
                Padding(
                  padding: const EdgeInsets.only(top: 8),
                  child: Text(
                    _error!,
                    style: TextStyle(
                      color: Theme.of(context).colorScheme.error,
                    ),
                  ),
                ),
            ],
          ),
        ),
      ),
      actions: [
        if (widget.canWrite && _rows == null)
          TutorialTarget(
            id: 'price-set-new',
            child: TextButton.icon(
              key: const ValueKey('price-set-new'),
              onPressed: _busy || sets == null ? null : () => _open(),
              icon: const Icon(AppIcons.add),
              label: Text(l.purchNewPriceSet),
            ),
          ),
        TextButton(
          key: const ValueKey('price-sets-close'),
          onPressed: () => Navigator.pop(context, _changed),
          child: Text(l.close),
        ),
      ],
    );
  }
}
