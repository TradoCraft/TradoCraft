// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'vat_report_line.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

VatReportLine _$VatReportLineFromJson(Map<String, dynamic> json) =>
    VatReportLine(
      accountCode: json['account_code'] as String,
      accountName: json['account_name'] as String,
      credit: json['credit'] as String,
      debit: json['debit'] as String,
      entryDate: DateTime.parse(json['entry_date'] as String),
      entryId: json['entry_id'] as String,
      label: json['label'] as String,
      lineId: json['line_id'] as String,
      number: json['number'] as String,
      reference: json['reference'] as String,
      taxCode: json['tax_code'] as String?,
    );

Map<String, dynamic> _$VatReportLineToJson(VatReportLine instance) =>
    <String, dynamic>{
      'account_code': instance.accountCode,
      'account_name': instance.accountName,
      'credit': instance.credit,
      'debit': instance.debit,
      'entry_date': instance.entryDate.toIso8601String(),
      'entry_id': instance.entryId,
      'label': instance.label,
      'line_id': instance.lineId,
      'number': instance.number,
      'reference': instance.reference,
      'tax_code': ?instance.taxCode,
    };
