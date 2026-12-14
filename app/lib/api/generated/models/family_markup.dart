// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'family_markup.g.dart';

/// The markup of the products of one family in a zone.
@JsonSerializable()
class FamilyMarkup {
  const FamilyMarkup({
    required this.familyId,
    required this.markupPercent,
    this.supplierId,
  });
  
  factory FamilyMarkup.fromJson(Map<String, Object?> json) => _$FamilyMarkupFromJson(json);
  
  @JsonKey(name: 'family_id')
  final String familyId;

  /// The percentage added to the supplier's net price.
  @JsonKey(name: 'markup_percent')
  final String markupPercent;

  /// Only for products of the family whose preferred supplier this is; none: whoever.
  /// supplies them.
  @JsonKey(includeIfNull: false,name: 'supplier_id')
  final String? supplierId;

  Map<String, Object?> toJson() => _$FamilyMarkupToJson(this);
}
