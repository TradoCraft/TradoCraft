// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'depreciation_method.dart';
import 'proration.dart';

part 'asset_category_input.g.dart';

@JsonSerializable()
class AssetCategoryInput {
  const AssetCategoryInput({
    required this.assetAccountId,
    required this.depreciationAccountId,
    required this.expenseAccountId,
    required this.lifeMonths,
    required this.method,
    required this.name,
    required this.proration,
    this.active,
    this.decliningRate,
    this.gainAccountId,
    this.lossAccountId,
    this.version,
  });
  
  factory AssetCategoryInput.fromJson(Map<String, Object?> json) => _$AssetCategoryInputFromJson(json);
  
  @JsonKey(includeIfNull: false)
  final bool? active;

  /// Holds what the assets cost.
  @JsonKey(name: 'asset_account_id')
  final String assetAccountId;
  @JsonKey(includeIfNull: false,name: 'declining_rate')
  final String? decliningRate;

  /// Holds what was depreciated so far.
  @JsonKey(name: 'depreciation_account_id')
  final String depreciationAccountId;
  @JsonKey(name: 'expense_account_id')
  final String expenseAccountId;

  /// Where the profit on a sale goes; needed once there is one.
  @JsonKey(includeIfNull: false,name: 'gain_account_id')
  final String? gainAccountId;
  @JsonKey(name: 'life_months')
  final int lifeMonths;

  /// Where the loss on a sale or disposal goes; needed once there is one.
  @JsonKey(includeIfNull: false,name: 'loss_account_id')
  final String? lossAccountId;
  final DepreciationMethod method;
  final String name;
  final Proration proration;
  @JsonKey(includeIfNull: false)
  final int? version;

  Map<String, Object?> toJson() => _$AssetCategoryInputToJson(this);
}
