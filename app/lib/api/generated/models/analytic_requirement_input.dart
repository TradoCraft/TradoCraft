// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'analytic_requirement_input.g.dart';

@JsonSerializable()
class AnalyticRequirementInput {
  const AnalyticRequirementInput({
    required this.dimensionId,
    this.accountId,
    this.accountKind,
  });
  
  factory AnalyticRequirementInput.fromJson(Map<String, Object?> json) => _$AnalyticRequirementInputFromJson(json);
  
  @JsonKey(includeIfNull: false,name: 'account_id')
  final String? accountId;

  /// Give the kind or the account, not both.
  @JsonKey(includeIfNull: false,name: 'account_kind')
  final String? accountKind;
  @JsonKey(name: 'dimension_id')
  final String dimensionId;

  Map<String, Object?> toJson() => _$AnalyticRequirementInputToJson(this);
}
