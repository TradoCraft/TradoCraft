// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'belgian_vat_grid.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

BelgianVatGrid _$BelgianVatGridFromJson(Map<String, dynamic> json) =>
    BelgianVatGrid(
      amount: json['amount'] as String,
      grid: json['grid'] as String,
      name: json['name'] as String,
    );

Map<String, dynamic> _$BelgianVatGridToJson(BelgianVatGrid instance) =>
    <String, dynamic>{
      'amount': instance.amount,
      'grid': instance.grid,
      'name': instance.name,
    };
