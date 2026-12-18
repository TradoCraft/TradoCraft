// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'mapping_input.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

MappingInput _$MappingInputFromJson(Map<String, dynamic> json) => MappingInput(
  columns: (json['columns'] as List<dynamic>)
      .map((e) => ColumnPair.fromJson(e as Map<String, dynamic>))
      .toList(),
  entity: json['entity'] as String,
  name: json['name'] as String,
  filters: (json['filters'] as List<dynamic>?)
      ?.map((e) => RowFilter.fromJson(e as Map<String, dynamic>))
      .toList(),
  matchOn: json['match_on'] == null
      ? null
      : MatchOn.fromJson(json['match_on'] as String),
  onDuplicate: json['on_duplicate'] == null
      ? null
      : OnDuplicate.fromJson(json['on_duplicate'] as String),
  supportsTransforms: json['supports_transforms'] as bool?,
);

Map<String, dynamic> _$MappingInputToJson(MappingInput instance) =>
    <String, dynamic>{
      'columns': instance.columns,
      'entity': instance.entity,
      'filters': ?instance.filters,
      'match_on': ?instance.matchOn,
      'name': instance.name,
      'on_duplicate': ?instance.onDuplicate,
      'supports_transforms': ?instance.supportsTransforms,
    };
