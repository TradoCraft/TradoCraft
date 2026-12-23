// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'statement_summary.dart';

part 'import_result.g.dart';

@JsonSerializable()
class ImportResult {
  const ImportResult({
    required this.certain,
    required this.skipped,
    required this.statements,
    required this.warnings,
  });
  
  factory ImportResult.fromJson(Map<String, Object?> json) => _$ImportResultFromJson(json);
  
  /// Movements with a certain proposal, booked when the statement's proposals are confirmed.
  final int certain;

  /// References of statements the journal already had, left out.
  final List<String> skipped;

  /// The statements imported.
  final List<StatementSummary> statements;

  /// What deserves a look: a gap between statements.
  final List<String> warnings;

  Map<String, Object?> toJson() => _$ImportResultToJson(this);
}
