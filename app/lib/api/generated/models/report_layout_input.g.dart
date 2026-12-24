// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'report_layout_input.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

ReportLayoutInput _$ReportLayoutInputFromJson(Map<String, dynamic> json) =>
    ReportLayoutInput(
      kind: json['kind'] as String,
      lines: (json['lines'] as List<dynamic>)
          .map((e) => LayoutLine.fromJson(e as Map<String, dynamic>))
          .toList(),
      name: json['name'] as String,
      isDefault: json['is_default'] as bool?,
      version: (json['version'] as num?)?.toInt(),
    );

Map<String, dynamic> _$ReportLayoutInputToJson(ReportLayoutInput instance) =>
    <String, dynamic>{
      'is_default': ?instance.isDefault,
      'kind': instance.kind,
      'lines': instance.lines,
      'name': instance.name,
      'version': ?instance.version,
    };
