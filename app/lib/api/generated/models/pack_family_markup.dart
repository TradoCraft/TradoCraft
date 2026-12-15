// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'pack_family_markup.g.dart';

/// The markup of one product family in a zone, as a pack states it.
@JsonSerializable()
class PackFamilyMarkup {
  const PackFamilyMarkup({
    required this.family,
    required this.markupPercent,
    this.supplier,
  });
  
  factory PackFamilyMarkup.fromJson(Map<String, Object?> json) => _$PackFamilyMarkupFromJson(json);
  
  /// The code of the product family.
  final String family;
  @JsonKey(name: 'markup_percent')
  final String markupPercent;

  /// The code of a supplier, when the markup is only for the family's products from it.
  @JsonKey(includeIfNull: false)
  final String? supplier;

  Map<String, Object?> toJson() => _$PackFamilyMarkupToJson(this);
}
