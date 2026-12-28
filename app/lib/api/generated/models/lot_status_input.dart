// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'lot_status.dart';

part 'lot_status_input.g.dart';

@JsonSerializable()
class LotStatusInput {
  const LotStatusInput({
    required this.from,
    required this.to,
    this.reason,
  });
  
  factory LotStatusInput.fromJson(Map<String, Object?> json) => _$LotStatusInputFromJson(json);
  
  /// The status that was shown. When the lot has another one by now, nothing changes (409).
  final LotStatus from;

  /// Needed for quarantine and blocked.
  @JsonKey(includeIfNull: false)
  final String? reason;
  final LotStatus to;

  Map<String, Object?> toJson() => _$LotStatusInputToJson(this);
}
