// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'vat_report.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

VatReport _$VatReportFromJson(Map<String, dynamic> json) => VatReport(
  currency: json['currency'] as String,
  fiscalYearId: json['fiscal_year_id'] as String,
  fromDate: DateTime.parse(json['from_date'] as String),
  grids: (json['grids'] as List<dynamic>)
      .map((e) => VatGrid.fromJson(e as Map<String, dynamic>))
      .toList(),
  toDate: DateTime.parse(json['to_date'] as String),
  untagged: (json['untagged'] as List<dynamic>)
      .map((e) => VatUntagged.fromJson(e as Map<String, dynamic>))
      .toList(),
);

Map<String, dynamic> _$VatReportToJson(VatReport instance) => <String, dynamic>{
  'currency': instance.currency,
  'fiscal_year_id': instance.fiscalYearId,
  'from_date': instance.fromDate.toIso8601String(),
  'grids': instance.grids,
  'to_date': instance.toDate.toIso8601String(),
  'untagged': instance.untagged,
};
