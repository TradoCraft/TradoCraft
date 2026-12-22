import 'package:decimal/decimal.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../app/api.dart';
import '../../l10n/l10n.dart';
import '../../shared/actions.dart';
import '../../shared/format.dart' as fmt;
import '../../shared/search_picker.dart';
import 'account_field.dart';
import 'accounting_repository.dart';
import 'bank_page.dart' show bankAmount;

final _accountsProvider = FutureProvider.autoDispose<List<Account>>(
  (ref) => ref.watch(accountRepositoryProvider).all(active: true),
);

typedef _Filter = ({String type, String? partner});

final _itemsProvider = FutureProvider.autoDispose
    .family<List<OpenItem>, _Filter>(
      (ref, f) => ref
          .watch(apiProvider)
          .accounting
          .openItems(partnerType: f.type, partnerId: f.partner),
    );

/// Says what a movement is: what a customer or supplier paid or was paid for some open items, an
/// amount on another account, or both. Pops true when it is booked.
class BankMatchDialog extends ConsumerStatefulWidget {
  const BankMatchDialog({
    super.key,
    required this.currency,
    required this.line,
  });

  /// The currency of the bank account.
  final String currency;
  final BankLine line;

  @override
  ConsumerState<BankMatchDialog> createState() => _BankMatchDialogState();
}

class _BankMatchDialogState extends ConsumerState<BankMatchDialog> {
  late final Decimal _total = bankAmount(widget.line.amount);
  late String _type = _total < Decimal.zero ? 'supplier' : 'customer';
  ({String id, String name})? _partner;
  final Map<String, OpenItem> _selected = {};

  /// Money for the partner, as it is written on the statement but without the sign.
  late final _amount = TextEditingController(text: _total.abs().toString());
  final _discount = TextEditingController();
  final _foreign = TextEditingController();
  final _label = TextEditingController();
  final _accountFocus = FocusNode();
  Account? _account;
  bool _busy = false;

  @override
  void initState() {
    super.initState();
    for (final c in [_amount, _foreign, _discount]) {
      c.addListener(() => setState(() {}));
    }
  }

  @override
  void dispose() {
    _amount.dispose();
    _discount.dispose();
    _foreign.dispose();
    _label.dispose();
    _accountFocus.dispose();
    super.dispose();
  }

  String? get _partnerId =>
      _selected.values.firstOrNull?.partnerId ?? _partner?.id;

  /// Amounts are typed without a sign and have that of the movement.
  Decimal _signed(TextEditingController c) =>
      _total < Decimal.zero ? -bankAmount(c.text) : bankAmount(c.text);

  Decimal get _forPartner =>
      _partnerId == null ? Decimal.zero : _signed(_amount);

  Decimal get _rest => _total - _forPartner;

  /// The currency of the picked items, when it is not that of the bank account.
  String? get _otherCurrency {
    final c = _selected.values.firstOrNull?.currency;
    return c == null || c == widget.currency ? null : c;
  }

  void _toggle(OpenItem item, bool on) => setState(() {
    if (on) {
      // Items of one partner, account and currency can be paid together.
      _selected.removeWhere(
        (_, i) =>
            i.partnerId != item.partnerId ||
            i.accountId != item.accountId ||
            i.currency != item.currency,
      );
      _selected[item.lineId] = item;
    } else {
      _selected.remove(item.lineId);
    }
    if (_otherCurrency != null) {
      _foreign.text = _selected.values
          .fold(Decimal.zero, (s, i) => s + bankAmount(i.residualCurrency))
          .abs()
          .toString();
    }
  });

  Future<void> _save() async {
    final other = _otherCurrency;
    final parts = [
      if (_forPartner != Decimal.zero)
        BankLinePart(
          amount: _forPartner.toString(),
          partnerType: _type,
          partnerId: _partnerId,
          lineIds: _selected.keys.toList(),
          discount: other != null || bankAmount(_discount.text) == Decimal.zero
              ? null
              : bankAmount(_discount.text).toString(),
          currency: other,
          amountCurrency: other == null ? null : _signed(_foreign).toString(),
        ),
      if (_rest != Decimal.zero)
        BankLinePart(
          amount: _rest.toString(),
          accountId: _account!.id,
          label: _label.text.trim(),
        ),
    ];
    setState(() => _busy = true);
    final ok = await runAction(
      context,
      () => ref
          .read(apiProvider)
          .accounting
          .bookBankLine(
            id: widget.line.id,
            body: BookBankLine(parts: parts),
          ),
    );
    if (!mounted) return;
    setState(() => _busy = false);
    if (ok) Navigator.of(context).pop(true);
  }

  Future<List<({String id, String name})>> _partners(String q) async {
    final api = ref.read(apiProvider);
    if (_type == 'customer') {
      final found = await api.crm.listCustomers(q: q, limit: 20);
      return [for (final c in found.items) (id: c.id, name: c.name)];
    }
    final found = await api.purchasing.listSuppliers(q: q, limit: 20);
    return [for (final s in found) (id: s.id, name: s.name)];
  }

  /// Items with the amount of the movement come first.
  List<OpenItem> _sorted(List<OpenItem> items) {
    final foreign = items.where((i) => i.residualCurrency != null);
    bool fits(OpenItem i) =>
        bankAmount(i.residual) == _total ||
        foreign.contains(i) && bankAmount(i.residualCurrency) == _total;
    return [...items.where(fits), ...items.where((i) => !fits(i))];
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final items = ref.watch(
      _itemsProvider((type: _type, partner: _partner?.id)),
    );
    final accounts = ref.watch(_accountsProvider).value;
    final other = _otherCurrency;
    final partner = _partnerId;
    final partnerName = _selected.isEmpty ? _partner?.name : null;
    final ready =
        (_rest == Decimal.zero || _account != null) &&
        (partner == null || bankAmount(_amount.text) > Decimal.zero) &&
        (other == null || bankAmount(_foreign.text) > Decimal.zero);
    return AlertDialog(
      scrollable: true,
      title: Text('${fmt.number(widget.line.amount)} ${widget.currency}'),
      content: SizedBox(
        width: 560,
        child: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text(
              [
                widget.line.counterpartyName,
                widget.line.communication,
              ].where((s) => s.isNotEmpty).join(' · '),
            ),
            const SizedBox(height: 12),
            SegmentedButton<String>(
              key: const ValueKey('acc-bank-type'),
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
                _partner = null;
                _selected.clear();
              }),
            ),
            SearchPicker<({String id, String name})>(
              key: ValueKey('acc-bank-partner-$_type'),
              label: l.accBankPartner,
              display: (p) => p.name,
              search: _partners,
              onSelected: (p) => setState(() {
                _partner = p;
                _selected.clear();
              }),
              onTextChanged: (_) {
                if (_partner == null) return;
                setState(() {
                  _partner = null;
                  _selected.clear();
                });
              },
            ),
            const SizedBox(height: 8),
            ConstrainedBox(
              constraints: const BoxConstraints(maxHeight: 260),
              child: SingleChildScrollView(
                child: items.when(
                  data: (list) => Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      if (list.isEmpty) Text(l.accOpenNone),
                      for (final i in _sorted(list))
                        CheckboxListTile(
                          key: ValueKey('acc-bank-item-${i.lineId}'),
                          contentPadding: EdgeInsets.zero,
                          dense: true,
                          controlAffinity: ListTileControlAffinity.leading,
                          value: _selected.containsKey(i.lineId),
                          onChanged: (on) => _toggle(i, on == true),
                          title: Text(
                            [
                              i.partnerName ?? '',
                              i.reference.isEmpty
                                  ? i.entryNumber ?? ''
                                  : i.reference,
                              if (i.dueDate != null)
                                l.accOpenDue(fmt.date(i.dueDate!)),
                            ].where((s) => s.isNotEmpty).join(' · '),
                          ),
                          secondary: Text(
                            i.residualCurrency == null
                                ? fmt.number(i.residual)
                                : '${i.currency} ${fmt.number(i.residualCurrency!)}',
                          ),
                        ),
                    ],
                  ),
                  loading: () =>
                      const Center(child: CircularProgressIndicator()),
                  error: (e, _) => Text(errorMessage(e)),
                ),
              ),
            ),
            if (partner != null) ...[
              if (partnerName != null) Text(l.accBankAdvance(partnerName)),
              TextField(
                key: const ValueKey('acc-bank-amount'),
                controller: _amount,
                keyboardType: const TextInputType.numberWithOptions(
                  decimal: true,
                ),
                decoration: InputDecoration(
                  labelText: _selected.isEmpty ? l.amount : l.accBankForPartner,
                  suffixText: widget.currency,
                ),
              ),
              if (other != null)
                TextField(
                  key: const ValueKey('acc-bank-foreign'),
                  controller: _foreign,
                  keyboardType: const TextInputType.numberWithOptions(
                    decimal: true,
                  ),
                  decoration: InputDecoration(
                    labelText: l.accBankSettles(other),
                    suffixText: other,
                  ),
                )
              else if (_selected.isNotEmpty)
                TextField(
                  key: const ValueKey('acc-bank-discount'),
                  controller: _discount,
                  keyboardType: const TextInputType.numberWithOptions(
                    decimal: true,
                  ),
                  decoration: InputDecoration(
                    labelText: l.accPaymentDiscount,
                    suffixText: widget.currency,
                  ),
                ),
            ],
            if (_rest != Decimal.zero) ...[
              const SizedBox(height: 12),
              Text(
                l.accBankRest(
                  '${fmt.number(_rest.toString())} ${widget.currency}',
                ),
                key: const ValueKey('acc-bank-rest'),
              ),
              if (accounts != null)
                AccountField(
                  key: const ValueKey('acc-bank-account'),
                  accounts: accounts,
                  initial: _account,
                  focusNode: _accountFocus,
                  label: l.accAccount,
                  onSelected: (a) => setState(() => _account = a),
                ),
              TextField(
                key: const ValueKey('acc-bank-label'),
                controller: _label,
                decoration: InputDecoration(labelText: l.accBankRestLabel),
              ),
            ],
          ],
        ),
      ),
      actions: [
        TextButton(
          onPressed: () => Navigator.of(context).pop(),
          child: Text(l.cancel),
        ),
        FilledButton(
          key: const ValueKey('acc-bank-book'),
          onPressed: _busy || !ready ? null : _save,
          child: Text(l.accBankBook),
        ),
      ],
    );
  }
}
