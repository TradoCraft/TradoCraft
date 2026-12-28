// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'replenishment_line.dart';

part 'replenishment_list.g.dart';

@JsonSerializable()
class ReplenishmentList {
  const ReplenishmentList({
    required this.hasLevels,
    required this.lines,
    required this.warehouseId,
  });
  
  factory ReplenishmentList.fromJson(Map<String, Object?> json) => _$ReplenishmentListFromJson(json);
  
  /// Whether any location of the warehouse has levels.
  @JsonKey(name: 'has_levels')
  final bool hasLevels;
  final List<ReplenishmentLine> lines;
  @JsonKey(name: 'warehouse_id')
  final String warehouseId;

  Map<String, Object?> toJson() => _$ReplenishmentListToJson(this);
}
