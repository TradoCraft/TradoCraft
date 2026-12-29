import 'package:decimal/decimal.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';

import '../../app/api.dart';
import '../../l10n/l10n.dart';
import '../../shared/actions.dart';
import '../../shared/app_icons.dart';
import '../../shared/decimal_field.dart';
import '../../shared/format.dart';
import '../../shared/search_picker.dart';
import '../tutorial/targets.dart';
import 'inventory_common.dart';

final _levelsProvider = FutureProvider.autoDispose
    .family<List<ReplenishmentLevel>, String>(
      (ref, warehouse) => ref
          .watch(apiProvider)
          .inventory
          .listReplenishmentLevels(warehouseId: warehouse),
    );

/// How much of each product the picking locations of a warehouse should hold (ADR 0156). Inventory
/// administrators change it.
class ReplenishmentLevelsPage extends ConsumerStatefulWidget {
  const ReplenishmentLevelsPage({super.key, this.warehouse});

  /// The warehouse shown first.
  final String? warehouse;

  @override
  ConsumerState<ReplenishmentLevelsPage> createState() =>
      _ReplenishmentLevelsPageState();
}

class _ReplenishmentLevelsPageState
    extends ConsumerState<ReplenishmentLevelsPage> {
  late String? _warehouse = widget.warehouse;

  Future<void> _edit(Warehouse w, ReplenishmentLevel? level) async {
    final saved = await showDialog<bool>(
      context: context,
      builder: (_) => _LevelDialog(warehouse: w, level: level),
    );
    if (saved == true && mounted) ref.invalidate(_levelsProvider(w.id));
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final canAdmin = hasPermission(ref, 'inventory.admin');
    final all = ref.watch(warehousesProvider);
    final warehouses = [
      for (final w in all.value ?? const <Warehouse>[])
        if (w.active) w,
    ];
    final w =
        warehouses.where((w) => w.id == _warehouse).firstOrNull ??
        warehouses.firstOrNull;
    final levels = w == null ? null : ref.watch(_levelsProvider(w.id));
    final canPick =
        w?.locations.any((x) => x.active && x.purpose == 'picking') ?? false;
    return Scaffold(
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
                onPressed: () => context.canPop()
                    ? context.pop()
                    : context.go('/stock/replenishment'),
                icon: const Icon(AppIcons.arrowBack),
              ),
              Text(
                l.replenishLevels,
                style: Theme.of(context).textTheme.headlineSmall,
              ),
              if (warehouses.length > 1)
                DropdownButton<String>(
                  value: w?.id,
                  items: [
                    for (final x in warehouses)
                      DropdownMenuItem(
                        value: x.id,
                        child: Text('${x.code} · ${x.name}'),
                      ),
                  ],
                  onChanged: (v) => setState(() => _warehouse = v),
                ),
              if (canAdmin && w != null && canPick)
                TutorialTarget(
                  id: 'level-new',
                  child: FilledButton.icon(
                    key: const ValueKey('level-new'),
                    icon: const Icon(AppIcons.add),
                    label: Text(l.replenishNewLevel),
                    onPressed: () => _edit(w, null),
                  ),
                ),
            ],
          ),
          const SizedBox(height: 12),
          Text(l.replenishLevelsHelp),
          const SizedBox(height: 12),
          if (all.hasError || (levels?.hasError ?? false))
            Text(errorMessage((all.error ?? levels?.error)!))
          else if (w != null && !(levels?.hasValue ?? false))
            const Center(child: CircularProgressIndicator())
          else if (w == null)
            Text(all.isLoading ? '' : l.stockNoWarehouses)
          else ...[
            if (!canPick) Text(l.replenishNoPicking),
            if (canPick && levels!.value!.isEmpty) Text(l.replenishNoLevels),
            for (final x in levels!.value!)
              ListTile(
                key: ValueKey('level-${x.id}'),
                leading: const Icon(AppIcons.place),
                title: Text('${x.productCode} · ${x.productName}'),
                subtitle: Text(
                  '${x.location} · ${number(x.minQuantity)} – '
                  '${number(x.maxQuantity)} ${x.unit}',
                ),
                onTap: canAdmin ? () => _edit(w, x) : null,
                trailing: canAdmin
                    ? IconButton(
                        key: ValueKey('level-delete-${x.id}'),
                        tooltip: l.delete,
                        icon: const Icon(AppIcons.delete),
                        onPressed: () async {
                          final api = ref.read(apiProvider).inventory;
                          final done = await runAction(
                            context,
                            () => api.deleteReplenishmentLevel(id: x.id),
                          );
                          if (done && mounted) {
                            ref.invalidate(_levelsProvider(w.id));
                          }
                        },
                      )
                    : null,
              ),
          ],
        ],
      ),
    );
  }
}

class _LevelDialog extends ConsumerStatefulWidget {
  const _LevelDialog({required this.warehouse, this.level});
  final Warehouse warehouse;
  final ReplenishmentLevel? level;

  @override
  ConsumerState<_LevelDialog> createState() => _LevelDialogState();
}

class _LevelDialogState extends ConsumerState<_LevelDialog> {
  late String? _product = widget.level?.productId;
  late String? _productName = widget.level == null
      ? null
      : '${widget.level!.productCode} · ${widget.level!.productName}';
  late String? _unit = widget.level?.unit;
  late String? _location = widget.level?.locationId;
  final _min = DecimalInputController();
  final _max = DecimalInputController();
  String? _error;
  bool _saving = false;

  @override
  void initState() {
    super.initState();
    final level = widget.level;
    if (level == null) return;
    _min.text = editableDecimal(level.minQuantity);
    _max.text = editableDecimal(level.maxQuantity);
  }

  @override
  void dispose() {
    _min.dispose();
    _max.dispose();
    super.dispose();
  }

  Future<void> _save() async {
    if (_saving) return;
    final l = context.l10n;
    final (product, location) = (_product, _location);
    if (product == null || location == null) {
      return setState(() => _error = l.replenishLevelIncomplete);
    }
    final min = Decimal.tryParse(_min.decimal ?? '');
    final max = Decimal.tryParse(_max.decimal ?? '');
    if (min == null || max == null || min <= Decimal.zero || max < min) {
      return setState(() => _error = l.replenishMinMax);
    }
    final body = ReplenishmentLevelInput(
      locationId: location,
      productId: product,
      minQuantity: '$min',
      maxQuantity: '$max',
    );
    setState(() {
      _saving = true;
      _error = null;
    });
    try {
      final api = ref.read(apiProvider).inventory;
      final level = widget.level;
      if (level == null) {
        await api.createReplenishmentLevel(body: body);
      } else {
        await api.updateReplenishmentLevel(id: level.id, body: body);
      }
      if (mounted) Navigator.pop(context, true);
    } catch (e) {
      if (mounted) {
        setState(() {
          _error = errorMessage(e);
          _saving = false;
        });
      }
    }
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    const gap = SizedBox(height: 12);
    final places = [
      for (final x in widget.warehouse.locations)
        if (x.id == _location || (x.active && x.purpose == 'picking')) x,
    ];
    return PopScope(
      canPop: !_saving,
      child: AlertDialog(
        title: Text(
          widget.level == null ? l.replenishNewLevel : l.replenishLevels,
        ),
        content: SizedBox(
          width: 440,
          // What is changed while it saves would be lost.
          child: AbsorbPointer(
            absorbing: _saving,
            child: ExcludeFocus(
              excluding: _saving,
              child: SingleChildScrollView(
                child: Column(
                  mainAxisSize: MainAxisSize.min,
                  crossAxisAlignment: CrossAxisAlignment.stretch,
                  children: [
                    if (_productName != null) Text(_productName!),
                    SearchPicker<Product>(
                      label: l.product,
                      display: (p) => '${p.code} · ${p.name}',
                      search: (q) async =>
                          (await ref
                                  .read(apiProvider)
                                  .products
                                  .listProducts(q: q, limit: 20, active: true))
                              .items
                              .where((p) => p.productType != 'service')
                              .toList(),
                      onSelected: (p) => setState(() {
                        _product = p.id;
                        _productName = '${p.code} · ${p.name}';
                        _unit = p.unit;
                      }),
                    ),
                    gap,
                    DropdownButtonFormField<String>(
                      key: const ValueKey('level-location'),
                      initialValue: _location,
                      isExpanded: true,
                      decoration: InputDecoration(
                        labelText: l.replenishPickingLocation,
                      ),
                      items: [
                        for (final x in places)
                          DropdownMenuItem(value: x.id, child: Text(x.code)),
                      ],
                      onChanged: (v) => setState(() => _location = v),
                    ),
                    gap,
                    DecimalField(
                      fieldKey: const ValueKey('level-min'),
                      controller: _min,
                      decoration: InputDecoration(
                        labelText: l.replenishMin,
                        suffixText: _unit,
                      ),
                    ),
                    gap,
                    DecimalField(
                      fieldKey: const ValueKey('level-max'),
                      controller: _max,
                      decoration: InputDecoration(
                        labelText: l.replenishMax,
                        suffixText: _unit,
                      ),
                    ),
                    if (_error != null) ...[
                      gap,
                      Text(
                        _error!,
                        style: TextStyle(
                          color: Theme.of(context).colorScheme.error,
                        ),
                      ),
                    ],
                  ],
                ),
              ),
            ),
          ),
        ),
        actions: [
          TextButton(
            onPressed: _saving ? null : () => Navigator.pop(context),
            child: Text(l.cancel),
          ),
          TutorialTarget(
            id: 'level-save',
            child: FilledButton(
              key: const ValueKey('level-save'),
              onPressed: _saving ? null : _save,
              child: Text(l.save),
            ),
          ),
        ],
      ),
    );
  }
}
