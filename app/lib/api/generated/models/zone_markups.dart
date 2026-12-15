// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'family_markup.dart';
import 'supplier_markup.dart';

part 'zone_markups.g.dart';

/// The markups of a price zone on supplier prices. For a product the most specific one counts:.
/// its family at its supplier, its family, its supplier, then `default_percent`.
@JsonSerializable()
class ZoneMarkups {
  const ZoneMarkups({
    required this.families,
    required this.suppliers,
    this.defaultPercent,
  });
  
  factory ZoneMarkups.fromJson(Map<String, Object?> json) => _$ZoneMarkupsFromJson(json);
  
  /// The percentage added to the net price of every supplier without a markup of its own.
  /// None: only the suppliers listed are used.
  @JsonKey(includeIfNull: false,name: 'default_percent')
  final String? defaultPercent;

  /// Markups of product families, which come before those of suppliers.
  final List<FamilyMarkup> families;
  final List<SupplierMarkup> suppliers;

  Map<String, Object?> toJson() => _$ZoneMarkupsToJson(this);
}
