// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'mrp_schedule.g.dart';

/// When the worker plans the requirements by itself.
@JsonSerializable()
class MrpSchedule {
  const MrpSchedule({
    required this.active,
    required this.horizonDays,
    required this.timeZone,
    required this.times,
    required this.weekdays,
    this.lastError,
    this.lastRunAt,
    this.nextRunAt,
  });
  
  factory MrpSchedule.fromJson(Map<String, Object?> json) => _$MrpScheduleFromJson(json);
  
  final bool active;

  /// How many days ahead it plans.
  @JsonKey(name: 'horizon_days')
  final int horizonDays;

  /// Why the last automatic run failed; none when it went well.
  @JsonKey(includeIfNull: false,name: 'last_error')
  final String? lastError;

  /// When the worker last planned, also when that failed.
  @JsonKey(includeIfNull: false,name: 'last_run_at')
  final DateTime? lastRunAt;
  @JsonKey(includeIfNull: false,name: 'next_run_at')
  final DateTime? nextRunAt;

  /// The time zone of the company.
  @JsonKey(name: 'time_zone')
  final String timeZone;

  /// The times of a day it runs (`HH:MM`), on the clock of the company.
  final List<String> times;

  /// The days it runs: 1 = Monday to 7 = Sunday.
  final List<int> weekdays;

  Map<String, Object?> toJson() => _$MrpScheduleToJson(this);
}
