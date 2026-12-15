// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'pack_zone_markups.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

PackZoneMarkups _$PackZoneMarkupsFromJson(Map<String, dynamic> json) =>
    PackZoneMarkups(
      zone: json['zone'] as String,
      defaultPercent: json['default_percent'] as String?,
      families: (json['families'] as List<dynamic>?)
          ?.map((e) => PackFamilyMarkup.fromJson(e as Map<String, dynamic>))
          .toList(),
      suppliers: (json['suppliers'] as List<dynamic>?)
          ?.map((e) => PackSupplierMarkup.fromJson(e as Map<String, dynamic>))
          .toList(),
    );

Map<String, dynamic> _$PackZoneMarkupsToJson(PackZoneMarkups instance) =>
    <String, dynamic>{
      'default_percent': ?instance.defaultPercent,
      'families': ?instance.families,
      'suppliers': ?instance.suppliers,
      'zone': instance.zone,
    };
