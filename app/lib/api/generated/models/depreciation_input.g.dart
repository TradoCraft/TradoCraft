// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'depreciation_input.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

DepreciationInput _$DepreciationInputFromJson(Map<String, dynamic> json) =>
    DepreciationInput(through: DateTime.parse(json['through'] as String));

Map<String, dynamic> _$DepreciationInputToJson(DepreciationInput instance) =>
    <String, dynamic>{'through': instance.through.toIso8601String()};
