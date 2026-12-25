// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'invoice_line_asset_input.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

InvoiceLineAssetInput _$InvoiceLineAssetInputFromJson(
  Map<String, dynamic> json,
) => InvoiceLineAssetInput(
  categoryId: json['category_id'] as String,
  perUnit: json['per_unit'] as bool?,
);

Map<String, dynamic> _$InvoiceLineAssetInputToJson(
  InvoiceLineAssetInput instance,
) => <String, dynamic>{
  'category_id': instance.categoryId,
  'per_unit': ?instance.perUnit,
};
