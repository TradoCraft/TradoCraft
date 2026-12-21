// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'analytic_account_input.g.dart';

@JsonSerializable()
class AnalyticAccountInput {
  const AnalyticAccountInput({
    required this.code,
    required this.dimensionId,
    required this.name,
    this.active,
  });
  
  factory AnalyticAccountInput.fromJson(Map<String, Object?> json) => _$AnalyticAccountInputFromJson(json);
  
  @JsonKey(includeIfNull: false)
  final bool? active;
  final String code;

  /// Ignored by `PUT`: an analytic account stays in its dimension.
  @JsonKey(name: 'dimension_id')
  final String dimensionId;
  final String name;

  Map<String, Object?> toJson() => _$AnalyticAccountInputToJson(this);
}
