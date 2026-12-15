// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'supplier_markup.g.dart';

/// The markup of one supplier in a zone.
@JsonSerializable()
class SupplierMarkup {
  const SupplierMarkup({
    required this.markupPercent,
    required this.supplierId,
  });
  
  factory SupplierMarkup.fromJson(Map<String, Object?> json) => _$SupplierMarkupFromJson(json);
  
  /// The percentage added to the supplier's net price.
  @JsonKey(name: 'markup_percent')
  final String markupPercent;
  @JsonKey(name: 'supplier_id')
  final String supplierId;

  Map<String, Object?> toJson() => _$SupplierMarkupToJson(this);
}
