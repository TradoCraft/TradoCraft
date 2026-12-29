// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'recall.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

Recall _$RecallFromJson(Map<String, dynamic> json) => Recall(
  createdAt: DateTime.parse(json['created_at'] as String),
  createdByName: json['created_by_name'] as String,
  customerCount: (json['customer_count'] as num).toInt(),
  handledCount: (json['handled_count'] as num).toInt(),
  id: json['id'] as String,
  itemNumber: json['item_number'] as String,
  itemStatus: json['item_status'] as String,
  number: json['number'] as String,
  productCode: json['product_code'] as String,
  productId: json['product_id'] as String,
  productName: json['product_name'] as String,
  reason: json['reason'] as String,
  status: json['status'] as String,
  closedAt: json['closed_at'] == null
      ? null
      : DateTime.parse(json['closed_at'] as String),
  closedByName: json['closed_by_name'] as String?,
  lotId: json['lot_id'] as String?,
  serialUnitId: json['serial_unit_id'] as String?,
);

Map<String, dynamic> _$RecallToJson(Recall instance) => <String, dynamic>{
  'closed_at': ?instance.closedAt?.toIso8601String(),
  'closed_by_name': ?instance.closedByName,
  'created_at': instance.createdAt.toIso8601String(),
  'created_by_name': instance.createdByName,
  'customer_count': instance.customerCount,
  'handled_count': instance.handledCount,
  'id': instance.id,
  'item_number': instance.itemNumber,
  'item_status': instance.itemStatus,
  'lot_id': ?instance.lotId,
  'number': instance.number,
  'product_code': instance.productCode,
  'product_id': instance.productId,
  'product_name': instance.productName,
  'reason': instance.reason,
  'serial_unit_id': ?instance.serialUnitId,
  'status': instance.status,
};
