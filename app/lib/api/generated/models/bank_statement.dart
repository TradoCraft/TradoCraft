// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'bank_statement.g.dart';

@JsonSerializable()
class BankStatement {
  const BankStatement({
    required this.accountName,
    required this.bankAccountId,
    required this.closingBalance,
    required this.currency,
    required this.duplicateLines,
    required this.fileName,
    required this.format,
    required this.gap,
    required this.iban,
    required this.id,
    required this.importedAt,
    required this.lines,
    required this.number,
    required this.openLines,
    required this.openingBalance,
    required this.statementDate,
  });
  
  factory BankStatement.fromJson(Map<String, Object?> json) => _$BankStatementFromJson(json);
  
  @JsonKey(name: 'account_name')
  final String accountName;
  @JsonKey(name: 'bank_account_id')
  final String bankAccountId;
  @JsonKey(name: 'closing_balance')
  final String closingBalance;
  final String currency;

  /// The movements that are on a statement imported before too.
  @JsonKey(name: 'duplicate_lines')
  final int duplicateLines;
  @JsonKey(name: 'file_name')
  final String fileName;

  /// coda | camt053
  final String format;

  /// The opening balance is not the closing balance of the statement before it: one is missing.
  final bool gap;
  final String iban;
  final String id;
  @JsonKey(name: 'imported_at')
  final DateTime importedAt;
  final int lines;

  /// The bank's own number.
  final String number;

  /// The movements nobody said yet what they are.
  @JsonKey(name: 'open_lines')
  final int openLines;
  @JsonKey(name: 'opening_balance')
  final String openingBalance;
  @JsonKey(name: 'statement_date')
  final DateTime statementDate;

  Map<String, Object?> toJson() => _$BankStatementToJson(this);
}
