// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'import_input.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

ImportInput _$ImportInputFromJson(Map<String, dynamic> json) => ImportInput(
  contentBase64: json['content_base64'] as String,
  fileName: json['file_name'] as String?,
);

Map<String, dynamic> _$ImportInputToJson(ImportInput instance) =>
    <String, dynamic>{
      'content_base64': instance.contentBase64,
      'file_name': ?instance.fileName,
    };
