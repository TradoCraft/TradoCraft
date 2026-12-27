// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'put_away_unit.g.dart';

@JsonSerializable()
class PutAwayUnit {
  const PutAwayUnit({
    required this.id,
    required this.serialNumber,
  });
  
  factory PutAwayUnit.fromJson(Map<String, Object?> json) => _$PutAwayUnitFromJson(json);
  
  final String id;
  @JsonKey(name: 'serial_number')
  final String serialNumber;

  Map<String, Object?> toJson() => _$PutAwayUnitToJson(this);
}
