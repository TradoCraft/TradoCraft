// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'custom_field_values.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

CustomFieldValues _$CustomFieldValuesFromJson(Map<String, dynamic> json) =>
    CustomFieldValues(
      entity: CustomFieldEntity.fromJson(json['entity'] as String),
      recordId: json['record_id'] as String,
      values: json['values'],
      version: (json['version'] as num).toInt(),
    );

Map<String, dynamic> _$CustomFieldValuesToJson(CustomFieldValues instance) =>
    <String, dynamic>{
      'entity': instance.entity,
      'record_id': instance.recordId,
      'values': instance.values,
      'version': instance.version,
    };
