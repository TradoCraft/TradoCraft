// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'uom_input.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

UomInput _$UomInputFromJson(Map<String, dynamic> json) => UomInput(
  category: json['category'] as String,
  code: json['code'] as String,
  factor: json['factor'] as String,
  name: json['name'] as String,
  uneceCode: json['unece_code'] as String?,
);

Map<String, dynamic> _$UomInputToJson(UomInput instance) => <String, dynamic>{
  'category': instance.category,
  'code': instance.code,
  'factor': instance.factor,
  'name': instance.name,
  'unece_code': ?instance.uneceCode,
};
