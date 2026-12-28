// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'warehouse_transfer_line_input.dart';

part 'warehouse_transfer_input.g.dart';

@JsonSerializable()
class WarehouseTransferInput {
  const WarehouseTransferInput({
    required this.fromWarehouseId,
    required this.lines,
    required this.toWarehouseId,
    this.expectedOn,
    this.note,
  });
  
  factory WarehouseTransferInput.fromJson(Map<String, Object?> json) => _$WarehouseTransferInputFromJson(json);
  
  @JsonKey(includeIfNull: false,name: 'expected_on')
  final DateTime? expectedOn;
  @JsonKey(name: 'from_warehouse_id')
  final String fromWarehouseId;
  final List<WarehouseTransferLineInput> lines;
  @JsonKey(includeIfNull: false)
  final String? note;
  @JsonKey(name: 'to_warehouse_id')
  final String toWarehouseId;

  Map<String, Object?> toJson() => _$WarehouseTransferInputToJson(this);
}
