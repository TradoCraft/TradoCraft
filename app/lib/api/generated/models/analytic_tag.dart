// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'analytic_tag.g.dart';

/// An analytic account on a document.
@JsonSerializable()
class AnalyticTag {
  const AnalyticTag({
    required this.analyticAccountId,
    required this.code,
    required this.dimensionId,
    required this.dimensionName,
    required this.name,
  });
  
  factory AnalyticTag.fromJson(Map<String, Object?> json) => _$AnalyticTagFromJson(json);
  
  @JsonKey(name: 'analytic_account_id')
  final String analyticAccountId;
  final String code;
  @JsonKey(name: 'dimension_id')
  final String dimensionId;
  @JsonKey(name: 'dimension_name')
  final String dimensionName;
  final String name;

  Map<String, Object?> toJson() => _$AnalyticTagToJson(this);
}
