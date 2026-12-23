// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'revaluation_input.g.dart';

@JsonSerializable()
class RevaluationInput {
  const RevaluationInput({
    required this.day,
    required this.gain,
    required this.loss,
  });
  
  factory RevaluationInput.fromJson(Map<String, Object?> json) => _$RevaluationInputFromJson(json);
  
  final DateTime day;

  /// The gain and the loss of the preview that was seen: when they changed since, nothing is.
  /// booked (409).
  final String gain;
  final String loss;

  Map<String, Object?> toJson() => _$RevaluationInputToJson(this);
}
