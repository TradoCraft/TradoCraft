// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'profile_custom_field.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

ProfileCustomField _$ProfileCustomFieldFromJson(Map<String, dynamic> json) =>
    ProfileCustomField(
      entity: CustomFieldEntity.fromJson(json['entity'] as String),
      key: json['key'] as String,
      kind: CustomFieldKind.fromJson(json['kind'] as String),
      labels: Map<String, String>.from(json['labels'] as Map),
      active: json['active'] as bool?,
      options: (json['options'] as List<dynamic>?)
          ?.map((e) => ProfileOption.fromJson(e as Map<String, dynamic>))
          .toList(),
      sortOrder: (json['sort_order'] as num?)?.toInt(),
    );

Map<String, dynamic> _$ProfileCustomFieldToJson(ProfileCustomField instance) =>
    <String, dynamic>{
      'active': ?instance.active,
      'entity': instance.entity,
      'key': instance.key,
      'kind': instance.kind,
      'labels': instance.labels,
      'options': ?instance.options,
      'sort_order': ?instance.sortOrder,
    };
