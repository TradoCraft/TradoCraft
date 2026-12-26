// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

@JsonEnum()
enum FinancialReportName {
  @JsonValue('trial_balance')
  trialBalance('trial_balance'),
  @JsonValue('profit_loss')
  profitLoss('profit_loss'),
  @JsonValue('balance_sheet')
  balanceSheet('balance_sheet'),
  @JsonValue('cash_flow')
  cashFlow('cash_flow'),
  @JsonValue('vat')
  vat('vat'),
  @JsonValue('belgian_vat_return')
  belgianVatReturn('belgian_vat_return'),
  @JsonValue('general_ledger')
  generalLedger('general_ledger'),
  @JsonValue('journals')
  journals('journals'),
  @JsonValue('fixed_assets')
  fixedAssets('fixed_assets'),
  @JsonValue('budget')
  budget('budget'),
  /// Default value for all unparsed values, allows backward compatibility when adding new values on the backend.
  $unknown(null);

  const FinancialReportName(this.json);

  factory FinancialReportName.fromJson(String json) => values.firstWhere(
        (e) => e.json == json,
        orElse: () => $unknown,
      );

  final String? json;
  String toJson() {
    final value = json;
    if (value == null) {
      throw StateError('Cannot convert enum value with null JSON representation to String. '
          'This usually happens for \$unknown or @JsonValue(null) entries.');
    }
    return value as String;
  }

  @override
  String toString() => json?.toString() ?? super.toString();
  /// Returns all defined enum values excluding the $unknown value.
  static List<FinancialReportName> get $valuesDefined => values.where((value) => value != $unknown).toList();
}
