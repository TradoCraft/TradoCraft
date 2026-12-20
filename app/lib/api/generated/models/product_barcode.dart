// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'product_barcode.g.dart';

/// One barcode of a product (ADR 0125).
@JsonSerializable()
class ProductBarcode {
  const ProductBarcode({
    required this.code,
    this.uomCode,
  });
  
  factory ProductBarcode.fromJson(Map<String, Object?> json) => _$ProductBarcodeFromJson(json);
  
  /// What the scanner reads. A code of 8, 12, 13 or 14 digits is a GTIN (EAN-8, UPC-A, EAN-13,.
  /// GTIN-14) and must have a correct check digit.
  final String code;

  /// One of the product's own units (`PUT /inventory/products/{id}/uoms`): a scan of this code.
  /// is one of that unit, for example a box of 12. Null: one stock unit.
  @JsonKey(includeIfNull: false,name: 'uom_code')
  final String? uomCode;

  Map<String, Object?> toJson() => _$ProductBarcodeToJson(this);
}
