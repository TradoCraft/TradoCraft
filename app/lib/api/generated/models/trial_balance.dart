// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'trial_balance_line.dart';

part 'trial_balance.g.dart';

@JsonSerializable()
class TrialBalance {
  const TrialBalance({
    required this.currency,
    required this.fiscalYearId,
    required this.fromDate,
    required this.lines,
    required this.toDate,
    required this.totalCredit,
    required this.totalDebit,
  });
  
  factory TrialBalance.fromJson(Map<String, Object?> json) => _$TrialBalanceFromJson(json);
  
  final String currency;
  @JsonKey(name: 'fiscal_year_id')
  final String fiscalYearId;
  @JsonKey(name: 'from_date')
  final DateTime fromDate;
  final List<TrialBalanceLine> lines;
  @JsonKey(name: 'to_date')
  final DateTime toDate;
  @JsonKey(name: 'total_credit')
  final String totalCredit;
  @JsonKey(name: 'total_debit')
  final String totalDebit;

  Map<String, Object?> toJson() => _$TrialBalanceToJson(this);
}
