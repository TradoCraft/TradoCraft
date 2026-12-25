import 'package:decimal/decimal.dart';
import 'package:flutter/services.dart';
import 'package:material_ui/material_ui.dart';

import '../../app/api.dart';
import '../../l10n/l10n.dart';
import '../../shared/decimal_field.dart';
import '../../shared/format.dart' as fmt;

/// The localized name of a depreciation method.
String depreciationMethodLabel(AppLocalizations l, DepreciationMethod m) =>
    switch (m) {
      DepreciationMethod.straightLine => l.accMethodStraight,
      DepreciationMethod.decliningBalance => l.accMethodDeclining,
      DepreciationMethod.$unknown => '?',
    };

/// How an asset or a category is depreciated, while it is edited.
class AssetTerms {
  AssetTerms({
    this.method = DepreciationMethod.straightLine,
    int lifeMonths = 60,
    String? rate,
    this.proration = Proration.month,
  }) : life = TextEditingController(text: '$lifeMonths'),
       rate = DecimalInputController(text: fmt.editableDecimal(rate), scale: 2);

  DepreciationMethod method;
  Proration proration;
  final TextEditingController life;
  final DecimalInputController rate;

  /// Counts the times other terms were taken over, so that the fields show them.
  int _taken = 0;

  int? get lifeMonths {
    final n = int.tryParse(life.text.trim());
    return n != null && n >= 1 && n <= 1200 ? n : null;
  }

  /// The rate as the API wants it; only the declining balance has one.
  String? get decliningRate =>
      method == DepreciationMethod.decliningBalance ? rate.decimal : null;

  bool get valid {
    if (lifeMonths == null) return false;
    if (method != DepreciationMethod.decliningBalance ||
        rate.text.trim().isEmpty) {
      return true;
    }
    final r = Decimal.tryParse(rate.decimal ?? '');
    return r != null && r > Decimal.zero && r <= Decimal.fromInt(100);
  }

  /// Takes over the terms of a category.
  void take(AssetCategory c) {
    method = c.method;
    proration = c.proration;
    life.text = '${c.lifeMonths}';
    rate.text = fmt.editableDecimal(c.decliningRate);
    _taken++;
  }

  void dispose() {
    life.dispose();
    rate.dispose();
  }
}

/// The fields of [terms], for a form.
class AssetTermsFields extends StatelessWidget {
  const AssetTermsFields({
    super.key,
    required this.terms,
    required this.onChanged,
    this.enabled = true,
    this.prorationEnabled = true,
  });

  final AssetTerms terms;
  final VoidCallback onChanged;
  final bool enabled;
  final bool prorationEnabled;

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        DropdownButtonFormField<DepreciationMethod>(
          key: ValueKey('acc-asset-method-${terms._taken}'),
          initialValue: terms.method,
          isExpanded: true,
          decoration: InputDecoration(labelText: l.accAssetMethod),
          items: [
            for (final m in [
              DepreciationMethod.straightLine,
              DepreciationMethod.decliningBalance,
            ])
              DropdownMenuItem(
                value: m,
                child: Text(depreciationMethodLabel(l, m)),
              ),
          ],
          onChanged: enabled
              ? (v) {
                  terms.method = v!;
                  onChanged();
                }
              : null,
        ),
        TextField(
          key: const ValueKey('acc-asset-life'),
          controller: terms.life,
          enabled: enabled,
          keyboardType: TextInputType.number,
          inputFormatters: [FilteringTextInputFormatter.digitsOnly],
          decoration: InputDecoration(labelText: l.accLifeMonths),
          onChanged: (_) => onChanged(),
        ),
        if (terms.method == DepreciationMethod.decliningBalance)
          TextField(
            key: const ValueKey('acc-asset-rate'),
            controller: terms.rate,
            focusNode: terms.rate.focusNode,
            enabled: enabled,
            decoration: InputDecoration(
              labelText: l.accDecliningRate,
              helperText: l.accDecliningRateHint,
            ),
            onChanged: (_) => onChanged(),
          ),
        DropdownButtonFormField<Proration>(
          key: ValueKey('acc-asset-proration-${terms._taken}'),
          initialValue: terms.proration,
          isExpanded: true,
          decoration: InputDecoration(labelText: l.accProration),
          items: [
            DropdownMenuItem(
              value: Proration.month,
              child: Text(l.accProrationMonth),
            ),
            DropdownMenuItem(
              value: Proration.day,
              child: Text(l.accProrationDay),
            ),
          ],
          onChanged: enabled && prorationEnabled
              ? (v) {
                  terms.proration = v!;
                  onChanged();
                }
              : null,
        ),
      ],
    );
  }
}
