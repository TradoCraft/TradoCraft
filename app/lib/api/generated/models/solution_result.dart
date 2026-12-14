// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'issue.dart';
import 'line.dart';

part 'solution_result.g.dart';

/// One alternative solution, evaluated with the same inputs (ADR 0111).
@JsonSerializable()
class SolutionResult {
  const SolutionResult({
    required this.applicable,
    required this.errors,
    required this.id,
    required this.issues,
    required this.label,
    required this.lines,
    required this.recommended,
    required this.selected,
    this.score,
  });
  
  factory SolutionResult.fromJson(Map<String, Object?> json) => _$SolutionResultFromJson(json);
  
  /// Its `when` holds (or it has none).
  final bool applicable;

  /// Issues of severity error in this solution.
  final int errors;
  final String id;
  final List<Issue> issues;
  final String label;
  final List<Line> lines;

  /// The best applicable solution: without errors before with, then by score, then by order.
  final bool recommended;
  @JsonKey(includeIfNull: false)
  final String? score;

  /// The one the evaluation's values, lines and issues are of.
  final bool selected;

  Map<String, Object?> toJson() => _$SolutionResultToJson(this);
}
