// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'new_budget_input.g.dart';

@JsonSerializable()
class NewBudgetInput {
  const NewBudgetInput({
    required this.fiscalYearId,
    required this.name,
    this.copyFromId,
    this.notes,
    this.percentage,
  });
  
  factory NewBudgetInput.fromJson(Map<String, Object?> json) => _$NewBudgetInputFromJson(json);
  
  /// Starts with the lines of this budget, also one of another year.
  @JsonKey(includeIfNull: false,name: 'copy_from_id')
  final String? copyFromId;
  @JsonKey(name: 'fiscal_year_id')
  final String fiscalYearId;
  final String name;
  @JsonKey(includeIfNull: false)
  final String? notes;

  /// Raises (or lowers, negative) the copied amounts by this percentage.
  @JsonKey(includeIfNull: false)
  final String? percentage;

  Map<String, Object?> toJson() => _$NewBudgetInputToJson(this);
}
