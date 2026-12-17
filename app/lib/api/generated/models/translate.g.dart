// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'translate.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

Translate _$TranslateFromJson(Map<String, dynamic> json) => Translate(
  values: (json['values'] as List<dynamic>)
      .map((e) => TranslateEntry.fromJson(e as Map<String, dynamic>))
      .toList(),
  otherwise: json['otherwise'] == null
      ? null
      : Otherwise.fromJson(json['otherwise'] as String),
);

Map<String, dynamic> _$TranslateToJson(Translate instance) => <String, dynamic>{
  'otherwise': ?instance.otherwise,
  'values': instance.values,
};
