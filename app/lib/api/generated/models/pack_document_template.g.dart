// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'pack_document_template.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

PackDocumentTemplate _$PackDocumentTemplateFromJson(
  Map<String, dynamic> json,
) => PackDocumentTemplate(
  lines: (json['lines'] as List<dynamic>).map((e) => e as String).toList(),
  name: json['name'] as String,
);

Map<String, dynamic> _$PackDocumentTemplateToJson(
  PackDocumentTemplate instance,
) => <String, dynamic>{'lines': instance.lines, 'name': instance.name};
