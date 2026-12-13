import 'package:material_ui/material_ui.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../app/api.dart';
import '../../l10n/l10n.dart';
import '../../shared/decimal_field.dart';
import '../../shared/format.dart';
import '../../shared/search_picker.dart';
import '../tutorial/targets.dart';

/// Shows the dialog that adds a product to the price list of [supplier], or updates [existing].
/// Returns true when saved.
Future<bool?> showSupplierPriceDialog(
  BuildContext context, {
  required Supplier supplier,
  SupplierProduct? existing,
}) => showDialog<bool>(
  context: context,
  builder: (_) => _PriceDialog(supplier: supplier, existing: existing),
);

class _PriceDialog extends ConsumerStatefulWidget {
  const _PriceDialog({required this.supplier, this.existing});
  final Supplier supplier;
  final SupplierProduct? existing;

  @override
  ConsumerState<_PriceDialog> createState() => _PriceDialogState();
}

class _PriceDialogState extends ConsumerState<_PriceDialog> {
  late final _code = TextEditingController(
    text: widget.existing?.supplierProductCode ?? '',
  );
  late final _name = TextEditingController(
    text: widget.existing?.supplierProductName ?? '',
  );
  late final _price = DecimalInputController(
    text: editableDecimal(widget.existing?.unitPrice),
  );
  late final _currency = TextEditingController(
    text: widget.existing?.currency ?? widget.supplier.currency,
  );
  late final _moq = DecimalInputController(
    text: editableDecimal(widget.existing?.moq ?? '1'),
  );
  late final _lead = TextEditingController(
    text: '${widget.existing?.leadTimeDays ?? 0}',
  );
  late final _multiple = DecimalInputController(
    text: editableDecimal(widget.existing?.orderMultiple),
  );
  late final _url = TextEditingController(text: widget.existing?.url ?? '');
  late bool _preferred = widget.existing?.isPreferred ?? false;
  late bool _onRequest = widget.existing?.priceOnRequest ?? false;
  late bool _indicative = widget.existing?.priceIsIndicative ?? false;
  late bool _nonDiscountable = widget.existing?.nonDiscountable ?? false;
  String? _productId;
  String? _productText;
  String? _error;
  bool _busy = false;

  @override
  void dispose() {
    for (final c in [_code, _name, _price, _currency, _moq, _lead, _multiple, _url]) {
      c.dispose();
    }
    super.dispose();
  }

  Future<void> _save() async {
    final l = context.l10n;
    final productId = widget.existing?.productId ?? _productId;
    final price = _price.decimal;
    final moq = _moq.decimal;
    final lead = int.tryParse(_lead.text.trim());
    final cur = _currency.text.trim();
    final url = _url.text.trim();
    // An empty price leaves the dated prices alone; an empty multiple removes it.
    final priceGiven = _price.text.trim().isNotEmpty;
    final multipleGiven = _multiple.text.trim().isNotEmpty;
    final multiple = _multiple.decimal;
    String? problem;
    if (productId == null) {
      problem = l.purchPickProduct;
    } else if (priceGiven && price == null) {
      problem = l.purchPriceInvalid;
    } else if (multipleGiven && multiple == null) {
      problem = l.purchMoqInvalid;
    } else if (url.isNotEmpty && !url.startsWith('https://')) {
      problem = l.purchLinkInvalid;
    } else if (moq == null) {
      problem = l.purchMoqInvalid;
    } else if (lead == null || lead < 0) {
      problem = l.purchLeadInvalid;
    } else if (cur.length != 3) {
      problem = l.purchCurrencyInvalid;
    }
    if (problem != null) {
      setState(() => _error = problem);
      return;
    }
    setState(() {
      _busy = true;
      _error = null;
    });
    try {
      await ref
          .read(apiProvider)
          .purchasing
          .setSupplierProduct(
            id: widget.supplier.id,
            productId: productId!,
            body: SetSupplierProductInput(
              supplierProductCode: _code.text.trim(),
              supplierProductName: _name.text.trim(),
              unitPrice: priceGiven ? price : null,
              currency: cur.toUpperCase(),
              moq: moq,
              leadTimeDays: lead,
              isPreferred: _preferred,
              orderMultiple: multipleGiven ? multiple : '0',
              url: url,
              priceOnRequest: _onRequest,
              priceIsIndicative: _indicative,
              nonDiscountable: _nonDiscountable,
            ),
          );
      if (mounted) Navigator.pop(context, true);
    } catch (e) {
      if (mounted) {
        setState(() {
          _error = errorMessage(e);
          _busy = false;
        });
      }
    }
  }

  Widget _field(
    String key,
    TextEditingController c,
    String label, {
    double width = 200,
    String? helper,
  }) => SizedBox(
    width: width,
    child: c is DecimalInputController
        ? DecimalField(
            fieldKey: ValueKey('price-$key'),
            controller: c,
            decoration: InputDecoration(labelText: label, helperText: helper, helperMaxLines: 3),
          )
        : TextField(
            key: ValueKey('price-$key'),
            controller: c,
            decoration: InputDecoration(labelText: label, helperText: helper, helperMaxLines: 3),
          ),
  );

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final existing = widget.existing;
    return AlertDialog(
      title: Text(existing == null ? l.purchAddProduct : l.purchEditPrice),
      content: SizedBox(
        width: 520,
        child: SingleChildScrollView(
          child: Column(
            mainAxisSize: MainAxisSize.min,
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              if (existing != null)
                Text(
                  '${existing.productCode} · ${existing.productName}',
                  style: Theme.of(context).textTheme.titleMedium,
                )
              else
                SearchPicker<Product>(
                  key: const ValueKey('price-product'),
                  label: l.product,
                  display: (p) => '${p.code} · ${p.name}',
                  search: (q) async =>
                      (await ref
                              .read(apiProvider)
                              .products
                              .listProducts(q: q, limit: 20))
                          .items,
                  onSelected: (p) {
                    _productId = p.id;
                    _productText = '${p.code} · ${p.name}';
                  },
                  onTextChanged: (t) {
                    if (t != _productText) _productId = null;
                  },
                ),
              const SizedBox(height: 12),
              Wrap(
                spacing: 12,
                runSpacing: 12,
                children: [
                  _field('code', _code, l.purchSupplierArticleCode),
                  _field('name', _name, l.purchSupplierArticleName),
                  _field(
                    'price',
                    _price,
                    l.unitPrice,
                    width: 200,
                    helper: l.purchListPriceHint,
                  ),
                  _field('currency', _currency, l.currency, width: 90),
                  _field('moq', _moq, l.purchMoq, width: 120),
                  _field('lead', _lead, l.purchLeadTimeDays, width: 140),
                  _field('multiple', _multiple, l.purchOrderMultiple, width: 140),
                  _field('url', _url, l.purchSupplierLink, width: 412),
                ],
              ),
              SwitchListTile(
                key: const ValueKey('price-preferred'),
                contentPadding: EdgeInsets.zero,
                title: Text(l.purchPreferred),
                value: _preferred,
                onChanged: (v) => setState(() => _preferred = v),
              ),
              SwitchListTile(
                key: const ValueKey('price-on-request'),
                contentPadding: EdgeInsets.zero,
                title: Text(l.purchPriceOnRequest),
                value: _onRequest,
                onChanged: (v) => setState(() => _onRequest = v),
              ),
              SwitchListTile(
                key: const ValueKey('price-indicative'),
                contentPadding: EdgeInsets.zero,
                title: Text(l.purchPriceIndicative),
                value: _indicative,
                onChanged: (v) => setState(() => _indicative = v),
              ),
              SwitchListTile(
                key: const ValueKey('price-non-discountable'),
                contentPadding: EdgeInsets.zero,
                title: Text(l.purchNonDiscountable),
                value: _nonDiscountable,
                onChanged: (v) => setState(() => _nonDiscountable = v),
              ),
              if (_error != null)
                Text(
                  _error!,
                  style: TextStyle(color: Theme.of(context).colorScheme.error),
                ),
            ],
          ),
        ),
      ),
      actions: [
        TextButton(
          onPressed: _busy ? null : () => Navigator.pop(context),
          child: Text(l.cancel),
        ),
        TutorialTarget(id: 'supplier-price-save', child: FilledButton(
          key: const ValueKey('price-save'),
          onPressed: _busy ? null : _save,
          child: Text(l.save),
        )),
      ],
    );
  }
}
