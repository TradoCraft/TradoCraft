// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'warehouse_transfer_page.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

WarehouseTransferPage _$WarehouseTransferPageFromJson(
  Map<String, dynamic> json,
) => WarehouseTransferPage(
  items: (json['items'] as List<dynamic>)
      .map((e) => WarehouseTransfer.fromJson(e as Map<String, dynamic>))
      .toList(),
  total: (json['total'] as num).toInt(),
);

Map<String, dynamic> _$WarehouseTransferPageToJson(
  WarehouseTransferPage instance,
) => <String, dynamic>{'items': instance.items, 'total': instance.total};
