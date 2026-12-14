// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'family_markup.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

FamilyMarkup _$FamilyMarkupFromJson(Map<String, dynamic> json) => FamilyMarkup(
  familyId: json['family_id'] as String,
  markupPercent: json['markup_percent'] as String,
  supplierId: json['supplier_id'] as String?,
);

Map<String, dynamic> _$FamilyMarkupToJson(FamilyMarkup instance) =>
    <String, dynamic>{
      'family_id': instance.familyId,
      'markup_percent': instance.markupPercent,
      'supplier_id': ?instance.supplierId,
    };
