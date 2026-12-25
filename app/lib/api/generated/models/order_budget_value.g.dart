// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'order_budget_value.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

OrderBudgetValue _$OrderBudgetValueFromJson(Map<String, dynamic> json) =>
    OrderBudgetValue(
      analyticAccountId: json['analytic_account_id'] as String,
      dimensionName: json['dimension_name'] as String,
      exceededBy: json['exceeded_by'] as String,
      name: json['name'] as String,
      budget: json['budget'] as String?,
      used: json['used'] as String?,
    );

Map<String, dynamic> _$OrderBudgetValueToJson(OrderBudgetValue instance) =>
    <String, dynamic>{
      'analytic_account_id': instance.analyticAccountId,
      'budget': ?instance.budget,
      'dimension_name': instance.dimensionName,
      'exceeded_by': instance.exceededBy,
      'name': instance.name,
      'used': ?instance.used,
    };
