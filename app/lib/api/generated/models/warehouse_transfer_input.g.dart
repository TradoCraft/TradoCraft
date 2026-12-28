// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'warehouse_transfer_input.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

WarehouseTransferInput _$WarehouseTransferInputFromJson(
  Map<String, dynamic> json,
) => WarehouseTransferInput(
  fromWarehouseId: json['from_warehouse_id'] as String,
  lines: (json['lines'] as List<dynamic>)
      .map(
        (e) => WarehouseTransferLineInput.fromJson(e as Map<String, dynamic>),
      )
      .toList(),
  toWarehouseId: json['to_warehouse_id'] as String,
  expectedOn: json['expected_on'] == null
      ? null
      : DateTime.parse(json['expected_on'] as String),
  note: json['note'] as String?,
);

Map<String, dynamic> _$WarehouseTransferInputToJson(
  WarehouseTransferInput instance,
) => <String, dynamic>{
  'expected_on': ?instance.expectedOn?.toIso8601String(),
  'from_warehouse_id': instance.fromWarehouseId,
  'lines': instance.lines,
  'note': ?instance.note,
  'to_warehouse_id': instance.toWarehouseId,
};
