// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'missing_action.dart';

part 'missing_unit.g.dart';

@JsonSerializable()
class MissingUnit {
  const MissingUnit({
    required this.action,
    required this.serialUnitId,
    this.locationId,
  });
  
  factory MissingUnit.fromJson(Map<String, Object?> json) => _$MissingUnitFromJson(json);
  
  final MissingAction action;

  /// Where the unit is, for `move`.
  @JsonKey(includeIfNull: false,name: 'location_id')
  final String? locationId;
  @JsonKey(name: 'serial_unit_id')
  final String serialUnitId;

  Map<String, Object?> toJson() => _$MissingUnitToJson(this);
}
