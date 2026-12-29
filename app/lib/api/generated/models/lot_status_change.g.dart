// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'lot_status_change.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

LotStatusChange _$LotStatusChangeFromJson(Map<String, dynamic> json) =>
    LotStatusChange(
      changedAt: DateTime.parse(json['changed_at'] as String),
      changedByName: json['changed_by_name'] as String,
      id: json['id'] as String,
      reason: json['reason'] as String,
      toStatus: json['to_status'] as String,
      fromStatus: json['from_status'] as String?,
    );

Map<String, dynamic> _$LotStatusChangeToJson(LotStatusChange instance) =>
    <String, dynamic>{
      'changed_at': instance.changedAt.toIso8601String(),
      'changed_by_name': instance.changedByName,
      'from_status': ?instance.fromStatus,
      'id': instance.id,
      'reason': instance.reason,
      'to_status': instance.toStatus,
    };
