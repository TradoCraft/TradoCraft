// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'warehouse_transfer_detail.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

WarehouseTransferDetail _$WarehouseTransferDetailFromJson(
  Map<String, dynamic> json,
) => WarehouseTransferDetail(
  lines: (json['lines'] as List<dynamic>)
      .map((e) => WarehouseTransferLine.fromJson(e as Map<String, dynamic>))
      .toList(),
  transfer: WarehouseTransfer.fromJson(
    json['transfer'] as Map<String, dynamic>,
  ),
);

Map<String, dynamic> _$WarehouseTransferDetailToJson(
  WarehouseTransferDetail instance,
) => <String, dynamic>{'lines': instance.lines, 'transfer': instance.transfer};
