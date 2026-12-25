// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'statement_account.dart';

part 'financial_statement_line.g.dart';

@JsonSerializable()
class FinancialStatementLine {
  const FinancialStatementLine({
    required this.accounts,
    required this.amounts,
    required this.code,
    required this.label,
    required this.level,
    required this.lineType,
  });
  
  factory FinancialStatementLine.fromJson(Map<String, Object?> json) => _$FinancialStatementLineFromJson(json);
  
  /// The accounts of the line that have an amount.
  final List<StatementAccount> accounts;

  /// One per column; none for a heading.
  final List<String> amounts;
  final String code;
  final String label;
  final int level;

  /// heading | accounts | total | result_year | result_earlier | cash_opening | cash_closing | disposal_result | disposal_proceeds
  @JsonKey(name: 'line_type')
  final String lineType;

  Map<String, Object?> toJson() => _$FinancialStatementLineToJson(this);
}
