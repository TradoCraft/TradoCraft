// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'profile_mapping_report.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

ProfileMappingReport _$ProfileMappingReportFromJson(
  Map<String, dynamic> json,
) => ProfileMappingReport(
  action: ProfileMappingAction.fromJson(json['action'] as String),
  entity: json['entity'] as String,
  exists: json['exists'] as bool,
  name: json['name'] as String,
  problems: (json['problems'] as List<dynamic>)
      .map((e) => e as String)
      .toList(),
);

Map<String, dynamic> _$ProfileMappingReportToJson(
  ProfileMappingReport instance,
) => <String, dynamic>{
  'action': instance.action,
  'entity': instance.entity,
  'exists': instance.exists,
  'name': instance.name,
  'problems': instance.problems,
};
