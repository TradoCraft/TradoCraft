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
import '../../shared/scan/scan_service.dart';
import '../../shared/scan/scan_widgets.dart';
import 'guided_moves.dart';
import '../tutorial/targets.dart';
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

class _PutAwayPageState extends ConsumerState<PutAwayPage>
    with GuidedMoves<PutAwayPage, PutAwayList> {
  @override
  String get movesPage => 'put_away';

  @override
  String get homePurpose => 'receiving';

  @override
  Future<PutAwayList> fetchList(String warehouse) =>
      ref.read(apiProvider).inventory.putAwayList(warehouseId: warehouse);

  @override
  void reselect() => _select(_line);

  @override
  void clearSelection() => _select(null);

  /// The goods being put away, by [_key].
  String? _selected;
  String? _place;
  String? _unit;
  final _quantity = DecimalInputController();

  static String _key(PutAwayLine l) =>
      '${l.locationId}|${l.productId}|${l.lotId ?? ''}';

  PutAwayLine? get _line =>
      list?.lines.where((l) => _key(l) == _selected).firstOrNull;

  Warehouse? get _here =>
      warehouses.where((w) => w.id == warehouse).firstOrNull;

  String _placeName(String id) {
    final w = _here;
    final l = w?.locations.where((l) => l.id == id).firstOrNull;
    return l == null ? id : '${w!.code}/${l.code}';
  }

  String _amount(PutAwayLine l, Object quantity) =>
      '${number('$quantity')} ${l.unit}';

  @override
  void dispose() {
    _quantity.dispose();
    super.dispose();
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

  Future<void> _putAway(PutAwayLine line) async {
    if (!ready) return;
    final l = context.l10n;
    final quantity = Decimal.tryParse(_quantity.decimal ?? '');
    if (quantity == null || quantity <= Decimal.zero) {
      return fail(l.cfgInvalidNumber);
    }
    if (quantity > Decimal.parse(line.quantity)) {
      return fail(l.whTooMany(_amount(line, line.quantity)));
    }
    if (line.tracking == 'serial' && _unit == null) {
      return fail(l.whScanSerial);
    }
    final place = _place;
    if (place == null) return fail(l.putAwayNoPlace);
    final body = PutAwayInput(
      id: newClientId(),
      productId: line.productId,
      fromLocationId: line.locationId,
      toLocationId: place,
      quantity: '$quantity',
      lotId: line.lotId,
      serialUnitId: _unit,
    );
    await send((
      id: body.id,
      send: (api) => api.inventory.putAway(body: body),
      done: l.putAwayDone(
        '${_amount(line, quantity)} ${line.productCode}',
        _placeName(place),
      ),
    ));
  }

  // ---- scanning ----

  @override
  Future<void> handleMatches(ScanEvent event, ScanResult r) async {
    final l = context.l10n;
    const goods = {'product', 'lot', 'serial_unit'};
    final location = r.matches
        .where((m) => m.kind == 'location')
        .map((m) => m.locationId)
        .firstOrNull;
    if (location != null) {
      // A place books the move, so it has to be a place and nothing else.
      return r.matches.any((m) => goods.contains(m.kind))
          ? fail(l.scanAmbiguous(event.code))
          : _scannedPlace(location);
    }
    final lines = [
      for (final line in list!.lines)
        for (final m in r.matches)
          if (goods.contains(m.kind) &&
              m.productId == line.productId &&
              (m.lotNumber == null || m.lotId == line.lotId) &&
              (m.serialNumber == null && m.serialUnitId == null ||
                  line.serialUnits.any((u) => u.id == m.serialUnitId)))
            (line, m.serialUnitId),
    ];
    if (lines.isEmpty) {
      return fail(
        r.matches.isNotEmpty
            ? l.putAwayNotHere(event.code)
            : (r.problem ?? l.scanNothingFound(event.code)),
      );
    }
    // The goods being put away, when the code fits them too.
    final (line, unit) =
        lines.where((x) => _key(x.$1) == _selected).firstOrNull ?? lines.first;
    if (lines.any((x) => _key(x.$1) != _key(line)) && _key(line) != _selected) {
      return fail(l.scanAmbiguous(event.code));
    }
    setState(() {
      if (_key(line) != _selected) _select(line);
      if (unit != null) _unit = unit;
      message = ScanMessage.ok(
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
    if (line == null) return fail(l.putAwayGoodsFirst);
    final known = _here?.locations.any((x) => x.id == id && takesGoods(x));
    if (known != true) return fail(l.putAwayWrongPlace);
    if (id == _place) return _putAway(line);
    setState(() {
      _place = id;
      message = ScanMessage.ok(l.putAwayOtherPlace(_placeName(id))).play();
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
          if (x.lotNumber != null)
            '${l.deliveryLot} ${x.lotNumber}${lotNote(l, x.lotStatus)}',
          if (x.proposals.isNotEmpty) '${x.location} → $where' else x.location,
          if (Decimal.parse(x.reserved) > Decimal.zero)
            l.putAwayReserved(_amount(x, x.reserved)),
        ].join(' · '),
      ),
      onTap: !ready || Decimal.parse(x.quantity) <= Decimal.zero
          ? null
          : () => setState(() {
              message = null;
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
                '${l.deliveryLot} ${x.lotNumber}${lotNote(l, x.lotStatus)}',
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
                onChanged: busy ? null : (v) => setState(() => _unit = v),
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
              onChanged: busy ? null : (v) => setState(() => _place = v),
            ),
            const SizedBox(height: 16),
            FilledButton(
              key: const ValueKey('put-away-confirm'),
              style: FilledButton.styleFrom(
                minimumSize: const Size.fromHeight(64),
                textStyle: theme.textTheme.titleLarge,
              ),
              onPressed: ready ? () => _putAway(x) : null,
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
    final list = this.list;
    final unanswered = watchMoves();
    final line = canWrite ? _line : null;
    return ScanListener(
      onScan: canWrite ? onScan : (_) {},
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
                if (warehouses.length > 1)
                  DropdownButton<String>(
                    key: const ValueKey('put-away-warehouse'),
                    value: warehouse,
                    items: [
                      for (final w in warehouses)
                        DropdownMenuItem(
                          value: w.id,
                          child: Text('${w.code} · ${w.name}'),
                        ),
                    ],
                    onChanged: busy || unanswered != null
                        ? null
                        : chooseWarehouse,
                  ),
                IconButton(
                  tooltip: l.offlineReload,
                  icon: const Icon(AppIcons.refresh),
                  onPressed: busy ? null : start,
                ),
                TutorialTarget(
                  id: 'put-away-rules',
                  child: OutlinedButton.icon(
                    key: const ValueKey('put-away-rules'),
                    icon: const Icon(AppIcons.settings),
                    label: Text(l.putAwayRules),
                    onPressed: () async {
                      await context.push(
                        '/stock/put-away/rules'
                        '${warehouse == null ? '' : '?warehouse=$warehouse'}',
                      );
                      if (mounted) await load();
                    },
                  ),
                ),
              ],
            ),
            const SizedBox(height: 12),
            if (unanswered != null)
              ...unansweredNotice(
                unanswered,
                retryKey: const ValueKey('put-away-retry'),
              ),
            if (error != null)
              Text(
                error!,
                style: TextStyle(color: Theme.of(context).colorScheme.error),
              )
            else if (list == null)
              warehouse == null && warehouses.isEmpty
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
                  message: message?.error == false ? message!.text : null,
                  error: message?.error == true ? message!.text : null,
                ),
                const SizedBox(height: 12),
              ] else if (message != null)
                Text(message!.text),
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
