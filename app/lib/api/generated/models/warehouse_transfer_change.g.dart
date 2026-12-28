// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'warehouse_transfer_change.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

WarehouseTransferChange _$WarehouseTransferChangeFromJson(
  Map<String, dynamic> json,
) => WarehouseTransferChange(
  fromWarehouseId: json['from_warehouse_id'] as String,
  lines: (json['lines'] as List<dynamic>)
      .map(
        (e) => WarehouseTransferLineInput.fromJson(e as Map<String, dynamic>),
      )
      .toList(),
  toWarehouseId: json['to_warehouse_id'] as String,
  version: (json['version'] as num).toInt(),
  expectedOn: json['expected_on'] == null
      ? null
      : DateTime.parse(json['expected_on'] as String),
  note: json['note'] as String?,
);

Map<String, dynamic> _$WarehouseTransferChangeToJson(
  WarehouseTransferChange instance,
) => <String, dynamic>{
  'expected_on': ?instance.expectedOn?.toIso8601String(),
  'from_warehouse_id': instance.fromWarehouseId,
  'lines': instance.lines,
  'note': ?instance.note,
  'to_warehouse_id': instance.toWarehouseId,
  'version': instance.version,
};
