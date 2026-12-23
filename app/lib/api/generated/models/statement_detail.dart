// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'statement_line.dart';

part 'statement_detail.g.dart';

@JsonSerializable()
class StatementDetail {
  const StatementDetail({
    required this.account,
    required this.closingBalance,
    required this.currency,
    required this.fileName,
    required this.format,
    required this.id,
    required this.importedAt,
    required this.journalCode,
    required this.journalId,
    required this.lineCount,
    required this.openCount,
    required this.openingBalance,
    required this.reference,
    required this.statementDate,
    required this.lines,
  });
  
  factory StatementDetail.fromJson(Map<String, Object?> json) => _$StatementDetailFromJson(json);
  
  final String account;
  @JsonKey(name: 'closing_balance')
  final String closingBalance;
  final String currency;
  @JsonKey(name: 'file_name')
  final String fileName;

  /// camt053 | coda
  final String format;
  final String id;
  @JsonKey(name: 'imported_at')
  final DateTime importedAt;
  @JsonKey(name: 'journal_code')
  final String journalCode;
  @JsonKey(name: 'journal_id')
  final String journalId;
  @JsonKey(name: 'line_count')
  final int lineCount;

  /// Movements not booked yet.
  @JsonKey(name: 'open_count')
  final int openCount;
  @JsonKey(name: 'opening_balance')
  final String openingBalance;
  final String reference;
  @JsonKey(name: 'statement_date')
  final DateTime statementDate;
  final List<StatementLine> lines;

  Map<String, Object?> toJson() => _$StatementDetailToJson(this);
}
