// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'received_goods.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

ReceivedGoods _$ReceivedGoodsFromJson(Map<String, dynamic> json) =>
    ReceivedGoods(
      kind: json['kind'] as String,
      number: json['number'] as String,
      productCode: json['product_code'] as String,
      productName: json['product_name'] as String,
      quantity: json['quantity'] as String,
      unit: json['unit'] as String,
      documentNumber: json['document_number'] as String?,
      documentType: json['document_type'] as String?,
      shippedAt: json['shipped_at'] == null
          ? null
          : DateTime.parse(json['shipped_at'] as String),
    );

Map<String, dynamic> _$ReceivedGoodsToJson(ReceivedGoods instance) =>
    <String, dynamic>{
      'document_number': ?instance.documentNumber,
      'document_type': ?instance.documentType,
      'kind': instance.kind,
      'number': instance.number,
      'product_code': instance.productCode,
      'product_name': instance.productName,
      'quantity': instance.quantity,
      'shipped_at': ?instance.shippedAt?.toIso8601String(),
      'unit': instance.unit,
    };
