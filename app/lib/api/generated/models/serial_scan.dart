// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'serial_scan.g.dart';

@JsonSerializable()
class SerialScan {
  const SerialScan({
    required this.serialUnitId,
  });
  
  factory SerialScan.fromJson(Map<String, Object?> json) => _$SerialScanFromJson(json);
  
  @JsonKey(name: 'serial_unit_id')
  final String serialUnitId;

  Map<String, Object?> toJson() => _$SerialScanToJson(this);
}
