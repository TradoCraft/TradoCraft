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
import '../tutorial/targets.dart';
import 'inventory_common.dart';

const _classes = ['A', 'B', 'C'];

final _planProvider = FutureProvider.autoDispose.family<CountPlan, String>(
  (ref, warehouse) =>
      ref.watch(apiProvider).inventory.getCountPlan(warehouseId: warehouse),
);

/// The planned counts of a warehouse (ADR 0157): how often each class of products is counted, how
/// far that is, and which product is in which class. Inventory administrators change it.
class CountPlanPage extends ConsumerStatefulWidget {
  const CountPlanPage({super.key});

  @override
  ConsumerState<CountPlanPage> createState() => _CountPlanPageState();
}

class _CountPlanPageState extends ConsumerState<CountPlanPage> {
  String? _warehouse;
  bool _busy = false;

  Future<void> _settings(String warehouse, CountPlan plan) async {
    final saved = await showDialog<bool>(
      context: context,
      builder: (_) => _PlanDialog(warehouse: warehouse, plan: plan),
    );
    if (saved == true && mounted) ref.invalidate(_planProvider(warehouse));
  }

  Future<void> _open(String warehouse, String count) async {
    await context.push('/stock/counts/$count');
    if (mounted) ref.invalidate(_planProvider(warehouse));
  }

  Future<void> _countNow(String warehouse) async {
    setState(() => _busy = true);
    String? made;
    await runAction(context, () async {
      final d = await ref
          .read(apiProvider)
          .inventory
          .planCountNow(warehouseId: warehouse);
      made = d.count.id;
    });
    if (!mounted) return;
    setState(() => _busy = false);
    // Also after a refusal: someone else may have made it.
    ref.invalidate(_planProvider(warehouse));
    if (made != null) await _open(warehouse, made!);
  }

  Widget _class(CountPlan plan, CountPlanClass c) {
    final l = context.l10n;
    final currency = ref.watch(meProvider).value?.company.currency ?? 'EUR';
    final days = switch (c.classValue) {
      'A' => plan.aDays,
      'B' => plan.bDays,
      _ => plan.cDays,
    };
    return ListTile(
      key: ValueKey('plan-class-${c.classValue}'),
      leading: CircleAvatar(child: Text(c.classValue)),
      title: Text(
        [
          l.countPlanProducts(c.products),
          if (c.value != null)
            l.countPlanUsed(money(c.value, currency: currency)),
        ].join(' · '),
      ),
      subtitle: Text(l.countPlanProgress(c.due, c.places, c.perDay, days)),
    );
  }

  List<Widget> _plan(Warehouse w, CountPlan plan) {
    final l = context.l10n;
    final canWrite = hasPermission(ref, 'inventory.write');
    final canAdmin = hasPermission(ref, 'inventory.admin');
    final theme = Theme.of(context);
    final open = plan.openCountId;
    return [
      Wrap(
        spacing: 12,
        runSpacing: 8,
        children: [
          if (canAdmin)
            TutorialTarget(
              id: 'plan-settings',
              child: FilledButton.icon(
                key: const ValueKey('plan-settings'),
                icon: const Icon(AppIcons.settings),
                label: Text(l.countPlanSettings),
                onPressed: () => _settings(w.id, plan),
              ),
            ),
          if (open != null)
            OutlinedButton.icon(
              key: const ValueKey('plan-open'),
              icon: const Icon(AppIcons.factCheck),
              label: Text(l.countPlanOpen(plan.openCountNumber ?? '')),
              onPressed: () => _open(w.id, open),
            )
          else if (canWrite && plan.configured)
            TutorialTarget(
              id: 'plan-now',
              child: OutlinedButton.icon(
                key: const ValueKey('plan-now'),
                icon: const Icon(AppIcons.factCheck),
                label: Text(l.countPlanNow),
                onPressed: _busy || plan.classes.every((c) => c.due == 0)
                    ? null
                    : () => _countNow(w.id),
              ),
            ),
        ],
      ),
      const SizedBox(height: 12),
      if (!plan.configured)
        Text(l.countPlanNone)
      else ...[
        if (!plan.active) Text(l.countPlanPaused),
        for (final c in plan.classes) _class(plan, c),
        if (Decimal.parse(plan.olderShare) > Decimal.zero)
          Text(l.countPlanOlder(number(plan.olderShare))),
        if (plan.unknownProducts > 0)
          Text(
            l.countPlanUnknown(plan.unknownProducts),
            key: const ValueKey('plan-unknown'),
            style: TextStyle(color: theme.colorScheme.error),
          ),
        const SizedBox(height: 16),
        Text(
          l.countPlanClassified(date(plan.classifiedOn)),
          style: theme.textTheme.titleMedium,
        ),
        const SizedBox(height: 8),
        _Products(
          // Saving the plan works the classes out again, and so does a new month.
          key: ValueKey('${w.id}-${plan.updatedAt}-${plan.classifiedOn}'),
          warehouse: w.id,
          onChanged: () => ref.invalidate(_planProvider(w.id)),
        ),
      ],
    ];
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final all = ref.watch(warehousesProvider);
    final warehouses = [
      for (final w in all.value ?? const <Warehouse>[])
        if (w.active) w,
    ];
    final w =
        warehouses.where((w) => w.id == _warehouse).firstOrNull ??
        warehouses.firstOrNull;
    final plan = w == null ? null : ref.watch(_planProvider(w.id));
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
                    : context.go('/stock/counts'),
                icon: const Icon(AppIcons.arrowBack),
              ),
              Text(
                l.countPlanTitle,
                style: Theme.of(context).textTheme.headlineSmall,
              ),
              if (warehouses.length > 1)
                DropdownButton<String>(
                  key: const ValueKey('plan-warehouse'),
                  value: w?.id,
                  items: [
                    for (final x in warehouses)
                      DropdownMenuItem(
                        value: x.id,
                        child: Text('${x.code} · ${x.name}'),
                      ),
                  ],
                  onChanged: _busy
                      ? null
                      : (v) => setState(() => _warehouse = v),
                ),
            ],
          ),
          const SizedBox(height: 12),
          Text(l.countPlanHelp),
          const SizedBox(height: 12),
          if (all.hasError || (plan?.hasError ?? false))
            Text(errorMessage((all.error ?? plan?.error)!))
          else if (w != null && !(plan?.hasValue ?? false))
            const Center(child: CircularProgressIndicator())
          else if (w == null)
            Text(all.isLoading ? '' : l.stockNoWarehouses)
          else
            ..._plan(w, plan!.requireValue),
        ],
      ),
    );
  }
}

/// The products of a warehouse with their class.
class _Products extends ConsumerStatefulWidget {
  const _Products({
    super.key,
    required this.warehouse,
    required this.onChanged,
  });

  final String warehouse;
  final VoidCallback onChanged;

  @override
  ConsumerState<_Products> createState() => _ProductsState();
}

class _ProductsState extends ConsumerState<_Products> {
  static const _page = 50;
  final _search = TextEditingController();

  /// A class, '?' for those without a known cost, or null for all.
  String? _filter;
  List<CountClass>? _items;
  int _total = 0;
  String? _error;
  bool _saving = false;
  bool _loading = false;

  /// The search the shown products are the answer to.
  String _query = '';

  /// Counts the loads: only the last one is shown.
  int _loads = 0;

  @override
  void initState() {
    super.initState();
    _load();
  }

  @override
  void dispose() {
    _search.dispose();
    super.dispose();
  }

  Future<void> _load({bool more = false}) async {
    final load = ++_loads;
    final have = more ? _items ?? const <CountClass>[] : const <CountClass>[];
    final q = more ? _query : _search.text.trim();
    setState(() => _loading = true);
    try {
      final page = await ref
          .read(apiProvider)
          .inventory
          .listCountClasses(
            warehouseId: widget.warehouse,
            classValue: _filter == '?' ? null : _filter,
            unknownCost: _filter == '?' ? true : null,
            q: q.isEmpty ? null : q,
            limit: _page,
            offset: have.length,
          );
      if (!mounted || load != _loads) return;
      setState(() {
        _error = null;
        _loading = false;
        _query = q;
        _items = [...have, ...page.items];
        _total = page.total;
      });
    } catch (e) {
      if (!mounted || load != _loads) return;
      setState(() {
        _error = errorMessage(e);
        _loading = false;
        // The products of the search or class before must not stand under the new one.
        if (!more) _items = null;
      });
    }
  }

  Future<void> _set(CountClass x, String? to) async {
    setState(() => _saving = true);
    final done = await runAction(
      context,
      () => ref
          .read(apiProvider)
          .inventory
          .setCountClass(
            warehouseId: widget.warehouse,
            productId: x.productId,
            body: CountClassInput(classValue: to),
          ),
    );
    if (!mounted) return;
    setState(() => _saving = false);
    if (!done) return;
    widget.onChanged();
    await _load();
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final canAdmin = hasPermission(ref, 'inventory.admin');
    final currency = ref.watch(meProvider).value?.company.currency ?? 'EUR';
    final items = _items;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        Wrap(
          spacing: 12,
          runSpacing: 8,
          crossAxisAlignment: WrapCrossAlignment.center,
          children: [
            SizedBox(
              width: 280,
              child: TextField(
                key: const ValueKey('plan-search'),
                controller: _search,
                decoration: InputDecoration(
                  labelText: l.search,
                  prefixIcon: const Icon(AppIcons.search),
                ),
                onSubmitted: (_) => _load(),
              ),
            ),
            DropdownButton<String?>(
              key: const ValueKey('plan-filter'),
              value: _filter,
              items: [
                DropdownMenuItem(
                  value: null,
                  child: Text(l.countPlanAllClasses),
                ),
                for (final c in _classes)
                  DropdownMenuItem(value: c, child: Text(l.countPlanClass(c))),
                DropdownMenuItem(value: '?', child: Text(l.countPlanNoCost)),
              ],
              onChanged: (v) {
                setState(() => _filter = v);
                _load();
              },
            ),
          ],
        ),
        if (_error != null) Text(_error!),
        if (items == null && _error == null)
          const Center(child: CircularProgressIndicator()),
        for (final x in items ?? const <CountClass>[])
          ListTile(
            key: ValueKey('plan-product-${x.productId}'),
            title: Text('${x.productCode} · ${x.productName}'),
            subtitle: Text(
              [
                if (x.value != null)
                  l.countPlanUsed(money(x.value, currency: currency)),
                if (Decimal.parse(x.unknownQuantity) > Decimal.zero)
                  l.countPlanUnknownUse(
                    '${number(x.unknownQuantity)} ${x.unit}',
                  ),
              ].join(' · '),
            ),
            trailing: canAdmin
                ? DropdownButton<String?>(
                    key: ValueKey('plan-class-of-${x.productId}'),
                    value: x.fixedClass,
                    items: [
                      DropdownMenuItem(
                        value: null,
                        child: Text(l.countPlanAuto(x.computedClass)),
                      ),
                      for (final c in _classes)
                        DropdownMenuItem(
                          value: c,
                          child: Text(l.countPlanClass(c)),
                        ),
                    ],
                    onChanged: _saving ? null : (v) => _set(x, v),
                  )
                : Text(l.countPlanClass(x.classValue)),
          ),
        if (items != null && items.length < _total)
          TextButton(
            onPressed: _loading ? null : () => _load(more: true),
            child: Text(l.loadMore),
          ),
      ],
    );
  }
}

class _PlanDialog extends ConsumerStatefulWidget {
  const _PlanDialog({required this.warehouse, required this.plan});

  final String warehouse;
  final CountPlan plan;

  @override
  ConsumerState<_PlanDialog> createState() => _PlanDialogState();
}

class _PlanDialogState extends ConsumerState<_PlanDialog> {
  late bool _active = !widget.plan.configured || widget.plan.active;
  late final _months = TextEditingController(
    text: '${widget.plan.periodMonths}',
  );
  late final _a = DecimalInputController(
    text: editableDecimal(widget.plan.aShare),
    scale: 2,
    percentagePoints: true,
  );
  late final _b = DecimalInputController(
    text: editableDecimal(widget.plan.bShare),
    scale: 2,
    percentagePoints: true,
  );
  late final _days = [
    for (final d in [widget.plan.aDays, widget.plan.bDays, widget.plan.cDays])
      TextEditingController(text: '$d'),
  ];
  late final _percent = DecimalInputController(
    text: editableDecimal(widget.plan.tolerancePercent),
    scale: 2,
    percentagePoints: true,
  );
  late final _value = DecimalInputController(
    text: editableDecimal(widget.plan.toleranceValue),
    scale: 2,
  );
  String? _error;
  bool _saving = false;

  @override
  void dispose() {
    for (final c in [_months, _a, _b, ..._days, _percent, _value]) {
      c.dispose();
    }
    super.dispose();
  }

  Future<void> _save() async {
    final months = int.tryParse(_months.text.trim());
    final a = Decimal.tryParse(_a.decimal ?? '');
    final b = Decimal.tryParse(_b.decimal ?? '');
    final days = [for (final d in _days) int.tryParse(d.text.trim())];
    if (months == null ||
        months < 1 ||
        months > 36 ||
        a == null ||
        b == null ||
        a <= Decimal.zero ||
        a >= b ||
        b > Decimal.fromInt(100) ||
        days.any((d) => d == null || d < 1 || d > 1095)) {
      setState(() => _error = context.l10n.countPlanInvalid);
      return;
    }
    // Empty: not looked at.
    final percent = Decimal.tryParse(_percent.decimal ?? '');
    final value = Decimal.tryParse(_value.decimal ?? '');
    bool wrong(DecimalInputController c, Decimal? d) =>
        c.text.trim().isNotEmpty && (d == null || d < Decimal.zero);
    if (wrong(_percent, percent) ||
        wrong(_value, value) ||
        (percent != null && percent > Decimal.fromInt(100))) {
      setState(() => _error = context.l10n.countPlanToleranceInvalid);
      return;
    }
    setState(() {
      _saving = true;
      _error = null;
    });
    try {
      await ref
          .read(apiProvider)
          .inventory
          .setCountPlan(
            warehouseId: widget.warehouse,
            body: CountPlanInput(
              active: _active,
              periodMonths: months,
              aShare: '$a',
              bShare: '$b',
              aDays: days[0]!,
              bDays: days[1]!,
              cDays: days[2]!,
              tolerancePercent: percent?.toString(),
              toleranceValue: value?.toString(),
            ),
          );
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
    final currency = ref.watch(meProvider).value?.company.currency ?? 'EUR';
    return PopScope(
      canPop: !_saving,
      child: AlertDialog(
        title: Text(l.countPlanTitle),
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
                    SwitchListTile(
                      key: const ValueKey('plan-active'),
                      contentPadding: EdgeInsets.zero,
                      title: Text(l.countPlanActive),
                      value: _active,
                      onChanged: (v) => setState(() => _active = v),
                    ),
                    gap,
                    TextField(
                      key: const ValueKey('plan-months'),
                      controller: _months,
                      keyboardType: TextInputType.number,
                      decoration: InputDecoration(labelText: l.countPlanMonths),
                    ),
                    gap,
                    DecimalField(
                      fieldKey: const ValueKey('plan-a-share'),
                      controller: _a,
                      decoration: InputDecoration(labelText: l.countPlanAShare),
                    ),
                    gap,
                    DecimalField(
                      fieldKey: const ValueKey('plan-b-share'),
                      controller: _b,
                      decoration: InputDecoration(labelText: l.countPlanBShare),
                    ),
                    for (final (i, c) in _classes.indexed) ...[
                      gap,
                      TextField(
                        key: ValueKey('plan-days-$c'),
                        controller: _days[i],
                        keyboardType: TextInputType.number,
                        decoration: InputDecoration(
                          labelText: l.countPlanDays(c),
                        ),
                      ),
                    ],
                    gap,
                    Text(l.countPlanTolerance),
                    DecimalField(
                      fieldKey: const ValueKey('plan-tolerance-percent'),
                      controller: _percent,
                      decoration: InputDecoration(
                        labelText: l.countPlanTolerancePercent,
                      ),
                    ),
                    gap,
                    DecimalField(
                      fieldKey: const ValueKey('plan-tolerance-value'),
                      controller: _value,
                      decoration: InputDecoration(
                        labelText: l.countPlanToleranceValue(currency),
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
            id: 'plan-save',
            child: FilledButton(
              key: const ValueKey('plan-save'),
              onPressed: _saving ? null : _save,
              child: Text(l.save),
            ),
          ),
        ],
      ),
    );
  }
}
