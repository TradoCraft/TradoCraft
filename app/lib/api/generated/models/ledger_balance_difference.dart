// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'ledger_balance_difference.g.dart';

@JsonSerializable()
class LedgerBalanceDifference {
  const LedgerBalanceDifference({
    required this.accountId,
    required this.actualCredit,
    required this.actualDebit,
    required this.expectedCredit,
    required this.expectedDebit,
    required this.keyId,
    required this.periodId,
  });
  
  factory LedgerBalanceDifference.fromJson(Map<String, Object?> json) => _$LedgerBalanceDifferenceFromJson(json);
  
  @JsonKey(name: 'account_id')
  final String accountId;
  @JsonKey(name: 'actual_credit')
  final String actualCredit;
  @JsonKey(name: 'actual_debit')
  final String actualDebit;
  @JsonKey(name: 'expected_credit')
  final String expectedCredit;
  @JsonKey(name: 'expected_debit')
  final String expectedDebit;

  /// The partner (account balances) or the analytic account (analytic balances); the nil uuid.
  /// for no partner.
  @JsonKey(name: 'key_id')
  final String keyId;
  @JsonKey(name: 'period_id')
  final String periodId;

  Map<String, Object?> toJson() => _$LedgerBalanceDifferenceToJson(this);
}
