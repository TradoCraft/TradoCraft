// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'replenishment_unit.g.dart';

@JsonSerializable()
class ReplenishmentUnit {
  const ReplenishmentUnit({
    required this.id,
    required this.serialNumber,
  });
  
  factory ReplenishmentUnit.fromJson(Map<String, Object?> json) => _$ReplenishmentUnitFromJson(json);
  
  final String id;
  @JsonKey(name: 'serial_number')
  final String serialNumber;

  Map<String, Object?> toJson() => _$ReplenishmentUnitToJson(this);
}
