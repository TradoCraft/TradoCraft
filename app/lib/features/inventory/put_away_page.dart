import 'package:decimal/decimal.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';

import '../../app/api.dart';
import '../../l10n/l10n.dart';
import '../../shared/app_icons.dart';
import '../../shared/decimal_field.dart';
import '../../shared/format.dart';
import '../../shared/photos.dart' show newClientId;
import '../../shared/scan/scan_repository.dart';
import '../../shared/scan/scan_service.dart';
import '../../shared/scan/scan_widgets.dart';
import 'inventory_common.dart';

/// Whether goods can be put away in a location (ADR 0154).
bool takesGoods(Location l) =>
    l.active && const {'storage', 'picking', 'quarantine'}.contains(l.purpose);

/// Puts what stands in receiving in its place (ADR 0154): scan the goods, then the place. Made
/// for a phone and a handheld, like picking; everything can be done by hand too.
class PutAwayPage extends ConsumerStatefulWidget {
  const PutAwayPage({super.key});

  @override
  ConsumerState<PutAwayPage> createState() => _PutAwayPageState();
}

class _PutAwayPageState extends ConsumerState<PutAwayPage> {
  List<Warehouse> _warehouses = const [];
  String? _warehouse;
  PutAwayList? _list;
  String? _error;
  ScanMessage? _message;
  bool _busy = false;

  /// The goods being put away, by [_key].
  String? _selected;
  String? _place;
  String? _unit;
  final _quantity = DecimalInputController();

  /// The ids of the moves that got no clear answer, by their content: sent again with the same
  /// content a move keeps its id, so that it is never booked twice.
  final _unsettled = <String, String>{};

  /// Scans are handled one after the other, in the order they came in.
  Future<void> _scans = Future.value();

  static String _key(PutAwayLine l) =>
      '${l.locationId}|${l.productId}|${l.lotId ?? ''}';

  PutAwayLine? get _line =>
      _list?.lines.where((l) => _key(l) == _selected).firstOrNull;

  Warehouse? get _here =>
      _warehouses.where((w) => w.id == _warehouse).firstOrNull;

  String _placeName(String id) {
    final w = _here;
    final l = w?.locations.where((l) => l.id == id).firstOrNull;
    return l == null ? id : '${w!.code}/${l.code}';
  }

  String _amount(PutAwayLine l, Object quantity) =>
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

  Future<void> _start() async {
    setState(() => _error = null);
    try {
      final all = await ref.read(apiProvider).inventory.listWarehouses();
      if (!mounted) return;
      _warehouses = [
        for (final w in all)
          if (w.active) w,
      ];
      _warehouse ??=
          (_warehouses
                      .where(
                        (w) => w.locations.any(
                          (l) => l.active && l.purpose == 'receiving',
                        ),
                      )
                      .firstOrNull ??
                  _warehouses.firstOrNull)
              ?.id;
      await _load();
    } catch (e) {
      if (mounted) setState(() => _error = errorMessage(e));
    }
  }

  Future<void> _load() async {
    final warehouse = _warehouse;
    if (warehouse == null) {
      setState(() {});
      return;
    }
    try {
      final list = await ref
          .read(apiProvider)
          .inventory
          .putAwayList(warehouseId: warehouse);
      // Another warehouse may have been chosen meanwhile.
      if (!mounted || warehouse != _warehouse) return;
      setState(() {
        _error = null;
        _list = list;
        _select(_line);
      });
    } catch (e) {
      if (mounted && warehouse == _warehouse) {
        setState(() => _error = errorMessage(e));
      }
    }
  }

  /// Shows goods with the first place proposed for them.
  void _select(PutAwayLine? line) {
    final proposal = line?.proposals.firstOrNull;
    _selected = line == null ? null : _key(line);
    _place = proposal?.locationId;
    _unit = null;
    _quantity.text = line == null
        ? ''
        : line.tracking == 'serial'
        ? '1'
        : editableDecimal(proposal?.quantity ?? line.quantity);
  }

  void _fail(String text) =>
      setState(() => _message = ScanMessage.error(text).play());

  Future<void> _putAway(PutAwayLine line) async {
    if (_busy) return;
    final l = context.l10n;
    final quantity = Decimal.tryParse(_quantity.decimal ?? '');
    if (quantity == null || quantity <= Decimal.zero) {
      return _fail(l.cfgInvalidNumber);
    }
    if (quantity > Decimal.parse(line.quantity)) {
      return _fail(l.whTooMany(_amount(line, line.quantity)));
    }
    if (line.tracking == 'serial' && _unit == null) {
      return _fail(l.whScanSerial);
    }
    final place = _place;
    if (place == null) return _fail(l.putAwayNoPlace);
    final content = [_key(line), place, quantity, _unit].join('|');
    final id = _unsettled.putIfAbsent(content, newClientId);
    setState(() => _busy = true);
    try {
      await ref
          .read(apiProvider)
          .inventory
          .putAway(
            body: PutAwayInput(
              id: id,
              productId: line.productId,
              fromLocationId: line.locationId,
              toLocationId: place,
              quantity: '$quantity',
              lotId: line.lotId,
              serialUnitId: _unit,
            ),
          );
      _unsettled.remove(content);
      if (!mounted) return;
      setState(
        () => _message = ScanMessage.ok(
          l.putAwayDone(
            '${_amount(line, quantity)} ${line.productCode}',
            _placeName(place),
          ),
        ).play(),
      );
      await _load();
    } catch (e) {
      if (mounted) _fail(errorMessage(e));
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  // ---- scanning ----

  void _onScan(ScanEvent event) {
    // One that goes wrong does not stop the next.
    _scans = _scans.then((_) => _handleScan(event)).catchError((Object e) {
      if (mounted) _fail(errorMessage(e));
    });
  }

  Future<void> _handleScan(ScanEvent event) async {
    if (!mounted || _list == null) return;
    final l = context.l10n;
    final warehouse = _warehouse;
    final ScanResult r;
    try {
      r = await ref.read(scanRepositoryProvider).resolve(event.code);
    } catch (e) {
      if (mounted) _fail(errorMessage(e));
      return;
    }
    // Another warehouse may have been chosen meanwhile.
    if (!mounted || warehouse != _warehouse || _list == null) return;
    const goods = {'product', 'lot', 'serial_unit'};
    final location = r.matches
        .where((m) => m.kind == 'location')
        .map((m) => m.locationId)
        .firstOrNull;
    if (location != null) {
      // A place books the move, so it has to be a place and nothing else.
      return r.matches.any((m) => goods.contains(m.kind))
          ? _fail(l.scanAmbiguous(event.code))
          : _scannedPlace(location);
    }
    final lines = [
      for (final line in _list!.lines)
        for (final m in r.matches)
          if (goods.contains(m.kind) &&
              m.productId == line.productId &&
              (m.lotNumber == null || m.lotId == line.lotId) &&
              (m.serialNumber == null && m.serialUnitId == null ||
                  line.serialUnits.any((u) => u.id == m.serialUnitId)))
            (line, m.serialUnitId),
    ];
    if (lines.isEmpty) {
      return _fail(
        r.matches.isNotEmpty
            ? l.putAwayNotHere(event.code)
            : (r.problem ?? l.scanNothingFound(event.code)),
      );
    }
    // The goods being put away, when the code fits them too.
    final (line, unit) =
        lines.where((x) => _key(x.$1) == _selected).firstOrNull ?? lines.first;
    if (lines.any((x) => _key(x.$1) != _key(line)) && _key(line) != _selected) {
      return _fail(l.scanAmbiguous(event.code));
    }
    setState(() {
      if (_key(line) != _selected) _select(line);
      if (unit != null) _unit = unit;
      _message = ScanMessage.ok(
        _place == null
            ? line.productCode
            : l.whScanLocation(_placeName(_place!)),
      ).play();
    });
  }

  /// The proposed place books the move; another one is shown first, to be confirmed.
  Future<void> _scannedPlace(String id) async {
    final l = context.l10n;
    final line = _line;
    if (line == null) return _fail(l.putAwayGoodsFirst);
    final known = _here?.locations.any((x) => x.id == id && takesGoods(x));
    if (known != true) return _fail(l.putAwayWrongPlace);
    if (id == _place) return _putAway(line);
    setState(() {
      _place = id;
      _message = ScanMessage.ok(l.putAwayOtherPlace(_placeName(id))).play();
    });
  }

  // ---- build ----

  Widget _tile(PutAwayLine x) {
    final l = context.l10n;
    final where = [
      for (final p in x.proposals) '${p.location} (${_amount(x, p.quantity)})',
    ].join(', ');
    return ListTile(
      key: ValueKey('put-away-${_key(x)}'),
      minTileHeight: 56,
      leading: const Icon(AppIcons.inventory2),
      title: Text('${_amount(x, x.quantity)} ${x.productCode}'),
      subtitle: Text(
        [
          x.productName,
          if (x.lotNumber != null) '${l.deliveryLot} ${x.lotNumber}',
          if (x.proposals.isNotEmpty) '${x.location} → $where' else x.location,
          if (Decimal.parse(x.reserved) > Decimal.zero)
            l.putAwayReserved(_amount(x, x.reserved)),
        ].join(' · '),
      ),
      onTap: _busy || Decimal.parse(x.quantity) <= Decimal.zero
          ? null
          : () => setState(() {
              _message = null;
              _select(x);
            }),
    );
  }

  Widget _current(PutAwayLine x) {
    final l = context.l10n;
    final theme = Theme.of(context);
    final places = [
      for (final p in _here?.locations ?? const <Location>[])
        if (takesGoods(p)) p,
    ];
    return Card(
      key: const ValueKey('put-away-current'),
      child: Padding(
        padding: const EdgeInsets.all(16),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            Text(x.productCode, style: theme.textTheme.headlineSmall),
            Text(x.productName, style: theme.textTheme.titleMedium),
            if (x.lotNumber != null)
              Text(
                '${l.deliveryLot} ${x.lotNumber}',
                style: theme.textTheme.titleLarge,
              ),
            Text(
              '${x.location}: ${_amount(x, x.quantity)}',
              style: theme.textTheme.titleMedium,
            ),
            const SizedBox(height: 12),
            if (x.tracking == 'serial')
              DropdownButtonFormField<String>(
                key: ValueKey('put-away-unit-$_unit'),
                initialValue: _unit,
                isExpanded: true,
                decoration: InputDecoration(labelText: l.deliverySerial),
                items: [
                  for (final u in x.serialUnits)
                    DropdownMenuItem(value: u.id, child: Text(u.serialNumber)),
                ],
                onChanged: _busy ? null : (v) => setState(() => _unit = v),
              )
            else
              DecimalField(
                fieldKey: const ValueKey('put-away-quantity'),
                controller: _quantity,
                decoration: InputDecoration(
                  labelText: l.quantity,
                  suffixText: x.unit,
                ),
              ),
            const SizedBox(height: 12),
            DropdownButtonFormField<String>(
              key: ValueKey('put-away-place-$_place'),
              initialValue: places.any((p) => p.id == _place) ? _place : null,
              isExpanded: true,
              decoration: InputDecoration(
                labelText: l.stockTo,
                helperText: x.proposals.isEmpty ? l.putAwayNoProposal : null,
                helperMaxLines: 3,
              ),
              items: [
                for (final p in places)
                  DropdownMenuItem(
                    value: p.id,
                    child: Text(
                      p.purpose == 'quarantine'
                          ? '${p.code} · ${l.locationPurpose(p.purpose)}'
                          : p.code,
                    ),
                  ),
              ],
              onChanged: _busy ? null : (v) => setState(() => _place = v),
            ),
            const SizedBox(height: 16),
            FilledButton(
              key: const ValueKey('put-away-confirm'),
              style: FilledButton.styleFrom(
                minimumSize: const Size.fromHeight(64),
                textStyle: theme.textTheme.titleLarge,
              ),
              onPressed: _busy ? null : () => _putAway(x),
              child: Text(l.putAwayTitle),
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
    final line = canWrite ? _line : null;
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
                  l.putAwayTitle,
                  style: Theme.of(context).textTheme.headlineSmall,
                ),
                if (_warehouses.length > 1)
                  DropdownButton<String>(
                    key: const ValueKey('put-away-warehouse'),
                    value: _warehouse,
                    items: [
                      for (final w in _warehouses)
                        DropdownMenuItem(
                          value: w.id,
                          child: Text('${w.code} · ${w.name}'),
                        ),
                    ],
                    onChanged: _busy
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
                  key: const ValueKey('put-away-rules'),
                  icon: const Icon(AppIcons.settings),
                  label: Text(l.putAwayRules),
                  onPressed: () async {
                    await context.push(
                      '/stock/put-away/rules'
                      '${_warehouse == null ? '' : '?warehouse=$_warehouse'}',
                    );
                    if (mounted) await _load();
                  },
                ),
              ],
            ),
            const SizedBox(height: 12),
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
                  label: line == null
                      ? l.putAwayScanGoods
                      : line.tracking == 'serial' && _unit == null
                      ? l.whScanSerial
                      : _place == null
                      ? l.putAwayScanPlace
                      : l.whScanLocation(_placeName(_place!)),
                  message: _message?.error == false ? _message!.text : null,
                  error: _message?.error == true ? _message!.text : null,
                ),
                const SizedBox(height: 12),
              ] else if (_message != null)
                Text(_message!.text),
              if (list.lines.isEmpty)
                Text(
                  list.hasReceiving ? l.putAwayNothing : l.putAwayNoReceiving,
                  key: const ValueKey('put-away-empty'),
                ),
              for (final x in list.lines)
                if (line != null && _key(x) == _selected)
                  _current(x)
                else
                  _tile(x),
            ],
          ],
        ),
      ),
    );
  }
}
