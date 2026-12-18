// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'profile_field_report.dart';
import 'profile_mapping_report.dart';

part 'profile_import_report.g.dart';

/// The report of an import of a profile, or of its dry run.
@JsonSerializable()
class ProfileImportReport {
  const ProfileImportReport({
    required this.applied,
    required this.conflicts,
    required this.customFields,
    required this.dryRun,
    required this.mappings,
    required this.name,
    required this.warnings,
  });
  
  factory ProfileImportReport.fromJson(Map<String, Object?> json) => _$ProfileImportReportFromJson(json);
  
  /// Whether the profile was stored. False for a dry run and whenever `conflicts` is not 0:.
  /// then nothing was stored at all.
  final bool applied;

  /// How many custom fields and mappings have the action `conflict`.
  final int conflicts;
  @JsonKey(name: 'custom_fields')
  final List<ProfileFieldReport> customFields;
  @JsonKey(name: 'dry_run')
  final bool dryRun;
  final List<ProfileMappingReport> mappings;

  /// The name of the profile.
  final String name;

  /// What does not stop the import but is worth reading, e.g. options of a choice that the.
  /// existing definition lacks.
  final List<String> warnings;

  Map<String, Object?> toJson() => _$ProfileImportReportToJson(this);
}
