// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'warehouse_transfer.g.dart';

@JsonSerializable()
class WarehouseTransfer {
  const WarehouseTransfer({
    required this.createdAt,
    required this.createdByName,
    required this.fromWarehouseCode,
    required this.fromWarehouseId,
    required this.fromWarehouseName,
    required this.id,
    required this.lineCount,
    required this.note,
    required this.number,
    required this.openLineCount,
    required this.status,
    required this.toWarehouseCode,
    required this.toWarehouseId,
    required this.toWarehouseName,
    required this.version,
    this.closedAt,
    this.expectedOn,
    this.sentAt,
    this.sentByName,
  });
  
  factory WarehouseTransfer.fromJson(Map<String, Object?> json) => _$WarehouseTransferFromJson(json);
  
  @JsonKey(includeIfNull: false,name: 'closed_at')
  final DateTime? closedAt;
  @JsonKey(name: 'created_at')
  final DateTime createdAt;
  @JsonKey(name: 'created_by_name')
  final String createdByName;

  /// When the goods should arrive.
  @JsonKey(includeIfNull: false,name: 'expected_on')
  final DateTime? expectedOn;
  @JsonKey(name: 'from_warehouse_code')
  final String fromWarehouseCode;
  @JsonKey(name: 'from_warehouse_id')
  final String fromWarehouseId;
  @JsonKey(name: 'from_warehouse_name')
  final String fromWarehouseName;
  final String id;
  @JsonKey(name: 'line_count')
  final int lineCount;
  final String note;
  final String number;

  /// Lines of which something is still on its way.
  @JsonKey(name: 'open_line_count')
  final int openLineCount;
  @JsonKey(includeIfNull: false,name: 'sent_at')
  final DateTime? sentAt;
  @JsonKey(includeIfNull: false,name: 'sent_by_name')
  final String? sentByName;

  /// draft | in_transit | done | cancelled
  final String status;
  @JsonKey(name: 'to_warehouse_code')
  final String toWarehouseCode;
  @JsonKey(name: 'to_warehouse_id')
  final String toWarehouseId;
  @JsonKey(name: 'to_warehouse_name')
  final String toWarehouseName;

  /// Goes up with every change; sent along when a draft is changed or sent.
  final int version;

  Map<String, Object?> toJson() => _$WarehouseTransferToJson(this);
}
