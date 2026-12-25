// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'depreciation_method.dart';
import 'proration.dart';

part 'asset_input.g.dart';

@JsonSerializable()
class AssetInput {
  const AssetInput({
    required this.categoryId,
    required this.lifeMonths,
    required this.method,
    required this.name,
    required this.proration,
    required this.startDate,
    required this.value,
    this.analytics,
    this.decliningRate,
    this.fromAccountId,
    this.notes,
    this.priorDepreciation,
    this.priorUntil,
    this.salvageValue,
    this.version,
  });
  
  factory AssetInput.fromJson(Map<String, Object?> json) => _$AssetInputFromJson(json);
  
  /// Analytic accounts, at most one per dimension.
  @JsonKey(includeIfNull: false)
  final List<String>? analytics;
  @JsonKey(name: 'category_id')
  final String categoryId;
  @JsonKey(includeIfNull: false,name: 'declining_rate')
  final String? decliningRate;

  /// The account the purchase was booked on, when the value is not on the asset account yet.
  @JsonKey(includeIfNull: false,name: 'from_account_id')
  final String? fromAccountId;
  @JsonKey(name: 'life_months')
  final int lifeMonths;
  final DepreciationMethod method;
  final String name;
  @JsonKey(includeIfNull: false)
  final String? notes;
  @JsonKey(includeIfNull: false,name: 'prior_depreciation')
  final String? priorDepreciation;

  /// The last day of a month; needed with `prior_depreciation`.
  @JsonKey(includeIfNull: false,name: 'prior_until')
  final DateTime? priorUntil;
  final Proration proration;
  @JsonKey(includeIfNull: false,name: 'salvage_value')
  final String? salvageValue;

  /// When it was taken into use: depreciation starts in this month.
  @JsonKey(name: 'start_date')
  final DateTime startDate;
  final String value;
  @JsonKey(includeIfNull: false)
  final int? version;

  Map<String, Object?> toJson() => _$AssetInputToJson(this);
}
