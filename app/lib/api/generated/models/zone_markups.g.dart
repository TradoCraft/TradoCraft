// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'zone_markups.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

ZoneMarkups _$ZoneMarkupsFromJson(Map<String, dynamic> json) => ZoneMarkups(
  families: (json['families'] as List<dynamic>)
      .map((e) => FamilyMarkup.fromJson(e as Map<String, dynamic>))
      .toList(),
  suppliers: (json['suppliers'] as List<dynamic>)
      .map((e) => SupplierMarkup.fromJson(e as Map<String, dynamic>))
      .toList(),
  defaultPercent: json['default_percent'] as String?,
);

Map<String, dynamic> _$ZoneMarkupsToJson(ZoneMarkups instance) =>
    <String, dynamic>{
      'default_percent': ?instance.defaultPercent,
      'families': instance.families,
      'suppliers': instance.suppliers,
    };
