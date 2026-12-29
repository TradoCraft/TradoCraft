// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'mrp_forecast_update.g.dart';

@JsonSerializable()
class MrpForecastUpdate {
  const MrpForecastUpdate({
    required this.periodEnd,
    required this.periodStart,
    required this.quantity,
    this.notes,
  });
  
  factory MrpForecastUpdate.fromJson(Map<String, Object?> json) => _$MrpForecastUpdateFromJson(json);
  
  @JsonKey(includeIfNull: false)
  final String? notes;

  /// The last day, included; at most a year after the first.
  @JsonKey(name: 'period_end')
  final DateTime periodEnd;
  @JsonKey(name: 'period_start')
  final DateTime periodStart;

  /// More than 0, with at most four decimals.
  final String quantity;

  Map<String, Object?> toJson() => _$MrpForecastUpdateToJson(this);
}
