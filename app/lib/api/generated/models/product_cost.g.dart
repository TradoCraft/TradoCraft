// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'product_cost.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

ProductCost _$ProductCostFromJson(Map<String, dynamic> json) => ProductCost(
  currency: json['currency'] as String,
  items: (json['items'] as List<dynamic>)
      .map((e) => CostChange.fromJson(e as Map<String, dynamic>))
      .toList(),
  quantity: json['quantity'] as String,
  total: (json['total'] as num).toInt(),
  value: json['value'] as String,
  averageCost: json['average_cost'] as String?,
);

Map<String, dynamic> _$ProductCostToJson(ProductCost instance) =>
    <String, dynamic>{
      'average_cost': ?instance.averageCost,
      'currency': instance.currency,
      'items': instance.items,
      'quantity': instance.quantity,
      'total': instance.total,
      'value': instance.value,
    };
