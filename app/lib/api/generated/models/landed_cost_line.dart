// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'landed_cost_line.g.dart';

/// The share of one goods receipt line, in the company currency.
@JsonSerializable()
class LandedCostLine {
  const LandedCostLine({
    required this.amount,
    required this.goodsReceiptLineId,
    required this.goodsReceiptNumber,
    required this.id,
    required this.inStock,
    required this.priceDifference,
    required this.productCode,
    required this.productId,
    required this.productName,
    required this.purchaseOrderId,
    required this.purchaseOrderNumber,
    required this.quantity,
  });
  
  factory LandedCostLine.fromJson(Map<String, Object?> json) => _$LandedCostLineFromJson(json);
  
  final String amount;
  @JsonKey(name: 'goods_receipt_line_id')
  final String goodsReceiptLineId;
  @JsonKey(name: 'goods_receipt_number')
  final String goodsReceiptNumber;
  final String id;

  /// What it added to the value of the stock, less what taking it back took out.
  @JsonKey(name: 'in_stock')
  final String inStock;

  /// The share of the goods that had left the stock already.
  @JsonKey(name: 'price_difference')
  final String priceDifference;
  @JsonKey(name: 'product_code')
  final String productCode;
  @JsonKey(name: 'product_id')
  final String productId;
  @JsonKey(name: 'product_name')
  final String productName;
  @JsonKey(name: 'purchase_order_id')
  final String purchaseOrderId;
  @JsonKey(name: 'purchase_order_number')
  final String purchaseOrderNumber;
  final String quantity;

  Map<String, Object?> toJson() => _$LandedCostLineToJson(this);
}
