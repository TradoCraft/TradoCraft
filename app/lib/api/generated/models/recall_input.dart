// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'recall_input.g.dart';

@JsonSerializable()
class RecallInput {
  const RecallInput({
    required this.reason,
    this.lotId,
    this.serialUnitId,
  });
  
  factory RecallInput.fromJson(Map<String, Object?> json) => _$RecallInputFromJson(json);
  
  /// The lot, or else the serial unit.
  @JsonKey(includeIfNull: false,name: 'lot_id')
  final String? lotId;
  final String reason;
  @JsonKey(includeIfNull: false,name: 'serial_unit_id')
  final String? serialUnitId;

  Map<String, Object?> toJson() => _$RecallInputToJson(this);
}
