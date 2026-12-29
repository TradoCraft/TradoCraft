import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';

import '../../app/api.dart';
import '../../l10n/l10n.dart';
import '../../shared/actions.dart';
import '../../shared/app_icons.dart';
import '../../shared/search_picker.dart';
import '../tutorial/targets.dart';
import 'inventory_common.dart';

final _rulesProvider = FutureProvider.autoDispose
    .family<List<PutAwayRule>, String>(
      (ref, warehouse) => ref
          .watch(apiProvider)
          .inventory
          .listPutAwayRules(warehouseId: warehouse),
    );

/// Where received goods go in a warehouse (ADR 0154): rules for a product, a family of products
/// or everything. Inventory administrators change them.
class PutAwayRulesPage extends ConsumerStatefulWidget {
  const PutAwayRulesPage({super.key, this.warehouse});

  /// The warehouse shown first.
  final String? warehouse;

  @override
  ConsumerState<PutAwayRulesPage> createState() => _PutAwayRulesPageState();
}

class _PutAwayRulesPageState extends ConsumerState<PutAwayRulesPage> {
  late String? _warehouse = widget.warehouse;

  Future<void> _edit(Warehouse w, PutAwayRule? rule) async {
    final saved = await showDialog<bool>(
      context: context,
      builder: (_) => _RuleDialog(warehouse: w, rule: rule),
    );
    if (saved == true) ref.invalidate(_rulesProvider(w.id));
  }

  String _goods(PutAwayRule r) {
    final l = context.l10n;
    if (r.productId != null) return '${r.productCode} · ${r.productName}';
    if (r.familyId != null) return '${l.putAwayFamily}: ${r.familyName}';
    return l.putAwayEverything;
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
    final rules = w == null ? null : ref.watch(_rulesProvider(w.id));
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
                    : context.go('/stock/put-away'),
                icon: const Icon(AppIcons.arrowBack),
              ),
              Text(
                l.putAwayRules,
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
              if (canAdmin && w != null)
                TutorialTarget(
                  id: 'rule-new',
                  child: FilledButton.icon(
                    key: const ValueKey('rule-new'),
                    icon: const Icon(AppIcons.add),
                    label: Text(l.putAwayNewRule),
                    onPressed: () => _edit(w, null),
                  ),
                ),
            ],
          ),
          const SizedBox(height: 12),
          Text(l.putAwayRulesHelp),
          const SizedBox(height: 12),
          if (all.hasError || (rules?.hasError ?? false))
            Text(errorMessage((all.error ?? rules?.error)!))
          else if (w != null && !(rules?.hasValue ?? false))
            const Center(child: CircularProgressIndicator())
          else if (w == null)
            Text(all.isLoading ? '' : l.stockNoWarehouses)
          else if (rules!.value!.isEmpty)
            Text(l.putAwayNoRules)
          else
            for (final r in rules.value!)
              ListTile(
                key: ValueKey('rule-${r.id}'),
                leading: const Icon(AppIcons.place),
                title: Text(_goods(r)),
                subtitle: Text(
                  [
                    r.location ?? '${l.whZone} ${r.zone}',
                    if (r.position > 0) '${l.putAwayOrder}: ${r.position}',
                  ].join(' · '),
                ),
                onTap: canAdmin ? () => _edit(w, r) : null,
                trailing: canAdmin
                    ? IconButton(
                        key: ValueKey('rule-delete-${r.id}'),
                        tooltip: l.delete,
                        icon: const Icon(AppIcons.delete),
                        onPressed: () async {
                          final api = ref.read(apiProvider).inventory;
                          if (await runAction(
                            context,
                            () => api.deletePutAwayRule(id: r.id),
                          )) {
                            ref.invalidate(_rulesProvider(w.id));
                          }
                        },
                      )
                    : null,
              ),
        ],
      ),
    );
  }
}

class _RuleDialog extends ConsumerStatefulWidget {
  const _RuleDialog({required this.warehouse, this.rule});
  final Warehouse warehouse;
  final PutAwayRule? rule;

  @override
  ConsumerState<_RuleDialog> createState() => _RuleDialogState();
}

class _RuleDialogState extends ConsumerState<_RuleDialog> {
  late String _goods = widget.rule?.productId != null
      ? 'product'
      : widget.rule?.familyId != null
      ? 'family'
      : 'all';
  late String? _product = widget.rule?.productId;
  late String? _productName = widget.rule?.productId == null
      ? null
      : '${widget.rule!.productCode} · ${widget.rule!.productName}';
  late String? _family = widget.rule?.familyId;
  late String? _location = widget.rule?.locationId;
  late String? _zone = widget.rule?.zone;
  late final _position = TextEditingController(
    text: '${widget.rule?.position ?? 0}',
  );
  List<ProductFamily> _families = const [];
  String? _error;
  bool _saving = false;

  /// The zones of the locations goods are kept in.
  late final List<String> _zones = {
    for (final l in widget.warehouse.locations)
      if (l.zone.isNotEmpty) l.zone,
    ?widget.rule?.zone,
  }.toList()..sort();

  @override
  void initState() {
    super.initState();
    ref
        .read(apiProvider)
        .products
        .listFamilies()
        .then((f) {
          if (mounted) setState(() => _families = f);
        })
        .catchError((Object e) {
          if (mounted) setState(() => _error = errorMessage(e));
        });
  }

  @override
  void dispose() {
    _position.dispose();
    super.dispose();
  }

  Future<void> _save() async {
    if (_saving) return;
    final l = context.l10n;
    final position = int.tryParse(_position.text.trim());
    if (position == null || position < 0) {
      return setState(() => _error = l.whPickSequenceInvalid);
    }
    if ((_goods == 'product' && _product == null) ||
        (_goods == 'family' && _family == null) ||
        (_location == null && _zone == null)) {
      return setState(() => _error = l.putAwayRuleIncomplete);
    }
    final body = PutAwayRuleInput(
      warehouseId: widget.warehouse.id,
      productId: _goods == 'product' ? _product : null,
      familyId: _goods == 'family' ? _family : null,
      locationId: _location,
      zone: _zone,
      position: position,
    );
    setState(() {
      _saving = true;
      _error = null;
    });
    try {
      final api = ref.read(apiProvider).inventory;
      final rule = widget.rule;
      if (rule == null) {
        await api.createPutAwayRule(body: body);
      } else {
        await api.updatePutAwayRule(id: rule.id, body: body);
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
    // A zone and a location are one choice: "any place of zone A", or one place.
    final place = _location != null
        ? 'l:$_location'
        : _zone != null
        ? 'z:$_zone'
        : null;
    final places = {
      for (final z in _zones) 'z:$z': l.putAwayAnyOf(z),
      for (final x in widget.warehouse.locations)
        if (x.id == _location ||
            (x.active && const {'storage', 'picking'}.contains(x.purpose)))
          'l:${x.id}': x.code,
    };
    return PopScope(
      canPop: !_saving,
      child: AlertDialog(
        title: Text(widget.rule == null ? l.putAwayNewRule : l.putAwayRules),
        content: SizedBox(
          width: 440,
          child: SingleChildScrollView(
            child: Column(
              mainAxisSize: MainAxisSize.min,
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: [
                DropdownButtonFormField<String>(
                  key: const ValueKey('rule-goods'),
                  initialValue: _goods,
                  isExpanded: true,
                  decoration: InputDecoration(labelText: l.putAwayGoods),
                  items: [
                    DropdownMenuItem(value: 'product', child: Text(l.product)),
                    DropdownMenuItem(
                      value: 'family',
                      child: Text(l.putAwayFamily),
                    ),
                    DropdownMenuItem(
                      value: 'all',
                      child: Text(l.putAwayEverything),
                    ),
                  ],
                  onChanged: (v) => setState(() => _goods = v ?? _goods),
                ),
                if (_goods == 'product') ...[
                  gap,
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
                    }),
                  ),
                ],
                if (_goods == 'family') ...[
                  gap,
                  DropdownButtonFormField<String>(
                    key: ValueKey('rule-family-${_families.length}'),
                    initialValue: _families.any((f) => f.id == _family)
                        ? _family
                        : null,
                    isExpanded: true,
                    decoration: InputDecoration(labelText: l.putAwayFamily),
                    items: [
                      for (final f in _families)
                        if (f.active || f.id == _family)
                          DropdownMenuItem(value: f.id, child: Text(f.name)),
                    ],
                    onChanged: (v) => setState(() => _family = v),
                  ),
                ],
                gap,
                DropdownButtonFormField<String>(
                  key: const ValueKey('rule-place'),
                  initialValue: places.containsKey(place) ? place : null,
                  isExpanded: true,
                  decoration: InputDecoration(labelText: l.stockTo),
                  items: [
                    for (final p in places.entries)
                      DropdownMenuItem(value: p.key, child: Text(p.value)),
                  ],
                  onChanged: (v) => setState(() {
                    _location = v!.startsWith('l:') ? v.substring(2) : null;
                    _zone = v.startsWith('z:') ? v.substring(2) : null;
                  }),
                ),
                gap,
                TextField(
                  key: const ValueKey('rule-position'),
                  controller: _position,
                  keyboardType: TextInputType.number,
                  decoration: InputDecoration(
                    labelText: l.putAwayOrder,
                    helperText: l.putAwayOrderHelp,
                    helperMaxLines: 3,
                    errorText: _error,
                    errorMaxLines: 3,
                  ),
                ),
              ],
            ),
          ),
        ),
        actions: [
          TextButton(
            onPressed: _saving ? null : () => Navigator.pop(context),
            child: Text(l.cancel),
          ),
          TutorialTarget(
            id: 'rule-save',
            child: FilledButton(
              key: const ValueKey('rule-save'),
              onPressed: _saving ? null : _save,
              child: Text(l.save),
            ),
          ),
        ],
      ),
    );
  }
}
