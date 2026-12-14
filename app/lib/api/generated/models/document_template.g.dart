// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'document_template.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

DocumentTemplate _$DocumentTemplateFromJson(Map<String, dynamic> json) =>
    DocumentTemplate(
      custom: json['custom'] as bool,
      name: json['name'] as String,
      source: json['source'] as String,
    );

Map<String, dynamic> _$DocumentTemplateToJson(DocumentTemplate instance) =>
    <String, dynamic>{
      'custom': instance.custom,
      'name': instance.name,
      'source': instance.source,
    };
