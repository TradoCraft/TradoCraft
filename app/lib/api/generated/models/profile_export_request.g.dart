// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'profile_export_request.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

ProfileExportRequest _$ProfileExportRequestFromJson(
  Map<String, dynamic> json,
) => ProfileExportRequest(
  mappingIds: (json['mapping_ids'] as List<dynamic>)
      .map((e) => e as String)
      .toList(),
  name: json['name'] as String?,
);

Map<String, dynamic> _$ProfileExportRequestToJson(
  ProfileExportRequest instance,
) => <String, dynamic>{
  'mapping_ids': instance.mappingIds,
  'name': ?instance.name,
};
