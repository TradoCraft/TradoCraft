// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'profile_import_report.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

ProfileImportReport _$ProfileImportReportFromJson(Map<String, dynamic> json) =>
    ProfileImportReport(
      applied: json['applied'] as bool,
      conflicts: (json['conflicts'] as num).toInt(),
      customFields: (json['custom_fields'] as List<dynamic>)
          .map((e) => ProfileFieldReport.fromJson(e as Map<String, dynamic>))
          .toList(),
      dryRun: json['dry_run'] as bool,
      mappings: (json['mappings'] as List<dynamic>)
          .map((e) => ProfileMappingReport.fromJson(e as Map<String, dynamic>))
          .toList(),
      name: json['name'] as String,
      warnings: (json['warnings'] as List<dynamic>)
          .map((e) => e as String)
          .toList(),
    );

Map<String, dynamic> _$ProfileImportReportToJson(
  ProfileImportReport instance,
) => <String, dynamic>{
  'applied': instance.applied,
  'conflicts': instance.conflicts,
  'custom_fields': instance.customFields,
  'dry_run': instance.dryRun,
  'mappings': instance.mappings,
  'name': instance.name,
  'warnings': instance.warnings,
};
