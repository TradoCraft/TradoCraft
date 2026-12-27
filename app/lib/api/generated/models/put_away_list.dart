// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'put_away_line.dart';

part 'put_away_list.g.dart';

@JsonSerializable()
class PutAwayList {
  const PutAwayList({
    required this.hasReceiving,
    required this.lines,
    required this.warehouseId,
  });
  
  factory PutAwayList.fromJson(Map<String, Object?> json) => _$PutAwayListFromJson(json);
  
  /// Whether the warehouse has a receiving location at all.
  @JsonKey(name: 'has_receiving')
  final bool hasReceiving;
  final List<PutAwayLine> lines;
  @JsonKey(name: 'warehouse_id')
  final String warehouseId;

  Map<String, Object?> toJson() => _$PutAwayListToJson(this);
}
