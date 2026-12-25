// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'depreciation_problem.dart';

part 'depreciation_run.g.dart';

@JsonSerializable()
class DepreciationRun {
  const DepreciationRun({
    required this.amount,
    required this.more,
    required this.posted,
    required this.problems,
  });
  
  factory DepreciationRun.fromJson(Map<String, Object?> json) => _$DepreciationRunFromJson(json);
  
  final String amount;

  /// Whether it stopped before the end; the same request goes on with the rest.
  final bool more;

  /// Entries posted, one per asset and month.
  final int posted;
  final List<DepreciationProblem> problems;

  Map<String, Object?> toJson() => _$DepreciationRunToJson(this);
}
