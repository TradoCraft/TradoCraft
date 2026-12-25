// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'budget_amounts.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

BudgetAmounts _$BudgetAmountsFromJson(Map<String, dynamic> json) =>
    BudgetAmounts(
      actual: json['actual'] as String,
      budget: json['budget'] as String,
      difference: json['difference'] as String,
      percentage: json['percentage'] as String?,
    );

Map<String, dynamic> _$BudgetAmountsToJson(BudgetAmounts instance) =>
    <String, dynamic>{
      'actual': instance.actual,
      'budget': instance.budget,
      'difference': instance.difference,
      'percentage': ?instance.percentage,
    };
