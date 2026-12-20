import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../app/api.dart';
import '../../l10n/l10n.dart';
import '../../shared/app_icons.dart';
import '../../shared/scan/gtin.dart';
import '../../shared/scan/scan_service.dart';
import '../../shared/scan/scan_widgets.dart';

/// Why [code] cannot be added to [barcodes]: a GTIN with a wrong check digit, or a code that is
/// already there (also written as another length of the same GTIN). Null when it can.
String? barcodeProblem(
  AppLocalizations l,
  List<ProductBarcode> barcodes,
  String code,
) {
  final expected = expectedCheckDigit(code);
  if (expected != null) {
    return l.productBarcodeCheckDigit(code, gtinKind(code)!, '$expected');
  }
  final key = gtin14(code) ?? code;
  if (barcodes.any((b) => (gtin14(b.code) ?? b.code) == key)) {
    return l.productBarcodeTwice(code);
  }
  return null;
}

/// The barcodes of a product (ADR 0124): each scanned or typed, optionally for one of the
/// product's own units (a box). The first without a unit is the main barcode.
class ProductBarcodesEditor extends ConsumerStatefulWidget {
  const ProductBarcodesEditor({
    super.key,
    required this.barcodes,
    required this.onChanged,
    required this.unit,
    this.productId,
  });

  final List<ProductBarcode> barcodes;
  final ValueChanged<List<ProductBarcode>> onChanged;

  /// The stock unit of the product.
  final String unit;

  /// The product, to offer its own units; null for a new product.
  final String? productId;

  @override
  ConsumerState<ProductBarcodesEditor> createState() =>
      _ProductBarcodesEditorState();
}

class _ProductBarcodesEditorState extends ConsumerState<ProductBarcodesEditor> {
  final _add = TextEditingController();
  List<String> _units = const [];
  String? _error;

  @override
  void initState() {
    super.initState();
    final id = widget.productId;
    if (id != null) {
      ref
          .read(apiProvider)
          .inventory
          .productUoms(id: id)
          .then((u) {
            if (mounted) {
              setState(() => _units = [for (final x in u) x.uomCode]);
            }
          })
          .catchError((Object _) {});
    }
  }

  @override
  void dispose() {
    _add.dispose();
    super.dispose();
  }

  void _addCode(String raw, {bool scanned = false}) {
    final code = raw.replaceAll(gs1Separator, '').trim();
    if (code.isEmpty) return;
    final problem = barcodeProblem(context.l10n, widget.barcodes, code);
    setState(() => _error = problem);
    if (scanned) {
      problem == null ? ScanFeedback.ok() : ScanFeedback.error();
    }
    if (problem != null) return;
    _add.clear();
    widget.onChanged([...widget.barcodes, ProductBarcode(code: code)]);
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final units = {
      ..._units,
      for (final b in widget.barcodes)
        if (b.uomCode != null) b.uomCode!,
    }.toList();
    return ScanListener(
      onScan: (e) => _addCode(e.code, scanned: true),
      child: InputDecorator(
        decoration: InputDecoration(
          labelText: l.productBarcodes,
          border: const OutlineInputBorder(),
        ),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            for (final (i, b) in widget.barcodes.indexed)
              Row(
                key: ValueKey('barcode-$i-${b.code}'),
                children: [
                  Expanded(child: SelectableText(b.code)),
                  SizedBox(
                    width: 130,
                    child: DropdownButton<String?>(
                      value: b.uomCode,
                      isExpanded: true,
                      underline: const SizedBox.shrink(),
                      items: [
                        DropdownMenuItem<String?>(
                          value: null,
                          child: Text(widget.unit),
                        ),
                        for (final u in units)
                          DropdownMenuItem<String?>(value: u, child: Text(u)),
                      ],
                      onChanged: (u) {
                        final next = [...widget.barcodes];
                        next[i] = ProductBarcode(code: b.code, uomCode: u);
                        widget.onChanged(next);
                      },
                    ),
                  ),
                  IconButton(
                    tooltip: l.delete,
                    icon: const Icon(AppIcons.removeCircle),
                    onPressed: () => widget.onChanged([
                      ...widget.barcodes.take(i),
                      ...widget.barcodes.skip(i + 1),
                    ]),
                  ),
                ],
              ),
            TextField(
              key: const ValueKey('barcode-add'),
              controller: _add,
              onSubmitted: _addCode,
              decoration: InputDecoration(
                labelText: l.productBarcodeAdd,
                prefixIcon: const Icon(AppIcons.barcode),
                suffixIcon: Row(
                  mainAxisSize: MainAxisSize.min,
                  children: [
                    const ScanButton(),
                    IconButton(
                      tooltip: l.productBarcodeAdd,
                      icon: const Icon(AppIcons.add),
                      onPressed: () => _addCode(_add.text),
                    ),
                  ],
                ),
                errorText: _error,
                errorMaxLines: 3,
              ),
            ),
          ],
        ),
      ),
    );
  }
}
