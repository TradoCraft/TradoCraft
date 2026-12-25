// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'posted_depreciation.g.dart';

/// A month of depreciation that is posted.
@JsonSerializable()
class PostedDepreciation {
  const PostedDepreciation({
    required this.amount,
    required this.entryDate,
    required this.entryId,
    required this.id,
    required this.monthEnd,
    this.entryNumber,
  });
  
  factory PostedDepreciation.fromJson(Map<String, Object?> json) => _$PostedDepreciationFromJson(json);
  
  final String amount;

  /// Later than the month when that was closed.
  @JsonKey(name: 'entry_date')
  final DateTime entryDate;
  @JsonKey(name: 'entry_id')
  final String entryId;
  @JsonKey(includeIfNull: false,name: 'entry_number')
  final String? entryNumber;
  final String id;

  /// The last day of the month it is for.
  @JsonKey(name: 'month_end')
  final DateTime monthEnd;

  Map<String, Object?> toJson() => _$PostedDepreciationToJson(this);
}
