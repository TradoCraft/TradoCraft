import 'package:decimal/decimal.dart';
import 'package:dio/dio.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';

import '../../app/api.dart';
import '../../app/session.dart';
import '../../l10n/l10n.dart';
import '../../shared/app_icons.dart';
import '../../shared/decimal_field.dart';
import '../../shared/format.dart';
import '../../shared/photos.dart' show newClientId;
import '../../shared/scan/scan_repository.dart';
import '../../shared/scan/scan_service.dart';
import '../../shared/scan/scan_widgets.dart';
import 'inventory_common.dart';

/// Goods to bring from one storage location to one picking location.
typedef _Task = ({ReplenishmentLine line, ReplenishmentProposal from});

/// A move that was sent without a clear answer yet, and what it says when it is done.
typedef _Unanswered = ({ReplenishmentInput body, String done});

/// Who sent it, and for which company. The person as the server knows them: signing in again with
/// another token does not lose the move.
typedef _Sender = ({String server, String? user, String? company});

/// The moves without a clear answer. They outlive the page: leaving it and coming back does not
/// make a new move of one that may be booked already.
class _UnansweredMoves extends Notifier<Map<_Sender, _Unanswered>> {
  @override
  Map<_Sender, _Unanswered> build() => const {};

  void add(_Sender sender, _Unanswered move) =>
      state = {...state, sender: move};

  void answered(_Sender sender, _Unanswered move) {
    if (state[sender]?.body.id != move.body.id) return;
    state = {...state}..remove(sender);
  }
}

final _unansweredProvider =
    NotifierProvider<_UnansweredMoves, Map<_Sender, _Unanswered>>(
      _UnansweredMoves.new,
    );

/// Fills the picking locations that are below their minimum (ADR 0156): scan the goods in storage,
/// then the picking location. Everything can be done by hand too.
class ReplenishmentPage extends ConsumerStatefulWidget {
  const ReplenishmentPage({super.key});

  @override
  ConsumerState<ReplenishmentPage> createState() => _ReplenishmentPageState();
}

class _ReplenishmentPageState extends ConsumerState<ReplenishmentPage> {
  List<Warehouse> _warehouses = const [];
  String? _warehouse;
  ReplenishmentList? _list;
  String? _error;
  ScanMessage? _message;
  bool _busy = false;

  /// The goods that are being brought, by [_key].
  String? _selected;
  String? _unit;
  final _quantity = DecimalInputController();

  /// The list is from before the last move, so nothing is booked with it.
  bool _stale = false;

  /// Counts the loads: only the last one is shown.
  int _loads = 0;

  /// Counts the starts, for the same reason.
  int _starts = 0;

  /// Counts the moves that were sent.
  int _sends = 0;

  /// Without a user while the server has not said yet who that is.
  _Sender get _sender {
    final me = ref.read(meProvider);
    final known = me.isLoading ? null : me.value;
    return (
      server: ref.read(sessionProvider).serverUrl,
      user: known?.userId,
      company: known?.company.id,
    );
  }

  /// Perhaps booked, perhaps not: it is sent again as it was before anything else is.
  _Unanswered? get _unanswered => ref.read(_unansweredProvider)[_sender];

  /// Whether goods can be chosen and booked now.
  bool get _ready =>
      !_busy &&
      !_stale &&
      _error == null &&
      _list != null &&
      _sender.user != null &&
      _unanswered == null;

  /// Scans are handled one after the other, in the order they came in.
  Future<void> _scans = Future.value();

  static String _key(_Task t) =>
      '${t.line.levelId}|${t.from.locationId}|${t.from.lotId ?? ''}';

  List<_Task> get _tasks => [
    for (final line in _list?.lines ?? const <ReplenishmentLine>[])
      for (final from in line.proposals) (line: line, from: from),
  ];

  _Task? get _task => _tasks.where((t) => _key(t) == _selected).firstOrNull;

  String _amount(ReplenishmentLine l, Object quantity) =>
      '${number('$quantity')} ${l.unit}';

  @override
  void initState() {
    super.initState();
    _start();
  }

  @override
  void dispose() {
    _quantity.dispose();
    super.dispose();
  }

  /// Another server, person or company: nothing of the one before is left.
  void _restart() {
    _loads++;
    setState(() {
      _warehouses = const [];
      _warehouse = null;
      _list = null;
      _message = null;
      _select(null);
    });
    _start();
  }

  Future<void> _start() async {
    final start = ++_starts;
    setState(() => _error = null);
    try {
      await ref.read(meProvider.future);
      if (!mounted || start != _starts) return;
      final all = await ref.read(apiProvider).inventory.listWarehouses();
      if (!mounted || start != _starts) return;
      _warehouses = [
        for (final w in all)
          if (w.active) w,
      ];
      _warehouse ??=
          (_warehouses
                      .where(
                        (w) => w.locations.any(
                          (l) => l.active && l.purpose == 'picking',
                        ),
                      )
                      .firstOrNull ??
                  _warehouses.firstOrNull)
              ?.id;
      await _load();
    } catch (e) {
      if (mounted && start == _starts) {
        setState(() => _error = errorMessage(e));
      }
    }
  }

  Future<void> _load() async {
    final warehouse = _warehouse;
    final load = ++_loads;
    if (warehouse == null) {
      setState(() {});
      return;
    }
    try {
      final list = await ref
          .read(apiProvider)
          .inventory
          .replenishmentList(warehouseId: warehouse);
      // Another warehouse may have been chosen meanwhile, or a later load started.
      if (!mounted || load != _loads) return;
      setState(() {
        _error = null;
        _stale = false;
        _list = list;
        _select(_task);
      });
    } catch (e) {
      if (mounted && load == _loads) {
        setState(() => _error = errorMessage(e));
      }
    }
  }

  void _select(_Task? task) {
    _selected = task == null ? null : _key(task);
    _unit = null;
    _quantity.text = task == null
        ? ''
        : task.line.tracking == 'serial'
        ? '1'
        : editableDecimal(task.from.quantity);
  }

  void _fail(String text) =>
      setState(() => _message = ScanMessage.error(text).play());

  Future<void> _move(_Task t) async {
    if (!_ready) return;
    final l = context.l10n;
    final quantity = Decimal.tryParse(_quantity.decimal ?? '');
    if (quantity == null || quantity <= Decimal.zero) {
      return _fail(l.cfgInvalidNumber);
    }
    if (t.line.tracking == 'serial' && _unit == null) {
      return _fail(l.whScanSerial);
    }
    await _send((
      body: ReplenishmentInput(
        id: newClientId(),
        productId: t.line.productId,
        fromLocationId: t.from.locationId,
        toLocationId: t.line.locationId,
        quantity: '$quantity',
        lotId: t.from.lotId,
        serialUnitId: _unit,
      ),
      done: l.replenishDone(
        '${_amount(t.line, quantity)} ${t.line.productCode}',
        t.line.location,
      ),
    ));
  }

  Future<void> _send(_Unanswered move, {bool again = false}) async {
    final moves = ref.read(_unansweredProvider.notifier);
    final sender = _sender;
    _sends++;
    setState(() => _busy = true);
    moves.add(sender, move);
    try {
      await ref.read(apiProvider).inventory.replenish(body: move.body);
      moves.answered(sender, move);
      if (!mounted) return;
      setState(() {
        _stale = true;
        _message = ScanMessage.ok(move.done).play();
      });
      await _load();
    } catch (e) {
      final status = e is DioException ? e.response?.statusCode ?? 500 : 500;
      // These say nothing about whether an earlier try was booked: the server did not look.
      final refused =
          status < 500 &&
          !const {401, 408, 429}.contains(status) &&
          !(again && status == 403);
      if (refused) moves.answered(sender, move);
      if (mounted) _fail(errorMessage(e));
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  // ---- scanning ----

  void _onScan(ScanEvent event) {
    // At once: by its turn the move is booked, and it would book another one.
    if (_busy || _unanswered != null) {
      return _fail(context.l10n.transferScanAgain);
    }
    final sends = _sends;
    // One that goes wrong does not stop the next.
    _scans = _scans.then((_) => _handleScan(event, sends)).catchError((
      Object e,
    ) {
      if (mounted) _fail(errorMessage(e));
    });
  }

  /// `sends` is what [_sends] was when the scan came in.
  Future<void> _handleScan(ScanEvent event, int sends) async {
    if (!mounted) return;
    final l = context.l10n;
    // A move is under way or its answer got lost, the scan was meant for the one before, or
    // there is no list that can be trusted.
    if (!_ready || sends != _sends) return _fail(l.transferScanAgain);
    final warehouse = _warehouse;
    final r = await ref.read(scanRepositoryProvider).resolve(event.code);
    // Another warehouse may have been chosen meanwhile.
    if (!mounted || warehouse != _warehouse) return;
    if (!_ready || sends != _sends) return _fail(l.transferScanAgain);
    const goods = {'product', 'lot', 'serial_unit'};
    final location = r.matches
        .where((m) => m.kind == 'location')
        .map((m) => m.locationId)
        .firstOrNull;
    if (location != null) {
      // A place books the move, so it has to be a place and nothing else.
      return r.matches.any((m) => goods.contains(m.kind))
          ? _fail(l.scanAmbiguous(event.code))
          : _scannedPlace(event.code, location);
    }
    final fits = [
      for (final t in _tasks)
        for (final m in r.matches)
          if (goods.contains(m.kind) &&
              m.productId == t.line.productId &&
              (m.lotNumber == null || m.lotId == t.from.lotId) &&
              (m.serialNumber == null && m.serialUnitId == null ||
                  t.from.serialUnits.any((u) => u.id == m.serialUnitId)))
            (t, m.serialUnitId),
    ];
    if (fits.isEmpty) {
      return _fail(
        r.matches.isNotEmpty
            ? l.replenishNotHere(event.code)
            : (r.problem ?? l.scanNothingFound(event.code)),
      );
    }
    // What is being brought, when the code fits that too; otherwise the first to do.
    final (task, unit) =
        fits.where((x) => _key(x.$1) == _selected).firstOrNull ?? fits.first;
    if (fits.any((x) => x.$1.line.productId != task.line.productId)) {
      return _fail(l.scanAmbiguous(event.code));
    }
    setState(() {
      if (_key(task) != _selected) _select(task);
      if (unit != null) _unit = unit;
      _message = ScanMessage.ok(
        l.replenishTake(
          task.line.productCode,
          task.from.location,
          task.line.location,
        ),
      ).play();
    });
  }

  /// The picking location books the move; a storage location shows what to take there.
  Future<void> _scannedPlace(String code, String id) async {
    final l = context.l10n;
    final task = _task;
    if (task != null && task.line.locationId == id) return _move(task);
    final here = [
      // The same goods for another picking location: how much goes there is shown first.
      if (task != null)
        for (final t in _tasks)
          if (t.line.locationId == id &&
              t.line.productId == task.line.productId &&
              t.from.locationId == task.from.locationId &&
              t.from.lotId == task.from.lotId)
            t,
      for (final t in _tasks)
        if (t.from.locationId == id) t,
    ];
    if (here.isEmpty) {
      return _fail(
        task == null && _tasks.any((t) => t.line.locationId == id)
            ? l.putAwayGoodsFirst
            : l.replenishNotHere(code),
      );
    }
    if (here.any((t) => _key(t) == _selected)) return;
    setState(() {
      _select(here.first);
      _message = ScanMessage.ok(
        l.replenishTake(
          here.first.line.productCode,
          here.first.from.location,
          here.first.line.location,
        ),
      ).play();
    });
  }

  // ---- build ----

  Widget _tile(_Task t) {
    final l = context.l10n;
    final canWrite = hasPermission(ref, 'inventory.write');
    return ListTile(
      key: ValueKey('replenish-${_key(t)}'),
      minTileHeight: 56,
      leading: const Icon(AppIcons.inventory2),
      title: Text('${_amount(t.line, t.from.quantity)} ${t.line.productCode}'),
      subtitle: Text(
        [
          t.line.productName,
          if (t.from.lotNumber != null) '${l.deliveryLot} ${t.from.lotNumber}',
          if (t.from.expiryDate != null)
            '${l.stockExpiry} ${date(t.from.expiryDate)}',
          '${t.from.location} → ${t.line.location}',
        ].join(' · '),
      ),
      onTap: !_ready || !canWrite
          ? null
          : () => setState(() {
              _message = null;
              _select(t);
            }),
    );
  }

  /// A location that storage cannot fill, or not completely.
  Widget _short(ReplenishmentLine x) {
    final l = context.l10n;
    return ListTile(
      key: ValueKey('replenish-short-${x.levelId}'),
      leading: Icon(
        AppIcons.warningAmber,
        color: Theme.of(context).colorScheme.error,
      ),
      title: Text('${x.location}: ${x.productCode}'),
      subtitle: Text(
        [
          l.replenishHolds(_amount(x, x.onHand), _amount(x, x.minQuantity)),
          x.noRoom ? l.replenishNoRoom : l.replenishNoStock,
        ].join(' · '),
      ),
    );
  }

  Widget _current(_Task t) {
    final l = context.l10n;
    final theme = Theme.of(context);
    final x = t.line;
    return Card(
      key: const ValueKey('replenish-current'),
      child: Padding(
        padding: const EdgeInsets.all(16),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            Text(x.productCode, style: theme.textTheme.headlineSmall),
            Text(x.productName, style: theme.textTheme.titleMedium),
            if (t.from.lotNumber != null)
              Text(
                '${l.deliveryLot} ${t.from.lotNumber}',
                style: theme.textTheme.titleLarge,
              ),
            Text(
              '${t.from.location} → ${x.location}',
              style: theme.textTheme.titleLarge,
            ),
            Text(
              l.replenishHolds(_amount(x, x.onHand), _amount(x, x.minQuantity)),
            ),
            const SizedBox(height: 12),
            if (x.tracking == 'serial')
              DropdownButtonFormField<String>(
                key: ValueKey('replenish-unit-$_unit'),
                initialValue: _unit,
                isExpanded: true,
                decoration: InputDecoration(labelText: l.deliverySerial),
                items: [
                  for (final u in t.from.serialUnits)
                    DropdownMenuItem(value: u.id, child: Text(u.serialNumber)),
                ],
                onChanged: _busy ? null : (v) => setState(() => _unit = v),
              )
            else
              DecimalField(
                fieldKey: const ValueKey('replenish-quantity'),
                controller: _quantity,
                decoration: InputDecoration(
                  labelText: l.quantity,
                  suffixText: x.unit,
                ),
              ),
            const SizedBox(height: 16),
            FilledButton(
              key: const ValueKey('replenish-confirm'),
              style: FilledButton.styleFrom(
                minimumSize: const Size.fromHeight(64),
                textStyle: theme.textTheme.titleLarge,
              ),
              onPressed: _ready ? () => _move(t) : null,
              child: Text(l.replenishConfirm),
            ),
          ],
        ),
      ),
    );
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final canWrite = hasPermission(ref, 'inventory.write');
    final list = _list;
    final task = canWrite ? _task : null;
    ref.watch(meProvider);
    ref.listen(
      sessionProvider.select(
        (s) => (s.serverUrl, s.devUser, s.credentialKey, s.companyId),
      ),
      (before, now) {
        // At first the server chooses the company; naming it changes nothing.
        if (before != (now.$1, now.$2, now.$3, null)) _restart();
      },
    );
    ref.listen(_unansweredProvider, (before, now) {
      // The answer to a move that was sent before this page was opened: the list is from before it.
      if (_busy || before?[_sender] == null || now[_sender] != null) return;
      setState(() => _stale = true);
      _load();
    });
    // While it is under way there is nothing to do about it.
    final unanswered = _busy ? null : ref.watch(_unansweredProvider)[_sender];
    final short = [
      for (final x in list?.lines ?? const <ReplenishmentLine>[])
        if (x.proposals.fold(
              Decimal.zero,
              (sum, p) => sum + Decimal.parse(p.quantity),
            ) <
            Decimal.parse(x.quantity))
          x,
    ];
    return ScanListener(
      onScan: canWrite ? _onScan : (_) {},
      child: Scaffold(
        body: ListView(
          padding: const EdgeInsets.all(16),
          children: [
            Wrap(
              spacing: 12,
              runSpacing: 8,
              crossAxisAlignment: WrapCrossAlignment.center,
              children: [
                IconButton(
                  tooltip: MaterialLocalizations.of(context).backButtonTooltip,
                  onPressed: () =>
                      context.canPop() ? context.pop() : context.go('/stock'),
                  icon: const Icon(AppIcons.arrowBack),
                ),
                Text(
                  l.replenishTitle,
                  style: Theme.of(context).textTheme.headlineSmall,
                ),
                if (_warehouses.length > 1)
                  DropdownButton<String>(
                    key: const ValueKey('replenish-warehouse'),
                    value: _warehouse,
                    items: [
                      for (final w in _warehouses)
                        DropdownMenuItem(
                          value: w.id,
                          child: Text('${w.code} · ${w.name}'),
                        ),
                    ],
                    onChanged: _busy || unanswered != null
                        ? null
                        : (v) {
                            setState(() {
                              _warehouse = v;
                              _list = null;
                              _message = null;
                              _select(null);
                            });
                            _load();
                          },
                  ),
                IconButton(
                  tooltip: l.offlineReload,
                  icon: const Icon(AppIcons.refresh),
                  onPressed: _busy ? null : _start,
                ),
                OutlinedButton.icon(
                  key: const ValueKey('replenish-levels'),
                  icon: const Icon(AppIcons.settings),
                  label: Text(l.replenishLevels),
                  onPressed: () async {
                    await context.push(
                      '/stock/replenishment/levels'
                      '${_warehouse == null ? '' : '?warehouse=$_warehouse'}',
                    );
                    if (mounted) await _load();
                  },
                ),
              ],
            ),
            const SizedBox(height: 12),
            if (unanswered != null) ...[
              Text(l.transferUnanswered),
              const SizedBox(height: 8),
              Align(
                alignment: AlignmentDirectional.centerStart,
                child: FilledButton.icon(
                  key: const ValueKey('replenish-retry'),
                  icon: const Icon(AppIcons.refresh),
                  label: Text(l.retry),
                  onPressed: _busy
                      ? null
                      : () => _send(unanswered, again: true),
                ),
              ),
              const SizedBox(height: 12),
            ],
            if (_error != null)
              Text(
                _error!,
                style: TextStyle(color: Theme.of(context).colorScheme.error),
              )
            else if (list == null)
              _warehouse == null && _warehouses.isEmpty
                  ? Text(l.stockNoWarehouses)
                  : const Center(child: CircularProgressIndicator())
            else ...[
              if (canWrite && list.lines.isNotEmpty) ...[
                ScanField(
                  label: task == null
                      ? l.putAwayScanGoods
                      : task.line.tracking == 'serial' && _unit == null
                      ? l.whScanSerial
                      : l.whScanLocation(task.line.location),
                  message: _message?.error == false ? _message!.text : null,
                  error: _message?.error == true ? _message!.text : null,
                ),
                const SizedBox(height: 12),
              ] else if (_message != null)
                Text(_message!.text),
              if (list.lines.isEmpty)
                Text(
                  list.hasLevels ? l.replenishNothing : l.replenishNoLevels,
                  key: const ValueKey('replenish-empty'),
                ),
              for (final t in _tasks)
                if (task != null && _key(t) == _selected)
                  _current(t)
                else
                  _tile(t),
              for (final x in short) _short(x),
            ],
          ],
        ),
      ),
    );
  }
}
