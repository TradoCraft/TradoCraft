// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'due_depreciation.dart';

part 'depreciation_preview.g.dart';

@JsonSerializable()
class DepreciationPreview {
  const DepreciationPreview({
    required this.amount,
    required this.automatic,
    required this.automaticProblem,
    required this.due,
    required this.through,
  });
  
  factory DepreciationPreview.fromJson(Map<String, Object?> json) => _$DepreciationPreviewFromJson(json);
  
  final String amount;

  /// Whether the worker posts each month when it has ended.
  final bool automatic;

  /// What the last automatic run could not do; empty when it did everything.
  @JsonKey(name: 'automatic_problem')
  final String automaticProblem;
  final List<DueDepreciation> due;
  final DateTime through;

  Map<String, Object?> toJson() => _$DepreciationPreviewToJson(this);
}
