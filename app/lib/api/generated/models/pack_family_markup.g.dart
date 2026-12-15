// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'pack_family_markup.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

PackFamilyMarkup _$PackFamilyMarkupFromJson(Map<String, dynamic> json) =>
    PackFamilyMarkup(
      family: json['family'] as String,
      markupPercent: json['markup_percent'] as String,
      supplier: json['supplier'] as String?,
    );

Map<String, dynamic> _$PackFamilyMarkupToJson(PackFamilyMarkup instance) =>
    <String, dynamic>{
      'family': instance.family,
      'markup_percent': instance.markupPercent,
      'supplier': ?instance.supplier,
    };
