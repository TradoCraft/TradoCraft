import 'package:decimal/decimal.dart';
import 'package:dio/dio.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';

import '../../app/api.dart';
import '../../l10n/l10n.dart';
import '../../shared/actions.dart';
import '../../shared/app_icons.dart';
import '../../shared/decimal_field.dart';
import '../../shared/entity_list.dart';
import '../../shared/format.dart';
import '../../shared/photos.dart' show newClientId;
import '../../shared/scan/scan_repository.dart';
import '../../shared/scan/scan_service.dart';
import '../../shared/scan/scan_widgets.dart';
import '../../shared/search_picker.dart';
import '../tutorial/targets.dart';
import 'inventory_common.dart';

/// Whether goods on their way should have arrived before today.
bool transferIsLate(WarehouseTransfer t, {DateTime? now}) {
  final due = t.expectedOn;
  if (due == null || t.status != 'in_transit') return false;
  final today = now ?? DateTime.now();
  return DateTime(
    due.year,
    due.month,
    due.day,
  ).isBefore(DateTime(today.year, today.month, today.day));
}

/// Counts the changes made on the screens of transfers. In the workspace those are tabs of their
/// own, so the list cannot wait for them to close.
class TransferChanges extends Notifier<int> {
  @override
  int build() => 0;

  void add() => state++;
}

final transferChangesProvider = NotifierProvider<TransferChanges, int>(
  TransferChanges.new,
);

/// Transfers between warehouses (ADR 0155), first those on their way.
class WarehouseTransfersPage extends ConsumerStatefulWidget {
  const WarehouseTransfersPage({super.key});

  @override
  ConsumerState<WarehouseTransfersPage> createState() =>
      _WarehouseTransfersPageState();
}

class _WarehouseTransfersPageState
    extends ConsumerState<WarehouseTransfersPage> {
  final _list = GlobalKey<EntityListState<WarehouseTransfer>>();
  String? _status = 'in_transit';
  String? _warehouse;

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final api = ref.watch(apiProvider);
    final warehouses = ref.watch(warehousesProvider).value ?? const [];
    ref.listen(transferChangesProvider, (_, _) => _list.currentState?.reload());
    return EntityList<WarehouseTransfer>(
      key: _list,
      title: l.transferTitle,
      load: (q, offset, limit) async {
        final page = await api.inventory.listWarehouseTransfers(
          status: _status,
          warehouseId: _warehouse,
          q: q,
          limit: limit,
          offset: offset,
        );
        return (page.items, page.total);
      },
      moreFilters: Wrap(
        spacing: 12,
        crossAxisAlignment: WrapCrossAlignment.center,
        children: [
          DropdownButton<String?>(
            key: const ValueKey('transfers-status'),
            value: _status,
            hint: Text(l.allStatuses),
            items: [
              DropdownMenuItem(value: null, child: Text(l.allStatuses)),
              for (final s in const [
                'draft',
                'in_transit',
                'done',
                'cancelled',
              ])
                DropdownMenuItem(value: s, child: Text(l.transferStatus(s))),
            ],
            onChanged: (s) {
              setState(() => _status = s);
              _list.currentState?.reload();
            },
          ),
          DropdownButton<String?>(
            value: _warehouse,
            hint: Text(l.stockAllWarehouses),
            items: [
              DropdownMenuItem(value: null, child: Text(l.stockAllWarehouses)),
              for (final w in warehouses)
                DropdownMenuItem(
                  value: w.id,
                  child: Text('${w.code} · ${w.name}'),
                ),
            ],
            onChanged: (v) {
              setState(() => _warehouse = v);
              _list.currentState?.reload();
            },
          ),
        ],
      ),
      columns: [
        EntityColumn(l.number, (t) => t.number, flex: 2),
        EntityColumn(
          l.stockWarehouses,
          (t) => '${t.fromWarehouseCode} → ${t.toWarehouseCode}',
          flex: 2,
        ),
        EntityColumn(l.status, (t) => l.transferStatus(t.status)),
        EntityColumn(
          l.whProgress,
          (t) => t.status == 'in_transit' || t.status == 'done'
              ? '${t.lineCount - t.openLineCount} / ${t.lineCount}'
              : '${t.lineCount}',
          numeric: true,
        ),
        EntityColumn(l.transferSent, (t) => date(t.sentAt)),
        EntityColumn(
          l.transferExpected,
          (t) => date(t.expectedOn),
          cell: (context, t) => Text(
            date(t.expectedOn),
            style: transferIsLate(t)
                ? TextStyle(
                    color: Theme.of(context).colorScheme.error,
                    fontWeight: FontWeight.bold,
                  )
                : null,
          ),
        ),
        EntityColumn(l.stockNote, (t) => t.note, flex: 2),
      ],
      createLabel: l.transferNew,
      createTargetId: 'transfer-new',
      onCreate: hasPermission(ref, 'inventory.write')
          ? () async {
              final created = await showDialog<String>(
                context: context,
                builder: (_) => const _TransferDialog(),
              );
              if (created == null || !context.mounted) return false;
              await context.push<bool>('/stock/transfers/$created');
              // A draft is not on its way yet: show it when coming back.
              if (mounted) setState(() => _status = null);
              return true;
            }
          : null,
      locationOf: (t) => '/stock/transfers/${t.id}',
      onOpen: (t) async =>
          await context.push<bool>('/stock/transfers/${t.id}') ?? true,
    );
  }
}

/// Makes a transfer without goods; they are added on its screen.
class _TransferDialog extends ConsumerStatefulWidget {
  const _TransferDialog();

  @override
  ConsumerState<_TransferDialog> createState() => _TransferDialogState();
}

class _TransferDialogState extends ConsumerState<_TransferDialog> {
  String? _from, _to;
  DateTime? _expected;
  final _note = TextEditingController();
  String? _error;
  bool _busy = false;

  /// The id of what was asked last, by its content: repeated as it is, it stays one transfer.
  (String, String)? _asked;

  @override
  void dispose() {
    _note.dispose();
    super.dispose();
  }

  Future<void> _create() async {
    final l = context.l10n;
    final (from, to) = (_from, _to);
    if (from == null || to == null || from == to) {
      setState(() => _error = l.transferTwoWarehouses);
      return;
    }
    final note = _note.text.trim();
    final content = [from, to, _expected, note].join('|');
    if (_asked?.$1 != content) _asked = (content, newClientId());
    setState(() {
      _busy = true;
      _error = null;
    });
    try {
      final d = await ref
          .read(apiProvider)
          .inventory
          .createWarehouseTransfer(
            body: NewWarehouseTransfer(
              id: _asked!.$2,
              fromWarehouseId: from,
              toWarehouseId: to,
              expectedOn: _expected,
              note: note,
              lines: const [],
            ),
          );
      if (mounted) Navigator.pop(context, d.transfer.id);
    } catch (e) {
      if (!mounted) return;
      setState(() {
        _error = errorMessage(e);
        _busy = false;
      });
    }
  }

  Future<void> _pickDate() async {
    final now = DateTime.now();
    final d = await showDatePicker(
      context: context,
      initialDate: _expected ?? now,
      firstDate: DateTime(now.year - 1),
      lastDate: DateTime(now.year + 5),
    );
    if (d != null && mounted) setState(() => _expected = d);
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    const gap = SizedBox(height: 12);
    final warehouses = [
      for (final w
          in ref.watch(warehousesProvider).value ?? const <Warehouse>[])
        if (w.active) w,
    ];
    Widget field(
      String key,
      String label,
      String? value,
      ValueChanged<String?> set,
    ) => DropdownButtonFormField<String>(
      key: ValueKey(key),
      initialValue: value,
      isExpanded: true,
      decoration: InputDecoration(labelText: label),
      items: [
        for (final w in warehouses)
          DropdownMenuItem(value: w.id, child: Text('${w.code} · ${w.name}')),
      ],
      onChanged: (v) => setState(() => set(v)),
    );
    return AlertDialog(
      title: Text(l.transferNew),
      content: SizedBox(
        width: 440,
        child: SingleChildScrollView(
          child: Column(
            mainAxisSize: MainAxisSize.min,
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              field('transfer-from', l.stockFrom, _from, (v) => _from = v),
              gap,
              field('transfer-to', l.stockTo, _to, (v) => _to = v),
              gap,
              OutlinedButton.icon(
                icon: const Icon(AppIcons.eventOutlined),
                label: Text(
                  _expected == null
                      ? l.transferExpected
                      : '${l.transferExpected}: ${date(_expected)}',
                ),
                onPressed: _pickDate,
              ),
              gap,
              TextField(
                controller: _note,
                decoration: InputDecoration(labelText: l.stockNote),
              ),
              if (_error != null) ...[
                gap,
                Text(
                  _error!,
                  style: TextStyle(color: Theme.of(context).colorScheme.error),
                ),
              ],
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
          id: 'transfer-create',
          child: FilledButton(
            key: const ValueKey('transfer-create'),
            onPressed: _busy ? null : _create,
            child: Text(l.transferNew),
          ),
        ),
      ],
    );
  }
}

/// Moves that were sent without a clear answer: what they were for, and how to send them again.
typedef _Unanswered = ({
  List<(WarehouseTransferLine, Decimal)> entered,
  Future<WarehouseTransferDetail> Function() send,
});

/// One transfer: a draft gets its goods and is sent; what is on its way is received, returned or
/// written off. Goods are scanned or entered by hand.
class WarehouseTransferScreen extends ConsumerStatefulWidget {
  const WarehouseTransferScreen({super.key, required this.id});
  final String id;

  @override
  ConsumerState<WarehouseTransferScreen> createState() =>
      _WarehouseTransferScreenState();
}

class _WarehouseTransferScreenState
    extends ConsumerState<WarehouseTransferScreen> {
  WarehouseTransferDetail? _d;
  List<Warehouse> _warehouses = const [];
  String? _error;
  ScanMessage? _message;
  bool _busy = false;
  bool _changed = false;

  /// A dialog is open: scans on the screen behind it are refused.
  bool _asking = false;

  /// Draft: the location the next goods are taken from.
  String? _from;

  /// On its way: the location the goods are received in, and what arrived per line.
  String? _into;
  final _arrived = <String, DecimalInputController>{};

  /// What was sent last and got no clear answer: perhaps it was booked, perhaps not. It is sent
  /// again as it was, with the same ids, before anything else is booked.
  _Unanswered? _unanswered;

  /// The change that is under way; scans wait for it.
  Future<bool>? _running;

  /// Scans are handled one after the other, in the order they came in.
  Future<void> _scans = Future.value();

  TradocraftApi get _api => ref.read(apiProvider);
  WarehouseTransfer get _transfer => _d!.transfer;
  bool get _isDraft => _d?.transfer.status == 'draft';
  bool get _onItsWay => _d?.transfer.status == 'in_transit';

  @override
  void initState() {
    super.initState();
    _load();
  }

  @override
  void dispose() {
    for (final c in _arrived.values) {
      c.dispose();
    }
    super.dispose();
  }

  List<Location> _locations(String warehouse) => [
    for (final w in _warehouses)
      if (w.id == warehouse)
        for (final x in w.locations)
          if (x.active) x,
  ];

  void _show(WarehouseTransferDetail d) {
    // An answer that was overtaken by a newer one.
    if (d.transfer.version < (_d?.transfer.version ?? 0)) return;
    _d = d;
    final from = _locations(d.transfer.fromWarehouseId);
    if (!from.any((x) => x.id == _from)) {
      _from = from.length == 1 ? from.single.id : null;
    }
    // Goods arrive at the receiving location (ADR 0154), when there is one.
    final into = _locations(d.transfer.toWarehouseId);
    if (!into.any((x) => x.id == _into)) {
      final receiving = [
        for (final x in into)
          if (x.purpose == 'receiving') x,
      ];
      _into = receiving.length == 1
          ? receiving.single.id
          : into.length == 1
          ? into.single.id
          : null;
    }
    // Only what is still on its way can be counted; for the rest nothing stays behind.
    final open = {
      if (d.transfer.status == 'in_transit')
        for (final x in d.lines)
          if (Decimal.parse(x.openQuantity) > Decimal.zero) x.id,
    };
    for (final id in open) {
      _arrived.putIfAbsent(id, DecimalInputController.new);
    }
    for (final id in _arrived.keys.toList()) {
      if (open.contains(id)) continue;
      final gone = _arrived.remove(id)!;
      // Its field is still on the screen until the next frame.
      WidgetsBinding.instance.addPostFrameCallback((_) => gone.dispose());
    }
  }

  Future<void> _load() async {
    setState(() => _error = null);
    try {
      final (d, warehouses) = await (
        _api.inventory.getWarehouseTransfer(id: widget.id),
        _api.inventory.listWarehouses(),
      ).wait;
      if (!mounted) return;
      setState(() {
        _warehouses = warehouses;
        _show(d);
      });
    } on ParallelWaitError<Object?, (AsyncError?, AsyncError?)> catch (e) {
      final cause = e.errors.$1?.error ?? e.errors.$2?.error ?? e;
      if (mounted) setState(() => _error = errorMessage(cause));
    }
  }

  void _fail(String text) =>
      setState(() => _message = ScanMessage.error(text).play());

  void _say(String text) =>
      setState(() => _message = ScanMessage.ok(text).play());

  /// Runs a change of the transfer and shows what it is afterwards; false when it failed. [failed]
  /// gets the error too.
  Future<bool> _run(
    Future<WarehouseTransferDetail> Function() action, {
    void Function(Object)? failed,
  }) {
    if (_busy) return Future.value(false);
    return _running = _change(action, failed);
  }

  Future<bool> _change(
    Future<WarehouseTransferDetail> Function() action,
    void Function(Object)? failed,
  ) async {
    final changes = ref.read(transferChangesProvider.notifier);
    setState(() {
      _busy = true;
      _error = null;
    });
    try {
      final d = await action();
      _changed = true;
      changes.add();
      if (mounted) setState(() => _show(d));
      return true;
    } catch (e) {
      failed?.call(e);
      if (mounted) setState(() => _error = errorMessage(e));
      return false;
    } finally {
      _busy = false;
      if (mounted) setState(() {});
    }
  }

  Future<T?> _ask<T>(WidgetBuilder builder) {
    _asking = true;
    return showDialog<T>(
      context: context,
      builder: builder,
    ).whenComplete(() => _asking = false);
  }

  Future<bool> _confirm(String title, String text) async =>
      await _ask<bool>(
        (context) => AlertDialog(
          title: Text(title),
          content: Text(text),
          actions: [
            TextButton(
              onPressed: () => Navigator.pop(context, false),
              child: Text(context.l10n.cancel),
            ),
            TutorialTarget(
              id: 'transfer-confirm',
              child: FilledButton(
                key: const ValueKey('transfer-confirm'),
                onPressed: () => Navigator.pop(context, true),
                child: Text(title),
              ),
            ),
          ],
        ),
      ) ??
      false;

  // ---- the draft ----

  static WarehouseTransferLineInput _asInput(
    WarehouseTransferLine x, {
    String? quantity,
  }) => WarehouseTransferLineInput(
    productId: x.productId,
    fromLocationId: x.fromLocationId,
    lotId: x.lotId,
    serialUnitId: x.serialUnitId,
    quantity: quantity ?? x.quantity,
  );

  /// A change of the draft on the screen. When somebody else changed it meanwhile, or the answer
  /// got lost, it shows how the draft is now, with the reason why nothing was done.
  Future<bool> _changeDraft(
    Future<WarehouseTransferDetail> Function() action,
  ) async {
    if (await _run(action)) return true;
    final reason = _error;
    if (!mounted) return false;
    await _load();
    if (mounted) setState(() => _error = reason ?? _error);
    return false;
  }

  Future<bool> _save(List<WarehouseTransferLineInput> lines) {
    final t = _transfer;
    return _changeDraft(
      () => _api.inventory.updateWarehouseTransfer(
        id: widget.id,
        body: WarehouseTransferChange(
          version: t.version,
          fromWarehouseId: t.fromWarehouseId,
          toWarehouseId: t.toWarehouseId,
          expectedOn: t.expectedOn,
          note: t.note,
          lines: lines,
        ),
      ),
    );
  }

  /// Adds goods to the draft: to the line that has the same ones, or on a new line.
  Future<bool> _add(WarehouseTransferLineInput goods) {
    var added = false;
    final lines = [
      for (final x in _d!.lines)
        if (goods.serialUnitId == null &&
            x.productId == goods.productId &&
            x.fromLocationId == goods.fromLocationId &&
            x.lotId == goods.lotId &&
            (added = true))
          _asInput(
            x,
            quantity:
                '${Decimal.parse(x.quantity) + Decimal.parse(goods.quantity)}',
          )
        else
          _asInput(x),
    ];
    return _save([...lines, if (!added) goods]);
  }

  Future<void> _addByHand() async {
    final goods = await _ask<WarehouseTransferLineInput>(
      (_) => _GoodsDialog(warehouse: _transfer.fromWarehouseId),
    );
    if (goods != null && mounted) await _add(goods);
  }

  Future<void> _send() async {
    final l = context.l10n;
    final t = _transfer;
    if (await _confirm(
      l.transferSend,
      l.transferSendAsk(t.fromWarehouseCode, t.toWarehouseCode),
    )) {
      await _changeDraft(
        () => _api.inventory.sendWarehouseTransfer(
          id: widget.id,
          body: WarehouseTransferSend(version: t.version),
        ),
      );
    }
  }

  Future<void> _cancel() async {
    final l = context.l10n;
    if (await _confirm(l.transferCancel, l.transferCancelAsk)) {
      await _run(() => _api.inventory.cancelWarehouseTransfer(id: widget.id));
    }
  }

  // ---- on its way ----

  /// What was entered per line; null (with a message) when something is wrong with it.
  List<(WarehouseTransferLine, Decimal)>? _entered() {
    final l = context.l10n;
    final entered = <(WarehouseTransferLine, Decimal)>[];
    for (final x in _d!.lines) {
      final c = _arrived[x.id];
      if (c == null || c.text.trim().isEmpty) continue;
      final quantity = Decimal.tryParse(c.decimal ?? '');
      if (quantity == null || quantity < Decimal.zero) {
        _fail('${x.productCode}: ${l.cfgInvalidNumber}');
        return null;
      }
      if (quantity == Decimal.zero) continue;
      if (quantity > Decimal.parse(x.openQuantity)) {
        _fail(l.transferTooMany(_amount(x, x.openQuantity), x.productCode));
        return null;
      }
      entered.add((x, quantity));
    }
    if (entered.isEmpty) {
      _fail(l.transferEnterQuantities);
      return null;
    }
    return entered;
  }

  String _amount(WarehouseTransferLine x, Object quantity) =>
      '${number('$quantity')} ${x.unit}';

  /// Books a step for what was entered, with a new id per move.
  Future<void> _book(
    List<(WarehouseTransferLine, Decimal)> entered,
    Future<WarehouseTransferDetail> Function(List<String> ids) send,
  ) {
    final ids = [for (final _ in entered) newClientId()];
    return _sendMoves((entered: entered, send: () => send(ids)));
  }

  Future<void> _sendMoves(_Unanswered moves) async {
    var clear = true;
    final done = await _run(
      moves.send,
      failed: (e) =>
          clear = e is DioException && (e.response?.statusCode ?? 500) < 500,
    );
    if (!mounted) return;
    setState(() {
      _unanswered = done || clear ? null : moves;
      if (!done) return;
      _message = null;
      // What was counted in the meantime stays.
      for (final (x, quantity) in moves.entered) {
        final c = _arrived[x.id];
        if (c == null) continue;
        final now = Decimal.tryParse(c.decimal ?? '');
        if (now == null) continue;
        c.text = now > quantity ? editableDecimal('${now - quantity}') : '';
      }
    });
  }

  List<TransferArrival> _arrivals(
    List<(WarehouseTransferLine, Decimal)> entered,
    List<String> ids,
    String Function(WarehouseTransferLine) place,
  ) => [
    for (final (i, (x, quantity)) in entered.indexed)
      TransferArrival(
        id: ids[i],
        lineId: x.id,
        quantity: '$quantity',
        locationId: place(x),
      ),
  ];

  Future<void> _receive() async {
    final into = _into;
    if (into == null) return _fail(context.l10n.transferChooseInto);
    final entered = _entered();
    if (entered == null) return;
    await _book(
      entered,
      (ids) => _api.inventory.receiveWarehouseTransfer(
        id: widget.id,
        body: TransferArrivals(entries: _arrivals(entered, ids, (_) => into)),
      ),
    );
  }

  Future<void> _return() async {
    final l = context.l10n;
    final entered = _entered();
    if (entered == null) return;
    if (!await _confirm(l.transferReturn, l.transferReturnAsk)) return;
    await _book(
      entered,
      (ids) => _api.inventory.returnWarehouseTransfer(
        id: widget.id,
        body: TransferArrivals(
          entries: _arrivals(entered, ids, (x) => x.fromLocationId),
        ),
      ),
    );
  }

  Future<void> _writeOff() async {
    final entered = _entered();
    if (entered == null) return;
    final note = await _ask<String>((_) => const _LossDialog());
    if (note == null) return;
    await _book(
      entered,
      (ids) => _api.inventory.writeOffWarehouseTransfer(
        id: widget.id,
        body: TransferLosses(
          note: note,
          entries: [
            for (final (i, (x, quantity)) in entered.indexed)
              TransferLoss(id: ids[i], lineId: x.id, quantity: '$quantity'),
          ],
        ),
      ),
    );
  }

  void _fillAll() => setState(() {
    for (final x in _d!.lines) {
      _arrived[x.id]?.text = editableDecimal(x.openQuantity);
    }
  });

  // ---- scanning ----

  void _onScan(ScanEvent event) {
    // At once: by its turn the dialog can be closed.
    if (_asking) return _fail(context.l10n.transferScanAgain);
    final status = _d?.transfer.status;
    // One that goes wrong does not stop the next.
    _scans = _scans.then((_) => _handleScan(event, status)).catchError((
      Object e,
    ) {
      if (mounted) _fail(errorMessage(e));
    });
  }

  /// Whether a scan can be handled, once a change that is under way is done. Heard when it cannot:
  /// a dialog is open, or the transfer was sent or finished since the scan.
  Future<bool> _ready(String? status) async {
    while (mounted && _busy) {
      await _running;
    }
    if (!mounted) return false;
    if (_asking || _d?.transfer.status != status) {
      _fail(context.l10n.transferScanAgain);
      return false;
    }
    return true;
  }

  Future<void> _handleScan(ScanEvent event, String? status) async {
    if (!await _ready(status) || !mounted) return;
    final l = context.l10n;
    final r = await ref.read(scanRepositoryProvider).resolve(event.code);
    if (!await _ready(status)) return;
    final places = r.matches.where((m) => m.kind == 'location').toList();
    final goods = r.matches
        .where((m) => const {'product', 'lot', 'serial_unit'}.contains(m.kind))
        .toList();
    if (places.length == 1 && goods.isEmpty) {
      return _scannedPlace(places.single);
    }
    if (places.isNotEmpty) return _fail(l.scanAmbiguous(event.code));
    if (goods.isEmpty) {
      return _fail(
        r.matches.isNotEmpty
            ? l.scanDoesNotFit(event.code)
            : (r.problem ?? l.scanNothingFound(event.code)),
      );
    }
    if (_onItsWay) return _scannedArrival(event.code, goods);
    if (goods.length > 1) return _fail(l.scanAmbiguous(event.code));
    await _scannedGoods(event.code, goods.single);
  }

  /// Where goods are taken from (a draft), or received (on its way).
  void _scannedPlace(ScanMatch m) {
    final l = context.l10n;
    final warehouse = _isDraft
        ? _transfer.fromWarehouseId
        : _transfer.toWarehouseId;
    final id = m.locationId;
    if (!_locations(warehouse).any((x) => x.id == id)) {
      return _fail(l.scanDoesNotFit(m.label));
    }
    if (_isDraft) {
      _from = id;
    } else {
      _into = id;
    }
    _say(l.scanLocationSet(m.label));
  }

  Future<void> _scannedGoods(String code, ScanMatch m) async {
    final l = context.l10n;
    if ((m.lotNumber != null && m.lotId == null) ||
        (m.serialNumber != null && m.serialUnitId == null)) {
      return _fail(l.scanNotInStock(code));
    }
    if (m.tracking == 'lot' && m.lotId == null) return _fail(l.whScanAnyLot);
    if (m.tracking == 'serial' && m.serialUnitId == null) {
      return _fail(l.whScanSerial);
    }
    final serial = m.serialUnitId != null;
    if (serial && _d!.lines.any((x) => x.serialUnitId == m.serialUnitId)) {
      return _fail(l.transferAlreadyOnIt(code));
    }
    // A serial unit is where the stock says it is; other goods are at the place scanned last.
    final from = serial ? m.locationId : _from;
    if (serial &&
        !_locations(_transfer.fromWarehouseId).any((x) => x.id == from)) {
      return _fail(l.scanNotInStock(code));
    }
    if (from == null) return _fail(l.transferScanFrom);
    final saved = await _add(
      WarehouseTransferLineInput(
        productId: m.productId!,
        fromLocationId: from,
        lotId: m.lotId,
        serialUnitId: m.serialUnitId,
        quantity: serial ? '1' : m.quantity ?? '1',
      ),
    );
    if (!mounted) return;
    if (saved) return _say(m.label);
    // Heard as a refused scan, and shown where the scans are.
    final problem = _error;
    _error = null;
    if (problem != null) _fail(problem);
  }

  void _scannedArrival(String code, List<ScanMatch> goods) {
    final l = context.l10n;
    final fits = [
      for (final x in _d!.lines)
        for (final m in goods)
          if (m.productId == x.productId &&
              (m.lotNumber == null || m.lotId == x.lotId) &&
              (m.serialNumber == null || m.serialUnitId == x.serialUnitId))
            (x, m),
    ];
    if (fits.isEmpty) return _fail(l.transferNotOnIt(code));
    if (fits.map((f) => f.$1.productId).toSet().length > 1) {
      return _fail(l.scanAmbiguous(code));
    }
    // A code of the product alone does not say which lot or unit it is.
    final (first, match) = fits.first;
    if (first.tracking == 'serial' && match.serialUnitId == null) {
      return _fail(l.whScanSerial);
    }
    if (first.tracking == 'lot' &&
        match.lotId == null &&
        fits.map((f) => f.$1.lotId).toSet().length > 1) {
      return _fail(l.whScanAnyLot);
    }
    final quantity = Decimal.parse(match.quantity ?? '1');
    Decimal counted(WarehouseTransferLine x) =>
        Decimal.tryParse(_arrived[x.id]?.decimal ?? '') ?? Decimal.zero;
    // The same goods can be on several lines, taken from different places.
    final room = fits
        .where(
          (f) => counted(f.$1) + quantity <= Decimal.parse(f.$1.openQuantity),
        )
        .firstOrNull;
    if (room == null) {
      final open = fits.fold(
        Decimal.zero,
        (sum, f) => sum + Decimal.parse(f.$1.openQuantity),
      );
      return _fail(l.transferTooMany(_amount(first, open), first.productCode));
    }
    final x = room.$1;
    final now = counted(x) + quantity;
    _arrived[x.id]!.text = editableDecimal('$now');
    _say(
      l.transferCounted(
        match.label,
        _amount(x, now),
        _amount(x, x.openQuantity),
      ),
    );
  }

  // ---- build ----

  Widget _place(String key, String label, String warehouse, String? value) {
    final places = _locations(warehouse);
    return SizedBox(
      width: 320,
      child: DropdownButtonFormField<String>(
        key: ValueKey('$key-$value'),
        initialValue: places.any((x) => x.id == value) ? value : null,
        isExpanded: true,
        decoration: InputDecoration(labelText: label),
        items: [
          for (final x in places)
            DropdownMenuItem(
              value: x.id,
              child: Text(x.name.isEmpty ? x.code : '${x.code} · ${x.name}'),
            ),
        ],
        onChanged: _busy
            ? null
            : (v) => setState(() => _isDraft ? _from = v : _into = v),
      ),
    );
  }

  Widget _line(WarehouseTransferLine x, bool canWrite) {
    final l = context.l10n;
    final open = Decimal.parse(x.openQuantity) > Decimal.zero;
    String? part(String label, String quantity) =>
        Decimal.parse(quantity) > Decimal.zero
        ? '$label ${_amount(x, quantity)}'
        : null;
    return ListTile(
      key: ValueKey('transfer-line-${x.id}'),
      leading: Icon(
        _transfer.sentAt != null && !open
            ? AppIcons.checkCircle
            : AppIcons.inventory2,
      ),
      title: Text('${_amount(x, x.quantity)} ${x.productCode}'),
      subtitle: Text(
        [
          x.productName,
          if (x.lotNumber != null) '${l.stockLot} ${x.lotNumber}',
          if (x.serialNumber != null) '${l.serialNumber} ${x.serialNumber}',
          x.fromLocation,
          ?part(l.transferReceived, x.receivedQuantity),
          ?part(l.transferReturned, x.returnedQuantity),
          ?part(l.transferLost, x.lostQuantity),
          if (_onItsWay) ?part(l.transferStatusInTransit, x.openQuantity),
        ].join(' · '),
      ),
      trailing: !canWrite
          ? null
          : _isDraft
          ? IconButton(
              tooltip: l.remove,
              icon: const Icon(AppIcons.delete),
              onPressed: _busy
                  ? null
                  : () => _save([
                      for (final y in _d!.lines)
                        if (y.id != x.id) _asInput(y),
                    ]),
            )
          : _onItsWay && open
          ? SizedBox(
              width: 120,
              child: DecimalField(
                fieldKey: ValueKey('transfer-quantity-${x.id}'),
                controller: _arrived[x.id]!,
                textAlign: TextAlign.end,
                decoration: InputDecoration(
                  labelText: l.quantity,
                  suffixText: x.unit,
                  isDense: true,
                ),
              ),
            )
          : null,
    );
  }

  List<Widget> _actions(bool canAdmin) {
    final l = context.l10n;
    VoidCallback? unlessBusy(VoidCallback f) => _busy ? null : f;
    if (_isDraft) {
      return [
        TutorialTarget(
          id: 'transfer-send',
          child: FilledButton.icon(
            key: const ValueKey('transfer-send'),
            icon: const Icon(AppIcons.localShipping),
            label: Text(l.transferSend),
            onPressed: _d!.lines.isEmpty ? null : unlessBusy(_send),
          ),
        ),
        TutorialTarget(
          id: 'transfer-add',
          child: OutlinedButton.icon(
            key: const ValueKey('transfer-add'),
            icon: const Icon(AppIcons.add),
            label: Text(l.transferAdd),
            onPressed: unlessBusy(_addByHand),
          ),
        ),
        TextButton(
          onPressed: unlessBusy(_cancel),
          child: Text(l.transferCancel),
        ),
      ];
    }
    final unanswered = _unanswered;
    if (unanswered != null) {
      return [
        FilledButton.icon(
          key: const ValueKey('transfer-retry'),
          icon: const Icon(AppIcons.refresh),
          label: Text(l.retry),
          onPressed: unlessBusy(() => _sendMoves(unanswered)),
        ),
        Text(l.transferUnanswered),
      ];
    }
    return [
      TutorialTarget(
        id: 'transfer-receive',
        child: FilledButton.icon(
          key: const ValueKey('transfer-receive'),
          icon: const Icon(AppIcons.moveToInbox),
          label: Text(l.stockReceive),
          onPressed: unlessBusy(_receive),
        ),
      ),
      TutorialTarget(
        id: 'transfer-all',
        child: OutlinedButton.icon(
          key: const ValueKey('transfer-all'),
          icon: const Icon(AppIcons.checkCircle),
          label: Text(l.transferEverything),
          onPressed: unlessBusy(_fillAll),
        ),
      ),
      TextButton(
        key: const ValueKey('transfer-return'),
        onPressed: unlessBusy(_return),
        child: Text(l.transferReturn),
      ),
      if (canAdmin)
        TextButton(
          key: const ValueKey('transfer-write-off'),
          onPressed: unlessBusy(_writeOff),
          child: Text(l.transferWriteOff),
        ),
    ];
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final theme = Theme.of(context);
    final canWrite = hasPermission(ref, 'inventory.write');
    final canAdmin = hasPermission(ref, 'inventory.admin');
    final d = _d;
    if (d == null) {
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
    final t = d.transfer;
    final active = canWrite && (_isDraft || _onItsWay);
    return ScanListener(
      onScan: active ? _onScan : (_) {},
      child: Scaffold(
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
                      : context.go('/stock/transfers'),
                  icon: const Icon(AppIcons.arrowBack),
                ),
                Text(t.number, style: theme.textTheme.headlineSmall),
                Chip(
                  label: Text(l.transferStatus(t.status)),
                  visualDensity: VisualDensity.compact,
                ),
                IconButton(
                  tooltip: l.offlineReload,
                  icon: const Icon(AppIcons.refresh),
                  onPressed: _busy ? null : _load,
                ),
              ],
            ),
            Wrap(
              children: [
                InfoItem(
                  l.stockFrom,
                  '${t.fromWarehouseCode} · ${t.fromWarehouseName}',
                ),
                InfoItem(
                  l.stockTo,
                  '${t.toWarehouseCode} · ${t.toWarehouseName}',
                ),
                if (t.expectedOn != null)
                  InfoItem(l.transferExpected, date(t.expectedOn)),
                if (t.sentAt != null)
                  InfoItem(
                    l.transferSent,
                    [date(t.sentAt), ?t.sentByName].join(' · '),
                  ),
                if (t.note.isNotEmpty) InfoItem(l.stockNote, t.note),
              ],
            ),
            if (transferIsLate(t))
              Text(
                l.transferLate,
                key: const ValueKey('transfer-late'),
                style: TextStyle(color: theme.colorScheme.error),
              ),
            if (_error != null)
              Text(_error!, style: TextStyle(color: theme.colorScheme.error)),
            if (active) ...[
              const SizedBox(height: 12),
              ScanField(
                message: _message?.error == false ? _message!.text : null,
                error: _message?.error == true ? _message!.text : null,
              ),
              const SizedBox(height: 12),
              Align(
                alignment: AlignmentDirectional.centerStart,
                child: _isDraft
                    ? _place(
                        'transfer-from',
                        l.transferTakenFrom,
                        t.fromWarehouseId,
                        _from,
                      )
                    : _place(
                        'transfer-into',
                        l.transferReceiveInto,
                        t.toWarehouseId,
                        _into,
                      ),
              ),
              const SizedBox(height: 12),
              Wrap(
                spacing: 8,
                runSpacing: 8,
                crossAxisAlignment: WrapCrossAlignment.center,
                children: _actions(canAdmin),
              ),
            ],
            const Divider(height: 32),
            if (d.lines.isEmpty)
              Text(l.transferNoGoods, key: const ValueKey('transfer-no-goods')),
            for (final x in d.lines) _line(x, active),
          ],
        ),
      ),
    );
  }
}

/// Chooses goods from the stock of a warehouse, for who does not scan them.
class _GoodsDialog extends ConsumerStatefulWidget {
  const _GoodsDialog({required this.warehouse});
  final String warehouse;

  @override
  ConsumerState<_GoodsDialog> createState() => _GoodsDialogState();
}

class _GoodsDialogState extends ConsumerState<_GoodsDialog> {
  Product? _product;
  List<StockRow>? _rows;
  StockRow? _row;
  String? _unit;
  String? _error;
  final _quantity = DecimalInputController();

  @override
  void dispose() {
    _quantity.dispose();
    super.dispose();
  }

  Future<void> _choose(Product p) async {
    setState(() {
      _product = p;
      _rows = null;
      _row = null;
      _unit = null;
      _error = null;
    });
    try {
      final page = await ref
          .read(apiProvider)
          .inventory
          .listStock(
            productId: p.id,
            warehouseId: widget.warehouse,
            limit: 200,
          );
      if (!mounted || _product?.id != p.id) return;
      setState(() {
        _rows = page.items;
        _row = page.items.length == 1 ? page.items.single : null;
      });
    } catch (e) {
      if (mounted && _product?.id == p.id) {
        setState(() => _error = errorMessage(e));
      }
    }
  }

  void _done() {
    final l = context.l10n;
    final (p, row) = (_product, _row);
    final serial = p?.tracking == 'serial';
    final quantity = serial
        ? Decimal.one
        : Decimal.tryParse(_quantity.decimal ?? '');
    if (p == null || quantity == null || quantity <= Decimal.zero) {
      return setState(() => _error = l.stockProductQuantityRequired);
    }
    if (row == null) return setState(() => _error = l.transferChooseFrom);
    if (serial && _unit == null) {
      return setState(() => _error = l.whScanSerial);
    }
    Navigator.pop(
      context,
      WarehouseTransferLineInput(
        productId: p.id,
        fromLocationId: row.locationId,
        lotId: row.lotId,
        serialUnitId: _unit,
        quantity: '$quantity',
      ),
    );
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final api = ref.read(apiProvider);
    const gap = SizedBox(height: 12);
    final p = _product;
    final rows = _rows;
    return AlertDialog(
      title: Text(l.transferAdd),
      content: SizedBox(
        width: 460,
        child: SingleChildScrollView(
          child: Column(
            mainAxisSize: MainAxisSize.min,
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              SearchPicker<Product>(
                label: l.product,
                display: (p) => '${p.code} · ${p.name}',
                search: (q) async => (await api.products.listProducts(
                  q: q,
                  limit: 20,
                  active: true,
                )).items.where((p) => p.productType != 'service').toList(),
                onSelected: _choose,
              ),
              if (p != null && rows != null && rows.isEmpty) ...[
                gap,
                Text(l.transferNoStock(p.code)),
              ],
              if (p != null && rows != null && rows.isNotEmpty) ...[
                gap,
                DropdownButtonFormField<StockRow>(
                  key: ValueKey('goods-from-${p.id}'),
                  initialValue: _row,
                  isExpanded: true,
                  decoration: InputDecoration(labelText: l.transferTakenFrom),
                  items: [
                    for (final r in rows)
                      DropdownMenuItem(
                        value: r,
                        child: Text(
                          [
                            r.location,
                            if (r.lotNumber != null)
                              '${l.stockLot} ${r.lotNumber}',
                            '${number(r.onHand)} ${r.unit}',
                          ].join(' · '),
                        ),
                      ),
                  ],
                  onChanged: (v) => setState(() => _row = v),
                ),
                gap,
                if (p.tracking == 'serial')
                  SearchPicker<SerialUnit>(
                    key: ValueKey('goods-serial-${p.id}'),
                    label: l.serialNumber,
                    display: (s) => s.serialNumber,
                    search: (q) async => (await api.engineering.listSerials(
                      productId: p.id,
                      q: q,
                      status: 'in_stock',
                      limit: 20,
                    )).items,
                    onSelected: (s) => _unit = s.id,
                  )
                else
                  DecimalField(
                    fieldKey: const ValueKey('goods-quantity'),
                    controller: _quantity,
                    decoration: InputDecoration(
                      labelText: l.quantity,
                      suffixText: p.unit,
                    ),
                  ),
              ],
              if (_error != null) ...[
                gap,
                Text(
                  _error!,
                  style: TextStyle(color: Theme.of(context).colorScheme.error),
                ),
              ],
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
          id: 'goods-add',
          child: FilledButton(
            key: const ValueKey('goods-add'),
            onPressed: _done,
            child: Text(l.transferAdd),
          ),
        ),
      ],
    );
  }
}

/// Asks what happened to goods that are written off.
class _LossDialog extends StatefulWidget {
  const _LossDialog();

  @override
  State<_LossDialog> createState() => _LossDialogState();
}

class _LossDialogState extends State<_LossDialog> {
  final _note = TextEditingController();

  @override
  void dispose() {
    _note.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    return AlertDialog(
      title: Text(l.transferWriteOff),
      content: SizedBox(
        width: 440,
        child: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            Text(l.transferWriteOffHelp),
            const SizedBox(height: 12),
            TextField(
              key: const ValueKey('transfer-loss-note'),
              controller: _note,
              autofocus: true,
              decoration: InputDecoration(labelText: l.transferLossNote),
              onChanged: (_) => setState(() {}),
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
          key: const ValueKey('transfer-loss-confirm'),
          onPressed: _note.text.trim().isEmpty
              ? null
              : () => Navigator.pop(context, _note.text.trim()),
          child: Text(l.transferWriteOff),
        ),
      ],
    );
  }
}
