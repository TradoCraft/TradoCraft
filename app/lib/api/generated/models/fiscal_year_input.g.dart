// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'fiscal_year_input.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

FiscalYearInput _$FiscalYearInputFromJson(Map<String, dynamic> json) =>
    FiscalYearInput(
      startDate: DateTime.parse(json['start_date'] as String),
      endDate: json['end_date'] == null
          ? null
          : DateTime.parse(json['end_date'] as String),
      name: json['name'] as String?,
    );

Map<String, dynamic> _$FiscalYearInputToJson(FiscalYearInput instance) =>
    <String, dynamic>{
      'end_date': ?instance.endDate?.toIso8601String(),
      'name': ?instance.name,
      'start_date': instance.startDate.toIso8601String(),
    };
