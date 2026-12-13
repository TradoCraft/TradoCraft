// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'price_break.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

PriceBreak _$PriceBreakFromJson(Map<String, dynamic> json) => PriceBreak(
  minQuantity: json['min_quantity'] as String,
  unitPrice: json['unit_price'] as String,
);

Map<String, dynamic> _$PriceBreakToJson(PriceBreak instance) =>
    <String, dynamic>{
      'min_quantity': instance.minQuantity,
      'unit_price': instance.unitPrice,
    };
