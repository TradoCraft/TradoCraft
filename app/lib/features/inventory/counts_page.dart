import 'dart:async';

import 'package:decimal/decimal.dart';
import 'package:material_ui/material_ui.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';

import '../../app/api.dart';
import '../../l10n/l10n.dart';
import '../../shared/actions.dart';
import '../../shared/decimal_field.dart';
import '../../shared/entity_list.dart';
import '../../shared/format.dart';
import '../../shared/search_picker.dart';
import 'inventory_common.dart';
import '../../shared/scan/scan_repository.dart';
import '../../shared/scan/scan_service.dart';
import '../../shared/scan/scan_widgets.dart';
import '../../shared/app_icons.dart';
import '../tutorial/targets.dart';

/// Stock counts: start one for a warehouse or location, count, then post the differences.
class CountsPage extends ConsumerStatefulWidget {
  const CountsPage({super.key});

  @override
  ConsumerState<CountsPage> createState() => _CountsPageState();
}

class _CountsPageState extends ConsumerState<CountsPage> {
  final _list = GlobalKey<EntityListState<Count>>();
  String? _status;

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final api = ref.watch(apiProvider);
    final canWrite = hasPermission(ref, 'inventory.write');
    return EntityList<Count>(
      key: _list,
      title: l.stockCounts,
      // Searching and paging happen on the server, so older counts stay reachable.
      load: (q, offset, limit) async {
        final page = await api.inventory.listCounts(
          status: _status,
          q: q,
          limit: limit,
          offset: offset,
        );
        return (page.items, page.total);
      },
      filters: DropdownButton<String?>(
        value: _status,
        hint: Text(l.allStatuses),
        items: [
          DropdownMenuItem(value: null, child: Text(l.allStatuses)),
          for (final s in const ['counting', 'posted', 'cancelled'])
            DropdownMenuItem(value: s, child: Text(l.countStatus(s))),
        ],
        onChanged: (s) {
          setState(() => _status = s);
          _list.currentState?.reload();
        },
      ),
      columns: [
        EntityColumn(l.number, (c) => c.number, flex: 2),
        EntityColumn(
          l.stockWarehouses,
          (c) => c.locationCode == null
              ? c.warehouseCode
              : '${c.warehouseCode}/${c.locationCode}',
          flex: 2,
        ),
        EntityColumn(l.status, (c) => l.countStatus(c.status)),
        EntityColumn(
          l.countProgress,
          (c) => '${c.countedCount} / ${c.lineCount}',
          numeric: true,
        ),
        EntityColumn(l.date, (c) => date(c.createdAt)),
        EntityColumn(
          l.countedBy,
          (c) => c.planned ? l.countPlanned : c.createdByName,
          flex: 2,
        ),
      ],
      actions: [
        TutorialTarget(
          id: 'count-plan',
          child: OutlinedButton.icon(
            key: const ValueKey('count-plan'),
            icon: const Icon(AppIcons.eventRepeat),
            label: Text(l.countPlanTitle),
            onPressed: () async {
              await context.push('/stock/count-plan');
              _list.currentState?.reload();
            },
          ),
        ),
        OutlinedButton.icon(
          key: const ValueKey('serial-counts'),
          icon: const Icon(AppIcons.qrCodeScanner),
          label: Text(l.serialNumbers),
          onPressed: () => context.push('/stock/serial-counts'),
        ),
        TutorialTarget(
          id: 'count-accuracy',
          child: OutlinedButton.icon(
            key: const ValueKey('count-accuracy'),
            icon: const Icon(AppIcons.factCheck),
            label: Text(l.accuracyTitle),
            onPressed: () => context.push('/stock/count-accuracy'),
          ),
        ),
      ],
      createLabel: l.countNew,
      createTargetId: 'count-new',
      onCreate: canWrite
          ? () async {
              final created = await showDialog<String>(
                context: context,
                builder: (_) => const _NewCountDialog(),
              );
              if (created != null && context.mounted) {
                await context.push<bool>('/stock/counts/$created');
                return true;
              }
              return false;
            }
          : null,
      locationOf: (c) => '/stock/counts/${c.id}',
      onOpen: (c) async =>
          await context.push<bool>('/stock/counts/${c.id}') ?? true,
    );
  }
}

class _NewCountDialog extends ConsumerStatefulWidget {
  const _NewCountDialog();

  @override
  ConsumerState<_NewCountDialog> createState() => _NewCountDialogState();
}

class _NewCountDialogState extends ConsumerState<_NewCountDialog> {
  String? _warehouse, _location, _productId;
  final _note = TextEditingController();
  String? _error;
  bool _busy = false;

  @override
  void dispose() {
    _note.dispose();
    super.dispose();
  }

  Future<void> _create() async {
    if (_warehouse == null) {
      setState(() => _error = context.l10n.countWarehouseRequired);
      return;
    }
    setState(() => _busy = true);
    try {
      final d = await ref
          .read(apiProvider)
          .inventory
          .createCount(
            body: CountInput(
              warehouseId: _warehouse!,
              locationId: _location,
              productId: _productId,
              note: _note.text.trim(),
            ),
          );
      if (mounted) Navigator.pop(context, d.count.id);
    } catch (e) {
      if (!mounted) return;
      setState(() {
        _error = errorMessage(e);
        _busy = false;
      });
    }
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final warehouses = (ref.watch(warehousesProvider).value ?? const [])
        .where((w) => w.active)
        .toList();
    final selected = warehouses.where((w) => w.id == _warehouse).firstOrNull;
    return AlertDialog(
      title: Text(l.countNew),
      content: SizedBox(
        width: 440,
        child: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            DropdownButtonFormField<String>(
              initialValue: _warehouse,
              isExpanded: true,
              decoration: InputDecoration(labelText: l.stockWarehouse),
              items: [
                for (final w in warehouses)
                  DropdownMenuItem(
                    value: w.id,
                    child: Text('${w.code} · ${w.name}'),
                  ),
              ],
              onChanged: (v) => setState(() {
                _warehouse = v;
                _location = null;
              }),
            ),
            const SizedBox(height: 12),
            DropdownButtonFormField<String?>(
              key: ValueKey(_warehouse),
              initialValue: _location,
              isExpanded: true,
              decoration: InputDecoration(labelText: l.stockLocation),
              items: [
                DropdownMenuItem<String?>(
                  value: null,
                  child: Text(l.countWholeWarehouse),
                ),
                for (final loc in selected?.locations ?? const <Location>[])
                  DropdownMenuItem<String?>(
                    value: loc.id,
                    child: Text(loc.code),
                  ),
              ],
              onChanged: (v) => setState(() => _location = v),
            ),
            const SizedBox(height: 12),
            SearchPicker<Product>(
              label: l.countOneProduct,
              display: (p) => '${p.code} · ${p.name}',
              search: (q) async =>
                  (await ref
                          .read(apiProvider)
                          .products
                          .listProducts(q: q, limit: 20))
                      .items
                      .where(
                        (p) =>
                            p.productType != 'service' &&
                            p.tracking != 'serial',
                      )
                      .toList(),
              onSelected: (p) => _productId = p.id,
            ),
            const SizedBox(height: 12),
            TextField(
              controller: _note,
              decoration: InputDecoration(labelText: l.stockNote),
            ),
            if (_error != null)
              Padding(
                padding: const EdgeInsets.only(top: 12),
                child: Text(
                  _error!,
                  style: TextStyle(color: Theme.of(context).colorScheme.error),
                ),
              ),
          ],
        ),
      ),
      actions: [
        TextButton(
          onPressed: _busy ? null : () => Navigator.pop(context),
          child: Text(l.cancel),
        ),
        TutorialTarget(
          id: 'count-start',
          child: FilledButton(
            onPressed: _busy ? null : _create,
            child: Text(l.countStart),
          ),
        ),
      ],
    );
  }
}

/// One count: enter the counted quantity per line, add stock that was not expected, then post
/// (inventory administrators) or cancel.
class CountScreen extends ConsumerStatefulWidget {
  const CountScreen({super.key, required this.id});
  final String id;

  @override
  ConsumerState<CountScreen> createState() => _CountScreenState();
}

class _CountScreenState extends ConsumerState<CountScreen> {
  CountDetail? _d;
  ScanMessage? _scan;

  /// Where scanned products are counted: the last scanned location.
  ({String id, String label})? _scanLocation;
  final _controllers = <String, DecimalInputController>{};
  String? _error;
  bool _busy = false;
  bool _changed = false;

  /// Scans are handled one after the other, in the order they came in.
  Future<void> _scanChain = Future.value();

  /// While the dialog to add a line is open, scans on the count wait for it to close.
  bool _adding = false;

  TradocraftApi get _api => ref.read(apiProvider);

  @override
  void initState() {
    super.initState();
    _load();
  }

  @override
  void dispose() {
    for (final c in _controllers.values) {
      c.dispose();
    }
    super.dispose();
  }

  void _show(CountDetail d) {
    final before = {for (final line in _d?.lines ?? const []) line.id: line};
    _d = d;
    for (final line in d.lines) {
      final text = editableDecimal(line.countedQuantity);
      final c = _controllers.putIfAbsent(line.id, DecimalInputController.new);
      // Another round since the last answer: what was typed for the round before must not stay in
      // the field, also when somebody else already counted the line again.
      final old = before[line.id];
      if (old != null && old.round != line.round) c.clear();
      if (c.text.isEmpty || d.count.status != 'counting') c.text = text;
    }
  }

  Future<void> _load() async {
    try {
      final d = await _api.inventory.getCount(id: widget.id);
      if (mounted) setState(() => _show(d));
    } catch (e) {
      if (mounted) setState(() => _error = errorMessage(e));
    }
  }

  Future<void> _run(Future<CountDetail> Function() action) async {
    setState(() {
      _busy = true;
      _error = null;
    });
    try {
      final d = await action();
      _changed = true;
      if (mounted) setState(() => _show(d));
    } catch (e) {
      final message = errorMessage(e);
      // Somebody else may have checked or closed the count; what was typed stays.
      CountDetail? now;
      try {
        now = await _api.inventory.getCount(id: widget.id);
      } catch (_) {}
      if (mounted) {
        setState(() {
          if (now != null) _show(now);
          _error = message;
        });
      }
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  /// Sends every typed quantity (also the cleared ones) to the server.
  Future<void> _save() async {
    final entries = <CountEntry>[];
    for (final line in _d!.lines) {
      final text = _controllers[line.id]?.text.trim() ?? '';
      final value = _controllers[line.id]?.decimal;
      if (text.isNotEmpty && value == null) {
        setState(() => _error = context.l10n.countInvalidQuantity);
        return;
      }
      entries.add(
        CountEntry(lineId: line.id, countedQuantity: value, round: line.round),
      );
    }
    await _run(
      () => _api.inventory.enterCounts(
        id: widget.id,
        body: CountEntries(entries: entries),
      ),
    );
  }

  /// Saves, and has the server mark the lines that differ too much. Returns whether nothing has to
  /// be counted again.
  Future<bool> _check() async {
    await _save();
    if (_error != null || !mounted) return false;
    await _run(() => _api.inventory.checkCount(id: widget.id));
    return _error == null && mounted && _d!.count.recountCount == 0;
  }

  Future<void> _checkOnly() async {
    if (!await _check() || !mounted) return;
    ScaffoldMessenger.of(context)
        .showSnackBar(SnackBar(content: Text(context.l10n.countChecked)));
  }

  Future<void> _post() async {
    if (!await _check() || !mounted) return;
    final ok = await showDialog<bool>(
      context: context,
      builder: (context) => AlertDialog(
        title: Text(context.l10n.countPost),
        content: Text(context.l10n.countPostConfirm),
        actions: [
          TextButton(
            onPressed: () => Navigator.pop(context, false),
            child: Text(context.l10n.cancel),
          ),
          TutorialTarget(
            id: 'count-post-confirm',
            child: FilledButton(
              onPressed: () => Navigator.pop(context, true),
              child: Text(context.l10n.countPost),
            ),
          ),
        ],
      ),
    );
    if (ok == true) await _run(() => _api.inventory.postCount(id: widget.id));
  }

  Future<void> _addLine({_Prefill? prefill}) async {
    _adding = true;
    final added = await showDialog<CountEntry>(
      context: context,
      builder: (_) => _AddLineDialog(count: _d!.count, prefill: prefill),
    ).whenComplete(() => _adding = false);
    if (added == null || !mounted) return;
    await _save();
    if (_error != null) return;
    // The line may be there already, waiting to be counted again.
    final round =
        _d!.lines
            .where(
              (x) =>
                  x.productId == added.productId &&
                  x.locationId == added.locationId &&
                  x.lotNumber == added.lotNumber,
            )
            .firstOrNull
            ?.round ??
        1;
    await _run(
      () => _api.inventory.enterCounts(
        id: widget.id,
        body: CountEntries(
          entries: [
            CountEntry(
              productId: added.productId,
              locationId: added.locationId,
              lotNumber: added.lotNumber,
              countedQuantity: added.countedQuantity,
              round: round,
            ),
          ],
        ),
      ),
    );
  }

  /// A scan on the count (ADR 0125): a location says where the next products are counted, a
  /// product, lot or GS1 code adds its quantity to its line. A product without a line here opens
  /// the dialog to add one.
  void _onScan(ScanEvent event) {
    _scanChain = _scanChain.then((_) => _handleScan(event));
  }

  /// Whether a scan can change the count now: open, nothing being saved, no dialog open.
  bool get _scannable =>
      mounted && _d?.count.status == 'counting' && !_busy && !_adding;

  Future<void> _handleScan(ScanEvent event) async {
    if (!_scannable) return;
    final l = context.l10n;
    ScanResult r;
    try {
      r = await ref.read(scanRepositoryProvider).resolve(event.code);
    } catch (e) {
      if (mounted) {
        setState(() => _scan = ScanMessage.error(errorMessage(e)).play());
      }
      return;
    }
    // A save or the add-line dialog may have started meanwhile; the count as it is now.
    if (!_scannable) return;
    final d = _d!;
    final locations = r.matches.where((m) => m.kind == 'location').toList();
    var stock = r.matches
        .where((m) => m.kind == 'product' || m.kind == 'lot')
        .toList();
    if (d.count.productId != null) {
      stock = stock.where((m) => m.productId == d.count.productId).toList();
    }
    if (locations.length == 1 && stock.isEmpty) {
      final loc = locations.single;
      final inCount = d.count.locationId == null
          ? d.count.warehouseId == loc.warehouseId
          : d.count.locationId == loc.locationId;
      setState(() {
        if (inCount) {
          _scanLocation = (id: loc.locationId!, label: loc.label);
          _scan = ScanMessage.ok(l.countScanAt(loc.label)).play();
        } else {
          _scan = ScanMessage.error(l.scanDoesNotFit(event.code)).play();
        }
      });
      return;
    }
    if (stock.length != 1 || locations.isNotEmpty) {
      final message = stock.length > 1 || locations.isNotEmpty
          ? l.scanAmbiguous(event.code)
          : r.matches.isNotEmpty
          ? l.scanDoesNotFit(event.code)
          : (r.problem ?? l.scanNothingFound(event.code));
      setState(() => _scan = ScanMessage.error(message).play());
      return;
    }
    final m = stock.single;
    final lines = [
      for (final line in d.lines)
        if (line.productId == m.productId &&
            (m.lotNumber == null || line.lotNumber == m.lotNumber) &&
            (_scanLocation == null || line.locationId == _scanLocation!.id))
          line,
    ];
    final quantity = Decimal.parse(m.quantity ?? '1');
    if (lines.length == 1) {
      final c = _controllers[lines.single.id]!;
      final before = Decimal.tryParse(c.decimal ?? '') ?? Decimal.zero;
      setState(() {
        c.text = editableDecimal((before + quantity).toString());
        _scan = ScanMessage.ok(
          l.countScanCounted(m.label, number(c.decimal), lines.single.location),
        ).play();
      });
      return;
    }
    if (lines.length > 1) {
      setState(
        () =>
            _scan = ScanMessage.error(l.countScanWhichLocation(m.label)).play(),
      );
      return;
    }
    setState(() => _scan = ScanMessage.ok(l.countScanNoLine(m.label)).play());
    // Not awaited: the next scans are not held up by the dialog (they are ignored while it is
    // open).
    unawaited(
      _addLine(
        prefill: (
          productId: m.productId!,
          locationId: _scanLocation?.id ?? d.count.locationId,
          lotNumber: m.lotNumber,
          quantity: quantity.toString(),
        ),
      ),
    );
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final theme = Theme.of(context);
    final d = _d;
    final canWrite = hasPermission(ref, 'inventory.write');
    final canAdmin = hasPermission(ref, 'inventory.admin');
    if (d == null) {
      return Scaffold(
        body: Center(
          child: _error == null
              ? const CircularProgressIndicator()
              : Text(_error!),
        ),
      );
    }
    final c = d.count;
    final open = c.status == 'counting';
    return ScanListener(
      onScan: _onScan,
      child: Scaffold(
        body: ListView(
          padding: const EdgeInsets.all(16),
          children: [
            if (open && canWrite) ...[
              ScanField(
                label: _scanLocation == null
                    ? null
                    : l.countScanAt(_scanLocation!.label),
                message: _scan?.error == false ? _scan!.text : null,
                error: _scan?.error == true ? _scan!.text : null,
              ),
              const SizedBox(height: 8),
            ],
            Wrap(
              spacing: 12,
              crossAxisAlignment: WrapCrossAlignment.center,
              children: [
                IconButton(
                  tooltip: MaterialLocalizations.of(context).backButtonTooltip,
                  onPressed: () => context.canPop()
                      ? context.pop(_changed)
                      : context.go('/stock/counts'),
                  icon: const Icon(AppIcons.arrowBack),
                ),
                Text(c.number, style: theme.textTheme.headlineSmall),
                Chip(
                  label: Text(l.countStatus(c.status)),
                  visualDensity: VisualDensity.compact,
                ),
                if (_busy)
                  const SizedBox(
                    width: 20,
                    height: 20,
                    child: CircularProgressIndicator(strokeWidth: 2),
                  ),
              ],
            ),
            const SizedBox(height: 8),
            Wrap(
              children: [
                InfoItem(
                  l.stockWarehouse,
                  c.locationCode == null
                      ? c.warehouseCode
                      : '${c.warehouseCode}/${c.locationCode}',
                ),
                InfoItem(l.countProgress, '${c.countedCount} / ${c.lineCount}'),
                InfoItem(
                  l.countedBy,
                  c.planned ? l.countPlanned : c.createdByName,
                ),
                InfoItem(l.date, date(c.createdAt)),
                if (c.note.isNotEmpty) InfoItem(l.stockNote, c.note),
              ],
            ),
            if (_error != null)
              Text(_error!, style: TextStyle(color: theme.colorScheme.error)),
            if (open)
              Card(
                key: const ValueKey('count-warning'),
                color: theme.colorScheme.errorContainer,
                child: ListTile(
                  leading: Icon(
                    AppIcons.warningAmber,
                    color: theme.colorScheme.onErrorContainer,
                  ),
                  title: Text(
                    l.countOverwriteWarning,
                    style: TextStyle(color: theme.colorScheme.onErrorContainer),
                  ),
                ),
              ),
            if (d.blind)
              Padding(
                key: const ValueKey('count-blind'),
                padding: const EdgeInsets.symmetric(vertical: 8),
                child: Text(l.countBlind),
              ),
            if (open && c.recountCount > 0)
              Padding(
                key: const ValueKey('count-recount'),
                padding: const EdgeInsets.symmetric(vertical: 8),
                child: Text(
                  l.countRecount(c.recountCount),
                  style: theme.textTheme.titleMedium?.copyWith(
                    color: theme.colorScheme.error,
                  ),
                ),
              ),
            if (c.status == 'posted' && d.movedDuringCount > 0)
              Card(
                key: const ValueKey('count-moved'),
                child: ListTile(
                  leading: const Icon(AppIcons.info),
                  title: Text(l.countMovedDuring(d.movedDuringCount)),
                ),
              ),
            if (open && canWrite)
              Wrap(
                spacing: 8,
                runSpacing: 8,
                children: [
                  FilledButton.icon(
                    icon: const Icon(AppIcons.save),
                    label: Text(l.save),
                    onPressed: _busy ? null : _save,
                  ),
                  OutlinedButton.icon(
                    icon: const Icon(AppIcons.add),
                    label: Text(l.countAddLine),
                    onPressed: _busy ? null : _addLine,
                  ),
                  TutorialTarget(
                    id: 'count-check',
                    child: OutlinedButton.icon(
                      key: const ValueKey('count-check'),
                      icon: const Icon(AppIcons.factCheck),
                      label: Text(l.countCheck),
                      onPressed: _busy ? null : _checkOnly,
                    ),
                  ),
                  if (canAdmin)
                    TutorialTarget(
                      id: 'count-post',
                      child: FilledButton.tonalIcon(
                        icon: const Icon(AppIcons.checkCircle),
                        label: Text(l.countPost),
                        onPressed: _busy ? null : _post,
                      ),
                    ),
                  TextButton(
                    onPressed: _busy
                        ? null
                        : () => _run(
                            () => _api.inventory.cancelCount(id: widget.id),
                          ),
                    child: Text(l.countCancel),
                  ),
                ],
              ),
            const Divider(height: 32),
            Row(
              children: [
                Expanded(
                  flex: 3,
                  child: Text(l.product, style: theme.textTheme.labelLarge),
                ),
                Expanded(
                  flex: 2,
                  child: Text(
                    l.stockLocation,
                    style: theme.textTheme.labelLarge,
                  ),
                ),
                Expanded(
                  child: Text(l.stockLot, style: theme.textTheme.labelLarge),
                ),
                if (!d.blind)
                  Expanded(
                    child: Text(
                      l.countExpected,
                      textAlign: TextAlign.end,
                      style: theme.textTheme.labelLarge,
                    ),
                  ),
                SizedBox(
                  width: 120,
                  child: Text(
                    l.countCounted,
                    textAlign: TextAlign.end,
                    style: theme.textTheme.labelLarge,
                  ),
                ),
                if (!d.blind)
                  SizedBox(
                    width: 80,
                    child: Text(
                      l.countDifference,
                      textAlign: TextAlign.end,
                      style: theme.textTheme.labelLarge,
                    ),
                  ),
              ],
            ),
            for (final line in d.lines)
              Padding(
                padding: const EdgeInsets.symmetric(vertical: 4),
                child: Row(
                  key: ValueKey(line.id),
                  children: [
                    Expanded(
                      flex: 3,
                      child: Column(
                        crossAxisAlignment: CrossAxisAlignment.start,
                        children: [
                          Text('${line.productCode} · ${line.productName}'),
                          if (line.recount)
                            Text(
                              [
                                open && line.countedQuantity == null
                                    ? l.countAgain
                                    : l.countTwice,
                                if (line.firstQuantity != null)
                                  l.countFirst(number(line.firstQuantity)),
                              ].join(' · '),
                              style: theme.textTheme.bodySmall?.copyWith(
                                color: open && line.countedQuantity == null
                                    ? theme.colorScheme.error
                                    : null,
                              ),
                            ),
                        ],
                      ),
                    ),
                    Expanded(flex: 2, child: Text(line.location)),
                    Expanded(child: Text(line.lotNumber ?? '')),
                    if (!d.blind)
                      Expanded(
                        child: Text(
                          '${number(line.expectedQuantity)} ${line.unit}',
                          textAlign: TextAlign.end,
                        ),
                      ),
                    SizedBox(
                      width: 120,
                      child: open && canWrite
                          ? DecimalField(
                              controller: _controllers[line.id]!,
                              onChanged: (_) => setState(() {}),
                              textAlign: TextAlign.end,
                              decoration: const InputDecoration(isDense: true),
                            )
                          : Text(
                              number(line.countedQuantity),
                              textAlign: TextAlign.end,
                            ),
                    ),
                    if (!d.blind)
                      SizedBox(
                        width: 80,
                        child: Tooltip(
                          message: line.quantityAtPost == null
                              ? ''
                              : l.countStockAtPost(number(line.quantityAtPost)),
                          child: Text(
                            _difference(line),
                            textAlign: TextAlign.end,
                            style: TextStyle(
                              color: _differenceColor(theme, line),
                            ),
                          ),
                        ),
                      ),
                  ],
                ),
              ),
          ],
        ),
      ),
    );
  }

  /// What posting corrects for a saved quantity; counted minus expected while typing.
  String _difference(CountLine line) {
    final counted = _controllers[line.id]?.decimal;
    final c = counted == null ? null : Decimal.tryParse(counted);
    if (c == null) return '';
    final saved = c == Decimal.tryParse(line.countedQuantity ?? '')
        ? Decimal.tryParse(line.difference ?? '')
        : null;
    final expected = Decimal.tryParse(line.expectedQuantity ?? '');
    final diff = saved ?? (expected == null ? null : c - expected);
    if (diff == null) return '';
    if (diff == Decimal.zero) return '0';
    return '${diff > Decimal.zero ? '+' : ''}${number(diff.toString())}';
  }

  Color? _differenceColor(ThemeData theme, CountLine line) {
    final text = _difference(line);
    if (text.isEmpty || text == '0') return null;
    return text.startsWith('+')
        ? Colors.green.shade700
        : theme.colorScheme.error;
  }
}

/// What a scan fills in on a new count line.
typedef _Prefill = ({
  String productId,
  String? locationId,
  String? lotNumber,
  String quantity,
});

class _AddLineDialog extends ConsumerStatefulWidget {
  const _AddLineDialog({required this.count, this.prefill});
  final Count count;
  final _Prefill? prefill;

  @override
  ConsumerState<_AddLineDialog> createState() => _AddLineDialogState();
}

class _AddLineDialogState extends ConsumerState<_AddLineDialog> {
  Product? _product;
  String? _location;
  final _qty = DecimalInputController();
  final _lot = TextEditingController();

  @override
  void initState() {
    super.initState();
    final p = widget.prefill;
    if (p == null) return;
    _location = p.locationId;
    _lot.text = p.lotNumber ?? '';
    _qty.text = editableDecimal(p.quantity);
    ref
        .read(apiProvider)
        .products
        .getProduct(id: p.productId)
        .then((product) {
          if (mounted) setState(() => _product = product);
        })
        .catchError((Object _) {});
  }

  @override
  void dispose() {
    _qty.dispose();
    _lot.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final warehouse = (ref.watch(warehousesProvider).value ?? const [])
        .where((w) => w.id == widget.count.warehouseId)
        .firstOrNull;
    final locations = [
      for (final loc in warehouse?.locations ?? const <Location>[])
        if (loc.active &&
            (widget.count.locationId == null ||
                loc.id == widget.count.locationId))
          loc,
    ];
    return AlertDialog(
      title: Text(l.countAddLine),
      content: SizedBox(
        width: 420,
        child: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            SearchPicker<Product>(
              key: ValueKey('add-line-${_product?.id}'),
              initial: _product,
              label: l.product,
              display: (p) => '${p.code} · ${p.name}',
              search: (q) async =>
                  (await ref
                          .read(apiProvider)
                          .products
                          .listProducts(q: q, limit: 20))
                      .items
                      .where(
                        (p) =>
                            p.productType != 'service' &&
                            p.tracking != 'serial' &&
                            // A count of one product only takes lines of that product.
                            (widget.count.productId == null ||
                                p.id == widget.count.productId),
                      )
                      .toList(),
              onSelected: (p) => setState(() => _product = p),
            ),
            const SizedBox(height: 12),
            DropdownButtonFormField<String>(
              initialValue: _location,
              isExpanded: true,
              decoration: InputDecoration(labelText: l.stockLocation),
              items: [
                for (final loc in locations)
                  DropdownMenuItem(value: loc.id, child: Text(loc.code)),
              ],
              onChanged: (v) => setState(() => _location = v),
            ),
            if (_product?.tracking == 'lot') ...[
              const SizedBox(height: 12),
              TextField(
                controller: _lot,
                decoration: InputDecoration(labelText: l.stockLotNumber),
              ),
            ],
            const SizedBox(height: 12),
            DecimalField(
              controller: _qty,
              decoration: InputDecoration(labelText: l.countCounted),
            ),
          ],
        ),
      ),
      actions: [
        TextButton(
          onPressed: () => Navigator.pop(context),
          child: Text(l.cancel),
        ),
        FilledButton(
          onPressed: () {
            final q = _qty.decimal;
            if (_product == null || _location == null || q == null) return;
            Navigator.pop(
              context,
              CountEntry(
                productId: _product!.id,
                locationId: _location,
                lotNumber: _lot.text.trim().isEmpty ? null : _lot.text.trim(),
                countedQuantity: q,
              ),
            );
          },
          child: Text(l.save),
        ),
      ],
    );
  }
}
