// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'custom_field_definition.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

CustomFieldDefinition _$CustomFieldDefinitionFromJson(
  Map<String, dynamic> json,
) => CustomFieldDefinition(
  active: json['active'] as bool,
  entity: CustomFieldEntity.fromJson(json['entity'] as String),
  id: json['id'] as String,
  key: json['key'] as String,
  kind: CustomFieldKind.fromJson(json['kind'] as String),
  labels: Map<String, String>.from(json['labels'] as Map),
  options: (json['options'] as List<dynamic>)
      .map((e) => ChoiceOption.fromJson(e as Map<String, dynamic>))
      .toList(),
  sortOrder: (json['sort_order'] as num).toInt(),
);

Map<String, dynamic> _$CustomFieldDefinitionToJson(
  CustomFieldDefinition instance,
) => <String, dynamic>{
  'active': instance.active,
  'entity': instance.entity,
  'id': instance.id,
  'key': instance.key,
  'kind': instance.kind,
  'labels': instance.labels,
  'options': instance.options,
  'sort_order': instance.sortOrder,
};
