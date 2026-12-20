// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'gs1_data.dart';
import 'scan_match.dart';

part 'scan_result.g.dart';

@JsonSerializable()
class ScanResult {
  const ScanResult({
    required this.code,
    required this.matches,
    this.gs1,
    this.problem,
  });
  
  factory ScanResult.fromJson(Map<String, Object?> json) => _$ScanResultFromJson(json);
  
  /// The code that was looked up.
  final String code;

  /// The parts of a GS1 code, when the code is one.
  @JsonKey(includeIfNull: false)
  final Gs1Data? gs1;

  /// What the code is. Empty when nothing is known by it; more than one when it is ambiguous.
  /// (a lot number of two products, a code that is also a document number).
  final List<ScanMatch> matches;

  /// Why the code was not understood completely (a GS1 code with a wrong check digit, a GTIN.
  /// no product has), for the user.
  @JsonKey(includeIfNull: false)
  final String? problem;

  Map<String, Object?> toJson() => _$ScanResultToJson(this);
}
