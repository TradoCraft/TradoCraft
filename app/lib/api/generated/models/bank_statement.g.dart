// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'bank_statement.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

BankStatement _$BankStatementFromJson(Map<String, dynamic> json) =>
    BankStatement(
      accountName: json['account_name'] as String,
      bankAccountId: json['bank_account_id'] as String,
      closingBalance: json['closing_balance'] as String,
      currency: json['currency'] as String,
      duplicateLines: (json['duplicate_lines'] as num).toInt(),
      fileName: json['file_name'] as String,
      format: json['format'] as String,
      gap: json['gap'] as bool,
      iban: json['iban'] as String,
      id: json['id'] as String,
      importedAt: DateTime.parse(json['imported_at'] as String),
      lines: (json['lines'] as num).toInt(),
      number: json['number'] as String,
      openLines: (json['open_lines'] as num).toInt(),
      openingBalance: json['opening_balance'] as String,
      statementDate: DateTime.parse(json['statement_date'] as String),
    );

Map<String, dynamic> _$BankStatementToJson(BankStatement instance) =>
    <String, dynamic>{
      'account_name': instance.accountName,
      'bank_account_id': instance.bankAccountId,
      'closing_balance': instance.closingBalance,
      'currency': instance.currency,
      'duplicate_lines': instance.duplicateLines,
      'file_name': instance.fileName,
      'format': instance.format,
      'gap': instance.gap,
      'iban': instance.iban,
      'id': instance.id,
      'imported_at': instance.importedAt.toIso8601String(),
      'lines': instance.lines,
      'number': instance.number,
      'open_lines': instance.openLines,
      'opening_balance': instance.openingBalance,
      'statement_date': instance.statementDate.toIso8601String(),
    };
