import 'package:decimal/decimal.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../app/api.dart';
import '../../l10n/l10n.dart';
import '../../shared/actions.dart';
import '../../shared/format.dart' as fmt;
import 'accounting_repository.dart';

/// The open items of customers or suppliers (`customer` | `supplier`).
final openItemsProvider = FutureProvider.autoDispose
    .family<List<OpenItem>, String>(
      (ref, partnerType) =>
          ref.watch(apiProvider).accounting.openItems(partnerType: partnerType),
    );

final _paymentJournalsProvider = FutureProvider.autoDispose<List<Journal>>(
  (ref) async => (await ref.watch(journalRepositoryProvider).all())
      .where(
        (j) =>
            j.active &&
            (j.kind == 'bank' || j.kind == 'cash') &&
            j.defaultAccountId != null,
      )
      .toList(),
);

Decimal _d(String? v) => Decimal.tryParse(v ?? '') ?? Decimal.zero;

/// The open items of customers or suppliers (ADR 0135): select items of one partner to reconcile
/// them, or to register the receipt or payment that settles them.
class OpenItemsPage extends ConsumerStatefulWidget {
  const OpenItemsPage({super.key});

  @override
  ConsumerState<OpenItemsPage> createState() => _OpenItemsPageState();
}

class _OpenItemsPageState extends ConsumerState<OpenItemsPage> {
  String _type = 'customer';
  final Set<String> _selected = {};

  bool get _canPost => (ref.read(meProvider).value?.permissions ?? const [])
      .contains('accounting.post');

  void _refresh() {
    _selected.clear();
    ref.invalidate(openItemsProvider);
  }

  /// The selected items, when they are of one partner.
  List<OpenItem>? _ofOnePartner(List<OpenItem> items) {
    final chosen = items.where((i) => _selected.contains(i.lineId)).toList();
    if (chosen.isEmpty) return null;
    final p = chosen.first.partnerId;
    return chosen.every(
          (i) => i.partnerId == p && i.accountId == chosen.first.accountId,
        )
        ? chosen
        : null;
  }

  Future<void> _reconcile(List<OpenItem> chosen) async {
    final l = context.l10n;
    final messenger = ScaffoldMessenger.of(context);
    final api = ref.read(apiProvider).accounting;
    Reconciliation? made;
    final ok = await runAction(context, () async {
      made = await api.createReconciliation(
        body: ReconcileInput(lineIds: chosen.map((i) => i.lineId).toList()),
      );
    });
    if (!mounted) return;
    setState(_refresh);
    final m = made;
    if (!ok || m == null) return;
    messenger.showSnackBar(
      SnackBar(
        content: Text(l.accReconciled),
        action: SnackBarAction(
          label: l.accUndo,
          onPressed: () async {
            if (!mounted) return;
            final undone = await runAction(
              context,
              () => api.deleteReconciliation(id: m.id),
            );
            if (undone && mounted) setState(_refresh);
          },
        ),
      ),
    );
  }

  Future<void> _pay(List<OpenItem> chosen) async {
    final l = context.l10n;
    final messenger = ScaffoldMessenger.of(context);
    var journals = const <Journal>[];
    final loaded = await runAction(context, () async {
      journals = await ref.read(_paymentJournalsProvider.future);
    });
    if (!loaded || !mounted) return;
    final made = await showDialog<Payment>(
      context: context,
      builder: (_) => _PaymentDialog(items: chosen, journals: journals),
    );
    if (!mounted || made == null) return;
    setState(_refresh);
    messenger.showSnackBar(
      SnackBar(content: Text(l.accPaymentRegistered(made.entryNumber ?? ''))),
    );
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final items = ref.watch(openItemsProvider(_type));
    final list = items.value ?? const <OpenItem>[];
    final chosen = _ofOnePartner(list);
    final total = list
        .where((i) => _selected.contains(i.lineId))
        .fold(Decimal.zero, (s, i) => s + _d(i.residual));
    return ListView(
      padding: const EdgeInsets.all(16),
      children: [
        Text(l.accOpenItemsHint),
        const SizedBox(height: 12),
        Wrap(
          spacing: 8,
          runSpacing: 8,
          crossAxisAlignment: WrapCrossAlignment.center,
          children: [
            SegmentedButton<String>(
              key: const ValueKey('acc-open-type'),
              showSelectedIcon: false,
              segments: [
                ButtonSegment(
                  value: 'customer',
                  label: Text(l.accOpenCustomers),
                ),
                ButtonSegment(
                  value: 'supplier',
                  label: Text(l.accOpenSuppliers),
                ),
              ],
              selected: {_type},
              onSelectionChanged: (v) => setState(() {
                _type = v.first;
                _selected.clear();
              }),
            ),
            if (_selected.isNotEmpty)
              Text(
                chosen == null
                    ? l.accOnePartner
                    : l.accOpenSelected(
                        _selected.length,
                        fmt.number(total.toString()),
                      ),
                key: const ValueKey('acc-open-selection'),
              ),
            FilledButton.tonal(
              key: const ValueKey('acc-reconcile'),
              onPressed: chosen != null && chosen.length > 1 && _canPost
                  ? () => _reconcile(chosen)
                  : null,
              child: Text(l.accReconcile),
            ),
            FilledButton(
              key: const ValueKey('acc-register-payment'),
              onPressed: chosen != null && _canPost ? () => _pay(chosen) : null,
              child: Text(l.accRegisterPayment),
            ),
          ],
        ),
        const SizedBox(height: 8),
        items.when(
          data: (list) => list.isEmpty
              ? Padding(
                  padding: const EdgeInsets.symmetric(vertical: 12),
                  child: Text(l.accOpenNone),
                )
              : Column(
                  children: [
                    for (final i in list)
                      CheckboxListTile(
                        key: ValueKey('acc-open-${i.lineId}'),
                        contentPadding: EdgeInsets.zero,
                        controlAffinity: ListTileControlAffinity.leading,
                        value: _selected.contains(i.lineId),
                        onChanged: (on) => setState(
                          () => on == true
                              ? _selected.add(i.lineId)
                              : _selected.remove(i.lineId),
                        ),
                        title: Text(
                          [
                            i.partnerName ?? '',
                            i.entryNumber ?? '',
                            if (i.reference.isNotEmpty) i.reference,
                          ].where((s) => s.isNotEmpty).join(' · '),
                        ),
                        subtitle: Text(
                          [
                            fmt.date(i.entryDate),
                            if (i.dueDate != null)
                              l.accOpenDue(fmt.date(i.dueDate!)),
                            l.accOpenResidual(
                              _money(
                                i.residual,
                                i.residualCurrency,
                                i.currency,
                              ),
                              _money(i.amount, i.amountCurrency, i.currency),
                            ),
                          ].join(' · '),
                        ),
                      ),
                  ],
                ),
          loading: () => const Padding(
            padding: EdgeInsets.all(16),
            child: Center(child: CircularProgressIndicator()),
          ),
          error: (e, _) => Text(errorMessage(e)),
        ),
      ],
    );
  }
}

/// An amount in the company currency, with the foreign amount when the line has one.
String _money(String company, String? foreign, String? currency) =>
    foreign == null || currency == null
    ? fmt.number(company)
    : '${fmt.number(company)} ($currency ${fmt.number(foreign)})';

class _PaymentDialog extends ConsumerStatefulWidget {
  const _PaymentDialog({required this.items, required this.journals});

  final List<OpenItem> items;
  final List<Journal> journals;

  @override
  ConsumerState<_PaymentDialog> createState() => _PaymentDialogState();
}

class _PaymentDialogState extends ConsumerState<_PaymentDialog> {
  late final TextEditingController _amount;
  final _discount = TextEditingController();
  final _reference = TextEditingController();
  String? _journal;
  DateTime _date = fmt.businessToday();
  bool _busy = false;

  /// The currency of the items, when they share a foreign one.
  String? get _currency {
    final c = widget.items.first.currency;
    return c != null && widget.items.every((i) => i.currency == c) ? c : null;
  }

  @override
  void initState() {
    super.initState();
    final foreign = _currency != null;
    final open = widget.items.fold(
      Decimal.zero,
      (s, i) => s + _d(foreign ? i.residualCurrency : i.residual),
    );
    _amount = TextEditingController(text: open.abs().toString());
    _journal = widget.journals.isEmpty ? null : widget.journals.first.id;
  }

  @override
  void dispose() {
    _amount.dispose();
    _discount.dispose();
    _reference.dispose();
    super.dispose();
  }

  Future<void> _save() async {
    final first = widget.items.first;
    setState(() => _busy = true);
    Payment? made;
    final ok = await runAction(context, () async {
      made = await ref
          .read(apiProvider)
          .accounting
          .registerPayment(
            body: PaymentInput(
              partnerType: first.partnerType!,
              partnerId: first.partnerId!,
              journalId: _journal!,
              date: _date,
              amount: _amount.text.trim(),
              currency: _currency,
              discount: _discount.text.trim().isEmpty
                  ? null
                  : _discount.text.trim(),
              reference: _reference.text.trim(),
              lineIds: widget.items.map((i) => i.lineId).toList(),
            ),
          );
    });
    if (!mounted) return;
    setState(() => _busy = false);
    if (ok) Navigator.of(context).pop(made);
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final suffix = _currency;
    return AlertDialog(
      scrollable: true,
      title: Text(l.accRegisterPayment),
      content: SizedBox(
        width: 420,
        child: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text(widget.items.first.partnerName ?? ''),
            const SizedBox(height: 12),
            DropdownButtonFormField<String>(
              key: const ValueKey('acc-payment-journal'),
              initialValue: _journal,
              decoration: InputDecoration(labelText: l.accJournal),
              items: [
                for (final j in widget.journals)
                  DropdownMenuItem(
                    value: j.id,
                    child: Text('${j.code} · ${j.name}'),
                  ),
              ],
              onChanged: (v) => setState(() => _journal = v),
            ),
            const SizedBox(height: 8),
            OutlinedButton.icon(
              key: const ValueKey('acc-payment-date'),
              icon: const Icon(Icons.event, size: 18),
              label: Text('${l.date}: ${fmt.date(_date)}'),
              onPressed: () async {
                final picked = await showDatePicker(
                  context: context,
                  initialDate: _date,
                  firstDate: DateTime(2000),
                  lastDate: DateTime(2100),
                );
                if (picked != null) setState(() => _date = picked);
              },
            ),
            TextField(
              key: const ValueKey('acc-payment-amount'),
              controller: _amount,
              keyboardType: const TextInputType.numberWithOptions(
                decimal: true,
              ),
              decoration: InputDecoration(
                labelText: l.amount,
                suffixText: suffix,
              ),
            ),
            TextField(
              key: const ValueKey('acc-payment-discount'),
              controller: _discount,
              keyboardType: const TextInputType.numberWithOptions(
                decimal: true,
              ),
              decoration: InputDecoration(
                labelText: l.accPaymentDiscount,
                suffixText: suffix,
              ),
            ),
            TextField(
              key: const ValueKey('acc-payment-reference'),
              controller: _reference,
              decoration: InputDecoration(labelText: l.accPaymentReference),
            ),
          ],
        ),
      ),
      actions: [
        TextButton(
          onPressed: () => Navigator.of(context).pop(),
          child: Text(l.cancel),
        ),
        FilledButton(
          key: const ValueKey('acc-payment-save'),
          onPressed: _busy || _journal == null ? null : _save,
          child: Text(l.save),
        ),
      ],
    );
  }
}
