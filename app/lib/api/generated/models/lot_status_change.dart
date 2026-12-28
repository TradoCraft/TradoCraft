// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'lot_status_change.g.dart';

@JsonSerializable()
class LotStatusChange {
  const LotStatusChange({
    required this.changedAt,
    required this.changedByName,
    required this.id,
    required this.reason,
    required this.toStatus,
    this.fromStatus,
  });
  
  factory LotStatusChange.fromJson(Map<String, Object?> json) => _$LotStatusChangeFromJson(json);
  
  @JsonKey(name: 'changed_at')
  final DateTime changedAt;
  @JsonKey(name: 'changed_by_name')
  final String changedByName;

  /// Empty when the lot arrived in quarantine.
  @JsonKey(includeIfNull: false,name: 'from_status')
  final String? fromStatus;
  final String id;
  final String reason;
  @JsonKey(name: 'to_status')
  final String toStatus;

  Map<String, Object?> toJson() => _$LotStatusChangeToJson(this);
}
