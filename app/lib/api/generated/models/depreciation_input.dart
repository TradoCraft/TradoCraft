// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'depreciation_input.g.dart';

@JsonSerializable()
class DepreciationInput {
  const DepreciationInput({
    required this.through,
  });
  
  factory DepreciationInput.fromJson(Map<String, Object?> json) => _$DepreciationInputFromJson(json);
  
  /// Months that end on or before this day, at most the end of the current month.
  final DateTime through;

  Map<String, Object?> toJson() => _$DepreciationInputToJson(this);
}
