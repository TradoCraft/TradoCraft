import 'dart:async';

import 'package:decimal/decimal.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';

import '../../app/api.dart';
import '../../app/workspace.dart' show TabScope;
import '../../l10n/l10n.dart';
import '../../shared/actions.dart';
import '../../shared/app_icons.dart';
import '../../shared/decimal_field.dart';
import '../../shared/format.dart';
import '../../shared/scan/scan_repository.dart';
import '../../shared/scan/scan_service.dart';
import '../../shared/scan/scan_widgets.dart';
import '../inventory/inventory_common.dart' show hasPermission;
import '../tutorial/targets.dart';
import 'pick_pack_repository.dart';

/// Picking a list (ADR 0144), one pick at a time and in walking order: scan the location, then
/// the product, lot or serial number, until the quantity is there. Made for a phone and for a
/// handheld with its own scanner: large text and buttons, and nothing that needs a camera or a
/// scanner. Every pick can be confirmed by hand and every code typed.
class PickScreen extends ConsumerStatefulWidget {
  const PickScreen({super.key, required this.id});
  final String id;

  @override
  ConsumerState<PickScreen> createState() => _PickScreenState();
}

class _PickScreenState extends ConsumerState<PickScreen> {
  PickList? _list;
  String? _error;
  ScanMessage? _message;
  bool _busy = false;

  /// Completes when the running request is done; scans wait for it.
  Completer<void>? _idle;

  /// While a dialog is open, scans do not change the pick under it.
  bool _dialog = false;

  /// The pick being done.
  String? _lineId;

  /// The scanned location of the current pick; kept for the next pick at the same place.
  String? _locationId;
  ScanMatch? _lot;
  ScanMatch? _serial;
  Decimal _counted = Decimal.zero;

  /// Scans are handled one after the other, in the order they came in.
  Future<void> _scanChain = Future.value();

  PickPackRepository get _repo => ref.read(pickPackRepositoryProvider);

  PickListLine? get _line {
    final lines = _list?.lines ?? const <PickListLine>[];
    return lines
            .where((l) => l.id == _lineId && l.status == 'open')
            .firstOrNull ??
        lines.where((l) => l.status == 'open').firstOrNull;
  }

  @override
  void initState() {
    super.initState();
    _load();
  }

  Future<void> _load() async {
    setState(() => _error = null);
    try {
      final list = await _repo.list(widget.id);
      if (!mounted) return;
      setState(() => _show(list));
      TabScope.reportTitle(context, list.number);
    } catch (e) {
      if (mounted) setState(() => _error = errorMessage(e));
    }
  }

  /// Shows the list as the server has it; the current pick stays while it is still open.
  void _show(PickList list) {
    final before = _lineId;
    _list = list;
    _lineId = _line?.id;
    if (_lineId != before) _startLine();
  }

  void _startLine() {
    _lot = null;
    _serial = null;
    _counted = Decimal.zero;
    if (_locationId != _line?.locationId) _locationId = null;
  }

  void _select(PickListLine line) => setState(() {
    _lineId = line.id;
    _message = null;
    _startLine();
  });

  /// The next open pick after this one, or the first when this is the last.
  void _skip() {
    final open = [
      for (final l in _list!.lines)
        if (l.status == 'open') l,
    ];
    final at = open.indexWhere((l) => l.id == _line?.id);
    _select(open[(at + 1) % open.length]);
  }

  Decimal _asked(PickListLine l) => Decimal.parse(l.quantity);

  String _amount(PickListLine l, Decimal q) => '${number('$q')} ${l.unit}';

  // ---- actions ----

  Future<bool> _run(Future<PickList> Function() action) async {
    _setBusy(true);
    try {
      final list = await action();
      if (mounted) setState(() => _show(list));
      return true;
    } catch (e) {
      // Somebody else may have picked, or the answer got lost: show the list as it is really.
      try {
        final list = await _repo.list(widget.id);
        if (mounted) setState(() => _show(list));
      } catch (_) {
        // No connection: confirming the same again is harmless.
      }
      if (mounted) {
        setState(() => _message = ScanMessage.error(errorMessage(e)).play());
      }
      return false;
    } finally {
      _setBusy(false);
    }
  }

  void _setBusy(bool busy) {
    if (busy) {
      _idle = Completer();
    } else {
      _idle?.complete();
      _idle = null;
    }
    if (mounted) setState(() => _busy = busy);
  }

  Future<void> _confirm(
    PickListLine line,
    Decimal quantity, {
    _Short? short,
  }) async {
    final l = context.l10n;
    final ok = await _run(
      () => _repo.confirm(
        widget.id,
        line.id,
        ConfirmPickInput(
          quantity: '$quantity',
          locationId: _locationId == line.locationId ? _locationId : null,
          lotId: _lot?.lotId,
          serialUnitId: _serial?.serialUnitId,
          shortReason: short?.reason,
          shortNote: short?.note,
          shortAction: short?.action,
        ),
      ),
    );
    if (!ok || !mounted) return;
    var text = '${line.productCode}: ${l.whPickedAll(_amount(line, quantity))}';
    if (short?.action == 'reallocate') {
      final found = Decimal.parse(
        _list!.lines.where((x) => x.id == line.id).first.reallocatedQuantity,
      );
      text = found > Decimal.zero
          ? l.whReallocated(_amount(line, found))
          : l.whNothingElsewhere;
    }
    setState(() => _message = ScanMessage.ok(text).play());
  }

  /// What still has to be scanned before the pick can be confirmed, if anything: a lot or serial
  /// number that is not known yet.
  String? _missing(PickListLine line) {
    final l = context.l10n;
    if (line.tracking == 'lot' && line.lotId == null && _lot == null) {
      return l.whScanAnyLot;
    }
    if (line.tracking == 'serial' &&
        line.serialUnitId == null &&
        _serial == null) {
      return l.whScanSerial;
    }
    return null;
  }

  Future<void> _pickAll(PickListLine line) async {
    final missing = _missing(line);
    if (missing != null) {
      setState(() => _message = ScanMessage.error(missing).play());
      return;
    }
    await _confirm(line, _asked(line));
  }

  Future<void> _pickLess(PickListLine line) async {
    _dialog = true;
    final short = await showDialog<_Short>(
      context: context,
      builder: (_) => _ShortDialog(line: line, counted: _counted),
    ).whenComplete(() => _dialog = false);
    if (short == null || !mounted) return;
    if (short.quantity > Decimal.zero) {
      final missing = _missing(line);
      if (missing != null) {
        setState(() => _message = ScanMessage.error(missing).play());
        return;
      }
    }
    await _confirm(
      line,
      short.quantity,
      short: short.quantity == _asked(line) ? null : short,
    );
  }

  Future<void> _close() async {
    final l = context.l10n;
    _dialog = true;
    final ok = await showDialog<bool>(
      context: context,
      builder: (context) => AlertDialog(
        title: Text(l.whListClose),
        content: Text(l.whListCloseConfirm),
        actions: [
          TextButton(
            onPressed: () => Navigator.pop(context, false),
            child: Text(l.cancel),
          ),
          FilledButton(
            key: const ValueKey('close-confirm'),
            onPressed: () => Navigator.pop(context, true),
            child: Text(l.whListClose),
          ),
        ],
      ),
    ).whenComplete(() => _dialog = false);
    if (ok == true && mounted) await _run(() => _repo.close(widget.id));
  }

  // ---- scanning ----

  void _onScan(ScanEvent event) {
    _scanChain = _scanChain.then((_) => _handleScan(event));
  }

  /// Whether scans count now, once the running request is done.
  Future<bool> _scannable() async {
    while (_idle != null) {
      await _idle!.future;
    }
    return mounted && !_dialog && _line != null;
  }

  void _fail(String text) =>
      setState(() => _message = ScanMessage.error(text).play());

  Future<void> _handleScan(ScanEvent event) async {
    if (!await _scannable() || !mounted) return;
    final l = context.l10n;
    final ScanResult r;
    // The code is for this pick: no other one is chosen while it is looked up.
    _setBusy(true);
    try {
      r = await ref.read(scanRepositoryProvider).resolve(event.code);
    } catch (e) {
      if (mounted) _fail(errorMessage(e));
      return;
    } finally {
      _setBusy(false);
    }
    if (!await _scannable()) return;
    final line = _line!;
    final locations = r.matches.where((m) => m.kind == 'location').toList();
    final goods = r.matches
        .where((m) => const {'product', 'lot', 'serial_unit'}.contains(m.kind))
        .toList();
    if (locations.length == 1 && goods.isEmpty) {
      _scannedLocation(line, locations.single);
      return;
    }
    if (goods.isEmpty) {
      _fail(
        r.matches.isNotEmpty
            ? l.scanDoesNotFit(event.code)
            : (r.problem ?? l.scanNothingFound(event.code)),
      );
      return;
    }
    if (_locationId != line.locationId) {
      _fail(l.whLocationFirst(line.location));
      return;
    }
    // The goods of this pick, or else of another pick at this place.
    final here = [
      line,
      for (final x in _list!.lines)
        if (x.status == 'open' &&
            x.id != line.id &&
            x.locationId == line.locationId)
          x,
    ];
    for (final x in here) {
      final fits = goods.where((m) => _fits(x, m)).toList();
      if (fits.length > 1) {
        _fail(l.scanAmbiguous(event.code));
        return;
      }
      if (fits.length == 1) {
        if (x.id != line.id) _select(x);
        await _scannedGoods(x, fits.single);
        return;
      }
    }
    // Nothing fits: say what is wrong, closest first.
    final same = goods.where((m) => m.productId == line.productId).firstOrNull;
    _fail(
      same == null
          ? l.whWrongProduct(line.productCode)
          : line.serialNumber != null
          ? l.whWrongSerial(line.serialNumber!)
          : line.lotNumber != null
          ? l.whWrongLot(line.lotNumber!)
          : l.scanNotInStock(event.code),
    );
  }

  /// Whether a scanned code is the product of a pick, and not another lot or unit than the one
  /// to take.
  static bool _fits(PickListLine line, ScanMatch m) {
    if (m.productId != line.productId) return false;
    // Also a GS1 code of the product that names the unit.
    if (m.serialUnitId != null &&
        line.serialUnitId != null &&
        m.serialUnitId != line.serialUnitId) {
      return false;
    }
    if (line.tracking == 'lot' && m.lotNumber != null) {
      // A lot number that is not known in the company cannot be in stock.
      return m.lotId != null && (line.lotId == null || m.lotId == line.lotId);
    }
    return true;
  }

  void _scannedLocation(PickListLine line, ScanMatch m) {
    final l = context.l10n;
    final at = m.locationId == line.locationId
        ? line
        : _list!.lines
              .where((x) => x.status == 'open' && x.locationId == m.locationId)
              .firstOrNull;
    if (at == null) {
      _fail(l.whWrongLocation(line.location));
      return;
    }
    // Standing at the place of another pick: do that one now.
    setState(() {
      if (at.id != line.id) {
        _lineId = at.id;
        _startLine();
      }
      _locationId = at.locationId;
      _message = ScanMessage.ok(l.scanLocationSet(at.location)).play();
    });
  }

  Future<void> _scannedGoods(PickListLine line, ScanMatch m) async {
    final l = context.l10n;
    if (line.tracking == 'serial') {
      if (m.serialUnitId == null) {
        _fail(l.whScanSerial);
        return;
      }
      setState(() => _serial = m);
      await _confirm(line, _asked(line));
      return;
    }
    if (line.tracking == 'lot') {
      if (m.lotId == null && _lot == null) {
        _fail(
          line.lotNumber == null
              ? l.whScanAnyLot
              : l.whScanLot(line.lotNumber!),
        );
        return;
      }
      if (_lot != null && m.lotId != null && m.lotId != _lot!.lotId) {
        _fail(l.whWrongLot(_lot!.lotNumber ?? ''));
        return;
      }
    }
    final counted = _counted + Decimal.parse(m.quantity ?? '1');
    if (counted > _asked(line)) {
      _fail(l.whTooMany(_amount(line, _asked(line))));
      return;
    }
    setState(() {
      if (m.lotId != null) _lot = m;
      _counted = counted;
      _message = ScanMessage.ok(
        l.whCounted(number('$counted'), _amount(line, _asked(line))),
      ).play();
    });
    if (counted == _asked(line)) await _confirm(line, counted);
  }

  // ---- build ----

  /// What to do next, in words.
  String _prompt(PickListLine line) {
    final l = context.l10n;
    if (_locationId != line.locationId) return l.whScanLocation(line.location);
    if (line.tracking == 'serial') return l.whScanSerial;
    if (line.tracking == 'lot' && _lot == null) {
      return line.lotNumber == null
          ? l.whScanAnyLot
          : l.whScanLot(line.lotNumber!);
    }
    return l.whScanProduct(line.productCode);
  }

  Widget _current(PickListLine line, bool canPick) {
    final l = context.l10n;
    final theme = Theme.of(context);
    final big = FilledButton.styleFrom(
      minimumSize: const Size.fromHeight(64),
      textStyle: theme.textTheme.titleLarge,
    );
    final other = OutlinedButton.styleFrom(
      minimumSize: const Size.fromHeight(56),
      textStyle: theme.textTheme.titleMedium,
    );
    final here = _locationId == line.locationId;
    return Column(
      key: ValueKey('pick-${line.id}'),
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        Card(
          margin: EdgeInsets.zero,
          child: Padding(
            padding: const EdgeInsets.all(16),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Row(
                  children: [
                    Icon(
                      here ? AppIcons.checkCircle : AppIcons.place,
                      size: 32,
                      color: here ? theme.colorScheme.primary : null,
                    ),
                    const SizedBox(width: 12),
                    Expanded(
                      child: Text(
                        line.zone.isEmpty
                            ? line.location
                            : '${line.location} · ${line.zone}',
                        style: theme.textTheme.headlineMedium,
                      ),
                    ),
                  ],
                ),
                const Divider(height: 24),
                Text(line.productCode, style: theme.textTheme.headlineSmall),
                Text(line.productName, style: theme.textTheme.titleMedium),
                if (line.lotNumber != null)
                  Text(
                    '${l.deliveryLot} ${line.lotNumber}',
                    style: theme.textTheme.titleLarge,
                  ),
                if (line.serialNumber != null)
                  Text(
                    '${l.deliverySerial} ${line.serialNumber}',
                    style: theme.textTheme.titleLarge,
                  ),
                const SizedBox(height: 12),
                Text(
                  _amount(line, _asked(line)),
                  style: theme.textTheme.displaySmall,
                ),
                if (_counted > Decimal.zero)
                  Text(
                    l.whCounted(
                      number('$_counted'),
                      _amount(line, _asked(line)),
                    ),
                    key: const ValueKey('pick-counted'),
                    style: theme.textTheme.titleMedium,
                  ),
                const SizedBox(height: 8),
                Text(
                  '${line.deliveryNoteNumber} · ${line.customerName}',
                  style: theme.textTheme.bodyMedium,
                ),
              ],
            ),
          ),
        ),
        if (canPick) ...[
          const SizedBox(height: 12),
          TutorialTarget(
            id: 'pick-all',
            child: FilledButton(
              key: const ValueKey('pick-all'),
              style: big,
              onPressed: _busy ? null : () => _pickAll(line),
              child: Text(l.whPickedAll(_amount(line, _asked(line)))),
            ),
          ),
          const SizedBox(height: 12),
          Row(
            children: [
              Expanded(
                child: TutorialTarget(
                  id: 'pick-less',
                  child: OutlinedButton(
                    key: const ValueKey('pick-less'),
                    style: other,
                    onPressed: _busy ? null : () => _pickLess(line),
                    child: Text(l.whPickLess),
                  ),
                ),
              ),
              if (_list!.openCount > 1) ...[
                const SizedBox(width: 12),
                Expanded(
                  child: OutlinedButton(
                    key: const ValueKey('pick-skip'),
                    style: other,
                    onPressed: _busy ? null : _skip,
                    child: Text(l.whSkip),
                  ),
                ),
              ],
            ],
          ),
        ],
      ],
    );
  }

  String _lineStatus(PickListLine x) {
    final l = context.l10n;
    return switch (x.status) {
      'open' => '',
      'picked' => l.whLinePicked,
      'short' => [
        l.whLineShort(number(x.pickedQuantity), number(x.quantity)),
        l.shortReason(x.shortReason ?? ''),
        if (x.shortNote.isNotEmpty) x.shortNote,
      ].join(' · '),
      'released' => l.whLineReleased,
      _ => l.cancelled,
    };
  }

  Widget _lineTile(PickListLine x, bool current) {
    final theme = Theme.of(context);
    final status = _lineStatus(x);
    return ListTile(
      key: ValueKey('pick-line-${x.id}'),
      minTileHeight: 56,
      selected: current,
      leading: Icon(switch (x.status) {
        'open' => AppIcons.place,
        'picked' => AppIcons.checkCircle,
        'short' => AppIcons.warningAmber,
        _ => AppIcons.close,
      }, color: x.status == 'short' ? theme.colorScheme.error : null),
      title: Text(
        '${x.location} · ${number(x.quantity)} ${x.unit} ${x.productCode}',
      ),
      subtitle: Text(
        [
          x.deliveryNoteNumber,
          if (x.lotNumber != null) '${context.l10n.deliveryLot} ${x.lotNumber}',
          if (x.serialNumber != null) x.serialNumber!,
          if (status.isNotEmpty) status,
        ].join(' · '),
      ),
      onTap: x.status == 'open' && !_busy ? () => _select(x) : null,
    );
  }

  /// After the last pick: the delivery notes of the list, to pack or ship.
  Widget _done(PickList list) {
    final l = context.l10n;
    final notes = {
      for (final x in list.lines)
        if (x.status == 'picked' || x.status == 'short')
          x.deliveryNoteId: x.deliveryNoteNumber,
    };
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        Text(
          list.status == 'cancelled'
              ? l.pickListStatus('cancelled')
              : l.whListDone,
          key: const ValueKey('pick-done'),
          style: Theme.of(context).textTheme.titleLarge,
        ),
        for (final n in notes.entries)
          Padding(
            padding: const EdgeInsets.only(top: 12),
            child: OutlinedButton.icon(
              key: ValueKey('pack-${n.key}'),
              style: OutlinedButton.styleFrom(
                minimumSize: const Size.fromHeight(56),
              ),
              icon: const Icon(AppIcons.inventory2),
              label: Text('${l.whPack} ${n.value}'),
              onPressed: () => context.push('/delivery/${n.key}/pack'),
            ),
          ),
      ],
    );
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final list = _list;
    if (list == null) {
      return Scaffold(
        appBar: AppBar(title: Text(l.whPickList)),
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
    final canPick = hasPermission(ref, 'delivery.ship');
    final canManage = canPick || hasPermission(ref, 'delivery.write');
    final me = ref.watch(meProvider).value?.userId;
    final open = list.status == 'open';
    final line = open ? _line : null;
    final done = list.lineCount - list.openCount;
    final work = Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        if (line != null && canPick) ...[
          TutorialTarget(
            id: 'pick-scan',
            child: ScanField(
              label: _prompt(line),
              message: _message?.error == false ? _message!.text : null,
              error: _message?.error == true ? _message!.text : null,
            ),
          ),
          const SizedBox(height: 12),
        ],
        if (line != null) _current(line, canPick) else _done(list),
      ],
    );
    final overview = Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        for (final x in list.lines) _lineTile(x, x.id == line?.id),
        if (list.notes.isNotEmpty) InfoItem(l.notes, list.notes),
      ],
    );
    return ScanListener(
      onScan: _onScan,
      child: Scaffold(
        appBar: AppBar(
          title: Text('${list.number} · $done / ${list.lineCount}'),
          actions: [
            if (open && canManage && me != null && list.assignedTo != me)
              TextButton(
                key: const ValueKey('pick-take'),
                onPressed: _busy
                    ? null
                    : () => _run(() => _repo.assign(widget.id, me)),
                child: Text(l.whTake),
              ),
            if (open && canManage)
              IconButton(
                key: const ValueKey('pick-close'),
                tooltip: l.whListClose,
                icon: const Icon(AppIcons.close),
                onPressed: _busy ? null : _close,
              ),
          ],
          bottom: PreferredSize(
            preferredSize: const Size.fromHeight(4),
            child: LinearProgressIndicator(
              value: _busy
                  ? null
                  : list.lineCount == 0
                  ? 0
                  : done / list.lineCount,
            ),
          ),
        ),
        body: LayoutBuilder(
          builder: (context, box) => ListView(
            padding: const EdgeInsets.all(16),
            children: [
              if (box.maxWidth >= 840)
                Row(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Expanded(child: work),
                    const SizedBox(width: 24),
                    Expanded(child: overview),
                  ],
                )
              else ...[
                work,
                const SizedBox(height: 16),
                overview,
              ],
            ],
          ),
        ),
      ),
    );
  }
}

/// A pick of less than asked: how much, why, and what to do with the rest.
class _Short {
  const _Short(this.quantity, this.reason, this.note, this.action);
  final Decimal quantity;
  final String reason;
  final String note;
  final String action;
}

class _ShortDialog extends StatefulWidget {
  const _ShortDialog({required this.line, required this.counted});
  final PickListLine line;
  final Decimal counted;

  @override
  State<_ShortDialog> createState() => _ShortDialogState();
}

class _ShortDialogState extends State<_ShortDialog> {
  late final _quantity = DecimalInputController(
    text: editableDecimal('${widget.counted}'),
  );
  final _note = TextEditingController();
  String _reason = 'too_few';
  String _action = 'back_order';
  String? _error;

  Decimal get _asked => Decimal.parse(widget.line.quantity);

  @override
  void dispose() {
    _quantity.dispose();
    _note.dispose();
    super.dispose();
  }

  void _save() {
    final l = context.l10n;
    final q = Decimal.tryParse(_quantity.decimal ?? '');
    if (q == null || q < Decimal.zero) {
      setState(() => _error = l.cfgInvalidNumber);
      return;
    }
    if (q > _asked) {
      setState(
        () => _error = l.whTooMany('${number('$_asked')} ${widget.line.unit}'),
      );
      return;
    }
    Navigator.pop(context, _Short(q, _reason, _note.text.trim(), _action));
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final theme = Theme.of(context);
    return AlertDialog(
      title: Text('${widget.line.productCode} · ${l.whPickLess}'),
      content: SizedBox(
        width: 440,
        child: SingleChildScrollView(
          child: Column(
            mainAxisSize: MainAxisSize.min,
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              DecimalField(
                fieldKey: const ValueKey('short-quantity'),
                controller: _quantity,
                style: theme.textTheme.headlineSmall,
                decoration: InputDecoration(
                  labelText: l.whFoundQuantity,
                  suffixText: '/ ${number('$_asked')} ${widget.line.unit}',
                  errorText: _error,
                  errorMaxLines: 3,
                ),
                onChanged: (_) {
                  if (_error != null) setState(() => _error = null);
                },
              ),
              const SizedBox(height: 16),
              Text(l.whShortReason, style: theme.textTheme.titleSmall),
              const SizedBox(height: 8),
              Wrap(
                spacing: 8,
                runSpacing: 8,
                children: [
                  for (final r in const [
                    'too_few',
                    'not_found',
                    'damaged',
                    'other',
                  ])
                    ChoiceChip(
                      key: ValueKey('reason-$r'),
                      label: Text(l.shortReason(r)),
                      padding: const EdgeInsets.all(12),
                      selected: _reason == r,
                      onSelected: (_) => setState(() => _reason = r),
                    ),
                ],
              ),
              const SizedBox(height: 12),
              TextField(
                key: const ValueKey('short-note'),
                controller: _note,
                maxLength: 500,
                decoration: InputDecoration(labelText: l.notes),
              ),
              Text(l.whShortRest, style: theme.textTheme.titleSmall),
              RadioGroup<String>(
                groupValue: _action,
                onChanged: (v) => setState(() => _action = v ?? _action),
                child: Column(
                  children: [
                    RadioListTile<String>(
                      key: const ValueKey('action-back_order'),
                      contentPadding: EdgeInsets.zero,
                      value: 'back_order',
                      title: Text(l.whBackOrder),
                      subtitle: Text(l.whBackOrderHelp),
                    ),
                    RadioListTile<String>(
                      key: const ValueKey('action-reallocate'),
                      contentPadding: EdgeInsets.zero,
                      value: 'reallocate',
                      title: Text(l.whReallocate),
                      subtitle: Text(l.whReallocateHelp),
                    ),
                  ],
                ),
              ),
            ],
          ),
        ),
      ),
      actions: [
        TextButton(
          onPressed: () => Navigator.pop(context),
          child: Text(l.cancel),
        ),
        TutorialTarget(
          id: 'pick-short-save',
          child: FilledButton(
            key: const ValueKey('short-save'),
            onPressed: _save,
            child: Text(l.listConfirm),
          ),
        ),
      ],
    );
  }
}
