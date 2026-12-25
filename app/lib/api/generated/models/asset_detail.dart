// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'asset_analytic.dart';
import 'asset_disposal.dart';
import 'depreciation_method.dart';
import 'planned_depreciation.dart';
import 'posted_depreciation.dart';
import 'proration.dart';

part 'asset_detail.g.dart';

@JsonSerializable()
class AssetDetail {
  const AssetDetail({
    required this.assetAccountId,
    required this.bookValue,
    required this.categoryId,
    required this.categoryName,
    required this.depreciated,
    required this.depreciationAccountId,
    required this.expenseAccountId,
    required this.id,
    required this.lifeMonths,
    required this.method,
    required this.name,
    required this.notes,
    required this.number,
    required this.priorDepreciation,
    required this.proration,
    required this.salvageValue,
    required this.startDate,
    required this.status,
    required this.value,
    required this.version,
    required this.analytics,
    required this.planned,
    required this.posted,
    this.acquisitionEntryId,
    this.decliningRate,
    this.depreciatedUntil,
    this.fromAccountId,
    this.priorUntil,
    this.sourceId,
    this.sourceLineId,
    this.sourceType,
    this.disposal,
  });
  
  factory AssetDetail.fromJson(Map<String, Object?> json) => _$AssetDetailFromJson(json);
  
  /// The entry that moved it.
  @JsonKey(includeIfNull: false,name: 'acquisition_entry_id')
  final String? acquisitionEntryId;
  @JsonKey(name: 'asset_account_id')
  final String assetAccountId;
  @JsonKey(name: 'book_value')
  final String bookValue;
  @JsonKey(name: 'category_id')
  final String categoryId;
  @JsonKey(name: 'category_name')
  final String categoryName;
  @JsonKey(includeIfNull: false,name: 'declining_rate')
  final String? decliningRate;

  /// Depreciated so far, with what another program did.
  final String depreciated;

  /// The last month that is posted.
  @JsonKey(includeIfNull: false,name: 'depreciated_until')
  final DateTime? depreciatedUntil;
  @JsonKey(name: 'depreciation_account_id')
  final String depreciationAccountId;
  @JsonKey(name: 'expense_account_id')
  final String expenseAccountId;

  /// The account its value is moved from when it is activated.
  @JsonKey(includeIfNull: false,name: 'from_account_id')
  final String? fromAccountId;
  final String id;
  @JsonKey(name: 'life_months')
  final int lifeMonths;
  final DepreciationMethod method;
  final String name;
  final String notes;

  /// FA2026-00001.
  final String number;

  /// What was depreciated in another program, and until when.
  @JsonKey(name: 'prior_depreciation')
  final String priorDepreciation;
  @JsonKey(includeIfNull: false,name: 'prior_until')
  final DateTime? priorUntil;
  final Proration proration;

  /// What it is still worth at the end of its life.
  @JsonKey(name: 'salvage_value')
  final String salvageValue;
  @JsonKey(includeIfNull: false,name: 'source_id')
  final String? sourceId;
  @JsonKey(includeIfNull: false,name: 'source_line_id')
  final String? sourceLineId;

  /// The document it was bought with, such as `supplier_invoice`.
  @JsonKey(includeIfNull: false,name: 'source_type')
  final String? sourceType;
  @JsonKey(name: 'start_date')
  final DateTime startDate;

  /// draft | active | disposed
  final String status;

  /// What it cost, in the company currency as every amount here.
  final String value;
  final int version;
  final List<AssetAnalytic> analytics;

  /// How it left the company.
  @JsonKey(includeIfNull: false)
  final AssetDisposal? disposal;

  /// The months still to come, as the asset is now.
  final List<PlannedDepreciation> planned;
  final List<PostedDepreciation> posted;

  Map<String, Object?> toJson() => _$AssetDetailToJson(this);
}
