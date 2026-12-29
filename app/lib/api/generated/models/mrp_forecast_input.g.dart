// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'mrp_forecast_input.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

MrpForecastInput _$MrpForecastInputFromJson(Map<String, dynamic> json) =>
    MrpForecastInput(
      periods: (json['periods'] as List<dynamic>)
          .map((e) => MrpForecastPeriod.fromJson(e as Map<String, dynamic>))
          .toList(),
      productId: json['product_id'] as String,
      notes: json['notes'] as String?,
    );

Map<String, dynamic> _$MrpForecastInputToJson(MrpForecastInput instance) =>
    <String, dynamic>{
      'notes': ?instance.notes,
      'periods': instance.periods,
      'product_id': instance.productId,
    };
