// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'order_budget_check.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

OrderBudgetCheck _$OrderBudgetCheckFromJson(Map<String, dynamic> json) =>
    OrderBudgetCheck(
      amount: json['amount'] as String,
      currency: json['currency'] as String,
      values: (json['values'] as List<dynamic>)
          .map((e) => OrderBudgetValue.fromJson(e as Map<String, dynamic>))
          .toList(),
    );

Map<String, dynamic> _$OrderBudgetCheckToJson(OrderBudgetCheck instance) =>
    <String, dynamic>{
      'amount': instance.amount,
      'currency': instance.currency,
      'values': instance.values,
    };
