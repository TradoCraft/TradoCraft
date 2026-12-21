// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'line_analytic.g.dart';

@JsonSerializable()
class LineAnalytic {
  const LineAnalytic({
    required this.analyticAccountId,
    required this.analyticCode,
    required this.analyticName,
    required this.dimensionCode,
    required this.dimensionId,
  });
  
  factory LineAnalytic.fromJson(Map<String, Object?> json) => _$LineAnalyticFromJson(json);
  
  @JsonKey(name: 'analytic_account_id')
  final String analyticAccountId;
  @JsonKey(name: 'analytic_code')
  final String analyticCode;
  @JsonKey(name: 'analytic_name')
  final String analyticName;
  @JsonKey(name: 'dimension_code')
  final String dimensionCode;
  @JsonKey(name: 'dimension_id')
  final String dimensionId;

  Map<String, Object?> toJson() => _$LineAnalyticToJson(this);
}
