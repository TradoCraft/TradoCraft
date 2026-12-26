// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'landed_cost_line.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

LandedCostLine _$LandedCostLineFromJson(Map<String, dynamic> json) =>
    LandedCostLine(
      amount: json['amount'] as String,
      goodsReceiptLineId: json['goods_receipt_line_id'] as String,
      goodsReceiptNumber: json['goods_receipt_number'] as String,
      id: json['id'] as String,
      inStock: json['in_stock'] as String,
      priceDifference: json['price_difference'] as String,
      productCode: json['product_code'] as String,
      productId: json['product_id'] as String,
      productName: json['product_name'] as String,
      purchaseOrderId: json['purchase_order_id'] as String,
      purchaseOrderNumber: json['purchase_order_number'] as String,
      quantity: json['quantity'] as String,
    );

Map<String, dynamic> _$LandedCostLineToJson(LandedCostLine instance) =>
    <String, dynamic>{
      'amount': instance.amount,
      'goods_receipt_line_id': instance.goodsReceiptLineId,
      'goods_receipt_number': instance.goodsReceiptNumber,
      'id': instance.id,
      'in_stock': instance.inStock,
      'price_difference': instance.priceDifference,
      'product_code': instance.productCode,
      'product_id': instance.productId,
      'product_name': instance.productName,
      'purchase_order_id': instance.purchaseOrderId,
      'purchase_order_number': instance.purchaseOrderNumber,
      'quantity': instance.quantity,
    };
