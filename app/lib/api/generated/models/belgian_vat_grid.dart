// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'belgian_vat_grid.g.dart';

@JsonSerializable()
class BelgianVatGrid {
  const BelgianVatGrid({
    required this.amount,
    required this.grid,
    required this.name,
  });
  
  factory BelgianVatGrid.fromJson(Map<String, Object?> json) => _$BelgianVatGridFromJson(json);
  
  final String amount;
  final String grid;
  final String name;

  Map<String, Object?> toJson() => _$BelgianVatGridToJson(this);
}
