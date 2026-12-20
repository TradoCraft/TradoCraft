// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'analytic_dimension_input.g.dart';

@JsonSerializable()
class AnalyticDimensionInput {
  const AnalyticDimensionInput({
    required this.code,
    required this.name,
    this.active,
  });
  
  factory AnalyticDimensionInput.fromJson(Map<String, Object?> json) => _$AnalyticDimensionInputFromJson(json);
  
  @JsonKey(includeIfNull: false)
  final bool? active;

  /// Ignored by `PUT`: the code is fixed.
  final String code;
  final String name;

  Map<String, Object?> toJson() => _$AnalyticDimensionInputToJson(this);
}
