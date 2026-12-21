// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'analytic_balance_line.dart';

part 'analytic_balance.g.dart';

@JsonSerializable()
class AnalyticBalance {
  const AnalyticBalance({
    required this.dimensionId,
    required this.fiscalYearId,
    required this.fromDate,
    required this.lines,
    required this.toDate,
  });
  
  factory AnalyticBalance.fromJson(Map<String, Object?> json) => _$AnalyticBalanceFromJson(json);
  
  @JsonKey(name: 'dimension_id')
  final String dimensionId;
  @JsonKey(name: 'fiscal_year_id')
  final String fiscalYearId;
  @JsonKey(name: 'from_date')
  final DateTime fromDate;
  final List<AnalyticBalanceLine> lines;
  @JsonKey(name: 'to_date')
  final DateTime toDate;

  Map<String, Object?> toJson() => _$AnalyticBalanceToJson(this);
}
