// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'planned_depreciation.g.dart';

/// One month of depreciation, still to post.
@JsonSerializable()
class PlannedDepreciation {
  const PlannedDepreciation({
    required this.amount,
    required this.bookValue,
    required this.monthEnd,
  });
  
  factory PlannedDepreciation.fromJson(Map<String, Object?> json) => _$PlannedDepreciationFromJson(json);
  
  final String amount;

  /// What the asset is worth in the books after it.
  @JsonKey(name: 'book_value')
  final String bookValue;

  /// The last day of the month.
  @JsonKey(name: 'month_end')
  final DateTime monthEnd;

  Map<String, Object?> toJson() => _$PlannedDepreciationToJson(this);
}
