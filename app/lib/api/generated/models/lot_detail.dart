// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'lot.dart';
import 'lot_status_change.dart';

part 'lot_detail.g.dart';

@JsonSerializable()
class LotDetail {
  const LotDetail({
    required this.history,
    required this.lot,
  });
  
  factory LotDetail.fromJson(Map<String, Object?> json) => _$LotDetailFromJson(json);
  
  /// Newest first.
  final List<LotStatusChange> history;
  final Lot lot;

  Map<String, Object?> toJson() => _$LotDetailToJson(this);
}
