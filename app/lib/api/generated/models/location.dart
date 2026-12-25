// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'location.g.dart';

@JsonSerializable()
class Location {
  const Location({
    required this.active,
    required this.barcode,
    required this.code,
    required this.id,
    required this.name,
    required this.pickSequence,
    required this.warehouseId,
    required this.zone,
  });
  
  factory Location.fromJson(Map<String, Object?> json) => _$LocationFromJson(json);
  
  final bool active;

  /// What a scanner reads on the location label (ADR 0125); unique in the company. Defaults to.
  /// `<warehouse code>-<location code>`.
  final String barcode;
  final String code;
  final String id;
  final String name;

  /// The place of the location on the walk through the warehouse: a pick list is sorted by it.
  /// 0: no place, such locations come last.
  @JsonKey(name: 'pick_sequence')
  final int pickSequence;
  @JsonKey(name: 'warehouse_id')
  final String warehouseId;

  /// The zone of the warehouse the location is in; empty when zones are not used.
  final String zone;

  Map<String, Object?> toJson() => _$LocationToJson(this);
}
