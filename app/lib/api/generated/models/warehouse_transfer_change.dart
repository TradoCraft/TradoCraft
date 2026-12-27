// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'warehouse_transfer_line_input.dart';

part 'warehouse_transfer_change.g.dart';

@JsonSerializable()
class WarehouseTransferChange {
  const WarehouseTransferChange({
    required this.fromWarehouseId,
    required this.lines,
    required this.toWarehouseId,
    required this.version,
    this.expectedOn,
    this.note,
  });
  
  factory WarehouseTransferChange.fromJson(Map<String, Object?> json) => _$WarehouseTransferChangeFromJson(json);
  
  @JsonKey(includeIfNull: false,name: 'expected_on')
  final DateTime? expectedOn;
  @JsonKey(name: 'from_warehouse_id')
  final String fromWarehouseId;
  final List<WarehouseTransferLineInput> lines;
  @JsonKey(includeIfNull: false)
  final String? note;
  @JsonKey(name: 'to_warehouse_id')
  final String toWarehouseId;

  /// The version the change was made on. When the draft has another one by now, it is refused.
  final int version;

  Map<String, Object?> toJson() => _$WarehouseTransferChangeToJson(this);
}
