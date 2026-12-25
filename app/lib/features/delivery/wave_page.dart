import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';

import '../../app/api.dart';
import '../../l10n/l10n.dart';
import '../../shared/actions.dart';
import '../../shared/app_icons.dart';
import '../../shared/entity_list.dart';
import '../../shared/format.dart';
import '../inventory/inventory_common.dart';
import 'pick_pack_repository.dart';
import '../tutorial/targets.dart';

/// The wave planner (ADR 0144): choose the planned delivery notes that are picked together, by
/// carrier, date and zone, and make their pick lists.
class WavePage extends ConsumerStatefulWidget {
  const WavePage({super.key});

  @override
  ConsumerState<WavePage> createState() => _WavePageState();
}

class _WavePageState extends ConsumerState<WavePage> {
  final _list = GlobalKey<EntityListState<PickCandidate>>();
  final _carrier = TextEditingController();
  String? _warehouse, _zone;
  DateTime? _from, _to;
  List<PickCandidate> _selected = const [];
  bool _busy = false;

  @override
  void dispose() {
    _carrier.dispose();
    super.dispose();
  }

  void _filter(VoidCallback change) {
    setState(change);
    _list.currentState?.reload();
  }

  Future<DateTime?> _pickDate(DateTime? initial) => showDatePicker(
    context: context,
    initialDate: initial ?? DateTime.now(),
    firstDate: DateTime(2000),
    lastDate: DateTime(DateTime.now().year + 3),
  );

  Future<void> _create() async {
    final input = await showDialog<CreatePickListsInput>(
      context: context,
      builder: (_) =>
          _WaveDialog(notes: _selected, warehouseId: _warehouse, zone: _zone),
    );
    if (input == null || !mounted) return;
    final l = context.l10n;
    final messenger = ScaffoldMessenger.of(context);
    setState(() => _busy = true);
    var made = const <PickListSummary>[];
    final ok = await runAction(context, () async {
      made = await ref.read(pickPackRepositoryProvider).create(input);
    });
    if (!mounted) return;
    setState(() => _busy = false);
    if (!ok) {
      // Somebody else may have made a list of these notes meanwhile.
      await _list.currentState?.reload();
      return;
    }
    messenger.showSnackBar(
      SnackBar(
        content: Text(l.whWaveMade(made.map((p) => p.number).join(', '))),
      ),
    );
    if (context.canPop()) {
      context.pop(true);
    } else {
      context.go('/delivery/pick-lists');
    }
  }

  Widget _dateChip(
    String key,
    DateTime? value,
    String Function(String) label,
    ValueChanged<DateTime?> set,
  ) => InputChip(
    key: ValueKey(key),
    avatar: const Icon(AppIcons.calendarToday, size: 18),
    label: Text(label(value == null ? '…' : date(value))),
    onPressed: () async {
      final d = await _pickDate(value);
      if (d != null && mounted) _filter(() => set(d));
    },
    onDeleted: value == null ? null : () => _filter(() => set(null)),
  );

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final repo = ref.watch(pickPackRepositoryProvider);
    final warehouses = (ref.watch(warehousesProvider).value ?? const [])
        .where((w) => w.active)
        .toList();
    final zones = {
      for (final w in warehouses)
        if (_warehouse == null || w.id == _warehouse)
          for (final loc in w.locations)
            if (loc.zone.isNotEmpty) loc.zone,
    }.toList()..sort();
    return EntityList<PickCandidate>(
      key: _list,
      title: l.whWavePlan,
      emptyText: l.whWaveNothing,
      // The server gives everything there is to choose from at once (at most 200 notes).
      load: (q, offset, limit) async {
        final all = await repo.candidates(
          warehouseId: _warehouse,
          zone: _zone,
          carrier: _carrier.text.trim().isEmpty ? null : _carrier.text.trim(),
          from: _from,
          to: _to,
        );
        final needle = (q ?? '').trim().toLowerCase();
        final found = needle.isEmpty
            ? all
            : [
                for (final c in all)
                  if ('${c.deliveryNoteNumber} ${c.orderNumber} ${c.customerName}'
                      .toLowerCase()
                      .contains(needle))
                    c,
              ];
        return (found.skip(offset).take(limit).toList(), found.length);
      },
      moreFilters: Wrap(
        spacing: 12,
        runSpacing: 8,
        crossAxisAlignment: WrapCrossAlignment.center,
        children: [
          DropdownButton<String?>(
            key: const ValueKey('wave-warehouse'),
            value: _warehouse,
            items: [
              DropdownMenuItem(value: null, child: Text(l.whAllWarehouses)),
              for (final w in warehouses)
                DropdownMenuItem(value: w.id, child: Text(w.code)),
            ],
            onChanged: (v) => _filter(() {
              _warehouse = v;
              _zone = null;
            }),
          ),
          if (zones.isNotEmpty)
            DropdownButton<String?>(
              key: const ValueKey('wave-zone'),
              value: zones.contains(_zone) ? _zone : null,
              items: [
                DropdownMenuItem(value: null, child: Text(l.whAllZones)),
                for (final z in zones)
                  DropdownMenuItem(value: z, child: Text(z)),
              ],
              onChanged: (v) => _filter(() => _zone = v),
            ),
          SizedBox(
            width: 180,
            child: TextField(
              key: const ValueKey('wave-carrier'),
              controller: _carrier,
              decoration: InputDecoration(labelText: l.carrier, isDense: true),
              onSubmitted: (_) => _filter(() {}),
            ),
          ),
          _dateChip('wave-from', _from, l.whPlannedFrom, (d) => _from = d),
          _dateChip('wave-to', _to, l.whPlannedTo, (d) => _to = d),
          Text(l.whWaveHelp, style: Theme.of(context).textTheme.bodySmall),
        ],
      ),
      columns: [
        EntityColumn(l.number, (c) => c.deliveryNoteNumber, flex: 2),
        EntityColumn(l.order, (c) => c.orderNumber, flex: 2),
        EntityColumn(l.customer, (c) => c.customerName, flex: 3),
        EntityColumn(
          l.deliveryPlannedDate,
          (c) => c.plannedDate == null ? l.deliveryNoDate : date(c.plannedDate),
          flex: 2,
        ),
        EntityColumn(l.carrier, (c) => c.carrier, flex: 2),
        EntityColumn(l.stockWarehouse, (c) => c.warehouses.join(', ')),
        EntityColumn(
          l.whZone,
          (c) => c.zones.where((z) => z.isNotEmpty).join(', '),
        ),
        EntityColumn(l.whLinesToPick, (c) => '${c.lineCount}', numeric: true),
      ],
      selectable: true,
      idOf: (c) => c.deliveryNoteId,
      onSelectionChanged: (selected) => setState(() => _selected = selected),
      actions: [
        if (hasPermission(ref, 'delivery.write'))
          TutorialTarget(
            id: 'pick-make',
            child: FilledButton.icon(
              key: const ValueKey('wave-make'),
              onPressed: _selected.isEmpty || _busy ? null : _create,
              icon: const Icon(AppIcons.checklist),
              label: Text(
                _selected.isEmpty
                    ? l.whWaveCreate
                    : '${l.whWaveCreate} (${_selected.length})',
              ),
            ),
          ),
      ],
    );
  }
}

/// How the lists of a wave are made: one per zone or not, who picks them, and a remark.
class _WaveDialog extends ConsumerStatefulWidget {
  const _WaveDialog({
    required this.notes,
    required this.warehouseId,
    required this.zone,
  });

  final List<PickCandidate> notes;
  final String? warehouseId;
  final String? zone;

  @override
  ConsumerState<_WaveDialog> createState() => _WaveDialogState();
}

class _WaveDialogState extends ConsumerState<_WaveDialog> {
  final _notes = TextEditingController();
  bool _split = false;
  String? _user;
  List<CompanyUser> _users = const [];

  @override
  void initState() {
    super.initState();
    ref
        .read(apiProvider)
        .core
        .listUsers()
        .then((u) {
          if (mounted) setState(() => _users = u);
        })
        .catchError((_) {});
  }

  @override
  void dispose() {
    _notes.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    return AlertDialog(
      title: Text(l.whWaveCreate),
      content: SizedBox(
        width: 440,
        child: SingleChildScrollView(
          child: Column(
            mainAxisSize: MainAxisSize.min,
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              Text(widget.notes.map((n) => n.deliveryNoteNumber).join(', ')),
              const SizedBox(height: 12),
              if (widget.zone == null)
                SwitchListTile(
                  key: const ValueKey('wave-split'),
                  contentPadding: EdgeInsets.zero,
                  title: Text(l.whWaveSplit),
                  subtitle: Text(l.whWaveSplitHelp),
                  value: _split,
                  onChanged: (v) => setState(() => _split = v),
                ),
              DropdownButtonFormField<String?>(
                initialValue: _user,
                isExpanded: true,
                decoration: InputDecoration(labelText: l.whAssignedTo),
                items: [
                  DropdownMenuItem<String?>(
                    value: null,
                    child: Text(l.whAnybody),
                  ),
                  for (final u in _users)
                    DropdownMenuItem<String?>(
                      value: u.id,
                      child: Text(u.displayName),
                    ),
                ],
                onChanged: (v) => setState(() => _user = v),
              ),
              const SizedBox(height: 12),
              TextField(
                controller: _notes,
                minLines: 1,
                maxLines: 3,
                decoration: InputDecoration(labelText: l.notes),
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
          id: 'pick-make-save',
          child: FilledButton(
            key: const ValueKey('wave-create'),
            onPressed: () => Navigator.pop(
              context,
              CreatePickListsInput(
                deliveryNoteIds: [
                  for (final n in widget.notes) n.deliveryNoteId,
                ],
                warehouseId: widget.warehouseId,
                zone: widget.zone,
                splitByZone: _split,
                assignedTo: _user,
                notes: _notes.text.trim(),
              ),
            ),
            child: Text(l.whWaveCreate),
          ),
        ),
      ],
    );
  }
}
