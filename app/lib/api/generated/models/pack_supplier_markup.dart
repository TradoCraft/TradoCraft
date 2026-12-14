// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'pack_supplier_markup.g.dart';

/// The markup of one supplier in a zone, as a pack states it.
@JsonSerializable()
class PackSupplierMarkup {
  const PackSupplierMarkup({
    required this.markupPercent,
    required this.supplier,
  });
  
  factory PackSupplierMarkup.fromJson(Map<String, Object?> json) => _$PackSupplierMarkupFromJson(json);
  
  @JsonKey(name: 'markup_percent')
  final String markupPercent;

  /// The code of the supplier. Suppliers are data, not configuration: the supplier must.
  /// exist in the company and have a code.
  final String supplier;

  Map<String, Object?> toJson() => _$PackSupplierMarkupToJson(this);
}
