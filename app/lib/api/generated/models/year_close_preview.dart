// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'year_close_issue.dart';
import 'year_close_line.dart';

part 'year_close_preview.g.dart';

@JsonSerializable()
class YearClosePreview {
  const YearClosePreview({
    required this.currency,
    required this.expenses,
    required this.fiscalYearId,
    required this.income,
    required this.lines,
    required this.problems,
    required this.result,
    required this.warnings,
    this.accountCode,
    this.accountId,
    this.accountName,
  });
  
  factory YearClosePreview.fromJson(Map<String, Object?> json) => _$YearClosePreviewFromJson(json);
  
  @JsonKey(includeIfNull: false,name: 'account_code')
  final String? accountCode;

  /// The equity account it goes to.
  @JsonKey(includeIfNull: false,name: 'account_id')
  final String? accountId;
  @JsonKey(includeIfNull: false,name: 'account_name')
  final String? accountName;
  final String currency;
  final String expenses;
  @JsonKey(name: 'fiscal_year_id')
  final String fiscalYearId;
  final String income;

  /// The accounts with a balance to move, by code.
  final List<YearCloseLine> lines;

  /// What keeps the year from being closed.
  final List<YearCloseIssue> problems;

  /// The profit (positive) or loss that goes to equity.
  final String result;

  /// What does not, but can no longer be booked in the year afterwards.
  final List<YearCloseIssue> warnings;

  Map<String, Object?> toJson() => _$YearClosePreviewToJson(this);
}
