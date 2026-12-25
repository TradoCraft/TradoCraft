// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'depreciation_method.dart';
import 'proration.dart';

part 'asset_category.g.dart';

@JsonSerializable()
class AssetCategory {
  const AssetCategory({
    required this.active,
    required this.assetAccountId,
    required this.depreciationAccountId,
    required this.expenseAccountId,
    required this.id,
    required this.lifeMonths,
    required this.method,
    required this.name,
    required this.proration,
    required this.version,
    this.decliningRate,
    this.gainAccountId,
    this.lossAccountId,
  });
  
  factory AssetCategory.fromJson(Map<String, Object?> json) => _$AssetCategoryFromJson(json);
  
  final bool active;
  @JsonKey(name: 'asset_account_id')
  final String assetAccountId;

  /// Percent per year of the book value; without it, twice the straight-line rate.
  @JsonKey(includeIfNull: false,name: 'declining_rate')
  final String? decliningRate;
  @JsonKey(name: 'depreciation_account_id')
  final String depreciationAccountId;
  @JsonKey(name: 'expense_account_id')
  final String expenseAccountId;

  /// Where the profit on a sale goes.
  @JsonKey(includeIfNull: false,name: 'gain_account_id')
  final String? gainAccountId;
  final String id;
  @JsonKey(name: 'life_months')
  final int lifeMonths;

  /// Where the loss on a sale or disposal goes.
  @JsonKey(includeIfNull: false,name: 'loss_account_id')
  final String? lossAccountId;
  final DepreciationMethod method;
  final String name;
  final Proration proration;
  final int version;

  Map<String, Object?> toJson() => _$AssetCategoryToJson(this);
}
