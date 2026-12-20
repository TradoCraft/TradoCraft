// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'analytic_account.g.dart';

@JsonSerializable()
class AnalyticAccount {
  const AnalyticAccount({
    required this.active,
    required this.code,
    required this.dimensionCode,
    required this.dimensionId,
    required this.id,
    required this.name,
  });
  
  factory AnalyticAccount.fromJson(Map<String, Object?> json) => _$AnalyticAccountFromJson(json);
  
  final bool active;
  final String code;
  @JsonKey(name: 'dimension_code')
  final String dimensionCode;
  @JsonKey(name: 'dimension_id')
  final String dimensionId;
  final String id;
  final String name;

  Map<String, Object?> toJson() => _$AnalyticAccountToJson(this);
}
