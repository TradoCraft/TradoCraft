// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'location_input.g.dart';

@JsonSerializable()
class LocationInput {
  const LocationInput({
    required this.code,
    this.active,
    this.barcode,
    this.name,
    this.pickSequence,
    this.warehouseId,
    this.zone,
  });
  
  factory LocationInput.fromJson(Map<String, Object?> json) => _$LocationInputFromJson(json);
  
  @JsonKey(includeIfNull: false)
  final bool? active;

  /// The code to scan. Omitted or blank: the default when creating, unchanged when updating.
  @JsonKey(includeIfNull: false)
  final String? barcode;
  final String code;
  @JsonKey(includeIfNull: false)
  final String? name;

  /// The place on the walk through the warehouse, 0 for none. Omitted: 0 when creating,.
  /// unchanged when updating.
  @JsonKey(includeIfNull: false,name: 'pick_sequence')
  final int? pickSequence;

  /// Required when creating.
  @JsonKey(includeIfNull: false,name: 'warehouse_id')
  final String? warehouseId;

  /// At most 40 characters. Omitted: none when creating, unchanged when updating; blank clears it.
  @JsonKey(includeIfNull: false)
  final String? zone;

  Map<String, Object?> toJson() => _$LocationInputToJson(this);
}
