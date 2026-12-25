// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'asset_analytic.g.dart';

@JsonSerializable()
class AssetAnalytic {
  const AssetAnalytic({
    required this.analyticAccountId,
    required this.code,
    required this.dimensionId,
    required this.name,
  });
  
  factory AssetAnalytic.fromJson(Map<String, Object?> json) => _$AssetAnalyticFromJson(json);
  
  @JsonKey(name: 'analytic_account_id')
  final String analyticAccountId;
  final String code;
  @JsonKey(name: 'dimension_id')
  final String dimensionId;
  final String name;

  Map<String, Object?> toJson() => _$AssetAnalyticToJson(this);
}
