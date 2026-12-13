// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'supplier_markup.dart';

part 'zone_markups.g.dart';

/// The markups of a price zone on supplier prices.
@JsonSerializable()
class ZoneMarkups {
  const ZoneMarkups({
    required this.suppliers,
    this.defaultPercent,
  });
  
  factory ZoneMarkups.fromJson(Map<String, Object?> json) => _$ZoneMarkupsFromJson(json);
  
  /// The percentage added to the net price of every supplier without a markup of its own.
  /// None: only the suppliers listed are used.
  @JsonKey(includeIfNull: false,name: 'default_percent')
  final String? defaultPercent;
  final List<SupplierMarkup> suppliers;

  Map<String, Object?> toJson() => _$ZoneMarkupsToJson(this);
}
