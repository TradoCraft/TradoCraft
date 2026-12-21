// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'analytic_requirement.g.dart';

@JsonSerializable()
class AnalyticRequirement {
  const AnalyticRequirement({
    required this.dimensionCode,
    required this.dimensionId,
    required this.id,
    this.accountCode,
    this.accountId,
    this.accountKind,
  });
  
  factory AnalyticRequirement.fromJson(Map<String, Object?> json) => _$AnalyticRequirementFromJson(json);
  
  @JsonKey(includeIfNull: false,name: 'account_code')
  final String? accountCode;

  /// ...or only this account.
  @JsonKey(includeIfNull: false,name: 'account_id')
  final String? accountId;

  /// Every account of this kind needs the dimension...
  @JsonKey(includeIfNull: false,name: 'account_kind')
  final String? accountKind;
  @JsonKey(name: 'dimension_code')
  final String dimensionCode;
  @JsonKey(name: 'dimension_id')
  final String dimensionId;
  final String id;

  Map<String, Object?> toJson() => _$AnalyticRequirementToJson(this);
}
