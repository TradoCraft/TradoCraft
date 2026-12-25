// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'due_depreciation.g.dart';

/// What is due of one asset.
@JsonSerializable()
class DueDepreciation {
  const DueDepreciation({
    required this.amount,
    required this.assetId,
    required this.months,
    required this.name,
    required this.number,
    required this.until,
  });
  
  factory DueDepreciation.fromJson(Map<String, Object?> json) => _$DueDepreciationFromJson(json);
  
  final String amount;
  @JsonKey(name: 'asset_id')
  final String assetId;

  /// How many months are due, the last of them, and what they add up to.
  final int months;
  final String name;
  final String number;
  final DateTime until;

  Map<String, Object?> toJson() => _$DueDepreciationToJson(this);
}
