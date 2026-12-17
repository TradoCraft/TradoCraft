// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'import_profile.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

ImportProfile _$ImportProfileFromJson(Map<String, dynamic> json) =>
    ImportProfile(
      format: json['format'] as String,
      name: json['name'] as String,
      version: (json['version'] as num).toInt(),
      customFields: (json['custom_fields'] as List<dynamic>?)
          ?.map((e) => ProfileCustomField.fromJson(e as Map<String, dynamic>))
          .toList(),
      exportedAt: json['exported_at'] == null
          ? null
          : DateTime.parse(json['exported_at'] as String),
      mappings: (json['mappings'] as List<dynamic>?)
          ?.map((e) => PackMapping.fromJson(e as Map<String, dynamic>))
          .toList(),
      warnings: (json['warnings'] as List<dynamic>?)
          ?.map((e) => e as String)
          .toList(),
    );

Map<String, dynamic> _$ImportProfileToJson(ImportProfile instance) =>
    <String, dynamic>{
      'custom_fields': ?instance.customFields,
      'exported_at': ?instance.exportedAt?.toIso8601String(),
      'format': instance.format,
      'mappings': ?instance.mappings,
      'name': instance.name,
      'version': instance.version,
      'warnings': ?instance.warnings,
    };
