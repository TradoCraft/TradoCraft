// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'accuracy_figures.g.dart';

/// Counted lines (a product, location and lot) and how many of them were right.
@JsonSerializable()
class AccuracyFigures {
  const AccuracyFigures({
    required this.correct,
    required this.counted,
    required this.recounted,
    this.shortage,
    this.surplus,
  });
  
  factory AccuracyFigures.fromJson(Map<String, Object?> json) => _$AccuracyFiguresFromJson(json);
  
  /// Exactly what the system had.
  final int correct;
  final int counted;

  /// Counted a second time because the difference was too large.
  final int recounted;

  /// Value of what was missing. Only with `inventory.cost`.
  @JsonKey(includeIfNull: false)
  final String? shortage;

  /// Value of what was found more than the system had. Only with `inventory.cost`.
  @JsonKey(includeIfNull: false)
  final String? surplus;

  Map<String, Object?> toJson() => _$AccuracyFiguresToJson(this);
}
