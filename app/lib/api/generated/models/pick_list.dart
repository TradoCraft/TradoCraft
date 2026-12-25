// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'pick_list_line.dart';

part 'pick_list.g.dart';

@JsonSerializable()
class PickList {
  const PickList({
    required this.createdAt,
    required this.id,
    required this.lineCount,
    required this.noteCount,
    required this.notes,
    required this.number,
    required this.openCount,
    required this.status,
    required this.warehouseCode,
    required this.warehouseId,
    required this.zone,
    required this.lines,
    this.assignedTo,
    this.assignedToName,
    this.closedAt,
    this.waveNumber,
  });
  
  factory PickList.fromJson(Map<String, Object?> json) => _$PickListFromJson(json);
  
  @JsonKey(includeIfNull: false,name: 'assigned_to')
  final String? assignedTo;
  @JsonKey(includeIfNull: false,name: 'assigned_to_name')
  final String? assignedToName;
  @JsonKey(includeIfNull: false,name: 'closed_at')
  final DateTime? closedAt;
  @JsonKey(name: 'created_at')
  final DateTime createdAt;
  final String id;
  @JsonKey(name: 'line_count')
  final int lineCount;
  @JsonKey(name: 'note_count')
  final int noteCount;
  final String notes;
  final String number;

  /// Lines still to pick.
  @JsonKey(name: 'open_count')
  final int openCount;

  /// open | completed | cancelled
  final String status;
  @JsonKey(name: 'warehouse_code')
  final String warehouseCode;
  @JsonKey(name: 'warehouse_id')
  final String warehouseId;

  /// Shared by the lists that were made together.
  @JsonKey(includeIfNull: false,name: 'wave_number')
  final String? waveNumber;

  /// The zone the list is for; empty: the whole warehouse.
  final String zone;

  /// In walking order.
  final List<PickListLine> lines;

  Map<String, Object?> toJson() => _$PickListToJson(this);
}
