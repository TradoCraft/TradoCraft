// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'warehouse_transfer_line_input.dart';

part 'new_warehouse_transfer.g.dart';

@JsonSerializable()
class NewWarehouseTransfer {
  const NewWarehouseTransfer({
    required this.fromWarehouseId,
    required this.lines,
    required this.toWarehouseId,
    required this.id,
    this.expectedOn,
    this.note,
  });
  
  factory NewWarehouseTransfer.fromJson(Map<String, Object?> json) => _$NewWarehouseTransferFromJson(json);
  
  @JsonKey(includeIfNull: false,name: 'expected_on')
  final DateTime? expectedOn;
  @JsonKey(name: 'from_warehouse_id')
  final String fromWarehouseId;
  final List<WarehouseTransferLineInput> lines;
  @JsonKey(includeIfNull: false)
  final String? note;
  @JsonKey(name: 'to_warehouse_id')
  final String toWarehouseId;

  /// Chosen by the client; a retry with the same id makes no second transfer.
  final String id;

  Map<String, Object?> toJson() => _$NewWarehouseTransferToJson(this);
}
