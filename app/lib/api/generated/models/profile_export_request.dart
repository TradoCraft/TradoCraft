// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'profile_export_request.g.dart';

/// The body of an export of a profile.
@JsonSerializable()
class ProfileExportRequest {
  const ProfileExportRequest({
    required this.mappingIds,
    this.name,
  });
  
  factory ProfileExportRequest.fromJson(Map<String, Object?> json) => _$ProfileExportRequestFromJson(json);
  
  /// The saved mappings to put in the profile: 1 to 100, of any entities.
  @JsonKey(name: 'mapping_ids')
  final List<String> mappingIds;

  /// What the profile is called; `Import profile` when absent.
  @JsonKey(includeIfNull: false)
  final String? name;

  Map<String, Object?> toJson() => _$ProfileExportRequestToJson(this);
}
