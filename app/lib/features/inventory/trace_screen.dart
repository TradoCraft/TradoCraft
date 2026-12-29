import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';

import '../../app/api.dart';
import '../../app/workspace.dart' show TabScope;
import '../../l10n/l10n.dart';
import '../../shared/app_icons.dart';
import '../../shared/format.dart';
import '../tutorial/targets.dart';
import 'inventory_common.dart';
import 'recalls_page.dart' show mayRecall, startRecall;

/// Where the trace of a lot or serial unit is shown.
String traceLocation({required bool serial, required String id}) =>
    '/stock/${serial ? 'serials' : 'lots'}/$id/trace';

/// Where a lot or serial number came from, what it was used in, and which customers received it
/// (ADR 0161).
class TraceScreen extends ConsumerStatefulWidget {
  const TraceScreen({super.key, required this.id, required this.serial});
  final String id;

  /// A serial unit; otherwise a lot.
  final bool serial;

  @override
  ConsumerState<TraceScreen> createState() => _TraceScreenState();
}

class _TraceScreenState extends ConsumerState<TraceScreen> {
  StockTrace? _t;
  String? _error;

  @override
  void initState() {
    super.initState();
    _load();
  }

  Future<void> _load() async {
    final api = ref.read(apiProvider).inventory;
    if (_error != null) setState(() => _error = null);
    try {
      final t = widget.serial
          ? await api.traceSerialUnit(id: widget.id)
          : await api.traceLot(id: widget.id);
      if (!mounted) return;
      TabScope.reportTitle(
        context,
        '${context.l10n.traceTitle} ${t.item.number}',
      );
      setState(() => _t = t);
    } catch (e) {
      if (mounted) setState(() => _error = errorMessage(e));
    }
  }

  /// What an item is called: its product with the lot or serial number.
  String _name(StockTraceItem x) => [
    x.productCode,
    if (x.number.isNotEmpty)
      '${x.kind == 'lot' ? context.l10n.stockLot : context.l10n.serialNumber} ${x.number}',
  ].join(' · ');

  String _status(StockTraceItem x) => switch (x.kind) {
    'lot' => context.l10n.lotStatus(x.status),
    'serial' => context.l10n.serialStatus(x.status),
    _ => '',
  };

  /// How [x] is connected to what is a step closer to the start.
  String _link(StockTraceItem x, StockTraceLink k, StockTraceItem? near) {
    final l = context.l10n;
    final uses = _t!.uses.contains(x);
    final name = near == null ? '' : _name(near);
    final unit = uses ? near?.unit ?? '' : x.unit;
    return [
      uses ? l.traceMadeWith(name) : l.traceUsedFor(name),
      '${number(k.quantity)} $unit'.trim(),
      if (k.productionOrderNumber != null)
        '${l.tabProductionOrder} ${k.productionOrderNumber}',
      date(k.at),
      if (k.removedAt != null) l.traceRemoved(date(k.removedAt)),
    ].join(' · ');
  }

  Widget _event(StockTraceEvent e, String unit) {
    final l = context.l10n;
    final document = e.documentId == null
        ? null
        : switch (e.documentType) {
            'goods_receipt' => '/goods-receipts/${e.documentId}',
            'production_order' => '/production/${e.documentId}',
            'delivery_note' => '/delivery/${e.documentId}',
            'sales_order' => '/orders/${e.documentId}',
            'stock_count' => '/stock/counts/${e.documentId}',
            _ => null,
          };
    return ListTile(
      dense: true,
      leading: Icon(
        e.outgoing ? AppIcons.arrowUpward : AppIcons.arrowDownward,
        semanticLabel: e.outgoing ? l.traceOut : l.traceIn,
      ),
      title: Text(
        [
          l.stockReason(e.reason),
          ?e.documentNumber,
          ?e.supplierName,
          ?e.customerName,
        ].join(' · '),
      ),
      subtitle: Text(
        [
          '${number(e.quantity)} $unit',
          date(e.at),
          if (e.note.isNotEmpty) e.note,
        ].join(' · '),
      ),
      onTap: document == null ? null : () => context.push(document),
    );
  }

  Widget _item(StockTraceItem x, Map<String, StockTraceItem> byId) {
    final l = context.l10n;
    final untracked = x.kind == 'untracked';
    return Padding(
      // Deep trees stay readable on a phone.
      padding: EdgeInsets.only(left: (x.level - 1).clamp(0, 6) * 16.0),
      child: Card(
        key: ValueKey('trace-${x.id}'),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            ListTile(
              title: Text('${_name(x)} · ${x.productName}'),
              subtitle: Text(
                [
                  for (final k in x.links) _link(x, k, byId[k.itemId]),
                  if (untracked) l.traceUntracked,
                ].join('\n'),
              ),
              trailing: untracked
                  ? null
                  : Column(
                      mainAxisAlignment: MainAxisAlignment.center,
                      crossAxisAlignment: CrossAxisAlignment.end,
                      children: [
                        Text(_status(x)),
                        if (x.kind == 'lot')
                          Text(
                            '${l.stockOnHand}: ${number(x.onHand)} ${x.unit}',
                          ),
                        if (x.customerName != null)
                          ConstrainedBox(
                            constraints: const BoxConstraints(maxWidth: 140),
                            child: Text(
                              x.customerName!,
                              maxLines: 1,
                              overflow: TextOverflow.ellipsis,
                            ),
                          ),
                      ],
                    ),
              onTap: untracked
                  ? null
                  : () => context.push(
                      traceLocation(serial: x.kind == 'serial', id: x.id),
                    ),
            ),
            for (final e in x.events) _event(e, x.unit),
          ],
        ),
      ),
    );
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final theme = Theme.of(context);
    final t = _t;
    if (t == null) {
      return Scaffold(
        body: Center(
          child: _error == null
              ? const CircularProgressIndicator()
              : Column(
                  mainAxisSize: MainAxisSize.min,
                  children: [
                    Text(_error!),
                    TextButton(onPressed: _load, child: Text(l.retry)),
                  ],
                ),
        ),
      );
    }
    final byId = {
      for (final x in [t.item, ...t.sources, ...t.uses]) x.id: x,
    };
    final openEnds = t.uses.any((x) => x.kind == 'untracked');
    // Whoever reads this may call customers back: say it when the list may be too short.
    final warnings = [
      if (t.truncated) l.traceTruncated,
      if (openEnds) l.traceOpenEnds,
      if (t.issuesWithoutCustomer > 0)
        l.traceWithoutCustomer(t.issuesWithoutCustomer),
      if (t.hidden) l.traceHidden,
    ];
    return Scaffold(
      body: ListView(
        padding: const EdgeInsets.all(16),
        children: [
          Wrap(
            spacing: 12,
            crossAxisAlignment: WrapCrossAlignment.center,
            children: [
              IconButton(
                tooltip: MaterialLocalizations.of(context).backButtonTooltip,
                onPressed: () => context.canPop()
                    ? context.pop()
                    : context.go(
                        widget.serial
                            ? '/products/${t.item.productId}'
                            : '/stock/lots/${widget.id}',
                      ),
                icon: const Icon(AppIcons.arrowBack),
              ),
              Text(
                '${l.traceTitle}: ${_name(t.item)}',
                style: theme.textTheme.headlineSmall,
              ),
              Chip(
                label: Text(_status(t.item)),
                visualDensity: VisualDensity.compact,
              ),
            ],
          ),
          Text(t.item.productName),
          for (final w in warnings)
            Padding(
              padding: const EdgeInsets.only(top: 8),
              child: Text(w, style: TextStyle(color: theme.colorScheme.error)),
            ),
          if (mayRecall(ref))
            Align(
              alignment: AlignmentDirectional.centerStart,
              child: Padding(
                padding: const EdgeInsets.only(top: 8),
                child: TutorialTarget(
                  id: 'trace-recall',
                  child: OutlinedButton.icon(
                    key: const ValueKey('trace-recall'),
                    icon: const Icon(AppIcons.undo),
                    label: Text(l.recallStart),
                    onPressed: () => startRecall(
                      context,
                      ref,
                      serial: widget.serial,
                      id: widget.id,
                    ),
                  ),
                ),
              ),
            ),
          SectionTitle(l.traceCustomers),
          if (t.customers.isEmpty && warnings.isEmpty) Text(l.traceNoCustomers),
          for (final c in t.customers)
            ListTile(
              dense: true,
              leading: const Icon(AppIcons.person),
              title: Text(c.name),
              onTap: () => context.push('/customers/${c.id}'),
            ),
          SectionTitle(l.traceInAndOut),
          if (t.item.events.isEmpty) Text(l.traceNoMoves),
          for (final e in t.item.events) _event(e, t.item.unit),
          SectionTitle(l.traceMadeOf),
          if (t.sources.isEmpty) Text(l.traceNoSources),
          for (final x in t.sources) _item(x, byId),
          SectionTitle(l.traceUsedIn),
          if (t.uses.isEmpty) Text(l.traceNoUses),
          for (final x in t.uses) _item(x, byId),
        ],
      ),
    );
  }
}
