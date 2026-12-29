// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'stock_trace_link.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

StockTraceLink _$StockTraceLinkFromJson(Map<String, dynamic> json) =>
    StockTraceLink(
      at: DateTime.parse(json['at'] as String),
      itemId: json['item_id'] as String,
      quantity: json['quantity'] as String,
      productionOrderId: json['production_order_id'] as String?,
      productionOrderNumber: json['production_order_number'] as String?,
      removedAt: json['removed_at'] == null
          ? null
          : DateTime.parse(json['removed_at'] as String),
    );

Map<String, dynamic> _$StockTraceLinkToJson(StockTraceLink instance) =>
    <String, dynamic>{
      'at': instance.at.toIso8601String(),
      'item_id': instance.itemId,
      'production_order_id': ?instance.productionOrderId,
      'production_order_number': ?instance.productionOrderNumber,
      'quantity': instance.quantity,
      'removed_at': ?instance.removedAt?.toIso8601String(),
    };
