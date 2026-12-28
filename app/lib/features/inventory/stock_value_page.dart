import 'dart:typed_data';

import 'package:decimal/decimal.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';

import '../../app/api.dart';
import '../../app/workspace.dart';
import '../../framework/data/repository.dart';
import '../../l10n/l10n.dart';
import '../../shared/actions.dart';
import '../../shared/app_icons.dart';
import '../../shared/entity_list.dart';
import '../../shared/file_export.dart';
import '../../shared/format.dart';

Decimal _d(String? v) => Decimal.tryParse(v ?? '') ?? Decimal.zero;

/// In stock without a cost: its value is missing in the total. A small value can round to nothing
/// while the average does not.
bool _noCost(ValuationLine l) =>
    _d(l.quantity) > Decimal.zero &&
    _d(l.value) == Decimal.zero &&
    _d(l.averageCost) == Decimal.zero;

/// What the goods in stock cost, per product and in total, now or at the end of a day. Needs
/// `inventory.cost`.
class StockValuePage extends ConsumerStatefulWidget {
  const StockValuePage({super.key});

  @override
  ConsumerState<StockValuePage> createState() => _StockValuePageState();
}

class _StockValuePageState extends ConsumerState<StockValuePage> {
  final _list = GlobalKey<EntityListState<ValuationLine>>();

  /// Null: now.
  DateTime? _day;

  /// The server sends every product at once; searching, sorting and paging happen here.
  Future<StockValuation>? _data;
  StockValuation? _shown;

  /// Another day is being read.
  bool _busy = false;

  void _reload() {
    _data = null;
    _list.currentState?.reload();
  }

  Future<StockValuation> _read() async {
    final request = _data ??= ref
        .read(apiProvider)
        .inventory
        .valuation(date: _day);
    try {
      final v = await request;
      if (mounted && identical(request, _data) && !identical(_shown, v)) {
        setState(() => _shown = v);
      }
      return v;
    } catch (_) {
      // Trying again asks the server again.
      if (identical(request, _data)) _data = null;
      rethrow;
    }
  }

  Future<(List<ValuationLine>, int)> _page(ListQuery q) async {
    final all = await _read();
    final search = (q.search ?? '').trim().toLowerCase();
    final lines = [
      for (final l in all.lines)
        if (search.isEmpty ||
            '${l.productCode} ${l.productName}'.toLowerCase().contains(search))
          l,
    ];
    final sort = (q.sort ?? '-value').split(',');
    lines.sort((a, b) {
      for (final s in sort) {
        final down = s.startsWith('-');
        final order = switch (down ? s.substring(1) : s) {
          'name' => a.productName.toLowerCase().compareTo(
            b.productName.toLowerCase(),
          ),
          'quantity' => _d(a.quantity).compareTo(_d(b.quantity)),
          'average' => _d(a.averageCost).compareTo(_d(b.averageCost)),
          'value' => _d(a.value).compareTo(_d(b.value)),
          _ => a.productCode.compareTo(b.productCode),
        };
        if (order != 0) return down ? -order : order;
      }
      return a.productCode.compareTo(b.productCode);
    });
    return (lines.skip(q.offset).take(q.limit).toList(), lines.length);
  }

  Future<void> _pickDay() async {
    final today = businessToday();
    final last = DateTime(today.year, today.month, today.day);
    final picked = await showDatePicker(
      context: context,
      initialDate: _day ?? last,
      firstDate: DateTime(2000),
      lastDate: last,
    );
    if (picked == null || !mounted) return;
    final day = picked == last ? null : picked;
    // The day, the total and the products change together, or not at all when reading fails.
    setState(() => _busy = true);
    await runAction(context, () async {
      final v = await ref.read(apiProvider).inventory.valuation(date: day);
      if (!mounted) return;
      setState(() {
        _day = day;
        _shown = v;
      });
      _data = Future.value(v);
      await _list.currentState?.reload();
    });
    if (mounted) setState(() => _busy = false);
  }

  /// Every product on the shown day, whatever is searched for: the total is of all of them.
  /// Today is asked for by its date too, so that the name of the file and what is in it are of the
  /// same day when the day ends in between.
  Future<void> _download(String format) async {
    final day = (_day ?? businessToday()).toIso8601String().substring(0, 10);
    final language = Localizations.localeOf(context).languageCode;
    setState(() => _busy = true);
    await runAction(context, () async {
      final bytes = await downloadBytes(
        ref.read(dioProvider),
        '/api/v1/inventory/valuation/file',
        queryParameters: {'format': format, 'language': language, 'date': day},
      );
      if (!mounted) return;
      await saveExport(
        context,
        ref,
        'stock-value-$day.$format',
        Uint8List.fromList(bytes),
      );
    });
    if (mounted) setState(() => _busy = false);
  }

  @override
  Widget build(BuildContext context) {
    // A product opens in a tab of its own, where its stock can change.
    ref.listen(workspaceProvider.select((w) => w.active), (_, active) {
      if (active == null) _reload();
    });
    final l = context.l10n;
    final error = TextStyle(color: Theme.of(context).colorScheme.error);
    final shown = _shown;
    final currency = shown?.currency ?? 'EUR';
    final without = shown?.lines.where(_noCost).length ?? 0;
    return Scaffold(
      body: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Padding(
            padding: const EdgeInsets.fromLTRB(16, 16, 16, 0),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Wrap(
                  spacing: 12,
                  runSpacing: 8,
                  crossAxisAlignment: WrapCrossAlignment.center,
                  children: [
                    IconButton(
                      tooltip: MaterialLocalizations.of(context)
                          .backButtonTooltip,
                      onPressed: () => context.canPop()
                          ? context.pop()
                          : context.go('/stock'),
                      icon: const Icon(AppIcons.arrowBack),
                    ),
                    OutlinedButton.icon(
                      key: const ValueKey('stock-value-day'),
                      icon: const Icon(AppIcons.event, size: 18),
                      label: Text(
                        l.stockValueOn(date(_day ?? businessToday())),
                      ),
                      onPressed: _busy ? null : _pickDay,
                    ),
                    InfoItem(
                      l.stockValueTotal,
                      shown == null
                          ? '…'
                          : money(shown.totalValue, currency: currency),
                      key: const ValueKey('stock-value-total'),
                    ),
                    for (final (format, name) in const [
                      ('pdf', 'PDF'),
                      ('xlsx', 'Excel'),
                      ('csv', 'CSV'),
                    ])
                      OutlinedButton.icon(
                        key: ValueKey('stock-value-file-$format'),
                        icon: const Icon(Icons.download, size: 18),
                        label: Text(name),
                        onPressed: _busy || shown == null
                            ? null
                            : () => _download(format),
                      ),
                  ],
                ),
                Text(l.stockValueHint),
                if (without > 0)
                  Text(
                    l.stockValueNoCost(without),
                    key: const ValueKey('stock-value-no-cost'),
                    style: error,
                  ),
              ],
            ),
          ),
          Expanded(
            child: EntityList<ValuationLine>(
              key: _list,
              title: l.stockValueTitle,
              emptyText: l.stockValueNone,
              loadQuery: _page,
              columns: [
                EntityColumn(l.code, (p) => p.productCode, sortKey: 'code'),
                EntityColumn(
                  l.name,
                  (p) => p.productName,
                  flex: 3,
                  sortKey: 'name',
                ),
                EntityColumn(
                  l.quantity,
                  (p) => '${number(p.quantity)} ${p.unit}',
                  numeric: true,
                  sortKey: 'quantity',
                ),
                EntityColumn(
                  l.stockAverageCost,
                  (p) => _noCost(p)
                      ? l.stockNoCost
                      : unitCost(p.averageCost, currency: currency),
                  numeric: true,
                  sortKey: 'average',
                  cell: (context, p) => _noCost(p)
                      ? Text(l.stockNoCost, style: error)
                      : Text(unitCost(p.averageCost, currency: currency)),
                ),
                EntityColumn(
                  l.stockValueTitle,
                  (p) => money(p.value, currency: currency),
                  numeric: true,
                  sortKey: 'value',
                ),
              ],
              locationOf: (p) => '/stock/products/${p.productId}',
              onOpen: (p) =>
                  context.push<bool>('/stock/products/${p.productId}'),
            ),
          ),
        ],
      ),
    );
  }
}
