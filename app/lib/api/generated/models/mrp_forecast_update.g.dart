// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'mrp_forecast_update.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

MrpForecastUpdate _$MrpForecastUpdateFromJson(Map<String, dynamic> json) =>
    MrpForecastUpdate(
      periodEnd: DateTime.parse(json['period_end'] as String),
      periodStart: DateTime.parse(json['period_start'] as String),
      quantity: json['quantity'] as String,
      notes: json['notes'] as String?,
    );

Map<String, dynamic> _$MrpForecastUpdateToJson(MrpForecastUpdate instance) =>
    <String, dynamic>{
      'notes': ?instance.notes,
      'period_end': instance.periodEnd.toIso8601String(),
      'period_start': instance.periodStart.toIso8601String(),
      'quantity': instance.quantity,
    };
