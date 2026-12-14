// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'family_markup.dart';
import 'supplier_markup.dart';

part 'zone_markups_input.g.dart';

/// Replaces the markups of a zone.
@JsonSerializable()
class ZoneMarkupsInput {
  const ZoneMarkupsInput({
    this.defaultPercent,
    this.families,
    this.suppliers,
  });
  
  factory ZoneMarkupsInput.fromJson(Map<String, Object?> json) => _$ZoneMarkupsInputFromJson(json);
  
  @JsonKey(includeIfNull: false,name: 'default_percent')
  final String? defaultPercent;
  @JsonKey(includeIfNull: false)
  final List<FamilyMarkup>? families;
  @JsonKey(includeIfNull: false)
  final List<SupplierMarkup>? suppliers;

  Map<String, Object?> toJson() => _$ZoneMarkupsInputToJson(this);
}
