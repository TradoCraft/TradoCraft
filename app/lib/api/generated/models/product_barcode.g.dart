// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'product_barcode.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

ProductBarcode _$ProductBarcodeFromJson(Map<String, dynamic> json) =>
    ProductBarcode(
      code: json['code'] as String,
      uomCode: json['uom_code'] as String?,
    );

Map<String, dynamic> _$ProductBarcodeToJson(ProductBarcode instance) =>
    <String, dynamic>{'code': instance.code, 'uom_code': ?instance.uomCode};
