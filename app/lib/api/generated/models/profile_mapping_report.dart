// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'profile_mapping_action.dart';

part 'profile_mapping_report.g.dart';

/// One mapping of a profile in the report of an import.
@JsonSerializable()
class ProfileMappingReport {
  const ProfileMappingReport({
    required this.action,
    required this.entity,
    required this.exists,
    required this.name,
    required this.problems,
  });
  
  factory ProfileMappingReport.fromJson(Map<String, Object?> json) => _$ProfileMappingReportFromJson(json);
  
  final ProfileMappingAction action;
  final String entity;

  /// A mapping with this entity and name is stored in the company.
  final bool exists;
  final String name;

  /// Why the mapping cannot be imported; empty unless `action` is `conflict`.
  final List<String> problems;

  Map<String, Object?> toJson() => _$ProfileMappingReportToJson(this);
}
