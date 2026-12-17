// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'profile_field_report.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

ProfileFieldReport _$ProfileFieldReportFromJson(Map<String, dynamic> json) =>
    ProfileFieldReport(
      action: ProfileFieldAction.fromJson(json['action'] as String),
      entity: CustomFieldEntity.fromJson(json['entity'] as String),
      key: json['key'] as String,
      detail: json['detail'] as String?,
    );

Map<String, dynamic> _$ProfileFieldReportToJson(ProfileFieldReport instance) =>
    <String, dynamic>{
      'action': instance.action,
      'detail': ?instance.detail,
      'entity': instance.entity,
      'key': instance.key,
    };
