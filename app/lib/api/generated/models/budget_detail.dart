// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'budget.dart';
import 'budget_line.dart';
import 'fiscal_period.dart';

part 'budget_detail.g.dart';

@JsonSerializable()
class BudgetDetail {
  const BudgetDetail({
    required this.budget,
    required this.lines,
    required this.periods,
  });
  
  factory BudgetDetail.fromJson(Map<String, Object?> json) => _$BudgetDetailFromJson(json);
  
  final Budget budget;

  /// Income before expenses, by account code.
  final List<BudgetLine> lines;
  final List<FiscalPeriod> periods;

  Map<String, Object?> toJson() => _$BudgetDetailToJson(this);
}
