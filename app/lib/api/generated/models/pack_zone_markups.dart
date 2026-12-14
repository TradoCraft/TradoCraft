// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'pack_family_markup.dart';
import 'pack_supplier_markup.dart';

part 'pack_zone_markups.g.dart';

/// The percentages one price zone adds to supplier prices (ADR 0111, section 6). The pack.
/// states all of them: a markup of the zone that is not listed is removed.
@JsonSerializable()
class PackZoneMarkups {
  const PackZoneMarkups({
    required this.zone,
    this.defaultPercent,
    this.families,
    this.suppliers,
  });
  
  factory PackZoneMarkups.fromJson(Map<String, Object?> json) => _$PackZoneMarkupsFromJson(json);
  
  @JsonKey(includeIfNull: false,name: 'default_percent')
  final String? defaultPercent;
  @JsonKey(includeIfNull: false)
  final List<PackFamilyMarkup>? families;
  @JsonKey(includeIfNull: false)
  final List<PackSupplierMarkup>? suppliers;

  /// The code of the price zone, from the pack or already in the company.
  final String zone;

  Map<String, Object?> toJson() => _$PackZoneMarkupsToJson(this);
}
