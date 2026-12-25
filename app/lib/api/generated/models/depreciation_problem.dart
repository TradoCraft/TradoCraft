// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'depreciation_problem.g.dart';

/// An asset that a run could not depreciate.
@JsonSerializable()
class DepreciationProblem {
  const DepreciationProblem({
    required this.assetId,
    required this.message,
    required this.number,
  });
  
  factory DepreciationProblem.fromJson(Map<String, Object?> json) => _$DepreciationProblemFromJson(json);
  
  @JsonKey(name: 'asset_id')
  final String assetId;
  final String message;
  final String number;

  Map<String, Object?> toJson() => _$DepreciationProblemToJson(this);
}
