// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'budget_analytic.g.dart';

@JsonSerializable()
class BudgetAnalytic {
  const BudgetAnalytic({
    required this.analyticAccountId,
    required this.code,
    required this.dimensionId,
    required this.dimensionName,
    required this.name,
  });
  
  factory BudgetAnalytic.fromJson(Map<String, Object?> json) => _$BudgetAnalyticFromJson(json);
  
  @JsonKey(name: 'analytic_account_id')
  final String analyticAccountId;
  final String code;
  @JsonKey(name: 'dimension_id')
  final String dimensionId;
  @JsonKey(name: 'dimension_name')
  final String dimensionName;
  final String name;

  Map<String, Object?> toJson() => _$BudgetAnalyticToJson(this);
}
