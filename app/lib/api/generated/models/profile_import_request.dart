// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'on_existing_mapping.dart';

part 'profile_import_request.g.dart';

/// The body of an import of a profile.
@JsonSerializable()
class ProfileImportRequest {
  const ProfileImportRequest({
    required this.dryRun,
    required this.profile,
    this.onExistingMapping,
  });
  
  factory ProfileImportRequest.fromJson(Map<String, Object?> json) => _$ProfileImportRequestFromJson(json);
  
  /// Check the profile and report what an import would do, without storing anything.
  @JsonKey(name: 'dry_run')
  final bool dryRun;

  /// What to do with a stored mapping of the same entity and name that differs; `error` when.
  /// absent.
  @JsonKey(includeIfNull: false,name: 'on_existing_mapping')
  final OnExistingMapping? onExistingMapping;

  /// The profile as it was exported (`ImportProfile`). It is taken as a plain JSON object:.
  /// the server reads its format and version before its shape, so a profile of a newer version.
  /// is refused by name.
  final dynamic profile;

  Map<String, Object?> toJson() => _$ProfileImportRequestToJson(this);
}
