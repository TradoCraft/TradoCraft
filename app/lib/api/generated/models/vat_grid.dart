// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'vat_grid.g.dart';

/// What was booked with one grid tag.
@JsonSerializable()
class VatGrid {
  const VatGrid({
    required this.balance,
    required this.credit,
    required this.debit,
    required this.lineCount,
    required this.tag,
  });
  
  factory VatGrid.fromJson(Map<String, Object?> json) => _$VatGridFromJson(json);
  
  /// debit - credit
  final String balance;
  final String credit;
  final String debit;
  @JsonKey(name: 'line_count')
  final int lineCount;
  final String tag;

  Map<String, Object?> toJson() => _$VatGridToJson(this);
}
