// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'analytic_dimension.g.dart';

@JsonSerializable()
class AnalyticDimension {
  const AnalyticDimension({
    required this.active,
    required this.code,
    required this.id,
    required this.name,
  });
  
  factory AnalyticDimension.fromJson(Map<String, Object?> json) => _$AnalyticDimensionFromJson(json);
  
  final bool active;

  /// Lower-case letters, digits and _, starting with a letter.
  final String code;
  final String id;
  final String name;

  Map<String, Object?> toJson() => _$AnalyticDimensionToJson(this);
}
