// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'fiscal_year.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

FiscalYear _$FiscalYearFromJson(Map<String, dynamic> json) => FiscalYear(
  endDate: DateTime.parse(json['end_date'] as String),
  id: json['id'] as String,
  name: json['name'] as String,
  periods: (json['periods'] as List<dynamic>)
      .map((e) => FiscalPeriod.fromJson(e as Map<String, dynamic>))
      .toList(),
  startDate: DateTime.parse(json['start_date'] as String),
  closedAt: json['closed_at'] == null
      ? null
      : DateTime.parse(json['closed_at'] as String),
  closingEntryId: json['closing_entry_id'] as String?,
  closingEntryNumber: json['closing_entry_number'] as String?,
  result: json['result'] as String?,
);

Map<String, dynamic> _$FiscalYearToJson(FiscalYear instance) =>
    <String, dynamic>{
      'closed_at': ?instance.closedAt?.toIso8601String(),
      'closing_entry_id': ?instance.closingEntryId,
      'closing_entry_number': ?instance.closingEntryNumber,
      'end_date': instance.endDate.toIso8601String(),
      'id': instance.id,
      'name': instance.name,
      'periods': instance.periods,
      'result': ?instance.result,
      'start_date': instance.startDate.toIso8601String(),
    };
