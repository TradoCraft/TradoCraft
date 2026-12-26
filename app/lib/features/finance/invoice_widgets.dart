import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../app/api.dart';
import '../../core/theme/tokens.dart';
import '../../framework/form/one2many_line_editor.dart';
import '../../l10n/l10n.dart';
import '../accounting/posting_page.dart' show purchaseRegimeLabel, vatRegimes;
import '../../shared/analytic_fields.dart';
import '../../shared/app_icons.dart';
import '../../shared/decimal_field.dart';
import 'invoice_form.dart' show InvoiceDateField;

/// Supplier invoice statuses in lifecycle order, used by the filter chips.
const invoiceStatuses = ['draft', 'matched', 'disputed', 'approved'];

/// The localized caption of a supplier invoice [status].
String invoiceStatusLabel(AppLocalizations l, String status) =>
    switch (status) {
      'draft' => l.finStatusDraft,
      'matched' => l.finStatusMatched,
      'disputed' => l.finStatusDisputed,
      'approved' => l.finStatusApproved,
      _ => status,
    };

/// The localized caption of a match line [status].
String lineStatusLabel(AppLocalizations l, LineStatus status) =>
    switch (status) {
      LineStatus.ok => l.finMatchOk,
      LineStatus.notReceived => l.finMatchNotReceived,
      LineStatus.overInvoiced => l.finMatchOverInvoiced,
      LineStatus.priceVariance => l.finMatchPriceVariance,
      LineStatus.noPoLine => l.finMatchNoPoLine,
      LineStatus.overCredited => l.finMatchOverCredited,
      LineStatus.$unknown => '?',
    };

Widget _chip(Key key, MaterialColor color, IconData icon, String text) => Chip(
  key: key,
  avatar: Icon(icon, size: 16, color: color.shade800),
  label: Text(
    text,
    style: TextStyle(color: color.shade800, fontWeight: FontWeight.w600),
  ),
  backgroundColor: color.withValues(alpha: 0.12),
  side: BorderSide(color: color.withValues(alpha: 0.4)),
  visualDensity: VisualDensity.compact,
);

/// Invoice status as text plus colour and icon, so the state never relies on colour alone.
class InvoiceStatusChip extends StatelessWidget {
  /// Shows [status] (`draft`, `matched`, ...).
  const InvoiceStatusChip({super.key, required this.status});

  /// The backend status value.
  final String status;

  @override
  Widget build(BuildContext context) {
    final (color, icon) = switch (status) {
      'draft' => (Colors.blueGrey, Icons.edit_note),
      'matched' => (Colors.teal, Icons.rule),
      'disputed' => (Colors.red, Icons.report_problem_outlined),
      'approved' => (Colors.blue, Icons.check_circle_outline),
      _ => (Colors.grey, Icons.help_outline),
    };
    return _chip(
      ValueKey('inv-status-$status'),
      color,
      icon,
      invoiceStatusLabel(context.l10n, status),
    );
  }
}

/// The localized caption of a payment [state] from the ledger (ADR 0135).
String paymentStateLabel(AppLocalizations l, String state) => switch (state) {
  'not_paid' => l.finPaymentNotPaid,
  'partial' => l.finPaymentPartial,
  'paid' => l.finPaymentPaid,
  'in_payment' => l.finPaymentInPayment,
  _ => state,
};

/// Whether an invoice is paid, from the payments matched with it in the ledger.
class PaymentStateChip extends StatelessWidget {
  /// Shows [state] (`not_paid`, `partial`, `in_payment` or `paid`).
  const PaymentStateChip({super.key, required this.state});

  /// The backend payment state.
  final String state;

  @override
  Widget build(BuildContext context) {
    final (color, icon) = switch (state) {
      'paid' => (Colors.green, Icons.paid_outlined),
      'partial' => (Colors.amber, Icons.timelapse),
      'in_payment' => (Colors.blue, Icons.outbox_outlined),
      _ => (Colors.orange, Icons.schedule),
    };
    return _chip(
      ValueKey('inv-payment-$state'),
      color,
      icon,
      paymentStateLabel(context.l10n, state),
    );
  }
}

/// Match status of one invoice line (ok, not received, ...) as text, icon and colour.
class LineStatusChip extends StatelessWidget {
  /// Shows [status]; [chipKey] makes the chip findable per line.
  const LineStatusChip({super.key, required this.status, this.chipKey});

  /// The line's first problem, or ok.
  final LineStatus status;

  /// Key of the chip itself.
  final Key? chipKey;

  @override
  Widget build(BuildContext context) {
    final (color, icon) = switch (status) {
      LineStatus.ok => (Colors.green, Icons.check_circle_outline),
      LineStatus.notReceived => (Colors.red, Icons.inventory_2_outlined),
      LineStatus.overInvoiced => (Colors.red, Icons.trending_up),
      LineStatus.priceVariance => (Colors.orange, Icons.price_change_outlined),
      LineStatus.noPoLine => (Colors.orange, Icons.link_off),
      LineStatus.overCredited => (Colors.red, Icons.trending_up),
      LineStatus.$unknown => (Colors.grey, Icons.help_outline),
    };
    return _chip(
      chipKey ?? ValueKey('inv-line-chip-${status.json}'),
      color,
      icon,
      lineStatusLabel(context.l10n, status),
    );
  }
}

/// A validated-input draft of one invoice line (text fields, plus the order line it came from).
class InvLineDraft {
  /// Creates a draft line; free-text lines have no [poLineId].
  InvLineDraft({
    this.poLineId,
    this.productId,
    this.analytics,
    this.nature,
    String description = '',
    String quantity = '',
    String unitPrice = '',
    String vatRate = '',
  }) : desc = TextEditingController(text: description),
       qty = DecimalInputController(text: quantity),
       price = DecimalInputController(text: unitPrice),
       vat = DecimalInputController(
         text: vatRate,
         scale: 2,
         percentagePoints: true,
       );

  /// Starts from a stored [line]. One of its two rates is 0: what the supplier charged, or what the
  /// company owes itself.
  factory InvLineDraft.fromLine(
    InvoiceLine line, {
    bool reverseCharge = false,
  }) => InvLineDraft(
    poLineId: line.purchaseOrderLineId,
    productId: line.productId,
    analytics: chosenAnalytics(line.analytics),
    nature: line.nature,
    description: line.description,
    quantity: _trim(line.quantity),
    unitPrice: _trim(line.unitPrice),
    vatRate: _trim(reverseCharge ? line.reverseChargeRate : line.vatRate),
  );

  /// The purchase order line this invoice line is matched against, if any.
  final String? poLineId;

  /// The product of that order line, if any.
  final String? productId;

  /// The cost centre, project and so on; null until chosen, which takes those of the order.
  ChosenAnalytics? analytics;

  /// What it is for the VAT return; null until chosen, which follows the product.
  String? nature;

  /// Description field.
  final TextEditingController desc;

  /// Quantity field.
  final DecimalInputController qty;

  /// Unit price field.
  final DecimalInputController price;

  /// VAT rate field (percent): what the supplier charged, or the rate of the reverse charge.
  final DecimalInputController vat;

  /// Releases the controllers.
  void dispose() {
    desc.dispose();
    qty.dispose();
    price.dispose();
    vat.dispose();
  }
}

String _trim(String v) =>
    v.contains('.') ? v.replaceFirst(RegExp(r'\.?0+$'), '') : v;

int _scale(String v) => v.contains('.') ? v.split('.').last.length : 0;

/// Whether the supplier charges no VAT in this regime, so that the company may owe it itself.
bool regimeWithoutVat(String? regime) => regime != null && regime != 'domestic';

/// Validates [lines] like the backend does and returns the API lines or a message. With
/// [reverseCharge] the rates are those of the VAT the company owes itself.
(List<InvoiceLineInput>?, String?) buildInvoiceLines(
  AppLocalizations l,
  List<InvLineDraft> lines, {
  bool reverseCharge = false,
}) {
  if (lines.isEmpty) return (null, l.purchNeedLine);
  final out = <InvoiceLineInput>[];
  for (final d in lines) {
    final description = d.desc.text.trim();
    if (d.poLineId == null && description.isEmpty) {
      return (null, l.finLineDescriptionRequired);
    }
    final q = d.qty.decimal;
    if (q == null || double.parse(q) <= 0 || _scale(q) > 4) {
      return (null, l.purchLineQtyInvalid);
    }
    final p = d.price.decimal;
    if (p == null || double.parse(p) < 0 || _scale(p) > 4) {
      return (null, l.purchLinePriceInvalid);
    }
    String? v;
    if (d.vat.text.trim().isNotEmpty) {
      v = d.vat.decimal;
      if (v == null ||
          double.parse(v) < 0 ||
          double.parse(v) > 100 ||
          _scale(v) > 2) {
        return (null, l.finVatInvalid);
      }
    }
    out.add(
      InvoiceLineInput(
        purchaseOrderLineId: d.poLineId,
        productId: d.productId,
        description: description.isEmpty ? null : description,
        quantity: q,
        unitPrice: p,
        vatRate: reverseCharge ? null : v,
        reverseChargeRate: reverseCharge ? v : null,
        nature: d.nature,
        analytics: d.analytics == null ? null : [...d.analytics!.values],
      ),
    );
  }
  return (out, null);
}

/// The kinds of purchase a VAT return tells apart.
const purchaseNatures = ['goods', 'other_goods', 'services', 'investment'];

/// Name of a kind of purchase.
String purchaseNatureLabel(AppLocalizations l, String nature) =>
    switch (nature) {
      'goods' => l.finNatureGoods,
      'other_goods' => l.finNatureOtherGoods,
      'services' => l.finNatureServices,
      'investment' => l.finNatureInvestment,
      _ => nature,
    };

/// Editable rows for invoice lines: description, quantity, unit price, VAT rate and kind.
class InvoiceLinesEditor extends ConsumerWidget {
  /// Edits [lines] in place; [onChanged] runs after every change (rows added, removed or typed).
  const InvoiceLinesEditor({
    super.key,
    required this.lines,
    required this.onChanged,
    this.reverseCharge = false,
  });

  /// Whether the rates are those of the VAT the company owes itself.
  final bool reverseCharge;

  /// The draft lines.
  final List<InvLineDraft> lines;

  /// Called after any change.
  final VoidCallback onChanged;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final l = context.l10n;
    final choices = ref.watch(analyticChoicesProvider).value;
    final analytic =
        hasAnalytics(choices) ||
        lines.any((d) => d.analytics?.isNotEmpty ?? false);
    Widget analyticButton(int i, InvLineDraft d) => AnalyticLineButton(
      key: ValueKey('inv-line-analytic-$i'),
      value: d.analytics,
      onChanged: (v) {
        d.analytics = v;
        onChanged();
      },
    );
    Widget natureField(int i, InvLineDraft d, InputDecoration decoration) =>
        DropdownButtonFormField<String?>(
          key: ValueKey('inv-line-nature-$i-${d.nature}'),
          initialValue: d.nature,
          isExpanded: true,
          decoration: decoration,
          items: [
            if (d.nature == null)
              DropdownMenuItem(child: Text(l.finNatureAutomatic)),
            for (final n in purchaseNatures)
              DropdownMenuItem(
                value: n,
                child: Text(purchaseNatureLabel(l, n)),
              ),
          ],
          onChanged: (v) {
            d.nature = v;
            onChanged();
          },
        );
    final vatLabel = reverseCharge ? l.finReverseChargeRate : l.vatPercent;
    final scheme = Theme.of(context).colorScheme;
    InputDecoration cellDeco(String label) => InputDecoration(
      hintText: label,
      filled: true,
      fillColor: scheme.surfaceContainerLowest,
    );
    return One2ManyLineEditor<InvLineDraft>(
      rows: lines,
      // Below this the description has no room next to the other columns.
      narrowBreakpoint: analytic ? 860 : 720,
      addButtonKey: const ValueKey('inv-add-line'),
      addLabel: l.purchAddLine,
      removeTooltip: l.delete,
      removeKeyBuilder: (i, _) => ValueKey('inv-line-remove-$i'),
      onAdd: () {
        lines.add(InvLineDraft());
        onChanged();
      },
      onRemove: (i, d) {
        lines.removeAt(i).dispose();
        onChanged();
      },
      columns: [
        One2ManyColumn<InvLineDraft>(
          label: l.description,
          cell: (context, i, d) => TextField(
            key: ValueKey('inv-line-desc-$i'),
            controller: d.desc,
            decoration: cellDeco(l.description),
            onChanged: (_) => onChanged(),
          ),
        ),
        One2ManyColumn<InvLineDraft>(
          label: l.quantity,
          width: 100,
          numeric: true,
          cell: (context, i, d) => DecimalField(
            fieldKey: ValueKey('inv-line-qty-$i'),
            controller: d.qty,
            decoration: cellDeco(l.quantity),
            onChanged: (_) => onChanged(),
          ),
        ),
        One2ManyColumn<InvLineDraft>(
          label: l.unitPrice,
          width: 110,
          numeric: true,
          cell: (context, i, d) => DecimalField(
            fieldKey: ValueKey('inv-line-price-$i'),
            controller: d.price,
            decoration: cellDeco(l.unitPrice),
            onChanged: (_) => onChanged(),
          ),
        ),
        One2ManyColumn<InvLineDraft>(
          label: vatLabel,
          width: 90,
          numeric: true,
          cell: (context, i, d) => DecimalField(
            fieldKey: ValueKey('inv-line-vat-$i'),
            controller: d.vat,
            decoration: cellDeco(vatLabel),
            onChanged: (_) => onChanged(),
          ),
        ),
        One2ManyColumn<InvLineDraft>(
          label: l.finNature,
          width: 170,
          cell: (context, i, d) => natureField(i, d, cellDeco(l.finNature)),
        ),
        if (analytic)
          One2ManyColumn<InvLineDraft>(
            label: l.accReportAnalytic,
            width: 130,
            cell: (context, i, d) => analyticButton(i, d),
          ),
      ],
      narrowBuilder: (context, i, d, remove) => Wrap(
        spacing: Space.sm,
        runSpacing: Space.sm,
        crossAxisAlignment: WrapCrossAlignment.center,
        children: [
          SizedBox(
            width: 260,
            child: TextField(
              key: ValueKey('inv-line-desc-$i'),
              controller: d.desc,
              decoration: InputDecoration(
                labelText: l.description,
                filled: true,
                fillColor: scheme.surfaceContainerLowest,
              ),
              onChanged: (_) => onChanged(),
            ),
          ),
          SizedBox(
            width: 100,
            child: DecimalField(
              fieldKey: ValueKey('inv-line-qty-$i'),
              controller: d.qty,
              decoration: InputDecoration(
                labelText: l.quantity,
                filled: true,
                fillColor: scheme.surfaceContainerLowest,
              ),
              onChanged: (_) => onChanged(),
            ),
          ),
          SizedBox(
            width: 110,
            child: DecimalField(
              fieldKey: ValueKey('inv-line-price-$i'),
              controller: d.price,
              decoration: InputDecoration(
                labelText: l.unitPrice,
                filled: true,
                fillColor: scheme.surfaceContainerLowest,
              ),
              onChanged: (_) => onChanged(),
            ),
          ),
          SizedBox(
            width: 90,
            child: DecimalField(
              fieldKey: ValueKey('inv-line-vat-$i'),
              controller: d.vat,
              decoration: InputDecoration(
                labelText: vatLabel,
                filled: true,
                fillColor: scheme.surfaceContainerLowest,
              ),
              onChanged: (_) => onChanged(),
            ),
          ),
          SizedBox(
            width: 200,
            child: natureField(
              i,
              d,
              InputDecoration(
                labelText: l.finNature,
                filled: true,
                fillColor: scheme.surfaceContainerLowest,
              ),
            ),
          ),
          if (analytic) analyticButton(i, d),
          if (remove != null)
            IconButton(
              key: ValueKey('inv-line-remove-$i'),
              tooltip: l.delete,
              icon: const Icon(AppIcons.delete),
              onPressed: remove,
            ),
        ],
      ),
    );
  }
}

/// Marks a supplier credit note, so it is never taken for an invoice.
class CreditNoteChip extends StatelessWidget {
  /// Shows the credit note mark.
  const CreditNoteChip({super.key});

  @override
  Widget build(BuildContext context) => _chip(
    const ValueKey('inv-kind-credit-note'),
    Colors.purple,
    Icons.undo,
    context.l10n.finCreditNote,
  );
}

/// Asks what a credit note credits of an approved [invoice]: its number and date, and per
/// invoice line a quantity and unit price. Pops with the input, or null when cancelled.
class CreditNoteDialog extends StatefulWidget {
  /// Credits lines of [invoice].
  const CreditNoteDialog({super.key, required this.invoice});

  /// The approved invoice to credit.
  final InvoiceDetail invoice;

  @override
  State<CreditNoteDialog> createState() => _CreditNoteDialogState();
}

class _CreditNoteDialogState extends State<CreditNoteDialog> {
  final _number = TextEditingController();
  late final List<(InvoiceLine, DecimalInputController, DecimalInputController)>
  _rows = [
    for (final l in widget.invoice.lines)
      (
        l,
        DecimalInputController(),
        DecimalInputController(text: _trim(l.unitPrice)),
      ),
  ];

  /// The date on the credit note, which may be earlier than the day it is registered.
  DateTime _date = DateTime.now();
  String? _problem;

  @override
  void dispose() {
    _number.dispose();
    for (final (_, q, p) in _rows) {
      q.dispose();
      p.dispose();
    }
    super.dispose();
  }

  void _submit() {
    final l = context.l10n;
    final number = _number.text.trim();
    if (number.isEmpty || number.length > 64) {
      setState(() => _problem = l.finNumberRequired);
      return;
    }
    final lines = <CreditNoteLineInput>[];
    for (final (line, q, p) in _rows) {
      if (q.text.trim().isEmpty) continue;
      final quantity = q.decimal;
      final price = p.decimal;
      if (quantity == null || price == null) {
        setState(() => _problem = l.finCreditNoteNoLines);
        return;
      }
      lines.add(
        CreditNoteLineInput(
          creditedLineId: line.id,
          quantity: quantity,
          unitPrice: price,
        ),
      );
    }
    if (lines.isEmpty) {
      setState(() => _problem = l.finCreditNoteNoLines);
      return;
    }
    Navigator.pop(
      context,
      NewCreditNoteInput(
        invoiceNumber: number,
        invoiceDate: _date,
        lines: lines,
      ),
    );
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    return AlertDialog(
      title: Text(l.finCreateCreditNote),
      content: SizedBox(
        width: 560,
        child: SingleChildScrollView(
          child: Column(
            mainAxisSize: MainAxisSize.min,
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Text(l.finCreditNoteHelp),
              const SizedBox(height: 12),
              TextField(
                key: const ValueKey('cn-number'),
                controller: _number,
                autofocus: true,
                decoration: InputDecoration(labelText: l.finCreditNoteNumber),
              ),
              const SizedBox(height: 12),
              KeyedSubtree(
                key: const ValueKey('cn-date'),
                child: InvoiceDateField(
                  label: l.finInvoiceDate,
                  value: _date,
                  lastDate: DateTime.now(),
                  onChanged: (d) => setState(() => _date = d ?? _date),
                ),
              ),
              const SizedBox(height: 12),
              for (final (i, (line, q, p)) in _rows.indexed)
                Padding(
                  padding: const EdgeInsets.only(bottom: 8),
                  child: Row(
                    children: [
                      Expanded(
                        flex: 3,
                        child: Text(
                          '${line.lineNumber}. ${line.description} '
                          '(${_trim(line.quantity)})',
                        ),
                      ),
                      const SizedBox(width: 8),
                      Expanded(
                        child: DecimalField(
                          controller: q,
                          fieldKey: ValueKey('cn-qty-$i'),
                          decoration: InputDecoration(labelText: l.quantity),
                        ),
                      ),
                      const SizedBox(width: 8),
                      Expanded(
                        child: DecimalField(
                          controller: p,
                          fieldKey: ValueKey('cn-price-$i'),
                          decoration: InputDecoration(labelText: l.unitPrice),
                        ),
                      ),
                    ],
                  ),
                ),
              if (_problem != null)
                Text(
                  _problem!,
                  key: const ValueKey('cn-problem'),
                  style: TextStyle(color: Theme.of(context).colorScheme.error),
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
        FilledButton(
          key: const ValueKey('cn-create'),
          onPressed: _submit,
          child: Text(l.finCreateCreditNote),
        ),
      ],
    );
  }
}

/// Chooses how the supplier charges VAT. With [automatic] null is a choice: the server decides by
/// the supplier's country.
class VatRegimeField extends StatelessWidget {
  /// Shows [value]; [onChanged] gets the regime picked.
  const VatRegimeField({
    super.key,
    required this.value,
    required this.onChanged,
    this.automatic = false,
  });

  /// The regime, or null for automatic.
  final String? value;

  /// Called with the regime picked.
  final ValueChanged<String?> onChanged;

  /// Whether the choice can be left to the server.
  final bool automatic;

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    return DropdownButtonFormField<String?>(
      initialValue: value,
      isExpanded: true,
      decoration: InputDecoration(
        labelText: l.vatRegime,
        helperText: regimeWithoutVat(value)
            ? l.finReverseChargeHint
            : l.finVatChargedHint,
        helperMaxLines: 3,
      ),
      items: [
        if (automatic)
          DropdownMenuItem(value: null, child: Text(l.finVatRegimeAuto)),
        for (final r in vatRegimes)
          DropdownMenuItem(value: r, child: Text(purchaseRegimeLabel(l, r))),
      ],
      onChanged: onChanged,
    );
  }
}
