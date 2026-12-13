// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'price_set.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

PriceSet _$PriceSetFromJson(Map<String, dynamic> json) => PriceSet(
  breaks: (json['breaks'] as List<dynamic>)
      .map((e) => PriceBreak.fromJson(e as Map<String, dynamic>))
      .toList(),
  inEffect: json['in_effect'] as bool,
  planned: json['planned'] as bool,
  validFrom: DateTime.parse(json['valid_from'] as String),
);

Map<String, dynamic> _$PriceSetToJson(PriceSet instance) => <String, dynamic>{
  'breaks': instance.breaks,
  'in_effect': instance.inEffect,
  'planned': instance.planned,
  'valid_from': instance.validFrom.toIso8601String(),
};
