// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'custom_field_values_input.g.dart';

@JsonSerializable()
class CustomFieldValuesInput {
  const CustomFieldValuesInput({
    required this.values,
    this.expectedVersion,
  });
  
  factory CustomFieldValuesInput.fromJson(Map<String, Object?> json) => _$CustomFieldValuesInputFromJson(json);
  
  /// The `version` the client read, echoed back as it was returned (0 for a record with no.
  /// stored row, also when `values` came back empty); a save against another one is refused.
  /// (409 `record_changed`). Without it the last write wins.
  @JsonKey(includeIfNull: false,name: 'expected_version')
  final int? expectedVersion;

  /// The keys to change: each key of an active definition; a JSON null or an empty string.
  /// clears the key. The keys not named keep their value.
  final dynamic values;

  Map<String, Object?> toJson() => _$CustomFieldValuesInputToJson(this);
}
