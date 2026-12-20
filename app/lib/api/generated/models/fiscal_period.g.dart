// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'fiscal_period.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

FiscalPeriod _$FiscalPeriodFromJson(Map<String, dynamic> json) => FiscalPeriod(
  endDate: DateTime.parse(json['end_date'] as String),
  fiscalYearId: json['fiscal_year_id'] as String,
  id: json['id'] as String,
  number: (json['number'] as num).toInt(),
  startDate: DateTime.parse(json['start_date'] as String),
  status: json['status'] as String,
);

Map<String, dynamic> _$FiscalPeriodToJson(FiscalPeriod instance) =>
    <String, dynamic>{
      'end_date': instance.endDate.toIso8601String(),
      'fiscal_year_id': instance.fiscalYearId,
      'id': instance.id,
      'number': instance.number,
      'start_date': instance.startDate.toIso8601String(),
      'status': instance.status,
    };
