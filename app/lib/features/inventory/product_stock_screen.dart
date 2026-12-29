import 'package:dio/dio.dart';
import 'package:material_ui/material_ui.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';

import '../../app/api.dart';
import '../../app/workspace.dart';
import '../../l10n/l10n.dart';
import '../../shared/actions.dart';
import '../../shared/scan/label_printing.dart';
import '../../shared/format.dart';
import '../../shared/photos.dart' show newClientId;
import '../products/product_screen.dart' show productProvider;
import 'inventory_common.dart';
import 'move_dialogs.dart';
import 'product_cost_section.dart';
import '../../shared/app_icons.dart';

const _pageSize = 30;

/// Stock of one product: totals, stock per location and lot, reservations and the movement
/// history, with receive/issue/transfer/adjust.
class ProductStockScreen extends ConsumerStatefulWidget {
  const ProductStockScreen({super.key, required this.id});
  final String id;

  @override
  ConsumerState<ProductStockScreen> createState() => _ProductStockScreenState();
}

class _ProductStockScreenState extends ConsumerState<ProductStockScreen> {
  ProductStock? _totals;
  List<StockRow> _rows = [];
  List<ReservationRow> _reservations = [];
  final List<StockMove> _moves = [];
  int _moveTotal = 0;
  bool _loadingMore = false;
  String? _moreError;
  String? _error;
  bool _loading = true;
  bool _changed = false;

  /// Counts the loads: the cost price is read again with each, and an answer to an earlier one is
  /// dropped.
  int _loads = 0;

  TradocraftApi get _api => ref.read(apiProvider);

  @override
  void initState() {
    super.initState();
    _load();
  }

  bool _wasActive = true;

  /// An invoice or a receipt in another tab may have changed the stock or its cost.
  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    final active = TabScope.activeOf(context);
    if (active && !_wasActive) {
      WidgetsBinding.instance.addPostFrameCallback((_) {
        if (mounted) _load();
      });
    }
    _wasActive = active;
  }

  Future<void> _load() async {
    setState(() {
      _loading = true;
      _error = null;
      _loads++;
    });
    final load = _loads;
    try {
      final totals = await _api.inventory.listProductStock(
        productId: widget.id,
        limit: 1,
      );
      final rows = await _allStockRows();
      final reservations = await _allReservations();
      final moves = await _api.inventory.listMoves(
        productId: widget.id,
        limit: _pageSize,
      );
      if (!mounted || load != _loads) return;
      setState(() {
        _totals = totals.items.firstOrNull;
        _rows = rows;
        _reservations = reservations;
        _moves
          ..clear()
          ..addAll(moves.items);
        _moveTotal = moves.total;
      });
    } catch (e) {
      if (mounted && load == _loads) {
        setState(() => _error = errorMessage(e));
      }
    } finally {
      if (mounted && load == _loads) setState(() => _loading = false);
    }
  }

  /// Every stock row of the product: the totals above include all of them, so the list must too.
  Future<List<StockRow>> _allStockRows() async {
    const size = 200;
    final rows = <StockRow>[];
    while (true) {
      final page = await _api.inventory.listStock(
        productId: widget.id,
        limit: size,
        offset: rows.length,
      );
      rows.addAll(page.items);
      if (page.items.isEmpty || rows.length >= page.total) return rows;
    }
  }

  /// Every active reservation of the product, page by page (a short page is the last one).
  Future<List<ReservationRow>> _allReservations() async {
    const size = 200;
    final all = <ReservationRow>[];
    while (true) {
      final page = await _api.inventory.listReservations(
        productId: widget.id,
        limit: size,
        offset: all.length,
      );
      all.addAll(page);
      if (page.length < size) return all;
    }
  }

  Future<void> _moreMoves() async {
    // A second tap while a page is on its way would ask for the same offset and list it twice.
    // Neither would one follow a list that is being read again.
    if (_loadingMore || _loading) return;
    final load = _loads;
    setState(() {
      _loadingMore = true;
      _moreError = null;
    });
    try {
      final page = await _api.inventory.listMoves(
        productId: widget.id,
        limit: _pageSize,
        offset: _moves.length,
      );
      // The list was read again in the meantime: this page does not follow it any more.
      if (mounted && load == _loads) {
        setState(() => _moves.addAll(page.items));
      }
    } catch (e) {
      if (mounted && load == _loads) {
        setState(() => _moreError = errorMessage(e));
      }
    } finally {
      if (mounted) setState(() => _loadingMore = false);
    }
  }

  Future<void> _after(Future<bool?> action) async {
    if (await action == true) {
      _changed = true;
      ref.invalidate(productProvider(widget.id));
      await _load();
    }
  }

  Future<void> _reverse(StockMove m) async {
    final note = await askText(
      context,
      title: context.l10n.stockReverseTitle,
      label: context.l10n.stockNote,
    );
    if (note == null || !mounted) return;
    // The id is chosen once, so that sending the same reversal again is a retry, not a second one.
    final id = newClientId();
    Future<bool> send({required bool force}) => runAction(
      context,
      () => _api.inventory.reverse(
        id: m.id,
        body: ReverseInput(id: id, note: note, force: force),
      ),
    );
    try {
      await _api.inventory.reverse(
        id: m.id,
        body: ReverseInput(id: id, note: note),
      );
    } catch (e) {
      if (!mounted) return;
      final blocked = e is DioException && e.response?.statusCode == 409;
      if (!blocked) {
        await runAction(context, () => throw e);
        return;
      }
      // Stock that is reserved for orders: an administrator can still force the reversal.
      final force = await showDialog<bool>(
        context: context,
        builder: (c) => AlertDialog(
          title: Text(context.l10n.stockReverseTitle),
          content: Text(errorMessage(e)),
          actions: [
            TextButton(
              onPressed: () => Navigator.pop(c, false),
              child: Text(context.l10n.cancel),
            ),
            FilledButton(
              key: const ValueKey('reverse-anyway'),
              onPressed: () => Navigator.pop(c, true),
              child: Text(context.l10n.stockReverseAnyway),
            ),
          ],
        ),
      );
      if (force != true || !mounted || !await send(force: true)) return;
    }
    _changed = true;
    await _load();
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final theme = Theme.of(context);
    final product = ref.watch(productProvider(widget.id)).value;
    final canWrite = hasPermission(ref, 'inventory.write');
    final canAdmin = hasPermission(ref, 'inventory.admin');
    final t = _totals;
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
                    ? context.pop(_changed)
                    : context.go('/stock'),
                icon: const Icon(AppIcons.arrowBack),
              ),
              Text(
                product == null ? '…' : '${product.code} · ${product.name}',
                style: theme.textTheme.headlineSmall,
              ),
              if (product != null)
                OutlinedButton.icon(
                  icon: const Icon(AppIcons.openInNew),
                  label: Text(l.product),
                  onPressed: () => context.push('/products/${product.id}'),
                ),
              if (_loading)
                const SizedBox(
                  width: 20,
                  height: 20,
                  child: CircularProgressIndicator(strokeWidth: 2),
                ),
            ],
          ),
          if (_error != null)
            Padding(
              padding: const EdgeInsets.only(top: 8),
              child: Text(
                _error!,
                style: TextStyle(color: theme.colorScheme.error),
              ),
            ),
          if (product != null)
            Padding(
              padding: const EdgeInsets.only(top: 12),
              child: Wrap(
                spacing: 8,
                runSpacing: 8,
                children: [
                  if (canWrite) ...[
                    FilledButton.icon(
                      icon: const Icon(AppIcons.moveToInbox),
                      label: Text(l.stockReceive),
                      onPressed: () => _after(
                        showMoveDialog(
                          context,
                          MoveKind.receive,
                          product: product,
                        ),
                      ),
                    ),
                    OutlinedButton.icon(
                      icon: const Icon(AppIcons.outbox),
                      label: Text(l.stockIssue),
                      onPressed: () => _after(
                        showMoveDialog(
                          context,
                          MoveKind.issue,
                          product: product,
                        ),
                      ),
                    ),
                    OutlinedButton.icon(
                      icon: const Icon(AppIcons.swapHoriz),
                      label: Text(l.stockTransfer),
                      onPressed: () => _after(
                        showMoveDialog(
                          context,
                          MoveKind.transfer,
                          product: product,
                        ),
                      ),
                    ),
                  ],
                  // Printing labels reads the product only.
                  OutlinedButton.icon(
                    icon: const Icon(AppIcons.printLabels),
                    label: Text(l.labelsPrint),
                    onPressed: () => printLabels(context, ref, [
                      (kind: 'product', id: product.id, copies: 1),
                    ], fileName: '${product.code}-label.pdf'),
                  ),
                  if (canWrite && canAdmin && product.tracking != 'serial')
                    OutlinedButton.icon(
                      icon: const Icon(AppIcons.tune),
                      label: Text(l.stockAdjust),
                      onPressed: () =>
                          _after(showAdjustDialog(context, product: product)),
                    ),
                ],
              ),
            ),
          const SizedBox(height: 12),
          if (t != null)
            Wrap(
              children: [
                InfoItem(l.stockOnHand, '${number(t.onHand)} ${t.unit}'),
                InfoItem(l.stockReserved, number(t.reserved)),
                InfoItem(l.stockAvailable, number(t.available)),
                InfoItem(l.stockInVans, number(t.inVans)),
                InfoItem(l.transferInTransit, number(t.inTransit)),
                InfoItem(l.stockReorderMin, number(t.reorderMin)),
                InfoItem(l.stockReorderMax, number(t.reorderMax)),
                InfoItem(l.stockLeadTime, t.leadTimeDays?.toString() ?? ''),
                InfoItem(l.stockBarcode, t.barcodes.join(', ')),
                if (product?.standardCost != null)
                  InfoItem(l.stockStandardCost, money(product!.standardCost)),
              ],
            ),
          if (hasPermission(ref, 'inventory.cost'))
            ProductCostSection(
              // What appears above it moves it down the list.
              key: const ValueKey('product-cost'),
              product: widget.id,
              version: _loads,
              onReturn: _load,
            ),
          SectionTitle(l.stockLocations),
          if (_rows.isEmpty && !_loading) Text(l.stockNothingInStock),
          for (final r in _rows)
            ListTile(
              dense: true,
              leading: const Icon(AppIcons.place),
              title: Text(
                r.lotNumber == null
                    ? r.location
                    : '${r.location} · ${l.stockLot} ${r.lotNumber}',
              ),
              subtitle: Text(
                '${l.stockReserved}: ${number(r.reserved)} · '
                '${l.stockAvailable}: ${number(r.available)}'
                '${r.expiryDate == null ? '' : ' · ${l.stockExpiry}: ${date(r.expiryDate)}'}'
                '${lotNote(l, r.lotStatus)}',
              ),
              onTap: r.lotId == null
                  ? null
                  : () async {
                      await context.push('/stock/lots/${r.lotId}');
                      if (mounted) _load();
                    },
              trailing: Text('${number(r.onHand)} ${r.unit}'),
            ),
          if (_reservations.isNotEmpty) ...[
            SectionTitle(l.stockReservations),
            for (final r in _reservations)
              ListTile(
                dense: true,
                leading: const Icon(AppIcons.bookmark),
                title: Text(
                  r.orderNumber == null
                      ? '${r.referenceType} ${r.referenceId.substring(0, 8)}'
                      : '${r.orderNumber} · ${r.customerName ?? ''}',
                ),
                subtitle: Text(
                  '${l.stockLocation}: ${r.location}'
                  '${r.lotNumber == null ? '' : ' · ${l.stockLot}: ${r.lotNumber}'}',
                ),
                trailing: Text(number(r.quantity)),
                onTap: r.orderId == null
                    ? null
                    : () => context.push('/orders/${r.orderId}'),
              ),
          ],
          SectionTitle(l.stockMoves),
          if (_moves.isEmpty && !_loading) Text(l.stockNoMoves),
          for (final m in _moves)
            ListTile(
              dense: true,
              leading: Icon(
                m.kind == 'receipt'
                    ? AppIcons.moveToInbox
                    : m.kind == 'issue'
                    ? AppIcons.outbox
                    : m.kind == 'transfer'
                    ? AppIcons.swapHoriz
                    : AppIcons.tune,
              ),
              title: Text(
                '${l.stockReason(m.reason)} · ${number(m.quantity)} ${m.unit}'
                '${m.reversedBy != null ? ' · ${l.stockReversed}' : ''}',
                style: m.reversedBy != null
                    ? const TextStyle(decoration: TextDecoration.lineThrough)
                    : null,
              ),
              subtitle: Text(
                '${m.fromLocation} → ${m.toLocation}'
                '${m.lotNumber == null ? '' : ' · ${l.stockLot} ${m.lotNumber}'}'
                '${m.serialNumber == null ? '' : ' · ${m.serialNumber}'}'
                ' · ${date(m.occurredAt)} · ${m.createdByName}'
                '${m.note.isEmpty ? '' : '\n${m.note}'}',
              ),
              isThreeLine: m.note.isNotEmpty,
              trailing: canAdmin && m.reversedBy == null && m.reversedOf == null
                  ? IconButton(
                      tooltip: l.stockReverse,
                      icon: const Icon(AppIcons.undo),
                      onPressed: () => _reverse(m),
                    )
                  : null,
            ),
          if (_moreError != null)
            Padding(
              padding: const EdgeInsets.only(top: 8),
              child: Text(
                _moreError!,
                style: TextStyle(color: Theme.of(context).colorScheme.error),
              ),
            ),
          if (_moves.length < _moveTotal)
            Center(
              child: TextButton(
                onPressed: _loadingMore || _loading ? null : _moreMoves,
                child: Text(_moreError == null ? l.loadMore : l.retry),
              ),
            ),
        ],
      ),
    );
  }
}
