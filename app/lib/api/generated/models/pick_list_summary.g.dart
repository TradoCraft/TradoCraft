// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'pick_list_summary.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

PickListSummary _$PickListSummaryFromJson(Map<String, dynamic> json) =>
    PickListSummary(
      createdAt: DateTime.parse(json['created_at'] as String),
      id: json['id'] as String,
      lineCount: (json['line_count'] as num).toInt(),
      noteCount: (json['note_count'] as num).toInt(),
      notes: json['notes'] as String,
      number: json['number'] as String,
      openCount: (json['open_count'] as num).toInt(),
      status: json['status'] as String,
      warehouseCode: json['warehouse_code'] as String,
      warehouseId: json['warehouse_id'] as String,
      zone: json['zone'] as String,
      assignedTo: json['assigned_to'] as String?,
      assignedToName: json['assigned_to_name'] as String?,
      closedAt: json['closed_at'] == null
          ? null
          : DateTime.parse(json['closed_at'] as String),
      waveNumber: json['wave_number'] as String?,
    );

Map<String, dynamic> _$PickListSummaryToJson(PickListSummary instance) =>
    <String, dynamic>{
      'assigned_to': ?instance.assignedTo,
      'assigned_to_name': ?instance.assignedToName,
      'closed_at': ?instance.closedAt?.toIso8601String(),
      'created_at': instance.createdAt.toIso8601String(),
      'id': instance.id,
      'line_count': instance.lineCount,
      'note_count': instance.noteCount,
      'notes': instance.notes,
      'number': instance.number,
      'open_count': instance.openCount,
      'status': instance.status,
      'warehouse_code': instance.warehouseCode,
      'warehouse_id': instance.warehouseId,
      'wave_number': ?instance.waveNumber,
      'zone': instance.zone,
    };
