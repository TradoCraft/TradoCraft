import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';

import '../../app/api.dart';
import '../../app/workspace.dart' show TabScope;
import '../../l10n/l10n.dart';
import '../../shared/actions.dart';
import '../../shared/app_icons.dart';
import '../../shared/entity_list.dart';
import '../../shared/format.dart';
import '../../shared/search_picker.dart';
import '../tutorial/targets.dart';
import 'inventory_common.dart';
import 'lots_page.dart' show ReasonDialog;
import 'trace_screen.dart' show traceLocation;

/// Counts the changes of recalls. A recall opens in a tab of its own, so the list behind it hears of
/// a change this way.
class RecallChanges extends Notifier<int> {
  @override
  int build() => 0;

  void add() => state++;
}

final recallChangesProvider = NotifierProvider<RecallChanges, int>(
  RecallChanges.new,
);

/// Whether the user may start and change recalls: the list of customers is part of one.
bool mayRecall(WidgetRef ref) =>
    hasPermission(ref, 'inventory.write') &&
    hasPermission(ref, 'customers.read');

String _status(AppLocalizations l, String status) =>
    status == 'open' ? l.recallOpen : l.recallClosed;

/// Asks why, starts a recall of a lot or serial unit and opens it (ADR 0162).
Future<void> startRecall(
  BuildContext context,
  WidgetRef ref, {
  required bool serial,
  required String id,
}) async {
  final api = ref.read(apiProvider).inventory;
  final changes = ref.read(recallChangesProvider.notifier);
  final reason = await showDialog<String>(
    context: context,
    builder: (context) =>
        ReasonDialog(title: context.l10n.recallStart, required: true),
  );
  if (reason == null || !context.mounted) return;
  RecallDetail? d;
  await runAction(context, () async {
    d = await api.createRecall(
      body: RecallInput(
        lotId: serial ? null : id,
        serialUnitId: serial ? id : null,
        reason: reason,
      ),
    );
    changes.add();
  });
  if (d != null && context.mounted) {
    context.push('/stock/recalls/${d!.recall.id}');
  }
}

/// Goods that are called back, and how far that is.
class RecallsPage extends ConsumerStatefulWidget {
  const RecallsPage({super.key});

  @override
  ConsumerState<RecallsPage> createState() => _RecallsPageState();
}

class _RecallsPageState extends ConsumerState<RecallsPage> {
  final _list = GlobalKey<EntityListState<Recall>>();
  String? _filter = 'open';

  @override
  Widget build(BuildContext context) {
    ref.listen(recallChangesProvider, (_, _) => _list.currentState?.reload());
    final l = context.l10n;
    final api = ref.watch(apiProvider);
    return EntityList<Recall>(
      key: _list,
      title: l.recallsTitle,
      load: (q, offset, limit) async {
        final page = await api.inventory.listRecalls(
          status: _filter,
          q: q,
          limit: limit,
          offset: offset,
        );
        return (page.items, page.total);
      },
      filters: DropdownButton<String?>(
        key: const ValueKey('recall-status-filter'),
        value: _filter,
        hint: Text(l.allStatuses),
        items: [
          DropdownMenuItem(value: null, child: Text(l.allStatuses)),
          for (final s in const ['open', 'closed'])
            DropdownMenuItem(value: s, child: Text(_status(l, s))),
        ],
        onChanged: (s) {
          setState(() => _filter = s);
          _list.currentState?.reload();
        },
      ),
      columns: [
        EntityColumn(l.recallTitle, (x) => x.number, flex: 2),
        EntityColumn(
          l.product,
          (x) => '${x.productCode} · ${x.itemNumber}',
          flex: 3,
        ),
        EntityColumn(l.lotReason, (x) => x.reason, flex: 3),
        EntityColumn(
          l.recallCustomers,
          (x) => l.recallProgress(x.handledCount, x.customerCount),
          flex: 2,
        ),
        EntityColumn(l.status, (x) => _status(l, x.status)),
        EntityColumn(l.date, (x) => date(x.createdAt)),
      ],
      locationOf: (x) => '/stock/recalls/${x.id}',
      onOpen: (x) async {
        await context.push('/stock/recalls/${x.id}');
        return true;
      },
    );
  }
}

/// One recall: the customers to reach, what they received, and what was agreed with each.
class RecallScreen extends ConsumerStatefulWidget {
  const RecallScreen({super.key, required this.id});
  final String id;

  @override
  ConsumerState<RecallScreen> createState() => _RecallScreenState();
}

class _RecallScreenState extends ConsumerState<RecallScreen> {
  RecallDetail? _d;
  String? _error;
  bool _busy = true;

  @override
  void initState() {
    super.initState();
    _run((api) => api.getRecall(id: widget.id));
  }

  Future<void> _reload() => _run((api) => api.getRecall(id: widget.id));

  /// Every action answers with the recall as it is afterwards.
  Future<void> _change(Future<RecallDetail> Function(InventoryClient) act) {
    // Read now: the tab can be closed while the request runs.
    final changes = ref.read(recallChangesProvider.notifier);
    return _run((api) async {
      final d = await act(api);
      changes.add();
      return d;
    });
  }

  Future<void> _run(Future<RecallDetail> Function(InventoryClient) act) async {
    final api = ref.read(apiProvider).inventory;
    if (mounted) {
      setState(() {
        _busy = true;
        _error = null;
      });
    }
    try {
      final d = await act(api);
      if (!mounted) return;
      TabScope.reportTitle(context, d.recall.number);
      setState(() => _d = d);
    } catch (e) {
      if (mounted) setState(() => _error = errorMessage(e));
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  Future<void> _addCustomer() async {
    final input = await showDialog<RecallCustomerInput>(
      context: context,
      builder: (_) => const _AddCustomerDialog(),
    );
    if (input != null) {
      await _change((api) => api.addRecallCustomer(id: widget.id, body: input));
    }
  }

  Future<void> _edit(RecallCustomer c) async {
    final input = await showDialog<RecallCustomerUpdate>(
      context: context,
      builder: (_) => _CustomerDialog(customer: c),
    );
    if (input != null) {
      await _change(
        (api) => api.updateRecallCustomer(
          id: widget.id,
          customerId: c.customerId,
          body: input,
        ),
      );
    }
  }

  Widget _customer(RecallCustomer c, bool canEdit) {
    final l = context.l10n;
    final theme = Theme.of(context);
    final handled = c.handledAt != null;
    return Card(
      child: ListTile(
        key: ValueKey('recall-customer-${c.customerId}'),
        leading: Icon(
          handled ? AppIcons.checkCircle : AppIcons.person,
          semanticLabel: handled ? l.recallHandled : l.recallNotHandled,
        ),
        title: Text(c.customerName),
        subtitle: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            for (final g in c.goods)
              Text(
                [
                  '${g.productCode} ${g.number}',
                  '${number(g.quantity)} ${g.unit}',
                  ?g.documentNumber,
                  if (g.shippedAt != null) date(g.shippedAt),
                ].join(' · '),
              ),
            if (!c.fromTrace) Text(l.recallByHand),
            if (c.note.isNotEmpty) Text(c.note),
            Text(
              handled
                  ? l.recallHandledBy(c.handledByName ?? '', date(c.handledAt))
                  : l.recallNotHandled,
            ),
            if (c.mail != null)
              Text(
                [
                  l.recallMailed(date(c.mailedAt)),
                  switch (c.mail) {
                    'queued' => l.mergeQueued,
                    'sent' => l.mergeSent,
                    'failed' => l.mergeFailed,
                    _ => c.mail!,
                  },
                  ?c.mailError,
                ].join(' · '),
                style: c.mail == 'failed'
                    ? TextStyle(color: theme.colorScheme.error)
                    : null,
              ),
          ],
        ),
        trailing: canEdit
            ? TutorialTarget(
                // The tutorial points at the first customer who waits.
                id: !handled && c == _d?.customers.first
                    ? 'recall-edit'
                    : 'recall-edit-other',
                child: IconButton(
                  key: ValueKey('recall-edit-${c.customerId}'),
                  tooltip: l.edit,
                  icon: const Icon(AppIcons.edit),
                  onPressed: _busy ? null : () => _edit(c),
                ),
              )
            : null,
        onTap: () => context.push('/customers/${c.customerId}'),
      ),
    );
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
              : Column(
                  mainAxisSize: MainAxisSize.min,
                  children: [
                    Text(_error!),
                    TextButton(onPressed: _reload, child: Text(l.retry)),
                  ],
                ),
        ),
      );
    }
    final r = d.recall;
    final serial = r.serialUnitId != null;
    final open = r.status == 'open';
    final canEdit = open && mayRecall(ref);
    final waiting = r.customerCount - r.handledCount;
    final canMail =
        open &&
        waiting > 0 &&
        hasPermission(ref, 'customers.write') &&
        hasPermission(ref, 'kb.read');
    final warnings = [
      if (open && !serial && r.itemStatus == 'available') l.recallLotUsable,
      if (open && d.newCustomers > 0) l.recallNewCustomers(d.newCustomers),
      if (d.truncated) l.traceTruncated,
      if (d.openEnds) l.traceOpenEnds,
      if (d.issuesWithoutCustomer > 0)
        l.traceWithoutCustomer(d.issuesWithoutCustomer),
    ];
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
                    : context.go('/stock/recalls'),
                icon: const Icon(AppIcons.arrowBack),
              ),
              Text(
                '${l.recallTitle} ${r.number}',
                style: theme.textTheme.headlineSmall,
              ),
              Chip(
                label: Text(_status(l, r.status)),
                visualDensity: VisualDensity.compact,
              ),
              IconButton(
                key: const ValueKey('recall-reload'),
                tooltip: l.impRefresh,
                onPressed: _busy ? null : _reload,
                icon: const Icon(AppIcons.refresh),
              ),
            ],
          ),
          if (_busy) const LinearProgressIndicator(),
          Wrap(
            children: [
              InfoItem(l.product, '${r.productCode} · ${r.productName}'),
              InfoItem(serial ? l.serialNumber : l.stockLot, r.itemNumber),
              InfoItem(l.lotReason, r.reason),
              InfoItem(
                l.recallStarted,
                '${date(r.createdAt)} · ${r.createdByName}',
              ),
              if (r.closedAt != null)
                InfoItem(
                  l.recallClosed,
                  '${date(r.closedAt)} · ${r.closedByName ?? ''}',
                ),
            ],
          ),
          for (final w in warnings)
            Padding(
              padding: const EdgeInsets.only(top: 8),
              child: Text(w, style: TextStyle(color: theme.colorScheme.error)),
            ),
          if (_error != null)
            Text(_error!, style: TextStyle(color: theme.colorScheme.error)),
          const SizedBox(height: 8),
          Wrap(
            spacing: 8,
            runSpacing: 8,
            children: [
              if (canMail)
                TutorialTarget(
                  id: 'recall-mail',
                  child: FilledButton.icon(
                    key: const ValueKey('recall-mail'),
                    icon: const Icon(AppIcons.mail),
                    label: Text(l.recallMail),
                    onPressed: _busy
                        ? null
                        : () async {
                            await context.push('/stock/recalls/${r.id}/mail');
                            if (mounted) await _reload();
                          },
                  ),
                ),
              OutlinedButton.icon(
                key: const ValueKey('recall-trace'),
                icon: const Icon(AppIcons.accountTree),
                label: Text(l.traceTitle),
                onPressed: () => context.push(
                  traceLocation(
                    serial: serial,
                    id: r.serialUnitId ?? r.lotId ?? '',
                  ),
                ),
              ),
              if (!serial)
                OutlinedButton(
                  key: const ValueKey('recall-lot'),
                  onPressed: () => context.push('/stock/lots/${r.lotId}'),
                  child: Text('${l.stockLot} ${r.itemNumber}'),
                ),
              if (canEdit) ...[
                OutlinedButton(
                  key: const ValueKey('recall-refresh'),
                  onPressed: _busy
                      ? null
                      : () => _change((api) => api.refreshRecall(id: r.id)),
                  child: Text(l.recallRefresh),
                ),
                OutlinedButton.icon(
                  key: const ValueKey('recall-add'),
                  icon: const Icon(AppIcons.personAddAlt),
                  label: Text(l.recallAddCustomer),
                  onPressed: _busy ? null : _addCustomer,
                ),
              ],
              if (mayRecall(ref))
                TutorialTarget(
                  id: 'recall-status',
                  child: OutlinedButton(
                    key: const ValueKey('recall-status'),
                    // Everybody has to be dealt with before it is over.
                    onPressed:
                        _busy || (open && (waiting > 0 || d.newCustomers > 0))
                        ? null
                        : () => _change(
                            (api) => api.setRecallStatus(
                              id: r.id,
                              body: RecallStatusInput(
                                status: open
                                    ? RecallStatus.closed
                                    : RecallStatus.open,
                              ),
                            ),
                          ),
                    child: Text(open ? l.recallClose : l.recallReopen),
                  ),
                ),
            ],
          ),
          SectionTitle(l.recallCustomers),
          Text(
            d.customers.isEmpty
                ? l.recallNoCustomers
                : l.recallProgress(r.handledCount, r.customerCount),
          ),
          for (final c in d.customers) _customer(c, canEdit),
        ],
      ),
    );
  }
}

class _AddCustomerDialog extends ConsumerStatefulWidget {
  const _AddCustomerDialog();

  @override
  ConsumerState<_AddCustomerDialog> createState() => _AddCustomerDialogState();
}

class _AddCustomerDialogState extends ConsumerState<_AddCustomerDialog> {
  final _note = TextEditingController();
  Customer? _customer;

  @override
  void dispose() {
    _note.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    String display(Customer c) => '${c.code} · ${c.name}';
    return AlertDialog(
      title: Text(l.recallAddCustomer),
      content: SizedBox(
        width: 420,
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            SearchPicker<Customer>(
              label: l.customer,
              display: display,
              search: (q) async =>
                  (await ref
                          .read(apiProvider)
                          .crm
                          .listCustomers(q: q, limit: 20))
                      .items,
              onSelected: (c) => setState(() => _customer = c),
              // Typing on after a choice would add somebody else than the field says.
              onTextChanged: (text) {
                if (_customer != null && text != display(_customer!)) {
                  setState(() => _customer = null);
                }
              },
            ),
            TextField(
              key: const ValueKey('recall-note'),
              controller: _note,
              decoration: InputDecoration(labelText: l.stockNote),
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
          key: const ValueKey('recall-add-confirm'),
          onPressed: _customer == null
              ? null
              : () => Navigator.pop(
                  context,
                  RecallCustomerInput(
                    customerId: _customer!.id,
                    note: _note.text.trim(),
                  ),
                ),
          child: Text(l.add),
        ),
      ],
    );
  }
}

class _CustomerDialog extends StatefulWidget {
  const _CustomerDialog({required this.customer});
  final RecallCustomer customer;

  @override
  State<_CustomerDialog> createState() => _CustomerDialogState();
}

class _CustomerDialogState extends State<_CustomerDialog> {
  late final _note = TextEditingController(text: widget.customer.note);
  late bool _handled = widget.customer.handledAt != null;

  @override
  void dispose() {
    _note.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    return AlertDialog(
      title: Text(widget.customer.customerName),
      content: SizedBox(
        width: 420,
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            TextField(
              key: const ValueKey('recall-note'),
              controller: _note,
              minLines: 2,
              maxLines: 5,
              decoration: InputDecoration(labelText: l.stockNote),
            ),
            SwitchListTile(
              key: const ValueKey('recall-handled'),
              contentPadding: EdgeInsets.zero,
              title: Text(l.recallHandled),
              subtitle: Text(l.recallHandledHelp),
              value: _handled,
              onChanged: (v) => setState(() => _handled = v),
            ),
          ],
        ),
      ),
      actions: [
        TextButton(
          onPressed: () => Navigator.pop(context),
          child: Text(l.cancel),
        ),
        TutorialTarget(
          id: 'recall-save',
          child: FilledButton(
            key: const ValueKey('recall-save'),
            onPressed: () => Navigator.pop(
              context,
              RecallCustomerUpdate(handled: _handled, note: _note.text.trim()),
            ),
            child: Text(l.save),
          ),
        ),
      ],
    );
  }
}
