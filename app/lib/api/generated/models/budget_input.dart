// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'budget_input.g.dart';

@JsonSerializable()
class BudgetInput {
  const BudgetInput({
    required this.name,
    this.notes,
    this.version,
  });
  
  factory BudgetInput.fromJson(Map<String, Object?> json) => _$BudgetInputFromJson(json);
  
  final String name;
  @JsonKey(includeIfNull: false)
  final String? notes;

  /// The version that was read.
  @JsonKey(includeIfNull: false)
  final int? version;

  Map<String, Object?> toJson() => _$BudgetInputToJson(this);
}
