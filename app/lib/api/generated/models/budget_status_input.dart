// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'budget_status_input.g.dart';

@JsonSerializable()
class BudgetStatusInput {
  const BudgetStatusInput({
    this.version,
  });
  
  factory BudgetStatusInput.fromJson(Map<String, Object?> json) => _$BudgetStatusInputFromJson(json);
  
  /// The version that was read; a change of the lines moves it on as well.
  @JsonKey(includeIfNull: false)
  final int? version;

  Map<String, Object?> toJson() => _$BudgetStatusInputToJson(this);
}
