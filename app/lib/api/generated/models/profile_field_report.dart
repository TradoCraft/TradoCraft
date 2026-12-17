// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'custom_field_entity.dart';
import 'profile_field_action.dart';

part 'profile_field_report.g.dart';

/// One custom field of a profile in the report of an import.
@JsonSerializable()
class ProfileFieldReport {
  const ProfileFieldReport({
    required this.action,
    required this.entity,
    required this.key,
    this.detail,
  });
  
  factory ProfileFieldReport.fromJson(Map<String, Object?> json) => _$ProfileFieldReportFromJson(json);
  
  final ProfileFieldAction action;

  /// Why there is a conflict, or what differs from the definition that was kept.
  @JsonKey(includeIfNull: false)
  final String? detail;
  final CustomFieldEntity entity;
  final String key;

  Map<String, Object?> toJson() => _$ProfileFieldReportToJson(this);
}
