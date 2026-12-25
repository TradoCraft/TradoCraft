// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'budget_analytic.dart';

part 'budget_line.g.dart';

@JsonSerializable()
class BudgetLine {
  const BudgetLine({
    required this.accountCode,
    required this.accountId,
    required this.accountKind,
    required this.accountName,
    required this.amounts,
    required this.analytics,
    required this.id,
    required this.notes,
    required this.total,
    required this.version,
  });
  
  factory BudgetLine.fromJson(Map<String, Object?> json) => _$BudgetLineFromJson(json);
  
  @JsonKey(name: 'account_code')
  final String accountCode;
  @JsonKey(name: 'account_id')
  final String accountId;

  /// income | expense
  @JsonKey(name: 'account_kind')
  final String accountKind;
  @JsonKey(name: 'account_name')
  final String accountName;

  /// One per period of the year, in order: positive for a revenue on an income account and for.
  /// a cost on an expense account.
  final List<String> amounts;

  /// At most one per dimension.
  final List<BudgetAnalytic> analytics;
  final String id;
  final String notes;
  final String total;
  final int version;

  Map<String, Object?> toJson() => _$BudgetLineToJson(this);
}
