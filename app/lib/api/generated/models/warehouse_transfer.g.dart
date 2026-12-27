// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'warehouse_transfer.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

WarehouseTransfer _$WarehouseTransferFromJson(Map<String, dynamic> json) =>
    WarehouseTransfer(
      createdAt: DateTime.parse(json['created_at'] as String),
      createdByName: json['created_by_name'] as String,
      fromWarehouseCode: json['from_warehouse_code'] as String,
      fromWarehouseId: json['from_warehouse_id'] as String,
      fromWarehouseName: json['from_warehouse_name'] as String,
      id: json['id'] as String,
      lineCount: (json['line_count'] as num).toInt(),
      note: json['note'] as String,
      number: json['number'] as String,
      openLineCount: (json['open_line_count'] as num).toInt(),
      status: json['status'] as String,
      toWarehouseCode: json['to_warehouse_code'] as String,
      toWarehouseId: json['to_warehouse_id'] as String,
      toWarehouseName: json['to_warehouse_name'] as String,
      version: (json['version'] as num).toInt(),
      closedAt: json['closed_at'] == null
          ? null
          : DateTime.parse(json['closed_at'] as String),
      expectedOn: json['expected_on'] == null
          ? null
          : DateTime.parse(json['expected_on'] as String),
      sentAt: json['sent_at'] == null
          ? null
          : DateTime.parse(json['sent_at'] as String),
      sentByName: json['sent_by_name'] as String?,
    );

Map<String, dynamic> _$WarehouseTransferToJson(WarehouseTransfer instance) =>
    <String, dynamic>{
      'closed_at': ?instance.closedAt?.toIso8601String(),
      'created_at': instance.createdAt.toIso8601String(),
      'created_by_name': instance.createdByName,
      'expected_on': ?instance.expectedOn?.toIso8601String(),
      'from_warehouse_code': instance.fromWarehouseCode,
      'from_warehouse_id': instance.fromWarehouseId,
      'from_warehouse_name': instance.fromWarehouseName,
      'id': instance.id,
      'line_count': instance.lineCount,
      'note': instance.note,
      'number': instance.number,
      'open_line_count': instance.openLineCount,
      'sent_at': ?instance.sentAt?.toIso8601String(),
      'sent_by_name': ?instance.sentByName,
      'status': instance.status,
      'to_warehouse_code': instance.toWarehouseCode,
      'to_warehouse_id': instance.toWarehouseId,
      'to_warehouse_name': instance.toWarehouseName,
      'version': instance.version,
    };
