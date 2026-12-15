// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'zone_markups_input.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

ZoneMarkupsInput _$ZoneMarkupsInputFromJson(Map<String, dynamic> json) =>
    ZoneMarkupsInput(
      defaultPercent: json['default_percent'] as String?,
      families: (json['families'] as List<dynamic>?)
          ?.map((e) => FamilyMarkup.fromJson(e as Map<String, dynamic>))
          .toList(),
      suppliers: (json['suppliers'] as List<dynamic>?)
          ?.map((e) => SupplierMarkup.fromJson(e as Map<String, dynamic>))
          .toList(),
    );

Map<String, dynamic> _$ZoneMarkupsInputToJson(ZoneMarkupsInput instance) =>
    <String, dynamic>{
      'default_percent': ?instance.defaultPercent,
      'families': ?instance.families,
      'suppliers': ?instance.suppliers,
    };
