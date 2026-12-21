// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'analytic_balance_line.g.dart';

@JsonSerializable()
class AnalyticBalanceLine {
  const AnalyticBalanceLine({
    required this.accountCode,
    required this.accountId,
    required this.accountName,
    required this.analyticAccountId,
    required this.analyticCode,
    required this.analyticName,
    required this.balance,
    required this.credit,
    required this.debit,
  });
  
  factory AnalyticBalanceLine.fromJson(Map<String, Object?> json) => _$AnalyticBalanceLineFromJson(json);
  
  @JsonKey(name: 'account_code')
  final String accountCode;
  @JsonKey(name: 'account_id')
  final String accountId;
  @JsonKey(name: 'account_name')
  final String accountName;
  @JsonKey(name: 'analytic_account_id')
  final String analyticAccountId;
  @JsonKey(name: 'analytic_code')
  final String analyticCode;
  @JsonKey(name: 'analytic_name')
  final String analyticName;

  /// debit - credit
  final String balance;
  final String credit;
  final String debit;

  Map<String, Object?> toJson() => _$AnalyticBalanceLineToJson(this);
}
