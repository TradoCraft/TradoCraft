// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'vat_report_line.g.dart';

@JsonSerializable()
class VatReportLine {
  const VatReportLine({
    required this.accountCode,
    required this.accountName,
    required this.credit,
    required this.debit,
    required this.entryDate,
    required this.entryId,
    required this.label,
    required this.lineId,
    required this.number,
    required this.reference,
    this.taxCode,
  });
  
  factory VatReportLine.fromJson(Map<String, Object?> json) => _$VatReportLineFromJson(json);
  
  @JsonKey(name: 'account_code')
  final String accountCode;
  @JsonKey(name: 'account_name')
  final String accountName;
  final String credit;
  final String debit;
  @JsonKey(name: 'entry_date')
  final DateTime entryDate;
  @JsonKey(name: 'entry_id')
  final String entryId;
  final String label;
  @JsonKey(name: 'line_id')
  final String lineId;
  final String number;
  final String reference;
  @JsonKey(includeIfNull: false,name: 'tax_code')
  final String? taxCode;

  Map<String, Object?> toJson() => _$VatReportLineToJson(this);
}
