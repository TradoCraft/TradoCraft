// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'budget_detail.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

BudgetDetail _$BudgetDetailFromJson(Map<String, dynamic> json) => BudgetDetail(
  budget: Budget.fromJson(json['budget'] as Map<String, dynamic>),
  lines: (json['lines'] as List<dynamic>)
      .map((e) => BudgetLine.fromJson(e as Map<String, dynamic>))
      .toList(),
  periods: (json['periods'] as List<dynamic>)
      .map((e) => FiscalPeriod.fromJson(e as Map<String, dynamic>))
      .toList(),
);

Map<String, dynamic> _$BudgetDetailToJson(BudgetDetail instance) =>
    <String, dynamic>{
      'budget': instance.budget,
      'lines': instance.lines,
      'periods': instance.periods,
    };
