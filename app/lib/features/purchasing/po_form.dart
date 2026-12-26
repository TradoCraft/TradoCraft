import 'dart:async';

import 'package:dio/dio.dart';
import 'package:material_ui/material_ui.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../app/api.dart';
import '../../l10n/l10n.dart';
import '../../shared/analytic_fields.dart';
import '../../shared/app_icons.dart';
import '../../shared/format.dart';
import '../../shared/search_picker.dart';
import 'goods_picker.dart';
import 'po_lines.dart';
import '../tutorial/targets.dart';

/// A date button, used for the expected delivery date. There is no clear action: the server keeps
/// the stored date when none is sent.
class PoDateField extends StatelessWidget {
  /// Shows [value] under [label]; [onChanged] gets the picked day.
  const PoDateField({
    super.key,
    required this.label,
    required this.value,
    required this.onChanged,
    this.enabled = true,
  });

  /// Field caption.
  final String label;

  /// The current date, if any.
  final DateTime? value;

  /// Called with the new date.
  final ValueChanged<DateTime?> onChanged;

  /// False while the order is being saved: a change then would be lost, as the request already
  /// holds the date it had.
  final bool enabled;

  @override
  Widget build(BuildContext context) {
    return Row(
      mainAxisSize: MainAxisSize.min,
      children: [
        OutlinedButton.icon(
          key: const ValueKey('po-expected-date'),
          icon: const Icon(AppIcons.calendarToday),
          label: Text(value == null ? label : '$label: ${date(value)}'),
          onPressed: !enabled
              ? null
              : () async {
                  final now = DateTime.now();
                  final first = DateTime(now.year - 1),
                      last = DateTime(now.year + 10);
                  final v = value;
                  final d = await showDatePicker(
                    context: context,
                    initialDate: v ?? now,
                    // A stored date outside the usual range stays pickable (an old draft).
                    firstDate: v != null && v.isBefore(first) ? v : first,
                    lastDate: v != null && v.isAfter(last) ? v : last,
                  );
                  if (d != null) onChanged(d);
                },
        ),
        if (value != null)
          IconButton(
            key: const ValueKey('po-expected-date-clear'),
            tooltip: context.l10n.clear,
            icon: const Icon(AppIcons.close),
            onPressed: enabled ? () => onChanged(null) : null,
          ),
      ],
    );
  }
}

/// Opens the "new purchase order" dialog; resolves to the created draft or null.
Future<PurchaseOrderDetail?> showNewPurchaseOrderDialog(BuildContext context) =>
    showDialog<PurchaseOrderDetail>(
      context: context,
      builder: (_) => const _NewPoDialog(),
    );

class _NewPoDialog extends ConsumerStatefulWidget {
  const _NewPoDialog();

  @override
  ConsumerState<_NewPoDialog> createState() => _NewPoDialogState();
}

class _NewPoDialogState extends ConsumerState<_NewPoDialog> {
  Supplier? _supplier;
  List<SupplierProduct> _entries = const [];
  bool _loadingGoods = false;
  bool _catalogError = false;
  bool _clearedNotice = false;
  final _selection = GoodsSelection();
  // The net price per product and quantity, as the supplier's quantity breaks give it today
  // (ADR 0112); null when the server has none.
  final _quotes = <(String, String), String?>{};
  Timer? _quoteTimer;
  DateTime? _expected;
  // True while [_expected] was derived from a lead time rather than picked by the user.
  bool _expectedAuto = false;
  // True once the user picked or cleared the date: lead times no longer fill it in.
  bool _expectedChosen = false;
  final _notes = TextEditingController();
  ChosenAnalytics _analytics = const {};

  // Products that are not on the supplier's price list, added through the line editor.
  final _extra = <PoLineDraft>[];
  String? _error;
  bool _busy = false;

  // Counts the changes of the supplier and the goods, so that saving notices one while it waits.
  int _changes = 0;

  @override
  void dispose() {
    _quoteTimer?.cancel();
    _notes.dispose();
    _selection.dispose();
    for (final d in _extra) {
      d.dispose();
    }
    super.dispose();
  }

  Map<String, SupplierProduct> get _prices => {
    for (final e in _entries) e.productId: e,
  };

  Future<void> _pickSupplier(Supplier s) async {
    _changes++;
    final changed = _supplier != null && _supplier!.id != s.id;
    final hadChoice =
        _selection.hasAny || _extra.any((d) => d.productId != null);
    if (changed) {
      // A different supplier has a different price list: start the selection over.
      _selection.clear();
      for (final d in _extra) {
        d.dispose();
      }
      _extra.clear();
      // Only a date derived from the old supplier's lead time is dropped.
      if (_expectedAuto) _expected = null;
    }
    setState(() {
      _supplier = s;
      _clearedNotice = changed && hadChoice;
    });
    await _loadGoods(s);
  }

  Future<void> _loadGoods(Supplier s) async {
    setState(() {
      _entries = const [];
      _quotes.clear();
      _loadingGoods = true;
      _catalogError = false;
    });
    try {
      final list = await ref
          .read(apiProvider)
          .purchasing
          .listSupplierProducts(id: s.id);
      if (mounted && _supplier?.id == s.id) {
        setState(() {
          _entries = list;
          _loadingGoods = false;
        });
      }
    } catch (_) {
      if (mounted && _supplier?.id == s.id) {
        setState(() {
          _loadingGoods = false;
          _catalogError = true;
        });
      }
    }
  }

  String? _quoted(SupplierProduct e) {
    final q = _selection.qty(e.productId).decimal;
    return q == null ? null : _quotes[(e.productId, q)];
  }

  /// Asks the price of every chosen quantity that is not known yet; resolves to what went wrong,
  /// or null when every price is known.
  Future<Object?> _quoteGoods() async {
    _quoteTimer?.cancel();
    final supplier = _supplier;
    if (supplier == null) return null;
    final problems = await Future.wait([
      for (final e in _entries)
        if (_selection.isChosen(e.productId))
          _quote(
            supplier.id,
            e.productId,
            _selection.qty(e.productId).decimal!,
          ),
    ]);
    return problems.nonNulls.firstOrNull;
  }

  Future<Object?> _quote(String supplierId, String productId, String q) async {
    if (_quotes.containsKey((productId, q))) return null;
    String? net;
    try {
      net =
          (await ref
                  .read(apiProvider)
                  .purchasing
                  .quoteSupplierPrice(
                    id: supplierId,
                    productId: productId,
                    quantity: q,
                  ))
              .net;
    } on DioException catch (e) {
      // 404: no price for this quantity. After any other failure the next change, or saving,
      // asks again.
      if (e.response?.statusCode != 404) return e;
    }
    if (mounted && _supplier?.id == supplierId) {
      setState(() => _quotes[(productId, q)] = net);
    }
    return null;
  }

  void _goodsChanged() {
    _changes++;
    _quoteTimer?.cancel();
    _quoteTimer = Timer(const Duration(milliseconds: 300), _quoteGoods);
    setState(() {
      _error = null;
      _clearedNotice = false;
      // The lead time of the chosen goods defaults the date, unless the user picked or cleared it.
      if (!_expectedChosen) {
        _expected = null;
        for (final e in _entries) {
          if (_selection.isChosen(e.productId) && e.leadTimeDays > 0) {
            _expected = DateTime.now().add(Duration(days: e.leadTimeDays));
            break;
          }
        }
        _expectedAuto = _expected != null;
      }
    });
  }

  String _summary(AppLocalizations l) {
    var count = 0;
    var total = 0.0;
    final currencies = <String>{};
    for (final e in _entries) {
      if (!_selection.isChosen(e.productId)) continue;
      count++;
      currencies.add(e.currency);
      final q = double.parse(_selection.qty(e.productId).decimal!);
      total +=
          q *
          (double.tryParse(_quoted(e) ?? e.netUnitPrice ?? e.unitPrice ?? '') ??
              0);
    }
    for (final d in _extra) {
      final q = double.tryParse(d.qty.decimal ?? '');
      final p = double.tryParse(d.price.decimal ?? '');
      if (d.productId == null || q == null) continue;
      count++;
      currencies.add(_supplier?.currency ?? 'EUR');
      total += q * (p ?? 0);
    }
    if (currencies.length > 1) {
      final names = currencies.toList()..sort();
      return l.purchGoodsMixedCurrencies(count, names.join(', '));
    }
    return l.purchGoodsSummary(
      count,
      money(
        total.toStringAsFixed(2),
        currency: currencies.isEmpty
            ? (_supplier?.currency ?? 'EUR')
            : currencies.first,
      ),
    );
  }

  Future<void> _save() async {
    final l = context.l10n;
    if (_supplier == null) {
      setState(() => _error = l.purchPickSupplier);
      return;
    }
    // Also the prices of quantities typed just now, or while the prices are asked.
    setState(() => _busy = true);
    int asked;
    Object? problem;
    do {
      asked = _changes;
      problem = await _quoteGoods();
      if (!mounted) return;
    } while (asked != _changes);
    setState(() => _busy = false);
    if (problem != null) {
      // Saving now would take the price of the minimum quantity.
      setState(() => _error = errorMessage(problem!));
      return;
    }
    final picked = selectedGoodsLines(_entries, _selection, priceOf: _quoted);
    final (lines, invalid) = buildPoLines(l, [...picked, ..._extra]);
    for (final d in picked) {
      d.dispose();
    }
    if (lines == null) {
      setState(() => _error = invalid);
      return;
    }
    setState(() {
      _busy = true;
      _error = null;
    });
    try {
      final po = await ref
          .read(apiProvider)
          .purchasing
          .createOrder(
            body: NewPurchaseOrderInput(
              supplierId: _supplier!.id,
              expectedDeliveryDate: _expected,
              notes: _notes.text.trim().isEmpty ? null : _notes.text.trim(),
              lines: lines,
              analytics: [..._analytics.values],
            ),
          );
      if (mounted) Navigator.pop(context, po);
    } catch (e) {
      if (mounted) {
        setState(() {
          _error = errorMessage(e);
          _busy = false;
        });
      }
    }
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    return AlertDialog(
      title: Text(l.purchNewOrder),
      content: SizedBox(
        width: 760,
        child: SingleChildScrollView(
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            mainAxisSize: MainAxisSize.min,
            children: [
              SearchPicker<Supplier>(
                key: const ValueKey('po-supplier'),
                label: l.purchSupplier,
                display: (s) => '${s.code} · ${s.name}',
                search: (q) async {
                  final all = await ref
                      .read(apiProvider)
                      .purchasing
                      .listSuppliers(activeOnly: true);
                  final n = q.toLowerCase();
                  return [
                    for (final s in all)
                      if ('${s.code} ${s.name}'.toLowerCase().contains(n)) s,
                  ];
                },
                onSelected: _pickSupplier,
              ),
              const SizedBox(height: 12),
              PoDateField(
                label: l.purchExpectedDate,
                value: _expected,
                enabled: !_busy,
                onChanged: (d) => setState(() {
                  _expected = d;
                  _expectedAuto = false;
                  _expectedChosen = true;
                }),
              ),
              const SizedBox(height: 12),
              TextField(
                key: const ValueKey('po-notes'),
                controller: _notes,
                decoration: InputDecoration(labelText: l.notes),
                maxLines: 2,
              ),
              const SizedBox(height: 12),
              AnalyticFields(
                value: _analytics,
                enabled: !_busy,
                onChanged: (v) => setState(() => _analytics = v),
              ),
              const SizedBox(height: 16),
              Text(
                l.purchLines,
                style: Theme.of(context).textTheme.titleMedium,
              ),
              const SizedBox(height: 8),
              if (_supplier == null)
                Text(
                  l.purchGoodsPickSupplier,
                  key: const ValueKey('po-goods-pick-supplier'),
                )
              else if (_loadingGoods)
                const Center(child: CircularProgressIndicator())
              else ...[
                if (_clearedNotice)
                  Padding(
                    padding: const EdgeInsets.only(bottom: 8),
                    child: Text(
                      l.purchGoodsCleared,
                      key: const ValueKey('po-goods-cleared'),
                    ),
                  ),
                if (_catalogError)
                  Padding(
                    padding: const EdgeInsets.only(bottom: 8),
                    child: Row(
                      children: [
                        Expanded(
                          child: Text(
                            l.purchGoodsLoadFailed,
                            key: const ValueKey('po-goods-load-error'),
                            style: TextStyle(
                              color: Theme.of(context).colorScheme.error,
                            ),
                          ),
                        ),
                        TextButton(
                          key: const ValueKey('po-goods-retry'),
                          onPressed: () => _loadGoods(_supplier!),
                          child: Text(l.retry),
                        ),
                      ],
                    ),
                  )
                else ...[
                  if (_entries.isNotEmpty) Text(l.purchGoodsHeader),
                  SupplierGoodsPicker(
                    key: ValueKey('po-goods-${_supplier!.id}'),
                    entries: _entries,
                    selection: _selection,
                    priceOf: _quoted,
                    onChanged: _goodsChanged,
                  ),
                ],
                const SizedBox(height: 8),
                Text(
                  l.purchGoodsOther,
                  style: Theme.of(context).textTheme.titleSmall,
                ),
                const SizedBox(height: 4),
                PoLinesEditor(
                  lines: _extra,
                  prices: _prices,
                  onChanged: () => setState(() => _error = null),
                ),
                const SizedBox(height: 8),
                Text(
                  _summary(l),
                  key: const ValueKey('po-goods-summary'),
                  style: Theme.of(context).textTheme.titleSmall,
                ),
              ],
              if (_error != null)
                Padding(
                  padding: const EdgeInsets.only(top: 8),
                  child: Text(
                    _error!,
                    key: const ValueKey('po-error'),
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
        TextButton(
          onPressed: _busy ? null : () => Navigator.pop(context),
          child: Text(l.cancel),
        ),
        TutorialTarget(
          id: 'po-form-save',
          child: FilledButton(
            key: const ValueKey('po-save'),
            onPressed: _busy ? null : _save,
            child: Text(l.save),
          ),
        ),
      ],
    );
  }
}
