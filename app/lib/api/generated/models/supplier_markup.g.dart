// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'supplier_markup.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

SupplierMarkup _$SupplierMarkupFromJson(Map<String, dynamic> json) =>
    SupplierMarkup(
      markupPercent: json['markup_percent'] as String,
      supplierId: json['supplier_id'] as String,
    );

Map<String, dynamic> _$SupplierMarkupToJson(SupplierMarkup instance) =>
    <String, dynamic>{
      'markup_percent': instance.markupPercent,
      'supplier_id': instance.supplierId,
    };
