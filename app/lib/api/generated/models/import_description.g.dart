// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'import_description.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

ImportDescription _$ImportDescriptionFromJson(Map<String, dynamic> json) =>
    ImportDescription(
      auditEntity: json['audit_entity'] as String,
      columns: (json['columns'] as List<dynamic>)
          .map((e) => ImportColumn.fromJson(e as Map<String, dynamic>))
          .toList(),
      fileStem: json['file_stem'] as String,
      key: json['key'] as String,
      keyColumn: json['key_column'] as String,
      keyColumns: (json['key_columns'] as List<dynamic>)
          .map((e) => e as String)
          .toList(),
      requiredAny: (json['required_any'] as List<dynamic>)
          .map((e) => (e as List<dynamic>).map((e) => e as String).toList())
          .toList(),
      customFields: json['custom_fields'] as String?,
      externalRefs: json['external_refs'] as bool?,
      families: (json['families'] as List<dynamic>?)
          ?.map((e) => ColumnFamily.fromJson(e as Map<String, dynamic>))
          .toList(),
      keyOptionalWithExternalId: json['key_optional_with_external_id'] as bool?,
    );

Map<String, dynamic> _$ImportDescriptionToJson(ImportDescription instance) =>
    <String, dynamic>{
      'audit_entity': instance.auditEntity,
      'columns': instance.columns,
      'custom_fields': ?instance.customFields,
      'external_refs': ?instance.externalRefs,
      'families': ?instance.families,
      'file_stem': instance.fileStem,
      'key': instance.key,
      'key_column': instance.keyColumn,
      'key_columns': instance.keyColumns,
      'key_optional_with_external_id': ?instance.keyOptionalWithExternalId,
      'required_any': instance.requiredAny,
    };
