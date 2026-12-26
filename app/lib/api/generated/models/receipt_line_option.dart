// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'receipt_line_option.g.dart';

/// A goods receipt line that a cost can be spread over.
@JsonSerializable()
class ReceiptLineOption {
  const ReceiptLineOption({
    required this.goodsReceiptId,
    required this.goodsReceiptNumber,
    required this.id,
    required this.landedCosts,
    required this.productCode,
    required this.productId,
    required this.productName,
    required this.purchaseOrderNumber,
    required this.quantity,
    required this.receivedDate,
    required this.supplierName,
    required this.value,
    this.weightG,
  });
  
  factory ReceiptLineOption.fromJson(Map<String, Object?> json) => _$ReceiptLineOptionFromJson(json);
  
  @JsonKey(name: 'goods_receipt_id')
  final String goodsReceiptId;
  @JsonKey(name: 'goods_receipt_number')
  final String goodsReceiptNumber;
  final String id;

  /// Landed costs spread over the line before.
  @JsonKey(name: 'landed_costs')
  final String landedCosts;
  @JsonKey(name: 'product_code')
  final String productCode;
  @JsonKey(name: 'product_id')
  final String productId;
  @JsonKey(name: 'product_name')
  final String productName;
  @JsonKey(name: 'purchase_order_number')
  final String purchaseOrderNumber;
  final String quantity;
  @JsonKey(name: 'received_date')
  final DateTime receivedDate;
  @JsonKey(name: 'supplier_name')
  final String supplierName;

  /// What it was received at, in the company currency.
  final String value;

  /// The weight of the line in grams; empty when the product has none.
  @JsonKey(includeIfNull: false,name: 'weight_g')
  final String? weightG;

  Map<String, Object?> toJson() => _$ReceiptLineOptionToJson(this);
}
