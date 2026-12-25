import 'package:decimal/decimal.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../app/api.dart';
import '../../l10n/l10n.dart';
import '../../shared/actions.dart';
import '../accounting/accounting_repository.dart';
import '../tutorial/targets.dart';

/// Makes draft fixed assets of a line of a supplier invoice (ADR 0143). Returns them.
class InvoiceAssetDialog extends ConsumerStatefulWidget {
  const InvoiceAssetDialog({
    super.key,
    required this.invoiceId,
    required this.line,
  });
  final String invoiceId;
  final InvoiceLine line;

  @override
  ConsumerState<InvoiceAssetDialog> createState() => _InvoiceAssetDialogState();
}

class _InvoiceAssetDialogState extends ConsumerState<InvoiceAssetDialog> {
  String? _category;
  bool _perUnit = false;
  bool _busy = false;

  bool get _severalUnits {
    final q = Decimal.tryParse(widget.line.quantity);
    return q != null &&
        q.isInteger &&
        q > Decimal.one &&
        q <= Decimal.fromInt(100);
  }

  Future<void> _create() async {
    setState(() => _busy = true);
    List<AssetDetail>? made;
    await runAction(context, () async {
      made = await ref
          .read(apiProvider)
          .finance
          .createInvoiceLineAssets(
            id: widget.invoiceId,
            lineId: widget.line.id,
            body: InvoiceLineAssetInput(
              categoryId: _category!,
              perUnit: _perUnit,
            ),
          );
    });
    if (!mounted) return;
    setState(() => _busy = false);
    if (made != null) Navigator.of(context).pop(made);
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final loaded = ref.watch(assetCategoriesProvider);
    return AlertDialog(
      scrollable: true,
      title: Text(l.accAssetFromLine),
      content: SizedBox(
        width: 420,
        child: loaded.when(
          data: (all) {
            final categories = [
              for (final c in all)
                if (c.active) c,
            ];
            return Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text(widget.line.description),
                const SizedBox(height: 8),
                if (categories.isEmpty)
                  Text(l.accAssetNoCategory)
                else
                  DropdownButtonFormField<String>(
                    key: const ValueKey('inv-asset-category'),
                    initialValue: _category,
                    isExpanded: true,
                    decoration: InputDecoration(labelText: l.category),
                    items: [
                      for (final c in categories)
                        DropdownMenuItem(value: c.id, child: Text(c.name)),
                    ],
                    onChanged: (v) => setState(() => _category = v),
                  ),
                if (_severalUnits)
                  SwitchListTile(
                    key: const ValueKey('inv-asset-per-unit'),
                    contentPadding: EdgeInsets.zero,
                    title: Text(l.accAssetPerUnit),
                    value: _perUnit,
                    onChanged: (v) => setState(() => _perUnit = v),
                  ),
              ],
            );
          },
          loading: () => const Center(child: CircularProgressIndicator()),
          error: (e, _) => Text(errorMessage(e)),
        ),
      ),
      actions: [
        TextButton(
          onPressed: _busy ? null : () => Navigator.of(context).pop(),
          child: Text(l.cancel),
        ),
        TutorialTarget(
          id: 'inv-asset-create',
          child: FilledButton(
            key: const ValueKey('inv-asset-create'),
            onPressed: _busy || _category == null ? null : _create,
            child: Text(l.accAssetFromLine),
          ),
        ),
      ],
    );
  }
}
