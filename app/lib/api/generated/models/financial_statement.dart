// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'financial_statement_line.dart';
import 'statement_account.dart';
import 'statement_column.dart';

part 'financial_statement.g.dart';

@JsonSerializable()
class FinancialStatement {
  const FinancialStatement({
    required this.columns,
    required this.currency,
    required this.fiscalYearId,
    required this.kind,
    required this.language,
    required this.layoutName,
    required this.lines,
    required this.result,
    required this.unassigned,
    this.layoutId,
  });
  
  factory FinancialStatement.fromJson(Map<String, Object?> json) => _$FinancialStatementFromJson(json);
  
  final List<StatementColumn> columns;
  final String currency;
  @JsonKey(name: 'fiscal_year_id')
  final String fiscalYearId;
  final String kind;
  final String language;
  @JsonKey(includeIfNull: false,name: 'layout_id')
  final String? layoutId;
  @JsonKey(name: 'layout_name')
  final String layoutName;
  final List<FinancialStatementLine> lines;

  /// The profit (or loss, negative) per column as the ledger has it, whatever the layout: of.
  /// the periods for a profit and loss account or a cash flow statement, of the fiscal year so.
  /// far for a balance sheet.
  final List<String> result;

  /// Accounts with an amount that no line of the layout takes: the totals miss them. The.
  /// amounts are debit minus credit.
  final List<StatementAccount> unassigned;

  Map<String, Object?> toJson() => _$FinancialStatementToJson(this);
}
