import 'package:decimal/decimal.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../app/api.dart';
import '../../l10n/l10n.dart';
import '../../shared/actions.dart';
import '../../shared/decimal_field.dart';
import '../../shared/format.dart' as fmt;
import '../finance/invoice_form.dart' show InvoiceDateField;
import 'account_field.dart';
import 'accounting_repository.dart';

typedef _Query = ({String id, DateTime day, String proceeds});

final _previewProvider = FutureProvider.autoDispose
    .family<DisposalPreview, _Query>(
      (ref, q) => ref
          .watch(assetRepositoryProvider)
          .previewDisposal(q.id, q.day, proceeds: q.proceeds),
    );

/// Sells or disposes of an active asset (ADR 0145): shows what is depreciated first and the profit
/// or loss. Returns true once it is booked.
class AssetDisposalDialog extends ConsumerStatefulWidget {
  const AssetDisposalDialog({
    super.key,
    required this.asset,
    required this.accounts,
  });
  final AssetDetail asset;
  final List<Account> accounts;

  @override
  ConsumerState<AssetDisposalDialog> createState() =>
      _AssetDisposalDialogState();
}

class _AssetDisposalDialogState extends ConsumerState<AssetDisposalDialog> {
  final _proceeds = DecimalInputController(text: '', scale: 2);
  final _focus = FocusNode();
  DateTime _day = fmt.businessToday();
  DateTime? _entryDate;
  Account? _account;
  bool _saving = false;

  /// The price, zero when nothing is filled in; null when the text is no amount.
  Decimal? get _price => _proceeds.text.trim().isEmpty
      ? Decimal.zero
      : Decimal.tryParse(_proceeds.decimal ?? '');

  bool get _sold => (_price ?? Decimal.zero) > Decimal.zero;

  @override
  void dispose() {
    _proceeds.dispose();
    _focus.dispose();
    super.dispose();
  }

  Future<void> _save() async {
    setState(() => _saving = true);
    final ok = await runAction(
      context,
      () => ref
          .read(assetRepositoryProvider)
          .dispose(
            widget.asset.id,
            DisposeAssetInput(
              version: widget.asset.version,
              disposedOn: _day,
              proceeds: '$_price',
              proceedsAccountId: _sold ? _account!.id : null,
              entryDate: _entryDate,
            ),
          ),
    );
    if (!mounted) return;
    setState(() => _saving = false);
    if (ok) Navigator.of(context).pop(true);
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final price = _price;
    final preview = price == null
        ? null
        : ref.watch(
            _previewProvider((
              id: widget.asset.id,
              day: _day,
              proceeds: '$price',
            )),
          );
    final known = preview != null && preview.hasValue && !preview.isLoading;
    return AlertDialog(
      scrollable: true,
      title: Text('${l.accAssetDispose}: ${widget.asset.number}'),
      content: SizedBox(
        width: 420,
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            InvoiceDateField(
              key: const ValueKey('acc-disposal-date'),
              label: l.accAssetDisposedOn,
              value: _day,
              lastDate: fmt.businessToday(),
              onChanged: (d) => setState(() => _day = d ?? _day),
            ),
            const SizedBox(height: 12),
            TextField(
              key: const ValueKey('acc-disposal-proceeds'),
              controller: _proceeds,
              keyboardType: const TextInputType.numberWithOptions(
                decimal: true,
              ),
              decoration: InputDecoration(
                labelText: l.accAssetProceeds,
                helperText: l.accAssetProceedsHint,
                helperMaxLines: 3,
              ),
              onChanged: (_) => setState(() {}),
            ),
            if (_sold) ...[
              const SizedBox(height: 12),
              AccountField(
                key: const ValueKey('acc-disposal-account'),
                accounts: widget.accounts,
                initial: _account,
                focusNode: _focus,
                label: l.accAssetProceedsAccount,
                onSelected: (a) => setState(() => _account = a),
              ),
              Text(
                l.accAssetProceedsAccountHint,
                style: Theme.of(context).textTheme.bodySmall,
              ),
            ],
            const SizedBox(height: 12),
            InvoiceDateField(
              key: const ValueKey('acc-disposal-entry-date'),
              label: l.accAssetOtherDate,
              value: _entryDate,
              clearable: true,
              onChanged: (d) => setState(() => _entryDate = d),
            ),
            const SizedBox(height: 12),
            if (preview != null)
              preview.when(
                skipLoadingOnRefresh: false,
                data: (p) {
                  final result = Decimal.parse(p.result);
                  final amount = fmt.number(result.abs().toString());
                  return Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      Text(
                        l.accAssetDisposalDepreciation(
                          fmt.number(p.depreciation),
                        ),
                      ),
                      Text(
                        l.accAssetDisposalBookValue(fmt.number(p.bookValue)),
                      ),
                      Text(
                        result < Decimal.zero
                            ? l.accAssetDisposalLoss(amount)
                            : l.accAssetDisposalGain(amount),
                        key: const ValueKey('acc-disposal-result'),
                      ),
                    ],
                  );
                },
                loading: () => const LinearProgressIndicator(),
                error: (e, _) => Text(errorMessage(e)),
              ),
          ],
        ),
      ),
      actions: [
        TextButton(
          onPressed: _saving ? null : () => Navigator.of(context).pop(false),
          child: Text(l.cancel),
        ),
        FilledButton(
          key: const ValueKey('acc-disposal-save'),
          onPressed: _saving || !known || (_sold && _account == null)
              ? null
              : _save,
          child: Text(l.accPost),
        ),
      ],
    );
  }
}
