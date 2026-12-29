// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'serial_count.dart';
import 'serial_count_unit.dart';

part 'serial_count_detail.g.dart';

@JsonSerializable()
class SerialCountDetail {
  const SerialCountDetail({
    required this.blind,
    required this.count,
    required this.units,
  });
  
  factory SerialCountDetail.fromJson(Map<String, Object?> json) => _$SerialCountDetailFromJson(json);
  
  /// What is expected is left out of this answer.
  final bool blind;
  final SerialCount count;

  /// Units that were not scanned are left out while the count is open, unless the reader has.
  /// `inventory.admin`.
  final List<SerialCountUnit> units;

  Map<String, Object?> toJson() => _$SerialCountDetailToJson(this);
}
