// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'confirm_result.g.dart';

@JsonSerializable()
class ConfirmResult {
  const ConfirmResult({
    required this.booked,
    required this.warnings,
  });
  
  factory ConfirmResult.fromJson(Map<String, Object?> json) => _$ConfirmResultFromJson(json);
  
  /// Movements booked.
  final int booked;

  /// Movements whose booking failed (a closed period, for one).
  final List<String> warnings;

  Map<String, Object?> toJson() => _$ConfirmResultToJson(this);
}
