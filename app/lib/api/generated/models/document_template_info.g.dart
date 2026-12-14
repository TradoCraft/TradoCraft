// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'document_template_info.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

DocumentTemplateInfo _$DocumentTemplateInfoFromJson(
  Map<String, dynamic> json,
) => DocumentTemplateInfo(
  custom: json['custom'] as bool,
  name: json['name'] as String,
  updatedAt: json['updated_at'] == null
      ? null
      : DateTime.parse(json['updated_at'] as String),
  updatedBy: json['updated_by'] as String?,
);

Map<String, dynamic> _$DocumentTemplateInfoToJson(
  DocumentTemplateInfo instance,
) => <String, dynamic>{
  'custom': instance.custom,
  'name': instance.name,
  'updated_at': ?instance.updatedAt?.toIso8601String(),
  'updated_by': ?instance.updatedBy,
};
