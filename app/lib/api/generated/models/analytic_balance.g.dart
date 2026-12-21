// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'analytic_balance.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

AnalyticBalance _$AnalyticBalanceFromJson(Map<String, dynamic> json) =>
    AnalyticBalance(
      dimensionId: json['dimension_id'] as String,
      fiscalYearId: json['fiscal_year_id'] as String,
      fromDate: DateTime.parse(json['from_date'] as String),
      lines: (json['lines'] as List<dynamic>)
          .map((e) => AnalyticBalanceLine.fromJson(e as Map<String, dynamic>))
          .toList(),
      toDate: DateTime.parse(json['to_date'] as String),
    );

Map<String, dynamic> _$AnalyticBalanceToJson(AnalyticBalance instance) =>
    <String, dynamic>{
      'dimension_id': instance.dimensionId,
      'fiscal_year_id': instance.fiscalYearId,
      'from_date': instance.fromDate.toIso8601String(),
      'lines': instance.lines,
      'to_date': instance.toDate.toIso8601String(),
    };
