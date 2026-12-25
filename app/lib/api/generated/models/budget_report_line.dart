// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'budget_amounts.dart';

part 'budget_report_line.g.dart';

@JsonSerializable()
class BudgetReportLine {
  const BudgetReportLine({
    required this.accountId,
    required this.amounts,
    required this.code,
    required this.kind,
    required this.name,
  });
  
  factory BudgetReportLine.fromJson(Map<String, Object?> json) => _$BudgetReportLineFromJson(json);
  
  @JsonKey(name: 'account_id')
  final String accountId;

  /// Positive for a revenue on an income account and for a cost on an expense account.
  final BudgetAmounts amounts;
  final String code;

  /// income | expense
  final String kind;
  final String name;

  Map<String, Object?> toJson() => _$BudgetReportLineToJson(this);
}
