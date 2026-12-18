// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'custom_field_entity.dart';

part 'custom_field_values.g.dart';

/// The custom values of one record for the caller's company.
@JsonSerializable()
class CustomFieldValues {
  const CustomFieldValues({
    required this.entity,
    required this.recordId,
    required this.values,
    required this.version,
  });
  
  factory CustomFieldValues.fromJson(Map<String, Object?> json) => _$CustomFieldValuesFromJson(json);
  
  final CustomFieldEntity entity;
  @JsonKey(name: 'record_id')
  final String recordId;

  /// `{key: value}`, the values as stored (see the module documentation of the kinds): text,.
  /// date and choice as strings, number as a decimal string, boolean as a boolean. Includes.
  /// the keys of retired definitions.
  final dynamic values;

  /// 0 means the record has no stored row, which is not the same as an empty `values` object:.
  /// send the `version` you read back as `expected_version` even when `values` is empty.
  final int version;

  Map<String, Object?> toJson() => _$CustomFieldValuesToJson(this);
}
