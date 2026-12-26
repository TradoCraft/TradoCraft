// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'receipt_line_option.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

ReceiptLineOption _$ReceiptLineOptionFromJson(Map<String, dynamic> json) =>
    ReceiptLineOption(
      goodsReceiptId: json['goods_receipt_id'] as String,
      goodsReceiptNumber: json['goods_receipt_number'] as String,
      id: json['id'] as String,
      landedCosts: json['landed_costs'] as String,
      productCode: json['product_code'] as String,
      productId: json['product_id'] as String,
      productName: json['product_name'] as String,
      purchaseOrderNumber: json['purchase_order_number'] as String,
      quantity: json['quantity'] as String,
      receivedDate: DateTime.parse(json['received_date'] as String),
      supplierName: json['supplier_name'] as String,
      value: json['value'] as String,
      weightG: json['weight_g'] as String?,
    );

Map<String, dynamic> _$ReceiptLineOptionToJson(ReceiptLineOption instance) =>
    <String, dynamic>{
      'goods_receipt_id': instance.goodsReceiptId,
      'goods_receipt_number': instance.goodsReceiptNumber,
      'id': instance.id,
      'landed_costs': instance.landedCosts,
      'product_code': instance.productCode,
      'product_id': instance.productId,
      'product_name': instance.productName,
      'purchase_order_number': instance.purchaseOrderNumber,
      'quantity': instance.quantity,
      'received_date': instance.receivedDate.toIso8601String(),
      'supplier_name': instance.supplierName,
      'value': instance.value,
      'weight_g': ?instance.weightG,
    };
