// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'gs1_data.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

Gs1Data _$Gs1DataFromJson(Map<String, dynamic> json) => Gs1Data(
  elements: (json['elements'] as List<dynamic>)
      .map((e) => Gs1Element.fromJson(e as Map<String, dynamic>))
      .toList(),
  count: (json['count'] as num?)?.toInt(),
  expiry: json['expiry'] == null
      ? null
      : DateTime.parse(json['expiry'] as String),
  gtin: json['gtin'] as String?,
  lot: json['lot'] as String?,
  serial: json['serial'] as String?,
  sscc: json['sscc'] as String?,
);

Map<String, dynamic> _$Gs1DataToJson(Gs1Data instance) => <String, dynamic>{
  'count': ?instance.count,
  'elements': instance.elements,
  'expiry': ?instance.expiry?.toIso8601String(),
  'gtin': ?instance.gtin,
  'lot': ?instance.lot,
  'serial': ?instance.serial,
  'sscc': ?instance.sscc,
};
