// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'price_set_input.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

PriceSetInput _$PriceSetInputFromJson(Map<String, dynamic> json) =>
    PriceSetInput(
      breaks: (json['breaks'] as List<dynamic>)
          .map((e) => PriceBreak.fromJson(e as Map<String, dynamic>))
          .toList(),
      validFrom: DateTime.parse(json['valid_from'] as String),
    );

Map<String, dynamic> _$PriceSetInputToJson(PriceSetInput instance) =>
    <String, dynamic>{
      'breaks': instance.breaks,
      'valid_from': instance.validFrom.toIso8601String(),
    };
