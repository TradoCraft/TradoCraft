// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'mrp_schedule_input.g.dart';

@JsonSerializable()
class MrpScheduleInput {
  const MrpScheduleInput({
    required this.active,
    required this.horizonDays,
    required this.times,
    required this.weekdays,
  });
  
  factory MrpScheduleInput.fromJson(Map<String, Object?> json) => _$MrpScheduleInputFromJson(json);
  
  final bool active;

  /// 1 to 730.
  @JsonKey(name: 'horizon_days')
  final int horizonDays;

  /// `HH:MM`, 1 to 24 of them.
  final List<String> times;

  /// 1 = Monday to 7 = Sunday; at least one.
  final List<int> weekdays;

  Map<String, Object?> toJson() => _$MrpScheduleInputToJson(this);
}
