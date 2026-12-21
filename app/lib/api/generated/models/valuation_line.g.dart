// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'valuation_line.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

ValuationLine _$ValuationLineFromJson(Map<String, dynamic> json) =>
    ValuationLine(
      productCode: json['product_code'] as String,
      productId: json['product_id'] as String,
      productName: json['product_name'] as String,
      quantity: json['quantity'] as String,
      unit: json['unit'] as String,
      value: json['value'] as String,
      averageCost: json['average_cost'] as String?,
    );

Map<String, dynamic> _$ValuationLineToJson(ValuationLine instance) =>
    <String, dynamic>{
      'average_cost': ?instance.averageCost,
      'product_code': instance.productCode,
      'product_id': instance.productId,
      'product_name': instance.productName,
      'quantity': instance.quantity,
      'unit': instance.unit,
      'value': instance.value,
    };
