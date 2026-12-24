// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'report_layout.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

ReportLayout _$ReportLayoutFromJson(Map<String, dynamic> json) => ReportLayout(
  isDefault: json['is_default'] as bool,
  kind: json['kind'] as String,
  lines: (json['lines'] as List<dynamic>)
      .map((e) => LayoutLine.fromJson(e as Map<String, dynamic>))
      .toList(),
  name: json['name'] as String,
  version: (json['version'] as num).toInt(),
  id: json['id'] as String?,
);

Map<String, dynamic> _$ReportLayoutToJson(ReportLayout instance) =>
    <String, dynamic>{
      'id': ?instance.id,
      'is_default': instance.isDefault,
      'kind': instance.kind,
      'lines': instance.lines,
      'name': instance.name,
      'version': instance.version,
    };
