// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'set_supplier_product_input.g.dart';

/// Payload to create or replace a supplier product. The fields of ADR 0110 (`order_multiple`,.
/// the three price flags, `url`) keep their stored value when omitted, so a client that does not.
/// know them changes nothing.
@JsonSerializable()
class SetSupplierProductInput {
  const SetSupplierProductInput({
    this.currency,
    this.isPreferred,
    this.leadTimeDays,
    this.moq,
    this.nonDiscountable,
    this.orderMultiple,
    this.priceIsIndicative,
    this.priceOnRequest,
    this.supplierProductCode,
    this.supplierProductName,
    this.unitPrice,
    this.url,
  });
  
  factory SetSupplierProductInput.fromJson(Map<String, Object?> json) => _$SetSupplierProductInputFromJson(json);
  
  @JsonKey(includeIfNull: false)
  final String? currency;
  @JsonKey(includeIfNull: false,name: 'is_preferred')
  final bool? isPreferred;
  @JsonKey(includeIfNull: false,name: 'lead_time_days')
  final int? leadTimeDays;
  @JsonKey(includeIfNull: false)
  final String? moq;
  @JsonKey(includeIfNull: false,name: 'non_discountable')
  final bool? nonDiscountable;

  /// Zero removes the order multiple.
  @JsonKey(includeIfNull: false,name: 'order_multiple')
  final String? orderMultiple;
  @JsonKey(includeIfNull: false,name: 'price_is_indicative')
  final bool? priceIsIndicative;
  @JsonKey(includeIfNull: false,name: 'price_on_request')
  final bool? priceOnRequest;
  @JsonKey(includeIfNull: false,name: 'supplier_product_code')
  final String? supplierProductCode;
  @JsonKey(includeIfNull: false,name: 'supplier_product_name')
  final String? supplierProductName;

  /// A list price at the minimum order quantity. When it differs from the price in effect it is.
  /// stored as a price that starts today. Omit it to leave the prices alone.
  @JsonKey(includeIfNull: false,name: 'unit_price')
  final String? unitPrice;
  @JsonKey(includeIfNull: false)
  final String? url;

  Map<String, Object?> toJson() => _$SetSupplierProductInputToJson(this);
}
