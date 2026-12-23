// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'statement_column.g.dart';

@JsonSerializable()
class StatementColumn {
  const StatementColumn({
    required this.columnType,
    required this.fromDate,
    required this.toDate,
    this.analyticAccountId,
    this.analyticName,
  });
  
  factory StatementColumn.fromJson(Map<String, Object?> json) => _$StatementColumnFromJson(json);
  
  /// The analytic account of the column.
  @JsonKey(includeIfNull: false,name: 'analytic_account_id')
  final String? analyticAccountId;
  @JsonKey(includeIfNull: false,name: 'analytic_name')
  final String? analyticName;

  /// period | total (of the columns before it) | analytic | without_analytic
  @JsonKey(name: 'column_type')
  final String columnType;

  /// The first day; a balance sheet counts everything up to `to_date`.
  @JsonKey(name: 'from_date')
  final DateTime fromDate;
  @JsonKey(name: 'to_date')
  final DateTime toDate;

  Map<String, Object?> toJson() => _$StatementColumnToJson(this);
}
