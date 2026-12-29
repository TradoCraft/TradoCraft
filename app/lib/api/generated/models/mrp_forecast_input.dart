// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'mrp_forecast_period.dart';

part 'mrp_forecast_input.g.dart';

@JsonSerializable()
class MrpForecastInput {
  const MrpForecastInput({
    required this.periods,
    required this.productId,
    this.notes,
  });
  
  factory MrpForecastInput.fromJson(Map<String, Object?> json) => _$MrpForecastInputFromJson(json);
  
  @JsonKey(includeIfNull: false)
  final String? notes;

  /// 1 to 60 periods, which do not overlap each other or an earlier forecast of the product.
  final List<MrpForecastPeriod> periods;
  @JsonKey(name: 'product_id')
  final String productId;

  Map<String, Object?> toJson() => _$MrpForecastInputToJson(this);
}
