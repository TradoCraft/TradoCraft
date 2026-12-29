// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'mrp_forecast_period.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

MrpForecastPeriod _$MrpForecastPeriodFromJson(Map<String, dynamic> json) =>
    MrpForecastPeriod(
      periodEnd: DateTime.parse(json['period_end'] as String),
      periodStart: DateTime.parse(json['period_start'] as String),
      quantity: json['quantity'] as String,
    );

Map<String, dynamic> _$MrpForecastPeriodToJson(MrpForecastPeriod instance) =>
    <String, dynamic>{
      'period_end': instance.periodEnd.toIso8601String(),
      'period_start': instance.periodStart.toIso8601String(),
      'quantity': instance.quantity,
    };
