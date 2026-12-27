// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'warehouse_transfer.dart';
import 'warehouse_transfer_line.dart';

part 'warehouse_transfer_detail.g.dart';

@JsonSerializable()
class WarehouseTransferDetail {
  const WarehouseTransferDetail({
    required this.lines,
    required this.transfer,
  });
  
  factory WarehouseTransferDetail.fromJson(Map<String, Object?> json) => _$WarehouseTransferDetailFromJson(json);
  
  final List<WarehouseTransferLine> lines;
  final WarehouseTransfer transfer;

  Map<String, Object?> toJson() => _$WarehouseTransferDetailToJson(this);
}
