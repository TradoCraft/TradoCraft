// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'profile_import_request.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

ProfileImportRequest _$ProfileImportRequestFromJson(
  Map<String, dynamic> json,
) => ProfileImportRequest(
  dryRun: json['dry_run'] as bool,
  profile: json['profile'],
  onExistingMapping: json['on_existing_mapping'] == null
      ? null
      : OnExistingMapping.fromJson(json['on_existing_mapping'] as String),
);

Map<String, dynamic> _$ProfileImportRequestToJson(
  ProfileImportRequest instance,
) => <String, dynamic>{
  'dry_run': instance.dryRun,
  'on_existing_mapping': ?instance.onExistingMapping,
  'profile': instance.profile,
};
