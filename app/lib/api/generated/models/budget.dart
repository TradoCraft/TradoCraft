// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'budget.g.dart';

@JsonSerializable()
class Budget {
  const Budget({
    required this.expense,
    required this.fiscalYearId,
    required this.fiscalYearName,
    required this.id,
    required this.income,
    required this.name,
    required this.notes,
    required this.status,
    required this.updatedAt,
    required this.version,
    this.approvedAt,
  });
  
  factory Budget.fromJson(Map<String, Object?> json) => _$BudgetFromJson(json);
  
  @JsonKey(includeIfNull: false,name: 'approved_at')
  final DateTime? approvedAt;

  /// The planned costs of the whole year.
  final String expense;
  @JsonKey(name: 'fiscal_year_id')
  final String fiscalYearId;
  @JsonKey(name: 'fiscal_year_name')
  final String fiscalYearName;
  final String id;

  /// The planned revenue of the whole year.
  final String income;
  final String name;
  final String notes;

  /// draft | approved
  final String status;
  @JsonKey(name: 'updated_at')
  final DateTime updatedAt;
  final int version;

  Map<String, Object?> toJson() => _$BudgetToJson(this);
}
