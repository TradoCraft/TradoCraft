// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'stock_trace_item.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

StockTraceItem _$StockTraceItemFromJson(Map<String, dynamic> json) =>
    StockTraceItem(
      events: (json['events'] as List<dynamic>)
          .map((e) => StockTraceEvent.fromJson(e as Map<String, dynamic>))
          .toList(),
      id: json['id'] as String,
      kind: json['kind'] as String,
      level: (json['level'] as num).toInt(),
      links: (json['links'] as List<dynamic>)
          .map((e) => StockTraceLink.fromJson(e as Map<String, dynamic>))
          .toList(),
      number: json['number'] as String,
      productCode: json['product_code'] as String,
      productId: json['product_id'] as String,
      productName: json['product_name'] as String,
      status: json['status'] as String,
      unit: json['unit'] as String,
      customerId: json['customer_id'] as String?,
      customerName: json['customer_name'] as String?,
      onHand: json['on_hand'] as String?,
    );

Map<String, dynamic> _$StockTraceItemToJson(StockTraceItem instance) =>
    <String, dynamic>{
      'customer_id': ?instance.customerId,
      'customer_name': ?instance.customerName,
      'events': instance.events,
      'id': instance.id,
      'kind': instance.kind,
      'level': instance.level,
      'links': instance.links,
      'number': instance.number,
      'on_hand': ?instance.onHand,
      'product_code': instance.productCode,
      'product_id': instance.productId,
      'product_name': instance.productName,
      'status': instance.status,
      'unit': instance.unit,
    };
