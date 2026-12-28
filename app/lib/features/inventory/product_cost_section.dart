import 'dart:math' as math;

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';

import '../../app/api.dart';
import '../../l10n/l10n.dart';
import '../../shared/actions.dart';
import '../../shared/format.dart';
import 'inventory_common.dart';

/// The average cost and stock value of a product, and what changed them: goods that came in,
/// reversals, invoice prices and landed costs. Needs `inventory.cost`.
class ProductCostSection extends ConsumerStatefulWidget {
  const ProductCostSection({
    super.key,
    required this.product,
    required this.version,
    this.onReturn,
  });

  final String product;

  /// Another number reads everything again.
  final int version;

  /// Called when the user is back from the document of a change, which may be another one now.
  final VoidCallback? onReturn;

  @override
  ConsumerState<ProductCostSection> createState() => _ProductCostSectionState();
}

class _ProductCostSectionState extends ConsumerState<ProductCostSection> {
  /// Few at first: the locations and movements of the product are below this list.
  static const _first = 5;
  static const _more = 50;

  /// The most the server gives at once.
  static const _most = 200;

  ProductCost? _cost;
  List<CostChange> _changes = [];
  bool _busy = false;
  String? _error;

  /// Whether the last read was for older changes; trying again repeats that read.
  bool _older = false;

  /// Counts the reads, so that an answer to an earlier one is dropped.
  int _read = 0;

  @override
  void initState() {
    super.initState();
    _load();
  }

  @override
  void didUpdateWidget(ProductCostSection old) {
    super.didUpdateWidget(old);
    if (old.product != widget.product) {
      _cost = null;
      _changes = [];
    }
    if (old.version != widget.version || old.product != widget.product) _load();
  }

  Future<ProductCost> _page(int offset, int limit) => ref
      .read(apiProvider)
      .inventory
      .productCost(
        id: widget.product,
        limit: math.min(limit, _most),
        offset: offset,
      );

  /// The newest [count] changes, as they are at one moment. Null when goods are booked during
  /// every try, or when [read] is no longer the last one.
  Future<(ProductCost, List<CostChange>)?> _newest(int count, int read) async {
    bool last() => mounted && read == _read;
    for (var tries = 0; tries < 3 && last(); tries++) {
      final cost = await _page(0, count);
      final changes = [...cost.items];
      var same = true;
      for (
        var at = _most;
        same && last() && at < math.min(count, cost.total);
        at += _most
      ) {
        final next = await _page(at, count - at);
        same = next.total == cost.total;
        changes.addAll(next.items);
      }
      if (same && last()) return (cost, changes);
    }
    return null;
  }

  Future<void> _load({bool more = false}) async {
    final read = ++_read;
    _older = more;
    setState(() {
      _busy = true;
      _error = null;
    });
    try {
      final shown = _changes.length;
      var cost = more ? await _page(shown, _more) : null;
      final known = {for (final c in _changes) c.seq};
      var changes = [
        ..._changes,
        ...?cost?.items.where((c) => !known.contains(c.seq)),
      ];
      // Something booked in the meantime moves the pages: read from the newest again, as far as
      // was shown.
      if (cost == null || cost.total != _cost?.total) {
        final newest = await _newest(
          math.max(_first, shown) + (more ? _more : 0),
          read,
        );
        if (!mounted || read != _read) return;
        if (newest == null) {
          setState(() => _error = context.l10n.stockCostKeepsChanging);
          return;
        }
        (cost, changes) = newest;
      }
      if (!mounted || read != _read) return;
      setState(() {
        _cost = cost;
        _changes = changes;
      });
    } catch (e) {
      if (mounted && read == _read) setState(() => _error = errorMessage(e));
    } finally {
      if (mounted && read == _read) setState(() => _busy = false);
    }
  }

  String _average(AppLocalizations l, CostChange c, String currency) {
    String cost(String? v) => unitCost(v, currency: currency);
    final before = c.averageBefore;
    final after = c.averageAfter;
    if (after == null) return l.stockCostNothingLeft;
    if (before == null) return l.stockCostFirst(cost(after));
    return before == after
        ? l.stockCostSame(cost(after))
        : l.stockCostChanged(cost(before), cost(after));
  }

  /// Where the document of [c] opens; null when it has none.
  String? _document(CostChange c) => switch (c.documentType) {
    'purchase_order' => '/purchase-orders/${c.documentId}',
    'supplier_invoice' => '/supplier-invoices/${c.documentId}',
    _ => null,
  };

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final cost = _cost;
    final currency = cost?.currency ?? 'EUR';
    bool zero(String v) => num.tryParse(v) == 0;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        SectionTitle(l.stockCostTitle),
        if (cost != null)
          Wrap(
            children: [
              InfoItem(
                l.stockAverageCost,
                unitCost(cost.averageCost, currency: currency),
                key: const ValueKey('product-average-cost'),
              ),
              InfoItem(
                l.stockValueTitle,
                money(cost.value, currency: currency),
                key: const ValueKey('product-stock-value'),
              ),
            ],
          ),
        if (cost != null && _changes.isEmpty) Text(l.stockCostNoChanges),
        for (final c in _changes)
          ListTile(
            key: ValueKey('cost-change-${c.seq}'),
            dense: true,
            title: Text(
              [
                l.stockCostReason(c.reason),
                ?c.documentNumber,
                if (!zero(c.quantity))
                  '${c.quantity.startsWith('-') ? '' : '+'}${number(c.quantity)}',
              ].join(' · '),
            ),
            subtitle: Text(
              [
                _average(l, c, currency),
                if (!zero(c.priceDifference))
                  l.stockCostDifference(
                    money(c.priceDifference, currency: currency),
                  ),
                [
                  date(c.occurredAt),
                  ?c.createdByName,
                  if (c.note.isNotEmpty) c.note,
                ].join(' · '),
              ].join('\n'),
            ),
            isThreeLine: !zero(c.priceDifference),
            trailing: Text(
              '${c.amount.startsWith('-') ? '' : '+'}'
              '${money(c.amount, currency: currency)}',
            ),
            onTap: switch (_document(c)) {
              final at? => () async {
                await context.push(at);
                if (mounted) widget.onReturn?.call();
              },
              null => null,
            },
          ),
        if (_error != null)
          Text(
            _error!,
            style: TextStyle(color: Theme.of(context).colorScheme.error),
          ),
        if (_error != null || (cost != null && _changes.length < cost.total))
          TextButton(
            key: const ValueKey('cost-changes-more'),
            onPressed: _busy
                ? null
                : () => _load(more: _error == null || _older),
            child: Text(_error == null ? l.loadMore : l.retry),
          ),
      ],
    );
  }
}
