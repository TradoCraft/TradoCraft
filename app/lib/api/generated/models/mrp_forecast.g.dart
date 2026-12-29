// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'mrp_forecast.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

MrpForecast _$MrpForecastFromJson(Map<String, dynamic> json) => MrpForecast(
  id: json['id'] as String,
  notes: json['notes'] as String,
  periodEnd: DateTime.parse(json['period_end'] as String),
  periodStart: DateTime.parse(json['period_start'] as String),
  productCode: json['product_code'] as String,
  productId: json['product_id'] as String,
  productName: json['product_name'] as String,
  quantity: json['quantity'] as String,
  remaining: json['remaining'] as String,
  sold: json['sold'] as String,
);

Map<String, dynamic> _$MrpForecastToJson(MrpForecast instance) =>
    <String, dynamic>{
      'id': instance.id,
      'notes': instance.notes,
      'period_end': instance.periodEnd.toIso8601String(),
      'period_start': instance.periodStart.toIso8601String(),
      'product_code': instance.productCode,
      'product_id': instance.productId,
      'product_name': instance.productName,
      'quantity': instance.quantity,
      'remaining': instance.remaining,
      'sold': instance.sold,
    };
