import 'dart:typed_data';

import 'package:decimal/decimal.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';

import '../../app/api.dart';
import '../../l10n/l10n.dart';
import '../../shared/actions.dart';
import '../../shared/file_export.dart';
import '../../shared/format.dart' as fmt;
import '../tutorial/targets.dart';
import 'revaluation_dialog.dart';

typedef _Side = ({String type, DateTime day});

final agedBalancesProvider = FutureProvider.autoDispose
    .family<AgedBalances, _Side>(
      (ref, q) => ref
          .watch(apiProvider)
          .accounting
          .agedBalances(partnerType: q.type, day: q.day),
    );

final _agedItemsProvider = FutureProvider.autoDispose
    .family<List<AgedItem>, ({String type, DateTime day, String? partner})>(
      (ref, q) => ref
          .watch(apiProvider)
          .accounting
          .agedItems(partnerType: q.type, day: q.day, partnerId: q.partner),
    );

Decimal _d(String v) => Decimal.tryParse(v) ?? Decimal.zero;

/// An amount of the table: nothing for zero, so that what is open stands out.
String _cell(String v) => _d(v) == Decimal.zero ? '' : fmt.number(v);

/// What customers owe, or what is owed to suppliers, on a day by how long it is overdue
/// (ADR 0140). A row opens its items, for a customer with the statement.
class AgedPage extends ConsumerStatefulWidget {
  const AgedPage({super.key});

  @override
  ConsumerState<AgedPage> createState() => _AgedPageState();
}

class _AgedPageState extends ConsumerState<AgedPage> {
  String _type = 'customer';
  DateTime _day = fmt.businessToday();

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final aged = ref.watch(agedBalancesProvider((type: _type, day: _day)));
    return ListView(
      padding: const EdgeInsets.all(16),
      children: [
        Text(l.accAgedHint),
        const SizedBox(height: 12),
        Wrap(
          spacing: 8,
          runSpacing: 8,
          crossAxisAlignment: WrapCrossAlignment.center,
          children: [
            SegmentedButton<String>(
              key: const ValueKey('acc-aged-type'),
              showSelectedIcon: false,
              segments: [
                ButtonSegment(
                  value: 'customer',
                  label: TutorialTarget(
                    id: 'acc-aged-customers',
                    child: Text(l.accOpenCustomers),
                  ),
                ),
                ButtonSegment(
                  value: 'supplier',
                  label: TutorialTarget(
                    id: 'acc-aged-suppliers',
                    child: Text(l.accOpenSuppliers),
                  ),
                ),
              ],
              selected: {_type},
              onSelectionChanged: (v) => setState(() => _type = v.first),
            ),
            OutlinedButton.icon(
              key: const ValueKey('acc-aged-day'),
              icon: const Icon(Icons.event, size: 18),
              label: Text(l.accAgedOn(fmt.date(_day))),
              onPressed: () async {
                final picked = await showDatePicker(
                  context: context,
                  initialDate: _day,
                  firstDate: DateTime(2000),
                  lastDate: DateTime(2100),
                );
                if (picked != null && mounted) setState(() => _day = picked);
              },
            ),
            FilledButton.tonal(
              key: const ValueKey('acc-revalue'),
              onPressed: () async {
                await showDialog<void>(
                  context: context,
                  builder: (_) => const RevaluationDialog(),
                );
                if (mounted) ref.invalidate(agedBalancesProvider);
              },
              child: Text(l.accRevalue),
            ),
          ],
        ),
        const SizedBox(height: 12),
        aged.when(
          data: (a) => _AgedTable(aged: a, onOpen: _open),
          loading: () => const Padding(
            padding: EdgeInsets.all(16),
            child: Center(child: CircularProgressIndicator()),
          ),
          error: (e, _) => Text(errorMessage(e)),
        ),
      ],
    );
  }

  void _open(AgedPartner partner) => showDialog<void>(
    context: context,
    builder: (_) => _ItemsDialog(type: _type, day: _day, partner: partner),
  );
}

class _AgedTable extends StatelessWidget {
  const _AgedTable({required this.aged, required this.onOpen});

  final AgedBalances aged;
  final void Function(AgedPartner) onOpen;

  /// `1-30`, `31-60`, …, `> 90`.
  List<String> _columns(AppLocalizations l) => [
    for (final (i, end) in aged.days.indexed)
      l.accAgedDays('${i == 0 ? 1 : aged.days[i - 1] + 1}-$end'),
    l.accAgedDays('> ${aged.days.last}'),
  ];

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final bold = Theme.of(context).textTheme.bodyMedium
        ?.copyWith(fontWeight: FontWeight.bold);
    final wrong = aged.accounts
        .where((a) => _d(a.open) != _d(a.balance))
        .toList();
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        if (aged.partners.isEmpty)
          Padding(
            padding: const EdgeInsets.symmetric(vertical: 12),
            child: Text(l.accOpenNone),
          )
        else
          SingleChildScrollView(
            scrollDirection: Axis.horizontal,
            child: DataTable(
              key: const ValueKey('acc-aged-table'),
              showCheckboxColumn: false,
              columns: [
                DataColumn(label: Text(l.accAgedPartner)),
                DataColumn(label: Text(l.accAgedNotDue), numeric: true),
                for (final c in _columns(l))
                  DataColumn(label: Text(c), numeric: true),
                DataColumn(
                  label: Text('${l.total} (${aged.currency})'),
                  numeric: true,
                ),
              ],
              rows: [
                for (final p in aged.partners)
                  DataRow(
                    key: ValueKey('acc-aged-${p.partnerId}'),
                    onSelectChanged: (_) => onOpen(p),
                    cells: [
                      DataCell(
                        TutorialTarget(
                          id: 'acc-aged-${_name(l, p)}',
                          child: Text(_name(l, p)),
                        ),
                      ),
                      DataCell(Text(_cell(p.notDue))),
                      for (final v in p.overdue) DataCell(Text(_cell(v))),
                      DataCell(Text(fmt.number(p.total), style: bold)),
                    ],
                  ),
                DataRow(
                  cells: [
                    DataCell(Text(l.total, style: bold)),
                    DataCell(Text(_cell(aged.notDue), style: bold)),
                    for (final v in aged.overdue)
                      DataCell(Text(_cell(v), style: bold)),
                    DataCell(Text(fmt.number(aged.total), style: bold)),
                  ],
                ),
              ],
            ),
          ),
        const SizedBox(height: 12),
        for (final a in wrong)
          Text(
            l.accAgedDiffers(
              '${a.code} ${a.name}',
              fmt.number(a.open),
              fmt.number(a.balance),
            ),
            style: TextStyle(color: Theme.of(context).colorScheme.error),
          ),
        if (wrong.isEmpty && aged.accounts.isNotEmpty)
          Text(
            l.accAgedAgrees(
              aged.accounts.map((a) => '${a.code} ${a.name}').join(', '),
            ),
          ),
      ],
    );
  }
}

String _name(AppLocalizations l, AgedPartner p) =>
    p.partnerName ?? (p.partnerId == null ? l.accAgedNoPartner : p.partnerId!);

/// The open items of one row, with the customer statement.
class _ItemsDialog extends ConsumerStatefulWidget {
  const _ItemsDialog({
    required this.type,
    required this.day,
    required this.partner,
  });

  final String type;
  final DateTime day;
  final AgedPartner partner;

  @override
  ConsumerState<_ItemsDialog> createState() => _ItemsDialogState();
}

class _ItemsDialogState extends ConsumerState<_ItemsDialog> {
  bool _busy = false;

  Future<void> _run(Future<void> Function() action) async {
    setState(() => _busy = true);
    await runAction(context, action);
    if (mounted) setState(() => _busy = false);
  }

  Future<void> _pdf(String customer) => _run(() async {
    final day = widget.day.toIso8601String().split('T').first;
    final bytes = await downloadBytes(
      ref.read(dioProvider),
      '/api/v1/accounting/customer-statements/$customer/pdf',
      queryParameters: {'day': day},
    );
    if (!mounted) return;
    await saveExport(
      context,
      ref,
      'statement-$day.pdf',
      Uint8List.fromList(bytes),
    );
  });

  /// Shows where the statement goes, which can be changed, and mails it there.
  Future<void> _mail(String customer) => _run(() async {
    final l = context.l10n;
    final messenger = ScaffoldMessenger.of(context);
    final api = ref.read(apiProvider).accounting;
    final statement = await api.getStatement(
      customerId: customer,
      day: widget.day,
    );
    if (!mounted) return;
    final to = await showDialog<String>(
      context: context,
      builder: (_) => _MailDialog(to: statement.email ?? ''),
    );
    if (to == null) return;
    final sent = await api.sendStatement(
      customerId: customer,
      body: SendStatementInput(day: widget.day, to: to),
    );
    messenger.showSnackBar(
      SnackBar(content: Text(l.accStatementSent(sent.to))),
    );
  });

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final partner = widget.partner.partnerId;
    final permissions = ref.watch(meProvider).value?.permissions ?? const [];
    final items = ref.watch(
      _agedItemsProvider((
        type: widget.type,
        day: widget.day,
        partner: partner,
      )),
    );
    return AlertDialog(
      scrollable: true,
      title: Text(
        '${_name(l, widget.partner)} · ${l.accAgedOn(fmt.date(widget.day))}',
      ),
      content: SizedBox(
        width: 640,
        child: items.when(
          data: (list) => Column(
            children: [
              for (final i in list)
                ListTile(
                  key: ValueKey('acc-aged-item-${i.lineId}'),
                  contentPadding: EdgeInsets.zero,
                  title: Text(
                    [
                      i.entryNumber ?? '',
                      i.reference.isNotEmpty ? i.reference : i.label,
                    ].where((s) => s.isNotEmpty).join(' · '),
                  ),
                  subtitle: Text(
                    '${fmt.date(i.entryDate)} · '
                    '${l.accOpenDue(fmt.date(i.dueDate))}',
                  ),
                  trailing: Text(
                    i.currency == null || i.openCurrency == null
                        ? fmt.number(i.open)
                        : '${fmt.number(i.open)} '
                              '(${i.currency} ${fmt.number(i.openCurrency)})',
                  ),
                  onTap: () {
                    Navigator.of(context).pop();
                    context.push('/accounting/entries/${i.entryId}');
                  },
                ),
            ],
          ),
          loading: () => const Center(child: CircularProgressIndicator()),
          error: (e, _) => Text(errorMessage(e)),
        ),
      ),
      actions: [
        if (widget.type == 'customer' && partner != null) ...[
          TutorialTarget(
            id: 'acc-statement-pdf',
            child: TextButton(
              key: const ValueKey('acc-statement-pdf'),
              onPressed: _busy ? null : () => _pdf(partner),
              child: Text(l.accStatementPdf),
            ),
          ),
          if (permissions.contains('accounting.write'))
            TutorialTarget(
              id: 'acc-statement-mail',
              child: TextButton(
                key: const ValueKey('acc-statement-mail'),
                onPressed: _busy ? null : () => _mail(partner),
                child: Text(l.accStatementMail),
              ),
            ),
        ],
        FilledButton(
          onPressed: () => Navigator.of(context).pop(),
          child: Text(l.close),
        ),
      ],
    );
  }
}

/// The address a statement is mailed to. Returns it, or null when cancelled.
class _MailDialog extends StatefulWidget {
  const _MailDialog({required this.to});

  final String to;

  @override
  State<_MailDialog> createState() => _MailDialogState();
}

class _MailDialogState extends State<_MailDialog> {
  late final _to = TextEditingController(text: widget.to);

  @override
  void dispose() {
    _to.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    return AlertDialog(
      title: Text(l.accStatementMail),
      content: TextField(
        key: const ValueKey('acc-statement-to'),
        controller: _to,
        keyboardType: TextInputType.emailAddress,
        decoration: InputDecoration(labelText: l.accStatementTo),
        onChanged: (_) => setState(() {}),
      ),
      actions: [
        TextButton(
          onPressed: () => Navigator.of(context).pop(),
          child: Text(l.cancel),
        ),
        TutorialTarget(
          id: 'acc-statement-send',
          child: FilledButton(
            key: const ValueKey('acc-statement-send'),
            onPressed: _to.text.trim().isEmpty
                ? null
                : () => Navigator.of(context).pop(_to.text.trim()),
            child: Text(l.send),
          ),
        ),
      ],
    );
  }
}
