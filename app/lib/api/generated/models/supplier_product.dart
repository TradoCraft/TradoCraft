// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'supplier_product.g.dart';

/// A product as a supplier offers it: the supplier's code and name for it and the terms of.
/// buying it (ADR 0111). Its list prices are dated price sets, see [`crate::supplier_prices`].
@JsonSerializable()
class SupplierProduct {
  const SupplierProduct({
    required this.companyId,
    required this.createdAt,
    required this.currency,
    required this.id,
    required this.isPreferred,
    required this.leadTimeDays,
    required this.moq,
    required this.nonDiscountable,
    required this.priceIsIndicative,
    required this.priceOnRequest,
    required this.productCode,
    required this.productId,
    required this.productName,
    required this.supplierId,
    required this.supplierName,
    required this.supplierProductCode,
    required this.supplierProductName,
    required this.updatedAt,
    required this.url,
    this.netUnitPrice,
    this.orderMultiple,
    this.unitPrice,
  });
  
  factory SupplierProduct.fromJson(Map<String, Object?> json) => _$SupplierProductFromJson(json);
  
  @JsonKey(name: 'company_id')
  final String companyId;
  @JsonKey(name: 'created_at')
  final DateTime createdAt;
  final String currency;
  final String id;
  @JsonKey(name: 'is_preferred')
  final bool isPreferred;
  @JsonKey(name: 'lead_time_days')
  final int leadTimeDays;
  final String moq;

  /// `unit_price` less the supplier's discount (not for a non-discountable product).
  @JsonKey(includeIfNull: false,name: 'net_unit_price')
  final String? netUnitPrice;

  /// The supplier's discount does not apply.
  @JsonKey(name: 'non_discountable')
  final bool nonDiscountable;

  /// Orders are placed in multiples of this quantity; null: none.
  @JsonKey(includeIfNull: false,name: 'order_multiple')
  final String? orderMultiple;

  /// The list price is a guide.
  @JsonKey(name: 'price_is_indicative')
  final bool priceIsIndicative;

  /// The supplier has no list price for the product.
  @JsonKey(name: 'price_on_request')
  final bool priceOnRequest;
  @JsonKey(name: 'product_code')
  final String productCode;
  @JsonKey(name: 'product_id')
  final String productId;
  @JsonKey(name: 'product_name')
  final String productName;
  @JsonKey(name: 'supplier_id')
  final String supplierId;
  @JsonKey(name: 'supplier_name')
  final String supplierName;
  @JsonKey(name: 'supplier_product_code')
  final String supplierProductCode;
  @JsonKey(name: 'supplier_product_name')
  final String supplierProductName;

  /// The list price in effect today at the minimum order quantity; null when there is none.
  @JsonKey(includeIfNull: false,name: 'unit_price')
  final String? unitPrice;
  @JsonKey(name: 'updated_at')
  final DateTime updatedAt;

  /// The supplier's page or datasheet of the product (`https`), or empty.
  final String url;

  Map<String, Object?> toJson() => _$SupplierProductToJson(this);
}
