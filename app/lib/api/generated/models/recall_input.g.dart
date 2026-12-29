// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'recall_input.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

RecallInput _$RecallInputFromJson(Map<String, dynamic> json) => RecallInput(
  reason: json['reason'] as String,
  lotId: json['lot_id'] as String?,
  serialUnitId: json['serial_unit_id'] as String?,
);

Map<String, dynamic> _$RecallInputToJson(RecallInput instance) =>
    <String, dynamic>{
      'lot_id': ?instance.lotId,
      'reason': instance.reason,
      'serial_unit_id': ?instance.serialUnitId,
    };
