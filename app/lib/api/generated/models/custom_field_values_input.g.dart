// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'custom_field_values_input.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

CustomFieldValuesInput _$CustomFieldValuesInputFromJson(
  Map<String, dynamic> json,
) => CustomFieldValuesInput(
  values: json['values'],
  expectedVersion: (json['expected_version'] as num?)?.toInt(),
);

Map<String, dynamic> _$CustomFieldValuesInputToJson(
  CustomFieldValuesInput instance,
) => <String, dynamic>{
  'expected_version': ?instance.expectedVersion,
  'values': instance.values,
};
