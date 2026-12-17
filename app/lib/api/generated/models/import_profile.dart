// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'pack_mapping.dart';
import 'profile_custom_field.dart';

part 'import_profile.g.dart';

/// An import profile: the mappings of a migration and the custom fields they use.
@JsonSerializable()
class ImportProfile {
  const ImportProfile({
    required this.format,
    required this.name,
    required this.version,
    this.customFields,
    this.exportedAt,
    this.mappings,
    this.warnings,
  });
  
  factory ImportProfile.fromJson(Map<String, Object?> json) => _$ImportProfileFromJson(json);
  
  /// The definitions of the custom fields the mappings use (`cf_<key>`).
  @JsonKey(includeIfNull: false,name: 'custom_fields')
  final List<ProfileCustomField>? customFields;

  /// When the profile was exported.
  @JsonKey(includeIfNull: false,name: 'exported_at')
  final DateTime? exportedAt;

  /// Always `tradocraft-import-profile`.
  final String format;

  /// The saved mappings, each stated in full: columns with their transforms and fixed values,.
  /// row conditions, the duplicate rule and how rows are matched.
  @JsonKey(includeIfNull: false)
  final List<PackMapping>? mappings;

  /// What the profile is called, e.g. the name of the migration.
  final String name;

  /// The version of the format; this server writes and reads 1.
  final int version;

  /// What the export noticed, e.g. a mapping that uses a custom field that is not defined.
  /// Informative: an import ignores it.
  @JsonKey(includeIfNull: false)
  final List<String>? warnings;

  Map<String, Object?> toJson() => _$ImportProfileToJson(this);
}
