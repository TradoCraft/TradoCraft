// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'pack_supplier_markup.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

PackSupplierMarkup _$PackSupplierMarkupFromJson(Map<String, dynamic> json) =>
    PackSupplierMarkup(
      markupPercent: json['markup_percent'] as String,
      supplier: json['supplier'] as String,
    );

Map<String, dynamic> _$PackSupplierMarkupToJson(PackSupplierMarkup instance) =>
    <String, dynamic>{
      'markup_percent': instance.markupPercent,
      'supplier': instance.supplier,
    };
