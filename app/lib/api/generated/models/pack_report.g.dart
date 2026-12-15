// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'pack_report.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

PackReport _$PackReportFromJson(Map<String, dynamic> json) => PackReport(
  applied: json['applied'] as bool,
  created: (json['created'] as num).toInt(),
  dryRun: json['dry_run'] as bool,
  errors: (json['errors'] as num).toInt(),
  items: (json['items'] as List<dynamic>)
      .map((e) => PackItem.fromJson(e as Map<String, dynamic>))
      .toList(),
  pack: PackInfo.fromJson(json['pack'] as Map<String, dynamic>),
  unchanged: (json['unchanged'] as num).toInt(),
  updated: (json['updated'] as num).toInt(),
);

Map<String, dynamic> _$PackReportToJson(PackReport instance) =>
    <String, dynamic>{
      'applied': instance.applied,
      'created': instance.created,
      'dry_run': instance.dryRun,
      'errors': instance.errors,
      'items': instance.items,
      'pack': instance.pack,
      'unchanged': instance.unchanged,
      'updated': instance.updated,
    };
