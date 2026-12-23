// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'statement_detail.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

StatementDetail _$StatementDetailFromJson(Map<String, dynamic> json) =>
    StatementDetail(
      account: json['account'] as String,
      closingBalance: json['closing_balance'] as String,
      currency: json['currency'] as String,
      fileName: json['file_name'] as String,
      format: json['format'] as String,
      id: json['id'] as String,
      importedAt: DateTime.parse(json['imported_at'] as String),
      journalCode: json['journal_code'] as String,
      journalId: json['journal_id'] as String,
      lineCount: (json['line_count'] as num).toInt(),
      openCount: (json['open_count'] as num).toInt(),
      openingBalance: json['opening_balance'] as String,
      reference: json['reference'] as String,
      statementDate: DateTime.parse(json['statement_date'] as String),
      lines: (json['lines'] as List<dynamic>)
          .map((e) => StatementLine.fromJson(e as Map<String, dynamic>))
          .toList(),
    );

Map<String, dynamic> _$StatementDetailToJson(StatementDetail instance) =>
    <String, dynamic>{
      'account': instance.account,
      'closing_balance': instance.closingBalance,
      'currency': instance.currency,
      'file_name': instance.fileName,
      'format': instance.format,
      'id': instance.id,
      'imported_at': instance.importedAt.toIso8601String(),
      'journal_code': instance.journalCode,
      'journal_id': instance.journalId,
      'line_count': instance.lineCount,
      'open_count': instance.openCount,
      'opening_balance': instance.openingBalance,
      'reference': instance.reference,
      'statement_date': instance.statementDate.toIso8601String(),
      'lines': instance.lines,
    };
