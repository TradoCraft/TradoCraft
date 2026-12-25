// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'order_budget_row.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

OrderBudgetRow _$OrderBudgetRowFromJson(Map<String, dynamic> json) =>
    OrderBudgetRow(
      actual: json['actual'] as String,
      analyticAccountId: json['analytic_account_id'] as String,
      available: json['available'] as String,
      budget: json['budget'] as String,
      name: json['name'] as String,
      open: json['open'] as String,
      received: json['received'] as String,
    );

Map<String, dynamic> _$OrderBudgetRowToJson(OrderBudgetRow instance) =>
    <String, dynamic>{
      'actual': instance.actual,
      'analytic_account_id': instance.analyticAccountId,
      'available': instance.available,
      'budget': instance.budget,
      'name': instance.name,
      'open': instance.open,
      'received': instance.received,
    };
