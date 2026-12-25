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
import 'asset_terms.dart';

typedef _Options = ({
  List<AssetCategory> categories,
  List<Account> accounts,
  List<AnalyticDimension> dimensions,
  List<AnalyticAccount> analytics,
});

final _optionsProvider = FutureProvider.autoDispose<_Options>((ref) async {
  final api = ref.watch(apiProvider).accounting;
  final all = (
    api.listAssetCategories(),
    api.listAccounts(),
    api.listDimensions(),
    api.listAnalyticAccounts(),
  );
  return (
    categories: await all.$1,
    accounts: await all.$2,
    dimensions: await all.$3,
    analytics: await all.$4,
  );
});

/// Adds a fixed asset, or changes [asset]. Returns it as it was saved.
class AssetForm extends ConsumerWidget {
  const AssetForm({super.key, this.asset});
  final AssetDetail? asset;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final l = context.l10n;
    return ref
        .watch(_optionsProvider)
        .when(
          // The form keeps what is typed when the choices are read again.
          skipLoadingOnReload: true,
          data: (options) => _Form(asset: asset, options: options),
          loading: () => const Center(child: CircularProgressIndicator()),
          error: (e, _) => AlertDialog(
            content: Text(errorMessage(e)),
            actions: [
              TextButton(
                onPressed: () => Navigator.of(context).pop(),
                child: Text(l.close),
              ),
            ],
          ),
        );
  }
}

class _Form extends ConsumerStatefulWidget {
  const _Form({this.asset, required this.options});
  final AssetDetail? asset;
  final _Options options;

  @override
  ConsumerState<_Form> createState() => _FormState();
}

class _FormState extends ConsumerState<_Form> {
  late final AssetDetail? _old = widget.asset;
  late final _name = TextEditingController(text: _old?.name ?? '');
  late final _notes = TextEditingController(text: _old?.notes ?? '');
  late final _value = _money(_old?.value);
  late final _salvage = _money(_old?.salvageValue);
  late final _prior = _money(_old?.priorDepreciation);
  late final _terms = _old == null
      ? AssetTerms()
      : AssetTerms(
          method: _old.method,
          lifeMonths: _old.lifeMonths,
          rate: _old.decliningRate,
          proration: _old.proration,
        );
  late String? _category = _old?.categoryId;
  late DateTime _start = _old?.startDate ?? fmt.businessToday();
  late DateTime? _priorUntil = _old?.priorUntil;
  late Account? _from = widget.options.accounts
      .where((a) => a.id == _old?.fromAccountId)
      .firstOrNull;

  /// The analytic account per dimension.
  late final Map<String, String?> _analytics = {
    for (final a in _old?.analytics ?? const <AssetAnalytic>[])
      a.dimensionId: a.analyticAccountId,
  };
  final _fromFocus = FocusNode();
  bool _saving = false;

  /// What it cost and when it started are fixed once it is active.
  bool get _fixed => _old != null && _old.status != 'draft';

  static DecimalInputController _money(String? v) {
    final zero = v == null || Decimal.tryParse(v) == Decimal.zero;
    return DecimalInputController(
      text: zero ? '' : fmt.editableDecimal(v),
      scale: 2,
    );
  }

  /// A blank amount is nothing; a text that is no amount is refused.
  static bool _readable(DecimalInputController c) =>
      c.text.trim().isEmpty || c.decimal != null;

  bool get _complete {
    final value = Decimal.tryParse(_value.decimal ?? '');
    return _name.text.trim().isNotEmpty &&
        _category != null &&
        value != null &&
        value > Decimal.zero &&
        _readable(_salvage) &&
        _readable(_prior) &&
        _terms.valid;
  }

  @override
  void dispose() {
    _name.dispose();
    _notes.dispose();
    _value.dispose();
    _salvage.dispose();
    _prior.dispose();
    _terms.dispose();
    _fromFocus.dispose();
    super.dispose();
  }

  Future<void> _save() async {
    setState(() => _saving = true);
    final repo = ref.read(assetRepositoryProvider);
    final input = AssetInput(
      name: _name.text.trim(),
      notes: _notes.text.trim(),
      categoryId: _category!,
      value: _value.decimal!,
      salvageValue: _salvage.decimal ?? '0',
      startDate: _start,
      method: _terms.method,
      lifeMonths: _terms.lifeMonths!,
      decliningRate: _terms.decliningRate,
      proration: _terms.proration,
      priorDepreciation: _prior.decimal ?? '0',
      priorUntil: _priorUntil,
      fromAccountId: _from?.id,
      analytics: [..._analytics.values.nonNulls],
      version: _old?.version,
    );
    AssetDetail? saved;
    await runAction(context, () async {
      saved = _old == null
          ? await repo.create(input)
          : await repo.update(_old.id, input);
    });
    if (!mounted) return;
    setState(() => _saving = false);
    if (saved != null) Navigator.of(context).pop(saved);
  }

  Widget _amount(String key, String label, DecimalInputController c) =>
      TextField(
        key: ValueKey(key),
        controller: c,
        focusNode: c.focusNode,
        enabled: !_fixed || c == _salvage,
        decoration: InputDecoration(labelText: label),
        onChanged: (_) => setState(() {}),
      );

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final o = widget.options;
    return AlertDialog(
      scrollable: true,
      title: Text(_old?.number ?? l.accNewAsset),
      content: SizedBox(
        width: 460,
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            TextField(
              key: const ValueKey('acc-asset-name'),
              controller: _name,
              autofocus: true,
              decoration: InputDecoration(labelText: l.name),
              onChanged: (_) => setState(() {}),
            ),
            if (o.categories.isEmpty)
              Padding(
                padding: const EdgeInsets.only(top: 12),
                child: Text(l.accAssetNoCategory),
              )
            else
              DropdownButtonFormField<String>(
                key: const ValueKey('acc-asset-category'),
                initialValue: _category,
                isExpanded: true,
                decoration: InputDecoration(labelText: l.category),
                items: [
                  for (final c in o.categories)
                    if (c.active || c.id == _category)
                      DropdownMenuItem(value: c.id, child: Text(c.name)),
                ],
                onChanged: _fixed
                    ? null
                    : (v) => setState(() {
                        _category = v;
                        _terms.take(o.categories.firstWhere((c) => c.id == v));
                      }),
              ),
            _amount('acc-asset-value', l.value, _value),
            _amount('acc-asset-salvage', l.accSalvageValue, _salvage),
            const SizedBox(height: 12),
            InvoiceDateField(
              key: const ValueKey('acc-asset-start'),
              label: l.accAssetStart,
              value: _start,
              enabled: !_fixed,
              firstDate: DateTime(1950),
              onChanged: (d) => setState(() => _start = d ?? _start),
            ),
            AssetTermsFields(
              terms: _terms,
              prorationEnabled: !_fixed,
              onChanged: () => setState(() {}),
            ),
            for (final d in o.dimensions)
              if (d.active || _analytics[d.id] != null)
                DropdownButtonFormField<String?>(
                  key: ValueKey('acc-asset-dimension-${d.code}'),
                  initialValue: _analytics[d.id],
                  isExpanded: true,
                  decoration: InputDecoration(labelText: d.name),
                  items: [
                    const DropdownMenuItem(value: null, child: Text('')),
                    for (final a in o.analytics)
                      if (a.dimensionId == d.id &&
                          (a.active || a.id == _analytics[d.id]))
                        DropdownMenuItem(
                          value: a.id,
                          child: Text(
                            '${a.code} ${a.name}',
                            overflow: TextOverflow.ellipsis,
                          ),
                        ),
                  ],
                  onChanged: (v) => setState(() => _analytics[d.id] = v),
                ),
            const SizedBox(height: 12),
            AccountField(
              key: const ValueKey('acc-asset-from'),
              accounts: [
                for (final a in o.accounts)
                  if (a.active || a.id == _from?.id) a,
              ],
              initial: _from,
              focusNode: _fromFocus,
              enabled: !_fixed,
              label: l.accAssetFromAccount,
              onSelected: (a) => _from = a,
            ),
            Text(
              l.accAssetFromAccountHint,
              style: Theme.of(context).textTheme.bodySmall,
            ),
            _amount('acc-asset-prior', l.accPriorDepreciation, _prior),
            const SizedBox(height: 12),
            InvoiceDateField(
              key: const ValueKey('acc-asset-prior-until'),
              label: l.accPriorUntil,
              value: _priorUntil,
              clearable: true,
              enabled: !_fixed,
              firstDate: DateTime(1950),
              // Always whole months.
              onChanged: (d) => setState(
                () => _priorUntil = d == null
                    ? null
                    : DateTime.utc(d.year, d.month + 1, 0),
              ),
            ),
            TextField(
              key: const ValueKey('acc-asset-notes'),
              controller: _notes,
              maxLines: null,
              decoration: InputDecoration(labelText: l.notes),
            ),
          ],
        ),
      ),
      actions: [
        TextButton(
          onPressed: _saving ? null : () => Navigator.of(context).pop(),
          child: Text(l.cancel),
        ),
        FilledButton(
          key: const ValueKey('acc-asset-save'),
          onPressed: _saving || !_complete ? null : _save,
          child: Text(l.save),
        ),
      ],
    );
  }
}
