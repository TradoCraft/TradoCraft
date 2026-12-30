import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';

import '../../app/api.dart';
import '../../l10n/l10n.dart';
import '../../shared/actions.dart';
import '../../shared/app_icons.dart';
import '../../shared/entity_list.dart';
import '../../shared/format.dart';
import '../../shared/search_picker.dart';
import '../tutorial/targets.dart';
import 'inventory_common.dart';
import 'trace_screen.dart' show traceLocation;

/// Counts the changes of a lot's status. A lot opens in a tab of its own, so the list behind it
/// hears of a change this way.
class LotChanges extends Notifier<int> {
  @override
  int build() => 0;

  void add() => state++;
}

final lotChangesProvider = NotifierProvider<LotChanges, int>(LotChanges.new);

/// Lots with their quality (ADR 0160): in quarantine or blocked, a lot stays in stock but is not
/// reserved, shipped or used.
class LotsPage extends ConsumerStatefulWidget {
  const LotsPage({super.key});

  @override
  ConsumerState<LotsPage> createState() => _LotsPageState();
}

class _LotsPageState extends ConsumerState<LotsPage> {
  final _list = GlobalKey<EntityListState<Lot>>();
  String? _status;
  bool _inStock = true;

  @override
  Widget build(BuildContext context) {
    ref.listen(lotChangesProvider, (_, _) => _list.currentState?.reload());
    final l = context.l10n;
    final api = ref.watch(apiProvider);
    return EntityList<Lot>(
      key: _list,
      title: l.lotsTitle,
      load: (q, offset, limit) async {
        final page = await api.inventory.pageLots(
          status: _status,
          inStock: _inStock,
          q: q,
          limit: limit,
          offset: offset,
        );
        return (page.items, page.total);
      },
      filters: DropdownButton<String?>(
        key: const ValueKey('lot-status-filter'),
        value: _status,
        hint: Text(l.allStatuses),
        items: [
          DropdownMenuItem(value: null, child: Text(l.allStatuses)),
          for (final s in const ['available', 'quarantine', 'blocked'])
            DropdownMenuItem(value: s, child: Text(l.lotStatus(s))),
        ],
        onChanged: (s) {
          setState(() => _status = s);
          _list.currentState?.reload();
        },
      ),
      moreFilters: FilterChip(
        label: Text(l.stockOnlyInStock),
        selected: _inStock,
        onSelected: (v) {
          setState(() => _inStock = v);
          _list.currentState?.reload();
        },
      ),
      actions: [
        OutlinedButton.icon(
          key: const ValueKey('lot-rules'),
          icon: const Icon(AppIcons.tune),
          label: Text(l.lotRulesTitle),
          onPressed: () => context.push('/stock/lot-rules'),
        ),
      ],
      columns: [
        EntityColumn(l.stockLot, (x) => x.lotNumber, flex: 2),
        EntityColumn(
          l.product,
          (x) => '${x.productCode} · ${x.productName}',
          flex: 3,
        ),
        EntityColumn(l.stockExpiry, (x) => date(x.expiryDate)),
        EntityColumn(
          l.stockOnHand,
          (x) => '${number(x.onHand)} ${x.unit}',
          numeric: true,
        ),
        EntityColumn(
          l.status,
          (x) => l.lotStatus(x.status),
          cell: (context, x) => Text(
            l.lotStatus(x.status),
            style: x.status == 'available'
                ? null
                : TextStyle(color: Theme.of(context).colorScheme.error),
          ),
        ),
        EntityColumn(l.lotReason, (x) => x.statusReason, flex: 3),
      ],
      locationOf: (x) => '/stock/lots/${x.id}',
      onOpen: (x) async =>
          await context.push<bool>('/stock/lots/${x.id}') ?? true,
    );
  }
}

/// One lot: its status and why, where it is, and what was decided about it.
class LotScreen extends ConsumerStatefulWidget {
  const LotScreen({super.key, required this.id});
  final String id;

  @override
  ConsumerState<LotScreen> createState() => _LotScreenState();
}

class _LotScreenState extends ConsumerState<LotScreen> {
  LotDetail? _d;
  List<StockRow> _rows = const [];
  String? _error;
  bool _busy = false;
  bool _changed = false;

  @override
  void initState() {
    super.initState();
    _load();
  }

  Future<void> _load() async {
    final api = ref.read(apiProvider).inventory;
    try {
      final d = await api.getLot(id: widget.id);
      if (!mounted) return;
      // Shown at once: the status matters, also when the places cannot be read.
      setState(() {
        _d = d;
        _error = null;
      });
      final rows = <StockRow>[];
      while (true) {
        final page = await api.listStock(
          lotId: widget.id,
          limit: 1000,
          offset: rows.length,
        );
        rows.addAll(page.items);
        if (page.items.isEmpty || rows.length >= page.total) break;
      }
      if (mounted) setState(() => _rows = rows);
    } catch (e) {
      if (mounted) setState(() => _error = errorMessage(e));
    }
  }

  Future<void> _set(LotStatus to, String title) async {
    final from = LotStatus.fromJson(_d!.lot.status);
    final reason = await showDialog<String>(
      context: context,
      builder: (_) =>
          ReasonDialog(title: title, required: to != LotStatus.available),
    );
    if (reason == null || !mounted) return;
    setState(() {
      _busy = true;
      _error = null;
    });
    // Read now: the tab can be closed while the request runs.
    final changes = ref.read(lotChangesProvider.notifier);
    String? problem;
    try {
      final d = await ref
          .read(apiProvider)
          .inventory
          .setLotStatus(
            id: widget.id,
            // What was shown: someone else may have decided meanwhile.
            body: LotStatusInput(from: from, to: to, reason: reason),
          );
      _changed = true;
      changes.add();
      if (mounted) setState(() => _d = d);
    } catch (e) {
      problem = errorMessage(e);
    }
    if (!mounted) return;
    await _load();
    if (mounted) {
      setState(() {
        _busy = false;
        _error = problem ?? _error;
      });
    }
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final theme = Theme.of(context);
    final d = _d;
    if (d == null) {
      return Scaffold(
        body: Center(
          child: _error == null
              ? const CircularProgressIndicator()
              : Text(_error!),
        ),
      );
    }
    final lot = d.lot;
    final canWrite = hasPermission(ref, 'inventory.write');
    final canAdmin = hasPermission(ref, 'inventory.admin');
    final restricted = lot.status != 'available';
    return Scaffold(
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
                    : context.go('/stock/lots'),
                icon: const Icon(AppIcons.arrowBack),
              ),
              Text(
                '${l.stockLot} ${lot.lotNumber}',
                style: theme.textTheme.headlineSmall,
              ),
              Chip(
                key: const ValueKey('lot-status'),
                label: Text(l.lotStatus(lot.status)),
                backgroundColor: restricted
                    ? theme.colorScheme.errorContainer
                    : null,
                visualDensity: VisualDensity.compact,
              ),
            ],
          ),
          const SizedBox(height: 8),
          Wrap(
            children: [
              InfoItem(l.product, '${lot.productCode} · ${lot.productName}'),
              InfoItem(l.stockOnHand, '${number(lot.onHand)} ${lot.unit}'),
              InfoItem(l.stockReserved, number(lot.reserved)),
              if (lot.expiryDate != null)
                InfoItem(l.stockExpiry, date(lot.expiryDate)),
              if (lot.statusReason.isNotEmpty)
                InfoItem(l.lotReason, lot.statusReason),
              if (lot.notes.isNotEmpty) InfoItem(l.stockNote, lot.notes),
            ],
          ),
          if (restricted) ...[
            Text(l.lotRestrictedHelp),
            if ((num.tryParse(lot.reserved) ?? 0) > 0)
              Text(
                l.lotReservedHelp('${number(lot.reserved)} ${lot.unit}'),
                key: const ValueKey('lot-reserved'),
                style: TextStyle(color: theme.colorScheme.error),
              ),
            if (canWrite && !canAdmin) Text(l.lotReleaseHelp),
          ],
          if (_error != null)
            Text(_error!, style: TextStyle(color: theme.colorScheme.error)),
          const SizedBox(height: 8),
          Wrap(
            spacing: 8,
            runSpacing: 8,
            children: [
              TutorialTarget(
                id: 'lot-trace',
                child: OutlinedButton.icon(
                  key: const ValueKey('lot-trace'),
                  icon: const Icon(AppIcons.accountTree),
                  label: Text(l.traceTitle),
                  onPressed: () =>
                      context.push(traceLocation(serial: false, id: lot.id)),
                ),
              ),
              if (canAdmin && restricted)
                FilledButton(
                  key: const ValueKey('lot-release'),
                  onPressed: _busy
                      ? null
                      : () => _set(LotStatus.available, l.lotRelease),
                  child: Text(l.lotRelease),
                ),
              if (lot.status == 'available' ? canWrite : canAdmin)
                if (lot.status != 'quarantine')
                  OutlinedButton(
                    key: const ValueKey('lot-quarantine'),
                    onPressed: _busy
                        ? null
                        : () => _set(LotStatus.quarantine, l.lotToQuarantine),
                    child: Text(l.lotToQuarantine),
                  ),
              if (canWrite && lot.status != 'blocked')
                TutorialTarget(
                  id: 'lot-block',
                  child: OutlinedButton(
                    key: const ValueKey('lot-block'),
                    onPressed: _busy
                        ? null
                        : () => _set(LotStatus.blocked, l.lotBlock),
                    child: Text(l.lotBlock),
                  ),
                ),
            ],
          ),
          SectionTitle(l.stockLocations),
          if (_rows.isEmpty) Text(l.stockNothingInStock),
          for (final r in _rows)
            ListTile(
              dense: true,
              leading: const Icon(AppIcons.place),
              title: Text(r.location),
              trailing: Text('${number(r.onHand)} ${r.unit}'),
            ),
          if (d.history.isNotEmpty) SectionTitle(l.lotHistory),
          for (final h in d.history)
            ListTile(
              dense: true,
              title: Text(
                [
                  h.fromStatus == null
                      ? l.lotArrivedInQuarantine
                      : l.lotStatus(h.toStatus),
                  if (h.reason.isNotEmpty) h.reason,
                ].join(' · '),
              ),
              subtitle: Text('${date(h.changedAt)} · ${h.changedByName}'),
            ),
        ],
      ),
    );
  }
}

/// Asks for a reason; answers null when cancelled.
class ReasonDialog extends StatefulWidget {
  const ReasonDialog({super.key, required this.title, required this.required});
  final String title;
  final bool required;

  @override
  State<ReasonDialog> createState() => _ReasonDialogState();
}

class _ReasonDialogState extends State<ReasonDialog> {
  final _reason = TextEditingController();
  bool _missing = false;

  @override
  void dispose() {
    _reason.dispose();
    super.dispose();
  }

  void _done() {
    final reason = _reason.text.trim();
    if (reason.isEmpty && widget.required) {
      return setState(() => _missing = true);
    }
    Navigator.pop(context, reason);
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    return AlertDialog(
      title: Text(widget.title),
      content: TextField(
        key: const ValueKey('lot-reason'),
        controller: _reason,
        autofocus: true,
        decoration: InputDecoration(
          labelText: l.lotReason,
          errorText: _missing ? l.lotReasonRequired : null,
        ),
        onSubmitted: (_) => _done(),
      ),
      actions: [
        TextButton(
          onPressed: () => Navigator.pop(context),
          child: Text(l.cancel),
        ),
        TutorialTarget(
          id: 'reason-confirm',
          child: FilledButton(
            key: const ValueKey('lot-confirm'),
            onPressed: _done,
            child: Text(widget.title),
          ),
        ),
      ],
    );
  }
}

final _rulesProvider = FutureProvider.autoDispose<List<QuarantineRule>>(
  (ref) => ref.watch(apiProvider).inventory.listQuarantineRules(),
);

/// The products and suppliers whose new lots start in quarantine.
class LotRulesPage extends ConsumerStatefulWidget {
  const LotRulesPage({super.key});

  @override
  ConsumerState<LotRulesPage> createState() => _LotRulesPageState();
}

class _LotRulesPageState extends ConsumerState<LotRulesPage> {
  /// Counts the rules that were added, so that the pickers start empty again.
  int _added = 0;

  Future<void> _add(QuarantineRuleInput body) async {
    await runAction(
      context,
      () => ref.read(apiProvider).inventory.createQuarantineRule(body: body),
    );
    if (!mounted) return;
    setState(() => _added++);
    ref.invalidate(_rulesProvider);
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final canAdmin = hasPermission(ref, 'inventory.admin');
    final rules = ref.watch(_rulesProvider);
    final api = ref.watch(apiProvider);
    return Scaffold(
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
                    ? context.pop()
                    : context.go('/stock/lots'),
                icon: const Icon(AppIcons.arrowBack),
              ),
              Text(
                l.lotRulesTitle,
                style: Theme.of(context).textTheme.headlineSmall,
              ),
            ],
          ),
          const SizedBox(height: 8),
          Text(l.lotRulesHelp),
          const SizedBox(height: 12),
          if (canAdmin)
            Wrap(
              spacing: 12,
              runSpacing: 12,
              children: [
                SizedBox(
                  width: 320,
                  child: SearchPicker<Product>(
                    key: ValueKey('rule-product-$_added'),
                    label: l.lotRuleProduct,
                    display: (p) => '${p.code} · ${p.name}',
                    search: (q) async => [
                      for (final p in (await api.products.listProducts(
                        q: q,
                        limit: 50,
                      )).items)
                        if (p.tracking == 'lot') p,
                    ],
                    onSelected: (p) =>
                        _add(QuarantineRuleInput(productId: p.id)),
                  ),
                ),
                if (hasPermission(ref, 'purchasing.read'))
                  SizedBox(
                    width: 320,
                    child: SearchPicker<Supplier>(
                      key: ValueKey('rule-supplier-$_added'),
                      label: l.lotRuleSupplier,
                      display: (s) => '${s.code} · ${s.name}',
                      search: (q) async {
                        final n = q.toLowerCase();
                        return [
                          for (final s in await api.purchasing.listSuppliers(
                            activeOnly: true,
                          ))
                            if ('${s.code} ${s.name}'.toLowerCase().contains(n))
                              s,
                        ];
                      },
                      onSelected: (s) =>
                          _add(QuarantineRuleInput(supplierId: s.id)),
                    ),
                  ),
              ],
            ),
          const SizedBox(height: 12),
          if (rules.hasError)
            Text(errorMessage(rules.error!))
          else if (!rules.hasValue)
            const Center(child: CircularProgressIndicator())
          else if (rules.value!.isEmpty)
            Text(l.lotRulesNone)
          else
            for (final r in rules.value!)
              ListTile(
                key: ValueKey('lot-rule-${r.id}'),
                title: Text(
                  r.productId != null
                      ? '${r.productCode} · ${r.productName}'
                      : r.supplierName ?? '',
                ),
                subtitle: Text(
                  r.productId != null ? l.product : l.purchSupplier,
                ),
                trailing: canAdmin
                    ? IconButton(
                        key: ValueKey('lot-rule-delete-${r.id}'),
                        tooltip: l.delete,
                        icon: const Icon(AppIcons.delete),
                        onPressed: () async {
                          if (await runAction(
                            context,
                            () => api.inventory.deleteQuarantineRule(id: r.id),
                          )) {
                            ref.invalidate(_rulesProvider);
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
