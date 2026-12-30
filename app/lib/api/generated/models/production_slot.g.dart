// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'production_slot.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

ProductionSlot _$ProductionSlotFromJson(Map<String, dynamic> json) =>
    ProductionSlot(
      conflicts: (json['conflicts'] as List<dynamic>)
          .map(
            (e) => ProductionMoveConflict.fromJson(e as Map<String, dynamic>),
          )
          .toList(),
      plannedEnd: DateTime.parse(json['planned_end'] as String),
      plannedStart: DateTime.parse(json['planned_start'] as String),
      workCentreCode: json['work_centre_code'] as String,
      workCentreId: json['work_centre_id'] as String,
      workCentreName: json['work_centre_name'] as String,
    );

Map<String, dynamic> _$ProductionSlotToJson(ProductionSlot instance) =>
    <String, dynamic>{
      'conflicts': instance.conflicts,
      'planned_end': instance.plannedEnd.toIso8601String(),
      'planned_start': instance.plannedStart.toIso8601String(),
      'work_centre_code': instance.workCentreCode,
      'work_centre_id': instance.workCentreId,
      'work_centre_name': instance.workCentreName,
    };
