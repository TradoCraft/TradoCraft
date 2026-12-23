// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'layout_line.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

LayoutLine _$LayoutLineFromJson(Map<String, dynamic> json) => LayoutLine(
  code: json['code'] as String,
  label: json['label'] as String,
  lineType: json['line_type'] as String,
  accounts: (json['accounts'] as List<dynamic>?)
      ?.map((e) => AccountSelector.fromJson(e as Map<String, dynamic>))
      .toList(),
  add: (json['add'] as List<dynamic>?)?.map((e) => e as String).toList(),
  labelTranslations: (json['label_translations'] as Map<String, dynamic>?)?.map(
    (k, e) => MapEntry(k, e as String),
  ),
  level: (json['level'] as num?)?.toInt(),
  sign: json['sign'] as String?,
  subtract: (json['subtract'] as List<dynamic>?)
      ?.map((e) => e as String)
      .toList(),
);

Map<String, dynamic> _$LayoutLineToJson(LayoutLine instance) =>
    <String, dynamic>{
      'accounts': ?instance.accounts,
      'add': ?instance.add,
      'code': instance.code,
      'label': instance.label,
      'label_translations': ?instance.labelTranslations,
      'level': ?instance.level,
      'line_type': instance.lineType,
      'sign': ?instance.sign,
      'subtract': ?instance.subtract,
    };
