import 'dart:async';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';

import '../../app/api.dart';
import '../../l10n/l10n.dart';
import '../../shared/actions.dart';
import '../../shared/app_icons.dart';
import '../../shared/entity_list.dart';
import '../../shared/format.dart';
import '../../shared/scan/scan_repository.dart';
import '../../shared/scan/scan_service.dart';
import '../../shared/scan/scan_widgets.dart';
import '../../shared/search_picker.dart';
import 'inventory_common.dart';

/// Counts of units with a serial number, one location at a time (ADR 0159).
class SerialCountsPage extends ConsumerStatefulWidget {
  const SerialCountsPage({super.key});

  @override
  ConsumerState<SerialCountsPage> createState() => _SerialCountsPageState();
}

class _SerialCountsPageState extends ConsumerState<SerialCountsPage> {
  final _list = GlobalKey<EntityListState<SerialCount>>();
  String? _status;

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final api = ref.watch(apiProvider);
    return EntityList<SerialCount>(
      key: _list,
      title: l.serialCountTitle,
      load: (q, offset, limit) async {
        final page = await api.inventory.listSerialCounts(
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
        EntityColumn(l.stockLocation, (c) => c.location, flex: 2),
        EntityColumn(l.product, (c) => c.productCode ?? '', flex: 2),
        EntityColumn(l.status, (c) => l.countStatus(c.status)),
        EntityColumn(
          l.serialCountScanned,
          (c) => c.expectedCount == null
              ? '${c.foundCount}'
              : '${c.foundCount} / ${c.expectedCount}',
          numeric: true,
        ),
        EntityColumn(l.date, (c) => date(c.createdAt)),
        EntityColumn(l.countedBy, (c) => c.createdByName, flex: 2),
      ],
      createLabel: l.serialCountNew,
      onCreate: hasPermission(ref, 'inventory.write')
          ? () async {
              final created = await showDialog<String>(
                context: context,
                builder: (_) => const _NewSerialCountDialog(),
              );
              if (created == null || !context.mounted) return false;
              await context.push<bool>('/stock/serial-counts/$created');
              return true;
            }
          : null,
      locationOf: (c) => '/stock/serial-counts/${c.id}',
      onOpen: (c) async =>
          await context.push<bool>('/stock/serial-counts/${c.id}') ?? true,
    );
  }
}

class _NewSerialCountDialog extends ConsumerStatefulWidget {
  const _NewSerialCountDialog();

  @override
  ConsumerState<_NewSerialCountDialog> createState() =>
      _NewSerialCountDialogState();
}

class _NewSerialCountDialogState extends ConsumerState<_NewSerialCountDialog> {
  String? _location;
  Product? _product;
  final _note = TextEditingController();
  String? _error;
  bool _busy = false;

  @override
  void dispose() {
    _note.dispose();
    super.dispose();
  }

  Future<void> _create() async {
    final location = _location;
    if (location == null) {
      setState(() => _error = context.l10n.serialCountLocationRequired);
      return;
    }
    setState(() => _busy = true);
    try {
      final d = await ref
          .read(apiProvider)
          .inventory
          .createSerialCount(
            body: SerialCountInput(
              locationId: location,
              productId: _product?.id,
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
    const gap = SizedBox(height: 12);
    return AlertDialog(
      title: Text(l.serialCountNew),
      content: SizedBox(
        width: 440,
        child: SingleChildScrollView(
          child: Column(
            mainAxisSize: MainAxisSize.min,
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              Text(l.serialCountHelp),
              gap,
              LocationField(
                label: l.stockLocation,
                value: _location,
                onChanged: (v) => setState(() => _location = v),
              ),
              gap,
              SearchPicker<Product>(
                label: l.countOneProduct,
                display: (p) => '${p.code} · ${p.name}',
                search: (q) async =>
                    (await ref
                            .read(apiProvider)
                            .products
                            .listProducts(q: q, limit: 50))
                        .items
                        .where((p) => p.tracking == 'serial')
                        .toList(),
                onSelected: (p) => _product = p,
                onTextChanged: (text) {
                  // Clearing the field counts every product again.
                  final p = _product;
                  if (p != null && text != '${p.code} · ${p.name}') {
                    _product = null;
                  }
                },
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
        FilledButton(
          key: const ValueKey('serial-count-start'),
          onPressed: _busy ? null : _create,
          child: Text(l.countStart),
        ),
      ],
    );
  }
}

/// What to do with a missing unit, and where it is when it has to be moved.
typedef _Decision = ({MissingAction action, String? location});

const _Decision _keep = (action: MissingAction.keep, location: null);

/// One count: scan the units at the location. An inventory administrator sees what is missing,
/// decides what happens with it, and posts.
class SerialCountScreen extends ConsumerStatefulWidget {
  const SerialCountScreen({super.key, required this.id});
  final String id;

  @override
  ConsumerState<SerialCountScreen> createState() => _SerialCountScreenState();
}

class _SerialCountScreenState extends ConsumerState<SerialCountScreen> {
  SerialCountDetail? _d;
  ScanMessage? _message;
  String? _error;
  bool _busy = false;
  bool _changed = false;

  /// While a dialog is open, scans on the screen behind it are refused.
  bool _asking = false;
  final _decisions = <String, _Decision>{};

  /// Goes up with every new state of the count, so that a slower, older answer does not replace it.
  int _version = 0;

  /// Scans are handled one after the other, in the order they came in.
  Future<void> _scans = Future.value();

  TradocraftApi get _api => ref.read(apiProvider);
  bool get _open => _d?.count.status == 'counting';

  @override
  void initState() {
    super.initState();
    _load();
  }

  Future<void> _load() async {
    try {
      while (mounted) {
        final version = _version;
        final d = await _api.inventory.getSerialCount(id: widget.id);
        // Something was scanned or changed meanwhile: this answer may be from before that.
        if (version != _version) continue;
        if (mounted) {
          setState(() {
            _show(d);
            _error = null;
          });
        }
        return;
      }
    } catch (e) {
      if (mounted) setState(() => _error = errorMessage(e));
    }
  }

  void _show(SerialCountDetail d) {
    _version++;
    _d = d;
  }

  /// Runs a change once the scans before it are done.
  Future<void> _run(Future<SerialCountDetail> Function() action) async {
    setState(() {
      _busy = true;
      _error = null;
    });
    try {
      await _scans;
      final d = await action();
      _changed = true;
      if (mounted) setState(() => _show(d));
    } catch (e) {
      final message = errorMessage(e);
      // Somebody else may have changed or closed the count.
      await _load();
      if (mounted) setState(() => _error = message);
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  void _say(ScanMessage message) {
    if (mounted) setState(() => _message = message.play());
  }

  void _onScan(ScanEvent event) {
    if (!_open) return;
    if (_busy || _asking) {
      return _say(ScanMessage.error(context.l10n.transferScanAgain));
    }
    _scans = _scans.then((_) => _handleScan(event.code));
  }

  Future<void> _handleScan(String code) async {
    if (!mounted || !_open) return;
    final l = context.l10n;
    final count = _d!.count;
    try {
      final r = await ref.read(scanRepositoryProvider).resolve(code);
      if (!mounted) return;
      final units = [
        for (final m in r.matches)
          // A GS1 label, such as our own, is a product with its unit.
          if (m.serialUnitId != null &&
              (count.productId == null || m.productId == count.productId))
            m,
      ];
      if (units.isEmpty) {
        final place = r.matches.where((m) => m.kind == 'location').firstOrNull;
        _say(
          place != null && place.locationId == count.locationId
              ? ScanMessage.ok(l.countScanAt(count.location))
              : ScanMessage.error(
                  place != null
                      ? l.serialCountOtherLocation(place.label, count.location)
                      : r.matches.isNotEmpty
                      ? l.scanDoesNotFit(code)
                      : (r.problem ?? l.scanNothingFound(code)),
                ),
        );
        return;
      }
      // Serial numbers can repeat across products.
      final unit = units.length == 1
          ? units.single.serialUnitId
          : await _which(units);
      if (unit == null || !mounted) return;
      final before = _d!.units.where((u) => u.serialUnitId == unit).firstOrNull;
      final u = await _api.inventory.scanSerialUnit(
        id: widget.id,
        body: SerialScan(serialUnitId: unit),
      );
      _changed = true;
      if (!mounted) return;
      setState(() => _put(u));
      _say(
        ScanMessage.ok(
          before?.foundAt != null
              ? l.serialCountAgain(u.serialNumber)
              : '${u.serialNumber} · ${u.productCode}',
        ),
      );
    } catch (e) {
      _say(ScanMessage.error(errorMessage(e)));
    }
  }

  /// Shows a scanned unit without reading the whole count again.
  void _put(SerialCountUnit u) {
    final d = _d!;
    final units = [
      u,
      for (final x in d.units)
        if (x.serialUnitId != u.serialUnitId) x,
    ];
    final c = d.count;
    final next = SerialCountDetail(
      blind: d.blind,
      units: units,
      count: SerialCount(
        id: c.id,
        number: c.number,
        locationId: c.locationId,
        location: c.location,
        productId: c.productId,
        productCode: c.productCode,
        status: c.status,
        note: c.note,
        createdByName: c.createdByName,
        createdAt: c.createdAt,
        closedAt: c.closedAt,
        expectedCount: c.expectedCount,
        foundCount: units.where((x) => x.foundAt != null).length,
      ),
    );
    _show(next);
  }

  Future<T?> _ask<T>(WidgetBuilder dialog) async {
    _asking = true;
    try {
      return await showDialog<T>(context: context, builder: dialog);
    } finally {
      _asking = false;
    }
  }

  Future<String?> _which(List<ScanMatch> units) => _ask<String>(
    (context) => SimpleDialog(
      title: Text(context.l10n.serialUnitSeveral),
      children: [
        for (final m in units)
          SimpleDialogOption(
            onPressed: () => Navigator.pop(context, m.serialUnitId),
            child: Text(
              [
                m.serialNumber,
                m.productCode,
                m.productName,
              ].nonNulls.join(' · '),
            ),
          ),
      ],
    ),
  );

  Iterable<SerialCountUnit> _with(Set<String> results) =>
      (_d?.units ?? const []).where((u) => results.contains(u.result));

  Future<void> _post() async {
    final l = context.l10n;
    final missing = _with(_missing).toList();
    final found = _with(_toBook).toList();
    final decided = [
      for (final u in missing) (u, _decisions[u.serialUnitId] ?? _keep),
    ];
    for (final (u, d) in decided) {
      if (d.action == MissingAction.move && d.location == null) {
        setState(() => _error = l.serialCountChooseLocation(u.serialNumber));
        return;
      }
    }
    int of(MissingAction a) => decided.where((x) => x.$2.action == a).length;
    final ok = await _ask<bool>(
      (context) => AlertDialog(
        title: Text(l.countPost),
        content: Text(
          l.serialCountPostConfirm(
            found.length,
            of(MissingAction.scrap),
            of(MissingAction.move),
            of(MissingAction.keep),
          ),
        ),
        actions: [
          TextButton(
            onPressed: () => Navigator.pop(context, false),
            child: Text(l.cancel),
          ),
          FilledButton(
            key: const ValueKey('serial-count-confirm'),
            onPressed: () => Navigator.pop(context, true),
            child: Text(l.countPost),
          ),
        ],
      ),
    );
    if (ok != true) return;
    // Exactly what was shown is approved; the server refuses it when the count changed meanwhile.
    await _run(
      () => _api.inventory.postSerialCount(
        id: widget.id,
        body: SerialCountPosting(
          missing: [
            for (final (u, d) in decided)
              MissingUnit(
                serialUnitId: u.serialUnitId,
                action: d.action,
                locationId: d.location,
              ),
          ],
          found: [for (final u in found) u.serialUnitId],
        ),
      ),
    );
  }

  static const _missing = {'missing'};
  static const _toBook = {'elsewhere', 'unlocated', 'scrapped'};
  static const _notBooked = {'unavailable', 'moved'};
  static const _here = {'here'};
  static const _left = {'left'};

  String _result(SerialCountUnit u) {
    final l = context.l10n;
    final where = u.movedTo == null || u.action != 'move'
        ? null
        : l.serialMovedTo(u.movedTo!);
    return switch (u.result) {
      'missing' => switch (u.action) {
        'scrap' => l.serialWrittenOff,
        'move' => where ?? l.serialMissing,
        'keep' => l.serialKeep,
        _ => l.serialMissing,
      },
      'elsewhere' => l.serialElsewhere(u.location ?? ''),
      'unlocated' => l.serialUnlocated,
      'scrapped' => l.serialScrappedBefore,
      'unavailable' => l.serialUnavailable(switch (u.unitStatus) {
        'delivered' => l.serialDelivered,
        'installed' => l.serialInstalled,
        'built_in' => l.serialBuiltIn,
        'scrapped' => l.serialScrapped,
        _ => l.serialOnItsWay,
      }),
      'moved' => l.serialMoved,
      'left' => l.serialLeft,
      _ => l.serialHere,
    };
  }

  Widget _decide(SerialCountUnit u) {
    final l = context.l10n;
    final d = _decisions[u.serialUnitId] ?? _keep;
    final here = _d!.count.locationId;
    final places = [
      for (final c in locationChoices(
        ref.watch(warehousesProvider).value ?? const [],
      ))
        if (c.$1 != here) c,
    ];
    return Wrap(
      spacing: 12,
      children: [
        _choice<MissingAction>(
          key: 'decide-${u.serialUnitId}',
          value: d.action,
          items: _actions(l),
          onChanged: (a) => setState(
            () =>
                _decisions[u.serialUnitId] = (action: a, location: d.location),
          ),
        ),
        if (d.action == MissingAction.move)
          _choice<String>(
            key: 'where-${u.serialUnitId}',
            value: places.any((c) => c.$1 == d.location) ? d.location : null,
            hint: l.stockLocation,
            items: [
              for (final c in places)
                DropdownMenuItem(value: c.$1, child: Text(c.$2)),
            ],
            onChanged: (v) => setState(
              () =>
                  _decisions[u.serialUnitId] = (action: d.action, location: v),
            ),
          ),
      ],
    );
  }

  /// A choice that never gets wider than a phone.
  Widget _choice<T>({
    required String key,
    required List<DropdownMenuItem<T>> items,
    required ValueChanged<T> onChanged,
    T? value,
    String? hint,
  }) => Align(
    alignment: AlignmentDirectional.centerStart,
    widthFactor: 1,
    child: ConstrainedBox(
      constraints: const BoxConstraints(maxWidth: 280),
      child: DropdownButton<T>(
        key: ValueKey(key),
        isExpanded: true,
        value: value,
        hint: hint == null ? null : Text(hint),
        items: items,
        onChanged: _busy ? null : (v) => onChanged(v as T),
      ),
    ),
  );

  List<DropdownMenuItem<MissingAction>> _actions(AppLocalizations l) => [
    DropdownMenuItem(value: MissingAction.keep, child: Text(l.serialKeep)),
    DropdownMenuItem(value: MissingAction.scrap, child: Text(l.serialWriteOff)),
    DropdownMenuItem(
      value: MissingAction.move,
      child: Text(l.serialMoveElsewhere),
    ),
  ];

  Widget _unit(
    SerialCountUnit u, {
    required bool canWrite,
    required bool admin,
  }) => ListTile(
    key: ValueKey(u.serialUnitId),
    title: Text('${u.serialNumber} · ${u.productCode}'),
    subtitle: Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Text('${u.productName} · ${_result(u)}'),
        if (_open && admin && u.result == 'missing') _decide(u),
      ],
    ),
    trailing: _open && canWrite && u.foundAt != null
        ? IconButton(
            key: ValueKey('unscan-${u.serialUnitId}'),
            tooltip: context.l10n.serialUnscan,
            icon: const Icon(AppIcons.close),
            onPressed: _busy
                ? null
                : () => _run(
                    () => _api.inventory.unscanSerialUnit(
                      id: widget.id,
                      unitId: u.serialUnitId,
                    ),
                  ),
          )
        : null,
  );

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final theme = Theme.of(context);
    final d = _d;
    final canWrite = hasPermission(ref, 'inventory.write');
    final admin = hasPermission(ref, 'inventory.admin');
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
    final top = <Widget>[
      if (_open && canWrite) ...[
        ScanField(
          label: l.countScanAt(c.location),
          autofocus: true,
          message: _message?.error == false ? _message!.text : null,
          error: _message?.error == true ? _message!.text : null,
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
                : context.go('/stock/serial-counts'),
            icon: const Icon(AppIcons.arrowBack),
          ),
          Text(c.number, style: theme.textTheme.headlineSmall),
          Chip(
            label: Text(l.countStatus(c.status)),
            visualDensity: VisualDensity.compact,
          ),
          if (_open)
            IconButton(
              key: const ValueKey('serial-count-refresh'),
              tooltip: l.reloadRecord,
              icon: const Icon(AppIcons.refresh),
              onPressed: _busy ? null : _load,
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
          InfoItem(l.stockLocation, c.location),
          if (c.productCode != null) InfoItem(l.product, c.productCode!),
          InfoItem(l.serialCountScanned, '${c.foundCount}'),
          if (c.expectedCount != null)
            InfoItem(l.countExpected, '${c.expectedCount}'),
          InfoItem(l.countedBy, c.createdByName),
          InfoItem(l.date, date(c.createdAt)),
          if (c.note.isNotEmpty) InfoItem(l.stockNote, c.note),
        ],
      ),
      if (_error != null)
        Text(_error!, style: TextStyle(color: theme.colorScheme.error)),
      if (d.blind)
        Padding(
          key: const ValueKey('serial-count-blind'),
          padding: const EdgeInsets.symmetric(vertical: 8),
          child: Text(l.serialCountBlind),
        ),
      if (_open && canWrite)
        Wrap(
          spacing: 8,
          runSpacing: 8,
          children: [
            if (admin)
              FilledButton.icon(
                key: const ValueKey('serial-count-post'),
                icon: const Icon(AppIcons.checkCircle),
                label: Text(l.countPost),
                onPressed: _busy ? null : _post,
              ),
            TextButton(
              key: const ValueKey('serial-count-cancel'),
              onPressed: _busy
                  ? null
                  : () => _run(
                      () => _api.inventory.cancelSerialCount(id: widget.id),
                    ),
              child: Text(l.countCancel),
            ),
          ],
        ),
    ];
    // Built as they come into view: a location can hold thousands of units.
    final rows = <Widget Function()>[
      for (final w in top) () => w,
      for (final (title, results) in [
        (l.serialGroupMissing, _missing),
        (_open ? l.serialGroupToBook : l.serialGroupFound, _toBook),
        (l.serialGroupNotBooked, _notBooked),
        (l.serialGroupHere, _here),
        (l.serialGroupLeft, _left),
      ])
        if (_with(results).toList() case final units when units.isNotEmpty) ...[
          () => SectionTitle('$title (${units.length})'),
          if (_open && admin && results == _missing && units.length > 1)
            () => _choice<MissingAction>(
              key: 'decide-all',
              hint: l.serialAllMissing,
              items: _actions(l),
              onChanged: (a) => setState(() {
                for (final u in units) {
                  _decisions[u.serialUnitId] = (
                    action: a,
                    location: _decisions[u.serialUnitId]?.location,
                  );
                }
              }),
            ),
          for (final u in units)
            () => _unit(u, canWrite: canWrite, admin: admin),
        ],
    ];
    return ScanListener(
      onScan: _onScan,
      child: Scaffold(
        body: ListView.builder(
          padding: const EdgeInsets.all(16),
          itemCount: rows.length,
          itemBuilder: (_, i) => rows[i](),
        ),
      ),
    );
  }
}
