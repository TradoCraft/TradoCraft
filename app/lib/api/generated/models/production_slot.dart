// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'production_move_conflict.dart';

part 'production_slot.g.dart';

/// The first free days for an operation on one work centre.
@JsonSerializable()
class ProductionSlot {
  const ProductionSlot({
    required this.conflicts,
    required this.plannedEnd,
    required this.plannedStart,
    required this.workCentreCode,
    required this.workCentreId,
    required this.workCentreName,
  });
  
  factory ProductionSlot.fromJson(Map<String, Object?> json) => _$ProductionSlotFromJson(json);
  
  /// What a move to these days would warn about. Never an error: such days are not proposed.
  final List<ProductionMoveConflict> conflicts;
  @JsonKey(name: 'planned_end')
  final DateTime plannedEnd;
  @JsonKey(name: 'planned_start')
  final DateTime plannedStart;
  @JsonKey(name: 'work_centre_code')
  final String workCentreCode;
  @JsonKey(name: 'work_centre_id')
  final String workCentreId;
  @JsonKey(name: 'work_centre_name')
  final String workCentreName;

  Map<String, Object?> toJson() => _$ProductionSlotToJson(this);
}
